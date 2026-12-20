# Записи 529001–530000

[По модулям](README.md) · [Предыдущий том](symbols-0529.md) · [Следующий том](symbols-0531.md)

<a id="sym-529001"></a>

## UE::Mutable::TValueConst::TValueConst

Plugins/Mutable/Source/MutableRuntime/Public/MuR/External/Value.h, строка 239 · prototype

```
UE::Mutable::TValueConst::TValueConst()
```

Явное объявление · строки 239–239

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529002"></a>

## UE::Mutable::CopyOrMove

Plugins/Mutable/Source/MutableRuntime/Public/MuR/External/Value.h, строка 250 · prototype

```
FValue UE::Mutable::CopyOrMove(FValueConst && ValueConst)
```

[Разбор связанной реализации](symbols-0528.md#sym-527524)

Комментарий исходника

```
Copy (or move) a value to remove it's const.

Instead of copy, a value will be moved if it is uniquely referenced. A value may not be unique due to:
- Being being used in more than one subsequent input.
- User holding additional references to it. Use MoveTemp whenever possible.
```

<a id="sym-529003"></a>

## UE::Mutable::CopyOrMove

Plugins/Mutable/Source/MutableRuntime/Public/MuR/External/Value.h, строка 253 · function

```
TValue<T> UE::Mutable::CopyOrMove(TValueConst<T> && ValueConst)
```

AST · строки 253–269

```
255 Если (ValueConst.Ptr.IsUnique())
257   Объявляет — TValue<T> Value;
258   Записывает в Value.Ptr значение Private::ConstCastManagedPtr<FInstancedStruct>(ValueConst.Ptr)
260   Возвращает MoveTemp(Value)
262 Иначе
264   Объявляет — TValue<T> Value;
265   Записывает в Value.Ptr значение Private::MakeManaged<FInstancedStruct>(*ValueConst.Ptr)
267   Возвращает MoveTemp(Value)
```

<a id="sym-529004"></a>

## UE::Mutable::FVectorAdapter::FVectorAdapter

Plugins/Mutable/Source/MutableRuntime/Public/MuR/External/VectorAdapter.h, строка 28 · prototype

```
UE::Mutable::FVectorAdapter::FVectorAdapter()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529005"></a>

## UE::Mutable::FVectorAdapter::FVectorAdapter

Plugins/Mutable/Source/MutableRuntime/Public/MuR/External/VectorAdapter.h, строка 30 · prototype

```
UE::Mutable::FVectorAdapter::FVectorAdapter(const FVectorAdapter & Other)
```

[Разбор связанной реализации](symbols-0528.md#sym-527526)

<a id="sym-529006"></a>

## UE::Mutable::FVectorAdapter::FVectorAdapter

Plugins/Mutable/Source/MutableRuntime/Public/MuR/External/VectorAdapter.h, строка 32 · prototype

```
UE::Mutable::FVectorAdapter::FVectorAdapter(FVectorAdapter && Other)
```

Явное объявление · строки 32–32

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-529007"></a>

## UE::Mutable::FVectorAdapter::operator =

Plugins/Mutable/Source/MutableRuntime/Public/MuR/External/VectorAdapter.h, строка 34 · prototype

```
FVectorAdapter & UE::Mutable::FVectorAdapter::operator =(const FVectorAdapter & Other)
```

[Разбор связанной реализации](symbols-0528.md#sym-527527)

<a id="sym-529008"></a>

## UE::Mutable::FVectorAdapter::operator =

Plugins/Mutable/Source/MutableRuntime/Public/MuR/External/VectorAdapter.h, строка 36 · prototype

```
FVectorAdapter & UE::Mutable::FVectorAdapter::operator =(FVectorAdapter && Other)
```

Явное объявление · строки 36–36

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-529009"></a>

## UE::Mutable::FVectorAdapter::GetValue

Plugins/Mutable/Source/MutableRuntime/Public/MuR/External/VectorAdapter.h, строка 38 · prototype

```
FVector4f UE::Mutable::FVectorAdapter::GetValue() const
```

[Разбор связанной реализации](symbols-0528.md#sym-527528)

<a id="sym-529010"></a>

## UE::Mutable::FVectorAdapter::SetValue

Plugins/Mutable/Source/MutableRuntime/Public/MuR/External/VectorAdapter.h, строка 40 · prototype

```
void UE::Mutable::FVectorAdapter::SetValue(const FVector4f & Value)
```

[Разбор связанной реализации](symbols-0528.md#sym-527529)

<a id="sym-529011"></a>

## std::hash::operator ()

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 36 · function

```
uint64 std::hash::operator ()(const UE::Mutable::Private::Ptr<T> & k) const
```

AST · строки 36–39

```
38 Возвращает hash<const void*>()(k.get())
```

<a id="sym-529012"></a>

## UE::Mutable::Private::GetTypeHash

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 57 · function

```
uint32 UE::Mutable::Private::GetTypeHash(const Ptr<const T> & p)
```

AST · строки 57–60

```
59 Возвращает ::GetTypeHash(p.get())
```

<a id="sym-529013"></a>

## UE::Mutable::Private::GetTypeHash

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 64 · function

```
uint32 UE::Mutable::Private::GetTypeHash(const Ptr<T> & p)
```

AST · строки 64–67

```
66 Возвращает ::GetTypeHash(p.get())
```

<a id="sym-529014"></a>

## UE::Mutable::Private::ImageSizeExpression::ImageSizeExpression

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 98 · function

```
UE::Mutable::Private::ImageSizeExpression::ImageSizeExpression()
```

AST · строки 98–107

```
100 Записывает в type значение ISET_UNKNOWN
101 Записывает в size[0] значение 0
102 Записывает в size[1] значение 0
103 Записывает в layout значение 0
104 Записывает в factor[0] значение 0
105 Записывает в factor[1] значение 0
106 Записывает в condition значение 0
```

<a id="sym-529015"></a>

## UE::Mutable::Private::ImageSizeExpression::CopyFrom

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 110 · function

```
void UE::Mutable::Private::ImageSizeExpression::CopyFrom(const ImageSizeExpression & o)
```

AST · строки 110–120

```
112 Записывает в type значение o.type
113 Записывает в size значение o.size
114 Записывает в layout значение o.layout
115 Записывает в factor[0] значение o.factor[0]
116 Записывает в factor[1] значение o.factor[1]
117 Записывает в condition значение o.condition
118 Записывает в yes значение o.yes
119 Записывает в no значение o.no
```

<a id="sym-529016"></a>

## UE::Mutable::Private::ImageSizeExpression::operator ==

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 123 · function

```
bool UE::Mutable::Private::ImageSizeExpression::operator ==(const ImageSizeExpression & other) const
```

AST · строки 123–149

```
125 Если ( type == other.type )
127   Выбор ветви — switch (type)
129     Ветка ISET_CONSTANT
130       Возвращает size[0]==other.size[0] && size[1] == other.size[1]
133     Ветка ISET_LAYOUTFACTOR
134       Возвращает layout==other.layout && factor[0]==other.factor[0] && factor[1]==other.factor[1]
138     Ветка ISET_CONDITIONAL
139       Возвращает condition==other.condition && *yes==*(other.yes) && *no==*(other.no)
143     Ветка default
144       Возвращает false
148 Возвращает false
```

<a id="sym-529017"></a>

## UE::Mutable::Private::ImageSizeExpression::Optimise

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 151 · function

```
void UE::Mutable::Private::ImageSizeExpression::Optimise()
```

AST · строки 151–175

```
153 Выбор ветви — switch (type)
155   Ветка ISET_CONSTANT
156     Выходит из ближайшего цикла или switch — break;
158   Ветка ISET_LAYOUTFACTOR
160     Выходит из ближайшего цикла или switch — break;
162   Ветка ISET_CONDITIONAL
163     Вызывает yes->Optimise()
164     Вызывает no->Optimise()
167     Если ( *yes==*no )
169       Вызывает CopyFrom( *yes )
172   Ветка default
173     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-529018"></a>

## UE::Mutable::Private::FLinkerOptions::FLinkerOptions

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 223 · function

```
UE::Mutable::Private::FLinkerOptions::FLinkerOptions(FImageOperator & InImOp)
```

AST · строки 223–226

```
224 Инициализирует — : ImageOperator(InImOp)
225 Пустое тело функции.
```

<a id="sym-529019"></a>

## UE::Mutable::Private::FLinkerOptions::FDeduplicationMeshFuncs::Matches

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 239 · function

```
bool UE::Mutable::Private::FLinkerOptions::FDeduplicationMeshFuncs::Matches(KeyInitType A,KeyInitType B)
```

AST · строки 239–242

```
241 Возвращает *A == *B
```

<a id="sym-529020"></a>

## UE::Mutable::Private::FLinkerOptions::FDeduplicationMeshFuncs::GetKeyHash

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 244 · function

```
uint32 UE::Mutable::Private::FLinkerOptions::FDeduplicationMeshFuncs::GetKeyHash(KeyInitType Key)
```

AST · строки 244–251

```
246 Объявляет — const UE::Mutable::Private::FMesh* Data = Key.Get();
247 Возвращает HashCombineFast( ::GetTypeHash(Data->VertexBuffers.GetElementCount()), ::GetTypeHash(Data->IndexBuffers.GetElementCount()) )
```

<a id="sym-529021"></a>

## UE::Mutable::Private::FLinkerOptions::FDeduplicationImageFuncs::Matches

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 259 · function

```
bool UE::Mutable::Private::FLinkerOptions::FDeduplicationImageFuncs::Matches(KeyInitType A,KeyInitType B)
```

AST · строки 259–262

```
261 Возвращает *A == *B
```

<a id="sym-529022"></a>

## UE::Mutable::Private::FLinkerOptions::FDeduplicationImageFuncs::GetKeyHash

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 264 · function

```
uint32 UE::Mutable::Private::FLinkerOptions::FDeduplicationImageFuncs::GetKeyHash(KeyInitType Key)
```

AST · строки 264–274

```
266 Объявляет — const UE::Mutable::Private::FImage* Data = Key.Get();
267 Объявляет — uint32 Hash = HashCombineFast(::GetTypeHash(Data->GetFormat()), GetTypeHash(Data->GetSize()));
269 Объявляет — TArrayView<const uint8> DataView = Data->DataStorage.GetLOD(0);
270 Объявляет — uint64 DataHash = CityHash64(reinterpret_cast<const char*>(DataView.GetData()), DataView.Num());
271 Записывает в Hash значение HashCombineFast(Hash, ::GetTypeHash(DataHash))
273 Возвращает Hash
```

<a id="sym-529023"></a>

## UE::Mutable::Private::GetTypeHash

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 308 · function

```
uint32 UE::Mutable::Private::GetTypeHash(const FSinkerOldToNewKey & Key)
```

AST · строки 308–311

```
310 Возвращает HashCombineFast(::GetTypeHash(Key.Op.get()), ::GetTypeHash(Key.SinkingOp.get()))
```

<a id="sym-529024"></a>

## UE::Mutable::Private::operator ==

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 313 · function

```
bool UE::Mutable::Private::operator ==(const FSinkerOldToNewKey & A,const FSinkerOldToNewKey & B)
```

AST · строки 313–316

```
315 Возвращает A.Op==B.Op && A.SinkingOp==B.SinkingOp
```

<a id="sym-529025"></a>

## UE::Mutable::Private::Sink_ImageCropAST::Apply

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 325 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::Sink_ImageCropAST::Apply(const ASTOpImageCrop * root)
```

[Разбор связанной реализации](symbols-0531.md#sym-530346)

<a id="sym-529026"></a>

## UE::Mutable::Private::Sink_ImageCropAST::Visit

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 334 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::Sink_ImageCropAST::Visit(Ptr<ASTOp> at,const ASTOpImageCrop * currentCropOp)
```

[Разбор связанной реализации](symbols-0531.md#sym-530347)

<a id="sym-529027"></a>

## UE::Mutable::Private::Sink_ImagePixelFormatAST::Apply

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 343 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::Sink_ImagePixelFormatAST::Apply(const ASTOpImagePixelFormat * root)
```

[Разбор связанной реализации](symbols-0531.md#sym-530702)

<a id="sym-529028"></a>

## UE::Mutable::Private::Sink_ImagePixelFormatAST::Visit

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 351 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::Sink_ImagePixelFormatAST::Visit(Ptr<ASTOp> at,const ASTOpImagePixelFormat * currentFormatOp)
```

Реализация для этой записи пока не установлена.

<a id="sym-529029"></a>

## UE::Mutable::Private::Sink_ImageSwizzleAST::Apply

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 360 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::Sink_ImageSwizzleAST::Apply(const ASTOpImageSwizzle * Root)
```

[Разбор связанной реализации](symbols-0531.md#sym-530900)

<a id="sym-529030"></a>

## UE::Mutable::Private::Sink_ImageSwizzleAST::Visit

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 368 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::Sink_ImageSwizzleAST::Visit(Ptr<ASTOp> at,const ASTOpImageSwizzle * CurrentSwizzleOp)
```

Реализация для этой записи пока не установлена.

<a id="sym-529031"></a>

## UE::Mutable::Private::Sink_MeshFormatAST::Apply

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 377 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::Sink_MeshFormatAST::Apply(const ASTOpMeshFormat * Root)
```

[Разбор связанной реализации](symbols-0532.md#sym-531333)

<a id="sym-529032"></a>

## UE::Mutable::Private::Sink_MeshFormatAST::Visit

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 385 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::Sink_MeshFormatAST::Visit(const Ptr<ASTOp> & Op,const ASTOpMeshFormat * CurrentSinkOp)
```

Реализация для этой записи пока не установлена.

<a id="sym-529033"></a>

## UE::Mutable::Private::Sink_MeshExtractLayoutBlocksAST::Apply

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 394 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::Sink_MeshExtractLayoutBlocksAST::Apply(const ASTOpMeshExtractLayoutBlocks * Root)
```

[Разбор связанной реализации](symbols-0532.md#sym-531311)

<a id="sym-529034"></a>

## UE::Mutable::Private::Sink_MeshExtractLayoutBlocksAST::Visit

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 402 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::Sink_MeshExtractLayoutBlocksAST::Visit(const Ptr<ASTOp> & at,const ASTOpMeshExtractLayoutBlocks * currentFormatOp)
```

Реализация для этой записи пока не установлена.

<a id="sym-529035"></a>

## UE::Mutable::Private::Sink_ImageMipmapAST::Apply

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 411 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::Sink_ImageMipmapAST::Apply(const ASTOpImageMipmap * Root)
```

[Разбор связанной реализации](symbols-0531.md#sym-530557)

<a id="sym-529036"></a>

## UE::Mutable::Private::Sink_ImageMipmapAST::Visit

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 421 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::Sink_ImageMipmapAST::Visit(Ptr<ASTOp> at,const ASTOpImageMipmap * currentMipmapOp)
```

Реализация для этой записи пока не установлена.

<a id="sym-529037"></a>

## UE::Mutable::Private::ASTChild::ASTChild

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 442 · prototype

```
UE::Mutable::Private::ASTChild::ASTChild(ASTOp * parent,const Ptr<ASTOp> & child=Ptr<ASTOp> ())
```

[Разбор связанной реализации](symbols-0530.md#sym-529706)

<a id="sym-529038"></a>

## UE::Mutable::Private::ASTChild::ASTChild

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 443 · prototype

```
UE::Mutable::Private::ASTChild::ASTChild(const Ptr<ASTOp> & parent,const Ptr<ASTOp> & child)
```

[Разбор связанной реализации](symbols-0530.md#sym-529707)

<a id="sym-529039"></a>

## UE::Mutable::Private::ASTChild::~ASTChild

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 444 · prototype

```
UE::Mutable::Private::ASTChild::~ASTChild()
```

[Разбор связанной реализации](symbols-0530.md#sym-529708)

<a id="sym-529040"></a>

## UE::Mutable::Private::ASTChild::ASTChild

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 446 · prototype

```
UE::Mutable::Private::ASTChild::ASTChild(const ASTChild &)
```

Явное объявление · строки 446–446

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-529041"></a>

## UE::Mutable::Private::ASTChild::operator =

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 447 · prototype

```
ASTChild & UE::Mutable::Private::ASTChild::operator =(const ASTChild &)
```

Явное объявление · строки 447–447

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-529042"></a>

## UE::Mutable::Private::ASTChild::ASTChild

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 449 · function

```
UE::Mutable::Private::ASTChild::ASTChild(FInvalidTag)
```

AST · строки 449–449

```
449 Пустое тело функции.
```

<a id="sym-529043"></a>

## UE::Mutable::Private::ASTChild::ASTChild

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 452 · function

```
UE::Mutable::Private::ASTChild::ASTChild(ASTChild && rhs)
```

AST · строки 452–459

```
453 Инициализирует — : Parent(rhs.Parent) , Child(rhs.Child) , ParentIndexInChild(rhs.ParentIndexInChild)
457 Записывает в rhs.Parent значение nullptr
458 Вызывает rhs.Child.reset()
```

<a id="sym-529044"></a>

## UE::Mutable::Private::ASTChild::operator =

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 462 · prototype

```
ASTChild & UE::Mutable::Private::ASTChild::operator =(ASTChild &&)
```

[Разбор связанной реализации](symbols-0530.md#sym-529710)

Комментарий исходника

```
Move assignment
```

<a id="sym-529045"></a>

## UE::Mutable::Private::ASTChild::operator =

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 464 · prototype

```
ASTChild & UE::Mutable::Private::ASTChild::operator =(const Ptr<ASTOp> &)
```

[Разбор связанной реализации](symbols-0530.md#sym-529709)

<a id="sym-529046"></a>

## UE::Mutable::Private::ASTChild::operator bool

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 466 · function

```
UE::Mutable::Private::ASTChild::operator bool() const
```

Границы Ctags · строки 466–469

```
468 Возвращает Child.get()!=nullptr
```

<a id="sym-529047"></a>

## UE::Mutable::Private::ASTChild::child

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 471 · function

```
Ptr<class ASTOp> & UE::Mutable::Private::ASTChild::child()
```

Границы Ctags · строки 471–474

```
473 Возвращает Child
```

<a id="sym-529048"></a>

## UE::Mutable::Private::ASTChild::child

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 476 · function

```
const Ptr<class ASTOp> & UE::Mutable::Private::ASTChild::child() const
```

Границы Ctags · строки 476–479

```
478 Возвращает Child
```

<a id="sym-529049"></a>

## UE::Mutable::Private::ASTChild::operator ->

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 481 · function

```
const Ptr<class ASTOp> & UE::Mutable::Private::ASTChild::operator ->() const
```

Границы Ctags · строки 481–484

```
483 Возвращает Child
```

<a id="sym-529050"></a>

## UE::Mutable::Private::ASTChild::operator ==

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 486 · function

```
bool UE::Mutable::Private::ASTChild::operator ==(const ASTChild & o) const
```

Результат определяет оператор == для левого операнда Child и правого операнда o.Child.

AST · строки 486–489

```
488 Возвращает Child==o.Child
```

<a id="sym-529051"></a>

## UE::Mutable::Private::ASTChild::AddParent

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 497 · prototype

```
void UE::Mutable::Private::ASTChild::AddParent()
```

[Разбор связанной реализации](symbols-0530.md#sym-529133)

<a id="sym-529052"></a>

## UE::Mutable::Private::ASTChild::ClearParent

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 499 · prototype

```
void UE::Mutable::Private::ASTChild::ClearParent()
```

[Разбор связанной реализации](symbols-0530.md#sym-529134)

<a id="sym-529053"></a>

## UE::Mutable::Private::GetTypeHash

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 503 · function

```
uint32 UE::Mutable::Private::GetTypeHash(const ASTChild & Child)
```

AST · строки 503–506

```
505 Возвращает PointerHash(Child.child().get())
```

<a id="sym-529054"></a>

## UE::Mutable::Private::ASTOp::ASTOp

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 526 · function

```
UE::Mutable::Private::ASTOp::ASTOp()
```

AST · строки 526–530

```
528 Записывает в bIsConstantSubgraph значение false
529 Записывает в bHasSpecialOpInSubgraph значение false
```

<a id="sym-529055"></a>

## UE::Mutable::Private::ASTOp::~ASTOp

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 532 · prototype

```
UE::Mutable::Private::ASTOp::~ASTOp()
```

Явное объявление · строки 532–532

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529056"></a>

## UE::Mutable::Private::ASTOp::GetOpType

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 535 · prototype

```
EOpType UE::Mutable::Private::ASTOp::GetOpType() const
```

Явное объявление · строки 535–535

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-529057"></a>

## UE::Mutable::Private::ASTOp::Assert

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 538 · prototype

```
void UE::Mutable::Private::ASTOp::Assert()
```

[Разбор связанной реализации](symbols-0530.md#sym-529714)

Комментарий исходника

```
! Validate that everything is fine with this tree
```

<a id="sym-529058"></a>

## UE::Mutable::Private::ASTOp::ForEachChild

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 541 · prototype

```
void UE::Mutable::Private::ASTOp::ForEachChild(const TFunctionRef<void (ASTChild &)>)
```

Явное объявление · строки 541–541

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-529059"></a>

## UE::Mutable::Private::ASTOp::ForEachParent

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 544 · prototype

```
void UE::Mutable::Private::ASTOp::ForEachParent(const TFunctionRef<void (ASTOp *)>) const
```

[Разбор связанной реализации](symbols-0530.md#sym-529711)

Комментарий исходника

```
! Run something for each parent operation+.
```

<a id="sym-529060"></a>

## UE::Mutable::Private::ASTOp::operator ==

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 547 · prototype

```
bool UE::Mutable::Private::ASTOp::operator ==(const ASTOp & other) const
```

[Разбор связанной реализации](symbols-0530.md#sym-529718)

Комментарий исходника

```
! Run something for each child operation, with a chance to modify it.
```

<a id="sym-529061"></a>

## UE::Mutable::Private::ASTOp::Hash

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 550 · prototype

```
uint32 UE::Mutable::Private::ASTOp::Hash() const
```

Явное объявление · строки 550–550

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-529062"></a>

## UE::Mutable::Private::ASTOp::Clone

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 555 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOp::Clone(MapChildFuncRef mapChild) const
```

Явное объявление · строки 555–555

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-529063"></a>

## UE::Mutable::Private::ASTOp::IsConditional

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 558 · function

```
bool UE::Mutable::Private::ASTOp::IsConditional() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 558–558

```
558 Возвращает false
```

<a id="sym-529064"></a>

## UE::Mutable::Private::ASTOp::IsSwitch

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 559 · function

```
bool UE::Mutable::Private::ASTOp::IsSwitch() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 559–559

```
559 Возвращает false
```

<a id="sym-529065"></a>

## UE::Mutable::Private::ASTOp::RemoveChildren

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 563 · prototype

```
void UE::Mutable::Private::ASTOp::RemoveChildren()
```

[Разбор связанной реализации](symbols-0530.md#sym-529712)

<a id="sym-529066"></a>

## UE::Mutable::Private::ASTOp::IsEqual

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 565 · prototype

```
bool UE::Mutable::Private::ASTOp::IsEqual(const ASTOp & other) const
```

Явное объявление · строки 565–565

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-529067"></a>

## UE::Mutable::Private::ASTOp::FullAssert

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 570 · prototype

```
void UE::Mutable::Private::ASTOp::FullAssert(const TArray<Ptr<ASTOp>> & roots)
```

[Разбор связанной реализации](symbols-0530.md#sym-529719)

Комментарий исходника

```
---------------------------------------------------------------------------------------------
```

<a id="sym-529068"></a>

## UE::Mutable::Private::ASTOp::CountNodes

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 572 · prototype

```
int32 UE::Mutable::Private::ASTOp::CountNodes(const TArray<Ptr<ASTOp>> & roots)
```

[Разбор связанной реализации](symbols-0530.md#sym-529721)

<a id="sym-529069"></a>

## UE::Mutable::Private::ASTOp::IsConstantOp

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 574 · function

```
bool UE::Mutable::Private::ASTOp::IsConstantOp() const
```

AST · строки 574–588

```
576 Объявляет — EOpType Type = GetOpType();
577 Возвращает Type == EOpType::BO_CONSTANT || Type == EOpType::NU_CONSTANT || Type == EOpType::SC_CONSTANT || Type == EOpType::CO_CONSTANT || Type == EOpType::IM_CONSTANT || Type == EOpType::ME_CONSTANT || Type == EOpType::LA_CONSTANT || Type == EOpType::PR_CONSTANT || Type == EOpType::ST_CONSTANT || Type == EOpType::ED_CONSTANT
```

<a id="sym-529070"></a>

## UE::Mutable::Private::ASTOp::DeepClone

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 591 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOp::DeepClone(const Ptr<ASTOp> &)
```

[Разбор связанной реализации](symbols-0530.md#sym-529723)

Комментарий исходника

```
! Deep clone. New node will have no parents and reference new children
```

<a id="sym-529071"></a>

## UE::Mutable::Private::ASTOp::LogHistogram

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 594 · prototype

```
void UE::Mutable::Private::ASTOp::LogHistogram(ASTOpList & roots)
```

[Разбор связанной реализации](symbols-0530.md#sym-529729)

Комментарий исходника

```
!
```

<a id="sym-529072"></a>

## UE::Mutable::Private::ASTOp::OptimiseSize

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 600 · function

```
Ptr<ASTOp> UE::Mutable::Private::ASTOp::OptimiseSize() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 600–600

```
600 Возвращает nullptr
```

<a id="sym-529073"></a>

## UE::Mutable::Private::ASTOp::OptimiseSemantic

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 601 · function

```
Ptr<ASTOp> UE::Mutable::Private::ASTOp::OptimiseSemantic(const FModelOptimizationOptions &,int32 Pass) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 601–601

```
601 Возвращает nullptr
```

<a id="sym-529074"></a>

## UE::Mutable::Private::ASTOp::OptimiseSink

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 602 · function

```
Ptr<ASTOp> UE::Mutable::Private::ASTOp::OptimiseSink(const FModelOptimizationOptions &,FOptimizeSinkContext &) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 602–602

```
602 Возвращает nullptr
```

<a id="sym-529075"></a>

## UE::Mutable::Private::ASTOp::GetImageSizeExpression

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 603 · function

```
Ptr<ImageSizeExpression> UE::Mutable::Private::ASTOp::GetImageSizeExpression() const
```

AST · строки 603–607

```
605 Вызывает check( false )
606 Возвращает nullptr
```

<a id="sym-529076"></a>

## UE::Mutable::Private::ASTOp::FullLink

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 616 · prototype

```
FOperation::ADDRESS UE::Mutable::Private::ASTOp::FullLink(Ptr<ASTOp> & Root,FProgram &,FLinkerOptions *)
```

[Разбор связанной реализации](symbols-0530.md#sym-529726)

Комментарий исходника

```
Convert the operation graph at Root into code in the given program.
Potentially destroys the data in this operation, so it shouldn't be used after calling Link.
```

<a id="sym-529077"></a>

## UE::Mutable::Private::ASTOp::Link

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 624 · prototype

```
void UE::Mutable::Private::ASTOp::Link(FProgram &,FLinkerOptions *)
```

Явное объявление · строки 624–624

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-529078"></a>

## UE::Mutable::Private::ASTOp::FRangeData::FRangeData

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 643 · function

```
UE::Mutable::Private::ASTOp::FRangeData::FRangeData(ASTOp * parentOp,Ptr<ASTOp> childOp,const FString & name,const FString & uid)
```

AST · строки 643–648

```
644 Инициализирует — : rangeSize( parentOp, childOp ) , rangeName(name) , rangeUID(uid)
647 Пустое тело функции.
```

<a id="sym-529079"></a>

## UE::Mutable::Private::ASTOp::FRangeData::FRangeData

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 650 · prototype

```
UE::Mutable::Private::ASTOp::FRangeData::FRangeData(const FRangeData &)
```

Явное объявление · строки 650–650

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-529080"></a>

## UE::Mutable::Private::ASTOp::FRangeData::operator =

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 651 · prototype

```
FRangeData & UE::Mutable::Private::ASTOp::FRangeData::operator =(const FRangeData &)
```

Явное объявление · строки 651–651

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-529081"></a>

## UE::Mutable::Private::ASTOp::FRangeData::operator =

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 652 · prototype

```
FRangeData & UE::Mutable::Private::ASTOp::FRangeData::operator =(FRangeData &&)
```

Явное объявление · строки 652–652

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-529082"></a>

## UE::Mutable::Private::ASTOp::FRangeData::FRangeData

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 656 · function

```
UE::Mutable::Private::ASTOp::FRangeData::FRangeData(FRangeData && rhs)
```

AST · строки 656–661

```
657 Инициализирует — : rangeSize(MoveTemp(rhs.rangeSize)) , rangeName(MoveTemp(rhs.rangeName)) , rangeUID(MoveTemp(rhs.rangeUID))
660 Пустое тело функции.
```

<a id="sym-529083"></a>

## UE::Mutable::Private::ASTOp::FRangeData::operator ==

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 666 · function

```
bool UE::Mutable::Private::ASTOp::FRangeData::operator ==(const FRangeData & o) const
```

AST · строки 666–673

```
668 Возвращает rangeSize==o.rangeSize && rangeName==o.rangeName && rangeUID==o.rangeUID
```

<a id="sym-529084"></a>

## UE::Mutable::Private::ASTOp::LinkRange

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 677 · prototype

```
void UE::Mutable::Private::ASTOp::LinkRange(FProgram & program,const FRangeData & range,FOperation::ADDRESS & rangeSize,uint16 & rangeId)
```

[Разбор связанной реализации](symbols-0530.md#sym-529765)

Комментарий исходника

```
!
```

<a id="sym-529085"></a>

## UE::Mutable::Private::ASTOp::Traverse_TopDown_Unique

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 688 · prototype

```
void UE::Mutable::Private::ASTOp::Traverse_TopDown_Unique(const TArray<Ptr<ASTOp>> & roots,TFunctionRef<bool (Ptr<ASTOp> &)> f)
```

[Разбор связанной реализации](symbols-0530.md#sym-529730)

Комментарий исходника

```
!
```

<a id="sym-529086"></a>

## UE::Mutable::Private::ASTOp::Traverse_TopDown_Unique_Imprecise

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 691 · prototype

```
void UE::Mutable::Private::ASTOp::Traverse_TopDown_Unique_Imprecise(const TArray<Ptr<ASTOp>> & roots,TFunctionRef<bool (Ptr<ASTOp> &)> f)
```

[Разбор связанной реализации](symbols-0530.md#sym-529734)

Комментарий исходника

```
! \todo: it is not strictly top down.
```

<a id="sym-529087"></a>

## UE::Mutable::Private::ASTOp::Traverse_TopRandom_Unique_NonReentrant

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 696 · prototype

```
void UE::Mutable::Private::ASTOp::Traverse_TopRandom_Unique_NonReentrant(const TArray<Ptr<ASTOp>> & roots,TFunctionRef<bool (Ptr<ASTOp> &)> f)
```

[Разбор связанной реализации](symbols-0530.md#sym-529736)

Комментарий исходника

```
! Kind of top-down, but really not.
! This version is slighlty faster, but doesn't support recursive traversals so
! use it only in controlled cases.
```

<a id="sym-529088"></a>

## UE::Mutable::Private::ASTOp::FKeyFuncs::GetSetKey

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 706 · function

```
Ptr<ASTOp> UE::Mutable::Private::ASTOp::FKeyFuncs::GetSetKey(TPair<Ptr<ASTOp>,STATE> Element)
```

AST · строки 706–706

```
706 Возвращает Element.Key
```

<a id="sym-529089"></a>

## UE::Mutable::Private::ASTOp::FKeyFuncs::Matches

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 707 · function

```
bool UE::Mutable::Private::ASTOp::FKeyFuncs::Matches(const Ptr<ASTOp> & lhs,const Ptr<ASTOp> & rhs)
```

AST · строки 707–707

```
707 Возвращает lhs == rhs || *lhs == *rhs
```

<a id="sym-529090"></a>

## UE::Mutable::Private::ASTOp::FKeyFuncs::GetKeyHash

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 708 · function

```
uint32 UE::Mutable::Private::ASTOp::FKeyFuncs::GetKeyHash(const Ptr<ASTOp> & Key)
```

Возвращает результат Key->Hash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 708–708

```
708 Возвращает Key->Hash()
```

<a id="sym-529091"></a>

## UE::Mutable::Private::ASTOp::Traverse_TopDown_Unique_Imprecise_WithState

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 716 · function

```
void UE::Mutable::Private::ASTOp::Traverse_TopDown_Unique_Imprecise_WithState(Ptr<ASTOp> & root,const STATE & initialState,TFunctionRef<bool (Ptr<ASTOp> &,STATE &,TArray<TPair<Ptr<ASTOp>,STATE>> &)> f)
```

AST · строки 716–762

```
722 Если (!root)
722   Завершает вызов без значения
724 Объявляет — TArray<TPair<Ptr<ASTOp>,STATE>> Pending;
725 Вызывает Pending.Emplace( root, initialState )
728 Операция — struct custom_partial_hash { uint64 operator()(const std::pair<Ptr<ASTOp>,STATE>& k) const { return std::hash<const void*>()(k.first.get()); } }
735 Объявляет — TSet<TPair<Ptr<ASTOp>,STATE>, FKeyFuncs<STATE>> Traversed;
737 Цикл с условием — while (!Pending.IsEmpty())
739   Объявляет — TPair<Ptr<ASTOp>,STATE> current = Pending.Pop();
742   Объявляет — bool bAlreadyAdded = false;
743   Вызывает Traversed.Add({ current.Key,current.Value }, &bAlreadyAdded)
744   Если (!bAlreadyAdded)
747     Объявляет — bool bRecurse = f(current.Key,current.Value,Pending);
750     Если (bRecurse)
752       Вызывает current.Key->ForEachChild([&]( ASTChild& c ) { if (c.Child && !Traversed.Contains(c.Child)) { Pending.Emplace( c.Child, current.Value ); } })
```

<a id="sym-529092"></a>

## UE::Mutable::Private::ASTOp::Traverse_TopDown_Unique_Imprecise_WithState::custom_partial_hash::operator ()

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 730 · function

```
uint64 UE::Mutable::Private::ASTOp::Traverse_TopDown_Unique_Imprecise_WithState::custom_partial_hash::operator ()(const std::pair<Ptr<ASTOp>,STATE> & k) const
```

AST · строки 730–733

```
732 Возвращает std::hash<const void*>()(k.first.get())
```

<a id="sym-529093"></a>

## UE::Mutable::Private::ASTOp::Traverse_TopDown_Unique_Imprecise_WithState::__anon09881e080202

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 753 · function

```
UE::Mutable::Private::ASTOp::Traverse_TopDown_Unique_Imprecise_WithState::__anon09881e080202( ASTChild& c )
```

Лямбда AST · строки 753–758

```
752 Захват лямбды — [&]
754 Если (c.Child && !Traversed.Contains(c.Child))
756   Вызывает Pending.Emplace( c.Child, current.Value )
```

<a id="sym-529094"></a>

## UE::Mutable::Private::ASTOp::Traverse_BottomUp_Unique_NonReentrant

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 767 · prototype

```
void UE::Mutable::Private::ASTOp::Traverse_BottomUp_Unique_NonReentrant(ASTOpList & roots,TFunctionRef<void (Ptr<ASTOp> &)> f)
```

[Разбор связанной реализации](symbols-0530.md#sym-529744)

Комментарий исходника

```
! This version is slighlty faster, but doesn't support recursive traversals so
! use it only in controlled cases.
```

<a id="sym-529095"></a>

## UE::Mutable::Private::ASTOp::Traverse_BottomUp_Unique_NonReentrant

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 771 · prototype

```
void UE::Mutable::Private::ASTOp::Traverse_BottomUp_Unique_NonReentrant(ASTOpList & roots,TFunctionRef<void (Ptr<ASTOp> &)> f,TFunctionRef<bool (const ASTOp *)> accept)
```

[Разбор связанной реализации](symbols-0530.md#sym-529746)

Комментарий исходника

```
! This version is slighlty faster, but doesn't support recursive traversals so
! use it only in controlled cases.
```

<a id="sym-529096"></a>

## UE::Mutable::Private::ASTOp::__anon09881e080302

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 783 · function

```
UE::Mutable::Private::ASTOp::__anon09881e080302(const ASTOp*)
```

Лямбда AST · строки 783–783

```
783 Захват лямбды — []
783 Возвращает true
```

<a id="sym-529097"></a>

## UE::Mutable::Private::ASTOp::Traverse_BottomUp_Unique

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 779 · prototype

```
void UE::Mutable::Private::ASTOp::Traverse_BottomUp_Unique(ASTOpList & roots,TFunctionRef<void (Ptr<ASTOp> &)> f,TFunctionRef<bool (const ASTOp *)> accept=[](const ASTOp *){})
```

[Разбор связанной реализации](symbols-0530.md#sym-529748)

Комментарий исходника

```
!
```

<a id="sym-529098"></a>

## UE::Mutable::Private::ASTOp::__anon09881e080402

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 791 · function

```
UE::Mutable::Private::ASTOp::__anon09881e080402(const ASTOp*)
```

Лямбда AST · строки 791–791

```
791 Захват лямбды — []
791 Возвращает true
```

<a id="sym-529099"></a>

## UE::Mutable::Private::ASTOp::Traverse_BottomUp_Unique

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 787 · prototype

```
void UE::Mutable::Private::ASTOp::Traverse_BottomUp_Unique(Ptr<ASTOp> & root,TFunctionRef<void (Ptr<ASTOp> &)> f,TFunctionRef<bool (const ASTOp *)> accept=[](const ASTOp *){})
```

[Разбор связанной реализации](symbols-0530.md#sym-529751)

Комментарий исходника

```
!
```

<a id="sym-529100"></a>

## UE::Mutable::Private::ASTOp::GetParentCount

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 820 · prototype

```
int32 UE::Mutable::Private::ASTOp::GetParentCount() const
```

[Разбор связанной реализации](symbols-0530.md#sym-529752)

Комментарий исходника

```
Get the number of ASTOps that have this one as child, in any existing AST graph.
```

<a id="sym-529101"></a>

## UE::Mutable::Private::ASTOp::Replace

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 823 · prototype

```
void UE::Mutable::Private::ASTOp::Replace(const Ptr<ASTOp> & node,const Ptr<ASTOp> & other)
```

[Разбор связанной реализации](symbols-0530.md#sym-529754)

Комментарий исходника

```
! Make all parents of this node point at the other node instead.
```

<a id="sym-529102"></a>

## UE::Mutable::Private::ASTOp::GetImageDesc

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 839 · prototype

```
FImageDesc UE::Mutable::Private::ASTOp::GetImageDesc(bool returnBestOption=false,FGetImageDescContext * context=nullptr) const
```

[Разбор связанной реализации](symbols-0530.md#sym-529756)

Комментарий исходника

```
!
```

<a id="sym-529103"></a>

## UE::Mutable::Private::ASTOp::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 849 · prototype

```
FSourceDataDescriptor UE::Mutable::Private::ASTOp::GetSourceDataDescriptor(FGetSourceDataDescriptorContext * =nullptr) const
```

[Разбор связанной реализации](symbols-0530.md#sym-529757)

<a id="sym-529104"></a>

## UE::Mutable::Private::ASTOp::GetBlockLayoutSize

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 855 · prototype

```
void UE::Mutable::Private::ASTOp::GetBlockLayoutSize(uint64 BlockId,int32 * pBlockX,int32 * pBlockY,FBlockLayoutSizeCache * cache)
```

[Разбор связанной реализации](symbols-0530.md#sym-529760)

Комментарий исходника

```
! Return the size in layout blocks of a particular block given by absolute index
```

<a id="sym-529105"></a>

## UE::Mutable::Private::ASTOp::GetBlockLayoutSizeCached

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 856 · prototype

```
void UE::Mutable::Private::ASTOp::GetBlockLayoutSizeCached(uint64 BlockId,int32 * pBlockX,int32 * pBlockY,FBlockLayoutSizeCache * cache)
```

[Разбор связанной реализации](symbols-0530.md#sym-529761)

<a id="sym-529106"></a>

## UE::Mutable::Private::ASTOp::GetLayoutBlockSize

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 860 · prototype

```
void UE::Mutable::Private::ASTOp::GetLayoutBlockSize(int32 * pBlockX,int32 * pBlockY)
```

[Разбор связанной реализации](symbols-0530.md#sym-529762)

Комментарий исходника

```
! Return the size in pixels of the layout grid block for the image operation
```

<a id="sym-529107"></a>

## UE::Mutable::Private::ASTOp::IsImagePlainConstant

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 862 · prototype

```
bool UE::Mutable::Private::ASTOp::IsImagePlainConstant(FVector4f & color) const
```

[Разбор связанной реализации](symbols-0530.md#sym-529758)

<a id="sym-529108"></a>

## UE::Mutable::Private::ASTOp::IsColorConstant

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 863 · prototype

```
bool UE::Mutable::Private::ASTOp::IsColorConstant(FVector4f & color) const
```

[Разбор связанной реализации](symbols-0530.md#sym-529759)

<a id="sym-529109"></a>

## UE::Mutable::Private::ASTOp::GetNonBlackRect

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 866 · prototype

```
bool UE::Mutable::Private::ASTOp::GetNonBlackRect(FImageRect & maskUsage) const
```

[Разбор связанной реализации](symbols-0530.md#sym-529763)

Комментарий исходника

```
!
```

<a id="sym-529110"></a>

## UE::Mutable::Private::ASTOp::IsClosedMesh

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 876 · prototype

```
EClosedMeshTest UE::Mutable::Private::ASTOp::IsClosedMesh(TMap<const ASTOp *,EClosedMeshTest> * Cache=nullptr) const
```

[Разбор связанной реализации](symbols-0530.md#sym-529764)

Комментарий исходника

```
This can be overriden to help detect subgraph mesh properties.
```

<a id="sym-529111"></a>

## UE::Mutable::Private::ASTOp::EvaluateBool

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 890 · function

```
FBoolEvalResult UE::Mutable::Private::ASTOp::EvaluateBool(ASTOpList &,FEvaluateBoolCache * =nullptr) const
```

AST · строки 890–894

```
892 Вызывает check(false)
893 Возвращает BET_UNKNOWN
```

<a id="sym-529112"></a>

## UE::Mutable::Private::ASTOp::EvaluateInt

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 896 · function

```
int UE::Mutable::Private::ASTOp::EvaluateInt(ASTOpList &,bool & unknown) const
```

AST · строки 896–901

```
898 Вызывает check(false)
899 Записывает в unknown значение true
900 Возвращает 0
```

<a id="sym-529113"></a>

## UE::Mutable::Private::Clone

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 906 · function

```
Ptr<DERIVED> UE::Mutable::Private::Clone(const ASTOp * s)
```

AST · строки 906–912

```
908 Объявляет — ASTOp::MapChildFunc Identity = [](const Ptr<ASTOp>& o) {return o; };
909 Объявляет — Ptr<ASTOp> c = s->Clone(Identity);
910 Объявляет — Ptr<DERIVED> t = static_cast<DERIVED*>(c.get());
911 Возвращает t
```

<a id="sym-529114"></a>

## UE::Mutable::Private::Clone::__anon09881e080602

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 908 · function

```
UE::Mutable::Private::Clone::__anon09881e080602(const Ptr<ASTOp>& o)
```

Лямбда AST · строки 908–908

```
908 Захват лямбды — []
908 Возвращает o
```

<a id="sym-529115"></a>

## UE::Mutable::Private::Clone

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 915 · function

```
Ptr<DERIVED> UE::Mutable::Private::Clone(const Ptr<const ASTOp> & s)
```

AST · строки 915–921

```
917 Объявляет — ASTOp::MapChildFunc Identity = [](const Ptr<ASTOp>& o) {return o; };
918 Объявляет — Ptr<ASTOp> c = s->Clone(Identity);
919 Объявляет — Ptr<DERIVED> t = static_cast<DERIVED*>(c.get());
920 Возвращает t
```

<a id="sym-529116"></a>

## UE::Mutable::Private::Clone::__anon09881e080702

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 917 · function

```
UE::Mutable::Private::Clone::__anon09881e080702(const Ptr<ASTOp>& o)
```

Лямбда AST · строки 917–917

```
917 Захват лямбды — []
917 Возвращает o
```

<a id="sym-529117"></a>

## UE::Mutable::Private::Visitor_TopDown_Unique_Const::Visit

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 933 · prototype

```
bool UE::Mutable::Private::Visitor_TopDown_Unique_Const::Visit(const Ptr<ASTOp> & node)
```

Явное объявление · строки 933–933

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-529118"></a>

## UE::Mutable::Private::Visitor_TopDown_Unique_Const::FPending::FPending

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 945 · function

```
UE::Mutable::Private::Visitor_TopDown_Unique_Const::FPending::FPending()
```

Выполняет присваивание StateIndex из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 945–948

```
947 Записывает в StateIndex значение 0
```

<a id="sym-529119"></a>

## UE::Mutable::Private::Visitor_TopDown_Unique_Const::FPending::FPending

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 949 · function

```
UE::Mutable::Private::Visitor_TopDown_Unique_Const::FPending::FPending(Ptr<ASTOp> InAt,int32 InStateIndex)
```

AST · строки 949–953

```
951 Записывает в At значение InAt
952 Записывает в StateIndex значение InStateIndex
```

<a id="sym-529120"></a>

## UE::Mutable::Private::Visitor_TopDown_Unique_Const::GetCurrentState

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 967 · function

```
const STATE & UE::Mutable::Private::Visitor_TopDown_Unique_Const::GetCurrentState() const
```

Возвращает результат индексирования States значением CurrentState. Проверка допустимости индекса внутри оператора [] зависит от типа States.

Границы Ctags · строки 967–970

```
969 Возвращает States[CurrentState]
```

<a id="sym-529121"></a>

## UE::Mutable::Private::Visitor_TopDown_Unique_Const::GetDefaultState

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 973 · function

```
STATE UE::Mutable::Private::Visitor_TopDown_Unique_Const::GetDefaultState() const
```

Возвращает результат индексирования States значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа States.

AST · строки 973–976

```
975 Возвращает States[0]
```

<a id="sym-529122"></a>

## UE::Mutable::Private::Visitor_TopDown_Unique_Const::RecurseWithState

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 979 · function

```
void UE::Mutable::Private::Visitor_TopDown_Unique_Const::RecurseWithState(const Ptr<ASTOp> & InAt,const STATE & NewState)
```

AST · строки 979–992

```
981 Если (InAt)
983   Объявляет — int32 Index = States.Find(NewState);
984   Если (Index==INDEX_NONE)
986     Вызывает States.Add(NewState)
988   Объявляет — int32 StateIndex = States.Find(NewState);
990   Вызывает Pending.Add( FPending(InAt,StateIndex) )
```

<a id="sym-529123"></a>

## UE::Mutable::Private::Visitor_TopDown_Unique_Const::RecurseWithCurrentState

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 995 · function

```
void UE::Mutable::Private::Visitor_TopDown_Unique_Const::RecurseWithCurrentState(const Ptr<ASTOp> & InAt)
```

AST · строки 995–1001

```
997 Если (InAt)
999   Вызывает Pending.Emplace(InAt, CurrentState )
```

<a id="sym-529124"></a>

## UE::Mutable::Private::Visitor_TopDown_Unique_Const::SetCurrentState

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 1004 · function

```
void UE::Mutable::Private::Visitor_TopDown_Unique_Const::SetCurrentState(const STATE & NewState)
```

AST · строки 1004–1012

```
1006 Объявляет — int32 Index = States.Find(NewState);
1007 Если (Index == INDEX_NONE)
1009   Вызывает States.Add(NewState)
1011 Записывает в CurrentState значение States.Find(NewState)
```

<a id="sym-529125"></a>

## UE::Mutable::Private::Visitor_TopDown_Unique_Const::~Visitor_TopDown_Unique_Const

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 1017 · prototype

```
UE::Mutable::Private::Visitor_TopDown_Unique_Const::~Visitor_TopDown_Unique_Const()
```

Явное объявление · строки 1017–1017

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529126"></a>

## UE::Mutable::Private::Visitor_TopDown_Unique_Const::Traverse

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 1020 · function

```
void UE::Mutable::Private::Visitor_TopDown_Unique_Const::Traverse(const ASTOpList & Roots,const STATE & InitialState)
```

AST · строки 1020–1073

```
1022 Вызывает Pending.Empty()
1023 Вызывает States.Empty()
1024 Вызывает States.Add(InitialState)
1025 Записывает в CurrentState значение 0
1027 Перебор — for( const Ptr<ASTOp>& Root: Roots)
1029   Если (Root)
1031     Вызывает Pending.Add(FPending(Root,CurrentState) )
1035 Цикл с условием — while (Pending.Num())
1037   Объявляет — FPending Item = Pending.Pop();
1039   Объявляет — TArray<int32> Found;
1040   Вызывает Traversed.MultiFind(Item.At, Found)
1041   Объявляет — bool bVisitedInThisState = false;
1042   Перебор — for (int32 Value: Found)
1044     Если (Value==Item.StateIndex)
1046       Записывает в bVisitedInThisState значение true
1047       Выходит из ближайшего цикла или switch — break;
1052   Если (!bVisitedInThisState)
1054     Вызывает Traversed.Add( Item.At, Item.StateIndex)
1057     Записывает в CurrentState значение Item.StateIndex
1058     Объявляет — bool bRecurse = Visit(Item.At);
1061     Если (bRecurse)
1063       Вызывает Item.At->ForEachChild([&]( ASTChild& c ) { if (c) { Pending.Add( FPending(c.child(), CurrentState) ); } })
```

<a id="sym-529127"></a>

## UE::Mutable::Private::Visitor_TopDown_Unique_Const::Traverse::__anon09881e080802

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 1064 · function

```
UE::Mutable::Private::Visitor_TopDown_Unique_Const::Traverse::__anon09881e080802( ASTChild& c )
```

Лямбда AST · строки 1064–1069

```
1063 Захват лямбды — [&]
1065 Если (c)
1067   Вызывает Pending.Add( FPending(c.child(), CurrentState) )
```

<a id="sym-529128"></a>

## UE::Mutable::Private::Visitor_TopDown_Unique_Cloning::~Visitor_TopDown_Unique_Cloning

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 1087 · prototype

```
UE::Mutable::Private::Visitor_TopDown_Unique_Cloning::~Visitor_TopDown_Unique_Cloning()
```

Явное объявление · строки 1087–1087

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529129"></a>

## UE::Mutable::Private::Visitor_TopDown_Unique_Cloning::Visit

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 1092 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::Visitor_TopDown_Unique_Cloning::Visit(Ptr<ASTOp> at,bool & processChildren)
```

Явное объявление · строки 1092–1092

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-529130"></a>

## UE::Mutable::Private::Visitor_TopDown_Unique_Cloning::Traverse

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 1095 · prototype

```
void UE::Mutable::Private::Visitor_TopDown_Unique_Cloning::Traverse(Ptr<ASTOp> & root)
```

[Разбор связанной реализации](symbols-0530.md#sym-529738)

<a id="sym-529131"></a>

## UE::Mutable::Private::Visitor_TopDown_Unique_Cloning::GetOldToNew

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 1106 · function

```
Ptr<ASTOp> UE::Mutable::Private::Visitor_TopDown_Unique_Cloning::GetOldToNew(const Ptr<ASTOp> & Old) const
```

AST · строки 1106–1123

```
1108 Объявляет — Ptr<ASTOp> n;
1109 Объявляет — const Ptr<ASTOp>* it = OldToNew.Find(Old);
1110 Если (it)
1112   Записывает в n значение *it
1115 Записывает в it значение OldToNew.Find(n)
1116 Цикл с условием — while (it && it->get()!=nullptr && *it!=n)
1118   Записывает в n значение *it
1119   Записывает в it значение OldToNew.Find(n)
1122 Возвращает n
```

<a id="sym-529132"></a>

## UE::Mutable::Private::Visitor_TopDown_Unique_Cloning::Process

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 1126 · prototype

```
void UE::Mutable::Private::Visitor_TopDown_Unique_Cloning::Process()
```

[Разбор связанной реализации](symbols-0530.md#sym-529739)

Комментарий исходника

```
! Process all the Pending operations and visit all children if necessary
```

<a id="sym-529133"></a>

## UE::Mutable::Private::ASTChild::AddParent

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 1131 · function

```
void UE::Mutable::Private::ASTChild::AddParent()
```

AST · строки 1131–1136

```
1133 Объявляет — UE::TScopeLock Lock(Child->ParentsMutex);
1134 Записывает в ParentIndexInChild значение Child->Parents.Num()
1135 Вызывает Child->Parents.Add(Parent)
```

<a id="sym-529134"></a>

## UE::Mutable::Private::ASTChild::ClearParent

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 1139 · function

```
void UE::Mutable::Private::ASTChild::ClearParent()
```

AST · строки 1139–1147

```
1141 Объявляет — UE::TScopeLock Lock(Child->ParentsMutex);
1143 Вызывает check( ParentIndexInChild<Child->Parents.Num() )
1146 Записывает в Child->Parents[ParentIndexInChild] значение nullptr
```

<a id="sym-529135"></a>

## UE::Mutable::Private::FUniqueOpPool::FKeyFuncs::GetSetKey

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 1157 · function

```
KeyInitType UE::Mutable::Private::FUniqueOpPool::FKeyFuncs::GetSetKey(ElementInitType Element)
```

AST · строки 1157–1157

```
1157 Возвращает Element
```

<a id="sym-529136"></a>

## UE::Mutable::Private::FUniqueOpPool::FKeyFuncs::Matches

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 1158 · function

```
bool UE::Mutable::Private::FUniqueOpPool::FKeyFuncs::Matches(const Ptr<ASTOp> & lhs,const Ptr<ASTOp> & rhs)
```

AST · строки 1158–1158

```
1158 Возвращает lhs==rhs || *lhs == *rhs
```

<a id="sym-529137"></a>

## UE::Mutable::Private::FUniqueOpPool::FKeyFuncs::GetKeyHash

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 1159 · function

```
uint32 UE::Mutable::Private::FUniqueOpPool::FKeyFuncs::GetKeyHash(const Ptr<ASTOp> & Key)
```

Возвращает результат Key->Hash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1159–1159

```
1159 Возвращает Key->Hash()
```

<a id="sym-529138"></a>

## UE::Mutable::Private::FUniqueOpPool::Add

Plugins/Mutable/Source/MutableTools/Internal/MuT/AST.h, строка 1169 · function

```
Ptr<ASTOp> UE::Mutable::Private::FUniqueOpPool::Add(const Ptr<ASTOp> & Op)
```

AST · строки 1169–1183

```
1171 Если (bDisabled)
1173   Возвращает Op
1176 Если (!Op)
1178   Возвращает nullptr
1181 Объявляет — TSet<Ptr<ASTOp>, FKeyFuncs>& Container = Visited[(int32)Op->GetOpType()];
1182 Возвращает Container.FindOrAdd(Op)
```

<a id="sym-529139"></a>

## UE::Mutable::Private::CompilerOptions::CompilerOptions

Plugins/Mutable/Source/MutableTools/Internal/MuT/Compiler.h, строка 47 · prototype

```
UE_API UE::Mutable::Private::CompilerOptions::CompilerOptions()
```

[Разбор связанной реализации](symbols-0533.md#sym-532535)

Комментарий исходника

```
! Create new settings with the default values as explained in each method below.
```

<a id="sym-529140"></a>

## UE::Mutable::Private::CompilerOptions::SetLogEnabled

Plugins/Mutable/Source/MutableTools/Internal/MuT/Compiler.h, строка 50 · prototype

```
UE_API void UE::Mutable::Private::CompilerOptions::SetLogEnabled(bool bEnabled)
```

[Разбор связанной реализации](symbols-0533.md#sym-532538)

Комментарий исходника

```
!
```

<a id="sym-529141"></a>

## UE::Mutable::Private::CompilerOptions::SetOptimisationEnabled

Plugins/Mutable/Source/MutableTools/Internal/MuT/Compiler.h, строка 53 · prototype

```
UE_API void UE::Mutable::Private::CompilerOptions::SetOptimisationEnabled(bool bEnabled)
```

[Разбор связанной реализации](symbols-0533.md#sym-532539)

Комментарий исходника

```
!
```

<a id="sym-529142"></a>

## UE::Mutable::Private::CompilerOptions::SetConstReductionEnabled

Plugins/Mutable/Source/MutableTools/Internal/MuT/Compiler.h, строка 56 · prototype

```
UE_API void UE::Mutable::Private::CompilerOptions::SetConstReductionEnabled(bool bEnabled)
```

[Разбор связанной реализации](symbols-0533.md#sym-532540)

Комментарий исходника

```
!
```

<a id="sym-529143"></a>

## UE::Mutable::Private::CompilerOptions::SetOptimisationMaxIteration

Plugins/Mutable/Source/MutableTools/Internal/MuT/Compiler.h, строка 59 · prototype

```
UE_API void UE::Mutable::Private::CompilerOptions::SetOptimisationMaxIteration(int32 MaxIterations)
```

[Разбор связанной реализации](symbols-0533.md#sym-532541)

Комментарий исходника

```
!
```

<a id="sym-529144"></a>

## UE::Mutable::Private::CompilerOptions::SetIgnoreStates

Plugins/Mutable/Source/MutableTools/Internal/MuT/Compiler.h, строка 62 · prototype

```
UE_API void UE::Mutable::Private::CompilerOptions::SetIgnoreStates(bool bIgnore)
```

[Разбор связанной реализации](symbols-0533.md#sym-532542)

Комментарий исходника

```
!
```

<a id="sym-529145"></a>

## UE::Mutable::Private::CompilerOptions::SetImageCompressionQuality

Plugins/Mutable/Source/MutableTools/Internal/MuT/Compiler.h, строка 66 · prototype

```
UE_API void UE::Mutable::Private::CompilerOptions::SetImageCompressionQuality(int32 Quality)
```

[Разбор связанной реализации](symbols-0533.md#sym-532543)

Комментарий исходника

```
! Set the quality for the image compression algorithms. The level value is used internally
! with FSystem::SetImagecompressionQuality
```

<a id="sym-529146"></a>

## UE::Mutable::Private::CompilerOptions::SetDataPackingStrategy

Plugins/Mutable/Source/MutableTools/Internal/MuT/Compiler.h, строка 69 · prototype

```
UE_API void UE::Mutable::Private::CompilerOptions::SetDataPackingStrategy(int32 MinTextureResidentMipCount,uint64 EmbeddedDataBytesLimit)
```

[Разбор связанной реализации](symbols-0533.md#sym-532544)

Комментарий исходника

```
!
```

<a id="sym-529147"></a>

## UE::Mutable::Private::CompilerOptions::SetEnableProgressiveImages

Plugins/Mutable/Source/MutableTools/Internal/MuT/Compiler.h, строка 72 · prototype

```
UE_API void UE::Mutable::Private::CompilerOptions::SetEnableProgressiveImages(bool bEnabled)
```

[Разбор связанной реализации](symbols-0533.md#sym-532545)

Комментарий исходника

```
If enabled it will make sure that the object is compile to generate smaller mips of the images.
```

<a id="sym-529148"></a>

## UE::Mutable::Private::CompilerOptions::SetImagePixelFormatOverride

Plugins/Mutable/Source/MutableTools/Internal/MuT/Compiler.h, строка 75 · prototype

```
UE_API void UE::Mutable::Private::CompilerOptions::SetImagePixelFormatOverride(const FImageOperator::FImagePixelFormatFunc &)
```

[Разбор связанной реализации](symbols-0533.md#sym-532546)

Комментарий исходника

```
Set an optional pixel conversion function that will be called before any pixel format conversion.
```

<a id="sym-529149"></a>

## UE::Mutable::Private::CompilerOptions::SetReferencedResourceCallback

Plugins/Mutable/Source/MutableTools/Internal/MuT/Compiler.h, строка 78 · prototype

```
UE_API void UE::Mutable::Private::CompilerOptions::SetReferencedResourceCallback(const FReferencedImageResourceFunc &,const FReferencedMeshResourceFunc &)
```

[Разбор связанной реализации](symbols-0533.md#sym-532547)

<a id="sym-529150"></a>

## UE::Mutable::Private::CompilerOptions::SetDisableMaterialGeneration

Plugins/Mutable/Source/MutableTools/Internal/MuT/Compiler.h, строка 80 · prototype

```
UE_API void UE::Mutable::Private::CompilerOptions::SetDisableMaterialGeneration(bool bDisabled)
```

[Разбор связанной реализации](symbols-0533.md#sym-532548)

<a id="sym-529151"></a>

## UE::Mutable::Private::CompilerOptions::GetTextureLayoutStrategyName

Plugins/Mutable/Source/MutableTools/Internal/MuT/Compiler.h, строка 96 · prototype

```
UE_API const char * UE::Mutable::Private::CompilerOptions::GetTextureLayoutStrategyName(TextureLayoutStrategy s)
```

Комментарий исходника

```
!
```

<a id="sym-529152"></a>

## UE::Mutable::Private::CompilerOptions::GetPrivate

Plugins/Mutable/Source/MutableTools/Internal/MuT/Compiler.h, строка 102 · prototype

```
UE_API Private * UE::Mutable::Private::CompilerOptions::GetPrivate() const
```

[Разбор связанной реализации](symbols-0533.md#sym-532537)

<a id="sym-529153"></a>

## UE::Mutable::Private::CompilerOptions::CompilerOptions

Plugins/Mutable/Source/MutableTools/Internal/MuT/Compiler.h, строка 104 · prototype

```
UE::Mutable::Private::CompilerOptions::CompilerOptions(const CompilerOptions &)
```

Явное объявление · строки 104–104

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-529154"></a>

## UE::Mutable::Private::CompilerOptions::CompilerOptions

Plugins/Mutable/Source/MutableTools/Internal/MuT/Compiler.h, строка 105 · prototype

```
UE::Mutable::Private::CompilerOptions::CompilerOptions(CompilerOptions &&)
```

Явное объявление · строки 105–105

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-529155"></a>

## UE::Mutable::Private::CompilerOptions::operator =

Plugins/Mutable/Source/MutableTools/Internal/MuT/Compiler.h, строка 106 · prototype

```
CompilerOptions & UE::Mutable::Private::CompilerOptions::operator =(const CompilerOptions &)
```

Явное объявление · строки 106–106

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-529156"></a>

## UE::Mutable::Private::CompilerOptions::operator =

Plugins/Mutable/Source/MutableTools/Internal/MuT/Compiler.h, строка 107 · prototype

```
CompilerOptions & UE::Mutable::Private::CompilerOptions::operator =(CompilerOptions &&)
```

Явное объявление · строки 107–107

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-529157"></a>

## UE::Mutable::Private::CompilerOptions::~CompilerOptions

Plugins/Mutable/Source/MutableTools/Internal/MuT/Compiler.h, строка 112 · prototype

```
UE_API UE::Mutable::Private::CompilerOptions::~CompilerOptions()
```

[Разбор связанной реализации](symbols-0533.md#sym-532536)

Комментарий исходника

```
Forbidden. Manage with the Ptr<> template.
```

<a id="sym-529158"></a>

## UE::Mutable::Private::Compiler::Compiler

Plugins/Mutable/Source/MutableTools/Internal/MuT/Compiler.h, строка 149 · prototype

```
UE_API UE::Mutable::Private::Compiler::Compiler(Ptr<CompilerOptions> Options,TFunction<void ()> & InWaitCallback)
```

[Разбор связанной реализации](symbols-0533.md#sym-532549)

<a id="sym-529159"></a>

## UE::Mutable::Private::Compiler::Compile

Plugins/Mutable/Source/MutableTools/Internal/MuT/Compiler.h, строка 152 · prototype

```
UE_API TSharedPtr<FModel> UE::Mutable::Private::Compiler::Compile(const Ptr<Node> & pNode,TMap<FOperation::ADDRESS,FInstancedStruct> & ExternalOperations)
```

[Разбор связанной реализации](symbols-0533.md#sym-532553)

Комментарий исходника

```
! Compile the expression into a run-time model.
```

<a id="sym-529160"></a>

## UE::Mutable::Private::Compiler::GetLog

Plugins/Mutable/Source/MutableTools/Internal/MuT/Compiler.h, строка 155 · prototype

```
UE_API TSharedPtr<FErrorLog> UE::Mutable::Private::Compiler::GetLog() const
```

[Разбор связанной реализации](symbols-0533.md#sym-532555)

Комментарий исходника

```
! Return the log of messages of all the compile operations executed so far.
```

<a id="sym-529161"></a>

## UE::Mutable::Private::Compiler::~Compiler

Plugins/Mutable/Source/MutableTools/Internal/MuT/Compiler.h, строка 160 · prototype

```
UE_API UE::Mutable::Private::Compiler::~Compiler()
```

[Разбор связанной реализации](symbols-0533.md#sym-532550)

Комментарий исходника

```
Forbidden. Manage with the Ptr<> template.
```

<a id="sym-529162"></a>

## UE::Mutable::Private::FErrorLog::GetMessageCount

Plugins/Mutable/Source/MutableTools/Internal/MuT/ErrorLog.h, строка 76 · prototype

```
UE_API int32 UE::Mutable::Private::FErrorLog::GetMessageCount() const
```

[Разбор связанной реализации](symbols-0533.md#sym-532570)

Комментарий исходника

```
! Get the number of messages.
! If a message type is provided, return the number of that type of message only.
```

<a id="sym-529163"></a>

## UE::Mutable::Private::FErrorLog::GetMessageText

Plugins/Mutable/Source/MutableTools/Internal/MuT/ErrorLog.h, строка 80 · prototype

```
UE_API const FString & UE::Mutable::Private::FErrorLog::GetMessageText(int32 index) const
```

[Разбор связанной реализации](symbols-0533.md#sym-532571)

Комментарий исходника

```
! Get the text of a message.
! \param index index of the message from 0 to GetMessageCount()-1
```

<a id="sym-529164"></a>

## UE::Mutable::Private::FErrorLog::GetMessageContexts

Plugins/Mutable/Source/MutableTools/Internal/MuT/ErrorLog.h, строка 84 · prototype

```
UE_API const TArray<const void *,TInlineAllocator<4>> * UE::Mutable::Private::FErrorLog::GetMessageContexts(int32 Index) const
```

[Разбор связанной реализации](symbols-0533.md#sym-532572)

Комментарий исходника

```
! Get the opaque contexts of a message.
! \param Index index of the message from 0 to GetMessageCount()-1
```

<a id="sym-529165"></a>

## UE::Mutable::Private::FErrorLog::GetMessageType

Plugins/Mutable/Source/MutableTools/Internal/MuT/ErrorLog.h, строка 87 · prototype

```
UE_API ErrorLogMessageType UE::Mutable::Private::FErrorLog::GetMessageType(int32 index) const
```

[Разбор связанной реализации](symbols-0533.md#sym-532573)

Комментарий исходника

```
!
```

<a id="sym-529166"></a>

## UE::Mutable::Private::FErrorLog::GetMessageSpamBin

Plugins/Mutable/Source/MutableTools/Internal/MuT/ErrorLog.h, строка 90 · prototype

```
UE_API ErrorLogMessageSpamBin UE::Mutable::Private::FErrorLog::GetMessageSpamBin(int32 index) const
```

[Разбор связанной реализации](symbols-0533.md#sym-532574)

Комментарий исходника

```
!
```

<a id="sym-529167"></a>

## UE::Mutable::Private::FErrorLog::GetMessageAttachedData

Plugins/Mutable/Source/MutableTools/Internal/MuT/ErrorLog.h, строка 94 · prototype

```
UE_API ErrorLogMessageAttachedDataView UE::Mutable::Private::FErrorLog::GetMessageAttachedData(int32 index) const
```

[Разбор связанной реализации](symbols-0533.md#sym-532575)

Комментарий исходника

```
! Get the attached data of a message.
! \param index index of message data from 0 to GetMessageCount(ELMT_NONE)-1
```

<a id="sym-529168"></a>

## UE::Mutable::Private::FErrorLog::Log

Plugins/Mutable/Source/MutableTools/Internal/MuT/ErrorLog.h, строка 97 · prototype

```
UE_API void UE::Mutable::Private::FErrorLog::Log() const
```

[Разбор связанной реализации](symbols-0533.md#sym-532580)

Комментарий исходника

```
!
```

<a id="sym-529169"></a>

## UE::Mutable::Private::FErrorLog::Merge

Plugins/Mutable/Source/MutableTools/Internal/MuT/ErrorLog.h, строка 100 · prototype

```
UE_API void UE::Mutable::Private::FErrorLog::Merge(const FErrorLog * Other)
```

[Разбор связанной реализации](symbols-0533.md#sym-532581)

Комментарий исходника

```
!
```

<a id="sym-529170"></a>

## UE::Mutable::Private::FErrorLog::Add

Plugins/Mutable/Source/MutableTools/Internal/MuT/ErrorLog.h, строка 103 · prototype

```
UE_API void UE::Mutable::Private::FErrorLog::Add(const FString & Message,ErrorLogMessageType Type,const void * Context,ErrorLogMessageSpamBin SpamBin=ELMSB_ALL)
```

[Разбор связанной реализации](symbols-0533.md#sym-532576)

Комментарий исходника

```
!
```

<a id="sym-529171"></a>

## UE::Mutable::Private::FErrorLog::Add

Plugins/Mutable/Source/MutableTools/Internal/MuT/ErrorLog.h, строка 104 · prototype

```
UE_API void UE::Mutable::Private::FErrorLog::Add(const FString & Message,ErrorLogMessageType Type,const void * Context,const void * Context2,ErrorLogMessageSpamBin SpamBin=ELMSB_ALL)
```

[Разбор связанной реализации](symbols-0533.md#sym-532577)

<a id="sym-529172"></a>

## UE::Mutable::Private::FErrorLog::Add

Plugins/Mutable/Source/MutableTools/Internal/MuT/ErrorLog.h, строка 105 · prototype

```
UE_API void UE::Mutable::Private::FErrorLog::Add(const FString & Message,ErrorLogMessageType Type,TArray<const void *,TInlineAllocator<4>> & Contexts,ErrorLogMessageSpamBin SpamBin=ELMSB_ALL)
```

[Разбор связанной реализации](symbols-0533.md#sym-532578)

<a id="sym-529173"></a>

## UE::Mutable::Private::FErrorLog::Add

Plugins/Mutable/Source/MutableTools/Internal/MuT/ErrorLog.h, строка 108 · prototype

```
UE_API void UE::Mutable::Private::FErrorLog::Add(const FString & Message,const ErrorLogMessageAttachedDataView & Data,ErrorLogMessageType Type,const void * Context,ErrorLogMessageSpamBin SpamBin=ELMSB_ALL)
```

[Разбор связанной реализации](symbols-0533.md#sym-532579)

Комментарий исходника

```
!
```

<a id="sym-529174"></a>

## UE::Mutable::Private::FLODInfo::operator ==

Plugins/Mutable/Source/MutableTools/Internal/MuT/LODInfo.h, строка 20 · prototype

```
bool UE::Mutable::Private::FLODInfo::operator ==(const FLODInfo & Other) const
```

Явное объявление · строки 20–20

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-529175"></a>

## UE::Mutable::Private::GetTypeHash

Plugins/Mutable/Source/MutableTools/Internal/MuT/LODInfo.h, строка 24 · prototype

```
uint32 UE::Mutable::Private::GetTypeHash(const FLODInfo & Key)
```

[Разбор связанной реализации](symbols-0533.md#sym-532583)

<a id="sym-529176"></a>

## FMutableToolsModule::StartupModule

Plugins/Mutable/Source/MutableTools/Internal/MuT/MutableToolsModule.h, строка 11 · function

```
void FMutableToolsModule::StartupModule()
```

Границы Ctags · строки 11–11

```
11 Пустое тело функции.
```

<a id="sym-529177"></a>

## FMutableToolsModule::ShutdownModule

Plugins/Mutable/Source/MutableTools/Internal/MuT/MutableToolsModule.h, строка 12 · function

```
void FMutableToolsModule::ShutdownModule()
```

Границы Ctags · строки 12–12

```
12 Пустое тело функции.
```

<a id="sym-529178"></a>

## UE::Mutable::Private::Node::FNodeType::FNodeType

Plugins/Mutable/Source/MutableTools/Internal/MuT/Node.h, строка 217 · prototype

```
UE::Mutable::Private::Node::FNodeType::FNodeType()
```

Реализация для этой записи пока не установлена.

<a id="sym-529179"></a>

## UE::Mutable::Private::Node::FNodeType::FNodeType

Plugins/Mutable/Source/MutableTools/Internal/MuT/Node.h, строка 218 · prototype

```
UE::Mutable::Private::Node::FNodeType::FNodeType(Node::EType,const FNodeType * Parent)
```

Реализация для этой записи пока не установлена.

<a id="sym-529180"></a>

## UE::Mutable::Private::Node::FNodeType::IsA

Plugins/Mutable/Source/MutableTools/Internal/MuT/Node.h, строка 223 · function

```
bool UE::Mutable::Private::Node::FNodeType::IsA(const FNodeType * CandidateType) const
```

AST · строки 223–236

```
225 Если (CandidateType == this)
227   Возвращает true
230 Если (Parent)
232   Возвращает Parent->IsA(CandidateType)
235 Возвращает false
```

<a id="sym-529181"></a>

## UE::Mutable::Private::Node::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/Node.h, строка 245 · function

```
const FNodeType * UE::Mutable::Private::Node::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 245–245

```
245 Возвращает &StaticType
```

<a id="sym-529182"></a>

## UE::Mutable::Private::Node::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/Node.h, строка 246 · function

```
const FNodeType * UE::Mutable::Private::Node::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 246–246

```
246 Возвращает &StaticType
```

<a id="sym-529183"></a>

## UE::Mutable::Private::Node::SetMessageContext

Plugins/Mutable/Source/MutableTools/Internal/MuT/Node.h, строка 249 · prototype

```
UE_API void UE::Mutable::Private::Node::SetMessageContext(const void * context)
```

[Разбор связанной реализации](symbols-0533.md#sym-532587)

Комментарий исходника

```
Set the opaque context returned in messages in the compiler log.
```

<a id="sym-529184"></a>

## UE::Mutable::Private::Node::GetMessageContext

Plugins/Mutable/Source/MutableTools/Internal/MuT/Node.h, строка 250 · prototype

```
UE_API const void * UE::Mutable::Private::Node::GetMessageContext() const
```

[Разбор связанной реализации](symbols-0533.md#sym-532588)

<a id="sym-529185"></a>

## UE::Mutable::Private::Node::~Node

Plugins/Mutable/Source/MutableTools/Internal/MuT/Node.h, строка 259 · prototype

```
UE::Mutable::Private::Node::~Node()
```

Явное объявление · строки 259–259

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529186"></a>

## UE::Mutable::Private::NodeBool::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeBool.h, строка 23 · function

```
const FNodeType * UE::Mutable::Private::NodeBool::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 23–23

```
23 Возвращает &StaticType
```

<a id="sym-529187"></a>

## UE::Mutable::Private::NodeBool::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeBool.h, строка 24 · function

```
const FNodeType * UE::Mutable::Private::NodeBool::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 24–24

```
24 Возвращает &StaticType
```

<a id="sym-529188"></a>

## UE::Mutable::Private::NodeBool::~NodeBool

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeBool.h, строка 29 · prototype

```
UE::Mutable::Private::NodeBool::~NodeBool()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529189"></a>

## UE::Mutable::Private::NodeBoolConstant::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeBool.h, строка 48 · function

```
const FNodeType * UE::Mutable::Private::NodeBoolConstant::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 48–48

```
48 Возвращает &StaticType
```

<a id="sym-529190"></a>

## UE::Mutable::Private::NodeBoolConstant::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeBool.h, строка 49 · function

```
const FNodeType * UE::Mutable::Private::NodeBoolConstant::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 49–49

```
49 Возвращает &StaticType
```

<a id="sym-529191"></a>

## UE::Mutable::Private::NodeBoolConstant::~NodeBoolConstant

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeBool.h, строка 54 · prototype

```
UE::Mutable::Private::NodeBoolConstant::~NodeBoolConstant()
```

Явное объявление · строки 54–54

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529192"></a>

## UE::Mutable::Private::NodeBoolParameter::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeBool.h, строка 77 · function

```
const FNodeType * UE::Mutable::Private::NodeBoolParameter::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 77–77

```
77 Возвращает &StaticType
```

<a id="sym-529193"></a>

## UE::Mutable::Private::NodeBoolParameter::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeBool.h, строка 78 · function

```
const FNodeType * UE::Mutable::Private::NodeBoolParameter::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 78–78

```
78 Возвращает &StaticType
```

<a id="sym-529194"></a>

## UE::Mutable::Private::NodeBoolParameter::~NodeBoolParameter

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeBool.h, строка 83 · prototype

```
UE::Mutable::Private::NodeBoolParameter::~NodeBoolParameter()
```

Явное объявление · строки 83–83

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529195"></a>

## UE::Mutable::Private::NodeBoolNot::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeBool.h, строка 102 · function

```
const FNodeType * UE::Mutable::Private::NodeBoolNot::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 102–102

```
102 Возвращает &StaticType
```

<a id="sym-529196"></a>

## UE::Mutable::Private::NodeBoolNot::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeBool.h, строка 103 · function

```
const FNodeType * UE::Mutable::Private::NodeBoolNot::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 103–103

```
103 Возвращает &StaticType
```

<a id="sym-529197"></a>

## UE::Mutable::Private::NodeBoolNot::~NodeBoolNot

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeBool.h, строка 108 · prototype

```
UE::Mutable::Private::NodeBoolNot::~NodeBoolNot()
```

Явное объявление · строки 108–108

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529198"></a>

## UE::Mutable::Private::NodeBoolAnd::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeBool.h, строка 128 · function

```
const FNodeType * UE::Mutable::Private::NodeBoolAnd::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 128–128

```
128 Возвращает &StaticType
```

<a id="sym-529199"></a>

## UE::Mutable::Private::NodeBoolAnd::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeBool.h, строка 129 · function

```
const FNodeType * UE::Mutable::Private::NodeBoolAnd::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 129–129

```
129 Возвращает &StaticType
```

<a id="sym-529200"></a>

## UE::Mutable::Private::NodeBoolAnd::~NodeBoolAnd

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeBool.h, строка 134 · prototype

```
UE::Mutable::Private::NodeBoolAnd::~NodeBoolAnd()
```

Явное объявление · строки 134–134

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529201"></a>

## UE::Mutable::Private::NodeColor::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeColor.h, строка 23 · function

```
const FNodeType * UE::Mutable::Private::NodeColor::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 23–23

```
23 Возвращает &StaticType
```

<a id="sym-529202"></a>

## UE::Mutable::Private::NodeColor::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeColor.h, строка 24 · function

```
const FNodeType * UE::Mutable::Private::NodeColor::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 24–24

```
24 Возвращает &StaticType
```

<a id="sym-529203"></a>

## UE::Mutable::Private::NodeColor::~NodeColor

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeColor.h, строка 29 · prototype

```
UE::Mutable::Private::NodeColor::~NodeColor()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529204"></a>

## UE::Mutable::Private::NodeColorArithmeticOperation::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeColorArithmeticOperation.h, строка 37 · function

```
const FNodeType * UE::Mutable::Private::NodeColorArithmeticOperation::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 37–37

```
37 Возвращает &StaticType
```

<a id="sym-529205"></a>

## UE::Mutable::Private::NodeColorArithmeticOperation::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeColorArithmeticOperation.h, строка 38 · function

```
const FNodeType * UE::Mutable::Private::NodeColorArithmeticOperation::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 38–38

```
38 Возвращает &StaticType
```

<a id="sym-529206"></a>

## UE::Mutable::Private::NodeColorArithmeticOperation::~NodeColorArithmeticOperation

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeColorArithmeticOperation.h, строка 43 · prototype

```
UE::Mutable::Private::NodeColorArithmeticOperation::~NodeColorArithmeticOperation()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529207"></a>

## UE::Mutable::Private::NodeColorConstant::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeColorConstant.h, строка 28 · function

```
const FNodeType * UE::Mutable::Private::NodeColorConstant::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 28–28

```
28 Возвращает &StaticType
```

<a id="sym-529208"></a>

## UE::Mutable::Private::NodeColorConstant::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeColorConstant.h, строка 29 · function

```
const FNodeType * UE::Mutable::Private::NodeColorConstant::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 29–29

```
29 Возвращает &StaticType
```

<a id="sym-529209"></a>

## UE::Mutable::Private::NodeColorConstant::~NodeColorConstant

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeColorConstant.h, строка 34 · prototype

```
UE::Mutable::Private::NodeColorConstant::~NodeColorConstant()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529210"></a>

## UE::Mutable::Private::NodeColorExternal::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeColorExternal.h, строка 18 · function

```
const FNodeType * UE::Mutable::Private::NodeColorExternal::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 18–18

```
18 Возвращает &StaticType
```

<a id="sym-529211"></a>

## UE::Mutable::Private::NodeColorExternal::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeColorExternal.h, строка 19 · function

```
const FNodeType * UE::Mutable::Private::NodeColorExternal::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 19–19

```
19 Возвращает &StaticType
```

<a id="sym-529212"></a>

## UE::Mutable::Private::NodeColorExternal::~NodeColorExternal

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeColorExternal.h, строка 23 · prototype

```
UE::Mutable::Private::NodeColorExternal::~NodeColorExternal()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529213"></a>

## UE::Mutable::Private::NodeColorFromScalars::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeColorFromScalars.h, строка 31 · function

```
const FNodeType * UE::Mutable::Private::NodeColorFromScalars::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 31–31

```
31 Возвращает &StaticType
```

<a id="sym-529214"></a>

## UE::Mutable::Private::NodeColorFromScalars::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeColorFromScalars.h, строка 32 · function

```
const FNodeType * UE::Mutable::Private::NodeColorFromScalars::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 32–32

```
32 Возвращает &StaticType
```

<a id="sym-529215"></a>

## UE::Mutable::Private::NodeColorFromScalars::~NodeColorFromScalars

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeColorFromScalars.h, строка 37 · prototype

```
UE::Mutable::Private::NodeColorFromScalars::~NodeColorFromScalars()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529216"></a>

## UE::Mutable::Private::NodeColorMaterialBreak::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeColorMaterialBreak.h, строка 26 · function

```
const FNodeType * UE::Mutable::Private::NodeColorMaterialBreak::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 26–26

```
26 Возвращает &StaticType
```

<a id="sym-529217"></a>

## UE::Mutable::Private::NodeColorMaterialBreak::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeColorMaterialBreak.h, строка 27 · function

```
const FNodeType * UE::Mutable::Private::NodeColorMaterialBreak::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 27–27

```
27 Возвращает &StaticType
```

<a id="sym-529218"></a>

## UE::Mutable::Private::NodeColorMaterialBreak::~NodeColorMaterialBreak

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeColorMaterialBreak.h, строка 32 · prototype

```
UE::Mutable::Private::NodeColorMaterialBreak::~NodeColorMaterialBreak()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529219"></a>

## UE::Mutable::Private::NodeColorParameter::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeColorParameter.h, строка 33 · function

```
const FNodeType * UE::Mutable::Private::NodeColorParameter::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 33–33

```
33 Возвращает &StaticType
```

<a id="sym-529220"></a>

## UE::Mutable::Private::NodeColorParameter::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeColorParameter.h, строка 34 · function

```
const FNodeType * UE::Mutable::Private::NodeColorParameter::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 34–34

```
34 Возвращает &StaticType
```

<a id="sym-529221"></a>

## UE::Mutable::Private::NodeColorParameter::~NodeColorParameter

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeColorParameter.h, строка 39 · prototype

```
UE::Mutable::Private::NodeColorParameter::~NodeColorParameter()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529222"></a>

## UE::Mutable::Private::NodeColorSampleImage::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeColorSampleImage.h, строка 31 · function

```
const FNodeType * UE::Mutable::Private::NodeColorSampleImage::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 31–31

```
31 Возвращает &StaticType
```

<a id="sym-529223"></a>

## UE::Mutable::Private::NodeColorSampleImage::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeColorSampleImage.h, строка 32 · function

```
const FNodeType * UE::Mutable::Private::NodeColorSampleImage::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 32–32

```
32 Возвращает &StaticType
```

<a id="sym-529224"></a>

## UE::Mutable::Private::NodeColorSampleImage::~NodeColorSampleImage

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeColorSampleImage.h, строка 37 · prototype

```
UE::Mutable::Private::NodeColorSampleImage::~NodeColorSampleImage()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529225"></a>

## UE::Mutable::Private::NodeColorSwitch::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeColorSwitch.h, строка 29 · function

```
const FNodeType * UE::Mutable::Private::NodeColorSwitch::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 29–29

```
29 Возвращает &StaticType
```

<a id="sym-529226"></a>

## UE::Mutable::Private::NodeColorSwitch::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeColorSwitch.h, строка 30 · function

```
const FNodeType * UE::Mutable::Private::NodeColorSwitch::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 30–30

```
30 Возвращает &StaticType
```

<a id="sym-529227"></a>

## UE::Mutable::Private::NodeColorSwitch::~NodeColorSwitch

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeColorSwitch.h, строка 35 · prototype

```
UE::Mutable::Private::NodeColorSwitch::~NodeColorSwitch()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529228"></a>

## UE::Mutable::Private::NodeColorTable::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeColorTable.h, строка 32 · function

```
const FNodeType * UE::Mutable::Private::NodeColorTable::GetType() const
```

Возвращает результат GetStaticType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–32

```
32 Возвращает GetStaticType()
```

<a id="sym-529229"></a>

## UE::Mutable::Private::NodeColorTable::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeColorTable.h, строка 33 · function

```
const FNodeType * UE::Mutable::Private::NodeColorTable::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 33–33

```
33 Возвращает &StaticType
```

<a id="sym-529230"></a>

## UE::Mutable::Private::NodeColorTable::~NodeColorTable

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeColorTable.h, строка 38 · prototype

```
UE::Mutable::Private::NodeColorTable::~NodeColorTable()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529231"></a>

## UE::Mutable::Private::NodeColorToSRGB::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeColorToSRGB.h, строка 27 · function

```
const FNodeType * UE::Mutable::Private::NodeColorToSRGB::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 27–27

```
27 Возвращает &StaticType
```

<a id="sym-529232"></a>

## UE::Mutable::Private::NodeColorToSRGB::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeColorToSRGB.h, строка 28 · function

```
const FNodeType * UE::Mutable::Private::NodeColorToSRGB::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 28–28

```
28 Возвращает &StaticType
```

<a id="sym-529233"></a>

## UE::Mutable::Private::NodeColorToSRGB::~NodeColorToSRGB

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeColorToSRGB.h, строка 33 · prototype

```
UE::Mutable::Private::NodeColorToSRGB::~NodeColorToSRGB()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529234"></a>

## UE::Mutable::Private::NodeColorVariation::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeColorVariation.h, строка 34 · function

```
const FNodeType * UE::Mutable::Private::NodeColorVariation::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 34–34

```
34 Возвращает &StaticType
```

<a id="sym-529235"></a>

## UE::Mutable::Private::NodeColorVariation::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeColorVariation.h, строка 35 · function

```
const FNodeType * UE::Mutable::Private::NodeColorVariation::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 35–35

```
35 Возвращает &StaticType
```

<a id="sym-529236"></a>

## UE::Mutable::Private::NodeColorVariation::~NodeColorVariation

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeColorVariation.h, строка 40 · prototype

```
UE::Mutable::Private::NodeColorVariation::~NodeColorVariation()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529237"></a>

## UE::Mutable::Private::NodeComponent::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeComponent.h, строка 22 · function

```
const FNodeType * UE::Mutable::Private::NodeComponent::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 22–22

```
22 Возвращает &StaticType
```

<a id="sym-529238"></a>

## UE::Mutable::Private::NodeComponent::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeComponent.h, строка 23 · function

```
const FNodeType * UE::Mutable::Private::NodeComponent::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 23–23

```
23 Возвращает &StaticType
```

<a id="sym-529239"></a>

## UE::Mutable::Private::NodeComponent::GetParentComponentNew

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeComponent.h, строка 29 · prototype

```
const class NodeComponentNew * UE::Mutable::Private::NodeComponent::GetParentComponentNew() const
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-529240"></a>

## UE::Mutable::Private::NodeComponent::~NodeComponent

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeComponent.h, строка 34 · prototype

```
UE::Mutable::Private::NodeComponent::~NodeComponent()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529241"></a>

## UE::Mutable::Private::NodeComponentNew::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeComponentNew.h, строка 40 · function

```
const FNodeType * UE::Mutable::Private::NodeComponentNew::GetType() const
```

Возвращает результат GetStaticType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–40

```
40 Возвращает GetStaticType()
```

<a id="sym-529242"></a>

## UE::Mutable::Private::NodeComponentNew::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeComponentNew.h, строка 41 · function

```
const FNodeType * UE::Mutable::Private::NodeComponentNew::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 41–41

```
41 Возвращает &StaticType
```

<a id="sym-529243"></a>

## UE::Mutable::Private::NodeComponentNew::GetParentComponentNew

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeComponentNew.h, строка 46 · function

```
const class NodeComponentNew * UE::Mutable::Private::NodeComponentNew::GetParentComponentNew() const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 46–46

```
46 Возвращает this
```

<a id="sym-529244"></a>

## UE::Mutable::Private::NodeComponentNew::~NodeComponentNew

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeComponentNew.h, строка 55 · prototype

```
UE::Mutable::Private::NodeComponentNew::~NodeComponentNew()
```

Явное объявление · строки 55–55

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529245"></a>

## UE::Mutable::Private::NodeComponentSwitch::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeComponentSwitch.h, строка 29 · function

```
const FNodeType * UE::Mutable::Private::NodeComponentSwitch::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 29–29

```
29 Возвращает &StaticType
```

<a id="sym-529246"></a>

## UE::Mutable::Private::NodeComponentSwitch::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeComponentSwitch.h, строка 30 · function

```
const FNodeType * UE::Mutable::Private::NodeComponentSwitch::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 30–30

```
30 Возвращает &StaticType
```

<a id="sym-529247"></a>

## UE::Mutable::Private::NodeComponentSwitch::GetParentComponentNew

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeComponentSwitch.h, строка 33 · function

```
const class NodeComponentNew * UE::Mutable::Private::NodeComponentSwitch::GetParentComponentNew() const
```

AST · строки 33–33

```
33 Вызывает check(false)
33 Возвращает nullptr
```

<a id="sym-529248"></a>

## UE::Mutable::Private::NodeComponentSwitch::~NodeComponentSwitch

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeComponentSwitch.h, строка 38 · prototype

```
UE::Mutable::Private::NodeComponentSwitch::~NodeComponentSwitch()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529249"></a>

## UE::Mutable::Private::NodeComponentVariation::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeComponentVariation.h, строка 34 · function

```
const FNodeType * UE::Mutable::Private::NodeComponentVariation::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 34–34

```
34 Возвращает &StaticType
```

<a id="sym-529250"></a>

## UE::Mutable::Private::NodeComponentVariation::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeComponentVariation.h, строка 35 · function

```
const FNodeType * UE::Mutable::Private::NodeComponentVariation::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 35–35

```
35 Возвращает &StaticType
```

<a id="sym-529251"></a>

## UE::Mutable::Private::NodeComponentVariation::GetParentComponentNew

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeComponentVariation.h, строка 38 · function

```
const class NodeComponentNew * UE::Mutable::Private::NodeComponentVariation::GetParentComponentNew() const
```

AST · строки 38–38

```
38 Вызывает check(false)
38 Возвращает nullptr
```

<a id="sym-529252"></a>

## UE::Mutable::Private::NodeComponentVariation::~NodeComponentVariation

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeComponentVariation.h, строка 43 · prototype

```
UE::Mutable::Private::NodeComponentVariation::~NodeComponentVariation()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529253"></a>

## UE::Mutable::Private::NodeExtensionData::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeExtensionData.h, строка 25 · function

```
const FNodeType * UE::Mutable::Private::NodeExtensionData::GetType() const
```

Возвращает результат GetStaticType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–25

```
25 Возвращает GetStaticType()
```

<a id="sym-529254"></a>

## UE::Mutable::Private::NodeExtensionData::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeExtensionData.h, строка 26 · function

```
const FNodeType * UE::Mutable::Private::NodeExtensionData::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 26–26

```
26 Возвращает &StaticType
```

<a id="sym-529255"></a>

## UE::Mutable::Private::NodeExtensionData::~NodeExtensionData

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeExtensionData.h, строка 31 · prototype

```
UE::Mutable::Private::NodeExtensionData::~NodeExtensionData()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529256"></a>

## UE::Mutable::Private::NodeExtensionDataConstant::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeExtensionDataConstant.h, строка 25 · function

```
const FNodeType * UE::Mutable::Private::NodeExtensionDataConstant::GetType() const
```

Возвращает результат GetStaticType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–25

```
25 Возвращает GetStaticType()
```

<a id="sym-529257"></a>

## UE::Mutable::Private::NodeExtensionDataConstant::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeExtensionDataConstant.h, строка 26 · function

```
const FNodeType * UE::Mutable::Private::NodeExtensionDataConstant::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 26–26

```
26 Возвращает &StaticType
```

<a id="sym-529258"></a>

## UE::Mutable::Private::NodeExtensionDataConstant::~NodeExtensionDataConstant

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeExtensionDataConstant.h, строка 31 · prototype

```
UE::Mutable::Private::NodeExtensionDataConstant::~NodeExtensionDataConstant()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529259"></a>

## UE::Mutable::Private::NodeExtensionDataSwitch::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeExtensionDataSwitch.h, строка 28 · function

```
const FNodeType * UE::Mutable::Private::NodeExtensionDataSwitch::GetType() const
```

Возвращает результат GetStaticType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–28

```
28 Возвращает GetStaticType()
```

<a id="sym-529260"></a>

## UE::Mutable::Private::NodeExtensionDataSwitch::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeExtensionDataSwitch.h, строка 29 · function

```
const FNodeType * UE::Mutable::Private::NodeExtensionDataSwitch::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 29–29

```
29 Возвращает &StaticType
```

<a id="sym-529261"></a>

## UE::Mutable::Private::NodeExtensionDataSwitch::GetParameter

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeExtensionDataSwitch.h, строка 34 · prototype

```
UE_API Ptr<NodeScalar> UE::Mutable::Private::NodeExtensionDataSwitch::GetParameter() const
```

[Разбор связанной реализации](symbols-0533.md#sym-532589)

Комментарий исходника

```
-----------------------------------------------------------------------------------------
Own Interface
-----------------------------------------------------------------------------------------
```

<a id="sym-529262"></a>

## UE::Mutable::Private::NodeExtensionDataSwitch::SetParameter

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeExtensionDataSwitch.h, строка 35 · prototype

```
UE_API void UE::Mutable::Private::NodeExtensionDataSwitch::SetParameter(Ptr<NodeScalar> InParameter)
```

[Разбор связанной реализации](symbols-0533.md#sym-532590)

<a id="sym-529263"></a>

## UE::Mutable::Private::NodeExtensionDataSwitch::SetOptionCount

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeExtensionDataSwitch.h, строка 37 · prototype

```
UE_API void UE::Mutable::Private::NodeExtensionDataSwitch::SetOptionCount(int)
```

[Разбор связанной реализации](symbols-0533.md#sym-532591)

<a id="sym-529264"></a>

## UE::Mutable::Private::NodeExtensionDataSwitch::GetOption

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeExtensionDataSwitch.h, строка 39 · prototype

```
UE_API Ptr<NodeExtensionData> UE::Mutable::Private::NodeExtensionDataSwitch::GetOption(int32 t) const
```

[Разбор связанной реализации](symbols-0533.md#sym-532592)

<a id="sym-529265"></a>

## UE::Mutable::Private::NodeExtensionDataSwitch::SetOption

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeExtensionDataSwitch.h, строка 40 · prototype

```
UE_API void UE::Mutable::Private::NodeExtensionDataSwitch::SetOption(int32 t,Ptr<NodeExtensionData>)
```

[Разбор связанной реализации](symbols-0533.md#sym-532593)

<a id="sym-529266"></a>

## UE::Mutable::Private::NodeExtensionDataSwitch::~NodeExtensionDataSwitch

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeExtensionDataSwitch.h, строка 46 · prototype

```
UE::Mutable::Private::NodeExtensionDataSwitch::~NodeExtensionDataSwitch()
```

Явное объявление · строки 46–46

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529267"></a>

## UE::Mutable::Private::NodeExtensionDataVariation::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeExtensionDataVariation.h, строка 34 · function

```
const FNodeType * UE::Mutable::Private::NodeExtensionDataVariation::GetType() const
```

Возвращает результат GetStaticType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–34

```
34 Возвращает GetStaticType()
```

<a id="sym-529268"></a>

## UE::Mutable::Private::NodeExtensionDataVariation::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeExtensionDataVariation.h, строка 35 · function

```
const FNodeType * UE::Mutable::Private::NodeExtensionDataVariation::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 35–35

```
35 Возвращает &StaticType
```

<a id="sym-529269"></a>

## UE::Mutable::Private::NodeExtensionDataVariation::SetDefaultValue

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeExtensionDataVariation.h, строка 40 · prototype

```
UE_API void UE::Mutable::Private::NodeExtensionDataVariation::SetDefaultValue(Ptr<NodeExtensionData> InValue)
```

[Разбор связанной реализации](symbols-0533.md#sym-532594)

Комментарий исходника

```
-----------------------------------------------------------------------------------------
Own Interface
-----------------------------------------------------------------------------------------
```

<a id="sym-529270"></a>

## UE::Mutable::Private::NodeExtensionDataVariation::SetVariationCount

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeExtensionDataVariation.h, строка 42 · prototype

```
UE_API void UE::Mutable::Private::NodeExtensionDataVariation::SetVariationCount(int32 InCount)
```

[Разбор связанной реализации](symbols-0533.md#sym-532595)

<a id="sym-529271"></a>

## UE::Mutable::Private::NodeExtensionDataVariation::GetVariationCount

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeExtensionDataVariation.h, строка 43 · prototype

```
UE_API int UE::Mutable::Private::NodeExtensionDataVariation::GetVariationCount() const
```

[Разбор связанной реализации](symbols-0533.md#sym-532596)

<a id="sym-529272"></a>

## UE::Mutable::Private::NodeExtensionDataVariation::SetVariationTag

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeExtensionDataVariation.h, строка 45 · prototype

```
UE_API void UE::Mutable::Private::NodeExtensionDataVariation::SetVariationTag(int32 InIndex,const FString & InTag)
```

[Разбор связанной реализации](symbols-0533.md#sym-532597)

<a id="sym-529273"></a>

## UE::Mutable::Private::NodeExtensionDataVariation::SetVariationValue

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeExtensionDataVariation.h, строка 47 · prototype

```
UE_API void UE::Mutable::Private::NodeExtensionDataVariation::SetVariationValue(int32 InIndex,Ptr<NodeExtensionData> InValue)
```

[Разбор связанной реализации](symbols-0533.md#sym-532598)

<a id="sym-529274"></a>

## UE::Mutable::Private::NodeExtensionDataVariation::~NodeExtensionDataVariation

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeExtensionDataVariation.h, строка 53 · prototype

```
UE::Mutable::Private::NodeExtensionDataVariation::~NodeExtensionDataVariation()
```

Явное объявление · строки 53–53

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529275"></a>

## UE::Mutable::Private::NodeExternal::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeExternal.h, строка 16 · function

```
const FNodeType * UE::Mutable::Private::NodeExternal::GetType() const
```

Возвращает результат GetStaticType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–16

```
16 Возвращает GetStaticType()
```

<a id="sym-529276"></a>

## UE::Mutable::Private::NodeExternal::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeExternal.h, строка 17 · function

```
const FNodeType * UE::Mutable::Private::NodeExternal::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 17–17

```
17 Возвращает &StaticType
```

<a id="sym-529277"></a>

## UE::Mutable::Private::NodeExternal::~NodeExternal

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeExternal.h, строка 21 · prototype

```
UE::Mutable::Private::NodeExternal::~NodeExternal()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529278"></a>

## UE::Mutable::Private::NodeExternalOperation::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeExternalOperation.h, строка 19 · function

```
const FNodeType * UE::Mutable::Private::NodeExternalOperation::GetType() const
```

Возвращает результат GetStaticType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает GetStaticType()
```

<a id="sym-529279"></a>

## UE::Mutable::Private::NodeExternalOperation::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeExternalOperation.h, строка 20 · function

```
const FNodeType * UE::Mutable::Private::NodeExternalOperation::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 20–20

```
20 Возвращает &StaticType
```

<a id="sym-529280"></a>

## UE::Mutable::Private::NodeExternalOperation::~NodeExternalOperation

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeExternalOperation.h, строка 24 · prototype

```
UE::Mutable::Private::NodeExternalOperation::~NodeExternalOperation()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529281"></a>

## UE::Mutable::Private::NodeExternalParameter::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeExternalParameter.h, строка 19 · function

```
const FNodeType * UE::Mutable::Private::NodeExternalParameter::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 19–19

```
19 Возвращает &StaticType
```

<a id="sym-529282"></a>

## UE::Mutable::Private::NodeExternalParameter::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeExternalParameter.h, строка 20 · function

```
const FNodeType * UE::Mutable::Private::NodeExternalParameter::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 20–20

```
20 Возвращает &StaticType
```

<a id="sym-529283"></a>

## UE::Mutable::Private::NodeExternalParameter::~NodeExternalParameter

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeExternalParameter.h, строка 23 · prototype

```
UE::Mutable::Private::NodeExternalParameter::~NodeExternalParameter()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529284"></a>

## UE::Mutable::Private::NodeExternalSwitch::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeExternalSwitch.h, строка 23 · function

```
const FNodeType * UE::Mutable::Private::NodeExternalSwitch::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 23–23

```
23 Возвращает &StaticType
```

<a id="sym-529285"></a>

## UE::Mutable::Private::NodeExternalSwitch::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeExternalSwitch.h, строка 24 · function

```
const FNodeType * UE::Mutable::Private::NodeExternalSwitch::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 24–24

```
24 Возвращает &StaticType
```

<a id="sym-529286"></a>

## UE::Mutable::Private::NodeExternalSwitch::~NodeExternalSwitch

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeExternalSwitch.h, строка 28 · prototype

```
UE::Mutable::Private::NodeExternalSwitch::~NodeExternalSwitch()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529287"></a>

## UE::Mutable::Private::FSourceDataDescriptor::operator ==

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeImage.h, строка 58 · function

```
bool UE::Mutable::Private::FSourceDataDescriptor::operator ==(const FSourceDataDescriptor & Other) const
```

AST · строки 58–66

```
60 Возвращает Tags == Other.Tags && OptionalMaxLODSize == Other.OptionalMaxLODSize && OptionalLODBias == Other.OptionalLODBias && NumNonOptionalLODs == Other.NumNonOptionalLODs && bNoMipmaps == Other.bNoMipmaps
```

<a id="sym-529288"></a>

## UE::Mutable::Private::FSourceDataDescriptor::IsInvalid

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeImage.h, строка 68 · function

```
bool UE::Mutable::Private::FSourceDataDescriptor::IsInvalid() const
```

Результат определяет оператор == для левого операнда OptionalMaxLODSize и правого операнда EInvalid.

AST · строки 68–71

```
70 Возвращает OptionalMaxLODSize == EInvalid
```

<a id="sym-529289"></a>

## UE::Mutable::Private::FSourceDataDescriptor::IsNeutral

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeImage.h, строка 73 · function

```
bool UE::Mutable::Private::FSourceDataDescriptor::IsNeutral() const
```

Результат определяет оператор == для левого операнда OptionalMaxLODSize и правого операнда ENeutral.

AST · строки 73–76

```
75 Возвращает OptionalMaxLODSize == ENeutral
```

<a id="sym-529290"></a>

## UE::Mutable::Private::FSourceDataDescriptor::CombineWith

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeImage.h, строка 78 · function

```
void UE::Mutable::Private::FSourceDataDescriptor::CombineWith(const FSourceDataDescriptor & Other)
```

AST · строки 78–119

```
80 Если (IsInvalid() || Other.IsInvalid())
82   Записывает в SourceId значение MAX_uint32
83   Вызывает Tags.Empty()
84   Записывает в OptionalMaxLODSize значение EInvalid
85   Записывает в OptionalLODBias значение 0
86   Записывает в NumNonOptionalLODs значение 0
87   Записывает в bNoMipmaps значение false
88   Завершает вызов без значения
91 Если (Other.IsNeutral())
93   Завершает вызов без значения
96 Если (IsNeutral())
98   Записывает в SourceId значение Other.SourceId
99   Записывает в Tags значение Other.Tags
100   Записывает в OptionalMaxLODSize значение Other.OptionalMaxLODSize
101   Записывает в OptionalLODBias значение Other.OptionalLODBias
102   Записывает в NumNonOptionalLODs значение Other.NumNonOptionalLODs
103   Записывает в bNoMipmaps значение Other.bNoMipmaps
104   Завершает вызов без значения
107 Если (!(*this == Other))
109   Записывает в SourceId значение MAX_uint32
110   Вызывает Tags.Empty()
111   Записывает в OptionalMaxLODSize значение EInvalid
112   Записывает в OptionalLODBias значение 0
113   Записывает в NumNonOptionalLODs значение 0
114   Записывает в bNoMipmaps значение false
115   Завершает вызов без значения
118 Завершает вызов без значения
```

<a id="sym-529291"></a>

## UE::Mutable::Private::NodeImage::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeImage.h, строка 129 · function

```
const FNodeType * UE::Mutable::Private::NodeImage::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 129–129

```
129 Возвращает &StaticType
```

<a id="sym-529292"></a>

## UE::Mutable::Private::NodeImage::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeImage.h, строка 130 · function

```
const FNodeType * UE::Mutable::Private::NodeImage::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 130–130

```
130 Возвращает &StaticType
```

<a id="sym-529293"></a>

## UE::Mutable::Private::NodeImage::~NodeImage

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeImage.h, строка 135 · prototype

```
UE::Mutable::Private::NodeImage::~NodeImage()
```

Явное объявление · строки 135–135

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529294"></a>

## UE::Mutable::Private::NodeImageBinarise::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeImageBinarise.h, строка 27 · function

```
const FNodeType * UE::Mutable::Private::NodeImageBinarise::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 27–27

```
27 Возвращает &StaticType
```

<a id="sym-529295"></a>

## UE::Mutable::Private::NodeImageBinarise::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeImageBinarise.h, строка 28 · function

```
const FNodeType * UE::Mutable::Private::NodeImageBinarise::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 28–28

```
28 Возвращает &StaticType
```

<a id="sym-529296"></a>

## UE::Mutable::Private::NodeImageBinarise::~NodeImageBinarise

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeImageBinarise.h, строка 33 · prototype

```
UE::Mutable::Private::NodeImageBinarise::~NodeImageBinarise()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529297"></a>

## UE::Mutable::Private::NodeImageColorMap::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeImageColorMap.h, строка 29 · function

```
const FNodeType * UE::Mutable::Private::NodeImageColorMap::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 29–29

```
29 Возвращает &StaticType
```

<a id="sym-529298"></a>

## UE::Mutable::Private::NodeImageColorMap::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeImageColorMap.h, строка 30 · function

```
const FNodeType * UE::Mutable::Private::NodeImageColorMap::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 30–30

```
30 Возвращает &StaticType
```

<a id="sym-529299"></a>

## UE::Mutable::Private::NodeImageColorMap::~NodeImageColorMap

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeImageColorMap.h, строка 35 · prototype

```
UE::Mutable::Private::NodeImageColorMap::~NodeImageColorMap()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529300"></a>

## UE::Mutable::Private::NodeImageConditional::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeImageConditional.h, строка 28 · function

```
const FNodeType * UE::Mutable::Private::NodeImageConditional::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 28–28

```
28 Возвращает &StaticType
```

<a id="sym-529301"></a>

## UE::Mutable::Private::NodeImageConditional::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeImageConditional.h, строка 29 · function

```
const FNodeType * UE::Mutable::Private::NodeImageConditional::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 29–29

```
29 Возвращает &StaticType
```

<a id="sym-529302"></a>

## UE::Mutable::Private::NodeImageConditional::~NodeImageConditional

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeImageConditional.h, строка 34 · prototype

```
UE::Mutable::Private::NodeImageConditional::~NodeImageConditional()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529303"></a>

## UE::Mutable::Private::NodeImageConform::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeImageConform.h, строка 28 · function

```
const FNodeType * UE::Mutable::Private::NodeImageConform::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 28–28

```
28 Возвращает &StaticType
```

<a id="sym-529304"></a>

## UE::Mutable::Private::NodeImageConform::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeImageConform.h, строка 29 · function

```
const FNodeType * UE::Mutable::Private::NodeImageConform::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 29–29

```
29 Возвращает &StaticType
```

<a id="sym-529305"></a>

## UE::Mutable::Private::NodeImageConform::~NodeImageConform

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeImageConform.h, строка 34 · prototype

```
UE::Mutable::Private::NodeImageConform::~NodeImageConform()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529306"></a>

## UE::Mutable::Private::NodeImageConstant::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeImageConstant.h, строка 30 · function

```
const FNodeType * UE::Mutable::Private::NodeImageConstant::GetType() const
```

Возвращает результат GetStaticType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–30

```
30 Возвращает GetStaticType()
```

<a id="sym-529307"></a>

## UE::Mutable::Private::NodeImageConstant::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeImageConstant.h, строка 31 · function

```
const FNodeType * UE::Mutable::Private::NodeImageConstant::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 31–31

```
31 Возвращает &StaticType
```

<a id="sym-529308"></a>

## UE::Mutable::Private::NodeImageConstant::~NodeImageConstant

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeImageConstant.h, строка 36 · prototype

```
UE::Mutable::Private::NodeImageConstant::~NodeImageConstant()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529309"></a>

## UE::Mutable::Private::NodeImageConvert::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeImageConvert.h, строка 22 · function

```
const FNodeType * UE::Mutable::Private::NodeImageConvert::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 22–22

```
22 Возвращает &StaticType
```

<a id="sym-529310"></a>

## UE::Mutable::Private::NodeImageConvert::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeImageConvert.h, строка 23 · function

```
const FNodeType * UE::Mutable::Private::NodeImageConvert::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 23–23

```
23 Возвращает &StaticType
```

<a id="sym-529311"></a>

## UE::Mutable::Private::NodeImageConvert::~NodeImageConvert

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeImageConvert.h, строка 26 · prototype

```
UE::Mutable::Private::NodeImageConvert::~NodeImageConvert()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529312"></a>

## UE::Mutable::Private::NodeImageExternal::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeImageExternal.h, строка 18 · function

```
const FNodeType * UE::Mutable::Private::NodeImageExternal::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 18–18

```
18 Возвращает &StaticType
```

<a id="sym-529313"></a>

## UE::Mutable::Private::NodeImageExternal::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeImageExternal.h, строка 19 · function

```
const FNodeType * UE::Mutable::Private::NodeImageExternal::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 19–19

```
19 Возвращает &StaticType
```

<a id="sym-529314"></a>

## UE::Mutable::Private::NodeImageExternal::~NodeImageExternal

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeImageExternal.h, строка 23 · prototype

```
UE::Mutable::Private::NodeImageExternal::~NodeImageExternal()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529315"></a>

## UE::Mutable::Private::NodeImageFormat::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeImageFormat.h, строка 31 · function

```
const FNodeType * UE::Mutable::Private::NodeImageFormat::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 31–31

```
31 Возвращает &StaticType
```

<a id="sym-529316"></a>

## UE::Mutable::Private::NodeImageFormat::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeImageFormat.h, строка 32 · function

```
const FNodeType * UE::Mutable::Private::NodeImageFormat::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 32–32

```
32 Возвращает &StaticType
```

<a id="sym-529317"></a>

## UE::Mutable::Private::NodeImageFormat::~NodeImageFormat

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeImageFormat.h, строка 37 · prototype

```
UE::Mutable::Private::NodeImageFormat::~NodeImageFormat()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529318"></a>

## UE::Mutable::Private::NodeImageFromMaterialParameter::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeImageFromMaterialParameter.h, строка 23 · function

```
const FNodeType * UE::Mutable::Private::NodeImageFromMaterialParameter::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 23–23

```
23 Возвращает &StaticType
```

<a id="sym-529319"></a>

## UE::Mutable::Private::NodeImageFromMaterialParameter::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeImageFromMaterialParameter.h, строка 24 · function

```
const FNodeType * UE::Mutable::Private::NodeImageFromMaterialParameter::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 24–24

```
24 Возвращает &StaticType
```

<a id="sym-529320"></a>

## UE::Mutable::Private::NodeImageFromMaterialParameter::~NodeImageFromMaterialParameter

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeImageFromMaterialParameter.h, строка 29 · prototype

```
UE::Mutable::Private::NodeImageFromMaterialParameter::~NodeImageFromMaterialParameter()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529321"></a>

## UE::Mutable::Private::NodeImageInterpolate::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeImageInterpolate.h, строка 33 · function

```
const FNodeType * UE::Mutable::Private::NodeImageInterpolate::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 33–33

```
33 Возвращает &StaticType
```

<a id="sym-529322"></a>

## UE::Mutable::Private::NodeImageInterpolate::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeImageInterpolate.h, строка 34 · function

```
const FNodeType * UE::Mutable::Private::NodeImageInterpolate::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 34–34

```
34 Возвращает &StaticType
```

<a id="sym-529323"></a>

## UE::Mutable::Private::NodeImageInterpolate::~NodeImageInterpolate

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeImageInterpolate.h, строка 39 · prototype

```
UE::Mutable::Private::NodeImageInterpolate::~NodeImageInterpolate()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529324"></a>

## UE::Mutable::Private::NodeImageInvert::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeImageInvert.h, строка 25 · function

```
const FNodeType * UE::Mutable::Private::NodeImageInvert::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 25–25

```
25 Возвращает &StaticType
```

<a id="sym-529325"></a>

## UE::Mutable::Private::NodeImageInvert::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeImageInvert.h, строка 26 · function

```
const FNodeType * UE::Mutable::Private::NodeImageInvert::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 26–26

```
26 Возвращает &StaticType
```

<a id="sym-529326"></a>

## UE::Mutable::Private::NodeImageInvert::~NodeImageInvert

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeImageInvert.h, строка 31 · prototype

```
UE::Mutable::Private::NodeImageInvert::~NodeImageInvert()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529327"></a>

## UE::Mutable::Private::NodeImageLayer::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeImageLayer.h, строка 30 · function

```
const FNodeType * UE::Mutable::Private::NodeImageLayer::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 30–30

```
30 Возвращает &StaticType
```

<a id="sym-529328"></a>

## UE::Mutable::Private::NodeImageLayer::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeImageLayer.h, строка 31 · function

```
const FNodeType * UE::Mutable::Private::NodeImageLayer::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 31–31

```
31 Возвращает &StaticType
```

<a id="sym-529329"></a>

## UE::Mutable::Private::NodeImageLayer::~NodeImageLayer

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeImageLayer.h, строка 36 · prototype

```
UE::Mutable::Private::NodeImageLayer::~NodeImageLayer()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529330"></a>

## UE::Mutable::Private::NodeImageLayerColor::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeImageLayerColor.h, строка 30 · function

```
const FNodeType * UE::Mutable::Private::NodeImageLayerColor::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 30–30

```
30 Возвращает &StaticType
```

<a id="sym-529331"></a>

## UE::Mutable::Private::NodeImageLayerColor::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeImageLayerColor.h, строка 31 · function

```
const FNodeType * UE::Mutable::Private::NodeImageLayerColor::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 31–31

```
31 Возвращает &StaticType
```

<a id="sym-529332"></a>

## UE::Mutable::Private::NodeImageLayerColor::~NodeImageLayerColor

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeImageLayerColor.h, строка 36 · prototype

```
UE::Mutable::Private::NodeImageLayerColor::~NodeImageLayerColor()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529333"></a>

## UE::Mutable::Private::NodeImageLuminance::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeImageLuminance.h, строка 25 · function

```
const FNodeType * UE::Mutable::Private::NodeImageLuminance::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 25–25

```
25 Возвращает &StaticType
```

<a id="sym-529334"></a>

## UE::Mutable::Private::NodeImageLuminance::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeImageLuminance.h, строка 26 · function

```
const FNodeType * UE::Mutable::Private::NodeImageLuminance::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 26–26

```
26 Возвращает &StaticType
```

<a id="sym-529335"></a>

## UE::Mutable::Private::NodeImageLuminance::~NodeImageLuminance

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeImageLuminance.h, строка 31 · prototype

```
UE::Mutable::Private::NodeImageLuminance::~NodeImageLuminance()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529336"></a>

## UE::Mutable::Private::NodeImageMaterialBreak::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeImageMaterialBreak.h, строка 26 · function

```
const FNodeType * UE::Mutable::Private::NodeImageMaterialBreak::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 26–26

```
26 Возвращает &StaticType
```

<a id="sym-529337"></a>

## UE::Mutable::Private::NodeImageMaterialBreak::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeImageMaterialBreak.h, строка 27 · function

```
const FNodeType * UE::Mutable::Private::NodeImageMaterialBreak::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 27–27

```
27 Возвращает &StaticType
```

<a id="sym-529338"></a>

## UE::Mutable::Private::NodeImageMaterialBreak::~NodeImageMaterialBreak

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeImageMaterialBreak.h, строка 32 · prototype

```
UE::Mutable::Private::NodeImageMaterialBreak::~NodeImageMaterialBreak()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529339"></a>

## UE::Mutable::Private::NodeImageMipmap::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeImageMipmap.h, строка 30 · function

```
const FNodeType * UE::Mutable::Private::NodeImageMipmap::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 30–30

```
30 Возвращает &StaticType
```

<a id="sym-529340"></a>

## UE::Mutable::Private::NodeImageMipmap::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeImageMipmap.h, строка 31 · function

```
const FNodeType * UE::Mutable::Private::NodeImageMipmap::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 31–31

```
31 Возвращает &StaticType
```

<a id="sym-529341"></a>

## UE::Mutable::Private::NodeImageMipmap::~NodeImageMipmap

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeImageMipmap.h, строка 36 · prototype

```
UE::Mutable::Private::NodeImageMipmap::~NodeImageMipmap()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529342"></a>

## UE::Mutable::Private::NodeImageMultiLayer::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeImageMultiLayer.h, строка 33 · function

```
const FNodeType * UE::Mutable::Private::NodeImageMultiLayer::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 33–33

```
33 Возвращает &StaticType
```

<a id="sym-529343"></a>

## UE::Mutable::Private::NodeImageMultiLayer::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeImageMultiLayer.h, строка 34 · function

```
const FNodeType * UE::Mutable::Private::NodeImageMultiLayer::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 34–34

```
34 Возвращает &StaticType
```

<a id="sym-529344"></a>

## UE::Mutable::Private::NodeImageMultiLayer::~NodeImageMultiLayer

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeImageMultiLayer.h, строка 39 · prototype

```
UE::Mutable::Private::NodeImageMultiLayer::~NodeImageMultiLayer()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529345"></a>

## UE::Mutable::Private::NodeImageNormalComposite::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeImageNormalComposite.h, строка 29 · function

```
const FNodeType * UE::Mutable::Private::NodeImageNormalComposite::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 29–29

```
29 Возвращает &StaticType
```

<a id="sym-529346"></a>

## UE::Mutable::Private::NodeImageNormalComposite::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeImageNormalComposite.h, строка 30 · function

```
const FNodeType * UE::Mutable::Private::NodeImageNormalComposite::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 30–30

```
30 Возвращает &StaticType
```

<a id="sym-529347"></a>

## UE::Mutable::Private::NodeImageNormalComposite::~NodeImageNormalComposite

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeImageNormalComposite.h, строка 35 · prototype

```
UE::Mutable::Private::NodeImageNormalComposite::~NodeImageNormalComposite()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529348"></a>

## UE::Mutable::Private::NodeImageObject::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeImageObject.h, строка 16 · function

```
const FNodeType * UE::Mutable::Private::NodeImageObject::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 16–16

```
16 Возвращает &StaticType
```

<a id="sym-529349"></a>

## UE::Mutable::Private::NodeImageObject::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeImageObject.h, строка 17 · function

```
const FNodeType * UE::Mutable::Private::NodeImageObject::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 17–17

```
17 Возвращает &StaticType
```

<a id="sym-529350"></a>

## UE::Mutable::Private::NodeImageObject::~NodeImageObject

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeImageObject.h, строка 20 · function

```
UE::Mutable::Private::NodeImageObject::~NodeImageObject()
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-529351"></a>

## UE::Mutable::Private::NodeImageObjectParameter::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeImageObjectParameter.h, строка 30 · function

```
const FNodeType * UE::Mutable::Private::NodeImageObjectParameter::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 30–30

```
30 Возвращает &StaticType
```

<a id="sym-529352"></a>

## UE::Mutable::Private::NodeImageObjectParameter::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeImageObjectParameter.h, строка 31 · function

```
const FNodeType * UE::Mutable::Private::NodeImageObjectParameter::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 31–31

```
31 Возвращает &StaticType
```

<a id="sym-529353"></a>

## UE::Mutable::Private::NodeImageObjectParameter::~NodeImageObjectParameter

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeImageObjectParameter.h, строка 35 · prototype

```
UE::Mutable::Private::NodeImageObjectParameter::~NodeImageObjectParameter()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529354"></a>

## UE::Mutable::Private::NodeImagePlainColor::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeImagePlainColor.h, строка 30 · function

```
const FNodeType * UE::Mutable::Private::NodeImagePlainColor::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 30–30

```
30 Возвращает &StaticType
```

<a id="sym-529355"></a>

## UE::Mutable::Private::NodeImagePlainColor::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeImagePlainColor.h, строка 31 · function

```
const FNodeType * UE::Mutable::Private::NodeImagePlainColor::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 31–31

```
31 Возвращает &StaticType
```

<a id="sym-529356"></a>

## UE::Mutable::Private::NodeImagePlainColor::~NodeImagePlainColor

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeImagePlainColor.h, строка 36 · prototype

```
UE::Mutable::Private::NodeImagePlainColor::~NodeImagePlainColor()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529357"></a>

## UE::Mutable::Private::NodeImageProject::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeImageProject.h, строка 41 · function

```
const FNodeType * UE::Mutable::Private::NodeImageProject::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 41–41

```
41 Возвращает &StaticType
```

<a id="sym-529358"></a>

## UE::Mutable::Private::NodeImageProject::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeImageProject.h, строка 42 · function

```
const FNodeType * UE::Mutable::Private::NodeImageProject::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 42–42

```
42 Возвращает &StaticType
```

<a id="sym-529359"></a>

## UE::Mutable::Private::NodeImageProject::~NodeImageProject

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeImageProject.h, строка 47 · prototype

```
UE::Mutable::Private::NodeImageProject::~NodeImageProject()
```

Явное объявление · строки 47–47

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529360"></a>

## UE::Mutable::Private::NodeImageResize::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeImageResize.h, строка 30 · function

```
const FNodeType * UE::Mutable::Private::NodeImageResize::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 30–30

```
30 Возвращает &StaticType
```

<a id="sym-529361"></a>

## UE::Mutable::Private::NodeImageResize::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeImageResize.h, строка 31 · function

```
const FNodeType * UE::Mutable::Private::NodeImageResize::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 31–31

```
31 Возвращает &StaticType
```

<a id="sym-529362"></a>

## UE::Mutable::Private::NodeImageResize::~NodeImageResize

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeImageResize.h, строка 36 · prototype

```
UE::Mutable::Private::NodeImageResize::~NodeImageResize()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529363"></a>

## UE::Mutable::Private::NodeImageSaturate::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeImageSaturate.h, строка 31 · function

```
const FNodeType * UE::Mutable::Private::NodeImageSaturate::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 31–31

```
31 Возвращает &StaticType
```

<a id="sym-529364"></a>

## UE::Mutable::Private::NodeImageSaturate::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeImageSaturate.h, строка 32 · function

```
const FNodeType * UE::Mutable::Private::NodeImageSaturate::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 32–32

```
32 Возвращает &StaticType
```

<a id="sym-529365"></a>

## UE::Mutable::Private::NodeImageSaturate::~NodeImageSaturate

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeImageSaturate.h, строка 37 · prototype

```
UE::Mutable::Private::NodeImageSaturate::~NodeImageSaturate()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529366"></a>

## UE::Mutable::Private::NodeImageSwitch::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeImageSwitch.h, строка 28 · function

```
const FNodeType * UE::Mutable::Private::NodeImageSwitch::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 28–28

```
28 Возвращает &StaticType
```

<a id="sym-529367"></a>

## UE::Mutable::Private::NodeImageSwitch::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeImageSwitch.h, строка 29 · function

```
const FNodeType * UE::Mutable::Private::NodeImageSwitch::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 29–29

```
29 Возвращает &StaticType
```

<a id="sym-529368"></a>

## UE::Mutable::Private::NodeImageSwitch::~NodeImageSwitch

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeImageSwitch.h, строка 34 · prototype

```
UE::Mutable::Private::NodeImageSwitch::~NodeImageSwitch()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529369"></a>

## UE::Mutable::Private::NodeImageSwizzle::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeImageSwizzle.h, строка 28 · function

```
const FNodeType * UE::Mutable::Private::NodeImageSwizzle::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 28–28

```
28 Возвращает &StaticType
```

<a id="sym-529370"></a>

## UE::Mutable::Private::NodeImageSwizzle::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeImageSwizzle.h, строка 29 · function

```
const FNodeType * UE::Mutable::Private::NodeImageSwizzle::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 29–29

```
29 Возвращает &StaticType
```

<a id="sym-529371"></a>

## UE::Mutable::Private::NodeImageSwizzle::SetFormat

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeImageSwizzle.h, строка 32 · function

```
void UE::Mutable::Private::NodeImageSwizzle::SetFormat(EImageFormat InFormat)
```

AST · строки 32–39

```
34 Записывает в NewFormat значение InFormat
36 Объявляет — int32 ChannelCount = GetImageFormatData(InFormat).Channels;
37 Вызывает Sources.SetNum(ChannelCount)
38 Вызывает SourceChannels.SetNum(ChannelCount)
```

<a id="sym-529372"></a>

## UE::Mutable::Private::NodeImageSwizzle::~NodeImageSwizzle

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeImageSwizzle.h, строка 44 · prototype

```
UE::Mutable::Private::NodeImageSwizzle::~NodeImageSwizzle()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529373"></a>

## UE::Mutable::Private::NodeImageTable::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeImageTable.h, строка 44 · function

```
const FNodeType * UE::Mutable::Private::NodeImageTable::GetType() const
```

Возвращает результат GetStaticType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–44

```
44 Возвращает GetStaticType()
```

<a id="sym-529374"></a>

## UE::Mutable::Private::NodeImageTable::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeImageTable.h, строка 45 · function

```
const FNodeType * UE::Mutable::Private::NodeImageTable::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 45–45

```
45 Возвращает &StaticType
```

<a id="sym-529375"></a>

## UE::Mutable::Private::NodeImageTable::~NodeImageTable

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeImageTable.h, строка 50 · prototype

```
UE::Mutable::Private::NodeImageTable::~NodeImageTable()
```

Явное объявление · строки 50–50

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529376"></a>

## UE::Mutable::Private::NodeImageTransform::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeImageTransform.h, строка 37 · function

```
const FNodeType * UE::Mutable::Private::NodeImageTransform::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 37–37

```
37 Возвращает &StaticType
```

<a id="sym-529377"></a>

## UE::Mutable::Private::NodeImageTransform::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeImageTransform.h, строка 38 · function

```
const FNodeType * UE::Mutable::Private::NodeImageTransform::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 38–38

```
38 Возвращает &StaticType
```

<a id="sym-529378"></a>

## UE::Mutable::Private::NodeImageTransform::~NodeImageTransform

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeImageTransform.h, строка 43 · prototype

```
UE::Mutable::Private::NodeImageTransform::~NodeImageTransform()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529379"></a>

## UE::Mutable::Private::NodeImageVariation::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeImageVariation.h, строка 33 · function

```
const FNodeType * UE::Mutable::Private::NodeImageVariation::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 33–33

```
33 Возвращает &StaticType
```

<a id="sym-529380"></a>

## UE::Mutable::Private::NodeImageVariation::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeImageVariation.h, строка 34 · function

```
const FNodeType * UE::Mutable::Private::NodeImageVariation::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 34–34

```
34 Возвращает &StaticType
```

<a id="sym-529381"></a>

## UE::Mutable::Private::NodeImageVariation::~NodeImageVariation

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeImageVariation.h, строка 39 · prototype

```
UE::Mutable::Private::NodeImageVariation::~NodeImageVariation()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529382"></a>

## UE::Mutable::Private::NodeLOD::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeLOD.h, строка 23 · function

```
const FNodeType * UE::Mutable::Private::NodeLOD::GetType() const
```

Возвращает результат GetStaticType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–23

```
23 Возвращает GetStaticType()
```

<a id="sym-529383"></a>

## UE::Mutable::Private::NodeLOD::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeLOD.h, строка 24 · function

```
const FNodeType * UE::Mutable::Private::NodeLOD::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 24–24

```
24 Возвращает &StaticType
```

<a id="sym-529384"></a>

## UE::Mutable::Private::NodeLOD::~NodeLOD

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeLOD.h, строка 35 · prototype

```
UE::Mutable::Private::NodeLOD::~NodeLOD()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529385"></a>

## UE::Mutable::Private::NodeLayout::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeLayout.h, строка 72 · function

```
const FNodeType * UE::Mutable::Private::NodeLayout::GetType() const
```

Возвращает результат GetStaticType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–72

```
72 Возвращает GetStaticType()
```

<a id="sym-529386"></a>

## UE::Mutable::Private::NodeLayout::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeLayout.h, строка 73 · function

```
const FNodeType * UE::Mutable::Private::NodeLayout::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 73–73

```
73 Возвращает &StaticType
```

<a id="sym-529387"></a>

## UE::Mutable::Private::NodeLayout::BuildRuntimeLayout

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeLayout.h, строка 78 · prototype

```
TManagedPtr<FLayout> UE::Mutable::Private::NodeLayout::BuildRuntimeLayout(uint32 BlockIDPrefix) const
```

[Разбор связанной реализации](symbols-0533.md#sym-532599)

<a id="sym-529388"></a>

## UE::Mutable::Private::NodeLayout::GenerateLayoutBlocks

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeLayout.h, строка 83 · prototype

```
UE_API void UE::Mutable::Private::NodeLayout::GenerateLayoutBlocks(const TManagedPtr<FMesh> &,int32 LayoutIndex)
```

Комментарий исходника

```
Generate the blocks of a layout using the UV of the meshes. 
A list of existing blocks may be provided to specify starting blocks that shouldn't be modified unless it is mandatory because they contain partial face islands.
```

<a id="sym-529389"></a>

## UE::Mutable::Private::NodeLayout::GenerateLayoutBlocksFromUVIslands

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeLayout.h, строка 84 · prototype

```
UE_API void UE::Mutable::Private::NodeLayout::GenerateLayoutBlocksFromUVIslands(const TManagedPtr<FMesh> &,int32 LayoutIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-529390"></a>

## UE::Mutable::Private::NodeLayout::~NodeLayout

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeLayout.h, строка 89 · prototype

```
UE::Mutable::Private::NodeLayout::~NodeLayout()
```

Явное объявление · строки 89–89

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529391"></a>

## UE::Mutable::Private::NodeMaterial::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeMaterial.h, строка 21 · function

```
const FNodeType * UE::Mutable::Private::NodeMaterial::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 21–21

```
21 Возвращает &StaticType
```

<a id="sym-529392"></a>

## UE::Mutable::Private::NodeMaterial::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeMaterial.h, строка 22 · function

```
const FNodeType * UE::Mutable::Private::NodeMaterial::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 22–22

```
22 Возвращает &StaticType
```

<a id="sym-529393"></a>

## UE::Mutable::Private::NodeMaterial::~NodeMaterial

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeMaterial.h, строка 27 · prototype

```
UE::Mutable::Private::NodeMaterial::~NodeMaterial()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529394"></a>

## UE::Mutable::Private::NodeMaterialConstant::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeMaterialConstant.h, строка 25 · function

```
const FNodeType * UE::Mutable::Private::NodeMaterialConstant::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 25–25

```
25 Возвращает &StaticType
```

<a id="sym-529395"></a>

## UE::Mutable::Private::NodeMaterialConstant::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeMaterialConstant.h, строка 26 · function

```
const FNodeType * UE::Mutable::Private::NodeMaterialConstant::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 26–26

```
26 Возвращает &StaticType
```

<a id="sym-529396"></a>

## UE::Mutable::Private::NodeMaterialConstant::~NodeMaterialConstant

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeMaterialConstant.h, строка 37 · prototype

```
UE::Mutable::Private::NodeMaterialConstant::~NodeMaterialConstant()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529397"></a>

## UE::Mutable::Private::NodeMaterialExternal::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeMaterialExternal.h, строка 18 · function

```
const FNodeType * UE::Mutable::Private::NodeMaterialExternal::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 18–18

```
18 Возвращает &StaticType
```

<a id="sym-529398"></a>

## UE::Mutable::Private::NodeMaterialExternal::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeMaterialExternal.h, строка 19 · function

```
const FNodeType * UE::Mutable::Private::NodeMaterialExternal::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 19–19

```
19 Возвращает &StaticType
```

<a id="sym-529399"></a>

## UE::Mutable::Private::NodeMaterialExternal::~NodeMaterialExternal

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeMaterialExternal.h, строка 23 · prototype

```
UE::Mutable::Private::NodeMaterialExternal::~NodeMaterialExternal()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529400"></a>

## UE::Mutable::Private::NodeMaterialParameter::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeMaterialParameter.h, строка 39 · function

```
const FNodeType * UE::Mutable::Private::NodeMaterialParameter::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 39–39

```
39 Возвращает &StaticType
```

<a id="sym-529401"></a>

## UE::Mutable::Private::NodeMaterialParameter::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeMaterialParameter.h, строка 40 · function

```
const FNodeType * UE::Mutable::Private::NodeMaterialParameter::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 40–40

```
40 Возвращает &StaticType
```

<a id="sym-529402"></a>

## UE::Mutable::Private::NodeMaterialParameter::~NodeMaterialParameter

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeMaterialParameter.h, строка 45 · prototype

```
UE::Mutable::Private::NodeMaterialParameter::~NodeMaterialParameter()
```

Явное объявление · строки 45–45

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529403"></a>

## UE::Mutable::Private::NodeMaterialSkeletalMeshBreak::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeMaterialSkeletalMeshBreak.h, строка 25 · function

```
const FNodeType * UE::Mutable::Private::NodeMaterialSkeletalMeshBreak::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 25–25

```
25 Возвращает &StaticType
```

<a id="sym-529404"></a>

## UE::Mutable::Private::NodeMaterialSkeletalMeshBreak::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeMaterialSkeletalMeshBreak.h, строка 26 · function

```
const FNodeType * UE::Mutable::Private::NodeMaterialSkeletalMeshBreak::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 26–26

```
26 Возвращает &StaticType
```

<a id="sym-529405"></a>

## UE::Mutable::Private::NodeMaterialSkeletalMeshBreak::~NodeMaterialSkeletalMeshBreak

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeMaterialSkeletalMeshBreak.h, строка 30 · function

```
UE::Mutable::Private::NodeMaterialSkeletalMeshBreak::~NodeMaterialSkeletalMeshBreak()
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-529406"></a>

## UE::Mutable::Private::NodeMaterialSkeletalMeshObjectBreak::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeMaterialSkeletalMeshObjectBreak.h, строка 25 · function

```
const FNodeType * UE::Mutable::Private::NodeMaterialSkeletalMeshObjectBreak::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 25–25

```
25 Возвращает &StaticType
```

<a id="sym-529407"></a>

## UE::Mutable::Private::NodeMaterialSkeletalMeshObjectBreak::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeMaterialSkeletalMeshObjectBreak.h, строка 26 · function

```
const FNodeType * UE::Mutable::Private::NodeMaterialSkeletalMeshObjectBreak::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 26–26

```
26 Возвращает &StaticType
```

<a id="sym-529408"></a>

## UE::Mutable::Private::NodeMaterialSkeletalMeshObjectBreak::~NodeMaterialSkeletalMeshObjectBreak

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeMaterialSkeletalMeshObjectBreak.h, строка 30 · function

```
UE::Mutable::Private::NodeMaterialSkeletalMeshObjectBreak::~NodeMaterialSkeletalMeshObjectBreak()
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-529409"></a>

## UE::Mutable::Private::NodeMaterialSwitch::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeMaterialSwitch.h, строка 28 · function

```
const FNodeType * UE::Mutable::Private::NodeMaterialSwitch::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 28–28

```
28 Возвращает &StaticType
```

<a id="sym-529410"></a>

## UE::Mutable::Private::NodeMaterialSwitch::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeMaterialSwitch.h, строка 29 · function

```
const FNodeType * UE::Mutable::Private::NodeMaterialSwitch::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 29–29

```
29 Возвращает &StaticType
```

<a id="sym-529411"></a>

## UE::Mutable::Private::NodeMaterialSwitch::~NodeMaterialSwitch

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeMaterialSwitch.h, строка 34 · prototype

```
UE::Mutable::Private::NodeMaterialSwitch::~NodeMaterialSwitch()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529412"></a>

## UE::Mutable::Private::NodeMaterialTable::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeMaterialTable.h, строка 31 · function

```
const FNodeType * UE::Mutable::Private::NodeMaterialTable::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 31–31

```
31 Возвращает &StaticType
```

<a id="sym-529413"></a>

## UE::Mutable::Private::NodeMaterialTable::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeMaterialTable.h, строка 32 · function

```
const FNodeType * UE::Mutable::Private::NodeMaterialTable::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 32–32

```
32 Возвращает &StaticType
```

<a id="sym-529414"></a>

## UE::Mutable::Private::NodeMaterialTable::~NodeMaterialTable

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeMaterialTable.h, строка 37 · prototype

```
UE::Mutable::Private::NodeMaterialTable::~NodeMaterialTable()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529415"></a>

## UE::Mutable::Private::NodeMaterialVariation::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeMaterialVariation.h, строка 31 · function

```
const FNodeType * UE::Mutable::Private::NodeMaterialVariation::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 31–31

```
31 Возвращает &StaticType
```

<a id="sym-529416"></a>

## UE::Mutable::Private::NodeMaterialVariation::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeMaterialVariation.h, строка 32 · function

```
const FNodeType * UE::Mutable::Private::NodeMaterialVariation::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 32–32

```
32 Возвращает &StaticType
```

<a id="sym-529417"></a>

## UE::Mutable::Private::NodeMaterialVariation::~NodeMaterialVariation

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeMaterialVariation.h, строка 37 · prototype

```
UE::Mutable::Private::NodeMaterialVariation::~NodeMaterialVariation()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529418"></a>

## UE::Mutable::Private::NodeMatrix::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeMatrix.h, строка 18 · function

```
const FNodeType * UE::Mutable::Private::NodeMatrix::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 18–18

```
18 Возвращает &StaticType
```

<a id="sym-529419"></a>

## UE::Mutable::Private::NodeMatrix::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeMatrix.h, строка 19 · function

```
const FNodeType * UE::Mutable::Private::NodeMatrix::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 19–19

```
19 Возвращает &StaticType
```

<a id="sym-529420"></a>

## UE::Mutable::Private::NodeMatrix::~NodeMatrix

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeMatrix.h, строка 24 · prototype

```
UE::Mutable::Private::NodeMatrix::~NodeMatrix()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529421"></a>

## UE::Mutable::Private::NodeMatrixConstant::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeMatrixConstant.h, строка 19 · function

```
const FNodeType * UE::Mutable::Private::NodeMatrixConstant::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 19–19

```
19 Возвращает &StaticType
```

<a id="sym-529422"></a>

## UE::Mutable::Private::NodeMatrixConstant::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeMatrixConstant.h, строка 20 · function

```
const FNodeType * UE::Mutable::Private::NodeMatrixConstant::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 20–20

```
20 Возвращает &StaticType
```

<a id="sym-529423"></a>

## UE::Mutable::Private::NodeMatrixConstant::~NodeMatrixConstant

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeMatrixConstant.h, строка 25 · prototype

```
UE::Mutable::Private::NodeMatrixConstant::~NodeMatrixConstant()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529424"></a>

## UE::Mutable::Private::NodeMatrixParameter::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeMatrixParameter.h, строка 26 · function

```
const FNodeType * UE::Mutable::Private::NodeMatrixParameter::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 26–26

```
26 Возвращает &StaticType
```

<a id="sym-529425"></a>

## UE::Mutable::Private::NodeMatrixParameter::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeMatrixParameter.h, строка 27 · function

```
const FNodeType * UE::Mutable::Private::NodeMatrixParameter::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 27–27

```
27 Возвращает &StaticType
```

<a id="sym-529426"></a>

## UE::Mutable::Private::NodeMatrixParameter::~NodeMatrixParameter

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeMatrixParameter.h, строка 31 · prototype

```
UE::Mutable::Private::NodeMatrixParameter::~NodeMatrixParameter()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529427"></a>

## UE::Mutable::Private::NodeMesh::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeMesh.h, строка 30 · function

```
const FNodeType * UE::Mutable::Private::NodeMesh::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 30–30

```
30 Возвращает &StaticType
```

<a id="sym-529428"></a>

## UE::Mutable::Private::NodeMesh::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeMesh.h, строка 31 · function

```
const FNodeType * UE::Mutable::Private::NodeMesh::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 31–31

```
31 Возвращает &StaticType
```

<a id="sym-529429"></a>

## UE::Mutable::Private::NodeMesh::~NodeMesh

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeMesh.h, строка 36 · prototype

```
UE::Mutable::Private::NodeMesh::~NodeMesh()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529430"></a>

## UE::Mutable::Private::NodeMeshApplyPose::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeMeshApplyPose.h, строка 26 · function

```
const FNodeType * UE::Mutable::Private::NodeMeshApplyPose::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 26–26

```
26 Возвращает &StaticType
```

<a id="sym-529431"></a>

## UE::Mutable::Private::NodeMeshApplyPose::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeMeshApplyPose.h, строка 27 · function

```
const FNodeType * UE::Mutable::Private::NodeMeshApplyPose::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 27–27

```
27 Возвращает &StaticType
```

<a id="sym-529432"></a>

## UE::Mutable::Private::NodeMeshApplyPose::~NodeMeshApplyPose

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeMeshApplyPose.h, строка 32 · prototype

```
UE::Mutable::Private::NodeMeshApplyPose::~NodeMeshApplyPose()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529433"></a>

## UE::Mutable::Private::NodeMeshClipDeform::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeMeshClipDeform.h, строка 28 · function

```
const FNodeType * UE::Mutable::Private::NodeMeshClipDeform::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 28–28

```
28 Возвращает &StaticType
```

<a id="sym-529434"></a>

## UE::Mutable::Private::NodeMeshClipDeform::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeMeshClipDeform.h, строка 29 · function

```
const FNodeType * UE::Mutable::Private::NodeMeshClipDeform::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 29–29

```
29 Возвращает &StaticType
```

<a id="sym-529435"></a>

## UE::Mutable::Private::NodeMeshClipDeform::~NodeMeshClipDeform

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeMeshClipDeform.h, строка 34 · prototype

```
UE::Mutable::Private::NodeMeshClipDeform::~NodeMeshClipDeform()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529436"></a>

## UE::Mutable::Private::NodeMeshClipMorphPlane::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeMeshClipMorphPlane.h, строка 29 · function

```
const FNodeType * UE::Mutable::Private::NodeMeshClipMorphPlane::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 29–29

```
29 Возвращает &StaticType
```

<a id="sym-529437"></a>

## UE::Mutable::Private::NodeMeshClipMorphPlane::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeMeshClipMorphPlane.h, строка 30 · function

```
const FNodeType * UE::Mutable::Private::NodeMeshClipMorphPlane::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 30–30

```
30 Возвращает &StaticType
```

<a id="sym-529438"></a>

## UE::Mutable::Private::NodeMeshClipMorphPlane::GetSource

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeMeshClipMorphPlane.h, строка 37 · prototype

```
UE_API NodeMeshPtr UE::Mutable::Private::NodeMeshClipMorphPlane::GetSource() const
```

[Разбор связанной реализации](symbols-0533.md#sym-532604)

Комментарий исходника

```
! Source mesh to be clipped and morphed
```

<a id="sym-529439"></a>

## UE::Mutable::Private::NodeMeshClipMorphPlane::SetSource

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeMeshClipMorphPlane.h, строка 38 · prototype

```
UE_API void UE::Mutable::Private::NodeMeshClipMorphPlane::SetSource(NodeMesh *)
```

[Разбор связанной реализации](symbols-0533.md#sym-532605)

<a id="sym-529440"></a>

## UE::Mutable::Private::NodeMeshClipMorphPlane::SetPlane

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeMeshClipMorphPlane.h, строка 40 · prototype

```
UE_API void UE::Mutable::Private::NodeMeshClipMorphPlane::SetPlane(FVector3f Center,FVector3f Normal)
```

[Разбор связанной реализации](symbols-0533.md#sym-532606)

<a id="sym-529441"></a>

## UE::Mutable::Private::NodeMeshClipMorphPlane::SetParams

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeMeshClipMorphPlane.h, строка 41 · prototype

```
UE_API void UE::Mutable::Private::NodeMeshClipMorphPlane::SetParams(float dist,float factor)
```

[Разбор связанной реализации](symbols-0533.md#sym-532607)

<a id="sym-529442"></a>

## UE::Mutable::Private::NodeMeshClipMorphPlane::SetMorphEllipse

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeMeshClipMorphPlane.h, строка 42 · prototype

```
UE_API void UE::Mutable::Private::NodeMeshClipMorphPlane::SetMorphEllipse(float radius1,float radius2,float rotation)
```

[Разбор связанной реализации](symbols-0533.md#sym-532608)

<a id="sym-529443"></a>

## UE::Mutable::Private::NodeMeshClipMorphPlane::SetVertexSelectionBox

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeMeshClipMorphPlane.h, строка 47 · prototype

```
UE_API void UE::Mutable::Private::NodeMeshClipMorphPlane::SetVertexSelectionBox(FVector3f Center,FVector3f Radius)
```

[Разбор связанной реализации](symbols-0533.md#sym-532609)

Комментарий исходника

```
! Define an axis-aligned box that will select the vertices to be morphed.
! If this is not set, or the size of the box is 0, all vertices will be affected.
! Only one of Box or Bone Hierarchy can be used (the last one set)
```

<a id="sym-529444"></a>

## UE::Mutable::Private::NodeMeshClipMorphPlane::SetVertexSelectionBone

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeMeshClipMorphPlane.h, строка 51 · prototype

```
UE_API void UE::Mutable::Private::NodeMeshClipMorphPlane::SetVertexSelectionBone(FName BoneId,float maxEffectRadius)
```

[Разбор связанной реализации](symbols-0533.md#sym-532610)

Комментарий исходника

```
! Define the root bone of the subhierarchy of the mesh that will be affected.
! Only one of Box or Bone Hierarchy can be used (the last one set)
```

<a id="sym-529445"></a>

## UE::Mutable::Private::NodeMeshClipMorphPlane::~NodeMeshClipMorphPlane

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeMeshClipMorphPlane.h, строка 57 · prototype

```
UE::Mutable::Private::NodeMeshClipMorphPlane::~NodeMeshClipMorphPlane()
```

Явное объявление · строки 57–57

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529446"></a>

## UE::Mutable::Private::NodeMeshClipWithMesh::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeMeshClipWithMesh.h, строка 29 · function

```
const FNodeType * UE::Mutable::Private::NodeMeshClipWithMesh::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 29–29

```
29 Возвращает &StaticType
```

<a id="sym-529447"></a>

## UE::Mutable::Private::NodeMeshClipWithMesh::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeMeshClipWithMesh.h, строка 30 · function

```
const FNodeType * UE::Mutable::Private::NodeMeshClipWithMesh::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 30–30

```
30 Возвращает &StaticType
```

<a id="sym-529448"></a>

## UE::Mutable::Private::NodeMeshClipWithMesh::~NodeMeshClipWithMesh

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeMeshClipWithMesh.h, строка 35 · prototype

```
UE::Mutable::Private::NodeMeshClipWithMesh::~NodeMeshClipWithMesh()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529449"></a>

## UE::Mutable::Private::NodeMeshConstant::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeMeshConstant.h, строка 38 · function

```
const FNodeType * UE::Mutable::Private::NodeMeshConstant::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 38–38

```
38 Возвращает &StaticType
```

<a id="sym-529450"></a>

## UE::Mutable::Private::NodeMeshConstant::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeMeshConstant.h, строка 39 · function

```
const FNodeType * UE::Mutable::Private::NodeMeshConstant::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 39–39

```
39 Возвращает &StaticType
```

<a id="sym-529451"></a>

## UE::Mutable::Private::NodeMeshConstant::~NodeMeshConstant

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeMeshConstant.h, строка 44 · prototype

```
UE::Mutable::Private::NodeMeshConstant::~NodeMeshConstant()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529452"></a>

## UE::Mutable::Private::NodeMeshExternal::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeMeshExternal.h, строка 18 · function

```
const FNodeType * UE::Mutable::Private::NodeMeshExternal::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 18–18

```
18 Возвращает &StaticType
```

<a id="sym-529453"></a>

## UE::Mutable::Private::NodeMeshExternal::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeMeshExternal.h, строка 19 · function

```
const FNodeType * UE::Mutable::Private::NodeMeshExternal::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 19–19

```
19 Возвращает &StaticType
```

<a id="sym-529454"></a>

## UE::Mutable::Private::NodeMeshExternal::~NodeMeshExternal

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeMeshExternal.h, строка 23 · prototype

```
UE::Mutable::Private::NodeMeshExternal::~NodeMeshExternal()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529455"></a>

## UE::Mutable::Private::NodeMeshFormat::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeMeshFormat.h, строка 37 · function

```
const FNodeType * UE::Mutable::Private::NodeMeshFormat::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 37–37

```
37 Возвращает &StaticType
```

<a id="sym-529456"></a>

## UE::Mutable::Private::NodeMeshFormat::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeMeshFormat.h, строка 38 · function

```
const FNodeType * UE::Mutable::Private::NodeMeshFormat::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 38–38

```
38 Возвращает &StaticType
```

<a id="sym-529457"></a>

## UE::Mutable::Private::NodeMeshFormat::~NodeMeshFormat

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeMeshFormat.h, строка 43 · prototype

```
UE::Mutable::Private::NodeMeshFormat::~NodeMeshFormat()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529458"></a>

## UE::Mutable::Private::NodeMeshFragment::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeMeshFragment.h, строка 33 · function

```
const FNodeType * UE::Mutable::Private::NodeMeshFragment::GetType() const
```

Возвращает результат GetStaticType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–33

```
33 Возвращает GetStaticType()
```

<a id="sym-529459"></a>

## UE::Mutable::Private::NodeMeshFragment::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeMeshFragment.h, строка 34 · function

```
const FNodeType * UE::Mutable::Private::NodeMeshFragment::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 34–34

```
34 Возвращает &StaticType
```

<a id="sym-529460"></a>

## UE::Mutable::Private::NodeMeshFragment::~NodeMeshFragment

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeMeshFragment.h, строка 39 · prototype

```
UE::Mutable::Private::NodeMeshFragment::~NodeMeshFragment()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529461"></a>

## UE::Mutable::Private::NodeMeshMakeMorph::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeMeshMakeMorph.h, строка 29 · function

```
const FNodeType * UE::Mutable::Private::NodeMeshMakeMorph::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 29–29

```
29 Возвращает &StaticType
```

<a id="sym-529462"></a>

## UE::Mutable::Private::NodeMeshMakeMorph::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeMeshMakeMorph.h, строка 30 · function

```
const FNodeType * UE::Mutable::Private::NodeMeshMakeMorph::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 30–30

```
30 Возвращает &StaticType
```

<a id="sym-529463"></a>

## UE::Mutable::Private::NodeMeshMakeMorph::~NodeMeshMakeMorph

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeMeshMakeMorph.h, строка 35 · prototype

```
UE::Mutable::Private::NodeMeshMakeMorph::~NodeMeshMakeMorph()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529464"></a>

## UE::Mutable::Private::NodeMeshMorph::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeMeshMorph.h, строка 28 · function

```
const FNodeType * UE::Mutable::Private::NodeMeshMorph::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 28–28

```
28 Возвращает &StaticType
```

<a id="sym-529465"></a>

## UE::Mutable::Private::NodeMeshMorph::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeMeshMorph.h, строка 29 · function

```
const FNodeType * UE::Mutable::Private::NodeMeshMorph::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 29–29

```
29 Возвращает &StaticType
```

<a id="sym-529466"></a>

## UE::Mutable::Private::NodeMeshMorph::~NodeMeshMorph

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeMeshMorph.h, строка 34 · prototype

```
UE::Mutable::Private::NodeMeshMorph::~NodeMeshMorph()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529467"></a>

## UE::Mutable::Private::NodeMeshRemoveMesh::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeMeshRemoveMesh.h, строка 27 · function

```
const FNodeType * UE::Mutable::Private::NodeMeshRemoveMesh::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 27–27

```
27 Возвращает &StaticType
```

<a id="sym-529468"></a>

## UE::Mutable::Private::NodeMeshRemoveMesh::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeMeshRemoveMesh.h, строка 28 · function

```
const FNodeType * UE::Mutable::Private::NodeMeshRemoveMesh::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 28–28

```
28 Возвращает &StaticType
```

<a id="sym-529469"></a>

## UE::Mutable::Private::NodeMeshRemoveMesh::~NodeMeshRemoveMesh

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeMeshRemoveMesh.h, строка 33 · prototype

```
UE::Mutable::Private::NodeMeshRemoveMesh::~NodeMeshRemoveMesh()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529470"></a>

## UE::Mutable::Private::NodeMeshReshape::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeMeshReshape.h, строка 43 · function

```
const FNodeType * UE::Mutable::Private::NodeMeshReshape::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 43–43

```
43 Возвращает &StaticType
```

<a id="sym-529471"></a>

## UE::Mutable::Private::NodeMeshReshape::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeMeshReshape.h, строка 44 · function

```
const FNodeType * UE::Mutable::Private::NodeMeshReshape::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 44–44

```
44 Возвращает &StaticType
```

<a id="sym-529472"></a>

## UE::Mutable::Private::NodeMeshReshape::~NodeMeshReshape

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeMeshReshape.h, строка 49 · prototype

```
UE::Mutable::Private::NodeMeshReshape::~NodeMeshReshape()
```

Явное объявление · строки 49–49

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529473"></a>

## UE::Mutable::Private::NodeMeshSkeletalMeshObjectBreak::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeMeshSkeletalMeshObjectBreak.h, строка 40 · function

```
const FNodeType * UE::Mutable::Private::NodeMeshSkeletalMeshObjectBreak::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 40–40

```
40 Возвращает &StaticType
```

<a id="sym-529474"></a>

## UE::Mutable::Private::NodeMeshSkeletalMeshObjectBreak::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeMeshSkeletalMeshObjectBreak.h, строка 41 · function

```
const FNodeType * UE::Mutable::Private::NodeMeshSkeletalMeshObjectBreak::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 41–41

```
41 Возвращает &StaticType
```

<a id="sym-529475"></a>

## UE::Mutable::Private::NodeMeshSkeletalMeshObjectBreak::~NodeMeshSkeletalMeshObjectBreak

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeMeshSkeletalMeshObjectBreak.h, строка 45 · function

```
UE::Mutable::Private::NodeMeshSkeletalMeshObjectBreak::~NodeMeshSkeletalMeshObjectBreak()
```

AST · строки 45–45

```
45 Пустое тело функции.
```

<a id="sym-529476"></a>

## UE::Mutable::Private::NodeMeshSwitch::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeMeshSwitch.h, строка 26 · function

```
const FNodeType * UE::Mutable::Private::NodeMeshSwitch::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 26–26

```
26 Возвращает &StaticType
```

<a id="sym-529477"></a>

## UE::Mutable::Private::NodeMeshSwitch::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeMeshSwitch.h, строка 27 · function

```
const FNodeType * UE::Mutable::Private::NodeMeshSwitch::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 27–27

```
27 Возвращает &StaticType
```

<a id="sym-529478"></a>

## UE::Mutable::Private::NodeMeshSwitch::~NodeMeshSwitch

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeMeshSwitch.h, строка 32 · prototype

```
UE::Mutable::Private::NodeMeshSwitch::~NodeMeshSwitch()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529479"></a>

## UE::Mutable::Private::NodeMeshTable::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeMeshTable.h, строка 38 · function

```
const FNodeType * UE::Mutable::Private::NodeMeshTable::GetType() const
```

Возвращает результат GetStaticType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–38

```
38 Возвращает GetStaticType()
```

<a id="sym-529480"></a>

## UE::Mutable::Private::NodeMeshTable::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeMeshTable.h, строка 39 · function

```
const FNodeType * UE::Mutable::Private::NodeMeshTable::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 39–39

```
39 Возвращает &StaticType
```

<a id="sym-529481"></a>

## UE::Mutable::Private::NodeMeshTable::~NodeMeshTable

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeMeshTable.h, строка 44 · prototype

```
UE::Mutable::Private::NodeMeshTable::~NodeMeshTable()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529482"></a>

## UE::Mutable::Private::NodeMeshTransform::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeMeshTransform.h, строка 27 · function

```
const FNodeType * UE::Mutable::Private::NodeMeshTransform::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 27–27

```
27 Возвращает &StaticType
```

<a id="sym-529483"></a>

## UE::Mutable::Private::NodeMeshTransform::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeMeshTransform.h, строка 28 · function

```
const FNodeType * UE::Mutable::Private::NodeMeshTransform::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 28–28

```
28 Возвращает &StaticType
```

<a id="sym-529484"></a>

## UE::Mutable::Private::NodeMeshTransform::~NodeMeshTransform

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeMeshTransform.h, строка 33 · prototype

```
UE::Mutable::Private::NodeMeshTransform::~NodeMeshTransform()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529485"></a>

## UE::Mutable::Private::NodeMeshTransformInMesh::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeMeshTransformInMesh.h, строка 34 · function

```
const FNodeType * UE::Mutable::Private::NodeMeshTransformInMesh::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 34–34

```
34 Возвращает &StaticType
```

<a id="sym-529486"></a>

## UE::Mutable::Private::NodeMeshTransformInMesh::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeMeshTransformInMesh.h, строка 35 · function

```
const FNodeType * UE::Mutable::Private::NodeMeshTransformInMesh::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 35–35

```
35 Возвращает &StaticType
```

<a id="sym-529487"></a>

## UE::Mutable::Private::NodeMeshTransformInMesh::~NodeMeshTransformInMesh

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeMeshTransformInMesh.h, строка 40 · prototype

```
UE::Mutable::Private::NodeMeshTransformInMesh::~NodeMeshTransformInMesh()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529488"></a>

## UE::Mutable::Private::NodeMeshTransformWithBone::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeMeshTransformWithBone.h, строка 28 · function

```
const FNodeType * UE::Mutable::Private::NodeMeshTransformWithBone::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 28–28

```
28 Возвращает &StaticType
```

<a id="sym-529489"></a>

## UE::Mutable::Private::NodeMeshTransformWithBone::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeMeshTransformWithBone.h, строка 29 · function

```
const FNodeType * UE::Mutable::Private::NodeMeshTransformWithBone::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 29–29

```
29 Возвращает &StaticType
```

<a id="sym-529490"></a>

## UE::Mutable::Private::NodeMeshTransformWithBone::~NodeMeshTransformWithBone

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeMeshTransformWithBone.h, строка 34 · prototype

```
UE::Mutable::Private::NodeMeshTransformWithBone::~NodeMeshTransformWithBone()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529491"></a>

## UE::Mutable::Private::NodeMeshVariation::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeMeshVariation.h, строка 33 · function

```
const FNodeType * UE::Mutable::Private::NodeMeshVariation::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 33–33

```
33 Возвращает &StaticType
```

<a id="sym-529492"></a>

## UE::Mutable::Private::NodeMeshVariation::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeMeshVariation.h, строка 34 · function

```
const FNodeType * UE::Mutable::Private::NodeMeshVariation::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 34–34

```
34 Возвращает &StaticType
```

<a id="sym-529493"></a>

## UE::Mutable::Private::NodeMeshVariation::~NodeMeshVariation

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeMeshVariation.h, строка 39 · prototype

```
UE::Mutable::Private::NodeMeshVariation::~NodeMeshVariation()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529494"></a>

## UE::Mutable::Private::NodeModifier::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeModifier.h, строка 17 · function

```
const FNodeType * UE::Mutable::Private::NodeModifier::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 17–17

```
17 Возвращает &StaticType
```

<a id="sym-529495"></a>

## UE::Mutable::Private::NodeModifier::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeModifier.h, строка 18 · function

```
const FNodeType * UE::Mutable::Private::NodeModifier::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 18–18

```
18 Возвращает &StaticType
```

<a id="sym-529496"></a>

## UE::Mutable::Private::NodeModifier::~NodeModifier

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeModifier.h, строка 22 · prototype

```
UE::Mutable::Private::NodeModifier::~NodeModifier()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529497"></a>

## UE::Mutable::Private::NodeModifierSkeletalMeshMerge::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeModifierSkeletalMeshMerge.h, строка 24 · function

```
const FNodeType * UE::Mutable::Private::NodeModifierSkeletalMeshMerge::GetType() const
```

Возвращает результат GetStaticType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–24

```
24 Возвращает GetStaticType()
```

<a id="sym-529498"></a>

## UE::Mutable::Private::NodeModifierSkeletalMeshMerge::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeModifierSkeletalMeshMerge.h, строка 25 · function

```
const FNodeType * UE::Mutable::Private::NodeModifierSkeletalMeshMerge::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 25–25

```
25 Возвращает &StaticType
```

<a id="sym-529499"></a>

## UE::Mutable::Private::NodeModifierSkeletalMeshMerge::~NodeModifierSkeletalMeshMerge

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeModifierSkeletalMeshMerge.h, строка 29 · prototype

```
UE::Mutable::Private::NodeModifierSkeletalMeshMerge::~NodeModifierSkeletalMeshMerge()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529500"></a>

## UE::Mutable::Private::NodeObject::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeObject.h, строка 21 · function

```
const FNodeType * UE::Mutable::Private::NodeObject::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 21–21

```
21 Возвращает &StaticType
```

<a id="sym-529501"></a>

## UE::Mutable::Private::NodeObject::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeObject.h, строка 22 · function

```
const FNodeType * UE::Mutable::Private::NodeObject::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 22–22

```
22 Возвращает &StaticType
```

<a id="sym-529502"></a>

## UE::Mutable::Private::NodeObject::GetName

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeObject.h, строка 27 · prototype

```
const FString & UE::Mutable::Private::NodeObject::GetName() const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-529503"></a>

## UE::Mutable::Private::NodeObject::SetName

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeObject.h, строка 30 · prototype

```
void UE::Mutable::Private::NodeObject::SetName(const FString &)
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-529504"></a>

## UE::Mutable::Private::NodeObject::GetUid

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeObject.h, строка 33 · prototype

```
const FString & UE::Mutable::Private::NodeObject::GetUid() const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-529505"></a>

## UE::Mutable::Private::NodeObject::SetUid

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeObject.h, строка 36 · prototype

```
void UE::Mutable::Private::NodeObject::SetUid(const FString &)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-529506"></a>

## UE::Mutable::Private::NodeObject::~NodeObject

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeObject.h, строка 41 · prototype

```
UE::Mutable::Private::NodeObject::~NodeObject()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529507"></a>

## UE::Mutable::Private::NodeObjectGroup::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeObjectGroup.h, строка 56 · function

```
const FNodeType * UE::Mutable::Private::NodeObjectGroup::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 56–56

```
56 Возвращает &StaticType
```

<a id="sym-529508"></a>

## UE::Mutable::Private::NodeObjectGroup::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeObjectGroup.h, строка 57 · function

```
const FNodeType * UE::Mutable::Private::NodeObjectGroup::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 57–57

```
57 Возвращает &StaticType
```

<a id="sym-529509"></a>

## UE::Mutable::Private::NodeObjectGroup::GetName

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeObjectGroup.h, строка 60 · prototype

```
UE_API const FString & UE::Mutable::Private::NodeObjectGroup::GetName() const
```

[Разбор связанной реализации](symbols-0533.md#sym-532611)

Комментарий исходника

```
NodeObject Interface
```

<a id="sym-529510"></a>

## UE::Mutable::Private::NodeObjectGroup::SetName

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeObjectGroup.h, строка 61 · prototype

```
UE_API void UE::Mutable::Private::NodeObjectGroup::SetName(const FString &)
```

[Разбор связанной реализации](symbols-0533.md#sym-532612)

<a id="sym-529511"></a>

## UE::Mutable::Private::NodeObjectGroup::GetUid

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeObjectGroup.h, строка 62 · prototype

```
UE_API const FString & UE::Mutable::Private::NodeObjectGroup::GetUid() const
```

[Разбор связанной реализации](symbols-0533.md#sym-532613)

<a id="sym-529512"></a>

## UE::Mutable::Private::NodeObjectGroup::SetUid

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeObjectGroup.h, строка 63 · prototype

```
UE_API void UE::Mutable::Private::NodeObjectGroup::SetUid(const FString &)
```

[Разбор связанной реализации](symbols-0533.md#sym-532614)

<a id="sym-529513"></a>

## UE::Mutable::Private::NodeObjectGroup::~NodeObjectGroup

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeObjectGroup.h, строка 68 · prototype

```
UE::Mutable::Private::NodeObjectGroup::~NodeObjectGroup()
```

Явное объявление · строки 68–68

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529514"></a>

## UE::Mutable::Private::NodeObjectNew::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeObjectNew.h, строка 51 · function

```
const FNodeType * UE::Mutable::Private::NodeObjectNew::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 51–51

```
51 Возвращает &StaticType
```

<a id="sym-529515"></a>

## UE::Mutable::Private::NodeObjectNew::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeObjectNew.h, строка 52 · function

```
const FNodeType * UE::Mutable::Private::NodeObjectNew::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 52–52

```
52 Возвращает &StaticType
```

<a id="sym-529516"></a>

## UE::Mutable::Private::NodeObjectNew::GetName

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeObjectNew.h, строка 55 · prototype

```
UE_API const FString & UE::Mutable::Private::NodeObjectNew::GetName() const
```

[Разбор связанной реализации](symbols-0533.md#sym-532615)

Комментарий исходника

```
NodeObject Interface
```

<a id="sym-529517"></a>

## UE::Mutable::Private::NodeObjectNew::SetName

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeObjectNew.h, строка 56 · prototype

```
UE_API void UE::Mutable::Private::NodeObjectNew::SetName(const FString &)
```

[Разбор связанной реализации](symbols-0533.md#sym-532616)

<a id="sym-529518"></a>

## UE::Mutable::Private::NodeObjectNew::GetUid

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeObjectNew.h, строка 57 · prototype

```
UE_API const FString & UE::Mutable::Private::NodeObjectNew::GetUid() const
```

[Разбор связанной реализации](symbols-0533.md#sym-532617)

<a id="sym-529519"></a>

## UE::Mutable::Private::NodeObjectNew::SetUid

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeObjectNew.h, строка 58 · prototype

```
UE_API void UE::Mutable::Private::NodeObjectNew::SetUid(const FString &)
```

[Разбор связанной реализации](symbols-0533.md#sym-532618)

<a id="sym-529520"></a>

## UE::Mutable::Private::NodeObjectNew::GetStateCount

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeObjectNew.h, строка 63 · prototype

```
UE_API int32 UE::Mutable::Private::NodeObjectNew::GetStateCount() const
```

[Разбор связанной реализации](symbols-0533.md#sym-532619)

Комментарий исходника

```
! Set the number of states that the model can be in.
```

<a id="sym-529521"></a>

## UE::Mutable::Private::NodeObjectNew::SetStateCount

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeObjectNew.h, строка 64 · prototype

```
UE_API void UE::Mutable::Private::NodeObjectNew::SetStateCount(int32 c)
```

[Разбор связанной реализации](symbols-0533.md#sym-532620)

<a id="sym-529522"></a>

## UE::Mutable::Private::NodeObjectNew::SetStateName

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeObjectNew.h, строка 67 · prototype

```
UE_API void UE::Mutable::Private::NodeObjectNew::SetStateName(int32 s,const FString & n)
```

[Разбор связанной реализации](symbols-0533.md#sym-532621)

Комментарий исходника

```
! Set the name of a state
```

<a id="sym-529523"></a>

## UE::Mutable::Private::NodeObjectNew::HasStateParam

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeObjectNew.h, строка 70 · prototype

```
UE_API bool UE::Mutable::Private::NodeObjectNew::HasStateParam(int32 s,const FString & param) const
```

[Разбор связанной реализации](symbols-0533.md#sym-532622)

Комментарий исходника

```
! See if a state has a parameter as runtime.
```

<a id="sym-529524"></a>

## UE::Mutable::Private::NodeObjectNew::AddStateParam

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeObjectNew.h, строка 73 · prototype

```
UE_API void UE::Mutable::Private::NodeObjectNew::AddStateParam(int32 s,const FString & param)
```

[Разбор связанной реализации](symbols-0533.md#sym-532623)

Комментарий исходника

```
! Add a runtime parameter to the state.
```

<a id="sym-529525"></a>

## UE::Mutable::Private::NodeObjectNew::SetStateProperties

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeObjectNew.h, строка 76 · prototype

```
UE_API void UE::Mutable::Private::NodeObjectNew::SetStateProperties(int32 StateIndex,ETextureCompressionStrategy TextureCompressionStrategy,bool bOnlyFirstLOD,uint8 NumExtraLODsToBuildAfterFirstLOD)
```

[Разбор связанной реализации](symbols-0533.md#sym-532624)

Комментарий исходника

```
! Set the optimisation properties of a state
```

<a id="sym-529526"></a>

## UE::Mutable::Private::NodeObjectNew::AddExtensionDataNode

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeObjectNew.h, строка 82 · prototype

```
UE_API void UE::Mutable::Private::NodeObjectNew::AddExtensionDataNode(Ptr<NodeExtensionData> Node)
```

[Разбор связанной реализации](symbols-0533.md#sym-532625)

Комментарий исходника

```
! Connect a node that produces ExtensionData to be added to the final Instance, and provide a name to associate with the data
```

<a id="sym-529527"></a>

## UE::Mutable::Private::NodeObjectNew::~NodeObjectNew

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeObjectNew.h, строка 87 · prototype

```
UE::Mutable::Private::NodeObjectNew::~NodeObjectNew()
```

Явное объявление · строки 87–87

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529528"></a>

## UE::Mutable::Private::NodeProjector::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeProjector.h, строка 24 · function

```
const FNodeType * UE::Mutable::Private::NodeProjector::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 24–24

```
24 Возвращает &StaticType
```

<a id="sym-529529"></a>

## UE::Mutable::Private::NodeProjector::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeProjector.h, строка 25 · function

```
const FNodeType * UE::Mutable::Private::NodeProjector::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 25–25

```
25 Возвращает &StaticType
```

<a id="sym-529530"></a>

## UE::Mutable::Private::NodeProjector::~NodeProjector

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeProjector.h, строка 30 · prototype

```
UE::Mutable::Private::NodeProjector::~NodeProjector()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529531"></a>

## UE::Mutable::Private::NodeProjectorConstant::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeProjector.h, строка 54 · function

```
const FNodeType * UE::Mutable::Private::NodeProjectorConstant::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 54–54

```
54 Возвращает &StaticType
```

<a id="sym-529532"></a>

## UE::Mutable::Private::NodeProjectorConstant::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeProjector.h, строка 55 · function

```
const FNodeType * UE::Mutable::Private::NodeProjectorConstant::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 55–55

```
55 Возвращает &StaticType
```

<a id="sym-529533"></a>

## UE::Mutable::Private::NodeProjectorConstant::GetValue

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeProjector.h, строка 60 · prototype

```
UE_API void UE::Mutable::Private::NodeProjectorConstant::GetValue(EProjectorType * OutType,FVector3f * OutPos,FVector3f * OutDir,FVector3f * OutUp,FVector3f * OutScaleU,float * OutProjectionAngle) const
```

[Разбор связанной реализации](symbols-0533.md#sym-532626)

Комментарий исходника

```
! Get the value that this node returns
```

<a id="sym-529534"></a>

## UE::Mutable::Private::NodeProjectorConstant::SetValue

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeProjector.h, строка 68 · prototype

```
UE_API void UE::Mutable::Private::NodeProjectorConstant::SetValue(EProjectorType type,FVector3f pos,FVector3f dir,FVector3f up,FVector3f scale,float projectionAngle)
```

[Разбор связанной реализации](symbols-0533.md#sym-532627)

Комментарий исходника

```
! Set the value to be returned by this node
```

<a id="sym-529535"></a>

## UE::Mutable::Private::NodeProjectorConstant::~NodeProjectorConstant

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeProjector.h, строка 73 · prototype

```
UE::Mutable::Private::NodeProjectorConstant::~NodeProjectorConstant()
```

Явное объявление · строки 73–73

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529536"></a>

## UE::Mutable::Private::NodeProjectorParameter::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeProjector.h, строка 102 · function

```
const FNodeType * UE::Mutable::Private::NodeProjectorParameter::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 102–102

```
102 Возвращает &StaticType
```

<a id="sym-529537"></a>

## UE::Mutable::Private::NodeProjectorParameter::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeProjector.h, строка 103 · function

```
const FNodeType * UE::Mutable::Private::NodeProjectorParameter::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 103–103

```
103 Возвращает &StaticType
```

<a id="sym-529538"></a>

## UE::Mutable::Private::NodeProjectorParameter::SetName

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeProjector.h, строка 108 · prototype

```
UE_API void UE::Mutable::Private::NodeProjectorParameter::SetName(const FString &)
```

[Разбор связанной реализации](symbols-0533.md#sym-532628)

Комментарий исходника

```
! Set the name of the parameter.
```

<a id="sym-529539"></a>

## UE::Mutable::Private::NodeProjectorParameter::GetUid

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeProjector.h, строка 111 · prototype

```
UE_API const FString & UE::Mutable::Private::NodeProjectorParameter::GetUid() const
```

[Разбор связанной реализации](symbols-0533.md#sym-532629)

Комментарий исходника

```
! Get the uid of the parameter. It will be exposed in the final compiled data.
```

<a id="sym-529540"></a>

## UE::Mutable::Private::NodeProjectorParameter::SetUid

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeProjector.h, строка 112 · prototype

```
UE_API void UE::Mutable::Private::NodeProjectorParameter::SetUid(const FString &)
```

[Разбор связанной реализации](symbols-0533.md#sym-532630)

<a id="sym-529541"></a>

## UE::Mutable::Private::NodeProjectorParameter::SetDefaultValue

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeProjector.h, строка 115 · prototype

```
UE_API void UE::Mutable::Private::NodeProjectorParameter::SetDefaultValue(EProjectorType type,FVector3f pos,FVector3f dir,FVector3f up,FVector3f scale,float projectionAngle)
```

[Разбор связанной реализации](symbols-0533.md#sym-532631)

Комментарий исходника

```
! Set the default value of the parameter.
```

<a id="sym-529542"></a>

## UE::Mutable::Private::NodeProjectorParameter::SetRangeCount

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeProjector.h, строка 124 · prototype

```
UE_API void UE::Mutable::Private::NodeProjectorParameter::SetRangeCount(int32 i)
```

[Разбор связанной реализации](symbols-0533.md#sym-532632)

Комментарий исходника

```
! Set the number of ranges (dimensions) for this parameter.
! By default a parameter has 0 ranges, meaning it only has one value.
```

<a id="sym-529543"></a>

## UE::Mutable::Private::NodeProjectorParameter::SetRange

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeProjector.h, строка 125 · prototype

```
UE_API void UE::Mutable::Private::NodeProjectorParameter::SetRange(int32 i,Ptr<NodeRange> Range)
```

[Разбор связанной реализации](symbols-0533.md#sym-532633)

<a id="sym-529544"></a>

## UE::Mutable::Private::NodeProjectorParameter::~NodeProjectorParameter

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeProjector.h, строка 130 · prototype

```
UE::Mutable::Private::NodeProjectorParameter::~NodeProjectorParameter()
```

Явное объявление · строки 130–130

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529545"></a>

## UE::Mutable::Private::NodeRange::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeRange.h, строка 21 · function

```
const FNodeType * UE::Mutable::Private::NodeRange::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 21–21

```
21 Возвращает &StaticType
```

<a id="sym-529546"></a>

## UE::Mutable::Private::NodeRange::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeRange.h, строка 22 · function

```
const FNodeType * UE::Mutable::Private::NodeRange::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 22–22

```
22 Возвращает &StaticType
```

<a id="sym-529547"></a>

## UE::Mutable::Private::NodeRange::~NodeRange

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeRange.h, строка 27 · prototype

```
UE::Mutable::Private::NodeRange::~NodeRange()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529548"></a>

## UE::Mutable::Private::NodeRangeFromScalar::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeRangeFromScalar.h, строка 29 · function

```
const FNodeType * UE::Mutable::Private::NodeRangeFromScalar::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 29–29

```
29 Возвращает &StaticType
```

<a id="sym-529549"></a>

## UE::Mutable::Private::NodeRangeFromScalar::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeRangeFromScalar.h, строка 30 · function

```
const FNodeType * UE::Mutable::Private::NodeRangeFromScalar::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 30–30

```
30 Возвращает &StaticType
```

<a id="sym-529550"></a>

## UE::Mutable::Private::NodeRangeFromScalar::~NodeRangeFromScalar

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeRangeFromScalar.h, строка 35 · prototype

```
UE::Mutable::Private::NodeRangeFromScalar::~NodeRangeFromScalar()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529551"></a>

## UE::Mutable::Private::NodeScalar::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeScalar.h, строка 18 · function

```
const FNodeType * UE::Mutable::Private::NodeScalar::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 18–18

```
18 Возвращает &StaticType
```

<a id="sym-529552"></a>

## UE::Mutable::Private::NodeScalar::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeScalar.h, строка 19 · function

```
const FNodeType * UE::Mutable::Private::NodeScalar::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 19–19

```
19 Возвращает &StaticType
```

<a id="sym-529553"></a>

## UE::Mutable::Private::NodeScalar::~NodeScalar

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeScalar.h, строка 24 · prototype

```
UE::Mutable::Private::NodeScalar::~NodeScalar()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529554"></a>

## UE::Mutable::Private::NodeScalarArithmeticOperation::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeScalarArithmeticOperation.h, строка 37 · function

```
const FNodeType * UE::Mutable::Private::NodeScalarArithmeticOperation::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 37–37

```
37 Возвращает &StaticType
```

<a id="sym-529555"></a>

## UE::Mutable::Private::NodeScalarArithmeticOperation::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeScalarArithmeticOperation.h, строка 38 · function

```
const FNodeType * UE::Mutable::Private::NodeScalarArithmeticOperation::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 38–38

```
38 Возвращает &StaticType
```

<a id="sym-529556"></a>

## UE::Mutable::Private::NodeScalarArithmeticOperation::~NodeScalarArithmeticOperation

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeScalarArithmeticOperation.h, строка 43 · prototype

```
UE::Mutable::Private::NodeScalarArithmeticOperation::~NodeScalarArithmeticOperation()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529557"></a>

## UE::Mutable::Private::NodeScalarConstant::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeScalarConstant.h, строка 25 · function

```
const FNodeType * UE::Mutable::Private::NodeScalarConstant::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 25–25

```
25 Возвращает &StaticType
```

<a id="sym-529558"></a>

## UE::Mutable::Private::NodeScalarConstant::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeScalarConstant.h, строка 26 · function

```
const FNodeType * UE::Mutable::Private::NodeScalarConstant::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 26–26

```
26 Возвращает &StaticType
```

<a id="sym-529559"></a>

## UE::Mutable::Private::NodeScalarConstant::~NodeScalarConstant

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeScalarConstant.h, строка 31 · prototype

```
UE::Mutable::Private::NodeScalarConstant::~NodeScalarConstant()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529560"></a>

## UE::Mutable::Private::NodeScalarCurve::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeScalarCurve.h, строка 27 · function

```
const FNodeType * UE::Mutable::Private::NodeScalarCurve::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 27–27

```
27 Возвращает &StaticType
```

<a id="sym-529561"></a>

## UE::Mutable::Private::NodeScalarCurve::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeScalarCurve.h, строка 28 · function

```
const FNodeType * UE::Mutable::Private::NodeScalarCurve::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 28–28

```
28 Возвращает &StaticType
```

<a id="sym-529562"></a>

## UE::Mutable::Private::NodeScalarCurve::~NodeScalarCurve

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeScalarCurve.h, строка 33 · prototype

```
UE::Mutable::Private::NodeScalarCurve::~NodeScalarCurve()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529563"></a>

## UE::Mutable::Private::NodeScalarEnumParameter::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeScalarEnumParameter.h, строка 38 · function

```
const FNodeType * UE::Mutable::Private::NodeScalarEnumParameter::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 38–38

```
38 Возвращает &StaticType
```

<a id="sym-529564"></a>

## UE::Mutable::Private::NodeScalarEnumParameter::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeScalarEnumParameter.h, строка 39 · function

```
const FNodeType * UE::Mutable::Private::NodeScalarEnumParameter::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 39–39

```
39 Возвращает &StaticType
```

<a id="sym-529565"></a>

## UE::Mutable::Private::NodeScalarEnumParameter::~NodeScalarEnumParameter

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeScalarEnumParameter.h, строка 44 · prototype

```
UE::Mutable::Private::NodeScalarEnumParameter::~NodeScalarEnumParameter()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529566"></a>

## UE::Mutable::Private::NodeScalarExternal::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeScalarExternal.h, строка 18 · function

```
const FNodeType * UE::Mutable::Private::NodeScalarExternal::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 18–18

```
18 Возвращает &StaticType
```

<a id="sym-529567"></a>

## UE::Mutable::Private::NodeScalarExternal::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeScalarExternal.h, строка 19 · function

```
const FNodeType * UE::Mutable::Private::NodeScalarExternal::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 19–19

```
19 Возвращает &StaticType
```

<a id="sym-529568"></a>

## UE::Mutable::Private::NodeScalarExternal::~NodeScalarExternal

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeScalarExternal.h, строка 23 · prototype

```
UE::Mutable::Private::NodeScalarExternal::~NodeScalarExternal()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529569"></a>

## UE::Mutable::Private::NodeScalarMaterialBreak::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeScalarMaterialBreak.h, строка 26 · function

```
const FNodeType * UE::Mutable::Private::NodeScalarMaterialBreak::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 26–26

```
26 Возвращает &StaticType
```

<a id="sym-529570"></a>

## UE::Mutable::Private::NodeScalarMaterialBreak::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeScalarMaterialBreak.h, строка 27 · function

```
const FNodeType * UE::Mutable::Private::NodeScalarMaterialBreak::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 27–27

```
27 Возвращает &StaticType
```

<a id="sym-529571"></a>

## UE::Mutable::Private::NodeScalarMaterialBreak::~NodeScalarMaterialBreak

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeScalarMaterialBreak.h, строка 32 · prototype

```
UE::Mutable::Private::NodeScalarMaterialBreak::~NodeScalarMaterialBreak()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529572"></a>

## UE::Mutable::Private::NodeScalarParameter::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeScalarParameter.h, строка 31 · function

```
const FNodeType * UE::Mutable::Private::NodeScalarParameter::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 31–31

```
31 Возвращает &StaticType
```

<a id="sym-529573"></a>

## UE::Mutable::Private::NodeScalarParameter::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeScalarParameter.h, строка 32 · function

```
const FNodeType * UE::Mutable::Private::NodeScalarParameter::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 32–32

```
32 Возвращает &StaticType
```

<a id="sym-529574"></a>

## UE::Mutable::Private::NodeScalarParameter::~NodeScalarParameter

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeScalarParameter.h, строка 37 · prototype

```
UE::Mutable::Private::NodeScalarParameter::~NodeScalarParameter()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529575"></a>

## UE::Mutable::Private::NodeScalarSwitch::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeScalarSwitch.h, строка 27 · function

```
const FNodeType * UE::Mutable::Private::NodeScalarSwitch::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 27–27

```
27 Возвращает &StaticType
```

<a id="sym-529576"></a>

## UE::Mutable::Private::NodeScalarSwitch::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeScalarSwitch.h, строка 28 · function

```
const FNodeType * UE::Mutable::Private::NodeScalarSwitch::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 28–28

```
28 Возвращает &StaticType
```

<a id="sym-529577"></a>

## UE::Mutable::Private::NodeScalarSwitch::~NodeScalarSwitch

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeScalarSwitch.h, строка 33 · prototype

```
UE::Mutable::Private::NodeScalarSwitch::~NodeScalarSwitch()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529578"></a>

## UE::Mutable::Private::NodeScalarTable::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeScalarTable.h, строка 30 · function

```
const FNodeType * UE::Mutable::Private::NodeScalarTable::GetType() const
```

Возвращает результат GetStaticType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–30

```
30 Возвращает GetStaticType()
```

<a id="sym-529579"></a>

## UE::Mutable::Private::NodeScalarTable::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeScalarTable.h, строка 31 · function

```
const FNodeType * UE::Mutable::Private::NodeScalarTable::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 31–31

```
31 Возвращает &StaticType
```

<a id="sym-529580"></a>

## UE::Mutable::Private::NodeScalarTable::~NodeScalarTable

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeScalarTable.h, строка 36 · prototype

```
UE::Mutable::Private::NodeScalarTable::~NodeScalarTable()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529581"></a>

## UE::Mutable::Private::NodeScalarVariation::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeScalarVariation.h, строка 33 · function

```
const FNodeType * UE::Mutable::Private::NodeScalarVariation::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 33–33

```
33 Возвращает &StaticType
```

<a id="sym-529582"></a>

## UE::Mutable::Private::NodeScalarVariation::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeScalarVariation.h, строка 34 · function

```
const FNodeType * UE::Mutable::Private::NodeScalarVariation::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 34–34

```
34 Возвращает &StaticType
```

<a id="sym-529583"></a>

## UE::Mutable::Private::NodeScalarVariation::~NodeScalarVariation

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeScalarVariation.h, строка 39 · prototype

```
UE::Mutable::Private::NodeScalarVariation::~NodeScalarVariation()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529584"></a>

## UE::Mutable::Private::NodeSkeletalMesh::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeSkeletalMesh.h, строка 16 · function

```
const FNodeType * UE::Mutable::Private::NodeSkeletalMesh::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 16–16

```
16 Возвращает &StaticType
```

<a id="sym-529585"></a>

## UE::Mutable::Private::NodeSkeletalMesh::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeSkeletalMesh.h, строка 17 · function

```
const FNodeType * UE::Mutable::Private::NodeSkeletalMesh::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 17–17

```
17 Возвращает &StaticType
```

<a id="sym-529586"></a>

## UE::Mutable::Private::NodeSkeletalMesh::~NodeSkeletalMesh

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeSkeletalMesh.h, строка 20 · function

```
UE::Mutable::Private::NodeSkeletalMesh::~NodeSkeletalMesh()
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-529587"></a>

## UE::Mutable::Private::NodeSkeletalMeshClipWithSkeletalMesh::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeSkeletalMeshClipWithSkeletalMesh.h, строка 25 · function

```
const FNodeType * UE::Mutable::Private::NodeSkeletalMeshClipWithSkeletalMesh::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 25–25

```
25 Возвращает &StaticType
```

<a id="sym-529588"></a>

## UE::Mutable::Private::NodeSkeletalMeshClipWithSkeletalMesh::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeSkeletalMeshClipWithSkeletalMesh.h, строка 26 · function

```
const FNodeType * UE::Mutable::Private::NodeSkeletalMeshClipWithSkeletalMesh::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 26–26

```
26 Возвращает &StaticType
```

<a id="sym-529589"></a>

## UE::Mutable::Private::NodeSkeletalMeshClipWithSkeletalMesh::~NodeSkeletalMeshClipWithSkeletalMesh

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeSkeletalMeshClipWithSkeletalMesh.h, строка 31 · prototype

```
UE::Mutable::Private::NodeSkeletalMeshClipWithSkeletalMesh::~NodeSkeletalMeshClipWithSkeletalMesh()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529590"></a>

## UE::Mutable::Private::NodeSkeletalMeshConvert::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeSkeletalMeshConvert.h, строка 22 · function

```
const FNodeType * UE::Mutable::Private::NodeSkeletalMeshConvert::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 22–22

```
22 Возвращает &StaticType
```

<a id="sym-529591"></a>

## UE::Mutable::Private::NodeSkeletalMeshConvert::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeSkeletalMeshConvert.h, строка 23 · function

```
const FNodeType * UE::Mutable::Private::NodeSkeletalMeshConvert::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 23–23

```
23 Возвращает &StaticType
```

<a id="sym-529592"></a>

## UE::Mutable::Private::NodeSkeletalMeshConvert::~NodeSkeletalMeshConvert

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeSkeletalMeshConvert.h, строка 26 · function

```
UE::Mutable::Private::NodeSkeletalMeshConvert::~NodeSkeletalMeshConvert()
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-529593"></a>

## UE::Mutable::Private::NodeSkeletalMeshMerge::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeSkeletalMeshMerge.h, строка 27 · function

```
const FNodeType * UE::Mutable::Private::NodeSkeletalMeshMerge::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 27–27

```
27 Возвращает &StaticType
```

<a id="sym-529594"></a>

## UE::Mutable::Private::NodeSkeletalMeshMerge::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeSkeletalMeshMerge.h, строка 28 · function

```
const FNodeType * UE::Mutable::Private::NodeSkeletalMeshMerge::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 28–28

```
28 Возвращает &StaticType
```

<a id="sym-529595"></a>

## UE::Mutable::Private::NodeSkeletalMeshMerge::~NodeSkeletalMeshMerge

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeSkeletalMeshMerge.h, строка 31 · function

```
UE::Mutable::Private::NodeSkeletalMeshMerge::~NodeSkeletalMeshMerge()
```

AST · строки 31–31

```
31 Пустое тело функции.
```

<a id="sym-529596"></a>

## UE::Mutable::Private::NodeSkeletalMeshModify::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeSkeletalMeshModify.h, строка 29 · function

```
const FNodeType * UE::Mutable::Private::NodeSkeletalMeshModify::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 29–29

```
29 Возвращает &StaticType
```

<a id="sym-529597"></a>

## UE::Mutable::Private::NodeSkeletalMeshModify::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeSkeletalMeshModify.h, строка 30 · function

```
const FNodeType * UE::Mutable::Private::NodeSkeletalMeshModify::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 30–30

```
30 Возвращает &StaticType
```

<a id="sym-529598"></a>

## UE::Mutable::Private::NodeSkeletalMeshModify::~NodeSkeletalMeshModify

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeSkeletalMeshModify.h, строка 33 · function

```
UE::Mutable::Private::NodeSkeletalMeshModify::~NodeSkeletalMeshModify()
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-529599"></a>

## UE::Mutable::Private::NodeSkeletalMeshMorph::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeSkeletalMeshMorph.h, строка 26 · function

```
const FNodeType * UE::Mutable::Private::NodeSkeletalMeshMorph::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 26–26

```
26 Возвращает &StaticType
```

<a id="sym-529600"></a>

## UE::Mutable::Private::NodeSkeletalMeshMorph::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeSkeletalMeshMorph.h, строка 27 · function

```
const FNodeType * UE::Mutable::Private::NodeSkeletalMeshMorph::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 27–27

```
27 Возвращает &StaticType
```

<a id="sym-529601"></a>

## UE::Mutable::Private::NodeSkeletalMeshMorph::~NodeSkeletalMeshMorph

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeSkeletalMeshMorph.h, строка 32 · prototype

```
UE::Mutable::Private::NodeSkeletalMeshMorph::~NodeSkeletalMeshMorph()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529602"></a>

## UE::Mutable::Private::NodeSkeletalMeshNew::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeSkeletalMeshNew.h, строка 21 · function

```
const FNodeType * UE::Mutable::Private::NodeSkeletalMeshNew::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 21–21

```
21 Возвращает &StaticType
```

<a id="sym-529603"></a>

## UE::Mutable::Private::NodeSkeletalMeshNew::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeSkeletalMeshNew.h, строка 22 · function

```
const FNodeType * UE::Mutable::Private::NodeSkeletalMeshNew::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 22–22

```
22 Возвращает &StaticType
```

<a id="sym-529604"></a>

## UE::Mutable::Private::NodeSkeletalMeshNew::~NodeSkeletalMeshNew

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeSkeletalMeshNew.h, строка 25 · function

```
UE::Mutable::Private::NodeSkeletalMeshNew::~NodeSkeletalMeshNew()
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-529605"></a>

## UE::Mutable::Private::NodeSkeletalMeshObject::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeSkeletalMeshObject.h, строка 16 · function

```
const FNodeType * UE::Mutable::Private::NodeSkeletalMeshObject::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 16–16

```
16 Возвращает &StaticType
```

<a id="sym-529606"></a>

## UE::Mutable::Private::NodeSkeletalMeshObject::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeSkeletalMeshObject.h, строка 17 · function

```
const FNodeType * UE::Mutable::Private::NodeSkeletalMeshObject::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 17–17

```
17 Возвращает &StaticType
```

<a id="sym-529607"></a>

## UE::Mutable::Private::NodeSkeletalMeshObject::~NodeSkeletalMeshObject

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeSkeletalMeshObject.h, строка 20 · function

```
UE::Mutable::Private::NodeSkeletalMeshObject::~NodeSkeletalMeshObject()
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-529608"></a>

## UE::Mutable::Private::NodeSkeletalMeshObjectConvert::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeSkeletalMeshObjectConvert.h, строка 34 · function

```
const FNodeType * UE::Mutable::Private::NodeSkeletalMeshObjectConvert::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 34–34

```
34 Возвращает &StaticType
```

<a id="sym-529609"></a>

## UE::Mutable::Private::NodeSkeletalMeshObjectConvert::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeSkeletalMeshObjectConvert.h, строка 35 · function

```
const FNodeType * UE::Mutable::Private::NodeSkeletalMeshObjectConvert::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 35–35

```
35 Возвращает &StaticType
```

<a id="sym-529610"></a>

## UE::Mutable::Private::NodeSkeletalMeshObjectConvert::~NodeSkeletalMeshObjectConvert

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeSkeletalMeshObjectConvert.h, строка 38 · function

```
UE::Mutable::Private::NodeSkeletalMeshObjectConvert::~NodeSkeletalMeshObjectConvert()
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-529611"></a>

## UE::Mutable::Private::NodeSkeletalMeshObjectParameter::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeSkeletalMeshObjectParameter.h, строка 25 · function

```
const FNodeType * UE::Mutable::Private::NodeSkeletalMeshObjectParameter::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 25–25

```
25 Возвращает &StaticType
```

<a id="sym-529612"></a>

## UE::Mutable::Private::NodeSkeletalMeshObjectParameter::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeSkeletalMeshObjectParameter.h, строка 26 · function

```
const FNodeType * UE::Mutable::Private::NodeSkeletalMeshObjectParameter::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 26–26

```
26 Возвращает &StaticType
```

<a id="sym-529613"></a>

## UE::Mutable::Private::NodeSkeletalMeshObjectParameter::~NodeSkeletalMeshObjectParameter

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeSkeletalMeshObjectParameter.h, строка 28 · function

```
UE::Mutable::Private::NodeSkeletalMeshObjectParameter::~NodeSkeletalMeshObjectParameter()
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-529614"></a>

## UE::Mutable::Private::NodeSkeletalMeshObjectSwitch::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeSkeletalMeshObjectSwitch.h, строка 24 · function

```
const FNodeType * UE::Mutable::Private::NodeSkeletalMeshObjectSwitch::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 24–24

```
24 Возвращает &StaticType
```

<a id="sym-529615"></a>

## UE::Mutable::Private::NodeSkeletalMeshObjectSwitch::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeSkeletalMeshObjectSwitch.h, строка 25 · function

```
const FNodeType * UE::Mutable::Private::NodeSkeletalMeshObjectSwitch::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 25–25

```
25 Возвращает &StaticType
```

<a id="sym-529616"></a>

## UE::Mutable::Private::NodeSkeletalMeshObjectSwitch::~NodeSkeletalMeshObjectSwitch

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeSkeletalMeshObjectSwitch.h, строка 27 · function

```
UE::Mutable::Private::NodeSkeletalMeshObjectSwitch::~NodeSkeletalMeshObjectSwitch()
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-529617"></a>

## UE::Mutable::Private::NodeSkeletalMeshReshape::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeSkeletalMeshReshape.h, строка 42 · function

```
const FNodeType * UE::Mutable::Private::NodeSkeletalMeshReshape::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 42–42

```
42 Возвращает &StaticType
```

<a id="sym-529618"></a>

## UE::Mutable::Private::NodeSkeletalMeshReshape::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeSkeletalMeshReshape.h, строка 43 · function

```
const FNodeType * UE::Mutable::Private::NodeSkeletalMeshReshape::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 43–43

```
43 Возвращает &StaticType
```

<a id="sym-529619"></a>

## UE::Mutable::Private::NodeSkeletalMeshReshape::~NodeSkeletalMeshReshape

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeSkeletalMeshReshape.h, строка 48 · prototype

```
UE::Mutable::Private::NodeSkeletalMeshReshape::~NodeSkeletalMeshReshape()
```

Явное объявление · строки 48–48

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529620"></a>

## UE::Mutable::Private::NodeSkeletalMeshSwitch::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeSkeletalMeshSwitch.h, строка 25 · function

```
const FNodeType * UE::Mutable::Private::NodeSkeletalMeshSwitch::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 25–25

```
25 Возвращает &StaticType
```

<a id="sym-529621"></a>

## UE::Mutable::Private::NodeSkeletalMeshSwitch::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeSkeletalMeshSwitch.h, строка 26 · function

```
const FNodeType * UE::Mutable::Private::NodeSkeletalMeshSwitch::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 26–26

```
26 Возвращает &StaticType
```

<a id="sym-529622"></a>

## UE::Mutable::Private::NodeSkeletalMeshSwitch::~NodeSkeletalMeshSwitch

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeSkeletalMeshSwitch.h, строка 31 · prototype

```
UE::Mutable::Private::NodeSkeletalMeshSwitch::~NodeSkeletalMeshSwitch()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529623"></a>

## UE::Mutable::Private::NodeSkeletalMeshTransform::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeSkeletalMeshTransform.h, строка 28 · function

```
const FNodeType * UE::Mutable::Private::NodeSkeletalMeshTransform::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 28–28

```
28 Возвращает &StaticType
```

<a id="sym-529624"></a>

## UE::Mutable::Private::NodeSkeletalMeshTransform::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeSkeletalMeshTransform.h, строка 29 · function

```
const FNodeType * UE::Mutable::Private::NodeSkeletalMeshTransform::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 29–29

```
29 Возвращает &StaticType
```

<a id="sym-529625"></a>

## UE::Mutable::Private::NodeSkeletalMeshTransform::~NodeSkeletalMeshTransform

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeSkeletalMeshTransform.h, строка 33 · prototype

```
UE::Mutable::Private::NodeSkeletalMeshTransform::~NodeSkeletalMeshTransform()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529626"></a>

## UE::Mutable::Private::NodeSkeletalMeshTransformWithBone::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeSkeletalMeshTransformWithBone.h, строка 30 · function

```
const FNodeType * UE::Mutable::Private::NodeSkeletalMeshTransformWithBone::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 30–30

```
30 Возвращает &StaticType
```

<a id="sym-529627"></a>

## UE::Mutable::Private::NodeSkeletalMeshTransformWithBone::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeSkeletalMeshTransformWithBone.h, строка 31 · function

```
const FNodeType * UE::Mutable::Private::NodeSkeletalMeshTransformWithBone::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 31–31

```
31 Возвращает &StaticType
```

<a id="sym-529628"></a>

## UE::Mutable::Private::NodeSkeletalMeshTransformWithBone::~NodeSkeletalMeshTransformWithBone

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeSkeletalMeshTransformWithBone.h, строка 34 · function

```
UE::Mutable::Private::NodeSkeletalMeshTransformWithBone::~NodeSkeletalMeshTransformWithBone()
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-529629"></a>

## UE::Mutable::Private::NodeSkeletalMeshVariation::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeSkeletalMeshVariation.h, строка 30 · function

```
const FNodeType * UE::Mutable::Private::NodeSkeletalMeshVariation::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 30–30

```
30 Возвращает &StaticType
```

<a id="sym-529630"></a>

## UE::Mutable::Private::NodeSkeletalMeshVariation::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeSkeletalMeshVariation.h, строка 31 · function

```
const FNodeType * UE::Mutable::Private::NodeSkeletalMeshVariation::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 31–31

```
31 Возвращает &StaticType
```

<a id="sym-529631"></a>

## UE::Mutable::Private::NodeSkeletalMeshVariation::~NodeSkeletalMeshVariation

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeSkeletalMeshVariation.h, строка 36 · prototype

```
UE::Mutable::Private::NodeSkeletalMeshVariation::~NodeSkeletalMeshVariation()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529632"></a>

## UE::Mutable::Private::NodeString::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeString.h, строка 22 · function

```
const FNodeType * UE::Mutable::Private::NodeString::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 22–22

```
22 Возвращает &StaticType
```

<a id="sym-529633"></a>

## UE::Mutable::Private::NodeString::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeString.h, строка 23 · function

```
const FNodeType * UE::Mutable::Private::NodeString::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 23–23

```
23 Возвращает &StaticType
```

<a id="sym-529634"></a>

## UE::Mutable::Private::NodeString::~NodeString

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeString.h, строка 28 · prototype

```
UE::Mutable::Private::NodeString::~NodeString()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529635"></a>

## UE::Mutable::Private::NodeStringConstant::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeStringConstant.h, строка 26 · function

```
const FNodeType * UE::Mutable::Private::NodeStringConstant::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 26–26

```
26 Возвращает &StaticType
```

<a id="sym-529636"></a>

## UE::Mutable::Private::NodeStringConstant::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeStringConstant.h, строка 27 · function

```
const FNodeType * UE::Mutable::Private::NodeStringConstant::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 27–27

```
27 Возвращает &StaticType
```

<a id="sym-529637"></a>

## UE::Mutable::Private::NodeStringConstant::~NodeStringConstant

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeStringConstant.h, строка 32 · prototype

```
UE::Mutable::Private::NodeStringConstant::~NodeStringConstant()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529638"></a>

## UE::Mutable::Private::NodeStringParameter::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeStringParameter.h, строка 31 · function

```
const FNodeType * UE::Mutable::Private::NodeStringParameter::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 31–31

```
31 Возвращает &StaticType
```

<a id="sym-529639"></a>

## UE::Mutable::Private::NodeStringParameter::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeStringParameter.h, строка 32 · function

```
const FNodeType * UE::Mutable::Private::NodeStringParameter::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 32–32

```
32 Возвращает &StaticType
```

<a id="sym-529640"></a>

## UE::Mutable::Private::NodeStringParameter::~NodeStringParameter

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeStringParameter.h, строка 37 · prototype

```
UE::Mutable::Private::NodeStringParameter::~NodeStringParameter()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529641"></a>

## UE::Mutable::Private::NodeSurface::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeSurface.h, строка 28 · function

```
const FNodeType * UE::Mutable::Private::NodeSurface::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 28–28

```
28 Возвращает &StaticType
```

<a id="sym-529642"></a>

## UE::Mutable::Private::NodeSurface::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeSurface.h, строка 29 · function

```
const FNodeType * UE::Mutable::Private::NodeSurface::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 29–29

```
29 Возвращает &StaticType
```

<a id="sym-529643"></a>

## UE::Mutable::Private::NodeSurface::~NodeSurface

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeSurface.h, строка 34 · prototype

```
UE::Mutable::Private::NodeSurface::~NodeSurface()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529644"></a>

## UE::Mutable::Private::NodeSurfaceModifier::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeSurfaceModifier.h, строка 64 · function

```
const FNodeType * UE::Mutable::Private::NodeSurfaceModifier::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 64–64

```
64 Возвращает &StaticType
```

<a id="sym-529645"></a>

## UE::Mutable::Private::NodeSurfaceModifier::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeSurfaceModifier.h, строка 65 · function

```
const FNodeType * UE::Mutable::Private::NodeSurfaceModifier::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 65–65

```
65 Возвращает &StaticType
```

<a id="sym-529646"></a>

## UE::Mutable::Private::NodeSurfaceModifier::~NodeSurfaceModifier

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeSurfaceModifier.h, строка 70 · prototype

```
UE::Mutable::Private::NodeSurfaceModifier::~NodeSurfaceModifier()
```

Явное объявление · строки 70–70

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529647"></a>

## UE::Mutable::Private::NodeSurfaceModifierMeshClipDeform::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeSurfaceModifierMeshClipDeform.h, строка 33 · function

```
const FNodeType * UE::Mutable::Private::NodeSurfaceModifierMeshClipDeform::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 33–33

```
33 Возвращает &StaticType
```

<a id="sym-529648"></a>

## UE::Mutable::Private::NodeSurfaceModifierMeshClipDeform::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeSurfaceModifierMeshClipDeform.h, строка 34 · function

```
const FNodeType * UE::Mutable::Private::NodeSurfaceModifierMeshClipDeform::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 34–34

```
34 Возвращает &StaticType
```

<a id="sym-529649"></a>

## UE::Mutable::Private::NodeSurfaceModifierMeshClipDeform::~NodeSurfaceModifierMeshClipDeform

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeSurfaceModifierMeshClipDeform.h, строка 39 · prototype

```
UE::Mutable::Private::NodeSurfaceModifierMeshClipDeform::~NodeSurfaceModifierMeshClipDeform()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529650"></a>

## UE::Mutable::Private::NodeSurfaceModifierMeshClipMorphPlane::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeSurfaceModifierMeshClipMorphPlane.h, строка 56 · function

```
const FNodeType * UE::Mutable::Private::NodeSurfaceModifierMeshClipMorphPlane::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 56–56

```
56 Возвращает &StaticType
```

<a id="sym-529651"></a>

## UE::Mutable::Private::NodeSurfaceModifierMeshClipMorphPlane::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeSurfaceModifierMeshClipMorphPlane.h, строка 57 · function

```
const FNodeType * UE::Mutable::Private::NodeSurfaceModifierMeshClipMorphPlane::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 57–57

```
57 Возвращает &StaticType
```

<a id="sym-529652"></a>

## UE::Mutable::Private::NodeSurfaceModifierMeshClipMorphPlane::SetPlane

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeSurfaceModifierMeshClipMorphPlane.h, строка 63 · prototype

```
UE_API void UE::Mutable::Private::NodeSurfaceModifierMeshClipMorphPlane::SetPlane(FVector3f Center,FVector3f Normal)
```

[Разбор связанной реализации](symbols-0533.md#sym-532634)

<a id="sym-529653"></a>

## UE::Mutable::Private::NodeSurfaceModifierMeshClipMorphPlane::SetParams

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeSurfaceModifierMeshClipMorphPlane.h, строка 64 · prototype

```
UE_API void UE::Mutable::Private::NodeSurfaceModifierMeshClipMorphPlane::SetParams(float dist,float factor)
```

[Разбор связанной реализации](symbols-0533.md#sym-532635)

<a id="sym-529654"></a>

## UE::Mutable::Private::NodeSurfaceModifierMeshClipMorphPlane::SetMorphEllipse

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeSurfaceModifierMeshClipMorphPlane.h, строка 65 · prototype

```
UE_API void UE::Mutable::Private::NodeSurfaceModifierMeshClipMorphPlane::SetMorphEllipse(float radius1,float radius2,float rotation)
```

[Разбор связанной реализации](symbols-0533.md#sym-532636)

<a id="sym-529655"></a>

## UE::Mutable::Private::NodeSurfaceModifierMeshClipMorphPlane::SetVertexSelectionBox

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeSurfaceModifierMeshClipMorphPlane.h, строка 69 · prototype

```
UE_API void UE::Mutable::Private::NodeSurfaceModifierMeshClipMorphPlane::SetVertexSelectionBox(float centerX,float centerY,float centerZ,float radiusX,float radiusY,float radiusZ)
```

[Разбор связанной реализации](symbols-0533.md#sym-532637)

Комментарий исходника

```
! Define an axis-aligned box that will select the vertices to be morphed.
! Only one of Box or Bone Hierarchy can be used (the last one set)
```

<a id="sym-529656"></a>

## UE::Mutable::Private::NodeSurfaceModifierMeshClipMorphPlane::SetVertexSelectionBone

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeSurfaceModifierMeshClipMorphPlane.h, строка 73 · prototype

```
UE_API void UE::Mutable::Private::NodeSurfaceModifierMeshClipMorphPlane::SetVertexSelectionBone(FName BoneId,float maxEffectRadius)
```

[Разбор связанной реализации](symbols-0533.md#sym-532638)

Комментарий исходника

```
! Define the root bone of the subhierarchy of the mesh that will be affected.
! Only one of Box or Bone Hierarchy can be used (the last one set)
```

<a id="sym-529657"></a>

## UE::Mutable::Private::NodeSurfaceModifierMeshClipMorphPlane::~NodeSurfaceModifierMeshClipMorphPlane

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeSurfaceModifierMeshClipMorphPlane.h, строка 78 · prototype

```
UE::Mutable::Private::NodeSurfaceModifierMeshClipMorphPlane::~NodeSurfaceModifierMeshClipMorphPlane()
```

Явное объявление · строки 78–78

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529658"></a>

## UE::Mutable::Private::NodeSurfaceModifierMeshClipWithMesh::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeSurfaceModifierMeshClipWithMesh.h, строка 31 · function

```
const FNodeType * UE::Mutable::Private::NodeSurfaceModifierMeshClipWithMesh::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 31–31

```
31 Возвращает &StaticType
```

<a id="sym-529659"></a>

## UE::Mutable::Private::NodeSurfaceModifierMeshClipWithMesh::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeSurfaceModifierMeshClipWithMesh.h, строка 32 · function

```
const FNodeType * UE::Mutable::Private::NodeSurfaceModifierMeshClipWithMesh::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 32–32

```
32 Возвращает &StaticType
```

<a id="sym-529660"></a>

## UE::Mutable::Private::NodeSurfaceModifierMeshClipWithMesh::~NodeSurfaceModifierMeshClipWithMesh

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeSurfaceModifierMeshClipWithMesh.h, строка 37 · prototype

```
UE::Mutable::Private::NodeSurfaceModifierMeshClipWithMesh::~NodeSurfaceModifierMeshClipWithMesh()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529661"></a>

## UE::Mutable::Private::NodeSurfaceModifierMeshClipWithUVMask::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeSurfaceModifierMeshClipWithUVMask.h, строка 38 · function

```
const FNodeType * UE::Mutable::Private::NodeSurfaceModifierMeshClipWithUVMask::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 38–38

```
38 Возвращает &StaticType
```

<a id="sym-529662"></a>

## UE::Mutable::Private::NodeSurfaceModifierMeshClipWithUVMask::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeSurfaceModifierMeshClipWithUVMask.h, строка 39 · function

```
const FNodeType * UE::Mutable::Private::NodeSurfaceModifierMeshClipWithUVMask::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 39–39

```
39 Возвращает &StaticType
```

<a id="sym-529663"></a>

## UE::Mutable::Private::NodeSurfaceModifierMeshClipWithUVMask::~NodeSurfaceModifierMeshClipWithUVMask

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeSurfaceModifierMeshClipWithUVMask.h, строка 44 · prototype

```
UE::Mutable::Private::NodeSurfaceModifierMeshClipWithUVMask::~NodeSurfaceModifierMeshClipWithUVMask()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529664"></a>

## UE::Mutable::Private::NodeSurfaceModifierMeshTransformInMesh::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeSurfaceModifierMeshTransformInMesh.h, строка 30 · function

```
const FNodeType * UE::Mutable::Private::NodeSurfaceModifierMeshTransformInMesh::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 30–30

```
30 Возвращает &StaticType
```

<a id="sym-529665"></a>

## UE::Mutable::Private::NodeSurfaceModifierMeshTransformInMesh::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeSurfaceModifierMeshTransformInMesh.h, строка 31 · function

```
const FNodeType * UE::Mutable::Private::NodeSurfaceModifierMeshTransformInMesh::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 31–31

```
31 Возвращает &StaticType
```

<a id="sym-529666"></a>

## UE::Mutable::Private::NodeSurfaceModifierMeshTransformInMesh::~NodeSurfaceModifierMeshTransformInMesh

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeSurfaceModifierMeshTransformInMesh.h, строка 36 · prototype

```
UE::Mutable::Private::NodeSurfaceModifierMeshTransformInMesh::~NodeSurfaceModifierMeshTransformInMesh()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529667"></a>

## UE::Mutable::Private::NodeSurfaceModifierMeshTransformWithBone::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeSurfaceModifierMeshTransformWithBone.h, строка 33 · function

```
const FNodeType * UE::Mutable::Private::NodeSurfaceModifierMeshTransformWithBone::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 33–33

```
33 Возвращает &StaticType
```

<a id="sym-529668"></a>

## UE::Mutable::Private::NodeSurfaceModifierMeshTransformWithBone::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeSurfaceModifierMeshTransformWithBone.h, строка 34 · function

```
const FNodeType * UE::Mutable::Private::NodeSurfaceModifierMeshTransformWithBone::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 34–34

```
34 Возвращает &StaticType
```

<a id="sym-529669"></a>

## UE::Mutable::Private::NodeSurfaceModifierMeshTransformWithBone::~NodeSurfaceModifierMeshTransformWithBone

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeSurfaceModifierMeshTransformWithBone.h, строка 39 · prototype

```
UE::Mutable::Private::NodeSurfaceModifierMeshTransformWithBone::~NodeSurfaceModifierMeshTransformWithBone()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529670"></a>

## UE::Mutable::Private::NodeSurfaceModifierSurfaceEdit::NodeSurfaceModifierSurfaceEdit

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeSurfaceModifierSurfaceEdit.h, строка 83 · function

```
UE::Mutable::Private::NodeSurfaceModifierSurfaceEdit::NodeSurfaceModifierSurfaceEdit()
```

Выполняет присваивание bApplyBeforeNormalOperations из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 83–87

```
86 Записывает в bApplyBeforeNormalOperations значение false
```

<a id="sym-529671"></a>

## UE::Mutable::Private::NodeSurfaceModifierSurfaceEdit::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeSurfaceModifierSurfaceEdit.h, строка 90 · function

```
const FNodeType * UE::Mutable::Private::NodeSurfaceModifierSurfaceEdit::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 90–90

```
90 Возвращает &StaticType
```

<a id="sym-529672"></a>

## UE::Mutable::Private::NodeSurfaceModifierSurfaceEdit::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeSurfaceModifierSurfaceEdit.h, строка 91 · function

```
const FNodeType * UE::Mutable::Private::NodeSurfaceModifierSurfaceEdit::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 91–91

```
91 Возвращает &StaticType
```

<a id="sym-529673"></a>

## UE::Mutable::Private::NodeSurfaceModifierSurfaceEdit::~NodeSurfaceModifierSurfaceEdit

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeSurfaceModifierSurfaceEdit.h, строка 96 · prototype

```
UE::Mutable::Private::NodeSurfaceModifierSurfaceEdit::~NodeSurfaceModifierSurfaceEdit()
```

Явное объявление · строки 96–96

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529674"></a>

## UE::Mutable::Private::NodeSurfaceNew::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeSurfaceNew.h, строка 59 · function

```
const FNodeType * UE::Mutable::Private::NodeSurfaceNew::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 59–59

```
59 Возвращает &StaticType
```

<a id="sym-529675"></a>

## UE::Mutable::Private::NodeSurfaceNew::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeSurfaceNew.h, строка 60 · function

```
const FNodeType * UE::Mutable::Private::NodeSurfaceNew::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 60–60

```
60 Возвращает &StaticType
```

<a id="sym-529676"></a>

## UE::Mutable::Private::NodeSurfaceNew::~NodeSurfaceNew

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeSurfaceNew.h, строка 65 · prototype

```
UE::Mutable::Private::NodeSurfaceNew::~NodeSurfaceNew()
```

Явное объявление · строки 65–65

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529677"></a>

## UE::Mutable::Private::NodeSurfaceSwitch::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeSurfaceSwitch.h, строка 28 · function

```
const FNodeType * UE::Mutable::Private::NodeSurfaceSwitch::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 28–28

```
28 Возвращает &StaticType
```

<a id="sym-529678"></a>

## UE::Mutable::Private::NodeSurfaceSwitch::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeSurfaceSwitch.h, строка 29 · function

```
const FNodeType * UE::Mutable::Private::NodeSurfaceSwitch::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 29–29

```
29 Возвращает &StaticType
```

<a id="sym-529679"></a>

## UE::Mutable::Private::NodeSurfaceSwitch::~NodeSurfaceSwitch

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeSurfaceSwitch.h, строка 34 · prototype

```
UE::Mutable::Private::NodeSurfaceSwitch::~NodeSurfaceSwitch()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529680"></a>

## UE::Mutable::Private::NodeSurfaceVariation::GetType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeSurfaceVariation.h, строка 51 · function

```
const FNodeType * UE::Mutable::Private::NodeSurfaceVariation::GetType() const
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 51–51

```
51 Возвращает &StaticType
```

<a id="sym-529681"></a>

## UE::Mutable::Private::NodeSurfaceVariation::GetStaticType

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeSurfaceVariation.h, строка 52 · function

```
const FNodeType * UE::Mutable::Private::NodeSurfaceVariation::GetStaticType()
```

Применяет унарный оператор & к StaticType и возвращает результат.

AST · строки 52–52

```
52 Возвращает &StaticType
```

<a id="sym-529682"></a>

## UE::Mutable::Private::NodeSurfaceVariation::~NodeSurfaceVariation

Plugins/Mutable/Source/MutableTools/Internal/MuT/NodeSurfaceVariation.h, строка 57 · prototype

```
UE::Mutable::Private::NodeSurfaceVariation::~NodeSurfaceVariation()
```

Явное объявление · строки 57–57

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-529683"></a>

## UE::Mutable::Private::FTable::FTable

Plugins/Mutable/Source/MutableTools/Internal/MuT/Table.h, строка 40 · prototype

```
UE_API UE::Mutable::Private::FTable::FTable()
```

Реализация для этой записи пока не установлена.

<a id="sym-529684"></a>

## UE::Mutable::Private::FTable::SetName

Plugins/Mutable/Source/MutableTools/Internal/MuT/Table.h, строка 47 · prototype

```
UE_API void UE::Mutable::Private::FTable::SetName(const FString &)
```

[Разбор связанной реализации](symbols-0533.md#sym-532642)

Комментарий исходника

```
!
```

<a id="sym-529685"></a>

## UE::Mutable::Private::FTable::GetName

Plugins/Mutable/Source/MutableTools/Internal/MuT/Table.h, строка 48 · prototype

```
UE_API const FString & UE::Mutable::Private::FTable::GetName() const
```

[Разбор связанной реализации](symbols-0533.md#sym-532643)

<a id="sym-529686"></a>

## UE::Mutable::Private::FTable::AddColumn

Plugins/Mutable/Source/MutableTools/Internal/MuT/Table.h, строка 51 · prototype

```
UE_API int32 UE::Mutable::Private::FTable::AddColumn(const FString &,ETableColumnType)
```

[Разбор связанной реализации](symbols-0533.md#sym-532644)

Комментарий исходника

```
!
```

<a id="sym-529687"></a>

## UE::Mutable::Private::FTable::FindColumn

Plugins/Mutable/Source/MutableTools/Internal/MuT/Table.h, строка 54 · prototype

```
UE_API int32 UE::Mutable::Private::FTable::FindColumn(const FString &) const
```

[Разбор связанной реализации](symbols-0533.md#sym-532645)

Комментарий исходника

```
! Return the column index with the given name. -1 if not found.
```

<a id="sym-529688"></a>

## UE::Mutable::Private::FTable::AddRow

Plugins/Mutable/Source/MutableTools/Internal/MuT/Table.h, строка 57 · prototype

```
UE_API void UE::Mutable::Private::FTable::AddRow(uint32 id)
```

[Разбор связанной реализации](symbols-0533.md#sym-532646)

Комментарий исходника

```
!
```

<a id="sym-529689"></a>

## UE::Mutable::Private::FTable::SetCell

Plugins/Mutable/Source/MutableTools/Internal/MuT/Table.h, строка 60 · prototype

```
UE_API void UE::Mutable::Private::FTable::SetCell(int32 Column,uint32 RowId,int32 IntValue,const void * ErrorContext=nullptr)
```

[Разбор связанной реализации](symbols-0533.md#sym-532647)

Комментарий исходника

```
!
```

<a id="sym-529690"></a>

## UE::Mutable::Private::FTable::SetCell

Plugins/Mutable/Source/MutableTools/Internal/MuT/Table.h, строка 61 · prototype

```
UE_API void UE::Mutable::Private::FTable::SetCell(int32 Column,uint32 RowId,float Value,const void * ErrorContext=nullptr)
```

[Разбор связанной реализации](symbols-0533.md#sym-532648)

<a id="sym-529691"></a>

## UE::Mutable::Private::FTable::SetCell

Plugins/Mutable/Source/MutableTools/Internal/MuT/Table.h, строка 62 · prototype

```
UE_API void UE::Mutable::Private::FTable::SetCell(int32 Column,uint32 RowId,const FVector4f & Value,const void * ErrorContext=nullptr)
```

[Разбор связанной реализации](symbols-0533.md#sym-532649)

<a id="sym-529692"></a>

## UE::Mutable::Private::FTable::SetCell

Plugins/Mutable/Source/MutableTools/Internal/MuT/Table.h, строка 63 · prototype

```
UE_API void UE::Mutable::Private::FTable::SetCell(int32 Column,uint32 RowId,const UE::Mutable::Private::TManagedPtr<FImage> & Value,const void * ErrorContext=nullptr)
```

[Разбор связанной реализации](symbols-0533.md#sym-532650)

<a id="sym-529693"></a>

## UE::Mutable::Private::FTable::SetCell

Plugins/Mutable/Source/MutableTools/Internal/MuT/Table.h, строка 64 · prototype

```
UE_API void UE::Mutable::Private::FTable::SetCell(int32 Column,uint32 RowId,const UE::Mutable::Private::TManagedPtr<FMesh> & Value,const void * ErrorContext=nullptr)
```

[Разбор связанной реализации](symbols-0533.md#sym-532651)

<a id="sym-529694"></a>

## UE::Mutable::Private::FTable::SetCell

Plugins/Mutable/Source/MutableTools/Internal/MuT/Table.h, строка 65 · prototype

```
UE_API void UE::Mutable::Private::FTable::SetCell(int32 Column,uint32 RowId,const FString & Value,const void * ErrorContext=nullptr)
```

[Разбор связанной реализации](symbols-0533.md#sym-532652)

<a id="sym-529695"></a>

## UE::Mutable::Private::FTable::GetPrivate

Plugins/Mutable/Source/MutableTools/Internal/MuT/Table.h, строка 72 · prototype

```
UE_API Private * UE::Mutable::Private::FTable::GetPrivate() const
```

[Разбор связанной реализации](symbols-0533.md#sym-532641)

<a id="sym-529696"></a>

## UE::Mutable::Private::FTable::~FTable

Plugins/Mutable/Source/MutableTools/Internal/MuT/Table.h, строка 77 · prototype

```
UE_API UE::Mutable::Private::FTable::~FTable()
```

[Разбор связанной реализации](symbols-0533.md#sym-532640)

Комментарий исходника

```
Forbidden. Manage with the Ptr<> template.
```

<a id="sym-529697"></a>

## UE::Mutable::Private::FTable::Private::FindRow

Plugins/Mutable/Source/MutableTools/Internal/MuT/TablePrivate.h, строка 56 · function

```
int32 UE::Mutable::Private::FTable::Private::FindRow(uint32 id) const
```

AST · строки 56–69

```
58 Объявляет — int32 res = -1;
60 Цикл — for ( int32 r=0; res<0 && r<Rows.Num(); ++r )
62   Если ( Rows[r].Id==id )
64     Записывает в res значение (int32)r
68 Возвращает res
```

<a id="sym-529698"></a>

## PrepareUnrealCompression

Plugins/Mutable/Source/MutableTools/Internal/MuT/UnrealPixelFormatOverride.h, строка 14 · prototype

```
void PrepareUnrealCompression()
```

[Разбор связанной реализации](symbols-0533.md#sym-532654)

Комментарий исходника

```
This function needs to be called from the game thread before any call to UnrealPixelFormatFunc can be done.
```

<a id="sym-529699"></a>

## FillBuildSettingsFromMutableFormat

Plugins/Mutable/Source/MutableTools/Internal/MuT/UnrealPixelFormatOverride.h, строка 17 · prototype

```
void FillBuildSettingsFromMutableFormat(FTextureBuildSettings & Settings,bool & bOutHasAlpha,UE::Mutable::Private::EImageFormat Format)
```

[Разбор связанной реализации](symbols-0533.md#sym-532655)

<a id="sym-529700"></a>

## MutableToImageCore

Plugins/Mutable/Source/MutableTools/Internal/MuT/UnrealPixelFormatOverride.h, строка 20 · prototype

```
void MutableToImageCore(const UE::Mutable::Private::FImage * InMutable,FImage & CoreImage,int32 LOD,bool bSwizzleRGBHack)
```

[Разбор связанной реализации](symbols-0533.md#sym-532656)

<a id="sym-529701"></a>

## ImageCoreToMutable

Plugins/Mutable/Source/MutableTools/Internal/MuT/UnrealPixelFormatOverride.h, строка 23 · prototype

```
bool ImageCoreToMutable(const FCompressedImage2D & Compressed,UE::Mutable::Private::FImage * Mutable,int32 LOD)
```

[Разбор связанной реализации](symbols-0533.md#sym-532657)

<a id="sym-529702"></a>

## UnrealToMutablePixelFormat

Plugins/Mutable/Source/MutableTools/Internal/MuT/UnrealPixelFormatOverride.h, строка 26 · prototype

```
UE::Mutable::Private::EImageFormat UnrealToMutablePixelFormat(EPixelFormat PlatformFormat,bool bHasAlpha)
```

[Разбор связанной реализации](symbols-0533.md#sym-532658)

Комментарий исходника

```
Convert an Unreal platform pixel format to Mutable.
```

<a id="sym-529703"></a>

## QualityAndPerformanceFix

Plugins/Mutable/Source/MutableTools/Internal/MuT/UnrealPixelFormatOverride.h, строка 29 · prototype

```
UE::Mutable::Private::EImageFormat QualityAndPerformanceFix(UE::Mutable::Private::EImageFormat Format)
```

[Разбор связанной реализации](symbols-0533.md#sym-532659)

Комментарий исходника

```
Function that remaps some formats to the ones that provide more acceptable quality in Mutable.
```

<a id="sym-529704"></a>

## UnrealPixelFormatFunc

Plugins/Mutable/Source/MutableTools/Internal/MuT/UnrealPixelFormatOverride.h, строка 35 · prototype

```
void UnrealPixelFormatFunc(bool & bOutSuccess,int32 Quality,UE::Mutable::Private::FImage * Target,const UE::Mutable::Private::FImage * Source,int32 OnlyLOD)
```

[Разбор связанной реализации](symbols-0533.md#sym-532660)

Комментарий исходника

```
Try to convert an image using unreal's compression. If the format is not supported, it will return false in bOutSuccess.
Can be called from any thread.
PrepareUnrealCompression needs to be called from the game thread once prior to using this function.
```

<a id="sym-529705"></a>

## DebugImageDump

Plugins/Mutable/Source/MutableTools/Internal/MuT/UnrealPixelFormatOverride.h, строка 38 · prototype

```
void DebugImageDump(const UE::Mutable::Private::FImage *,const FString & FilePath)
```

[Разбор связанной реализации](symbols-0533.md#sym-532661)

Комментарий исходника

```
Debug export the given image to a temp file in the saved folder.
```

<a id="sym-529706"></a>

## UE::Mutable::Private::ASTChild::ASTChild

Plugins/Mutable/Source/MutableTools/Private/MuT/AST.cpp, строка 30 · function

```
UE::Mutable::Private::ASTChild::ASTChild(ASTOp * p,const Ptr<ASTOp> & c)
```

AST · строки 30–38

```
31 Инициализирует — : Parent(p) , Child(c)
34 Если (Parent && Child.get())
36   Вызывает AddParent()
```

<a id="sym-529707"></a>

## UE::Mutable::Private::ASTChild::ASTChild

Plugins/Mutable/Source/MutableTools/Private/MuT/AST.cpp, строка 40 · function

```
UE::Mutable::Private::ASTChild::ASTChild(const Ptr<ASTOp> & p,const Ptr<ASTOp> & c)
```

AST · строки 40–43

```
41 Инициализирует — : ASTChild(p.get(),c)
42 Пустое тело функции.
```

<a id="sym-529708"></a>

## UE::Mutable::Private::ASTChild::~ASTChild

Plugins/Mutable/Source/MutableTools/Private/MuT/AST.cpp, строка 45 · function

```
UE::Mutable::Private::ASTChild::~ASTChild()
```

AST · строки 45–51

```
47 Если (Child && Parent)
49   Вызывает ClearParent()
```

<a id="sym-529709"></a>

## UE::Mutable::Private::ASTChild::operator =

Plugins/Mutable/Source/MutableTools/Private/MuT/AST.cpp, строка 53 · function

```
ASTChild & UE::Mutable::Private::ASTChild::operator =(const Ptr<ASTOp> & c)
```

Границы Ctags · строки 53–71

```
55 Если (c!=Child)
57   Если (Child && Parent)
59     Вызывает ClearParent()
62   Записывает в Child значение c
64   Если (Child && Parent)
66     Вызывает AddParent()
70 Возвращает *this
```

<a id="sym-529710"></a>

## UE::Mutable::Private::ASTChild::operator =

Plugins/Mutable/Source/MutableTools/Private/MuT/AST.cpp, строка 73 · function

```
ASTChild & UE::Mutable::Private::ASTChild::operator =(ASTChild && rhs)
```

Границы Ctags · строки 73–82

```
75 Записывает в Parent значение rhs.Parent
76 Записывает в ParentIndexInChild значение rhs.ParentIndexInChild
77 Записывает в Child значение rhs.Child
78 Записывает в rhs.Parent значение nullptr
79 Вызывает rhs.Child.reset()
81 Возвращает *this
```

<a id="sym-529711"></a>

## UE::Mutable::Private::ASTOp::ForEachParent

Plugins/Mutable/Source/MutableTools/Private/MuT/AST.cpp, строка 89 · function

```
void UE::Mutable::Private::ASTOp::ForEachParent(const TFunctionRef<void (ASTOp *)> f) const
```

AST · строки 89–98

```
91 Перебор — for (ASTOp* Parent : Parents)
93   Если (Parent)
95     Вызывает f(Parent)
```

<a id="sym-529712"></a>

## UE::Mutable::Private::ASTOp::RemoveChildren

Plugins/Mutable/Source/MutableTools/Private/MuT/AST.cpp, строка 102 · function

```
void UE::Mutable::Private::ASTOp::RemoveChildren()
```

AST · строки 102–131

```
105 Объявляет — TArray<Ptr<ASTOp>> toDestroy;
108 Объявляет — TArray<ASTOp*> pending;
109 Вызывает pending.Reserve(1024)
110 Вызывает pending.Add(this)
112 Цикл с условием — while (pending.Num())
114   Объявляет — ASTOp* n = pending.Pop(EAllowShrinking::No);
116   Вызывает n->ForEachChild( [&](ASTChild& c) { if (c) { // Are we clearing the last reference? if (c.child()->IsUnique()) { toDestroy.Add(c.child()); pending.Add(c.child().get()); } c = nullptr; } })
```

<a id="sym-529713"></a>

## UE::Mutable::Private::ASTOp::RemoveChildren::__anon14d2d2210102

Plugins/Mutable/Source/MutableTools/Private/MuT/AST.cpp, строка 117 · function

```
UE::Mutable::Private::ASTOp::RemoveChildren::__anon14d2d2210102(ASTChild& c)
```

Лямбда AST · строки 117–129

```
116 Захват лямбды — [&]
118 Если (c)
121   Если (c.child()->IsUnique())
123     Вызывает toDestroy.Add(c.child())
124     Вызывает pending.Add(c.child().get())
127   Записывает в c значение nullptr
```

<a id="sym-529714"></a>

## UE::Mutable::Private::ASTOp::Assert

Plugins/Mutable/Source/MutableTools/Private/MuT/AST.cpp, строка 135 · function

```
void UE::Mutable::Private::ASTOp::Assert()
```

AST · строки 135–176

```
139 Вызывает ForEachParent( [&](ASTOp*parent) { if(parent) { bool foundInParent = false; parent->ForEachChild([&](ASTChild&c) { if (c && c.Child.get()==this) { foundInParent = true; } }); // If we hit this, we have a parent that doesn't know us. check(foundInParent); } })
158 Вызывает ForEachChild( [this](ASTChild&c) { if(c) { // The child must have us as the parent. // bool found = false; // c.child()->ForEachParent( [&](ASTOp* childParent) // { // if (childParent==this) // { // found = true; // } // }); // check(found); check( c.ParentIndexInChild < c.child()->Parents.Num() ); check( c.child()->Parents[c.ParentIndexInChild]==this ); } })
```

<a id="sym-529715"></a>

## UE::Mutable::Private::ASTOp::Assert::__anon14d2d2210202

Plugins/Mutable/Source/MutableTools/Private/MuT/AST.cpp, строка 140 · function

```
UE::Mutable::Private::ASTOp::Assert::__anon14d2d2210202(ASTOp*parent)
```

Лямбда AST · строки 140–155

```
139 Захват лямбды — [&]
141 Если (parent)
143   Объявляет — bool foundInParent = false;
144   Вызывает parent->ForEachChild([&](ASTChild&c) { if (c && c.Child.get()==this) { foundInParent = true; } })
153   Вызывает check(foundInParent)
```

<a id="sym-529716"></a>

## UE::Mutable::Private::ASTOp::Assert::__anon14d2d2210202::__anon14d2d2210302

Plugins/Mutable/Source/MutableTools/Private/MuT/AST.cpp, строка 145 · function

```
UE::Mutable::Private::ASTOp::Assert::__anon14d2d2210202::__anon14d2d2210302(ASTChild&c)
```

Лямбда AST · строки 145–150

```
144 Захват лямбды — [&]
146 Если (c && c.Child.get()==this)
148   Записывает в foundInParent значение true
```

<a id="sym-529717"></a>

## UE::Mutable::Private::ASTOp::Assert::__anon14d2d2210402

Plugins/Mutable/Source/MutableTools/Private/MuT/AST.cpp, строка 159 · function

```
UE::Mutable::Private::ASTOp::Assert::__anon14d2d2210402(ASTChild&c)
```

Лямбда AST · строки 159–175

```
158 Захват лямбды — [this]
160 Если (c)
172   Вызывает check( c.ParentIndexInChild < c.child()->Parents.Num() )
173   Вызывает check( c.child()->Parents[c.ParentIndexInChild]==this )
```

<a id="sym-529718"></a>

## UE::Mutable::Private::ASTOp::operator ==

Plugins/Mutable/Source/MutableTools/Private/MuT/AST.cpp, строка 180 · function

```
bool UE::Mutable::Private::ASTOp::operator ==(const ASTOp & other) const
```

Возвращает результат IsEqual с аргументами other. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 180–186

```
185 Возвращает IsEqual(other)
```

<a id="sym-529719"></a>

## UE::Mutable::Private::ASTOp::FullAssert

Plugins/Mutable/Source/MutableTools/Private/MuT/AST.cpp, строка 190 · function

```
void UE::Mutable::Private::ASTOp::FullAssert(const TArray<Ptr<ASTOp>> & Roots)
```

AST · строки 190–198

```
192 Вызывает MUTABLE_CPUPROFILER_SCOPE(AST_FullAssert)
193 Вызывает Traverse_TopDown_Unique_Imprecise(Roots, [](const Ptr<ASTOp>& n) { n->Assert(); return true; })
```

<a id="sym-529720"></a>

## UE::Mutable::Private::ASTOp::FullAssert::__anon14d2d2210502

Plugins/Mutable/Source/MutableTools/Private/MuT/AST.cpp, строка 194 · function

```
UE::Mutable::Private::ASTOp::FullAssert::__anon14d2d2210502(const Ptr<ASTOp>& n)
```

Лямбда AST · строки 194–197

```
193 Захват лямбды — []
195 Вызывает n->Assert()
196 Возвращает true
```

<a id="sym-529721"></a>

## UE::Mutable::Private::ASTOp::CountNodes

Plugins/Mutable/Source/MutableTools/Private/MuT/AST.cpp, строка 201 · function

```
int32 UE::Mutable::Private::ASTOp::CountNodes(const TArray<Ptr<ASTOp>> & Roots)
```

AST · строки 201–211

```
203 Вызывает MUTABLE_CPUPROFILER_SCOPE(AST_CountNodes)
204 Объявляет — int32 Count=0;
205 Вызывает Traverse_TopRandom_Unique_NonReentrant(Roots, [&](const Ptr<ASTOp>&) { ++Count; return true; })
210 Возвращает Count
```

<a id="sym-529722"></a>

## UE::Mutable::Private::ASTOp::CountNodes::__anon14d2d2210602

Plugins/Mutable/Source/MutableTools/Private/MuT/AST.cpp, строка 206 · function

```
UE::Mutable::Private::ASTOp::CountNodes::__anon14d2d2210602(const Ptr<ASTOp>&)
```

Лямбда AST · строки 206–209

```
205 Захват лямбды — [&]
207 Операция — ++Count
208 Возвращает true
```

<a id="sym-529723"></a>

## UE::Mutable::Private::ASTOp::DeepClone

Plugins/Mutable/Source/MutableTools/Private/MuT/AST.cpp, строка 215 · function

```
UE::Mutable::Private::Ptr<ASTOp> UE::Mutable::Private::ASTOp::DeepClone(const Ptr<ASTOp> & root)
```

AST · строки 215–242

```
217 Вызывает MUTABLE_CPUPROFILER_SCOPE(AST_DeepClone)
219 Объявляет — TMap<Ptr<const ASTOp>,Ptr<ASTOp>> Visited;
221 Объявляет — MapChildFunc m = [&](const Ptr<ASTOp>&n) { if (!n) { return Ptr<ASTOp>(); } const Ptr<ASTOp>* it = Visited.Find(n); check(it); return *it; };
232 Объявляет — Ptr<ASTOp> r = root;
233 Вызывает Traverse_BottomUp_Unique( r, [&](Ptr<ASTOp> Op) { Ptr<ASTOp> Cloned = Op->Clone( m ); Visited.Add(Op, Cloned); })
239 Объявляет — const Ptr<ASTOp>* it = Visited.Find(r);
240 Вызывает check(it)
241 Возвращает *it
```

<a id="sym-529724"></a>

## UE::Mutable::Private::ASTOp::DeepClone::__anon14d2d2210702

Plugins/Mutable/Source/MutableTools/Private/MuT/AST.cpp, строка 222 · function

```
UE::Mutable::Private::ASTOp::DeepClone::__anon14d2d2210702(const Ptr<ASTOp>&n)
```

Лямбда AST · строки 222–230

```
221 Захват лямбды — [&]
223 Если (!n)
225   Возвращает Ptr<ASTOp>()
227 Объявляет — const Ptr<ASTOp>* it = Visited.Find(n);
228 Вызывает check(it)
229 Возвращает *it
```

<a id="sym-529725"></a>

## UE::Mutable::Private::ASTOp::DeepClone::__anon14d2d2210802

Plugins/Mutable/Source/MutableTools/Private/MuT/AST.cpp, строка 234 · function

```
UE::Mutable::Private::ASTOp::DeepClone::__anon14d2d2210802(Ptr<ASTOp> Op)
```

Лямбда AST · строки 234–237

```
233 Захват лямбды — [&]
235 Объявляет — Ptr<ASTOp> Cloned = Op->Clone( m );
236 Вызывает Visited.Add(Op, Cloned)
```

<a id="sym-529726"></a>

## UE::Mutable::Private::ASTOp::FullLink

Plugins/Mutable/Source/MutableTools/Private/MuT/AST.cpp, строка 246 · function

```
FOperation::ADDRESS UE::Mutable::Private::ASTOp::FullLink(Ptr<ASTOp> & Root,FProgram & Program,FLinkerOptions * Options)
```

AST · строки 246–269

```
248 Вызывает MUTABLE_CPUPROFILER_SCOPE(AST_FullLink)
250 Объявляет — auto Link = [&Program, Options](const Ptr<ASTOp>& Node) { Node->Link(Program, Options); check(!(GetAddressDataType(Node->LinkedAddress) == EDataType::None) || Node->LinkedAddress == 0); };
256 Объявляет — auto Accept = [](const Ptr<const ASTOp>& Node) { return Node->LinkedAddress == 0; };
261 Вызывает Traverse_BottomUp_Unique(Root, Link, Accept)
263 Объявляет — FOperation::ADDRESS Result = Root->LinkedAddress;
266 Записывает в Root значение nullptr
268 Возвращает Result
```

<a id="sym-529727"></a>

## UE::Mutable::Private::ASTOp::FullLink::__anon14d2d2210902

Plugins/Mutable/Source/MutableTools/Private/MuT/AST.cpp, строка 251 · function

```
UE::Mutable::Private::ASTOp::FullLink::__anon14d2d2210902(const Ptr<ASTOp>& Node)
```

Лямбда AST · строки 251–254

```
250 Захват лямбды — [&Program, Options]
252 Вызывает Node->Link(Program, Options)
253 Вызывает check(!(GetAddressDataType(Node->LinkedAddress) == EDataType::None) || Node->LinkedAddress == 0)
```

<a id="sym-529728"></a>

## UE::Mutable::Private::ASTOp::FullLink::__anon14d2d2210a02

Plugins/Mutable/Source/MutableTools/Private/MuT/AST.cpp, строка 257 · function

```
UE::Mutable::Private::ASTOp::FullLink::__anon14d2d2210a02(const Ptr<const ASTOp>& Node)
```

Лямбда AST · строки 257–259

```
256 Захват лямбды — []
258 Возвращает Node->LinkedAddress == 0
```

<a id="sym-529729"></a>

## UE::Mutable::Private::ASTOp::LogHistogram

Plugins/Mutable/Source/MutableTools/Private/MuT/AST.cpp, строка 273 · function

```
void UE::Mutable::Private::ASTOp::LogHistogram(ASTOpList & roots)
```

AST · строки 273–340

```
275 Операция — (void)roots
```

<a id="sym-529730"></a>

## UE::Mutable::Private::ASTOp::Traverse_TopDown_Unique

Plugins/Mutable/Source/MutableTools/Private/MuT/AST.cpp, строка 344 · function

```
void UE::Mutable::Private::ASTOp::Traverse_TopDown_Unique(const TArray<Ptr<ASTOp>> & roots,TFunctionRef<bool (Ptr<ASTOp> &)> f)
```

AST · строки 344–414

```
346 Объявляет — TQueue<Ptr<ASTOp>> pending;
347 Перебор — for (const Ptr<ASTOp>& r : roots)
349   Вызывает pending.Enqueue(r)
352 Объявляет — TSet<Ptr<const ASTOp>> traversed;
355 Перебор — for (const Ptr<ASTOp>& r: roots)
357   Вызывает r->ForEachParent( [&]( const ASTOp* parent ) { // If the parent is also a root, we will want to process it. if ( !roots.Contains(parent) ) { traversed.Add( parent ); } })
367 Цикл с условием — while (!pending.IsEmpty())
369   Объявляет — Ptr<ASTOp> pCurrent;
370   Вызывает pending.Dequeue(pCurrent)
371   Если (!pCurrent)
373     Переходит к следующей итерации — continue;
377   Объявляет — bool parentsTraversed = true;
379   Вызывает pCurrent->ForEachParent( [&]( const ASTOp* parent ) { if (!traversed.Contains(parent)) { // \todo Is the parent in the relevant subtree? parentsTraversed = false; } })
390   Если (!parentsTraversed)
392     Вызывает pending.Enqueue(pCurrent)
394   Иначе
394     Если (!traversed.Contains(pCurrent))
396       Вызывает traversed.Add(pCurrent)
399       Объявляет — bool recurse = f(pCurrent);
402       Если (recurse)
404         Вызывает pCurrent->ForEachChild([&]( ASTChild& c ) { if (c && !traversed.Contains(c.Child)) { pending.Enqueue( c.Child ); } })
```

<a id="sym-529731"></a>

## UE::Mutable::Private::ASTOp::Traverse_TopDown_Unique::__anon14d2d2210b02

Plugins/Mutable/Source/MutableTools/Private/MuT/AST.cpp, строка 358 · function

```
UE::Mutable::Private::ASTOp::Traverse_TopDown_Unique::__anon14d2d2210b02( const ASTOp* parent )
```

Лямбда AST · строки 358–364

```
357 Захват лямбды — [&]
360 Если ( !roots.Contains(parent) )
362   Вызывает traversed.Add( parent )
```

<a id="sym-529732"></a>

## UE::Mutable::Private::ASTOp::Traverse_TopDown_Unique::__anon14d2d2210c02

Plugins/Mutable/Source/MutableTools/Private/MuT/AST.cpp, строка 380 · function

```
UE::Mutable::Private::ASTOp::Traverse_TopDown_Unique::__anon14d2d2210c02( const ASTOp* parent )
```

Лямбда AST · строки 380–388

```
379 Захват лямбды — [&]
381 Если (!traversed.Contains(parent))
386   Записывает в parentsTraversed значение false
```

<a id="sym-529733"></a>

## UE::Mutable::Private::ASTOp::Traverse_TopDown_Unique::__anon14d2d2210d02

Plugins/Mutable/Source/MutableTools/Private/MuT/AST.cpp, строка 405 · function

```
UE::Mutable::Private::ASTOp::Traverse_TopDown_Unique::__anon14d2d2210d02( ASTChild& c )
```

Лямбда AST · строки 405–410

```
404 Захват лямбды — [&]
406 Если (c && !traversed.Contains(c.Child))
408   Вызывает pending.Enqueue( c.Child )
```

<a id="sym-529734"></a>

## UE::Mutable::Private::ASTOp::Traverse_TopDown_Unique_Imprecise

Plugins/Mutable/Source/MutableTools/Private/MuT/AST.cpp, строка 418 · function

```
void UE::Mutable::Private::ASTOp::Traverse_TopDown_Unique_Imprecise(const TArray<Ptr<ASTOp>> & roots,TFunctionRef<bool (Ptr<ASTOp> &)> f)
```

AST · строки 418–454

```
420 Объявляет — TQueue<Ptr<ASTOp>> pending;
421 Перебор — for (const Ptr<ASTOp>& r : roots)
423   Вызывает pending.Enqueue(r)
426 Объявляет — TSet<Ptr<const ASTOp>> traversed;
428 Цикл с условием — while (!pending.IsEmpty())
430   Объявляет — Ptr<ASTOp> pCurrent;
431   Вызывает pending.Dequeue(pCurrent)
434   Если (pCurrent && !traversed.Contains(pCurrent))
436     Вызывает traversed.Add(pCurrent)
439     Объявляет — bool recurse = f(pCurrent);
442     Если (recurse)
444       Вызывает pCurrent->ForEachChild([&]( ASTChild& c ) { if (c && !traversed.Contains(c.Child)) { pending.Enqueue( c.Child ); } })
```

<a id="sym-529735"></a>

## UE::Mutable::Private::ASTOp::Traverse_TopDown_Unique_Imprecise::__anon14d2d2210e02

Plugins/Mutable/Source/MutableTools/Private/MuT/AST.cpp, строка 445 · function

```
UE::Mutable::Private::ASTOp::Traverse_TopDown_Unique_Imprecise::__anon14d2d2210e02( ASTChild& c )
```

Лямбда AST · строки 445–450

```
444 Захват лямбды — [&]
446 Если (c && !traversed.Contains(c.Child))
448   Вызывает pending.Enqueue( c.Child )
```

<a id="sym-529736"></a>

## UE::Mutable::Private::ASTOp::Traverse_TopRandom_Unique_NonReentrant

Plugins/Mutable/Source/MutableTools/Private/MuT/AST.cpp, строка 458 · function

```
void UE::Mutable::Private::ASTOp::Traverse_TopRandom_Unique_NonReentrant(const TArray<Ptr<ASTOp>> & roots,TFunctionRef<bool (Ptr<ASTOp> &)> f)
```

AST · строки 458–503

```
461 Объявляет — ASTOpList pending;
463 Объявляет — uint32 traverseIndex = s_lastTraverseIndex++;
465 Перебор — for (const Ptr<ASTOp>& r:roots)
467   Если (r && r->m_traverseIndex!=traverseIndex )
469     Записывает в r->m_traverseIndex значение traverseIndex
470     Вызывает pending.Add( r )
473 Перебор — for(const Ptr<ASTOp>& p : pending)
475   Записывает в p->m_traverseIndex значение traverseIndex-1
478 Цикл с условием — while (pending.Num())
480   Объявляет — Ptr<ASTOp> pCurrent = pending.Pop();
483   Если (pCurrent->m_traverseIndex!=traverseIndex)
485     Записывает в pCurrent->m_traverseIndex значение traverseIndex
488     Объявляет — bool recurse = f(pCurrent);
491     Если (recurse)
493       Вызывает pCurrent->ForEachChild([&]( ASTChild& c ) { if (c && c.Child->m_traverseIndex!=traverseIndex) { pending.Add( c.Child ); } })
```

<a id="sym-529737"></a>

## UE::Mutable::Private::ASTOp::Traverse_TopRandom_Unique_NonReentrant::__anon14d2d2210f02

Plugins/Mutable/Source/MutableTools/Private/MuT/AST.cpp, строка 494 · function

```
UE::Mutable::Private::ASTOp::Traverse_TopRandom_Unique_NonReentrant::__anon14d2d2210f02( ASTChild& c )
```

Лямбда AST · строки 494–499

```
493 Захват лямбды — [&]
495 Если (c && c.Child->m_traverseIndex!=traverseIndex)
497   Вызывает pending.Add( c.Child )
```

<a id="sym-529738"></a>

## UE::Mutable::Private::Visitor_TopDown_Unique_Cloning::Traverse

Plugins/Mutable/Source/MutableTools/Private/MuT/AST.cpp, строка 510 · function

```
void UE::Mutable::Private::Visitor_TopDown_Unique_Cloning::Traverse(Ptr<ASTOp> & InOutRoot)
```

AST · строки 510–521

```
513 Если (InOutRoot)
515   Вызывает Pending.Add({ false,InOutRoot })
517   Вызывает Process()
519   Записывает в InOutRoot значение GetOldToNew(InOutRoot)
```

<a id="sym-529739"></a>

## UE::Mutable::Private::Visitor_TopDown_Unique_Cloning::Process

Plugins/Mutable/Source/MutableTools/Private/MuT/AST.cpp, строка 524 · function

```
void UE::Mutable::Private::Visitor_TopDown_Unique_Cloning::Process()
```

AST · строки 524–616

```
526 Цикл с условием — while ( Pending.Num() )
528   Объявляет — TPair<bool,Ptr<ASTOp>> item = Pending.Pop();
530   Объявляет — Ptr<ASTOp> at = item.Value;
532   Объявляет — ASTOp::MapChildFunc Identity = [](const Ptr<ASTOp>& o) {return o; };
534   Если (item.Key)
537     Объявляет — Ptr<ASTOp> cop = at->Clone(Identity);
540     Объявляет — bool childChanged = false;
541     Вызывает cop->ForEachChild( [&](ASTChild& ref) { const Ptr<ASTOp>* it = OldToNew.Find(ref.Child); if ( ref && it && it->get()!=nullptr ) { auto oldRef = ref.Child; ref=GetOldToNew(ref.Child); if (ref.Child!=oldRef) { childChanged = true; } } })
556     Если ( childChanged )
558       Вызывает OldToNew.Add(at,cop)
562   Иначе
564     Объявляет — const Ptr<ASTOp>* it = OldToNew.Find(at);
565     Если (!it)
567       Объявляет — Ptr<ASTOp> initialAt = at;
571       Объявляет — Ptr<ASTOp> cop = at->Clone(Identity);
572       Объявляет — bool childChanged = false;
573       Вызывает cop->ForEachChild( [&](ASTChild& ref) { const Ptr<ASTOp>* ito = OldToNew.Find(ref.Child); if ( ref && ito && ito->get()!=nullptr ) { Ptr<ASTOp> oldRef = ref.Child; ref=GetOldToNew(ref.Child); if (ref.Child!=oldRef) { childChanged = true; } } })
588       Если ( childChanged )
590         Вызывает OldToNew.Add(at, cop)
591         Записывает в at значение cop
595       Объявляет — bool processChildren = true;
596       Объявляет — Ptr<ASTOp> newAt = Visit( at, processChildren );
597       Вызывает OldToNew.Add(initialAt,newAt)
600       Если (processChildren)
602         Вызывает Pending.Add({ true, newAt })
604         Вызывает at->ForEachChild( [&](ASTChild& ref) { if (ref && !OldToNew.Contains(ref.Child)) { Pending.Add({ false,ref.Child }); } })
```

<a id="sym-529740"></a>

## UE::Mutable::Private::Visitor_TopDown_Unique_Cloning::Process::__anon14d2d2211002

Plugins/Mutable/Source/MutableTools/Private/MuT/AST.cpp, строка 532 · function

```
UE::Mutable::Private::Visitor_TopDown_Unique_Cloning::Process::__anon14d2d2211002(const Ptr<ASTOp>& o)
```

Лямбда AST · строки 532–532

```
532 Захват лямбды — []
532 Возвращает o
```

<a id="sym-529741"></a>

## UE::Mutable::Private::Visitor_TopDown_Unique_Cloning::Process::__anon14d2d2211102

Plugins/Mutable/Source/MutableTools/Private/MuT/AST.cpp, строка 542 · function

```
UE::Mutable::Private::Visitor_TopDown_Unique_Cloning::Process::__anon14d2d2211102(ASTChild& ref)
```

Лямбда AST · строки 542–553

```
541 Захват лямбды — [&]
543 Объявляет — const Ptr<ASTOp>* it = OldToNew.Find(ref.Child);
544 Если ( ref && it && it->get()!=nullptr )
546   Объявляет — auto oldRef = ref.Child;
547   Записывает в ref значение GetOldToNew(ref.Child)
548   Если (ref.Child!=oldRef)
550     Записывает в childChanged значение true
```

<a id="sym-529742"></a>

## UE::Mutable::Private::Visitor_TopDown_Unique_Cloning::Process::__anon14d2d2211202

Plugins/Mutable/Source/MutableTools/Private/MuT/AST.cpp, строка 574 · function

```
UE::Mutable::Private::Visitor_TopDown_Unique_Cloning::Process::__anon14d2d2211202(ASTChild& ref)
```

Лямбда AST · строки 574–585

```
573 Захват лямбды — [&]
575 Объявляет — const Ptr<ASTOp>* ito = OldToNew.Find(ref.Child);
576 Если ( ref && ito && ito->get()!=nullptr )
578   Объявляет — Ptr<ASTOp> oldRef = ref.Child;
579   Записывает в ref значение GetOldToNew(ref.Child)
580   Если (ref.Child!=oldRef)
582     Записывает в childChanged значение true
```

<a id="sym-529743"></a>

## UE::Mutable::Private::Visitor_TopDown_Unique_Cloning::Process::__anon14d2d2211302

Plugins/Mutable/Source/MutableTools/Private/MuT/AST.cpp, строка 605 · function

```
UE::Mutable::Private::Visitor_TopDown_Unique_Cloning::Process::__anon14d2d2211302(ASTChild& ref)
```

Лямбда AST · строки 605–610

```
604 Захват лямбды — [&]
606 Если (ref && !OldToNew.Contains(ref.Child))
608   Вызывает Pending.Add({ false,ref.Child })
```

<a id="sym-529744"></a>

## UE::Mutable::Private::ASTOp::Traverse_BottomUp_Unique_NonReentrant

Plugins/Mutable/Source/MutableTools/Private/MuT/AST.cpp, строка 622 · function

```
void UE::Mutable::Private::ASTOp::Traverse_BottomUp_Unique_NonReentrant(ASTOpList & roots,TFunctionRef<void (Ptr<ASTOp> &)> f)
```

AST · строки 622–677

```
628 Объявляет — uint32 traverseIndex = s_lastTraverseIndex++;
630 Объявляет — TArray< std::pair<Ptr<ASTOp>,int32> > pending;
631 Перебор — for (Ptr<ASTOp>& r:roots)
633   Если (r && r->m_traverseIndex!=traverseIndex )
635     Записывает в r->m_traverseIndex значение traverseIndex
636     Вызывает pending.Add( std::make_pair<>(r,0) )
639 Перебор — for(std::pair<Ptr<ASTOp>, int32>& p : pending)
641   Записывает в p.first->m_traverseIndex значение traverseIndex-1
644 Цикл с условием — while (pending.Num())
646   Объявляет — int32 phase = pending.Last().second;
647   Объявляет — Ptr<ASTOp> pCurrent = pending.Last().first;
648   Вызывает pending.Pop()
651   Если (pCurrent->m_traverseIndex!=traverseIndex)
653     Если (phase==0)
656       Вызывает pending.Add( std::make_pair<>(pCurrent,1) )
659       Вызывает pCurrent->ForEachChild([&]( ASTChild& c ) { if (c && c.Child->m_traverseIndex!=traverseIndex ) { std::pair<Ptr<ASTOp>, int32> e = std::make_pair<>(c.Child,0); pending.Add( e ); } })
668     Иначе
670       Записывает в pCurrent->m_traverseIndex значение traverseIndex
673       Вызывает f(pCurrent)
```

<a id="sym-529745"></a>

## UE::Mutable::Private::ASTOp::Traverse_BottomUp_Unique_NonReentrant::__anon14d2d2211402

Plugins/Mutable/Source/MutableTools/Private/MuT/AST.cpp, строка 660 · function

```
UE::Mutable::Private::ASTOp::Traverse_BottomUp_Unique_NonReentrant::__anon14d2d2211402( ASTChild& c )
```

Лямбда AST · строки 660–666

```
659 Захват лямбды — [&]
661 Если (c && c.Child->m_traverseIndex!=traverseIndex )
663   Объявляет — std::pair<Ptr<ASTOp>, int32> e = std::make_pair<>(c.Child,0);
664   Вызывает pending.Add( e )
```

<a id="sym-529746"></a>

## UE::Mutable::Private::ASTOp::Traverse_BottomUp_Unique_NonReentrant

Plugins/Mutable/Source/MutableTools/Private/MuT/AST.cpp, строка 683 · function

```
void UE::Mutable::Private::ASTOp::Traverse_BottomUp_Unique_NonReentrant(ASTOpList & roots,TFunctionRef<void (Ptr<ASTOp> &)> f,TFunctionRef<bool (const ASTOp *)> accept)
```

AST · строки 683–738

```
690 Объявляет — uint32 traverseIndex = s_lastTraverseIndex++;
692 Объявляет — TArray< std::pair<Ptr<ASTOp>,int32> > pending;
693 Перебор — for (Ptr<ASTOp>& r:roots)
695   Если (r && r->m_traverseIndex!=traverseIndex)
697     Записывает в r->m_traverseIndex значение traverseIndex
698     Вызывает pending.Add( std::make_pair<>(r,0) )
701 Перебор — for(std::pair<Ptr<ASTOp>, int32>& p : pending)
703   Записывает в p.first->m_traverseIndex значение traverseIndex-1
706 Цикл с условием — while (pending.Num())
708   Объявляет — int32 phase = pending.Last().second;
709   Объявляет — Ptr<ASTOp> pCurrent = pending.Last().first;
710   Вызывает pending.Pop()
713   Если (pCurrent->m_traverseIndex!=traverseIndex && accept(pCurrent.get()))
715     Если (phase==0)
718       Вызывает pending.Add( std::make_pair<>(pCurrent,1) )
721       Вызывает pCurrent->ForEachChild([&]( ASTChild& c ) { if (c && accept(c.Child.get()) && c.Child->m_traverseIndex!=traverseIndex ) { pending.Add( std::make_pair<>(c.Child,0) ); } })
729     Иначе
731       Записывает в pCurrent->m_traverseIndex значение traverseIndex
734       Вызывает f(pCurrent)
```

<a id="sym-529747"></a>

## UE::Mutable::Private::ASTOp::Traverse_BottomUp_Unique_NonReentrant::__anon14d2d2211502

Plugins/Mutable/Source/MutableTools/Private/MuT/AST.cpp, строка 722 · function

```
UE::Mutable::Private::ASTOp::Traverse_BottomUp_Unique_NonReentrant::__anon14d2d2211502( ASTChild& c )
```

Лямбда AST · строки 722–727

```
721 Захват лямбды — [&]
723 Если (c && accept(c.Child.get()) && c.Child->m_traverseIndex!=traverseIndex )
725   Вызывает pending.Add( std::make_pair<>(c.Child,0) )
```

<a id="sym-529748"></a>

## UE::Mutable::Private::ASTOp::Traverse_BottomUp_Unique

Plugins/Mutable/Source/MutableTools/Private/MuT/AST.cpp, строка 744 · function

```
void UE::Mutable::Private::ASTOp::Traverse_BottomUp_Unique(ASTOpList & roots,TFunctionRef<void (Ptr<ASTOp> &)> f,TFunctionRef<bool (const ASTOp *)> accept)
```

AST · строки 744–800

```
751 Объявляет — TSet<Ptr<ASTOp>> Traversed;
752 Объявляет — TArray< std::pair<Ptr<ASTOp>,int32> > Pending;
753 Перебор — for (Ptr<ASTOp>& r:roots)
755   Если (r)
757     Объявляет — std::pair<Ptr<ASTOp>, int32>* It = Pending.FindByPredicate([&](const std::pair<Ptr<ASTOp>, int>& p) { return r == p.first; });
761     Если ( !It )
763       Вызывает Pending.Add( std::make_pair<>(r,0) )
768 Цикл с условием — while (!Pending.IsEmpty())
770   Объявляет — int phase = Pending.Last().second;
771   Объявляет — Ptr<ASTOp> pCurrent = Pending.Last().first;
772   Вызывает Pending.Pop()
775   Если (accept(pCurrent.get()) && !Traversed.Find(pCurrent))
777     Если (phase==0)
780       Вызывает Pending.Add( std::make_pair<>(pCurrent,1) )
783       Вызывает pCurrent->ForEachChild([&]( ASTChild& c ) { if (c && accept(c.Child.get()) && !Traversed.Find(c.Child) ) { Pending.Add( std::make_pair<>(c.Child,0) ); } })
791     Иначе
793       Вызывает Traversed.Add(pCurrent)
796       Вызывает f(pCurrent)
```

<a id="sym-529749"></a>

## UE::Mutable::Private::ASTOp::Traverse_BottomUp_Unique::__anon14d2d2211602

Plugins/Mutable/Source/MutableTools/Private/MuT/AST.cpp, строка 758 · function

```
UE::Mutable::Private::ASTOp::Traverse_BottomUp_Unique::__anon14d2d2211602(const std::pair<Ptr<ASTOp>, int>& p)
```

Лямбда AST · строки 758–760

```
757 Захват лямбды — [&]
759 Возвращает r == p.first
```

<a id="sym-529750"></a>

## UE::Mutable::Private::ASTOp::Traverse_BottomUp_Unique::__anon14d2d2211702

Plugins/Mutable/Source/MutableTools/Private/MuT/AST.cpp, строка 784 · function

```
UE::Mutable::Private::ASTOp::Traverse_BottomUp_Unique::__anon14d2d2211702( ASTChild& c )
```

Лямбда AST · строки 784–789

```
783 Захват лямбды — [&]
785 Если (c && accept(c.Child.get()) && !Traversed.Find(c.Child) )
787   Вызывает Pending.Add( std::make_pair<>(c.Child,0) )
```

<a id="sym-529751"></a>

## UE::Mutable::Private::ASTOp::Traverse_BottomUp_Unique

Plugins/Mutable/Source/MutableTools/Private/MuT/AST.cpp, строка 806 · function

```
void UE::Mutable::Private::ASTOp::Traverse_BottomUp_Unique(Ptr<ASTOp> & root,TFunctionRef<void (Ptr<ASTOp> &)> f,TFunctionRef<bool (const ASTOp *)> accept)
```

AST · строки 806–819

```
813 Если (root)
815   Объявляет — ASTOpList roots;
816   Вызывает roots.Add(root)
817   Вызывает Traverse_BottomUp_Unique(roots,f,accept)
```

<a id="sym-529752"></a>

## UE::Mutable::Private::ASTOp::GetParentCount

Plugins/Mutable/Source/MutableTools/Private/MuT/AST.cpp, строка 826 · function

```
int32 UE::Mutable::Private::ASTOp::GetParentCount() const
```

AST · строки 826–834

```
828 Объявляет — int32 result=0;
829 Вызывает ForEachParent( [&](const ASTOp* p) { if (p!=nullptr) ++result; })
833 Возвращает result
```

<a id="sym-529753"></a>

## UE::Mutable::Private::ASTOp::GetParentCount::__anon14d2d2211802

Plugins/Mutable/Source/MutableTools/Private/MuT/AST.cpp, строка 830 · function

```
UE::Mutable::Private::ASTOp::GetParentCount::__anon14d2d2211802(const ASTOp* p)
```

Лямбда AST · строки 830–832

```
829 Захват лямбды — [&]
831 Если (p!=nullptr)
831   Операция — ++result
```

<a id="sym-529754"></a>

## UE::Mutable::Private::ASTOp::Replace

Plugins/Mutable/Source/MutableTools/Private/MuT/AST.cpp, строка 837 · function

```
void UE::Mutable::Private::ASTOp::Replace(const Ptr<ASTOp> & Node,const Ptr<ASTOp> & Other)
```

AST · строки 837–863

```
839 Если (Other == Node)
841   Завершает вызов без значения
844 Объявляет — TArray<ASTOp*, TInlineAllocator<4> > ParentsCopy;
846 Объявляет — UE::TScopeLock Lock(Node->ParentsMutex);
847 Записывает в ParentsCopy значение Node->Parents
850 Перебор — for(ASTOp* Parent: ParentsCopy)
852   Если (Parent)
854     Вызывает Parent->ForEachChild( [=](ASTChild& c) { if(c.Child==Node) { c = Other; } })
```

<a id="sym-529755"></a>

## UE::Mutable::Private::ASTOp::Replace::__anon14d2d2211902

Plugins/Mutable/Source/MutableTools/Private/MuT/AST.cpp, строка 855 · function

```
UE::Mutable::Private::ASTOp::Replace::__anon14d2d2211902(ASTChild& c)
```

Лямбда AST · строки 855–860

```
854 Захват лямбды — [=]
856 Если (c.Child==Node)
858   Записывает в c значение Other
```

<a id="sym-529756"></a>

## UE::Mutable::Private::ASTOp::GetImageDesc

Plugins/Mutable/Source/MutableTools/Private/MuT/AST.cpp, строка 866 · function

```
FImageDesc UE::Mutable::Private::ASTOp::GetImageDesc(bool,FGetImageDescContext *) const
```

AST · строки 866–870

```
868 Вызывает check(false)
869 Возвращает FImageDesc()
```

<a id="sym-529757"></a>

## UE::Mutable::Private::ASTOp::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/AST.cpp, строка 873 · function

```
FSourceDataDescriptor UE::Mutable::Private::ASTOp::GetSourceDataDescriptor(FGetSourceDataDescriptorContext *) const
```

AST · строки 873–877

```
875 Вызывает ensure(false)
876 Возвращает {}
```

<a id="sym-529758"></a>

## UE::Mutable::Private::ASTOp::IsImagePlainConstant

Plugins/Mutable/Source/MutableTools/Private/MuT/AST.cpp, строка 880 · function

```
bool UE::Mutable::Private::ASTOp::IsImagePlainConstant(FVector4f &) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 880–886

```
885 Возвращает false
```

<a id="sym-529759"></a>

## UE::Mutable::Private::ASTOp::IsColorConstant

Plugins/Mutable/Source/MutableTools/Private/MuT/AST.cpp, строка 889 · function

```
bool UE::Mutable::Private::ASTOp::IsColorConstant(FVector4f &) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 889–895

```
894 Возвращает false
```

<a id="sym-529760"></a>

## UE::Mutable::Private::ASTOp::GetBlockLayoutSize

Plugins/Mutable/Source/MutableTools/Private/MuT/AST.cpp, строка 898 · function

```
void UE::Mutable::Private::ASTOp::GetBlockLayoutSize(uint64,int32 *,int32 *,FBlockLayoutSizeCache *)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 898–901

```
900 Вызывает check(false)
```

<a id="sym-529761"></a>

## UE::Mutable::Private::ASTOp::GetBlockLayoutSizeCached

Plugins/Mutable/Source/MutableTools/Private/MuT/AST.cpp, строка 903 · function

```
void UE::Mutable::Private::ASTOp::GetBlockLayoutSizeCached(uint64 blockId,int32 * BlockX,int32 * BlockY,FBlockLayoutSizeCache * cache)
```

AST · строки 903–917

```
905 Объявляет — FBlockLayoutSizeCache::KeyType key(this,blockId);
906 Объявляет — FBlockLayoutSizeCache::ValueType* ValuePtr = cache->Find( key );
907 Если (ValuePtr)
909   Записывает в *BlockX значение ValuePtr->Key
910   Записывает в *BlockY значение ValuePtr->Value
911   Завершает вызов без значения
914 Вызывает GetBlockLayoutSize( blockId, BlockX, BlockY, cache )
916 Вызывает cache->Add(key, FBlockLayoutSizeCache::ValueType( *BlockX, *BlockY) )
```

<a id="sym-529762"></a>

## UE::Mutable::Private::ASTOp::GetLayoutBlockSize

Plugins/Mutable/Source/MutableTools/Private/MuT/AST.cpp, строка 920 · function

```
void UE::Mutable::Private::ASTOp::GetLayoutBlockSize(int32 *,int32 *)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 920–923

```
922 Вызывает check(false)
```

<a id="sym-529763"></a>

## UE::Mutable::Private::ASTOp::GetNonBlackRect

Plugins/Mutable/Source/MutableTools/Private/MuT/AST.cpp, строка 926 · function

```
bool UE::Mutable::Private::ASTOp::GetNonBlackRect(FImageRect &) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 926–929

```
928 Возвращает false
```

<a id="sym-529764"></a>

## UE::Mutable::Private::ASTOp::IsClosedMesh

Plugins/Mutable/Source/MutableTools/Private/MuT/AST.cpp, строка 932 · function

```
ASTOp::EClosedMeshTest UE::Mutable::Private::ASTOp::IsClosedMesh(TMap<const ASTOp *,EClosedMeshTest> * Cache) const
```

AST · строки 932–936

```
935 Возвращает EClosedMeshTest::Unknown
```

<a id="sym-529765"></a>

## UE::Mutable::Private::ASTOp::LinkRange

Plugins/Mutable/Source/MutableTools/Private/MuT/AST.cpp, строка 939 · function

```
void UE::Mutable::Private::ASTOp::LinkRange(FProgram & Program,const FRangeData & Range,FOperation::ADDRESS & RangeSize,uint16 & RangeId)
```

AST · строки 939–971

```
941 Если (Range.rangeSize)
943   Если (Range.rangeSize->linkedRange < 0)
945     Вызывает check(Program.Ranges.Num() < 255)
946     Записывает в Range.rangeSize->linkedRange значение int8(Program.Ranges.Num())
947     Объявляет — FRangeDesc RangeData;
948     Записывает в RangeData.Name значение Range.rangeName
949     Записывает в RangeData.UID значение Range.rangeUID
954     Объявляет — int32 EstimatedSizeParameter = -1;
955     Если (Range.rangeSize->GetOpType() == EOpType::SC_PARAMETER || Range.rangeSize->GetOpType() == EOpType::NU_PARAMETER )
958       Объявляет — const ASTOpParameter* ParamOp = static_cast<const ASTOpParameter*>(Range.rangeSize.child().get());
960       Записывает в EstimatedSizeParameter значение ParamOp->LinkedParameterIndex
963     Записывает в RangeData.DimensionParameter значение EstimatedSizeParameter
965     Вызывает Program.Ranges.Add(RangeData)
968   Записывает в RangeSize значение Range.rangeSize->LinkedAddress
969   Записывает в RangeId значение uint16(Range.rangeSize->linkedRange)
```

<a id="sym-529766"></a>

## UE::Mutable::Private::ASTOpAddExtensionData::ASTOpAddExtensionData

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpAddExtensionData.cpp, строка 17 · function

```
UE::Mutable::Private::ASTOpAddExtensionData::ASTOpAddExtensionData()
```

AST · строки 17–21

```
18 Инициализирует — : Instance(this) , ExtensionData(this)
20 Пустое тело функции.
```

<a id="sym-529767"></a>

## UE::Mutable::Private::ASTOpAddExtensionData::~ASTOpAddExtensionData

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpAddExtensionData.cpp, строка 24 · function

```
UE::Mutable::Private::ASTOpAddExtensionData::~ASTOpAddExtensionData()
```

Передаёт управление ASTOp::RemoveChildren без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 24–28

```
27 Вызывает ASTOp::RemoveChildren()
```

<a id="sym-529768"></a>

## UE::Mutable::Private::ASTOpAddExtensionData::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpAddExtensionData.cpp, строка 31 · function

```
EOpType UE::Mutable::Private::ASTOpAddExtensionData::GetOpType() const
```

AST · строки 31–34

```
33 Возвращает Type
```

<a id="sym-529769"></a>

## UE::Mutable::Private::ASTOpAddExtensionData::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpAddExtensionData.cpp, строка 37 · function

```
bool UE::Mutable::Private::ASTOpAddExtensionData::IsEqual(const ASTOp & OtherUntyped) const
```

AST · строки 37–47

```
39 Если (OtherUntyped.GetOpType() == GetOpType())
41   Объявляет — const ASTOpAddExtensionData* Other = static_cast<const ASTOpAddExtensionData*>(&OtherUntyped);
42   Возвращает Instance == Other->Instance && ExtensionData == Other->ExtensionData
46 Возвращает false
```

<a id="sym-529770"></a>

## UE::Mutable::Private::ASTOpAddExtensionData::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpAddExtensionData.cpp, строка 49 · function

```
uint32 UE::Mutable::Private::ASTOpAddExtensionData::Hash() const
```

AST · строки 49–57

```
51 Объявляет — uint32 Result = GetTypeHash(GetOpType());
53 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Instance))
54 Записывает в Result значение HashCombineFast(Result, GetTypeHash(ExtensionData))
56 Возвращает Result
```

<a id="sym-529771"></a>

## UE::Mutable::Private::ASTOpAddExtensionData::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpAddExtensionData.cpp, строка 59 · function

```
UE::Mutable::Private::Ptr<ASTOp> UE::Mutable::Private::ASTOpAddExtensionData::Clone(MapChildFuncRef MapChild) const
```

AST · строки 59–67

```
61 Объявляет — Ptr<ASTOpAddExtensionData> NewInstance = new ASTOpAddExtensionData();
63 Записывает в NewInstance->Instance значение MapChild(Instance.child())
64 Записывает в NewInstance->ExtensionData значение MapChild(ExtensionData.child())
66 Возвращает NewInstance
```

<a id="sym-529772"></a>

## UE::Mutable::Private::ASTOpAddExtensionData::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpAddExtensionData.cpp, строка 69 · function

```
void UE::Mutable::Private::ASTOpAddExtensionData::ForEachChild(const TFunctionRef<void (ASTChild &)> F)
```

AST · строки 69–73

```
71 Вызывает F(Instance)
72 Вызывает F(ExtensionData)
```

<a id="sym-529773"></a>

## UE::Mutable::Private::ASTOpAddExtensionData::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpAddExtensionData.cpp, строка 75 · function

```
void UE::Mutable::Private::ASTOpAddExtensionData::Link(FProgram & Program,FLinkerOptions *)
```

AST · строки 75–102

```
78 Если (LinkedAddress)
80   Завершает вызов без значения
83 Объявляет — FOperation::InstanceAddExtensionDataArgs Args;
84 Вызывает FMemory::Memzero(Args)
86 Если (!Instance || !Instance->LinkedAddress)
89   Завершает вызов без значения
92 Записывает в Args.Instance значение Instance->LinkedAddress
94 Вызывает check(ExtensionData->LinkedAddress)
95 Записывает в Args.ExtensionData значение ExtensionData->LinkedAddress
97 Операция — ++Program.NumOps
98 Записывает в LinkedAddress значение MakeProgramAddress(GetOpType(), Program.ByteCode.Num())
100 Вызывает AppendCode(Program.ByteCode, GetOpType())
101 Вызывает AppendCode(Program.ByteCode, Args)
```

<a id="sym-529774"></a>

## UE::Mutable::Private::ASTOpAddExtensionData::ASTOpAddExtensionData

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpAddExtensionData.h, строка 30 · prototype

```
UE::Mutable::Private::ASTOpAddExtensionData::ASTOpAddExtensionData()
```

[Разбор связанной реализации](symbols-0530.md#sym-529766)

<a id="sym-529775"></a>

## UE::Mutable::Private::ASTOpAddExtensionData::ASTOpAddExtensionData

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpAddExtensionData.h, строка 31 · prototype

```
UE::Mutable::Private::ASTOpAddExtensionData::ASTOpAddExtensionData(const ASTOpAddExtensionData &)
```

Явное объявление · строки 31–31

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-529776"></a>

## UE::Mutable::Private::ASTOpAddExtensionData::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpAddExtensionData.h, строка 34 · prototype

```
EOpType UE::Mutable::Private::ASTOpAddExtensionData::GetOpType() const
```

[Разбор связанной реализации](symbols-0530.md#sym-529768)

<a id="sym-529777"></a>

## UE::Mutable::Private::ASTOpAddExtensionData::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpAddExtensionData.h, строка 35 · prototype

```
uint32 UE::Mutable::Private::ASTOpAddExtensionData::Hash() const
```

[Разбор связанной реализации](symbols-0530.md#sym-529770)

<a id="sym-529778"></a>

## UE::Mutable::Private::ASTOpAddExtensionData::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpAddExtensionData.h, строка 36 · prototype

```
void UE::Mutable::Private::ASTOpAddExtensionData::ForEachChild(const TFunctionRef<void (ASTChild &)> F)
```

[Разбор связанной реализации](symbols-0530.md#sym-529772)

<a id="sym-529779"></a>

## UE::Mutable::Private::ASTOpAddExtensionData::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpAddExtensionData.h, строка 37 · prototype

```
bool UE::Mutable::Private::ASTOpAddExtensionData::IsEqual(const ASTOp & OtherUntyped) const
```

[Разбор связанной реализации](symbols-0530.md#sym-529769)

<a id="sym-529780"></a>

## UE::Mutable::Private::ASTOpAddExtensionData::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpAddExtensionData.h, строка 38 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpAddExtensionData::Clone(MapChildFuncRef MapChild) const
```

[Разбор связанной реализации](symbols-0530.md#sym-529771)

<a id="sym-529781"></a>

## UE::Mutable::Private::ASTOpAddExtensionData::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpAddExtensionData.h, строка 39 · prototype

```
void UE::Mutable::Private::ASTOpAddExtensionData::Link(FProgram & Program,FLinkerOptions * Options)
```

[Разбор связанной реализации](symbols-0530.md#sym-529773)

<a id="sym-529782"></a>

## UE::Mutable::Private::ASTOpAddOverlayMaterial::ASTOpAddOverlayMaterial

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpAddOverlayMaterial.cpp, строка 11 · function

```
UE::Mutable::Private::ASTOpAddOverlayMaterial::ASTOpAddOverlayMaterial()
```

AST · строки 11–15

```
11 Инициализирует — : Instance(this), Material(this)
14 Пустое тело функции.
```

<a id="sym-529783"></a>

## UE::Mutable::Private::ASTOpAddOverlayMaterial::~ASTOpAddOverlayMaterial

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpAddOverlayMaterial.cpp, строка 18 · function

```
UE::Mutable::Private::ASTOpAddOverlayMaterial::~ASTOpAddOverlayMaterial()
```

Передаёт управление RemoveChildren без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 18–22

```
21 Вызывает RemoveChildren()
```

<a id="sym-529784"></a>

## UE::Mutable::Private::ASTOpAddOverlayMaterial::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpAddOverlayMaterial.cpp, строка 25 · function

```
EOpType UE::Mutable::Private::ASTOpAddOverlayMaterial::GetOpType() const
```

AST · строки 25–28

```
27 Возвращает EOpType::IN_ADDOVERLAYMATERIAL
```

<a id="sym-529785"></a>

## UE::Mutable::Private::ASTOpAddOverlayMaterial::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpAddOverlayMaterial.cpp, строка 31 · function

```
bool UE::Mutable::Private::ASTOpAddOverlayMaterial::IsEqual(const ASTOp & OtherUntyped) const
```

AST · строки 31–42

```
33 Если (OtherUntyped.GetOpType() == GetOpType())
35   Объявляет — const ASTOpAddOverlayMaterial* Other = static_cast<const ASTOpAddOverlayMaterial*>(&OtherUntyped);
36   Возвращает Instance == Other->Instance && Material == Other->Material && SlotName == Other->SlotName
41 Возвращает false
```

<a id="sym-529786"></a>

## UE::Mutable::Private::ASTOpAddOverlayMaterial::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpAddOverlayMaterial.cpp, строка 45 · function

```
uint32 UE::Mutable::Private::ASTOpAddOverlayMaterial::Hash() const
```

AST · строки 45–54

```
47 Объявляет — uint32 Result = GetTypeHash(GetOpType());
49 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Instance))
50 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Material))
51 Записывает в Result значение HashCombineFast(Result, GetTypeHash(SlotName))
53 Возвращает Result
```

<a id="sym-529787"></a>

## UE::Mutable::Private::ASTOpAddOverlayMaterial::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpAddOverlayMaterial.cpp, строка 57 · function

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpAddOverlayMaterial::Clone(MapChildFuncRef MapChild) const
```

AST · строки 57–66

```
59 Объявляет — Ptr<ASTOpAddOverlayMaterial> NewInstance = new ASTOpAddOverlayMaterial();
61 Записывает в NewInstance->Instance значение MapChild(Instance.child())
62 Записывает в NewInstance->Material значение MapChild(Material.child())
63 Записывает в NewInstance->SlotName значение SlotName
65 Возвращает NewInstance
```

<a id="sym-529788"></a>

## UE::Mutable::Private::ASTOpAddOverlayMaterial::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpAddOverlayMaterial.cpp, строка 69 · function

```
void UE::Mutable::Private::ASTOpAddOverlayMaterial::ForEachChild(const TFunctionRef<void (ASTChild &)> Func)
```

AST · строки 69–73

```
71 Вызывает Func(Instance)
72 Вызывает Func(Material)
```

<a id="sym-529789"></a>

## UE::Mutable::Private::ASTOpAddOverlayMaterial::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpAddOverlayMaterial.cpp, строка 76 · function

```
void UE::Mutable::Private::ASTOpAddOverlayMaterial::Link(FProgram & Program,FLinkerOptions *)
```

AST · строки 76–147

```
79 Если (LinkedAddress)
81   Завершает вызов без значения
84 Объявляет — FOperation::InstanceAddOverlayMaterialArgs Args;
85 Вызывает FMemory::Memzero(Args)
87 Если (Instance)
89   Записывает в Args.Instance значение Instance->LinkedAddress
92 Если (Material)
94   Записывает в Args.Material значение Material->LinkedAddress
98   Объявляет — SubtreeRelevantParametersVisitorAST Visitor;
99   Вызывает Visitor.Run(Material.child())
101   Объявляет — TArray<uint16> Params;
102   Перебор — for (const FString& ParameterName : Visitor.Parameters)
104     Цикл — for (int32 Index = 0; Index < Program.Parameters.Num(); ++Index)
106       Объявляет — const FParameterDesc& Param = Program.Parameters[Index];
107       Если (Param.Name == ParameterName)
109         Вызывает Params.Add(uint16(Index))
110         Выходит из ближайшего цикла или switch — break;
115   Вызывает Params.Sort()
117   Объявляет — int32 It = Program.ParameterLists.Find(Params);
119   Если (It != INDEX_NONE)
121     Вызывает Program.RelevantParameterList.Add(Material->LinkedAddress, It)
123   Иначе
125     Вызывает Program.RelevantParameterList.Add(Material->LinkedAddress, Program.ParameterLists.Num())
126     Вызывает Program.ParameterLists.Add(Params)
131 Если (SlotName.IsNone())
134   Записывает в Args.SlotName значение TNumericLimits<uint32>::Max()
136 Иначе
139   Записывает в Args.SlotName значение Program.AddConstant(SlotName)
142 Операция — ++Program.NumOps
143 Записывает в LinkedAddress значение MakeProgramAddress(GetOpType(), Program.ByteCode.Num())
145 Вызывает AppendCode(Program.ByteCode, GetOpType())
146 Вызывает AppendCode(Program.ByteCode, Args)
```

<a id="sym-529790"></a>

## UE::Mutable::Private::ASTOpAddOverlayMaterial::ASTOpAddOverlayMaterial

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpAddOverlayMaterial.h, строка 24 · prototype

```
UE::Mutable::Private::ASTOpAddOverlayMaterial::ASTOpAddOverlayMaterial()
```

[Разбор связанной реализации](symbols-0530.md#sym-529782)

<a id="sym-529791"></a>

## UE::Mutable::Private::ASTOpAddOverlayMaterial::ASTOpAddOverlayMaterial

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpAddOverlayMaterial.h, строка 25 · prototype

```
UE::Mutable::Private::ASTOpAddOverlayMaterial::ASTOpAddOverlayMaterial(const ASTOpAddOverlayMaterial &)
```

Явное объявление · строки 25–25

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-529792"></a>

## UE::Mutable::Private::ASTOpAddOverlayMaterial::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpAddOverlayMaterial.h, строка 28 · prototype

```
EOpType UE::Mutable::Private::ASTOpAddOverlayMaterial::GetOpType() const
```

[Разбор связанной реализации](symbols-0530.md#sym-529784)

<a id="sym-529793"></a>

## UE::Mutable::Private::ASTOpAddOverlayMaterial::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpAddOverlayMaterial.h, строка 29 · prototype

```
uint32 UE::Mutable::Private::ASTOpAddOverlayMaterial::Hash() const
```

[Разбор связанной реализации](symbols-0530.md#sym-529786)

<a id="sym-529794"></a>

## UE::Mutable::Private::ASTOpAddOverlayMaterial::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpAddOverlayMaterial.h, строка 30 · prototype

```
void UE::Mutable::Private::ASTOpAddOverlayMaterial::ForEachChild(const TFunctionRef<void (ASTChild &)> Func)
```

[Разбор связанной реализации](symbols-0530.md#sym-529788)

<a id="sym-529795"></a>

## UE::Mutable::Private::ASTOpAddOverlayMaterial::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpAddOverlayMaterial.h, строка 31 · prototype

```
bool UE::Mutable::Private::ASTOpAddOverlayMaterial::IsEqual(const ASTOp & OtherUntyped) const
```

[Разбор связанной реализации](symbols-0530.md#sym-529785)

<a id="sym-529796"></a>

## UE::Mutable::Private::ASTOpAddOverlayMaterial::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpAddOverlayMaterial.h, строка 32 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpAddOverlayMaterial::Clone(MapChildFuncRef MapChild) const
```

[Разбор связанной реализации](symbols-0530.md#sym-529787)

<a id="sym-529797"></a>

## UE::Mutable::Private::ASTOpAddOverlayMaterial::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpAddOverlayMaterial.h, строка 33 · prototype

```
void UE::Mutable::Private::ASTOpAddOverlayMaterial::Link(FProgram & Program,FLinkerOptions * Options)
```

[Разбор связанной реализации](symbols-0530.md#sym-529789)

<a id="sym-529798"></a>

## UE::Mutable::Private::ASTOpAddOverrideMaterial::ASTOpAddOverrideMaterial

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpAddOverrideMaterial.cpp, строка 11 · function

```
UE::Mutable::Private::ASTOpAddOverrideMaterial::ASTOpAddOverrideMaterial()
```

AST · строки 11–15

```
11 Инициализирует — : Instance(this), Material(this)
14 Пустое тело функции.
```

<a id="sym-529799"></a>

## UE::Mutable::Private::ASTOpAddOverrideMaterial::~ASTOpAddOverrideMaterial

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpAddOverrideMaterial.cpp, строка 18 · function

```
UE::Mutable::Private::ASTOpAddOverrideMaterial::~ASTOpAddOverrideMaterial()
```

Передаёт управление RemoveChildren без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 18–22

```
21 Вызывает RemoveChildren()
```

<a id="sym-529800"></a>

## UE::Mutable::Private::ASTOpAddOverrideMaterial::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpAddOverrideMaterial.cpp, строка 25 · function

```
EOpType UE::Mutable::Private::ASTOpAddOverrideMaterial::GetOpType() const
```

AST · строки 25–28

```
27 Возвращает EOpType::IN_ADDOVERRIDEMATERIAL
```

<a id="sym-529801"></a>

## UE::Mutable::Private::ASTOpAddOverrideMaterial::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpAddOverrideMaterial.cpp, строка 31 · function

```
bool UE::Mutable::Private::ASTOpAddOverrideMaterial::IsEqual(const ASTOp & OtherUntyped) const
```

AST · строки 31–42

```
33 Если (OtherUntyped.GetOpType() == GetOpType())
35   Объявляет — const ASTOpAddOverrideMaterial* Other = static_cast<const ASTOpAddOverrideMaterial*>(&OtherUntyped);
36   Возвращает Instance == Other->Instance && Material == Other->Material && SlotName == Other->SlotName
41 Возвращает false
```

<a id="sym-529802"></a>

## UE::Mutable::Private::ASTOpAddOverrideMaterial::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpAddOverrideMaterial.cpp, строка 45 · function

```
uint32 UE::Mutable::Private::ASTOpAddOverrideMaterial::Hash() const
```

AST · строки 45–54

```
47 Объявляет — uint32 Result = GetTypeHash(GetOpType());
49 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Instance))
50 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Material))
51 Записывает в Result значение HashCombineFast(Result, GetTypeHash(SlotName))
53 Возвращает Result
```

<a id="sym-529803"></a>

## UE::Mutable::Private::ASTOpAddOverrideMaterial::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpAddOverrideMaterial.cpp, строка 57 · function

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpAddOverrideMaterial::Clone(MapChildFuncRef MapChild) const
```

AST · строки 57–66

```
59 Объявляет — Ptr<ASTOpAddOverrideMaterial> NewInstance = new ASTOpAddOverrideMaterial();
61 Записывает в NewInstance->Instance значение MapChild(Instance.child())
62 Записывает в NewInstance->Material значение MapChild(Material.child())
63 Записывает в NewInstance->SlotName значение SlotName
65 Возвращает NewInstance
```

<a id="sym-529804"></a>

## UE::Mutable::Private::ASTOpAddOverrideMaterial::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpAddOverrideMaterial.cpp, строка 69 · function

```
void UE::Mutable::Private::ASTOpAddOverrideMaterial::ForEachChild(const TFunctionRef<void (ASTChild &)> Func)
```

AST · строки 69–73

```
71 Вызывает Func(Instance)
72 Вызывает Func(Material)
```

<a id="sym-529805"></a>

## UE::Mutable::Private::ASTOpAddOverrideMaterial::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpAddOverrideMaterial.cpp, строка 76 · function

```
void UE::Mutable::Private::ASTOpAddOverrideMaterial::Link(FProgram & Program,FLinkerOptions *)
```

AST · строки 76–137

```
79 Если (LinkedAddress)
81   Завершает вызов без значения
84 Объявляет — FOperation::InstanceAddOverrideMaterialArgs Args;
85 Вызывает FMemory::Memzero(Args)
87 Если (Instance)
89   Записывает в Args.Instance значение Instance->LinkedAddress
92 Если (Material)
94   Записывает в Args.Material значение Material->LinkedAddress
98   Объявляет — SubtreeRelevantParametersVisitorAST Visitor;
99   Вызывает Visitor.Run(Material.child())
101   Объявляет — TArray<uint16> Params;
102   Перебор — for (const FString& ParameterName : Visitor.Parameters)
104     Цикл — for (int32 Index = 0; Index < Program.Parameters.Num(); ++Index)
106       Объявляет — const FParameterDesc& Param = Program.Parameters[Index];
107       Если (Param.Name == ParameterName)
109         Вызывает Params.Add(uint16(Index))
110         Выходит из ближайшего цикла или switch — break;
115   Вызывает Params.Sort()
117   Объявляет — int32 It = Program.ParameterLists.Find(Params);
119   Если (It != INDEX_NONE)
121     Вызывает Program.RelevantParameterList.Add(Material->LinkedAddress, It)
123   Иначе
125     Вызывает Program.RelevantParameterList.Add(Material->LinkedAddress, Program.ParameterLists.Num())
126     Вызывает Program.ParameterLists.Add(Params)
130 Записывает в Args.SlotName значение Program.AddConstant(SlotName.ToString())
132 Операция — ++Program.NumOps
133 Записывает в LinkedAddress значение MakeProgramAddress(GetOpType(), Program.ByteCode.Num())
135 Вызывает AppendCode(Program.ByteCode, GetOpType())
136 Вызывает AppendCode(Program.ByteCode, Args)
```

<a id="sym-529806"></a>

## UE::Mutable::Private::ASTOpAddOverrideMaterial::ASTOpAddOverrideMaterial

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpAddOverrideMaterial.h, строка 24 · prototype

```
UE::Mutable::Private::ASTOpAddOverrideMaterial::ASTOpAddOverrideMaterial()
```

[Разбор связанной реализации](symbols-0530.md#sym-529798)

<a id="sym-529807"></a>

## UE::Mutable::Private::ASTOpAddOverrideMaterial::ASTOpAddOverrideMaterial

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpAddOverrideMaterial.h, строка 25 · prototype

```
UE::Mutable::Private::ASTOpAddOverrideMaterial::ASTOpAddOverrideMaterial(const ASTOpAddOverrideMaterial &)
```

Явное объявление · строки 25–25

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-529808"></a>

## UE::Mutable::Private::ASTOpAddOverrideMaterial::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpAddOverrideMaterial.h, строка 28 · prototype

```
EOpType UE::Mutable::Private::ASTOpAddOverrideMaterial::GetOpType() const
```

[Разбор связанной реализации](symbols-0530.md#sym-529800)

<a id="sym-529809"></a>

## UE::Mutable::Private::ASTOpAddOverrideMaterial::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpAddOverrideMaterial.h, строка 29 · prototype

```
uint32 UE::Mutable::Private::ASTOpAddOverrideMaterial::Hash() const
```

[Разбор связанной реализации](symbols-0530.md#sym-529802)

<a id="sym-529810"></a>

## UE::Mutable::Private::ASTOpAddOverrideMaterial::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpAddOverrideMaterial.h, строка 30 · prototype

```
void UE::Mutable::Private::ASTOpAddOverrideMaterial::ForEachChild(const TFunctionRef<void (ASTChild &)> Func)
```

[Разбор связанной реализации](symbols-0530.md#sym-529804)

<a id="sym-529811"></a>

## UE::Mutable::Private::ASTOpAddOverrideMaterial::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpAddOverrideMaterial.h, строка 31 · prototype

```
bool UE::Mutable::Private::ASTOpAddOverrideMaterial::IsEqual(const ASTOp & OtherUntyped) const
```

[Разбор связанной реализации](symbols-0530.md#sym-529801)

<a id="sym-529812"></a>

## UE::Mutable::Private::ASTOpAddOverrideMaterial::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpAddOverrideMaterial.h, строка 32 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpAddOverrideMaterial::Clone(MapChildFuncRef MapChild) const
```

[Разбор связанной реализации](symbols-0530.md#sym-529803)

<a id="sym-529813"></a>

## UE::Mutable::Private::ASTOpAddOverrideMaterial::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpAddOverrideMaterial.h, строка 33 · prototype

```
void UE::Mutable::Private::ASTOpAddOverrideMaterial::Link(FProgram & Program,FLinkerOptions * Options)
```

[Разбор связанной реализации](symbols-0530.md#sym-529805)

<a id="sym-529814"></a>

## UE::Mutable::Private::ASTOpAddSkeletalMesh::ASTOpAddSkeletalMesh

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpAddSkeletalMesh.cpp, строка 13 · function

```
UE::Mutable::Private::ASTOpAddSkeletalMesh::ASTOpAddSkeletalMesh()
```

AST · строки 13–17

```
13 Инициализирует — : Instance(this), SkeletalMesh(this)
16 Пустое тело функции.
```

<a id="sym-529815"></a>

## UE::Mutable::Private::ASTOpAddSkeletalMesh::~ASTOpAddSkeletalMesh

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpAddSkeletalMesh.cpp, строка 20 · function

```
UE::Mutable::Private::ASTOpAddSkeletalMesh::~ASTOpAddSkeletalMesh()
```

Передаёт управление RemoveChildren без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 20–23

```
22 Вызывает RemoveChildren()
```

<a id="sym-529816"></a>

## UE::Mutable::Private::ASTOpAddSkeletalMesh::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpAddSkeletalMesh.cpp, строка 26 · function

```
EOpType UE::Mutable::Private::ASTOpAddSkeletalMesh::GetOpType() const
```

AST · строки 26–29

```
28 Возвращает Type
```

<a id="sym-529817"></a>

## UE::Mutable::Private::ASTOpAddSkeletalMesh::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpAddSkeletalMesh.cpp, строка 32 · function

```
bool UE::Mutable::Private::ASTOpAddSkeletalMesh::IsEqual(const ASTOp & OtherUntyped) const
```

AST · строки 32–41

```
34 Если (OtherUntyped.GetOpType() == GetOpType())
36   Объявляет — const ASTOpAddSkeletalMesh* Other = static_cast<const ASTOpAddSkeletalMesh*>(&OtherUntyped);
37   Возвращает Instance == Other->Instance && SkeletalMesh == Other->SkeletalMesh
40 Возвращает false
```

<a id="sym-529818"></a>

## UE::Mutable::Private::ASTOpAddSkeletalMesh::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpAddSkeletalMesh.cpp, строка 44 · function

```
uint32 UE::Mutable::Private::ASTOpAddSkeletalMesh::Hash() const
```

AST · строки 44–52

```
46 Объявляет — uint32 Result = GetTypeHash(GetOpType());
48 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Instance))
49 Записывает в Result значение HashCombineFast(Result, GetTypeHash(SkeletalMesh))
51 Возвращает Result
```

<a id="sym-529819"></a>

## UE::Mutable::Private::ASTOpAddSkeletalMesh::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpAddSkeletalMesh.cpp, строка 55 · function

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpAddSkeletalMesh::Clone(MapChildFuncRef MapChild) const
```

AST · строки 55–63

```
57 Объявляет — Ptr<ASTOpAddSkeletalMesh> New = new ASTOpAddSkeletalMesh();
59 Записывает в New->Instance значение MapChild(Instance.child())
60 Записывает в New->SkeletalMesh значение MapChild(SkeletalMesh.child())
62 Возвращает New
```

<a id="sym-529820"></a>

## UE::Mutable::Private::ASTOpAddSkeletalMesh::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpAddSkeletalMesh.cpp, строка 65 · function

```
void UE::Mutable::Private::ASTOpAddSkeletalMesh::ForEachChild(const TFunctionRef<void (ASTChild &)> Func)
```

AST · строки 65–69

```
67 Вызывает Func(Instance)
68 Вызывает Func(SkeletalMesh)
```

<a id="sym-529821"></a>

## UE::Mutable::Private::ASTOpAddSkeletalMesh::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpAddSkeletalMesh.cpp, строка 72 · function

```
void UE::Mutable::Private::ASTOpAddSkeletalMesh::Link(FProgram & Program,FLinkerOptions *)
```

AST · строки 72–128

```
74 Если (LinkedAddress)
76   Завершает вызов без значения
79 Объявляет — FOperation::InstanceAddArgs Args;
80 Вызывает FMemory::Memzero(Args)
82 Если (Instance)
84   Записывает в Args.instance значение Instance->LinkedAddress
87 Если (SkeletalMesh)
89   Записывает в Args.value значение SkeletalMesh->LinkedAddress
91   Объявляет — SubtreeResourceRelevantParametersVisitorAST Visitor;
92   Вызывает Visitor.Run(SkeletalMesh.child())
94   Объявляет — TArray<uint16> Params;
95   Перебор — for (const FString& ParameterName : Visitor.Parameters)
97     Цикл — for (int32 Index = 0; Index < Program.Parameters.Num(); ++Index)
99       Объявляет — const FParameterDesc& ParameterDesc = Program.Parameters[Index];
100       Если (ParameterDesc.Name == ParameterName)
102         Вызывает Params.Add(static_cast<uint16>(Index))
103         Выходит из ближайшего цикла или switch — break;
108   Вызывает Params.Sort()
110   Объявляет — int32 It = Program.ParameterLists.Find(Params);
112   Если (It != INDEX_NONE)
114     Вызывает Program.RelevantParameterList.Add(SkeletalMesh->LinkedAddress, It)
116   Иначе
118     Вызывает Program.RelevantParameterList.Add(SkeletalMesh->LinkedAddress, Program.ParameterLists.Num())
119     Вызывает Program.ParameterLists.Add(Params)
123 Операция — ++Program.NumOps
124 Записывает в LinkedAddress значение MakeProgramAddress(GetOpType(), Program.ByteCode.Num())
126 Вызывает AppendCode(Program.ByteCode, GetOpType())
127 Вызывает AppendCode(Program.ByteCode, Args)
```

<a id="sym-529822"></a>

## UE::Mutable::Private::ASTOpAddSkeletalMesh::ASTOpAddSkeletalMesh

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpAddSkeletalMesh.h, строка 25 · prototype

```
UE::Mutable::Private::ASTOpAddSkeletalMesh::ASTOpAddSkeletalMesh()
```

[Разбор связанной реализации](symbols-0530.md#sym-529814)

<a id="sym-529823"></a>

## UE::Mutable::Private::ASTOpAddSkeletalMesh::ASTOpAddSkeletalMesh

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpAddSkeletalMesh.h, строка 26 · prototype

```
UE::Mutable::Private::ASTOpAddSkeletalMesh::ASTOpAddSkeletalMesh(const ASTOpAddSkeletalMesh &)
```

Явное объявление · строки 26–26

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-529824"></a>

## UE::Mutable::Private::ASTOpAddSkeletalMesh::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpAddSkeletalMesh.h, строка 29 · prototype

```
EOpType UE::Mutable::Private::ASTOpAddSkeletalMesh::GetOpType() const
```

[Разбор связанной реализации](symbols-0530.md#sym-529816)

<a id="sym-529825"></a>

## UE::Mutable::Private::ASTOpAddSkeletalMesh::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpAddSkeletalMesh.h, строка 30 · prototype

```
uint32 UE::Mutable::Private::ASTOpAddSkeletalMesh::Hash() const
```

[Разбор связанной реализации](symbols-0530.md#sym-529818)

<a id="sym-529826"></a>

## UE::Mutable::Private::ASTOpAddSkeletalMesh::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpAddSkeletalMesh.h, строка 31 · prototype

```
void UE::Mutable::Private::ASTOpAddSkeletalMesh::ForEachChild(const TFunctionRef<void (ASTChild &)> F)
```

[Разбор связанной реализации](symbols-0530.md#sym-529820)

<a id="sym-529827"></a>

## UE::Mutable::Private::ASTOpAddSkeletalMesh::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpAddSkeletalMesh.h, строка 32 · prototype

```
bool UE::Mutable::Private::ASTOpAddSkeletalMesh::IsEqual(const ASTOp & OtherUntyped) const
```

[Разбор связанной реализации](symbols-0530.md#sym-529817)

<a id="sym-529828"></a>

## UE::Mutable::Private::ASTOpAddSkeletalMesh::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpAddSkeletalMesh.h, строка 33 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpAddSkeletalMesh::Clone(MapChildFuncRef MapChild) const
```

[Разбор связанной реализации](symbols-0530.md#sym-529819)

<a id="sym-529829"></a>

## UE::Mutable::Private::ASTOpAddSkeletalMesh::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpAddSkeletalMesh.h, строка 34 · prototype

```
void UE::Mutable::Private::ASTOpAddSkeletalMesh::Link(FProgram & Program,FLinkerOptions * Options)
```

[Разбор связанной реализации](symbols-0530.md#sym-529821)

<a id="sym-529830"></a>

## UE::Mutable::Private::ASTOpBoolAnd::ASTOpBoolAnd

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpBoolAnd.cpp, строка 14 · function

```
UE::Mutable::Private::ASTOpBoolAnd::ASTOpBoolAnd()
```

AST · строки 14–18

```
15 Инициализирует — : A(this) , B(this)
17 Пустое тело функции.
```

<a id="sym-529831"></a>

## UE::Mutable::Private::ASTOpBoolAnd::~ASTOpBoolAnd

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpBoolAnd.cpp, строка 21 · function

```
UE::Mutable::Private::ASTOpBoolAnd::~ASTOpBoolAnd()
```

Передаёт управление ASTOp::RemoveChildren без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 21–25

```
24 Вызывает ASTOp::RemoveChildren()
```

<a id="sym-529832"></a>

## UE::Mutable::Private::ASTOpBoolAnd::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpBoolAnd.cpp, строка 28 · function

```
bool UE::Mutable::Private::ASTOpBoolAnd::IsEqual(const ASTOp & OtherUntyped) const
```

AST · строки 28–36

```
30 Если (OtherUntyped.GetOpType()==GetOpType())
32   Объявляет — const ASTOpBoolAnd* Other = static_cast<const ASTOpBoolAnd*>(&OtherUntyped);
33   Возвращает A == Other->A && B == Other->B
35 Возвращает false
```

<a id="sym-529833"></a>

## UE::Mutable::Private::ASTOpBoolAnd::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpBoolAnd.cpp, строка 39 · function

```
uint32 UE::Mutable::Private::ASTOpBoolAnd::Hash() const
```

AST · строки 39–47

```
41 Объявляет — uint32 Result = GetTypeHash(GetOpType());
43 Записывает в Result значение HashCombineFast(Result, GetTypeHash(A))
44 Записывает в Result значение HashCombineFast(Result, GetTypeHash(B))
46 Возвращает Result
```

<a id="sym-529834"></a>

## UE::Mutable::Private::ASTOpBoolAnd::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpBoolAnd.cpp, строка 50 · function

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpBoolAnd::Clone(MapChildFuncRef MapChild) const
```

AST · строки 50–56

```
52 Объявляет — Ptr<ASTOpBoolAnd> New = new ASTOpBoolAnd();
53 Записывает в New->A значение MapChild(A.child())
54 Записывает в New->B значение MapChild(B.child())
55 Возвращает New
```

<a id="sym-529835"></a>

## UE::Mutable::Private::ASTOpBoolAnd::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpBoolAnd.cpp, строка 59 · function

```
void UE::Mutable::Private::ASTOpBoolAnd::ForEachChild(const TFunctionRef<void (ASTChild &)> Func)
```

AST · строки 59–63

```
61 Вызывает Func(A)
62 Вызывает Func(B)
```

<a id="sym-529836"></a>

## UE::Mutable::Private::ASTOpBoolAnd::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpBoolAnd.cpp, строка 66 · function

```
void UE::Mutable::Private::ASTOpBoolAnd::Link(FProgram & Program,FLinkerOptions *)
```

AST · строки 66–91

```
69 Если (!LinkedAddress)
71   Объявляет — FOperation::BoolBinaryArgs Args;
72   Вызывает FMemory::Memzero(Args)
74   Если (A)
76     Записывает в Args.A значение A->LinkedAddress
79   Если (B)
81     Записывает в Args.B значение B->LinkedAddress
84   Операция — ++Program.NumOps
85   Записывает в LinkedAddress значение MakeProgramAddress(GetOpType(), Program.ByteCode.Num())
87   Вызывает AppendCode(Program.ByteCode, GetOpType())
88   Вызывает AppendCode(Program.ByteCode, Args)
```

<a id="sym-529837"></a>

## UE::Mutable::Private::ASTOpBoolAnd::EvaluateBool

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpBoolAnd.cpp, строка 94 · function

```
ASTOp::FBoolEvalResult UE::Mutable::Private::ASTOpBoolAnd::EvaluateBool(ASTOpList & Facts,FEvaluateBoolCache * Cache) const
```

AST · строки 94–152

```
96 Объявляет — FEvaluateBoolCache LocalCache;
97 Если (!Cache)
99   Записывает в Cache значение &LocalCache
101 Иначе
104   Объявляет — FEvaluateBoolCache::iterator it = Cache->find(this);
105   Если (it != Cache->end())
107     Возвращает it->second
111 Объявляет — FBoolEvalResult Result = BET_UNKNOWN;
113 Объявляет — FBoolEvalResult resultA = BET_UNKNOWN;
114 Объявляет — FBoolEvalResult resultB = BET_UNKNOWN;
115 Цикл — for (int32 f = 0; f < Facts.Num(); ++f)
117   Если (A && resultA == BET_UNKNOWN)
119     Записывает в resultA значение A->EvaluateBool(Facts, Cache)
121     Если (resultA == BET_TRUE && resultB == BET_TRUE)
123       Записывает в Result значение BET_TRUE
124       Выходит из ближайшего цикла или switch — break;
126     Если (resultA == BET_FALSE || resultB == BET_FALSE)
128       Записывает в Result значение BET_FALSE
129       Выходит из ближайшего цикла или switch — break;
132   Если (B && resultB == BET_UNKNOWN)
134     Записывает в resultB значение B->EvaluateBool(Facts, Cache)
136     Если (resultA == BET_TRUE && resultB == BET_TRUE)
138       Записывает в Result значение BET_TRUE
139       Выходит из ближайшего цикла или switch — break;
141     Если (resultA == BET_FALSE || resultB == BET_FALSE)
143       Записывает в Result значение BET_FALSE
144       Выходит из ближайшего цикла или switch — break;
149 Записывает в (*Cache)[this] значение Result
151 Возвращает Result
```

<a id="sym-529838"></a>

## UE::Mutable::Private::ASTOpBoolAnd::OptimiseSemantic

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpBoolAnd.cpp, строка 155 · function

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpBoolAnd::OptimiseSemantic(const FModelOptimizationOptions &,int32 Pass) const
```

AST · строки 155–234

```
157 Объявляет — Ptr<ASTOp> Result;
159 Объявляет — bool bChanged = false;
160 Если (!A)
162   Записывает в Result значение B.child()
163   Записывает в bChanged значение true
165 Иначе
165   Если (!B)
167     Записывает в Result значение A.child()
168     Записывает в bChanged значение true
170   Иначе
170     Если (A->GetOpType() == EOpType::BO_CONSTANT)
172       Если (static_cast<const ASTOpConstantBool*>(A.child().get())->bValue)
174         Записывает в Result значение B.child()
175         Записывает в bChanged значение true
177       Иначе
179         Записывает в Result значение A.child()
180         Записывает в bChanged значение true
183     Иначе
183       Если (B->GetOpType() == EOpType::BO_CONSTANT)
185         Если (static_cast<const ASTOpConstantBool*>(B.child().get())->bValue)
187           Записывает в Result значение A.child()
188           Записывает в bChanged значение true
190         Иначе
192           Записывает в Result значение B.child()
193           Записывает в bChanged значение true
198       Иначе
198         Если (A->GetOpType() == EOpType::BO_AND)
200           Объявляет — const ASTOpBoolAnd* TypedA = static_cast<const ASTOpBoolAnd*>(A.child().get());
201           Если (TypedA->A.child() == B.child() || TypedA->B.child() == B.child())
205             Записывает в Result значение A.child()
206             Записывает в bChanged значение true
209         Иначе
209           Если (B->GetOpType() == EOpType::BO_AND)
211             Объявляет — const ASTOpBoolAnd* TypedB = static_cast<const ASTOpBoolAnd*>(B.child().get());
212             Если (TypedB->A.child() == A.child() || TypedB->B.child() == A.child())
216               Записывает в Result значение B.child()
217               Записывает в bChanged значение true
221           Иначе
221             Если (A.child() == B.child() || *A.child() == *B.child())
223               Записывает в Result значение A.child()
224               Записывает в bChanged значение true
228 Если (bChanged && !Result)
230   Записывает в Result значение new ASTOpConstantBool(true)
233 Возвращает Result
```

<a id="sym-529839"></a>

## UE::Mutable::Private::ASTOpBoolAnd::ASTOpBoolAnd

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpBoolAnd.h, строка 25 · prototype

```
UE::Mutable::Private::ASTOpBoolAnd::ASTOpBoolAnd()
```

[Разбор связанной реализации](symbols-0530.md#sym-529830)

<a id="sym-529840"></a>

## UE::Mutable::Private::ASTOpBoolAnd::ASTOpBoolAnd

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpBoolAnd.h, строка 26 · prototype

```
UE::Mutable::Private::ASTOpBoolAnd::ASTOpBoolAnd(const ASTOpBoolAnd &)
```

Явное объявление · строки 26–26

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-529841"></a>

## UE::Mutable::Private::ASTOpBoolAnd::~ASTOpBoolAnd

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpBoolAnd.h, строка 27 · prototype

```
UE::Mutable::Private::ASTOpBoolAnd::~ASTOpBoolAnd()
```

[Разбор связанной реализации](symbols-0530.md#sym-529831)

<a id="sym-529842"></a>

## UE::Mutable::Private::ASTOpBoolAnd::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpBoolAnd.h, строка 30 · function

```
EOpType UE::Mutable::Private::ASTOpBoolAnd::GetOpType() const
```

AST · строки 30–30

```
30 Возвращает EOpType::BO_AND
```

<a id="sym-529843"></a>

## UE::Mutable::Private::ASTOpBoolAnd::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpBoolAnd.h, строка 31 · prototype

```
uint32 UE::Mutable::Private::ASTOpBoolAnd::Hash() const
```

[Разбор связанной реализации](symbols-0530.md#sym-529833)

<a id="sym-529844"></a>

## UE::Mutable::Private::ASTOpBoolAnd::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpBoolAnd.h, строка 32 · prototype

```
bool UE::Mutable::Private::ASTOpBoolAnd::IsEqual(const ASTOp &) const
```

[Разбор связанной реализации](symbols-0530.md#sym-529832)

<a id="sym-529845"></a>

## UE::Mutable::Private::ASTOpBoolAnd::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpBoolAnd.h, строка 33 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpBoolAnd::Clone(MapChildFuncRef) const
```

[Разбор связанной реализации](symbols-0530.md#sym-529834)

<a id="sym-529846"></a>

## UE::Mutable::Private::ASTOpBoolAnd::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpBoolAnd.h, строка 34 · prototype

```
void UE::Mutable::Private::ASTOpBoolAnd::ForEachChild(const TFunctionRef<void (ASTChild &)>)
```

[Разбор связанной реализации](symbols-0530.md#sym-529835)

<a id="sym-529847"></a>

## UE::Mutable::Private::ASTOpBoolAnd::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpBoolAnd.h, строка 35 · prototype

```
void UE::Mutable::Private::ASTOpBoolAnd::Link(FProgram &,FLinkerOptions *)
```

[Разбор связанной реализации](symbols-0530.md#sym-529836)

<a id="sym-529848"></a>

## UE::Mutable::Private::ASTOpBoolAnd::EvaluateBool

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpBoolAnd.h, строка 36 · prototype

```
FBoolEvalResult UE::Mutable::Private::ASTOpBoolAnd::EvaluateBool(ASTOpList & Facts,FEvaluateBoolCache *) const
```

[Разбор связанной реализации](symbols-0530.md#sym-529837)

<a id="sym-529849"></a>

## UE::Mutable::Private::ASTOpBoolAnd::OptimiseSemantic

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpBoolAnd.h, строка 37 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpBoolAnd::OptimiseSemantic(const FModelOptimizationOptions &,int32 Pass) const
```

[Разбор связанной реализации](symbols-0530.md#sym-529838)

<a id="sym-529850"></a>

## UE::Mutable::Private::ASTOpBoolEqualIntConst::ASTOpBoolEqualIntConst

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpBoolEqualIntConst.cpp, строка 15 · function

```
UE::Mutable::Private::ASTOpBoolEqualIntConst::ASTOpBoolEqualIntConst()
```

AST · строки 15–18

```
16 Инициализирует — : Value(this)
17 Пустое тело функции.
```

<a id="sym-529851"></a>

## UE::Mutable::Private::ASTOpBoolEqualIntConst::~ASTOpBoolEqualIntConst

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpBoolEqualIntConst.cpp, строка 21 · function

```
UE::Mutable::Private::ASTOpBoolEqualIntConst::~ASTOpBoolEqualIntConst()
```

Передаёт управление ASTOp::RemoveChildren без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 21–25

```
24 Вызывает ASTOp::RemoveChildren()
```

<a id="sym-529852"></a>

## UE::Mutable::Private::ASTOpBoolEqualIntConst::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpBoolEqualIntConst.cpp, строка 28 · function

```
bool UE::Mutable::Private::ASTOpBoolEqualIntConst::IsEqual(const ASTOp & otherUntyped) const
```

AST · строки 28–36

```
30 Если (otherUntyped.GetOpType()==GetOpType())
32   Объявляет — const ASTOpBoolEqualIntConst* other = static_cast<const ASTOpBoolEqualIntConst*>(&otherUntyped);
33   Возвращает Value == other->Value && Constant == other->Constant
35 Возвращает false
```

<a id="sym-529853"></a>

## UE::Mutable::Private::ASTOpBoolEqualIntConst::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpBoolEqualIntConst.cpp, строка 39 · function

```
UE::Mutable::Private::Ptr<ASTOp> UE::Mutable::Private::ASTOpBoolEqualIntConst::Clone(MapChildFuncRef mapChild) const
```

AST · строки 39–45

```
41 Объявляет — Ptr<ASTOpBoolEqualIntConst> n = new ASTOpBoolEqualIntConst();
42 Записывает в n->Value значение mapChild(Value.child())
43 Записывает в n->Constant значение Constant
44 Возвращает n
```

<a id="sym-529854"></a>

## UE::Mutable::Private::ASTOpBoolEqualIntConst::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpBoolEqualIntConst.cpp, строка 48 · function

```
void UE::Mutable::Private::ASTOpBoolEqualIntConst::ForEachChild(const TFunctionRef<void (ASTChild &)> f)
```

Передаёт управление f с аргументами Value. Сам вызов записан как отдельная инструкция.

AST · строки 48–51

```
50 Вызывает f(Value)
```

<a id="sym-529855"></a>

## UE::Mutable::Private::ASTOpBoolEqualIntConst::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpBoolEqualIntConst.cpp, строка 54 · function

```
uint32 UE::Mutable::Private::ASTOpBoolEqualIntConst::Hash() const
```

AST · строки 54–62

```
56 Объявляет — uint32 Result = GetTypeHash(GetOpType());
58 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Value))
59 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Constant))
61 Возвращает Result
```

<a id="sym-529856"></a>

## UE::Mutable::Private::ASTOpBoolEqualIntConst::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpBoolEqualIntConst.cpp, строка 65 · function

```
void UE::Mutable::Private::ASTOpBoolEqualIntConst::Link(FProgram & Program,FLinkerOptions *)
```

AST · строки 65–86

```
68 Если (!LinkedAddress)
70   Объявляет — FOperation::BoolEqualScalarConstArgs Args;
71   Вызывает FMemory::Memzero(Args)
73   Записывает в Args.Constant значение Constant
75   Если (Value)
77     Записывает в Args.Value значение Value->LinkedAddress
80   Операция — ++Program.NumOps
81   Записывает в LinkedAddress значение MakeProgramAddress(GetOpType(), Program.ByteCode.Num())
83   Вызывает AppendCode(Program.ByteCode, GetOpType())
84   Вызывает AppendCode(Program.ByteCode, Args)
```

<a id="sym-529857"></a>

## UE::Mutable::Private::ASTOpBoolEqualIntConst::EvaluateBool

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpBoolEqualIntConst.cpp, строка 89 · function

```
ASTOp::FBoolEvalResult UE::Mutable::Private::ASTOpBoolEqualIntConst::EvaluateBool(ASTOpList & Facts,FEvaluateBoolCache * Cache) const
```

AST · строки 89–131

```
91 Объявляет — FEvaluateBoolCache LocalCache;
92 Если (!Cache)
94   Записывает в Cache значение &LocalCache
96 Иначе
99   Объявляет — FEvaluateBoolCache::iterator it = Cache->find(this);
100   Если (it != Cache->end())
102     Возвращает it->second
106 Объявляет — FBoolEvalResult Result = BET_UNKNOWN;
108 Если (!Value)
110   Возвращает Result
113 Объявляет — bool bIntUnknown = true;
114 Объявляет — int32 IntResult = Value->EvaluateInt(Facts, bIntUnknown);
115 Если (bIntUnknown)
117   Записывает в Result значение BET_UNKNOWN
119 Иначе
119   Если (IntResult == Constant)
121     Записывает в Result значение BET_TRUE
123   Иначе
125     Записывает в Result значение BET_FALSE
128 Записывает в (*Cache)[this] значение Result
130 Возвращает Result
```

<a id="sym-529858"></a>

## UE::Mutable::Private::ASTOpBoolEqualIntConst::ASTOpBoolEqualIntConst

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpBoolEqualIntConst.h, строка 25 · prototype

```
UE::Mutable::Private::ASTOpBoolEqualIntConst::ASTOpBoolEqualIntConst()
```

[Разбор связанной реализации](symbols-0530.md#sym-529850)

<a id="sym-529859"></a>

## UE::Mutable::Private::ASTOpBoolEqualIntConst::ASTOpBoolEqualIntConst

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpBoolEqualIntConst.h, строка 26 · prototype

```
UE::Mutable::Private::ASTOpBoolEqualIntConst::ASTOpBoolEqualIntConst(const ASTOpBoolEqualIntConst &)
```

Явное объявление · строки 26–26

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-529860"></a>

## UE::Mutable::Private::ASTOpBoolEqualIntConst::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpBoolEqualIntConst.h, строка 30 · function

```
EOpType UE::Mutable::Private::ASTOpBoolEqualIntConst::GetOpType() const
```

AST · строки 30–30

```
30 Возвращает EOpType::BO_EQUAL_INT_CONST
```

<a id="sym-529861"></a>

## UE::Mutable::Private::ASTOpBoolEqualIntConst::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpBoolEqualIntConst.h, строка 31 · prototype

```
uint32 UE::Mutable::Private::ASTOpBoolEqualIntConst::Hash() const
```

[Разбор связанной реализации](symbols-0530.md#sym-529855)

<a id="sym-529862"></a>

## UE::Mutable::Private::ASTOpBoolEqualIntConst::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpBoolEqualIntConst.h, строка 32 · prototype

```
void UE::Mutable::Private::ASTOpBoolEqualIntConst::ForEachChild(const TFunctionRef<void (ASTChild &)>)
```

[Разбор связанной реализации](symbols-0530.md#sym-529854)

<a id="sym-529863"></a>

## UE::Mutable::Private::ASTOpBoolEqualIntConst::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpBoolEqualIntConst.h, строка 33 · prototype

```
bool UE::Mutable::Private::ASTOpBoolEqualIntConst::IsEqual(const ASTOp & otherUntyped) const
```

[Разбор связанной реализации](symbols-0530.md#sym-529852)

<a id="sym-529864"></a>

## UE::Mutable::Private::ASTOpBoolEqualIntConst::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpBoolEqualIntConst.h, строка 34 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpBoolEqualIntConst::Clone(MapChildFuncRef mapChild) const
```

[Разбор связанной реализации](symbols-0530.md#sym-529853)

<a id="sym-529865"></a>

## UE::Mutable::Private::ASTOpBoolEqualIntConst::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpBoolEqualIntConst.h, строка 35 · prototype

```
void UE::Mutable::Private::ASTOpBoolEqualIntConst::Link(FProgram & program,FLinkerOptions *)
```

[Разбор связанной реализации](symbols-0530.md#sym-529856)

<a id="sym-529866"></a>

## UE::Mutable::Private::ASTOpBoolEqualIntConst::EvaluateBool

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpBoolEqualIntConst.h, строка 36 · prototype

```
FBoolEvalResult UE::Mutable::Private::ASTOpBoolEqualIntConst::EvaluateBool(ASTOpList & Facts,FEvaluateBoolCache *) const
```

[Разбор связанной реализации](symbols-0530.md#sym-529857)

<a id="sym-529867"></a>

## UE::Mutable::Private::ASTOpBoolNot::ASTOpBoolNot

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpBoolNot.cpp, строка 14 · function

```
UE::Mutable::Private::ASTOpBoolNot::ASTOpBoolNot()
```

AST · строки 14–17

```
15 Инициализирует — : A(this)
16 Пустое тело функции.
```

<a id="sym-529868"></a>

## UE::Mutable::Private::ASTOpBoolNot::~ASTOpBoolNot

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpBoolNot.cpp, строка 20 · function

```
UE::Mutable::Private::ASTOpBoolNot::~ASTOpBoolNot()
```

Передаёт управление ASTOp::RemoveChildren без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 20–24

```
23 Вызывает ASTOp::RemoveChildren()
```

<a id="sym-529869"></a>

## UE::Mutable::Private::ASTOpBoolNot::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpBoolNot.cpp, строка 27 · function

```
bool UE::Mutable::Private::ASTOpBoolNot::IsEqual(const ASTOp & OtherUntyped) const
```

AST · строки 27–35

```
29 Если (OtherUntyped.GetOpType()==GetOpType())
31   Объявляет — const ASTOpBoolNot* Other = static_cast<const ASTOpBoolNot*>(&OtherUntyped);
32   Возвращает A == Other->A
34 Возвращает false
```

<a id="sym-529870"></a>

## UE::Mutable::Private::ASTOpBoolNot::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpBoolNot.cpp, строка 38 · function

```
uint32 UE::Mutable::Private::ASTOpBoolNot::Hash() const
```

AST · строки 38–45

```
40 Объявляет — uint32 Result = GetTypeHash(GetOpType());
42 Записывает в Result значение HashCombineFast(Result, GetTypeHash(A))
44 Возвращает Result
```

<a id="sym-529871"></a>

## UE::Mutable::Private::ASTOpBoolNot::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpBoolNot.cpp, строка 48 · function

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpBoolNot::Clone(MapChildFuncRef MapChild) const
```

AST · строки 48–53

```
50 Объявляет — Ptr<ASTOpBoolNot> New = new ASTOpBoolNot();
51 Записывает в New->A значение MapChild(A.child())
52 Возвращает New
```

<a id="sym-529872"></a>

## UE::Mutable::Private::ASTOpBoolNot::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpBoolNot.cpp, строка 56 · function

```
void UE::Mutable::Private::ASTOpBoolNot::ForEachChild(const TFunctionRef<void (ASTChild &)> Func)
```

Передаёт управление Func с аргументами A. Сам вызов записан как отдельная инструкция.

AST · строки 56–59

```
58 Вызывает Func(A)
```

<a id="sym-529873"></a>

## UE::Mutable::Private::ASTOpBoolNot::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpBoolNot.cpp, строка 62 · function

```
void UE::Mutable::Private::ASTOpBoolNot::Link(FProgram & Program,FLinkerOptions *)
```

AST · строки 62–82

```
65 Если (!LinkedAddress)
67   Объявляет — FOperation::BoolNotArgs Args;
68   Вызывает FMemory::Memzero(Args)
70   Если (A)
72     Записывает в Args.A значение A->LinkedAddress
75   Операция — ++Program.NumOps
76   Записывает в LinkedAddress значение MakeProgramAddress(GetOpType(), Program.ByteCode.Num())
78   Вызывает AppendCode(Program.ByteCode, GetOpType())
79   Вызывает AppendCode(Program.ByteCode, Args)
```

<a id="sym-529874"></a>

## UE::Mutable::Private::ASTOpBoolNot::EvaluateBool

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpBoolNot.cpp, строка 85 · function

```
ASTOp::FBoolEvalResult UE::Mutable::Private::ASTOpBoolNot::EvaluateBool(ASTOpList & Facts,FEvaluateBoolCache * Cache) const
```

AST · строки 85–120

```
87 Объявляет — FEvaluateBoolCache LocalCache;
88 Если (!Cache)
90   Записывает в Cache значение &LocalCache
92 Иначе
95   Объявляет — FEvaluateBoolCache::iterator it = Cache->find(this);
96   Если (it != Cache->end())
98     Возвращает it->second
102 Объявляет — FBoolEvalResult Result = BET_UNKNOWN;
104 Если (A)
106   Объявляет — FBoolEvalResult child = A->EvaluateBool(Facts, Cache);
107   Если (child == BET_TRUE)
109     Записывает в Result значение BET_FALSE
111   Иначе
111     Если (child == BET_FALSE)
113       Записывает в Result значение BET_TRUE
117 Записывает в (*Cache)[this] значение Result
119 Возвращает Result
```

<a id="sym-529875"></a>

## UE::Mutable::Private::ASTOpBoolNot::OptimiseSemantic

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpBoolNot.cpp, строка 123 · function

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpBoolNot::OptimiseSemantic(const FModelOptimizationOptions &,int32 Pass) const
```

AST · строки 123–135

```
125 Объявляет — Ptr<ASTOp> Result;
127 Объявляет — Ptr<ASTOp> Source = A.child();
128 Если (Source && Source->GetOpType() == EOpType::BO_CONSTANT)
130   Объявляет — const ASTOpConstantBool* TypedSource = static_cast<const ASTOpConstantBool*>(Source.get());
131   Записывает в Result значение new ASTOpConstantBool(!TypedSource->bValue)
134 Возвращает Result
```

<a id="sym-529876"></a>

## UE::Mutable::Private::ASTOpBoolNot::ASTOpBoolNot

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpBoolNot.h, строка 24 · prototype

```
UE::Mutable::Private::ASTOpBoolNot::ASTOpBoolNot()
```

[Разбор связанной реализации](symbols-0530.md#sym-529867)

<a id="sym-529877"></a>

## UE::Mutable::Private::ASTOpBoolNot::ASTOpBoolNot

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpBoolNot.h, строка 25 · prototype

```
UE::Mutable::Private::ASTOpBoolNot::ASTOpBoolNot(const ASTOpBoolNot &)
```

Явное объявление · строки 25–25

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-529878"></a>

## UE::Mutable::Private::ASTOpBoolNot::~ASTOpBoolNot

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpBoolNot.h, строка 26 · prototype

```
UE::Mutable::Private::ASTOpBoolNot::~ASTOpBoolNot()
```

[Разбор связанной реализации](symbols-0530.md#sym-529868)

<a id="sym-529879"></a>

## UE::Mutable::Private::ASTOpBoolNot::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpBoolNot.h, строка 29 · function

```
EOpType UE::Mutable::Private::ASTOpBoolNot::GetOpType() const
```

AST · строки 29–29

```
29 Возвращает EOpType::BO_NOT
```

<a id="sym-529880"></a>

## UE::Mutable::Private::ASTOpBoolNot::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpBoolNot.h, строка 30 · prototype

```
uint32 UE::Mutable::Private::ASTOpBoolNot::Hash() const
```

[Разбор связанной реализации](symbols-0530.md#sym-529870)

<a id="sym-529881"></a>

## UE::Mutable::Private::ASTOpBoolNot::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpBoolNot.h, строка 31 · prototype

```
bool UE::Mutable::Private::ASTOpBoolNot::IsEqual(const ASTOp &) const
```

[Разбор связанной реализации](symbols-0530.md#sym-529869)

<a id="sym-529882"></a>

## UE::Mutable::Private::ASTOpBoolNot::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpBoolNot.h, строка 32 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpBoolNot::Clone(MapChildFuncRef) const
```

[Разбор связанной реализации](symbols-0530.md#sym-529871)

<a id="sym-529883"></a>

## UE::Mutable::Private::ASTOpBoolNot::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpBoolNot.h, строка 33 · prototype

```
void UE::Mutable::Private::ASTOpBoolNot::ForEachChild(const TFunctionRef<void (ASTChild &)>)
```

[Разбор связанной реализации](symbols-0530.md#sym-529872)

<a id="sym-529884"></a>

## UE::Mutable::Private::ASTOpBoolNot::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpBoolNot.h, строка 34 · prototype

```
void UE::Mutable::Private::ASTOpBoolNot::Link(FProgram &,FLinkerOptions *)
```

[Разбор связанной реализации](symbols-0530.md#sym-529873)

<a id="sym-529885"></a>

## UE::Mutable::Private::ASTOpBoolNot::EvaluateBool

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpBoolNot.h, строка 35 · prototype

```
FBoolEvalResult UE::Mutable::Private::ASTOpBoolNot::EvaluateBool(ASTOpList & Facts,FEvaluateBoolCache *) const
```

[Разбор связанной реализации](symbols-0530.md#sym-529874)

<a id="sym-529886"></a>

## UE::Mutable::Private::ASTOpBoolNot::OptimiseSemantic

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpBoolNot.h, строка 36 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpBoolNot::OptimiseSemantic(const FModelOptimizationOptions &,int32 Pass) const
```

[Разбор связанной реализации](symbols-0530.md#sym-529875)

<a id="sym-529887"></a>

## UE::Mutable::Private::ASTOpBoolOr::ASTOpBoolOr

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpBoolOr.cpp, строка 14 · function

```
UE::Mutable::Private::ASTOpBoolOr::ASTOpBoolOr()
```

AST · строки 14–18

```
15 Инициализирует — : A(this) , B(this)
17 Пустое тело функции.
```

<a id="sym-529888"></a>

## UE::Mutable::Private::ASTOpBoolOr::~ASTOpBoolOr

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpBoolOr.cpp, строка 21 · function

```
UE::Mutable::Private::ASTOpBoolOr::~ASTOpBoolOr()
```

Передаёт управление ASTOp::RemoveChildren без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 21–25

```
24 Вызывает ASTOp::RemoveChildren()
```

<a id="sym-529889"></a>

## UE::Mutable::Private::ASTOpBoolOr::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpBoolOr.cpp, строка 28 · function

```
bool UE::Mutable::Private::ASTOpBoolOr::IsEqual(const ASTOp & OtherUntyped) const
```

AST · строки 28–37

```
30 Если (OtherUntyped.GetOpType()==GetOpType())
32   Объявляет — const ASTOpBoolOr* Other = static_cast<const ASTOpBoolOr*>(&OtherUntyped);
33   Возвращает A == Other->A && B == Other->B
36 Возвращает false
```

<a id="sym-529890"></a>

## UE::Mutable::Private::ASTOpBoolOr::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpBoolOr.cpp, строка 40 · function

```
uint32 UE::Mutable::Private::ASTOpBoolOr::Hash() const
```

AST · строки 40–48

```
42 Объявляет — uint32 Result = GetTypeHash(GetOpType());
44 Записывает в Result значение HashCombineFast(Result, GetTypeHash(A))
45 Записывает в Result значение HashCombineFast(Result, GetTypeHash(B))
47 Возвращает Result
```

<a id="sym-529891"></a>

## UE::Mutable::Private::ASTOpBoolOr::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpBoolOr.cpp, строка 51 · function

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpBoolOr::Clone(MapChildFuncRef MapChild) const
```

AST · строки 51–57

```
53 Объявляет — Ptr<ASTOpBoolOr> New = new ASTOpBoolOr();
54 Записывает в New->A значение MapChild(A.child())
55 Записывает в New->B значение MapChild(B.child())
56 Возвращает New
```

<a id="sym-529892"></a>

## UE::Mutable::Private::ASTOpBoolOr::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpBoolOr.cpp, строка 60 · function

```
void UE::Mutable::Private::ASTOpBoolOr::ForEachChild(const TFunctionRef<void (ASTChild &)> Func)
```

AST · строки 60–64

```
62 Вызывает Func(A)
63 Вызывает Func(B)
```

<a id="sym-529893"></a>

## UE::Mutable::Private::ASTOpBoolOr::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpBoolOr.cpp, строка 67 · function

```
void UE::Mutable::Private::ASTOpBoolOr::Link(FProgram & Program,FLinkerOptions *)
```

AST · строки 67–92

```
70 Если (!LinkedAddress)
72   Объявляет — FOperation::BoolBinaryArgs Args;
73   Вызывает FMemory::Memzero(Args)
75   Если (A)
77     Записывает в Args.A значение A->LinkedAddress
80   Если (B)
82     Записывает в Args.B значение B->LinkedAddress
85   Операция — ++Program.NumOps
86   Записывает в LinkedAddress значение MakeProgramAddress(GetOpType(), Program.ByteCode.Num())
88   Вызывает AppendCode(Program.ByteCode, GetOpType())
89   Вызывает AppendCode(Program.ByteCode, Args)
```

<a id="sym-529894"></a>

## UE::Mutable::Private::ASTOpBoolOr::EvaluateBool

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpBoolOr.cpp, строка 95 · function

```
ASTOp::FBoolEvalResult UE::Mutable::Private::ASTOpBoolOr::EvaluateBool(ASTOpList & Facts,FEvaluateBoolCache * Cache) const
```

AST · строки 95–153

```
97 Объявляет — FEvaluateBoolCache LocalCache;
98 Если (!Cache)
100   Записывает в Cache значение &LocalCache
102 Иначе
105   Объявляет — FEvaluateBoolCache::iterator it = Cache->find(this);
106   Если (it != Cache->end())
108     Возвращает it->second
112 Объявляет — FBoolEvalResult Result = BET_UNKNOWN;
114 Объявляет — FBoolEvalResult resultA = BET_UNKNOWN;
115 Объявляет — FBoolEvalResult resultB = BET_UNKNOWN;
116 Цикл — for (int32 f = 0; f < Facts.Num(); ++f)
118   Если (A && resultA == BET_UNKNOWN)
120     Записывает в resultA значение A->EvaluateBool(Facts, Cache)
122     Если (resultA == BET_TRUE || resultB == BET_TRUE)
124       Записывает в Result значение BET_TRUE
125       Выходит из ближайшего цикла или switch — break;
127     Если (resultA == BET_FALSE && resultB == BET_FALSE)
129       Записывает в Result значение BET_FALSE
130       Выходит из ближайшего цикла или switch — break;
133   Если (B && resultB == BET_UNKNOWN)
135     Записывает в resultB значение B->EvaluateBool(Facts, Cache)
137     Если (resultA == BET_TRUE || resultB == BET_TRUE)
139       Записывает в Result значение BET_TRUE
140       Выходит из ближайшего цикла или switch — break;
142     Если (resultA == BET_FALSE && resultB == BET_FALSE)
144       Записывает в Result значение BET_FALSE
145       Выходит из ближайшего цикла или switch — break;
150 Записывает в (*Cache)[this] значение Result
152 Возвращает Result
```

<a id="sym-529895"></a>

## UE::Mutable::Private::ASTOpBoolOr::OptimiseSemantic

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpBoolOr.cpp, строка 156 · function

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpBoolOr::OptimiseSemantic(const FModelOptimizationOptions &,int32 Pass) const
```

AST · строки 156–237

```
158 Объявляет — Ptr<ASTOp> Result;
160 Объявляет — bool bChanged = false;
161 Объявляет — Ptr<ASTOp> aAt = A.child();
162 Объявляет — Ptr<ASTOp> bAt = B.child();
163 Если (!aAt)
165   Записывает в Result значение bAt
166   Записывает в bChanged значение true
168 Иначе
168   Если (!bAt)
170     Записывает в Result значение aAt
171     Записывает в bChanged значение true
173   Иначе
173     Если (aAt->GetOpType() == EOpType::BO_CONSTANT)
175       Если (static_cast<const ASTOpConstantBool*>(aAt.get())->bValue)
177         Записывает в Result значение aAt
178         Записывает в bChanged значение true
180       Иначе
182         Записывает в Result значение bAt
183         Записывает в bChanged значение true
186     Иначе
186       Если (bAt->GetOpType() == EOpType::BO_CONSTANT)
188         Если (static_cast<const ASTOpConstantBool*>(bAt.get())->bValue)
190           Записывает в Result значение bAt
191           Записывает в bChanged значение true
193         Иначе
195           Записывает в Result значение aAt
196           Записывает в bChanged значение true
201       Иначе
201         Если (aAt->GetOpType() == EOpType::BO_OR)
203           Объявляет — const ASTOpBoolOr* typedA = static_cast<const ASTOpBoolOr*>(aAt.get());
204           Если (typedA->A.child() == bAt || typedA->B.child() == bAt)
208             Записывает в Result значение aAt
209             Записывает в bChanged значение true
212         Иначе
212           Если (bAt->GetOpType() == EOpType::BO_OR)
214             Объявляет — const ASTOpBoolOr* typedB = static_cast<const ASTOpBoolOr*>(bAt.get());
215             Если (typedB->B.child() == aAt || typedB->B.child() == bAt)
219               Записывает в Result значение bAt
220               Записывает в bChanged значение true
224           Иначе
224             Если (aAt == bAt || *aAt == *bAt)
226               Записывает в Result значение aAt
227               Записывает в bChanged значение true
231 Если (bChanged && !Result)
233   Записывает в Result значение new ASTOpConstantBool(false)
236 Возвращает Result
```

<a id="sym-529896"></a>

## UE::Mutable::Private::ASTOpBoolOr::ASTOpBoolOr

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpBoolOr.h, строка 25 · prototype

```
UE::Mutable::Private::ASTOpBoolOr::ASTOpBoolOr()
```

[Разбор связанной реализации](symbols-0530.md#sym-529887)

<a id="sym-529897"></a>

## UE::Mutable::Private::ASTOpBoolOr::ASTOpBoolOr

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpBoolOr.h, строка 26 · prototype

```
UE::Mutable::Private::ASTOpBoolOr::ASTOpBoolOr(const ASTOpBoolOr &)
```

Явное объявление · строки 26–26

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-529898"></a>

## UE::Mutable::Private::ASTOpBoolOr::~ASTOpBoolOr

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpBoolOr.h, строка 27 · prototype

```
UE::Mutable::Private::ASTOpBoolOr::~ASTOpBoolOr()
```

[Разбор связанной реализации](symbols-0530.md#sym-529888)

<a id="sym-529899"></a>

## UE::Mutable::Private::ASTOpBoolOr::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpBoolOr.h, строка 30 · function

```
EOpType UE::Mutable::Private::ASTOpBoolOr::GetOpType() const
```

AST · строки 30–30

```
30 Возвращает EOpType::BO_OR
```

<a id="sym-529900"></a>

## UE::Mutable::Private::ASTOpBoolOr::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpBoolOr.h, строка 31 · prototype

```
uint32 UE::Mutable::Private::ASTOpBoolOr::Hash() const
```

[Разбор связанной реализации](symbols-0530.md#sym-529890)

<a id="sym-529901"></a>

## UE::Mutable::Private::ASTOpBoolOr::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpBoolOr.h, строка 32 · prototype

```
bool UE::Mutable::Private::ASTOpBoolOr::IsEqual(const ASTOp &) const
```

[Разбор связанной реализации](symbols-0530.md#sym-529889)

<a id="sym-529902"></a>

## UE::Mutable::Private::ASTOpBoolOr::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpBoolOr.h, строка 33 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpBoolOr::Clone(MapChildFuncRef) const
```

[Разбор связанной реализации](symbols-0530.md#sym-529891)

<a id="sym-529903"></a>

## UE::Mutable::Private::ASTOpBoolOr::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpBoolOr.h, строка 34 · prototype

```
void UE::Mutable::Private::ASTOpBoolOr::ForEachChild(const TFunctionRef<void (ASTChild &)>)
```

[Разбор связанной реализации](symbols-0530.md#sym-529892)

<a id="sym-529904"></a>

## UE::Mutable::Private::ASTOpBoolOr::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpBoolOr.h, строка 35 · prototype

```
void UE::Mutable::Private::ASTOpBoolOr::Link(FProgram &,FLinkerOptions *)
```

[Разбор связанной реализации](symbols-0530.md#sym-529893)

<a id="sym-529905"></a>

## UE::Mutable::Private::ASTOpBoolOr::EvaluateBool

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpBoolOr.h, строка 36 · prototype

```
FBoolEvalResult UE::Mutable::Private::ASTOpBoolOr::EvaluateBool(ASTOpList & Facts,FEvaluateBoolCache *) const
```

[Разбор связанной реализации](symbols-0530.md#sym-529894)

<a id="sym-529906"></a>

## UE::Mutable::Private::ASTOpBoolOr::OptimiseSemantic

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpBoolOr.h, строка 37 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpBoolOr::OptimiseSemantic(const FModelOptimizationOptions &,int32 Pass) const
```

[Разбор связанной реализации](symbols-0530.md#sym-529895)

<a id="sym-529907"></a>

## UE::Mutable::Private::ASTOpColorArithmetic::ASTOpColorArithmetic

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpColorArithmetic.cpp, строка 13 · function

```
UE::Mutable::Private::ASTOpColorArithmetic::ASTOpColorArithmetic()
```

AST · строки 13–17

```
14 Инициализирует — : A(this) , B(this)
16 Пустое тело функции.
```

<a id="sym-529908"></a>

## UE::Mutable::Private::ASTOpColorArithmetic::~ASTOpColorArithmetic

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpColorArithmetic.cpp, строка 20 · function

```
UE::Mutable::Private::ASTOpColorArithmetic::~ASTOpColorArithmetic()
```

Передаёт управление ASTOp::RemoveChildren без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 20–24

```
23 Вызывает ASTOp::RemoveChildren()
```

<a id="sym-529909"></a>

## UE::Mutable::Private::ASTOpColorArithmetic::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpColorArithmetic.cpp, строка 27 · function

```
bool UE::Mutable::Private::ASTOpColorArithmetic::IsEqual(const ASTOp & OtherUntyped) const
```

AST · строки 27–37

```
29 Если (OtherUntyped.GetOpType()==GetOpType())
31   Объявляет — const ASTOpColorArithmetic* Other = static_cast<const ASTOpColorArithmetic*>(&OtherUntyped);
32   Возвращает A == Other->A && B == Other->B && Operation == Other->Operation
36 Возвращает false
```

<a id="sym-529910"></a>

## UE::Mutable::Private::ASTOpColorArithmetic::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpColorArithmetic.cpp, строка 40 · function

```
uint32 UE::Mutable::Private::ASTOpColorArithmetic::Hash() const
```

AST · строки 40–49

```
42 Объявляет — uint32 Result = GetTypeHash(GetOpType());
44 Записывает в Result значение HashCombineFast(Result, GetTypeHash(A))
45 Записывает в Result значение HashCombineFast(Result, GetTypeHash(B))
46 Записывает в Result значение HashCombineFast(Result, Operation)
48 Возвращает Result
```

<a id="sym-529911"></a>

## UE::Mutable::Private::ASTOpColorArithmetic::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpColorArithmetic.cpp, строка 52 · function

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpColorArithmetic::Clone(MapChildFuncRef MapChild) const
```

AST · строки 52–59

```
54 Объявляет — Ptr<ASTOpColorArithmetic> New = new ASTOpColorArithmetic();
55 Записывает в New->A значение MapChild(A.child())
56 Записывает в New->B значение MapChild(B.child())
57 Записывает в New->Operation значение Operation
58 Возвращает New
```

<a id="sym-529912"></a>

## UE::Mutable::Private::ASTOpColorArithmetic::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpColorArithmetic.cpp, строка 62 · function

```
void UE::Mutable::Private::ASTOpColorArithmetic::ForEachChild(const TFunctionRef<void (ASTChild &)> Func)
```

AST · строки 62–66

```
64 Вызывает Func(A)
65 Вызывает Func(B)
```

<a id="sym-529913"></a>

## UE::Mutable::Private::ASTOpColorArithmetic::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpColorArithmetic.cpp, строка 69 · function

```
void UE::Mutable::Private::ASTOpColorArithmetic::Link(FProgram & Program,FLinkerOptions *)
```

AST · строки 69–96

```
72 Если (!LinkedAddress)
74   Объявляет — FOperation::ArithmeticArgs Args;
75   Вызывает FMemory::Memzero(Args)
77   Если (A)
79     Записывает в Args.A значение A->LinkedAddress
82   Если (B)
84     Записывает в Args.B значение B->LinkedAddress
87   Записывает в Args.Operation значение Operation
89   Операция — ++Program.NumOps
90   Записывает в LinkedAddress значение MakeProgramAddress(GetOpType(), Program.ByteCode.Num())
92   Вызывает AppendCode(Program.ByteCode, GetOpType())
93   Вызывает AppendCode(Program.ByteCode, Args)
```

<a id="sym-529914"></a>

## UE::Mutable::Private::ASTOpColorArithmetic::ASTOpColorArithmetic

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpColorArithmetic.h, строка 26 · prototype

```
UE::Mutable::Private::ASTOpColorArithmetic::ASTOpColorArithmetic()
```

[Разбор связанной реализации](symbols-0530.md#sym-529907)

<a id="sym-529915"></a>

## UE::Mutable::Private::ASTOpColorArithmetic::ASTOpColorArithmetic

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpColorArithmetic.h, строка 27 · prototype

```
UE::Mutable::Private::ASTOpColorArithmetic::ASTOpColorArithmetic(const ASTOpColorArithmetic &)
```

Явное объявление · строки 27–27

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-529916"></a>

## UE::Mutable::Private::ASTOpColorArithmetic::~ASTOpColorArithmetic

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpColorArithmetic.h, строка 28 · prototype

```
UE::Mutable::Private::ASTOpColorArithmetic::~ASTOpColorArithmetic()
```

[Разбор связанной реализации](symbols-0530.md#sym-529908)

<a id="sym-529917"></a>

## UE::Mutable::Private::ASTOpColorArithmetic::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpColorArithmetic.h, строка 31 · function

```
EOpType UE::Mutable::Private::ASTOpColorArithmetic::GetOpType() const
```

AST · строки 31–31

```
31 Возвращает EOpType::CO_ARITHMETIC
```

<a id="sym-529918"></a>

## UE::Mutable::Private::ASTOpColorArithmetic::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpColorArithmetic.h, строка 32 · prototype

```
uint32 UE::Mutable::Private::ASTOpColorArithmetic::Hash() const
```

[Разбор связанной реализации](symbols-0530.md#sym-529910)

<a id="sym-529919"></a>

## UE::Mutable::Private::ASTOpColorArithmetic::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpColorArithmetic.h, строка 33 · prototype

```
bool UE::Mutable::Private::ASTOpColorArithmetic::IsEqual(const ASTOp &) const
```

[Разбор связанной реализации](symbols-0530.md#sym-529909)

<a id="sym-529920"></a>

## UE::Mutable::Private::ASTOpColorArithmetic::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpColorArithmetic.h, строка 34 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpColorArithmetic::Clone(MapChildFuncRef) const
```

[Разбор связанной реализации](symbols-0530.md#sym-529911)

<a id="sym-529921"></a>

## UE::Mutable::Private::ASTOpColorArithmetic::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpColorArithmetic.h, строка 35 · prototype

```
void UE::Mutable::Private::ASTOpColorArithmetic::ForEachChild(const TFunctionRef<void (ASTChild &)>)
```

[Разбор связанной реализации](symbols-0530.md#sym-529912)

<a id="sym-529922"></a>

## UE::Mutable::Private::ASTOpColorArithmetic::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpColorArithmetic.h, строка 36 · prototype

```
void UE::Mutable::Private::ASTOpColorArithmetic::Link(FProgram &,FLinkerOptions *)
```

[Разбор связанной реализации](symbols-0530.md#sym-529913)

<a id="sym-529923"></a>

## UE::Mutable::Private::ASTOpColorFromScalars::ASTOpColorFromScalars

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpColorFromScalars.cpp, строка 29 · function

```
UE::Mutable::Private::ASTOpColorFromScalars::ASTOpColorFromScalars()
```

AST · строки 29–32

```
30 Инициализирует — : V{ ASTChild(this),ASTChild(this),ASTChild(this),ASTChild(this) }
31 Пустое тело функции.
```

<a id="sym-529924"></a>

## UE::Mutable::Private::ASTOpColorFromScalars::~ASTOpColorFromScalars

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpColorFromScalars.cpp, строка 35 · function

```
UE::Mutable::Private::ASTOpColorFromScalars::~ASTOpColorFromScalars()
```

Передаёт управление ASTOp::RemoveChildren без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 35–39

```
38 Вызывает ASTOp::RemoveChildren()
```

<a id="sym-529925"></a>

## UE::Mutable::Private::ASTOpColorFromScalars::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpColorFromScalars.cpp, строка 42 · function

```
bool UE::Mutable::Private::ASTOpColorFromScalars::IsEqual(const ASTOp & otherUntyped) const
```

AST · строки 42–57

```
44 Если (otherUntyped.GetOpType()==GetOpType())
46   Объявляет — const ASTOpColorFromScalars* Other = static_cast<const ASTOpColorFromScalars*>(&otherUntyped);
47   Цикл — for (int32 i = 0; i<MUTABLE_OP_MAX_SWIZZLE_CHANNELS; ++i)
49     Если (!(V[i] == Other->V[i]))
51       Возвращает false
54   Возвращает true
56 Возвращает false
```

<a id="sym-529926"></a>

## UE::Mutable::Private::ASTOpColorFromScalars::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpColorFromScalars.cpp, строка 60 · function

```
uint32 UE::Mutable::Private::ASTOpColorFromScalars::Hash() const
```

AST · строки 60–70

```
62 Объявляет — uint32 Result = GetTypeHash(GetOpType());
64 Записывает в Result значение HashCombineFast(Result, GetTypeHash(V[0]))
65 Записывает в Result значение HashCombineFast(Result, GetTypeHash(V[1]))
66 Записывает в Result значение HashCombineFast(Result, GetTypeHash(V[2]))
67 Записывает в Result значение HashCombineFast(Result, GetTypeHash(V[3]))
69 Возвращает Result
```

<a id="sym-529927"></a>

## UE::Mutable::Private::ASTOpColorFromScalars::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpColorFromScalars.cpp, строка 73 · function

```
UE::Mutable::Private::Ptr<ASTOp> UE::Mutable::Private::ASTOpColorFromScalars::Clone(MapChildFuncRef mapChild) const
```

AST · строки 73–81

```
75 Объявляет — UE::Mutable::Private::Ptr<ASTOpColorFromScalars> n = new ASTOpColorFromScalars();
76 Цикл — for (int32 i = 0; i < MUTABLE_OP_MAX_SWIZZLE_CHANNELS; ++i)
78   Записывает в n->V[i] значение mapChild(V[i].child())
80 Возвращает n
```

<a id="sym-529928"></a>

## UE::Mutable::Private::ASTOpColorFromScalars::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpColorFromScalars.cpp, строка 84 · function

```
void UE::Mutable::Private::ASTOpColorFromScalars::ForEachChild(const TFunctionRef<void (ASTChild &)> f)
```

AST · строки 84–90

```
86 Цикл — for (int32 i = 0; i < MUTABLE_OP_MAX_SWIZZLE_CHANNELS; ++i)
88   Вызывает f(V[i])
```

<a id="sym-529929"></a>

## UE::Mutable::Private::ASTOpColorFromScalars::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpColorFromScalars.cpp, строка 93 · function

```
void UE::Mutable::Private::ASTOpColorFromScalars::Link(FProgram & Program,FLinkerOptions *)
```

AST · строки 93–115

```
96 Если (!LinkedAddress)
98   Объявляет — FOperation::ColorFromScalarsArgs Args;
99   Вызывает FMemory::Memzero(Args)
101   Цикл — for (int32 i = 0; i < MUTABLE_OP_MAX_SWIZZLE_CHANNELS; ++i)
103     Если (V[i])
105       Записывает в Args.V[i] значение V[i]->LinkedAddress
109   Операция — ++Program.NumOps
110   Записывает в LinkedAddress значение MakeProgramAddress(GetOpType(), Program.ByteCode.Num())
112   Вызывает AppendCode(Program.ByteCode, GetOpType())
113   Вызывает AppendCode(Program.ByteCode, Args)
```

<a id="sym-529930"></a>

## UE::Mutable::Private::ASTOpColorFromScalars::ASTOpColorFromScalars

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpColorFromScalars.h, строка 24 · prototype

```
UE::Mutable::Private::ASTOpColorFromScalars::ASTOpColorFromScalars()
```

[Разбор связанной реализации](symbols-0530.md#sym-529923)

<a id="sym-529931"></a>

## UE::Mutable::Private::ASTOpColorFromScalars::ASTOpColorFromScalars

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpColorFromScalars.h, строка 25 · prototype

```
UE::Mutable::Private::ASTOpColorFromScalars::ASTOpColorFromScalars(const ASTOpColorFromScalars &)
```

Явное объявление · строки 25–25

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-529932"></a>

## UE::Mutable::Private::ASTOpColorFromScalars::~ASTOpColorFromScalars

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpColorFromScalars.h, строка 26 · prototype

```
UE::Mutable::Private::ASTOpColorFromScalars::~ASTOpColorFromScalars()
```

[Разбор связанной реализации](symbols-0530.md#sym-529924)

<a id="sym-529933"></a>

## UE::Mutable::Private::ASTOpColorFromScalars::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpColorFromScalars.h, строка 28 · function

```
EOpType UE::Mutable::Private::ASTOpColorFromScalars::GetOpType() const
```

AST · строки 28–28

```
28 Возвращает EOpType::CO_FROMSCALARS
```

<a id="sym-529934"></a>

## UE::Mutable::Private::ASTOpColorFromScalars::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpColorFromScalars.h, строка 29 · prototype

```
uint32 UE::Mutable::Private::ASTOpColorFromScalars::Hash() const
```

[Разбор связанной реализации](symbols-0530.md#sym-529926)

<a id="sym-529935"></a>

## UE::Mutable::Private::ASTOpColorFromScalars::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpColorFromScalars.h, строка 30 · prototype

```
bool UE::Mutable::Private::ASTOpColorFromScalars::IsEqual(const ASTOp & otherUntyped) const
```

[Разбор связанной реализации](symbols-0530.md#sym-529925)

<a id="sym-529936"></a>

## UE::Mutable::Private::ASTOpColorFromScalars::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpColorFromScalars.h, строка 31 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpColorFromScalars::Clone(MapChildFuncRef mapChild) const
```

[Разбор связанной реализации](symbols-0530.md#sym-529927)

<a id="sym-529937"></a>

## UE::Mutable::Private::ASTOpColorFromScalars::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpColorFromScalars.h, строка 32 · prototype

```
void UE::Mutable::Private::ASTOpColorFromScalars::ForEachChild(const TFunctionRef<void (ASTChild &)>)
```

[Разбор связанной реализации](symbols-0530.md#sym-529928)

<a id="sym-529938"></a>

## UE::Mutable::Private::ASTOpColorFromScalars::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpColorFromScalars.h, строка 33 · prototype

```
void UE::Mutable::Private::ASTOpColorFromScalars::Link(FProgram & program,FLinkerOptions * Options)
```

[Разбор связанной реализации](symbols-0530.md#sym-529929)

<a id="sym-529939"></a>

## UE::Mutable::Private::ASTOpColorSampleImage::ASTOpColorSampleImage

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpColorSampleImage.cpp, строка 13 · function

```
UE::Mutable::Private::ASTOpColorSampleImage::ASTOpColorSampleImage()
```

AST · строки 13–18

```
14 Инициализирует — : Image(this) , X(this) , Y(this)
17 Пустое тело функции.
```

<a id="sym-529940"></a>

## UE::Mutable::Private::ASTOpColorSampleImage::~ASTOpColorSampleImage

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpColorSampleImage.cpp, строка 21 · function

```
UE::Mutable::Private::ASTOpColorSampleImage::~ASTOpColorSampleImage()
```

Передаёт управление ASTOp::RemoveChildren без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 21–25

```
24 Вызывает ASTOp::RemoveChildren()
```

<a id="sym-529941"></a>

## UE::Mutable::Private::ASTOpColorSampleImage::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpColorSampleImage.cpp, строка 28 · function

```
bool UE::Mutable::Private::ASTOpColorSampleImage::IsEqual(const ASTOp & OtherUntyped) const
```

AST · строки 28–39

```
30 Если (OtherUntyped.GetOpType()==GetOpType())
32   Объявляет — const ASTOpColorSampleImage* Other = static_cast<const ASTOpColorSampleImage*>(&OtherUntyped);
33   Возвращает Image == Other->Image && X == Other->X && Y == Other->Y && Filter == Other->Filter
38 Возвращает false
```

<a id="sym-529942"></a>

## UE::Mutable::Private::ASTOpColorSampleImage::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpColorSampleImage.cpp, строка 42 · function

```
uint32 UE::Mutable::Private::ASTOpColorSampleImage::Hash() const
```

AST · строки 42–52

```
44 Объявляет — uint32 Result = GetTypeHash(GetOpType());
46 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Image))
47 Записывает в Result значение HashCombineFast(Result, GetTypeHash(X))
48 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Y))
49 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Filter))
51 Возвращает Result
```

<a id="sym-529943"></a>

## UE::Mutable::Private::ASTOpColorSampleImage::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpColorSampleImage.cpp, строка 55 · function

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpColorSampleImage::Clone(MapChildFuncRef MapChild) const
```

AST · строки 55–63

```
57 Объявляет — Ptr<ASTOpColorSampleImage> New = new ASTOpColorSampleImage();
58 Записывает в New->Image значение MapChild(Image.child())
59 Записывает в New->X значение MapChild(X.child())
60 Записывает в New->Y значение MapChild(Y.child())
61 Записывает в New->Filter значение Filter
62 Возвращает New
```

<a id="sym-529944"></a>

## UE::Mutable::Private::ASTOpColorSampleImage::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpColorSampleImage.cpp, строка 66 · function

```
void UE::Mutable::Private::ASTOpColorSampleImage::ForEachChild(const TFunctionRef<void (ASTChild &)> Func)
```

AST · строки 66–71

```
68 Вызывает Func(Image)
69 Вызывает Func(X)
70 Вызывает Func(Y)
```

<a id="sym-529945"></a>

## UE::Mutable::Private::ASTOpColorSampleImage::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpColorSampleImage.cpp, строка 74 · function

```
void UE::Mutable::Private::ASTOpColorSampleImage::Link(FProgram & Program,FLinkerOptions *)
```

AST · строки 74–105

```
77 Если (!LinkedAddress)
79   Объявляет — FOperation::ColorSampleImageArgs Args;
80   Вызывает FMemory::Memzero(Args)
82   Если (Image)
84     Записывает в Args.Image значение Image->LinkedAddress
87   Если (X)
89     Записывает в Args.X значение X->LinkedAddress
92   Если (Y)
94     Записывает в Args.Y значение Y->LinkedAddress
97   Записывает в Args.Filter значение Filter
99   Операция — ++Program.NumOps
100   Записывает в LinkedAddress значение MakeProgramAddress(GetOpType(), Program.ByteCode.Num())
102   Вызывает AppendCode(Program.ByteCode, GetOpType())
103   Вызывает AppendCode(Program.ByteCode, Args)
```

<a id="sym-529946"></a>

## UE::Mutable::Private::ASTOpColorSampleImage::ASTOpColorSampleImage

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpColorSampleImage.h, строка 27 · prototype

```
UE::Mutable::Private::ASTOpColorSampleImage::ASTOpColorSampleImage()
```

[Разбор связанной реализации](symbols-0530.md#sym-529939)

<a id="sym-529947"></a>

## UE::Mutable::Private::ASTOpColorSampleImage::ASTOpColorSampleImage

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpColorSampleImage.h, строка 28 · prototype

```
UE::Mutable::Private::ASTOpColorSampleImage::ASTOpColorSampleImage(const ASTOpColorSampleImage &)
```

Явное объявление · строки 28–28

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-529948"></a>

## UE::Mutable::Private::ASTOpColorSampleImage::~ASTOpColorSampleImage

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpColorSampleImage.h, строка 29 · prototype

```
UE::Mutable::Private::ASTOpColorSampleImage::~ASTOpColorSampleImage()
```

[Разбор связанной реализации](symbols-0530.md#sym-529940)

<a id="sym-529949"></a>

## UE::Mutable::Private::ASTOpColorSampleImage::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpColorSampleImage.h, строка 32 · function

```
EOpType UE::Mutable::Private::ASTOpColorSampleImage::GetOpType() const
```

AST · строки 32–32

```
32 Возвращает EOpType::CO_SAMPLEIMAGE
```

<a id="sym-529950"></a>

## UE::Mutable::Private::ASTOpColorSampleImage::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpColorSampleImage.h, строка 33 · prototype

```
uint32 UE::Mutable::Private::ASTOpColorSampleImage::Hash() const
```

[Разбор связанной реализации](symbols-0530.md#sym-529942)

<a id="sym-529951"></a>

## UE::Mutable::Private::ASTOpColorSampleImage::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpColorSampleImage.h, строка 34 · prototype

```
bool UE::Mutable::Private::ASTOpColorSampleImage::IsEqual(const ASTOp &) const
```

[Разбор связанной реализации](symbols-0530.md#sym-529941)

<a id="sym-529952"></a>

## UE::Mutable::Private::ASTOpColorSampleImage::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpColorSampleImage.h, строка 35 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpColorSampleImage::Clone(MapChildFuncRef) const
```

[Разбор связанной реализации](symbols-0530.md#sym-529943)

<a id="sym-529953"></a>

## UE::Mutable::Private::ASTOpColorSampleImage::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpColorSampleImage.h, строка 36 · prototype

```
void UE::Mutable::Private::ASTOpColorSampleImage::ForEachChild(const TFunctionRef<void (ASTChild &)>)
```

[Разбор связанной реализации](symbols-0530.md#sym-529944)

<a id="sym-529954"></a>

## UE::Mutable::Private::ASTOpColorSampleImage::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpColorSampleImage.h, строка 37 · prototype

```
void UE::Mutable::Private::ASTOpColorSampleImage::Link(FProgram &,FLinkerOptions *)
```

[Разбор связанной реализации](symbols-0530.md#sym-529945)

<a id="sym-529955"></a>

## UE::Mutable::Private::ASTOpColorSwizzle::ASTOpColorSwizzle

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpColorSwizzle.cpp, строка 30 · function

```
UE::Mutable::Private::ASTOpColorSwizzle::ASTOpColorSwizzle()
```

AST · строки 30–33

```
31 Инициализирует — : Sources{ ASTChild(this),ASTChild(this),ASTChild(this),ASTChild(this) }
32 Пустое тело функции.
```

<a id="sym-529956"></a>

## UE::Mutable::Private::ASTOpColorSwizzle::~ASTOpColorSwizzle

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpColorSwizzle.cpp, строка 36 · function

```
UE::Mutable::Private::ASTOpColorSwizzle::~ASTOpColorSwizzle()
```

Передаёт управление ASTOp::RemoveChildren без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 36–40

```
39 Вызывает ASTOp::RemoveChildren()
```

<a id="sym-529957"></a>

## UE::Mutable::Private::ASTOpColorSwizzle::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpColorSwizzle.cpp, строка 43 · function

```
bool UE::Mutable::Private::ASTOpColorSwizzle::IsEqual(const ASTOp & otherUntyped) const
```

AST · строки 43–58

```
45 Если (otherUntyped.GetOpType()==GetOpType())
47   Объявляет — const ASTOpColorSwizzle* Other = static_cast<const ASTOpColorSwizzle*>(&otherUntyped);
48   Цикл — for (int32 i = 0; i<MUTABLE_OP_MAX_SWIZZLE_CHANNELS; ++i)
50     Если (!(Sources[i] == Other->Sources[i] && SourceChannels[i] == Other->SourceChannels[i]))
52       Возвращает false
55   Возвращает true
57 Возвращает false
```

<a id="sym-529958"></a>

## UE::Mutable::Private::ASTOpColorSwizzle::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpColorSwizzle.cpp, строка 61 · function

```
uint32 UE::Mutable::Private::ASTOpColorSwizzle::Hash() const
```

AST · строки 61–75

```
63 Объявляет — uint32 Result = GetTypeHash(GetOpType());
65 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Sources[0]))
66 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Sources[1]))
67 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Sources[2]))
68 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Sources[3]))
69 Записывает в Result значение HashCombineFast(Result, GetTypeHash(SourceChannels[0]))
70 Записывает в Result значение HashCombineFast(Result, GetTypeHash(SourceChannels[1]))
71 Записывает в Result значение HashCombineFast(Result, GetTypeHash(SourceChannels[2]))
72 Записывает в Result значение HashCombineFast(Result, GetTypeHash(SourceChannels[3]))
74 Возвращает Result
```

<a id="sym-529959"></a>

## UE::Mutable::Private::ASTOpColorSwizzle::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpColorSwizzle.cpp, строка 78 · function

```
UE::Mutable::Private::Ptr<ASTOp> UE::Mutable::Private::ASTOpColorSwizzle::Clone(MapChildFuncRef mapChild) const
```

AST · строки 78–87

```
80 Объявляет — UE::Mutable::Private::Ptr<ASTOpColorSwizzle> n = new ASTOpColorSwizzle();
81 Цикл — for (int32 i = 0; i < MUTABLE_OP_MAX_SWIZZLE_CHANNELS; ++i)
83   Записывает в n->Sources[i] значение mapChild(Sources[i].child())
84   Записывает в n->SourceChannels[i] значение SourceChannels[i]
86 Возвращает n
```

<a id="sym-529960"></a>

## UE::Mutable::Private::ASTOpColorSwizzle::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpColorSwizzle.cpp, строка 90 · function

```
void UE::Mutable::Private::ASTOpColorSwizzle::ForEachChild(const TFunctionRef<void (ASTChild &)> f)
```

AST · строки 90–96

```
92 Цикл — for (int32 i = 0; i < MUTABLE_OP_MAX_SWIZZLE_CHANNELS; ++i)
94   Вызывает f(Sources[i])
```

<a id="sym-529961"></a>

## UE::Mutable::Private::ASTOpColorSwizzle::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpColorSwizzle.cpp, строка 99 · function

```
void UE::Mutable::Private::ASTOpColorSwizzle::Link(FProgram & Program,FLinkerOptions *)
```

AST · строки 99–123

```
102 Если (!LinkedAddress)
104   Объявляет — FOperation::ColorSwizzleArgs Args;
105   Вызывает FMemory::Memzero(Args)
107   Цикл — for (int32 i = 0; i < MUTABLE_OP_MAX_SWIZZLE_CHANNELS; ++i)
109     Если (Sources[i])
111       Записывает в Args.sources[i] значение Sources[i]->LinkedAddress
114     Записывает в Args.sourceChannels[i] значение SourceChannels[i]
117   Операция — ++Program.NumOps
118   Записывает в LinkedAddress значение MakeProgramAddress(GetOpType(), Program.ByteCode.Num())
120   Вызывает AppendCode(Program.ByteCode, GetOpType())
121   Вызывает AppendCode(Program.ByteCode, Args)
```

<a id="sym-529962"></a>

## UE::Mutable::Private::ASTOpColorSwizzle::OptimiseSemantic

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpColorSwizzle.cpp, строка 126 · function

```
UE::Mutable::Private::Ptr<ASTOp> UE::Mutable::Private::ASTOpColorSwizzle::OptimiseSemantic(const FModelOptimizationOptions &,int32 Pass) const
```

AST · строки 126–226

```
128 Объявляет — Ptr<ASTOp> at;
132 Объявляет — Ptr<ASTOpColorSwizzle> NewSwizzle;
134 Цикл — for (int32 ChannelIndex = 0; ChannelIndex < MUTABLE_OP_MAX_SWIZZLE_CHANNELS; ++ChannelIndex)
136   Объявляет — Ptr<ASTOp> Candidate = Sources[ChannelIndex].child();
137   Если (!Candidate)
139     Переходит к следующей итерации — continue;
142   Выбор ветви — switch (Candidate->GetOpType())
146     Ветка EOpType::CO_SWIZZLE
148       Если (!NewSwizzle)
150         Записывает в NewSwizzle значение UE::Mutable::Private::Clone<ASTOpColorSwizzle>(this)
152       Объявляет — const ASTOpColorSwizzle* TypedCandidate = static_cast<const ASTOpColorSwizzle*>(Candidate.get());
153       Объявляет — int32 CandidateChannel = SourceChannels[ChannelIndex];
155       Записывает в NewSwizzle->Sources[ChannelIndex] значение TypedCandidate->Sources[CandidateChannel].child()
156       Записывает в NewSwizzle->SourceChannels[ChannelIndex] значение TypedCandidate->SourceChannels[CandidateChannel]
157       Выходит из ближайшего цикла или switch — break;
160     Ветка default
161       Выходит из ближайшего цикла или switch — break;
166 Записывает в at значение NewSwizzle
170 Если (!at)
173   Объявляет — bool bAllChannelsSameType = true;
174   Объявляет — EOpType AllChannelsType = EOpType::NONE;
175   Цикл — for (int32 ChannelIndex = 0; ChannelIndex < MUTABLE_OP_MAX_SWIZZLE_CHANNELS; ++ChannelIndex)
177     Объявляет — Ptr<ASTOp> Candidate = Sources[ChannelIndex].child();
178     Если (!Candidate)
180       Переходит к следующей итерации — continue;
183     Если (ChannelIndex == 0)
185       Записывает в AllChannelsType значение Candidate->GetOpType()
187     Иначе
187       Если (Candidate->GetOpType() != AllChannelsType)
189         Записывает в bAllChannelsSameType значение false
190         Выходит из ближайшего цикла или switch — break;
194   Если (bAllChannelsSameType)
196     Выбор ветви — switch (AllChannelsType)
198       Ветка EOpType::CO_FROMSCALARS
202         Объявляет — Ptr<ASTOpColorFromScalars> NewAt = new ASTOpColorFromScalars();
204         Цикл — for (int32 ChannelIndex = 0; ChannelIndex < MUTABLE_OP_MAX_SWIZZLE_CHANNELS; ++ChannelIndex)
206           Объявляет — const ASTOp* SelectedSourceGeneric = Sources[ChannelIndex].child().get();
207           Если (SelectedSourceGeneric)
209             Объявляет — const ASTOpColorFromScalars* SelectedSource = static_cast<const ASTOpColorFromScalars*>(SelectedSourceGeneric);
210             Объявляет — int32 SelectedChannel = SourceChannels[ChannelIndex];
211             Объявляет — Ptr<ASTOp> SelectedFloatInput = SelectedSource->V[SelectedChannel].child();
212             Записывает в NewAt->V[ChannelIndex] значение SelectedFloatInput
216         Записывает в at значение NewAt
217         Выходит из ближайшего цикла или switch — break;
220       Ветка default
220         Выходит из ближайшего цикла или switch — break;
225 Возвращает at
```

<a id="sym-529963"></a>

## UE::Mutable::Private::ASTOpColorSwizzle::ASTOpColorSwizzle

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpColorSwizzle.h, строка 26 · prototype

```
UE::Mutable::Private::ASTOpColorSwizzle::ASTOpColorSwizzle()
```

[Разбор связанной реализации](symbols-0530.md#sym-529955)

<a id="sym-529964"></a>

## UE::Mutable::Private::ASTOpColorSwizzle::ASTOpColorSwizzle

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpColorSwizzle.h, строка 27 · prototype

```
UE::Mutable::Private::ASTOpColorSwizzle::ASTOpColorSwizzle(const ASTOpColorSwizzle &)
```

Явное объявление · строки 27–27

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-529965"></a>

## UE::Mutable::Private::ASTOpColorSwizzle::~ASTOpColorSwizzle

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpColorSwizzle.h, строка 28 · prototype

```
UE::Mutable::Private::ASTOpColorSwizzle::~ASTOpColorSwizzle()
```

[Разбор связанной реализации](symbols-0530.md#sym-529956)

<a id="sym-529966"></a>

## UE::Mutable::Private::ASTOpColorSwizzle::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpColorSwizzle.h, строка 30 · function

```
EOpType UE::Mutable::Private::ASTOpColorSwizzle::GetOpType() const
```

AST · строки 30–30

```
30 Возвращает EOpType::CO_SWIZZLE
```

<a id="sym-529967"></a>

## UE::Mutable::Private::ASTOpColorSwizzle::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpColorSwizzle.h, строка 31 · prototype

```
uint32 UE::Mutable::Private::ASTOpColorSwizzle::Hash() const
```

[Разбор связанной реализации](symbols-0530.md#sym-529958)

<a id="sym-529968"></a>

## UE::Mutable::Private::ASTOpColorSwizzle::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpColorSwizzle.h, строка 32 · prototype

```
bool UE::Mutable::Private::ASTOpColorSwizzle::IsEqual(const ASTOp & otherUntyped) const
```

[Разбор связанной реализации](symbols-0530.md#sym-529957)

<a id="sym-529969"></a>

## UE::Mutable::Private::ASTOpColorSwizzle::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpColorSwizzle.h, строка 33 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpColorSwizzle::Clone(MapChildFuncRef mapChild) const
```

[Разбор связанной реализации](symbols-0530.md#sym-529959)

<a id="sym-529970"></a>

## UE::Mutable::Private::ASTOpColorSwizzle::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpColorSwizzle.h, строка 34 · prototype

```
void UE::Mutable::Private::ASTOpColorSwizzle::ForEachChild(const TFunctionRef<void (ASTChild &)>)
```

[Разбор связанной реализации](symbols-0530.md#sym-529960)

<a id="sym-529971"></a>

## UE::Mutable::Private::ASTOpColorSwizzle::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpColorSwizzle.h, строка 35 · prototype

```
void UE::Mutable::Private::ASTOpColorSwizzle::Link(FProgram & program,FLinkerOptions * Options)
```

[Разбор связанной реализации](symbols-0530.md#sym-529961)

<a id="sym-529972"></a>

## UE::Mutable::Private::ASTOpColorSwizzle::OptimiseSemantic

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpColorSwizzle.h, строка 36 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpColorSwizzle::OptimiseSemantic(const FModelOptimizationOptions &,int32 Pass) const
```

[Разбор связанной реализации](symbols-0530.md#sym-529962)

<a id="sym-529973"></a>

## UE::Mutable::Private::ASTOpColorToSRGB::ASTOpColorToSRGB

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpColorToSRGB.cpp, строка 13 · function

```
UE::Mutable::Private::ASTOpColorToSRGB::ASTOpColorToSRGB()
```

AST · строки 13–16

```
14 Инициализирует — : Color(this)
15 Пустое тело функции.
```

<a id="sym-529974"></a>

## UE::Mutable::Private::ASTOpColorToSRGB::~ASTOpColorToSRGB

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpColorToSRGB.cpp, строка 19 · function

```
UE::Mutable::Private::ASTOpColorToSRGB::~ASTOpColorToSRGB()
```

Передаёт управление ASTOp::RemoveChildren без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 19–23

```
22 Вызывает ASTOp::RemoveChildren()
```

<a id="sym-529975"></a>

## UE::Mutable::Private::ASTOpColorToSRGB::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpColorToSRGB.cpp, строка 26 · function

```
bool UE::Mutable::Private::ASTOpColorToSRGB::IsEqual(const ASTOp & OtherUntyped) const
```

AST · строки 26–34

```
28 Если (OtherUntyped.GetOpType() == GetOpType())
30   Объявляет — const ASTOpColorToSRGB* Other = static_cast<const ASTOpColorToSRGB*>(&OtherUntyped);
31   Возвращает Color == Other->Color
33 Возвращает false
```

<a id="sym-529976"></a>

## UE::Mutable::Private::ASTOpColorToSRGB::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpColorToSRGB.cpp, строка 37 · function

```
uint32 UE::Mutable::Private::ASTOpColorToSRGB::Hash() const
```

AST · строки 37–44

```
39 Объявляет — uint32 Result = GetTypeHash(GetOpType());
41 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Color))
43 Возвращает Result
```

<a id="sym-529977"></a>

## UE::Mutable::Private::ASTOpColorToSRGB::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpColorToSRGB.cpp, строка 47 · function

```
UE::Mutable::Private::Ptr<ASTOp> UE::Mutable::Private::ASTOpColorToSRGB::Clone(MapChildFuncRef MapChild) const
```

AST · строки 47–52

```
49 Объявляет — UE::Mutable::Private::Ptr<ASTOpColorToSRGB> New = new ASTOpColorToSRGB();
50 Записывает в New->Color значение MapChild(Color.child())
51 Возвращает New
```

<a id="sym-529978"></a>

## UE::Mutable::Private::ASTOpColorToSRGB::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpColorToSRGB.cpp, строка 55 · function

```
void UE::Mutable::Private::ASTOpColorToSRGB::ForEachChild(const TFunctionRef<void (ASTChild &)> Func)
```

Передаёт управление Func с аргументами Color. Сам вызов записан как отдельная инструкция.

AST · строки 55–58

```
57 Вызывает Func(Color)
```

<a id="sym-529979"></a>

## UE::Mutable::Private::ASTOpColorToSRGB::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpColorToSRGB.cpp, строка 61 · function

```
void UE::Mutable::Private::ASTOpColorToSRGB::Link(FProgram & Program,FLinkerOptions *)
```

AST · строки 61–80

```
64 Если (!LinkedAddress)
66   Объявляет — FOperation::ColorArgs Args;
67   Вызывает FMemory::Memzero(Args)
69   Если (Color)
71     Записывает в Args.Color значение Color->LinkedAddress
74   Операция — ++Program.NumOps
75   Записывает в LinkedAddress значение MakeProgramAddress(GetOpType(), Program.ByteCode.Num())
77   Вызывает AppendCode(Program.ByteCode, GetOpType())
78   Вызывает AppendCode(Program.ByteCode, Args)
```

<a id="sym-529980"></a>

## UE::Mutable::Private::ASTOpColorToSRGB::ASTOpColorToSRGB

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpColorToSRGB.h, строка 22 · prototype

```
UE::Mutable::Private::ASTOpColorToSRGB::ASTOpColorToSRGB()
```

[Разбор связанной реализации](symbols-0530.md#sym-529973)

<a id="sym-529981"></a>

## UE::Mutable::Private::ASTOpColorToSRGB::ASTOpColorToSRGB

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpColorToSRGB.h, строка 23 · prototype

```
UE::Mutable::Private::ASTOpColorToSRGB::ASTOpColorToSRGB(const ASTOpColorToSRGB &)
```

Явное объявление · строки 23–23

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-529982"></a>

## UE::Mutable::Private::ASTOpColorToSRGB::~ASTOpColorToSRGB

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpColorToSRGB.h, строка 24 · prototype

```
UE::Mutable::Private::ASTOpColorToSRGB::~ASTOpColorToSRGB()
```

[Разбор связанной реализации](symbols-0530.md#sym-529974)

<a id="sym-529983"></a>

## UE::Mutable::Private::ASTOpColorToSRGB::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpColorToSRGB.h, строка 26 · function

```
EOpType UE::Mutable::Private::ASTOpColorToSRGB::GetOpType() const
```

AST · строки 26–26

```
26 Возвращает EOpType::CO_LINEARTOSRGB
```

<a id="sym-529984"></a>

## UE::Mutable::Private::ASTOpColorToSRGB::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpColorToSRGB.h, строка 27 · prototype

```
uint32 UE::Mutable::Private::ASTOpColorToSRGB::Hash() const
```

[Разбор связанной реализации](symbols-0530.md#sym-529976)

<a id="sym-529985"></a>

## UE::Mutable::Private::ASTOpColorToSRGB::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpColorToSRGB.h, строка 28 · prototype

```
bool UE::Mutable::Private::ASTOpColorToSRGB::IsEqual(const ASTOp & OtherUntyped) const
```

[Разбор связанной реализации](symbols-0530.md#sym-529975)

<a id="sym-529986"></a>

## UE::Mutable::Private::ASTOpColorToSRGB::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpColorToSRGB.h, строка 29 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpColorToSRGB::Clone(MapChildFuncRef MapChild) const
```

[Разбор связанной реализации](symbols-0530.md#sym-529977)

<a id="sym-529987"></a>

## UE::Mutable::Private::ASTOpColorToSRGB::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpColorToSRGB.h, строка 30 · prototype

```
void UE::Mutable::Private::ASTOpColorToSRGB::ForEachChild(const TFunctionRef<void (ASTChild &)>)
```

[Разбор связанной реализации](symbols-0530.md#sym-529978)

<a id="sym-529988"></a>

## UE::Mutable::Private::ASTOpColorToSRGB::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpColorToSRGB.h, строка 31 · prototype

```
void UE::Mutable::Private::ASTOpColorToSRGB::Link(FProgram & Program,FLinkerOptions * Options)
```

[Разбор связанной реализации](symbols-0530.md#sym-529979)

<a id="sym-529989"></a>

## UE::Mutable::Private::ASTOpComponentAdd::ASTOpComponentAdd

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpComponentAdd.cpp, строка 13 · function

```
UE::Mutable::Private::ASTOpComponentAdd::ASTOpComponentAdd()
```

AST · строки 13–17

```
14 Инициализирует — : Instance(this) , Value(this)
16 Пустое тело функции.
```

<a id="sym-529990"></a>

## UE::Mutable::Private::ASTOpComponentAdd::~ASTOpComponentAdd

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpComponentAdd.cpp, строка 20 · function

```
UE::Mutable::Private::ASTOpComponentAdd::~ASTOpComponentAdd()
```

Передаёт управление ASTOp::RemoveChildren без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 20–24

```
23 Вызывает ASTOp::RemoveChildren()
```

<a id="sym-529991"></a>

## UE::Mutable::Private::ASTOpComponentAdd::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpComponentAdd.cpp, строка 27 · function

```
EOpType UE::Mutable::Private::ASTOpComponentAdd::GetOpType() const
```

AST · строки 27–30

```
29 Возвращает Type
```

<a id="sym-529992"></a>

## UE::Mutable::Private::ASTOpComponentAdd::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpComponentAdd.cpp, строка 33 · function

```
bool UE::Mutable::Private::ASTOpComponentAdd::IsEqual(const ASTOp & OtherUntyped) const
```

AST · строки 33–45

```
35 Если (OtherUntyped.GetOpType() == GetOpType())
37   Объявляет — const ASTOpComponentAdd* other = static_cast<const ASTOpComponentAdd*>(&OtherUntyped);
38   Возвращает GetOpType() == other->GetOpType() && Instance == other->Instance && Value == other->Value && ExternalId == other->ExternalId
44 Возвращает false
```

<a id="sym-529993"></a>

## UE::Mutable::Private::ASTOpComponentAdd::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpComponentAdd.cpp, строка 48 · function

```
UE::Mutable::Private::Ptr<ASTOp> UE::Mutable::Private::ASTOpComponentAdd::Clone(MapChildFuncRef MapChild) const
```

AST · строки 48–56

```
50 Объявляет — Ptr<ASTOpComponentAdd> New = new ASTOpComponentAdd();
51 Записывает в New->Instance значение MapChild(Instance.child())
52 Записывает в New->Value значение MapChild(Value.child())
53 Записывает в New->ExternalId значение ExternalId
55 Возвращает New
```

<a id="sym-529994"></a>

## UE::Mutable::Private::ASTOpComponentAdd::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpComponentAdd.cpp, строка 59 · function

```
uint32 UE::Mutable::Private::ASTOpComponentAdd::Hash() const
```

AST · строки 59–67

```
61 Объявляет — uint32 Result = GetTypeHash(GetOpType());
63 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Instance))
64 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Value))
66 Возвращает Result
```

<a id="sym-529995"></a>

## UE::Mutable::Private::ASTOpComponentAdd::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpComponentAdd.cpp, строка 70 · function

```
void UE::Mutable::Private::ASTOpComponentAdd::ForEachChild(const TFunctionRef<void (ASTChild &)> Func)
```

AST · строки 70–74

```
72 Вызывает Func(Instance)
73 Вызывает Func(Value)
```

<a id="sym-529996"></a>

## UE::Mutable::Private::ASTOpComponentAdd::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpComponentAdd.cpp, строка 77 · function

```
void UE::Mutable::Private::ASTOpComponentAdd::Link(FProgram & Program,FLinkerOptions *)
```

AST · строки 77–102

```
80 Если (!LinkedAddress)
82   Объявляет — FOperation::InstanceAddComponentArgs Args;
83   Вызывает FMemory::Memzero(Args)
84   Записывает в Args.ExternalId значение ExternalId
86   Если (Instance)
88     Записывает в Args.Instance значение Instance->LinkedAddress
91   Если (Value)
93     Записывает в Args.Value значение Value->LinkedAddress
96   Операция — ++Program.NumOps
97   Записывает в LinkedAddress значение MakeProgramAddress(GetOpType(), Program.ByteCode.Num())
99   Вызывает AppendCode(Program.ByteCode, GetOpType())
100   Вызывает AppendCode(Program.ByteCode, Args)
```

<a id="sym-529997"></a>

## UE::Mutable::Private::ASTOpComponentAdd::ASTOpComponentAdd

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpComponentAdd.h, строка 28 · prototype

```
UE::Mutable::Private::ASTOpComponentAdd::ASTOpComponentAdd()
```

[Разбор связанной реализации](symbols-0530.md#sym-529989)

<a id="sym-529998"></a>

## UE::Mutable::Private::ASTOpComponentAdd::ASTOpComponentAdd

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpComponentAdd.h, строка 29 · prototype

```
UE::Mutable::Private::ASTOpComponentAdd::ASTOpComponentAdd(const ASTOpComponentAdd &)
```

Явное объявление · строки 29–29

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-529999"></a>

## UE::Mutable::Private::ASTOpComponentAdd::~ASTOpComponentAdd

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpComponentAdd.h, строка 30 · prototype

```
UE::Mutable::Private::ASTOpComponentAdd::~ASTOpComponentAdd()
```

[Разбор связанной реализации](symbols-0530.md#sym-529990)

<a id="sym-530000"></a>

## UE::Mutable::Private::ASTOpComponentAdd::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpComponentAdd.h, строка 32 · prototype

```
EOpType UE::Mutable::Private::ASTOpComponentAdd::GetOpType() const
```

[Разбор связанной реализации](symbols-0530.md#sym-529991)

