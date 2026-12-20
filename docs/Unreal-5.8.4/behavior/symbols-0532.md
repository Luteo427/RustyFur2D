# Записи 531001–532000

[По модулям](README.md) · [Предыдущий том](symbols-0531.md) · [Следующий том](symbols-0533.md)

<a id="sym-531001"></a>

## UE::Mutable::Private::ASTOpLayoutPack::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpLayoutPack.cpp, строка 49 · function

```
uint32 UE::Mutable::Private::ASTOpLayoutPack::Hash() const
```

AST · строки 49–56

```
51 Объявляет — uint32 Result = GetTypeHash(GetOpType());
53 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Source))
55 Возвращает Result
```

<a id="sym-531002"></a>

## UE::Mutable::Private::ASTOpLayoutPack::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpLayoutPack.cpp, строка 59 · function

```
UE::Mutable::Private::Ptr<ASTOp> UE::Mutable::Private::ASTOpLayoutPack::Clone(MapChildFuncRef mapChild) const
```

AST · строки 59–64

```
61 Объявляет — UE::Mutable::Private::Ptr<ASTOpLayoutPack> n = new ASTOpLayoutPack();
62 Записывает в n->Source значение mapChild(Source.child())
63 Возвращает n
```

<a id="sym-531003"></a>

## UE::Mutable::Private::ASTOpLayoutPack::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpLayoutPack.cpp, строка 67 · function

```
void UE::Mutable::Private::ASTOpLayoutPack::ForEachChild(const TFunctionRef<void (ASTChild &)> f)
```

Передаёт управление f с аргументами Source. Сам вызов записан как отдельная инструкция.

AST · строки 67–70

```
69 Вызывает f(Source)
```

<a id="sym-531004"></a>

## UE::Mutable::Private::ASTOpLayoutPack::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpLayoutPack.cpp, строка 73 · function

```
void UE::Mutable::Private::ASTOpLayoutPack::Link(FProgram & Program,FLinkerOptions *)
```

AST · строки 73–93

```
76 Если (!LinkedAddress)
78   Объявляет — FOperation::LayoutRemoveBlocksArgs Args;
79   Вызывает FMemory::Memzero(Args)
81   Если (Source)
83     Записывает в Args.Source значение Source->LinkedAddress
86   Операция — ++Program.NumOps
87   Записывает в LinkedAddress значение MakeProgramAddress(GetOpType(), Program.ByteCode.Num())
89   Вызывает AppendCode(Program.ByteCode, GetOpType())
90   Вызывает AppendCode(Program.ByteCode, Args)
```

<a id="sym-531005"></a>

## UE::Mutable::Private::ASTOpLayoutPack::GetBlockLayoutSize

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpLayoutPack.cpp, строка 96 · function

```
void UE::Mutable::Private::ASTOpLayoutPack::GetBlockLayoutSize(uint64 BlockId,int32 * pBlockX,int32 * pBlockY,FBlockLayoutSizeCache * cache)
```

AST · строки 96–102

```
98 Если (Source)
100   Вызывает Source->GetBlockLayoutSize(BlockId, pBlockX, pBlockY, cache)
```

<a id="sym-531006"></a>

## UE::Mutable::Private::ASTOpLayoutPack::ASTOpLayoutPack

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpLayoutPack.h, строка 23 · prototype

```
UE::Mutable::Private::ASTOpLayoutPack::ASTOpLayoutPack()
```

[Разбор связанной реализации](symbols-0531.md#sym-530998)

<a id="sym-531007"></a>

## UE::Mutable::Private::ASTOpLayoutPack::ASTOpLayoutPack

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpLayoutPack.h, строка 24 · prototype

```
UE::Mutable::Private::ASTOpLayoutPack::ASTOpLayoutPack(const ASTOpLayoutPack &)
```

Явное объявление · строки 24–24

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-531008"></a>

## UE::Mutable::Private::ASTOpLayoutPack::~ASTOpLayoutPack

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpLayoutPack.h, строка 25 · prototype

```
UE::Mutable::Private::ASTOpLayoutPack::~ASTOpLayoutPack()
```

[Разбор связанной реализации](symbols-0531.md#sym-530999)

<a id="sym-531009"></a>

## UE::Mutable::Private::ASTOpLayoutPack::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpLayoutPack.h, строка 27 · function

```
EOpType UE::Mutable::Private::ASTOpLayoutPack::GetOpType() const
```

AST · строки 27–27

```
27 Возвращает EOpType::LA_PACK
```

<a id="sym-531010"></a>

## UE::Mutable::Private::ASTOpLayoutPack::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpLayoutPack.h, строка 28 · prototype

```
uint32 UE::Mutable::Private::ASTOpLayoutPack::Hash() const
```

[Разбор связанной реализации](symbols-0532.md#sym-531001)

<a id="sym-531011"></a>

## UE::Mutable::Private::ASTOpLayoutPack::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpLayoutPack.h, строка 29 · prototype

```
bool UE::Mutable::Private::ASTOpLayoutPack::IsEqual(const ASTOp & otherUntyped) const
```

[Разбор связанной реализации](symbols-0531.md#sym-531000)

<a id="sym-531012"></a>

## UE::Mutable::Private::ASTOpLayoutPack::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpLayoutPack.h, строка 30 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpLayoutPack::Clone(MapChildFuncRef mapChild) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531002)

<a id="sym-531013"></a>

## UE::Mutable::Private::ASTOpLayoutPack::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpLayoutPack.h, строка 31 · prototype

```
void UE::Mutable::Private::ASTOpLayoutPack::ForEachChild(const TFunctionRef<void (ASTChild &)>)
```

[Разбор связанной реализации](symbols-0532.md#sym-531003)

<a id="sym-531014"></a>

## UE::Mutable::Private::ASTOpLayoutPack::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpLayoutPack.h, строка 32 · prototype

```
void UE::Mutable::Private::ASTOpLayoutPack::Link(FProgram & program,FLinkerOptions * Options)
```

[Разбор связанной реализации](symbols-0532.md#sym-531004)

<a id="sym-531015"></a>

## UE::Mutable::Private::ASTOpLayoutPack::GetBlockLayoutSize

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpLayoutPack.h, строка 33 · prototype

```
void UE::Mutable::Private::ASTOpLayoutPack::GetBlockLayoutSize(uint64 BlockId,int32 * pBlockX,int32 * pBlockY,FBlockLayoutSizeCache * cache)
```

[Разбор связанной реализации](symbols-0532.md#sym-531005)

<a id="sym-531016"></a>

## UE::Mutable::Private::ASTOpLayoutRemoveBlocks::ASTOpLayoutRemoveBlocks

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpLayoutRemoveBlocks.cpp, строка 25 · function

```
UE::Mutable::Private::ASTOpLayoutRemoveBlocks::ASTOpLayoutRemoveBlocks()
```

AST · строки 25–29

```
26 Инициализирует — : Source(this) , ReferenceLayout(this)
28 Пустое тело функции.
```

<a id="sym-531017"></a>

## UE::Mutable::Private::ASTOpLayoutRemoveBlocks::~ASTOpLayoutRemoveBlocks

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpLayoutRemoveBlocks.cpp, строка 32 · function

```
UE::Mutable::Private::ASTOpLayoutRemoveBlocks::~ASTOpLayoutRemoveBlocks()
```

Передаёт управление ASTOp::RemoveChildren без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 32–36

```
35 Вызывает ASTOp::RemoveChildren()
```

<a id="sym-531018"></a>

## UE::Mutable::Private::ASTOpLayoutRemoveBlocks::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpLayoutRemoveBlocks.cpp, строка 39 · function

```
bool UE::Mutable::Private::ASTOpLayoutRemoveBlocks::IsEqual(const ASTOp & otherUntyped) const
```

AST · строки 39–47

```
41 Если (otherUntyped.GetOpType()==GetOpType())
43   Объявляет — const ASTOpLayoutRemoveBlocks* other = static_cast<const ASTOpLayoutRemoveBlocks*>(&otherUntyped);
44   Возвращает Source == other->Source && ReferenceLayout == other->ReferenceLayout
46 Возвращает false
```

<a id="sym-531019"></a>

## UE::Mutable::Private::ASTOpLayoutRemoveBlocks::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpLayoutRemoveBlocks.cpp, строка 50 · function

```
uint32 UE::Mutable::Private::ASTOpLayoutRemoveBlocks::Hash() const
```

AST · строки 50–58

```
52 Объявляет — uint32 Result = GetTypeHash(GetOpType());
54 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Source))
55 Записывает в Result значение HashCombineFast(Result, GetTypeHash(ReferenceLayout))
57 Возвращает Result
```

<a id="sym-531020"></a>

## UE::Mutable::Private::ASTOpLayoutRemoveBlocks::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpLayoutRemoveBlocks.cpp, строка 61 · function

```
UE::Mutable::Private::Ptr<ASTOp> UE::Mutable::Private::ASTOpLayoutRemoveBlocks::Clone(MapChildFuncRef mapChild) const
```

AST · строки 61–67

```
63 Объявляет — UE::Mutable::Private::Ptr<ASTOpLayoutRemoveBlocks> n = new ASTOpLayoutRemoveBlocks();
64 Записывает в n->Source значение mapChild(Source.child())
65 Записывает в n->ReferenceLayout значение mapChild(ReferenceLayout.child())
66 Возвращает n
```

<a id="sym-531021"></a>

## UE::Mutable::Private::ASTOpLayoutRemoveBlocks::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpLayoutRemoveBlocks.cpp, строка 70 · function

```
void UE::Mutable::Private::ASTOpLayoutRemoveBlocks::ForEachChild(const TFunctionRef<void (ASTChild &)> f)
```

AST · строки 70–74

```
72 Вызывает f(Source)
73 Вызывает f(ReferenceLayout)
```

<a id="sym-531022"></a>

## UE::Mutable::Private::ASTOpLayoutRemoveBlocks::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpLayoutRemoveBlocks.cpp, строка 77 · function

```
void UE::Mutable::Private::ASTOpLayoutRemoveBlocks::Link(FProgram & Program,FLinkerOptions *)
```

AST · строки 77–102

```
80 Если (!LinkedAddress)
82   Объявляет — FOperation::LayoutRemoveBlocksArgs Args;
83   Вызывает FMemory::Memzero(Args)
85   Если (Source)
87     Записывает в Args.Source значение Source->LinkedAddress
90   Если (ReferenceLayout)
92     Записывает в Args.ReferenceLayout значение ReferenceLayout->LinkedAddress
95   Операция — ++Program.NumOps
96   Записывает в LinkedAddress значение MakeProgramAddress(GetOpType(), Program.ByteCode.Num())
98   Вызывает AppendCode(Program.ByteCode, GetOpType())
99   Вызывает AppendCode(Program.ByteCode, Args)
```

<a id="sym-531023"></a>

## UE::Mutable::Private::ASTOpLayoutRemoveBlocks::GetBlockLayoutSize

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpLayoutRemoveBlocks.cpp, строка 105 · function

```
void UE::Mutable::Private::ASTOpLayoutRemoveBlocks::GetBlockLayoutSize(uint64 BlockId,int32 * pBlockX,int32 * pBlockY,FBlockLayoutSizeCache * cache)
```

AST · строки 105–111

```
107 Если (Source)
109   Вызывает Source->GetBlockLayoutSize(BlockId, pBlockX, pBlockY, cache)
```

<a id="sym-531024"></a>

## UE::Mutable::Private::ASTOpLayoutRemoveBlocks::ASTOpLayoutRemoveBlocks

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpLayoutRemoveBlocks.h, строка 24 · prototype

```
UE::Mutable::Private::ASTOpLayoutRemoveBlocks::ASTOpLayoutRemoveBlocks()
```

[Разбор связанной реализации](symbols-0532.md#sym-531016)

<a id="sym-531025"></a>

## UE::Mutable::Private::ASTOpLayoutRemoveBlocks::ASTOpLayoutRemoveBlocks

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpLayoutRemoveBlocks.h, строка 25 · prototype

```
UE::Mutable::Private::ASTOpLayoutRemoveBlocks::ASTOpLayoutRemoveBlocks(const ASTOpLayoutRemoveBlocks &)
```

Явное объявление · строки 25–25

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-531026"></a>

## UE::Mutable::Private::ASTOpLayoutRemoveBlocks::~ASTOpLayoutRemoveBlocks

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpLayoutRemoveBlocks.h, строка 26 · prototype

```
UE::Mutable::Private::ASTOpLayoutRemoveBlocks::~ASTOpLayoutRemoveBlocks()
```

[Разбор связанной реализации](symbols-0532.md#sym-531017)

<a id="sym-531027"></a>

## UE::Mutable::Private::ASTOpLayoutRemoveBlocks::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpLayoutRemoveBlocks.h, строка 28 · function

```
EOpType UE::Mutable::Private::ASTOpLayoutRemoveBlocks::GetOpType() const
```

AST · строки 28–28

```
28 Возвращает EOpType::LA_REMOVEBLOCKS
```

<a id="sym-531028"></a>

## UE::Mutable::Private::ASTOpLayoutRemoveBlocks::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpLayoutRemoveBlocks.h, строка 29 · prototype

```
uint32 UE::Mutable::Private::ASTOpLayoutRemoveBlocks::Hash() const
```

[Разбор связанной реализации](symbols-0532.md#sym-531019)

<a id="sym-531029"></a>

## UE::Mutable::Private::ASTOpLayoutRemoveBlocks::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpLayoutRemoveBlocks.h, строка 30 · prototype

```
bool UE::Mutable::Private::ASTOpLayoutRemoveBlocks::IsEqual(const ASTOp & otherUntyped) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531018)

<a id="sym-531030"></a>

## UE::Mutable::Private::ASTOpLayoutRemoveBlocks::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpLayoutRemoveBlocks.h, строка 31 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpLayoutRemoveBlocks::Clone(MapChildFuncRef mapChild) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531020)

<a id="sym-531031"></a>

## UE::Mutable::Private::ASTOpLayoutRemoveBlocks::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpLayoutRemoveBlocks.h, строка 32 · prototype

```
void UE::Mutable::Private::ASTOpLayoutRemoveBlocks::ForEachChild(const TFunctionRef<void (ASTChild &)>)
```

[Разбор связанной реализации](symbols-0532.md#sym-531021)

<a id="sym-531032"></a>

## UE::Mutable::Private::ASTOpLayoutRemoveBlocks::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpLayoutRemoveBlocks.h, строка 33 · prototype

```
void UE::Mutable::Private::ASTOpLayoutRemoveBlocks::Link(FProgram & program,FLinkerOptions * Options)
```

[Разбор связанной реализации](symbols-0532.md#sym-531022)

<a id="sym-531033"></a>

## UE::Mutable::Private::ASTOpLayoutRemoveBlocks::GetBlockLayoutSize

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpLayoutRemoveBlocks.h, строка 34 · prototype

```
void UE::Mutable::Private::ASTOpLayoutRemoveBlocks::GetBlockLayoutSize(uint64 BlockId,int32 * pBlockX,int32 * pBlockY,FBlockLayoutSizeCache * cache)
```

[Разбор связанной реализации](symbols-0532.md#sym-531023)

<a id="sym-531034"></a>

## UE::Mutable::Private::ASTOpMaterialBreak::ASTOpMaterialBreak

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMaterialBreak.cpp, строка 16 · function

```
UE::Mutable::Private::ASTOpMaterialBreak::ASTOpMaterialBreak()
```

AST · строки 16–19

```
17 Инициализирует — : Material(this)
18 Пустое тело функции.
```

<a id="sym-531035"></a>

## UE::Mutable::Private::ASTOpMaterialBreak::~ASTOpMaterialBreak

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMaterialBreak.cpp, строка 21 · function

```
UE::Mutable::Private::ASTOpMaterialBreak::~ASTOpMaterialBreak()
```

Передаёт управление ASTOp::RemoveChildren без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 21–25

```
24 Вызывает ASTOp::RemoveChildren()
```

<a id="sym-531036"></a>

## UE::Mutable::Private::ASTOpMaterialBreak::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMaterialBreak.cpp, строка 28 · function

```
void UE::Mutable::Private::ASTOpMaterialBreak::ForEachChild(const TFunctionRef<void (ASTChild &)> f)
```

Передаёт управление f с аргументами Material. Сам вызов записан как отдельная инструкция.

AST · строки 28–31

```
30 Вызывает f(Material)
```

<a id="sym-531037"></a>

## UE::Mutable::Private::ASTOpMaterialBreak::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMaterialBreak.cpp, строка 34 · function

```
bool UE::Mutable::Private::ASTOpMaterialBreak::IsEqual(const ASTOp & OtherUntyped) const
```

AST · строки 34–44

```
36 Если (OtherUntyped.GetOpType() == GetOpType())
38   Объявляет — const ASTOpMaterialBreak* Other = static_cast<const ASTOpMaterialBreak*>(&OtherUntyped);
39   Возвращает Type == Other->Type && Material == Other->Material && ParameterKey == Other->ParameterKey
43 Возвращает false
```

<a id="sym-531038"></a>

## UE::Mutable::Private::ASTOpMaterialBreak::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMaterialBreak.cpp, строка 47 · function

```
UE::Mutable::Private::Ptr<ASTOp> UE::Mutable::Private::ASTOpMaterialBreak::Clone(MapChildFuncRef MapChild) const
```

AST · строки 47–55

```
49 Объявляет — Ptr<ASTOpMaterialBreak> Result = new ASTOpMaterialBreak();
50 Записывает в Result->Type значение Type
51 Записывает в Result->ParameterKey значение ParameterKey
52 Записывает в Result->Material значение MapChild(Material.child())
54 Возвращает Result
```

<a id="sym-531039"></a>

## UE::Mutable::Private::ASTOpMaterialBreak::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMaterialBreak.cpp, строка 58 · function

```
EOpType UE::Mutable::Private::ASTOpMaterialBreak::GetOpType() const
```

AST · строки 58–61

```
60 Возвращает Type
```

<a id="sym-531040"></a>

## UE::Mutable::Private::ASTOpMaterialBreak::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMaterialBreak.cpp, строка 64 · function

```
uint32 UE::Mutable::Private::ASTOpMaterialBreak::Hash() const
```

AST · строки 64–72

```
66 Объявляет — uint32 Result = GetTypeHash(GetOpType());
68 Записывает в Result значение HashCombineFast(Result, GetTypeHash(ParameterKey))
69 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Material))
71 Возвращает Result
```

<a id="sym-531041"></a>

## UE::Mutable::Private::ASTOpMaterialBreak::Assert

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMaterialBreak.cpp, строка 75 · function

```
void UE::Mutable::Private::ASTOpMaterialBreak::Assert()
```

Передаёт управление ASTOp::Assert без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 75–78

```
77 Вызывает ASTOp::Assert()
```

<a id="sym-531042"></a>

## UE::Mutable::Private::ASTOpMaterialBreak::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMaterialBreak.cpp, строка 81 · function

```
void UE::Mutable::Private::ASTOpMaterialBreak::Link(FProgram & Program,FLinkerOptions *)
```

AST · строки 81–105

```
84 Если (!LinkedAddress)
87   Объявляет — FOperation::MaterialBreakArgs Args;
88   Вызывает FMemory::Memzero(Args)
90   Если (Material)
92     Записывает в Args.Material значение Material->LinkedAddress
95   Записывает в Args.ParameterName значение Program.AddConstant(ParameterKey.ParameterName)
96   Записывает в Args.LayerIndex значение ParameterKey.LayerIndex
99   Операция — ++Program.NumOps
100   Записывает в LinkedAddress значение MakeProgramAddress(GetOpType(), Program.ByteCode.Num())
102   Вызывает AppendCode(Program.ByteCode, GetOpType())
103   Вызывает AppendCode(Program.ByteCode, Args)
```

<a id="sym-531043"></a>

## UE::Mutable::Private::ASTOpMaterialBreak::GetImageDesc

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMaterialBreak.cpp, строка 108 · function

```
FImageDesc UE::Mutable::Private::ASTOpMaterialBreak::GetImageDesc(bool returnBestOption,FGetImageDescContext * Context) const
```

AST · строки 108–129

```
110 Вызывает check(Type == EOpType::IM_MATERIAL_BREAK)
112 Объявляет — FImageDesc Result;
114 Если (Material)
117   Объявляет — FGetImageDescContext LocalContext;
118   Если (!Context)
120     Записывает в Context значение &LocalContext
123   Записывает в Context->ParameterKey значение ParameterKey
125   Записывает в Result значение Material->GetImageDesc(returnBestOption, Context)
128 Возвращает Result
```

<a id="sym-531044"></a>

## UE::Mutable::Private::ASTOpMaterialBreak::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMaterialBreak.cpp, строка 131 · function

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpMaterialBreak::GetSourceDataDescriptor(FGetSourceDataDescriptorContext * Context) const
```

AST · строки 131–139

```
133 Если (Material)
135   Возвращает Material->GetSourceDataDescriptor(Context)
138 Возвращает {}
```

<a id="sym-531045"></a>

## UE::Mutable::Private::ASTOpMaterialBreak::ASTOpMaterialBreak

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMaterialBreak.h, строка 29 · prototype

```
UE::Mutable::Private::ASTOpMaterialBreak::ASTOpMaterialBreak()
```

[Разбор связанной реализации](symbols-0532.md#sym-531034)

<a id="sym-531046"></a>

## UE::Mutable::Private::ASTOpMaterialBreak::ASTOpMaterialBreak

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMaterialBreak.h, строка 30 · prototype

```
UE::Mutable::Private::ASTOpMaterialBreak::ASTOpMaterialBreak(const ASTOpMaterialBreak &)
```

Явное объявление · строки 30–30

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-531047"></a>

## UE::Mutable::Private::ASTOpMaterialBreak::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMaterialBreak.h, строка 34 · prototype

```
EOpType UE::Mutable::Private::ASTOpMaterialBreak::GetOpType() const
```

[Разбор связанной реализации](symbols-0532.md#sym-531039)

Комментарий исходника

```
ASTOp interface.
```

<a id="sym-531048"></a>

## UE::Mutable::Private::ASTOpMaterialBreak::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMaterialBreak.h, строка 35 · prototype

```
uint32 UE::Mutable::Private::ASTOpMaterialBreak::Hash() const
```

[Разбор связанной реализации](symbols-0532.md#sym-531040)

<a id="sym-531049"></a>

## UE::Mutable::Private::ASTOpMaterialBreak::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMaterialBreak.h, строка 36 · prototype

```
void UE::Mutable::Private::ASTOpMaterialBreak::ForEachChild(const TFunctionRef<void (ASTChild &)>)
```

[Разбор связанной реализации](symbols-0532.md#sym-531036)

<a id="sym-531050"></a>

## UE::Mutable::Private::ASTOpMaterialBreak::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMaterialBreak.h, строка 37 · prototype

```
bool UE::Mutable::Private::ASTOpMaterialBreak::IsEqual(const ASTOp &) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531037)

<a id="sym-531051"></a>

## UE::Mutable::Private::ASTOpMaterialBreak::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMaterialBreak.h, строка 38 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpMaterialBreak::Clone(MapChildFuncRef) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531038)

<a id="sym-531052"></a>

## UE::Mutable::Private::ASTOpMaterialBreak::Assert

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMaterialBreak.h, строка 39 · prototype

```
void UE::Mutable::Private::ASTOpMaterialBreak::Assert()
```

[Разбор связанной реализации](symbols-0532.md#sym-531041)

<a id="sym-531053"></a>

## UE::Mutable::Private::ASTOpMaterialBreak::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMaterialBreak.h, строка 40 · prototype

```
void UE::Mutable::Private::ASTOpMaterialBreak::Link(FProgram &,FLinkerOptions *)
```

[Разбор связанной реализации](symbols-0532.md#sym-531042)

<a id="sym-531054"></a>

## UE::Mutable::Private::ASTOpMaterialBreak::GetImageDesc

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMaterialBreak.h, строка 41 · prototype

```
FImageDesc UE::Mutable::Private::ASTOpMaterialBreak::GetImageDesc(bool,FGetImageDescContext *) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531043)

<a id="sym-531055"></a>

## UE::Mutable::Private::ASTOpMaterialBreak::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMaterialBreak.h, строка 42 · prototype

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpMaterialBreak::GetSourceDataDescriptor(FGetSourceDataDescriptorContext *) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531044)

<a id="sym-531056"></a>

## UE::Mutable::Private::ASTOpImageFromMaterialParameter::ASTOpImageFromMaterialParameter

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMaterialBreakImageParameter.cpp, строка 10 · function

```
UE::Mutable::Private::ASTOpImageFromMaterialParameter::ASTOpImageFromMaterialParameter()
```

AST · строки 10–12

```
11 Пустое тело функции.
```

<a id="sym-531057"></a>

## UE::Mutable::Private::ASTOpImageFromMaterialParameter::~ASTOpImageFromMaterialParameter

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMaterialBreakImageParameter.cpp, строка 14 · function

```
UE::Mutable::Private::ASTOpImageFromMaterialParameter::~ASTOpImageFromMaterialParameter()
```

Передаёт управление ASTOp::RemoveChildren без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 14–18

```
17 Вызывает ASTOp::RemoveChildren()
```

<a id="sym-531058"></a>

## UE::Mutable::Private::ASTOpImageFromMaterialParameter::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMaterialBreakImageParameter.cpp, строка 21 · function

```
void UE::Mutable::Private::ASTOpImageFromMaterialParameter::ForEachChild(const TFunctionRef<void (ASTChild &)> f)
```

AST · строки 21–23

```
22 Пустое тело функции.
```

<a id="sym-531059"></a>

## UE::Mutable::Private::ASTOpImageFromMaterialParameter::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMaterialBreakImageParameter.cpp, строка 26 · function

```
bool UE::Mutable::Private::ASTOpImageFromMaterialParameter::IsEqual(const ASTOp & OtherUntyped) const
```

AST · строки 26–35

```
28 Если (OtherUntyped.GetOpType() == GetOpType())
30   Объявляет — const ASTOpImageFromMaterialParameter* Other = static_cast<const ASTOpImageFromMaterialParameter*>(&OtherUntyped);
31   Возвращает MaterialParameter == Other->MaterialParameter && ParameterKey == Other->ParameterKey
34 Возвращает false
```

<a id="sym-531060"></a>

## UE::Mutable::Private::ASTOpImageFromMaterialParameter::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMaterialBreakImageParameter.cpp, строка 38 · function

```
UE::Mutable::Private::Ptr<ASTOp> UE::Mutable::Private::ASTOpImageFromMaterialParameter::Clone(MapChildFuncRef MapChild) const
```

AST · строки 38–45

```
40 Объявляет — Ptr<ASTOpImageFromMaterialParameter> Result = new ASTOpImageFromMaterialParameter();
41 Записывает в Result->ParameterKey значение ParameterKey
42 Записывает в Result->MaterialParameter значение MaterialParameter
44 Возвращает Result
```

<a id="sym-531061"></a>

## UE::Mutable::Private::ASTOpImageFromMaterialParameter::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMaterialBreakImageParameter.cpp, строка 48 · function

```
EOpType UE::Mutable::Private::ASTOpImageFromMaterialParameter::GetOpType() const
```

AST · строки 48–51

```
50 Возвращает EOpType::IM_PARAMETER_FROM_MATERIAL
```

<a id="sym-531062"></a>

## UE::Mutable::Private::ASTOpImageFromMaterialParameter::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMaterialBreakImageParameter.cpp, строка 54 · function

```
uint32 UE::Mutable::Private::ASTOpImageFromMaterialParameter::Hash() const
```

AST · строки 54–62

```
56 Объявляет — uint32 Result = GetTypeHash(GetOpType());
58 Записывает в Result значение HashCombineFast(Result, GetTypeHash(ParameterKey))
59 Записывает в Result значение HashCombineFast(Result, GetTypeHash(MaterialParameter.Name))
61 Возвращает Result
```

<a id="sym-531063"></a>

## UE::Mutable::Private::ASTOpImageFromMaterialParameter::Assert

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMaterialBreakImageParameter.cpp, строка 65 · function

```
void UE::Mutable::Private::ASTOpImageFromMaterialParameter::Assert()
```

Передаёт управление ASTOp::Assert без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 65–68

```
67 Вызывает ASTOp::Assert()
```

<a id="sym-531064"></a>

## UE::Mutable::Private::ASTOpImageFromMaterialParameter::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMaterialBreakImageParameter.cpp, строка 71 · function

```
void UE::Mutable::Private::ASTOpImageFromMaterialParameter::Link(FProgram & Program,FLinkerOptions *)
```

AST · строки 71–92

```
74 Если (!LinkedAddress)
76   Объявляет — int32 LinkedParameterIndex = Program.Parameters.Find(MaterialParameter);
77   Вызывает check(LinkedParameterIndex != INDEX_NONE)
79   Объявляет — FOperation::MaterialBreakImageParameterArgs Args;
80   Вызывает FMemory::Memzero(Args)
82   Записывает в Args.MaterialParameter значение FOperation::ADDRESS(LinkedParameterIndex)
83   Записывает в Args.ParameterName значение Program.AddConstant(ParameterKey.ParameterName)
84   Записывает в Args.LayerIndex значение ParameterKey.LayerIndex
86   Операция — ++Program.NumOps
87   Записывает в LinkedAddress значение MakeProgramAddress(GetOpType(), Program.ByteCode.Num())
89   Вызывает AppendCode(Program.ByteCode, GetOpType())
90   Вызывает AppendCode(Program.ByteCode, Args)
```

<a id="sym-531065"></a>

## UE::Mutable::Private::ASTOpImageFromMaterialParameter::GetImageDesc

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMaterialBreakImageParameter.cpp, строка 95 · function

```
FImageDesc UE::Mutable::Private::ASTOpImageFromMaterialParameter::GetImageDesc(bool,FGetImageDescContext *) const
```

AST · строки 95–99

```
97 Вызывает check(GetOpType() == EOpType::IM_PARAMETER_FROM_MATERIAL)
98 Возвращает FImageDesc()
```

<a id="sym-531066"></a>

## UE::Mutable::Private::ASTOpImageFromMaterialParameter::ASTOpImageFromMaterialParameter

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMaterialBreakImageParameter.h, строка 25 · prototype

```
UE::Mutable::Private::ASTOpImageFromMaterialParameter::ASTOpImageFromMaterialParameter()
```

[Разбор связанной реализации](symbols-0532.md#sym-531056)

<a id="sym-531067"></a>

## UE::Mutable::Private::ASTOpImageFromMaterialParameter::ASTOpImageFromMaterialParameter

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMaterialBreakImageParameter.h, строка 26 · prototype

```
UE::Mutable::Private::ASTOpImageFromMaterialParameter::ASTOpImageFromMaterialParameter(const ASTOpImageFromMaterialParameter &)
```

Явное объявление · строки 26–26

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-531068"></a>

## UE::Mutable::Private::ASTOpImageFromMaterialParameter::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMaterialBreakImageParameter.h, строка 30 · prototype

```
EOpType UE::Mutable::Private::ASTOpImageFromMaterialParameter::GetOpType() const
```

[Разбор связанной реализации](symbols-0532.md#sym-531061)

Комментарий исходника

```
ASTOp interface.
```

<a id="sym-531069"></a>

## UE::Mutable::Private::ASTOpImageFromMaterialParameter::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMaterialBreakImageParameter.h, строка 31 · prototype

```
uint32 UE::Mutable::Private::ASTOpImageFromMaterialParameter::Hash() const
```

[Разбор связанной реализации](symbols-0532.md#sym-531062)

<a id="sym-531070"></a>

## UE::Mutable::Private::ASTOpImageFromMaterialParameter::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMaterialBreakImageParameter.h, строка 32 · prototype

```
void UE::Mutable::Private::ASTOpImageFromMaterialParameter::ForEachChild(const TFunctionRef<void (ASTChild &)>)
```

[Разбор связанной реализации](symbols-0532.md#sym-531058)

<a id="sym-531071"></a>

## UE::Mutable::Private::ASTOpImageFromMaterialParameter::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMaterialBreakImageParameter.h, строка 33 · prototype

```
bool UE::Mutable::Private::ASTOpImageFromMaterialParameter::IsEqual(const ASTOp &) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531059)

<a id="sym-531072"></a>

## UE::Mutable::Private::ASTOpImageFromMaterialParameter::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMaterialBreakImageParameter.h, строка 34 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpImageFromMaterialParameter::Clone(MapChildFuncRef) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531060)

<a id="sym-531073"></a>

## UE::Mutable::Private::ASTOpImageFromMaterialParameter::Assert

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMaterialBreakImageParameter.h, строка 35 · prototype

```
void UE::Mutable::Private::ASTOpImageFromMaterialParameter::Assert()
```

[Разбор связанной реализации](symbols-0532.md#sym-531063)

<a id="sym-531074"></a>

## UE::Mutable::Private::ASTOpImageFromMaterialParameter::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMaterialBreakImageParameter.h, строка 36 · prototype

```
void UE::Mutable::Private::ASTOpImageFromMaterialParameter::Link(FProgram &,FLinkerOptions *)
```

[Разбор связанной реализации](symbols-0532.md#sym-531064)

<a id="sym-531075"></a>

## UE::Mutable::Private::ASTOpImageFromMaterialParameter::GetImageDesc

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMaterialBreakImageParameter.h, строка 37 · prototype

```
FImageDesc UE::Mutable::Private::ASTOpImageFromMaterialParameter::GetImageDesc(bool,FGetImageDescContext *) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531065)

<a id="sym-531076"></a>

## UE::Mutable::Private::ASTOpMaterialModify::ASTOpMaterialModify

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMaterialModify.cpp, строка 18 · function

```
UE::Mutable::Private::ASTOpMaterialModify::ASTOpMaterialModify()
```

AST · строки 18–21

```
19 Инициализирует — : Material(this)
20 Пустое тело функции.
```

<a id="sym-531077"></a>

## UE::Mutable::Private::ASTOpMaterialModify::~ASTOpMaterialModify

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMaterialModify.cpp, строка 23 · function

```
UE::Mutable::Private::ASTOpMaterialModify::~ASTOpMaterialModify()
```

Передаёт управление ASTOp::RemoveChildren без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 23–27

```
26 Вызывает ASTOp::RemoveChildren()
```

<a id="sym-531078"></a>

## UE::Mutable::Private::ASTOpMaterialModify::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMaterialModify.cpp, строка 30 · function

```
void UE::Mutable::Private::ASTOpMaterialModify::ForEachChild(const TFunctionRef<void (ASTChild &)> f)
```

AST · строки 30–38

```
32 Вызывает f(Material)
34 Перебор — for (TPair<FParameterKey, ASTChild>& Parameter : ParametersToModify)
36   Вызывает f(Parameter.Value)
```

<a id="sym-531079"></a>

## UE::Mutable::Private::ASTOpMaterialModify::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMaterialModify.cpp, строка 41 · function

```
bool UE::Mutable::Private::ASTOpMaterialModify::IsEqual(const ASTOp & OtherUntyped) const
```

AST · строки 41–52

```
43 Если (OtherUntyped.GetOpType() == GetOpType())
45   Объявляет — const ASTOpMaterialModify* Other = static_cast<const ASTOpMaterialModify*>(&OtherUntyped);
46   Возвращает GetOpType() == Other->GetOpType() && Material == Other->Material && ParametersToModify == Other->ParametersToModify && ImagePropertyIndexMap == Other->ImagePropertyIndexMap
51 Возвращает false
```

<a id="sym-531080"></a>

## UE::Mutable::Private::ASTOpMaterialModify::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMaterialModify.cpp, строка 55 · function

```
UE::Mutable::Private::Ptr<ASTOp> UE::Mutable::Private::ASTOpMaterialModify::Clone(MapChildFuncRef MapChild) const
```

AST · строки 55–71

```
57 Объявляет — Ptr<ASTOpMaterialModify> Result = new ASTOpMaterialModify();
58 Записывает в Result->Material значение MapChild(Material.child())
61 Вызывает Result->ParametersToModify.Reserve(ParametersToModify.Num())
62 Перебор — for (const TPair<FParameterKey, ASTChild>& Parameter : ParametersToModify)
64   Объявляет — ASTChild& ClonedParam = Result->ParametersToModify.Emplace(Parameter.Key, Result.get());
65   Записывает в ClonedParam значение MapChild(Parameter.Value.child())
68 Записывает в Result->ImagePropertyIndexMap значение ImagePropertyIndexMap
70 Возвращает Result
```

<a id="sym-531081"></a>

## UE::Mutable::Private::ASTOpMaterialModify::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMaterialModify.cpp, строка 74 · function

```
EOpType UE::Mutable::Private::ASTOpMaterialModify::GetOpType() const
```

AST · строки 74–77

```
76 Возвращает EOpType::MI_MODIFY
```

<a id="sym-531082"></a>

## UE::Mutable::Private::ASTOpMaterialModify::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMaterialModify.cpp, строка 80 · function

```
uint32 UE::Mutable::Private::ASTOpMaterialModify::Hash() const
```

AST · строки 80–99

```
82 Объявляет — uint32 Result = GetTypeHash(GetOpType());
84 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Material))
86 Перебор — for (const TPair<FParameterKey, ASTChild>& Parameter : ParametersToModify)
88   Записывает в Result значение HashCombineFast(Result, GetTypeHash(Parameter.Key))
89   Записывает в Result значение HashCombineFast(Result, GetTypeHash(Parameter.Value))
92 Перебор — for (const TPair<FParameterKey, int32>& Parameter : ImagePropertyIndexMap)
94   Записывает в Result значение HashCombineFast(Result, GetTypeHash(Parameter.Key))
95   Записывает в Result значение HashCombineFast(Result, GetTypeHash(Parameter.Value))
98 Возвращает Result
```

<a id="sym-531083"></a>

## UE::Mutable::Private::ASTOpMaterialModify::Assert

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMaterialModify.cpp, строка 102 · function

```
void UE::Mutable::Private::ASTOpMaterialModify::Assert()
```

Передаёт управление ASTOp::Assert без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 102–105

```
104 Вызывает ASTOp::Assert()
```

<a id="sym-531084"></a>

## UE::Mutable::Private::ASTOpMaterialModify::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMaterialModify.cpp, строка 108 · function

```
void UE::Mutable::Private::ASTOpMaterialModify::Link(FProgram & Program,FLinkerOptions *)
```

AST с фрагментами · строки 108–192

```
111 Если (!LinkedAddress)
113   Объявляет — FOperation::MaterialModifyArgs Args;
114   Вызывает FMemory::Memzero(Args)
116   Если (Material)
118     Записывает в Args.Material значение Material->LinkedAddress
121   Записывает в Args.NumParameters значение ParametersToModify.Num()
123   Операция — ++Program.NumOps
124   Записывает в LinkedAddress значение MakeProgramAddress(GetOpType(), Program.ByteCode.Num())
126   Вызывает AppendCode(Program.ByteCode, GetOpType())
127   Вызывает AppendCode(Program.ByteCode, Args)
130   Перебор — for (const TPair<FParameterKey, ASTChild>& Parameter : ParametersToModify)
133     Вызывает AppendCode(Program.ByteCode, Program.AddConstant(Parameter.Key.ParameterName))
136     Вызывает AppendCode(Program.ByteCode, Parameter.Key.LayerIndex)
139     Если (Parameter.Value)
141       Вызывает AppendCode(Program.ByteCode, Parameter.Value->LinkedAddress)
144       Если (GetOpDataType(Parameter.Value.Child->GetOpType()) == EDataType::Image)
146         Объявляет — int32* ImagePropertyIndex = ImagePropertyIndexMap.Find(Parameter.Key);
147         Вызывает check(ImagePropertyIndex)
149         Вызывает AppendCode(Program.ByteCode, *ImagePropertyIndex)
154         Объявляет — SubtreeRelevantParametersVisitorAST visitor;
155         Вызывает visitor.Run(Parameter.Value.child())
157         Объявляет — TArray<uint16> params;
158         Перебор — for (const FString& paramName : visitor.Parameters)
160           Цикл — for (int32 i = 0; i < Program.Parameters.Num(); ++i)
162             Объявляет — const auto& param = Program.Parameters[i];
163             Если (param.Name == paramName)
165               Вызывает params.Add(uint16(i))
166               Выходит из ближайшего цикла или switch — break;
171         Вызывает params.Sort()
173         Объявляет — auto it = Program.ParameterLists.Find(params);
175         Если (it != INDEX_NONE)
177           Вызывает Program.RelevantParameterList.Add(Parameter.Value->LinkedAddress, it)
179         Иначе
181           Вызывает Program.RelevantParameterList.Add(Parameter.Value->LinkedAddress, Program.ParameterLists.Num())
182           Вызывает Program.ParameterLists.Add(params)
186     Иначе
188       Вызывает AppendCode(Program.ByteCode, 0)
```

<a id="sym-531085"></a>

## UE::Mutable::Private::ASTOpMaterialModify::GetImageDesc

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMaterialModify.cpp, строка 195 · function

```
FImageDesc UE::Mutable::Private::ASTOpMaterialModify::GetImageDesc(bool returnBestOption,FGetImageDescContext * Context) const
```

AST · строки 195–214

```
197 Вызывает check(GetOpType() == EOpType::MI_MODIFY)
199 Объявляет — FImageDesc Result;
201 Если (Context)
203   Если (const ASTChild* Image = ParametersToModify.Find(Context->ParameterKey))
205     Если (Image->Child)
207       Вызывает check(GetOpDataType(Image->Child->GetOpType()) == EDataType::Image)
208       Записывает в Result значение Image->Child->GetImageDesc()
213 Возвращает Result
```

<a id="sym-531086"></a>

## UE::Mutable::Private::ASTOpMaterialModify::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMaterialModify.cpp, строка 217 · function

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpMaterialModify::GetSourceDataDescriptor(FGetSourceDataDescriptorContext * Context) const
```

AST · строки 217–225

```
219 Если (Material)
221   Возвращает Material->GetSourceDataDescriptor(Context)
224 Возвращает {}
```

<a id="sym-531087"></a>

## UE::Mutable::Private::ASTOpMaterialModify::ASTOpMaterialModify

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMaterialModify.h, строка 25 · prototype

```
UE::Mutable::Private::ASTOpMaterialModify::ASTOpMaterialModify()
```

[Разбор связанной реализации](symbols-0532.md#sym-531076)

<a id="sym-531088"></a>

## UE::Mutable::Private::ASTOpMaterialModify::ASTOpMaterialModify

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMaterialModify.h, строка 26 · prototype

```
UE::Mutable::Private::ASTOpMaterialModify::ASTOpMaterialModify(const ASTOpMaterialModify &)
```

Явное объявление · строки 26–26

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-531089"></a>

## UE::Mutable::Private::ASTOpMaterialModify::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMaterialModify.h, строка 30 · prototype

```
EOpType UE::Mutable::Private::ASTOpMaterialModify::GetOpType() const
```

[Разбор связанной реализации](symbols-0532.md#sym-531081)

Комментарий исходника

```
ASTOp interface.
```

<a id="sym-531090"></a>

## UE::Mutable::Private::ASTOpMaterialModify::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMaterialModify.h, строка 31 · prototype

```
uint32 UE::Mutable::Private::ASTOpMaterialModify::Hash() const
```

[Разбор связанной реализации](symbols-0532.md#sym-531082)

<a id="sym-531091"></a>

## UE::Mutable::Private::ASTOpMaterialModify::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMaterialModify.h, строка 32 · prototype

```
void UE::Mutable::Private::ASTOpMaterialModify::ForEachChild(const TFunctionRef<void (ASTChild &)>)
```

[Разбор связанной реализации](symbols-0532.md#sym-531078)

<a id="sym-531092"></a>

## UE::Mutable::Private::ASTOpMaterialModify::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMaterialModify.h, строка 33 · prototype

```
bool UE::Mutable::Private::ASTOpMaterialModify::IsEqual(const ASTOp &) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531079)

<a id="sym-531093"></a>

## UE::Mutable::Private::ASTOpMaterialModify::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMaterialModify.h, строка 34 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpMaterialModify::Clone(MapChildFuncRef) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531080)

<a id="sym-531094"></a>

## UE::Mutable::Private::ASTOpMaterialModify::Assert

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMaterialModify.h, строка 35 · prototype

```
void UE::Mutable::Private::ASTOpMaterialModify::Assert()
```

[Разбор связанной реализации](symbols-0532.md#sym-531083)

<a id="sym-531095"></a>

## UE::Mutable::Private::ASTOpMaterialModify::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMaterialModify.h, строка 36 · prototype

```
void UE::Mutable::Private::ASTOpMaterialModify::Link(FProgram &,FLinkerOptions *)
```

[Разбор связанной реализации](symbols-0532.md#sym-531084)

<a id="sym-531096"></a>

## UE::Mutable::Private::ASTOpMaterialModify::GetImageDesc

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMaterialModify.h, строка 37 · prototype

```
FImageDesc UE::Mutable::Private::ASTOpMaterialModify::GetImageDesc(bool,FGetImageDescContext *) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531085)

<a id="sym-531097"></a>

## UE::Mutable::Private::ASTOpMaterialModify::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMaterialModify.h, строка 38 · prototype

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpMaterialModify::GetSourceDataDescriptor(FGetSourceDataDescriptorContext *) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531086)

<a id="sym-531098"></a>

## UE::Mutable::Private::ASTOpMaterialSkeletalMeshBreak::ASTOpMaterialSkeletalMeshBreak

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMaterialSkeletalMeshBreak.cpp, строка 8 · function

```
UE::Mutable::Private::ASTOpMaterialSkeletalMeshBreak::ASTOpMaterialSkeletalMeshBreak()
```

AST · строки 8–12

```
9 Инициализирует — : SkeletalMesh(this)
10 Пустое тело функции.
```

<a id="sym-531099"></a>

## UE::Mutable::Private::ASTOpMaterialSkeletalMeshBreak::~ASTOpMaterialSkeletalMeshBreak

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMaterialSkeletalMeshBreak.cpp, строка 14 · function

```
UE::Mutable::Private::ASTOpMaterialSkeletalMeshBreak::~ASTOpMaterialSkeletalMeshBreak()
```

Передаёт управление ASTOp::RemoveChildren без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 14–18

```
17 Вызывает ASTOp::RemoveChildren()
```

<a id="sym-531100"></a>

## UE::Mutable::Private::ASTOpMaterialSkeletalMeshBreak::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMaterialSkeletalMeshBreak.cpp, строка 20 · function

```
EOpType UE::Mutable::Private::ASTOpMaterialSkeletalMeshBreak::GetOpType() const
```

AST · строки 20–23

```
22 Возвращает EOpType::MI_SKELETALMESH_BREAK
```

<a id="sym-531101"></a>

## UE::Mutable::Private::ASTOpMaterialSkeletalMeshBreak::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMaterialSkeletalMeshBreak.cpp, строка 25 · function

```
uint32 UE::Mutable::Private::ASTOpMaterialSkeletalMeshBreak::Hash() const
```

AST · строки 25–33

```
27 Объявляет — uint32 Result = GetTypeHash(GetOpType());
29 Записывает в Result значение HashCombineFast(Result, GetTypeHash(SlotName))
30 Записывает в Result значение HashCombineFast(Result, GetTypeHash(SkeletalMesh))
32 Возвращает Result
```

<a id="sym-531102"></a>

## UE::Mutable::Private::ASTOpMaterialSkeletalMeshBreak::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMaterialSkeletalMeshBreak.cpp, строка 35 · function

```
void UE::Mutable::Private::ASTOpMaterialSkeletalMeshBreak::ForEachChild(const TFunctionRef<void (ASTChild &)> F)
```

Передаёт управление F с аргументами SkeletalMesh. Сам вызов записан как отдельная инструкция.

AST · строки 35–38

```
37 Вызывает F(SkeletalMesh)
```

<a id="sym-531103"></a>

## UE::Mutable::Private::ASTOpMaterialSkeletalMeshBreak::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMaterialSkeletalMeshBreak.cpp, строка 40 · function

```
bool UE::Mutable::Private::ASTOpMaterialSkeletalMeshBreak::IsEqual(const ASTOp & InOtherUUntyped) const
```

AST · строки 40–49

```
42 Если (InOtherUUntyped.GetOpType() == GetOpType())
44   Объявляет — const ASTOpMaterialSkeletalMeshBreak* Other = static_cast<const ASTOpMaterialSkeletalMeshBreak*>(&InOtherUUntyped);
45   Возвращает SlotName == Other->SlotName && SkeletalMesh == Other->SkeletalMesh
48 Возвращает false
```

<a id="sym-531104"></a>

## UE::Mutable::Private::ASTOpMaterialSkeletalMeshBreak::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMaterialSkeletalMeshBreak.cpp, строка 51 · function

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpMaterialSkeletalMeshBreak::Clone(MapChildFuncRef MapChild) const
```

AST · строки 51–58

```
53 Объявляет — Ptr<ASTOpMaterialSkeletalMeshBreak> New = new ASTOpMaterialSkeletalMeshBreak();
54 Записывает в New->SkeletalMesh значение MapChild(SkeletalMesh.child())
55 Записывает в New->SlotName значение SlotName
57 Возвращает New
```

<a id="sym-531105"></a>

## UE::Mutable::Private::ASTOpMaterialSkeletalMeshBreak::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMaterialSkeletalMeshBreak.cpp, строка 60 · function

```
void UE::Mutable::Private::ASTOpMaterialSkeletalMeshBreak::Link(FProgram & Program,FLinkerOptions * LinkerOptions)
```

AST · строки 60–83

```
63 Если (LinkedAddress)
65   Завершает вызов без значения
68 Объявляет — FOperation::MaterialSkeletalMeshBreakArgs Args;
69 Вызывает FMemory::Memzero(Args)
71 Записывает в Args.SlotName значение Program.AddConstant(SlotName)
73 Если (SkeletalMesh)
75   Записывает в Args.SkeletalMesh значение SkeletalMesh->LinkedAddress
78 Операция — ++Program.NumOps
79 Записывает в LinkedAddress значение MakeProgramAddress(GetOpType(), Program.ByteCode.Num())
81 Вызывает AppendCode(Program.ByteCode, GetOpType())
82 Вызывает AppendCode(Program.ByteCode, Args)
```

<a id="sym-531106"></a>

## UE::Mutable::Private::ASTOpMaterialSkeletalMeshBreak::ASTOpMaterialSkeletalMeshBreak

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMaterialSkeletalMeshBreak.h, строка 26 · prototype

```
UE::Mutable::Private::ASTOpMaterialSkeletalMeshBreak::ASTOpMaterialSkeletalMeshBreak()
```

[Разбор связанной реализации](symbols-0532.md#sym-531098)

<a id="sym-531107"></a>

## UE::Mutable::Private::ASTOpMaterialSkeletalMeshBreak::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMaterialSkeletalMeshBreak.h, строка 30 · prototype

```
EOpType UE::Mutable::Private::ASTOpMaterialSkeletalMeshBreak::GetOpType() const
```

[Разбор связанной реализации](symbols-0532.md#sym-531100)

Комментарий исходника

```
ASTOp interface.
```

<a id="sym-531108"></a>

## UE::Mutable::Private::ASTOpMaterialSkeletalMeshBreak::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMaterialSkeletalMeshBreak.h, строка 31 · prototype

```
uint32 UE::Mutable::Private::ASTOpMaterialSkeletalMeshBreak::Hash() const
```

[Разбор связанной реализации](symbols-0532.md#sym-531101)

<a id="sym-531109"></a>

## UE::Mutable::Private::ASTOpMaterialSkeletalMeshBreak::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMaterialSkeletalMeshBreak.h, строка 32 · prototype

```
void UE::Mutable::Private::ASTOpMaterialSkeletalMeshBreak::ForEachChild(const TFunctionRef<void (ASTChild &)>)
```

[Разбор связанной реализации](symbols-0532.md#sym-531102)

<a id="sym-531110"></a>

## UE::Mutable::Private::ASTOpMaterialSkeletalMeshBreak::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMaterialSkeletalMeshBreak.h, строка 33 · prototype

```
bool UE::Mutable::Private::ASTOpMaterialSkeletalMeshBreak::IsEqual(const ASTOp &) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531103)

<a id="sym-531111"></a>

## UE::Mutable::Private::ASTOpMaterialSkeletalMeshBreak::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMaterialSkeletalMeshBreak.h, строка 34 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpMaterialSkeletalMeshBreak::Clone(MapChildFuncRef) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531104)

<a id="sym-531112"></a>

## UE::Mutable::Private::ASTOpMaterialSkeletalMeshBreak::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMaterialSkeletalMeshBreak.h, строка 35 · prototype

```
void UE::Mutable::Private::ASTOpMaterialSkeletalMeshBreak::Link(FProgram &,FLinkerOptions *)
```

[Разбор связанной реализации](symbols-0532.md#sym-531105)

<a id="sym-531113"></a>

## UE::Mutable::Private::ASTOpMaterialSkeletalMeshObjectBreak::ASTOpMaterialSkeletalMeshObjectBreak

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMaterialSkeletalMeshObjectBreak.cpp, строка 8 · function

```
UE::Mutable::Private::ASTOpMaterialSkeletalMeshObjectBreak::ASTOpMaterialSkeletalMeshObjectBreak()
```

AST · строки 8–12

```
9 Инициализирует — : SkeletalMeshObject(this)
10 Пустое тело функции.
```

<a id="sym-531114"></a>

## UE::Mutable::Private::ASTOpMaterialSkeletalMeshObjectBreak::~ASTOpMaterialSkeletalMeshObjectBreak

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMaterialSkeletalMeshObjectBreak.cpp, строка 14 · function

```
UE::Mutable::Private::ASTOpMaterialSkeletalMeshObjectBreak::~ASTOpMaterialSkeletalMeshObjectBreak()
```

Передаёт управление ASTOp::RemoveChildren без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 14–18

```
17 Вызывает ASTOp::RemoveChildren()
```

<a id="sym-531115"></a>

## UE::Mutable::Private::ASTOpMaterialSkeletalMeshObjectBreak::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMaterialSkeletalMeshObjectBreak.cpp, строка 20 · function

```
EOpType UE::Mutable::Private::ASTOpMaterialSkeletalMeshObjectBreak::GetOpType() const
```

AST · строки 20–23

```
22 Возвращает EOpType::MI_SKELETALMESHOBJECT_BREAK
```

<a id="sym-531116"></a>

## UE::Mutable::Private::ASTOpMaterialSkeletalMeshObjectBreak::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMaterialSkeletalMeshObjectBreak.cpp, строка 25 · function

```
uint32 UE::Mutable::Private::ASTOpMaterialSkeletalMeshObjectBreak::Hash() const
```

AST · строки 25–33

```
27 Объявляет — uint32 Result = GetTypeHash(GetOpType());
29 Записывает в Result значение HashCombineFast(Result, GetTypeHash(SlotName))
30 Записывает в Result значение HashCombineFast(Result, GetTypeHash(SkeletalMeshObject))
32 Возвращает Result
```

<a id="sym-531117"></a>

## UE::Mutable::Private::ASTOpMaterialSkeletalMeshObjectBreak::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMaterialSkeletalMeshObjectBreak.cpp, строка 35 · function

```
void UE::Mutable::Private::ASTOpMaterialSkeletalMeshObjectBreak::ForEachChild(const TFunctionRef<void (ASTChild &)> F)
```

Передаёт управление F с аргументами SkeletalMeshObject. Сам вызов записан как отдельная инструкция.

AST · строки 35–38

```
37 Вызывает F(SkeletalMeshObject)
```

<a id="sym-531118"></a>

## UE::Mutable::Private::ASTOpMaterialSkeletalMeshObjectBreak::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMaterialSkeletalMeshObjectBreak.cpp, строка 40 · function

```
bool UE::Mutable::Private::ASTOpMaterialSkeletalMeshObjectBreak::IsEqual(const ASTOp & InOtherUUntyped) const
```

AST · строки 40–49

```
42 Если (InOtherUUntyped.GetOpType() == GetOpType())
44   Объявляет — const ASTOpMaterialSkeletalMeshObjectBreak* Other = static_cast<const ASTOpMaterialSkeletalMeshObjectBreak*>(&InOtherUUntyped);
45   Возвращает SlotName == Other->SlotName && SkeletalMeshObject == Other->SkeletalMeshObject
48 Возвращает false
```

<a id="sym-531119"></a>

## UE::Mutable::Private::ASTOpMaterialSkeletalMeshObjectBreak::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMaterialSkeletalMeshObjectBreak.cpp, строка 51 · function

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpMaterialSkeletalMeshObjectBreak::Clone(MapChildFuncRef MapChild) const
```

AST · строки 51–58

```
53 Объявляет — Ptr<ASTOpMaterialSkeletalMeshObjectBreak> New = new ASTOpMaterialSkeletalMeshObjectBreak();
54 Записывает в New->SkeletalMeshObject значение MapChild(SkeletalMeshObject.child())
55 Записывает в New->SlotName значение SlotName
57 Возвращает New
```

<a id="sym-531120"></a>

## UE::Mutable::Private::ASTOpMaterialSkeletalMeshObjectBreak::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMaterialSkeletalMeshObjectBreak.cpp, строка 60 · function

```
void UE::Mutable::Private::ASTOpMaterialSkeletalMeshObjectBreak::Link(FProgram & Program,FLinkerOptions * LinkerOptions)
```

AST · строки 60–83

```
63 Если (LinkedAddress)
65   Завершает вызов без значения
68 Объявляет — FOperation::MaterialSkeletalMeshObjectBreakArgs Args;
69 Вызывает FMemory::Memzero(Args)
71 Записывает в Args.SlotName значение Program.AddConstant(SlotName)
73 Если (SkeletalMeshObject)
75   Записывает в Args.SkeletalMeshObject значение SkeletalMeshObject->LinkedAddress
78 Операция — ++Program.NumOps
79 Записывает в LinkedAddress значение MakeProgramAddress(GetOpType(), Program.ByteCode.Num())
81 Вызывает AppendCode(Program.ByteCode, GetOpType())
82 Вызывает AppendCode(Program.ByteCode, Args)
```

<a id="sym-531121"></a>

## UE::Mutable::Private::ASTOpMaterialSkeletalMeshObjectBreak::ASTOpMaterialSkeletalMeshObjectBreak

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMaterialSkeletalMeshObjectBreak.h, строка 26 · prototype

```
UE::Mutable::Private::ASTOpMaterialSkeletalMeshObjectBreak::ASTOpMaterialSkeletalMeshObjectBreak()
```

[Разбор связанной реализации](symbols-0532.md#sym-531113)

<a id="sym-531122"></a>

## UE::Mutable::Private::ASTOpMaterialSkeletalMeshObjectBreak::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMaterialSkeletalMeshObjectBreak.h, строка 30 · prototype

```
EOpType UE::Mutable::Private::ASTOpMaterialSkeletalMeshObjectBreak::GetOpType() const
```

[Разбор связанной реализации](symbols-0532.md#sym-531115)

Комментарий исходника

```
ASTOp interface.
```

<a id="sym-531123"></a>

## UE::Mutable::Private::ASTOpMaterialSkeletalMeshObjectBreak::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMaterialSkeletalMeshObjectBreak.h, строка 31 · prototype

```
uint32 UE::Mutable::Private::ASTOpMaterialSkeletalMeshObjectBreak::Hash() const
```

[Разбор связанной реализации](symbols-0532.md#sym-531116)

<a id="sym-531124"></a>

## UE::Mutable::Private::ASTOpMaterialSkeletalMeshObjectBreak::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMaterialSkeletalMeshObjectBreak.h, строка 32 · prototype

```
void UE::Mutable::Private::ASTOpMaterialSkeletalMeshObjectBreak::ForEachChild(const TFunctionRef<void (ASTChild &)>)
```

[Разбор связанной реализации](symbols-0532.md#sym-531117)

<a id="sym-531125"></a>

## UE::Mutable::Private::ASTOpMaterialSkeletalMeshObjectBreak::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMaterialSkeletalMeshObjectBreak.h, строка 33 · prototype

```
bool UE::Mutable::Private::ASTOpMaterialSkeletalMeshObjectBreak::IsEqual(const ASTOp &) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531118)

<a id="sym-531126"></a>

## UE::Mutable::Private::ASTOpMaterialSkeletalMeshObjectBreak::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMaterialSkeletalMeshObjectBreak.h, строка 34 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpMaterialSkeletalMeshObjectBreak::Clone(MapChildFuncRef) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531119)

<a id="sym-531127"></a>

## UE::Mutable::Private::ASTOpMaterialSkeletalMeshObjectBreak::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMaterialSkeletalMeshObjectBreak.h, строка 35 · prototype

```
void UE::Mutable::Private::ASTOpMaterialSkeletalMeshObjectBreak::Link(FProgram &,FLinkerOptions *)
```

[Разбор связанной реализации](symbols-0532.md#sym-531120)

<a id="sym-531128"></a>

## UE::Mutable::Private::ASTOpMeshAddMetadata::ASTOpMeshAddMetadata

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshAddMetadata.cpp, строка 15 · function

```
UE::Mutable::Private::ASTOpMeshAddMetadata::ASTOpMeshAddMetadata()
```

AST · строки 15–18

```
16 Инициализирует — : Source(this)
17 Пустое тело функции.
```

<a id="sym-531129"></a>

## UE::Mutable::Private::ASTOpMeshAddMetadata::~ASTOpMeshAddMetadata

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshAddMetadata.cpp, строка 21 · function

```
UE::Mutable::Private::ASTOpMeshAddMetadata::~ASTOpMeshAddMetadata()
```

Передаёт управление ASTOp::RemoveChildren без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 21–25

```
24 Вызывает ASTOp::RemoveChildren()
```

<a id="sym-531130"></a>

## UE::Mutable::Private::ASTOpMeshAddMetadata::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshAddMetadata.cpp, строка 28 · function

```
bool UE::Mutable::Private::ASTOpMeshAddMetadata::IsEqual(const ASTOp & OtherUntyped) const
```

AST · строки 28–48

```
30 Если (OtherUntyped.GetOpType() == GetOpType())
32   Объявляет — const ASTOpMeshAddMetadata* Other = static_cast<const ASTOpMeshAddMetadata*>(&OtherUntyped);
33   Возвращает Source == Other->Source && GameplayTags == Other->GameplayTags && AssetUserDataIds == Other->AssetUserDataIds && AnimationSlots == Other->AnimationSlots && SkeletonId == Other->SkeletonId && BonePosePriority == Other->BonePosePriority && SocketPriority == Other->SocketPriority && Sockets == Other->Sockets && PhysicsAssetId == Other->PhysicsAssetId && AdditionalPhysicsAssetIds == Other->AdditionalPhysicsAssetIds && RealTimeMorphNames == Other->RealTimeMorphNames
47 Возвращает false
```

<a id="sym-531131"></a>

## UE::Mutable::Private::ASTOpMeshAddMetadata::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshAddMetadata.cpp, строка 51 · function

```
UE::Mutable::Private::Ptr<ASTOp> UE::Mutable::Private::ASTOpMeshAddMetadata::Clone(MapChildFuncRef MapChild) const
```

AST · строки 51–66

```
53 Объявляет — Ptr<ASTOpMeshAddMetadata> NewOp = new ASTOpMeshAddMetadata();
54 Записывает в NewOp->Source значение MapChild(Source.child())
55 Записывает в NewOp->SkeletonId значение SkeletonId
56 Записывает в NewOp->GameplayTags значение GameplayTags
57 Записывает в NewOp->AssetUserDataIds значение AssetUserDataIds
58 Записывает в NewOp->AnimationSlots значение AnimationSlots
59 Записывает в NewOp->BonePosePriority значение BonePosePriority
60 Записывает в NewOp->SocketPriority значение SocketPriority
61 Записывает в NewOp->Sockets значение Sockets
62 Записывает в NewOp->PhysicsAssetId значение PhysicsAssetId
63 Записывает в NewOp->AdditionalPhysicsAssetIds значение AdditionalPhysicsAssetIds
64 Записывает в NewOp->RealTimeMorphNames значение RealTimeMorphNames
65 Возвращает NewOp
```

<a id="sym-531132"></a>

## UE::Mutable::Private::ASTOpMeshAddMetadata::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshAddMetadata.cpp, строка 69 · function

```
void UE::Mutable::Private::ASTOpMeshAddMetadata::ForEachChild(const TFunctionRef<void (ASTChild &)> Func)
```

Передаёт управление Func с аргументами Source. Сам вызов записан как отдельная инструкция.

AST · строки 69–72

```
71 Вызывает Func(Source)
```

<a id="sym-531133"></a>

## UE::Mutable::Private::ASTOpMeshAddMetadata::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshAddMetadata.cpp, строка 75 · function

```
uint32 UE::Mutable::Private::ASTOpMeshAddMetadata::Hash() const
```

AST · строки 75–82

```
77 Объявляет — uint32 Result = GetTypeHash(GetOpType());
79 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Source))
81 Возвращает Result
```

<a id="sym-531134"></a>

## UE::Mutable::Private::ASTOpMeshAddMetadata::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshAddMetadata.cpp, строка 85 · function

```
void UE::Mutable::Private::ASTOpMeshAddMetadata::Link(FProgram & Program,FLinkerOptions *)
```

AST · строки 85–212

```
88 Если (!LinkedAddress)
90   Объявляет — FOperation::MeshAddMetadataArgs Args;
91   Вызывает FMemory::Memzero(Args)
93   Записывает в Args.Source значение Source ? Source->LinkedAddress : 0
95   Операция — using OpEnumFlags = FOperation::MeshAddMetadataArgs::EnumFlags;
97   Записывает в Args.Flags значение OpEnumFlags::None
99   Если (GameplayTags.Num())
101     Вызывает EnumAddFlags(Args.Flags, OpEnumFlags::HasGameplayTags)
103     Если (GameplayTags.Num() > 1)
105       Вызывает EnumAddFlags(Args.Flags, OpEnumFlags::IsGameplayTagList)
106       Записывает в Args.GameplayTags.ListIndex значение Program.AddConstant(GameplayTags)
108     Иначе
110       Записывает в Args.GameplayTags.NameIndex значение Program.AddConstant(GameplayTags[0])
114   Если (AssetUserDataIds.Num())
116     Вызывает EnumAddFlags(Args.Flags, OpEnumFlags::HasAssetUserData)
118     Если (AssetUserDataIds.Num() > 1)
120       Вызывает EnumAddFlags(Args.Flags, OpEnumFlags::IsAssetUserDataList)
121       Записывает в Args.AssetUserDataIds.ListAddress значение Program.AddConstant(AssetUserDataIds)
123     Иначе
125       Записывает в Args.AssetUserDataIds.PassthroughId значение AssetUserDataIds[0]
129   Если (AnimationSlots.Num())
131     Вызывает EnumAddFlags(Args.Flags, OpEnumFlags::HasAnimationSlots)
133     Если (AnimationSlots.Num() > 1)
135       Объявляет — TArray<FName> AnimSlotNames;
136       Объявляет — TArray<PASSTHROUGH_ID> AnimInstances;
138       Перебор — for (const TPair<FName, PASSTHROUGH_ID>& AnimationSlot : AnimationSlots)
140         Вызывает AnimSlotNames.Add(AnimationSlot.Key)
141         Вызывает AnimInstances.Add(AnimationSlot.Value)
144       Вызывает EnumAddFlags(Args.Flags, OpEnumFlags::IsAnimationSlotList)
145       Записывает в Args.AnimSlotNames.ListIndex значение Program.AddConstant(AnimSlotNames)
146       Записывает в Args.AnimInstances.ListAddress значение Program.AddConstant(AnimInstances)
149     Иначе
151       Записывает в Args.AnimSlotNames.NameIndex значение Program.AddConstant(AnimationSlots[0].Key)
152       Записывает в Args.AnimInstances.PassthroughId значение AnimationSlots[0].Value
156   Если (RealTimeMorphNames.Num())
158     Вызывает EnumAddFlags(Args.Flags, OpEnumFlags::HasRealTimeMorphNames)
160     Если (RealTimeMorphNames.Num() > 1)
162       Вызывает EnumAddFlags(Args.Flags, OpEnumFlags::IsRealTimeMorphNamesList)
163       Записывает в Args.RealTimeMorphNames.ListAddress значение Program.AddConstant(RealTimeMorphNames)
165     Иначе
167       Записывает в Args.RealTimeMorphNames.StringAddress значение Program.AddConstant(RealTimeMorphNames[0])
171   Записывает в Args.SkeletonId значение SkeletonId
172   Записывает в Args.BonePosePriority значение BonePosePriority
173   Записывает в Args.SocketPriority значение SocketPriority
175   Если (Sockets.Num())
177     Вызывает EnumAddFlags(Args.Flags, OpEnumFlags::HasSockets)
179     Если (Sockets.Num() > 1)
181       Вызывает EnumAddFlags(Args.Flags, OpEnumFlags::IsSocketsList)
182       Записывает в Args.Sockets.ListAddress значение Program.AddConstant(Sockets)
184     Иначе
186       Записывает в Args.Sockets.SocketId значение Program.AddConstant(Sockets[0])
190   Записывает в Args.PhysicsAssetId значение PhysicsAssetId
192   Если (AdditionalPhysicsAssetIds.Num())
194     Вызывает EnumAddFlags(Args.Flags, OpEnumFlags::HasAdditionalPhysicsAsset)
195     Если (AdditionalPhysicsAssetIds.Num() > 1)
197       Вызывает EnumAddFlags(Args.Flags, OpEnumFlags::IsAdditionalPhysicsAssetList)
198       Записывает в Args.AdditionalPhysicsAssetsIds.ListAddress значение Program.AddConstant(AdditionalPhysicsAssetIds)
200     Иначе
202       Записывает в Args.AdditionalPhysicsAssetsIds.PassthroughId значение AdditionalPhysicsAssetIds[0]
206   Операция — ++Program.NumOps
207   Записывает в LinkedAddress значение MakeProgramAddress(GetOpType(), Program.ByteCode.Num())
209   Вызывает AppendCode(Program.ByteCode, GetOpType())
210   Вызывает AppendCode(Program.ByteCode, Args)
```

<a id="sym-531135"></a>

## UE::Mutable::Private::ASTOpMeshAddMetadata::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshAddMetadata.cpp, строка 215 · function

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpMeshAddMetadata::GetSourceDataDescriptor(FGetSourceDataDescriptorContext * Context) const
```

AST · строки 215–223

```
217 Если (Source)
219   Возвращает Source->GetSourceDataDescriptor(Context)
222 Возвращает {}
```

<a id="sym-531136"></a>

## UE::Mutable::Private::ASTOpMeshAddMetadata::ASTOpMeshAddMetadata

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshAddMetadata.h, строка 53 · prototype

```
UE::Mutable::Private::ASTOpMeshAddMetadata::ASTOpMeshAddMetadata()
```

[Разбор связанной реализации](symbols-0532.md#sym-531128)

<a id="sym-531137"></a>

## UE::Mutable::Private::ASTOpMeshAddMetadata::ASTOpMeshAddMetadata

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshAddMetadata.h, строка 54 · prototype

```
UE::Mutable::Private::ASTOpMeshAddMetadata::ASTOpMeshAddMetadata(const ASTOpMeshAddMetadata &)
```

Явное объявление · строки 54–54

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-531138"></a>

## UE::Mutable::Private::ASTOpMeshAddMetadata::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshAddMetadata.h, строка 58 · function

```
EOpType UE::Mutable::Private::ASTOpMeshAddMetadata::GetOpType() const
```

AST · строки 58–58

```
58 Возвращает EOpType::ME_ADDMETADATA
```

<a id="sym-531139"></a>

## UE::Mutable::Private::ASTOpMeshAddMetadata::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshAddMetadata.h, строка 59 · prototype

```
uint32 UE::Mutable::Private::ASTOpMeshAddMetadata::Hash() const
```

[Разбор связанной реализации](symbols-0532.md#sym-531133)

<a id="sym-531140"></a>

## UE::Mutable::Private::ASTOpMeshAddMetadata::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshAddMetadata.h, строка 60 · prototype

```
void UE::Mutable::Private::ASTOpMeshAddMetadata::ForEachChild(const TFunctionRef<void (ASTChild &)>)
```

[Разбор связанной реализации](symbols-0532.md#sym-531132)

<a id="sym-531141"></a>

## UE::Mutable::Private::ASTOpMeshAddMetadata::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshAddMetadata.h, строка 61 · prototype

```
bool UE::Mutable::Private::ASTOpMeshAddMetadata::IsEqual(const ASTOp & OtherUntyped) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531130)

<a id="sym-531142"></a>

## UE::Mutable::Private::ASTOpMeshAddMetadata::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshAddMetadata.h, строка 62 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpMeshAddMetadata::Clone(MapChildFuncRef MapChild) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531131)

<a id="sym-531143"></a>

## UE::Mutable::Private::ASTOpMeshAddMetadata::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshAddMetadata.h, строка 63 · prototype

```
void UE::Mutable::Private::ASTOpMeshAddMetadata::Link(FProgram & Program,FLinkerOptions *)
```

[Разбор связанной реализации](symbols-0532.md#sym-531134)

<a id="sym-531144"></a>

## UE::Mutable::Private::ASTOpMeshAddMetadata::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshAddMetadata.h, строка 64 · prototype

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpMeshAddMetadata::GetSourceDataDescriptor(FGetSourceDataDescriptorContext *) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531135)

<a id="sym-531145"></a>

## UE::Mutable::Private::ASTOpMeshApplyLayout::ASTOpMeshApplyLayout

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshApplyLayout.cpp, строка 15 · function

```
UE::Mutable::Private::ASTOpMeshApplyLayout::ASTOpMeshApplyLayout()
```

AST · строки 15–19

```
16 Инициализирует — : Mesh(this) , Layout(this)
18 Пустое тело функции.
```

<a id="sym-531146"></a>

## UE::Mutable::Private::ASTOpMeshApplyLayout::~ASTOpMeshApplyLayout

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshApplyLayout.cpp, строка 22 · function

```
UE::Mutable::Private::ASTOpMeshApplyLayout::~ASTOpMeshApplyLayout()
```

Передаёт управление ASTOp::RemoveChildren без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 22–26

```
25 Вызывает ASTOp::RemoveChildren()
```

<a id="sym-531147"></a>

## UE::Mutable::Private::ASTOpMeshApplyLayout::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshApplyLayout.cpp, строка 29 · function

```
bool UE::Mutable::Private::ASTOpMeshApplyLayout::IsEqual(const ASTOp & OtherUntyped) const
```

AST · строки 29–39

```
31 Если (OtherUntyped.GetOpType()==GetOpType())
33   Объявляет — const ASTOpMeshApplyLayout* Other = static_cast<const ASTOpMeshApplyLayout*>(&OtherUntyped);
34   Возвращает Mesh == Other->Mesh && Layout == Other->Layout && Channel == Other->Channel
38 Возвращает false
```

<a id="sym-531148"></a>

## UE::Mutable::Private::ASTOpMeshApplyLayout::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshApplyLayout.cpp, строка 42 · function

```
uint32 UE::Mutable::Private::ASTOpMeshApplyLayout::Hash() const
```

AST · строки 42–51

```
44 Объявляет — uint32 Result = GetTypeHash(GetOpType());
46 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Mesh))
47 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Layout))
48 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Channel))
50 Возвращает Result
```

<a id="sym-531149"></a>

## UE::Mutable::Private::ASTOpMeshApplyLayout::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshApplyLayout.cpp, строка 54 · function

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpMeshApplyLayout::Clone(MapChildFuncRef MapChild) const
```

AST · строки 54–61

```
56 Объявляет — Ptr<ASTOpMeshApplyLayout> New = new ASTOpMeshApplyLayout();
57 Записывает в New->Mesh значение MapChild(Mesh.child())
58 Записывает в New->Layout значение MapChild(Layout.child())
59 Записывает в New->Channel значение Channel
60 Возвращает New
```

<a id="sym-531150"></a>

## UE::Mutable::Private::ASTOpMeshApplyLayout::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshApplyLayout.cpp, строка 64 · function

```
void UE::Mutable::Private::ASTOpMeshApplyLayout::ForEachChild(const TFunctionRef<void (ASTChild &)> Func)
```

AST · строки 64–68

```
66 Вызывает Func(Mesh)
67 Вызывает Func(Layout)
```

<a id="sym-531151"></a>

## UE::Mutable::Private::ASTOpMeshApplyLayout::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshApplyLayout.cpp, строка 71 · function

```
void UE::Mutable::Private::ASTOpMeshApplyLayout::Link(FProgram & Program,FLinkerOptions *)
```

AST · строки 71–98

```
74 Если (!LinkedAddress)
76   Объявляет — FOperation::MeshApplyLayoutArgs Args;
77   Вызывает FMemory::Memzero(Args)
79   Если (Mesh)
81     Записывает в Args.Mesh значение Mesh->LinkedAddress
84   Если (Layout)
86     Записывает в Args.Layout значение Layout->LinkedAddress
89   Записывает в Args.Channel значение Channel
91   Операция — ++Program.NumOps
92   Записывает в LinkedAddress значение MakeProgramAddress(GetOpType(), Program.ByteCode.Num())
94   Вызывает AppendCode(Program.ByteCode, GetOpType())
95   Вызывает AppendCode(Program.ByteCode, Args)
```

<a id="sym-531152"></a>

## UE::Mutable::Private::ASTOpMeshApplyLayout::OptimiseSink

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshApplyLayout.cpp, строка 101 · function

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpMeshApplyLayout::OptimiseSink(const FModelOptimizationOptions &,FOptimizeSinkContext &) const
```

AST · строки 101–168

```
103 Объявляет — Ptr<ASTOp> NewOp;
105 Объявляет — Ptr<ASTOp> MeshAt = Mesh.child();
107 Если (!MeshAt)
109   Возвращает nullptr
112 Объявляет — EOpType MeshOpType = MeshAt->GetOpType();
114 Объявляет — bool bLayoutIsConstant = !Layout || Layout->GetOpType() == EOpType::LA_CONSTANT;
116 Выбор ветви — switch (MeshOpType)
118   Ветка EOpType::ME_ADDMETADATA
120     Объявляет — Ptr<ASTOpMeshAddMetadata> New = UE::Mutable::Private::Clone<ASTOpMeshAddMetadata>(MeshAt);
121     Если (New->Source)
123       Объявляет — Ptr<ASTOpMeshApplyLayout> NewApplyPose = UE::Mutable::Private::Clone<ASTOpMeshApplyLayout>(this);
124       Записывает в NewApplyPose->Mesh значение New->Source.child()
125       Записывает в New->Source значение NewApplyPose
128     Записывает в NewOp значение New
129     Выходит из ближайшего цикла или switch — break;
132   Ветка EOpType::ME_SWITCH
134     Если (bLayoutIsConstant)
137       Объявляет — Ptr<ASTOpSwitch> NewSwitch = UE::Mutable::Private::Clone<ASTOpSwitch>(MeshAt);
139       Если (NewSwitch->Default)
141         Объявляет — Ptr<ASTOpMeshApplyLayout> defOp = UE::Mutable::Private::Clone<ASTOpMeshApplyLayout>(this);
142         Записывает в defOp->Mesh значение NewSwitch->Default.child()
143         Записывает в NewSwitch->Default значение defOp
147       Цикл — for (int32 CaseIndex = 0; CaseIndex < NewSwitch->Cases.Num(); ++CaseIndex)
149         Если (NewSwitch->Cases[CaseIndex].Branch)
151           Объявляет — Ptr<ASTOpMeshApplyLayout> bOp = UE::Mutable::Private::Clone<ASTOpMeshApplyLayout>(this);
152           Записывает в bOp->Mesh значение NewSwitch->Cases[CaseIndex].Branch.child()
153           Записывает в NewSwitch->Cases[CaseIndex].Branch значение bOp
157       Записывает в NewOp значение NewSwitch
159     Выходит из ближайшего цикла или switch — break;
163   Ветка default
164     Выходит из ближайшего цикла или switch — break;
167 Возвращает NewOp
```

<a id="sym-531153"></a>

## UE::Mutable::Private::ASTOpMeshApplyLayout::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshApplyLayout.cpp, строка 171 · function

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpMeshApplyLayout::GetSourceDataDescriptor(FGetSourceDataDescriptorContext * Context) const
```

AST · строки 171–179

```
173 Если (Mesh)
175   Возвращает Mesh->GetSourceDataDescriptor(Context)
178 Возвращает {}
```

<a id="sym-531154"></a>

## UE::Mutable::Private::ASTOpMeshApplyLayout::ASTOpMeshApplyLayout

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshApplyLayout.h, строка 26 · prototype

```
UE::Mutable::Private::ASTOpMeshApplyLayout::ASTOpMeshApplyLayout()
```

[Разбор связанной реализации](symbols-0532.md#sym-531145)

<a id="sym-531155"></a>

## UE::Mutable::Private::ASTOpMeshApplyLayout::ASTOpMeshApplyLayout

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshApplyLayout.h, строка 27 · prototype

```
UE::Mutable::Private::ASTOpMeshApplyLayout::ASTOpMeshApplyLayout(const ASTOpMeshApplyLayout &)
```

Явное объявление · строки 27–27

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-531156"></a>

## UE::Mutable::Private::ASTOpMeshApplyLayout::~ASTOpMeshApplyLayout

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshApplyLayout.h, строка 28 · prototype

```
UE::Mutable::Private::ASTOpMeshApplyLayout::~ASTOpMeshApplyLayout()
```

[Разбор связанной реализации](symbols-0532.md#sym-531146)

<a id="sym-531157"></a>

## UE::Mutable::Private::ASTOpMeshApplyLayout::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshApplyLayout.h, строка 31 · function

```
EOpType UE::Mutable::Private::ASTOpMeshApplyLayout::GetOpType() const
```

AST · строки 31–31

```
31 Возвращает EOpType::ME_APPLYLAYOUT
```

<a id="sym-531158"></a>

## UE::Mutable::Private::ASTOpMeshApplyLayout::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshApplyLayout.h, строка 32 · prototype

```
uint32 UE::Mutable::Private::ASTOpMeshApplyLayout::Hash() const
```

[Разбор связанной реализации](symbols-0532.md#sym-531148)

<a id="sym-531159"></a>

## UE::Mutable::Private::ASTOpMeshApplyLayout::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshApplyLayout.h, строка 33 · prototype

```
bool UE::Mutable::Private::ASTOpMeshApplyLayout::IsEqual(const ASTOp &) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531147)

<a id="sym-531160"></a>

## UE::Mutable::Private::ASTOpMeshApplyLayout::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshApplyLayout.h, строка 34 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpMeshApplyLayout::Clone(MapChildFuncRef) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531149)

<a id="sym-531161"></a>

## UE::Mutable::Private::ASTOpMeshApplyLayout::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshApplyLayout.h, строка 35 · prototype

```
void UE::Mutable::Private::ASTOpMeshApplyLayout::ForEachChild(const TFunctionRef<void (ASTChild &)>)
```

[Разбор связанной реализации](symbols-0532.md#sym-531150)

<a id="sym-531162"></a>

## UE::Mutable::Private::ASTOpMeshApplyLayout::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshApplyLayout.h, строка 36 · prototype

```
void UE::Mutable::Private::ASTOpMeshApplyLayout::Link(FProgram &,FLinkerOptions *)
```

[Разбор связанной реализации](symbols-0532.md#sym-531151)

<a id="sym-531163"></a>

## UE::Mutable::Private::ASTOpMeshApplyLayout::OptimiseSink

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshApplyLayout.h, строка 37 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpMeshApplyLayout::OptimiseSink(const FModelOptimizationOptions &,FOptimizeSinkContext &) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531152)

<a id="sym-531164"></a>

## UE::Mutable::Private::ASTOpMeshApplyLayout::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshApplyLayout.h, строка 38 · prototype

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpMeshApplyLayout::GetSourceDataDescriptor(FGetSourceDataDescriptorContext *) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531153)

<a id="sym-531165"></a>

## UE::Mutable::Private::ASTOpMeshApplyPose::ASTOpMeshApplyPose

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshApplyPose.cpp, строка 14 · function

```
UE::Mutable::Private::ASTOpMeshApplyPose::ASTOpMeshApplyPose()
```

AST · строки 14–18

```
15 Инициализирует — : Base(this) , Pose(this)
17 Пустое тело функции.
```

<a id="sym-531166"></a>

## UE::Mutable::Private::ASTOpMeshApplyPose::~ASTOpMeshApplyPose

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshApplyPose.cpp, строка 21 · function

```
UE::Mutable::Private::ASTOpMeshApplyPose::~ASTOpMeshApplyPose()
```

Передаёт управление ASTOp::RemoveChildren без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 21–25

```
24 Вызывает ASTOp::RemoveChildren()
```

<a id="sym-531167"></a>

## UE::Mutable::Private::ASTOpMeshApplyPose::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshApplyPose.cpp, строка 28 · function

```
bool UE::Mutable::Private::ASTOpMeshApplyPose::IsEqual(const ASTOp & OtherUntyped) const
```

AST · строки 28–37

```
30 Если (OtherUntyped.GetOpType()==GetOpType())
32   Объявляет — const ASTOpMeshApplyPose* Other = static_cast<const ASTOpMeshApplyPose*>(&OtherUntyped);
33   Возвращает Base == Other->Base && Pose == Other->Pose
36 Возвращает false
```

<a id="sym-531168"></a>

## UE::Mutable::Private::ASTOpMeshApplyPose::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshApplyPose.cpp, строка 40 · function

```
uint32 UE::Mutable::Private::ASTOpMeshApplyPose::Hash() const
```

AST · строки 40–48

```
42 Объявляет — uint32 Result = GetTypeHash(GetOpType());
44 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Base))
45 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Pose))
47 Возвращает Result
```

<a id="sym-531169"></a>

## UE::Mutable::Private::ASTOpMeshApplyPose::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshApplyPose.cpp, строка 51 · function

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpMeshApplyPose::Clone(MapChildFuncRef MapChild) const
```

AST · строки 51–57

```
53 Объявляет — Ptr<ASTOpMeshApplyPose> New = new ASTOpMeshApplyPose();
54 Записывает в New->Base значение MapChild(Base.child())
55 Записывает в New->Pose значение MapChild(Pose.child())
56 Возвращает New
```

<a id="sym-531170"></a>

## UE::Mutable::Private::ASTOpMeshApplyPose::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshApplyPose.cpp, строка 60 · function

```
void UE::Mutable::Private::ASTOpMeshApplyPose::ForEachChild(const TFunctionRef<void (ASTChild &)> Func)
```

AST · строки 60–64

```
62 Вызывает Func(Base)
63 Вызывает Func(Pose)
```

<a id="sym-531171"></a>

## UE::Mutable::Private::ASTOpMeshApplyPose::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshApplyPose.cpp, строка 67 · function

```
void UE::Mutable::Private::ASTOpMeshApplyPose::Link(FProgram & Program,FLinkerOptions *)
```

AST · строки 67–92

```
70 Если (!LinkedAddress)
72   Объявляет — FOperation::MeshApplyPoseArgs Args;
73   Вызывает FMemory::Memzero(Args)
75   Если (Base)
77     Записывает в Args.base значение Base->LinkedAddress
80   Если (Pose)
82     Записывает в Args.pose значение Pose->LinkedAddress
85   Операция — ++Program.NumOps
86   Записывает в LinkedAddress значение MakeProgramAddress(GetOpType(), Program.ByteCode.Num())
88   Вызывает AppendCode(Program.ByteCode, GetOpType())
89   Вызывает AppendCode(Program.ByteCode, Args)
```

<a id="sym-531172"></a>

## UE::Mutable::Private::ASTOpMeshApplyPose::OptimiseSink

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshApplyPose.cpp, строка 95 · function

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpMeshApplyPose::OptimiseSink(const FModelOptimizationOptions &,FOptimizeSinkContext &) const
```

AST · строки 95–129

```
97 Объявляет — Ptr<ASTOp> NewOp;
99 Объявляет — Ptr<ASTOp> MeshAt = Base.child();
101 Если (!MeshAt)
103   Возвращает nullptr
106 Объявляет — EOpType MeshType = MeshAt->GetOpType();
108 Выбор ветви — switch (MeshType)
110   Ветка EOpType::ME_ADDMETADATA
112     Объявляет — Ptr<ASTOpMeshAddMetadata> New = UE::Mutable::Private::Clone<ASTOpMeshAddMetadata>(MeshAt);
113     Если (New->Source)
115       Объявляет — Ptr<ASTOpMeshApplyPose> NewApplyPose = UE::Mutable::Private::Clone<ASTOpMeshApplyPose>(this);
116       Записывает в NewApplyPose->Base значение New->Source.child()
117       Записывает в New->Source значение NewApplyPose
120     Записывает в NewOp значение New
121     Выходит из ближайшего цикла или switch — break;
124   Ветка default
125     Выходит из ближайшего цикла или switch — break;
128 Возвращает NewOp
```

<a id="sym-531173"></a>

## UE::Mutable::Private::ASTOpMeshApplyPose::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshApplyPose.cpp, строка 131 · function

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpMeshApplyPose::GetSourceDataDescriptor(FGetSourceDataDescriptorContext * Context) const
```

AST · строки 131–139

```
133 Если (Base)
135   Возвращает Base->GetSourceDataDescriptor(Context)
138 Возвращает {}
```

<a id="sym-531174"></a>

## UE::Mutable::Private::ASTOpMeshApplyPose::ASTOpMeshApplyPose

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshApplyPose.h, строка 25 · prototype

```
UE::Mutable::Private::ASTOpMeshApplyPose::ASTOpMeshApplyPose()
```

[Разбор связанной реализации](symbols-0532.md#sym-531165)

<a id="sym-531175"></a>

## UE::Mutable::Private::ASTOpMeshApplyPose::ASTOpMeshApplyPose

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshApplyPose.h, строка 26 · prototype

```
UE::Mutable::Private::ASTOpMeshApplyPose::ASTOpMeshApplyPose(const ASTOpMeshApplyPose &)
```

Явное объявление · строки 26–26

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-531176"></a>

## UE::Mutable::Private::ASTOpMeshApplyPose::~ASTOpMeshApplyPose

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshApplyPose.h, строка 27 · prototype

```
UE::Mutable::Private::ASTOpMeshApplyPose::~ASTOpMeshApplyPose()
```

[Разбор связанной реализации](symbols-0532.md#sym-531166)

<a id="sym-531177"></a>

## UE::Mutable::Private::ASTOpMeshApplyPose::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshApplyPose.h, строка 30 · function

```
EOpType UE::Mutable::Private::ASTOpMeshApplyPose::GetOpType() const
```

AST · строки 30–30

```
30 Возвращает EOpType::ME_APPLYPOSE
```

<a id="sym-531178"></a>

## UE::Mutable::Private::ASTOpMeshApplyPose::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshApplyPose.h, строка 31 · prototype

```
uint32 UE::Mutable::Private::ASTOpMeshApplyPose::Hash() const
```

[Разбор связанной реализации](symbols-0532.md#sym-531168)

<a id="sym-531179"></a>

## UE::Mutable::Private::ASTOpMeshApplyPose::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshApplyPose.h, строка 32 · prototype

```
bool UE::Mutable::Private::ASTOpMeshApplyPose::IsEqual(const ASTOp &) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531167)

<a id="sym-531180"></a>

## UE::Mutable::Private::ASTOpMeshApplyPose::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshApplyPose.h, строка 33 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpMeshApplyPose::Clone(MapChildFuncRef) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531169)

<a id="sym-531181"></a>

## UE::Mutable::Private::ASTOpMeshApplyPose::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshApplyPose.h, строка 34 · prototype

```
void UE::Mutable::Private::ASTOpMeshApplyPose::ForEachChild(const TFunctionRef<void (ASTChild &)>)
```

[Разбор связанной реализации](symbols-0532.md#sym-531170)

<a id="sym-531182"></a>

## UE::Mutable::Private::ASTOpMeshApplyPose::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshApplyPose.h, строка 35 · prototype

```
void UE::Mutable::Private::ASTOpMeshApplyPose::Link(FProgram &,FLinkerOptions *)
```

[Разбор связанной реализации](symbols-0532.md#sym-531171)

<a id="sym-531183"></a>

## UE::Mutable::Private::ASTOpMeshApplyPose::OptimiseSink

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshApplyPose.h, строка 36 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpMeshApplyPose::OptimiseSink(const FModelOptimizationOptions &,FOptimizeSinkContext &) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531172)

<a id="sym-531184"></a>

## UE::Mutable::Private::ASTOpMeshApplyPose::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshApplyPose.h, строка 37 · prototype

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpMeshApplyPose::GetSourceDataDescriptor(FGetSourceDataDescriptorContext *) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531173)

<a id="sym-531185"></a>

## UE::Mutable::Private::ASTOpMeshApplyShape::ASTOpMeshApplyShape

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshApplyShape.cpp, строка 15 · function

```
UE::Mutable::Private::ASTOpMeshApplyShape::ASTOpMeshApplyShape()
```

AST · строки 15–24

```
16 Инициализирует — : Mesh(this) , Shape(this) , bRecomputeNormals(false) , bReshapeSkeleton(false) , bReshapePhysicsVolumes(false) , bReshapeVertices(true) , bApplyLaplacian(false)
23 Пустое тело функции.
```

<a id="sym-531186"></a>

## UE::Mutable::Private::ASTOpMeshApplyShape::~ASTOpMeshApplyShape

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshApplyShape.cpp, строка 27 · function

```
UE::Mutable::Private::ASTOpMeshApplyShape::~ASTOpMeshApplyShape()
```

Передаёт управление ASTOp::RemoveChildren без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 27–31

```
30 Вызывает ASTOp::RemoveChildren()
```

<a id="sym-531187"></a>

## UE::Mutable::Private::ASTOpMeshApplyShape::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshApplyShape.cpp, строка 34 · function

```
bool UE::Mutable::Private::ASTOpMeshApplyShape::IsEqual(const ASTOp & OtherUntyped) const
```

AST · строки 34–50

```
36 Если (OtherUntyped.GetOpType()==GetOpType())
38   Объявляет — const ASTOpMeshApplyShape* Other = static_cast<const ASTOpMeshApplyShape*>(&OtherUntyped);
40   Объявляет — const bool bSameFlags = bRecomputeNormals == Other->bRecomputeNormals && bReshapePhysicsVolumes == Other->bReshapePhysicsVolumes && bReshapeSkeleton == Other->bReshapeSkeleton && bReshapeVertices == Other->bReshapeVertices && bApplyLaplacian == Other->bApplyLaplacian;
47   Возвращает Mesh == Other->Mesh && Shape == Other->Shape && bSameFlags
49 Возвращает false
```

<a id="sym-531188"></a>

## UE::Mutable::Private::ASTOpMeshApplyShape::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshApplyShape.cpp, строка 53 · function

```
uint32 UE::Mutable::Private::ASTOpMeshApplyShape::Hash() const
```

AST · строки 53–66

```
55 Объявляет — uint32 Result = GetTypeHash(GetOpType());
57 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Mesh))
58 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Shape))
59 Записывает в Result значение HashCombineFast(Result, GetTypeHash(bRecomputeNormals))
60 Записывает в Result значение HashCombineFast(Result, GetTypeHash(bReshapeSkeleton))
61 Записывает в Result значение HashCombineFast(Result, GetTypeHash(bReshapePhysicsVolumes))
62 Записывает в Result значение HashCombineFast(Result, GetTypeHash(bReshapeVertices))
63 Записывает в Result значение HashCombineFast(Result, GetTypeHash(bApplyLaplacian))
65 Возвращает Result
```

<a id="sym-531189"></a>

## UE::Mutable::Private::ASTOpMeshApplyShape::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshApplyShape.cpp, строка 69 · function

```
UE::Mutable::Private::Ptr<ASTOp> UE::Mutable::Private::ASTOpMeshApplyShape::Clone(MapChildFuncRef MapChild) const
```

AST · строки 69–80

```
71 Объявляет — Ptr<ASTOpMeshApplyShape> NewOp = new ASTOpMeshApplyShape();
72 Записывает в NewOp->Mesh значение MapChild(Mesh.child())
73 Записывает в NewOp->Shape значение MapChild(Shape.child())
74 Записывает в NewOp->bRecomputeNormals значение bRecomputeNormals
75 Записывает в NewOp->bReshapeSkeleton значение bReshapeSkeleton
76 Записывает в NewOp->bReshapePhysicsVolumes значение bReshapePhysicsVolumes
77 Записывает в NewOp->bReshapeVertices значение bReshapeVertices
78 Записывает в NewOp->bApplyLaplacian значение bApplyLaplacian
79 Возвращает NewOp
```

<a id="sym-531190"></a>

## UE::Mutable::Private::ASTOpMeshApplyShape::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshApplyShape.cpp, строка 83 · function

```
void UE::Mutable::Private::ASTOpMeshApplyShape::ForEachChild(const TFunctionRef<void (ASTChild &)> Func)
```

AST · строки 83–87

```
85 Вызывает Func(Mesh)
86 Вызывает Func(Shape)
```

<a id="sym-531191"></a>

## UE::Mutable::Private::ASTOpMeshApplyShape::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshApplyShape.cpp, строка 90 · function

```
void UE::Mutable::Private::ASTOpMeshApplyShape::Link(FProgram & Program,FLinkerOptions *)
```

AST · строки 90–118

```
93 Если (!LinkedAddress)
95   Объявляет — FOperation::MeshApplyShapeArgs Args;
96   Вызывает FMemory::Memzero(Args)
98   Объявляет — constexpr EMeshBindShapeFlags NoFlags = EMeshBindShapeFlags::None;
99   Объявляет — EMeshBindShapeFlags BindFlags = NoFlags;
100   Вызывает EnumAddFlags(BindFlags, bRecomputeNormals ? EMeshBindShapeFlags::RecomputeNormals : NoFlags)
101   Вызывает EnumAddFlags(BindFlags, bReshapeSkeleton ? EMeshBindShapeFlags::ReshapeSkeleton : NoFlags)
102   Вызывает EnumAddFlags(BindFlags, bReshapePhysicsVolumes ? EMeshBindShapeFlags::ReshapePhysicsVolumes : NoFlags)
103   Вызывает EnumAddFlags(BindFlags, bReshapeVertices ? EMeshBindShapeFlags::ReshapeVertices : NoFlags)
104   Вызывает EnumAddFlags(BindFlags, bApplyLaplacian ? EMeshBindShapeFlags::ApplyLaplacian : NoFlags)
106   Записывает в Args.flags значение static_cast<uint32>(BindFlags)
108   Записывает в Args.mesh значение Mesh ? Mesh->LinkedAddress : 0
109   Записывает в Args.shape значение Shape ? Shape->LinkedAddress : 0
111   Операция — ++Program.NumOps
112   Записывает в LinkedAddress значение MakeProgramAddress(GetOpType(), Program.ByteCode.Num())
114   Вызывает AppendCode(Program.ByteCode, GetOpType())
115   Вызывает AppendCode(Program.ByteCode, Args)
```

<a id="sym-531192"></a>

## UE::Mutable::Private::ASTOpMeshApplyShape::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshApplyShape.cpp, строка 121 · function

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpMeshApplyShape::GetSourceDataDescriptor(FGetSourceDataDescriptorContext * Context) const
```

AST · строки 121–129

```
123 Если (Mesh)
125   Возвращает Mesh->GetSourceDataDescriptor(Context)
128 Возвращает {}
```

<a id="sym-531193"></a>

## UE::Mutable::Private::ASTOpMeshApplyShape::ASTOpMeshApplyShape

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshApplyShape.h, строка 32 · prototype

```
UE::Mutable::Private::ASTOpMeshApplyShape::ASTOpMeshApplyShape()
```

[Разбор связанной реализации](symbols-0532.md#sym-531185)

<a id="sym-531194"></a>

## UE::Mutable::Private::ASTOpMeshApplyShape::ASTOpMeshApplyShape

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshApplyShape.h, строка 33 · prototype

```
UE::Mutable::Private::ASTOpMeshApplyShape::ASTOpMeshApplyShape(const ASTOpMeshApplyShape &)
```

Явное объявление · строки 33–33

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-531195"></a>

## UE::Mutable::Private::ASTOpMeshApplyShape::~ASTOpMeshApplyShape

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshApplyShape.h, строка 34 · prototype

```
UE::Mutable::Private::ASTOpMeshApplyShape::~ASTOpMeshApplyShape()
```

[Разбор связанной реализации](symbols-0532.md#sym-531186)

<a id="sym-531196"></a>

## UE::Mutable::Private::ASTOpMeshApplyShape::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshApplyShape.h, строка 36 · function

```
EOpType UE::Mutable::Private::ASTOpMeshApplyShape::GetOpType() const
```

AST · строки 36–36

```
36 Возвращает EOpType::ME_APPLYSHAPE
```

<a id="sym-531197"></a>

## UE::Mutable::Private::ASTOpMeshApplyShape::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshApplyShape.h, строка 37 · prototype

```
uint32 UE::Mutable::Private::ASTOpMeshApplyShape::Hash() const
```

[Разбор связанной реализации](symbols-0532.md#sym-531188)

<a id="sym-531198"></a>

## UE::Mutable::Private::ASTOpMeshApplyShape::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshApplyShape.h, строка 38 · prototype

```
bool UE::Mutable::Private::ASTOpMeshApplyShape::IsEqual(const ASTOp & otherUntyped) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531187)

<a id="sym-531199"></a>

## UE::Mutable::Private::ASTOpMeshApplyShape::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshApplyShape.h, строка 39 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpMeshApplyShape::Clone(MapChildFuncRef mapChild) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531189)

<a id="sym-531200"></a>

## UE::Mutable::Private::ASTOpMeshApplyShape::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshApplyShape.h, строка 40 · prototype

```
void UE::Mutable::Private::ASTOpMeshApplyShape::ForEachChild(const TFunctionRef<void (ASTChild &)>)
```

[Разбор связанной реализации](symbols-0532.md#sym-531190)

<a id="sym-531201"></a>

## UE::Mutable::Private::ASTOpMeshApplyShape::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshApplyShape.h, строка 41 · prototype

```
void UE::Mutable::Private::ASTOpMeshApplyShape::Link(FProgram & program,FLinkerOptions * Options)
```

[Разбор связанной реализации](symbols-0532.md#sym-531191)

<a id="sym-531202"></a>

## UE::Mutable::Private::ASTOpMeshApplyShape::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshApplyShape.h, строка 42 · prototype

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpMeshApplyShape::GetSourceDataDescriptor(FGetSourceDataDescriptorContext *) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531192)

<a id="sym-531203"></a>

## UE::Mutable::Private::ASTOpMeshBindShape::ASTOpMeshBindShape

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshBindShape.cpp, строка 19 · function

```
UE::Mutable::Private::ASTOpMeshBindShape::ASTOpMeshBindShape()
```

AST · строки 19–28

```
20 Инициализирует — : Mesh(this) , Shape(this) , bRecomputeNormals(false) , bReshapeSkeleton(false) , bReshapePhysicsVolumes(false) , bReshapeVertices(false) , bApplyLaplacian(false)
27 Пустое тело функции.
```

<a id="sym-531204"></a>

## UE::Mutable::Private::ASTOpMeshBindShape::~ASTOpMeshBindShape

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshBindShape.cpp, строка 31 · function

```
UE::Mutable::Private::ASTOpMeshBindShape::~ASTOpMeshBindShape()
```

Передаёт управление ASTOp::RemoveChildren без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 31–35

```
34 Вызывает ASTOp::RemoveChildren()
```

<a id="sym-531205"></a>

## UE::Mutable::Private::ASTOpMeshBindShape::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshBindShape.cpp, строка 38 · function

```
bool UE::Mutable::Private::ASTOpMeshBindShape::IsEqual(const ASTOp & OtherUntyped) const
```

AST · строки 38–66

```
40 Если (OtherUntyped.GetOpType()==GetOpType())
42   Объявляет — const ASTOpMeshBindShape* Other = static_cast<const ASTOpMeshBindShape*>(&OtherUntyped);
44   Объявляет — const bool bSameFlags = bRecomputeNormals == Other->bRecomputeNormals && bReshapeSkeleton == Other->bReshapeSkeleton && bReshapePhysicsVolumes == Other->bReshapePhysicsVolumes && bReshapeVertices == Other->bReshapeVertices && bApplyLaplacian == Other->bApplyLaplacian && bReshapeSkeletonInvertSelection == Other->bReshapeSkeletonInvertSelection && bReshapePhysicsVolumesInvertSelection == Other->bReshapePhysicsVolumesInvertSelection;
53   Возвращает bSameFlags && Mesh == Other->Mesh && Shape == Other->Shape && BonesToDeform == Other->BonesToDeform && PhysicsToDeform == Other->PhysicsToDeform && BindingMethod == Other->BindingMethod && RChannelUsage == Other->RChannelUsage && GChannelUsage == Other->GChannelUsage && BChannelUsage == Other->BChannelUsage && AChannelUsage == Other->AChannelUsage
65 Возвращает false
```

<a id="sym-531206"></a>

## UE::Mutable::Private::ASTOpMeshBindShape::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshBindShape.cpp, строка 69 · function

```
uint32 UE::Mutable::Private::ASTOpMeshBindShape::Hash() const
```

AST · строки 69–99

```
71 Объявляет — uint32 Result = GetTypeHash(GetOpType());
73 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Mesh))
74 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Shape))
75 Записывает в Result значение HashCombineFast(Result, GetTypeHash(bRecomputeNormals))
76 Записывает в Result значение HashCombineFast(Result, GetTypeHash(bReshapeSkeleton))
77 Записывает в Result значение HashCombineFast(Result, GetTypeHash(bReshapePhysicsVolumes))
78 Записывает в Result значение HashCombineFast(Result, GetTypeHash(bReshapeVertices))
79 Записывает в Result значение HashCombineFast(Result, GetTypeHash(bApplyLaplacian))
80 Записывает в Result значение HashCombineFast(Result, GetTypeHash(bReshapeSkeletonInvertSelection))
81 Записывает в Result значение HashCombineFast(Result, GetTypeHash(bReshapePhysicsVolumesInvertSelection))
82 Записывает в Result значение HashCombineFast(Result, GetTypeHash(BindingMethod))
83 Записывает в Result значение HashCombineFast(Result, GetTypeHash(RChannelUsage))
84 Записывает в Result значение HashCombineFast(Result, GetTypeHash(GChannelUsage))
85 Записывает в Result значение HashCombineFast(Result, GetTypeHash(BChannelUsage))
86 Записывает в Result значение HashCombineFast(Result, GetTypeHash(AChannelUsage))
88 Перебор — for (FName Bone : BonesToDeform)
90   Записывает в Result значение HashCombineFast(Result, GetTypeHash(Bone))
93 Перебор — for (FName PhysicsBone : PhysicsToDeform)
95   Записывает в Result значение HashCombineFast(Result, GetTypeHash(PhysicsBone))
98 Возвращает Result
```

<a id="sym-531207"></a>

## UE::Mutable::Private::ASTOpMeshBindShape::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshBindShape.cpp, строка 102 · function

```
UE::Mutable::Private::Ptr<ASTOp> UE::Mutable::Private::ASTOpMeshBindShape::Clone(MapChildFuncRef mapChild) const
```

AST · строки 102–124

```
104 Объявляет — Ptr<ASTOpMeshBindShape> NewOp = new ASTOpMeshBindShape();
105 Записывает в NewOp->Mesh значение mapChild(Mesh.child())
106 Записывает в NewOp->Shape значение mapChild(Shape.child())
107 Записывает в NewOp->bRecomputeNormals значение bRecomputeNormals
108 Записывает в NewOp->bReshapeSkeleton значение bReshapeSkeleton
109 Записывает в NewOp->bReshapePhysicsVolumes значение bReshapePhysicsVolumes
110 Записывает в NewOp->bReshapeVertices значение bReshapeVertices
111 Записывает в NewOp->bApplyLaplacian значение bApplyLaplacian
112 Записывает в NewOp->bReshapeSkeletonInvertSelection значение bReshapeSkeletonInvertSelection
113 Записывает в NewOp->bReshapePhysicsVolumesInvertSelection значение bReshapePhysicsVolumesInvertSelection
114 Записывает в NewOp->BonesToDeform значение BonesToDeform
115 Записывает в NewOp->PhysicsToDeform значение PhysicsToDeform
116 Записывает в NewOp->BindingMethod значение BindingMethod
118 Записывает в NewOp->RChannelUsage значение RChannelUsage
119 Записывает в NewOp->GChannelUsage значение GChannelUsage
120 Записывает в NewOp->BChannelUsage значение BChannelUsage
121 Записывает в NewOp->AChannelUsage значение AChannelUsage
123 Возвращает NewOp
```

<a id="sym-531208"></a>

## UE::Mutable::Private::ASTOpMeshBindShape::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshBindShape.cpp, строка 127 · function

```
void UE::Mutable::Private::ASTOpMeshBindShape::ForEachChild(const TFunctionRef<void (ASTChild &)> Func)
```

AST · строки 127–131

```
129 Вызывает Func(Mesh)
130 Вызывает Func(Shape)
```

<a id="sym-531209"></a>

## UE::Mutable::Private::ASTOpMeshBindShape::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshBindShape.cpp, строка 134 · function

```
void UE::Mutable::Private::ASTOpMeshBindShape::Link(FProgram & Program,FLinkerOptions *)
```

AST · строки 134–206

```
137 Если (!LinkedAddress)
139   Объявляет — FOperation::MeshBindShapeArgs Args;
140   Вызывает FMemory::Memzero(Args)
142   Объявляет — constexpr EMeshBindShapeFlags NoFlags = EMeshBindShapeFlags::None;
143   Объявляет — EMeshBindShapeFlags BindFlags = NoFlags;
144   Вызывает EnumAddFlags(BindFlags, bRecomputeNormals ? EMeshBindShapeFlags::RecomputeNormals : NoFlags)
145   Вызывает EnumAddFlags(BindFlags, bReshapeSkeleton ? EMeshBindShapeFlags::ReshapeSkeleton : NoFlags)
146   Вызывает EnumAddFlags(BindFlags, bReshapePhysicsVolumes ? EMeshBindShapeFlags::ReshapePhysicsVolumes : NoFlags)
147   Вызывает EnumAddFlags(BindFlags, bReshapeVertices ? EMeshBindShapeFlags::ReshapeVertices : NoFlags)
148   Вызывает EnumAddFlags(BindFlags, bApplyLaplacian ? EMeshBindShapeFlags::ApplyLaplacian : NoFlags)
149   Вызывает EnumAddFlags(BindFlags, bReshapeSkeletonInvertSelection ? EMeshBindShapeFlags::ReshapeSkeletonInvertSelection : NoFlags)
150   Вызывает EnumAddFlags(BindFlags, bReshapePhysicsVolumesInvertSelection ? EMeshBindShapeFlags::ReshapePhysicsVolumesInvertSelection : NoFlags)
153   Объявляет — auto ConvertColorUsage = [](EVertexColorUsage Usage) { switch (Usage) { case EVertexColorUsage::None: return EMeshBindColorChannelUsage::None; case EVertexColorUsage::ReshapeClusterId: return EMeshBindColorChannelUsage::ClusterId; case EVertexColorUsage::ReshapeMaskWeight: return EMeshBindColorChannelUsage::MaskWeight; default: check(false); return EMeshBindColorChannelUsage::None; }; };
164   Объявляет — const FMeshBindColorChannelUsages ColorUsages = { ConvertColorUsage(RChannelUsage), ConvertColorUsage(GChannelUsage), ConvertColorUsage(BChannelUsage), ConvertColorUsage(AChannelUsage) };
170   Вызывает FMemory::Memcpy(&Args.ColorUsage, &ColorUsages, sizeof(Args.ColorUsage))
171   Операция — static_assert(sizeof(Args.ColorUsage) == sizeof(ColorUsages));
174   Записывает в Args.flags значение static_cast<uint32>(BindFlags)
176   Записывает в Args.bindingMethod значение BindingMethod
178   Если (Mesh)
180     Записывает в Args.mesh значение Mesh->LinkedAddress
183   Если (Shape)
185     Записывает в Args.shape значение Shape->LinkedAddress
188   Операция — ++Program.NumOps
189   Записывает в LinkedAddress значение MakeProgramAddress(GetOpType(), Program.ByteCode.Num())
191   Вызывает AppendCode(Program.ByteCode, GetOpType())
192   Вызывает AppendCode(Program.ByteCode, Args)
194   Вызывает AppendCode(Program.ByteCode, (int32)BonesToDeform.Num())
195   Перебор — for (FName Bone : BonesToDeform)
197     Вызывает AppendCode(Program.ByteCode, Program.AddConstant(Bone))
200   Вызывает AppendCode(Program.ByteCode, (int32)PhysicsToDeform.Num())
201   Перебор — for (FName PhysicsBone : PhysicsToDeform)
203     Вызывает AppendCode(Program.ByteCode, Program.AddConstant(PhysicsBone))
```

<a id="sym-531210"></a>

## UE::Mutable::Private::ASTOpMeshBindShape::Link::__anone99163db0102

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshBindShape.cpp, строка 154 · function

```
UE::Mutable::Private::ASTOpMeshBindShape::Link::__anone99163db0102(EVertexColorUsage Usage)
```

Лямбда AST · строки 154–162

```
153 Захват лямбды — []
155 Выбор ветви — switch (Usage)
157   Ветка EVertexColorUsage::None
157     Возвращает EMeshBindColorChannelUsage::None
158   Ветка EVertexColorUsage::ReshapeClusterId
158     Возвращает EMeshBindColorChannelUsage::ClusterId
159   Ветка EVertexColorUsage::ReshapeMaskWeight
159     Возвращает EMeshBindColorChannelUsage::MaskWeight
160   Ветка default
160     Вызывает check(false)
160     Возвращает EMeshBindColorChannelUsage::None
161 Операция — ;
```

<a id="sym-531211"></a>

## UE::Mutable::Private::ASTOpMeshBindShape::OptimiseSink

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshBindShape.cpp, строка 210 · function

```
UE::Mutable::Private::Ptr<ASTOp> UE::Mutable::Private::ASTOpMeshBindShape::OptimiseSink(const FModelOptimizationOptions &,FOptimizeSinkContext &) const
```

AST · строки 210–494

```
212 Объявляет — Ptr<ASTOp> NewOp;
214 Объявляет — Ptr<ASTOp> MeshAt = Mesh.child();
215 Если (!MeshAt)
217   Возвращает nullptr
220 Объявляет — Ptr<ASTOp> ShapeAt = Shape.child();
221 Если (!ShapeAt)
223   Возвращает nullptr
226 Объявляет — EOpType MeshType = MeshAt->GetOpType();
227 Объявляет — EOpType ShapeType = ShapeAt->GetOpType();
230 Если (MeshType == ShapeType)
232   Выбор ветви — switch (MeshType)
235     Ветка EOpType::ME_SWITCH
238       Объявляет — const ASTOpSwitch* MeshSwitch = static_cast<const ASTOpSwitch*>(MeshAt.get());
239       Объявляет — const ASTOpSwitch* ShapeSwitch = static_cast<const ASTOpSwitch*>(ShapeAt.get());
240       Объявляет — bool bIsSimilarSwitch = MeshSwitch->IsCompatibleWith(ShapeSwitch);
241       Если (!bIsSimilarSwitch)
243         Выходит из ближайшего цикла или switch — break;
247       Объявляет — Ptr<ASTOpSwitch> NewSwitch = UE::Mutable::Private::Clone<ASTOpSwitch>(MeshAt);
249       Если (NewSwitch->Default)
251         Объявляет — Ptr<ASTOpMeshBindShape> NewBind = UE::Mutable::Private::Clone<ASTOpMeshBindShape>(this);
252         Записывает в NewBind->Mesh значение MeshSwitch->Default.child()
253         Записывает в NewBind->Shape значение ShapeSwitch->Default.child()
254         Записывает в NewSwitch->Default значение NewBind
257       Цикл — for (int32 v = 0; v < NewSwitch->Cases.Num(); ++v)
259         Если (NewSwitch->Cases[v].Branch)
261           Объявляет — Ptr<ASTOpMeshBindShape> NewBind = UE::Mutable::Private::Clone<ASTOpMeshBindShape>(this);
262           Записывает в NewBind->Mesh значение MeshSwitch->Cases[v].Branch.child()
263           Записывает в NewBind->Shape значение ShapeSwitch->FindBranch(MeshSwitch->Cases[v].Condition)
264           Записывает в NewSwitch->Cases[v].Branch значение NewBind
268       Записывает в NewOp значение NewSwitch
269       Выходит из ближайшего цикла или switch — break;
273     Ветка EOpType::ME_CONDITIONAL
275       Объявляет — const ASTOpConditional* MeshConditional = static_cast<const ASTOpConditional*>(MeshAt.get());
276       Объявляет — const ASTOpConditional* ShapeConditional = static_cast<const ASTOpConditional*>(ShapeAt.get());
277       Объявляет — bool bIsSimilar = MeshConditional->condition == ShapeConditional->condition;
278       Если (!bIsSimilar)
280         Выходит из ближайшего цикла или switch — break;
283       Объявляет — Ptr<ASTOpConditional> NewConditional = UE::Mutable::Private::Clone<ASTOpConditional>(MeshAt);
285       Если (NewConditional->yes)
287         Объявляет — Ptr<ASTOpMeshBindShape> NewBind = UE::Mutable::Private::Clone<ASTOpMeshBindShape>(this);
288         Записывает в NewBind->Mesh значение MeshConditional->yes.child()
289         Записывает в NewBind->Shape значение ShapeConditional->yes.child()
290         Записывает в NewConditional->yes значение NewBind
293       Если (NewConditional->no)
295         Объявляет — Ptr<ASTOpMeshBindShape> NewBind = UE::Mutable::Private::Clone<ASTOpMeshBindShape>(this);
296         Записывает в NewBind->Mesh значение MeshConditional->no.child()
297         Записывает в NewBind->Shape значение ShapeConditional->no.child()
298         Записывает в NewConditional->no значение NewBind
301       Записывает в NewOp значение NewConditional
302       Выходит из ближайшего цикла или switch — break;
306     Ветка default
307       Выходит из ближайшего цикла или switch — break;
314 Если (!NewOp)
317   Выбор ветви — switch (MeshType)
320     Ветка EOpType::ME_SWITCH
323       Объявляет — Ptr<ASTOpSwitch> NewSwitch = UE::Mutable::Private::Clone<ASTOpSwitch>(MeshAt);
325       Если (NewSwitch->Default)
327         Объявляет — Ptr<ASTOpMeshBindShape> NewBind = UE::Mutable::Private::Clone<ASTOpMeshBindShape>(this);
328         Записывает в NewBind->Mesh значение NewSwitch->Default.child()
329         Записывает в NewSwitch->Default значение NewBind
332       Цикл — for (int32 v = 0; v < NewSwitch->Cases.Num(); ++v)
334         Если (NewSwitch->Cases[v].Branch)
336           Объявляет — Ptr<ASTOpMeshBindShape> NewBind = UE::Mutable::Private::Clone<ASTOpMeshBindShape>(this);
337           Записывает в NewBind->Mesh значение NewSwitch->Cases[v].Branch.child()
338           Записывает в NewSwitch->Cases[v].Branch значение NewBind
342       Записывает в NewOp значение NewSwitch
343       Выходит из ближайшего цикла или switch — break;
346     Ветка EOpType::ME_CONDITIONAL
349       Объявляет — Ptr<ASTOpConditional> NewConditional = UE::Mutable::Private::Clone<ASTOpConditional>(MeshAt);
351       Если (NewConditional->yes)
353         Объявляет — Ptr<ASTOpMeshBindShape> NewBind = UE::Mutable::Private::Clone<ASTOpMeshBindShape>(this);
354         Записывает в NewBind->Mesh значение NewConditional->yes.child()
355         Записывает в NewConditional->yes значение NewBind
358       Если (NewConditional->no)
360         Объявляет — Ptr<ASTOpMeshBindShape> NewBind = UE::Mutable::Private::Clone<ASTOpMeshBindShape>(this);
361         Записывает в NewBind->Mesh значение NewConditional->no.child()
362         Записывает в NewConditional->no значение NewBind
365       Записывает в NewOp значение NewConditional
366       Выходит из ближайшего цикла или switch — break;
369     Ветка EOpType::ME_REMOVEMASK
374       Объявляет — Ptr<ASTOpMeshRemoveMask> NewRemove = UE::Mutable::Private::Clone<ASTOpMeshRemoveMask>(MeshAt);
375       Если (NewRemove->source)
377         Объявляет — Ptr<ASTOpMeshBindShape> NewBind = UE::Mutable::Private::Clone<ASTOpMeshBindShape>(this);
378         Записывает в NewBind->Mesh значение NewRemove->source.child()
379         Записывает в NewRemove->source значение NewBind
382       Записывает в NewOp значение NewRemove
383       Выходит из ближайшего цикла или switch — break;
386     Ветка EOpType::ME_ADDMETADATA
388       Объявляет — Ptr<ASTOpMeshAddMetadata> New = UE::Mutable::Private::Clone<ASTOpMeshAddMetadata>(MeshAt);
389       Если (New->Source)
391         Объявляет — Ptr<ASTOpMeshBindShape> NewBind = UE::Mutable::Private::Clone<ASTOpMeshBindShape>(this);
392         Записывает в NewBind->Mesh значение New->Source.child()
393         Записывает в New->Source значение NewBind
396       Записывает в NewOp значение New
397       Выходит из ближайшего цикла или switch — break;
400     Ветка EOpType::ME_PREPARELAYOUT
402       Объявляет — Ptr<ASTOpMeshPrepareLayout> New = UE::Mutable::Private::Clone<ASTOpMeshPrepareLayout>(MeshAt);
403       Если (New->Mesh)
405         Объявляет — Ptr<ASTOpMeshBindShape> NewBind = UE::Mutable::Private::Clone<ASTOpMeshBindShape>(this);
406         Записывает в NewBind->Mesh значение New->Mesh.child()
407         Записывает в New->Mesh значение NewBind
410       Записывает в NewOp значение New
411       Выходит из ближайшего цикла или switch — break;
414     Ветка default
415       Выходит из ближайшего цикла или switch — break;
421 Если (!NewOp)
424   Выбор ветви — switch (ShapeType)
427     Ветка EOpType::ME_SWITCH
430       Объявляет — Ptr<ASTOpSwitch> NewSwitch = UE::Mutable::Private::Clone<ASTOpSwitch>(ShapeAt);
432       Если (NewSwitch->Default)
434         Объявляет — Ptr<ASTOpMeshBindShape> NewBind = UE::Mutable::Private::Clone<ASTOpMeshBindShape>(this);
435         Записывает в NewBind->Shape значение NewSwitch->Default.child()
436         Записывает в NewSwitch->Default значение NewBind
439       Цикл — for (int32 v = 0; v < NewSwitch->Cases.Num(); ++v)
441         Если (NewSwitch->Cases[v].Branch)
443           Объявляет — Ptr<ASTOpMeshBindShape> NewBind = UE::Mutable::Private::Clone<ASTOpMeshBindShape>(this);
444           Записывает в NewBind->Shape значение NewSwitch->Cases[v].Branch.child()
445           Записывает в NewSwitch->Cases[v].Branch значение NewBind
449       Записывает в NewOp значение NewSwitch
450       Выходит из ближайшего цикла или switch — break;
453     Ветка EOpType::ME_CONDITIONAL
456       Объявляет — Ptr<ASTOpConditional> NewConditional = UE::Mutable::Private::Clone<ASTOpConditional>(ShapeAt);
458       Если (NewConditional->yes)
460         Объявляет — Ptr<ASTOpMeshBindShape> NewBind = UE::Mutable::Private::Clone<ASTOpMeshBindShape>(this);
461         Записывает в NewBind->Shape значение NewConditional->yes.child()
462         Записывает в NewConditional->yes значение NewBind
465       Если (NewConditional->no)
467         Объявляет — Ptr<ASTOpMeshBindShape> NewBind = UE::Mutable::Private::Clone<ASTOpMeshBindShape>(this);
468         Записывает в NewBind->Shape значение NewConditional->no.child()
469         Записывает в NewConditional->no значение NewBind
472       Записывает в NewOp значение NewConditional
473       Выходит из ближайшего цикла или switch — break;
476     Ветка EOpType::ME_ADDMETADATA
479       Объявляет — Ptr<ASTOpMeshBindShape> NewBind = UE::Mutable::Private::Clone<ASTOpMeshBindShape>(this);
480       Объявляет — const ASTOpMeshAddMetadata* New = static_cast<const ASTOpMeshAddMetadata*>(ShapeAt.get());
481       Записывает в NewBind->Shape значение New->Source.child()
482       Записывает в NewOp значение NewBind
483       Выходит из ближайшего цикла или switch — break;
486     Ветка default
487       Выходит из ближайшего цикла или switch — break;
493 Возвращает NewOp
```

<a id="sym-531212"></a>

## UE::Mutable::Private::ASTOpMeshBindShape::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshBindShape.cpp, строка 497 · function

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpMeshBindShape::GetSourceDataDescriptor(FGetSourceDataDescriptorContext * Context) const
```

AST · строки 497–505

```
499 Если (Mesh)
501   Возвращает Mesh->GetSourceDataDescriptor(Context)
504 Возвращает {}
```

<a id="sym-531213"></a>

## UE::Mutable::Private::ASTOpMeshBindShape::ASTOpMeshBindShape

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshBindShape.h, строка 42 · prototype

```
UE::Mutable::Private::ASTOpMeshBindShape::ASTOpMeshBindShape()
```

[Разбор связанной реализации](symbols-0532.md#sym-531203)

<a id="sym-531214"></a>

## UE::Mutable::Private::ASTOpMeshBindShape::ASTOpMeshBindShape

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshBindShape.h, строка 43 · prototype

```
UE::Mutable::Private::ASTOpMeshBindShape::ASTOpMeshBindShape(const ASTOpMeshBindShape &)
```

Явное объявление · строки 43–43

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-531215"></a>

## UE::Mutable::Private::ASTOpMeshBindShape::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshBindShape.h, строка 46 · function

```
EOpType UE::Mutable::Private::ASTOpMeshBindShape::GetOpType() const
```

AST · строки 46–46

```
46 Возвращает EOpType::ME_BINDSHAPE
```

<a id="sym-531216"></a>

## UE::Mutable::Private::ASTOpMeshBindShape::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshBindShape.h, строка 47 · prototype

```
uint32 UE::Mutable::Private::ASTOpMeshBindShape::Hash() const
```

[Разбор связанной реализации](symbols-0532.md#sym-531206)

<a id="sym-531217"></a>

## UE::Mutable::Private::ASTOpMeshBindShape::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshBindShape.h, строка 48 · prototype

```
bool UE::Mutable::Private::ASTOpMeshBindShape::IsEqual(const ASTOp & otherUntyped) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531205)

<a id="sym-531218"></a>

## UE::Mutable::Private::ASTOpMeshBindShape::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshBindShape.h, строка 49 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpMeshBindShape::Clone(MapChildFuncRef mapChild) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531207)

<a id="sym-531219"></a>

## UE::Mutable::Private::ASTOpMeshBindShape::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshBindShape.h, строка 50 · prototype

```
void UE::Mutable::Private::ASTOpMeshBindShape::ForEachChild(const TFunctionRef<void (ASTChild &)>)
```

[Разбор связанной реализации](symbols-0532.md#sym-531208)

<a id="sym-531220"></a>

## UE::Mutable::Private::ASTOpMeshBindShape::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshBindShape.h, строка 51 · prototype

```
void UE::Mutable::Private::ASTOpMeshBindShape::Link(FProgram & program,FLinkerOptions * Options)
```

[Разбор связанной реализации](symbols-0532.md#sym-531209)

<a id="sym-531221"></a>

## UE::Mutable::Private::ASTOpMeshBindShape::OptimiseSink

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshBindShape.h, строка 52 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpMeshBindShape::OptimiseSink(const FModelOptimizationOptions &,FOptimizeSinkContext &) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531211)

<a id="sym-531222"></a>

## UE::Mutable::Private::ASTOpMeshBindShape::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshBindShape.h, строка 53 · prototype

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpMeshBindShape::GetSourceDataDescriptor(FGetSourceDataDescriptorContext *) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531212)

<a id="sym-531223"></a>

## UE::Mutable::Private::ASTOpMeshClipDeform::ASTOpMeshClipDeform

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshClipDeform.cpp, строка 15 · function

```
UE::Mutable::Private::ASTOpMeshClipDeform::ASTOpMeshClipDeform()
```

AST · строки 15–19

```
16 Инициализирует — : Mesh(this) , ClipShape(this)
18 Пустое тело функции.
```

<a id="sym-531224"></a>

## UE::Mutable::Private::ASTOpMeshClipDeform::~ASTOpMeshClipDeform

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshClipDeform.cpp, строка 22 · function

```
UE::Mutable::Private::ASTOpMeshClipDeform::~ASTOpMeshClipDeform()
```

Передаёт управление ASTOp::RemoveChildren без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 22–26

```
25 Вызывает ASTOp::RemoveChildren()
```

<a id="sym-531225"></a>

## UE::Mutable::Private::ASTOpMeshClipDeform::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshClipDeform.cpp, строка 29 · function

```
bool UE::Mutable::Private::ASTOpMeshClipDeform::IsEqual(const ASTOp & OtherUntyped) const
```

AST · строки 29–38

```
31 Если (OtherUntyped.GetOpType()==GetOpType())
33   Объявляет — const ASTOpMeshClipDeform* Other = static_cast<const ASTOpMeshClipDeform*>(&OtherUntyped);
34   Возвращает Mesh == Other->Mesh && ClipShape == Other->ClipShape && FaceCullStrategy == Other->FaceCullStrategy
37 Возвращает false
```

<a id="sym-531226"></a>

## UE::Mutable::Private::ASTOpMeshClipDeform::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshClipDeform.cpp, строка 41 · function

```
uint32 UE::Mutable::Private::ASTOpMeshClipDeform::Hash() const
```

AST · строки 41–49

```
43 Объявляет — uint32 Result = GetTypeHash(GetOpType());
45 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Mesh))
46 Записывает в Result значение HashCombineFast(Result, GetTypeHash(ClipShape))
48 Возвращает Result
```

<a id="sym-531227"></a>

## UE::Mutable::Private::ASTOpMeshClipDeform::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshClipDeform.cpp, строка 52 · function

```
UE::Mutable::Private::Ptr<ASTOp> UE::Mutable::Private::ASTOpMeshClipDeform::Clone(MapChildFuncRef mapChild) const
```

AST · строки 52–59

```
54 Объявляет — Ptr<ASTOpMeshClipDeform> n = new ASTOpMeshClipDeform();
55 Записывает в n->Mesh значение mapChild(Mesh.child())
56 Записывает в n->ClipShape значение mapChild(ClipShape.child())
57 Записывает в n->FaceCullStrategy значение FaceCullStrategy
58 Возвращает n
```

<a id="sym-531228"></a>

## UE::Mutable::Private::ASTOpMeshClipDeform::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshClipDeform.cpp, строка 62 · function

```
void UE::Mutable::Private::ASTOpMeshClipDeform::ForEachChild(const TFunctionRef<void (ASTChild &)> f)
```

AST · строки 62–66

```
64 Вызывает f(Mesh)
65 Вызывает f(ClipShape)
```

<a id="sym-531229"></a>

## UE::Mutable::Private::ASTOpMeshClipDeform::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshClipDeform.cpp, строка 69 · function

```
void UE::Mutable::Private::ASTOpMeshClipDeform::Link(FProgram & Program,FLinkerOptions *)
```

AST · строки 69–96

```
72 Если (!LinkedAddress)
74   Объявляет — FOperation::MeshClipDeformArgs Args;
75   Вызывает FMemory::Memzero(Args)
77   Записывает в Args.FaceCullStrategy значение FaceCullStrategy
79   Если (Mesh)
81     Записывает в Args.mesh значение Mesh->LinkedAddress
84   Если (ClipShape)
86     Записывает в Args.clipShape значение ClipShape->LinkedAddress
89   Операция — ++Program.NumOps
90   Записывает в LinkedAddress значение MakeProgramAddress(GetOpType(), Program.ByteCode.Num())
92   Вызывает AppendCode(Program.ByteCode, GetOpType())
93   Вызывает AppendCode(Program.ByteCode, Args)
```

<a id="sym-531230"></a>

## UE::Mutable::Private::ASTOpMeshClipDeform::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshClipDeform.cpp, строка 99 · function

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpMeshClipDeform::GetSourceDataDescriptor(FGetSourceDataDescriptorContext * Context) const
```

AST · строки 99–107

```
101 Если (Mesh)
103   Возвращает Mesh->GetSourceDataDescriptor(Context)
106 Возвращает {}
```

<a id="sym-531231"></a>

## UE::Mutable::Private::ASTOpMeshClipDeform::ASTOpMeshClipDeform

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshClipDeform.h, строка 31 · prototype

```
UE::Mutable::Private::ASTOpMeshClipDeform::ASTOpMeshClipDeform()
```

[Разбор связанной реализации](symbols-0532.md#sym-531223)

<a id="sym-531232"></a>

## UE::Mutable::Private::ASTOpMeshClipDeform::ASTOpMeshClipDeform

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshClipDeform.h, строка 32 · prototype

```
UE::Mutable::Private::ASTOpMeshClipDeform::ASTOpMeshClipDeform(const ASTOpMeshClipDeform &)
```

Явное объявление · строки 32–32

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-531233"></a>

## UE::Mutable::Private::ASTOpMeshClipDeform::~ASTOpMeshClipDeform

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshClipDeform.h, строка 33 · prototype

```
UE::Mutable::Private::ASTOpMeshClipDeform::~ASTOpMeshClipDeform()
```

[Разбор связанной реализации](symbols-0532.md#sym-531224)

<a id="sym-531234"></a>

## UE::Mutable::Private::ASTOpMeshClipDeform::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshClipDeform.h, строка 35 · function

```
EOpType UE::Mutable::Private::ASTOpMeshClipDeform::GetOpType() const
```

AST · строки 35–35

```
35 Возвращает EOpType::ME_CLIPDEFORM
```

<a id="sym-531235"></a>

## UE::Mutable::Private::ASTOpMeshClipDeform::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshClipDeform.h, строка 36 · prototype

```
uint32 UE::Mutable::Private::ASTOpMeshClipDeform::Hash() const
```

[Разбор связанной реализации](symbols-0532.md#sym-531226)

<a id="sym-531236"></a>

## UE::Mutable::Private::ASTOpMeshClipDeform::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshClipDeform.h, строка 37 · prototype

```
bool UE::Mutable::Private::ASTOpMeshClipDeform::IsEqual(const ASTOp & otherUntyped) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531225)

<a id="sym-531237"></a>

## UE::Mutable::Private::ASTOpMeshClipDeform::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshClipDeform.h, строка 38 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpMeshClipDeform::Clone(MapChildFuncRef mapChild) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531227)

<a id="sym-531238"></a>

## UE::Mutable::Private::ASTOpMeshClipDeform::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshClipDeform.h, строка 39 · prototype

```
void UE::Mutable::Private::ASTOpMeshClipDeform::ForEachChild(const TFunctionRef<void (ASTChild &)>)
```

[Разбор связанной реализации](symbols-0532.md#sym-531228)

<a id="sym-531239"></a>

## UE::Mutable::Private::ASTOpMeshClipDeform::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshClipDeform.h, строка 40 · prototype

```
void UE::Mutable::Private::ASTOpMeshClipDeform::Link(FProgram & program,FLinkerOptions * Options)
```

[Разбор связанной реализации](symbols-0532.md#sym-531229)

<a id="sym-531240"></a>

## UE::Mutable::Private::ASTOpMeshClipDeform::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshClipDeform.h, строка 41 · prototype

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpMeshClipDeform::GetSourceDataDescriptor(FGetSourceDataDescriptorContext *) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531230)

<a id="sym-531241"></a>

## UE::Mutable::Private::ASTOpMeshClipMorphPlane::ASTOpMeshClipMorphPlane

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshClipMorphPlane.cpp, строка 19 · function

```
UE::Mutable::Private::ASTOpMeshClipMorphPlane::ASTOpMeshClipMorphPlane()
```

AST · строки 19–22

```
20 Инициализирует — : Source(this)
21 Пустое тело функции.
```

<a id="sym-531242"></a>

## UE::Mutable::Private::ASTOpMeshClipMorphPlane::~ASTOpMeshClipMorphPlane

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshClipMorphPlane.cpp, строка 25 · function

```
UE::Mutable::Private::ASTOpMeshClipMorphPlane::~ASTOpMeshClipMorphPlane()
```

Передаёт управление ASTOp::RemoveChildren без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 25–29

```
28 Вызывает ASTOp::RemoveChildren()
```

<a id="sym-531243"></a>

## UE::Mutable::Private::ASTOpMeshClipMorphPlane::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshClipMorphPlane.cpp, строка 32 · function

```
bool UE::Mutable::Private::ASTOpMeshClipMorphPlane::IsEqual(const ASTOp & otherUntyped) const
```

AST · строки 32–49

```
34 Если (otherUntyped.GetOpType()==GetOpType())
36   Объявляет — const ASTOpMeshClipMorphPlane* other = static_cast<const ASTOpMeshClipMorphPlane*>(&otherUntyped);
38   Возвращает Source == other->Source && MorphShape == other->MorphShape && SelectionShape == other->SelectionShape && VertexSelectionBone == other->VertexSelectionBone && VertexSelectionType == other->VertexSelectionType && FaceCullStrategy == other->FaceCullStrategy && Dist == other->Dist && Factor == other->Factor && VertexSelectionBoneMaxRadius == other->VertexSelectionBoneMaxRadius
48 Возвращает false
```

<a id="sym-531244"></a>

## UE::Mutable::Private::ASTOpMeshClipMorphPlane::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshClipMorphPlane.cpp, строка 52 · function

```
uint32 UE::Mutable::Private::ASTOpMeshClipMorphPlane::Hash() const
```

AST · строки 52–61

```
54 Объявляет — uint32 Result = GetTypeHash(GetOpType());
56 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Source))
57 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Factor))
58 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Dist))
60 Возвращает Result
```

<a id="sym-531245"></a>

## UE::Mutable::Private::ASTOpMeshClipMorphPlane::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshClipMorphPlane.cpp, строка 64 · function

```
UE::Mutable::Private::Ptr<ASTOp> UE::Mutable::Private::ASTOpMeshClipMorphPlane::Clone(MapChildFuncRef mapChild) const
```

AST · строки 64–77

```
66 Объявляет — Ptr<ASTOpMeshClipMorphPlane> n = new ASTOpMeshClipMorphPlane();
67 Записывает в n->Source значение mapChild(Source.child())
68 Записывает в n->MorphShape значение MorphShape
69 Записывает в n->SelectionShape значение SelectionShape
70 Записывает в n->VertexSelectionBone значение VertexSelectionBone
71 Записывает в n->VertexSelectionType значение VertexSelectionType
72 Записывает в n->FaceCullStrategy значение FaceCullStrategy
73 Записывает в n->Dist значение Dist
74 Записывает в n->Factor значение Factor
75 Записывает в n->VertexSelectionBoneMaxRadius значение VertexSelectionBoneMaxRadius
76 Возвращает n
```

<a id="sym-531246"></a>

## UE::Mutable::Private::ASTOpMeshClipMorphPlane::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshClipMorphPlane.cpp, строка 80 · function

```
void UE::Mutable::Private::ASTOpMeshClipMorphPlane::ForEachChild(const TFunctionRef<void (ASTChild &)> f)
```

Передаёт управление f с аргументами Source. Сам вызов записан как отдельная инструкция.

AST · строки 80–83

```
82 Вызывает f(Source)
```

<a id="sym-531247"></a>

## UE::Mutable::Private::ASTOpMeshClipMorphPlane::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshClipMorphPlane.cpp, строка 86 · function

```
void UE::Mutable::Private::ASTOpMeshClipMorphPlane::Link(FProgram & Program,FLinkerOptions *)
```

AST · строки 86–124

```
89 Если (!LinkedAddress)
91   Объявляет — FOperation::MeshClipMorphPlaneArgs Args;
92   Вызывает FMemory::Memzero(Args)
94   Если (Source)
96     Записывает в Args.Source значение Source->LinkedAddress
99   Записывает в Args.MorphShape значение Program.AddConstant(MorphShape)
101   Записывает в Args.FaceCullStrategy значение FaceCullStrategy
103   Записывает в Args.VertexSelectionType значение VertexSelectionType
104   Если (VertexSelectionType == EClipVertexSelectionType::BoneHierarchy)
106     Записывает в Args.VertexSelectionShapeOrBone значение Program.AddConstant(VertexSelectionBone)
108   Иначе
108     Если (VertexSelectionType == EClipVertexSelectionType::Shape)
110       Записывает в Args.VertexSelectionShapeOrBone значение Program.AddConstant(SelectionShape)
113   Записывает в Args.Dist значение Dist
114   Записывает в Args.Factor значение Factor
115   Записывает в Args.MaxBoneRadius значение VertexSelectionBoneMaxRadius
117   Операция — ++Program.NumOps
118   Записывает в LinkedAddress значение MakeProgramAddress(GetOpType(), Program.ByteCode.Num())
120   Вызывает AppendCode(Program.ByteCode, GetOpType())
121   Вызывает AppendCode(Program.ByteCode, Args)
```

<a id="sym-531248"></a>

## UE::Mutable::Private::ASTOpMeshClipMorphPlane::OptimiseSink

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshClipMorphPlane.cpp, строка 127 · function

```
UE::Mutable::Private::Ptr<ASTOp> UE::Mutable::Private::ASTOpMeshClipMorphPlane::OptimiseSink(const FModelOptimizationOptions &,FOptimizeSinkContext &) const
```

AST · строки 127–163

```
129 Объявляет — Ptr<ASTOp> NewOp;
131 Если (!Source.child())
133   Возвращает nullptr
136 Объявляет — EOpType SourceType = Source.child()->GetOpType();
139 Выбор ветви — switch (SourceType)
142   Ветка EOpType::ME_ADDMETADATA
144     Объявляет — Ptr<ASTOpMeshAddMetadata> NewAddMetadata = UE::Mutable::Private::Clone<ASTOpMeshAddMetadata>(Source.child());
146     Если (NewAddMetadata->Source)
148       Объявляет — Ptr<ASTOpMeshClipMorphPlane> New = UE::Mutable::Private::Clone<ASTOpMeshClipMorphPlane>(this);
149       Записывает в New->Source значение NewAddMetadata->Source.child()
150       Записывает в NewAddMetadata->Source значение New
153     Записывает в NewOp значение NewAddMetadata
154     Выходит из ближайшего цикла или switch — break;
157   Ветка default
158     Выходит из ближайшего цикла или switch — break;
162 Возвращает NewOp
```

<a id="sym-531249"></a>

## UE::Mutable::Private::ASTOpMeshClipMorphPlane::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshClipMorphPlane.cpp, строка 166 · function

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpMeshClipMorphPlane::GetSourceDataDescriptor(FGetSourceDataDescriptorContext * Context) const
```

AST · строки 166–174

```
168 Если (Source)
170   Возвращает Source->GetSourceDataDescriptor(Context)
173 Возвращает {}
```

<a id="sym-531250"></a>

## UE::Mutable::Private::ASTOpMeshClipMorphPlane::ASTOpMeshClipMorphPlane

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshClipMorphPlane.h, строка 33 · prototype

```
UE::Mutable::Private::ASTOpMeshClipMorphPlane::ASTOpMeshClipMorphPlane()
```

[Разбор связанной реализации](symbols-0532.md#sym-531241)

<a id="sym-531251"></a>

## UE::Mutable::Private::ASTOpMeshClipMorphPlane::ASTOpMeshClipMorphPlane

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshClipMorphPlane.h, строка 34 · prototype

```
UE::Mutable::Private::ASTOpMeshClipMorphPlane::ASTOpMeshClipMorphPlane(const ASTOpMeshClipMorphPlane &)
```

Явное объявление · строки 34–34

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-531252"></a>

## UE::Mutable::Private::ASTOpMeshClipMorphPlane::~ASTOpMeshClipMorphPlane

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshClipMorphPlane.h, строка 35 · prototype

```
UE::Mutable::Private::ASTOpMeshClipMorphPlane::~ASTOpMeshClipMorphPlane()
```

[Разбор связанной реализации](symbols-0532.md#sym-531242)

<a id="sym-531253"></a>

## UE::Mutable::Private::ASTOpMeshClipMorphPlane::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshClipMorphPlane.h, строка 37 · function

```
EOpType UE::Mutable::Private::ASTOpMeshClipMorphPlane::GetOpType() const
```

AST · строки 37–37

```
37 Возвращает EOpType::ME_CLIPMORPHPLANE
```

<a id="sym-531254"></a>

## UE::Mutable::Private::ASTOpMeshClipMorphPlane::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshClipMorphPlane.h, строка 38 · prototype

```
uint32 UE::Mutable::Private::ASTOpMeshClipMorphPlane::Hash() const
```

[Разбор связанной реализации](symbols-0532.md#sym-531244)

<a id="sym-531255"></a>

## UE::Mutable::Private::ASTOpMeshClipMorphPlane::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshClipMorphPlane.h, строка 39 · prototype

```
bool UE::Mutable::Private::ASTOpMeshClipMorphPlane::IsEqual(const ASTOp & otherUntyped) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531243)

<a id="sym-531256"></a>

## UE::Mutable::Private::ASTOpMeshClipMorphPlane::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshClipMorphPlane.h, строка 40 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpMeshClipMorphPlane::Clone(MapChildFuncRef mapChild) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531245)

<a id="sym-531257"></a>

## UE::Mutable::Private::ASTOpMeshClipMorphPlane::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshClipMorphPlane.h, строка 41 · prototype

```
void UE::Mutable::Private::ASTOpMeshClipMorphPlane::ForEachChild(const TFunctionRef<void (ASTChild &)>)
```

[Разбор связанной реализации](symbols-0532.md#sym-531246)

<a id="sym-531258"></a>

## UE::Mutable::Private::ASTOpMeshClipMorphPlane::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshClipMorphPlane.h, строка 42 · prototype

```
void UE::Mutable::Private::ASTOpMeshClipMorphPlane::Link(FProgram & program,FLinkerOptions * Options)
```

[Разбор связанной реализации](symbols-0532.md#sym-531247)

<a id="sym-531259"></a>

## UE::Mutable::Private::ASTOpMeshClipMorphPlane::OptimiseSink

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshClipMorphPlane.h, строка 43 · prototype

```
UE::Mutable::Private::Ptr<ASTOp> UE::Mutable::Private::ASTOpMeshClipMorphPlane::OptimiseSink(const FModelOptimizationOptions &,FOptimizeSinkContext &) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531248)

<a id="sym-531260"></a>

## UE::Mutable::Private::ASTOpMeshClipMorphPlane::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshClipMorphPlane.h, строка 44 · prototype

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpMeshClipMorphPlane::GetSourceDataDescriptor(FGetSourceDataDescriptorContext *) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531249)

<a id="sym-531261"></a>

## UE::Mutable::Private::ASTOpMeshClipWithMesh::ASTOpMeshClipWithMesh

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshClipWithMesh.cpp, строка 14 · function

```
UE::Mutable::Private::ASTOpMeshClipWithMesh::ASTOpMeshClipWithMesh()
```

AST · строки 14–18

```
15 Инициализирует — : Source(this) , ClipMesh(this)
17 Пустое тело функции.
```

<a id="sym-531262"></a>

## UE::Mutable::Private::ASTOpMeshClipWithMesh::~ASTOpMeshClipWithMesh

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshClipWithMesh.cpp, строка 21 · function

```
UE::Mutable::Private::ASTOpMeshClipWithMesh::~ASTOpMeshClipWithMesh()
```

Передаёт управление ASTOp::RemoveChildren без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 21–25

```
24 Вызывает ASTOp::RemoveChildren()
```

<a id="sym-531263"></a>

## UE::Mutable::Private::ASTOpMeshClipWithMesh::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshClipWithMesh.cpp, строка 28 · function

```
bool UE::Mutable::Private::ASTOpMeshClipWithMesh::IsEqual(const ASTOp & OtherUntyped) const
```

AST · строки 28–38

```
30 Если (OtherUntyped.GetOpType()==GetOpType())
32   Объявляет — const ASTOpMeshClipWithMesh* Other = static_cast<const ASTOpMeshClipWithMesh*>(&OtherUntyped);
33   Возвращает Source == Other->Source && ClipMesh == Other->ClipMesh && FaceCullStrategy == Other->FaceCullStrategy
37 Возвращает false
```

<a id="sym-531264"></a>

## UE::Mutable::Private::ASTOpMeshClipWithMesh::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshClipWithMesh.cpp, строка 41 · function

```
uint32 UE::Mutable::Private::ASTOpMeshClipWithMesh::Hash() const
```

AST · строки 41–50

```
43 Объявляет — uint32 Result = GetTypeHash(GetOpType());
45 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Source))
46 Записывает в Result значение HashCombineFast(Result, GetTypeHash(ClipMesh))
47 Записывает в Result значение HashCombineFast( Result, GetTypeHash(FaceCullStrategy))
49 Возвращает Result
```

<a id="sym-531265"></a>

## UE::Mutable::Private::ASTOpMeshClipWithMesh::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshClipWithMesh.cpp, строка 53 · function

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpMeshClipWithMesh::Clone(MapChildFuncRef MapChild) const
```

AST · строки 53–60

```
55 Объявляет — Ptr<ASTOpMeshClipWithMesh> New = new ASTOpMeshClipWithMesh();
56 Записывает в New->Source значение MapChild(Source.child())
57 Записывает в New->ClipMesh значение MapChild(ClipMesh.child())
58 Записывает в New->FaceCullStrategy значение FaceCullStrategy
59 Возвращает New
```

<a id="sym-531266"></a>

## UE::Mutable::Private::ASTOpMeshClipWithMesh::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshClipWithMesh.cpp, строка 63 · function

```
void UE::Mutable::Private::ASTOpMeshClipWithMesh::ForEachChild(const TFunctionRef<void (ASTChild &)> Func)
```

AST · строки 63–67

```
65 Вызывает Func(Source)
66 Вызывает Func(ClipMesh)
```

<a id="sym-531267"></a>

## UE::Mutable::Private::ASTOpMeshClipWithMesh::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshClipWithMesh.cpp, строка 70 · function

```
void UE::Mutable::Private::ASTOpMeshClipWithMesh::Link(FProgram & Program,FLinkerOptions *)
```

AST · строки 70–97

```
73 Если (!LinkedAddress)
75   Объявляет — FOperation::MeshClipWithMeshArgs Args;
76   Вызывает FMemory::Memzero(Args)
78   Если (Source)
80     Записывает в Args.Source значение Source->LinkedAddress
83   Если (ClipMesh)
85     Записывает в Args.ClipMesh значение ClipMesh->LinkedAddress
88   Записывает в Args.FaceCullStrategy значение FaceCullStrategy
90   Операция — ++Program.NumOps
91   Записывает в LinkedAddress значение MakeProgramAddress(GetOpType(), Program.ByteCode.Num())
93   Вызывает AppendCode(Program.ByteCode, GetOpType())
94   Вызывает AppendCode(Program.ByteCode, Args)
```

<a id="sym-531268"></a>

## UE::Mutable::Private::ASTOpMeshClipWithMesh::OptimiseSink

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshClipWithMesh.cpp, строка 100 · function

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpMeshClipWithMesh::OptimiseSink(const FModelOptimizationOptions &,FOptimizeSinkContext &) const
```

AST · строки 100–134

```
102 Объявляет — Ptr<ASTOp> NewOp;
104 Объявляет — Ptr<ASTOp> MeshAt = Source.child();
106 Если (!MeshAt)
108   Возвращает nullptr
111 Объявляет — EOpType MeshType = MeshAt->GetOpType();
113 Выбор ветви — switch (MeshType)
115   Ветка EOpType::ME_ADDMETADATA
117     Объявляет — Ptr<ASTOpMeshAddMetadata> New = UE::Mutable::Private::Clone<ASTOpMeshAddMetadata>(MeshAt);
118     Если (New->Source)
120       Объявляет — Ptr<ASTOpMeshClipWithMesh> NewApplyPose = UE::Mutable::Private::Clone<ASTOpMeshClipWithMesh>(this);
121       Записывает в NewApplyPose->Source значение New->Source.child()
122       Записывает в New->Source значение NewApplyPose
125     Записывает в NewOp значение New
126     Выходит из ближайшего цикла или switch — break;
129   Ветка default
130     Выходит из ближайшего цикла или switch — break;
133 Возвращает NewOp
```

<a id="sym-531269"></a>

## UE::Mutable::Private::ASTOpMeshClipWithMesh::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshClipWithMesh.cpp, строка 137 · function

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpMeshClipWithMesh::GetSourceDataDescriptor(FGetSourceDataDescriptorContext * Context) const
```

AST · строки 137–145

```
139 Если (Source)
141   Возвращает Source->GetSourceDataDescriptor(Context)
144 Возвращает {}
```

<a id="sym-531270"></a>

## UE::Mutable::Private::ASTOpMeshClipWithMesh::ASTOpMeshClipWithMesh

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshClipWithMesh.h, строка 27 · prototype

```
UE::Mutable::Private::ASTOpMeshClipWithMesh::ASTOpMeshClipWithMesh()
```

[Разбор связанной реализации](symbols-0532.md#sym-531261)

<a id="sym-531271"></a>

## UE::Mutable::Private::ASTOpMeshClipWithMesh::ASTOpMeshClipWithMesh

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshClipWithMesh.h, строка 28 · prototype

```
UE::Mutable::Private::ASTOpMeshClipWithMesh::ASTOpMeshClipWithMesh(const ASTOpMeshClipWithMesh &)
```

Явное объявление · строки 28–28

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-531272"></a>

## UE::Mutable::Private::ASTOpMeshClipWithMesh::~ASTOpMeshClipWithMesh

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshClipWithMesh.h, строка 29 · prototype

```
UE::Mutable::Private::ASTOpMeshClipWithMesh::~ASTOpMeshClipWithMesh()
```

[Разбор связанной реализации](symbols-0532.md#sym-531262)

<a id="sym-531273"></a>

## UE::Mutable::Private::ASTOpMeshClipWithMesh::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshClipWithMesh.h, строка 32 · function

```
EOpType UE::Mutable::Private::ASTOpMeshClipWithMesh::GetOpType() const
```

AST · строки 32–32

```
32 Возвращает EOpType::ME_CLIPWITHMESH
```

<a id="sym-531274"></a>

## UE::Mutable::Private::ASTOpMeshClipWithMesh::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshClipWithMesh.h, строка 33 · prototype

```
uint32 UE::Mutable::Private::ASTOpMeshClipWithMesh::Hash() const
```

[Разбор связанной реализации](symbols-0532.md#sym-531264)

<a id="sym-531275"></a>

## UE::Mutable::Private::ASTOpMeshClipWithMesh::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshClipWithMesh.h, строка 34 · prototype

```
bool UE::Mutable::Private::ASTOpMeshClipWithMesh::IsEqual(const ASTOp &) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531263)

<a id="sym-531276"></a>

## UE::Mutable::Private::ASTOpMeshClipWithMesh::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshClipWithMesh.h, строка 35 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpMeshClipWithMesh::Clone(MapChildFuncRef) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531265)

<a id="sym-531277"></a>

## UE::Mutable::Private::ASTOpMeshClipWithMesh::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshClipWithMesh.h, строка 36 · prototype

```
void UE::Mutable::Private::ASTOpMeshClipWithMesh::ForEachChild(const TFunctionRef<void (ASTChild &)>)
```

[Разбор связанной реализации](symbols-0532.md#sym-531266)

<a id="sym-531278"></a>

## UE::Mutable::Private::ASTOpMeshClipWithMesh::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshClipWithMesh.h, строка 37 · prototype

```
void UE::Mutable::Private::ASTOpMeshClipWithMesh::Link(FProgram &,FLinkerOptions *)
```

[Разбор связанной реализации](symbols-0532.md#sym-531267)

<a id="sym-531279"></a>

## UE::Mutable::Private::ASTOpMeshClipWithMesh::OptimiseSink

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshClipWithMesh.h, строка 38 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpMeshClipWithMesh::OptimiseSink(const FModelOptimizationOptions &,FOptimizeSinkContext &) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531268)

<a id="sym-531280"></a>

## UE::Mutable::Private::ASTOpMeshClipWithMesh::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshClipWithMesh.h, строка 39 · prototype

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpMeshClipWithMesh::GetSourceDataDescriptor(FGetSourceDataDescriptorContext *) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531269)

<a id="sym-531281"></a>

## UE::Mutable::Private::ASTOpMeshDifference::ASTOpMeshDifference

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshDifference.cpp, строка 19 · function

```
UE::Mutable::Private::ASTOpMeshDifference::ASTOpMeshDifference()
```

AST · строки 19–22

```
20 Инициализирует — : Base(this), Target(this)
21 Пустое тело функции.
```

<a id="sym-531282"></a>

## UE::Mutable::Private::ASTOpMeshDifference::~ASTOpMeshDifference

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshDifference.cpp, строка 26 · function

```
UE::Mutable::Private::ASTOpMeshDifference::~ASTOpMeshDifference()
```

Передаёт управление ASTOp::RemoveChildren без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 26–30

```
29 Вызывает ASTOp::RemoveChildren()
```

<a id="sym-531283"></a>

## UE::Mutable::Private::ASTOpMeshDifference::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshDifference.cpp, строка 34 · function

```
bool UE::Mutable::Private::ASTOpMeshDifference::IsEqual(const ASTOp & otherUntyped) const
```

AST · строки 34–45

```
36 Если (otherUntyped.GetOpType() == GetOpType())
38   Объявляет — const ASTOpMeshDifference* Other = static_cast<const ASTOpMeshDifference*>(&otherUntyped);
40   Возвращает Base == Other->Base && Target == Other->Target && bIgnoreTextureCoords == Other->bIgnoreTextureCoords && Channels == Other->Channels
44 Возвращает false
```

<a id="sym-531284"></a>

## UE::Mutable::Private::ASTOpMeshDifference::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshDifference.cpp, строка 49 · function

```
UE::Mutable::Private::Ptr<ASTOp> UE::Mutable::Private::ASTOpMeshDifference::Clone(MapChildFuncRef mapChild) const
```

AST · строки 49–57

```
51 Объявляет — Ptr<ASTOpMeshDifference> n = new ASTOpMeshDifference();
52 Записывает в n->Base значение mapChild(Base.child())
53 Записывает в n->Target значение mapChild(Target.child())
54 Записывает в n->bIgnoreTextureCoords значение bIgnoreTextureCoords
55 Записывает в n->Channels значение Channels
56 Возвращает n
```

<a id="sym-531285"></a>

## UE::Mutable::Private::ASTOpMeshDifference::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshDifference.cpp, строка 61 · function

```
void UE::Mutable::Private::ASTOpMeshDifference::ForEachChild(const TFunctionRef<void (ASTChild &)> f)
```

AST · строки 61–65

```
63 Вызывает f(Base)
64 Вызывает f(Target)
```

<a id="sym-531286"></a>

## UE::Mutable::Private::ASTOpMeshDifference::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshDifference.cpp, строка 69 · function

```
uint32 UE::Mutable::Private::ASTOpMeshDifference::Hash() const
```

AST · строки 69–77

```
71 Объявляет — uint32 Result = GetTypeHash(GetOpType());
73 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Base))
74 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Target))
76 Возвращает Result
```

<a id="sym-531287"></a>

## UE::Mutable::Private::ASTOpMeshDifference::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshDifference.cpp, строка 80 · function

```
void UE::Mutable::Private::ASTOpMeshDifference::Link(FProgram & Program,FLinkerOptions *)
```

AST · строки 80–104

```
83 Если (!LinkedAddress)
85   Операция — ++Program.NumOps
86   Записывает в LinkedAddress значение MakeProgramAddress(GetOpType(), Program.ByteCode.Num())
87   Вызывает AppendCode(Program.ByteCode, GetOpType())
89   Объявляет — FOperation::ADDRESS BaseAt = Base ? Base->LinkedAddress : 0;
90   Вызывает AppendCode(Program.ByteCode, BaseAt)
92   Объявляет — FOperation::ADDRESS TargetAt = Target ? Target->LinkedAddress : 0;
93   Вызывает AppendCode(Program.ByteCode, TargetAt)
95   Вызывает AppendCode(Program.ByteCode, (uint8)bIgnoreTextureCoords)
97   Вызывает AppendCode(Program.ByteCode, (uint8)Channels.Num())
98   Перебор — for (const FChannel& b : Channels)
100     Вызывает AppendCode(Program.ByteCode, b.Semantic)
101     Вызывает AppendCode(Program.ByteCode, b.SemanticIndex)
```

<a id="sym-531288"></a>

## UE::Mutable::Private::ASTOpMeshDifference::OptimiseSink

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshDifference.cpp, строка 108 · function

```
UE::Mutable::Private::Ptr<ASTOp> UE::Mutable::Private::ASTOpMeshDifference::OptimiseSink(const FModelOptimizationOptions &,FOptimizeSinkContext &) const
```

AST · строки 108–363

```
110 Объявляет — Ptr<ASTOp> NewOp;
112 Объявляет — Ptr<ASTOp> BaseAt = Base.child();
113 Если (!BaseAt)
115   Возвращает nullptr
118 Объявляет — Ptr<ASTOp> TargetAt = Target.child();
119 Если (!TargetAt)
121   Возвращает nullptr
124 Объявляет — EOpType BaseType = BaseAt->GetOpType();
125 Объявляет — EOpType TargetType = TargetAt->GetOpType();
128 Если (BaseType == TargetType)
130   Выбор ветви — switch (BaseType)
133     Ветка EOpType::ME_SWITCH
136       Объявляет — const ASTOpSwitch* BaseSwitch = static_cast<const ASTOpSwitch*>(BaseAt.get());
137       Объявляет — const ASTOpSwitch* TargetSwitch = static_cast<const ASTOpSwitch*>(TargetAt.get());
138       Объявляет — bool bIsSimilarSwitch = BaseSwitch->IsCompatibleWith(TargetSwitch);
139       Если (!bIsSimilarSwitch)
141         Выходит из ближайшего цикла или switch — break;
145       Объявляет — Ptr<ASTOpSwitch> NewSwitch = UE::Mutable::Private::Clone<ASTOpSwitch>(BaseAt);
147       Если (NewSwitch->Default)
149         Объявляет — Ptr<ASTOpMeshDifference> NewDiff = UE::Mutable::Private::Clone<ASTOpMeshDifference>(this);
150         Записывает в NewDiff->Base значение BaseSwitch->Default.child()
151         Записывает в NewDiff->Target значение TargetSwitch->Default.child()
152         Записывает в NewSwitch->Default значение NewDiff
155       Цикл — for (int32 v = 0; v < NewSwitch->Cases.Num(); ++v)
157         Если (NewSwitch->Cases[v].Branch)
159           Объявляет — Ptr<ASTOpMeshDifference> NewDiff = UE::Mutable::Private::Clone<ASTOpMeshDifference>(this);
160           Записывает в NewDiff->Base значение BaseSwitch->Cases[v].Branch.child()
161           Записывает в NewDiff->Target значение TargetSwitch->FindBranch(BaseSwitch->Cases[v].Condition)
162           Записывает в NewSwitch->Cases[v].Branch значение NewDiff
166       Записывает в NewOp значение NewSwitch
167       Выходит из ближайшего цикла или switch — break;
171     Ветка EOpType::ME_CONDITIONAL
173       Объявляет — const ASTOpConditional* BaseConditional = static_cast<const ASTOpConditional*>(BaseAt.get());
174       Объявляет — const ASTOpConditional* TargetConditional = static_cast<const ASTOpConditional*>(TargetAt.get());
175       Объявляет — bool bIsSimilar = BaseConditional->condition == TargetConditional->condition;
176       Если (!bIsSimilar)
178         Выходит из ближайшего цикла или switch — break;
181       Объявляет — Ptr<ASTOpConditional> NewConditional = UE::Mutable::Private::Clone<ASTOpConditional>(BaseAt);
183       Если (NewConditional->yes)
185         Объявляет — Ptr<ASTOpMeshDifference> NewDiff = UE::Mutable::Private::Clone<ASTOpMeshDifference>(this);
186         Записывает в NewDiff->Base значение BaseConditional->yes.child()
187         Записывает в NewDiff->Target значение TargetConditional->yes.child()
188         Записывает в NewConditional->yes значение NewDiff
191       Если (NewConditional->no)
193         Объявляет — Ptr<ASTOpMeshDifference> NewDiff = UE::Mutable::Private::Clone<ASTOpMeshDifference>(this);
194         Записывает в NewDiff->Base значение BaseConditional->no.child()
195         Записывает в NewDiff->Target значение TargetConditional->no.child()
196         Записывает в NewConditional->no значение NewDiff
199       Записывает в NewOp значение NewConditional
200       Выходит из ближайшего цикла или switch — break;
204     Ветка default
205       Выходит из ближайшего цикла или switch — break;
212 Если (!NewOp)
215   Выбор ветви — switch (BaseType)
218     Ветка EOpType::ME_SWITCH
221       Объявляет — Ptr<ASTOpSwitch> NewSwitch = UE::Mutable::Private::Clone<ASTOpSwitch>(BaseAt);
223       Если (NewSwitch->Default)
225         Объявляет — Ptr<ASTOpMeshDifference> NewDiff = UE::Mutable::Private::Clone<ASTOpMeshDifference>(this);
226         Записывает в NewDiff->Base значение NewSwitch->Default.child()
227         Записывает в NewSwitch->Default значение NewDiff
230       Цикл — for (int32 v = 0; v < NewSwitch->Cases.Num(); ++v)
232         Если (NewSwitch->Cases[v].Branch)
234           Объявляет — Ptr<ASTOpMeshDifference> NewDiff = UE::Mutable::Private::Clone<ASTOpMeshDifference>(this);
235           Записывает в NewDiff->Base значение NewSwitch->Cases[v].Branch.child()
236           Записывает в NewSwitch->Cases[v].Branch значение NewDiff
240       Записывает в NewOp значение NewSwitch
241       Выходит из ближайшего цикла или switch — break;
244     Ветка EOpType::ME_CONDITIONAL
247       Объявляет — Ptr<ASTOpConditional> NewConditional = UE::Mutable::Private::Clone<ASTOpConditional>(BaseAt);
249       Если (NewConditional->yes)
251         Объявляет — Ptr<ASTOpMeshDifference> NewDiff = UE::Mutable::Private::Clone<ASTOpMeshDifference>(this);
252         Записывает в NewDiff->Base значение NewConditional->yes.child()
253         Записывает в NewConditional->yes значение NewDiff
256       Если (NewConditional->no)
258         Объявляет — Ptr<ASTOpMeshDifference> NewDiff = UE::Mutable::Private::Clone<ASTOpMeshDifference>(this);
259         Записывает в NewDiff->Base значение NewConditional->no.child()
260         Записывает в NewConditional->no значение NewDiff
263       Записывает в NewOp значение NewConditional
264       Выходит из ближайшего цикла или switch — break;
267     Ветка EOpType::ME_ADDMETADATA
269       Объявляет — Ptr<ASTOpMeshAddMetadata> NewAdd = UE::Mutable::Private::Clone<ASTOpMeshAddMetadata>(BaseAt);
271       Если (NewAdd->Source)
273         Объявляет — Ptr<ASTOpMeshDifference> NewDiff = UE::Mutable::Private::Clone<ASTOpMeshDifference>(this);
274         Записывает в NewDiff->Base значение NewAdd->Source.child()
275         Записывает в NewAdd->Source значение NewDiff
278       Записывает в NewOp значение NewAdd
279       Выходит из ближайшего цикла или switch — break;
282     Ветка default
283       Выходит из ближайшего цикла или switch — break;
289 Если (!NewOp)
292   Выбор ветви — switch (TargetType)
295     Ветка EOpType::ME_SWITCH
298       Объявляет — Ptr<ASTOpSwitch> NewSwitch = UE::Mutable::Private::Clone<ASTOpSwitch>(TargetAt);
300       Если (NewSwitch->Default)
302         Объявляет — Ptr<ASTOpMeshDifference> NewDiff = UE::Mutable::Private::Clone<ASTOpMeshDifference>(this);
303         Записывает в NewDiff->Target значение NewSwitch->Default.child()
304         Записывает в NewSwitch->Default значение NewDiff
307       Цикл — for (int32 v = 0; v < NewSwitch->Cases.Num(); ++v)
309         Если (NewSwitch->Cases[v].Branch)
311           Объявляет — Ptr<ASTOpMeshDifference> NewDiff = UE::Mutable::Private::Clone<ASTOpMeshDifference>(this);
312           Записывает в NewDiff->Target значение NewSwitch->Cases[v].Branch.child()
313           Записывает в NewSwitch->Cases[v].Branch значение NewDiff
317       Записывает в NewOp значение NewSwitch
318       Выходит из ближайшего цикла или switch — break;
321     Ветка EOpType::ME_CONDITIONAL
324       Объявляет — Ptr<ASTOpConditional> NewConditional = UE::Mutable::Private::Clone<ASTOpConditional>(TargetAt);
326       Если (NewConditional->yes)
328         Объявляет — Ptr<ASTOpMeshDifference> NewDiff = UE::Mutable::Private::Clone<ASTOpMeshDifference>(this);
329         Записывает в NewDiff->Target значение NewConditional->yes.child()
330         Записывает в NewConditional->yes значение NewDiff
333       Если (NewConditional->no)
335         Объявляет — Ptr<ASTOpMeshDifference> NewDiff = UE::Mutable::Private::Clone<ASTOpMeshDifference>(this);
336         Записывает в NewDiff->Target значение NewConditional->no.child()
337         Записывает в NewConditional->no значение NewDiff
340       Записывает в NewOp значение NewConditional
341       Выходит из ближайшего цикла или switch — break;
344     Ветка EOpType::ME_ADDMETADATA
347       Объявляет — const ASTOpMeshAddMetadata* Add = static_cast<const ASTOpMeshAddMetadata*>(TargetAt.get());
349       Объявляет — Ptr<ASTOpMeshDifference> NewDiff = UE::Mutable::Private::Clone<ASTOpMeshDifference>(this);
350       Записывает в NewDiff->Target значение Add->Source.child()
351       Записывает в NewOp значение NewDiff
352       Выходит из ближайшего цикла или switch — break;
355     Ветка default
356       Выходит из ближайшего цикла или switch — break;
362 Возвращает NewOp
```

<a id="sym-531289"></a>

## UE::Mutable::Private::ASTOpMeshDifference::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshDifference.cpp, строка 367 · function

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpMeshDifference::GetSourceDataDescriptor(FGetSourceDataDescriptorContext * Context) const
```

AST · строки 367–375

```
369 Если (Base)
371   Возвращает Base->GetSourceDataDescriptor(Context)
374 Возвращает {}
```

<a id="sym-531290"></a>

## UE::Mutable::Private::ASTOpMeshDifference::FChannel::operator ==

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshDifference.h, строка 35 · function

```
bool UE::Mutable::Private::ASTOpMeshDifference::FChannel::operator ==(const FChannel & Other) const
```

AST · строки 35–38

```
37 Возвращает Semantic == Other.Semantic && SemanticIndex == Other.SemanticIndex
```

<a id="sym-531291"></a>

## UE::Mutable::Private::ASTOpMeshDifference::ASTOpMeshDifference

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshDifference.h, строка 44 · prototype

```
UE::Mutable::Private::ASTOpMeshDifference::ASTOpMeshDifference()
```

[Разбор связанной реализации](symbols-0532.md#sym-531281)

<a id="sym-531292"></a>

## UE::Mutable::Private::ASTOpMeshDifference::ASTOpMeshDifference

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshDifference.h, строка 45 · prototype

```
UE::Mutable::Private::ASTOpMeshDifference::ASTOpMeshDifference(const ASTOpMeshDifference &)
```

Явное объявление · строки 45–45

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-531293"></a>

## UE::Mutable::Private::ASTOpMeshDifference::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshDifference.h, строка 49 · function

```
EOpType UE::Mutable::Private::ASTOpMeshDifference::GetOpType() const
```

AST · строки 49–49

```
49 Возвращает EOpType::ME_DIFFERENCE
```

<a id="sym-531294"></a>

## UE::Mutable::Private::ASTOpMeshDifference::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshDifference.h, строка 50 · prototype

```
uint32 UE::Mutable::Private::ASTOpMeshDifference::Hash() const
```

[Разбор связанной реализации](symbols-0532.md#sym-531286)

<a id="sym-531295"></a>

## UE::Mutable::Private::ASTOpMeshDifference::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshDifference.h, строка 51 · prototype

```
void UE::Mutable::Private::ASTOpMeshDifference::ForEachChild(const TFunctionRef<void (ASTChild &)>)
```

[Разбор связанной реализации](symbols-0532.md#sym-531285)

<a id="sym-531296"></a>

## UE::Mutable::Private::ASTOpMeshDifference::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshDifference.h, строка 52 · prototype

```
bool UE::Mutable::Private::ASTOpMeshDifference::IsEqual(const ASTOp & otherUntyped) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531283)

<a id="sym-531297"></a>

## UE::Mutable::Private::ASTOpMeshDifference::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshDifference.h, строка 53 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpMeshDifference::Clone(MapChildFuncRef mapChild) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531284)

<a id="sym-531298"></a>

## UE::Mutable::Private::ASTOpMeshDifference::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshDifference.h, строка 54 · prototype

```
void UE::Mutable::Private::ASTOpMeshDifference::Link(FProgram & program,FLinkerOptions *)
```

[Разбор связанной реализации](symbols-0532.md#sym-531287)

<a id="sym-531299"></a>

## UE::Mutable::Private::ASTOpMeshDifference::OptimiseSink

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshDifference.h, строка 55 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpMeshDifference::OptimiseSink(const FModelOptimizationOptions &,FOptimizeSinkContext &) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531288)

<a id="sym-531300"></a>

## UE::Mutable::Private::ASTOpMeshDifference::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshDifference.h, строка 56 · prototype

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpMeshDifference::GetSourceDataDescriptor(FGetSourceDataDescriptorContext *) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531289)

<a id="sym-531301"></a>

## UE::Mutable::Private::ASTOpMeshExtractLayoutBlocks::ASTOpMeshExtractLayoutBlocks

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshExtractLayoutBlocks.cpp, строка 27 · function

```
UE::Mutable::Private::ASTOpMeshExtractLayoutBlocks::ASTOpMeshExtractLayoutBlocks()
```

AST · строки 27–30

```
28 Инициализирует — : Source(this)
29 Пустое тело функции.
```

<a id="sym-531302"></a>

## UE::Mutable::Private::ASTOpMeshExtractLayoutBlocks::~ASTOpMeshExtractLayoutBlocks

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshExtractLayoutBlocks.cpp, строка 33 · function

```
UE::Mutable::Private::ASTOpMeshExtractLayoutBlocks::~ASTOpMeshExtractLayoutBlocks()
```

Передаёт управление ASTOp::RemoveChildren без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 33–37

```
36 Вызывает ASTOp::RemoveChildren()
```

<a id="sym-531303"></a>

## UE::Mutable::Private::ASTOpMeshExtractLayoutBlocks::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshExtractLayoutBlocks.cpp, строка 40 · function

```
bool UE::Mutable::Private::ASTOpMeshExtractLayoutBlocks::IsEqual(const ASTOp & otherUntyped) const
```

AST · строки 40–48

```
42 Если (otherUntyped.GetOpType() == GetOpType())
44   Объявляет — const ASTOpMeshExtractLayoutBlocks* other = static_cast<const ASTOpMeshExtractLayoutBlocks*>(&otherUntyped);
45   Возвращает Source == other->Source && LayoutIndex == other->LayoutIndex && Blocks == other->Blocks
47 Возвращает false
```

<a id="sym-531304"></a>

## UE::Mutable::Private::ASTOpMeshExtractLayoutBlocks::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshExtractLayoutBlocks.cpp, строка 51 · function

```
UE::Mutable::Private::Ptr<ASTOp> UE::Mutable::Private::ASTOpMeshExtractLayoutBlocks::Clone(MapChildFuncRef mapChild) const
```

AST · строки 51–58

```
53 Объявляет — Ptr<ASTOpMeshExtractLayoutBlocks> n = new ASTOpMeshExtractLayoutBlocks();
54 Записывает в n->Source значение mapChild(Source.child())
55 Записывает в n->LayoutIndex значение LayoutIndex
56 Записывает в n->Blocks значение Blocks
57 Возвращает n
```

<a id="sym-531305"></a>

## UE::Mutable::Private::ASTOpMeshExtractLayoutBlocks::Assert

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshExtractLayoutBlocks.cpp, строка 61 · function

```
void UE::Mutable::Private::ASTOpMeshExtractLayoutBlocks::Assert()
```

AST · строки 61–65

```
63 Вызывает check(Blocks.Num() < std::numeric_limits<uint16>::max())
64 Вызывает ASTOp::Assert()
```

<a id="sym-531306"></a>

## UE::Mutable::Private::ASTOpMeshExtractLayoutBlocks::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshExtractLayoutBlocks.cpp, строка 68 · function

```
void UE::Mutable::Private::ASTOpMeshExtractLayoutBlocks::ForEachChild(const TFunctionRef<void (ASTChild &)> f)
```

Передаёт управление f с аргументами Source. Сам вызов записан как отдельная инструкция.

AST · строки 68–71

```
70 Вызывает f(Source)
```

<a id="sym-531307"></a>

## UE::Mutable::Private::ASTOpMeshExtractLayoutBlocks::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshExtractLayoutBlocks.cpp, строка 74 · function

```
uint32 UE::Mutable::Private::ASTOpMeshExtractLayoutBlocks::Hash() const
```

AST · строки 74–81

```
76 Объявляет — uint32 Result = GetTypeHash(GetOpType());
78 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Source))
80 Возвращает Result
```

<a id="sym-531308"></a>

## UE::Mutable::Private::ASTOpMeshExtractLayoutBlocks::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshExtractLayoutBlocks.cpp, строка 84 · function

```
void UE::Mutable::Private::ASTOpMeshExtractLayoutBlocks::Link(FProgram & Program,FLinkerOptions *)
```

AST · строки 84–104

```
87 Если (!LinkedAddress)
89   Операция — ++Program.NumOps
90   Записывает в LinkedAddress значение MakeProgramAddress(GetOpType(), Program.ByteCode.Num())
92   Вызывает AppendCode(Program.ByteCode, GetOpType())
94   Объявляет — FOperation::ADDRESS sourceAt = Source ? Source->LinkedAddress : 0;
95   Вызывает AppendCode(Program.ByteCode, sourceAt)
96   Вызывает AppendCode(Program.ByteCode, (uint16)LayoutIndex)
97   Вызывает AppendCode(Program.ByteCode, (uint16)Blocks.Num())
99   Перебор — for (uint64 Id : Blocks)
101     Вызывает AppendCode(Program.ByteCode, Id)
```

<a id="sym-531309"></a>

## UE::Mutable::Private::ASTOpMeshExtractLayoutBlocks::OptimiseSink

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshExtractLayoutBlocks.cpp, строка 107 · function

```
UE::Mutable::Private::Ptr<ASTOp> UE::Mutable::Private::ASTOpMeshExtractLayoutBlocks::OptimiseSink(const FModelOptimizationOptions &,FOptimizeSinkContext & Context) const
```

AST · строки 107–111

```
109 Объявляет — UE::Mutable::Private::Ptr<ASTOp> NewOp = Context.MeshExtractLayoutBlocksSinker.Apply(this);
110 Возвращает NewOp
```

<a id="sym-531310"></a>

## UE::Mutable::Private::ASTOpMeshExtractLayoutBlocks::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshExtractLayoutBlocks.cpp, строка 114 · function

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpMeshExtractLayoutBlocks::GetSourceDataDescriptor(FGetSourceDataDescriptorContext * Context) const
```

AST · строки 114–122

```
116 Если (Source)
118   Возвращает Source->GetSourceDataDescriptor(Context)
121 Возвращает {}
```

<a id="sym-531311"></a>

## UE::Mutable::Private::Sink_MeshExtractLayoutBlocksAST::Apply

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshExtractLayoutBlocks.cpp, строка 126 · function

```
UE::Mutable::Private::Ptr<ASTOp> UE::Mutable::Private::Sink_MeshExtractLayoutBlocksAST::Apply(const ASTOpMeshExtractLayoutBlocks * root)
```

AST · строки 126–142

```
128 Записывает в Root значение root
130 Вызывает OldToNew.Reset()
132 Записывает в InitialSource значение Root->Source.child()
133 Объявляет — UE::Mutable::Private::Ptr<ASTOp> newSource = Visit(InitialSource, Root);
136 Если (newSource != InitialSource)
138   Возвращает newSource
141 Возвращает nullptr
```

<a id="sym-531312"></a>

## UE::Mutable::Private::Sink_MeshExtractLayoutBlocksAST::Visit

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshExtractLayoutBlocks.cpp, строка 144 · function

```
UE::Mutable::Private::Ptr<ASTOp> UE::Mutable::Private::Sink_MeshExtractLayoutBlocksAST::Visit(const UE::Mutable::Private::Ptr<ASTOp> & at,const ASTOpMeshExtractLayoutBlocks * currentSinkOp)
```

AST · строки 144–297

```
146 Если (!at)
146   Возвращает nullptr
149 Объявляет — const Ptr<ASTOp>* Cached = OldToNew.Find({ at, currentSinkOp });
150 Если (Cached)
152   Возвращает *Cached
155 Объявляет — UE::Mutable::Private::Ptr<ASTOp> newAt = at;
156 Выбор ветви — switch (at->GetOpType())
159   Ветка EOpType::ME_APPLYLAYOUT
161     Объявляет — Ptr<ASTOpMeshApplyLayout> NewOp = UE::Mutable::Private::Clone<ASTOpMeshApplyLayout>(at);
162     Записывает в NewOp->Mesh значение Visit(NewOp->Mesh.child(), currentSinkOp)
163     Записывает в newAt значение NewOp
164     Выходит из ближайшего цикла или switch — break;
167   Ветка EOpType::ME_PREPARELAYOUT
169     Объявляет — ASTOpMeshPrepareLayout* SourcePrepareOp = static_cast<ASTOpMeshPrepareLayout*>(at.get());
171     Объявляет — bool bHandled = false;
174     Если (SourcePrepareOp->LayoutChannel!= currentSinkOp->LayoutIndex)
176       Записывает в newAt значение Visit(SourcePrepareOp->Mesh.child(), currentSinkOp)
177       Записывает в bHandled значение true
180     Иначе
180       Если (SourcePrepareOp->LayoutChannel == currentSinkOp->LayoutIndex)
183         Если (SourcePrepareOp->Layout && SourcePrepareOp->Layout->GetOpType() == EOpType::LA_CONSTANT)
185           Объявляет — ASTOpConstantResource* LayoutOp = static_cast<ASTOpConstantResource*>(SourcePrepareOp->Layout.child().get());
186           Объявляет — const FLayout* Layout = static_cast<const FLayout*>(LayoutOp->GetValue().Get());
189           Если (Layout && Layout->IsSingleBlockAndFull())
192             Записывает в newAt значение SourcePrepareOp
193             Записывает в bHandled значение true
198     Если (!bHandled)
200       Если (at != InitialSource)
203         Объявляет — UE::Mutable::Private::Ptr<ASTOpMeshExtractLayoutBlocks> newOp = UE::Mutable::Private::Clone<ASTOpMeshExtractLayoutBlocks>(currentSinkOp);
204         Записывает в newOp->Source значение at
205         Записывает в newAt значение newOp
208     Выходит из ближайшего цикла или switch — break;
211   Ветка EOpType::ME_ADDMETADATA
213     Объявляет — Ptr<ASTOpMeshAddMetadata> NewOp = UE::Mutable::Private::Clone<ASTOpMeshAddMetadata>(at);
214     Записывает в NewOp->Source значение Visit(NewOp->Source.child(), currentSinkOp)
215     Записывает в newAt значение NewOp
216     Выходит из ближайшего цикла или switch — break;
219   Ветка EOpType::ME_CLIPMORPHPLANE
221     Объявляет — Ptr<ASTOpMeshClipMorphPlane> NewOp = UE::Mutable::Private::Clone<ASTOpMeshClipMorphPlane>(at);
222     Записывает в NewOp->Source значение Visit(NewOp->Source.child(), currentSinkOp)
223     Записывает в newAt значение NewOp
224     Выходит из ближайшего цикла или switch — break;
227   Ветка EOpType::ME_MORPH
229     Объявляет — Ptr<ASTOpMeshMorph> NewOp = UE::Mutable::Private::Clone<ASTOpMeshMorph>(at);
230     Записывает в NewOp->Base значение Visit(NewOp->Base.child(), currentSinkOp)
231     Записывает в newAt значение NewOp
232     Выходит из ближайшего цикла или switch — break;
235   Ветка EOpType::ME_MERGE
237     Объявляет — Ptr<ASTOpMeshMerge> NewOp = UE::Mutable::Private::Clone<ASTOpMeshMerge>(at);
238     Записывает в NewOp->Base значение Visit(NewOp->Base.child(), currentSinkOp)
239     Записывает в NewOp->Added значение Visit(NewOp->Added.child(), currentSinkOp)
240     Записывает в newAt значение NewOp
241     Выходит из ближайшего цикла или switch — break;
244   Ветка EOpType::ME_APPLYPOSE
246     Объявляет — Ptr<ASTOpMeshApplyPose> NewOp = UE::Mutable::Private::Clone<ASTOpMeshApplyPose>(at);
247     Записывает в NewOp->Base значение Visit(NewOp->Base.child(), currentSinkOp)
248     Записывает в newAt значение NewOp
249     Выходит из ближайшего цикла или switch — break;
252   Ветка EOpType::ME_REMOVEMASK
255     Объявляет — Ptr<ASTOpMeshRemoveMask> newOp = UE::Mutable::Private::Clone<ASTOpMeshRemoveMask>(at);
256     Записывает в newOp->source значение Visit(newOp->source.child(), currentSinkOp)
257     Записывает в newAt значение newOp
258     Выходит из ближайшего цикла или switch — break;
261   Ветка EOpType::ME_CONDITIONAL
263     Объявляет — Ptr<ASTOpConditional> newOp = UE::Mutable::Private::Clone<ASTOpConditional>(at);
264     Записывает в newOp->yes значение Visit(newOp->yes.child(), currentSinkOp)
265     Записывает в newOp->no значение Visit(newOp->no.child(), currentSinkOp)
266     Записывает в newAt значение newOp
267     Выходит из ближайшего цикла или switch — break;
270   Ветка EOpType::ME_SWITCH
272     Объявляет — Ptr<ASTOpSwitch> newOp = UE::Mutable::Private::Clone<ASTOpSwitch>(at);
273     Записывает в newOp->Default значение Visit(newOp->Default.child(), currentSinkOp)
274     Перебор — for (ASTOpSwitch::FCase& c : newOp->Cases)
276       Записывает в c.Branch значение Visit(c.Branch.child(), currentSinkOp)
278     Записывает в newAt значение newOp
279     Выходит из ближайшего цикла или switch — break;
283   Ветка default
284     Если (at != InitialSource)
286       Объявляет — UE::Mutable::Private::Ptr<ASTOpMeshExtractLayoutBlocks> newOp = UE::Mutable::Private::Clone<ASTOpMeshExtractLayoutBlocks>(currentSinkOp);
287       Записывает в newOp->Source значение at
288       Записывает в newAt значение newOp
290     Выходит из ближайшего цикла или switch — break;
294 Вызывает OldToNew.Add({ at, currentSinkOp }, newAt)
296 Возвращает newAt
```

<a id="sym-531313"></a>

## UE::Mutable::Private::ASTOpMeshExtractLayoutBlocks::ASTOpMeshExtractLayoutBlocks

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshExtractLayoutBlocks.h, строка 34 · prototype

```
UE::Mutable::Private::ASTOpMeshExtractLayoutBlocks::ASTOpMeshExtractLayoutBlocks()
```

[Разбор связанной реализации](symbols-0532.md#sym-531301)

<a id="sym-531314"></a>

## UE::Mutable::Private::ASTOpMeshExtractLayoutBlocks::ASTOpMeshExtractLayoutBlocks

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshExtractLayoutBlocks.h, строка 35 · prototype

```
UE::Mutable::Private::ASTOpMeshExtractLayoutBlocks::ASTOpMeshExtractLayoutBlocks(const ASTOpMeshExtractLayoutBlocks &)
```

Явное объявление · строки 35–35

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-531315"></a>

## UE::Mutable::Private::ASTOpMeshExtractLayoutBlocks::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshExtractLayoutBlocks.h, строка 39 · function

```
EOpType UE::Mutable::Private::ASTOpMeshExtractLayoutBlocks::GetOpType() const
```

AST · строки 39–39

```
39 Возвращает EOpType::ME_EXTRACTLAYOUTBLOCK
```

<a id="sym-531316"></a>

## UE::Mutable::Private::ASTOpMeshExtractLayoutBlocks::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshExtractLayoutBlocks.h, строка 40 · prototype

```
uint32 UE::Mutable::Private::ASTOpMeshExtractLayoutBlocks::Hash() const
```

[Разбор связанной реализации](symbols-0532.md#sym-531307)

<a id="sym-531317"></a>

## UE::Mutable::Private::ASTOpMeshExtractLayoutBlocks::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshExtractLayoutBlocks.h, строка 41 · prototype

```
void UE::Mutable::Private::ASTOpMeshExtractLayoutBlocks::ForEachChild(const TFunctionRef<void (ASTChild &)>)
```

[Разбор связанной реализации](symbols-0532.md#sym-531306)

<a id="sym-531318"></a>

## UE::Mutable::Private::ASTOpMeshExtractLayoutBlocks::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshExtractLayoutBlocks.h, строка 42 · prototype

```
bool UE::Mutable::Private::ASTOpMeshExtractLayoutBlocks::IsEqual(const ASTOp & otherUntyped) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531303)

<a id="sym-531319"></a>

## UE::Mutable::Private::ASTOpMeshExtractLayoutBlocks::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshExtractLayoutBlocks.h, строка 43 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpMeshExtractLayoutBlocks::Clone(MapChildFuncRef mapChild) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531304)

<a id="sym-531320"></a>

## UE::Mutable::Private::ASTOpMeshExtractLayoutBlocks::Assert

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshExtractLayoutBlocks.h, строка 44 · prototype

```
void UE::Mutable::Private::ASTOpMeshExtractLayoutBlocks::Assert()
```

[Разбор связанной реализации](symbols-0532.md#sym-531305)

<a id="sym-531321"></a>

## UE::Mutable::Private::ASTOpMeshExtractLayoutBlocks::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshExtractLayoutBlocks.h, строка 45 · prototype

```
void UE::Mutable::Private::ASTOpMeshExtractLayoutBlocks::Link(FProgram & program,FLinkerOptions * Options)
```

[Разбор связанной реализации](symbols-0532.md#sym-531308)

<a id="sym-531322"></a>

## UE::Mutable::Private::ASTOpMeshExtractLayoutBlocks::OptimiseSink

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshExtractLayoutBlocks.h, строка 46 · prototype

```
UE::Mutable::Private::Ptr<ASTOp> UE::Mutable::Private::ASTOpMeshExtractLayoutBlocks::OptimiseSink(const FModelOptimizationOptions &,FOptimizeSinkContext &) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531309)

<a id="sym-531323"></a>

## UE::Mutable::Private::ASTOpMeshExtractLayoutBlocks::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshExtractLayoutBlocks.h, строка 47 · prototype

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpMeshExtractLayoutBlocks::GetSourceDataDescriptor(FGetSourceDataDescriptorContext *) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531310)

<a id="sym-531324"></a>

## UE::Mutable::Private::ASTOpMeshFormat::ASTOpMeshFormat

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshFormat.cpp, строка 34 · function

```
UE::Mutable::Private::ASTOpMeshFormat::ASTOpMeshFormat()
```

AST · строки 34–38

```
35 Инициализирует — : Source(this) , Format(this)
37 Пустое тело функции.
```

<a id="sym-531325"></a>

## UE::Mutable::Private::ASTOpMeshFormat::~ASTOpMeshFormat

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshFormat.cpp, строка 41 · function

```
UE::Mutable::Private::ASTOpMeshFormat::~ASTOpMeshFormat()
```

Передаёт управление ASTOp::RemoveChildren без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 41–45

```
44 Вызывает ASTOp::RemoveChildren()
```

<a id="sym-531326"></a>

## UE::Mutable::Private::ASTOpMeshFormat::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshFormat.cpp, строка 48 · function

```
bool UE::Mutable::Private::ASTOpMeshFormat::IsEqual(const ASTOp & otherUntyped) const
```

AST · строки 48–56

```
50 Если (otherUntyped.GetOpType() == GetOpType())
52   Объявляет — const ASTOpMeshFormat* other = static_cast<const ASTOpMeshFormat*>(&otherUntyped);
53   Возвращает Source==other->Source && Format==other->Format && Flags ==other->Flags
55 Возвращает false
```

<a id="sym-531327"></a>

## UE::Mutable::Private::ASTOpMeshFormat::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshFormat.cpp, строка 59 · function

```
uint32 UE::Mutable::Private::ASTOpMeshFormat::Hash() const
```

AST · строки 59–67

```
61 Объявляет — uint32 Result = GetTypeHash(GetOpType());
63 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Source))
64 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Format))
66 Возвращает Result
```

<a id="sym-531328"></a>

## UE::Mutable::Private::ASTOpMeshFormat::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshFormat.cpp, строка 70 · function

```
UE::Mutable::Private::Ptr<ASTOp> UE::Mutable::Private::ASTOpMeshFormat::Clone(MapChildFuncRef mapChild) const
```

AST · строки 70–78

```
72 Объявляет — UE::Mutable::Private::Ptr<ASTOpMeshFormat> n = new ASTOpMeshFormat();
73 Записывает в n->Source значение mapChild(Source.child())
74 Записывает в n->Format значение mapChild(Format.child())
75 Записывает в n->Flags значение Flags
76 Записывает в n->bOptimizeBuffers значение bOptimizeBuffers
77 Возвращает n
```

<a id="sym-531329"></a>

## UE::Mutable::Private::ASTOpMeshFormat::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshFormat.cpp, строка 81 · function

```
void UE::Mutable::Private::ASTOpMeshFormat::ForEachChild(const TFunctionRef<void (ASTChild &)> f)
```

AST · строки 81–85

```
83 Вызывает f( Source )
84 Вызывает f( Format )
```

<a id="sym-531330"></a>

## UE::Mutable::Private::ASTOpMeshFormat::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshFormat.cpp, строка 88 · function

```
void UE::Mutable::Private::ASTOpMeshFormat::Link(FProgram & Program,FLinkerOptions *)
```

AST · строки 88–119

```
91 Если (!LinkedAddress)
93   Объявляет — FOperation::MeshFormatArgs Args;
94   Вызывает FMemory::Memzero(Args)
96   Записывает в Args.Flags значение Flags
97   Если (bOptimizeBuffers)
99     Записывает в Args.Flags значение Args.Flags | FOperation::MeshFormatArgs::OptimizeBuffers
102   Если (Source)
104     Записывает в Args.source значение Source->LinkedAddress
107   Если (Format)
109     Записывает в Args.format значение Format->LinkedAddress
112   Операция — ++Program.NumOps
113   Записывает в LinkedAddress значение MakeProgramAddress(GetOpType(), Program.ByteCode.Num())
115   Вызывает AppendCode(Program.ByteCode, GetOpType())
116   Вызывает AppendCode(Program.ByteCode, Args)
```

<a id="sym-531331"></a>

## UE::Mutable::Private::ASTOpMeshFormat::OptimiseSink

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshFormat.cpp, строка 122 · function

```
UE::Mutable::Private::Ptr<ASTOp> UE::Mutable::Private::ASTOpMeshFormat::OptimiseSink(const FModelOptimizationOptions & options,FOptimizeSinkContext & context) const
```

AST · строки 122–126

```
124 Объявляет — UE::Mutable::Private::Ptr<ASTOp> at = context.MeshFormatSinker.Apply(this);
125 Возвращает at
```

<a id="sym-531332"></a>

## UE::Mutable::Private::ASTOpMeshFormat::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshFormat.cpp, строка 129 · function

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpMeshFormat::GetSourceDataDescriptor(FGetSourceDataDescriptorContext * Context) const
```

AST · строки 129–137

```
131 Если (Source)
133   Возвращает Source->GetSourceDataDescriptor(Context)
136 Возвращает {}
```

<a id="sym-531333"></a>

## UE::Mutable::Private::Sink_MeshFormatAST::Apply

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshFormat.cpp, строка 140 · function

```
UE::Mutable::Private::Ptr<ASTOp> UE::Mutable::Private::Sink_MeshFormatAST::Apply(const ASTOpMeshFormat * root)
```

AST · строки 140–156

```
142 Записывает в Root значение root
144 Вызывает OldToNew.Reset()
146 Записывает в InitialSource значение Root->Source.child()
147 Объявляет — UE::Mutable::Private::Ptr<ASTOp> newSource = Visit(InitialSource, Root);
150 Если (newSource != InitialSource)
152   Возвращает newSource
155 Возвращает nullptr
```

<a id="sym-531334"></a>

## UE::Mutable::Private::__anon19bf91960111::FindBaseMeshConstant

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshFormat.cpp, строка 161 · function

```
TManagedPtr<const FMesh> UE::Mutable::Private::__anon19bf91960111::FindBaseMeshConstant(UE::Mutable::Private::Ptr<ASTOp> at)
```

AST · строки 161–181

```
163 Объявляет — TManagedPtr<const FMesh> Result;
165 Выбор ветви — switch (at->GetOpType())
167   Ветка EOpType::ME_CONSTANT
169     Объявляет — const ASTOpConstantResource* typed = static_cast<const ASTOpConstantResource*>(at.get());
170     Записывает в Result значение StaticCastManagedPtr<const FMesh>(typed->GetValue())
171     Выходит из ближайшего цикла или switch — break;
174   Ветка default
175     Вызывает check(false)
178 Вызывает check(Result)
180 Возвращает Result
```

<a id="sym-531335"></a>

## UE::Mutable::Private::__anon19bf91960111::EnsureFormatHasSkinningBuffers

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshFormat.cpp, строка 183 · function

```
TManagedPtr<const FMesh> UE::Mutable::Private::__anon19bf91960111::EnsureFormatHasSkinningBuffers(TManagedPtr<const FMesh> & FormatMesh)
```

AST · строки 183–225

```
185 Объявляет — const FMeshBufferSet& FormatMeshVertexBuffers = FormatMesh->GetVertexBuffers();
187 Объявляет — int32 SourceSkinningBufferIndex = -1;
188 Объявляет — int32 SourceSkinningChannelIndex = -1;
191 Вызывает FormatMeshVertexBuffers.FindChannel(EMeshBufferSemantic::BoneIndices, 0, &SourceSkinningBufferIndex, &SourceSkinningChannelIndex)
193 Объявляет — bool bSourceHasSkinningData = SourceSkinningBufferIndex != -1;
195 Если (bSourceHasSkinningData)
197   Возвращает FormatMesh
200 Объявляет — TManagedPtr<FMesh> NewMesh = FormatMesh->Clone();
201 Объявляет — FMeshBufferSet& MeshBuffers = NewMesh->GetVertexBuffers();
203 Объявляет — FMeshBuffer& Buffer = MeshBuffers.Buffers.AddDefaulted_GetRef();
205 Объявляет — FMeshBufferChannel BoneIndices;
206 Записывает в BoneIndices.Semantic значение EMeshBufferSemantic::BoneIndices
207 Записывает в BoneIndices.Format значение EMeshBufferFormat::UInt16
208 Записывает в BoneIndices.SemanticIndex значение 0
209 Записывает в BoneIndices.Offset значение 0
210 Записывает в BoneIndices.ComponentCount значение MAX_TOTAL_INFLUENCES
212 Объявляет — FMeshBufferChannel BoneWeights;
213 Записывает в BoneWeights.Semantic значение EMeshBufferSemantic::BoneWeights
214 Записывает в BoneWeights.Format значение EMeshBufferFormat::NUInt16
215 Записывает в BoneWeights.SemanticIndex значение 0
216 Записывает в BoneWeights.Offset значение MAX_TOTAL_INFLUENCES*2
217 Записывает в BoneWeights.ComponentCount значение MAX_TOTAL_INFLUENCES
220 Записывает в Buffer.ElementSize значение MAX_TOTAL_INFLUENCES*4
221 Вызывает Buffer.Channels.Add(BoneIndices)
222 Вызывает Buffer.Channels.Add(BoneWeights)
224 Возвращает NewMesh
```

<a id="sym-531336"></a>

## UE::Mutable::Private::Sink_MeshFormatAST::Visit

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshFormat.cpp, строка 230 · function

```
UE::Mutable::Private::Ptr<ASTOp> UE::Mutable::Private::Sink_MeshFormatAST::Visit(const UE::Mutable::Private::Ptr<ASTOp> & at,const ASTOpMeshFormat * currentFormatOp)
```

AST · строки 230–390

```
232 Если (!at)
234   Возвращает nullptr
238 Объявляет — const Ptr<ASTOp>* Cached = OldToNew.Find({ at,currentFormatOp });
239 Если (Cached)
241   Возвращает *Cached
244 Объявляет — UE::Mutable::Private::Ptr<ASTOp> newAt = at;
245 Выбор ветви — switch (at->GetOpType())
248   Ветка EOpType::ME_APPLYLAYOUT
250     Объявляет — Ptr<ASTOpMeshApplyLayout> NewOp = UE::Mutable::Private::Clone<ASTOpMeshApplyLayout>(at);
251     Записывает в NewOp->Mesh значение Visit(NewOp->Mesh.child(), currentFormatOp)
252     Записывает в newAt значение NewOp
253     Выходит из ближайшего цикла или switch — break;
256   Ветка EOpType::ME_ADDMETADATA
258     Объявляет — Ptr<ASTOpMeshAddMetadata> newOp = UE::Mutable::Private::Clone<ASTOpMeshAddMetadata>(at);
259     Записывает в newOp->Source значение Visit(newOp->Source.child(), currentFormatOp)
260     Записывает в newAt значение newOp
261     Выходит из ближайшего цикла или switch — break;
264   Ветка EOpType::ME_CLIPMORPHPLANE
266     Объявляет — Ptr<ASTOpMeshClipMorphPlane> newOp = UE::Mutable::Private::Clone<ASTOpMeshClipMorphPlane>(at);
267     Записывает в newOp->Source значение Visit(newOp->Source.child(), currentFormatOp)
268     Записывает в newAt значение newOp
269     Выходит из ближайшего цикла или switch — break;
272   Ветка EOpType::ME_TRANSFORMWITHMESH
274     Объявляет — Ptr<ASTOpMeshTransformWithBoundingMesh> NewOp = UE::Mutable::Private::Clone<ASTOpMeshTransformWithBoundingMesh>(at);
275     Записывает в NewOp->source значение Visit(NewOp->source.child(), currentFormatOp)
280     Записывает в newAt значение NewOp
281     Выходит из ближайшего цикла или switch — break;
284   Ветка EOpType::ME_TRANSFORMWITHBONE
286     Объявляет — Ptr<ASTOpMeshTransformWithBone> NewOp = UE::Mutable::Private::Clone<ASTOpMeshTransformWithBone>(at);
287     Записывает в NewOp->SourceMesh значение Visit(NewOp->SourceMesh.child(), currentFormatOp)
288     Записывает в newAt значение NewOp
289     Выходит из ближайшего цикла или switch — break;
292   Ветка EOpType::ME_MORPH
295     Объявляет — Ptr<ASTOpMeshMorph> NewOp = UE::Mutable::Private::Clone<ASTOpMeshMorph>(at);
296     Записывает в NewOp->Base значение Visit(NewOp->Base.child(), currentFormatOp)
298     Записывает в newAt значение NewOp
299     Выходит из ближайшего цикла или switch — break;
302   Ветка EOpType::ME_MERGE
304     Объявляет — Ptr<ASTOpMeshMerge> NewOp = UE::Mutable::Private::Clone<ASTOpMeshMerge>(at);
305     Записывает в NewOp->Base значение Visit(NewOp->Base.child(), currentFormatOp)
306     Записывает в NewOp->Added значение Visit(NewOp->Added.child(), currentFormatOp)
307     Записывает в newAt значение NewOp
308     Выходит из ближайшего цикла или switch — break;
311   Ветка EOpType::ME_APPLYPOSE
313     Объявляет — TManagedPtr<const FMesh> TargetFormat = FindBaseMeshConstant(currentFormatOp->Format.child());
314     Записывает в TargetFormat значение EnsureFormatHasSkinningBuffers(TargetFormat)
316     Объявляет — Ptr<ASTOpMeshApplyPose> NewOp = UE::Mutable::Private::Clone<ASTOpMeshApplyPose>(at);
317     Объявляет — UE::Mutable::Private::Ptr<ASTOpMeshFormat> NewFormat = UE::Mutable::Private::Clone<ASTOpMeshFormat>(currentFormatOp);
319     Объявляет — UE::Mutable::Private::Ptr<ASTOpConstantResource> NewFormatConstant = new ASTOpConstantResource();
320     Записывает в NewFormatConstant->Type значение EOpType::ME_CONSTANT
321     Вызывает NewFormatConstant->SetValue(TargetFormat)
322     Записывает в NewFormatConstant->SourceDataDescriptor значение at->GetSourceDataDescriptor()
324     Записывает в NewFormat->Flags значение NewFormat->Flags | FOperation::MeshFormatArgs::OptimizeBuffers
329     Записывает в NewFormat->Format значение NewFormatConstant
331     Записывает в NewOp->Base значение Visit(NewOp->Base.child(), NewFormat.get())
333     Записывает в newAt значение NewOp
334     Выходит из ближайшего цикла или switch — break;
337   Ветка EOpType::ME_REMOVEMASK
339     Объявляет — Ptr<ASTOpMeshRemoveMask> newOp = UE::Mutable::Private::Clone<ASTOpMeshRemoveMask>(at);
340     Записывает в newOp->source значение Visit(newOp->source.child(), currentFormatOp)
341     Записывает в newAt значение newOp
342     Выходит из ближайшего цикла или switch — break;
345   Ветка EOpType::ME_CONDITIONAL
347     Объявляет — Ptr<ASTOpConditional> newOp = UE::Mutable::Private::Clone<ASTOpConditional>(at);
348     Записывает в newOp->yes значение Visit(newOp->yes.child(), currentFormatOp)
349     Записывает в newOp->no значение Visit(newOp->no.child(), currentFormatOp)
350     Записывает в newAt значение newOp
351     Выходит из ближайшего цикла или switch — break;
354   Ветка EOpType::ME_SWITCH
356     Объявляет — Ptr<ASTOpSwitch> newOp = UE::Mutable::Private::Clone<ASTOpSwitch>(at);
357     Записывает в newOp->Default значение Visit(newOp->Default.child(), currentFormatOp)
358     Перебор — for (ASTOpSwitch::FCase& c : newOp->Cases)
360       Записывает в c.Branch значение Visit(c.Branch.child(), currentFormatOp)
362     Записывает в newAt значение newOp
363     Выходит из ближайшего цикла или switch — break;
366   Ветка EOpType::ME_FORMAT
369     Выходит из ближайшего цикла или switch — break;
373   Ветка EOpType::ME_DIFFERENCE
376   Ветка default
377     Если (at != InitialSource)
379       Объявляет — UE::Mutable::Private::Ptr<ASTOpMeshFormat> newOp = UE::Mutable::Private::Clone<ASTOpMeshFormat>(currentFormatOp);
380       Записывает в newOp->Source значение at
381       Записывает в newAt значение newOp
383     Выходит из ближайшего цикла или switch — break;
387 Вызывает OldToNew.Add({ at,currentFormatOp }, newAt)
389 Возвращает newAt
```

<a id="sym-531337"></a>

## UE::Mutable::Private::ASTOpMeshFormat::ASTOpMeshFormat

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshFormat.h, строка 26 · prototype

```
UE::Mutable::Private::ASTOpMeshFormat::ASTOpMeshFormat()
```

[Разбор связанной реализации](symbols-0532.md#sym-531324)

<a id="sym-531338"></a>

## UE::Mutable::Private::ASTOpMeshFormat::ASTOpMeshFormat

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshFormat.h, строка 27 · prototype

```
UE::Mutable::Private::ASTOpMeshFormat::ASTOpMeshFormat(const ASTOpMeshFormat &)
```

Явное объявление · строки 27–27

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-531339"></a>

## UE::Mutable::Private::ASTOpMeshFormat::~ASTOpMeshFormat

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshFormat.h, строка 28 · prototype

```
UE::Mutable::Private::ASTOpMeshFormat::~ASTOpMeshFormat()
```

[Разбор связанной реализации](symbols-0532.md#sym-531325)

<a id="sym-531340"></a>

## UE::Mutable::Private::ASTOpMeshFormat::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshFormat.h, строка 30 · function

```
EOpType UE::Mutable::Private::ASTOpMeshFormat::GetOpType() const
```

AST · строки 30–30

```
30 Возвращает EOpType::ME_FORMAT
```

<a id="sym-531341"></a>

## UE::Mutable::Private::ASTOpMeshFormat::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshFormat.h, строка 31 · prototype

```
uint32 UE::Mutable::Private::ASTOpMeshFormat::Hash() const
```

[Разбор связанной реализации](symbols-0532.md#sym-531327)

<a id="sym-531342"></a>

## UE::Mutable::Private::ASTOpMeshFormat::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshFormat.h, строка 32 · prototype

```
bool UE::Mutable::Private::ASTOpMeshFormat::IsEqual(const ASTOp & otherUntyped) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531326)

<a id="sym-531343"></a>

## UE::Mutable::Private::ASTOpMeshFormat::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshFormat.h, строка 33 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpMeshFormat::Clone(MapChildFuncRef mapChild) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531328)

<a id="sym-531344"></a>

## UE::Mutable::Private::ASTOpMeshFormat::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshFormat.h, строка 34 · prototype

```
void UE::Mutable::Private::ASTOpMeshFormat::ForEachChild(const TFunctionRef<void (ASTChild &)>)
```

[Разбор связанной реализации](symbols-0532.md#sym-531329)

<a id="sym-531345"></a>

## UE::Mutable::Private::ASTOpMeshFormat::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshFormat.h, строка 35 · prototype

```
void UE::Mutable::Private::ASTOpMeshFormat::Link(FProgram & program,FLinkerOptions * Options)
```

[Разбор связанной реализации](symbols-0532.md#sym-531330)

<a id="sym-531346"></a>

## UE::Mutable::Private::ASTOpMeshFormat::OptimiseSink

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshFormat.h, строка 36 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpMeshFormat::OptimiseSink(const FModelOptimizationOptions & options,FOptimizeSinkContext & context) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531331)

<a id="sym-531347"></a>

## UE::Mutable::Private::ASTOpMeshFormat::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshFormat.h, строка 37 · prototype

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpMeshFormat::GetSourceDataDescriptor(FGetSourceDataDescriptorContext *) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531332)

<a id="sym-531348"></a>

## UE::Mutable::Private::ASTOpMeshMaskClipMesh::ASTOpMeshMaskClipMesh

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshMaskClipMesh.cpp, строка 23 · function

```
UE::Mutable::Private::ASTOpMeshMaskClipMesh::ASTOpMeshMaskClipMesh()
```

AST · строки 23–27

```
24 Инициализирует — : source(this) , clip(this)
26 Пустое тело функции.
```

<a id="sym-531349"></a>

## UE::Mutable::Private::ASTOpMeshMaskClipMesh::~ASTOpMeshMaskClipMesh

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshMaskClipMesh.cpp, строка 31 · function

```
UE::Mutable::Private::ASTOpMeshMaskClipMesh::~ASTOpMeshMaskClipMesh()
```

Передаёт управление ASTOp::RemoveChildren без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 31–35

```
34 Вызывает ASTOp::RemoveChildren()
```

<a id="sym-531350"></a>

## UE::Mutable::Private::ASTOpMeshMaskClipMesh::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshMaskClipMesh.cpp, строка 39 · function

```
bool UE::Mutable::Private::ASTOpMeshMaskClipMesh::IsEqual(const ASTOp & otherUntyped) const
```

AST · строки 39–47

```
41 Если (otherUntyped.GetOpType() == GetOpType())
43   Объявляет — const ASTOpMeshMaskClipMesh* other = static_cast<const ASTOpMeshMaskClipMesh*>(&otherUntyped);
44   Возвращает source == other->source && clip == other->clip
46 Возвращает false
```

<a id="sym-531351"></a>

## UE::Mutable::Private::ASTOpMeshMaskClipMesh::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshMaskClipMesh.cpp, строка 51 · function

```
uint32 UE::Mutable::Private::ASTOpMeshMaskClipMesh::Hash() const
```

AST · строки 51–59

```
53 Объявляет — uint32 Result = GetTypeHash(GetOpType());
55 Записывает в Result значение HashCombineFast(Result, GetTypeHash(source))
56 Записывает в Result значение HashCombineFast(Result, GetTypeHash(clip))
58 Возвращает Result
```

<a id="sym-531352"></a>

## UE::Mutable::Private::ASTOpMeshMaskClipMesh::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshMaskClipMesh.cpp, строка 63 · function

```
UE::Mutable::Private::Ptr<ASTOp> UE::Mutable::Private::ASTOpMeshMaskClipMesh::Clone(MapChildFuncRef mapChild) const
```

AST · строки 63–69

```
65 Объявляет — Ptr<ASTOpMeshMaskClipMesh> n = new ASTOpMeshMaskClipMesh();
66 Записывает в n->source значение mapChild(source.child())
67 Записывает в n->clip значение mapChild(clip.child())
68 Возвращает n
```

<a id="sym-531353"></a>

## UE::Mutable::Private::ASTOpMeshMaskClipMesh::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshMaskClipMesh.cpp, строка 73 · function

```
void UE::Mutable::Private::ASTOpMeshMaskClipMesh::ForEachChild(const TFunctionRef<void (ASTChild &)> f)
```

AST · строки 73–77

```
75 Вызывает f(source)
76 Вызывает f(clip)
```

<a id="sym-531354"></a>

## UE::Mutable::Private::ASTOpMeshMaskClipMesh::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshMaskClipMesh.cpp, строка 80 · function

```
void UE::Mutable::Private::ASTOpMeshMaskClipMesh::Link(FProgram & Program,FLinkerOptions *)
```

AST · строки 80–104

```
83 Если (!LinkedAddress)
85   Объявляет — FOperation::MeshMaskClipMeshArgs Args;
86   Вызывает FMemory::Memzero(Args)
88   Если (source)
90     Записывает в Args.source значение source->LinkedAddress
93   Если (clip)
95     Записывает в Args.clip значение clip->LinkedAddress
98   Операция — ++Program.NumOps
99   Записывает в LinkedAddress значение MakeProgramAddress(GetOpType(), Program.ByteCode.Num())
101   Вызывает AppendCode(Program.ByteCode, GetOpType())
102   Вызывает AppendCode(Program.ByteCode, Args)
```

<a id="sym-531355"></a>

## UE::Mutable::Private::__anon716218ae0111::Sink_MeshMaskClipMeshSource::Apply

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshMaskClipMesh.cpp, строка 118 · function

```
UE::Mutable::Private::Ptr<ASTOp> UE::Mutable::Private::__anon716218ae0111::Sink_MeshMaskClipMeshSource::Apply(const ASTOpMeshMaskClipMesh * root)
```

AST · строки 118–133

```
120 Записывает в Root значение root
121 Вызывает m_oldToNew.Empty()
123 Записывает в InitialSource значение root->source.child()
124 Объявляет — UE::Mutable::Private::Ptr<ASTOp> NewSource = Visit(InitialSource);
127 Если (NewSource != InitialSource)
129   Возвращает NewSource
132 Возвращает nullptr
```

<a id="sym-531356"></a>

## UE::Mutable::Private::__anon716218ae0111::Sink_MeshMaskClipMeshSource::Visit

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshMaskClipMesh.cpp, строка 142 · function

```
UE::Mutable::Private::Ptr<ASTOp> UE::Mutable::Private::__anon716218ae0111::Sink_MeshMaskClipMeshSource::Visit(const UE::Mutable::Private::Ptr<ASTOp> & at)
```

AST · строки 142–253

```
144 Если (!at)
144   Возвращает nullptr
147 Если (m_newOps.Find(at) != INDEX_NONE)
149   Возвращает at
153 Объявляет — UE::Mutable::Private::Ptr<ASTOp>* cacheIt = m_oldToNew.Find(at);
154 Если (cacheIt)
156   Возвращает *cacheIt
159 Объявляет — UE::Mutable::Private::Ptr<ASTOp> newAt = at;
160 Выбор ветви — switch (at->GetOpType())
171   Ветка EOpType::ME_REMOVEMASK
178     Объявляет — const ASTOpMeshRemoveMask* typedAt = static_cast<const ASTOpMeshRemoveMask*>(at.get());
179     Записывает в newAt значение Visit(typedAt->source.child())
180     Выходит из ближайшего цикла или switch — break;
183   Ветка EOpType::ME_PREPARELAYOUT
186     Объявляет — const ASTOpMeshPrepareLayout* typedAt = static_cast<const ASTOpMeshPrepareLayout*>(at.get());
187     Записывает в newAt значение Visit(typedAt->Mesh.child())
188     Выходит из ближайшего цикла или switch — break;
191   Ветка EOpType::ME_ADDMETADATA
193     Объявляет — Ptr<ASTOpMeshAddMetadata> newOp = UE::Mutable::Private::Clone<ASTOpMeshAddMetadata>(at);
194     Записывает в newOp->Source значение Visit(newOp->Source.child())
195     Записывает в newAt значение newOp
196     Выходит из ближайшего цикла или switch — break;
199   Ветка EOpType::ME_CONDITIONAL
205     Объявляет — Ptr<ASTOpConditional> newOp = UE::Mutable::Private::Clone<ASTOpConditional>(at);
206     Записывает в newOp->yes значение Visit(newOp->yes.child())
207     Записывает в newOp->no значение Visit(newOp->no.child())
208     Записывает в newAt значение newOp
209     Выходит из ближайшего цикла или switch — break;
212   Ветка EOpType::ME_SWITCH
215     Объявляет — Ptr<ASTOpSwitch> newOp = UE::Mutable::Private::Clone<ASTOpSwitch>(at);
216     Записывает в newOp->Default значение Visit(newOp->Default.child())
217     Перебор — for (ASTOpSwitch::FCase& c : newOp->Cases)
219       Записывает в c.Branch значение Visit(c.Branch.child())
221     Записывает в newAt значение newOp
222     Выходит из ближайшего цикла или switch — break;
236   Ветка default
239     Если (at != InitialSource)
241       Объявляет — Ptr<ASTOpMeshMaskClipMesh> newOp = UE::Mutable::Private::Clone<ASTOpMeshMaskClipMesh>(Root);
242       Записывает в newOp->source значение at
243       Записывает в newAt значение newOp
245     Выходит из ближайшего цикла или switch — break;
250 Вызывает m_oldToNew.Add(at, newAt)
252 Возвращает newAt
```

<a id="sym-531357"></a>

## UE::Mutable::Private::__anon716218ae0111::Sink_MeshMaskClipMeshClip::Apply

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshMaskClipMesh.cpp, строка 263 · function

```
UE::Mutable::Private::Ptr<ASTOp> UE::Mutable::Private::__anon716218ae0111::Sink_MeshMaskClipMeshClip::Apply(const ASTOpMeshMaskClipMesh * root)
```

AST · строки 263–278

```
265 Записывает в Root значение root
266 Вызывает m_oldToNew.Empty()
268 Записывает в m_initialClip значение root->clip.child()
269 Объявляет — UE::Mutable::Private::Ptr<ASTOp> NewClip = Visit(m_initialClip);
272 Если (NewClip != m_initialClip)
274   Возвращает NewClip
277 Возвращает nullptr
```

<a id="sym-531358"></a>

## UE::Mutable::Private::__anon716218ae0111::Sink_MeshMaskClipMeshClip::Visit

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshMaskClipMesh.cpp, строка 287 · function

```
UE::Mutable::Private::Ptr<ASTOp> UE::Mutable::Private::__anon716218ae0111::Sink_MeshMaskClipMeshClip::Visit(const UE::Mutable::Private::Ptr<ASTOp> & at)
```

AST · строки 287–359

```
289 Если (!at)
289   Возвращает nullptr
292 Если (m_newOps.Contains(at))
294   Возвращает at
298 Объявляет — UE::Mutable::Private::Ptr<ASTOp>* cacheIt = m_oldToNew.Find(at);
299 Если (cacheIt)
301   Возвращает *cacheIt
304 Объявляет — UE::Mutable::Private::Ptr<ASTOp> newAt = at;
305 Выбор ветви — switch (at->GetOpType())
308   Ветка EOpType::ME_CONDITIONAL
314     Объявляет — Ptr<ASTOpConditional> newOp = UE::Mutable::Private::Clone<ASTOpConditional>(at);
315     Записывает в newOp->yes значение Visit(newOp->yes.child())
316     Записывает в newOp->no значение Visit(newOp->no.child())
317     Записывает в newAt значение newOp
318     Выходит из ближайшего цикла или switch — break;
321   Ветка EOpType::ME_SWITCH
324     Объявляет — Ptr<ASTOpSwitch> newOp = UE::Mutable::Private::Clone<ASTOpSwitch>(at);
325     Записывает в newOp->Default значение Visit(newOp->Default.child())
326     Перебор — for (ASTOpSwitch::FCase& c : newOp->Cases)
328       Записывает в c.Branch значение Visit(c.Branch.child())
330     Записывает в newAt значение newOp
331     Выходит из ближайшего цикла или switch — break;
334   Ветка EOpType::ME_ADDMETADATA
337     Объявляет — const ASTOpMeshAddMetadata* AddOp = static_cast<const ASTOpMeshAddMetadata*>(at.get());
338     Записывает в newAt значение Visit(AddOp->Source.child())
339     Выходит из ближайшего цикла или switch — break;
342   Ветка default
345     Если (at != m_initialClip)
347       Объявляет — Ptr<ASTOpMeshMaskClipMesh> newOp = UE::Mutable::Private::Clone<ASTOpMeshMaskClipMesh>(Root);
348       Записывает в newOp->clip значение at
349       Записывает в newAt значение newOp
351     Выходит из ближайшего цикла или switch — break;
356 Вызывает m_oldToNew.Add(at, newAt)
358 Возвращает newAt
```

<a id="sym-531359"></a>

## UE::Mutable::Private::ASTOpMeshMaskClipMesh::OptimiseSink

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshMaskClipMesh.cpp, строка 366 · function

```
UE::Mutable::Private::Ptr<ASTOp> UE::Mutable::Private::ASTOpMeshMaskClipMesh::OptimiseSink(const FModelOptimizationOptions &,FOptimizeSinkContext &) const
```

AST · строки 366–383

```
371 Объявляет — Sink_MeshMaskClipMeshSource SinkerSource;
372 Объявляет — UE::Mutable::Private::Ptr<ASTOp> at = SinkerSource.Apply(this);
375 Если (!at || at == this)
378   Объявляет — Sink_MeshMaskClipMeshClip SinkerClip;
379   Записывает в at значение SinkerClip.Apply(this)
382 Возвращает at
```

<a id="sym-531360"></a>

## UE::Mutable::Private::ASTOpMeshMaskClipMesh::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshMaskClipMesh.cpp, строка 387 · function

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpMeshMaskClipMesh::GetSourceDataDescriptor(FGetSourceDataDescriptorContext * Context) const
```

AST · строки 387–395

```
389 Если (source)
391   Возвращает source->GetSourceDataDescriptor(Context)
394 Возвращает {}
```

<a id="sym-531361"></a>

## UE::Mutable::Private::ASTOpMeshMaskClipMesh::ASTOpMeshMaskClipMesh

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshMaskClipMesh.h, строка 28 · prototype

```
UE::Mutable::Private::ASTOpMeshMaskClipMesh::ASTOpMeshMaskClipMesh()
```

[Разбор связанной реализации](symbols-0532.md#sym-531348)

<a id="sym-531362"></a>

## UE::Mutable::Private::ASTOpMeshMaskClipMesh::ASTOpMeshMaskClipMesh

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshMaskClipMesh.h, строка 29 · prototype

```
UE::Mutable::Private::ASTOpMeshMaskClipMesh::ASTOpMeshMaskClipMesh(const ASTOpMeshMaskClipMesh &)
```

Явное объявление · строки 29–29

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-531363"></a>

## UE::Mutable::Private::ASTOpMeshMaskClipMesh::~ASTOpMeshMaskClipMesh

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshMaskClipMesh.h, строка 30 · prototype

```
UE::Mutable::Private::ASTOpMeshMaskClipMesh::~ASTOpMeshMaskClipMesh()
```

[Разбор связанной реализации](symbols-0532.md#sym-531349)

<a id="sym-531364"></a>

## UE::Mutable::Private::ASTOpMeshMaskClipMesh::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshMaskClipMesh.h, строка 32 · function

```
EOpType UE::Mutable::Private::ASTOpMeshMaskClipMesh::GetOpType() const
```

AST · строки 32–32

```
32 Возвращает EOpType::ME_MASKCLIPMESH
```

<a id="sym-531365"></a>

## UE::Mutable::Private::ASTOpMeshMaskClipMesh::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshMaskClipMesh.h, строка 33 · prototype

```
uint32 UE::Mutable::Private::ASTOpMeshMaskClipMesh::Hash() const
```

[Разбор связанной реализации](symbols-0532.md#sym-531351)

<a id="sym-531366"></a>

## UE::Mutable::Private::ASTOpMeshMaskClipMesh::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshMaskClipMesh.h, строка 34 · prototype

```
bool UE::Mutable::Private::ASTOpMeshMaskClipMesh::IsEqual(const ASTOp & otherUntyped) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531350)

<a id="sym-531367"></a>

## UE::Mutable::Private::ASTOpMeshMaskClipMesh::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshMaskClipMesh.h, строка 35 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpMeshMaskClipMesh::Clone(MapChildFuncRef mapChild) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531352)

<a id="sym-531368"></a>

## UE::Mutable::Private::ASTOpMeshMaskClipMesh::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshMaskClipMesh.h, строка 36 · prototype

```
void UE::Mutable::Private::ASTOpMeshMaskClipMesh::ForEachChild(const TFunctionRef<void (ASTChild &)>)
```

[Разбор связанной реализации](symbols-0532.md#sym-531353)

<a id="sym-531369"></a>

## UE::Mutable::Private::ASTOpMeshMaskClipMesh::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshMaskClipMesh.h, строка 37 · prototype

```
void UE::Mutable::Private::ASTOpMeshMaskClipMesh::Link(FProgram & program,FLinkerOptions * Options)
```

[Разбор связанной реализации](symbols-0532.md#sym-531354)

<a id="sym-531370"></a>

## UE::Mutable::Private::ASTOpMeshMaskClipMesh::OptimiseSink

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshMaskClipMesh.h, строка 38 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpMeshMaskClipMesh::OptimiseSink(const FModelOptimizationOptions &,FOptimizeSinkContext &) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531359)

<a id="sym-531371"></a>

## UE::Mutable::Private::ASTOpMeshMaskClipMesh::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshMaskClipMesh.h, строка 39 · prototype

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpMeshMaskClipMesh::GetSourceDataDescriptor(FGetSourceDataDescriptorContext *) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531360)

<a id="sym-531372"></a>

## UE::Mutable::Private::ASTOpMeshMaskClipUVMask::ASTOpMeshMaskClipUVMask

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshMaskClipUVMask.cpp, строка 23 · function

```
UE::Mutable::Private::ASTOpMeshMaskClipUVMask::ASTOpMeshMaskClipUVMask()
```

AST · строки 23–29

```
24 Инициализирует — : Source(this) , UVSource(this) , MaskImage(this) , MaskLayout(this)
28 Пустое тело функции.
```

<a id="sym-531373"></a>

## UE::Mutable::Private::ASTOpMeshMaskClipUVMask::~ASTOpMeshMaskClipUVMask

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshMaskClipUVMask.cpp, строка 33 · function

```
UE::Mutable::Private::ASTOpMeshMaskClipUVMask::~ASTOpMeshMaskClipUVMask()
```

Передаёт управление ASTOp::RemoveChildren без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 33–37

```
36 Вызывает ASTOp::RemoveChildren()
```

<a id="sym-531374"></a>

## UE::Mutable::Private::ASTOpMeshMaskClipUVMask::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshMaskClipUVMask.cpp, строка 41 · function

```
bool UE::Mutable::Private::ASTOpMeshMaskClipUVMask::IsEqual(const ASTOp & otherUntyped) const
```

AST · строки 41–53

```
43 Если (otherUntyped.GetOpType() == GetOpType())
45   Объявляет — const ASTOpMeshMaskClipUVMask* other = static_cast<const ASTOpMeshMaskClipUVMask*>(&otherUntyped);
46   Возвращает Source == other->Source && UVSource == other->UVSource && MaskImage == other->MaskImage && MaskLayout == other->MaskLayout && LayoutIndex==other->LayoutIndex
52 Возвращает false
```

<a id="sym-531375"></a>

## UE::Mutable::Private::ASTOpMeshMaskClipUVMask::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshMaskClipUVMask.cpp, строка 57 · function

```
uint32 UE::Mutable::Private::ASTOpMeshMaskClipUVMask::Hash() const
```

AST · строки 57–67

```
59 Объявляет — uint32 Result = GetTypeHash(GetOpType());
61 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Source))
62 Записывает в Result значение HashCombineFast(Result, GetTypeHash(UVSource))
63 Записывает в Result значение HashCombineFast(Result, GetTypeHash(MaskImage))
64 Записывает в Result значение HashCombineFast(Result, GetTypeHash(MaskLayout))
66 Возвращает Result
```

<a id="sym-531376"></a>

## UE::Mutable::Private::ASTOpMeshMaskClipUVMask::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshMaskClipUVMask.cpp, строка 71 · function

```
UE::Mutable::Private::Ptr<ASTOp> UE::Mutable::Private::ASTOpMeshMaskClipUVMask::Clone(MapChildFuncRef mapChild) const
```

AST · строки 71–80

```
73 Объявляет — Ptr<ASTOpMeshMaskClipUVMask> n = new ASTOpMeshMaskClipUVMask();
74 Записывает в n->Source значение mapChild(Source.child())
75 Записывает в n->UVSource значение mapChild(UVSource.child())
76 Записывает в n->MaskImage значение mapChild(MaskImage.child())
77 Записывает в n->MaskLayout значение mapChild(MaskLayout.child())
78 Записывает в n->LayoutIndex значение LayoutIndex
79 Возвращает n
```

<a id="sym-531377"></a>

## UE::Mutable::Private::ASTOpMeshMaskClipUVMask::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshMaskClipUVMask.cpp, строка 84 · function

```
void UE::Mutable::Private::ASTOpMeshMaskClipUVMask::ForEachChild(const TFunctionRef<void (ASTChild &)> f)
```

AST · строки 84–90

```
86 Вызывает f(Source)
87 Вызывает f(UVSource)
88 Вызывает f(MaskImage)
89 Вызывает f(MaskLayout)
```

<a id="sym-531378"></a>

## UE::Mutable::Private::ASTOpMeshMaskClipUVMask::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshMaskClipUVMask.cpp, строка 93 · function

```
void UE::Mutable::Private::ASTOpMeshMaskClipUVMask::Link(FProgram & Program,FLinkerOptions *)
```

AST · строки 93–129

```
96 Если (!LinkedAddress)
98   Объявляет — FOperation::MeshMaskClipUVMaskArgs Args;
99   Вызывает FMemory::Memzero(Args)
101   Если (Source)
103     Записывает в Args.Source значение Source->LinkedAddress
106   Если (UVSource)
108     Записывает в Args.UVSource значение UVSource->LinkedAddress
111   Если (MaskImage)
113     Записывает в Args.MaskImage значение MaskImage->LinkedAddress
116   Если (MaskLayout)
118     Записывает в Args.MaskLayout значение MaskLayout->LinkedAddress
121   Записывает в Args.LayoutIndex значение LayoutIndex
123   Операция — ++Program.NumOps
124   Записывает в LinkedAddress значение MakeProgramAddress(GetOpType(), Program.ByteCode.Num())
126   Вызывает AppendCode(Program.ByteCode, GetOpType())
127   Вызывает AppendCode(Program.ByteCode, Args)
```

<a id="sym-531379"></a>

## UE::Mutable::Private::__anon141801780111::Sink_MeshMaskClipUVMaskSource::Apply

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshMaskClipUVMask.cpp, строка 143 · function

```
UE::Mutable::Private::Ptr<ASTOp> UE::Mutable::Private::__anon141801780111::Sink_MeshMaskClipUVMaskSource::Apply(const ASTOpMeshMaskClipUVMask * root)
```

AST · строки 143–158

```
145 Записывает в Root значение root
146 Вызывает m_oldToNew.Empty()
148 Записывает в InitialSource значение root->Source.child()
149 Объявляет — UE::Mutable::Private::Ptr<ASTOp> NewSource = Visit(InitialSource);
152 Если (NewSource != InitialSource)
154   Возвращает NewSource
157 Возвращает nullptr
```

<a id="sym-531380"></a>

## UE::Mutable::Private::__anon141801780111::Sink_MeshMaskClipUVMaskSource::Visit

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshMaskClipUVMask.cpp, строка 167 · function

```
UE::Mutable::Private::Ptr<ASTOp> UE::Mutable::Private::__anon141801780111::Sink_MeshMaskClipUVMaskSource::Visit(const UE::Mutable::Private::Ptr<ASTOp> & at)
```

AST · строки 167–278

```
169 Если (!at)
169   Возвращает nullptr
172 Если (m_newOps.Find(at) != INDEX_NONE)
174   Возвращает at
178 Объявляет — UE::Mutable::Private::Ptr<ASTOp>* cacheIt = m_oldToNew.Find(at);
179 Если (cacheIt)
181   Возвращает *cacheIt
184 Объявляет — UE::Mutable::Private::Ptr<ASTOp> newAt = at;
185 Выбор ветви — switch (at->GetOpType())
196   Ветка EOpType::ME_REMOVEMASK
203     Объявляет — const ASTOpMeshRemoveMask* typedAt = static_cast<const ASTOpMeshRemoveMask*>(at.get());
204     Записывает в newAt значение Visit(typedAt->source.child())
205     Выходит из ближайшего цикла или switch — break;
208   Ветка EOpType::ME_ADDMETADATA
210     Объявляет — Ptr<ASTOpMeshAddMetadata> newOp = UE::Mutable::Private::Clone<ASTOpMeshAddMetadata>(at);
211     Записывает в newOp->Source значение Visit(newOp->Source.child())
212     Записывает в newAt значение newOp
213     Выходит из ближайшего цикла или switch — break;
216   Ветка EOpType::ME_PREPARELAYOUT
219     Объявляет — const ASTOpMeshPrepareLayout* typedAt = static_cast<const ASTOpMeshPrepareLayout*>(at.get());
220     Записывает в newAt значение Visit(typedAt->Mesh.child())
221     Выходит из ближайшего цикла или switch — break;
224   Ветка EOpType::ME_CONDITIONAL
230     Объявляет — Ptr<ASTOpConditional> newOp = UE::Mutable::Private::Clone<ASTOpConditional>(at);
231     Записывает в newOp->yes значение Visit(newOp->yes.child())
232     Записывает в newOp->no значение Visit(newOp->no.child())
233     Записывает в newAt значение newOp
234     Выходит из ближайшего цикла или switch — break;
237   Ветка EOpType::ME_SWITCH
240     Объявляет — Ptr<ASTOpSwitch> newOp = UE::Mutable::Private::Clone<ASTOpSwitch>(at);
241     Записывает в newOp->Default значение Visit(newOp->Default.child())
242     Перебор — for (ASTOpSwitch::FCase& c : newOp->Cases)
244       Записывает в c.Branch значение Visit(c.Branch.child())
246     Записывает в newAt значение newOp
247     Выходит из ближайшего цикла или switch — break;
261   Ветка default
264     Если (at != InitialSource)
266       Объявляет — Ptr<ASTOpMeshMaskClipUVMask> newOp = UE::Mutable::Private::Clone<ASTOpMeshMaskClipUVMask>(Root);
267       Записывает в newOp->Source значение at
268       Записывает в newAt значение newOp
270     Выходит из ближайшего цикла или switch — break;
275 Вызывает m_oldToNew.Add(at, newAt)
277 Возвращает newAt
```

<a id="sym-531381"></a>

## UE::Mutable::Private::__anon141801780111::Sink_MeshMaskClipUVMaskClip::Apply

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshMaskClipUVMask.cpp, строка 288 · function

```
UE::Mutable::Private::Ptr<ASTOp> UE::Mutable::Private::__anon141801780111::Sink_MeshMaskClipUVMaskClip::Apply(const ASTOpMeshMaskClipUVMask * root)
```

AST · строки 288–303

```
290 Записывает в Root значение root
291 Вызывает m_oldToNew.Empty()
293 Записывает в m_initialClip значение root->MaskImage.child()
294 Объявляет — UE::Mutable::Private::Ptr<ASTOp> NewClip = Visit(m_initialClip);
297 Если (NewClip != m_initialClip)
299   Возвращает NewClip
302 Возвращает nullptr
```

<a id="sym-531382"></a>

## UE::Mutable::Private::__anon141801780111::Sink_MeshMaskClipUVMaskClip::Visit

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshMaskClipUVMask.cpp, строка 312 · function

```
UE::Mutable::Private::Ptr<ASTOp> UE::Mutable::Private::__anon141801780111::Sink_MeshMaskClipUVMaskClip::Visit(const UE::Mutable::Private::Ptr<ASTOp> & at)
```

AST · строки 312–377

```
314 Если (!at)
314   Возвращает nullptr
317 Если (m_newOps.Contains(at))
319   Возвращает at
323 Объявляет — UE::Mutable::Private::Ptr<ASTOp>* cacheIt = m_oldToNew.Find(at);
324 Если (cacheIt)
326   Возвращает *cacheIt
329 Объявляет — UE::Mutable::Private::Ptr<ASTOp> newAt = at;
330 Выбор ветви — switch (at->GetOpType())
333   Ветка EOpType::ME_CONDITIONAL
339     Объявляет — Ptr<ASTOpConditional> newOp = UE::Mutable::Private::Clone<ASTOpConditional>(at);
340     Записывает в newOp->yes значение Visit(newOp->yes.child())
341     Записывает в newOp->no значение Visit(newOp->no.child())
342     Записывает в newAt значение newOp
343     Выходит из ближайшего цикла или switch — break;
346   Ветка EOpType::ME_SWITCH
349     Объявляет — Ptr<ASTOpSwitch> newOp = UE::Mutable::Private::Clone<ASTOpSwitch>(at);
350     Записывает в newOp->Default значение Visit(newOp->Default.child())
351     Перебор — for (ASTOpSwitch::FCase& c : newOp->Cases)
353       Записывает в c.Branch значение Visit(c.Branch.child())
355     Записывает в newAt значение newOp
356     Выходит из ближайшего цикла или switch — break;
360   Ветка default
363     Если (at != m_initialClip)
365       Объявляет — Ptr<ASTOpMeshMaskClipUVMask> newOp = UE::Mutable::Private::Clone<ASTOpMeshMaskClipUVMask>(Root);
366       Записывает в newOp->MaskImage значение at
367       Записывает в newAt значение newOp
369     Выходит из ближайшего цикла или switch — break;
374 Вызывает m_oldToNew.Add(at, newAt)
376 Возвращает newAt
```

<a id="sym-531383"></a>

## UE::Mutable::Private::ASTOpMeshMaskClipUVMask::OptimiseSink

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshMaskClipUVMask.cpp, строка 384 · function

```
UE::Mutable::Private::Ptr<ASTOp> UE::Mutable::Private::ASTOpMeshMaskClipUVMask::OptimiseSink(const FModelOptimizationOptions &,FOptimizeSinkContext &) const
```

AST · строки 384–401

```
389 Объявляет — Sink_MeshMaskClipUVMaskSource SinkerSource;
390 Объявляет — UE::Mutable::Private::Ptr<ASTOp> at = SinkerSource.Apply(this);
393 Если (!at || at == this)
396   Объявляет — Sink_MeshMaskClipUVMaskClip SinkerClip;
397   Записывает в at значение SinkerClip.Apply(this)
400 Возвращает at
```

<a id="sym-531384"></a>

## UE::Mutable::Private::ASTOpMeshMaskClipUVMask::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshMaskClipUVMask.cpp, строка 405 · function

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpMeshMaskClipUVMask::GetSourceDataDescriptor(FGetSourceDataDescriptorContext * Context) const
```

AST · строки 405–413

```
407 Если (Source)
409   Возвращает Source->GetSourceDataDescriptor(Context)
412 Возвращает {}
```

<a id="sym-531385"></a>

## UE::Mutable::Private::ASTOpMeshMaskClipUVMask::ASTOpMeshMaskClipUVMask

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshMaskClipUVMask.h, строка 28 · prototype

```
UE::Mutable::Private::ASTOpMeshMaskClipUVMask::ASTOpMeshMaskClipUVMask()
```

[Разбор связанной реализации](symbols-0532.md#sym-531372)

<a id="sym-531386"></a>

## UE::Mutable::Private::ASTOpMeshMaskClipUVMask::ASTOpMeshMaskClipUVMask

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshMaskClipUVMask.h, строка 29 · prototype

```
UE::Mutable::Private::ASTOpMeshMaskClipUVMask::ASTOpMeshMaskClipUVMask(const ASTOpMeshMaskClipUVMask &)
```

Явное объявление · строки 29–29

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-531387"></a>

## UE::Mutable::Private::ASTOpMeshMaskClipUVMask::~ASTOpMeshMaskClipUVMask

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshMaskClipUVMask.h, строка 30 · prototype

```
UE::Mutable::Private::ASTOpMeshMaskClipUVMask::~ASTOpMeshMaskClipUVMask()
```

[Разбор связанной реализации](symbols-0532.md#sym-531373)

<a id="sym-531388"></a>

## UE::Mutable::Private::ASTOpMeshMaskClipUVMask::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshMaskClipUVMask.h, строка 32 · function

```
EOpType UE::Mutable::Private::ASTOpMeshMaskClipUVMask::GetOpType() const
```

AST · строки 32–32

```
32 Возвращает EOpType::ME_MASKCLIPUVMASK
```

<a id="sym-531389"></a>

## UE::Mutable::Private::ASTOpMeshMaskClipUVMask::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshMaskClipUVMask.h, строка 33 · prototype

```
uint32 UE::Mutable::Private::ASTOpMeshMaskClipUVMask::Hash() const
```

[Разбор связанной реализации](symbols-0532.md#sym-531375)

<a id="sym-531390"></a>

## UE::Mutable::Private::ASTOpMeshMaskClipUVMask::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshMaskClipUVMask.h, строка 34 · prototype

```
bool UE::Mutable::Private::ASTOpMeshMaskClipUVMask::IsEqual(const ASTOp & otherUntyped) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531374)

<a id="sym-531391"></a>

## UE::Mutable::Private::ASTOpMeshMaskClipUVMask::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshMaskClipUVMask.h, строка 35 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpMeshMaskClipUVMask::Clone(MapChildFuncRef mapChild) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531376)

<a id="sym-531392"></a>

## UE::Mutable::Private::ASTOpMeshMaskClipUVMask::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshMaskClipUVMask.h, строка 36 · prototype

```
void UE::Mutable::Private::ASTOpMeshMaskClipUVMask::ForEachChild(const TFunctionRef<void (ASTChild &)>)
```

[Разбор связанной реализации](symbols-0532.md#sym-531377)

<a id="sym-531393"></a>

## UE::Mutable::Private::ASTOpMeshMaskClipUVMask::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshMaskClipUVMask.h, строка 37 · prototype

```
void UE::Mutable::Private::ASTOpMeshMaskClipUVMask::Link(FProgram & program,FLinkerOptions * Options)
```

[Разбор связанной реализации](symbols-0532.md#sym-531378)

<a id="sym-531394"></a>

## UE::Mutable::Private::ASTOpMeshMaskClipUVMask::OptimiseSink

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshMaskClipUVMask.h, строка 38 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpMeshMaskClipUVMask::OptimiseSink(const FModelOptimizationOptions &,FOptimizeSinkContext &) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531383)

<a id="sym-531395"></a>

## UE::Mutable::Private::ASTOpMeshMaskClipUVMask::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshMaskClipUVMask.h, строка 39 · prototype

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpMeshMaskClipUVMask::GetSourceDataDescriptor(FGetSourceDataDescriptorContext *) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531384)

<a id="sym-531396"></a>

## UE::Mutable::Private::ASTOpMeshMaskDiff::ASTOpMeshMaskDiff

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshMaskDiff.cpp, строка 15 · function

```
UE::Mutable::Private::ASTOpMeshMaskDiff::ASTOpMeshMaskDiff()
```

AST · строки 15–19

```
16 Инициализирует — : Source(this) , Fragment(this)
18 Пустое тело функции.
```

<a id="sym-531397"></a>

## UE::Mutable::Private::ASTOpMeshMaskDiff::~ASTOpMeshMaskDiff

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshMaskDiff.cpp, строка 22 · function

```
UE::Mutable::Private::ASTOpMeshMaskDiff::~ASTOpMeshMaskDiff()
```

Передаёт управление ASTOp::RemoveChildren без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 22–26

```
25 Вызывает ASTOp::RemoveChildren()
```

<a id="sym-531398"></a>

## UE::Mutable::Private::ASTOpMeshMaskDiff::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshMaskDiff.cpp, строка 29 · function

```
bool UE::Mutable::Private::ASTOpMeshMaskDiff::IsEqual(const ASTOp & OtherUntyped) const
```

AST · строки 29–38

```
31 Если (OtherUntyped.GetOpType()==GetOpType())
33   Объявляет — const ASTOpMeshMaskDiff* Other = static_cast<const ASTOpMeshMaskDiff*>(&OtherUntyped);
34   Возвращает Source == Other->Source && Fragment == Other->Fragment
37 Возвращает false
```

<a id="sym-531399"></a>

## UE::Mutable::Private::ASTOpMeshMaskDiff::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshMaskDiff.cpp, строка 41 · function

```
uint32 UE::Mutable::Private::ASTOpMeshMaskDiff::Hash() const
```

AST · строки 41–49

```
43 Объявляет — uint32 Result = GetTypeHash(GetOpType());
45 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Source))
46 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Fragment))
48 Возвращает Result
```

<a id="sym-531400"></a>

## UE::Mutable::Private::ASTOpMeshMaskDiff::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshMaskDiff.cpp, строка 52 · function

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpMeshMaskDiff::Clone(MapChildFuncRef MapChild) const
```

AST · строки 52–58

```
54 Объявляет — Ptr<ASTOpMeshMaskDiff> New = new ASTOpMeshMaskDiff();
55 Записывает в New->Source значение MapChild(Source.child())
56 Записывает в New->Fragment значение MapChild(Fragment.child())
57 Возвращает New
```

<a id="sym-531401"></a>

## UE::Mutable::Private::ASTOpMeshMaskDiff::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshMaskDiff.cpp, строка 61 · function

```
void UE::Mutable::Private::ASTOpMeshMaskDiff::ForEachChild(const TFunctionRef<void (ASTChild &)> Func)
```

AST · строки 61–65

```
63 Вызывает Func(Source)
64 Вызывает Func(Fragment)
```

<a id="sym-531402"></a>

## UE::Mutable::Private::ASTOpMeshMaskDiff::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshMaskDiff.cpp, строка 68 · function

```
void UE::Mutable::Private::ASTOpMeshMaskDiff::Link(FProgram & Program,FLinkerOptions *)
```

AST · строки 68–92

```
71 Если (!LinkedAddress)
73   Объявляет — FOperation::MeshMaskDiffArgs Args;
74   Вызывает FMemory::Memzero(Args)
76   Если (Source)
78     Записывает в Args.Source значение Source->LinkedAddress
81   Если (Fragment)
83     Записывает в Args.Fragment значение Fragment->LinkedAddress
86   Операция — ++Program.NumOps
87   Записывает в LinkedAddress значение MakeProgramAddress(GetOpType(), Program.ByteCode.Num())
89   Вызывает AppendCode(Program.ByteCode, GetOpType())
90   Вызывает AppendCode(Program.ByteCode, Args)
```

<a id="sym-531403"></a>

## UE::Mutable::Private::ASTOpMeshMaskDiff::OptimiseSemantic

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshMaskDiff.cpp, строка 95 · function

```
UE::Mutable::Private::Ptr<ASTOp> UE::Mutable::Private::ASTOpMeshMaskDiff::OptimiseSemantic(const FModelOptimizationOptions &,int32 Pass) const
```

AST · строки 95–196

```
97 Если (!Fragment)
99   Возвращает nullptr
102 Объявляет — UE::Mutable::Private::Ptr<ASTOp> ResultOp;
104 Объявляет — EOpType FragmentType = Fragment->GetOpType();
105 Выбор ветви — switch (FragmentType)
108   Ветка EOpType::ME_ADDMETADATA
111     Объявляет — const ASTOpMeshAddMetadata* Add = static_cast<const ASTOpMeshAddMetadata*>(Fragment.child().get());
113     Объявляет — Ptr<ASTOpMeshMaskDiff> NewAt = UE::Mutable::Private::Clone<ASTOpMeshMaskDiff>(this);
114     Записывает в NewAt->Fragment значение Add->Source.child()
115     Записывает в ResultOp значение NewAt
116     Выходит из ближайшего цикла или switch — break;
119   Ветка EOpType::ME_PREPARELAYOUT
122     Объявляет — const ASTOpMeshPrepareLayout* Prepare = static_cast<const ASTOpMeshPrepareLayout*>(Source.child().get());
124     Объявляет — Ptr<ASTOpMeshMaskDiff> NewAt = UE::Mutable::Private::Clone<ASTOpMeshMaskDiff>(this);
125     Записывает в NewAt->Source значение Prepare->Mesh.child()
126     Записывает в ResultOp значение NewAt
127     Выходит из ближайшего цикла или switch — break;
130   Ветка EOpType::ME_SWITCH
133     Объявляет — Ptr<ASTOpSwitch> NewOp = UE::Mutable::Private::Clone<ASTOpSwitch>(Fragment.child().get());
135     Если (NewOp->Default)
137       Объявляет — Ptr<ASTOpMeshMaskDiff> defOp = UE::Mutable::Private::Clone<ASTOpMeshMaskDiff>(this);
138       Записывает в defOp->Fragment значение NewOp->Default.child()
139       Записывает в NewOp->Default значение defOp
143     Цикл — for (int32 v = 0; v < NewOp->Cases.Num(); ++v)
145       Если (NewOp->Cases[v].Branch)
147         Объявляет — Ptr<ASTOpMeshMaskDiff> bOp = UE::Mutable::Private::Clone<ASTOpMeshMaskDiff>(this);
148         Записывает в bOp->Fragment значение NewOp->Cases[v].Branch.child()
149         Записывает в NewOp->Cases[v].Branch значение bOp
153     Записывает в ResultOp значение NewOp
154     Выходит из ближайшего цикла или switch — break;
157   Ветка default
158     Выходит из ближайшего цикла или switch — break;
162 Если (!ResultOp && Source)
164   Объявляет — EOpType SourceType = Source->GetOpType();
165   Выбор ветви — switch (SourceType)
168     Ветка EOpType::ME_ADDMETADATA
171       Объявляет — const ASTOpMeshAddMetadata* Add = static_cast<const ASTOpMeshAddMetadata*>(Source.child().get());
173       Объявляет — Ptr<ASTOpMeshMaskDiff> NewAt = UE::Mutable::Private::Clone<ASTOpMeshMaskDiff>(this);
174       Записывает в NewAt->Source значение Add->Source.child()
175       Записывает в ResultOp значение NewAt
176       Выходит из ближайшего цикла или switch — break;
179     Ветка EOpType::ME_PREPARELAYOUT
182       Объявляет — const ASTOpMeshPrepareLayout* Prepare = static_cast<const ASTOpMeshPrepareLayout*>(Source.child().get());
184       Объявляет — Ptr<ASTOpMeshMaskDiff> NewAt = UE::Mutable::Private::Clone<ASTOpMeshMaskDiff>(this);
185       Записывает в NewAt->Source значение Prepare->Mesh.child()
186       Записывает в ResultOp значение NewAt
187       Выходит из ближайшего цикла или switch — break;
190     Ветка default
191       Выходит из ближайшего цикла или switch — break;
195 Возвращает ResultOp
```

<a id="sym-531404"></a>

## UE::Mutable::Private::ASTOpMeshMaskDiff::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshMaskDiff.cpp, строка 199 · function

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpMeshMaskDiff::GetSourceDataDescriptor(FGetSourceDataDescriptorContext * Context) const
```

AST · строки 199–207

```
201 Если (Source)
203   Возвращает Source->GetSourceDataDescriptor(Context)
206 Возвращает {}
```

<a id="sym-531405"></a>

## UE::Mutable::Private::ASTOpMeshMaskDiff::ASTOpMeshMaskDiff

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshMaskDiff.h, строка 24 · prototype

```
UE::Mutable::Private::ASTOpMeshMaskDiff::ASTOpMeshMaskDiff()
```

[Разбор связанной реализации](symbols-0532.md#sym-531396)

<a id="sym-531406"></a>

## UE::Mutable::Private::ASTOpMeshMaskDiff::ASTOpMeshMaskDiff

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshMaskDiff.h, строка 25 · prototype

```
UE::Mutable::Private::ASTOpMeshMaskDiff::ASTOpMeshMaskDiff(const ASTOpMeshMaskDiff &)
```

Явное объявление · строки 25–25

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-531407"></a>

## UE::Mutable::Private::ASTOpMeshMaskDiff::~ASTOpMeshMaskDiff

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshMaskDiff.h, строка 26 · prototype

```
UE::Mutable::Private::ASTOpMeshMaskDiff::~ASTOpMeshMaskDiff()
```

[Разбор связанной реализации](symbols-0532.md#sym-531397)

<a id="sym-531408"></a>

## UE::Mutable::Private::ASTOpMeshMaskDiff::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshMaskDiff.h, строка 29 · function

```
EOpType UE::Mutable::Private::ASTOpMeshMaskDiff::GetOpType() const
```

AST · строки 29–29

```
29 Возвращает EOpType::ME_MASKDIFF
```

<a id="sym-531409"></a>

## UE::Mutable::Private::ASTOpMeshMaskDiff::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshMaskDiff.h, строка 30 · prototype

```
uint32 UE::Mutable::Private::ASTOpMeshMaskDiff::Hash() const
```

[Разбор связанной реализации](symbols-0532.md#sym-531399)

<a id="sym-531410"></a>

## UE::Mutable::Private::ASTOpMeshMaskDiff::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshMaskDiff.h, строка 31 · prototype

```
bool UE::Mutable::Private::ASTOpMeshMaskDiff::IsEqual(const ASTOp &) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531398)

<a id="sym-531411"></a>

## UE::Mutable::Private::ASTOpMeshMaskDiff::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshMaskDiff.h, строка 32 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpMeshMaskDiff::Clone(MapChildFuncRef) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531400)

<a id="sym-531412"></a>

## UE::Mutable::Private::ASTOpMeshMaskDiff::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshMaskDiff.h, строка 33 · prototype

```
void UE::Mutable::Private::ASTOpMeshMaskDiff::ForEachChild(const TFunctionRef<void (ASTChild &)>)
```

[Разбор связанной реализации](symbols-0532.md#sym-531401)

<a id="sym-531413"></a>

## UE::Mutable::Private::ASTOpMeshMaskDiff::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshMaskDiff.h, строка 34 · prototype

```
void UE::Mutable::Private::ASTOpMeshMaskDiff::Link(FProgram &,FLinkerOptions *)
```

[Разбор связанной реализации](symbols-0532.md#sym-531402)

<a id="sym-531414"></a>

## UE::Mutable::Private::ASTOpMeshMaskDiff::OptimiseSemantic

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshMaskDiff.h, строка 35 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpMeshMaskDiff::OptimiseSemantic(const FModelOptimizationOptions &,int32 Pass) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531403)

<a id="sym-531415"></a>

## UE::Mutable::Private::ASTOpMeshMaskDiff::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshMaskDiff.h, строка 36 · prototype

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpMeshMaskDiff::GetSourceDataDescriptor(FGetSourceDataDescriptorContext *) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531404)

<a id="sym-531416"></a>

## UE::Mutable::Private::ASTOpMeshMerge::ASTOpMeshMerge

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshMerge.cpp, строка 13 · function

```
UE::Mutable::Private::ASTOpMeshMerge::ASTOpMeshMerge()
```

AST · строки 13–17

```
14 Инициализирует — : Base(this) , Added(this)
16 Пустое тело функции.
```

<a id="sym-531417"></a>

## UE::Mutable::Private::ASTOpMeshMerge::~ASTOpMeshMerge

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshMerge.cpp, строка 20 · function

```
UE::Mutable::Private::ASTOpMeshMerge::~ASTOpMeshMerge()
```

Передаёт управление ASTOp::RemoveChildren без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 20–24

```
23 Вызывает ASTOp::RemoveChildren()
```

<a id="sym-531418"></a>

## UE::Mutable::Private::ASTOpMeshMerge::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshMerge.cpp, строка 27 · function

```
bool UE::Mutable::Private::ASTOpMeshMerge::IsEqual(const ASTOp & OtherUntyped) const
```

AST · строки 27–37

```
29 Если (OtherUntyped.GetOpType()==GetOpType())
31   Объявляет — const ASTOpMeshMerge* Other = static_cast<const ASTOpMeshMerge*>(&OtherUntyped);
32   Возвращает Base == Other->Base && Added == Other->Added && NewSurfaceID == Other->NewSurfaceID
36 Возвращает false
```

<a id="sym-531419"></a>

## UE::Mutable::Private::ASTOpMeshMerge::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshMerge.cpp, строка 40 · function

```
uint32 UE::Mutable::Private::ASTOpMeshMerge::Hash() const
```

AST · строки 40–49

```
42 Объявляет — uint32 Result = GetTypeHash(GetOpType());
44 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Base))
45 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Added))
46 Записывает в Result значение HashCombineFast(Result, GetTypeHash(NewSurfaceID))
48 Возвращает Result
```

<a id="sym-531420"></a>

## UE::Mutable::Private::ASTOpMeshMerge::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshMerge.cpp, строка 52 · function

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpMeshMerge::Clone(MapChildFuncRef MapChild) const
```

AST · строки 52–59

```
54 Объявляет — Ptr<ASTOpMeshMerge> New = new ASTOpMeshMerge();
55 Записывает в New->Base значение MapChild(Base.child())
56 Записывает в New->Added значение MapChild(Added.child())
57 Записывает в New->NewSurfaceID значение NewSurfaceID
58 Возвращает New
```

<a id="sym-531421"></a>

## UE::Mutable::Private::ASTOpMeshMerge::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshMerge.cpp, строка 62 · function

```
void UE::Mutable::Private::ASTOpMeshMerge::ForEachChild(const TFunctionRef<void (ASTChild &)> Func)
```

AST · строки 62–66

```
64 Вызывает Func(Base)
65 Вызывает Func(Added)
```

<a id="sym-531422"></a>

## UE::Mutable::Private::ASTOpMeshMerge::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshMerge.cpp, строка 69 · function

```
void UE::Mutable::Private::ASTOpMeshMerge::Link(FProgram & Program,FLinkerOptions *)
```

AST · строки 69–95

```
72 Если (!LinkedAddress)
74   Объявляет — FOperation::MeshMergeArgs Args;
75   Вызывает FMemory::Memzero(Args)
77   Если (Base)
79     Записывает в Args.Base значение Base->LinkedAddress
82   Если (Added)
84     Записывает в Args.Added значение Added->LinkedAddress
87   Записывает в Args.NewSurfaceID значение NewSurfaceID
89   Операция — ++Program.NumOps
90   Записывает в LinkedAddress значение MakeProgramAddress(GetOpType(), Program.ByteCode.Num())
92   Вызывает AppendCode(Program.ByteCode, GetOpType())
93   Вызывает AppendCode(Program.ByteCode, Args)
```

<a id="sym-531423"></a>

## UE::Mutable::Private::ASTOpMeshMerge::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshMerge.cpp, строка 98 · function

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpMeshMerge::GetSourceDataDescriptor(FGetSourceDataDescriptorContext * Context) const
```

AST · строки 98–106

```
100 Если (Base)
102   Возвращает Base->GetSourceDataDescriptor(Context)
105 Возвращает {}
```

<a id="sym-531424"></a>

## UE::Mutable::Private::ASTOpMeshMerge::ASTOpMeshMerge

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshMerge.h, строка 26 · prototype

```
UE::Mutable::Private::ASTOpMeshMerge::ASTOpMeshMerge()
```

[Разбор связанной реализации](symbols-0532.md#sym-531416)

<a id="sym-531425"></a>

## UE::Mutable::Private::ASTOpMeshMerge::ASTOpMeshMerge

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshMerge.h, строка 27 · prototype

```
UE::Mutable::Private::ASTOpMeshMerge::ASTOpMeshMerge(const ASTOpMeshMerge &)
```

Явное объявление · строки 27–27

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-531426"></a>

## UE::Mutable::Private::ASTOpMeshMerge::~ASTOpMeshMerge

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshMerge.h, строка 28 · prototype

```
UE::Mutable::Private::ASTOpMeshMerge::~ASTOpMeshMerge()
```

[Разбор связанной реализации](symbols-0532.md#sym-531417)

<a id="sym-531427"></a>

## UE::Mutable::Private::ASTOpMeshMerge::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshMerge.h, строка 31 · function

```
EOpType UE::Mutable::Private::ASTOpMeshMerge::GetOpType() const
```

AST · строки 31–31

```
31 Возвращает EOpType::ME_MERGE
```

<a id="sym-531428"></a>

## UE::Mutable::Private::ASTOpMeshMerge::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshMerge.h, строка 32 · prototype

```
uint32 UE::Mutable::Private::ASTOpMeshMerge::Hash() const
```

[Разбор связанной реализации](symbols-0532.md#sym-531419)

<a id="sym-531429"></a>

## UE::Mutable::Private::ASTOpMeshMerge::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshMerge.h, строка 33 · prototype

```
bool UE::Mutable::Private::ASTOpMeshMerge::IsEqual(const ASTOp &) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531418)

<a id="sym-531430"></a>

## UE::Mutable::Private::ASTOpMeshMerge::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshMerge.h, строка 34 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpMeshMerge::Clone(MapChildFuncRef) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531420)

<a id="sym-531431"></a>

## UE::Mutable::Private::ASTOpMeshMerge::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshMerge.h, строка 35 · prototype

```
void UE::Mutable::Private::ASTOpMeshMerge::ForEachChild(const TFunctionRef<void (ASTChild &)>)
```

[Разбор связанной реализации](symbols-0532.md#sym-531421)

<a id="sym-531432"></a>

## UE::Mutable::Private::ASTOpMeshMerge::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshMerge.h, строка 36 · prototype

```
void UE::Mutable::Private::ASTOpMeshMerge::Link(FProgram &,FLinkerOptions *)
```

[Разбор связанной реализации](symbols-0532.md#sym-531422)

<a id="sym-531433"></a>

## UE::Mutable::Private::ASTOpMeshMerge::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshMerge.h, строка 37 · prototype

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpMeshMerge::GetSourceDataDescriptor(FGetSourceDataDescriptorContext *) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531423)

<a id="sym-531434"></a>

## UE::Mutable::Private::ASTOpMeshMorph::ASTOpMeshMorph

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshMorph.cpp, строка 16 · function

```
UE::Mutable::Private::ASTOpMeshMorph::ASTOpMeshMorph()
```

AST · строки 16–19

```
17 Инициализирует — : Factor(this), Base(this)
18 Пустое тело функции.
```

<a id="sym-531435"></a>

## UE::Mutable::Private::ASTOpMeshMorph::~ASTOpMeshMorph

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshMorph.cpp, строка 23 · function

```
UE::Mutable::Private::ASTOpMeshMorph::~ASTOpMeshMorph()
```

Передаёт управление ASTOp::RemoveChildren без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 23–27

```
26 Вызывает ASTOp::RemoveChildren()
```

<a id="sym-531436"></a>

## UE::Mutable::Private::ASTOpMeshMorph::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshMorph.cpp, строка 31 · function

```
bool UE::Mutable::Private::ASTOpMeshMorph::IsEqual(const ASTOp & OtherUntyped) const
```

AST · строки 31–39

```
33 Если (OtherUntyped.GetOpType() == GetOpType())
35   Объявляет — const ASTOpMeshMorph* Other = static_cast<const ASTOpMeshMorph*>(&OtherUntyped);
36   Возвращает Name == Other->Name && Factor == Other->Factor && Base == Other->Base
38 Возвращает false
```

<a id="sym-531437"></a>

## UE::Mutable::Private::ASTOpMeshMorph::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshMorph.cpp, строка 43 · function

```
UE::Mutable::Private::Ptr<ASTOp> UE::Mutable::Private::ASTOpMeshMorph::Clone(MapChildFuncRef MapChild) const
```

AST · строки 43–50

```
45 Объявляет — Ptr<ASTOpMeshMorph> New = new ASTOpMeshMorph();
46 Записывает в New->Name значение Name
47 Записывает в New->Factor значение MapChild(Factor.child())
48 Записывает в New->Base значение MapChild(Base.child())
49 Возвращает New
```

<a id="sym-531438"></a>

## UE::Mutable::Private::ASTOpMeshMorph::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshMorph.cpp, строка 54 · function

```
void UE::Mutable::Private::ASTOpMeshMorph::ForEachChild(const TFunctionRef<void (ASTChild &)> Func)
```

AST · строки 54–58

```
56 Вызывает Func(Factor)
57 Вызывает Func(Base)
```

<a id="sym-531439"></a>

## UE::Mutable::Private::ASTOpMeshMorph::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshMorph.cpp, строка 62 · function

```
uint32 UE::Mutable::Private::ASTOpMeshMorph::Hash() const
```

AST · строки 62–71

```
64 Объявляет — uint32 Result = GetTypeHash(GetOpType());
66 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Name))
67 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Factor))
68 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Base))
70 Возвращает Result
```

<a id="sym-531440"></a>

## UE::Mutable::Private::ASTOpMeshMorph::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshMorph.cpp, строка 75 · function

```
void UE::Mutable::Private::ASTOpMeshMorph::Link(FProgram & Program,FLinkerOptions *)
```

AST · строки 75–93

```
78 Если (!LinkedAddress)
80   Объявляет — FOperation::MeshMorphArgs Args;
81   Вызывает FMemory::Memzero(Args)
84   Записывает в Args.Name значение Program.AddConstant(Name.ToString())
85   Записывает в Args.Base значение Base ? Base->LinkedAddress : 0
86   Записывает в Args.Factor значение Factor ? Factor->LinkedAddress : 0
88   Записывает в LinkedAddress значение MakeProgramAddress(GetOpType(), Program.ByteCode.Num())
89   Вызывает AppendCode(Program.ByteCode, GetOpType())
90   Вызывает AppendCode(Program.ByteCode, Args)
```

<a id="sym-531441"></a>

## UE::Mutable::Private::ASTOpMeshMorph::OptimiseSink

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshMorph.cpp, строка 97 · function

```
UE::Mutable::Private::Ptr<ASTOp> UE::Mutable::Private::ASTOpMeshMorph::OptimiseSink(const FModelOptimizationOptions &,FOptimizeSinkContext &) const
```

AST · строки 97–133

```
99 Объявляет — Ptr<ASTOp> NewOp;
101 Если (!Base.child())
103   Возвращает nullptr
107 Объявляет — EOpType BaseType = Base.child()->GetOpType();
108 Выбор ветви — switch (BaseType)
111   Ветка EOpType::ME_ADDMETADATA
114     Объявляет — Ptr<ASTOpMeshAddMetadata> NewAddMetadata = UE::Mutable::Private::Clone<ASTOpMeshAddMetadata>(Base.child());
116     Если (NewAddMetadata->Source)
118       Объявляет — Ptr<ASTOpMeshMorph> New = UE::Mutable::Private::Clone<ASTOpMeshMorph>(this);
119       Записывает в New->Base значение NewAddMetadata->Source.child()
120       Записывает в NewAddMetadata->Source значение New
123     Записывает в NewOp значение NewAddMetadata
124     Выходит из ближайшего цикла или switch — break;
127   Ветка default
128     Выходит из ближайшего цикла или switch — break;
132 Возвращает NewOp
```

<a id="sym-531442"></a>

## UE::Mutable::Private::ASTOpMeshMorph::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshMorph.cpp, строка 137 · function

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpMeshMorph::GetSourceDataDescriptor(FGetSourceDataDescriptorContext * Context) const
```

AST · строки 137–145

```
139 Если (Base)
141   Возвращает Base->GetSourceDataDescriptor(Context)
144 Возвращает {}
```

<a id="sym-531443"></a>

## UE::Mutable::Private::ASTOpMeshMorph::ASTOpMeshMorph

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshMorph.h, строка 31 · prototype

```
UE::Mutable::Private::ASTOpMeshMorph::ASTOpMeshMorph()
```

[Разбор связанной реализации](symbols-0532.md#sym-531434)

<a id="sym-531444"></a>

## UE::Mutable::Private::ASTOpMeshMorph::ASTOpMeshMorph

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshMorph.h, строка 32 · prototype

```
UE::Mutable::Private::ASTOpMeshMorph::ASTOpMeshMorph(const ASTOpMeshMorph &)
```

Явное объявление · строки 32–32

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-531445"></a>

## UE::Mutable::Private::ASTOpMeshMorph::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshMorph.h, строка 36 · function

```
EOpType UE::Mutable::Private::ASTOpMeshMorph::GetOpType() const
```

AST · строки 36–36

```
36 Возвращает EOpType::ME_MORPH
```

<a id="sym-531446"></a>

## UE::Mutable::Private::ASTOpMeshMorph::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshMorph.h, строка 37 · prototype

```
uint32 UE::Mutable::Private::ASTOpMeshMorph::Hash() const
```

[Разбор связанной реализации](symbols-0532.md#sym-531439)

<a id="sym-531447"></a>

## UE::Mutable::Private::ASTOpMeshMorph::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshMorph.h, строка 38 · prototype

```
void UE::Mutable::Private::ASTOpMeshMorph::ForEachChild(const TFunctionRef<void (ASTChild &)>)
```

[Разбор связанной реализации](symbols-0532.md#sym-531438)

<a id="sym-531448"></a>

## UE::Mutable::Private::ASTOpMeshMorph::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshMorph.h, строка 39 · prototype

```
bool UE::Mutable::Private::ASTOpMeshMorph::IsEqual(const ASTOp & otherUntyped) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531436)

<a id="sym-531449"></a>

## UE::Mutable::Private::ASTOpMeshMorph::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshMorph.h, строка 40 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpMeshMorph::Clone(MapChildFuncRef mapChild) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531437)

<a id="sym-531450"></a>

## UE::Mutable::Private::ASTOpMeshMorph::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshMorph.h, строка 41 · prototype

```
void UE::Mutable::Private::ASTOpMeshMorph::Link(FProgram & program,FLinkerOptions *)
```

[Разбор связанной реализации](symbols-0532.md#sym-531440)

<a id="sym-531451"></a>

## UE::Mutable::Private::ASTOpMeshMorph::OptimiseSink

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshMorph.h, строка 42 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpMeshMorph::OptimiseSink(const FModelOptimizationOptions &,FOptimizeSinkContext &) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531441)

<a id="sym-531452"></a>

## UE::Mutable::Private::ASTOpMeshMorph::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshMorph.h, строка 43 · prototype

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpMeshMorph::GetSourceDataDescriptor(FGetSourceDataDescriptorContext *) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531442)

<a id="sym-531453"></a>

## UE::Mutable::Private::ASTOpMeshPrepareLayout::ASTOpMeshPrepareLayout

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshPrepareLayout.cpp, строка 14 · function

```
UE::Mutable::Private::ASTOpMeshPrepareLayout::ASTOpMeshPrepareLayout()
```

AST · строки 14–18

```
15 Инициализирует — : Mesh(this) , Layout(this)
17 Пустое тело функции.
```

<a id="sym-531454"></a>

## UE::Mutable::Private::ASTOpMeshPrepareLayout::~ASTOpMeshPrepareLayout

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshPrepareLayout.cpp, строка 21 · function

```
UE::Mutable::Private::ASTOpMeshPrepareLayout::~ASTOpMeshPrepareLayout()
```

Передаёт управление ASTOp::RemoveChildren без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 21–25

```
24 Вызывает ASTOp::RemoveChildren()
```

<a id="sym-531455"></a>

## UE::Mutable::Private::ASTOpMeshPrepareLayout::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshPrepareLayout.cpp, строка 28 · function

```
bool UE::Mutable::Private::ASTOpMeshPrepareLayout::IsEqual(const ASTOp & OtherUntyped) const
```

AST · строки 28–42

```
30 Если (OtherUntyped.GetOpType()==GetOpType())
32   Объявляет — const ASTOpMeshPrepareLayout* Other = static_cast<const ASTOpMeshPrepareLayout*>(&OtherUntyped);
33   Возвращает Mesh == Other->Mesh && Layout == Other->Layout && LayoutChannel == Other->LayoutChannel && bUseAbsoluteBlockIds == Other->bUseAbsoluteBlockIds && bNormalizeUVs == Other->bNormalizeUVs && bClampUVIslands == Other->bClampUVIslands && bEnsureAllVerticesHaveLayoutBlock == Other->bEnsureAllVerticesHaveLayoutBlock
41 Возвращает false
```

<a id="sym-531456"></a>

## UE::Mutable::Private::ASTOpMeshPrepareLayout::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshPrepareLayout.cpp, строка 45 · function

```
uint32 UE::Mutable::Private::ASTOpMeshPrepareLayout::Hash() const
```

AST · строки 45–54

```
47 Объявляет — uint32 Result = GetTypeHash(GetOpType());
49 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Mesh))
50 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Layout))
51 Записывает в Result значение HashCombineFast(Result, GetTypeHash(bUseAbsoluteBlockIds))
53 Возвращает Result
```

<a id="sym-531457"></a>

## UE::Mutable::Private::ASTOpMeshPrepareLayout::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshPrepareLayout.cpp, строка 57 · function

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpMeshPrepareLayout::Clone(MapChildFuncRef MapChild) const
```

AST · строки 57–68

```
59 Объявляет — Ptr<ASTOpMeshPrepareLayout> New = new ASTOpMeshPrepareLayout();
60 Записывает в New->Mesh значение MapChild(Mesh.child())
61 Записывает в New->Layout значение MapChild(Layout.child())
62 Записывает в New->LayoutChannel значение LayoutChannel
63 Записывает в New->bUseAbsoluteBlockIds значение bUseAbsoluteBlockIds
64 Записывает в New->bNormalizeUVs значение bNormalizeUVs
65 Записывает в New->bClampUVIslands значение bClampUVIslands
66 Записывает в New->bEnsureAllVerticesHaveLayoutBlock значение bEnsureAllVerticesHaveLayoutBlock
67 Возвращает New
```

<a id="sym-531458"></a>

## UE::Mutable::Private::ASTOpMeshPrepareLayout::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshPrepareLayout.cpp, строка 71 · function

```
void UE::Mutable::Private::ASTOpMeshPrepareLayout::ForEachChild(const TFunctionRef<void (ASTChild &)> Func)
```

AST · строки 71–75

```
73 Вызывает Func(Mesh)
74 Вызывает Func(Layout)
```

<a id="sym-531459"></a>

## UE::Mutable::Private::ASTOpMeshPrepareLayout::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshPrepareLayout.cpp, строка 78 · function

```
void UE::Mutable::Private::ASTOpMeshPrepareLayout::Link(FProgram & Program,FLinkerOptions *)
```

AST · строки 78–108

```
81 Если (!LinkedAddress)
83   Объявляет — FOperation::MeshPrepareLayoutArgs Args;
84   Вызывает FMemory::Memzero(Args)
86   Если (Mesh)
88     Записывает в Args.Mesh значение Mesh->LinkedAddress
91   Если (Layout)
93     Записывает в Args.Layout значение Layout->LinkedAddress
96   Записывает в Args.LayoutChannel значение LayoutChannel
97   Записывает в Args.bUseAbsoluteBlockIds значение bUseAbsoluteBlockIds
98   Записывает в Args.bNormalizeUVs значение bNormalizeUVs
99   Записывает в Args.bClampUVIslands значение bClampUVIslands
100   Записывает в Args.bEnsureAllVerticesHaveLayoutBlock значение bEnsureAllVerticesHaveLayoutBlock
102   Операция — ++Program.NumOps
103   Записывает в LinkedAddress значение MakeProgramAddress(GetOpType(), Program.ByteCode.Num())
105   Вызывает AppendCode(Program.ByteCode, GetOpType())
106   Вызывает AppendCode(Program.ByteCode, Args)
```

<a id="sym-531460"></a>

## UE::Mutable::Private::ASTOpMeshPrepareLayout::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshPrepareLayout.cpp, строка 111 · function

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpMeshPrepareLayout::GetSourceDataDescriptor(FGetSourceDataDescriptorContext * Context) const
```

AST · строки 111–119

```
113 Если (Mesh)
115   Возвращает Mesh->GetSourceDataDescriptor(Context)
118 Возвращает {}
```

<a id="sym-531461"></a>

## UE::Mutable::Private::ASTOpMeshPrepareLayout::ASTOpMeshPrepareLayout

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshPrepareLayout.h, строка 30 · prototype

```
UE::Mutable::Private::ASTOpMeshPrepareLayout::ASTOpMeshPrepareLayout()
```

[Разбор связанной реализации](symbols-0532.md#sym-531453)

<a id="sym-531462"></a>

## UE::Mutable::Private::ASTOpMeshPrepareLayout::ASTOpMeshPrepareLayout

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshPrepareLayout.h, строка 31 · prototype

```
UE::Mutable::Private::ASTOpMeshPrepareLayout::ASTOpMeshPrepareLayout(const ASTOpMeshPrepareLayout &)
```

Явное объявление · строки 31–31

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-531463"></a>

## UE::Mutable::Private::ASTOpMeshPrepareLayout::~ASTOpMeshPrepareLayout

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshPrepareLayout.h, строка 32 · prototype

```
UE::Mutable::Private::ASTOpMeshPrepareLayout::~ASTOpMeshPrepareLayout()
```

[Разбор связанной реализации](symbols-0532.md#sym-531454)

<a id="sym-531464"></a>

## UE::Mutable::Private::ASTOpMeshPrepareLayout::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshPrepareLayout.h, строка 35 · function

```
EOpType UE::Mutable::Private::ASTOpMeshPrepareLayout::GetOpType() const
```

AST · строки 35–35

```
35 Возвращает EOpType::ME_PREPARELAYOUT
```

<a id="sym-531465"></a>

## UE::Mutable::Private::ASTOpMeshPrepareLayout::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshPrepareLayout.h, строка 36 · prototype

```
uint32 UE::Mutable::Private::ASTOpMeshPrepareLayout::Hash() const
```

[Разбор связанной реализации](symbols-0532.md#sym-531456)

<a id="sym-531466"></a>

## UE::Mutable::Private::ASTOpMeshPrepareLayout::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshPrepareLayout.h, строка 37 · prototype

```
bool UE::Mutable::Private::ASTOpMeshPrepareLayout::IsEqual(const ASTOp &) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531455)

<a id="sym-531467"></a>

## UE::Mutable::Private::ASTOpMeshPrepareLayout::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshPrepareLayout.h, строка 38 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpMeshPrepareLayout::Clone(MapChildFuncRef) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531457)

<a id="sym-531468"></a>

## UE::Mutable::Private::ASTOpMeshPrepareLayout::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshPrepareLayout.h, строка 39 · prototype

```
void UE::Mutable::Private::ASTOpMeshPrepareLayout::ForEachChild(const TFunctionRef<void (ASTChild &)>)
```

[Разбор связанной реализации](symbols-0532.md#sym-531458)

<a id="sym-531469"></a>

## UE::Mutable::Private::ASTOpMeshPrepareLayout::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshPrepareLayout.h, строка 40 · prototype

```
void UE::Mutable::Private::ASTOpMeshPrepareLayout::Link(FProgram &,FLinkerOptions *)
```

[Разбор связанной реализации](symbols-0532.md#sym-531459)

<a id="sym-531470"></a>

## UE::Mutable::Private::ASTOpMeshPrepareLayout::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshPrepareLayout.h, строка 41 · prototype

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpMeshPrepareLayout::GetSourceDataDescriptor(FGetSourceDataDescriptorContext *) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531460)

<a id="sym-531471"></a>

## UE::Mutable::Private::ASTOpMeshProject::ASTOpMeshProject

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshProject.cpp, строка 16 · function

```
UE::Mutable::Private::ASTOpMeshProject::ASTOpMeshProject()
```

AST · строки 16–20

```
17 Инициализирует — : Mesh(this) , Projector(this)
19 Пустое тело функции.
```

<a id="sym-531472"></a>

## UE::Mutable::Private::ASTOpMeshProject::~ASTOpMeshProject

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshProject.cpp, строка 23 · function

```
UE::Mutable::Private::ASTOpMeshProject::~ASTOpMeshProject()
```

Передаёт управление ASTOp::RemoveChildren без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 23–27

```
26 Вызывает ASTOp::RemoveChildren()
```

<a id="sym-531473"></a>

## UE::Mutable::Private::ASTOpMeshProject::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshProject.cpp, строка 30 · function

```
bool UE::Mutable::Private::ASTOpMeshProject::IsEqual(const ASTOp & OtherUntyped) const
```

AST · строки 30–40

```
32 Если (OtherUntyped.GetOpType()==GetOpType())
34   Объявляет — const ASTOpMeshProject* Other = static_cast<const ASTOpMeshProject*>(&OtherUntyped);
35   Возвращает Mesh == Other->Mesh && Projector == Other->Projector && LayoutIndex == Other->LayoutIndex
39 Возвращает false
```

<a id="sym-531474"></a>

## UE::Mutable::Private::ASTOpMeshProject::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshProject.cpp, строка 43 · function

```
uint32 UE::Mutable::Private::ASTOpMeshProject::Hash() const
```

AST · строки 43–52

```
45 Объявляет — uint32 Result = GetTypeHash(GetOpType());
47 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Mesh))
48 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Projector))
49 Записывает в Result значение HashCombineFast(Result, GetTypeHash(LayoutIndex))
51 Возвращает Result
```

<a id="sym-531475"></a>

## UE::Mutable::Private::ASTOpMeshProject::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshProject.cpp, строка 55 · function

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpMeshProject::Clone(MapChildFuncRef MapChild) const
```

AST · строки 55–62

```
57 Объявляет — Ptr<ASTOpMeshProject> New = new ASTOpMeshProject();
58 Записывает в New->Mesh значение MapChild(Mesh.child())
59 Записывает в New->Projector значение MapChild(Projector.child())
60 Записывает в New->LayoutIndex значение LayoutIndex
61 Возвращает New
```

<a id="sym-531476"></a>

## UE::Mutable::Private::ASTOpMeshProject::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshProject.cpp, строка 65 · function

```
void UE::Mutable::Private::ASTOpMeshProject::ForEachChild(const TFunctionRef<void (ASTChild &)> Func)
```

AST · строки 65–69

```
67 Вызывает Func(Mesh)
68 Вызывает Func(Projector)
```

<a id="sym-531477"></a>

## UE::Mutable::Private::ASTOpMeshProject::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshProject.cpp, строка 72 · function

```
void UE::Mutable::Private::ASTOpMeshProject::Link(FProgram & Program,FLinkerOptions *)
```

AST · строки 72–99

```
75 Если (!LinkedAddress)
77   Объявляет — FOperation::MeshProjectArgs Args;
78   Вызывает FMemory::Memzero(Args)
80   Если (Mesh)
82     Записывает в Args.Mesh значение Mesh->LinkedAddress
85   Если (Projector)
87     Записывает в Args.Projector значение Projector->LinkedAddress
90   Записывает в Args.LayoutIndex значение LayoutIndex
92   Операция — ++Program.NumOps
93   Записывает в LinkedAddress значение MakeProgramAddress(GetOpType(), Program.ByteCode.Num())
95   Вызывает AppendCode(Program.ByteCode, GetOpType())
96   Вызывает AppendCode(Program.ByteCode, Args)
```

<a id="sym-531478"></a>

## UE::Mutable::Private::ASTOpMeshProject::OptimiseSink

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshProject.cpp, строка 102 · function

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpMeshProject::OptimiseSink(const FModelOptimizationOptions &,FOptimizeSinkContext &) const
```

AST · строки 102–189

```
104 Объявляет — Ptr<ASTOp> NewOp;
106 Объявляет — Ptr<ASTOp> SourceAt = Mesh.child();
107 Объявляет — Ptr<ASTOp> ProjectorAt = Projector.child();
109 Если (!SourceAt || !ProjectorAt)
111   Возвращает NewOp
114 Объявляет — EOpType SourceType = SourceAt->GetOpType();
115 Выбор ветви — switch (SourceType)
118   Ветка EOpType::ME_CONDITIONAL
120     Если (ProjectorAt->GetOpType() == EOpType::PR_CONSTANT)
123       Объявляет — Ptr<ASTOpConditional> nop = UE::Mutable::Private::Clone<ASTOpConditional>(SourceAt);
125       Объявляет — Ptr<ASTOpMeshProject> aOp = UE::Mutable::Private::Clone<ASTOpMeshProject>(this);
126       Записывает в aOp->Mesh значение nop->yes.child()
127       Записывает в nop->yes значение aOp
129       Объявляет — Ptr<ASTOpMeshProject> bOp = UE::Mutable::Private::Clone<ASTOpMeshProject>(this);
130       Записывает в bOp->Mesh значение nop->no.child()
131       Записывает в nop->no значение bOp
133       Записывает в NewOp значение nop
135     Выходит из ближайшего цикла или switch — break;
138   Ветка EOpType::ME_SWITCH
140     Если (ProjectorAt->GetOpType() == EOpType::PR_CONSTANT)
143       Объявляет — Ptr<ASTOpSwitch> nop = UE::Mutable::Private::Clone<ASTOpSwitch>(SourceAt);
145       Если (nop->Default)
147         Объявляет — Ptr<ASTOpMeshProject> defOp = UE::Mutable::Private::Clone<ASTOpMeshProject>(this);
148         Записывает в defOp->Mesh значение nop->Default.child()
149         Записывает в nop->Default значение defOp
153       Цикл — for (int32 CaseIndex = 0; CaseIndex < nop->Cases.Num(); ++CaseIndex)
155         Если (nop->Cases[CaseIndex].Branch)
157           Объявляет — Ptr<ASTOpMeshProject> bOp = UE::Mutable::Private::Clone<ASTOpMeshProject>(this);
158           Записывает в bOp->Mesh значение nop->Cases[CaseIndex].Branch.child()
159           Записывает в nop->Cases[CaseIndex].Branch значение bOp
163       Записывает в NewOp значение nop
165     Выходит из ближайшего цикла или switch — break;
168   Ветка EOpType::ME_ADDMETADATA
171     Объявляет — Ptr<ASTOpMeshAddMetadata> NewAddMetadata = UE::Mutable::Private::Clone<ASTOpMeshAddMetadata>(SourceAt);
173     Если (NewAddMetadata->Source)
175       Объявляет — Ptr<ASTOpMeshProject> NewAt = UE::Mutable::Private::Clone<ASTOpMeshProject>(this);
176       Записывает в NewAt->Mesh значение NewAddMetadata->Source.child()
177       Записывает в NewAddMetadata->Source значение NewAt
180     Записывает в NewOp значение NewAddMetadata
181     Выходит из ближайшего цикла или switch — break;
184   Ветка default
185     Выходит из ближайшего цикла или switch — break;
188 Возвращает NewOp
```

<a id="sym-531479"></a>

## UE::Mutable::Private::ASTOpMeshProject::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshProject.cpp, строка 192 · function

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpMeshProject::GetSourceDataDescriptor(FGetSourceDataDescriptorContext * Context) const
```

AST · строки 192–200

```
194 Если (Mesh)
196   Возвращает Mesh->GetSourceDataDescriptor(Context)
199 Возвращает {}
```

<a id="sym-531480"></a>

## UE::Mutable::Private::ASTOpMeshProject::ASTOpMeshProject

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshProject.h, строка 28 · prototype

```
UE::Mutable::Private::ASTOpMeshProject::ASTOpMeshProject()
```

[Разбор связанной реализации](symbols-0532.md#sym-531471)

<a id="sym-531481"></a>

## UE::Mutable::Private::ASTOpMeshProject::ASTOpMeshProject

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshProject.h, строка 29 · prototype

```
UE::Mutable::Private::ASTOpMeshProject::ASTOpMeshProject(const ASTOpMeshProject &)
```

Явное объявление · строки 29–29

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-531482"></a>

## UE::Mutable::Private::ASTOpMeshProject::~ASTOpMeshProject

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshProject.h, строка 30 · prototype

```
UE::Mutable::Private::ASTOpMeshProject::~ASTOpMeshProject()
```

[Разбор связанной реализации](symbols-0532.md#sym-531472)

<a id="sym-531483"></a>

## UE::Mutable::Private::ASTOpMeshProject::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshProject.h, строка 33 · function

```
EOpType UE::Mutable::Private::ASTOpMeshProject::GetOpType() const
```

AST · строки 33–33

```
33 Возвращает EOpType::ME_PROJECT
```

<a id="sym-531484"></a>

## UE::Mutable::Private::ASTOpMeshProject::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshProject.h, строка 34 · prototype

```
uint32 UE::Mutable::Private::ASTOpMeshProject::Hash() const
```

[Разбор связанной реализации](symbols-0532.md#sym-531474)

<a id="sym-531485"></a>

## UE::Mutable::Private::ASTOpMeshProject::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshProject.h, строка 35 · prototype

```
bool UE::Mutable::Private::ASTOpMeshProject::IsEqual(const ASTOp &) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531473)

<a id="sym-531486"></a>

## UE::Mutable::Private::ASTOpMeshProject::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshProject.h, строка 36 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpMeshProject::Clone(MapChildFuncRef) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531475)

<a id="sym-531487"></a>

## UE::Mutable::Private::ASTOpMeshProject::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshProject.h, строка 37 · prototype

```
void UE::Mutable::Private::ASTOpMeshProject::ForEachChild(const TFunctionRef<void (ASTChild &)>)
```

[Разбор связанной реализации](symbols-0532.md#sym-531476)

<a id="sym-531488"></a>

## UE::Mutable::Private::ASTOpMeshProject::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshProject.h, строка 38 · prototype

```
void UE::Mutable::Private::ASTOpMeshProject::Link(FProgram &,FLinkerOptions *)
```

[Разбор связанной реализации](symbols-0532.md#sym-531477)

<a id="sym-531489"></a>

## UE::Mutable::Private::ASTOpMeshProject::OptimiseSink

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshProject.h, строка 39 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpMeshProject::OptimiseSink(const FModelOptimizationOptions &,FOptimizeSinkContext &) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531478)

<a id="sym-531490"></a>

## UE::Mutable::Private::ASTOpMeshProject::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshProject.h, строка 40 · prototype

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpMeshProject::GetSourceDataDescriptor(FGetSourceDataDescriptorContext *) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531479)

<a id="sym-531491"></a>

## UE::Mutable::Private::ASTOpMeshRemoveMask::ASTOpMeshRemoveMask

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshRemoveMask.cpp, строка 18 · function

```
UE::Mutable::Private::ASTOpMeshRemoveMask::ASTOpMeshRemoveMask()
```

AST · строки 18–21

```
19 Инициализирует — : source(this)
20 Пустое тело функции.
```

<a id="sym-531492"></a>

## UE::Mutable::Private::ASTOpMeshRemoveMask::~ASTOpMeshRemoveMask

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshRemoveMask.cpp, строка 25 · function

```
UE::Mutable::Private::ASTOpMeshRemoveMask::~ASTOpMeshRemoveMask()
```

Передаёт управление ASTOp::RemoveChildren без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 25–29

```
28 Вызывает ASTOp::RemoveChildren()
```

<a id="sym-531493"></a>

## UE::Mutable::Private::ASTOpMeshRemoveMask::AddRemove

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshRemoveMask.cpp, строка 33 · function

```
void UE::Mutable::Private::ASTOpMeshRemoveMask::AddRemove(const Ptr<ASTOp> & condition,const Ptr<ASTOp> & mask)
```

AST · строки 33–36

```
35 Вызывает removes.Add({ ASTChild(this,condition), ASTChild(this,mask) })
```

<a id="sym-531494"></a>

## UE::Mutable::Private::ASTOpMeshRemoveMask::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshRemoveMask.cpp, строка 40 · function

```
bool UE::Mutable::Private::ASTOpMeshRemoveMask::IsEqual(const ASTOp & otherUntyped) const
```

AST · строки 40–48

```
42 Если (otherUntyped.GetOpType() == GetOpType())
44   Объявляет — const ASTOpMeshRemoveMask* other = static_cast<const ASTOpMeshRemoveMask*>(&otherUntyped);
45   Возвращает source == other->source && removes == other->removes && FaceCullStrategy==other->FaceCullStrategy
47 Возвращает false
```

<a id="sym-531495"></a>

## UE::Mutable::Private::ASTOpMeshRemoveMask::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshRemoveMask.cpp, строка 52 · function

```
UE::Mutable::Private::Ptr<ASTOp> UE::Mutable::Private::ASTOpMeshRemoveMask::Clone(MapChildFuncRef mapChild) const
```

AST · строки 52–62

```
54 Объявляет — Ptr<ASTOpMeshRemoveMask> n = new ASTOpMeshRemoveMask();
55 Записывает в n->source значение mapChild(source.child())
56 Записывает в n->FaceCullStrategy значение FaceCullStrategy
57 Перебор — for (const TPair<ASTChild, ASTChild>& r : removes)
59   Вызывает n->removes.Add({ ASTChild(n,mapChild(r.Key.child())), ASTChild(n,mapChild(r.Value.child())) })
61 Возвращает n
```

<a id="sym-531496"></a>

## UE::Mutable::Private::ASTOpMeshRemoveMask::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshRemoveMask.cpp, строка 66 · function

```
void UE::Mutable::Private::ASTOpMeshRemoveMask::ForEachChild(const TFunctionRef<void (ASTChild &)> f)
```

AST · строки 66–74

```
68 Вызывает f(source)
69 Перебор — for (TPair<ASTChild, ASTChild>& r : removes)
71   Вызывает f(r.Key)
72   Вызывает f(r.Value)
```

<a id="sym-531497"></a>

## UE::Mutable::Private::ASTOpMeshRemoveMask::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshRemoveMask.cpp, строка 78 · function

```
uint32 UE::Mutable::Private::ASTOpMeshRemoveMask::Hash() const
```

AST · строки 78–91

```
80 Объявляет — uint32 Result = GetTypeHash(GetOpType());
82 Записывает в Result значение HashCombineFast(Result, GetTypeHash(source))
84 Перебор — for (const TPair<ASTChild, ASTChild>& Remove : removes)
86   Записывает в Result значение HashCombineFast(Result, GetTypeHash(Remove.Key))
87   Записывает в Result значение HashCombineFast(Result, GetTypeHash(Remove.Value))
90 Возвращает Result
```

<a id="sym-531498"></a>

## UE::Mutable::Private::ASTOpMeshRemoveMask::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshRemoveMask.cpp, строка 95 · function

```
void UE::Mutable::Private::ASTOpMeshRemoveMask::Link(FProgram & Program,FLinkerOptions *)
```

AST · строки 95–120

```
98 Если (!LinkedAddress)
100   Операция — ++Program.NumOps
101   Записывает в LinkedAddress значение MakeProgramAddress(GetOpType(), Program.ByteCode.Num())
103   Вызывает AppendCode(Program.ByteCode, GetOpType())
105   Объявляет — FOperation::ADDRESS sourceAt = source ? source->LinkedAddress : 0;
106   Вызывает AppendCode(Program.ByteCode, sourceAt)
108   Вызывает AppendCode(Program.ByteCode, FaceCullStrategy)
110   Вызывает AppendCode(Program.ByteCode, (uint16)removes.Num())
111   Перебор — for (const TPair<ASTChild, ASTChild>& b : removes)
113     Объявляет — FOperation::ADDRESS condition = b.Key ? b.Key->LinkedAddress : 0;
114     Вызывает AppendCode(Program.ByteCode, condition)
116     Объявляет — FOperation::ADDRESS remove = b.Value ? b.Value->LinkedAddress : 0;
117     Вызывает AppendCode(Program.ByteCode, remove)
```

<a id="sym-531499"></a>

## UE::Mutable::Private::__anon7956dbe70111::Sink_MeshRemoveMaskAST::Apply

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshRemoveMask.cpp, строка 134 · function

```
UE::Mutable::Private::Ptr<ASTOp> UE::Mutable::Private::__anon7956dbe70111::Sink_MeshRemoveMaskAST::Apply(const ASTOpMeshRemoveMask * root)
```

AST · строки 134–149

```
136 Записывает в Root значение root
137 Вызывает m_oldToNew.Empty()
139 Записывает в InitialSource значение root->source.child()
140 Объявляет — UE::Mutable::Private::Ptr<ASTOp> newSource = Visit(InitialSource);
143 Если (newSource != InitialSource)
145   Возвращает newSource
148 Возвращает nullptr
```

<a id="sym-531500"></a>

## UE::Mutable::Private::__anon7956dbe70111::Sink_MeshRemoveMaskAST::Visit

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshRemoveMask.cpp, строка 158 · function

```
UE::Mutable::Private::Ptr<ASTOp> UE::Mutable::Private::__anon7956dbe70111::Sink_MeshRemoveMaskAST::Visit(const UE::Mutable::Private::Ptr<ASTOp> & at)
```

AST · строки 158–234

```
160 Если (!at)
160   Возвращает nullptr
163 Если (m_newOps.Contains(at))
165   Возвращает at
169 Объявляет — Ptr<ASTOp>* cacheIt = m_oldToNew.Find(at);
170 Если (cacheIt)
172   Возвращает *cacheIt
175 Объявляет — UE::Mutable::Private::Ptr<ASTOp> newAt = at;
176 Выбор ветви — switch (at->GetOpType())
179   Ветка EOpType::ME_MORPH
181     Объявляет — UE::Mutable::Private::Ptr<ASTOpMeshMorph> newOp = UE::Mutable::Private::Clone<ASTOpMeshMorph>(at);
182     Записывает в newOp->Base значение Visit(newOp->Base.child())
183     Записывает в newAt значение newOp
184     Выходит из ближайшего цикла или switch — break;
187   Ветка EOpType::ME_ADDMETADATA
189     Объявляет — UE::Mutable::Private::Ptr<ASTOpMeshAddMetadata> newOp = UE::Mutable::Private::Clone<ASTOpMeshAddMetadata>(at);
190     Записывает в newOp->Source значение Visit(newOp->Source.child())
191     Записывает в newAt значение newOp
192     Выходит из ближайшего цикла или switch — break;
217   Ветка default
220     Если (at != InitialSource)
222       Объявляет — Ptr<ASTOpMeshRemoveMask> newOp = UE::Mutable::Private::Clone<ASTOpMeshRemoveMask>(Root);
223       Записывает в newOp->source значение at
224       Записывает в newAt значение newOp
226     Выходит из ближайшего цикла или switch — break;
231 Вызывает m_oldToNew.Add(at, newAt)
233 Возвращает newAt
```

<a id="sym-531501"></a>

## UE::Mutable::Private::ASTOpMeshRemoveMask::OptimiseSink

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshRemoveMask.cpp, строка 240 · function

```
UE::Mutable::Private::Ptr<ASTOp> UE::Mutable::Private::ASTOpMeshRemoveMask::OptimiseSink(const FModelOptimizationOptions &,FOptimizeSinkContext &) const
```

AST · строки 240–283

```
242 Объявляет — Sink_MeshRemoveMaskAST sinker;
243 Объявляет — UE::Mutable::Private::Ptr<ASTOp> at = sinker.Apply(this);
246 Если (!at)
248   Объявляет — Ptr<ASTOpMeshRemoveMask> NewOp;
250   Цикл — for (int32 RemoveIndex=0; RemoveIndex<removes.Num(); ++RemoveIndex)
252     Если (!removes[RemoveIndex].Value)
254       Переходит к следующей итерации — continue;
257     Объявляет — EOpType RemoveType = removes[RemoveIndex].Value->GetOpType();
258     Выбор ветви — switch (RemoveType)
260       Ветка EOpType::ME_ADDMETADATA
263         Если (!NewOp)
265           Записывает в NewOp значение UE::Mutable::Private::Clone<ASTOpMeshRemoveMask>(this)
268         Объявляет — const ASTOpMeshAddMetadata* Add = static_cast<const ASTOpMeshAddMetadata*>(removes[RemoveIndex].Value.child().get());
269         Записывает в NewOp->removes[RemoveIndex].Value значение Add->Source.child()
271         Выходит из ближайшего цикла или switch — break;
274       Ветка default
275         Выходит из ближайшего цикла или switch — break;
279   Записывает в at значение NewOp
282 Возвращает at
```

<a id="sym-531502"></a>

## UE::Mutable::Private::ASTOpMeshRemoveMask::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshRemoveMask.cpp, строка 287 · function

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpMeshRemoveMask::GetSourceDataDescriptor(FGetSourceDataDescriptorContext * Context) const
```

AST · строки 287–295

```
289 Если (source)
291   Возвращает source->GetSourceDataDescriptor(Context)
294 Возвращает {}
```

<a id="sym-531503"></a>

## UE::Mutable::Private::ASTOpMeshRemoveMask::ASTOpMeshRemoveMask

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshRemoveMask.h, строка 31 · prototype

```
UE::Mutable::Private::ASTOpMeshRemoveMask::ASTOpMeshRemoveMask()
```

[Разбор связанной реализации](symbols-0532.md#sym-531491)

<a id="sym-531504"></a>

## UE::Mutable::Private::ASTOpMeshRemoveMask::ASTOpMeshRemoveMask

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshRemoveMask.h, строка 32 · prototype

```
UE::Mutable::Private::ASTOpMeshRemoveMask::ASTOpMeshRemoveMask(const ASTOpMeshRemoveMask &)
```

Явное объявление · строки 32–32

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-531505"></a>

## UE::Mutable::Private::ASTOpMeshRemoveMask::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshRemoveMask.h, строка 36 · function

```
EOpType UE::Mutable::Private::ASTOpMeshRemoveMask::GetOpType() const
```

AST · строки 36–36

```
36 Возвращает EOpType::ME_REMOVEMASK
```

<a id="sym-531506"></a>

## UE::Mutable::Private::ASTOpMeshRemoveMask::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshRemoveMask.h, строка 37 · prototype

```
uint32 UE::Mutable::Private::ASTOpMeshRemoveMask::Hash() const
```

[Разбор связанной реализации](symbols-0532.md#sym-531497)

<a id="sym-531507"></a>

## UE::Mutable::Private::ASTOpMeshRemoveMask::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshRemoveMask.h, строка 38 · prototype

```
void UE::Mutable::Private::ASTOpMeshRemoveMask::ForEachChild(const TFunctionRef<void (ASTChild &)>)
```

[Разбор связанной реализации](symbols-0532.md#sym-531496)

<a id="sym-531508"></a>

## UE::Mutable::Private::ASTOpMeshRemoveMask::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshRemoveMask.h, строка 39 · prototype

```
bool UE::Mutable::Private::ASTOpMeshRemoveMask::IsEqual(const ASTOp & otherUntyped) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531494)

<a id="sym-531509"></a>

## UE::Mutable::Private::ASTOpMeshRemoveMask::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshRemoveMask.h, строка 40 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpMeshRemoveMask::Clone(MapChildFuncRef mapChild) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531495)

<a id="sym-531510"></a>

## UE::Mutable::Private::ASTOpMeshRemoveMask::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshRemoveMask.h, строка 41 · prototype

```
void UE::Mutable::Private::ASTOpMeshRemoveMask::Link(FProgram & program,FLinkerOptions *)
```

[Разбор связанной реализации](symbols-0532.md#sym-531498)

<a id="sym-531511"></a>

## UE::Mutable::Private::ASTOpMeshRemoveMask::OptimiseSink

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshRemoveMask.h, строка 42 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpMeshRemoveMask::OptimiseSink(const FModelOptimizationOptions &,FOptimizeSinkContext &) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531501)

<a id="sym-531512"></a>

## UE::Mutable::Private::ASTOpMeshRemoveMask::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshRemoveMask.h, строка 43 · prototype

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpMeshRemoveMask::GetSourceDataDescriptor(FGetSourceDataDescriptorContext *) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531502)

<a id="sym-531513"></a>

## UE::Mutable::Private::ASTOpMeshRemoveMask::AddRemove

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshRemoveMask.h, строка 46 · prototype

```
void UE::Mutable::Private::ASTOpMeshRemoveMask::AddRemove(const Ptr<ASTOp> & condition,const Ptr<ASTOp> & mask)
```

[Разбор связанной реализации](symbols-0532.md#sym-531493)

Комментарий исходника

```
Own interface
```

<a id="sym-531514"></a>

## UE::Mutable::Private::ASTOpMeshSetMaterialSlotId::ASTOpMeshSetMaterialSlotId

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshSetMaterialSlotId.cpp, строка 17 · function

```
UE::Mutable::Private::ASTOpMeshSetMaterialSlotId::ASTOpMeshSetMaterialSlotId()
```

AST · строки 17–20

```
18 Инициализирует — : Mesh(this)
19 Пустое тело функции.
```

<a id="sym-531515"></a>

## UE::Mutable::Private::ASTOpMeshSetMaterialSlotId::~ASTOpMeshSetMaterialSlotId

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshSetMaterialSlotId.cpp, строка 24 · function

```
UE::Mutable::Private::ASTOpMeshSetMaterialSlotId::~ASTOpMeshSetMaterialSlotId()
```

Передаёт управление ASTOp::RemoveChildren без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 24–28

```
27 Вызывает ASTOp::RemoveChildren()
```

<a id="sym-531516"></a>

## UE::Mutable::Private::ASTOpMeshSetMaterialSlotId::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshSetMaterialSlotId.cpp, строка 32 · function

```
bool UE::Mutable::Private::ASTOpMeshSetMaterialSlotId::IsEqual(const ASTOp & OtherUntyped) const
```

AST · строки 32–41

```
34 Если (OtherUntyped.GetOpType() == GetOpType())
36   Объявляет — const ASTOpMeshSetMaterialSlotId* other = static_cast<const ASTOpMeshSetMaterialSlotId*>(&OtherUntyped);
37   Возвращает Mesh == other->Mesh && MaterialSlotId == other->MaterialSlotId
40 Возвращает false
```

<a id="sym-531517"></a>

## UE::Mutable::Private::ASTOpMeshSetMaterialSlotId::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshSetMaterialSlotId.cpp, строка 45 · function

```
UE::Mutable::Private::Ptr<ASTOp> UE::Mutable::Private::ASTOpMeshSetMaterialSlotId::Clone(MapChildFuncRef mapChild) const
```

AST · строки 45–52

```
47 Объявляет — Ptr<ASTOpMeshSetMaterialSlotId> NewOp = new ASTOpMeshSetMaterialSlotId();
48 Записывает в NewOp->Mesh значение mapChild(Mesh.child())
49 Записывает в NewOp->MaterialSlotId значение MaterialSlotId
51 Возвращает NewOp
```

<a id="sym-531518"></a>

## UE::Mutable::Private::ASTOpMeshSetMaterialSlotId::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshSetMaterialSlotId.cpp, строка 55 · function

```
EOpType UE::Mutable::Private::ASTOpMeshSetMaterialSlotId::GetOpType() const
```

AST · строки 55–58

```
57 Возвращает EOpType::ME_SETMATERIALSLOTID
```

<a id="sym-531519"></a>

## UE::Mutable::Private::ASTOpMeshSetMaterialSlotId::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshSetMaterialSlotId.cpp, строка 61 · function

```
uint32 UE::Mutable::Private::ASTOpMeshSetMaterialSlotId::Hash() const
```

AST · строки 61–69

```
63 Объявляет — uint32 Result = GetTypeHash(GetOpType());
65 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Mesh))
66 Записывает в Result значение HashCombineFast(Result, MaterialSlotId)
68 Возвращает Result
```

<a id="sym-531520"></a>

## UE::Mutable::Private::ASTOpMeshSetMaterialSlotId::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshSetMaterialSlotId.cpp, строка 73 · function

```
void UE::Mutable::Private::ASTOpMeshSetMaterialSlotId::ForEachChild(const TFunctionRef<void (ASTChild &)> f)
```

Передаёт управление f с аргументами Mesh. Сам вызов записан как отдельная инструкция.

AST · строки 73–76

```
75 Вызывает f(Mesh)
```

<a id="sym-531521"></a>

## UE::Mutable::Private::ASTOpMeshSetMaterialSlotId::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshSetMaterialSlotId.cpp, строка 80 · function

```
void UE::Mutable::Private::ASTOpMeshSetMaterialSlotId::Link(FProgram & Program,FLinkerOptions *)
```

AST · строки 80–101

```
83 Если (!LinkedAddress)
85   Объявляет — FOperation::MeshSetMaterialSlotIdArgs Args;
86   Вызывает FMemory::Memzero(Args)
88   Если (Mesh)
90     Записывает в Args.Mesh значение Mesh->LinkedAddress
93   Записывает в Args.MaterialSlotId значение MaterialSlotId
95   Операция — ++Program.NumOps
96   Записывает в LinkedAddress значение MakeProgramAddress(GetOpType(), Program.ByteCode.Num())
98   Вызывает AppendCode(Program.ByteCode, GetOpType())
99   Вызывает AppendCode(Program.ByteCode, Args)
```

<a id="sym-531522"></a>

## UE::Mutable::Private::ASTOpMeshSetMaterialSlotId::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshSetMaterialSlotId.cpp, строка 104 · function

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpMeshSetMaterialSlotId::GetSourceDataDescriptor(FGetSourceDataDescriptorContext * Context) const
```

AST · строки 104–112

```
106 Если (Mesh)
108   Возвращает Mesh->GetSourceDataDescriptor(Context)
111 Возвращает {}
```

<a id="sym-531523"></a>

## UE::Mutable::Private::ASTOpMeshSetMaterialSlotId::ASTOpMeshSetMaterialSlotId

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshSetMaterialSlotId.h, строка 27 · prototype

```
UE::Mutable::Private::ASTOpMeshSetMaterialSlotId::ASTOpMeshSetMaterialSlotId()
```

[Разбор связанной реализации](symbols-0532.md#sym-531514)

<a id="sym-531524"></a>

## UE::Mutable::Private::ASTOpMeshSetMaterialSlotId::ASTOpMeshSetMaterialSlotId

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshSetMaterialSlotId.h, строка 28 · prototype

```
UE::Mutable::Private::ASTOpMeshSetMaterialSlotId::ASTOpMeshSetMaterialSlotId(const ASTOpMeshSetMaterialSlotId &)
```

Явное объявление · строки 28–28

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-531525"></a>

## UE::Mutable::Private::ASTOpMeshSetMaterialSlotId::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshSetMaterialSlotId.h, строка 32 · prototype

```
EOpType UE::Mutable::Private::ASTOpMeshSetMaterialSlotId::GetOpType() const
```

[Разбор связанной реализации](symbols-0532.md#sym-531518)

Комментарий исходника

```
ASTOp interface
```

<a id="sym-531526"></a>

## UE::Mutable::Private::ASTOpMeshSetMaterialSlotId::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshSetMaterialSlotId.h, строка 33 · prototype

```
uint32 UE::Mutable::Private::ASTOpMeshSetMaterialSlotId::Hash() const
```

[Разбор связанной реализации](symbols-0532.md#sym-531519)

<a id="sym-531527"></a>

## UE::Mutable::Private::ASTOpMeshSetMaterialSlotId::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshSetMaterialSlotId.h, строка 34 · prototype

```
void UE::Mutable::Private::ASTOpMeshSetMaterialSlotId::ForEachChild(const TFunctionRef<void (ASTChild &)>)
```

[Разбор связанной реализации](symbols-0532.md#sym-531520)

<a id="sym-531528"></a>

## UE::Mutable::Private::ASTOpMeshSetMaterialSlotId::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshSetMaterialSlotId.h, строка 35 · prototype

```
bool UE::Mutable::Private::ASTOpMeshSetMaterialSlotId::IsEqual(const ASTOp & OtherUntyped) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531516)

<a id="sym-531529"></a>

## UE::Mutable::Private::ASTOpMeshSetMaterialSlotId::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshSetMaterialSlotId.h, строка 36 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpMeshSetMaterialSlotId::Clone(MapChildFuncRef MapChild) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531517)

<a id="sym-531530"></a>

## UE::Mutable::Private::ASTOpMeshSetMaterialSlotId::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshSetMaterialSlotId.h, строка 37 · prototype

```
void UE::Mutable::Private::ASTOpMeshSetMaterialSlotId::Link(FProgram & Program,FLinkerOptions *)
```

[Разбор связанной реализации](symbols-0532.md#sym-531521)

<a id="sym-531531"></a>

## UE::Mutable::Private::ASTOpMeshSetMaterialSlotId::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshSetMaterialSlotId.h, строка 38 · prototype

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpMeshSetMaterialSlotId::GetSourceDataDescriptor(FGetSourceDataDescriptorContext *) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531522)

<a id="sym-531532"></a>

## UE::Mutable::Private::ASTOpMeshSkeletalMeshBreak::ASTOpMeshSkeletalMeshBreak

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshSkeletalMeshBreak.cpp, строка 11 · function

```
UE::Mutable::Private::ASTOpMeshSkeletalMeshBreak::ASTOpMeshSkeletalMeshBreak()
```

AST · строки 11–14

```
11 Инициализирует — : SkeletalMeshParameter(this)
13 Пустое тело функции.
```

<a id="sym-531533"></a>

## UE::Mutable::Private::ASTOpMeshSkeletalMeshBreak::~ASTOpMeshSkeletalMeshBreak

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshSkeletalMeshBreak.cpp, строка 16 · function

```
UE::Mutable::Private::ASTOpMeshSkeletalMeshBreak::~ASTOpMeshSkeletalMeshBreak()
```

Передаёт управление RemoveChildren без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 16–20

```
19 Вызывает RemoveChildren()
```

<a id="sym-531534"></a>

## UE::Mutable::Private::ASTOpMeshSkeletalMeshBreak::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshSkeletalMeshBreak.cpp, строка 23 · function

```
void UE::Mutable::Private::ASTOpMeshSkeletalMeshBreak::ForEachChild(const TFunctionRef<void (ASTChild &)> Func)
```

Передаёт управление Func с аргументами SkeletalMeshParameter. Сам вызов записан как отдельная инструкция.

AST · строки 23–26

```
25 Вызывает Func(SkeletalMeshParameter)
```

<a id="sym-531535"></a>

## UE::Mutable::Private::ASTOpMeshSkeletalMeshBreak::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshSkeletalMeshBreak.cpp, строка 29 · function

```
bool UE::Mutable::Private::ASTOpMeshSkeletalMeshBreak::IsEqual(const ASTOp & OtherUntyped) const
```

AST · строки 29–44

```
31 Если (OtherUntyped.GetOpType() == GetOpType())
33   Объявляет — const ASTOpMeshSkeletalMeshBreak* Other = static_cast<const ASTOpMeshSkeletalMeshBreak*>(&OtherUntyped);
34   Возвращает Type == Other->Type && BaseLODIndex == Other->BaseLODIndex && BaseSectionIndex == Other->BaseSectionIndex && LODBias == Other->LODBias && ConversionFlags == Other->ConversionFlags && MeshID == Other->MeshID && SkeletalMeshParameter == Other->SkeletalMeshParameter
43 Возвращает false
```

<a id="sym-531536"></a>

## UE::Mutable::Private::ASTOpMeshSkeletalMeshBreak::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshSkeletalMeshBreak.cpp, строка 47 · function

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpMeshSkeletalMeshBreak::Clone(MapChildFuncRef MapChild) const
```

AST · строки 47–59

```
49 Объявляет — Ptr<ASTOpMeshSkeletalMeshBreak> New = new ASTOpMeshSkeletalMeshBreak();
50 Записывает в New->Type значение Type
51 Записывает в New->BaseLODIndex значение BaseLODIndex
52 Записывает в New->BaseSectionIndex значение BaseSectionIndex
53 Записывает в New->LODBias значение LODBias
54 Записывает в New->ConversionFlags значение ConversionFlags
55 Записывает в New->MeshID значение MeshID
56 Записывает в New->SkeletalMeshParameter значение ASTChild(New, MapChild(SkeletalMeshParameter.child()))
58 Возвращает New
```

<a id="sym-531537"></a>

## UE::Mutable::Private::ASTOpMeshSkeletalMeshBreak::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshSkeletalMeshBreak.cpp, строка 62 · function

```
EOpType UE::Mutable::Private::ASTOpMeshSkeletalMeshBreak::GetOpType() const
```

AST · строки 62–65

```
64 Возвращает Type
```

<a id="sym-531538"></a>

## UE::Mutable::Private::ASTOpMeshSkeletalMeshBreak::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshSkeletalMeshBreak.cpp, строка 68 · function

```
uint32 UE::Mutable::Private::ASTOpMeshSkeletalMeshBreak::Hash() const
```

AST · строки 68–80

```
70 Объявляет — uint32 Result = GetTypeHash(GetOpType());
72 Записывает в Result значение HashCombineFast(Result, GetTypeHash(SkeletalMeshParameter))
73 Записывает в Result значение HashCombineFast(Result, GetTypeHash(BaseLODIndex))
74 Записывает в Result значение HashCombineFast(Result, GetTypeHash(BaseSectionIndex))
75 Записывает в Result значение HashCombineFast(Result, GetTypeHash(LODBias))
76 Записывает в Result значение HashCombineFast(Result, GetTypeHash(ConversionFlags))
77 Записывает в Result значение HashCombineFast(Result, GetTypeHash(MeshID))
79 Возвращает Result
```

<a id="sym-531539"></a>

## UE::Mutable::Private::ASTOpMeshSkeletalMeshBreak::Assert

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshSkeletalMeshBreak.cpp, строка 83 · function

```
void UE::Mutable::Private::ASTOpMeshSkeletalMeshBreak::Assert()
```

Передаёт управление ASTOp::Assert без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 83–86

```
85 Вызывает ASTOp::Assert()
```

<a id="sym-531540"></a>

## UE::Mutable::Private::ASTOpMeshSkeletalMeshBreak::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshSkeletalMeshBreak.cpp, строка 89 · function

```
void UE::Mutable::Private::ASTOpMeshSkeletalMeshBreak::Link(FProgram & Program,FLinkerOptions *)
```

AST · строки 89–112

```
91 Если (!LinkedAddress)
94   Объявляет — FOperation::MeshSkeletalMeshBreakArgs Args;
95   Вызывает FMemory::Memzero(Args)
97   Вызывает check(SkeletalMeshParameter->LinkedAddress)
98   Записывает в Args.SkeletalMeshParameter значение SkeletalMeshParameter->LinkedAddress
100   Записывает в Args.BaseLOD значение BaseLODIndex
101   Записывает в Args.BaseSection значение BaseSectionIndex
102   Записывает в Args.LODBias значение LODBias
103   Записывает в Args.Flags значение ConversionFlags
104   Записывает в Args.MeshID значение MeshID
106   Операция — ++Program.NumOps
107   Записывает в LinkedAddress значение MakeProgramAddress(Type, Program.ByteCode.Num())
109   Вызывает AppendCode(Program.ByteCode, Type)
110   Вызывает AppendCode(Program.ByteCode, Args)
```

<a id="sym-531541"></a>

## UE::Mutable::Private::ASTOpMeshSkeletalMeshBreak::ASTOpMeshSkeletalMeshBreak

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshSkeletalMeshBreak.h, строка 33 · prototype

```
UE::Mutable::Private::ASTOpMeshSkeletalMeshBreak::ASTOpMeshSkeletalMeshBreak()
```

[Разбор связанной реализации](symbols-0532.md#sym-531532)

<a id="sym-531542"></a>

## UE::Mutable::Private::ASTOpMeshSkeletalMeshBreak::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshSkeletalMeshBreak.h, строка 37 · prototype

```
EOpType UE::Mutable::Private::ASTOpMeshSkeletalMeshBreak::GetOpType() const
```

[Разбор связанной реализации](symbols-0532.md#sym-531537)

Комментарий исходника

```
ASTOp interface
```

<a id="sym-531543"></a>

## UE::Mutable::Private::ASTOpMeshSkeletalMeshBreak::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshSkeletalMeshBreak.h, строка 38 · prototype

```
uint32 UE::Mutable::Private::ASTOpMeshSkeletalMeshBreak::Hash() const
```

[Разбор связанной реализации](symbols-0532.md#sym-531538)

<a id="sym-531544"></a>

## UE::Mutable::Private::ASTOpMeshSkeletalMeshBreak::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshSkeletalMeshBreak.h, строка 39 · prototype

```
void UE::Mutable::Private::ASTOpMeshSkeletalMeshBreak::ForEachChild(const TFunctionRef<void (ASTChild &)>)
```

[Разбор связанной реализации](symbols-0532.md#sym-531534)

<a id="sym-531545"></a>

## UE::Mutable::Private::ASTOpMeshSkeletalMeshBreak::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshSkeletalMeshBreak.h, строка 40 · prototype

```
bool UE::Mutable::Private::ASTOpMeshSkeletalMeshBreak::IsEqual(const ASTOp &) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531535)

<a id="sym-531546"></a>

## UE::Mutable::Private::ASTOpMeshSkeletalMeshBreak::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshSkeletalMeshBreak.h, строка 41 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpMeshSkeletalMeshBreak::Clone(MapChildFuncRef) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531536)

<a id="sym-531547"></a>

## UE::Mutable::Private::ASTOpMeshSkeletalMeshBreak::Assert

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshSkeletalMeshBreak.h, строка 42 · prototype

```
void UE::Mutable::Private::ASTOpMeshSkeletalMeshBreak::Assert()
```

[Разбор связанной реализации](symbols-0532.md#sym-531539)

<a id="sym-531548"></a>

## UE::Mutable::Private::ASTOpMeshSkeletalMeshBreak::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshSkeletalMeshBreak.h, строка 43 · prototype

```
void UE::Mutable::Private::ASTOpMeshSkeletalMeshBreak::Link(FProgram &,FLinkerOptions *)
```

[Разбор связанной реализации](symbols-0532.md#sym-531540)

<a id="sym-531549"></a>

## UE::Mutable::Private::ASTOpMeshTransform::ASTOpMeshTransform

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshTransform.cpp, строка 14 · function

```
UE::Mutable::Private::ASTOpMeshTransform::ASTOpMeshTransform()
```

AST · строки 14–17

```
15 Инициализирует — : source(this)
16 Пустое тело функции.
```

<a id="sym-531550"></a>

## UE::Mutable::Private::ASTOpMeshTransform::~ASTOpMeshTransform

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshTransform.cpp, строка 20 · function

```
UE::Mutable::Private::ASTOpMeshTransform::~ASTOpMeshTransform()
```

Передаёт управление ASTOp::RemoveChildren без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 20–24

```
23 Вызывает ASTOp::RemoveChildren()
```

<a id="sym-531551"></a>

## UE::Mutable::Private::ASTOpMeshTransform::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshTransform.cpp, строка 27 · function

```
bool UE::Mutable::Private::ASTOpMeshTransform::IsEqual(const ASTOp & otherUntyped) const
```

AST · строки 27–36

```
29 Если (otherUntyped.GetOpType() == GetOpType())
31   Объявляет — const ASTOpMeshTransform* other = static_cast<const ASTOpMeshTransform*>(&otherUntyped);
32   Возвращает source == other->source && matrix == other->matrix
35 Возвращает false
```

<a id="sym-531552"></a>

## UE::Mutable::Private::ASTOpMeshTransform::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshTransform.cpp, строка 39 · function

```
uint32 UE::Mutable::Private::ASTOpMeshTransform::Hash() const
```

AST · строки 39–47

```
41 Объявляет — uint32 Result = GetTypeHash(GetOpType());
43 Записывает в Result значение HashCombineFast(Result, GetTypeHash(source))
44 Записывает в Result значение HashCombineFast(Result, matrix.ComputeHash())
46 Возвращает Result
```

<a id="sym-531553"></a>

## UE::Mutable::Private::ASTOpMeshTransform::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshTransform.cpp, строка 50 · function

```
UE::Mutable::Private::Ptr<ASTOp> UE::Mutable::Private::ASTOpMeshTransform::Clone(MapChildFuncRef mapChild) const
```

AST · строки 50–56

```
52 Объявляет — Ptr<ASTOpMeshTransform> n = new ASTOpMeshTransform();
53 Записывает в n->matrix значение matrix
54 Записывает в n->source значение mapChild(source.child())
55 Возвращает n
```

<a id="sym-531554"></a>

## UE::Mutable::Private::ASTOpMeshTransform::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshTransform.cpp, строка 59 · function

```
void UE::Mutable::Private::ASTOpMeshTransform::ForEachChild(const TFunctionRef<void (ASTChild &)> f)
```

Передаёт управление f с аргументами source. Сам вызов записан как отдельная инструкция.

AST · строки 59–62

```
61 Вызывает f(source)
```

<a id="sym-531555"></a>

## UE::Mutable::Private::ASTOpMeshTransform::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshTransform.cpp, строка 65 · function

```
void UE::Mutable::Private::ASTOpMeshTransform::Link(FProgram & Program,FLinkerOptions *)
```

AST · строки 65–87

```
68 Если (!LinkedAddress)
70   Объявляет — FOperation::MeshTransformArgs Args;
71   Вызывает FMemory::Memzero(Args)
73   Если (source)
75     Записывает в Args.source значение source->LinkedAddress
78   Записывает в Args.matrix значение Program.AddConstant(matrix)
80   Операция — ++Program.NumOps
81   Записывает в LinkedAddress значение MakeProgramAddress(GetOpType(), Program.ByteCode.Num())
83   Вызывает AppendCode(Program.ByteCode, GetOpType())
84   Вызывает AppendCode(Program.ByteCode, Args)
```

<a id="sym-531556"></a>

## UE::Mutable::Private::ASTOpMeshTransform::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshTransform.cpp, строка 90 · function

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpMeshTransform::GetSourceDataDescriptor(FGetSourceDataDescriptorContext * Context) const
```

AST · строки 90–98

```
92 Если (source)
94   Возвращает source->GetSourceDataDescriptor(Context)
97 Возвращает {}
```

<a id="sym-531557"></a>

## UE::Mutable::Private::ASTOpMeshTransform::IsClosedMesh

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshTransform.cpp, строка 101 · function

```
ASTOp::EClosedMeshTest UE::Mutable::Private::ASTOpMeshTransform::IsClosedMesh(TMap<const ASTOp *,EClosedMeshTest> * Cache) const
```

AST · строки 101–108

```
103 Если (source)
105   Возвращает source->IsClosedMesh(Cache)
107 Возвращает EClosedMeshTest::Unknown
```

<a id="sym-531558"></a>

## UE::Mutable::Private::ASTOpMeshTransform::ASTOpMeshTransform

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshTransform.h, строка 30 · prototype

```
UE::Mutable::Private::ASTOpMeshTransform::ASTOpMeshTransform()
```

[Разбор связанной реализации](symbols-0532.md#sym-531549)

<a id="sym-531559"></a>

## UE::Mutable::Private::ASTOpMeshTransform::ASTOpMeshTransform

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshTransform.h, строка 31 · prototype

```
UE::Mutable::Private::ASTOpMeshTransform::ASTOpMeshTransform(const ASTOpMeshTransform &)
```

Явное объявление · строки 31–31

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-531560"></a>

## UE::Mutable::Private::ASTOpMeshTransform::~ASTOpMeshTransform

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshTransform.h, строка 32 · prototype

```
UE::Mutable::Private::ASTOpMeshTransform::~ASTOpMeshTransform()
```

[Разбор связанной реализации](symbols-0532.md#sym-531550)

<a id="sym-531561"></a>

## UE::Mutable::Private::ASTOpMeshTransform::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshTransform.h, строка 35 · function

```
EOpType UE::Mutable::Private::ASTOpMeshTransform::GetOpType() const
```

AST · строки 35–35

```
35 Возвращает EOpType::ME_TRANSFORM
```

<a id="sym-531562"></a>

## UE::Mutable::Private::ASTOpMeshTransform::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshTransform.h, строка 36 · prototype

```
uint32 UE::Mutable::Private::ASTOpMeshTransform::Hash() const
```

[Разбор связанной реализации](symbols-0532.md#sym-531552)

<a id="sym-531563"></a>

## UE::Mutable::Private::ASTOpMeshTransform::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshTransform.h, строка 37 · prototype

```
void UE::Mutable::Private::ASTOpMeshTransform::ForEachChild(const TFunctionRef<void (ASTChild &)>)
```

[Разбор связанной реализации](symbols-0532.md#sym-531554)

<a id="sym-531564"></a>

## UE::Mutable::Private::ASTOpMeshTransform::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshTransform.h, строка 38 · prototype

```
bool UE::Mutable::Private::ASTOpMeshTransform::IsEqual(const ASTOp & otherUntyped) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531551)

<a id="sym-531565"></a>

## UE::Mutable::Private::ASTOpMeshTransform::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshTransform.h, строка 39 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpMeshTransform::Clone(MapChildFuncRef mapChild) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531553)

<a id="sym-531566"></a>

## UE::Mutable::Private::ASTOpMeshTransform::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshTransform.h, строка 40 · prototype

```
void UE::Mutable::Private::ASTOpMeshTransform::Link(FProgram & program,FLinkerOptions * Options)
```

[Разбор связанной реализации](symbols-0532.md#sym-531555)

<a id="sym-531567"></a>

## UE::Mutable::Private::ASTOpMeshTransform::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshTransform.h, строка 41 · prototype

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpMeshTransform::GetSourceDataDescriptor(FGetSourceDataDescriptorContext *) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531556)

<a id="sym-531568"></a>

## UE::Mutable::Private::ASTOpMeshTransform::IsClosedMesh

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshTransform.h, строка 42 · prototype

```
EClosedMeshTest UE::Mutable::Private::ASTOpMeshTransform::IsClosedMesh(TMap<const ASTOp *,EClosedMeshTest> * Cache) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531557)

<a id="sym-531569"></a>

## UE::Mutable::Private::ASTOpMeshTransformWithBone::ASTOpMeshTransformWithBone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshTransformWithBone.cpp, строка 8 · function

```
UE::Mutable::Private::ASTOpMeshTransformWithBone::ASTOpMeshTransformWithBone()
```

Границы Ctags · строки 8–12

```
11 Пустое тело функции.
```

<a id="sym-531570"></a>

## UE::Mutable::Private::ASTOpMeshTransformWithBone::~ASTOpMeshTransformWithBone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshTransformWithBone.cpp, строка 14 · function

```
UE::Mutable::Private::ASTOpMeshTransformWithBone::~ASTOpMeshTransformWithBone()
```

Передаёт управление ASTOp::RemoveChildren без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 14–18

```
17 Вызывает ASTOp::RemoveChildren()
```

<a id="sym-531571"></a>

## UE::Mutable::Private::ASTOpMeshTransformWithBone::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshTransformWithBone.cpp, строка 20 · function

```
uint32 UE::Mutable::Private::ASTOpMeshTransformWithBone::Hash() const
```

Границы Ctags · строки 20–30

```
22 Объявляет — uint32 Result = GetTypeHash(GetOpType());
24 Записывает в Result значение HashCombineFast(Result, GetTypeHash(SourceMesh))
25 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Matrix))
26 Записывает в Result значение HashCombineFast(Result, GetTypeHash(BoneName))
27 Записывает в Result значение HashCombineFast(Result, GetTypeHash(ThresholdFactor))
29 Возвращает Result
```

<a id="sym-531572"></a>

## UE::Mutable::Private::ASTOpMeshTransformWithBone::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshTransformWithBone.cpp, строка 32 · function

```
bool UE::Mutable::Private::ASTOpMeshTransformWithBone::IsEqual(const ASTOp & OtherUntyped) const
```

Границы Ctags · строки 32–43

```
34 Если (GetOpType() == OtherUntyped.GetOpType())
36   Объявляет — const ASTOpMeshTransformWithBone& Other = static_cast<const ASTOpMeshTransformWithBone&>(OtherUntyped);
37   Возвращает SourceMesh == Other.SourceMesh && BoneName == Other.BoneName && Matrix == Other.Matrix && ThresholdFactor == Other.ThresholdFactor
42 Возвращает false
```

<a id="sym-531573"></a>

## UE::Mutable::Private::ASTOpMeshTransformWithBone::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshTransformWithBone.cpp, строка 45 · function

```
UE::Mutable::Private::Ptr<UE::Mutable::Private::ASTOp> UE::Mutable::Private::ASTOpMeshTransformWithBone::Clone(MapChildFuncRef MapChild) const
```

Границы Ctags · строки 45–53

```
47 Объявляет — Ptr<ASTOpMeshTransformWithBone> NewASTOp = new ASTOpMeshTransformWithBone();
48 Записывает в NewASTOp->SourceMesh значение MapChild(SourceMesh.child())
49 Записывает в NewASTOp->Matrix значение MapChild(Matrix.child())
50 Записывает в NewASTOp->BoneName значение BoneName
51 Записывает в NewASTOp->ThresholdFactor значение ThresholdFactor
52 Возвращает NewASTOp
```

<a id="sym-531574"></a>

## UE::Mutable::Private::ASTOpMeshTransformWithBone::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshTransformWithBone.cpp, строка 55 · function

```
void UE::Mutable::Private::ASTOpMeshTransformWithBone::ForEachChild(const TFunctionRef<void (ASTChild &)> Function)
```

Границы Ctags · строки 55–59

```
57 Вызывает Function(SourceMesh)
58 Вызывает Function(Matrix)
```

<a id="sym-531575"></a>

## UE::Mutable::Private::ASTOpMeshTransformWithBone::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshTransformWithBone.cpp, строка 61 · function

```
void UE::Mutable::Private::ASTOpMeshTransformWithBone::Link(FProgram & Program,FLinkerOptions * Options)
```

Границы Ctags · строки 61–86

```
63 Если (!LinkedAddress)
65   Объявляет — FOperation::MeshTransformWithBoneArgs Args;
66   Вызывает FMemory::Memzero(Args)
67   Если (SourceMesh)
69     Записывает в Args.SourceMesh значение SourceMesh->LinkedAddress
72   Если (Matrix)
74     Записывает в Args.Matrix значение Matrix->LinkedAddress
77   Записывает в Args.BoneId значение Program.AddConstant(BoneName)
78   Записывает в Args.ThresholdFactor значение ThresholdFactor
80   Операция — ++Program.NumOps
81   Записывает в LinkedAddress значение MakeProgramAddress(GetOpType(), Program.ByteCode.Num())
83   Вызывает AppendCode(Program.ByteCode, GetOpType())
84   Вызывает AppendCode(Program.ByteCode, Args)
```

<a id="sym-531576"></a>

## UE::Mutable::Private::ASTOpMeshTransformWithBone::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshTransformWithBone.cpp, строка 88 · function

```
UE::Mutable::Private::FSourceDataDescriptor UE::Mutable::Private::ASTOpMeshTransformWithBone::GetSourceDataDescriptor(FGetSourceDataDescriptorContext * Context) const
```

Границы Ctags · строки 88–96

```
90 Если (SourceMesh)
92   Возвращает SourceMesh->GetSourceDataDescriptor(Context)
95 Возвращает {}
```

<a id="sym-531577"></a>

## UE::Mutable::Private::ASTOpMeshTransformWithBone::ASTOpMeshTransformWithBone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshTransformWithBone.h, строка 29 · prototype

```
UE::Mutable::Private::ASTOpMeshTransformWithBone::ASTOpMeshTransformWithBone()
```

[Разбор связанной реализации](symbols-0532.md#sym-531569)

<a id="sym-531578"></a>

## UE::Mutable::Private::ASTOpMeshTransformWithBone::ASTOpMeshTransformWithBone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshTransformWithBone.h, строка 30 · prototype

```
UE::Mutable::Private::ASTOpMeshTransformWithBone::ASTOpMeshTransformWithBone(const ASTOpMeshTransformWithBone &)
```

Явное объявление · строки 30–30

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-531579"></a>

## UE::Mutable::Private::ASTOpMeshTransformWithBone::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshTransformWithBone.h, строка 33 · function

```
EOpType UE::Mutable::Private::ASTOpMeshTransformWithBone::GetOpType() const
```

AST · строки 33–33

```
33 Возвращает EOpType::ME_TRANSFORMWITHBONE
```

<a id="sym-531580"></a>

## UE::Mutable::Private::ASTOpMeshTransformWithBone::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshTransformWithBone.h, строка 34 · prototype

```
uint32 UE::Mutable::Private::ASTOpMeshTransformWithBone::Hash() const
```

[Разбор связанной реализации](symbols-0532.md#sym-531571)

<a id="sym-531581"></a>

## UE::Mutable::Private::ASTOpMeshTransformWithBone::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshTransformWithBone.h, строка 35 · prototype

```
bool UE::Mutable::Private::ASTOpMeshTransformWithBone::IsEqual(const ASTOp & otherUntyped) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531572)

<a id="sym-531582"></a>

## UE::Mutable::Private::ASTOpMeshTransformWithBone::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshTransformWithBone.h, строка 36 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpMeshTransformWithBone::Clone(MapChildFuncRef mapChild) const
```

Реализация для этой записи пока не установлена.

<a id="sym-531583"></a>

## UE::Mutable::Private::ASTOpMeshTransformWithBone::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshTransformWithBone.h, строка 37 · prototype

```
void UE::Mutable::Private::ASTOpMeshTransformWithBone::ForEachChild(const TFunctionRef<void (ASTChild &)>)
```

[Разбор связанной реализации](symbols-0532.md#sym-531574)

<a id="sym-531584"></a>

## UE::Mutable::Private::ASTOpMeshTransformWithBone::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshTransformWithBone.h, строка 38 · prototype

```
void UE::Mutable::Private::ASTOpMeshTransformWithBone::Link(FProgram & program,FLinkerOptions * Options)
```

[Разбор связанной реализации](symbols-0532.md#sym-531575)

<a id="sym-531585"></a>

## UE::Mutable::Private::ASTOpMeshTransformWithBone::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshTransformWithBone.h, строка 39 · prototype

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpMeshTransformWithBone::GetSourceDataDescriptor(FGetSourceDataDescriptorContext *) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531576)

<a id="sym-531586"></a>

## UE::Mutable::Private::ASTOpMeshTransformWithBoundingMesh::ASTOpMeshTransformWithBoundingMesh

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshTransformWithBoundingMesh.cpp, строка 8 · function

```
UE::Mutable::Private::ASTOpMeshTransformWithBoundingMesh::ASTOpMeshTransformWithBoundingMesh()
```

Границы Ctags · строки 8–13

```
12 Пустое тело функции.
```

<a id="sym-531587"></a>

## UE::Mutable::Private::ASTOpMeshTransformWithBoundingMesh::~ASTOpMeshTransformWithBoundingMesh

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshTransformWithBoundingMesh.cpp, строка 15 · function

```
UE::Mutable::Private::ASTOpMeshTransformWithBoundingMesh::~ASTOpMeshTransformWithBoundingMesh()
```

Передаёт управление ASTOp::RemoveChildren без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 15–19

```
18 Вызывает ASTOp::RemoveChildren()
```

<a id="sym-531588"></a>

## UE::Mutable::Private::ASTOpMeshTransformWithBoundingMesh::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshTransformWithBoundingMesh.cpp, строка 21 · function

```
uint32 UE::Mutable::Private::ASTOpMeshTransformWithBoundingMesh::Hash() const
```

Границы Ctags · строки 21–30

```
23 Объявляет — uint32 Result = GetTypeHash(GetOpType());
25 Записывает в Result значение HashCombineFast(Result, GetTypeHash(source))
26 Записывает в Result значение HashCombineFast(Result, GetTypeHash(boundingMesh))
27 Записывает в Result значение HashCombineFast(Result, GetTypeHash(matrix))
29 Возвращает Result
```

<a id="sym-531589"></a>

## UE::Mutable::Private::ASTOpMeshTransformWithBoundingMesh::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshTransformWithBoundingMesh.cpp, строка 32 · function

```
bool UE::Mutable::Private::ASTOpMeshTransformWithBoundingMesh::IsEqual(const ASTOp & otherUntyped) const
```

Границы Ctags · строки 32–40

```
34 Если (GetOpType() == otherUntyped.GetOpType())
36   Объявляет — const ASTOpMeshTransformWithBoundingMesh& other = static_cast<const ASTOpMeshTransformWithBoundingMesh&>(otherUntyped);
37   Возвращает source == other.source && boundingMesh == other.boundingMesh && matrix == other.matrix
39 Возвращает false
```

<a id="sym-531590"></a>

## UE::Mutable::Private::ASTOpMeshTransformWithBoundingMesh::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshTransformWithBoundingMesh.cpp, строка 42 · function

```
UE::Mutable::Private::Ptr<UE::Mutable::Private::ASTOp> UE::Mutable::Private::ASTOpMeshTransformWithBoundingMesh::Clone(MapChildFuncRef mapChild) const
```

Границы Ctags · строки 42–49

```
44 Объявляет — Ptr<ASTOpMeshTransformWithBoundingMesh> n = new ASTOpMeshTransformWithBoundingMesh();
45 Записывает в n->source значение mapChild(source.child())
46 Записывает в n->boundingMesh значение mapChild(boundingMesh.child())
47 Записывает в n->matrix значение mapChild(matrix.child())
48 Возвращает n
```

<a id="sym-531591"></a>

## UE::Mutable::Private::ASTOpMeshTransformWithBoundingMesh::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshTransformWithBoundingMesh.cpp, строка 51 · function

```
void UE::Mutable::Private::ASTOpMeshTransformWithBoundingMesh::ForEachChild(const TFunctionRef<void (ASTChild &)> f)
```

Границы Ctags · строки 51–56

```
53 Вызывает f(source)
54 Вызывает f(boundingMesh)
55 Вызывает f(matrix)
```

<a id="sym-531592"></a>

## UE::Mutable::Private::ASTOpMeshTransformWithBoundingMesh::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshTransformWithBoundingMesh.cpp, строка 58 · function

```
void UE::Mutable::Private::ASTOpMeshTransformWithBoundingMesh::Link(FProgram & Program,FLinkerOptions * Options)
```

Границы Ctags · строки 58–84

```
60 Если (!LinkedAddress)
62   Объявляет — FOperation::MeshTransformWithinMeshArgs Args;
63   Вызывает FMemory::Memzero(Args)
65   Если (source)
67     Записывает в Args.sourceMesh значение source->LinkedAddress
69   Если (boundingMesh)
71     Записывает в Args.boundingMesh значение boundingMesh->LinkedAddress
73   Если (matrix)
75     Записывает в Args.matrix значение matrix->LinkedAddress
78   Операция — ++Program.NumOps
79   Записывает в LinkedAddress значение MakeProgramAddress(GetOpType(), Program.ByteCode.Num())
81   Вызывает AppendCode(Program.ByteCode, GetOpType())
82   Вызывает AppendCode(Program.ByteCode, Args)
```

<a id="sym-531593"></a>

## UE::Mutable::Private::ASTOpMeshTransformWithBoundingMesh::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshTransformWithBoundingMesh.cpp, строка 86 · function

```
UE::Mutable::Private::FSourceDataDescriptor UE::Mutable::Private::ASTOpMeshTransformWithBoundingMesh::GetSourceDataDescriptor(FGetSourceDataDescriptorContext * Context) const
```

Границы Ctags · строки 86–94

```
88 Если (source)
90   Возвращает source->GetSourceDataDescriptor(Context)
93 Возвращает {}
```

<a id="sym-531594"></a>

## UE::Mutable::Private::ASTOpMeshTransformWithBoundingMesh::ASTOpMeshTransformWithBoundingMesh

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshTransformWithBoundingMesh.h, строка 29 · prototype

```
UE::Mutable::Private::ASTOpMeshTransformWithBoundingMesh::ASTOpMeshTransformWithBoundingMesh()
```

[Разбор связанной реализации](symbols-0532.md#sym-531586)

<a id="sym-531595"></a>

## UE::Mutable::Private::ASTOpMeshTransformWithBoundingMesh::ASTOpMeshTransformWithBoundingMesh

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshTransformWithBoundingMesh.h, строка 30 · prototype

```
UE::Mutable::Private::ASTOpMeshTransformWithBoundingMesh::ASTOpMeshTransformWithBoundingMesh(const ASTOpMeshTransformWithBoundingMesh &)
```

Явное объявление · строки 30–30

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-531596"></a>

## UE::Mutable::Private::ASTOpMeshTransformWithBoundingMesh::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshTransformWithBoundingMesh.h, строка 33 · function

```
EOpType UE::Mutable::Private::ASTOpMeshTransformWithBoundingMesh::GetOpType() const
```

AST · строки 33–33

```
33 Возвращает EOpType::ME_TRANSFORMWITHMESH
```

<a id="sym-531597"></a>

## UE::Mutable::Private::ASTOpMeshTransformWithBoundingMesh::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshTransformWithBoundingMesh.h, строка 34 · prototype

```
uint32 UE::Mutable::Private::ASTOpMeshTransformWithBoundingMesh::Hash() const
```

[Разбор связанной реализации](symbols-0532.md#sym-531588)

<a id="sym-531598"></a>

## UE::Mutable::Private::ASTOpMeshTransformWithBoundingMesh::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshTransformWithBoundingMesh.h, строка 35 · prototype

```
bool UE::Mutable::Private::ASTOpMeshTransformWithBoundingMesh::IsEqual(const ASTOp & otherUntyped) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531589)

<a id="sym-531599"></a>

## UE::Mutable::Private::ASTOpMeshTransformWithBoundingMesh::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshTransformWithBoundingMesh.h, строка 36 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpMeshTransformWithBoundingMesh::Clone(MapChildFuncRef mapChild) const
```

Реализация для этой записи пока не установлена.

<a id="sym-531600"></a>

## UE::Mutable::Private::ASTOpMeshTransformWithBoundingMesh::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshTransformWithBoundingMesh.h, строка 37 · prototype

```
void UE::Mutable::Private::ASTOpMeshTransformWithBoundingMesh::ForEachChild(const TFunctionRef<void (ASTChild &)>)
```

[Разбор связанной реализации](symbols-0532.md#sym-531591)

<a id="sym-531601"></a>

## UE::Mutable::Private::ASTOpMeshTransformWithBoundingMesh::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshTransformWithBoundingMesh.h, строка 38 · prototype

```
void UE::Mutable::Private::ASTOpMeshTransformWithBoundingMesh::Link(FProgram & program,FLinkerOptions * Options)
```

[Разбор связанной реализации](symbols-0532.md#sym-531592)

<a id="sym-531602"></a>

## UE::Mutable::Private::ASTOpMeshTransformWithBoundingMesh::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpMeshTransformWithBoundingMesh.h, строка 39 · prototype

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpMeshTransformWithBoundingMesh::GetSourceDataDescriptor(FGetSourceDataDescriptorContext *) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531593)

<a id="sym-531603"></a>

## UE::Mutable::Private::ASTOpParameter::~ASTOpParameter

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpParameter.cpp, строка 15 · function

```
UE::Mutable::Private::ASTOpParameter::~ASTOpParameter()
```

Передаёт управление ASTOp::RemoveChildren без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 15–19

```
18 Вызывает ASTOp::RemoveChildren()
```

<a id="sym-531604"></a>

## UE::Mutable::Private::ASTOpParameter::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpParameter.cpp, строка 22 · function

```
void UE::Mutable::Private::ASTOpParameter::ForEachChild(const TFunctionRef<void (ASTChild &)> f)
```

AST · строки 22–33

```
24 Перебор — for (FRangeData& c : Ranges)
26   Вызывает f(c.rangeSize)
29 Перебор — for (TPair<FParameterKey, ASTChild>& Element : ImageOperations)
31   Вызывает f(Element.Value)
```

<a id="sym-531605"></a>

## UE::Mutable::Private::ASTOpParameter::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpParameter.cpp, строка 36 · function

```
bool UE::Mutable::Private::ASTOpParameter::IsEqual(const ASTOp & OtherUntyped) const
```

AST · строки 36–47

```
38 Если (OtherUntyped.GetOpType() == GetOpType())
40   Объявляет — const ASTOpParameter* Other = static_cast<const ASTOpParameter*>(&OtherUntyped);
41   Возвращает Type == Other->Type && Parameter == Other->Parameter && Ranges == Other->Ranges && ImageOperations == Other->ImageOperations
46 Возвращает false
```

<a id="sym-531606"></a>

## UE::Mutable::Private::ASTOpParameter::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpParameter.cpp, строка 50 · function

```
UE::Mutable::Private::Ptr<ASTOp> UE::Mutable::Private::ASTOpParameter::Clone(MapChildFuncRef MapChild) const
```

AST · строки 50–67

```
52 Объявляет — Ptr<ASTOpParameter> n = new ASTOpParameter();
53 Записывает в n->Type значение Type
54 Записывает в n->Parameter значение Parameter
56 Перебор — for (const FRangeData& c : Ranges)
58   Вызывает n->Ranges.Emplace(n.get(), MapChild(c.rangeSize.child()), c.rangeName, c.rangeUID)
61 Перебор — for (const TPair<FParameterKey, ASTChild>& ImageOperation : ImageOperations)
63   Вызывает n->ImageOperations.Add(ImageOperation.Key, ASTChild(n, MapChild(ImageOperation.Value.child())))
66 Возвращает n
```

<a id="sym-531607"></a>

## UE::Mutable::Private::ASTOpParameter::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpParameter.cpp, строка 70 · function

```
EOpType UE::Mutable::Private::ASTOpParameter::GetOpType() const
```

AST · строки 70–73

```
72 Возвращает Type
```

<a id="sym-531608"></a>

## UE::Mutable::Private::ASTOpParameter::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpParameter.cpp, строка 76 · function

```
uint32 UE::Mutable::Private::ASTOpParameter::Hash() const
```

AST · строки 76–84

```
78 Объявляет — uint32 Result = GetTypeHash(GetOpType());
80 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Parameter.Type))
81 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Parameter.Name.Len()))
83 Возвращает Result
```

<a id="sym-531609"></a>

## UE::Mutable::Private::ASTOpParameter::Assert

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpParameter.cpp, строка 87 · function

```
void UE::Mutable::Private::ASTOpParameter::Assert()
```

Передаёт управление ASTOp::Assert без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 87–90

```
89 Вызывает ASTOp::Assert()
```

<a id="sym-531610"></a>

## UE::Mutable::Private::ASTOpParameter::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpParameter.cpp, строка 93 · function

```
void UE::Mutable::Private::ASTOpParameter::Link(FProgram & Program,FLinkerOptions *)
```

AST · строки 93–162

```
96 Если (!LinkedAddress)
98   Записывает в LinkedParameterIndex значение Program.Parameters.Find(Parameter)
102   Вызывает check(LinkedParameterIndex != INDEX_NONE)
104   Операция — ++Program.NumOps
105   Записывает в LinkedAddress значение MakeProgramAddress(Type, Program.ByteCode.Num())
107   Вызывает AppendCode(Program.ByteCode, Type)
109   Если (Type == EOpType::MI_PARAMETER)
111     Объявляет — FOperation::MaterialParameterArgs Args;
112     Вызывает FMemory::Memzero(Args)
113     Записывает в Args.Variable значение (FOperation::ADDRESS)LinkedParameterIndex
116     Объявляет — TArray<FName> ImageParameterNames;
117     Объявляет — TArray<uint32> ImageParameterOperations;
118     Перебор — for (const TPair<FParameterKey, ASTChild>& Element : ImageOperations)
120       Вызывает ImageParameterNames.Add(Element.Key.ParameterName)
121       Вызывает ImageParameterOperations.Add(Element.Value->LinkedAddress)
124     Записывает в Args.ImageParameterNames значение Program.AddConstant(ImageParameterNames)
125     Записывает в Args.ImageParameterAddress значение Program.AddConstant(ImageParameterOperations)
128     Перебор — for (const FRangeData& d : Ranges)
130       Объявляет — FOperation::ADDRESS sizeAt = 0;
131       Объявляет — uint16 rangeId = 0;
132       Вызывает LinkRange(Program, d, sizeAt, rangeId)
133       Вызывает Program.Parameters[LinkedParameterIndex].Ranges.Add(rangeId)
136     Вызывает AppendCode(Program.ByteCode, Args)
138     Перебор — for (const TPair<FParameterKey, ASTChild>& Element : ImageOperations)
140       Вызывает AppendCode(Program.ByteCode, Element.Key.LayerIndex)
144   Иначе
146     Объявляет — FOperation::ParameterArgs Args;
147     Вызывает FMemory::Memzero(Args)
148     Записывает в Args.variable значение (FOperation::ADDRESS)LinkedParameterIndex
150     Перебор — for (const FRangeData& d : Ranges)
152       Объявляет — FOperation::ADDRESS sizeAt = 0;
153       Объявляет — uint16 rangeId = 0;
154       Вызывает LinkRange(Program, d, sizeAt, rangeId)
155       Вызывает Program.Parameters[LinkedParameterIndex].Ranges.Add(rangeId)
158     Вызывает AppendCode(Program.ByteCode, Args)
```

<a id="sym-531611"></a>

## UE::Mutable::Private::ASTOpParameter::EvaluateInt

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpParameter.cpp, строка 165 · function

```
int32 UE::Mutable::Private::ASTOpParameter::EvaluateInt(ASTOpList & facts,bool & bOutUnknown) const
```

AST · строки 165–190

```
167 Записывает в bOutUnknown значение true
170 Перебор — for (const auto& f : facts)
172   Если (f->GetOpType() == EOpType::BO_EQUAL_INT_CONST)
174     Объявляет — const ASTOpBoolEqualIntConst* typedFact = static_cast<const ASTOpBoolEqualIntConst*>(f.get());
175     Объявляет — Ptr<ASTOp> Value = typedFact->Value.child();
176     Если (Value.get() == this)
178       Записывает в bOutUnknown значение false
179       Возвращает typedFact->Constant
181     Иначе
189 Возвращает 0
```

<a id="sym-531612"></a>

## UE::Mutable::Private::ASTOpParameter::EvaluateBool

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpParameter.cpp, строка 193 · function

```
ASTOp::FBoolEvalResult UE::Mutable::Private::ASTOpParameter::EvaluateBool(ASTOpList &,FEvaluateBoolCache *) const
```

AST · строки 193–197

```
195 Вызывает check(Type == EOpType::BO_PARAMETER)
196 Возвращает BET_UNKNOWN
```

<a id="sym-531613"></a>

## UE::Mutable::Private::ASTOpParameter::GetImageDesc

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpParameter.cpp, строка 200 · function

```
FImageDesc UE::Mutable::Private::ASTOpParameter::GetImageDesc(bool,FGetImageDescContext * Context) const
```

AST · строки 200–217

```
202 Объявляет — FImageDesc Result;
204 Если (Type == EOpType::MI_PARAMETER)
206   Если (Context)
208     Если (const ASTChild* Image = ImageOperations.Find(Context->ParameterKey))
210       Вызывает check(Image->Child)
211       Записывает в Result значение Image->Child->GetImageDesc()
216 Возвращает Result
```

<a id="sym-531614"></a>

## UE::Mutable::Private::ASTOpParameter::IsColorConstant

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpParameter.cpp, строка 220 · function

```
bool UE::Mutable::Private::ASTOpParameter::IsColorConstant(FVector4f &) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 220–223

```
222 Возвращает false
```

<a id="sym-531615"></a>

## UE::Mutable::Private::ASTOpParameter::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpParameter.h, строка 43 · prototype

```
EOpType UE::Mutable::Private::ASTOpParameter::GetOpType() const
```

[Разбор связанной реализации](symbols-0532.md#sym-531607)

Комментарий исходника

```
ASTOp interface.
```

<a id="sym-531616"></a>

## UE::Mutable::Private::ASTOpParameter::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpParameter.h, строка 44 · prototype

```
uint32 UE::Mutable::Private::ASTOpParameter::Hash() const
```

[Разбор связанной реализации](symbols-0532.md#sym-531608)

<a id="sym-531617"></a>

## UE::Mutable::Private::ASTOpParameter::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpParameter.h, строка 45 · prototype

```
void UE::Mutable::Private::ASTOpParameter::ForEachChild(const TFunctionRef<void (ASTChild &)>)
```

[Разбор связанной реализации](symbols-0532.md#sym-531604)

<a id="sym-531618"></a>

## UE::Mutable::Private::ASTOpParameter::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpParameter.h, строка 46 · prototype

```
bool UE::Mutable::Private::ASTOpParameter::IsEqual(const ASTOp &) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531605)

<a id="sym-531619"></a>

## UE::Mutable::Private::ASTOpParameter::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpParameter.h, строка 47 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpParameter::Clone(MapChildFuncRef) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531606)

<a id="sym-531620"></a>

## UE::Mutable::Private::ASTOpParameter::Assert

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpParameter.h, строка 48 · prototype

```
void UE::Mutable::Private::ASTOpParameter::Assert()
```

[Разбор связанной реализации](symbols-0532.md#sym-531609)

<a id="sym-531621"></a>

## UE::Mutable::Private::ASTOpParameter::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpParameter.h, строка 49 · prototype

```
void UE::Mutable::Private::ASTOpParameter::Link(FProgram &,FLinkerOptions *)
```

[Разбор связанной реализации](symbols-0532.md#sym-531610)

<a id="sym-531622"></a>

## UE::Mutable::Private::ASTOpParameter::EvaluateInt

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpParameter.h, строка 50 · prototype

```
int UE::Mutable::Private::ASTOpParameter::EvaluateInt(ASTOpList & Facts,bool & bOutUnknown) const
```

Реализация для этой записи пока не установлена.

<a id="sym-531623"></a>

## UE::Mutable::Private::ASTOpParameter::EvaluateBool

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpParameter.h, строка 51 · prototype

```
FBoolEvalResult UE::Mutable::Private::ASTOpParameter::EvaluateBool(ASTOpList & Facts,FEvaluateBoolCache * =nullptr) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531612)

<a id="sym-531624"></a>

## UE::Mutable::Private::ASTOpParameter::GetImageDesc

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpParameter.h, строка 52 · prototype

```
FImageDesc UE::Mutable::Private::ASTOpParameter::GetImageDesc(bool,FGetImageDescContext *) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531613)

<a id="sym-531625"></a>

## UE::Mutable::Private::ASTOpParameter::IsColorConstant

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpParameter.h, строка 53 · prototype

```
bool UE::Mutable::Private::ASTOpParameter::IsColorConstant(FVector4f & OutColor) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531614)

<a id="sym-531626"></a>

## UE::Mutable::Private::ASTOpReferenceResource::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpReferenceResource.cpp, строка 15 · function

```
void UE::Mutable::Private::ASTOpReferenceResource::ForEachChild(const TFunctionRef<void (ASTChild &)>)
```

AST · строки 15–17

```
16 Пустое тело функции.
```

<a id="sym-531627"></a>

## UE::Mutable::Private::ASTOpReferenceResource::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpReferenceResource.cpp, строка 21 · function

```
bool UE::Mutable::Private::ASTOpReferenceResource::IsEqual(const ASTOp & otherUntyped) const
```

AST · строки 21–29

```
23 Если (otherUntyped.GetOpType() == GetOpType())
25   Объявляет — const ASTOpReferenceResource* other = static_cast<const ASTOpReferenceResource*>(&otherUntyped);
26   Возвращает Type == other->Type && ID == other->ID && bForceLoad == other->bForceLoad && ImageDesc == other->ImageDesc
28 Возвращает false
```

<a id="sym-531628"></a>

## UE::Mutable::Private::ASTOpReferenceResource::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpReferenceResource.cpp, строка 33 · function

```
UE::Mutable::Private::Ptr<ASTOp> UE::Mutable::Private::ASTOpReferenceResource::Clone(MapChildFuncRef) const
```

AST · строки 33–41

```
35 Объявляет — Ptr<ASTOpReferenceResource> n = new ASTOpReferenceResource();
36 Записывает в n->Type значение Type
37 Записывает в n->ID значение ID
38 Записывает в n->bForceLoad значение bForceLoad
39 Записывает в n->ImageDesc значение ImageDesc
40 Возвращает n
```

<a id="sym-531629"></a>

## UE::Mutable::Private::ASTOpReferenceResource::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpReferenceResource.cpp, строка 45 · function

```
uint32 UE::Mutable::Private::ASTOpReferenceResource::Hash() const
```

AST · строки 45–52

```
47 Объявляет — uint32 Result = GetTypeHash(GetOpType());
49 Записывает в Result значение HashCombineFast(Result, GetTypeHash(ID))
51 Возвращает Result
```

<a id="sym-531630"></a>

## UE::Mutable::Private::ASTOpReferenceResource::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpReferenceResource.cpp, строка 56 · function

```
void UE::Mutable::Private::ASTOpReferenceResource::Link(FProgram & Program,FLinkerOptions * Options)
```

AST · строки 56–72

```
58 Если (!LinkedAddress)
60   Объявляет — FOperation::ResourceReferenceArgs Args;
61   Вызывает FMemory::Memzero(Args)
62   Записывает в Args.ID значение ID
63   Записывает в Args.ForceLoad значение bForceLoad ? 1 : 0
64   Записывает в Args.ImageDesc значение ImageDesc
66   Операция — ++Program.NumOps
67   Записывает в LinkedAddress значение MakeProgramAddress(Type, Program.ByteCode.Num())
69   Вызывает AppendCode(Program.ByteCode, Type)
70   Вызывает AppendCode(Program.ByteCode, Args)
```

<a id="sym-531631"></a>

## UE::Mutable::Private::ASTOpReferenceResource::GetImageDesc

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpReferenceResource.cpp, строка 76 · function

```
FImageDesc UE::Mutable::Private::ASTOpReferenceResource::GetImageDesc(bool,class FGetImageDescContext *) const
```

AST · строки 76–79

```
78 Возвращает ImageDesc
```

<a id="sym-531632"></a>

## UE::Mutable::Private::ASTOpReferenceResource::GetBlockLayoutSize

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpReferenceResource.cpp, строка 83 · function

```
void UE::Mutable::Private::ASTOpReferenceResource::GetBlockLayoutSize(uint64 BlockId,int32 * pBlockX,int32 * pBlockY,FBlockLayoutSizeCache *)
```

AST · строки 83–98

```
85 Выбор ветви — switch (Type)
88   Ветка EOpType::IM_REFERENCE
90     Записывает в *pBlockX значение 0
91     Записывает в *pBlockY значение 0
92     Выходит из ближайшего цикла или switch — break;
95   Ветка default
96     Вызывает checkf(false, TEXT("Instruction not supported"))
```

<a id="sym-531633"></a>

## UE::Mutable::Private::ASTOpReferenceResource::GetLayoutBlockSize

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpReferenceResource.cpp, строка 102 · function

```
void UE::Mutable::Private::ASTOpReferenceResource::GetLayoutBlockSize(int32 * pBlockX,int32 * pBlockY)
```

AST · строки 102–118

```
104 Выбор ветви — switch (Type)
107   Ветка EOpType::IM_REFERENCE
110     Записывает в *pBlockX значение 0
111     Записывает в *pBlockY значение 0
112     Выходит из ближайшего цикла или switch — break;
115   Ветка default
116     Вызывает checkf(false, TEXT("Instruction not supported"))
```

<a id="sym-531634"></a>

## UE::Mutable::Private::ASTOpReferenceResource::GetNonBlackRect

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpReferenceResource.cpp, строка 122 · function

```
bool UE::Mutable::Private::ASTOpReferenceResource::GetNonBlackRect(FImageRect &) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 122–125

```
124 Возвращает false
```

<a id="sym-531635"></a>

## UE::Mutable::Private::ASTOpReferenceResource::GetImageSizeExpression

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpReferenceResource.cpp, строка 128 · function

```
UE::Mutable::Private::Ptr<ImageSizeExpression> UE::Mutable::Private::ASTOpReferenceResource::GetImageSizeExpression() const
```

AST · строки 128–134

```
130 Объявляет — Ptr<ImageSizeExpression> pRes = new ImageSizeExpression;
131 Записывает в pRes->type значение ImageSizeExpression::ISET_UNKNOWN
133 Возвращает pRes
```

<a id="sym-531636"></a>

## UE::Mutable::Private::ASTOpReferenceResource::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpReferenceResource.cpp, строка 137 · function

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpReferenceResource::GetSourceDataDescriptor(FGetSourceDataDescriptorContext *) const
```

AST · строки 137–140

```
139 Возвращает SourceDataDescriptor
```

<a id="sym-531637"></a>

## UE::Mutable::Private::ASTOpReferenceResource::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpReferenceResource.h, строка 46 · function

```
EOpType UE::Mutable::Private::ASTOpReferenceResource::GetOpType() const
```

AST · строки 46–46

```
46 Возвращает Type
```

<a id="sym-531638"></a>

## UE::Mutable::Private::ASTOpReferenceResource::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpReferenceResource.h, строка 47 · prototype

```
void UE::Mutable::Private::ASTOpReferenceResource::ForEachChild(const TFunctionRef<void (ASTChild &)>)
```

[Разбор связанной реализации](symbols-0532.md#sym-531626)

<a id="sym-531639"></a>

## UE::Mutable::Private::ASTOpReferenceResource::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpReferenceResource.h, строка 48 · prototype

```
bool UE::Mutable::Private::ASTOpReferenceResource::IsEqual(const ASTOp & otherUntyped) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531627)

<a id="sym-531640"></a>

## UE::Mutable::Private::ASTOpReferenceResource::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpReferenceResource.h, строка 49 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpReferenceResource::Clone(MapChildFuncRef mapChild) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531628)

<a id="sym-531641"></a>

## UE::Mutable::Private::ASTOpReferenceResource::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpReferenceResource.h, строка 50 · prototype

```
uint32 UE::Mutable::Private::ASTOpReferenceResource::Hash() const
```

[Разбор связанной реализации](symbols-0532.md#sym-531629)

<a id="sym-531642"></a>

## UE::Mutable::Private::ASTOpReferenceResource::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpReferenceResource.h, строка 51 · prototype

```
void UE::Mutable::Private::ASTOpReferenceResource::Link(FProgram & program,FLinkerOptions *)
```

[Разбор связанной реализации](symbols-0532.md#sym-531630)

<a id="sym-531643"></a>

## UE::Mutable::Private::ASTOpReferenceResource::GetImageDesc

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpReferenceResource.h, строка 52 · prototype

```
FImageDesc UE::Mutable::Private::ASTOpReferenceResource::GetImageDesc(bool,class FGetImageDescContext *) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531631)

<a id="sym-531644"></a>

## UE::Mutable::Private::ASTOpReferenceResource::GetBlockLayoutSize

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpReferenceResource.h, строка 53 · prototype

```
void UE::Mutable::Private::ASTOpReferenceResource::GetBlockLayoutSize(uint64 BlockId,int32 * pBlockX,int32 * pBlockY,FBlockLayoutSizeCache * cache)
```

[Разбор связанной реализации](symbols-0532.md#sym-531632)

<a id="sym-531645"></a>

## UE::Mutable::Private::ASTOpReferenceResource::GetLayoutBlockSize

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpReferenceResource.h, строка 54 · prototype

```
void UE::Mutable::Private::ASTOpReferenceResource::GetLayoutBlockSize(int32 * pBlockX,int32 * pBlockY)
```

[Разбор связанной реализации](symbols-0532.md#sym-531633)

<a id="sym-531646"></a>

## UE::Mutable::Private::ASTOpReferenceResource::GetNonBlackRect

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpReferenceResource.h, строка 55 · prototype

```
bool UE::Mutable::Private::ASTOpReferenceResource::GetNonBlackRect(FImageRect & maskUsage) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531634)

<a id="sym-531647"></a>

## UE::Mutable::Private::ASTOpReferenceResource::GetImageSizeExpression

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpReferenceResource.h, строка 56 · prototype

```
Ptr<ImageSizeExpression> UE::Mutable::Private::ASTOpReferenceResource::GetImageSizeExpression() const
```

[Разбор связанной реализации](symbols-0532.md#sym-531635)

<a id="sym-531648"></a>

## UE::Mutable::Private::ASTOpReferenceResource::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpReferenceResource.h, строка 57 · prototype

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpReferenceResource::GetSourceDataDescriptor(FGetSourceDataDescriptorContext *) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531636)

<a id="sym-531649"></a>

## UE::Mutable::Private::ASTOpScalarArithmetic::ASTOpScalarArithmetic

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpScalarArithmetic.cpp, строка 13 · function

```
UE::Mutable::Private::ASTOpScalarArithmetic::ASTOpScalarArithmetic()
```

AST · строки 13–17

```
14 Инициализирует — : A(this) , B(this)
16 Пустое тело функции.
```

<a id="sym-531650"></a>

## UE::Mutable::Private::ASTOpScalarArithmetic::~ASTOpScalarArithmetic

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpScalarArithmetic.cpp, строка 20 · function

```
UE::Mutable::Private::ASTOpScalarArithmetic::~ASTOpScalarArithmetic()
```

Передаёт управление ASTOp::RemoveChildren без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 20–24

```
23 Вызывает ASTOp::RemoveChildren()
```

<a id="sym-531651"></a>

## UE::Mutable::Private::ASTOpScalarArithmetic::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpScalarArithmetic.cpp, строка 27 · function

```
bool UE::Mutable::Private::ASTOpScalarArithmetic::IsEqual(const ASTOp & OtherUntyped) const
```

AST · строки 27–37

```
29 Если (OtherUntyped.GetOpType()==GetOpType())
31   Объявляет — const ASTOpScalarArithmetic* Other = static_cast<const ASTOpScalarArithmetic*>(&OtherUntyped);
32   Возвращает A == Other->A && B == Other->B && Operation == Other->Operation
36 Возвращает false
```

<a id="sym-531652"></a>

## UE::Mutable::Private::ASTOpScalarArithmetic::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpScalarArithmetic.cpp, строка 40 · function

```
uint32 UE::Mutable::Private::ASTOpScalarArithmetic::Hash() const
```

AST · строки 40–49

```
42 Объявляет — uint32 Result = GetTypeHash(GetOpType());
44 Записывает в Result значение HashCombineFast(Result, GetTypeHash(A))
45 Записывает в Result значение HashCombineFast(Result, GetTypeHash(B))
46 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Operation))
48 Возвращает Result
```

<a id="sym-531653"></a>

## UE::Mutable::Private::ASTOpScalarArithmetic::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpScalarArithmetic.cpp, строка 52 · function

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpScalarArithmetic::Clone(MapChildFuncRef MapChild) const
```

AST · строки 52–59

```
54 Объявляет — Ptr<ASTOpScalarArithmetic> New = new ASTOpScalarArithmetic();
55 Записывает в New->A значение MapChild(A.child())
56 Записывает в New->B значение MapChild(B.child())
57 Записывает в New->Operation значение Operation
58 Возвращает New
```

<a id="sym-531654"></a>

## UE::Mutable::Private::ASTOpScalarArithmetic::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpScalarArithmetic.cpp, строка 62 · function

```
void UE::Mutable::Private::ASTOpScalarArithmetic::ForEachChild(const TFunctionRef<void (ASTChild &)> Func)
```

AST · строки 62–66

```
64 Вызывает Func(A)
65 Вызывает Func(B)
```

<a id="sym-531655"></a>

## UE::Mutable::Private::ASTOpScalarArithmetic::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpScalarArithmetic.cpp, строка 69 · function

```
void UE::Mutable::Private::ASTOpScalarArithmetic::Link(FProgram & Program,FLinkerOptions *)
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

<a id="sym-531656"></a>

## UE::Mutable::Private::ASTOpScalarArithmetic::ASTOpScalarArithmetic

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpScalarArithmetic.h, строка 26 · prototype

```
UE::Mutable::Private::ASTOpScalarArithmetic::ASTOpScalarArithmetic()
```

[Разбор связанной реализации](symbols-0532.md#sym-531649)

<a id="sym-531657"></a>

## UE::Mutable::Private::ASTOpScalarArithmetic::ASTOpScalarArithmetic

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpScalarArithmetic.h, строка 27 · prototype

```
UE::Mutable::Private::ASTOpScalarArithmetic::ASTOpScalarArithmetic(const ASTOpScalarArithmetic &)
```

Явное объявление · строки 27–27

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-531658"></a>

## UE::Mutable::Private::ASTOpScalarArithmetic::~ASTOpScalarArithmetic

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpScalarArithmetic.h, строка 28 · prototype

```
UE::Mutable::Private::ASTOpScalarArithmetic::~ASTOpScalarArithmetic()
```

[Разбор связанной реализации](symbols-0532.md#sym-531650)

<a id="sym-531659"></a>

## UE::Mutable::Private::ASTOpScalarArithmetic::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpScalarArithmetic.h, строка 31 · function

```
EOpType UE::Mutable::Private::ASTOpScalarArithmetic::GetOpType() const
```

AST · строки 31–31

```
31 Возвращает EOpType::SC_ARITHMETIC
```

<a id="sym-531660"></a>

## UE::Mutable::Private::ASTOpScalarArithmetic::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpScalarArithmetic.h, строка 32 · prototype

```
uint32 UE::Mutable::Private::ASTOpScalarArithmetic::Hash() const
```

[Разбор связанной реализации](symbols-0532.md#sym-531652)

<a id="sym-531661"></a>

## UE::Mutable::Private::ASTOpScalarArithmetic::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpScalarArithmetic.h, строка 33 · prototype

```
bool UE::Mutable::Private::ASTOpScalarArithmetic::IsEqual(const ASTOp &) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531651)

<a id="sym-531662"></a>

## UE::Mutable::Private::ASTOpScalarArithmetic::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpScalarArithmetic.h, строка 34 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpScalarArithmetic::Clone(MapChildFuncRef) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531653)

<a id="sym-531663"></a>

## UE::Mutable::Private::ASTOpScalarArithmetic::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpScalarArithmetic.h, строка 35 · prototype

```
void UE::Mutable::Private::ASTOpScalarArithmetic::ForEachChild(const TFunctionRef<void (ASTChild &)>)
```

[Разбор связанной реализации](symbols-0532.md#sym-531654)

<a id="sym-531664"></a>

## UE::Mutable::Private::ASTOpScalarArithmetic::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpScalarArithmetic.h, строка 36 · prototype

```
void UE::Mutable::Private::ASTOpScalarArithmetic::Link(FProgram &,FLinkerOptions *)
```

[Разбор связанной реализации](symbols-0532.md#sym-531655)

<a id="sym-531665"></a>

## UE::Mutable::Private::ASTOpScalarCurve::ASTOpScalarCurve

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpScalarCurve.cpp, строка 15 · function

```
UE::Mutable::Private::ASTOpScalarCurve::ASTOpScalarCurve()
```

AST · строки 15–18

```
16 Инициализирует — : time(this)
17 Пустое тело функции.
```

<a id="sym-531666"></a>

## UE::Mutable::Private::ASTOpScalarCurve::~ASTOpScalarCurve

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpScalarCurve.cpp, строка 21 · function

```
UE::Mutable::Private::ASTOpScalarCurve::~ASTOpScalarCurve()
```

Передаёт управление ASTOp::RemoveChildren без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 21–25

```
24 Вызывает ASTOp::RemoveChildren()
```

<a id="sym-531667"></a>

## UE::Mutable::Private::ASTOpScalarCurve::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpScalarCurve.cpp, строка 28 · function

```
void UE::Mutable::Private::ASTOpScalarCurve::ForEachChild(const TFunctionRef<void (ASTChild &)> f)
```

Передаёт управление f с аргументами time. Сам вызов записан как отдельная инструкция.

AST · строки 28–31

```
30 Вызывает f(time)
```

<a id="sym-531668"></a>

## UE::Mutable::Private::ASTOpScalarCurve::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpScalarCurve.cpp, строка 34 · function

```
uint32 UE::Mutable::Private::ASTOpScalarCurve::Hash() const
```

AST · строки 34–41

```
36 Объявляет — uint32 Result = GetTypeHash(GetOpType());
38 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Curve))
40 Возвращает Result
```

<a id="sym-531669"></a>

## UE::Mutable::Private::ASTOpScalarCurve::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpScalarCurve.cpp, строка 44 · function

```
bool UE::Mutable::Private::ASTOpScalarCurve::IsEqual(const ASTOp & otherUntyped) const
```

AST · строки 44–52

```
46 Если (otherUntyped.GetOpType() == GetOpType())
48   Объявляет — const ASTOpScalarCurve* other = static_cast<const ASTOpScalarCurve*>(&otherUntyped);
49   Возвращает time == other->time && Curve == other->Curve
51 Возвращает false
```

<a id="sym-531670"></a>

## UE::Mutable::Private::ASTOpScalarCurve::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpScalarCurve.cpp, строка 55 · function

```
UE::Mutable::Private::Ptr<ASTOp> UE::Mutable::Private::ASTOpScalarCurve::Clone(MapChildFuncRef mapChild) const
```

AST · строки 55–61

```
57 Объявляет — Ptr<ASTOpScalarCurve> n = new ASTOpScalarCurve();
58 Записывает в n->Curve значение Curve
59 Записывает в n->time значение mapChild(time.child())
60 Возвращает n
```

<a id="sym-531671"></a>

## UE::Mutable::Private::ASTOpScalarCurve::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpScalarCurve.cpp, строка 64 · function

```
void UE::Mutable::Private::ASTOpScalarCurve::Link(FProgram & Program,FLinkerOptions *)
```

AST · строки 64–81

```
66 Если (!LinkedAddress)
68   Объявляет — FOperation::ScalarCurveArgs Args;
69   Вызывает FMemory::Memzero(Args)
71   Записывает в Args.time значение time ? time->LinkedAddress : 0
72   Записывает в Args.curve значение Program.AddConstant(Curve)
74   Операция — ++Program.NumOps
75   Записывает в LinkedAddress значение MakeProgramAddress(GetOpType(), Program.ByteCode.Num())
77   Вызывает AppendCode(Program.ByteCode, GetOpType())
78   Вызывает AppendCode(Program.ByteCode, Args)
```

<a id="sym-531672"></a>

## UE::Mutable::Private::ASTOpScalarCurve::ASTOpScalarCurve

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpScalarCurve.h, строка 32 · prototype

```
UE::Mutable::Private::ASTOpScalarCurve::ASTOpScalarCurve()
```

[Разбор связанной реализации](symbols-0532.md#sym-531665)

<a id="sym-531673"></a>

## UE::Mutable::Private::ASTOpScalarCurve::ASTOpScalarCurve

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpScalarCurve.h, строка 33 · prototype

```
UE::Mutable::Private::ASTOpScalarCurve::ASTOpScalarCurve(const ASTOpScalarCurve &)
```

Явное объявление · строки 33–33

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-531674"></a>

## UE::Mutable::Private::ASTOpScalarCurve::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpScalarCurve.h, строка 36 · function

```
EOpType UE::Mutable::Private::ASTOpScalarCurve::GetOpType() const
```

AST · строки 36–36

```
36 Возвращает EOpType::SC_CURVE
```

<a id="sym-531675"></a>

## UE::Mutable::Private::ASTOpScalarCurve::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpScalarCurve.h, строка 37 · prototype

```
uint32 UE::Mutable::Private::ASTOpScalarCurve::Hash() const
```

[Разбор связанной реализации](symbols-0532.md#sym-531668)

<a id="sym-531676"></a>

## UE::Mutable::Private::ASTOpScalarCurve::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpScalarCurve.h, строка 38 · prototype

```
void UE::Mutable::Private::ASTOpScalarCurve::ForEachChild(const TFunctionRef<void (ASTChild &)>)
```

[Разбор связанной реализации](symbols-0532.md#sym-531667)

<a id="sym-531677"></a>

## UE::Mutable::Private::ASTOpScalarCurve::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpScalarCurve.h, строка 39 · prototype

```
bool UE::Mutable::Private::ASTOpScalarCurve::IsEqual(const ASTOp & otherUntyped) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531669)

<a id="sym-531678"></a>

## UE::Mutable::Private::ASTOpScalarCurve::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpScalarCurve.h, строка 40 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpScalarCurve::Clone(MapChildFuncRef mapChild) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531670)

<a id="sym-531679"></a>

## UE::Mutable::Private::ASTOpScalarCurve::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpScalarCurve.h, строка 41 · prototype

```
void UE::Mutable::Private::ASTOpScalarCurve::Link(FProgram & program,FLinkerOptions * Options)
```

[Разбор связанной реализации](symbols-0532.md#sym-531671)

<a id="sym-531680"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshClipWithSkeletalMesh::ASTOpSkeletalMeshClipWithSkeletalMesh

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkaletalMeshClipWithMesh.cpp, строка 12 · function

```
UE::Mutable::Private::ASTOpSkeletalMeshClipWithSkeletalMesh::ASTOpSkeletalMeshClipWithSkeletalMesh()
```

AST · строки 12–16

```
13 Инициализирует — : Source(this) , Clip(this)
15 Пустое тело функции.
```

<a id="sym-531681"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshClipWithSkeletalMesh::~ASTOpSkeletalMeshClipWithSkeletalMesh

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkaletalMeshClipWithMesh.cpp, строка 19 · function

```
UE::Mutable::Private::ASTOpSkeletalMeshClipWithSkeletalMesh::~ASTOpSkeletalMeshClipWithSkeletalMesh()
```

Передаёт управление ASTOp::RemoveChildren без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 19–23

```
22 Вызывает ASTOp::RemoveChildren()
```

<a id="sym-531682"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshClipWithSkeletalMesh::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkaletalMeshClipWithMesh.cpp, строка 26 · function

```
bool UE::Mutable::Private::ASTOpSkeletalMeshClipWithSkeletalMesh::IsEqual(const ASTOp & OtherUntyped) const
```

AST · строки 26–36

```
28 Если (OtherUntyped.GetOpType() == GetOpType())
30   Объявляет — const ASTOpSkeletalMeshClipWithSkeletalMesh* Other = static_cast<const ASTOpSkeletalMeshClipWithSkeletalMesh*>(&OtherUntyped);
31   Возвращает Source == Other->Source && Clip == Other->Clip && FaceCullStrategy == Other->FaceCullStrategy
35 Возвращает false
```

<a id="sym-531683"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshClipWithSkeletalMesh::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkaletalMeshClipWithMesh.cpp, строка 39 · function

```
uint32 UE::Mutable::Private::ASTOpSkeletalMeshClipWithSkeletalMesh::Hash() const
```

AST · строки 39–48

```
41 Объявляет — uint32 Result = GetTypeHash(GetOpType());
43 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Source))
44 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Clip))
45 Записывает в Result значение HashCombineFast(Result, GetTypeHash(FaceCullStrategy))
47 Возвращает Result
```

<a id="sym-531684"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshClipWithSkeletalMesh::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkaletalMeshClipWithMesh.cpp, строка 51 · function

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpSkeletalMeshClipWithSkeletalMesh::Clone(MapChildFuncRef MapChild) const
```

AST · строки 51–58

```
53 Объявляет — Ptr<ASTOpSkeletalMeshClipWithSkeletalMesh> New = new ASTOpSkeletalMeshClipWithSkeletalMesh();
54 Записывает в New->Source значение MapChild(Source.child())
55 Записывает в New->Clip значение MapChild(Clip.child())
56 Записывает в New->FaceCullStrategy значение FaceCullStrategy
57 Возвращает New
```

<a id="sym-531685"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshClipWithSkeletalMesh::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkaletalMeshClipWithMesh.cpp, строка 61 · function

```
void UE::Mutable::Private::ASTOpSkeletalMeshClipWithSkeletalMesh::ForEachChild(const TFunctionRef<void (ASTChild &)> Func)
```

AST · строки 61–65

```
63 Вызывает Func(Source)
64 Вызывает Func(Clip)
```

<a id="sym-531686"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshClipWithSkeletalMesh::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkaletalMeshClipWithMesh.cpp, строка 68 · function

```
void UE::Mutable::Private::ASTOpSkeletalMeshClipWithSkeletalMesh::Link(FProgram & Program,FLinkerOptions *)
```

AST · строки 68–95

```
71 Если (!LinkedAddress)
73   Объявляет — FOperation::FSkeletalMeshClipMeshWithMeshArgs Args;
74   Вызывает FMemory::Memzero(Args)
76   Если (Source)
78     Записывает в Args.Source значение Source->LinkedAddress
81   Если (Clip)
83     Записывает в Args.Clip значение Clip->LinkedAddress
86   Записывает в Args.FaceCullStrategy значение FaceCullStrategy
88   Операция — ++Program.NumOps
89   Записывает в LinkedAddress значение MakeProgramAddress(GetOpType(), Program.ByteCode.Num())
91   Вызывает AppendCode(Program.ByteCode, GetOpType())
92   Вызывает AppendCode(Program.ByteCode, Args)
```

<a id="sym-531687"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshClipWithSkeletalMesh::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkaletalMeshClipWithMesh.cpp, строка 97 · function

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpSkeletalMeshClipWithSkeletalMesh::GetSourceDataDescriptor(FGetSourceDataDescriptorContext * Context) const
```

AST · строки 97–105

```
99 Если (Source)
101   Возвращает Source->GetSourceDataDescriptor(Context)
104 Возвращает {}
```

<a id="sym-531688"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshClipWithSkeletalMesh::ASTOpSkeletalMeshClipWithSkeletalMesh

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshClipWithMesh.h, строка 28 · prototype

```
UE::Mutable::Private::ASTOpSkeletalMeshClipWithSkeletalMesh::ASTOpSkeletalMeshClipWithSkeletalMesh()
```

[Разбор связанной реализации](symbols-0532.md#sym-531680)

<a id="sym-531689"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshClipWithSkeletalMesh::ASTOpSkeletalMeshClipWithSkeletalMesh

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshClipWithMesh.h, строка 29 · prototype

```
UE::Mutable::Private::ASTOpSkeletalMeshClipWithSkeletalMesh::ASTOpSkeletalMeshClipWithSkeletalMesh(const ASTOpSkeletalMeshClipWithSkeletalMesh &)
```

Явное объявление · строки 29–29

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-531690"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshClipWithSkeletalMesh::~ASTOpSkeletalMeshClipWithSkeletalMesh

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshClipWithMesh.h, строка 30 · prototype

```
UE::Mutable::Private::ASTOpSkeletalMeshClipWithSkeletalMesh::~ASTOpSkeletalMeshClipWithSkeletalMesh()
```

[Разбор связанной реализации](symbols-0532.md#sym-531681)

<a id="sym-531691"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshClipWithSkeletalMesh::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshClipWithMesh.h, строка 33 · function

```
EOpType UE::Mutable::Private::ASTOpSkeletalMeshClipWithSkeletalMesh::GetOpType() const
```

AST · строки 33–33

```
33 Возвращает EOpType::SK_CLIPMESHWITHMESH
```

<a id="sym-531692"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshClipWithSkeletalMesh::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshClipWithMesh.h, строка 34 · prototype

```
uint32 UE::Mutable::Private::ASTOpSkeletalMeshClipWithSkeletalMesh::Hash() const
```

[Разбор связанной реализации](symbols-0532.md#sym-531683)

<a id="sym-531693"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshClipWithSkeletalMesh::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshClipWithMesh.h, строка 35 · prototype

```
bool UE::Mutable::Private::ASTOpSkeletalMeshClipWithSkeletalMesh::IsEqual(const ASTOp &) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531682)

<a id="sym-531694"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshClipWithSkeletalMesh::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshClipWithMesh.h, строка 36 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpSkeletalMeshClipWithSkeletalMesh::Clone(MapChildFuncRef) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531684)

<a id="sym-531695"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshClipWithSkeletalMesh::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshClipWithMesh.h, строка 37 · prototype

```
void UE::Mutable::Private::ASTOpSkeletalMeshClipWithSkeletalMesh::ForEachChild(const TFunctionRef<void (ASTChild &)>)
```

[Разбор связанной реализации](symbols-0532.md#sym-531685)

<a id="sym-531696"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshClipWithSkeletalMesh::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshClipWithMesh.h, строка 38 · prototype

```
void UE::Mutable::Private::ASTOpSkeletalMeshClipWithSkeletalMesh::Link(FProgram &,FLinkerOptions *)
```

[Разбор связанной реализации](symbols-0532.md#sym-531686)

<a id="sym-531697"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshClipWithSkeletalMesh::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshClipWithMesh.h, строка 39 · prototype

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpSkeletalMeshClipWithSkeletalMesh::GetSourceDataDescriptor(FGetSourceDataDescriptorContext *) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531687)

<a id="sym-531698"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshConvert::ASTOpSkeletalMeshConvert

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshConvert.cpp, строка 11 · function

```
UE::Mutable::Private::ASTOpSkeletalMeshConvert::ASTOpSkeletalMeshConvert()
```

AST · строки 11–14

```
11 Инициализирует — : SkeletalMeshObject(this)
13 Пустое тело функции.
```

<a id="sym-531699"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshConvert::~ASTOpSkeletalMeshConvert

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshConvert.cpp, строка 16 · function

```
UE::Mutable::Private::ASTOpSkeletalMeshConvert::~ASTOpSkeletalMeshConvert()
```

Передаёт управление RemoveChildren без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 16–20

```
19 Вызывает RemoveChildren()
```

<a id="sym-531700"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshConvert::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshConvert.cpp, строка 23 · function

```
void UE::Mutable::Private::ASTOpSkeletalMeshConvert::ForEachChild(const TFunctionRef<void (ASTChild &)> Func)
```

Передаёт управление Func с аргументами SkeletalMeshObject. Сам вызов записан как отдельная инструкция.

AST · строки 23–26

```
25 Вызывает Func(SkeletalMeshObject)
```

<a id="sym-531701"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshConvert::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshConvert.cpp, строка 29 · function

```
bool UE::Mutable::Private::ASTOpSkeletalMeshConvert::IsEqual(const ASTOp & OtherUntyped) const
```

AST · строки 29–42

```
31 Если (OtherUntyped.GetOpType() == GetOpType())
33   Объявляет — const ASTOpSkeletalMeshConvert* Other = static_cast<const ASTOpSkeletalMeshConvert*>(&OtherUntyped);
35   Возвращает ConversionFlags == Other->ConversionFlags && MeshID == Other->MeshID && SkeletalMeshObject == Other->SkeletalMeshObject
41 Возвращает false
```

<a id="sym-531702"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshConvert::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshConvert.cpp, строка 45 · function

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpSkeletalMeshConvert::Clone(MapChildFuncRef MapChild) const
```

AST · строки 45–54

```
47 Объявляет — Ptr<ASTOpSkeletalMeshConvert> New = new ASTOpSkeletalMeshConvert();
49 Записывает в New->ConversionFlags значение ConversionFlags
50 Записывает в New->MeshID значение MeshID
51 Записывает в New->SkeletalMeshObject значение ASTChild(New, MapChild(SkeletalMeshObject.child()))
53 Возвращает New
```

<a id="sym-531703"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshConvert::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshConvert.cpp, строка 56 · function

```
uint32 UE::Mutable::Private::ASTOpSkeletalMeshConvert::Hash() const
```

AST · строки 56–65

```
58 Объявляет — uint32 Result = GetTypeHash(GetOpType());
60 Записывает в Result значение HashCombineFast(Result, GetTypeHash(ConversionFlags))
61 Записывает в Result значение HashCombineFast(Result, GetTypeHash(MeshID))
62 Записывает в Result значение HashCombineFast(Result, GetTypeHash(SkeletalMeshObject))
64 Возвращает Result
```

<a id="sym-531704"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshConvert::Assert

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshConvert.cpp, строка 68 · function

```
void UE::Mutable::Private::ASTOpSkeletalMeshConvert::Assert()
```

Передаёт управление ASTOp::Assert без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 68–71

```
70 Вызывает ASTOp::Assert()
```

<a id="sym-531705"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshConvert::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshConvert.cpp, строка 73 · function

```
void UE::Mutable::Private::ASTOpSkeletalMeshConvert::Link(FProgram & Program,FLinkerOptions *)
```

AST · строки 73–92

```
75 Если (!LinkedAddress)
77   Объявляет — FOperation::FSkeletalMeshConvertArgs Args;
78   Вызывает FMemory::Memzero(Args)
80   Вызывает check(SkeletalMeshObject->LinkedAddress)
81   Записывает в Args.SkeletalMeshObject значение SkeletalMeshObject->LinkedAddress
83   Записывает в Args.ConversionFlags значение ConversionFlags
84   Записывает в Args.MeshID значение MeshID
86   Операция — ++Program.NumOps
87   Записывает в LinkedAddress значение MakeProgramAddress(GetOpType(), Program.ByteCode.Num())
89   Вызывает AppendCode(Program.ByteCode, GetOpType())
90   Вызывает AppendCode(Program.ByteCode, Args)
```

<a id="sym-531706"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshConvert::ASTOpSkeletalMeshConvert

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshConvert.h, строка 27 · prototype

```
UE::Mutable::Private::ASTOpSkeletalMeshConvert::ASTOpSkeletalMeshConvert()
```

[Разбор связанной реализации](symbols-0532.md#sym-531698)

<a id="sym-531707"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshConvert::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshConvert.h, строка 31 · function

```
EOpType UE::Mutable::Private::ASTOpSkeletalMeshConvert::GetOpType() const
```

AST · строки 31–31

```
31 Возвращает EOpType::SK_CONVERT
```

<a id="sym-531708"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshConvert::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshConvert.h, строка 32 · prototype

```
uint32 UE::Mutable::Private::ASTOpSkeletalMeshConvert::Hash() const
```

[Разбор связанной реализации](symbols-0532.md#sym-531703)

<a id="sym-531709"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshConvert::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshConvert.h, строка 33 · prototype

```
void UE::Mutable::Private::ASTOpSkeletalMeshConvert::ForEachChild(const TFunctionRef<void (ASTChild &)>)
```

[Разбор связанной реализации](symbols-0532.md#sym-531700)

<a id="sym-531710"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshConvert::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshConvert.h, строка 34 · prototype

```
bool UE::Mutable::Private::ASTOpSkeletalMeshConvert::IsEqual(const ASTOp &) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531701)

<a id="sym-531711"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshConvert::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshConvert.h, строка 35 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpSkeletalMeshConvert::Clone(MapChildFuncRef) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531702)

<a id="sym-531712"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshConvert::Assert

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshConvert.h, строка 36 · prototype

```
void UE::Mutable::Private::ASTOpSkeletalMeshConvert::Assert()
```

[Разбор связанной реализации](symbols-0532.md#sym-531704)

<a id="sym-531713"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshConvert::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshConvert.h, строка 37 · prototype

```
void UE::Mutable::Private::ASTOpSkeletalMeshConvert::Link(FProgram &,FLinkerOptions *)
```

[Разбор связанной реализации](symbols-0532.md#sym-531705)

<a id="sym-531714"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshMaterialModify::ASTOpSkeletalMeshMaterialModify

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshMaterialModify.cpp, строка 18 · function

```
UE::Mutable::Private::ASTOpSkeletalMeshMaterialModify::ASTOpSkeletalMeshMaterialModify()
```

AST · строки 18–22

```
19 Инициализирует — : SkeletalMesh(this) , NewMaterial(this)
21 Пустое тело функции.
```

<a id="sym-531715"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshMaterialModify::~ASTOpSkeletalMeshMaterialModify

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshMaterialModify.cpp, строка 24 · function

```
UE::Mutable::Private::ASTOpSkeletalMeshMaterialModify::~ASTOpSkeletalMeshMaterialModify()
```

Передаёт управление ASTOp::RemoveChildren без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 24–28

```
27 Вызывает ASTOp::RemoveChildren()
```

<a id="sym-531716"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshMaterialModify::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshMaterialModify.cpp, строка 31 · function

```
void UE::Mutable::Private::ASTOpSkeletalMeshMaterialModify::ForEachChild(const TFunctionRef<void (ASTChild &)> Func)
```

AST · строки 31–35

```
33 Вызывает Func(SkeletalMesh)
34 Вызывает Func(NewMaterial)
```

<a id="sym-531717"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshMaterialModify::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshMaterialModify.cpp, строка 38 · function

```
bool UE::Mutable::Private::ASTOpSkeletalMeshMaterialModify::IsEqual(const ASTOp & OtherUntyped) const
```

AST · строки 38–51

```
40 Если (OtherUntyped.GetOpType() == GetOpType())
42   Объявляет — const ASTOpSkeletalMeshMaterialModify* Other = static_cast<const ASTOpSkeletalMeshMaterialModify*>(&OtherUntyped);
44   Возвращает GetOpType() == Other->GetOpType() && MaterialSlotNameToModify == Other->MaterialSlotNameToModify && SkeletalMesh == Other->SkeletalMesh && NewMaterial == Other->NewMaterial
50 Возвращает false
```

<a id="sym-531718"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshMaterialModify::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshMaterialModify.cpp, строка 54 · function

```
UE::Mutable::Private::Ptr<ASTOp> UE::Mutable::Private::ASTOpSkeletalMeshMaterialModify::Clone(MapChildFuncRef MapChild) const
```

AST · строки 54–63

```
56 Объявляет — Ptr<ASTOpSkeletalMeshMaterialModify> Result = new ASTOpSkeletalMeshMaterialModify();
58 Записывает в Result->MaterialSlotNameToModify значение MaterialSlotNameToModify
59 Записывает в Result->SkeletalMesh значение MapChild(SkeletalMesh.child())
60 Записывает в Result->NewMaterial значение MapChild(NewMaterial.child())
62 Возвращает Result
```

<a id="sym-531719"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshMaterialModify::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshMaterialModify.cpp, строка 66 · function

```
EOpType UE::Mutable::Private::ASTOpSkeletalMeshMaterialModify::GetOpType() const
```

AST · строки 66–69

```
68 Возвращает EOpType::SK_MATERIALMODIFY
```

<a id="sym-531720"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshMaterialModify::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshMaterialModify.cpp, строка 71 · function

```
uint32 UE::Mutable::Private::ASTOpSkeletalMeshMaterialModify::Hash() const
```

AST · строки 71–80

```
73 Объявляет — uint32 Result = GetTypeHash(GetOpType());
75 Записывает в Result значение HashCombineFast(Result, GetTypeHash(MaterialSlotNameToModify))
76 Записывает в Result значение HashCombineFast(Result, GetTypeHash(SkeletalMesh))
77 Записывает в Result значение HashCombineFast(Result, GetTypeHash(NewMaterial))
79 Возвращает Result
```

<a id="sym-531721"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshMaterialModify::Assert

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshMaterialModify.cpp, строка 83 · function

```
void UE::Mutable::Private::ASTOpSkeletalMeshMaterialModify::Assert()
```

Передаёт управление ASTOp::Assert без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 83–86

```
85 Вызывает ASTOp::Assert()
```

<a id="sym-531722"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshMaterialModify::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshMaterialModify.cpp, строка 89 · function

```
void UE::Mutable::Private::ASTOpSkeletalMeshMaterialModify::Link(FProgram & Program,FLinkerOptions *)
```

AST · строки 89–115

```
92 Если (!LinkedAddress)
94   Объявляет — FOperation::FSkeletalMeshMaterialModifyArgs Args;
95   Вызывает FMemory::Memzero(Args)
97   Записывает в Args.MaterialSlotName значение Program.AddConstant(MaterialSlotNameToModify)
99   Если (SkeletalMesh)
101     Записывает в Args.SkeletalMesh значение SkeletalMesh->LinkedAddress
104   Если (NewMaterial)
106     Записывает в Args.NewMaterial значение NewMaterial->LinkedAddress
109   Операция — ++Program.NumOps
110   Записывает в LinkedAddress значение MakeProgramAddress(GetOpType(), Program.ByteCode.Num())
112   Вызывает AppendCode(Program.ByteCode, GetOpType())
113   Вызывает AppendCode(Program.ByteCode, Args)
```

<a id="sym-531723"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshMaterialModify::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshMaterialModify.cpp, строка 117 · function

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpSkeletalMeshMaterialModify::GetSourceDataDescriptor(FGetSourceDataDescriptorContext * Context) const
```

AST · строки 117–125

```
119 Если (SkeletalMesh)
121   Возвращает SkeletalMesh->GetSourceDataDescriptor(Context)
124 Возвращает {}
```

<a id="sym-531724"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshMaterialModify::ASTOpSkeletalMeshMaterialModify

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshMaterialModify.h, строка 24 · prototype

```
UE::Mutable::Private::ASTOpSkeletalMeshMaterialModify::ASTOpSkeletalMeshMaterialModify()
```

[Разбор связанной реализации](symbols-0532.md#sym-531714)

<a id="sym-531725"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshMaterialModify::ASTOpSkeletalMeshMaterialModify

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshMaterialModify.h, строка 25 · prototype

```
UE::Mutable::Private::ASTOpSkeletalMeshMaterialModify::ASTOpSkeletalMeshMaterialModify(const ASTOpSkeletalMeshMaterialModify &)
```

Явное объявление · строки 25–25

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-531726"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshMaterialModify::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshMaterialModify.h, строка 29 · prototype

```
EOpType UE::Mutable::Private::ASTOpSkeletalMeshMaterialModify::GetOpType() const
```

[Разбор связанной реализации](symbols-0532.md#sym-531719)

Комментарий исходника

```
ASTOp interface.
```

<a id="sym-531727"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshMaterialModify::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshMaterialModify.h, строка 30 · prototype

```
uint32 UE::Mutable::Private::ASTOpSkeletalMeshMaterialModify::Hash() const
```

[Разбор связанной реализации](symbols-0532.md#sym-531720)

<a id="sym-531728"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshMaterialModify::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshMaterialModify.h, строка 31 · prototype

```
void UE::Mutable::Private::ASTOpSkeletalMeshMaterialModify::ForEachChild(const TFunctionRef<void (ASTChild &)>)
```

[Разбор связанной реализации](symbols-0532.md#sym-531716)

<a id="sym-531729"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshMaterialModify::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshMaterialModify.h, строка 32 · prototype

```
bool UE::Mutable::Private::ASTOpSkeletalMeshMaterialModify::IsEqual(const ASTOp &) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531717)

<a id="sym-531730"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshMaterialModify::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshMaterialModify.h, строка 33 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpSkeletalMeshMaterialModify::Clone(MapChildFuncRef) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531718)

<a id="sym-531731"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshMaterialModify::Assert

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshMaterialModify.h, строка 34 · prototype

```
void UE::Mutable::Private::ASTOpSkeletalMeshMaterialModify::Assert()
```

[Разбор связанной реализации](symbols-0532.md#sym-531721)

<a id="sym-531732"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshMaterialModify::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshMaterialModify.h, строка 35 · prototype

```
void UE::Mutable::Private::ASTOpSkeletalMeshMaterialModify::Link(FProgram &,FLinkerOptions *)
```

[Разбор связанной реализации](symbols-0532.md#sym-531722)

<a id="sym-531733"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshMaterialModify::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshMaterialModify.h, строка 36 · prototype

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpSkeletalMeshMaterialModify::GetSourceDataDescriptor(FGetSourceDataDescriptorContext *) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531723)

<a id="sym-531734"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshMerge::ASTOpSkeletalMeshMerge

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshMerge.cpp, строка 12 · function

```
UE::Mutable::Private::ASTOpSkeletalMeshMerge::ASTOpSkeletalMeshMerge()
```

AST · строки 12–16

```
13 Инициализирует — : BaseMesh(this) , AddedMesh(this)
15 Пустое тело функции.
```

<a id="sym-531735"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshMerge::~ASTOpSkeletalMeshMerge

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshMerge.cpp, строка 19 · function

```
UE::Mutable::Private::ASTOpSkeletalMeshMerge::~ASTOpSkeletalMeshMerge()
```

Передаёт управление ASTOp::RemoveChildren без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 19–23

```
22 Вызывает ASTOp::RemoveChildren()
```

<a id="sym-531736"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshMerge::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshMerge.cpp, строка 26 · function

```
EOpType UE::Mutable::Private::ASTOpSkeletalMeshMerge::GetOpType() const
```

AST · строки 26–29

```
28 Возвращает EOpType::SK_MERGE
```

<a id="sym-531737"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshMerge::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshMerge.cpp, строка 32 · function

```
bool UE::Mutable::Private::ASTOpSkeletalMeshMerge::IsEqual(const ASTOp & OtherUntyped) const
```

AST · строки 32–41

```
34 Если (OtherUntyped.GetOpType() == GetOpType())
36   Объявляет — const ASTOpSkeletalMeshMerge* Other = static_cast<const ASTOpSkeletalMeshMerge*>(&OtherUntyped);
37   Возвращает BaseMesh == Other->BaseMesh && AddedMesh == Other->AddedMesh
40 Возвращает false
```

<a id="sym-531738"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshMerge::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshMerge.cpp, строка 44 · function

```
uint32 UE::Mutable::Private::ASTOpSkeletalMeshMerge::Hash() const
```

AST · строки 44–52

```
46 Объявляет — uint32 Result = GetTypeHash(GetOpType());
48 Записывает в Result значение HashCombineFast(Result, GetTypeHash(BaseMesh))
49 Записывает в Result значение HashCombineFast(Result, GetTypeHash(AddedMesh))
51 Возвращает Result
```

<a id="sym-531739"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshMerge::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshMerge.cpp, строка 55 · function

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpSkeletalMeshMerge::Clone(MapChildFuncRef MapChild) const
```

AST · строки 55–61

```
57 Объявляет — Ptr<ASTOpSkeletalMeshMerge> New = new ASTOpSkeletalMeshMerge();
58 Записывает в New->BaseMesh значение MapChild(BaseMesh.child())
59 Записывает в New->AddedMesh значение MapChild(AddedMesh.child())
60 Возвращает New
```

<a id="sym-531740"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshMerge::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshMerge.cpp, строка 64 · function

```
void UE::Mutable::Private::ASTOpSkeletalMeshMerge::ForEachChild(const TFunctionRef<void (ASTChild &)> Func)
```

AST · строки 64–68

```
66 Вызывает Func(BaseMesh)
67 Вызывает Func(AddedMesh)
```

<a id="sym-531741"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshMerge::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshMerge.cpp, строка 71 · function

```
void UE::Mutable::Private::ASTOpSkeletalMeshMerge::Link(FProgram & Program,FLinkerOptions *)
```

AST · строки 71–97

```
74 Если (LinkedAddress)
76   Завершает вызов без значения
79 Объявляет — FOperation::FSkeletalMeshMergeArgs Args;
80 Вызывает FMemory::Memzero(Args)
82 Если (BaseMesh)
84   Записывает в Args.BaseMesh значение BaseMesh->LinkedAddress
87 Если (AddedMesh)
89   Записывает в Args.AddedMesh значение AddedMesh->LinkedAddress
92 Операция — ++Program.NumOps
93 Записывает в LinkedAddress значение MakeProgramAddress(GetOpType(), (FOperation::ADDRESS)Program.ByteCode.Num())
95 Вызывает AppendCode(Program.ByteCode, GetOpType())
96 Вызывает AppendCode(Program.ByteCode, Args)
```

<a id="sym-531742"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshMerge::OptimiseSemantic

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshMerge.cpp, строка 100 · function

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpSkeletalMeshMerge::OptimiseSemantic(const FModelOptimizationOptions &,int32 Pass) const
```

AST · строки 100–113

```
102 Если (!AddedMesh)
104   Возвращает BaseMesh.child()
107 Если (!BaseMesh)
109   Возвращает AddedMesh.child()
112 Возвращает nullptr
```

<a id="sym-531743"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshMerge::ASTOpSkeletalMeshMerge

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshMerge.h, строка 21 · prototype

```
UE::Mutable::Private::ASTOpSkeletalMeshMerge::ASTOpSkeletalMeshMerge()
```

[Разбор связанной реализации](symbols-0532.md#sym-531734)

<a id="sym-531744"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshMerge::ASTOpSkeletalMeshMerge

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshMerge.h, строка 22 · prototype

```
UE::Mutable::Private::ASTOpSkeletalMeshMerge::ASTOpSkeletalMeshMerge(const ASTOpSkeletalMeshMerge &)
```

Явное объявление · строки 22–22

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-531745"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshMerge::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshMerge.h, строка 25 · prototype

```
EOpType UE::Mutable::Private::ASTOpSkeletalMeshMerge::GetOpType() const
```

[Разбор связанной реализации](symbols-0532.md#sym-531736)

<a id="sym-531746"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshMerge::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshMerge.h, строка 26 · prototype

```
uint32 UE::Mutable::Private::ASTOpSkeletalMeshMerge::Hash() const
```

[Разбор связанной реализации](symbols-0532.md#sym-531738)

<a id="sym-531747"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshMerge::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshMerge.h, строка 27 · prototype

```
void UE::Mutable::Private::ASTOpSkeletalMeshMerge::ForEachChild(const TFunctionRef<void (ASTChild &)>)
```

[Разбор связанной реализации](symbols-0532.md#sym-531740)

<a id="sym-531748"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshMerge::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshMerge.h, строка 28 · prototype

```
bool UE::Mutable::Private::ASTOpSkeletalMeshMerge::IsEqual(const ASTOp & OtherUntyped) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531737)

<a id="sym-531749"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshMerge::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshMerge.h, строка 29 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpSkeletalMeshMerge::Clone(MapChildFuncRef MapChild) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531739)

<a id="sym-531750"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshMerge::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshMerge.h, строка 30 · prototype

```
void UE::Mutable::Private::ASTOpSkeletalMeshMerge::Link(FProgram & Program,FLinkerOptions * Options)
```

[Разбор связанной реализации](symbols-0532.md#sym-531741)

<a id="sym-531751"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshMerge::OptimiseSemantic

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshMerge.h, строка 31 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpSkeletalMeshMerge::OptimiseSemantic(const FModelOptimizationOptions &,int32 Pass) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531742)

<a id="sym-531752"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshMorph::ASTOpSkeletalMeshMorph

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshMorph.cpp, строка 8 · function

```
UE::Mutable::Private::ASTOpSkeletalMeshMorph::ASTOpSkeletalMeshMorph()
```

AST · строки 8–12

```
9 Инициализирует — : Factor(this) , Base(this)
11 Пустое тело функции.
```

<a id="sym-531753"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshMorph::~ASTOpSkeletalMeshMorph

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshMorph.cpp, строка 15 · function

```
UE::Mutable::Private::ASTOpSkeletalMeshMorph::~ASTOpSkeletalMeshMorph()
```

Передаёт управление ASTOp::RemoveChildren без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 15–19

```
18 Вызывает ASTOp::RemoveChildren()
```

<a id="sym-531754"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshMorph::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshMorph.cpp, строка 22 · function

```
bool UE::Mutable::Private::ASTOpSkeletalMeshMorph::IsEqual(const ASTOp & OtherUntyped) const
```

AST · строки 22–31

```
24 Если (OtherUntyped.GetOpType() == GetOpType())
26   Объявляет — const ASTOpSkeletalMeshMorph* Other = static_cast<const ASTOpSkeletalMeshMorph*>(&OtherUntyped);
27   Возвращает MorphName == Other->MorphName && Factor == Other->Factor && Base == Other->Base
30 Возвращает false
```

<a id="sym-531755"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshMorph::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshMorph.cpp, строка 34 · function

```
UE::Mutable::Private::Ptr<ASTOp> UE::Mutable::Private::ASTOpSkeletalMeshMorph::Clone(MapChildFuncRef MapChild) const
```

AST · строки 34–42

```
36 Объявляет — Ptr<ASTOpSkeletalMeshMorph> New = new ASTOpSkeletalMeshMorph();
37 Записывает в New->MorphName значение MorphName
38 Записывает в New->Factor значение MapChild(Factor.child())
39 Записывает в New->Base значение MapChild(Base.child())
41 Возвращает New
```

<a id="sym-531756"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshMorph::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshMorph.cpp, строка 44 · function

```
void UE::Mutable::Private::ASTOpSkeletalMeshMorph::ForEachChild(const TFunctionRef<void (ASTChild &)> Func)
```

AST · строки 44–48

```
46 Вызывает Func(Factor)
47 Вызывает Func(Base)
```

<a id="sym-531757"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshMorph::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshMorph.cpp, строка 51 · function

```
uint32 UE::Mutable::Private::ASTOpSkeletalMeshMorph::Hash() const
```

AST · строки 51–60

```
53 Объявляет — uint32 Result = GetTypeHash(GetOpType());
55 Записывает в Result значение HashCombineFast(Result, GetTypeHash(MorphName))
56 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Factor))
57 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Base))
59 Возвращает Result
```

<a id="sym-531758"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshMorph::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshMorph.cpp, строка 62 · function

```
void UE::Mutable::Private::ASTOpSkeletalMeshMorph::Link(FProgram & Program,FLinkerOptions *)
```

AST · строки 62–78

```
65 Если (!LinkedAddress)
67   Объявляет — FOperation::FSkeletalMeshMorphArgs Args;
68   Вызывает FMemory::Memzero(Args)
70   Записывает в Args.MorphName значение Program.AddConstant(MorphName.ToString())
71   Записывает в Args.Base значение Base ? Base->LinkedAddress : 0
72   Записывает в Args.Factor значение Factor ? Factor->LinkedAddress : 0
74   Записывает в LinkedAddress значение MakeProgramAddress(GetOpType(), Program.ByteCode.Num())
75   Вызывает AppendCode(Program.ByteCode, GetOpType())
76   Вызывает AppendCode(Program.ByteCode, Args)
```

<a id="sym-531759"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshMorph::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshMorph.cpp, строка 80 · function

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpSkeletalMeshMorph::GetSourceDataDescriptor(FGetSourceDataDescriptorContext * Context) const
```

AST · строки 80–88

```
82 Если (Base)
84   Возвращает Base->GetSourceDataDescriptor(Context)
87 Возвращает {}
```

<a id="sym-531760"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshMorph::ASTOpSkeletalMeshMorph

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshMorph.h, строка 32 · prototype

```
UE::Mutable::Private::ASTOpSkeletalMeshMorph::ASTOpSkeletalMeshMorph()
```

[Разбор связанной реализации](symbols-0532.md#sym-531752)

<a id="sym-531761"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshMorph::ASTOpSkeletalMeshMorph

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshMorph.h, строка 33 · prototype

```
UE::Mutable::Private::ASTOpSkeletalMeshMorph::ASTOpSkeletalMeshMorph(const ASTOpSkeletalMeshMorph &)
```

Явное объявление · строки 33–33

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-531762"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshMorph::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshMorph.h, строка 37 · function

```
EOpType UE::Mutable::Private::ASTOpSkeletalMeshMorph::GetOpType() const
```

AST · строки 37–37

```
37 Возвращает EOpType::SK_MORPH
```

<a id="sym-531763"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshMorph::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshMorph.h, строка 38 · prototype

```
uint32 UE::Mutable::Private::ASTOpSkeletalMeshMorph::Hash() const
```

[Разбор связанной реализации](symbols-0532.md#sym-531757)

<a id="sym-531764"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshMorph::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshMorph.h, строка 39 · prototype

```
void UE::Mutable::Private::ASTOpSkeletalMeshMorph::ForEachChild(const TFunctionRef<void (ASTChild &)>)
```

[Разбор связанной реализации](symbols-0532.md#sym-531756)

<a id="sym-531765"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshMorph::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshMorph.h, строка 40 · prototype

```
bool UE::Mutable::Private::ASTOpSkeletalMeshMorph::IsEqual(const ASTOp & OtherUntyped) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531754)

<a id="sym-531766"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshMorph::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshMorph.h, строка 41 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpSkeletalMeshMorph::Clone(MapChildFuncRef MapChild) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531755)

<a id="sym-531767"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshMorph::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshMorph.h, строка 42 · prototype

```
void UE::Mutable::Private::ASTOpSkeletalMeshMorph::Link(FProgram & Program,FLinkerOptions *)
```

[Разбор связанной реализации](symbols-0532.md#sym-531758)

<a id="sym-531768"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshMorph::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshMorph.h, строка 43 · prototype

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpSkeletalMeshMorph::GetSourceDataDescriptor(FGetSourceDataDescriptorContext *) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531759)

<a id="sym-531769"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshNew::ASTOpSkeletalMeshNew

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshNew.cpp, строка 11 · function

```
UE::Mutable::Private::ASTOpSkeletalMeshNew::ASTOpSkeletalMeshNew()
```

AST · строки 11–13

```
12 Пустое тело функции.
```

<a id="sym-531770"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshNew::~ASTOpSkeletalMeshNew

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshNew.cpp, строка 16 · function

```
UE::Mutable::Private::ASTOpSkeletalMeshNew::~ASTOpSkeletalMeshNew()
```

Передаёт управление ASTOp::RemoveChildren без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 16–20

```
19 Вызывает ASTOp::RemoveChildren()
```

<a id="sym-531771"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshNew::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshNew.cpp, строка 23 · function

```
EOpType UE::Mutable::Private::ASTOpSkeletalMeshNew::GetOpType() const
```

AST · строки 23–26

```
25 Возвращает EOpType::SK_NEW
```

<a id="sym-531772"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshNew::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshNew.cpp, строка 29 · function

```
bool UE::Mutable::Private::ASTOpSkeletalMeshNew::IsEqual(const ASTOp & OtherUntyped) const
```

AST · строки 29–40

```
31 Если (OtherUntyped.GetOpType() == GetOpType())
33   Объявляет — const ASTOpSkeletalMeshNew* Other = static_cast<const ASTOpSkeletalMeshNew*>(&OtherUntyped);
34   Возвращает MaterialSlotMaterials == Other->MaterialSlotMaterials && MaterialSlotNames == Other->MaterialSlotNames && MaterialSlotIds == Other->MaterialSlotIds && LODs == Other->LODs
39 Возвращает false
```

<a id="sym-531773"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshNew::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshNew.cpp, строка 43 · function

```
uint32 UE::Mutable::Private::ASTOpSkeletalMeshNew::Hash() const
```

AST · строки 43–53

```
45 Объявляет — uint32 Result = GetTypeHash(GetOpType());
47 Записывает в Result значение HashCombineFast(Result, GetTypeHash(MaterialSlotMaterials))
48 Записывает в Result значение HashCombineFast(Result, GetTypeHash(MaterialSlotNames))
49 Записывает в Result значение HashCombineFast(Result, GetTypeHash(MaterialSlotIds))
50 Записывает в Result значение HashCombineFast(Result, GetTypeHash(LODs))
52 Возвращает Result
```

<a id="sym-531774"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshNew::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshNew.cpp, строка 56 · function

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpSkeletalMeshNew::Clone(MapChildFuncRef MapChild) const
```

AST · строки 56–74

```
58 Объявляет — Ptr<ASTOpSkeletalMeshNew> New = new ASTOpSkeletalMeshNew();
60 Перебор — for (const ASTChild& MaterialSlot : MaterialSlotMaterials)
62   Вызывает New->MaterialSlotMaterials.Emplace(New, MapChild(MaterialSlot.child()))
65 Записывает в New->MaterialSlotNames значение MaterialSlotNames
66 Записывает в New->MaterialSlotIds значение MaterialSlotIds
68 Перебор — for (const ASTChild& LOD : LODs)
70   Вызывает New->LODs.Emplace(New, MapChild(LOD.child()))
73 Возвращает New
```

<a id="sym-531775"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshNew::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshNew.cpp, строка 77 · function

```
void UE::Mutable::Private::ASTOpSkeletalMeshNew::ForEachChild(const TFunctionRef<void (ASTChild &)> Func)
```

AST · строки 77–88

```
79 Перебор — for (ASTChild& Material : MaterialSlotMaterials)
81   Вызывает Func(Material)
84 Перебор — for (ASTChild& LOD : LODs)
86   Вызывает Func(LOD)
```

<a id="sym-531776"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshNew::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshNew.cpp, строка 91 · function

```
void UE::Mutable::Private::ASTOpSkeletalMeshNew::Link(FProgram & Program,FLinkerOptions *)
```

AST · строки 91–170

```
94 Если (LinkedAddress)
96   Завершает вызов без значения
99 Объявляет — FOperation::FSkeletalMeshNewArgs Args;
100 Вызывает FMemory::Memzero(Args)
102 Объявляет — TArray<FOperation::ADDRESS> MaterialAddresses;
103 Вызывает MaterialAddresses.Reserve(MaterialSlotMaterials.Num())
105 Перебор — for (const ASTChild& Material : MaterialSlotMaterials)
107   Если (!Material)
109     Переходит к следующей итерации — continue;
112   Вызывает MaterialAddresses.Add(Material->LinkedAddress)
116   Объявляет — SubtreeRelevantParametersVisitorAST Visitor;
117   Вызывает Visitor.Run(Material.child())
119   Объявляет — TArray<uint16> Params;
120   Перебор — for (const FString& ParameterName : Visitor.Parameters)
122     Цикл — for (int32 Index = 0; Index < Program.Parameters.Num(); ++Index)
124       Объявляет — const FParameterDesc& Param = Program.Parameters[Index];
125       Если (Param.Name == ParameterName)
127         Вызывает Params.Add(uint16(Index))
128         Выходит из ближайшего цикла или switch — break;
133   Вызывает Params.Sort()
135   Объявляет — int32 It = Program.ParameterLists.Find(Params);
137   Если (It != INDEX_NONE)
139     Вызывает Program.RelevantParameterList.Add(Material->LinkedAddress, It)
141   Иначе
143     Вызывает Program.RelevantParameterList.Add(Material->LinkedAddress, Program.ParameterLists.Num())
144     Вызывает Program.ParameterLists.Add(Params)
148 Записывает в Args.MaterialSlotMaterials значение Program.AddConstant(MaterialAddresses)
149 Записывает в Args.MaterialSlotNames значение Program.AddConstant(MaterialSlotNames)
150 Записывает в Args.MaterialSlotIds значение Program.AddConstant(MaterialSlotIds)
152 Объявляет — TArray<FOperation::ADDRESS> LODAddresses;
153 Вызывает LODAddresses.SetNum(LODs.Num())
154 Цикл — for (int32 LODIndex = 0; LODIndex < LODs.Num(); ++LODIndex)
156   Объявляет — const ASTChild& LOD = LODs[LODIndex];
157   Если (LOD)
159     Записывает в LODAddresses[LODIndex] значение LOD->LinkedAddress
163 Записывает в Args.LODs значение Program.AddConstant(LODAddresses)
165 Операция — ++Program.NumOps
166 Записывает в LinkedAddress значение MakeProgramAddress(GetOpType(), (FOperation::ADDRESS)Program.ByteCode.Num())
168 Вызывает AppendCode(Program.ByteCode, GetOpType())
169 Вызывает AppendCode(Program.ByteCode, Args)
```

<a id="sym-531777"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshNew::ASTOpSkeletalMeshNew

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshNew.h, строка 30 · prototype

```
UE::Mutable::Private::ASTOpSkeletalMeshNew::ASTOpSkeletalMeshNew()
```

[Разбор связанной реализации](symbols-0532.md#sym-531769)

<a id="sym-531778"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshNew::ASTOpSkeletalMeshNew

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshNew.h, строка 31 · prototype

```
UE::Mutable::Private::ASTOpSkeletalMeshNew::ASTOpSkeletalMeshNew(const ASTOpSkeletalMeshNew &)
```

Явное объявление · строки 31–31

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-531779"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshNew::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshNew.h, строка 34 · prototype

```
EOpType UE::Mutable::Private::ASTOpSkeletalMeshNew::GetOpType() const
```

[Разбор связанной реализации](symbols-0532.md#sym-531771)

<a id="sym-531780"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshNew::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshNew.h, строка 35 · prototype

```
uint32 UE::Mutable::Private::ASTOpSkeletalMeshNew::Hash() const
```

[Разбор связанной реализации](symbols-0532.md#sym-531773)

<a id="sym-531781"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshNew::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshNew.h, строка 36 · prototype

```
void UE::Mutable::Private::ASTOpSkeletalMeshNew::ForEachChild(const TFunctionRef<void (ASTChild &)>)
```

[Разбор связанной реализации](symbols-0532.md#sym-531775)

<a id="sym-531782"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshNew::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshNew.h, строка 37 · prototype

```
bool UE::Mutable::Private::ASTOpSkeletalMeshNew::IsEqual(const ASTOp & OtherUntyped) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531772)

<a id="sym-531783"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshNew::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshNew.h, строка 38 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpSkeletalMeshNew::Clone(MapChildFuncRef MapChild) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531774)

<a id="sym-531784"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshNew::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshNew.h, строка 39 · prototype

```
void UE::Mutable::Private::ASTOpSkeletalMeshNew::Link(FProgram & Program,FLinkerOptions * Options)
```

[Разбор связанной реализации](symbols-0532.md#sym-531776)

<a id="sym-531785"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshObjectConvert::ASTOpSkeletalMeshObjectConvert

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshObjectConvert.cpp, строка 12 · function

```
UE::Mutable::Private::ASTOpSkeletalMeshObjectConvert::ASTOpSkeletalMeshObjectConvert()
```

AST · строки 12–15

```
12 Инициализирует — : SkeletalMesh(this)
14 Пустое тело функции.
```

<a id="sym-531786"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshObjectConvert::~ASTOpSkeletalMeshObjectConvert

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshObjectConvert.cpp, строка 18 · function

```
UE::Mutable::Private::ASTOpSkeletalMeshObjectConvert::~ASTOpSkeletalMeshObjectConvert()
```

Передаёт управление ASTOp::RemoveChildren без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 18–22

```
21 Вызывает ASTOp::RemoveChildren()
```

<a id="sym-531787"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshObjectConvert::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshObjectConvert.cpp, строка 25 · function

```
EOpType UE::Mutable::Private::ASTOpSkeletalMeshObjectConvert::GetOpType() const
```

AST · строки 25–28

```
27 Возвращает EOpType::SKO_CONVERT
```

<a id="sym-531788"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshObjectConvert::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshObjectConvert.cpp, строка 31 · function

```
bool UE::Mutable::Private::ASTOpSkeletalMeshObjectConvert::IsEqual(const ASTOp & OtherUntyped) const
```

AST · строки 31–46

```
33 Если (OtherUntyped.GetOpType() == GetOpType())
35   Объявляет — const ASTOpSkeletalMeshObjectConvert* Other = static_cast<const ASTOpSkeletalMeshObjectConvert*>(&OtherUntyped);
36   Возвращает SkeletalMesh == Other->SkeletalMesh && Name == Other->Name && NumLODs == Other->NumLODs && FirstLODAvailable == Other->FirstLODAvailable && FirstLODResident == Other->FirstLODResident && MinLODs == Other->MinLODs && MinQualityLevelLODs == Other->MinQualityLevelLODs && LODInfos == Other->LODInfos
45 Возвращает false
```

<a id="sym-531789"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshObjectConvert::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshObjectConvert.cpp, строка 49 · function

```
uint32 UE::Mutable::Private::ASTOpSkeletalMeshObjectConvert::Hash() const
```

AST · строки 49–63

```
51 Объявляет — uint32 Result = GetTypeHash(GetOpType());
53 Записывает в Result значение HashCombineFast(Result, GetTypeHash(SkeletalMesh))
54 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Name))
55 Записывает в Result значение HashCombineFast(Result, GetTypeHash(NumLODs))
56 Записывает в Result значение HashCombineFast(Result, GetTypeHash(FirstLODAvailable))
57 Записывает в Result значение HashCombineFast(Result, GetTypeHash(FirstLODResident))
58 Записывает в Result значение HashCombineFast(Result, GetTypeHash(MinLODs))
59 Записывает в Result значение HashCombineFast(Result, GetTypeHash(MinQualityLevelLODs))
60 Записывает в Result значение HashCombineFast(Result, GetTypeHash(LODInfos))
62 Возвращает Result
```

<a id="sym-531790"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshObjectConvert::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshObjectConvert.cpp, строка 66 · function

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpSkeletalMeshObjectConvert::Clone(MapChildFuncRef MapChild) const
```

AST · строки 66–80

```
68 Объявляет — Ptr<ASTOpSkeletalMeshObjectConvert> New = new ASTOpSkeletalMeshObjectConvert();
70 Записывает в New->SkeletalMesh значение MapChild(SkeletalMesh.child())
71 Записывает в New->Name значение Name
72 Записывает в New->NumLODs значение NumLODs
73 Записывает в New->FirstLODAvailable значение FirstLODAvailable
74 Записывает в New->FirstLODResident значение FirstLODResident
75 Записывает в New->MinLODs значение MinLODs
76 Записывает в New->MinQualityLevelLODs значение MinQualityLevelLODs
77 Записывает в New->LODInfos значение LODInfos
79 Возвращает New
```

<a id="sym-531791"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshObjectConvert::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshObjectConvert.cpp, строка 83 · function

```
void UE::Mutable::Private::ASTOpSkeletalMeshObjectConvert::ForEachChild(const TFunctionRef<void (ASTChild &)> Func)
```

Передаёт управление Func с аргументами SkeletalMesh. Сам вызов записан как отдельная инструкция.

AST · строки 83–86

```
85 Вызывает Func(SkeletalMesh)
```

<a id="sym-531792"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshObjectConvert::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshObjectConvert.cpp, строка 89 · function

```
void UE::Mutable::Private::ASTOpSkeletalMeshObjectConvert::Link(FProgram & Program,FLinkerOptions *)
```

AST · строки 89–177

```
91 Если (LinkedAddress)
93   Завершает вызов без значения
96 Объявляет — FOperation::FSkeletalMeshObjectConvertArgs Args;
97 Вызывает FMemory::Memzero(Args)
99 Если (SkeletalMesh)
101   Записывает в Args.SkeletalMesh значение SkeletalMesh->LinkedAddress
104 Записывает в Args.Name значение Program.AddConstant(Name)
105 Записывает в Args.NumLODs значение NumLODs
106 Записывает в Args.FirstLODAvailable значение FirstLODAvailable
107 Записывает в Args.FirstLODResident значение FirstLODResident
110 Объявляет — TArray<FName> Keys;
111 Вызывает Keys.Reserve(MinLODs.PerPlatform.Num())
113 Объявляет — TArray<int32> Values;
114 Вызывает Values.Reserve(MinLODs.PerPlatform.Num())
116 Перебор — for (const TTuple<FName, int32>& Pair : MinLODs.PerPlatform)
118   Вызывает Keys.Add(Pair.Key)
119   Вызывает Values.Add(Pair.Value)
122 Записывает в Args.MinLODsDefault значение MinLODs.Default
123 Записывает в Args.MinLODsKeys значение Program.AddConstant(Keys)
124 Записывает в Args.MinLODsValues значение Program.AddConstant(Values)
128 Объявляет — TArray<int32> Keys;
129 Вызывает Keys.Reserve(MinQualityLevelLODs.PerQuality.Num())
131 Объявляет — TArray<int32> Values;
132 Вызывает Values.Reserve(MinQualityLevelLODs.PerQuality.Num())
134 Перебор — for (const TTuple<int32, int32>& Pair : MinQualityLevelLODs.PerQuality)
136   Вызывает Keys.Add(Pair.Key)
137   Вызывает Values.Add(Pair.Value)
140 Записывает в Args.MinQualityLevelLODsDefault значение MinQualityLevelLODs.Default
141 Записывает в Args.MinQualityLevelLODsKeys значение Program.AddConstant(Keys)
142 Записывает в Args.MinQualityLevelLODsValues значение Program.AddConstant(Values)
146 Объявляет — TArray<float> ScreenSize;
147 Вызывает ScreenSize.Reserve(LODInfos.Num())
149 Объявляет — TArray<float> LODHysteresis;
150 Вызывает ScreenSize.Reserve(LODHysteresis.Num())
152 Объявляет — TArray<bool> bSupportUniformlyDistributedSampling;
153 Вызывает ScreenSize.Reserve(bSupportUniformlyDistributedSampling.Num())
155 Объявляет — TArray<bool> bAllowCPUAccess;
156 Вызывает ScreenSize.Reserve(bAllowCPUAccess.Num())
158 Цикл — for (int32 Index = 0; Index < LODInfos.Num(); ++Index)
160   Вызывает ScreenSize.Add(LODInfos[Index].ScreenSize)
161   Вызывает LODHysteresis.Add(LODInfos[Index].LODHysteresis)
162   Вызывает bSupportUniformlyDistributedSampling.Add(LODInfos[Index].bSupportUniformlyDistributedSampling)
163   Вызывает bAllowCPUAccess.Add(LODInfos[Index].bAllowCPUAccess)
166 Записывает в Args.ScreenSize значение Program.AddConstant(ScreenSize)
167 Записывает в Args.LODHysteresis значение Program.AddConstant(LODHysteresis)
168 Записывает в Args.bSupportUniformlyDistributedSampling значение Program.AddConstant(bSupportUniformlyDistributedSampling)
169 Записывает в Args.bAllowCPUAccess значение Program.AddConstant(bAllowCPUAccess)
172 Операция — ++Program.NumOps
173 Записывает в LinkedAddress значение MakeProgramAddress(GetOpType(), (FOperation::ADDRESS)Program.ByteCode.Num())
175 Вызывает AppendCode(Program.ByteCode, GetOpType())
176 Вызывает AppendCode(Program.ByteCode, Args)
```

<a id="sym-531793"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshObjectConvert::ASTOpSkeletalMeshObjectConvert

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshObjectConvert.h, строка 32 · prototype

```
UE::Mutable::Private::ASTOpSkeletalMeshObjectConvert::ASTOpSkeletalMeshObjectConvert()
```

[Разбор связанной реализации](symbols-0532.md#sym-531785)

<a id="sym-531794"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshObjectConvert::ASTOpSkeletalMeshObjectConvert

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshObjectConvert.h, строка 33 · prototype

```
UE::Mutable::Private::ASTOpSkeletalMeshObjectConvert::ASTOpSkeletalMeshObjectConvert(const ASTOpSkeletalMeshObjectConvert &)
```

Явное объявление · строки 33–33

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-531795"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshObjectConvert::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshObjectConvert.h, строка 36 · prototype

```
EOpType UE::Mutable::Private::ASTOpSkeletalMeshObjectConvert::GetOpType() const
```

[Разбор связанной реализации](symbols-0532.md#sym-531787)

<a id="sym-531796"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshObjectConvert::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshObjectConvert.h, строка 37 · prototype

```
uint32 UE::Mutable::Private::ASTOpSkeletalMeshObjectConvert::Hash() const
```

[Разбор связанной реализации](symbols-0532.md#sym-531789)

<a id="sym-531797"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshObjectConvert::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshObjectConvert.h, строка 38 · prototype

```
void UE::Mutable::Private::ASTOpSkeletalMeshObjectConvert::ForEachChild(const TFunctionRef<void (ASTChild &)>)
```

[Разбор связанной реализации](symbols-0532.md#sym-531791)

<a id="sym-531798"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshObjectConvert::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshObjectConvert.h, строка 39 · prototype

```
bool UE::Mutable::Private::ASTOpSkeletalMeshObjectConvert::IsEqual(const ASTOp & OtherUntyped) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531788)

<a id="sym-531799"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshObjectConvert::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshObjectConvert.h, строка 40 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpSkeletalMeshObjectConvert::Clone(MapChildFuncRef MapChild) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531790)

<a id="sym-531800"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshObjectConvert::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshObjectConvert.h, строка 41 · prototype

```
void UE::Mutable::Private::ASTOpSkeletalMeshObjectConvert::Link(FProgram & Program,FLinkerOptions * Options)
```

[Разбор связанной реализации](symbols-0532.md#sym-531792)

<a id="sym-531801"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshReshape::ASTOpSkeletalMeshReshape

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshReshape.cpp, строка 8 · function

```
UE::Mutable::Private::ASTOpSkeletalMeshReshape::ASTOpSkeletalMeshReshape()
```

AST · строки 8–13

```
9 Инициализирует — : Base(this) , BaseShape(this) , TargetShape(this)
12 Пустое тело функции.
```

<a id="sym-531802"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshReshape::~ASTOpSkeletalMeshReshape

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshReshape.cpp, строка 16 · function

```
UE::Mutable::Private::ASTOpSkeletalMeshReshape::~ASTOpSkeletalMeshReshape()
```

Передаёт управление ASTOp::RemoveChildren без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 16–20

```
19 Вызывает ASTOp::RemoveChildren()
```

<a id="sym-531803"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshReshape::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshReshape.cpp, строка 23 · function

```
bool UE::Mutable::Private::ASTOpSkeletalMeshReshape::IsEqual(const ASTOp & OtherUntyped) const
```

AST · строки 23–52

```
25 Если (OtherUntyped.GetOpType() == GetOpType())
27   Объявляет — const ASTOpSkeletalMeshReshape* Other = static_cast<const ASTOpSkeletalMeshReshape*>(&OtherUntyped);
29   Объявляет — const bool bSameFlags = bRecomputeNormals == Other->bRecomputeNormals && bReshapeSkeleton == Other->bReshapeSkeleton && bReshapePhysicsVolumes == Other->bReshapePhysicsVolumes && bReshapeVertices == Other->bReshapeVertices && bApplyLaplacian == Other->bApplyLaplacian && bReshapeSkeletonInvertSelection == Other->bReshapeSkeletonInvertSelection && bReshapePhysicsVolumesInvertSelection == Other->bReshapePhysicsVolumesInvertSelection;
38   Возвращает bSameFlags && Base == Other->Base && BaseShape == Other->BaseShape && TargetShape == Other->TargetShape && BonesToDeform == Other->BonesToDeform && PhysicsToDeform == Other->PhysicsToDeform && BindingMethod == Other->BindingMethod && RChannelUsage == Other->RChannelUsage && GChannelUsage == Other->GChannelUsage && BChannelUsage == Other->BChannelUsage && AChannelUsage == Other->AChannelUsage
51 Возвращает false
```

<a id="sym-531804"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshReshape::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshReshape.cpp, строка 55 · function

```
UE::Mutable::Private::Ptr<ASTOp> UE::Mutable::Private::ASTOpSkeletalMeshReshape::Clone(MapChildFuncRef MapChild) const
```

AST · строки 55–81

```
57 Объявляет — Ptr<ASTOpSkeletalMeshReshape> New = new ASTOpSkeletalMeshReshape();
58 Записывает в New->Base значение MapChild(Base.child())
59 Записывает в New->BaseShape значение MapChild(BaseShape.child())
60 Записывает в New->TargetShape значение MapChild(TargetShape.child())
62 Записывает в New->BonesToDeform значение BonesToDeform
63 Записывает в New->PhysicsToDeform значение PhysicsToDeform
65 Записывает в New->BindingMethod значение BindingMethod
67 Записывает в New->bRecomputeNormals значение bRecomputeNormals
68 Записывает в New->bReshapeSkeleton значение bReshapeSkeleton
69 Записывает в New->bReshapePhysicsVolumes значение bReshapePhysicsVolumes
70 Записывает в New->bReshapeVertices значение bReshapeVertices
71 Записывает в New->bApplyLaplacian значение bApplyLaplacian
72 Записывает в New->bReshapeSkeletonInvertSelection значение bReshapeSkeletonInvertSelection
73 Записывает в New->bReshapePhysicsVolumesInvertSelection значение bReshapePhysicsVolumesInvertSelection
75 Записывает в New->RChannelUsage значение RChannelUsage
76 Записывает в New->GChannelUsage значение GChannelUsage
77 Записывает в New->BChannelUsage значение BChannelUsage
78 Записывает в New->AChannelUsage значение AChannelUsage
80 Возвращает New
```

<a id="sym-531805"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshReshape::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshReshape.cpp, строка 83 · function

```
void UE::Mutable::Private::ASTOpSkeletalMeshReshape::ForEachChild(const TFunctionRef<void (ASTChild &)> Func)
```

AST · строки 83–88

```
85 Вызывает Func(Base)
86 Вызывает Func(BaseShape)
87 Вызывает Func(TargetShape)
```

<a id="sym-531806"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshReshape::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshReshape.cpp, строка 91 · function

```
uint32 UE::Mutable::Private::ASTOpSkeletalMeshReshape::Hash() const
```

AST · строки 91–112

```
93 Объявляет — uint32 Result = GetTypeHash(GetOpType());
95 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Base))
96 Записывает в Result значение HashCombineFast(Result, GetTypeHash(BaseShape))
97 Записывает в Result значение HashCombineFast(Result, GetTypeHash(TargetShape))
98 Записывает в Result значение HashCombineFast(Result, GetTypeHash(bRecomputeNormals))
99 Записывает в Result значение HashCombineFast(Result, GetTypeHash(bReshapeSkeleton))
100 Записывает в Result значение HashCombineFast(Result, GetTypeHash(bReshapePhysicsVolumes))
101 Записывает в Result значение HashCombineFast(Result, GetTypeHash(bReshapeVertices))
102 Записывает в Result значение HashCombineFast(Result, GetTypeHash(bApplyLaplacian))
103 Записывает в Result значение HashCombineFast(Result, GetTypeHash(bReshapeSkeletonInvertSelection))
104 Записывает в Result значение HashCombineFast(Result, GetTypeHash(bReshapePhysicsVolumesInvertSelection))
105 Записывает в Result значение HashCombineFast(Result, GetTypeHash(BindingMethod))
106 Записывает в Result значение HashCombineFast(Result, GetTypeHash(RChannelUsage))
107 Записывает в Result значение HashCombineFast(Result, GetTypeHash(GChannelUsage))
108 Записывает в Result значение HashCombineFast(Result, GetTypeHash(BChannelUsage))
109 Записывает в Result значение HashCombineFast(Result, GetTypeHash(AChannelUsage))
111 Возвращает Result
```

<a id="sym-531807"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshReshape::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshReshape.cpp, строка 114 · function

```
void UE::Mutable::Private::ASTOpSkeletalMeshReshape::Link(FProgram & Program,FLinkerOptions *)
```

AST · строки 114–180

```
117 Если (!LinkedAddress)
119   Объявляет — FOperation::FSkeletalMeshReshapeArgs Args;
120   Вызывает FMemory::Memzero(Args)
122   Объявляет — constexpr EMeshBindShapeFlags NoFlags = EMeshBindShapeFlags::None;
123   Объявляет — EMeshBindShapeFlags BindFlags = NoFlags;
124   Вызывает EnumAddFlags(BindFlags, bRecomputeNormals ? EMeshBindShapeFlags::RecomputeNormals : NoFlags)
125   Вызывает EnumAddFlags(BindFlags, bReshapeSkeleton ? EMeshBindShapeFlags::ReshapeSkeleton : NoFlags)
126   Вызывает EnumAddFlags(BindFlags, bReshapePhysicsVolumes ? EMeshBindShapeFlags::ReshapePhysicsVolumes : NoFlags)
127   Вызывает EnumAddFlags(BindFlags, bReshapeVertices ? EMeshBindShapeFlags::ReshapeVertices : NoFlags)
128   Вызывает EnumAddFlags(BindFlags, bApplyLaplacian ? EMeshBindShapeFlags::ApplyLaplacian : NoFlags)
129   Вызывает EnumAddFlags(BindFlags, bReshapeSkeletonInvertSelection ? EMeshBindShapeFlags::ReshapeSkeletonInvertSelection : NoFlags)
130   Вызывает EnumAddFlags(BindFlags, bReshapePhysicsVolumesInvertSelection ? EMeshBindShapeFlags::ReshapePhysicsVolumesInvertSelection : NoFlags)
133   Объявляет — auto ConvertColorUsage = [](EVertexColorUsage Usage) { switch (Usage) { case EVertexColorUsage::None: return EMeshBindColorChannelUsage::None; case EVertexColorUsage::ReshapeClusterId: return EMeshBindColorChannelUsage::ClusterId; case EVertexColorUsage::ReshapeMaskWeight: return EMeshBindColorChannelUsage::MaskWeight; default: check(false); return EMeshBindColorChannelUsage::None; }; };
144   Объявляет — const FMeshBindColorChannelUsages ColorUsages = { ConvertColorUsage(RChannelUsage), ConvertColorUsage(GChannelUsage), ConvertColorUsage(BChannelUsage), ConvertColorUsage(AChannelUsage) };
150   Вызывает FMemory::Memcpy(&Args.ColorUsage, &ColorUsages, sizeof(Args.ColorUsage))
151   Операция — static_assert(sizeof(Args.ColorUsage) == sizeof(ColorUsages));
154   Записывает в Args.Flags значение static_cast<uint32>(BindFlags)
156   Записывает в Args.BindingMethod значение BindingMethod
158   Записывает в Args.Base значение Base ? Base->LinkedAddress : 0
159   Записывает в Args.BaseShape значение BaseShape ? BaseShape->LinkedAddress : 0
160   Записывает в Args.TargetShape значение TargetShape ? TargetShape->LinkedAddress : 0
162   Записывает в Args.NumBones значение BonesToDeform.Num()
163   Записывает в Args.NumPhysics значение PhysicsToDeform.Num()
165   Записывает в LinkedAddress значение MakeProgramAddress(GetOpType(), Program.ByteCode.Num())
166   Вызывает AppendCode(Program.ByteCode, GetOpType())
167   Вызывает AppendCode(Program.ByteCode, Args)
169   Перебор — for (FName Bone : BonesToDeform)
171     Вызывает AppendCode(Program.ByteCode, Program.AddConstant(Bone))
174   Перебор — for (FName PhysicsBone : PhysicsToDeform)
176     Вызывает AppendCode(Program.ByteCode, Program.AddConstant(PhysicsBone))
```

<a id="sym-531808"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshReshape::Link::__anon1a15b58a0102

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshReshape.cpp, строка 134 · function

```
UE::Mutable::Private::ASTOpSkeletalMeshReshape::Link::__anon1a15b58a0102(EVertexColorUsage Usage)
```

Лямбда AST · строки 134–142

```
133 Захват лямбды — []
135 Выбор ветви — switch (Usage)
137   Ветка EVertexColorUsage::None
137     Возвращает EMeshBindColorChannelUsage::None
138   Ветка EVertexColorUsage::ReshapeClusterId
138     Возвращает EMeshBindColorChannelUsage::ClusterId
139   Ветка EVertexColorUsage::ReshapeMaskWeight
139     Возвращает EMeshBindColorChannelUsage::MaskWeight
140   Ветка default
140     Вызывает check(false)
140     Возвращает EMeshBindColorChannelUsage::None
141 Операция — ;
```

<a id="sym-531809"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshReshape::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshReshape.cpp, строка 182 · function

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpSkeletalMeshReshape::GetSourceDataDescriptor(FGetSourceDataDescriptorContext * Context) const
```

AST · строки 182–190

```
184 Если (Base)
186   Возвращает Base->GetSourceDataDescriptor(Context)
189 Возвращает {}
```

<a id="sym-531810"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshReshape::ASTOpSkeletalMeshReshape

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshReshape.h, строка 45 · prototype

```
UE::Mutable::Private::ASTOpSkeletalMeshReshape::ASTOpSkeletalMeshReshape()
```

[Разбор связанной реализации](symbols-0532.md#sym-531801)

<a id="sym-531811"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshReshape::ASTOpSkeletalMeshReshape

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshReshape.h, строка 46 · prototype

```
UE::Mutable::Private::ASTOpSkeletalMeshReshape::ASTOpSkeletalMeshReshape(const ASTOpSkeletalMeshReshape &)
```

Явное объявление · строки 46–46

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-531812"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshReshape::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshReshape.h, строка 50 · function

```
EOpType UE::Mutable::Private::ASTOpSkeletalMeshReshape::GetOpType() const
```

AST · строки 50–50

```
50 Возвращает EOpType::SK_RESHAPE
```

<a id="sym-531813"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshReshape::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshReshape.h, строка 51 · prototype

```
uint32 UE::Mutable::Private::ASTOpSkeletalMeshReshape::Hash() const
```

[Разбор связанной реализации](symbols-0532.md#sym-531806)

<a id="sym-531814"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshReshape::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshReshape.h, строка 52 · prototype

```
void UE::Mutable::Private::ASTOpSkeletalMeshReshape::ForEachChild(const TFunctionRef<void (ASTChild &)>)
```

[Разбор связанной реализации](symbols-0532.md#sym-531805)

<a id="sym-531815"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshReshape::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshReshape.h, строка 53 · prototype

```
bool UE::Mutable::Private::ASTOpSkeletalMeshReshape::IsEqual(const ASTOp & OtherUntyped) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531803)

<a id="sym-531816"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshReshape::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshReshape.h, строка 54 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpSkeletalMeshReshape::Clone(MapChildFuncRef MapChild) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531804)

<a id="sym-531817"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshReshape::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshReshape.h, строка 55 · prototype

```
void UE::Mutable::Private::ASTOpSkeletalMeshReshape::Link(FProgram & Program,FLinkerOptions *)
```

[Разбор связанной реализации](symbols-0532.md#sym-531807)

<a id="sym-531818"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshReshape::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshReshape.h, строка 56 · prototype

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpSkeletalMeshReshape::GetSourceDataDescriptor(FGetSourceDataDescriptorContext *) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531809)

<a id="sym-531819"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshTransform::ASTOpSkeletalMeshTransform

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshTransform.cpp, строка 11 · function

```
UE::Mutable::Private::ASTOpSkeletalMeshTransform::ASTOpSkeletalMeshTransform()
```

AST · строки 11–14

```
12 Инициализирует — : Source(this)
13 Пустое тело функции.
```

<a id="sym-531820"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshTransform::~ASTOpSkeletalMeshTransform

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshTransform.cpp, строка 17 · function

```
UE::Mutable::Private::ASTOpSkeletalMeshTransform::~ASTOpSkeletalMeshTransform()
```

Передаёт управление ASTOp::RemoveChildren без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 17–21

```
20 Вызывает ASTOp::RemoveChildren()
```

<a id="sym-531821"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshTransform::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshTransform.cpp, строка 24 · function

```
EOpType UE::Mutable::Private::ASTOpSkeletalMeshTransform::GetOpType() const
```

AST · строки 24–27

```
26 Возвращает EOpType::SK_TRANSFORM
```

<a id="sym-531822"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshTransform::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshTransform.cpp, строка 30 · function

```
bool UE::Mutable::Private::ASTOpSkeletalMeshTransform::IsEqual(const ASTOp & otherUntyped) const
```

AST · строки 30–40

```
32 Если (otherUntyped.GetOpType() == GetOpType())
34   Объявляет — const ASTOpSkeletalMeshTransform* Other = static_cast<const ASTOpSkeletalMeshTransform*>(&otherUntyped);
35   Возвращает Source == Other->Source && Matrix == Other->Matrix
39 Возвращает false
```

<a id="sym-531823"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshTransform::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshTransform.cpp, строка 43 · function

```
uint32 UE::Mutable::Private::ASTOpSkeletalMeshTransform::Hash() const
```

AST · строки 43–51

```
45 Объявляет — uint32 Result = GetTypeHash(GetOpType());
47 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Source))
48 Записывает в Result значение HashCombineFast(Result, Matrix.ComputeHash())
50 Возвращает Result
```

<a id="sym-531824"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshTransform::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshTransform.cpp, строка 54 · function

```
UE::Mutable::Private::Ptr<ASTOp> UE::Mutable::Private::ASTOpSkeletalMeshTransform::Clone(MapChildFuncRef MapChild) const
```

AST · строки 54–62

```
56 Объявляет — Ptr<ASTOpSkeletalMeshTransform> n = new ASTOpSkeletalMeshTransform();
58 Записывает в n->Matrix значение Matrix
59 Записывает в n->Source значение MapChild(Source.child())
61 Возвращает n
```

<a id="sym-531825"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshTransform::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshTransform.cpp, строка 65 · function

```
void UE::Mutable::Private::ASTOpSkeletalMeshTransform::ForEachChild(const TFunctionRef<void (ASTChild &)> Func)
```

Передаёт управление Func с аргументами Source. Сам вызов записан как отдельная инструкция.

AST · строки 65–68

```
67 Вызывает Func(Source)
```

<a id="sym-531826"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshTransform::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshTransform.cpp, строка 71 · function

```
void UE::Mutable::Private::ASTOpSkeletalMeshTransform::Link(FProgram & Program,FLinkerOptions *)
```

AST · строки 71–94

```
74 Если (LinkedAddress)
76   Завершает вызов без значения
79 Объявляет — FOperation::FSkeletalMeshTransformArgs Args;
80 Вызывает FMemory::Memzero(Args)
82 Если (Source)
84   Записывает в Args.Source значение Source->LinkedAddress
87 Записывает в Args.Matrix значение Program.AddConstant(Matrix)
89 Операция — ++Program.NumOps
90 Записывает в LinkedAddress значение MakeProgramAddress(GetOpType(), Program.ByteCode.Num())
92 Вызывает AppendCode(Program.ByteCode, GetOpType())
93 Вызывает AppendCode(Program.ByteCode, Args)
```

<a id="sym-531827"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshTransform::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshTransform.cpp, строка 97 · function

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpSkeletalMeshTransform::GetSourceDataDescriptor(FGetSourceDataDescriptorContext * Context) const
```

AST · строки 97–105

```
99 Если (Source)
101   Возвращает Source->GetSourceDataDescriptor(Context)
104 Возвращает {}
```

<a id="sym-531828"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshTransform::IsClosedMesh

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshTransform.cpp, строка 108 · function

```
ASTOp::EClosedMeshTest UE::Mutable::Private::ASTOpSkeletalMeshTransform::IsClosedMesh(TMap<const ASTOp *,EClosedMeshTest> * Cache) const
```

AST · строки 108–115

```
110 Если (Source)
112   Возвращает Source->IsClosedMesh(Cache)
114 Возвращает EClosedMeshTest::Unknown
```

<a id="sym-531829"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshTransform::ASTOpSkeletalMeshTransform

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshTransform.h, строка 23 · prototype

```
UE::Mutable::Private::ASTOpSkeletalMeshTransform::ASTOpSkeletalMeshTransform()
```

[Разбор связанной реализации](symbols-0532.md#sym-531819)

<a id="sym-531830"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshTransform::ASTOpSkeletalMeshTransform

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshTransform.h, строка 24 · prototype

```
UE::Mutable::Private::ASTOpSkeletalMeshTransform::ASTOpSkeletalMeshTransform(const ASTOpSkeletalMeshTransform &)
```

Явное объявление · строки 24–24

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-531831"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshTransform::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshTransform.h, строка 28 · prototype

```
EOpType UE::Mutable::Private::ASTOpSkeletalMeshTransform::GetOpType() const
```

[Разбор связанной реализации](symbols-0532.md#sym-531821)

Комментарий исходника

```
ASTOp interface
```

<a id="sym-531832"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshTransform::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshTransform.h, строка 29 · prototype

```
uint32 UE::Mutable::Private::ASTOpSkeletalMeshTransform::Hash() const
```

[Разбор связанной реализации](symbols-0532.md#sym-531823)

<a id="sym-531833"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshTransform::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshTransform.h, строка 30 · prototype

```
void UE::Mutable::Private::ASTOpSkeletalMeshTransform::ForEachChild(const TFunctionRef<void (ASTChild &)>)
```

[Разбор связанной реализации](symbols-0532.md#sym-531825)

<a id="sym-531834"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshTransform::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshTransform.h, строка 31 · prototype

```
bool UE::Mutable::Private::ASTOpSkeletalMeshTransform::IsEqual(const ASTOp & otherUntyped) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531822)

<a id="sym-531835"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshTransform::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshTransform.h, строка 32 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpSkeletalMeshTransform::Clone(MapChildFuncRef MapChild) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531824)

<a id="sym-531836"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshTransform::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshTransform.h, строка 33 · prototype

```
void UE::Mutable::Private::ASTOpSkeletalMeshTransform::Link(FProgram & program,FLinkerOptions * Options)
```

[Разбор связанной реализации](symbols-0532.md#sym-531826)

<a id="sym-531837"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshTransform::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshTransform.h, строка 34 · prototype

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpSkeletalMeshTransform::GetSourceDataDescriptor(FGetSourceDataDescriptorContext *) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531827)

<a id="sym-531838"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshTransform::IsClosedMesh

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshTransform.h, строка 35 · prototype

```
EClosedMeshTest UE::Mutable::Private::ASTOpSkeletalMeshTransform::IsClosedMesh(TMap<const ASTOp *,EClosedMeshTest> * Cache) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531828)

<a id="sym-531839"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshTransformWithBone::ASTOpSkeletalMeshTransformWithBone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshTransformWithBone.cpp, строка 8 · function

```
UE::Mutable::Private::ASTOpSkeletalMeshTransformWithBone::ASTOpSkeletalMeshTransformWithBone()
```

Границы Ctags · строки 8–12

```
11 Пустое тело функции.
```

<a id="sym-531840"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshTransformWithBone::~ASTOpSkeletalMeshTransformWithBone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshTransformWithBone.cpp, строка 15 · function

```
UE::Mutable::Private::ASTOpSkeletalMeshTransformWithBone::~ASTOpSkeletalMeshTransformWithBone()
```

Передаёт управление ASTOp::RemoveChildren без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 15–19

```
18 Вызывает ASTOp::RemoveChildren()
```

<a id="sym-531841"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshTransformWithBone::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshTransformWithBone.cpp, строка 21 · function

```
UE::Mutable::Private::EOpType UE::Mutable::Private::ASTOpSkeletalMeshTransformWithBone::GetOpType() const
```

Границы Ctags · строки 21–24

```
23 Возвращает EOpType::SK_TRANSFORMWITHBONE
```

<a id="sym-531842"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshTransformWithBone::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshTransformWithBone.cpp, строка 27 · function

```
uint32 UE::Mutable::Private::ASTOpSkeletalMeshTransformWithBone::Hash() const
```

Границы Ctags · строки 27–37

```
29 Объявляет — uint32 Result = GetTypeHash(GetOpType());
31 Записывает в Result значение HashCombineFast(Result, GetTypeHash(SourceSkeletalMesh))
32 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Matrix))
33 Записывает в Result значение HashCombineFast(Result, GetTypeHash(BoneName))
34 Записывает в Result значение HashCombineFast(Result, GetTypeHash(ThresholdFactor))
36 Возвращает Result
```

<a id="sym-531843"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshTransformWithBone::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshTransformWithBone.cpp, строка 40 · function

```
bool UE::Mutable::Private::ASTOpSkeletalMeshTransformWithBone::IsEqual(const ASTOp & OtherUntyped) const
```

Границы Ctags · строки 40–52

```
42 Если (GetOpType() == OtherUntyped.GetOpType())
44   Объявляет — const ASTOpSkeletalMeshTransformWithBone& Other = static_cast<const ASTOpSkeletalMeshTransformWithBone&>(OtherUntyped);
45   Возвращает SourceSkeletalMesh == Other.SourceSkeletalMesh && BoneName == Other.BoneName && Matrix == Other.Matrix && ThresholdFactor == Other.ThresholdFactor
51 Возвращает false
```

<a id="sym-531844"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshTransformWithBone::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshTransformWithBone.cpp, строка 55 · function

```
UE::Mutable::Private::Ptr<UE::Mutable::Private::ASTOp> UE::Mutable::Private::ASTOpSkeletalMeshTransformWithBone::Clone(MapChildFuncRef MapChild) const
```

Границы Ctags · строки 55–65

```
57 Объявляет — Ptr<ASTOpSkeletalMeshTransformWithBone> NewASTOp = new ASTOpSkeletalMeshTransformWithBone();
59 Записывает в NewASTOp->SourceSkeletalMesh значение MapChild(SourceSkeletalMesh.child())
60 Записывает в NewASTOp->Matrix значение MapChild(Matrix.child())
61 Записывает в NewASTOp->BoneName значение BoneName
62 Записывает в NewASTOp->ThresholdFactor значение ThresholdFactor
64 Возвращает NewASTOp
```

<a id="sym-531845"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshTransformWithBone::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshTransformWithBone.cpp, строка 67 · function

```
void UE::Mutable::Private::ASTOpSkeletalMeshTransformWithBone::ForEachChild(const TFunctionRef<void (ASTChild &)> Function)
```

Границы Ctags · строки 67–71

```
69 Вызывает Function(SourceSkeletalMesh)
70 Вызывает Function(Matrix)
```

<a id="sym-531846"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshTransformWithBone::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshTransformWithBone.cpp, строка 74 · function

```
void UE::Mutable::Private::ASTOpSkeletalMeshTransformWithBone::Link(FProgram & Program,FLinkerOptions * Options)
```

Границы Ctags · строки 74–101

```
76 Если (LinkedAddress)
78   Завершает вызов без значения
81 Объявляет — FOperation::FSkeletalMeshTransformWithBoneArgs Args;
82 Вызывает FMemory::Memzero(Args)
83 Если (SourceSkeletalMesh)
85   Записывает в Args.SourceSkeletalMesh значение SourceSkeletalMesh->LinkedAddress
88 Если (Matrix)
90   Записывает в Args.Matrix значение Matrix->LinkedAddress
93 Записывает в Args.BoneId значение Program.AddConstant(BoneName)
94 Записывает в Args.ThresholdFactor значение ThresholdFactor
96 Операция — ++Program.NumOps
97 Записывает в LinkedAddress значение MakeProgramAddress(GetOpType(), Program.ByteCode.Num())
99 Вызывает AppendCode(Program.ByteCode, GetOpType())
100 Вызывает AppendCode(Program.ByteCode, Args)
```

<a id="sym-531847"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshTransformWithBone::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshTransformWithBone.cpp, строка 104 · function

```
UE::Mutable::Private::FSourceDataDescriptor UE::Mutable::Private::ASTOpSkeletalMeshTransformWithBone::GetSourceDataDescriptor(FGetSourceDataDescriptorContext * Context) const
```

Границы Ctags · строки 104–112

```
106 Если (SourceSkeletalMesh)
108   Возвращает SourceSkeletalMesh->GetSourceDataDescriptor(Context)
111 Возвращает {}
```

<a id="sym-531848"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshTransformWithBone::ASTOpSkeletalMeshTransformWithBone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshTransformWithBone.h, строка 27 · prototype

```
UE::Mutable::Private::ASTOpSkeletalMeshTransformWithBone::ASTOpSkeletalMeshTransformWithBone()
```

[Разбор связанной реализации](symbols-0532.md#sym-531839)

<a id="sym-531849"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshTransformWithBone::ASTOpSkeletalMeshTransformWithBone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshTransformWithBone.h, строка 28 · prototype

```
UE::Mutable::Private::ASTOpSkeletalMeshTransformWithBone::ASTOpSkeletalMeshTransformWithBone(const ASTOpSkeletalMeshTransformWithBone &)
```

Явное объявление · строки 28–28

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-531850"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshTransformWithBone::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshTransformWithBone.h, строка 31 · prototype

```
EOpType UE::Mutable::Private::ASTOpSkeletalMeshTransformWithBone::GetOpType() const
```

[Разбор связанной реализации](symbols-0532.md#sym-531841)

<a id="sym-531851"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshTransformWithBone::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshTransformWithBone.h, строка 32 · prototype

```
uint32 UE::Mutable::Private::ASTOpSkeletalMeshTransformWithBone::Hash() const
```

[Разбор связанной реализации](symbols-0532.md#sym-531842)

<a id="sym-531852"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshTransformWithBone::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshTransformWithBone.h, строка 33 · prototype

```
bool UE::Mutable::Private::ASTOpSkeletalMeshTransformWithBone::IsEqual(const ASTOp & otherUntyped) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531843)

<a id="sym-531853"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshTransformWithBone::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshTransformWithBone.h, строка 34 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpSkeletalMeshTransformWithBone::Clone(MapChildFuncRef mapChild) const
```

Реализация для этой записи пока не установлена.

<a id="sym-531854"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshTransformWithBone::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshTransformWithBone.h, строка 35 · prototype

```
void UE::Mutable::Private::ASTOpSkeletalMeshTransformWithBone::ForEachChild(const TFunctionRef<void (ASTChild &)>)
```

[Разбор связанной реализации](symbols-0532.md#sym-531845)

<a id="sym-531855"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshTransformWithBone::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshTransformWithBone.h, строка 36 · prototype

```
void UE::Mutable::Private::ASTOpSkeletalMeshTransformWithBone::Link(FProgram & program,FLinkerOptions * Options)
```

[Разбор связанной реализации](symbols-0532.md#sym-531846)

<a id="sym-531856"></a>

## UE::Mutable::Private::ASTOpSkeletalMeshTransformWithBone::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSkeletalMeshTransformWithBone.h, строка 37 · prototype

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpSkeletalMeshTransformWithBone::GetSourceDataDescriptor(FGetSourceDataDescriptorContext *) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531847)

<a id="sym-531857"></a>

## UE::Mutable::Private::ASTOpSwitch::ASTOpSwitch

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSwitch.cpp, строка 21 · function

```
UE::Mutable::Private::ASTOpSwitch::ASTOpSwitch()
```

AST · строки 21–25

```
22 Инициализирует — : Variable(this) , Default(this)
24 Пустое тело функции.
```

<a id="sym-531858"></a>

## UE::Mutable::Private::ASTOpSwitch::~ASTOpSwitch

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSwitch.cpp, строка 28 · function

```
UE::Mutable::Private::ASTOpSwitch::~ASTOpSwitch()
```

Передаёт управление ASTOp::RemoveChildren без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 28–32

```
31 Вызывает ASTOp::RemoveChildren()
```

<a id="sym-531859"></a>

## UE::Mutable::Private::ASTOpSwitch::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSwitch.cpp, строка 35 · function

```
bool UE::Mutable::Private::ASTOpSwitch::IsEqual(const ASTOp & OtherUntyped) const
```

AST · строки 35–48

```
37 Если (GetOpType() == OtherUntyped.GetOpType())
39   Объявляет — const ASTOpSwitch* Other = static_cast<const ASTOpSwitch*>(&OtherUntyped);
41   Возвращает Type == Other->Type && Variable == Other->Variable && Cases == Other->Cases && Default == Other->Default
47 Возвращает false
```

<a id="sym-531860"></a>

## UE::Mutable::Private::ASTOpSwitch::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSwitch.cpp, строка 51 · function

```
UE::Mutable::Private::Ptr<ASTOp> UE::Mutable::Private::ASTOpSwitch::Clone(MapChildFuncRef MapChild) const
```

AST · строки 51–64

```
53 Объявляет — Ptr<ASTOpSwitch> New = new ASTOpSwitch();
55 Записывает в New->Type значение Type
56 Записывает в New->Variable значение MapChild(Variable.child())
57 Записывает в New->Default значение MapChild(Default.child())
58 Перебор — for (const FCase& Case : Cases)
60   Вызывает New->Cases.Emplace(Case.Condition, New, MapChild(Case.Branch.child()))
63 Возвращает New
```

<a id="sym-531861"></a>

## UE::Mutable::Private::ASTOpSwitch::Assert

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSwitch.cpp, строка 67 · function

```
void UE::Mutable::Private::ASTOpSwitch::Assert()
```

AST · строки 67–91

```
69 Выбор ветви — switch (Type)
71   Ветка EOpType::NU_SWITCH
72   Ветка EOpType::SC_SWITCH
73   Ветка EOpType::CO_SWITCH
74   Ветка EOpType::IM_SWITCH
75   Ветка EOpType::ME_SWITCH
76   Ветка EOpType::LA_SWITCH
77   Ветка EOpType::IN_SWITCH
78   Ветка EOpType::ED_SWITCH
79   Ветка EOpType::SK_SWITCH
80   Ветка EOpType::IS_SWITCH
81   Ветка EOpType::MI_SWITCH
82   Ветка EOpType::LD_SWITCH
83     Выходит из ближайшего цикла или switch — break;
84   Ветка default
86     Вызывает check(false)
87     Выходит из ближайшего цикла или switch — break;
90 Вызывает ASTOp::Assert()
```

<a id="sym-531862"></a>

## UE::Mutable::Private::ASTOpSwitch::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSwitch.cpp, строка 94 · function

```
uint32 UE::Mutable::Private::ASTOpSwitch::Hash() const
```

AST · строки 94–105

```
96 Объявляет — uint32 Result = GetTypeHash(GetOpType());
98 Перебор — for (const FCase& Case : Cases)
100   Записывает в Result значение HashCombineFast(Result, GetTypeHash(Case.Condition))
101   Записывает в Result значение HashCombineFast(Result, GetTypeHash(Case.Branch))
104 Возвращает Result
```

<a id="sym-531863"></a>

## UE::Mutable::Private::ASTOpSwitch::GetFirstValidValue

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSwitch.cpp, строка 108 · function

```
UE::Mutable::Private::Ptr<ASTOp> UE::Mutable::Private::ASTOpSwitch::GetFirstValidValue()
```

AST · строки 108–119

```
110 Перебор — for (const FCase& Case : Cases)
112   Если (Case.Branch)
114     Возвращает Case.Branch.child()
118 Возвращает nullptr
```

<a id="sym-531864"></a>

## UE::Mutable::Private::ASTOpSwitch::IsCompatibleWith

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSwitch.cpp, строка 122 · function

```
bool UE::Mutable::Private::ASTOpSwitch::IsCompatibleWith(const ASTOpSwitch * Other) const
```

AST · строки 122–158

```
124 Если (!Other)
126   Возвращает false
129 Если (Variable.child() != Other->Variable.child())
131   Возвращает false
134 Если (Cases.Num() != Other->Cases.Num())
136   Возвращает false
139 Перебор — for (const FCase& Case : Cases)
141   Объявляет — bool bFound = false;
142   Перебор — for (const FCase& OtherCase : Other->Cases)
144     Если (Case.Condition == OtherCase.Condition)
146       Записывает в bFound значение true
147       Выходит из ближайшего цикла или switch — break;
151   Если (!bFound)
153     Возвращает false
157 Возвращает true
```

<a id="sym-531865"></a>

## UE::Mutable::Private::ASTOpSwitch::FindBranch

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSwitch.cpp, строка 161 · function

```
UE::Mutable::Private::Ptr<ASTOp> UE::Mutable::Private::ASTOpSwitch::FindBranch(int32 Condition) const
```

AST · строки 161–172

```
163 Перебор — for (const FCase& Case : Cases)
165   Если (Case.Condition == Condition)
167     Возвращает Case.Branch.child()
171 Возвращает Default.child()
```

<a id="sym-531866"></a>

## UE::Mutable::Private::ASTOpSwitch::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSwitch.cpp, строка 175 · function

```
void UE::Mutable::Private::ASTOpSwitch::ForEachChild(const TFunctionRef<void (ASTChild &)> Func)
```

AST · строки 175–184

```
177 Вызывает Func(Variable)
178 Вызывает Func(Default)
180 Перебор — for (FCase& Case : Cases)
182   Вызывает Func(Case.Branch)
```

<a id="sym-531867"></a>

## UE::Mutable::Private::ASTOpSwitch::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSwitch.cpp, строка 187 · function

```
void UE::Mutable::Private::ASTOpSwitch::Link(FProgram & Program,FLinkerOptions *)
```

AST · строки 187–275

```
190 Если (!LinkedAddress)
192   Операция — ++Program.NumOps
193   Записывает в LinkedAddress значение MakeProgramAddress(GetOpType(), Program.ByteCode.Num())
195   Вызывает AppendCode(Program.ByteCode, Type)
197   Объявляет — FOperation::ADDRESS VarAddress = Variable ? Variable->LinkedAddress : 0;
198   Объявляет — FOperation::ADDRESS DefAddress = Default ? Default->LinkedAddress : 0;
200   Вызывает AppendCode(Program.ByteCode, VarAddress)
201   Вызывает AppendCode(Program.ByteCode, DefAddress)
203   Объявляет — const int32 CaseCount = Cases.Num();
204   Объявляет — int32 CasesInRange = 0;
205   Цикл — for (int32 CaseIndex = 0; CaseIndex < CaseCount; ++CaseIndex)
207     Цикл — for (; CaseIndex < CaseCount; ++CaseIndex)
209       Объявляет — int32 CandidateCaseIndex = CaseIndex + 1;
211       Если (Cases.IsValidIndex(CandidateCaseIndex) && Cases[CandidateCaseIndex].Branch == Cases[CandidateCaseIndex - 1].Branch && Cases[CandidateCaseIndex].Condition == Cases[CandidateCaseIndex - 1].Condition + 1)
215         Операция — ++CasesInRange
217       Иначе
219         Выходит из ближайшего цикла или switch — break;
224   Объявляет — bool bUseRanges = CasesInRange >= CaseCount / 2;
226   Если (!bUseRanges)
228     Объявляет — FOperation::FSwitchCaseDescriptor CaseDesc;
229     Записывает в CaseDesc.Count значение Cases.Num()
230     Записывает в CaseDesc.bUseRanges значение false
231     Вызывает AppendCode(Program.ByteCode, CaseDesc)
233     Перебор — for (const FCase& Case : Cases)
235       Объявляет — FOperation::ADDRESS CaseBranchAddress = Case.Branch ? Case.Branch->LinkedAddress : 0;
236       Вызывает AppendCode(Program.ByteCode, Case.Condition)
237       Вызывает AppendCode(Program.ByteCode, CaseBranchAddress)
240   Иначе
242     Объявляет — FOperation::FSwitchCaseDescriptor CaseDesc;
243     Записывает в CaseDesc.Count значение Cases.Num() - CasesInRange
244     Записывает в CaseDesc.bUseRanges значение true
246     Вызывает AppendCode(Program.ByteCode, CaseDesc)
248     Цикл — for (int32 CaseIndex = 0; CaseIndex < CaseCount; ++CaseIndex)
250       Объявляет — int32 RangeStart = CaseIndex;
251       Объявляет — uint32 RangeSize = 1;
252       Цикл — for (; CaseIndex < CaseCount; ++CaseIndex)
254         Объявляет — int32 CandidateCaseIndex = CaseIndex + 1;
255         Если (Cases.IsValidIndex(CandidateCaseIndex) && Cases[CandidateCaseIndex].Branch == Cases[CandidateCaseIndex - 1].Branch && Cases[CandidateCaseIndex].Condition == Cases[CandidateCaseIndex - 1].Condition + 1)
259           Операция — ++RangeSize
261         Иначе
263           Выходит из ближайшего цикла или switch — break;
267       Объявляет — const FCase& FirstCase = Cases[RangeStart];
268       Объявляет — FOperation::ADDRESS CaseBranchAddress = FirstCase.Branch ? FirstCase.Branch->LinkedAddress : 0;
269       Вызывает AppendCode(Program.ByteCode, FirstCase.Condition)
270       Вызывает AppendCode(Program.ByteCode, RangeSize)
271       Вызывает AppendCode(Program.ByteCode, CaseBranchAddress)
```

<a id="sym-531868"></a>

## UE::Mutable::Private::ASTOpSwitch::GetImageDesc

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSwitch.cpp, строка 278 · function

```
FImageDesc UE::Mutable::Private::ASTOpSwitch::GetImageDesc(bool bReturnBestOption,class FGetImageDescContext * Context) const
```

AST · строки 278–379

```
280 Объявляет — FImageDesc Result;
283 Объявляет — FGetImageDescContext LocalContext;
284 Если (!Context)
286   Записывает в Context значение &LocalContext
288 Иначе
291   Объявляет — FImageDesc* PtrValue = Context->m_results.Find(this);
292   Если (PtrValue)
294     Возвращает *PtrValue
304 Объявляет — FImageDesc Candidate;
306 Объявляет — bool bSameSize = true;
307 Объявляет — bool bSameFormat = true;
308 Объявляет — bool bSameLods = true;
309 Объявляет — bool bFirst = true;
310 Объявляет — bool bIsFormatFromImageParameter = false;
312 Если (Default)
314   Объявляет — FImageDesc ChildDesc = Default->GetImageDesc(bReturnBestOption, Context);
315   Записывает в Candidate значение ChildDesc
316   Записывает в bFirst значение false
317   Записывает в bIsFormatFromImageParameter значение Context->bIsFormatFromImageParameter
320 Цикл — for (int32 CaseIndex = 0; CaseIndex < Cases.Num(); ++CaseIndex)
322   Если (Cases[CaseIndex].Branch)
324     Объявляет — FImageDesc ChildDesc = Cases[CaseIndex].Branch->GetImageDesc(bReturnBestOption, Context);
325     Записывает в bIsFormatFromImageParameter значение bIsFormatFromImageParameter || Context->bIsFormatFromImageParameter
327     Если (bFirst)
329       Записывает в Candidate значение ChildDesc
330       Записывает в bFirst значение false
332     Иначе
334       Записывает в bSameSize значение bSameSize && (Candidate.m_size == ChildDesc.m_size)
335       Записывает в bSameFormat значение bSameFormat && (Candidate.m_format == ChildDesc.m_format)
336       Записывает в bSameFormat значение bSameFormat && (Candidate.FormatIfAlpha == ChildDesc.FormatIfAlpha)
337       Записывает в bSameLods значение bSameLods && (Candidate.m_lods == ChildDesc.m_lods)
339       Если (bReturnBestOption)
341         Записывает в Candidate.m_format значение GetMostGenericFormat(Candidate.m_format, ChildDesc.m_format)
342         Записывает в Candidate.FormatIfAlpha значение GetMostGenericFormat(Candidate.FormatIfAlpha, ChildDesc.FormatIfAlpha)
345         Записывает в Candidate.m_size[0] значение FMath::Max(Candidate.m_size[0], ChildDesc.m_size[0])
346         Записывает в Candidate.m_size[1] значение FMath::Max(Candidate.m_size[1], ChildDesc.m_size[1])
352 Записывает в Result значение Candidate
356 Если (!bSameFormat && !bReturnBestOption)
358   Записывает в Result.m_format значение EImageFormat::None
359   Записывает в Result.FormatIfAlpha значение EImageFormat::None
362 Если (!bSameSize && !bReturnBestOption)
364   Записывает в Result.m_size значение FImageSize(0, 0)
367 Если (!bSameLods && !bReturnBestOption)
369   Записывает в Result.m_lods значение 0
373 Записывает в Context->bIsFormatFromImageParameter значение bIsFormatFromImageParameter
376 Вызывает Context->m_results.Add(this, Result)
378 Возвращает Result
```

<a id="sym-531869"></a>

## UE::Mutable::Private::ASTOpSwitch::GetBlockLayoutSize

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSwitch.cpp, строка 382 · function

```
void UE::Mutable::Private::ASTOpSwitch::GetBlockLayoutSize(uint64 BlockId,int32 * pBlockX,int32 * pBlockY,FBlockLayoutSizeCache * cache)
```

AST · строки 382–410

```
384 Выбор ветви — switch (Type)
386   Ветка EOpType::LA_SWITCH
388     Объявляет — Ptr<ASTOp> child = GetFirstValidValue();
389     Если (!child)
391       Записывает в child значение Default.child()
394     Если (child)
396       Вызывает child->GetBlockLayoutSizeCached(BlockId, pBlockX, pBlockY, cache)
398     Иначе
400       Записывает в *pBlockX значение 0
401       Записывает в *pBlockY значение 0
403     Выходит из ближайшего цикла или switch — break;
406   Ветка default
407     Вызывает check(false)
408     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-531870"></a>

## UE::Mutable::Private::ASTOpSwitch::GetLayoutBlockSize

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSwitch.cpp, строка 413 · function

```
void UE::Mutable::Private::ASTOpSwitch::GetLayoutBlockSize(int32 * pBlockX,int32 * pBlockY)
```

AST · строки 413–439

```
415 Выбор ветви — switch (Type)
417   Ветка EOpType::IM_SWITCH
419     Объявляет — Ptr<ASTOp> child = GetFirstValidValue();
420     Если (!child)
422       Записывает в child значение Default.child()
425     Если (child)
427       Вызывает child->GetLayoutBlockSize(pBlockX, pBlockY)
429     Иначе
431       Вызывает checkf(false, TEXT("Image switch had no options."))
433     Выходит из ближайшего цикла или switch — break;
436   Ветка default
437     Вызывает checkf(false, TEXT("Instruction not supported"))
```

<a id="sym-531871"></a>

## UE::Mutable::Private::ASTOpSwitch::GetNonBlackRect

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSwitch.cpp, строка 442 · function

```
bool UE::Mutable::Private::ASTOpSwitch::GetNonBlackRect(FImageRect & maskUsage) const
```

AST · строки 442–490

```
444 Если (Type == EOpType::IM_SWITCH)
446   Объявляет — FImageRect local;
447   Объявляет — bool localValid = false;
448   Если (Default)
450     Записывает в localValid значение Default->GetNonBlackRect(local)
451     Если (!localValid)
453       Возвращает false
457   Перебор — for (const FCase& c : Cases)
459     Если (c.Branch)
461       Объявляет — FImageRect branchRect;
462       Объявляет — bool validBranch = c.Branch->GetNonBlackRect(branchRect);
463       Если (validBranch)
465         Если (localValid)
467           Вызывает local.Bound(branchRect)
469         Иначе
471           Записывает в local значение branchRect
472           Записывает в localValid значение true
475       Иначе
477         Возвращает false
482   Если (localValid)
484     Записывает в maskUsage значение local
485     Возвращает true
489 Возвращает false
```

<a id="sym-531872"></a>

## UE::Mutable::Private::ASTOpSwitch::IsImagePlainConstant

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSwitch.cpp, строка 493 · function

```
bool UE::Mutable::Private::ASTOpSwitch::IsImagePlainConstant(FVector4f &) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 493–498

```
497 Возвращает false
```

<a id="sym-531873"></a>

## UE::Mutable::Private::ASTOpSwitch::OptimiseSemantic

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSwitch.cpp, строка 501 · function

```
UE::Mutable::Private::Ptr<ASTOp> UE::Mutable::Private::ASTOpSwitch::OptimiseSemantic(const FModelOptimizationOptions &,int32 Pass) const
```

AST · строки 501–610

```
504 Если (Variable->GetOpType() == EOpType::NU_CONSTANT)
506   Объявляет — Ptr<ASTOp> Branch = Default.child();
508   Объявляет — const ASTOpConstantInt* typedCondition = static_cast<const ASTOpConstantInt*>(Variable.child().get());
509   Цикл — for (int32 o = 0; o < Cases.Num(); ++o)
511     Если (Cases[o].Branch && typedCondition->Value == (int32)Cases[o].Condition)
514       Записывает в Branch значение Cases[o].Branch.child()
515       Выходит из ближайшего цикла или switch — break;
519   Возвращает Branch
522 Иначе
522   Если (Variable->GetOpType() == EOpType::NU_PARAMETER)
525     Объявляет — const ASTOpParameter* ParamOp = static_cast<const ASTOpParameter*>(Variable.child().get());
526     Вызывает check(ParamOp)
527     Если (ParamOp->Parameter.PossibleValues.IsEmpty())
529       Возвращает nullptr
532     Объявляет — bool bFirstValue = true;
533     Объявляет — bool bAllSame = true;
534     Объявляет — Ptr<ASTOp> SameBranch = nullptr;
535     Перебор — for (const FParameterDesc::FIntValueDesc& Value : ParamOp->Parameter.PossibleValues)
538       Объявляет — Ptr<ASTOp> Branch = Default.child();
539       Перебор — for (const FCase& Case : Cases)
541         Если (Case.Condition == Value.Value)
543           Записывает в Branch значение Case.Branch.child()
544           Выходит из ближайшего цикла или switch — break;
548       Если (bFirstValue)
550         Записывает в bFirstValue значение false
551         Записывает в SameBranch значение Branch
553       Иначе
555         Если (SameBranch != Branch)
557           Записывает в bAllSame значение false
558           Записывает в SameBranch значение nullptr
559           Выходит из ближайшего цикла или switch — break;
564     Если (bAllSame)
566       Возвращает SameBranch
572 Объявляет — Ptr<ASTOpSwitch> NewSwitch = nullptr;
574 Цикл — for (int32 CaseIndex = 0; CaseIndex < Cases.Num(); ++CaseIndex)
576   Объявляет — const FCase& Case = Cases[CaseIndex];
578   Если (!Case.Branch || !Case.Branch->IsConditional())
580     Переходит к следующей итерации — continue;
583   Объявляет — ASTOpConditional* Conditional = static_cast<ASTOpConditional*>(Case.Branch.child().get());
584   Если (!Conditional->condition || Conditional->condition->GetOpType() != EOpType::BO_EQUAL_INT_CONST)
586     Переходит к следующей итерации — continue;
589   Объявляет — ASTOpBoolEqualIntConst* Condition = static_cast<ASTOpBoolEqualIntConst*>(Conditional->condition.child().get());
590   Если (Condition->Value != Variable)
592     Переходит к следующей итерации — continue;
595   Если (!NewSwitch)
597     Записывает в NewSwitch значение UE::Mutable::Private::Clone<ASTOpSwitch>(this)
600   Записывает в NewSwitch->Cases[CaseIndex].Branch значение Conditional->yes.child()
603 Если (NewSwitch)
605   Возвращает NewSwitch
609 Возвращает nullptr
```

<a id="sym-531874"></a>

## UE::Mutable::Private::ASTOpSwitch::OptimiseSink

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSwitch.cpp, строка 613 · function

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpSwitch::OptimiseSink(const FModelOptimizationOptions &,FOptimizeSinkContext &) const
```

AST · строки 613–757

```
615 Объявляет — Ptr<ASTOp> NewOp;
618 Объявляет — EOpType BranchOpType = EOpType::NONE;
619 Объявляет — bool bSameOpTypeOrNull = true;
621 Если (Default)
623   Записывает в BranchOpType значение Default->GetOpType()
626 Перебор — for (const FCase& Case : Cases)
628   Если (!Case.Branch)
630     Переходит к следующей итерации — continue;
633   Если (BranchOpType==EOpType::NONE)
635     Записывает в BranchOpType значение Case.Branch->GetOpType()
637   Иначе
637     Если (Case.Branch->GetOpType() != BranchOpType)
639       Записывает в bSameOpTypeOrNull значение false
640       Выходит из ближайшего цикла или switch — break;
644 Если (bSameOpTypeOrNull)
646   Выбор ветви — switch (BranchOpType)
648     Ветка EOpType::ME_ADDMETADATA
651       Объявляет — bool bAllMetadataIsTheSame = true;
652       Объявляет — TArray<FName> GameplayTags;
653       Объявляет — TArray<PASSTHROUGH_ID> AssetUserDataIds;
654       Объявляет — TArray<TPair<FName, PASSTHROUGH_ID>> AnimationSlots;
655       Объявляет — PASSTHROUGH_ID SkeletonId = PASSTHROUGH_ID_INVALID;
656       Объявляет — int16 BonePosePriority = 0;
657       Объявляет — PASSTHROUGH_ID PhysicsAssetId = PASSTHROUGH_ID_INVALID;
658       Объявляет — TArray<uint32> AdditionalPhysicsAssetIds;
660       Если (Default)
662         Вызывает check(Default->GetOpType() == EOpType::ME_ADDMETADATA)
663         Объявляет — const ASTOpMeshAddMetadata* Typed = static_cast<const ASTOpMeshAddMetadata*>(Default.child().get());
664         Записывает в GameplayTags значение Typed->GameplayTags
665         Записывает в AssetUserDataIds значение Typed->AssetUserDataIds
666         Записывает в AnimationSlots значение Typed->AnimationSlots
667         Записывает в SkeletonId значение Typed->SkeletonId
668         Записывает в BonePosePriority значение Typed->BonePosePriority
669         Записывает в PhysicsAssetId значение Typed->PhysicsAssetId
670         Записывает в AdditionalPhysicsAssetIds значение Typed->AdditionalPhysicsAssetIds
673       Перебор — for (const FCase& Case : Cases)
675         Если (!Case.Branch)
677           Переходит к следующей итерации — continue;
680         Вызывает check(Case.Branch->GetOpType() == EOpType::ME_ADDMETADATA)
681         Объявляет — const ASTOpMeshAddMetadata* Typed = static_cast<const ASTOpMeshAddMetadata*>(Case.Branch.child().get());
682         Если (GameplayTags.IsEmpty() && AssetUserDataIds.IsEmpty() && SkeletonId == PASSTHROUGH_ID_INVALID && PhysicsAssetId == PASSTHROUGH_ID_INVALID && AdditionalPhysicsAssetIds.IsEmpty())
684           Записывает в GameplayTags значение Typed->GameplayTags
685           Записывает в AssetUserDataIds значение Typed->AssetUserDataIds
686           Записывает в AnimationSlots значение Typed->AnimationSlots
687           Записывает в SkeletonId значение Typed->SkeletonId
688           Записывает в BonePosePriority значение Typed->BonePosePriority
689           Записывает в PhysicsAssetId значение Typed->PhysicsAssetId
690           Записывает в AdditionalPhysicsAssetIds значение Typed->AdditionalPhysicsAssetIds
692         Иначе
692           Если ( Typed->GameplayTags != GameplayTags || Typed->AssetUserDataIds != AssetUserDataIds || Typed->AnimationSlots != AnimationSlots || Typed->SkeletonId != SkeletonId || Typed->BonePosePriority != BonePosePriority || Typed->PhysicsAssetId != PhysicsAssetId || Typed->AdditionalPhysicsAssetIds != AdditionalPhysicsAssetIds)
701             Записывает в bAllMetadataIsTheSame значение false
702             Выходит из ближайшего цикла или switch — break;
706       Если (bAllMetadataIsTheSame)
708         Объявляет — Ptr<ASTOpMeshAddMetadata> New = new ASTOpMeshAddMetadata();
709         Записывает в New->GameplayTags значение GameplayTags
710         Записывает в New->AssetUserDataIds значение AssetUserDataIds
711         Записывает в New->AnimationSlots значение AnimationSlots
712         Записывает в New->SkeletonId значение SkeletonId
713         Записывает в New->BonePosePriority значение BonePosePriority
714         Записывает в New->PhysicsAssetId значение PhysicsAssetId
715         Записывает в New->AdditionalPhysicsAssetIds значение AdditionalPhysicsAssetIds
718         Объявляет — Ptr<ASTOpSwitch> NewSwitch = UE::Mutable::Private::Clone<ASTOpSwitch>(this);
721         Если (Default)
723           Вызывает check(Default->GetOpType() == EOpType::ME_ADDMETADATA)
724           Объявляет — const ASTOpMeshAddMetadata* Typed = static_cast<const ASTOpMeshAddMetadata*>(Default.child().get());
725           Записывает в NewSwitch->Default значение Typed->Source.child()
728         Цикл — for (int32 CaseIndex = 0; CaseIndex < Cases.Num(); ++CaseIndex)
730           Объявляет — const FCase& SourceCase = Cases[CaseIndex];
731           Если (!SourceCase.Branch)
733             Переходит к следующей итерации — continue;
736           Объявляет — FCase& NewCase = NewSwitch->Cases[CaseIndex];
738           Вызывает check(SourceCase.Branch->GetOpType() == EOpType::ME_ADDMETADATA)
739           Объявляет — const ASTOpMeshAddMetadata* Typed = static_cast<const ASTOpMeshAddMetadata*>(SourceCase.Branch.child().get());
740           Записывает в NewCase.Branch значение Typed->Source.child()
743         Записывает в New->Source значение NewSwitch
746         Записывает в NewOp значение New
748       Выходит из ближайшего цикла или switch — break;
751     Ветка default
752       Выходит из ближайшего цикла или switch — break;
756 Возвращает NewOp
```

<a id="sym-531875"></a>

## UE::Mutable::Private::ASTOpSwitch::GetImageSizeExpression

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSwitch.cpp, строка 760 · function

```
UE::Mutable::Private::Ptr<ImageSizeExpression> UE::Mutable::Private::ASTOpSwitch::GetImageSizeExpression() const
```

AST · строки 760–786

```
762 Объявляет — Ptr<ImageSizeExpression> pRes = new ImageSizeExpression;
764 Объявляет — bool first = true;
765 Перебор — for (const FCase& c : Cases)
767   Если (c.Branch)
769     Если (first)
771       Записывает в pRes значение c.Branch->GetImageSizeExpression()
773     Иначе
775       Объявляет — Ptr<ImageSizeExpression> pOther = c.Branch->GetImageSizeExpression();
776       Если (!(*pOther == *pRes))
778         Записывает в pRes->type значение ImageSizeExpression::ISET_UNKNOWN
779         Выходит из ближайшего цикла или switch — break;
785 Возвращает pRes
```

<a id="sym-531876"></a>

## UE::Mutable::Private::ASTOpSwitch::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSwitch.cpp, строка 789 · function

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpSwitch::GetSourceDataDescriptor(FGetSourceDataDescriptorContext * Context) const
```

AST · строки 789–820

```
792 Объявляет — TUniquePtr<FGetSourceDataDescriptorContext> LocalContext;
793 Если (!Context)
795   Вызывает LocalContext.Reset(new FGetSourceDataDescriptorContext)
796   Записывает в Context значение LocalContext.Get()
799 Объявляет — FSourceDataDescriptor* Found = Context->Cache.Find(this);
800 Если (Found)
802   Возвращает *Found
806 Объявляет — FSourceDataDescriptor Result;
808 Перебор — for (const FCase& Case : Cases)
810   Если (Case.Branch)
812     Объявляет — FSourceDataDescriptor SourceDesc = Case.Branch->GetSourceDataDescriptor(Context);
813     Вызывает Result.CombineWith(SourceDesc)
817 Вызывает Context->Cache.Add(this, Result)
819 Возвращает Result
```

<a id="sym-531877"></a>

## UE::Mutable::Private::ASTOpSwitch::FCase::FCase

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSwitch.h, строка 38 · function

```
UE::Mutable::Private::ASTOpSwitch::FCase::FCase(FInvalidTag)
```

AST · строки 38–38

```
38 Инициализирует — : Branch(ASTChild::FInvalidTag())
38 Пустое тело функции.
```

<a id="sym-531878"></a>

## UE::Mutable::Private::ASTOpSwitch::FCase::FCase

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSwitch.h, строка 40 · function

```
UE::Mutable::Private::ASTOpSwitch::FCase::FCase(int32 cond,Ptr<ASTOp> parent,Ptr<ASTOp> b)
```

AST · строки 40–44

```
41 Инициализирует — : Condition(cond) , Branch(parent.get(), b)
43 Пустое тело функции.
```

<a id="sym-531879"></a>

## UE::Mutable::Private::ASTOpSwitch::FCase::operator ==

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSwitch.h, строка 49 · prototype

```
bool UE::Mutable::Private::ASTOpSwitch::FCase::operator ==(const FCase & other) const
```

Явное объявление · строки 49–49

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-531880"></a>

## UE::Mutable::Private::ASTOpSwitch::ASTOpSwitch

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSwitch.h, строка 56 · prototype

```
UE::Mutable::Private::ASTOpSwitch::ASTOpSwitch()
```

[Разбор связанной реализации](symbols-0532.md#sym-531857)

<a id="sym-531881"></a>

## UE::Mutable::Private::ASTOpSwitch::ASTOpSwitch

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSwitch.h, строка 57 · prototype

```
UE::Mutable::Private::ASTOpSwitch::ASTOpSwitch(const ASTOpSwitch &)
```

Явное объявление · строки 57–57

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-531882"></a>

## UE::Mutable::Private::ASTOpSwitch::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSwitch.h, строка 61 · function

```
EOpType UE::Mutable::Private::ASTOpSwitch::GetOpType() const
```

AST · строки 61–61

```
61 Возвращает Type
```

<a id="sym-531883"></a>

## UE::Mutable::Private::ASTOpSwitch::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSwitch.h, строка 62 · prototype

```
uint32 UE::Mutable::Private::ASTOpSwitch::Hash() const
```

[Разбор связанной реализации](symbols-0532.md#sym-531862)

<a id="sym-531884"></a>

## UE::Mutable::Private::ASTOpSwitch::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSwitch.h, строка 63 · prototype

```
void UE::Mutable::Private::ASTOpSwitch::ForEachChild(const TFunctionRef<void (ASTChild &)> f)
```

[Разбор связанной реализации](symbols-0532.md#sym-531866)

<a id="sym-531885"></a>

## UE::Mutable::Private::ASTOpSwitch::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSwitch.h, строка 64 · prototype

```
bool UE::Mutable::Private::ASTOpSwitch::IsEqual(const ASTOp & otherUntyped) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531859)

<a id="sym-531886"></a>

## UE::Mutable::Private::ASTOpSwitch::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSwitch.h, строка 65 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpSwitch::Clone(MapChildFuncRef mapChild) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531860)

<a id="sym-531887"></a>

## UE::Mutable::Private::ASTOpSwitch::Assert

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSwitch.h, строка 66 · prototype

```
void UE::Mutable::Private::ASTOpSwitch::Assert()
```

[Разбор связанной реализации](symbols-0532.md#sym-531861)

<a id="sym-531888"></a>

## UE::Mutable::Private::ASTOpSwitch::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSwitch.h, строка 67 · prototype

```
void UE::Mutable::Private::ASTOpSwitch::Link(FProgram & program,FLinkerOptions * Options)
```

[Разбор связанной реализации](symbols-0532.md#sym-531867)

<a id="sym-531889"></a>

## UE::Mutable::Private::ASTOpSwitch::GetImageDesc

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSwitch.h, строка 68 · prototype

```
FImageDesc UE::Mutable::Private::ASTOpSwitch::GetImageDesc(bool returnBestOption,class FGetImageDescContext * context) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531868)

<a id="sym-531890"></a>

## UE::Mutable::Private::ASTOpSwitch::GetBlockLayoutSize

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSwitch.h, строка 69 · prototype

```
void UE::Mutable::Private::ASTOpSwitch::GetBlockLayoutSize(uint64 BlockId,int32 * pBlockX,int32 * pBlockY,FBlockLayoutSizeCache * cache)
```

[Разбор связанной реализации](symbols-0532.md#sym-531869)

<a id="sym-531891"></a>

## UE::Mutable::Private::ASTOpSwitch::GetLayoutBlockSize

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSwitch.h, строка 70 · prototype

```
void UE::Mutable::Private::ASTOpSwitch::GetLayoutBlockSize(int32 * pBlockX,int32 * pBlockY)
```

[Разбор связанной реализации](symbols-0532.md#sym-531870)

<a id="sym-531892"></a>

## UE::Mutable::Private::ASTOpSwitch::OptimiseSemantic

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSwitch.h, строка 71 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpSwitch::OptimiseSemantic(const FModelOptimizationOptions &,int32 Pass) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531873)

<a id="sym-531893"></a>

## UE::Mutable::Private::ASTOpSwitch::OptimiseSink

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSwitch.h, строка 72 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpSwitch::OptimiseSink(const FModelOptimizationOptions &,FOptimizeSinkContext &) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531874)

<a id="sym-531894"></a>

## UE::Mutable::Private::ASTOpSwitch::GetNonBlackRect

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSwitch.h, строка 73 · prototype

```
bool UE::Mutable::Private::ASTOpSwitch::GetNonBlackRect(FImageRect & maskUsage) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531871)

<a id="sym-531895"></a>

## UE::Mutable::Private::ASTOpSwitch::IsImagePlainConstant

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSwitch.h, строка 74 · prototype

```
bool UE::Mutable::Private::ASTOpSwitch::IsImagePlainConstant(FVector4f & color) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531872)

<a id="sym-531896"></a>

## UE::Mutable::Private::ASTOpSwitch::GetImageSizeExpression

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSwitch.h, строка 75 · prototype

```
Ptr<ImageSizeExpression> UE::Mutable::Private::ASTOpSwitch::GetImageSizeExpression() const
```

[Разбор связанной реализации](symbols-0532.md#sym-531875)

<a id="sym-531897"></a>

## UE::Mutable::Private::ASTOpSwitch::IsSwitch

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSwitch.h, строка 76 · function

```
bool UE::Mutable::Private::ASTOpSwitch::IsSwitch() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 76–76

```
76 Возвращает true
```

<a id="sym-531898"></a>

## UE::Mutable::Private::ASTOpSwitch::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSwitch.h, строка 77 · prototype

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpSwitch::GetSourceDataDescriptor(FGetSourceDataDescriptorContext *) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531876)

<a id="sym-531899"></a>

## UE::Mutable::Private::ASTOpSwitch::GetFirstValidValue

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSwitch.h, строка 82 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpSwitch::GetFirstValidValue()
```

[Разбор связанной реализации](symbols-0532.md#sym-531863)

Комментарий исходника

```
!
```

<a id="sym-531900"></a>

## UE::Mutable::Private::ASTOpSwitch::IsCompatibleWith

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSwitch.h, строка 86 · prototype

```
bool UE::Mutable::Private::ASTOpSwitch::IsCompatibleWith(const ASTOpSwitch * other) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531864)

Комментарий исходника

```
! Return true if the two switches have the same condition, amd case value (but not
! necessarily branches) or operation type.
```

<a id="sym-531901"></a>

## UE::Mutable::Private::ASTOpSwitch::FindBranch

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpSwitch.h, строка 89 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpSwitch::FindBranch(int32 condition) const
```

[Разбор связанной реализации](symbols-0532.md#sym-531865)

Комментарий исходника

```
!
```

<a id="sym-531902"></a>

## UE::Mutable::Private::CodeGenerator::CodeGenerator

Plugins/Mutable/Source/MutableTools/Private/MuT/CodeGenerator.cpp, строка 91 · function

```
UE::Mutable::Private::CodeGenerator::CodeGenerator(CompilerOptions::Private * Options,TFunction<void ()> & InWaitCallback)
```

AST · строки 91–100

```
92 Инициализирует — : WaitCallback(InWaitCallback), LocalPipe(TEXT("CodeGeneratorPipe")), GenerateMeshConstantPipe(TEXT("GenerateMeshConstantPipe"))
96 Записывает в CompilerOptions значение Options
99 Записывает в ErrorLog значение MakeShared<FErrorLog>()
```

<a id="sym-531903"></a>

## UE::Mutable::Private::CodeGenerator::~CodeGenerator

Plugins/Mutable/Source/MutableTools/Private/MuT/CodeGenerator.cpp, строка 103 · function

```
UE::Mutable::Private::CodeGenerator::~CodeGenerator()
```

AST · строки 103–116

```
105 Если (LocalPipe.HasWork())
107   Объявляет — const FString LocalPipeWithWorkLog = FString::Printf(TEXT("The '%s' pipe still has work to do on CodeGenerator destruction."), LocalPipe.GetDebugName());
108   Вызывает ErrorLog->Add(LocalPipeWithWorkLog, ELMT_ERROR, nullptr)
111 Если (GenerateMeshConstantPipe.HasWork())
113   Объявляет — const FString MeshConstantGenerationPipeWithWorkLog = FString::Printf(TEXT("The '%s' pipe still has work to do on CodeGenerator destruction."), GenerateMeshConstantPipe.GetDebugName());
114   Вызывает ErrorLog->Add(MeshConstantGenerationPipeWithWorkLog, ELMT_ERROR, nullptr)
```

<a id="sym-531904"></a>

## UE::Mutable::Private::CodeGenerator::GenerateRoot

Plugins/Mutable/Source/MutableTools/Private/MuT/CodeGenerator.cpp, строка 119 · function

```
void UE::Mutable::Private::CodeGenerator::GenerateRoot(const Ptr<const Node> InNode)
```

AST · строки 119–159

```
121 Вызывает MUTABLE_CPUPROFILER_SCOPE(Generate)
124 Вызывает FirstPass.Generate(ErrorLog, InNode.get(), CompilerOptions->bIgnoreStates, this)
127 Объявляет — SecondPassGenerator SecondPass(&FirstPass, CompilerOptions);
128 Объявляет — bool bSuccess = SecondPass.Generate(ErrorLog, InNode.get());
129 Если (!bSuccess)
131   Завершает вызов без значения
136 Вызывает MUTABLE_CPUPROFILER_SCOPE(MainPass)
138 Объявляет — int32 CurrentStateIndex = 0;
139 Перебор — for (const FObjectState& State : FirstPass.States)
141   Вызывает MUTABLE_CPUPROFILER_SCOPE(MainPassState)
143   Объявляет — FGenericGenerationOptions Options;
144   Записывает в Options.State значение CurrentStateIndex
146   Объявляет — FGenericGenerationResult Result;
147   Вызывает GenerateGeneric(Options, Result, InNode.get())
149   Объявляет — Ptr<ASTOp> StateRoot = Result.Op;
151   Объявляет — Ptr<ASTOpEntry> EntryOp = new ASTOpEntry();
152   Записывает в EntryOp->A значение StateRoot
154   Вызывает States.Emplace(State, EntryOp)
156   Операция — ++CurrentStateIndex
```

<a id="sym-531905"></a>

## UE::Mutable::Private::CodeGenerator::WaitTask

Plugins/Mutable/Source/MutableTools/Private/MuT/CodeGenerator.cpp, строка 164 · function

```
void UE::Mutable::Private::CodeGenerator::WaitTask(Tasks::FTask Task)
```

AST · строки 164–177

```
166 Если (IsInGameThread())
168   Цикл с условием — while (!Task.IsCompleted())
170     Вызывает WaitCallback()
173 Иначе
175   Вызывает Task.Wait()
```

<a id="sym-531906"></a>

## UE::Mutable::Private::CodeGenerator::GenerateGeneric

Plugins/Mutable/Source/MutableTools/Private/MuT/CodeGenerator.cpp, строка 180 · function

```
void UE::Mutable::Private::CodeGenerator::GenerateGeneric(const FGenericGenerationOptions & Options,FGenericGenerationResult & OutResult,const Ptr<const Node> InNode)
```

AST · строки 180–267

```
182 Если (!InNode)
184   Завершает вызов без значения
188 Если (InNode->GetType()->IsA(NodeObject::GetStaticType()))
190   Объявляет — const NodeObject* ObjectNode = static_cast<const NodeObject*>(InNode.get());
191   Объявляет — FObjectGenerationOptions ObjectOptions;
192   Записывает в ObjectOptions.ActiveTags значение Options.ActiveTags
193   Записывает в ObjectOptions.bIsImage значение Options.bIsImage
194   Записывает в ObjectOptions.State значение Options.State
195   Объявляет — FObjectGenerationResult ObjectResult;
196   Вызывает GenerateObject(ObjectOptions, ObjectResult, ObjectNode)
197   Записывает в OutResult.Op значение ObjectResult.Op
198   Завершает вызов без значения
201 Иначе
201   Если (InNode->GetType()->IsA(NodeScalar::GetStaticType()))
203     Объявляет — const NodeScalar* ScalarNode = static_cast<const NodeScalar*>(InNode.get());
204     Объявляет — FScalarGenerationResult ScalarResult;
205     Вызывает GenerateScalar(ScalarResult, Options, ScalarNode)
206     Записывает в OutResult.Op значение ScalarResult.op
207     Завершает вызов без значения
210   Иначе
210     Если (InNode->GetType()->IsA(NodeColor::GetStaticType()))
212       Объявляет — const NodeColor* ColorNode = static_cast<const NodeColor*>(InNode.get());
213       Объявляет — FColorGenerationResult Result;
214       Вызывает GenerateColor(Result, Options, ColorNode)
215       Записывает в OutResult.Op значение Result.op
216       Завершает вызов без значения
219     Иначе
219       Если (InNode->GetType()->IsA(NodeProjector::GetStaticType()))
221         Объявляет — const NodeProjector* projNode = static_cast<const NodeProjector*>(InNode.get());
222         Объявляет — FProjectorGenerationResult ProjResult;
223         Вызывает GenerateProjector(ProjResult, Options, projNode)
224         Записывает в OutResult.Op значение ProjResult.op
225         Завершает вызов без значения
228       Иначе
228         Если (InNode->GetType()->IsA(NodeSurfaceNew::GetStaticType()))
231           Вызывает check(false)
232           Завершает вызов без значения
235         Иначе
235           Если (InNode->GetType()->IsA(NodeSurfaceVariation::GetStaticType()))
238             Завершает вызов без значения
241           Иначе
241             Если (InNode->GetType()->IsA(NodeSurfaceSwitch::GetStaticType()))
244               Завершает вызов без значения
247             Иначе
247               Если (InNode->GetType()->IsA(NodeSurfaceModifier::GetStaticType()))
250                 Завершает вызов без значения
253               Иначе
253                 Если (InNode->GetType()->IsA(NodeComponent::GetStaticType()))
255                   Объявляет — const NodeComponent* ComponentNode = static_cast<const NodeComponent*>(InNode.get());
256                   Объявляет — FComponentGenerationOptions ComponentOptions(Options, nullptr);
257                   Вызывает GenerateComponent(ComponentOptions, OutResult, ComponentNode)
258                   Завершает вызов без значения
261                 Иначе
264                   Вызывает check(false)
```

<a id="sym-531907"></a>

## UE::Mutable::Private::CodeGenerator::GenerateObject

Plugins/Mutable/Source/MutableTools/Private/MuT/CodeGenerator.cpp, строка 270 · function

```
void UE::Mutable::Private::CodeGenerator::GenerateObject(const FObjectGenerationOptions & InOptions,FObjectGenerationResult & OutResult,const NodeObject * InUntypedNode)
```

AST · строки 270–306

```
272 Если (!InUntypedNode)
274   Записывает в OutResult значение {}
275   Завершает вызов без значения
279 Объявляет — FGeneratedObjectCacheKey Key;
280 Записывает в Key.Node значение InUntypedNode
281 Записывает в Key.Options значение InOptions
282 Объявляет — FGeneratedObjectsMap::ValueType* Found = GeneratedObjects.Find(Key);
283 Если (Found)
285   Записывает в OutResult значение *Found
286   Завершает вызов без значения
290 Объявляет — const FNodeType* Type = InUntypedNode->GetType();
291 Если (Type == NodeObjectNew::GetStaticType())
293   Вызывает GenerateObject_New(InOptions, OutResult, static_cast<const NodeObjectNew*>(InUntypedNode))
295 Иначе
295   Если (Type == NodeObjectGroup::GetStaticType())
297     Вызывает GenerateObject_Group(InOptions, OutResult, static_cast<const NodeObjectGroup*>(InUntypedNode))
299   Иначе
301     Вызывает check(false)
305 Вызывает GeneratedObjects.Add(Key, OutResult)
```

<a id="sym-531908"></a>

## UE::Mutable::Private::CodeGenerator::GenerateRange

Plugins/Mutable/Source/MutableTools/Private/MuT/CodeGenerator.cpp, строка 309 · function

```
void UE::Mutable::Private::CodeGenerator::GenerateRange(FRangeGenerationResult & Result,const FGenericGenerationOptions & Options,Ptr<const NodeRange> Untyped)
```

AST · строки 309–354

```
311 Если (!Untyped)
313   Записывает в Result значение FRangeGenerationResult()
314   Завершает вызов без значения
318 Объявляет — FGeneratedCacheKey Key;
319 Записывает в Key.Node значение Untyped
320 Записывает в Key.Options значение Options
323 Объявляет — UE::TUniqueLock Lock(GeneratedRanges.Mutex);
324 Объявляет — FGeneratedRangeMap::ValueType* Found = GeneratedRanges.Map.Find(Key);
325 Если (Found)
327   Записывает в Result значение *Found
328   Завершает вызов без значения
333 Если (Untyped->GetType()==NodeRangeFromScalar::GetStaticType())
335   Объявляет — const NodeRangeFromScalar* FromScalar = static_cast<const NodeRangeFromScalar*>(Untyped.get());
337   Записывает в Result значение FRangeGenerationResult()
338   Записывает в Result.rangeName значение FromScalar->Name
340   Объявляет — FScalarGenerationResult ChildResult;
341   Вызывает GenerateScalar(ChildResult, Options, FromScalar->Size)
342   Записывает в Result.sizeOp значение ChildResult.op
344 Иначе
346   Вызывает check(false)
351 Объявляет — UE::TUniqueLock Lock(GeneratedRanges.Mutex);
352 Вызывает GeneratedRanges.Map.Add(Key, Result)
```

<a id="sym-531909"></a>

## UE::Mutable::Private::CodeGenerator::GenerateTableVariableNode

Plugins/Mutable/Source/MutableTools/Private/MuT/CodeGenerator.cpp, строка 357 · function

```
Ptr<NodeScalar> UE::Mutable::Private::CodeGenerator::GenerateTableVariableNode(const Node & InNode,const FTableCacheKey & CacheKey,bool bAddNoneOption,const FString & DefaultRowName)
```

AST с фрагментами · строки 357–432

```
359 Объявляет — Ptr<NodeScalarEnumParameter> Result = new NodeScalarEnumParameter;
361 Объявляет — FString ParamName = CacheKey.ParameterName;
362 Если (ParamName.Len() == 0)
364   Записывает в ParamName значение CacheKey.Table->GetName()
367 Записывает в Result->Name значение ParamName
368 Записывает в Result->DefaultValue значение 0
369 Вызывает Result->SetMessageContext(InNode.GetMessageContext())
371 Объявляет — int32 CurrentRow = 0;
372 Объявляет — int32 RowCount = CacheKey.Table->GetPrivate()->Rows.Num();
373 Вызывает check(RowCount < MAX_int16)
375 Если (bAddNoneOption)
377   Вызывает Result->Options.SetNum(RowCount)
378   Записывает в Result->Options[CurrentRow].Value значение -1
379   Записывает в Result->Options[CurrentRow].Name значение "None"
381 Иначе
383   Вызывает Result->Options.SetNum(RowCount-1)
390 Объявляет — int32 NameCol = -1;
391 Объявляет — int32 NumCols = CacheKey.Table->GetPrivate()->Columns.Num();
392 Цикл — for (int32 ColumnIndex=0; ColumnIndex<NumCols && NameCol<0; ++ColumnIndex)
394   Если (CacheKey.Table->GetPrivate()->Columns[ColumnIndex].Type == ETableColumnType::String)
396     Записывает в NameCol значение ColumnIndex
401 Объявляет — int32 StarCount = bAddNoneOption ? 0 : 1;
403 Цикл — for (int32 RowIndex = StarCount; RowIndex < RowCount; ++RowIndex)
405   Объявляет — FString ValueName;
406   Если (NameCol > -1)
408     Записывает в ValueName значение CacheKey.Table->GetPrivate()->Rows[RowIndex].Values[NameCol].String
411   Записывает в Result->Options[CurrentRow].Value значение RowIndex
412   Записывает в Result->Options[CurrentRow].Name значение ValueName
416   Если (RowIndex == StarCount || ValueName == DefaultRowName)
418     Записывает в Result->DefaultValue значение RowIndex
422   Если (ValueName == DefaultRowName)
424     Записывает в Result->DefaultValue значение RowIndex
427   Операция — ++CurrentRow
431 Возвращает Result
```

<a id="sym-531910"></a>

## UE::Mutable::Private::CodeGenerator::GenerateLayout

Plugins/Mutable/Source/MutableTools/Private/MuT/CodeGenerator.cpp, строка 435 · function

```
TManagedPtr<const FLayout> UE::Mutable::Private::CodeGenerator::GenerateLayout(Ptr<const NodeLayout> SourceLayout,uint32 MeshIDPrefix)
```

AST · строки 435–453

```
438 Объявляет — UE::TUniqueLock Lock(GenerateLayoutConstantState.Mutex);
440 Объявляет — TManagedPtr<const FLayout>* CachedLayout = GenerateLayoutConstantState.GeneratedLayouts.Find({ SourceLayout,MeshIDPrefix });
442 Если (CachedLayout)
444   Возвращает *CachedLayout
447 Объявляет — TManagedPtr<FLayout> GeneratedLayout = SourceLayout->BuildRuntimeLayout(MeshIDPrefix);
449 Вызывает check(GeneratedLayout->Blocks.IsEmpty() || GeneratedLayout->Blocks[0].Id != FLayoutBlock::InvalidBlockId)
450 Вызывает GenerateLayoutConstantState.GeneratedLayouts.Add({ SourceLayout,MeshIDPrefix }, GeneratedLayout)
452 Возвращает GeneratedLayout
```

<a id="sym-531911"></a>

## UE::Mutable::Private::CodeGenerator::GenerateImageBlockPatch

Plugins/Mutable/Source/MutableTools/Private/MuT/CodeGenerator.cpp, строка 456 · function

```
Ptr<ASTOp> UE::Mutable::Private::CodeGenerator::GenerateImageBlockPatch(Ptr<ASTOp> InBlockOp,const NodeSurfaceModifierSurfaceEdit::FTexture & Patch,TManagedPtr<FImage> PatchMask,Ptr<ASTOp> conditionAd,const FImageGenerationOptions & ImageOptions)
```

AST · строки 456–547

```
463 Объявляет — Ptr<ASTOp> FinalOp;
465 Вызывает MUTABLE_CPUPROFILER_SCOPE(PatchBlend)
467 Объявляет — Ptr<ASTOpImageLayer> LayerOp = new ASTOpImageLayer();
468 Записывает в LayerOp->blendType значение Patch.PatchBlendType
469 Записывает в LayerOp->base значение InBlockOp
473 Записывает в LayerOp->Flags значение Patch.bPatchApplyToAlpha ? FOperation::ImageLayerArgs::F_APPLY_TO_ALPHA : 0
475 Объявляет — NodeImage* ImageNode = Patch.PatchImage.get();
476 Объявляет — Ptr<ASTOp> BlendOp;
477 Если (ImageNode)
479   Объявляет — FImageGenerationResult BlendResult;
480   Вызывает GenerateImage(ImageOptions, BlendResult, ImageNode)
481   Записывает в BlendOp значение BlendResult.op
483 Иначе
485   Записывает в BlendOp значение GenerateMissingImageCode(TEXT("Patch top image"), EImageFormat::RGB_UByte, nullptr, ImageOptions)
487 Записывает в BlendOp значение GenerateImageFormat(BlendOp, InBlockOp->GetImageDesc().m_format)
488 Записывает в BlendOp значение GenerateImageSize(BlendOp, ImageOptions.RectSize)
489 Записывает в LayerOp->blend значение BlendOp
492 Объявляет — Ptr<ASTOp> RectConstantOp;
494 Объявляет — Ptr<NodeImageConstant> pNode = new NodeImageConstant();
495 Записывает в pNode->Image значение PatchMask
497 Объявляет — FImageGenerationOptions ConstantOptions(-1,-1);
498 Объявляет — FImageGenerationResult ConstantResult;
499 Вызывает GenerateImage(ConstantOptions, ConstantResult, pNode)
500 Записывает в RectConstantOp значение ConstantResult.op
503 Объявляет — NodeImage* MaskNode = Patch.PatchMask.get();
504 Объявляет — Ptr<ASTOp> MaskOp;
505 Если (MaskNode)
509   Объявляет — FImageGenerationResult MaskResult;
510   Вызывает GenerateImage(ImageOptions, MaskResult, MaskNode)
511   Записывает в MaskOp значение MaskResult.op
513   Объявляет — Ptr<ASTOpImageLayer> PatchCombineOp = new ASTOpImageLayer;
514   Записывает в PatchCombineOp->base значение MaskOp
515   Записывает в PatchCombineOp->blend значение RectConstantOp
516   Записывает в PatchCombineOp->blendType значение EBlendType::BT_MULTIPLY
517   Записывает в MaskOp значение PatchCombineOp
519 Иначе
521   Записывает в MaskOp значение RectConstantOp
523 Записывает в MaskOp значение GenerateImageFormat(MaskOp, EImageFormat::L_UByte)
524 Записывает в MaskOp значение GenerateImageSize(MaskOp, ImageOptions.RectSize)
525 Записывает в LayerOp->mask значение MaskOp
527 Записывает в FinalOp значение LayerOp
531 Если (conditionAd)
533   Объявляет — Ptr<ASTOp> conditionalAd;
535   Объявляет — Ptr<ASTOpConditional> op = new ASTOpConditional();
536   Записывает в op->type значение EOpType::IM_CONDITIONAL
537   Записывает в op->no значение InBlockOp
538   Записывает в op->yes значение FinalOp
539   Записывает в op->condition значение conditionAd
540   Записывает в conditionalAd значение op
543   Записывает в FinalOp значение conditionalAd
546 Возвращает FinalOp
```

<a id="sym-531912"></a>

## UE::Mutable::Private::CodeGenerator::GenerateComponent

Plugins/Mutable/Source/MutableTools/Private/MuT/CodeGenerator.cpp, строка 551 · function

```
void UE::Mutable::Private::CodeGenerator::GenerateComponent(const FComponentGenerationOptions & InOptions,FGenericGenerationResult & OutResult,const NodeComponent * InUntypedNode)
```

AST · строки 551–591

```
553 Если (!InUntypedNode)
555   Записывает в OutResult значение FGenericGenerationResult()
556   Завершает вызов без значения
560 Объявляет — FGeneratedComponentCacheKey Key;
561 Записывает в Key.Node значение InUntypedNode
562 Записывает в Key.Options значение InOptions
563 Объявляет — FGeneratedComponentMap::ValueType* it = GeneratedComponents.Find(Key);
564 Если (it)
566   Записывает в OutResult значение *it
567   Завершает вызов без значения
571 Объявляет — const FNodeType* Type = InUntypedNode->GetType();
572 Если (Type == NodeComponentNew::GetStaticType())
574   Вызывает GenerateComponent_New(InOptions, OutResult, static_cast<const NodeComponentNew*>(InUntypedNode))
576 Иначе
576   Если (Type == NodeComponentSwitch::GetStaticType())
578     Вызывает GenerateComponent_Switch(InOptions, OutResult, static_cast<const NodeComponentSwitch*>(InUntypedNode))
580   Иначе
580     Если (Type == NodeComponentVariation::GetStaticType())
582       Вызывает GenerateComponent_Variation(InOptions, OutResult, static_cast<const NodeComponentVariation*>(InUntypedNode))
584     Иначе
586       Вызывает check(false)
590 Вызывает GeneratedComponents.Add(Key, OutResult)
```

<a id="sym-531913"></a>

## UE::Mutable::Private::CodeGenerator::GenerateComponent_New

Plugins/Mutable/Source/MutableTools/Private/MuT/CodeGenerator.cpp, строка 594 · function

```
void UE::Mutable::Private::CodeGenerator::GenerateComponent_New(const FComponentGenerationOptions & Options,FGenericGenerationResult & Result,const NodeComponentNew * InNode)
```

AST · строки 594–696

```
596 Объявляет — FSkeletalMeshObjectGenerationResult SkeletalMeshResult;
597 Объявляет — FSkeletalMeshGenerationOptions SkeletalMeshOptions(Options, InNode);
598 Вызывает GenerateSkeletalMeshObject(SkeletalMeshResult, SkeletalMeshOptions, InNode->SkeletalMeshObject.get())
600 Объявляет — Ptr<ASTOpAddSkeletalMesh> AddSkeletalMeshOp = new ASTOpAddSkeletalMesh();
601 Записывает в AddSkeletalMeshOp->SkeletalMesh значение SkeletalMeshResult.SkeletalMeshOp
603 Объявляет — Ptr<ASTOp> LastInstOp = AddSkeletalMeshOp;
607 Объявляет — FComponentTask ComponentTask = LocalPipe.Launch(TEXT("MutableComponentNew"), [ LastInstOp, InNode, Options, this ] () mutable { FGenericGenerationResult Result; if (Ptr<NodeMaterial> MaterialNode = InNode->OverlayMaterial) { Ptr<ASTOpAddOverlayMaterial> AddOverlayMaterialOp = new ASTOpAddOverlayMaterial(); AddOverlayMaterialOp->Instance = LastInstOp; AddOverlayMaterialOp->SlotName = NAME_None; // Material FMaterialGenerationOptions MaterialOptions; FMaterialGenerationResult MaterialResult; GenerateMaterial(MaterialOptions, MaterialResult, MaterialNode); AddOverlayMaterialOp->Material = MaterialResult.op; LastInstOp = AddOverlayMaterialOp; } for (const TPair<const FName, Ptr<NodeMaterial>>& NameAndMaterial : InNode->OverrideMaterials) { Ptr<ASTOpAddOverrideMaterial> AddOverrideMaterialOp = new ASTOpAddOverrideMaterial(); AddOverrideMaterialOp->SlotName = NameAndMaterial.Key; AddOverrideMaterialOp->Instance = LastInstOp; FMaterialGenerationOptions MaterialOptions; FMaterialGenerationResult MaterialResult; GenerateMaterial(MaterialOptions, MaterialResult, NameAndMaterial.Value); AddOverrideMaterialOp->Material = MaterialResult.op; LastInstOp = AddOverrideMaterialOp; } for (const TPair<const FName, Ptr<NodeMaterial>>& NameAndMaterial : InNode->OverlayMaterials) { Ptr<ASTOpAddOverlayMaterial> AddOverlayMaterialOp = new ASTOpAddOverlayMaterial(); AddOverlayMaterialOp->SlotName = NameAndMaterial.Key; AddOverlayMaterialOp->Instance = LastInstOp; FMaterialGenerationOptions MaterialOptions; FMaterialGenerationResult MaterialResult; GenerateMaterial(MaterialOptions, MaterialResult, NameAndMaterial.Value); AddOverlayMaterialOp->Material = MaterialResult.op; LastInstOp = AddOverlayMaterialOp; } Ptr<ASTOpComponentAdd> InstanceOp = new ASTOpComponentAdd(); InstanceOp->Instance = Options.BaseInstance; InstanceOp->Value = LastInstOp; InstanceOp->ExternalId = InNode->Id; Result.Op = InstanceOp; // Add a conditional if this component has conditions for (const FirstPassGenerator::FComponent& Component : FirstPass.Components) { if (Component.Component != InNode) { continue; } if (Component.ComponentCondition || Component.ObjectCondition) { // TODO: This could be done earlier? Ptr<ASTOpBoolAnd> ConditionOp = new ASTOpBoolAnd(); ConditionOp->A = Component.ObjectCondition ? Component.ObjectCondition : new ASTOpConstantBool(true); ConditionOp->B = Component.ComponentCondition ? Component.ComponentCondition : new ASTOpConstantBool(true); Ptr<ASTOpConditional> IfOp = new ASTOpConditional(); IfOp->type = EOpType::IN_CONDITIONAL; IfOp->no = Options.BaseInstance; IfOp->yes = Result.Op; IfOp->condition = ConditionOp; Result.Op = IfOp; } } return Result; });
694 Вызывает WaitTask(ComponentTask)
695 Записывает в Result значение ComponentTask.GetResult()
```

<a id="sym-531914"></a>

## UE::Mutable::Private::CodeGenerator::GenerateComponent_New::__anon812997bb0102

Plugins/Mutable/Source/MutableTools/Private/MuT/CodeGenerator.cpp, строка 613 · function

```
UE::Mutable::Private::CodeGenerator::GenerateComponent_New::__anon812997bb0102()
```

Лямбда AST · строки 613–692

```
608 Захват лямбды — [ LastInstOp, InNode, Options, this ]
614 Объявляет — FGenericGenerationResult Result;
616 Если (Ptr<NodeMaterial> MaterialNode = InNode->OverlayMaterial)
618   Объявляет — Ptr<ASTOpAddOverlayMaterial> AddOverlayMaterialOp = new ASTOpAddOverlayMaterial();
619   Записывает в AddOverlayMaterialOp->Instance значение LastInstOp
620   Записывает в AddOverlayMaterialOp->SlotName значение NAME_None
623   Объявляет — FMaterialGenerationOptions MaterialOptions;
624   Объявляет — FMaterialGenerationResult MaterialResult;
625   Вызывает GenerateMaterial(MaterialOptions, MaterialResult, MaterialNode)
626   Записывает в AddOverlayMaterialOp->Material значение MaterialResult.op
628   Записывает в LastInstOp значение AddOverlayMaterialOp
631 Перебор — for (const TPair<const FName, Ptr<NodeMaterial>>& NameAndMaterial : InNode->OverrideMaterials)
633   Объявляет — Ptr<ASTOpAddOverrideMaterial> AddOverrideMaterialOp = new ASTOpAddOverrideMaterial();
634   Записывает в AddOverrideMaterialOp->SlotName значение NameAndMaterial.Key
635   Записывает в AddOverrideMaterialOp->Instance значение LastInstOp
637   Объявляет — FMaterialGenerationOptions MaterialOptions;
638   Объявляет — FMaterialGenerationResult MaterialResult;
639   Вызывает GenerateMaterial(MaterialOptions, MaterialResult, NameAndMaterial.Value)
640   Записывает в AddOverrideMaterialOp->Material значение MaterialResult.op
642   Записывает в LastInstOp значение AddOverrideMaterialOp
645 Перебор — for (const TPair<const FName, Ptr<NodeMaterial>>& NameAndMaterial : InNode->OverlayMaterials)
647   Объявляет — Ptr<ASTOpAddOverlayMaterial> AddOverlayMaterialOp = new ASTOpAddOverlayMaterial();
648   Записывает в AddOverlayMaterialOp->SlotName значение NameAndMaterial.Key
649   Записывает в AddOverlayMaterialOp->Instance значение LastInstOp
651   Объявляет — FMaterialGenerationOptions MaterialOptions;
652   Объявляет — FMaterialGenerationResult MaterialResult;
653   Вызывает GenerateMaterial(MaterialOptions, MaterialResult, NameAndMaterial.Value)
654   Записывает в AddOverlayMaterialOp->Material значение MaterialResult.op
656   Записывает в LastInstOp значение AddOverlayMaterialOp
659 Объявляет — Ptr<ASTOpComponentAdd> InstanceOp = new ASTOpComponentAdd();
660 Записывает в InstanceOp->Instance значение Options.BaseInstance
661 Записывает в InstanceOp->Value значение LastInstOp
662 Записывает в InstanceOp->ExternalId значение InNode->Id
664 Записывает в Result.Op значение InstanceOp
667 Перебор — for (const FirstPassGenerator::FComponent& Component : FirstPass.Components)
669   Если (Component.Component != InNode)
671     Переходит к следующей итерации — continue;
674   Если (Component.ComponentCondition || Component.ObjectCondition)
677     Объявляет — Ptr<ASTOpBoolAnd> ConditionOp = new ASTOpBoolAnd();
678     Записывает в ConditionOp->A значение Component.ObjectCondition ? Component.ObjectCondition : new ASTOpConstantBool(true)
679     Записывает в ConditionOp->B значение Component.ComponentCondition ? Component.ComponentCondition : new ASTOpConstantBool(true)
681     Объявляет — Ptr<ASTOpConditional> IfOp = new ASTOpConditional();
682     Записывает в IfOp->type значение EOpType::IN_CONDITIONAL
683     Записывает в IfOp->no значение Options.BaseInstance
684     Записывает в IfOp->yes значение Result.Op
685     Записывает в IfOp->condition значение ConditionOp
687     Записывает в Result.Op значение IfOp
691 Возвращает Result
```

<a id="sym-531915"></a>

## UE::Mutable::Private::CodeGenerator::GenerateComponent_Switch

Plugins/Mutable/Source/MutableTools/Private/MuT/CodeGenerator.cpp, строка 699 · function

```
void UE::Mutable::Private::CodeGenerator::GenerateComponent_Switch(const FComponentGenerationOptions & Options,FGenericGenerationResult & Result,const NodeComponentSwitch * Node)
```

AST · строки 699–747

```
701 Вызывает MUTABLE_CPUPROFILER_SCOPE(NodeComponentSwitch)
703 Если (Node->Options.Num() == 0)
706   Записывает в Result.Op значение Options.BaseInstance
707   Завершает вызов без значения
710 Объявляет — Ptr<ASTOpSwitch> Op = new ASTOpSwitch();
711 Записывает в Op->Type значение EOpType::IN_SWITCH
714 Если (Node->Parameter)
716   Объявляет — FScalarGenerationResult ParamResult;
717   Вызывает GenerateScalar(ParamResult, Options, Node->Parameter.get())
718   Записывает в Op->Variable значение ParamResult.op
720 Иначе
723   Записывает в Op->Variable значение GenerateMissingScalarCode(TEXT("Switch variable"), 0.0f, Node->GetMessageContext())
727 Цикл — for (int32 OptionIndex = 0; OptionIndex < Node->Options.Num(); ++OptionIndex)
729   Объявляет — Ptr<ASTOp> Branch;
731   Если (Node->Options[OptionIndex])
733     Объявляет — FGenericGenerationResult BaseResult;
734     Вызывает GenerateComponent(Options, BaseResult, Node->Options[OptionIndex].get())
735     Записывает в Branch значение BaseResult.Op
737   Иначе
740     Записывает в Branch значение Options.BaseInstance
743   Вызывает Op->Cases.Emplace(OptionIndex, Op, Branch)
746 Записывает в Result.Op значение Op
```

<a id="sym-531916"></a>

## UE::Mutable::Private::CodeGenerator::GenerateComponent_Variation

Plugins/Mutable/Source/MutableTools/Private/MuT/CodeGenerator.cpp, строка 750 · function

```
void UE::Mutable::Private::CodeGenerator::GenerateComponent_Variation(const FComponentGenerationOptions & Options,FGenericGenerationResult & Result,const NodeComponentVariation * Node)
```

AST · строки 750–806

```
752 Объявляет — Ptr<ASTOp> CurrentMeshOp = Options.BaseInstance;
755 Если (Node->DefaultComponent)
757   Объявляет — FGenericGenerationResult BranchResults;
759   Вызывает GenerateComponent(Options, BranchResults, Node->DefaultComponent.get())
760   Записывает в CurrentMeshOp значение BranchResults.Op
764 Цикл — for (int32 VariationIndex = Node->Variations.Num() - 1; VariationIndex >= 0; --VariationIndex)
766   Объявляет — int32 TagIndex = -1;
767   Объявляет — const FString& Tag = Node->Variations[VariationIndex].Tag;
768   Цикл — for (int32 i = 0; i < FirstPass.Tags.Num(); ++i)
770     Если (FirstPass.Tags[i].Tag == Tag)
772       Записывает в TagIndex значение i
776   Если (TagIndex < 0)
778     Вызывает ErrorLog->Add( FString::Printf(TEXT("Unknown tag found in component variation [%s]."), *Tag), ELMT_WARNING, Node->GetMessageContext(), ELMSB_UNKNOWN_TAG )
784     Переходит к следующей итерации — continue;
787   Объявляет — Ptr<ASTOp> VariationMeshOp = Options.BaseInstance;
788   Если (Node->Variations[VariationIndex].Component)
790     Объявляет — FGenericGenerationResult BranchResults;
791     Вызывает GenerateComponent(Options, BranchResults, Node->Variations[VariationIndex].Component.get())
793     Записывает в VariationMeshOp значение BranchResults.Op
796   Объявляет — Ptr<ASTOpConditional> Conditional = new ASTOpConditional;
797   Записывает в Conditional->type значение EOpType::IN_CONDITIONAL
798   Записывает в Conditional->no значение CurrentMeshOp
799   Записывает в Conditional->yes значение VariationMeshOp
800   Записывает в Conditional->condition значение FirstPass.Tags[TagIndex].GenericCondition
802   Записывает в CurrentMeshOp значение Conditional
805 Записывает в Result.Op значение CurrentMeshOp
```

<a id="sym-531917"></a>

## UE::Mutable::Private::CodeGenerator::GenerateImageBlockPatchMask

Plugins/Mutable/Source/MutableTools/Private/MuT/CodeGenerator.cpp, строка 809 · function

```
TManagedPtr<FImage> UE::Mutable::Private::CodeGenerator::GenerateImageBlockPatchMask(const NodeSurfaceModifierSurfaceEdit::FTexture & Patch,FIntPoint GridSize,int32 BlockPixelsX,int32 BlockPixelsY,box<FIntVector2> RectInCells)
```

AST · строки 809–850

```
812 Объявляет — TManagedPtr<FImage> PatchMask;
814 Объявляет — FIntVector2 SourceTextureSize = { GridSize[0] * BlockPixelsX, GridSize[1] * BlockPixelsY };
816 Объявляет — FInt32Rect BlockRectInPixels;
817 Записывает в BlockRectInPixels.Min значение { RectInCells.min[0] * BlockPixelsX, RectInCells.min[1] * BlockPixelsY }
818 Записывает в BlockRectInPixels.Max значение { (RectInCells.min[0] + RectInCells.size[0]) * BlockPixelsX, (RectInCells.min[1] + RectInCells.size[1]) * BlockPixelsY }
820 Перебор — for (const FBox2f& PatchRect : Patch.PatchBlocks)
823   Объявляет — FInt32Rect PatchRectInPixels;
824   Записывает в PatchRectInPixels.Min значение { int32(PatchRect.Min[0] * SourceTextureSize[0]), int32(PatchRect.Min[1] * SourceTextureSize[1]) }
825   Записывает в PatchRectInPixels.Max значение { int32(PatchRect.Max[0] * SourceTextureSize[0]), int32(PatchRect.Max[1] * SourceTextureSize[1]) }
827   Объявляет — FInt32Rect BlockPatchRect = PatchRectInPixels;
828   Вызывает BlockPatchRect.Clip(BlockRectInPixels)
830   Если (BlockPatchRect.Area() > 0)
832     Объявляет — FInt32Point BlockSize = BlockRectInPixels.Size();
833     Если (!PatchMask)
835       Записывает в PatchMask значение MakeManaged<FImage>(BlockSize[0], BlockSize[1], 1, UE::Mutable::Private::EImageFormat::L_UByte, UE::Mutable::Private::EInitializationType::Black)
838     Объявляет — uint8* Pixels = PatchMask->GetMipData(0);
839     Объявляет — FInt32Point BlockPatchOffset = BlockPatchRect.Min - BlockRectInPixels.Min;
840     Объявляет — FInt32Point BlockPatchSize = BlockPatchRect.Size();
841     Цикл — for (int32 RowIndex = BlockPatchOffset[1]; RowIndex < BlockPatchOffset[1]+BlockPatchSize[1]; ++RowIndex)
843       Объявляет — uint8* RowPixels = Pixels + RowIndex * BlockSize[0] + BlockPatchOffset[0];
844       Вызывает FMemory::Memset(RowPixels, 255, BlockPatchSize[0])
849 Возвращает PatchMask
```

<a id="sym-531918"></a>

## UE::Mutable::Private::CodeGenerator::GenerateSurface

Plugins/Mutable/Source/MutableTools/Private/MuT/CodeGenerator.cpp, строка 853 · function

```
FSurfaceTask UE::Mutable::Private::CodeGenerator::GenerateSurface(const FSurfaceGenerationOptions & Options,Ptr<const NodeSurfaceNew> SurfaceNode,FLODTask PreviousLODTask)
```

AST с фрагментами · строки 853–1264

```
855 Вызывает MUTABLE_CPUPROFILER_SCOPE(GenerateSurface)
867 Объявляет — TArray<FirstPassGenerator::FSurface*> TargetSurfaces;
868 Вызывает TargetSurfaces.Reserve(FirstPass.Surfaces.Num())
870 Перебор — for (FirstPassGenerator::FSurface& Surface : FirstPass.Surfaces)
872   Если (Surface.Node != SurfaceNode)
874     Переходит к следующей итерации — continue;
878   Объявляет — const bool bSurfaceValidForThisState = Options.State >= Surface.StateCondition.Num() || Surface.StateCondition[Options.State];
882   Если (!bSurfaceValidForThisState)
884     Переходит к следующей итерации — continue;
887   Если (Surface.ResultSurfaceTask.IsValid())
890     Возвращает Surface.ResultSurfaceTask
892   Иначе
895     Вызывает TargetSurfaces.Add( &Surface )
899 Если (TargetSurfaces.IsEmpty())
901   Возвращает UE::Tasks::MakeCompletedTask<FSurfaceGenerationResult>()
905 Объявляет — TArray<FirstPassGenerator::FModifier> Modifiers;
906 Объявляет — constexpr bool bModifiersForBeforeOperations = false;
910 Объявляет — int32 ComponentId = Options.Component ? Options.Component->Id : -1;
911 Вызывает GetModifiersFor(ComponentId, SurfaceNode->Tags, bModifiersForBeforeOperations, Modifiers)
917 Объявляет — FMeshGenerationStaticOptions MeshStaticOptions(ComponentId, Options.LODIndex);
918 Записывает в MeshStaticOptions.ActiveTags значение SurfaceNode->Tags
919 Записывает в MeshStaticOptions.State значение Options.State
920 Объявляет — FMeshGenerationDynamicOptions MeshDynamicOptions;
921 Записывает в MeshDynamicOptions.bLayouts значение true
925 Объявляет — const bool bNormalizeUVs = false;
926 Записывает в MeshDynamicOptions.bNormalizeUVs значение bNormalizeUVs
929 Объявляет — FMeshOptionsTask MeshOptionsTask = LocalPipe.Launch(TEXT("MutableSurfaceMeshOptions"), [MeshDynamicOptions, BaseSurfaceGuid = SurfaceNode->SurfaceGuid, this]() mutable { // This assumes that the lods are processed in order. UE::TUniqueLock Lock(BaseMeshOptions.Mutex); check(BaseSurfaceGuid.IsValid()); const FMeshGenerationResult* BaseMeshResult = BaseMeshOptions.Map.Find(BaseSurfaceGuid); // If this is true, we will reuse the surface properties from a higher LOD, so we can skip the generation of material properties and images. if (BaseMeshResult) { // Override the layouts with the ones from the surface we share MeshDynamicOptions.OverrideLayouts = BaseMeshResult->GeneratedLayouts; } // Ensure UV islands remain within their main layout block to fix small displacements on vertices // that may cause them to fall on a different block. MeshDynamicOptions.bClampUVIslands = true; // bShareSurface; return MeshDynamicOptions; }, PreviousLODTask );
955 Объявляет — FMeshTask MeshTask = GenerateMesh(MeshStaticOptions, MeshOptionsTask, SurfaceNode->Mesh);
958 Записывает в MeshTask значение ApplyMeshModifiers(Modifiers, MeshStaticOptions, MeshOptionsTask, MeshTask, SurfaceNode->SurfaceGuid, SurfaceNode->GetMessageContext(), nullptr)
962 Объявляет — FSurfaceTask SurfaceTask = LocalPipe.Launch(TEXT("MutableSurface"), [ MeshTask, SurfaceNode, ComponentId, Options, Modifiers, TargetSurfaces, // We need to call some local methods which should be fine since. this ] () mutable { FMeshGenerationResult MeshResults = MeshTask.GetResult(); // Base mesh is allowed to be missing, aggregate all layouts and operations per layout indices in the // generated mesh, base and extends. TArray<FGeneratedLayout> SurfaceReferenceLayouts; TArray<Ptr<ASTOp>> SurfaceLayoutOps; { // This assumes that the lods are processed in order. UE::TUniqueLock Lock(BaseMeshOptions.Mutex); // Store the base mesh layouts to reuse them in higher LODs. check(SurfaceNode->SurfaceGuid.IsValid()); if (!BaseMeshOptions.Map.Contains(SurfaceNode->SurfaceGuid)) { FMeshGenerationResult BaseMeshResults; BaseMeshResults.GeneratedLayouts = MeshResults.GeneratedLayouts; BaseMeshOptions.Map.Add(SurfaceNode->SurfaceGuid, MoveTemp(BaseMeshResults)); } } FGuid SharedSurfaceGuid = SurfaceNode->SurfaceGuid; int32 MaxLayoutNum = MeshResults.GeneratedLayouts.Num(); for (const FMeshGenerationResult::FExtraLayouts& ExtraLayoutData : MeshResults.ExtraMeshLayouts) { MaxLayoutNum = FMath::Max(MaxLayoutNum, ExtraLayoutData.GeneratedLayouts.Num()); SharedSurfaceGuid = FGuid::Combine(SharedSurfaceGuid, ExtraLayoutData.EditGuid); } SurfaceReferenceLayouts.SetNum(MaxLayoutNum); SurfaceLayoutOps.SetNum(MaxLayoutNum); TBitArray<> LayoutFromExtension; LayoutFromExtension.Init(false, MaxLayoutNum); // Scope for access control to shared data bool bIsBaseForSharedSurface = false; const FSharedSurfaceResultOptions::FSharedSurfaceResult* SharedSurfaceResults = nullptr; { UE::TUniqueLock Lock(SharedSurfaceOptions.Mutex); FSharedSurfaceResultOptions::FSharedSurfaceResultKey SharedResultKey; SharedResultKey.BaseSurfaceGuid = SurfaceNode->SurfaceGuid; SharedResultKey.CombinedGuid = SharedSurfaceGuid; // Do we have the surface we need to share it with? SharedSurfaceResults = SharedSurfaceOptions.Map.Find(SharedResultKey); bIsBaseForSharedSurface = SharedSurfaceResults == nullptr; // Add layouts form the base mesh. for (int32 LayoutIndex = 0; LayoutIndex < MeshResults.GeneratedLayouts.Num(); ++LayoutIndex) { if (!MeshResults.GeneratedLayouts[LayoutIndex].Layout) { continue; } SurfaceReferenceLayouts[LayoutIndex] = MeshResults.GeneratedLayouts[LayoutIndex]; bool bSharedHasThisLayout = SharedSurfaceResults && SharedSurfaceResults->LayoutOps.IsValidIndex(LayoutIndex) && SharedSurfaceResults->LayoutOps[LayoutIndex]; if (bSharedHasThisLayout) { SurfaceLayoutOps[LayoutIndex] = SharedSurfaceResults->LayoutOps[LayoutIndex]; } else { Ptr<ASTOpConstantResource> ConstantLayoutOp = new ASTOpConstantResource(); ConstantLayoutOp->Type = EOpType::LA_CONSTANT; ConstantLayoutOp->SetValue(SurfaceReferenceLayouts[LayoutIndex].Layout); SurfaceLayoutOps[LayoutIndex] = ConstantLayoutOp; } } } // Add extra layouts. In case there is a missing reference layout, the first visited will // take the role. for (const FMeshGenerationResult::FExtraLayouts& ExtraLayoutsData : MeshResults.ExtraMeshLayouts) { if (!ExtraLayoutsData.MeshFragment) { // No mesh to add, we assume there are no layouts to add either. check(ExtraLayoutsData.GeneratedLayouts.IsEmpty()); continue; } const TArray<FGeneratedLayout>& ExtraGeneratedLayouts = ExtraLayoutsData.GeneratedLayouts; for (int32 LayoutIndex = 0; LayoutIndex < ExtraGeneratedLayouts.Num(); ++LayoutIndex) { if (!ExtraGeneratedLayouts[LayoutIndex].Layout) { continue; } bool bLayoutSetByThisExtension = false; if (!SurfaceReferenceLayouts[LayoutIndex].Layout) { // This Layout slot is not set by the base surface, set it as reference. SurfaceReferenceLayouts[LayoutIndex] = ExtraGeneratedLayouts[LayoutIndex]; bLayoutSetByThisExtension = true; LayoutFromExtension[LayoutIndex] = bLayoutSetByThisExtension; } if (SharedSurfaceResults) { if (!SurfaceLayoutOps[LayoutIndex] && bLayoutSetByThisExtension) { check(SharedSurfaceResults->LayoutOps.IsValidIndex(LayoutIndex)); SurfaceLayoutOps[LayoutIndex] = SharedSurfaceResults->LayoutOps[LayoutIndex]; } } else { Ptr<ASTOpConstantResource> LayoutFragmentConstantOp = new ASTOpConstantResource(); LayoutFragmentConstantOp->Type = EOpType::LA_CONSTANT; LayoutFragmentConstantOp->SetValue(ExtraLayoutsData.GeneratedLayouts[LayoutIndex].Layout); Ptr<ASTOpLayoutMerge> LayoutMergeOp = new ASTOpLayoutMerge(); // Base may be null if the base does not have a mesh with a layout at LayoutIndex. // In that case, when applying the condition this can generate null layouts. LayoutMergeOp->Base = SurfaceLayoutOps[LayoutIndex]; LayoutMergeOp->Added = LayoutFragmentConstantOp; if (ExtraLayoutsData.Condition) { Ptr<ASTOpConditional> ConditionalOp = new ASTOpConditional(); ConditionalOp->type = EOpType::LA_CONDITIONAL; ConditionalOp->no = SurfaceLayoutOps[LayoutIndex]; ConditionalOp->yes = LayoutMergeOp; ConditionalOp->condition = ExtraLayoutsData.Condition; SurfaceLayoutOps[LayoutIndex] = ConditionalOp; } else { SurfaceLayoutOps[LayoutIndex] = LayoutMergeOp; } } } } Ptr<ASTOp> LastMeshOp = MeshResults.MeshOp; check(SurfaceReferenceLayouts.Num() == SurfaceLayoutOps.Num()); for (int32 LayoutIndex = 0; LayoutIndex < SurfaceReferenceLayouts.Num(); ++LayoutIndex) { if (!SurfaceReferenceLayouts[LayoutIndex].Layout) { continue; } if (SurfaceReferenceLayouts[LayoutIndex].Layout->GetLayoutPackingStrategy() == UE::Mutable::Private::EPackStrategy::Overlay) { continue; } // Add layout packing instructions if (!SharedSurfaceResults) { // Make sure we removed unnecessary blocks Ptr<ASTOpLayoutFromMesh> ExtractOp = new ASTOpLayoutFromMesh(); ExtractOp->Mesh = LastMeshOp; check(LayoutIndex < 256); ExtractOp->LayoutIndex = uint8(LayoutIndex); Ptr<ASTOpLayoutRemoveBlocks> RemoveOp = new ASTOpLayoutRemoveBlocks(); RemoveOp->Source = SurfaceLayoutOps[LayoutIndex]; RemoveOp->ReferenceLayout = ExtractOp; SurfaceLayoutOps[LayoutIndex] = RemoveOp; // Pack uv blocks Ptr<ASTOpLayoutPack> LayoutPackOp = new ASTOpLayoutPack(); LayoutPackOp->Source = SurfaceLayoutOps[LayoutIndex]; SurfaceLayoutOps[LayoutIndex] = LayoutPackOp; } // Create the expression to apply the layout to the mesh { Ptr<ASTOpMeshApplyLayout> ApplyLayoutOp = new ASTOpMeshApplyLayout(); ApplyLayoutOp->Mesh = LastMeshOp; ApplyLayoutOp->Layout = SurfaceLayoutOps[LayoutIndex]; ApplyLayoutOp->Channel = (uint16)LayoutIndex; LastMeshOp = ApplyLayoutOp; } } MeshResults.GeneratedLayouts = MoveTemp(SurfaceReferenceLayouts); MeshResults.LayoutOps = MoveTemp(SurfaceLayoutOps); // Store in the surface for later use. for (FirstPassGenerator::FSurface* TargetSurface : TargetSurfaces) { TargetSurface->ResultMeshOp = LastMeshOp; } // Build a series of operations to assemble the surface //------------------------------------------------------- Ptr<ASTOp> LastMaterialOp; // Create the expression for each surface parameter, if we are not reusing the surface from another LOD. //------------------------------------------------------------------------ if (!SharedSurfaceResults) { // Create the expression for the Material. This material will be the base material of the instance //------------------------------------------------------------------------ check(SurfaceNode->Material) FMaterialGenerationOptions MaterialOptions; MaterialOptions.GenericOptions.State = Options.State; MaterialOptions.ComponentId = ComponentId; MaterialOptions.LODIndex = Options.LODIndex; MaterialOptions.Tags = SurfaceNode->Tags; MaterialOptions.Modifiers = Modifiers; MaterialOptions.MeshResults = MeshResults; MaterialOptions.LayoutFromExtension = LayoutFromExtension; FMaterialGenerationResult MaterialResult; GenerateMaterial(MaterialOptions, MaterialResult, SurfaceNode->Material); LastMaterialOp = MaterialResult.op; } else { LastMaterialOp = SharedSurfaceResults->LastMaterialOp; } FSurfaceGenerationResult SurfaceResult; SurfaceResult.MaterialOp = LastMaterialOp; SurfaceResult.SharedSurfaceGuid = SharedSurfaceGuid; // If we are going to share this surface properties, remember it. if (bIsBaseForSharedSurface) { { FSharedSurfaceResultOptions::FSharedSurfaceResult SharedResult; SharedResult.LayoutOps = MeshResults.LayoutOps; SharedResult.LastMaterialOp = LastMaterialOp; UE::TUniqueLock Lock(SharedSurfaceOptions.Mutex); FSharedSurfaceResultOptions::FSharedSurfaceResultKey SharedResultKey; SharedResultKey.BaseSurfaceGuid = SurfaceNode->SurfaceGuid; SharedResultKey.CombinedGuid = SharedSurfaceGuid; check(!SharedSurfaceOptions.Map.Contains(SharedResultKey)); SharedSurfaceOptions.Map.Add(SharedResultKey, SharedResult); } { UE::TUniqueLock Lock(ExtraLayoutsOptions.Mutex); FExtraLayoutsResultOptions::FExtraLayoutsKey ExtraMeshLayoutKey; ExtraMeshLayoutKey.BaseSurfaceGuid = SurfaceNode->SurfaceGuid; for (const FMeshGenerationResult::FExtraLayouts& ExtraMeshLayout : MeshResults.ExtraMeshLayouts) { ExtraMeshLayoutKey.EditGuid = ExtraMeshLayout.EditGuid; // This assumes that the lods are processed in order. It checks it this way because some platforms may have empty lods at the top. if (!ExtraLayoutsOptions.Map.Contains(ExtraMeshLayoutKey)) { ExtraLayoutsOptions.Map.Add(ExtraMeshLayoutKey, ExtraMeshLayout); } } } } return SurfaceResult; } , UE::Tasks::Prerequisites(MeshTask, MeshOptionsTask, PreviousLODTask) );
1258 Перебор — for (FirstPassGenerator::FSurface* TargetSurface : TargetSurfaces)
1260   Записывает в TargetSurface->ResultSurfaceTask значение SurfaceTask
1263 Возвращает SurfaceTask
```

<a id="sym-531919"></a>

## UE::Mutable::Private::CodeGenerator::GenerateSurface::__anon812997bb0202

Plugins/Mutable/Source/MutableTools/Private/MuT/CodeGenerator.cpp, строка 931 · function

```
UE::Mutable::Private::CodeGenerator::GenerateSurface::__anon812997bb0202()
```

Лямбда AST · строки 931–951

```
930 Захват лямбды — [MeshDynamicOptions, BaseSurfaceGuid = SurfaceNode->SurfaceGuid, this]
934 Объявляет — UE::TUniqueLock Lock(BaseMeshOptions.Mutex);
936 Вызывает check(BaseSurfaceGuid.IsValid())
937 Объявляет — const FMeshGenerationResult* BaseMeshResult = BaseMeshOptions.Map.Find(BaseSurfaceGuid);
940 Если (BaseMeshResult)
943   Записывает в MeshDynamicOptions.OverrideLayouts значение BaseMeshResult->GeneratedLayouts
948 Записывает в MeshDynamicOptions.bClampUVIslands значение true
950 Возвращает MeshDynamicOptions
```

<a id="sym-531920"></a>

## UE::Mutable::Private::CodeGenerator::GenerateSurface::__anon812997bb0302

Plugins/Mutable/Source/MutableTools/Private/MuT/CodeGenerator.cpp, строка 973 · function

```
UE::Mutable::Private::CodeGenerator::GenerateSurface::__anon812997bb0302()
```

Лямбда AST с фрагментами · строки 973–1253

```
963 Захват лямбды — [ MeshTask, SurfaceNode, ComponentId, Options, Modifiers, TargetSurfaces, // We need to call some local methods which should be fine since. this ]
974 Объявляет — FMeshGenerationResult MeshResults = MeshTask.GetResult();
978 Объявляет — TArray<FGeneratedLayout> SurfaceReferenceLayouts;
979 Объявляет — TArray<Ptr<ASTOp>> SurfaceLayoutOps;
983 Объявляет — UE::TUniqueLock Lock(BaseMeshOptions.Mutex);
986 Вызывает check(SurfaceNode->SurfaceGuid.IsValid())
987 Если (!BaseMeshOptions.Map.Contains(SurfaceNode->SurfaceGuid))
989   Объявляет — FMeshGenerationResult BaseMeshResults;
990   Записывает в BaseMeshResults.GeneratedLayouts значение MeshResults.GeneratedLayouts
991   Вызывает BaseMeshOptions.Map.Add(SurfaceNode->SurfaceGuid, MoveTemp(BaseMeshResults))
995 Объявляет — FGuid SharedSurfaceGuid = SurfaceNode->SurfaceGuid;
997 Объявляет — int32 MaxLayoutNum = MeshResults.GeneratedLayouts.Num();
998 Перебор — for (const FMeshGenerationResult::FExtraLayouts& ExtraLayoutData : MeshResults.ExtraMeshLayouts)
1000   Записывает в MaxLayoutNum значение FMath::Max(MaxLayoutNum, ExtraLayoutData.GeneratedLayouts.Num())
1001   Записывает в SharedSurfaceGuid значение FGuid::Combine(SharedSurfaceGuid, ExtraLayoutData.EditGuid)
1004 Вызывает SurfaceReferenceLayouts.SetNum(MaxLayoutNum)
1005 Вызывает SurfaceLayoutOps.SetNum(MaxLayoutNum)
1007 Объявляет — TBitArray<> LayoutFromExtension;
1008 Вызывает LayoutFromExtension.Init(false, MaxLayoutNum)
1011 Объявляет — bool bIsBaseForSharedSurface = false;
1012 Объявляет — const FSharedSurfaceResultOptions::FSharedSurfaceResult* SharedSurfaceResults = nullptr;
1015 Объявляет — UE::TUniqueLock Lock(SharedSurfaceOptions.Mutex);
1017 Объявляет — FSharedSurfaceResultOptions::FSharedSurfaceResultKey SharedResultKey;
1018 Записывает в SharedResultKey.BaseSurfaceGuid значение SurfaceNode->SurfaceGuid
1019 Записывает в SharedResultKey.CombinedGuid значение SharedSurfaceGuid
1022 Записывает в SharedSurfaceResults значение SharedSurfaceOptions.Map.Find(SharedResultKey)
1023 Записывает в bIsBaseForSharedSurface значение SharedSurfaceResults == nullptr
1026 Цикл — for (int32 LayoutIndex = 0; LayoutIndex < MeshResults.GeneratedLayouts.Num(); ++LayoutIndex)
1028   Если (!MeshResults.GeneratedLayouts[LayoutIndex].Layout)
1030     Переходит к следующей итерации — continue;
1033   Записывает в SurfaceReferenceLayouts[LayoutIndex] значение MeshResults.GeneratedLayouts[LayoutIndex]
1035   Объявляет — bool bSharedHasThisLayout = SharedSurfaceResults && SharedSurfaceResults->LayoutOps.IsValidIndex(LayoutIndex) && SharedSurfaceResults->LayoutOps[LayoutIndex];
1041   Если (bSharedHasThisLayout)
1043     Записывает в SurfaceLayoutOps[LayoutIndex] значение SharedSurfaceResults->LayoutOps[LayoutIndex]
1045   Иначе
1047     Объявляет — Ptr<ASTOpConstantResource> ConstantLayoutOp = new ASTOpConstantResource();
1048     Записывает в ConstantLayoutOp->Type значение EOpType::LA_CONSTANT
1050     Вызывает ConstantLayoutOp->SetValue(SurfaceReferenceLayouts[LayoutIndex].Layout)
1051     Записывает в SurfaceLayoutOps[LayoutIndex] значение ConstantLayoutOp
1058 Перебор — for (const FMeshGenerationResult::FExtraLayouts& ExtraLayoutsData : MeshResults.ExtraMeshLayouts)
1060   Если (!ExtraLayoutsData.MeshFragment)
1063     Вызывает check(ExtraLayoutsData.GeneratedLayouts.IsEmpty())
1064     Переходит к следующей итерации — continue;
1067   Объявляет — const TArray<FGeneratedLayout>& ExtraGeneratedLayouts = ExtraLayoutsData.GeneratedLayouts;
1068   Цикл — for (int32 LayoutIndex = 0; LayoutIndex < ExtraGeneratedLayouts.Num(); ++LayoutIndex)
1070     Если (!ExtraGeneratedLayouts[LayoutIndex].Layout)
1072       Переходит к следующей итерации — continue;
1075     Объявляет — bool bLayoutSetByThisExtension = false;
1076     Если (!SurfaceReferenceLayouts[LayoutIndex].Layout)
1079       Записывает в SurfaceReferenceLayouts[LayoutIndex] значение ExtraGeneratedLayouts[LayoutIndex]
1080       Записывает в bLayoutSetByThisExtension значение true
1082       Записывает в LayoutFromExtension[LayoutIndex] значение bLayoutSetByThisExtension
1085     Если (SharedSurfaceResults)
1087       Если (!SurfaceLayoutOps[LayoutIndex] && bLayoutSetByThisExtension)
1089         Вызывает check(SharedSurfaceResults->LayoutOps.IsValidIndex(LayoutIndex))
1090         Записывает в SurfaceLayoutOps[LayoutIndex] значение SharedSurfaceResults->LayoutOps[LayoutIndex]
1093     Иначе
1095       Объявляет — Ptr<ASTOpConstantResource> LayoutFragmentConstantOp = new ASTOpConstantResource();
1096       Записывает в LayoutFragmentConstantOp->Type значение EOpType::LA_CONSTANT
1098       Вызывает LayoutFragmentConstantOp->SetValue(ExtraLayoutsData.GeneratedLayouts[LayoutIndex].Layout)
1100       Объявляет — Ptr<ASTOpLayoutMerge> LayoutMergeOp = new ASTOpLayoutMerge();
1103       Записывает в LayoutMergeOp->Base значение SurfaceLayoutOps[LayoutIndex]
1104       Записывает в LayoutMergeOp->Added значение LayoutFragmentConstantOp
1106       Если (ExtraLayoutsData.Condition)
1108         Объявляет — Ptr<ASTOpConditional> ConditionalOp = new ASTOpConditional();
1109         Записывает в ConditionalOp->type значение EOpType::LA_CONDITIONAL
1110         Записывает в ConditionalOp->no значение SurfaceLayoutOps[LayoutIndex]
1111         Записывает в ConditionalOp->yes значение LayoutMergeOp
1112         Записывает в ConditionalOp->condition значение ExtraLayoutsData.Condition
1114         Записывает в SurfaceLayoutOps[LayoutIndex] значение ConditionalOp
1116       Иначе
1118         Записывает в SurfaceLayoutOps[LayoutIndex] значение LayoutMergeOp
1124 Объявляет — Ptr<ASTOp> LastMeshOp = MeshResults.MeshOp;
1126 Вызывает check(SurfaceReferenceLayouts.Num() == SurfaceLayoutOps.Num())
1127 Цикл — for (int32 LayoutIndex = 0; LayoutIndex < SurfaceReferenceLayouts.Num(); ++LayoutIndex)
1129   Если (!SurfaceReferenceLayouts[LayoutIndex].Layout)
1131     Переходит к следующей итерации — continue;
1134   Если (SurfaceReferenceLayouts[LayoutIndex].Layout->GetLayoutPackingStrategy() == UE::Mutable::Private::EPackStrategy::Overlay)
1136     Переходит к следующей итерации — continue;
1140   Если (!SharedSurfaceResults)
1143     Объявляет — Ptr<ASTOpLayoutFromMesh> ExtractOp = new ASTOpLayoutFromMesh();
1144     Записывает в ExtractOp->Mesh значение LastMeshOp
1145     Вызывает check(LayoutIndex < 256)
1146     Записывает в ExtractOp->LayoutIndex значение uint8(LayoutIndex)
1148     Объявляет — Ptr<ASTOpLayoutRemoveBlocks> RemoveOp = new ASTOpLayoutRemoveBlocks();
1149     Записывает в RemoveOp->Source значение SurfaceLayoutOps[LayoutIndex]
1150     Записывает в RemoveOp->ReferenceLayout значение ExtractOp
1151     Записывает в SurfaceLayoutOps[LayoutIndex] значение RemoveOp
1154     Объявляет — Ptr<ASTOpLayoutPack> LayoutPackOp = new ASTOpLayoutPack();
1155     Записывает в LayoutPackOp->Source значение SurfaceLayoutOps[LayoutIndex]
1156     Записывает в SurfaceLayoutOps[LayoutIndex] значение LayoutPackOp
1161   Объявляет — Ptr<ASTOpMeshApplyLayout> ApplyLayoutOp = new ASTOpMeshApplyLayout();
1162   Записывает в ApplyLayoutOp->Mesh значение LastMeshOp
1163   Записывает в ApplyLayoutOp->Layout значение SurfaceLayoutOps[LayoutIndex]
1164   Записывает в ApplyLayoutOp->Channel значение (uint16)LayoutIndex
1166   Записывает в LastMeshOp значение ApplyLayoutOp
1170 Записывает в MeshResults.GeneratedLayouts значение MoveTemp(SurfaceReferenceLayouts)
1171 Записывает в MeshResults.LayoutOps значение MoveTemp(SurfaceLayoutOps)
1174 Перебор — for (FirstPassGenerator::FSurface* TargetSurface : TargetSurfaces)
1176   Записывает в TargetSurface->ResultMeshOp значение LastMeshOp
1182 Объявляет — Ptr<ASTOp> LastMaterialOp;
1186 Если (!SharedSurfaceResults)
1190   Вызывает check(SurfaceNode->Material)
1192   Объявляет — FMaterialGenerationOptions MaterialOptions;
1193   Записывает в MaterialOptions.GenericOptions.State значение Options.State
1194   Записывает в MaterialOptions.ComponentId значение ComponentId
1195   Записывает в MaterialOptions.LODIndex значение Options.LODIndex
1196   Записывает в MaterialOptions.Tags значение SurfaceNode->Tags
1197   Записывает в MaterialOptions.Modifiers значение Modifiers
1198   Записывает в MaterialOptions.MeshResults значение MeshResults
1199   Записывает в MaterialOptions.LayoutFromExtension значение LayoutFromExtension
1201   Объявляет — FMaterialGenerationResult MaterialResult;
1202   Вызывает GenerateMaterial(MaterialOptions, MaterialResult, SurfaceNode->Material)
1204   Записывает в LastMaterialOp значение MaterialResult.op
1206 Иначе
1208   Записывает в LastMaterialOp значение SharedSurfaceResults->LastMaterialOp
1211 Объявляет — FSurfaceGenerationResult SurfaceResult;
1212 Записывает в SurfaceResult.MaterialOp значение LastMaterialOp
1213 Записывает в SurfaceResult.SharedSurfaceGuid значение SharedSurfaceGuid
1216 Если (bIsBaseForSharedSurface)
1219   Объявляет — FSharedSurfaceResultOptions::FSharedSurfaceResult SharedResult;
1220   Записывает в SharedResult.LayoutOps значение MeshResults.LayoutOps
1221   Записывает в SharedResult.LastMaterialOp значение LastMaterialOp
1223   Объявляет — UE::TUniqueLock Lock(SharedSurfaceOptions.Mutex);
1225   Объявляет — FSharedSurfaceResultOptions::FSharedSurfaceResultKey SharedResultKey;
1226   Записывает в SharedResultKey.BaseSurfaceGuid значение SurfaceNode->SurfaceGuid
1227   Записывает в SharedResultKey.CombinedGuid значение SharedSurfaceGuid
1229   Вызывает check(!SharedSurfaceOptions.Map.Contains(SharedResultKey))
1230   Вызывает SharedSurfaceOptions.Map.Add(SharedResultKey, SharedResult)
1234   Объявляет — UE::TUniqueLock Lock(ExtraLayoutsOptions.Mutex);
1236   Объявляет — FExtraLayoutsResultOptions::FExtraLayoutsKey ExtraMeshLayoutKey;
1237   Записывает в ExtraMeshLayoutKey.BaseSurfaceGuid значение SurfaceNode->SurfaceGuid
1239   Перебор — for (const FMeshGenerationResult::FExtraLayouts& ExtraMeshLayout : MeshResults.ExtraMeshLayouts)
1241     Записывает в ExtraMeshLayoutKey.EditGuid значение ExtraMeshLayout.EditGuid
1244     Если (!ExtraLayoutsOptions.Map.Contains(ExtraMeshLayoutKey))
1246       Вызывает ExtraLayoutsOptions.Map.Add(ExtraMeshLayoutKey, ExtraMeshLayout)
1252 Возвращает SurfaceResult
```

<a id="sym-531921"></a>

## UE::Mutable::Private::CodeGenerator::GenerateLOD

Plugins/Mutable/Source/MutableTools/Private/MuT/CodeGenerator.cpp, строка 1267 · function

```
FLODTask UE::Mutable::Private::CodeGenerator::GenerateLOD(const FLODGenerationOptions & Options,const NodeLOD * InNode,FLODTask PreviousLODTask)
```

AST · строки 1267–1406

```
1269 Вызывает MUTABLE_CPUPROFILER_SCOPE(GenerateLOD)
1272 Объявляет — TArray<int32> SurfaceIndices;
1273 Вызывает SurfaceIndices.Reserve(Options.SurfaceIndices.Num())
1274 Объявляет — TArray<FSurfaceTask> SurfaceTasks;
1275 Вызывает SurfaceTasks.Reserve(Options.SurfaceIndices.Num())
1276 Перебор — for (int32 SurfaceIndex : Options.SurfaceIndices)
1278   Объявляет — const FirstPassGenerator::FSurface& SurfaceData = FirstPass.Surfaces[SurfaceIndex];
1282   Объявляет — bool bEnabledInThisState = true;
1283   Если (SurfaceData.StateCondition.Num() && Options.State >= 0)
1285     Записывает в bEnabledInThisState значение (Options.State < SurfaceData.StateCondition.Num()) && (SurfaceData.StateCondition[Options.State])
1290   Если (!bEnabledInThisState)
1292     Переходит к следующей итерации — continue;
1296   Объявляет — FSurfaceGenerationOptions SurfaceOptions(Options);
1297   Объявляет — FSurfaceTask SurfaceTask = GenerateSurface(SurfaceOptions, SurfaceData.Node, PreviousLODTask);
1299   Вызывает SurfaceTasks.Add(SurfaceTask)
1300   Вызывает SurfaceIndices.Add(SurfaceIndex)
1303 Объявляет — TArray<UE::Tasks::FTask> Requisites;
1304 Вызывает Requisites.Reserve( SurfaceTasks.Num() + 1)
1305 Вызывает Requisites.Append(SurfaceTasks)
1306 Если (PreviousLODTask.IsValid())
1308   Вызывает Requisites.Add(PreviousLODTask)
1311 Объявляет — FLODTask LODTask = LocalPipe.Launch(TEXT("MutableLOD"), [ SurfaceTasks, SurfaceIndices, this ] () mutable { // Build a series of operations to assemble the component FLODGenerationResult Result; Ptr<ASTOpLODNew> LODOp = new ASTOpLODNew(); struct FSurfaceOpsKey { uint32 SurfaceId = 0; Ptr<ASTOp> MeshOp; Ptr<ASTOp> FinalCondition; bool operator==(const FSurfaceOpsKey& Other) const = default; }; TArray<FSurfaceOpsKey> GeneratedOps; GeneratedOps.Reserve(SurfaceTasks.Num()); for (int32 SelectedSurfaceIndex=0; SelectedSurfaceIndex < SurfaceTasks.Num(); ++SelectedSurfaceIndex) { FSurfaceTask& SurfaceTask = SurfaceTasks[SelectedSurfaceIndex]; FSurfaceGenerationResult SurfaceGenerationResult = SurfaceTask.GetResult(); const FirstPassGenerator::FSurface& SurfaceData = FirstPass.Surfaces[SurfaceIndices[SelectedSurfaceIndex]]; if (!SurfaceGenerationResult.MaterialOp || !SurfaceData.ResultMeshOp) { continue; } const uint32 SurfaceId = GetTypeHash(SurfaceGenerationResult.SharedSurfaceGuid); FSurfaceOpsKey SurfaceOpsKey(SurfaceId, SurfaceData.ResultMeshOp, SurfaceData.FinalCondition); if (GeneratedOps.Find(SurfaceOpsKey) != INDEX_NONE) { continue; } GeneratedOps.Add(SurfaceOpsKey); Ptr<ASTOp> MaterialOp = SurfaceGenerationResult.MaterialOp; if (SurfaceData.FinalCondition) { Ptr<ASTOpConditional> Op = new ASTOpConditional(); Op->type = EOpType::MI_CONDITIONAL; Op->no = nullptr; Op->yes = MaterialOp; Op->condition = SurfaceData.FinalCondition; MaterialOp = Op; } FLODGenerationResult::FMaterialSlot MaterialSlot; MaterialSlot.Material = MaterialOp; MaterialSlot.SlotName = SurfaceData.Node->Name; MaterialSlot.Id = SurfaceId > 0 ? SurfaceId : 1; // It cannot be 0 because it is a special case for the merge operation. MaterialSlot.ExternalId = SurfaceData.Node->ExternalId; Result.MaterialSlots.Add(MaterialSlot); // Add the mesh with its condition Ptr<ASTOp> MeshOp; Ptr<ASTOpMeshSetMaterialSlotId> MeshAddSlotIdOp = new ASTOpMeshSetMaterialSlotId(); MeshAddSlotIdOp->Mesh = SurfaceData.ResultMeshOp; MeshAddSlotIdOp->MaterialSlotId = MaterialSlot.Id; MeshOp = MeshAddSlotIdOp; if (SurfaceData.FinalCondition) { Ptr<ASTOpConditional> op = new ASTOpConditional(); op->type = EOpType::ME_CONDITIONAL; op->no = nullptr; op->yes = MeshOp; op->condition = SurfaceData.FinalCondition; MeshOp = op; } LODOp->Meshes.Add(ASTChild(LODOp, MeshOp)); Result.LODOp = LODOp; } return Result; }, Requisites );
1405 Возвращает LODTask
```

<a id="sym-531922"></a>

## UE::Mutable::Private::CodeGenerator::GenerateLOD::__anon812997bb0402

Plugins/Mutable/Source/MutableTools/Private/MuT/CodeGenerator.cpp, строка 1317 · function

```
UE::Mutable::Private::CodeGenerator::GenerateLOD::__anon812997bb0402()
```

Лямбда AST · строки 1317–1401

```
1312 Захват лямбды — [ SurfaceTasks, SurfaceIndices, this ]
1319 Объявляет — FLODGenerationResult Result;
1321 Объявляет — Ptr<ASTOpLODNew> LODOp = new ASTOpLODNew();
1323 Операция — struct FSurfaceOpsKey { uint32 SurfaceId = 0; Ptr<ASTOp> MeshOp; Ptr<ASTOp> FinalCondition; bool operator==(const FSurfaceOpsKey& Other) const = default; }
1332 Объявляет — TArray<FSurfaceOpsKey> GeneratedOps;
1333 Вызывает GeneratedOps.Reserve(SurfaceTasks.Num())
1335 Цикл — for (int32 SelectedSurfaceIndex=0; SelectedSurfaceIndex < SurfaceTasks.Num(); ++SelectedSurfaceIndex)
1337   Объявляет — FSurfaceTask& SurfaceTask = SurfaceTasks[SelectedSurfaceIndex];
1338   Объявляет — FSurfaceGenerationResult SurfaceGenerationResult = SurfaceTask.GetResult();
1340   Объявляет — const FirstPassGenerator::FSurface& SurfaceData = FirstPass.Surfaces[SurfaceIndices[SelectedSurfaceIndex]];
1342   Если (!SurfaceGenerationResult.MaterialOp || !SurfaceData.ResultMeshOp)
1344     Переходит к следующей итерации — continue;
1347   Объявляет — const uint32 SurfaceId = GetTypeHash(SurfaceGenerationResult.SharedSurfaceGuid);
1349   Объявляет — FSurfaceOpsKey SurfaceOpsKey(SurfaceId, SurfaceData.ResultMeshOp, SurfaceData.FinalCondition);
1350   Если (GeneratedOps.Find(SurfaceOpsKey) != INDEX_NONE)
1352     Переходит к следующей итерации — continue;
1355   Вызывает GeneratedOps.Add(SurfaceOpsKey)
1357   Объявляет — Ptr<ASTOp> MaterialOp = SurfaceGenerationResult.MaterialOp;
1359   Если (SurfaceData.FinalCondition)
1361     Объявляет — Ptr<ASTOpConditional> Op = new ASTOpConditional();
1362     Записывает в Op->type значение EOpType::MI_CONDITIONAL
1363     Записывает в Op->no значение nullptr
1364     Записывает в Op->yes значение MaterialOp
1365     Записывает в Op->condition значение SurfaceData.FinalCondition
1366     Записывает в MaterialOp значение Op
1369   Объявляет — FLODGenerationResult::FMaterialSlot MaterialSlot;
1370   Записывает в MaterialSlot.Material значение MaterialOp
1371   Записывает в MaterialSlot.SlotName значение SurfaceData.Node->Name
1372   Записывает в MaterialSlot.Id значение SurfaceId > 0 ? SurfaceId : 1
1373   Записывает в MaterialSlot.ExternalId значение SurfaceData.Node->ExternalId
1375   Вызывает Result.MaterialSlots.Add(MaterialSlot)
1378   Объявляет — Ptr<ASTOp> MeshOp;
1380   Объявляет — Ptr<ASTOpMeshSetMaterialSlotId> MeshAddSlotIdOp = new ASTOpMeshSetMaterialSlotId();
1381   Записывает в MeshAddSlotIdOp->Mesh значение SurfaceData.ResultMeshOp
1382   Записывает в MeshAddSlotIdOp->MaterialSlotId значение MaterialSlot.Id
1383   Записывает в MeshOp значение MeshAddSlotIdOp
1385   Если (SurfaceData.FinalCondition)
1387     Объявляет — Ptr<ASTOpConditional> op = new ASTOpConditional();
1388     Записывает в op->type значение EOpType::ME_CONDITIONAL
1389     Записывает в op->no значение nullptr
1390     Записывает в op->yes значение MeshOp
1391     Записывает в op->condition значение SurfaceData.FinalCondition
1392     Записывает в MeshOp значение op
1395   Вызывает LODOp->Meshes.Add(ASTChild(LODOp, MeshOp))
1397   Записывает в Result.LODOp значение LODOp
1400 Возвращает Result
```

<a id="sym-531923"></a>

## UE::Mutable::Private::CodeGenerator::GenerateLOD::__anon812997bb0402::FSurfaceOpsKey::operator ==

Plugins/Mutable/Source/MutableTools/Private/MuT/CodeGenerator.cpp, строка 1329 · prototype

```
bool UE::Mutable::Private::CodeGenerator::GenerateLOD::__anon812997bb0402::FSurfaceOpsKey::operator ==(const FSurfaceOpsKey & Other) const
```

Явное объявление · строки 1329–1329

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-531924"></a>

## UE::Mutable::Private::CodeGenerator::GenerateObject_New

Plugins/Mutable/Source/MutableTools/Private/MuT/CodeGenerator.cpp, строка 1409 · function

```
void UE::Mutable::Private::CodeGenerator::GenerateObject_New(const FObjectGenerationOptions & Options,FObjectGenerationResult & OutResult,const NodeObjectNew * InNode)
```

AST · строки 1409–1552

```
1411 Вызывает MUTABLE_CPUPROFILER_SCOPE(NodeObjectNew)
1414 Объявляет — bool bIsChildObject = Options.ParentObjectNode != nullptr;
1417 Объявляет — FObjectGenerationOptions ChildOptions = Options;
1418 Записывает в ChildOptions.ParentObjectNode значение InNode
1421 Цикл — for ( int32 ChildIndex=0; ChildIndex < InNode->Children.Num(); ++ChildIndex)
1423   Если ( const NodeObject* pChildNode = InNode->Children[ChildIndex].get() )
1426     Объявляет — FObjectGenerationOptions ThisChildOptions = ChildOptions;
1427     Если (!ThisChildOptions.CurrentObjectCondition)
1431       Записывает в ThisChildOptions.CurrentObjectCondition значение new ASTOpConstantBool(true)
1435     Объявляет — FObjectGenerationResult ThisResult;
1436     Вызывает GenerateObject(ThisChildOptions, ThisResult, pChildNode)
1437     Вызывает OutResult.AdditionalComponents.Append(ThisResult.AdditionalComponents)
1442 Объявляет — Ptr<ASTOp> LastCompOp;
1443 Объявляет — Ptr<ASTOp> PlaceholderOp;
1444 Если (bIsChildObject)
1446   Записывает в PlaceholderOp значение new ASTOpEntry
1447   Записывает в LastCompOp значение PlaceholderOp
1451 Цикл — for ( int32 ComponentIndex=0; ComponentIndex < InNode->Components.Num(); ++ComponentIndex)
1453   Объявляет — const NodeComponent* ComponentNode = InNode->Components[ComponentIndex].get();
1454   Если (ComponentNode)
1456     Объявляет — FComponentGenerationOptions ComponentOptions( Options, LastCompOp );
1457     Объявляет — FGenericGenerationResult ComponentResult;
1458     Вызывает GenerateComponent(ComponentOptions, ComponentResult, ComponentNode)
1459     Записывает в LastCompOp значение ComponentResult.Op
1464 Если (LastCompOp == PlaceholderOp)
1466   Записывает в LastCompOp значение nullptr
1467   Записывает в PlaceholderOp значение nullptr
1471 Объявляет — FObjectGenerationResult::FAdditionalComponentKey ThisKey;
1472 Записывает в ThisKey.ObjectNode значение InNode
1473 Объявляет — TArray<TArray<FObjectGenerationResult::FAdditionalComponentData>> MultiAdditionalComponents;
1474 Вызывает OutResult.AdditionalComponents.MultiFind(ThisKey, MultiAdditionalComponents, true)
1476 Если (!MultiAdditionalComponents.IsEmpty())
1478   Перебор — for (TArray<FObjectGenerationResult::FAdditionalComponentData> ThisAdditionalComponents : MultiAdditionalComponents)
1480     Перебор — for (const FObjectGenerationResult::FAdditionalComponentData& Additional : ThisAdditionalComponents)
1482       Вызывает check(Additional.PlaceholderOp)
1483       Вызывает ASTOp::Replace(Additional.PlaceholderOp, LastCompOp)
1484       Записывает в LastCompOp значение Additional.ComponentOp
1490 Если (LastCompOp && bIsChildObject)
1492   Объявляет — FObjectGenerationResult::FAdditionalComponentKey ParentKey;
1493   Записывает в ParentKey.ObjectNode значение Options.ParentObjectNode
1495   Объявляет — FObjectGenerationResult::FAdditionalComponentData Data;
1496   Записывает в Data.ComponentOp значение LastCompOp
1497   Записывает в Data.PlaceholderOp значение PlaceholderOp
1498   Вызывает OutResult.AdditionalComponents.FindOrAdd(ParentKey).Add(Data)
1502 Перебор — for (const Ptr<NodeExtensionData>& Node : InNode->ExtensionDataNodes)
1504   Если (!Node.get())
1507     Переходит к следующей итерации — continue;
1510   Объявляет — FExtensionDataGenerationResult ChildResult;
1511   Вызывает GenerateExtensionData(ChildResult, Options, Node)
1513   Если (!ChildResult.Op.get())
1516     Переходит к следующей итерации — continue;
1519   Объявляет — FConditionalExtensionDataOp& SavedOp = ConditionalExtensionDataOps.AddDefaulted_GetRef();
1520   Записывает в SavedOp.Condition значение Options.CurrentObjectCondition
1521   Записывает в SavedOp.ExtensionDataOp значение ChildResult.Op
1524 Объявляет — Ptr<ASTOp> RootOp = LastCompOp;
1526 Если (!Options.ParentObjectNode)
1528   Перебор — for (const FConditionalExtensionDataOp& SavedOp : ConditionalExtensionDataOps)
1530     Объявляет — Ptr<ASTOpAddExtensionData> ExtensionPinOp = new ASTOpAddExtensionData();
1531     Записывает в ExtensionPinOp->Instance значение ASTChild(ExtensionPinOp, RootOp)
1532     Записывает в ExtensionPinOp->ExtensionData значение ASTChild(ExtensionPinOp, SavedOp.ExtensionDataOp)
1534     Если (SavedOp.Condition.get())
1536       Объявляет — Ptr<ASTOpConditional> ConditionOp = new ASTOpConditional();
1537       Записывает в ConditionOp->type значение EOpType::IN_CONDITIONAL
1538       Записывает в ConditionOp->no значение RootOp
1539       Записывает в ConditionOp->yes значение ExtensionPinOp
1540       Записывает в ConditionOp->condition значение ASTChild(ConditionOp, SavedOp.Condition)
1542       Записывает в RootOp значение ConditionOp
1544     Иначе
1546       Записывает в RootOp значение ExtensionPinOp
1551 Записывает в OutResult.Op значение RootOp
```

<a id="sym-531925"></a>

## UE::Mutable::Private::CodeGenerator::GenerateObject_Group

Plugins/Mutable/Source/MutableTools/Private/MuT/CodeGenerator.cpp, строка 1555 · function

```
void UE::Mutable::Private::CodeGenerator::GenerateObject_Group(const FObjectGenerationOptions & Options,FObjectGenerationResult & OutResult,const NodeObjectGroup * Node)
```

AST · строки 1555–1598

```
1557 Объявляет — TArray<FString> UsedNames;
1560 Цикл — for ( int32 ChildIndex=0; ChildIndex < Node->Children.Num(); ++ChildIndex)
1562   Если ( const NodeObject* pChildNode = Node->Children[ChildIndex].get() )
1565     Объявляет — Ptr<ASTOp> ConditionOp;
1566     Объявляет — bool bFound = false;
1567     Цикл — for( int32 ObjectIndex = 0; !bFound && ObjectIndex<FirstPass.Objects.Num(); ObjectIndex++ )
1569       Объявляет — FirstPassGenerator::FObject& Candidate = FirstPass.Objects[ObjectIndex];
1570       Если (Candidate.Node == pChildNode)
1572         Записывает в bFound значение true
1573         Записывает в ConditionOp значение Candidate.Condition
1577     Объявляет — FObjectGenerationOptions ChildOptions = Options;
1578     Записывает в ChildOptions.CurrentObjectCondition значение ConditionOp
1581     Объявляет — FObjectGenerationResult ChildResult;
1582     Вызывает GenerateObject(ChildOptions, ChildResult, pChildNode )
1583     Вызывает OutResult.AdditionalComponents.Append(ChildResult.AdditionalComponents)
1586     Объявляет — FString ChildName = pChildNode->GetName();
1587     Если (UsedNames.Contains(ChildName))
1589       Объявляет — FString Msg = FString::Printf(TEXT("Object group has more than one children with the same name [%s]."), *ChildName );
1590       Вызывает ErrorLog->Add(Msg, ELMT_WARNING, Node->GetMessageContext())
1592     Иначе
1594       Вызывает UsedNames.Add(ChildName)
```

<a id="sym-531926"></a>

## UE::Mutable::Private::CodeGenerator::GenerateMissingBoolCode

Plugins/Mutable/Source/MutableTools/Private/MuT/CodeGenerator.cpp, строка 1602 · function

```
Ptr<ASTOp> UE::Mutable::Private::CodeGenerator::GenerateMissingBoolCode(const TCHAR * Where,bool Value,const void * ErrorContext)
```

AST · строки 1602–1616

```
1605 Объявляет — FString Msg = FString::Printf(TEXT("Required connection not found: %s"), Where);
1606 Вызывает ErrorLog->Add( Msg, ELMT_ERROR, ErrorContext)
1609 Объявляет — Ptr<NodeBoolConstant> pNode = new NodeBoolConstant();
1610 Записывает в pNode->Value значение Value
1612 Объявляет — FBoolGenerationResult ChildResult;
1613 Объявляет — FGenericGenerationOptions Options;
1614 Вызывает GenerateBool(ChildResult,Options, pNode )
1615 Возвращает ChildResult.op
```

<a id="sym-531927"></a>

## UE::Mutable::Private::CodeGenerator::GetModifiersFor

Plugins/Mutable/Source/MutableTools/Private/MuT/CodeGenerator.cpp, строка 1620 · function

```
void UE::Mutable::Private::CodeGenerator::GetModifiersFor(int32 ComponentId,const TArray<FString> & SurfaceTags,bool bModifiersForBeforeOperations,TArray<FirstPassGenerator::FModifier> & OutModifiers) const
```

AST · строки 1620–1700

```
1626 Вызывает MUTABLE_CPUPROFILER_SCOPE(GetModifiersFor)
1628 Если (SurfaceTags.IsEmpty())
1630   Завершает вызов без значения
1633 Перебор — for (const FirstPassGenerator::FModifier& Modifier: FirstPass.Modifiers)
1635   Если (!Modifier.Node)
1637     Переходит к следующей итерации — continue;
1641   Если (Modifier.Node->bApplyBeforeNormalOperations != bModifiersForBeforeOperations)
1643     Переходит к следующей итерации — continue;
1647   Если (Modifier.Node->RequiredComponentId>=0 && Modifier.Node->RequiredComponentId!=ComponentId)
1649     Переходит к следующей итерации — continue;
1653   Объявляет — bool bAlreadyAdded = OutModifiers.FindByPredicate( [&Modifier](const FirstPassGenerator::FModifier& c) {return c.Node == Modifier.Node; }) != nullptr;
1658   Если (bAlreadyAdded)
1660     Переходит к следующей итерации — continue;
1664   Объявляет — bool bApply = false;
1666   Выбор ветви — switch (Modifier.Node->MultipleTagsPolicy)
1668     Ветка EMutableMultipleTagPolicy::OnlyOneRequired
1670       Перебор — for (const FString& Tag: Modifier.Node->RequiredTags)
1672         Если (SurfaceTags.Contains(Tag))
1674           Записывает в bApply значение true
1675           Выходит из ближайшего цикла или switch — break;
1678       Выходит из ближайшего цикла или switch — break;
1681     Ветка EMutableMultipleTagPolicy::AllRequired
1683       Записывает в bApply значение !Modifier.Node->RequiredTags.IsEmpty()
1684       Перебор — for (const FString& Tag : Modifier.Node->RequiredTags)
1686         Если (!SurfaceTags.Contains(Tag))
1688           Записывает в bApply значение false
1689           Выходит из ближайшего цикла или switch — break;
1695   Если (bApply)
1697     Вызывает OutModifiers.Add(Modifier)
```

<a id="sym-531928"></a>

## UE::Mutable::Private::CodeGenerator::GetModifiersFor::__anon812997bb0502

Plugins/Mutable/Source/MutableTools/Private/MuT/CodeGenerator.cpp, строка 1654 · function

```
UE::Mutable::Private::CodeGenerator::GetModifiersFor::__anon812997bb0502(const FirstPassGenerator::FModifier& c)
```

Лямбда AST · строки 1654–1654

```
1654 Захват лямбды — [&Modifier]
1654 Возвращает c.Node == Modifier.Node
```

<a id="sym-531929"></a>

## UE::Mutable::Private::CodeGenerator::ApplyMeshModifiers

Plugins/Mutable/Source/MutableTools/Private/MuT/CodeGenerator.cpp, строка 1703 · function

```
FMeshTask UE::Mutable::Private::CodeGenerator::ApplyMeshModifiers(const TArray<FirstPassGenerator::FModifier> & Modifiers,const FMeshGenerationStaticOptions & StaticOptions,FMeshOptionsTask Options,FMeshTask BaseTask,FGuid BaseSurfaceGuid,const void * ErrorContext,const NodeMesh * OriginalMeshNode)
```

AST с фрагментами · строки 1703–2527

```
1712 Объявляет — FMeshTask LastMeshTask = BaseTask;
1713 Объявляет — FMeshTask PreModifiersTask = BaseTask;
1715 Объявляет — int32 CurrentLOD = StaticOptions.LODIndex;
1716 Вызывает check(CurrentLOD>=0)
1719 Объявляет — int32 EditIndex = 0;
1720 Перебор — for (const FirstPassGenerator::FModifier& Modifier : Modifiers)
1722   Если (StaticOptions.ModifiersToIgnore.Contains(Modifier))
1725     Переходит к следующей итерации — continue;
1728   Если (Modifier.Node->GetType() == NodeSurfaceModifierSurfaceEdit::GetStaticType())
1730     Объявляет — const NodeSurfaceModifierSurfaceEdit* Edit = static_cast<const NodeSurfaceModifierSurfaceEdit*>(Modifier.Node);
1732     Объявляет — bool bAffectsCurrentLOD = Edit->LODs.IsValidIndex(CurrentLOD);
1733     Если (bAffectsCurrentLOD && Edit->LODs[CurrentLOD].MeshAdd)
1735       Объявляет — Ptr<NodeMesh> pAdd = Edit->LODs[CurrentLOD].MeshAdd;
1738       Объявляет — FMeshGenerationStaticOptions MergedMeshStaticOptions(StaticOptions);
1739       Записывает в MergedMeshStaticOptions.ActiveTags значение Edit->EnableTags
1740       Вызывает MergedMeshStaticOptions.ModifiersToIgnore.Add(Modifier)
1742       Объявляет — FMeshOptionsTask MergedMeshOptionsTask = UE::Tasks::Launch(TEXT("MutableMergedMeshOptions"), [Options, BaseSurfaceGuid, EditGuid = Edit->ModifierGuid, MergedMeshStaticOptions, this]() mutable { // This assumes that the lods are processed in order. FMeshGenerationDynamicOptions Result = Options.GetResult(); Result.bEnsureAllVerticesHaveLayoutBlock = false; UE::TUniqueLock Lock(ExtraLayoutsOptions.Mutex); check(BaseSurfaceGuid.IsValid() && EditGuid.IsValid()); FExtraLayoutsResultOptions::FExtraLayoutsKey ExtraLayoutKey; ExtraLayoutKey.BaseSurfaceGuid = BaseSurfaceGuid; ExtraLayoutKey.EditGuid = EditGuid; // Reuse layouts from previous LODs if possible. if (const FMeshGenerationResult::FExtraLayouts* ExtraLayouts = ExtraLayoutsOptions.Map.Find(ExtraLayoutKey)) { Result.OverrideLayouts = ExtraLayouts->GeneratedLayouts; } else { Result.OverrideLayouts.Empty(); } return Result; }, Options);
1771       Объявляет — FMeshTask AddBaseTask = GenerateMesh(MergedMeshStaticOptions, MergedMeshOptionsTask, pAdd);
1773       Объявляет — FMeshTask AddTask = UE::Tasks::Launch(TEXT("MutableMergedMeshAdd"), [AddBaseTask, LastMeshTask, ErrorLog=ErrorLog,Edit,ErrorContext]() mutable { FMeshGenerationResult AddResults = AddBaseTask.GetResult(); FMeshGenerationResult BaseMeshResult = LastMeshTask.GetResult(); // Warn about discrepancies on layout strategy between the added and the base int32 LayoutIndexThatHasBlocks = -1; { if (BaseMeshResult.GeneratedLayouts.Num() != AddResults.GeneratedLayouts.Num()) { // When extending a mesh section the added mesh section will use the layout strategy of the base one const FString Msg = FString::Printf(TEXT("Extended mesh section layout count is different than the mesh being extended.")); ErrorLog->Add(Msg, ELMT_INFO, Edit->GetMessageContext(), ErrorContext); } for (int32 LayoutIndex = 0; LayoutIndex < BaseMeshResult.GeneratedLayouts.Num(); ++LayoutIndex) { if (BaseMeshResult.GeneratedLayouts[LayoutIndex].Layout && BaseMeshResult.GeneratedLayouts[LayoutIndex].Layout->Strategy != EPackStrategy::Overlay) { LayoutIndexThatHasBlocks = LayoutIndex; } if (BaseMeshResult.GeneratedLayouts[LayoutIndex].Layout && AddResults.GeneratedLayouts.IsValidIndex(LayoutIndex) && AddResults.GeneratedLayouts[LayoutIndex].Layout && BaseMeshResult.GeneratedLayouts[LayoutIndex].Layout->Strategy != AddResults.GeneratedLayouts[LayoutIndex].Layout->Strategy) { // When extending a mesh section the added mesh section will use the layout strategy of the base one FString Msg = FString::Printf(TEXT("Extended mesh section layout [%d] is using a different strategy than the section being extended. The base strategy will be used."), LayoutIndex); ErrorLog->Add(Msg, ELMT_INFO, Edit->GetMessageContext(), ErrorContext); } } } // Add the operation to extract the relevant layout blocks if necessary // TODO: Handle multiple layouts defining blocks: what to extract? if (LayoutIndexThatHasBlocks >= 0) { Ptr<ASTOpMeshExtractLayoutBlocks> ExtractOp = new ASTOpMeshExtractLayoutBlocks(); ExtractOp->Source = AddResults.MeshOp; ExtractOp->LayoutIndex = LayoutIndexThatHasBlocks; AddResults.MeshOp = ExtractOp; } return AddResults; }, UE::Tasks::Prerequisites(AddBaseTask, LastMeshTask) );
1830       Объявляет — FMeshGenerationStaticOptions ModifierOptions(StaticOptions);
1831       Записывает в ModifierOptions.ActiveTags значение Edit->EnableTags
1832       Вызывает ModifierOptions.ModifiersToIgnore.AddUnique(Modifier)
1834       Объявляет — TArray<FirstPassGenerator::FModifier> ChildModifiers;
1835       Объявляет — constexpr bool bModifiersForBeforeOperations = false;
1836       Вызывает GetModifiersFor(StaticOptions.ComponentId, ModifierOptions.ActiveTags, bModifiersForBeforeOperations, ChildModifiers)
1838       Объявляет — FMeshTask AddWithModifiersTask = ApplyMeshModifiers(ChildModifiers, ModifierOptions, Options, AddTask, BaseSurfaceGuid, ErrorContext, nullptr);
1840       Записывает в LastMeshTask значение UE::Tasks::Launch(TEXT("MutableMeshMergeModifier"), [AddBaseTask, AddWithModifiersTask, LastMeshTask, Modifier, EditIndex, EditGuid = Edit->ModifierGuid]() mutable { FMeshGenerationResult AddResults = AddBaseTask.GetResult(); FMeshGenerationResult AddFinalResults = AddWithModifiersTask.GetResult(); FMeshGenerationResult LastMeshResults = LastMeshTask.GetResult(); FMeshGenerationResult::FExtraLayouts Data; Data.GeneratedLayouts = AddResults.GeneratedLayouts; Data.Condition = Modifier.FinalCondition; Data.MeshFragment = AddFinalResults.MeshOp; Data.EditGuid = EditGuid; if (LastMeshResults.ExtraMeshLayouts.Num() <= EditIndex) { LastMeshResults.ExtraMeshLayouts.SetNum(EditIndex+1); } LastMeshResults.ExtraMeshLayouts[EditIndex] = Data; Ptr<ASTOpMeshMerge> MergeOp = new ASTOpMeshMerge; MergeOp->Base = LastMeshResults.MeshOp; MergeOp->Added = AddFinalResults.MeshOp; // will merge the meshes under the same surface MergeOp->NewSurfaceID = 0; // Condition to apply if (Modifier.FinalCondition) { Ptr<ASTOpConditional> ConditionalOp = new ASTOpConditional(); ConditionalOp->type = EOpType::ME_CONDITIONAL; ConditionalOp->no = LastMeshResults.MeshOp; ConditionalOp->yes = MergeOp; ConditionalOp->condition = Modifier.FinalCondition; LastMeshResults.MeshOp = ConditionalOp; } else { LastMeshResults.MeshOp = MergeOp; } return LastMeshResults; }, UE::Tasks::Prerequisites(AddWithModifiersTask, LastMeshTask) )
1885     Операция — ++EditIndex
1892 Перебор — for (const FirstPassGenerator::FModifier& Modifier : Modifiers)
1894   Если (StaticOptions.ModifiersToIgnore.Contains(Modifier))
1897     Переходит к следующей итерации — continue;
1900   Если (Modifier.Node->GetType() == NodeSurfaceModifierSurfaceEdit::GetStaticType())
1902     Объявляет — const NodeSurfaceModifierSurfaceEdit* Edit = static_cast<const NodeSurfaceModifierSurfaceEdit*>(Modifier.Node);
1904     Объявляет — bool bAffectsCurrentLOD = Edit->LODs.IsValidIndex(CurrentLOD);
1910     Если (bAffectsCurrentLOD && Edit->LODs[CurrentLOD].MeshRemove)
1912       Объявляет — Ptr<NodeMesh> MeshRemove = Edit->LODs[CurrentLOD].MeshRemove;
1914       Объявляет — FMeshGenerationStaticOptions RemoveMeshStaticOptions(StaticOptions);
1915       Записывает в RemoveMeshStaticOptions.ActiveTags значение Edit->EnableTags
1916       Вызывает RemoveMeshStaticOptions.ModifiersToIgnore.Add(Modifier)
1918       Объявляет — FMeshGenerationDynamicOptions RemoveMeshDynamicOptions;
1919       Записывает в RemoveMeshDynamicOptions.bLayouts значение false
1921       Объявляет — FMeshTask RemoveMeshTask = GenerateMesh(RemoveMeshStaticOptions,UE::Tasks::MakeCompletedTask<FMeshGenerationDynamicOptions>(RemoveMeshDynamicOptions), MeshRemove);
1923       Записывает в LastMeshTask значение UE::Tasks::Launch(TEXT("MutableMeshMergeModifier"), [RemoveMeshTask, LastMeshTask, PreModifiersTask, Edit, Modifier]() mutable { FMeshGenerationResult RemoveResults = RemoveMeshTask.GetResult(); FMeshGenerationResult LastMeshResults = LastMeshTask.GetResult(); FMeshGenerationResult BaseResults = PreModifiersTask.GetResult(); Ptr<ASTOpMeshMaskDiff> MaskOp = new ASTOpMeshMaskDiff; // By default, remove from the base Ptr<ASTOp> RemoveFrom = BaseResults.BaseMeshOp; MaskOp->Source = RemoveFrom; MaskOp->Fragment = RemoveResults.MeshOp; Ptr<ASTOpMeshRemoveMask> RemoveOp = new ASTOpMeshRemoveMask(); RemoveOp->source = LastMeshResults.MeshOp; RemoveOp->FaceCullStrategy = Edit->FaceCullStrategy; RemoveOp->AddRemove(Modifier.FinalCondition, MaskOp); LastMeshResults.MeshOp = RemoveOp; return LastMeshResults; }, UE::Tasks::Prerequisites(RemoveMeshTask, LastMeshTask) )
1954 Перебор — for (const FirstPassGenerator::FModifier& Modifier : Modifiers)
1956   Если (StaticOptions.ModifiersToIgnore.Contains(Modifier))
1959     Переходит к следующей итерации — continue;
1962   Если (Modifier.Node->GetType() == NodeSurfaceModifierSurfaceEdit::GetStaticType())
1964     Объявляет — const NodeSurfaceModifierSurfaceEdit* Edit = static_cast<const NodeSurfaceModifierSurfaceEdit*>(Modifier.Node);
1965     Если (Edit->MeshMorph.IsEmpty())
1967       Переходит к следующей итерации — continue;
1970     Вызывает check(OriginalMeshNode)
1973     Объявляет — TSharedPtr< TManagedPtr<FMesh> > ResolveMorphedMesh = MakeShared<TManagedPtr<FMesh>>();
1975     Объявляет — UE::Tasks::FTask TargetMeshTask;
1976     Если (OriginalMeshNode->GetType() == NodeMeshConstant::GetStaticType())
1978       Объявляет — FMesh* OriginalMesh = static_cast<const NodeMeshConstant*>(OriginalMeshNode)->Value.Get();
1979       Вызывает check(OriginalMesh->IsReference())
1980       Объявляет — PASSTHROUGH_ID OriginalMeshID = OriginalMesh->PassthroughObject.GetId();
1982       Объявляет — bool bRunImmediatlyIfPossible = IsInGameThread();
1983       Записывает в TargetMeshTask значение CompilerOptions->OptimisationOptions.ReferencedMeshResourceProvider( OriginalMeshID, Edit->MeshMorph, ResolveMorphedMesh, bRunImmediatlyIfPossible )
1989     Иначе
1991       Вызывает check(OriginalMeshNode->GetType() == NodeMeshSkeletalMeshObjectBreak::GetStaticType())
1992       Записывает в TargetMeshTask значение UE::Tasks::MakeCompletedTask<void>()
1995     Операция — check(TargetMeshTask.IsValid()) // Factor Ptr<ASTOp> FactorOp
1999     Если (Edit->MorphFactor)
2001       Объявляет — FScalarGenerationResult ChildResult;
2002       Вызывает GenerateScalar(ChildResult, StaticOptions, Edit->MorphFactor)
2003       Записывает в FactorOp значение ChildResult.op
2005     Иначе
2007       Объявляет — Ptr<NodeScalarConstant> auxNode = new NodeScalarConstant();
2008       Записывает в auxNode->Value значение 1.0f
2010       Объявляет — FScalarGenerationResult ChildResult;
2011       Вызывает GenerateScalar(ChildResult, StaticOptions, auxNode)
2012       Записывает в FactorOp значение ChildResult.op
2015     Объявляет — Ptr<const NodeMesh> OriginalMeshCopy = OriginalMeshNode;
2016     Записывает в LastMeshTask значение UE::Tasks::Launch(TEXT("MutableMeshMorphModifier"), [TargetMeshTask, LastMeshTask, PreModifiersTask, Edit, Modifier, ResolveMorphedMesh, FactorOp, CompilerOptions=CompilerOptions, OriginalMeshCopy]() mutable { FMeshGenerationResult LastMeshResults = LastMeshTask.GetResult(); FMeshGenerationResult BaseResults = PreModifiersTask.GetResult(); { Ptr<ASTOpMeshMorph> MorphOp; if (OriginalMeshCopy->GetType() == NodeMeshConstant::GetStaticType()) { MorphOp = new ASTOpMeshMorph(); // Morph operation { MorphOp->Base = LastMeshResults.MeshOp; MorphOp->Factor = FactorOp; MorphOp->Name = FName(*Edit->MeshMorph); } } else { check(OriginalMeshCopy->GetType() == NodeMeshSkeletalMeshObjectBreak::GetStaticType()); MorphOp = new ASTOpMeshMorph(); MorphOp->Base = LastMeshResults.MeshOp; MorphOp->Factor = FactorOp; MorphOp->Name = FName(*Edit->MeshMorph); } // Condition to apply the morph if (Modifier.FinalCondition) { Ptr<ASTOpConditional> ConditionalOp = new ASTOpConditional(); ConditionalOp->type = EOpType::ME_CONDITIONAL; ConditionalOp->no = LastMeshResults.MeshOp; ConditionalOp->yes = MorphOp; ConditionalOp->condition = Modifier.FinalCondition; LastMeshResults.MeshOp = ConditionalOp; } else { LastMeshResults.MeshOp = MorphOp; } } return LastMeshResults; }, UE::Tasks::Prerequisites(TargetMeshTask, LastMeshTask) )
2070 Перебор — for (const FirstPassGenerator::FModifier& Modifier : Modifiers)
2072   Если (StaticOptions.ModifiersToIgnore.Contains(Modifier))
2075     Переходит к следующей итерации — continue;
2078   Если (Modifier.Node->GetType() == NodeSurfaceModifierMeshClipWithMesh::GetStaticType())
2080     Объявляет — const NodeSurfaceModifierMeshClipWithMesh* TypedClipNode = static_cast<const NodeSurfaceModifierMeshClipWithMesh*>(Modifier.Node);
2082     Объявляет — FMeshGenerationDynamicOptions RemoveMeshDynamicOptions;
2083     Записывает в RemoveMeshDynamicOptions.bLayouts значение false
2085     Объявляет — FMeshGenerationStaticOptions ClipStaticOptions(StaticOptions);
2086     Вызывает ClipStaticOptions.ModifiersToIgnore.AddUnique(Modifier)
2087     Вызывает ClipStaticOptions.ActiveTags.Empty()
2088     Объявляет — FMeshTask ClipMeshTask = GenerateMesh(ClipStaticOptions, UE::Tasks::MakeCompletedTask<FMeshGenerationDynamicOptions>(RemoveMeshDynamicOptions), TypedClipNode->ClipMesh);
2090     Записывает в LastMeshTask значение UE::Tasks::Launch(TEXT("MutableMeshMergeModifier"), [ClipMeshTask, LastMeshTask, PreModifiersTask, Modifier, TypedClipNode, ErrorLog=ErrorLog, ErrorContext]() mutable { FMeshGenerationResult ClipResults = ClipMeshTask.GetResult(); FMeshGenerationResult LastMeshResults = LastMeshTask.GetResult(); FMeshGenerationResult BaseResults = PreModifiersTask.GetResult(); if (!ClipResults.MeshOp) { ErrorLog->Add("Clip mesh has not been generated", ELMT_ERROR, ErrorContext); return LastMeshResults; } Ptr<ASTOpMeshMaskClipMesh> MaskOp = new ASTOpMeshMaskClipMesh(); MaskOp->source = BaseResults.MeshOp; MaskOp->clip = ClipResults.MeshOp; Ptr<ASTOpMeshRemoveMask> RemoveOp = new ASTOpMeshRemoveMask(); RemoveOp->source = LastMeshResults.MeshOp; RemoveOp->FaceCullStrategy = TypedClipNode->FaceCullStrategy; RemoveOp->AddRemove(Modifier.FinalCondition, MaskOp); LastMeshResults.MeshOp = RemoveOp; return LastMeshResults; }, UE::Tasks::Prerequisites(ClipMeshTask, LastMeshTask) )
2122 Перебор — for (const FirstPassGenerator::FModifier& Modifier : Modifiers)
2124   Если (StaticOptions.ModifiersToIgnore.Contains(Modifier))
2127     Переходит к следующей итерации — continue;
2130   Если (Modifier.Node->GetType() == NodeSurfaceModifierMeshClipWithUVMask::GetStaticType())
2135     Вызывает check(OriginalMeshNode)
2137     Объявляет — TSharedPtr< TManagedPtr<FMesh> > ResolveOriginalMesh = MakeShared<TManagedPtr<FMesh>>();
2139     Объявляет — UE::Tasks::FTask TargetMeshTask;
2140     Если (OriginalMeshNode->GetType() == NodeMeshConstant::GetStaticType())
2142       Объявляет — FMesh* OriginalMesh = static_cast<const NodeMeshConstant*>(OriginalMeshNode)->Value.Get();
2143       Вызывает check(OriginalMesh->IsReference())
2144       Объявляет — PASSTHROUGH_ID OriginalMeshID = OriginalMesh->PassthroughObject.GetId();
2146       Объявляет — bool bRunImmediatlyIfPossible = IsInGameThread();
2147       Объявляет — FString NoMorph;
2148       Записывает в TargetMeshTask значение CompilerOptions->OptimisationOptions.ReferencedMeshResourceProvider( OriginalMeshID, NoMorph, ResolveOriginalMesh, bRunImmediatlyIfPossible)
2154     Иначе
2156       Вызывает check(OriginalMeshNode->GetType() == NodeMeshSkeletalMeshObjectBreak::GetStaticType())
2157       Записывает в TargetMeshTask значение UE::Tasks::MakeCompletedTask<void>()
2160     Вызывает check(TargetMeshTask.IsValid())
2162     Объявляет — const NodeSurfaceModifierMeshClipWithUVMask* TypedClipNode = static_cast<const NodeSurfaceModifierMeshClipWithUVMask*>(Modifier.Node);
2164     Объявляет — Ptr<ASTOp> MaskImage;
2165     Объявляет — TManagedPtr<const FLayout> Layout;
2166     Если (TypedClipNode->ClipMask)
2168       Объявляет — FImageGenerationOptions ClipOptions(StaticOptions.ComponentId, StaticOptions.LODIndex);
2169       Записывает в ClipOptions.ImageLayoutStrategy значение CompilerOptions::TextureLayoutStrategy::None
2170       Записывает в ClipOptions.LayoutBlockId значение FLayoutBlock::InvalidBlockId
2171       Записывает в ClipOptions.GenericOptions.State значение StaticOptions.State
2173       Объявляет — FImageGenerationResult ClipMaskResult;
2174       Вызывает GenerateImage(ClipOptions, ClipMaskResult, TypedClipNode->ClipMask)
2177       Записывает в MaskImage значение GenerateImageFormat(ClipMaskResult.op, UE::Mutable::Private::EImageFormat::L_UByte)
2179     Иначе
2179       Если (TypedClipNode->ClipLayout)
2182         Записывает в Layout значение GenerateLayout(TypedClipNode->ClipLayout, 0)
2185     Объявляет — Ptr<const NodeMesh> OriginalMeshCopy = OriginalMeshNode;
2186     Записывает в LastMeshTask значение UE::Tasks::Launch(TEXT("MutableModifier"), [Layout, MaskImage, ResolveOriginalMesh, LastMeshTask, PreModifiersTask, Modifier, TypedClipNode, CompilerOptions = CompilerOptions, ErrorLog = ErrorLog, ErrorContext, OriginalMeshCopy]() mutable { FMeshGenerationResult LastMeshResults = LastMeshTask.GetResult(); FMeshGenerationResult BaseResults = PreModifiersTask.GetResult(); if (OriginalMeshCopy->GetType() == NodeMeshConstant::GetStaticType()) { TManagedPtr<FMesh> TargetMesh = *ResolveOriginalMesh; if (!TargetMesh) { return FMeshGenerationResult(); } Ptr<ASTOpConstantResource> UVMeshOp = new ASTOpConstantResource; UVMeshOp->Type = EOpType::ME_CONSTANT; UVMeshOp->SetValue(TargetMesh->Clone()); UVMeshOp->SourceDataDescriptor = static_cast<const NodeMeshConstant*>(OriginalMeshCopy.get())->SourceDataDescriptor; Ptr<ASTOpMeshMaskClipUVMask> MeshMaskAt = new ASTOpMeshMaskClipUVMask(); MeshMaskAt->Source = BaseResults.BaseMeshOp; MeshMaskAt->UVSource = UVMeshOp; MeshMaskAt->LayoutIndex = TypedClipNode->LayoutIndex; if (TypedClipNode->ClipMask) { MeshMaskAt->MaskImage = MaskImage; if (!MeshMaskAt->MaskImage) { ErrorLog->Add("Clip UV mask has not been generated", ELMT_ERROR, ErrorContext); return LastMeshResults; } } else if (TypedClipNode->ClipLayout) { Ptr<ASTOpConstantResource> LayoutOp = new ASTOpConstantResource(); LayoutOp->Type = EOpType::LA_CONSTANT; LayoutOp->SetValue(Layout); MeshMaskAt->MaskLayout = LayoutOp; } else { // No mask or layout specified to clip. Don't clip anything. return LastMeshResults; } if (MeshMaskAt) { Ptr<ASTOpMeshRemoveMask> RemoveOp = new ASTOpMeshRemoveMask(); RemoveOp->source = LastMeshResults.MeshOp; RemoveOp->FaceCullStrategy = TypedClipNode->FaceCullStrategy; RemoveOp->AddRemove(Modifier.FinalCondition, MeshMaskAt); LastMeshResults.MeshOp = RemoveOp; } return LastMeshResults; } else { ErrorLog->Add("NodeModifierMeshClipWithUVMask is not supported with mesh parameters, ignoring operation.", ELMT_WARNING, ErrorContext); return LastMeshResults; } }, UE::Tasks::Prerequisites(TargetMeshTask, LastMeshTask) )
2258 Перебор — for (const FirstPassGenerator::FModifier& Modifier : Modifiers)
2260   Если (StaticOptions.ModifiersToIgnore.Contains(Modifier))
2263     Переходит к следующей итерации — continue;
2266   Если (Modifier.Node->GetType() == NodeSurfaceModifierMeshClipMorphPlane::GetStaticType())
2268     Объявляет — const NodeSurfaceModifierMeshClipMorphPlane* TypedNode = static_cast<const NodeSurfaceModifierMeshClipMorphPlane*>(Modifier.Node);
2270     Записывает в LastMeshTask значение UE::Tasks::Launch(TEXT("MutableModifier"), [LastMeshTask, PreModifiersTask, Modifier, TypedNode]() mutable { FMeshGenerationResult LastMeshResults = LastMeshTask.GetResult(); FMeshGenerationResult BaseResults = PreModifiersTask.GetResult(); Ptr<ASTOpMeshClipMorphPlane> ClipOp = new ASTOpMeshClipMorphPlane(); ClipOp->Source = LastMeshResults.MeshOp; ClipOp->FaceCullStrategy = TypedNode->Parameters.FaceCullStrategy; // Morph to an ellipse { FShape MorphShape; MorphShape.type = (uint8)FShape::Type::Ellipse; MorphShape.position = TypedNode->Parameters.Origin; MorphShape.up = TypedNode->Parameters.Normal; // TODO: Move rotation to ellipse rotation reference base instead of passing it directly MorphShape.size = FVector3f(TypedNode->Parameters.Radius1, TypedNode->Parameters.Radius2, TypedNode->Parameters.Rotation); // Generate a "side" vector. // \todo: make generic and move to the vector class { // Generate vector perpendicular to normal for ellipse rotation reference base FVector3f AuxBase(0.f, 1.f, 0.f); if (FMath::Abs(FVector3f::DotProduct(TypedNode->Parameters.Normal, AuxBase)) > 0.95f) { AuxBase = FVector3f(0.f, 0.f, 1.f); } MorphShape.side = FVector3f::CrossProduct(TypedNode->Parameters.Normal, AuxBase); } ClipOp->MorphShape = MorphShape; } // Selection box ClipOp->VertexSelectionType = TypedNode->Parameters.VertexSelectionType; if (ClipOp->VertexSelectionType == EClipVertexSelectionType::Shape) { FShape SelectionShape; SelectionShape.type = (uint8)FShape::Type::AABox; SelectionShape.position = TypedNode->Parameters.SelectionBoxOrigin; SelectionShape.size = TypedNode->Parameters.SelectionBoxRadius; ClipOp->SelectionShape = SelectionShape; } else if (ClipOp->VertexSelectionType == EClipVertexSelectionType::BoneHierarchy) { ClipOp->VertexSelectionBone = TypedNode->Parameters.VertexSelectionBone; ClipOp->VertexSelectionBoneMaxRadius = TypedNode->Parameters.MaxEffectRadius; } ClipOp->Dist = TypedNode->Parameters.DistanceToPlane; ClipOp->Factor = TypedNode->Parameters.LinearityFactor; Ptr<ASTOpConditional> ConditionalOp = new ASTOpConditional(); ConditionalOp->type = EOpType::ME_CONDITIONAL; ConditionalOp->no = LastMeshResults.MeshOp; ConditionalOp->yes = ClipOp; ConditionalOp->condition = Modifier.FinalCondition; LastMeshResults.MeshOp = ConditionalOp; return LastMeshResults; }, UE::Tasks::Prerequisites(LastMeshTask) )
2341 Перебор — for (const FirstPassGenerator::FModifier& Modifier : Modifiers)
2343   Если (StaticOptions.ModifiersToIgnore.Contains(Modifier))
2346     Переходит к следующей итерации — continue;
2349   Если (Modifier.Node->GetType() == NodeSurfaceModifierMeshClipDeform::GetStaticType())
2351     Объявляет — const NodeSurfaceModifierMeshClipDeform* TypedClipNode = static_cast<const NodeSurfaceModifierMeshClipDeform*>(Modifier.Node);
2353     Объявляет — FMeshGenerationStaticOptions ClipStaticOptions(StaticOptions);
2354     Вызывает ClipStaticOptions.ActiveTags.Empty()
2355     Вызывает ClipStaticOptions.ModifiersToIgnore.AddUnique(Modifier)
2356     Объявляет — FMeshGenerationDynamicOptions ClipMeshDynamicOptions;
2357     Записывает в ClipMeshDynamicOptions.bLayouts значение false
2358     Объявляет — FMeshTask ClipMeshTask = GenerateMesh(ClipStaticOptions, UE::Tasks::MakeCompletedTask<FMeshGenerationDynamicOptions>(ClipMeshDynamicOptions), TypedClipNode->ClipMesh);
2360     Записывает в LastMeshTask значение UE::Tasks::Launch(TEXT("MutableMeshMergeModifier"), [ClipMeshTask, LastMeshTask, Modifier, TypedClipNode, ErrorLog = ErrorLog, ErrorContext]() mutable { FMeshGenerationResult ClipResults = ClipMeshTask.GetResult(); FMeshGenerationResult LastMeshResults = LastMeshTask.GetResult(); Ptr<ASTOpMeshBindShape> BindOp = new ASTOpMeshBindShape(); BindOp->Mesh = LastMeshResults.MeshOp; BindOp->Shape = ClipResults.MeshOp; BindOp->BindingMethod = static_cast<uint32>(TypedClipNode->BindingMethod); Ptr<ASTOpMeshClipDeform> ClipOp = new ASTOpMeshClipDeform(); ClipOp->FaceCullStrategy = TypedClipNode->FaceCullStrategy; ClipOp->ClipShape = ClipResults.MeshOp; ClipOp->Mesh = BindOp; if (!ClipOp->ClipShape) { ErrorLog->Add("Clip shape mesh has not been generated", ELMT_ERROR, ErrorContext); return LastMeshResults; } Ptr<ASTOpConditional> Op = new ASTOpConditional(); Op->type = EOpType::ME_CONDITIONAL; Op->no = LastMeshResults.MeshOp; Op->yes = ClipOp; Op->condition = Modifier.FinalCondition; LastMeshResults.MeshOp = Op; return LastMeshResults; }, UE::Tasks::Prerequisites(ClipMeshTask, LastMeshTask) )
2398 Перебор — for (const FirstPassGenerator::FModifier& Modifier : Modifiers)
2400   Если (StaticOptions.ModifiersToIgnore.Contains(Modifier))
2403     Переходит к следующей итерации — continue;
2406   Если (Modifier.Node->GetType()== NodeSurfaceModifierMeshTransformInMesh::GetStaticType())
2408     Объявляет — const NodeSurfaceModifierMeshTransformInMesh* TypedTransformNode = static_cast<const NodeSurfaceModifierMeshTransformInMesh*>(Modifier.Node);
2411     Если (!TypedTransformNode->MatrixNode)
2413       Вызывает ErrorLog->Add("Matrix has not been generated", ELMT_ERROR, ErrorContext)
2414       Переходит к следующей итерации — continue;
2416     Иначе
2416       Если (!TypedTransformNode->BoundingMesh)
2418         Вызывает ErrorLog->Add("Bounding mesh has not been generated", ELMT_ERROR, ErrorContext)
2419         Переходит к следующей итерации — continue;
2423     Объявляет — Ptr<ASTOp> MatrixOp;
2424     Объявляет — FMatrixGenerationResult ChildResult;
2425     Вызывает GenerateMatrix(ChildResult, StaticOptions, TypedTransformNode->MatrixNode)
2426     Записывает в MatrixOp значение ChildResult.op
2429     Объявляет — FMeshGenerationStaticOptions BoundingMeshStaticOptions(StaticOptions);
2430     Вызывает BoundingMeshStaticOptions.ActiveTags.Empty()
2431     Вызывает BoundingMeshStaticOptions.ModifiersToIgnore.AddUnique(Modifier)
2432     Объявляет — FMeshGenerationDynamicOptions BoundingMeshDynamicOptions;
2433     Записывает в BoundingMeshDynamicOptions.bLayouts значение false
2434     Объявляет — FMeshTask BoundingMeshTask = GenerateMesh(BoundingMeshStaticOptions, UE::Tasks::MakeCompletedTask<FMeshGenerationDynamicOptions>(BoundingMeshDynamicOptions), TypedTransformNode->BoundingMesh);
2436     Записывает в LastMeshTask значение UE::Tasks::Launch(TEXT("MutableMeshTransformWithBoundingMeshModifier"), [BoundingMeshTask, LastMeshTask, Modifier, MatrixOp, ErrorLog = ErrorLog, ErrorContext]() mutable { FMeshGenerationResult BoundingResults = BoundingMeshTask.GetResult(); FMeshGenerationResult LastMeshResults = LastMeshTask.GetResult(); Ptr<ASTOpMeshTransformWithBoundingMesh> TransformOp = new ASTOpMeshTransformWithBoundingMesh(); TransformOp->source = LastMeshResults.MeshOp; TransformOp->matrix = MatrixOp; TransformOp->boundingMesh = BoundingResults.MeshOp; if (TransformOp->boundingMesh) { ASTOp::EClosedMeshTest IsClosed = TransformOp->boundingMesh->IsClosedMesh(); if (IsClosed == ASTOp::EClosedMeshTest::No) { ErrorLog->Add("Mesh used for the mesh transformation is not closed.", ELMT_WARNING, ErrorContext); } } // Condition to apply the transform op if (Modifier.FinalCondition) { Ptr<ASTOpConditional> ConditionalOp = new ASTOpConditional(); ConditionalOp->type = EOpType::ME_CONDITIONAL; ConditionalOp->no = LastMeshResults.MeshOp; ConditionalOp->yes = TransformOp; ConditionalOp->condition = Modifier.FinalCondition; LastMeshResults.MeshOp = ConditionalOp; } else { LastMeshResults.MeshOp = TransformOp; } return LastMeshResults; }, UE::Tasks::Prerequisites(BoundingMeshTask, LastMeshTask) )
2477   Иначе
2477     Если (Modifier.Node->GetType() == NodeSurfaceModifierMeshTransformWithBone::GetStaticType())
2479       Объявляет — const NodeSurfaceModifierMeshTransformWithBone* TypedTransformNode = static_cast<const NodeSurfaceModifierMeshTransformWithBone*>(Modifier.Node);
2482       Если (TypedTransformNode->MatrixNode)
2485         Объявляет — Ptr<ASTOp> MatrixOp;
2486         Объявляет — FMatrixGenerationResult ChildResult;
2487         Вызывает GenerateMatrix(ChildResult, StaticOptions, TypedTransformNode->MatrixNode)
2488         Записывает в MatrixOp значение ChildResult.op
2491         Записывает в LastMeshTask значение UE::Tasks::Launch(TEXT("MutableMeshTransformWithBoneModifier"), [LastMeshTask, Modifier, MatrixOp, BoneName = TypedTransformNode->BoneName, ThresholdFactor = TypedTransformNode->ThresholdFactor, ErrorLog = ErrorLog, ErrorContext]() mutable { FMeshGenerationResult LastMeshResults = LastMeshTask.GetResult(); Ptr<ASTOpMeshTransformWithBone> TransformOp = new ASTOpMeshTransformWithBone(); TransformOp->SourceMesh = LastMeshResults.MeshOp; TransformOp->Matrix = MatrixOp; TransformOp->BoneName = BoneName; TransformOp->ThresholdFactor = ThresholdFactor; // Condition to apply the transform op if (Modifier.FinalCondition) { Ptr<ASTOpConditional> ConditionalOp = new ASTOpConditional(); ConditionalOp->type = EOpType::ME_CONDITIONAL; ConditionalOp->no = LastMeshResults.MeshOp; ConditionalOp->yes = TransformOp; ConditionalOp->condition = Modifier.FinalCondition; LastMeshResults.MeshOp = ConditionalOp; } else { LastMeshResults.MeshOp = TransformOp; } return LastMeshResults; }, UE::Tasks::Prerequisites(LastMeshTask) )
2526 Возвращает LastMeshTask
```

<a id="sym-531930"></a>

## UE::Mutable::Private::CodeGenerator::ApplyMeshModifiers::__anon812997bb0602

Plugins/Mutable/Source/MutableTools/Private/MuT/CodeGenerator.cpp, строка 1744 · function

```
UE::Mutable::Private::CodeGenerator::ApplyMeshModifiers::__anon812997bb0602()
```

Лямбда AST · строки 1744–1768

```
1743 Захват лямбды — [Options, BaseSurfaceGuid, EditGuid = Edit->ModifierGuid, MergedMeshStaticOptions, this]
1747 Объявляет — FMeshGenerationDynamicOptions Result = Options.GetResult();
1748 Записывает в Result.bEnsureAllVerticesHaveLayoutBlock значение false
1750 Объявляет — UE::TUniqueLock Lock(ExtraLayoutsOptions.Mutex);
1752 Вызывает check(BaseSurfaceGuid.IsValid() && EditGuid.IsValid())
1753 Объявляет — FExtraLayoutsResultOptions::FExtraLayoutsKey ExtraLayoutKey;
1754 Записывает в ExtraLayoutKey.BaseSurfaceGuid значение BaseSurfaceGuid
1755 Записывает в ExtraLayoutKey.EditGuid значение EditGuid
1758 Если (const FMeshGenerationResult::FExtraLayouts* ExtraLayouts = ExtraLayoutsOptions.Map.Find(ExtraLayoutKey))
1760   Записывает в Result.OverrideLayouts значение ExtraLayouts->GeneratedLayouts
1762 Иначе
1764   Вызывает Result.OverrideLayouts.Empty()
1767 Возвращает Result
```

<a id="sym-531931"></a>

## UE::Mutable::Private::CodeGenerator::ApplyMeshModifiers::__anon812997bb0702

Plugins/Mutable/Source/MutableTools/Private/MuT/CodeGenerator.cpp, строка 1775 · function

```
UE::Mutable::Private::CodeGenerator::ApplyMeshModifiers::__anon812997bb0702()
```

Лямбда AST · строки 1775–1825

```
1774 Захват лямбды — [AddBaseTask, LastMeshTask, ErrorLog=ErrorLog,Edit,ErrorContext]
1776 Объявляет — FMeshGenerationResult AddResults = AddBaseTask.GetResult();
1777 Объявляет — FMeshGenerationResult BaseMeshResult = LastMeshTask.GetResult();
1780 Объявляет — int32 LayoutIndexThatHasBlocks = -1;
1782 Если (BaseMeshResult.GeneratedLayouts.Num() != AddResults.GeneratedLayouts.Num())
1785   Объявляет — const FString Msg = FString::Printf(TEXT("Extended mesh section layout count is different than the mesh being extended."));
1786   Вызывает ErrorLog->Add(Msg, ELMT_INFO, Edit->GetMessageContext(), ErrorContext)
1789 Цикл — for (int32 LayoutIndex = 0; LayoutIndex < BaseMeshResult.GeneratedLayouts.Num(); ++LayoutIndex)
1791   Если (BaseMeshResult.GeneratedLayouts[LayoutIndex].Layout && BaseMeshResult.GeneratedLayouts[LayoutIndex].Layout->Strategy != EPackStrategy::Overlay)
1795     Записывает в LayoutIndexThatHasBlocks значение LayoutIndex
1798   Если (BaseMeshResult.GeneratedLayouts[LayoutIndex].Layout && AddResults.GeneratedLayouts.IsValidIndex(LayoutIndex) && AddResults.GeneratedLayouts[LayoutIndex].Layout && BaseMeshResult.GeneratedLayouts[LayoutIndex].Layout->Strategy != AddResults.GeneratedLayouts[LayoutIndex].Layout->Strategy)
1807     Объявляет — FString Msg = FString::Printf(TEXT("Extended mesh section layout [%d] is using a different strategy than the section being extended. The base strategy will be used."), LayoutIndex);
1808     Вызывает ErrorLog->Add(Msg, ELMT_INFO, Edit->GetMessageContext(), ErrorContext)
1815 Если (LayoutIndexThatHasBlocks >= 0)
1817   Объявляет — Ptr<ASTOpMeshExtractLayoutBlocks> ExtractOp = new ASTOpMeshExtractLayoutBlocks();
1818   Записывает в ExtractOp->Source значение AddResults.MeshOp
1819   Записывает в ExtractOp->LayoutIndex значение LayoutIndexThatHasBlocks
1821   Записывает в AddResults.MeshOp значение ExtractOp
1824 Возвращает AddResults
```

<a id="sym-531932"></a>

## UE::Mutable::Private::CodeGenerator::ApplyMeshModifiers::__anon812997bb0802

Plugins/Mutable/Source/MutableTools/Private/MuT/CodeGenerator.cpp, строка 1842 · function

```
UE::Mutable::Private::CodeGenerator::ApplyMeshModifiers::__anon812997bb0802()
```

Лямбда AST · строки 1842–1880

```
1841 Захват лямбды — [AddBaseTask, AddWithModifiersTask, LastMeshTask, Modifier, EditIndex, EditGuid = Edit->ModifierGuid]
1843 Объявляет — FMeshGenerationResult AddResults = AddBaseTask.GetResult();
1844 Объявляет — FMeshGenerationResult AddFinalResults = AddWithModifiersTask.GetResult();
1845 Объявляет — FMeshGenerationResult LastMeshResults = LastMeshTask.GetResult();
1847 Объявляет — FMeshGenerationResult::FExtraLayouts Data;
1848 Записывает в Data.GeneratedLayouts значение AddResults.GeneratedLayouts
1849 Записывает в Data.Condition значение Modifier.FinalCondition
1850 Записывает в Data.MeshFragment значение AddFinalResults.MeshOp
1851 Записывает в Data.EditGuid значение EditGuid
1852 Если (LastMeshResults.ExtraMeshLayouts.Num() <= EditIndex)
1854   Вызывает LastMeshResults.ExtraMeshLayouts.SetNum(EditIndex+1)
1856 Записывает в LastMeshResults.ExtraMeshLayouts[EditIndex] значение Data
1858 Объявляет — Ptr<ASTOpMeshMerge> MergeOp = new ASTOpMeshMerge;
1859 Записывает в MergeOp->Base значение LastMeshResults.MeshOp
1860 Записывает в MergeOp->Added значение AddFinalResults.MeshOp
1862 Записывает в MergeOp->NewSurfaceID значение 0
1865 Если (Modifier.FinalCondition)
1867   Объявляет — Ptr<ASTOpConditional> ConditionalOp = new ASTOpConditional();
1868   Записывает в ConditionalOp->type значение EOpType::ME_CONDITIONAL
1869   Записывает в ConditionalOp->no значение LastMeshResults.MeshOp
1870   Записывает в ConditionalOp->yes значение MergeOp
1871   Записывает в ConditionalOp->condition значение Modifier.FinalCondition
1872   Записывает в LastMeshResults.MeshOp значение ConditionalOp
1874 Иначе
1876   Записывает в LastMeshResults.MeshOp значение MergeOp
1879 Возвращает LastMeshResults
```

<a id="sym-531933"></a>

## UE::Mutable::Private::CodeGenerator::ApplyMeshModifiers::__anon812997bb0902

Plugins/Mutable/Source/MutableTools/Private/MuT/CodeGenerator.cpp, строка 1925 · function

```
UE::Mutable::Private::CodeGenerator::ApplyMeshModifiers::__anon812997bb0902()
```

Лямбда AST · строки 1925–1945

```
1924 Захват лямбды — [RemoveMeshTask, LastMeshTask, PreModifiersTask, Edit, Modifier]
1926 Объявляет — FMeshGenerationResult RemoveResults = RemoveMeshTask.GetResult();
1927 Объявляет — FMeshGenerationResult LastMeshResults = LastMeshTask.GetResult();
1928 Объявляет — FMeshGenerationResult BaseResults = PreModifiersTask.GetResult();
1930 Объявляет — Ptr<ASTOpMeshMaskDiff> MaskOp = new ASTOpMeshMaskDiff;
1933 Объявляет — Ptr<ASTOp> RemoveFrom = BaseResults.BaseMeshOp;
1934 Записывает в MaskOp->Source значение RemoveFrom
1935 Записывает в MaskOp->Fragment значение RemoveResults.MeshOp
1937 Объявляет — Ptr<ASTOpMeshRemoveMask> RemoveOp = new ASTOpMeshRemoveMask();
1938 Записывает в RemoveOp->source значение LastMeshResults.MeshOp
1939 Записывает в RemoveOp->FaceCullStrategy значение Edit->FaceCullStrategy
1940 Вызывает RemoveOp->AddRemove(Modifier.FinalCondition, MaskOp)
1942 Записывает в LastMeshResults.MeshOp значение RemoveOp
1944 Возвращает LastMeshResults
```

<a id="sym-531934"></a>

## UE::Mutable::Private::CodeGenerator::ApplyMeshModifiers::__anon812997bb0a02

Plugins/Mutable/Source/MutableTools/Private/MuT/CodeGenerator.cpp, строка 2018 · function

```
UE::Mutable::Private::CodeGenerator::ApplyMeshModifiers::__anon812997bb0a02()
```

Лямбда AST · строки 2018–2062

```
2017 Захват лямбды — [TargetMeshTask, LastMeshTask, PreModifiersTask, Edit, Modifier, ResolveMorphedMesh, FactorOp, CompilerOptions=CompilerOptions, OriginalMeshCopy]
2019 Объявляет — FMeshGenerationResult LastMeshResults = LastMeshTask.GetResult();
2020 Объявляет — FMeshGenerationResult BaseResults = PreModifiersTask.GetResult();
2023 Объявляет — Ptr<ASTOpMeshMorph> MorphOp;
2024 Если (OriginalMeshCopy->GetType() == NodeMeshConstant::GetStaticType())
2026   Записывает в MorphOp значение new ASTOpMeshMorph()
2029   Записывает в MorphOp->Base значение LastMeshResults.MeshOp
2030   Записывает в MorphOp->Factor значение FactorOp
2031   Записывает в MorphOp->Name значение FName(*Edit->MeshMorph)
2034 Иначе
2036   Вызывает check(OriginalMeshCopy->GetType() == NodeMeshSkeletalMeshObjectBreak::GetStaticType())
2038   Записывает в MorphOp значение new ASTOpMeshMorph()
2040   Записывает в MorphOp->Base значение LastMeshResults.MeshOp
2041   Записывает в MorphOp->Factor значение FactorOp
2042   Записывает в MorphOp->Name значение FName(*Edit->MeshMorph)
2046 Если (Modifier.FinalCondition)
2048   Объявляет — Ptr<ASTOpConditional> ConditionalOp = new ASTOpConditional();
2049   Записывает в ConditionalOp->type значение EOpType::ME_CONDITIONAL
2050   Записывает в ConditionalOp->no значение LastMeshResults.MeshOp
2051   Записывает в ConditionalOp->yes значение MorphOp
2052   Записывает в ConditionalOp->condition значение Modifier.FinalCondition
2053   Записывает в LastMeshResults.MeshOp значение ConditionalOp
2055 Иначе
2057   Записывает в LastMeshResults.MeshOp значение MorphOp
2061 Возвращает LastMeshResults
```

<a id="sym-531935"></a>

## UE::Mutable::Private::CodeGenerator::ApplyMeshModifiers::__anon812997bb0b02

Plugins/Mutable/Source/MutableTools/Private/MuT/CodeGenerator.cpp, строка 2092 · function

```
UE::Mutable::Private::CodeGenerator::ApplyMeshModifiers::__anon812997bb0b02()
```

Лямбда AST · строки 2092–2115

```
2091 Захват лямбды — [ClipMeshTask, LastMeshTask, PreModifiersTask, Modifier, TypedClipNode, ErrorLog=ErrorLog, ErrorContext]
2093 Объявляет — FMeshGenerationResult ClipResults = ClipMeshTask.GetResult();
2094 Объявляет — FMeshGenerationResult LastMeshResults = LastMeshTask.GetResult();
2095 Объявляет — FMeshGenerationResult BaseResults = PreModifiersTask.GetResult();
2097 Если (!ClipResults.MeshOp)
2099   Вызывает ErrorLog->Add("Clip mesh has not been generated", ELMT_ERROR, ErrorContext)
2100   Возвращает LastMeshResults
2103 Объявляет — Ptr<ASTOpMeshMaskClipMesh> MaskOp = new ASTOpMeshMaskClipMesh();
2104 Записывает в MaskOp->source значение BaseResults.MeshOp
2105 Записывает в MaskOp->clip значение ClipResults.MeshOp
2107 Объявляет — Ptr<ASTOpMeshRemoveMask> RemoveOp = new ASTOpMeshRemoveMask();
2108 Записывает в RemoveOp->source значение LastMeshResults.MeshOp
2109 Записывает в RemoveOp->FaceCullStrategy значение TypedClipNode->FaceCullStrategy
2110 Вызывает RemoveOp->AddRemove(Modifier.FinalCondition, MaskOp)
2112 Записывает в LastMeshResults.MeshOp значение RemoveOp
2114 Возвращает LastMeshResults
```

<a id="sym-531936"></a>

## UE::Mutable::Private::CodeGenerator::ApplyMeshModifiers::__anon812997bb0c02

Plugins/Mutable/Source/MutableTools/Private/MuT/CodeGenerator.cpp, строка 2188 · function

```
UE::Mutable::Private::CodeGenerator::ApplyMeshModifiers::__anon812997bb0c02()
```

Лямбда AST · строки 2188–2251

```
2187 Захват лямбды — [Layout, MaskImage, ResolveOriginalMesh, LastMeshTask, PreModifiersTask, Modifier, TypedClipNode, CompilerOptions = CompilerOptions, ErrorLog = ErrorLog, ErrorContext, OriginalMeshCopy]
2189 Объявляет — FMeshGenerationResult LastMeshResults = LastMeshTask.GetResult();
2190 Объявляет — FMeshGenerationResult BaseResults = PreModifiersTask.GetResult();
2192 Если (OriginalMeshCopy->GetType() == NodeMeshConstant::GetStaticType())
2194   Объявляет — TManagedPtr<FMesh> TargetMesh = *ResolveOriginalMesh;
2195   Если (!TargetMesh)
2197     Возвращает FMeshGenerationResult()
2200   Объявляет — Ptr<ASTOpConstantResource> UVMeshOp = new ASTOpConstantResource;
2201   Записывает в UVMeshOp->Type значение EOpType::ME_CONSTANT
2202   Вызывает UVMeshOp->SetValue(TargetMesh->Clone())
2203   Записывает в UVMeshOp->SourceDataDescriptor значение static_cast<const NodeMeshConstant*>(OriginalMeshCopy.get())->SourceDataDescriptor
2205   Объявляет — Ptr<ASTOpMeshMaskClipUVMask> MeshMaskAt = new ASTOpMeshMaskClipUVMask();
2206   Записывает в MeshMaskAt->Source значение BaseResults.BaseMeshOp
2207   Записывает в MeshMaskAt->UVSource значение UVMeshOp
2208   Записывает в MeshMaskAt->LayoutIndex значение TypedClipNode->LayoutIndex
2210   Если (TypedClipNode->ClipMask)
2212     Записывает в MeshMaskAt->MaskImage значение MaskImage
2213     Если (!MeshMaskAt->MaskImage)
2215       Вызывает ErrorLog->Add("Clip UV mask has not been generated", ELMT_ERROR, ErrorContext)
2216       Возвращает LastMeshResults
2220   Иначе
2220     Если (TypedClipNode->ClipLayout)
2222       Объявляет — Ptr<ASTOpConstantResource> LayoutOp = new ASTOpConstantResource();
2223       Записывает в LayoutOp->Type значение EOpType::LA_CONSTANT
2224       Вызывает LayoutOp->SetValue(Layout)
2225       Записывает в MeshMaskAt->MaskLayout значение LayoutOp
2228     Иначе
2231       Возвращает LastMeshResults
2234   Если (MeshMaskAt)
2236     Объявляет — Ptr<ASTOpMeshRemoveMask> RemoveOp = new ASTOpMeshRemoveMask();
2237     Записывает в RemoveOp->source значение LastMeshResults.MeshOp
2238     Записывает в RemoveOp->FaceCullStrategy значение TypedClipNode->FaceCullStrategy
2239     Вызывает RemoveOp->AddRemove(Modifier.FinalCondition, MeshMaskAt)
2241     Записывает в LastMeshResults.MeshOp значение RemoveOp
2244   Возвращает LastMeshResults
2246 Иначе
2248   Вызывает ErrorLog->Add("NodeModifierMeshClipWithUVMask is not supported with mesh parameters, ignoring operation.", ELMT_WARNING, ErrorContext)
2249   Возвращает LastMeshResults
```

<a id="sym-531937"></a>

## UE::Mutable::Private::CodeGenerator::ApplyMeshModifiers::__anon812997bb0d02

Plugins/Mutable/Source/MutableTools/Private/MuT/CodeGenerator.cpp, строка 2272 · function

```
UE::Mutable::Private::CodeGenerator::ApplyMeshModifiers::__anon812997bb0d02()
```

Лямбда AST · строки 2272–2333

```
2271 Захват лямбды — [LastMeshTask, PreModifiersTask, Modifier, TypedNode]
2273 Объявляет — FMeshGenerationResult LastMeshResults = LastMeshTask.GetResult();
2274 Объявляет — FMeshGenerationResult BaseResults = PreModifiersTask.GetResult();
2276 Объявляет — Ptr<ASTOpMeshClipMorphPlane> ClipOp = new ASTOpMeshClipMorphPlane();
2277 Записывает в ClipOp->Source значение LastMeshResults.MeshOp
2278 Записывает в ClipOp->FaceCullStrategy значение TypedNode->Parameters.FaceCullStrategy
2282 Объявляет — FShape MorphShape;
2283 Записывает в MorphShape.type значение (uint8)FShape::Type::Ellipse
2284 Записывает в MorphShape.position значение TypedNode->Parameters.Origin
2285 Записывает в MorphShape.up значение TypedNode->Parameters.Normal
2287 Записывает в MorphShape.size значение FVector3f(TypedNode->Parameters.Radius1, TypedNode->Parameters.Radius2, TypedNode->Parameters.Rotation)
2293 Объявляет — FVector3f AuxBase(0.f, 1.f, 0.f);
2295 Если (FMath::Abs(FVector3f::DotProduct(TypedNode->Parameters.Normal, AuxBase)) > 0.95f)
2297   Записывает в AuxBase значение FVector3f(0.f, 0.f, 1.f)
2300 Записывает в MorphShape.side значение FVector3f::CrossProduct(TypedNode->Parameters.Normal, AuxBase)
2302 Записывает в ClipOp->MorphShape значение MorphShape
2306 Записывает в ClipOp->VertexSelectionType значение TypedNode->Parameters.VertexSelectionType
2307 Если (ClipOp->VertexSelectionType == EClipVertexSelectionType::Shape)
2309   Объявляет — FShape SelectionShape;
2310   Записывает в SelectionShape.type значение (uint8)FShape::Type::AABox
2311   Записывает в SelectionShape.position значение TypedNode->Parameters.SelectionBoxOrigin
2312   Записывает в SelectionShape.size значение TypedNode->Parameters.SelectionBoxRadius
2313   Записывает в ClipOp->SelectionShape значение SelectionShape
2315 Иначе
2315   Если (ClipOp->VertexSelectionType == EClipVertexSelectionType::BoneHierarchy)
2317     Записывает в ClipOp->VertexSelectionBone значение TypedNode->Parameters.VertexSelectionBone
2318     Записывает в ClipOp->VertexSelectionBoneMaxRadius значение TypedNode->Parameters.MaxEffectRadius
2321 Записывает в ClipOp->Dist значение TypedNode->Parameters.DistanceToPlane
2322 Записывает в ClipOp->Factor значение TypedNode->Parameters.LinearityFactor
2324 Объявляет — Ptr<ASTOpConditional> ConditionalOp = new ASTOpConditional();
2325 Записывает в ConditionalOp->type значение EOpType::ME_CONDITIONAL
2326 Записывает в ConditionalOp->no значение LastMeshResults.MeshOp
2327 Записывает в ConditionalOp->yes значение ClipOp
2328 Записывает в ConditionalOp->condition значение Modifier.FinalCondition
2330 Записывает в LastMeshResults.MeshOp значение ConditionalOp
2332 Возвращает LastMeshResults
```

<a id="sym-531938"></a>

## UE::Mutable::Private::CodeGenerator::ApplyMeshModifiers::__anon812997bb0e02

Plugins/Mutable/Source/MutableTools/Private/MuT/CodeGenerator.cpp, строка 2362 · function

```
UE::Mutable::Private::CodeGenerator::ApplyMeshModifiers::__anon812997bb0e02()
```

Лямбда AST · строки 2362–2391

```
2361 Захват лямбды — [ClipMeshTask, LastMeshTask, Modifier, TypedClipNode, ErrorLog = ErrorLog, ErrorContext]
2363 Объявляет — FMeshGenerationResult ClipResults = ClipMeshTask.GetResult();
2364 Объявляет — FMeshGenerationResult LastMeshResults = LastMeshTask.GetResult();
2366 Объявляет — Ptr<ASTOpMeshBindShape> BindOp = new ASTOpMeshBindShape();
2367 Записывает в BindOp->Mesh значение LastMeshResults.MeshOp
2368 Записывает в BindOp->Shape значение ClipResults.MeshOp
2369 Записывает в BindOp->BindingMethod значение static_cast<uint32>(TypedClipNode->BindingMethod)
2371 Объявляет — Ptr<ASTOpMeshClipDeform> ClipOp = new ASTOpMeshClipDeform();
2372 Записывает в ClipOp->FaceCullStrategy значение TypedClipNode->FaceCullStrategy
2373 Записывает в ClipOp->ClipShape значение ClipResults.MeshOp
2374 Записывает в ClipOp->Mesh значение BindOp
2376 Если (!ClipOp->ClipShape)
2378   Вызывает ErrorLog->Add("Clip shape mesh has not been generated", ELMT_ERROR, ErrorContext)
2379   Возвращает LastMeshResults
2382 Объявляет — Ptr<ASTOpConditional> Op = new ASTOpConditional();
2383 Записывает в Op->type значение EOpType::ME_CONDITIONAL
2384 Записывает в Op->no значение LastMeshResults.MeshOp
2385 Записывает в Op->yes значение ClipOp
2386 Записывает в Op->condition значение Modifier.FinalCondition
2388 Записывает в LastMeshResults.MeshOp значение Op
2390 Возвращает LastMeshResults
```

<a id="sym-531939"></a>

## UE::Mutable::Private::CodeGenerator::ApplyMeshModifiers::__anon812997bb0f02

Plugins/Mutable/Source/MutableTools/Private/MuT/CodeGenerator.cpp, строка 2438 · function

```
UE::Mutable::Private::CodeGenerator::ApplyMeshModifiers::__anon812997bb0f02()
```

Лямбда AST · строки 2438–2472

```
2437 Захват лямбды — [BoundingMeshTask, LastMeshTask, Modifier, MatrixOp, ErrorLog = ErrorLog, ErrorContext]
2439 Объявляет — FMeshGenerationResult BoundingResults = BoundingMeshTask.GetResult();
2440 Объявляет — FMeshGenerationResult LastMeshResults = LastMeshTask.GetResult();
2442 Объявляет — Ptr<ASTOpMeshTransformWithBoundingMesh> TransformOp = new ASTOpMeshTransformWithBoundingMesh();
2443 Записывает в TransformOp->source значение LastMeshResults.MeshOp
2444 Записывает в TransformOp->matrix значение MatrixOp
2445 Записывает в TransformOp->boundingMesh значение BoundingResults.MeshOp
2447 Если (TransformOp->boundingMesh)
2449   Объявляет — ASTOp::EClosedMeshTest IsClosed = TransformOp->boundingMesh->IsClosedMesh();
2450   Если (IsClosed == ASTOp::EClosedMeshTest::No)
2452     Вызывает ErrorLog->Add("Mesh used for the mesh transformation is not closed.", ELMT_WARNING, ErrorContext)
2457 Если (Modifier.FinalCondition)
2459   Объявляет — Ptr<ASTOpConditional> ConditionalOp = new ASTOpConditional();
2460   Записывает в ConditionalOp->type значение EOpType::ME_CONDITIONAL
2461   Записывает в ConditionalOp->no значение LastMeshResults.MeshOp
2462   Записывает в ConditionalOp->yes значение TransformOp
2463   Записывает в ConditionalOp->condition значение Modifier.FinalCondition
2464   Записывает в LastMeshResults.MeshOp значение ConditionalOp
2466 Иначе
2468   Записывает в LastMeshResults.MeshOp значение TransformOp
2471 Возвращает LastMeshResults
```

<a id="sym-531940"></a>

## UE::Mutable::Private::CodeGenerator::ApplyMeshModifiers::__anon812997bb1002

Plugins/Mutable/Source/MutableTools/Private/MuT/CodeGenerator.cpp, строка 2493 · function

```
UE::Mutable::Private::CodeGenerator::ApplyMeshModifiers::__anon812997bb1002()
```

Лямбда AST · строки 2493–2518

```
2492 Захват лямбды — [LastMeshTask, Modifier, MatrixOp, BoneName = TypedTransformNode->BoneName, ThresholdFactor = TypedTransformNode->ThresholdFactor, ErrorLog = ErrorLog, ErrorContext]
2494 Объявляет — FMeshGenerationResult LastMeshResults = LastMeshTask.GetResult();
2496 Объявляет — Ptr<ASTOpMeshTransformWithBone> TransformOp = new ASTOpMeshTransformWithBone();
2497 Записывает в TransformOp->SourceMesh значение LastMeshResults.MeshOp
2498 Записывает в TransformOp->Matrix значение MatrixOp
2499 Записывает в TransformOp->BoneName значение BoneName
2500 Записывает в TransformOp->ThresholdFactor значение ThresholdFactor
2503 Если (Modifier.FinalCondition)
2505   Объявляет — Ptr<ASTOpConditional> ConditionalOp = new ASTOpConditional();
2506   Записывает в ConditionalOp->type значение EOpType::ME_CONDITIONAL
2507   Записывает в ConditionalOp->no значение LastMeshResults.MeshOp
2508   Записывает в ConditionalOp->yes значение TransformOp
2509   Записывает в ConditionalOp->condition значение Modifier.FinalCondition
2510   Записывает в LastMeshResults.MeshOp значение ConditionalOp
2512 Иначе
2514   Записывает в LastMeshResults.MeshOp значение TransformOp
2517 Возвращает LastMeshResults
```

<a id="sym-531941"></a>

## UE::Mutable::Private::CodeGenerator::ApplyImageBlockModifiers

Plugins/Mutable/Source/MutableTools/Private/MuT/CodeGenerator.cpp, строка 2530 · function

```
Ptr<ASTOp> UE::Mutable::Private::CodeGenerator::ApplyImageBlockModifiers(const TArray<FirstPassGenerator::FModifier> & Modifiers,const FImageGenerationOptions & Options,Ptr<ASTOp> BaseImageOp,const FParameterKey & ImageParameterKey,FIntPoint GridSize,const FLayoutBlockDesc & LayoutBlockDesc,box<FIntVector2> RectInCells,const void * ErrorContext)
```

AST · строки 2530–2587

```
2539 Объявляет — Ptr<ASTOp> LastImageOp = BaseImageOp;
2540 Объявляет — int32 CurrentLOD = Options.LODIndex;
2543 Перебор — for (const FirstPassGenerator::FModifier& Modifier : Modifiers)
2545   Если (Modifier.Node->GetType() == NodeSurfaceModifierSurfaceEdit::GetStaticType())
2547     Объявляет — const NodeSurfaceModifierSurfaceEdit* Edit = static_cast<const NodeSurfaceModifierSurfaceEdit*>(Modifier.Node);
2549     Объявляет — bool bAffectsCurrentLOD = Edit->LODs.IsValidIndex(CurrentLOD);
2551     Если (!bAffectsCurrentLOD)
2553       Переходит к следующей итерации — continue;
2556     Объявляет — const NodeSurfaceModifierSurfaceEdit::FTexture* MatchingEdit = Edit->LODs[CurrentLOD].Textures.FindByPredicate( [&](const NodeSurfaceModifierSurfaceEdit::FTexture& Candidate) { return (Candidate.MaterialParameterKey == ImageParameterKey); });
2562     Если ( !MatchingEdit)
2564       Переходит к следующей итерации — continue;
2567     Если (MatchingEdit->PatchImage.get())
2570       Объявляет — TManagedPtr<FImage> PatchMask = GenerateImageBlockPatchMask(*MatchingEdit, GridSize, LayoutBlockDesc.BlockPixelsX, LayoutBlockDesc.BlockPixelsY, RectInCells);
2572       Если (PatchMask)
2574         Записывает в LastImageOp значение GenerateImageBlockPatch(LastImageOp, *MatchingEdit, PatchMask, Modifier.FinalCondition, Options)
2579   Иначе
2586 Возвращает LastImageOp
```

<a id="sym-531942"></a>

## UE::Mutable::Private::CodeGenerator::ApplyImageBlockModifiers::__anon812997bb1102

Plugins/Mutable/Source/MutableTools/Private/MuT/CodeGenerator.cpp, строка 2558 · function

```
UE::Mutable::Private::CodeGenerator::ApplyImageBlockModifiers::__anon812997bb1102(const NodeSurfaceModifierSurfaceEdit::FTexture& Candidate)
```

Лямбда AST · строки 2558–2560

```
2557 Захват лямбды — [&]
2559 Возвращает (Candidate.MaterialParameterKey == ImageParameterKey)
```

<a id="sym-531943"></a>

## UE::Mutable::Private::CodeGenerator::UpdateLayoutBlockDesc

Plugins/Mutable/Source/MutableTools/Private/MuT/CodeGenerator.cpp, строка 2590 · function

```
void UE::Mutable::Private::CodeGenerator::UpdateLayoutBlockDesc(CodeGenerator::FLayoutBlockDesc & Out,FImageDesc BlockDesc,FIntVector2 LayoutCellSize)
```

AST · строки 2590–2606

```
2592 Если (LayoutCellSize.X > 0 && LayoutCellSize.Y > 0)
2594   Если (Out.BlockPixelsX == 0)
2596     Записывает в Out.BlockPixelsX значение FMath::Max(1, BlockDesc.m_size[0] / LayoutCellSize[0])
2597     Записывает в Out.BlockPixelsY значение FMath::Max(1, BlockDesc.m_size[1] / LayoutCellSize[1])
2600   Если (Out.FinalFormat == EImageFormat::None)
2602     Записывает в Out.FinalFormat значение BlockDesc.m_format
2603     Записывает в Out.bBlocksHaveMips значение BlockDesc.m_lods > 1
```

<a id="sym-531944"></a>

## UE::Mutable::Private::CodeGenerator::ApplyImageExtendModifiers

Plugins/Mutable/Source/MutableTools/Private/MuT/CodeGenerator.cpp, строка 2609 · function

```
Ptr<ASTOp> UE::Mutable::Private::CodeGenerator::ApplyImageExtendModifiers(const TArray<FirstPassGenerator::FModifier> & Modifiers,const FMeshGenerationStaticOptions & Options,const FMeshGenerationResult & BaseMeshResults,Ptr<ASTOp> BaseImageOp,CompilerOptions::TextureLayoutStrategy ImageLayoutStrategy,int32 LayoutIndex,const FParameterKey & ImageParameterKey,FIntPoint GridSize,CodeGenerator::FLayoutBlockDesc & InOutLayoutBlockDesc,const void * ModifiedNodeErrorContext)
```

AST · строки 2609–2755

```
2621 Объявляет — Ptr<ASTOp> LastImageOp = BaseImageOp;
2623 Объявляет — int32 CurrentLOD = Options.LODIndex;
2624 Вызывает check(CurrentLOD >= 0)
2627 Объявляет — int32 EditIndex = 0;
2628 Перебор — for (const FirstPassGenerator::FModifier& Modifier : Modifiers)
2630   Если (Modifier.Node->GetType() == NodeSurfaceModifierSurfaceEdit::GetStaticType())
2632     Объявляет — const NodeSurfaceModifierSurfaceEdit* Edit = static_cast<const NodeSurfaceModifierSurfaceEdit*>(Modifier.Node);
2634     Объявляет — int32 ThisEditIndex = EditIndex;
2635     Операция — ++EditIndex
2637     Объявляет — bool bAffectsCurrentLOD = Edit->LODs.IsValidIndex(CurrentLOD);
2638     Если (!bAffectsCurrentLOD)
2640       Переходит к следующей итерации — continue;
2643     Объявляет — const NodeSurfaceModifierSurfaceEdit::FTexture* MatchingEdit = Edit->LODs[CurrentLOD].Textures.FindByPredicate( [&](const NodeSurfaceModifierSurfaceEdit::FTexture& Candidate) { return (Candidate.MaterialParameterKey == ImageParameterKey); });
2649     Если (!MatchingEdit || (MatchingEdit && !MatchingEdit->Extend) )
2651       Если (Edit->LODs[CurrentLOD].MeshAdd)
2654         Объявляет — FString Msg = FString::Printf(TEXT("Required texture [%s] is missing when trying to extend a mesh section."), *ImageParameterKey.ParameterName.ToString());
2656         Если (ImageParameterKey.LayerIndex >= 0)
2658           Записывает в Msg значение FString::Printf(TEXT("Required texture [%s - Layer %d] is missing when trying to extend a mesh section."), *ImageParameterKey.ParameterName.ToString(), ImageParameterKey.LayerIndex)
2661         Вызывает ErrorLog->Add(Msg, ELMT_INFO, Edit->GetMessageContext(), ModifiedNodeErrorContext)
2664       Переходит к следующей итерации — continue;
2667     Если (!BaseMeshResults.ExtraMeshLayouts.IsValidIndex(ThisEditIndex))
2669       Вызывает ErrorLog->Add(TEXT("Trying to extend a layout that doesn't exist."), ELMT_INFO, Edit->GetMessageContext(), ModifiedNodeErrorContext)
2670       Переходит к следующей итерации — continue;
2673     Объявляет — const TArray<FGeneratedLayout>& ExtraLayouts = BaseMeshResults.ExtraMeshLayouts[ThisEditIndex].GeneratedLayouts;
2675     Если (LayoutIndex >= ExtraLayouts.Num() || !ExtraLayouts[LayoutIndex].Layout)
2677       Вызывает ErrorLog->Add(TEXT("Trying to extend a layout that doesn't exist."), ELMT_INFO, Edit->GetMessageContext(), ModifiedNodeErrorContext)
2678       Переходит к следующей итерации — continue;
2681     Объявляет — TManagedPtr<const FLayout> ExtendLayout = ExtraLayouts[LayoutIndex].Layout;
2683     Объявляет — Ptr<ASTOp> LastBase = LastImageOp;
2685     Цикл — for (int32 BlockIndex = 0; BlockIndex < ExtendLayout->GetBlockCount(); ++BlockIndex)
2688       Объявляет — FImageGenerationOptions ImageOptions(Options.ComponentId,Options.LODIndex);
2689       Записывает в ImageOptions.GenericOptions.State значение Options.State
2690       Записывает в ImageOptions.ImageLayoutStrategy значение ImageLayoutStrategy
2691       Записывает в ImageOptions.GenericOptions.ActiveTags значение Edit->EnableTags
2692       Записывает в ImageOptions.RectSize значение { 0,0 }
2693       Записывает в ImageOptions.LayoutToApply значение ExtendLayout
2694       Записывает в ImageOptions.LayoutBlockId значение ExtendLayout->Blocks[BlockIndex].Id
2695       Объявляет — FImageGenerationResult ExtendResult;
2696       Вызывает GenerateImage(ImageOptions, ExtendResult, MatchingEdit->Extend)
2697       Объявляет — Ptr<ASTOp> FragmentOp = ExtendResult.op;
2700       Объявляет — box< FIntVector2 > RectInCells;
2701       Записывает в RectInCells.min значение ExtendLayout->Blocks[BlockIndex].Min
2702       Записывает в RectInCells.size значение ExtendLayout->Blocks[BlockIndex].Size
2704       Объявляет — FImageDesc ExtendDesc = FragmentOp->GetImageDesc();
2707       Вызывает UpdateLayoutBlockDesc(InOutLayoutBlockDesc, ExtendDesc, RectInCells.size)
2709       Если (CVarAllowMulticompose.GetValueOnAnyThread() && ExtendResult.bCanMulticompose)
2711         Записывает в LastBase значение GenerateImageMulticompose(LastBase, BaseMeshResults.LayoutOps[LayoutIndex], ImageOptions, MatchingEdit->Extend, ExtendLayout, InOutLayoutBlockDesc)
2712         Выходит из ближайшего цикла или switch — break;
2719       Объявляет — UE::Math::TIntVector2<int32> ExpectedSize;
2720       Записывает в ExpectedSize[0] значение InOutLayoutBlockDesc.BlockPixelsX * RectInCells.size[0]
2721       Записывает в ExpectedSize[1] значение InOutLayoutBlockDesc.BlockPixelsY * RectInCells.size[1]
2722       Записывает в FragmentOp значение GenerateImageSize(FragmentOp, ExpectedSize)
2725       Объявляет — Ptr<ASTOpImageCompose> ComposeOp = new ASTOpImageCompose();
2726       Записывает в ComposeOp->Layout значение BaseMeshResults.LayoutOps[LayoutIndex]
2727       Записывает в ComposeOp->Base значение LastBase
2728       Записывает в ComposeOp->BlockImage значение FragmentOp
2731       Вызывает check(ExtendLayout->Blocks[BlockIndex].Id != FLayoutBlock::InvalidBlockId)
2732       Записывает в ComposeOp->BlockId значение ExtendLayout->Blocks[BlockIndex].Id
2734       Записывает в LastBase значение ComposeOp
2738     Если (Modifier.FinalCondition)
2740       Объявляет — Ptr<ASTOpConditional> Op = new ASTOpConditional();
2741       Записывает в Op->type значение EOpType::IM_CONDITIONAL
2742       Записывает в Op->no значение LastImageOp
2743       Записывает в Op->yes значение LastBase
2744       Записывает в Op->condition значение Modifier.FinalCondition
2745       Записывает в LastImageOp значение Op
2747     Иначе
2749       Записывает в LastImageOp значение LastBase
2754 Возвращает LastImageOp
```

<a id="sym-531945"></a>

## UE::Mutable::Private::CodeGenerator::ApplyImageExtendModifiers::__anon812997bb1202

Plugins/Mutable/Source/MutableTools/Private/MuT/CodeGenerator.cpp, строка 2645 · function

```
UE::Mutable::Private::CodeGenerator::ApplyImageExtendModifiers::__anon812997bb1202(const NodeSurfaceModifierSurfaceEdit::FTexture& Candidate)
```

Лямбда AST · строки 2645–2647

```
2644 Захват лямбды — [&]
2646 Возвращает (Candidate.MaterialParameterKey == ImageParameterKey)
```

<a id="sym-531946"></a>

## UE::Mutable::Private::CodeGenerator::CheckModifiersForSurface

Plugins/Mutable/Source/MutableTools/Private/MuT/CodeGenerator.cpp, строка 2758 · function

```
void UE::Mutable::Private::CodeGenerator::CheckModifiersForSurface(const NodeSurfaceNew & Node,const TArray<FirstPassGenerator::FModifier> & Modifiers,int32 LODIndex)
```

AST · строки 2758–2792

```
2760 Объявляет — int32 CurrentLOD = LODIndex;
2761 Вызывает check(CurrentLOD >= 0)
2763 Перебор — for (const FirstPassGenerator::FModifier& Mod : Modifiers)
2766   Если (Mod.Node->GetType() == NodeSurfaceModifierSurfaceEdit::GetStaticType() && Node.Material->GetType() == NodeMaterialModify::GetStaticType())
2768     Объявляет — const NodeSurfaceModifierSurfaceEdit* Edit = static_cast<const NodeSurfaceModifierSurfaceEdit*>(Mod.Node);
2769     Объявляет — const NodeMaterialModify* Material = static_cast<const NodeMaterialModify*>(Node.Material.get());
2774     Если (!Edit->LODs.IsValidIndex(CurrentLOD) || Edit->LODs[CurrentLOD].MeshRemove || (Material->ImageParameters.IsEmpty() && Edit->LODs[CurrentLOD].Textures.IsEmpty()))
2776       Переходит к следующей итерации — continue;
2779     Объявляет — bool bAtLeastSomeTexture = false;
2781     Перебор — for (const NodeSurfaceModifierSurfaceEdit::FTexture& Texture : Edit->LODs[CurrentLOD].Textures)
2783       Объявляет — const FImageParameterData* MatchingEdit = Material->ImageParameters.Find(Texture.MaterialParameterKey);
2785       Если (!MatchingEdit || MatchingEdit->bIsPassthrough)
2787         Вызывает ErrorLog->Add(FString::Printf(TEXT("Trying to Modify the Passthrough texture [%s]."), *Texture.MaterialParameterKey.ParameterName.ToString()), ELMT_WARNING, Edit->GetMessageContext(), Node.GetMessageContext())
```

<a id="sym-531947"></a>

## UE::Mutable::Private::CodeGenerator::HasImageBlockModifiers

Plugins/Mutable/Source/MutableTools/Private/MuT/CodeGenerator.cpp, строка 2795 · function

```
bool UE::Mutable::Private::CodeGenerator::HasImageBlockModifiers(const FParameterKey & ImageKey,const TArray<FirstPassGenerator::FModifier> & Modifiers,int32 LODIndex) const
```

AST · строки 2795–2832

```
2797 Вызывает check(LODIndex >= 0)
2800 Перебор — for (const FirstPassGenerator::FModifier& Modifier : Modifiers)
2802   Если (Modifier.Node->GetType() == NodeSurfaceModifierSurfaceEdit::GetStaticType())
2804     Объявляет — const NodeSurfaceModifierSurfaceEdit* Edit = static_cast<const NodeSurfaceModifierSurfaceEdit*>(Modifier.Node);
2806     Объявляет — bool bAffectsLOD = Edit->LODs.IsValidIndex(LODIndex);
2808     Если (!bAffectsLOD)
2810       Переходит к следующей итерации — continue;
2813     Объявляет — const NodeSurfaceModifierSurfaceEdit::FTexture* MatchingEdit = Edit->LODs[LODIndex].Textures.FindByPredicate( [&](const NodeSurfaceModifierSurfaceEdit::FTexture& Candidate) { return (Candidate.MaterialParameterKey == ImageKey); });
2819     Если (!MatchingEdit)
2821       Переходит к следующей итерации — continue;
2824     Если (MatchingEdit->PatchImage.get())
2826       Возвращает true
2831 Возвращает false
```

<a id="sym-531948"></a>

## UE::Mutable::Private::CodeGenerator::HasImageBlockModifiers::__anon812997bb1302

Plugins/Mutable/Source/MutableTools/Private/MuT/CodeGenerator.cpp, строка 2815 · function

```
UE::Mutable::Private::CodeGenerator::HasImageBlockModifiers::__anon812997bb1302(const NodeSurfaceModifierSurfaceEdit::FTexture& Candidate)
```

Лямбда AST · строки 2815–2817

```
2814 Захват лямбды — [&]
2816 Возвращает (Candidate.MaterialParameterKey == ImageKey)
```

<a id="sym-531949"></a>

## UE::Mutable::Private::CodeGenerator::GenerateFormatExpression

Plugins/Mutable/Source/MutableTools/Private/MuT/CodeGenerator.cpp, строка 2834 · function

```
Ptr<ASTOpImagePixelFormat> UE::Mutable::Private::CodeGenerator::GenerateFormatExpression(const NodeImageFormat * FormatNode,Ptr<ASTOp> SubExpression,EYesNoQuery CanNormalLAEncode)
```

AST · строки 2834–2870

```
2836 Объявляет — Ptr<ASTOpImagePixelFormat> FormatOp = new ASTOpImagePixelFormat();
2838 Записывает в FormatOp->Source значение SubExpression
2839 Записывает в FormatOp->Format значение FormatNode->Format
2840 Записывает в FormatOp->FormatIfAlpha значение FormatNode->FormatIfAlpha
2845 Если (FormatNode->bNeedsNormalmapLAEncoding)
2847   Если (CanNormalLAEncode == EYesNoQuery::Yes)
2849     Объявляет — Ptr<ASTOpImageSwizzle> NormalLASwizzle = new ASTOpImageSwizzle();
2850     Записывает в NormalLASwizzle->Sources[0] значение SubExpression
2851     Записывает в NormalLASwizzle->Sources[1] значение SubExpression
2852     Записывает в NormalLASwizzle->Sources[2] значение SubExpression
2853     Записывает в NormalLASwizzle->Sources[3] значение SubExpression
2854     Записывает в NormalLASwizzle->SourceChannels[0] значение 0
2855     Записывает в NormalLASwizzle->SourceChannels[1] значение 0
2856     Записывает в NormalLASwizzle->SourceChannels[2] значение 0
2857     Записывает в NormalLASwizzle->SourceChannels[3] значение 1
2859     Записывает в NormalLASwizzle->Format значение EImageFormat::RGBA_UByte
2861     Записывает в FormatOp->Source значение NormalLASwizzle
2863   Иначе
2863     Если (CanNormalLAEncode == EYesNoQuery::Mixed)
2865       Вызывает UE_LOGF(LogMutableCore, Log, " While generating format expression, the format needs needs Normal LA encoding but the subexpression has mixed CanNormaLAEncode, swizzle not applied.")
2869 Возвращает FormatOp
```

<a id="sym-531950"></a>

## UE::Mutable::Private::CodeGenerator::CodeGenerator

Plugins/Mutable/Source/MutableTools/Private/MuT/CodeGenerator.h, строка 163 · prototype

```
UE::Mutable::Private::CodeGenerator::CodeGenerator(CompilerOptions::Private *,TFunction<void ()> & InWaitCallback)
```

[Разбор связанной реализации](symbols-0532.md#sym-531902)

<a id="sym-531951"></a>

## UE::Mutable::Private::CodeGenerator::~CodeGenerator

Plugins/Mutable/Source/MutableTools/Private/MuT/CodeGenerator.h, строка 164 · prototype

```
UE::Mutable::Private::CodeGenerator::~CodeGenerator()
```

[Разбор связанной реализации](symbols-0532.md#sym-531903)

<a id="sym-531952"></a>

## UE::Mutable::Private::CodeGenerator::GenerateRoot

Plugins/Mutable/Source/MutableTools/Private/MuT/CodeGenerator.h, строка 167 · prototype

```
void UE::Mutable::Private::CodeGenerator::GenerateRoot(const Ptr<const Node>)
```

[Разбор связанной реализации](symbols-0532.md#sym-531904)

Комментарий исходника

```
! Data will be stored in States
```

<a id="sym-531953"></a>

## UE::Mutable::Private::CodeGenerator::WaitTask

Plugins/Mutable/Source/MutableTools/Private/MuT/CodeGenerator.h, строка 169 · prototype

```
void UE::Mutable::Private::CodeGenerator::WaitTask(Tasks::FTask Task)
```

[Разбор связанной реализации](symbols-0532.md#sym-531905)

<a id="sym-531954"></a>

## UE::Mutable::Private::CodeGenerator::GetTypeHash

Plugins/Mutable/Source/MutableTools/Private/MuT/CodeGenerator.h, строка 178 · function

```
uint32 UE::Mutable::Private::CodeGenerator::GetTypeHash(const FGenericGenerationOptions & InKey)
```

AST · строки 178–184

```
180 Объявляет — uint32 KeyHash = 0;
181 Записывает в KeyHash значение HashCombineFast(KeyHash, ::GetTypeHash(InKey.State))
182 Записывает в KeyHash значение HashCombineFast(KeyHash, ::GetTypeHash(InKey.ActiveTags.Num()))
183 Возвращает KeyHash
```

<a id="sym-531955"></a>

## UE::Mutable::Private::CodeGenerator::FComponentGenerationOptions::FComponentGenerationOptions

Plugins/Mutable/Source/MutableTools/Private/MuT/CodeGenerator.h, строка 206 · function

```
UE::Mutable::Private::CodeGenerator::FComponentGenerationOptions::FComponentGenerationOptions(const FGenericGenerationOptions & BaseOptions,const Ptr<ASTOp> & InBaseInstance)
```

AST · строки 206–211

```
208 Записывает в BaseInstance значение InBaseInstance
209 Записывает в State значение BaseOptions.State
210 Записывает в ActiveTags значение BaseOptions.ActiveTags
```

<a id="sym-531956"></a>

## UE::Mutable::Private::CodeGenerator::FSkeletalMeshGenerationOptions::FSkeletalMeshGenerationOptions

Plugins/Mutable/Source/MutableTools/Private/MuT/CodeGenerator.h, строка 219 · function

```
UE::Mutable::Private::CodeGenerator::FSkeletalMeshGenerationOptions::FSkeletalMeshGenerationOptions(const FGenericGenerationOptions & BaseOptions,const NodeComponentNew * InComponent)
```

AST · строки 219–223

```
220 Инициализирует — : GenericOptions(BaseOptions) , Component(InComponent)
222 Пустое тело функции.
```

<a id="sym-531957"></a>

## UE::Mutable::Private::CodeGenerator::FLODGenerationOptions::FLODGenerationOptions

Plugins/Mutable/Source/MutableTools/Private/MuT/CodeGenerator.h, строка 233 · function

```
UE::Mutable::Private::CodeGenerator::FLODGenerationOptions::FLODGenerationOptions(const FGenericGenerationOptions & BaseOptions,int32 InLODIndex,const NodeComponentNew * InComponent,TConstArrayView<int32> InSurfaceIndices)
```

AST · строки 233–240

```
235 Записывает в Component значение InComponent
236 Записывает в LODIndex значение InLODIndex
237 Записывает в SurfaceIndices значение InSurfaceIndices
238 Записывает в State значение BaseOptions.State
239 Записывает в ActiveTags значение BaseOptions.ActiveTags
```

<a id="sym-531958"></a>

## UE::Mutable::Private::CodeGenerator::FSurfaceGenerationOptions::FSurfaceGenerationOptions

Plugins/Mutable/Source/MutableTools/Private/MuT/CodeGenerator.h, строка 249 · function

```
UE::Mutable::Private::CodeGenerator::FSurfaceGenerationOptions::FSurfaceGenerationOptions(const FGenericGenerationOptions & BaseOptions)
```

AST · строки 249–255

```
251 Записывает в Component значение nullptr
252 Записывает в LODIndex значение -1
253 Записывает в State значение BaseOptions.State
254 Записывает в ActiveTags значение BaseOptions.ActiveTags
```

<a id="sym-531959"></a>

## UE::Mutable::Private::CodeGenerator::FSurfaceGenerationOptions::FSurfaceGenerationOptions

Plugins/Mutable/Source/MutableTools/Private/MuT/CodeGenerator.h, строка 257 · function

```
UE::Mutable::Private::CodeGenerator::FSurfaceGenerationOptions::FSurfaceGenerationOptions(const FLODGenerationOptions & BaseOptions)
```

AST · строки 257–263

```
259 Записывает в Component значение BaseOptions.Component
260 Записывает в LODIndex значение BaseOptions.LODIndex
261 Записывает в State значение BaseOptions.State
262 Записывает в ActiveTags значение BaseOptions.ActiveTags
```

<a id="sym-531960"></a>

## UE::Mutable::Private::CodeGenerator::GetTypeHash

Plugins/Mutable/Source/MutableTools/Private/MuT/CodeGenerator.h, строка 274 · function

```
uint32 UE::Mutable::Private::CodeGenerator::GetTypeHash(const FGeneratedCacheKey & InKey)
```

AST · строки 274–280

```
276 Объявляет — uint32 KeyHash = 0;
277 Записывает в KeyHash значение HashCombineFast(KeyHash, ::GetTypeHash(InKey.Node.get()))
278 Записывает в KeyHash значение HashCombineFast(KeyHash, GetTypeHash(InKey.Options))
279 Возвращает KeyHash
```

<a id="sym-531961"></a>

## UE::Mutable::Private::CodeGenerator::FGeneratedCacheKey::operator ==

Plugins/Mutable/Source/MutableTools/Private/MuT/CodeGenerator.h, строка 282 · prototype

```
bool UE::Mutable::Private::CodeGenerator::FGeneratedCacheKey::operator ==(const FGeneratedCacheKey & Other) const
```

Явное объявление · строки 282–282

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-531962"></a>

## UE::Mutable::Private::CodeGenerator::FGeneratedSkeletalMeshCacheKey::FGeneratedSkeletalMeshCacheKey

Plugins/Mutable/Source/MutableTools/Private/MuT/CodeGenerator.h, строка 296 · prototype

```
UE::Mutable::Private::CodeGenerator::FGeneratedSkeletalMeshCacheKey::FGeneratedSkeletalMeshCacheKey()
```

Явное объявление · строки 296–296

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-531963"></a>

## UE::Mutable::Private::CodeGenerator::FGeneratedSkeletalMeshCacheKey::FGeneratedSkeletalMeshCacheKey

Plugins/Mutable/Source/MutableTools/Private/MuT/CodeGenerator.h, строка 298 · function

```
UE::Mutable::Private::CodeGenerator::FGeneratedSkeletalMeshCacheKey::FGeneratedSkeletalMeshCacheKey(const Ptr<const class Node> & InNode,const FSkeletalMeshGenerationOptions & InOptions)
```

AST · строки 298–305

```
299 Инициализирует — : Node(InNode) , Options(InOptions.GenericOptions) , Component(InOptions.Component) , FirstLODAvailable(InOptions.FirstLODAvailable) , NumLODs(InOptions.NumLODs)
304 Пустое тело функции.
```

<a id="sym-531964"></a>

## UE::Mutable::Private::CodeGenerator::GetTypeHash

Plugins/Mutable/Source/MutableTools/Private/MuT/CodeGenerator.h, строка 307 · function

```
uint32 UE::Mutable::Private::CodeGenerator::GetTypeHash(const FGeneratedSkeletalMeshCacheKey & InKey)
```

AST · строки 307–316

```
309 Объявляет — uint32 KeyHash = 0;
310 Записывает в KeyHash значение HashCombineFast(KeyHash, ::GetTypeHash(InKey.Node.get()))
311 Записывает в KeyHash значение HashCombineFast(KeyHash, GetTypeHash(InKey.Options))
312 Записывает в KeyHash значение HashCombineFast(KeyHash, ::GetTypeHash(InKey.Component))
313 Записывает в KeyHash значение HashCombineFast(KeyHash, ::GetTypeHash(InKey.FirstLODAvailable))
314 Записывает в KeyHash значение HashCombineFast(KeyHash, ::GetTypeHash(InKey.NumLODs))
315 Возвращает KeyHash
```

<a id="sym-531965"></a>

## UE::Mutable::Private::CodeGenerator::FGeneratedSkeletalMeshCacheKey::operator ==

Plugins/Mutable/Source/MutableTools/Private/MuT/CodeGenerator.h, строка 318 · prototype

```
bool UE::Mutable::Private::CodeGenerator::FGeneratedSkeletalMeshCacheKey::operator ==(const FGeneratedSkeletalMeshCacheKey & Other) const
```

Явное объявление · строки 318–318

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-531966"></a>

## UE::Mutable::Private::CodeGenerator::GenerateGeneric

Plugins/Mutable/Source/MutableTools/Private/MuT/CodeGenerator.h, строка 322 · prototype

```
void UE::Mutable::Private::CodeGenerator::GenerateGeneric(const FGenericGenerationOptions & Options,FGenericGenerationResult & OutResult,const Ptr<const Node> InNode)
```

[Разбор связанной реализации](symbols-0532.md#sym-531906)

<a id="sym-531967"></a>

## UE::Mutable::Private::CodeGenerator::GenerateLOD

Plugins/Mutable/Source/MutableTools/Private/MuT/CodeGenerator.h, строка 327 · prototype

```
FLODTask UE::Mutable::Private::CodeGenerator::GenerateLOD(const FLODGenerationOptions &,const NodeLOD *,FLODTask PreviousLODTask)
```

[Разбор связанной реализации](symbols-0532.md#sym-531921)

Комментарий исходника

```
Launch the tasks to generate a LOD subgraph. 
Since LODs need to be generated in order a dependency task representing the previous LOD generation can be specified.
```

<a id="sym-531968"></a>

## UE::Mutable::Private::CodeGenerator::GenerateSurface

Plugins/Mutable/Source/MutableTools/Private/MuT/CodeGenerator.h, строка 331 · prototype

```
FSurfaceTask UE::Mutable::Private::CodeGenerator::GenerateSurface(const FSurfaceGenerationOptions &,Ptr<const NodeSurfaceNew>,FLODTask PreviousLODTask)
```

[Разбор связанной реализации](symbols-0532.md#sym-531918)

Комментарий исходника

```
Launch the tasks to generate a Surface subgraph.
```

<a id="sym-531969"></a>

## UE::Mutable::Private::CodeGenerator::GetTypeHash

Plugins/Mutable/Source/MutableTools/Private/MuT/CodeGenerator.h, строка 339 · function

```
uint32 UE::Mutable::Private::CodeGenerator::GetTypeHash(const FGeneratedObjectCacheKey & InKey)
```

AST · строки 339–345

```
341 Объявляет — uint32 KeyHash = 0;
342 Записывает в KeyHash значение HashCombineFast(KeyHash, ::GetTypeHash(InKey.Node.get()))
343 Записывает в KeyHash значение HashCombineFast(KeyHash, GetTypeHash(InKey.Options))
344 Возвращает KeyHash
```

<a id="sym-531970"></a>

## UE::Mutable::Private::CodeGenerator::FGeneratedObjectCacheKey::operator ==

Plugins/Mutable/Source/MutableTools/Private/MuT/CodeGenerator.h, строка 347 · function

```
bool UE::Mutable::Private::CodeGenerator::FGeneratedObjectCacheKey::operator ==(const FGeneratedObjectCacheKey & Other) const
```

AST · строки 347–350

```
349 Возвращает Node == Other.Node && Options == Other.Options
```

<a id="sym-531971"></a>

## UE::Mutable::Private::CodeGenerator::FObjectGenerationResult::FAdditionalComponentKey::operator ==

Plugins/Mutable/Source/MutableTools/Private/MuT/CodeGenerator.h, строка 362 · function

```
bool UE::Mutable::Private::CodeGenerator::FObjectGenerationResult::FAdditionalComponentKey::operator ==(const FAdditionalComponentKey & Other) const
```

Результат определяет оператор == для левого операнда ObjectNode и правого операнда Other.ObjectNode.

AST · строки 362–365

```
364 Возвращает ObjectNode == Other.ObjectNode
```

<a id="sym-531972"></a>

## UE::Mutable::Private::CodeGenerator::FObjectGenerationResult::GetTypeHash

Plugins/Mutable/Source/MutableTools/Private/MuT/CodeGenerator.h, строка 367 · function

```
uint32 UE::Mutable::Private::CodeGenerator::FObjectGenerationResult::GetTypeHash(const FAdditionalComponentKey & InKey)
```

AST · строки 367–371

```
369 Объявляет — uint32 KeyHash = ::GetTypeHash(InKey.ObjectNode);
370 Возвращает KeyHash
```

<a id="sym-531973"></a>

## UE::Mutable::Private::CodeGenerator::GenerateObject

Plugins/Mutable/Source/MutableTools/Private/MuT/CodeGenerator.h, строка 386 · prototype

```
void UE::Mutable::Private::CodeGenerator::GenerateObject(const FObjectGenerationOptions &,FObjectGenerationResult &,const NodeObject *)
```

[Разбор связанной реализации](symbols-0532.md#sym-531907)

<a id="sym-531974"></a>

## UE::Mutable::Private::CodeGenerator::GenerateObject_New

Plugins/Mutable/Source/MutableTools/Private/MuT/CodeGenerator.h, строка 387 · prototype

```
void UE::Mutable::Private::CodeGenerator::GenerateObject_New(const FObjectGenerationOptions &,FObjectGenerationResult &,const NodeObjectNew *)
```

[Разбор связанной реализации](symbols-0532.md#sym-531924)

<a id="sym-531975"></a>

## UE::Mutable::Private::CodeGenerator::GenerateObject_Group

Plugins/Mutable/Source/MutableTools/Private/MuT/CodeGenerator.h, строка 388 · prototype

```
void UE::Mutable::Private::CodeGenerator::GenerateObject_Group(const FObjectGenerationOptions &,FObjectGenerationResult &,const NodeObjectGroup *)
```

[Разбор связанной реализации](symbols-0532.md#sym-531925)

<a id="sym-531976"></a>

## UE::Mutable::Private::CodeGenerator::FUniqueMeshIds::EnsureUnique

Plugins/Mutable/Source/MutableTools/Private/MuT/CodeGenerator.h, строка 431 · prototype

```
uint32 UE::Mutable::Private::CodeGenerator::FUniqueMeshIds::EnsureUnique(uint32 Id)
```

[Разбор связанной реализации](symbols-0533.md#sym-532369)

<a id="sym-531977"></a>

## UE::Mutable::Private::CodeGenerator::GetTypeHash

Plugins/Mutable/Source/MutableTools/Private/MuT/CodeGenerator.h, строка 449 · function

```
uint32 UE::Mutable::Private::CodeGenerator::GetTypeHash(const FTableCacheKey & InKey)
```

AST · строки 449–454

```
451 Объявляет — uint32 KeyHash = ::GetTypeHash(InKey.Table.get());
452 Записывает в KeyHash значение HashCombineFast(KeyHash, GetTypeHash(InKey.ParameterName))
453 Возвращает KeyHash
```

<a id="sym-531978"></a>

## UE::Mutable::Private::CodeGenerator::FTableCacheKey::operator ==

Plugins/Mutable/Source/MutableTools/Private/MuT/CodeGenerator.h, строка 456 · function

```
bool UE::Mutable::Private::CodeGenerator::FTableCacheKey::operator ==(const FTableCacheKey & InKey) const
```

AST · строки 456–461

```
458 Если (Table != InKey.Table)
458   Возвращает false
459 Если (ParameterName != InKey.ParameterName)
459   Возвращает false
460 Возвращает true
```

<a id="sym-531979"></a>

## UE::Mutable::Private::CodeGenerator::GetTypeHash

Plugins/Mutable/Source/MutableTools/Private/MuT/CodeGenerator.h, строка 484 · function

```
uint32 UE::Mutable::Private::CodeGenerator::GetTypeHash(const FGeneratedComponentCacheKey & InKey)
```

AST · строки 484–490

```
486 Объявляет — uint32 KeyHash = 0;
487 Записывает в KeyHash значение HashCombineFast(KeyHash, ::GetTypeHash(InKey.Node.get()))
488 Записывает в KeyHash значение HashCombineFast(KeyHash, GetTypeHash(InKey.Options))
489 Возвращает KeyHash
```

<a id="sym-531980"></a>

## UE::Mutable::Private::CodeGenerator::FGeneratedComponentCacheKey::operator ==

Plugins/Mutable/Source/MutableTools/Private/MuT/CodeGenerator.h, строка 492 · function

```
bool UE::Mutable::Private::CodeGenerator::FGeneratedComponentCacheKey::operator ==(const FGeneratedComponentCacheKey & Other) const
```

AST · строки 492–495

```
494 Возвращает Node == Other.Node && Options == Other.Options
```

<a id="sym-531981"></a>

## UE::Mutable::Private::CodeGenerator::GenerateComponent

Plugins/Mutable/Source/MutableTools/Private/MuT/CodeGenerator.h, строка 501 · prototype

```
void UE::Mutable::Private::CodeGenerator::GenerateComponent(const FComponentGenerationOptions &,FGenericGenerationResult &,const NodeComponent *)
```

[Разбор связанной реализации](symbols-0532.md#sym-531912)

<a id="sym-531982"></a>

## UE::Mutable::Private::CodeGenerator::GenerateComponent_New

Plugins/Mutable/Source/MutableTools/Private/MuT/CodeGenerator.h, строка 502 · prototype

```
void UE::Mutable::Private::CodeGenerator::GenerateComponent_New(const FComponentGenerationOptions &,FGenericGenerationResult &,const NodeComponentNew *)
```

[Разбор связанной реализации](symbols-0532.md#sym-531913)

<a id="sym-531983"></a>

## UE::Mutable::Private::CodeGenerator::GenerateComponent_Switch

Plugins/Mutable/Source/MutableTools/Private/MuT/CodeGenerator.h, строка 503 · prototype

```
void UE::Mutable::Private::CodeGenerator::GenerateComponent_Switch(const FComponentGenerationOptions &,FGenericGenerationResult &,const NodeComponentSwitch *)
```

[Разбор связанной реализации](symbols-0532.md#sym-531915)

<a id="sym-531984"></a>

## UE::Mutable::Private::CodeGenerator::GenerateComponent_Variation

Plugins/Mutable/Source/MutableTools/Private/MuT/CodeGenerator.h, строка 504 · prototype

```
void UE::Mutable::Private::CodeGenerator::GenerateComponent_Variation(const FComponentGenerationOptions &,FGenericGenerationResult &,const NodeComponentVariation *)
```

[Разбор связанной реализации](symbols-0532.md#sym-531916)

<a id="sym-531985"></a>

## UE::Mutable::Private::CodeGenerator::GenerateTableVariableNode

Plugins/Mutable/Source/MutableTools/Private/MuT/CodeGenerator.h, строка 507 · prototype

```
Ptr<NodeScalar> UE::Mutable::Private::CodeGenerator::GenerateTableVariableNode(const Node &,const FTableCacheKey &,bool bAddNoneOption,const FString & DefaultRowName)
```

[Разбор связанной реализации](symbols-0532.md#sym-531909)

<a id="sym-531986"></a>

## UE::Mutable::Private::CodeGenerator::GenerateMissingBoolCode

Plugins/Mutable/Source/MutableTools/Private/MuT/CodeGenerator.h, строка 510 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::CodeGenerator::GenerateMissingBoolCode(const TCHAR * strWhere,bool value,const void * errorContext)
```

[Разбор связанной реализации](symbols-0532.md#sym-531926)

Комментарий исходника

```
!
```

<a id="sym-531987"></a>

## UE::Mutable::Private::CodeGenerator::GenerateFormatExpression

Plugins/Mutable/Source/MutableTools/Private/MuT/CodeGenerator.h, строка 519 · prototype

```
Ptr<ASTOpImagePixelFormat> UE::Mutable::Private::CodeGenerator::GenerateFormatExpression(const NodeImageFormat * NodeFormat,Ptr<ASTOp> SubExpression,EYesNoQuery CanNormalLAEncode)
```

[Разбор связанной реализации](symbols-0532.md#sym-531949)

<a id="sym-531988"></a>

## UE::Mutable::Private::CodeGenerator::GenerateTableSwitch

Plugins/Mutable/Source/MutableTools/Private/MuT/CodeGenerator.h, строка 523 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::CodeGenerator::GenerateTableSwitch(const NODE_TABLE & node,F && GenerateOption)
```

[Разбор связанной реализации](symbols-0533.md#sym-532156)

Комментарий исходника

```
!
```

<a id="sym-531989"></a>

## UE::Mutable::Private::CodeGenerator::GenerateTableSwitchNode

Plugins/Mutable/Source/MutableTools/Private/MuT/CodeGenerator.h, строка 526 · prototype

```
void UE::Mutable::Private::CodeGenerator::GenerateTableSwitchNode(const NODE_TABLE & node,Ptr<NODE_SWITCH_TYPE> & OutResult,F && GenerateOption)
```

[Разбор связанной реализации](symbols-0533.md#sym-532157)

<a id="sym-531990"></a>

## UE::Mutable::Private::CodeGenerator::FImageGenerationOptions::FImageGenerationOptions

Plugins/Mutable/Source/MutableTools/Private/MuT/CodeGenerator.h, строка 535 · function

```
UE::Mutable::Private::CodeGenerator::FImageGenerationOptions::FImageGenerationOptions(int32 InComponentId,int32 InLODIndex)
```

AST · строки 535–540

```
536 Инициализирует — : ComponentId(InComponentId) , LODIndex(InLODIndex)
539 Записывает в GenericOptions.bIsImage значение true
```

<a id="sym-531991"></a>

## UE::Mutable::Private::CodeGenerator::GetTypeHash

Plugins/Mutable/Source/MutableTools/Private/MuT/CodeGenerator.h, строка 563 · function

```
uint32 UE::Mutable::Private::CodeGenerator::GetTypeHash(const FImageGenerationOptions & InKey)
```

AST · строки 563–573

```
565 Объявляет — uint32 KeyHash = GetTypeHash((FGenericGenerationOptions&)InKey.GenericOptions);
566 Записывает в KeyHash значение HashCombineFast(KeyHash, ::GetTypeHash(InKey.ComponentId))
567 Записывает в KeyHash значение HashCombineFast(KeyHash, ::GetTypeHash(InKey.LODIndex))
568 Записывает в KeyHash значение HashCombineFast(KeyHash, ::GetTypeHash(InKey.ImageLayoutStrategy))
569 Записывает в KeyHash значение HashCombineFast(KeyHash, GetTypeHash(InKey.RectSize))
570 Записывает в KeyHash значение HashCombineFast(KeyHash, ::GetTypeHash(InKey.LayoutBlockId))
571 Записывает в KeyHash значение HashCombineFast(KeyHash, ::GetTypeHash(InKey.LayoutToApply.Get()))
572 Возвращает KeyHash
```

<a id="sym-531992"></a>

## UE::Mutable::Private::CodeGenerator::FImageGenerationOptions::operator ==

Plugins/Mutable/Source/MutableTools/Private/MuT/CodeGenerator.h, строка 575 · prototype

```
bool UE::Mutable::Private::CodeGenerator::FImageGenerationOptions::operator ==(const FImageGenerationOptions & Other) const
```

Явное объявление · строки 575–575

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-531993"></a>

## UE::Mutable::Private::CodeGenerator::FGeneratedImageCacheKey::FGeneratedImageCacheKey

Plugins/Mutable/Source/MutableTools/Private/MuT/CodeGenerator.h, строка 590 · function

```
UE::Mutable::Private::CodeGenerator::FGeneratedImageCacheKey::FGeneratedImageCacheKey(const FImageGenerationOptions & InOptions,const NodeImagePtrConst & InNode)
```

AST · строки 590–594

```
591 Инициализирует — : Node(InNode) , Options(InOptions)
593 Пустое тело функции.
```

<a id="sym-531994"></a>

## UE::Mutable::Private::CodeGenerator::GetTypeHash

Plugins/Mutable/Source/MutableTools/Private/MuT/CodeGenerator.h, строка 599 · function

```
uint32 UE::Mutable::Private::CodeGenerator::GetTypeHash(const FGeneratedImageCacheKey & InKey)
```

AST · строки 599–605

```
601 Объявляет — uint32 KeyHash = 0;
602 Записывает в KeyHash значение HashCombineFast(KeyHash, ::GetTypeHash(InKey.Node.get()))
603 Записывает в KeyHash значение HashCombineFast(KeyHash, GetTypeHash(InKey.Options))
604 Возвращает KeyHash
```

<a id="sym-531995"></a>

## UE::Mutable::Private::CodeGenerator::FGeneratedImageCacheKey::operator ==

Plugins/Mutable/Source/MutableTools/Private/MuT/CodeGenerator.h, строка 607 · prototype

```
bool UE::Mutable::Private::CodeGenerator::FGeneratedImageCacheKey::operator ==(const FGeneratedImageCacheKey & Other) const
```

Явное объявление · строки 607–607

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-531996"></a>

## UE::Mutable::Private::CodeGenerator::GenerateImage

Plugins/Mutable/Source/MutableTools/Private/MuT/CodeGenerator.h, строка 618 · prototype

```
void UE::Mutable::Private::CodeGenerator::GenerateImage(const FImageGenerationOptions &,FImageGenerationResult & result,const NodeImagePtrConst & node)
```

[Разбор связанной реализации](symbols-0533.md#sym-532266)

<a id="sym-531997"></a>

## UE::Mutable::Private::CodeGenerator::GenerateImage_Constant

Plugins/Mutable/Source/MutableTools/Private/MuT/CodeGenerator.h, строка 619 · prototype

```
void UE::Mutable::Private::CodeGenerator::GenerateImage_Constant(const FImageGenerationOptions &,FImageGenerationResult &,const NodeImageConstant *)
```

[Разбор связанной реализации](symbols-0533.md#sym-532268)

<a id="sym-531998"></a>

## UE::Mutable::Private::CodeGenerator::GenerateImage_Interpolate

Plugins/Mutable/Source/MutableTools/Private/MuT/CodeGenerator.h, строка 620 · prototype

```
void UE::Mutable::Private::CodeGenerator::GenerateImage_Interpolate(const FImageGenerationOptions &,FImageGenerationResult &,const NodeImageInterpolate *)
```

[Разбор связанной реализации](symbols-0533.md#sym-532275)

<a id="sym-531999"></a>

## UE::Mutable::Private::CodeGenerator::GenerateImage_Saturate

Plugins/Mutable/Source/MutableTools/Private/MuT/CodeGenerator.h, строка 621 · prototype

```
void UE::Mutable::Private::CodeGenerator::GenerateImage_Saturate(const FImageGenerationOptions &,FImageGenerationResult &,const NodeImageSaturate *)
```

[Разбор связанной реализации](symbols-0533.md#sym-532279)

<a id="sym-532000"></a>

## UE::Mutable::Private::CodeGenerator::GenerateImage_Table

Plugins/Mutable/Source/MutableTools/Private/MuT/CodeGenerator.h, строка 622 · prototype

```
void UE::Mutable::Private::CodeGenerator::GenerateImage_Table(const FImageGenerationOptions &,FImageGenerationResult &,const NodeImageTable *)
```

[Разбор связанной реализации](symbols-0533.md#sym-532292)

