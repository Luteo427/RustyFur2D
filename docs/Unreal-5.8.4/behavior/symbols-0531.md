# Записи 530001–531000

[По модулям](README.md) · [Предыдущий том](symbols-0530.md) · [Следующий том](symbols-0532.md)

<a id="sym-530001"></a>

## UE::Mutable::Private::ASTOpComponentAdd::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpComponentAdd.h, строка 34 · prototype

```
void UE::Mutable::Private::ASTOpComponentAdd::ForEachChild(const TFunctionRef<void (ASTChild &)>)
```

[Разбор связанной реализации](symbols-0530.md#sym-529995)

<a id="sym-530002"></a>

## UE::Mutable::Private::ASTOpComponentAdd::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpComponentAdd.h, строка 35 · prototype

```
bool UE::Mutable::Private::ASTOpComponentAdd::IsEqual(const ASTOp & OtherUntyped) const
```

[Разбор связанной реализации](symbols-0530.md#sym-529992)

<a id="sym-530003"></a>

## UE::Mutable::Private::ASTOpComponentAdd::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpComponentAdd.h, строка 36 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpComponentAdd::Clone(MapChildFuncRef MapChild) const
```

[Разбор связанной реализации](symbols-0530.md#sym-529993)

<a id="sym-530004"></a>

## UE::Mutable::Private::ASTOpComponentAdd::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpComponentAdd.h, строка 37 · prototype

```
uint32 UE::Mutable::Private::ASTOpComponentAdd::Hash() const
```

[Разбор связанной реализации](symbols-0530.md#sym-529994)

<a id="sym-530005"></a>

## UE::Mutable::Private::ASTOpComponentAdd::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpComponentAdd.h, строка 38 · prototype

```
void UE::Mutable::Private::ASTOpComponentAdd::Link(FProgram & Program,FLinkerOptions * Options)
```

[Разбор связанной реализации](symbols-0530.md#sym-529996)

<a id="sym-530006"></a>

## UE::Mutable::Private::ASTOpConditional::ASTOpConditional

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConditional.cpp, строка 22 · function

```
UE::Mutable::Private::ASTOpConditional::ASTOpConditional()
```

AST · строки 22–27

```
23 Инициализирует — : condition(this) , yes(this) , no(this)
26 Пустое тело функции.
```

<a id="sym-530007"></a>

## UE::Mutable::Private::ASTOpConditional::~ASTOpConditional

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConditional.cpp, строка 31 · function

```
UE::Mutable::Private::ASTOpConditional::~ASTOpConditional()
```

Передаёт управление ASTOp::RemoveChildren без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 31–35

```
34 Вызывает ASTOp::RemoveChildren()
```

<a id="sym-530008"></a>

## UE::Mutable::Private::ASTOpConditional::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConditional.cpp, строка 39 · function

```
bool UE::Mutable::Private::ASTOpConditional::IsEqual(const ASTOp & otherUntyped) const
```

AST · строки 39–48

```
41 Если (otherUntyped.GetOpType() == GetOpType())
43   Объявляет — const ASTOpConditional* other = static_cast<const ASTOpConditional*>(&otherUntyped);
44   Возвращает type == other->type && condition == other->condition && yes == other->yes && no == other->no
47 Возвращает false
```

<a id="sym-530009"></a>

## UE::Mutable::Private::ASTOpConditional::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConditional.cpp, строка 52 · function

```
UE::Mutable::Private::Ptr<ASTOp> UE::Mutable::Private::ASTOpConditional::Clone(MapChildFuncRef mapChild) const
```

AST · строки 52–60

```
54 Объявляет — Ptr<ASTOpConditional> n = new ASTOpConditional();
55 Записывает в n->type значение type
56 Записывает в n->condition значение mapChild(condition.child())
57 Записывает в n->yes значение mapChild(yes.child())
58 Записывает в n->no значение mapChild(no.child())
59 Возвращает n
```

<a id="sym-530010"></a>

## UE::Mutable::Private::ASTOpConditional::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConditional.cpp, строка 64 · function

```
uint32 UE::Mutable::Private::ASTOpConditional::Hash() const
```

AST · строки 64–73

```
66 Объявляет — uint32 Result = GetTypeHash(GetOpType());
68 Записывает в Result значение HashCombineFast(Result, GetTypeHash(condition))
69 Записывает в Result значение HashCombineFast(Result, GetTypeHash(yes))
70 Записывает в Result значение HashCombineFast(Result, GetTypeHash(no))
72 Возвращает Result
```

<a id="sym-530011"></a>

## UE::Mutable::Private::ASTOpConditional::Assert

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConditional.cpp, строка 77 · function

```
void UE::Mutable::Private::ASTOpConditional::Assert()
```

AST · строки 77–101

```
79 Выбор ветви — switch (type)
81   Ветка EOpType::NU_CONDITIONAL
82   Ветка EOpType::SC_CONDITIONAL
83   Ветка EOpType::CO_CONDITIONAL
84   Ветка EOpType::IM_CONDITIONAL
85   Ветка EOpType::ME_CONDITIONAL
86   Ветка EOpType::LA_CONDITIONAL
87   Ветка EOpType::IN_CONDITIONAL
88   Ветка EOpType::ED_CONDITIONAL
89   Ветка EOpType::MI_CONDITIONAL
90   Ветка EOpType::SK_CONDITIONAL
91   Ветка EOpType::LD_CONDITIONAL
92   Ветка EOpType::IS_CONDITIONAL
93     Выходит из ближайшего цикла или switch — break;
94   Ветка default
96     Вызывает check(false)
97     Выходит из ближайшего цикла или switch — break;
100 Вызывает ASTOp::Assert()
```

<a id="sym-530012"></a>

## UE::Mutable::Private::ASTOpConditional::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConditional.cpp, строка 105 · function

```
void UE::Mutable::Private::ASTOpConditional::ForEachChild(const TFunctionRef<void (ASTChild &)> f)
```

AST · строки 105–110

```
107 Вызывает f(condition)
108 Вызывает f(yes)
109 Вызывает f(no)
```

<a id="sym-530013"></a>

## UE::Mutable::Private::ASTOpConditional::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConditional.cpp, строка 114 · function

```
void UE::Mutable::Private::ASTOpConditional::Link(FProgram & Program,FLinkerOptions *)
```

AST · строки 114–144

```
117 Если (!LinkedAddress)
119   Объявляет — FOperation::ConditionalArgs Args;
120   Вызывает FMemory::Memzero(Args)
122   Если (condition)
124     Записывает в Args.condition значение condition->LinkedAddress
127   Если (yes)
129     Записывает в Args.yes значение yes->LinkedAddress
132   Если (no)
134     Записывает в Args.no значение no->LinkedAddress
137   Операция — ++Program.NumOps
138   Записывает в LinkedAddress значение MakeProgramAddress(GetOpType(), Program.ByteCode.Num())
140   Вызывает AppendCode(Program.ByteCode, type)
141   Вызывает AppendCode(Program.ByteCode, Args)
```

<a id="sym-530014"></a>

## UE::Mutable::Private::ASTOpConditional::GetImageDesc

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConditional.cpp, строка 148 · function

```
FImageDesc UE::Mutable::Private::ASTOpConditional::GetImageDesc(bool returnBestOption,class FGetImageDescContext * context) const
```

AST · строки 148–212

```
150 Объявляет — FImageDesc res;
153 Объявляет — FGetImageDescContext localContext;
154 Если (!context)
156   Записывает в context значение &localContext
158 Иначе
161   Объявляет — FImageDesc* PtrValue = context->m_results.Find(this);
162   Если (PtrValue)
164     Возвращает *PtrValue
168 Если (type == EOpType::IM_CONDITIONAL || type == EOpType::MI_CONDITIONAL)
175   Объявляет — FImageDesc noDesc;
176   Объявляет — FImageDesc yesDesc;
178   Если (no.child())
180     Записывает в noDesc значение no->GetImageDesc(returnBestOption, context)
182   Если (yes.child())
184     Записывает в yesDesc значение yes->GetImageDesc(returnBestOption, context)
187   Если (yesDesc == noDesc || returnBestOption)
189     Записывает в res значение yesDesc
191   Иначе
193     Записывает в res.m_format значение (yesDesc.m_format == noDesc.m_format) ? yesDesc.m_format : EImageFormat::None
194     Записывает в res.FormatIfAlpha значение (yesDesc.FormatIfAlpha == noDesc.FormatIfAlpha) ? yesDesc.FormatIfAlpha : EImageFormat::None
195     Записывает в res.m_lods значение (yesDesc.m_lods == noDesc.m_lods) ? yesDesc.m_lods : 0
196     Записывает в res.m_size значение (yesDesc.m_size == noDesc.m_size) ? yesDesc.m_size : FImageSize(0, 0)
199 Иначе
201   Вызывает checkf(false, TEXT("Instruction not supported"))
206 Если (context)
208   Вызывает context->m_results.Add(this, res)
211 Возвращает res
```

<a id="sym-530015"></a>

## UE::Mutable::Private::ASTOpConditional::GetLayoutBlockSize

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConditional.cpp, строка 216 · function

```
void UE::Mutable::Private::ASTOpConditional::GetLayoutBlockSize(int32 * pBlockX,int32 * pBlockY)
```

AST · строки 216–231

```
218 Если (type == EOpType::IM_CONDITIONAL)
220   Вызывает yes->GetLayoutBlockSize(pBlockX, pBlockY)
222   Если (!*pBlockX)
224     Вызывает no->GetLayoutBlockSize(pBlockX, pBlockY)
227 Иначе
229   Вызывает checkf(false, TEXT("Instruction not supported"))
```

<a id="sym-530016"></a>

## UE::Mutable::Private::ASTOpConditional::GetBlockLayoutSize

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConditional.cpp, строка 235 · function

```
void UE::Mutable::Private::ASTOpConditional::GetBlockLayoutSize(uint64 BlockId,int32 * pBlockX,int32 * pBlockY,FBlockLayoutSizeCache * cache)
```

AST · строки 235–250

```
237 Если (type == EOpType::LA_CONDITIONAL)
239   Вызывает yes->GetBlockLayoutSizeCached(BlockId, pBlockX, pBlockY, cache)
241   Если (*pBlockX == 0)
243     Вызывает no->GetBlockLayoutSizeCached(BlockId, pBlockX, pBlockY, cache)
246 Иначе
248   Вызывает checkf(false, TEXT("Instruction not supported"))
```

<a id="sym-530017"></a>

## UE::Mutable::Private::ASTOpConditional::GetNonBlackRect

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConditional.cpp, строка 254 · function

```
bool UE::Mutable::Private::ASTOpConditional::GetNonBlackRect(FImageRect & maskUsage) const
```

AST · строки 254–299

```
256 Если (type == EOpType::IM_CONDITIONAL)
258   Объявляет — FImageRect local;
259   Объявляет — bool localValid = false;
260   Если (yes)
262     Записывает в localValid значение yes->GetNonBlackRect(local)
263     Если (!localValid)
265       Возвращает false
269   Если (no)
271     Объявляет — FImageRect noRect;
272     Объявляет — bool validNo = no->GetNonBlackRect(noRect);
273     Если (validNo)
275       Если (localValid)
277         Вызывает local.Bound(noRect)
279       Иначе
281         Записывает в local значение noRect
282         Записывает в localValid значение true
285     Иначе
287       Возвращает false
291   Если (localValid)
293     Записывает в maskUsage значение local
294     Возвращает true
298 Возвращает false
```

<a id="sym-530018"></a>

## UE::Mutable::Private::ASTOpConditional::OptimiseSemantic

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConditional.cpp, строка 303 · function

```
UE::Mutable::Private::Ptr<ASTOp> UE::Mutable::Private::ASTOpConditional::OptimiseSemantic(const FModelOptimizationOptions &,int32 Pass) const
```

AST · строки 303–361

```
305 Если (!condition)
308   Возвращает yes.child()
312 Если (yes.child() == no.child())
314   Возвращает yes.child()
318 Если (condition->GetOpType() == EOpType::BO_CONSTANT)
320   Объявляет — const ASTOpConstantBool* TypedCondition = static_cast<const ASTOpConstantBool*>(condition.child().get());
321   Если (TypedCondition->bValue)
323     Возвращает yes.child()
326   Возвращает no.child()
329 Иначе
332   Если (yes && yes->GetOpType() == type)
334     Объявляет — const ASTOpConditional* typedYes = static_cast<const ASTOpConditional*>(yes.child().get());
335     Если (condition.child() == typedYes->condition.child() || *condition.child() == *typedYes->condition.child())
339       Объявляет — auto op = UE::Mutable::Private::Clone<ASTOpConditional>(this);
340       Записывает в op->yes значение typedYes->yes.child()
341       Возвращает op
346   Иначе
346     Если (no && no->GetOpType() == type)
348       Объявляет — const ASTOpConditional* typedNo = static_cast<const ASTOpConditional*>(no.child().get());
349       Если (condition.child() == typedNo->condition.child() || *condition.child() == *typedNo->condition.child())
353         Объявляет — auto op = UE::Mutable::Private::Clone<ASTOpConditional>(this);
354         Записывает в op->no значение typedNo->no.child()
355         Возвращает op
360 Возвращает nullptr
```

<a id="sym-530019"></a>

## UE::Mutable::Private::ASTOpConditional::GetImageSizeExpression

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConditional.cpp, строка 365 · function

```
UE::Mutable::Private::Ptr<ImageSizeExpression> UE::Mutable::Private::ASTOpConditional::GetImageSizeExpression() const
```

AST · строки 365–378

```
367 Объявляет — Ptr<ImageSizeExpression> pRes = new ImageSizeExpression;
368 Записывает в pRes->type значение ImageSizeExpression::ISET_CONDITIONAL
369 Записывает в pRes->yes значение yes->GetImageSizeExpression()
370 Записывает в pRes->no значение no->GetImageSizeExpression()
372 Если (*pRes->yes == *pRes->no)
374   Записывает в pRes значение pRes->yes
377 Возвращает pRes
```

<a id="sym-530020"></a>

## UE::Mutable::Private::ASTOpConditional::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConditional.cpp, строка 381 · function

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpConditional::GetSourceDataDescriptor(FGetSourceDataDescriptorContext * Context) const
```

AST · строки 381–415

```
384 Объявляет — TUniquePtr<FGetSourceDataDescriptorContext> LocalContext;
385 Если (!Context)
387   Вызывает LocalContext.Reset(new FGetSourceDataDescriptorContext)
388   Записывает в Context значение LocalContext.Get()
391 Объявляет — FSourceDataDescriptor* Found = Context->Cache.Find(this);
392 Если (Found)
394   Возвращает *Found
398 Объявляет — FSourceDataDescriptor Result;
400 Если (yes)
402   Объявляет — FSourceDataDescriptor SourceDesc = yes->GetSourceDataDescriptor(Context);
403   Вызывает Result.CombineWith(SourceDesc)
406 Если (no)
408   Объявляет — FSourceDataDescriptor SourceDesc = no->GetSourceDataDescriptor(Context);
409   Вызывает Result.CombineWith(SourceDesc)
412 Вызывает Context->Cache.Add(this, Result)
414 Возвращает Result
```

<a id="sym-530021"></a>

## UE::Mutable::Private::ASTOpConditional::ASTOpConditional

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConditional.h, строка 35 · prototype

```
UE::Mutable::Private::ASTOpConditional::ASTOpConditional()
```

[Разбор связанной реализации](symbols-0531.md#sym-530006)

<a id="sym-530022"></a>

## UE::Mutable::Private::ASTOpConditional::ASTOpConditional

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConditional.h, строка 36 · prototype

```
UE::Mutable::Private::ASTOpConditional::ASTOpConditional(const ASTOpConditional &)
```

Явное объявление · строки 36–36

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-530023"></a>

## UE::Mutable::Private::ASTOpConditional::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConditional.h, строка 39 · function

```
EOpType UE::Mutable::Private::ASTOpConditional::GetOpType() const
```

AST · строки 39–39

```
39 Возвращает type
```

<a id="sym-530024"></a>

## UE::Mutable::Private::ASTOpConditional::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConditional.h, строка 40 · prototype

```
bool UE::Mutable::Private::ASTOpConditional::IsEqual(const ASTOp & otherUntyped) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530008)

<a id="sym-530025"></a>

## UE::Mutable::Private::ASTOpConditional::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConditional.h, строка 41 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpConditional::Clone(MapChildFuncRef mapChild) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530009)

<a id="sym-530026"></a>

## UE::Mutable::Private::ASTOpConditional::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConditional.h, строка 42 · prototype

```
uint32 UE::Mutable::Private::ASTOpConditional::Hash() const
```

[Разбор связанной реализации](symbols-0531.md#sym-530010)

<a id="sym-530027"></a>

## UE::Mutable::Private::ASTOpConditional::Assert

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConditional.h, строка 43 · prototype

```
void UE::Mutable::Private::ASTOpConditional::Assert()
```

[Разбор связанной реализации](symbols-0531.md#sym-530011)

<a id="sym-530028"></a>

## UE::Mutable::Private::ASTOpConditional::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConditional.h, строка 44 · prototype

```
void UE::Mutable::Private::ASTOpConditional::ForEachChild(const TFunctionRef<void (ASTChild &)> f)
```

[Разбор связанной реализации](symbols-0531.md#sym-530012)

<a id="sym-530029"></a>

## UE::Mutable::Private::ASTOpConditional::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConditional.h, строка 45 · prototype

```
void UE::Mutable::Private::ASTOpConditional::Link(FProgram & program,FLinkerOptions * Options)
```

[Разбор связанной реализации](symbols-0531.md#sym-530013)

<a id="sym-530030"></a>

## UE::Mutable::Private::ASTOpConditional::GetImageDesc

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConditional.h, строка 46 · prototype

```
FImageDesc UE::Mutable::Private::ASTOpConditional::GetImageDesc(bool returnBestOption,class FGetImageDescContext * context) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530014)

<a id="sym-530031"></a>

## UE::Mutable::Private::ASTOpConditional::GetLayoutBlockSize

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConditional.h, строка 47 · prototype

```
void UE::Mutable::Private::ASTOpConditional::GetLayoutBlockSize(int32 * pBlockX,int32 * pBlockY)
```

[Разбор связанной реализации](symbols-0531.md#sym-530015)

<a id="sym-530032"></a>

## UE::Mutable::Private::ASTOpConditional::GetBlockLayoutSize

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConditional.h, строка 48 · prototype

```
void UE::Mutable::Private::ASTOpConditional::GetBlockLayoutSize(uint64 BlockId,int32 * pBlockX,int32 * pBlockY,FBlockLayoutSizeCache * cache)
```

[Разбор связанной реализации](symbols-0531.md#sym-530016)

<a id="sym-530033"></a>

## UE::Mutable::Private::ASTOpConditional::OptimiseSemantic

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConditional.h, строка 49 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpConditional::OptimiseSemantic(const FModelOptimizationOptions &,int32 Pass) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530018)

<a id="sym-530034"></a>

## UE::Mutable::Private::ASTOpConditional::GetNonBlackRect

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConditional.h, строка 50 · prototype

```
bool UE::Mutable::Private::ASTOpConditional::GetNonBlackRect(FImageRect & maskUsage) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530017)

<a id="sym-530035"></a>

## UE::Mutable::Private::ASTOpConditional::GetImageSizeExpression

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConditional.h, строка 51 · prototype

```
Ptr<ImageSizeExpression> UE::Mutable::Private::ASTOpConditional::GetImageSizeExpression() const
```

[Разбор связанной реализации](symbols-0531.md#sym-530019)

<a id="sym-530036"></a>

## UE::Mutable::Private::ASTOpConditional::IsConditional

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConditional.h, строка 52 · function

```
bool UE::Mutable::Private::ASTOpConditional::IsConditional() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 52–52

```
52 Возвращает true
```

<a id="sym-530037"></a>

## UE::Mutable::Private::ASTOpConditional::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConditional.h, строка 53 · prototype

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpConditional::GetSourceDataDescriptor(FGetSourceDataDescriptorContext *) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530020)

<a id="sym-530038"></a>

## UE::Mutable::Private::ASTOpConstantBool::ASTOpConstantBool

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantBool.cpp, строка 14 · function

```
UE::Mutable::Private::ASTOpConstantBool::ASTOpConstantBool(bool InValue)
```

Выполняет присваивание bValue из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 14–17

```
16 Записывает в bValue значение InValue
```

<a id="sym-530039"></a>

## UE::Mutable::Private::ASTOpConstantBool::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantBool.cpp, строка 20 · function

```
void UE::Mutable::Private::ASTOpConstantBool::ForEachChild(const TFunctionRef<void (ASTChild &)>)
```

AST · строки 20–22

```
21 Пустое тело функции.
```

<a id="sym-530040"></a>

## UE::Mutable::Private::ASTOpConstantBool::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantBool.cpp, строка 25 · function

```
bool UE::Mutable::Private::ASTOpConstantBool::IsEqual(const ASTOp & OtherUntyped) const
```

AST · строки 25–33

```
27 Если (OtherUntyped.GetOpType() == GetOpType())
29   Объявляет — const ASTOpConstantBool* other = static_cast<const ASTOpConstantBool*>(&OtherUntyped);
30   Возвращает bValue == other->bValue
32 Возвращает false
```

<a id="sym-530041"></a>

## UE::Mutable::Private::ASTOpConstantBool::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantBool.cpp, строка 36 · function

```
uint32 UE::Mutable::Private::ASTOpConstantBool::Hash() const
```

AST · строки 36–43

```
38 Объявляет — uint32 Result = GetTypeHash(GetOpType());
40 Записывает в Result значение HashCombineFast(Result, GetTypeHash(bValue))
42 Возвращает Result
```

<a id="sym-530042"></a>

## UE::Mutable::Private::ASTOpConstantBool::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantBool.cpp, строка 46 · function

```
UE::Mutable::Private::Ptr<ASTOp> UE::Mutable::Private::ASTOpConstantBool::Clone(MapChildFuncRef) const
```

AST · строки 46–51

```
48 Объявляет — Ptr<ASTOpConstantBool> New = new ASTOpConstantBool();
49 Записывает в New->bValue значение bValue
50 Возвращает New
```

<a id="sym-530043"></a>

## UE::Mutable::Private::ASTOpConstantBool::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantBool.cpp, строка 54 · function

```
void UE::Mutable::Private::ASTOpConstantBool::Link(FProgram & Program,FLinkerOptions *)
```

AST · строки 54–68

```
56 Если (!LinkedAddress)
58   Объявляет — FOperation::BoolConstantArgs Args;
59   Вызывает FMemory::Memzero(Args)
60   Записывает в Args.bValue значение bValue
62   Операция — ++Program.NumOps
63   Записывает в LinkedAddress значение MakeProgramAddress(GetOpType(), Program.ByteCode.Num())
65   Вызывает AppendCode(Program.ByteCode, GetOpType())
66   Вызывает AppendCode(Program.ByteCode, Args)
```

<a id="sym-530044"></a>

## UE::Mutable::Private::ASTOpConstantBool::EvaluateBool

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantBool.cpp, строка 71 · function

```
ASTOp::FBoolEvalResult UE::Mutable::Private::ASTOpConstantBool::EvaluateBool(ASTOpList &,FEvaluateBoolCache *) const
```

Выбирает возвращаемое выражение по условию bValue. При истинном условии вычисляется BET_TRUE, при ложном — BET_FALSE.

AST · строки 71–74

```
73 Возвращает bValue ? BET_TRUE : BET_FALSE
```

<a id="sym-530045"></a>

## UE::Mutable::Private::ASTOpConstantBool::IsConstantBool

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantBool.cpp, строка 77 · function

```
bool UE::Mutable::Private::ASTOpConstantBool::IsConstantBool(const Ptr<ASTOp> & Op,bool & bOutValue)
```

AST · строки 77–88

```
79 Если (Op && Op->GetOpType() == EOpType::BO_CONSTANT)
81   Объявляет — const ASTOpConstantBool* TypedOp = static_cast<const ASTOpConstantBool*>(Op.get());
82   Записывает в bOutValue значение TypedOp->bValue
84   Возвращает true
87 Возвращает false
```

<a id="sym-530046"></a>

## UE::Mutable::Private::ASTOpConstantBool::ASTOpConstantBool

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantBool.h, строка 23 · prototype

```
UE::Mutable::Private::ASTOpConstantBool::ASTOpConstantBool(bool bValue=true)
```

[Разбор связанной реализации](symbols-0531.md#sym-530038)

<a id="sym-530047"></a>

## UE::Mutable::Private::ASTOpConstantBool::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantBool.h, строка 25 · function

```
EOpType UE::Mutable::Private::ASTOpConstantBool::GetOpType() const
```

AST · строки 25–25

```
25 Возвращает EOpType::BO_CONSTANT
```

<a id="sym-530048"></a>

## UE::Mutable::Private::ASTOpConstantBool::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantBool.h, строка 26 · prototype

```
uint32 UE::Mutable::Private::ASTOpConstantBool::Hash() const
```

[Разбор связанной реализации](symbols-0531.md#sym-530041)

<a id="sym-530049"></a>

## UE::Mutable::Private::ASTOpConstantBool::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantBool.h, строка 27 · prototype

```
void UE::Mutable::Private::ASTOpConstantBool::ForEachChild(const TFunctionRef<void (ASTChild &)>)
```

[Разбор связанной реализации](symbols-0531.md#sym-530039)

<a id="sym-530050"></a>

## UE::Mutable::Private::ASTOpConstantBool::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantBool.h, строка 28 · prototype

```
bool UE::Mutable::Private::ASTOpConstantBool::IsEqual(const ASTOp &) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530040)

<a id="sym-530051"></a>

## UE::Mutable::Private::ASTOpConstantBool::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantBool.h, строка 29 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpConstantBool::Clone(MapChildFuncRef) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530042)

<a id="sym-530052"></a>

## UE::Mutable::Private::ASTOpConstantBool::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantBool.h, строка 30 · prototype

```
void UE::Mutable::Private::ASTOpConstantBool::Link(FProgram &,FLinkerOptions *)
```

[Разбор связанной реализации](symbols-0531.md#sym-530043)

<a id="sym-530053"></a>

## UE::Mutable::Private::ASTOpConstantBool::EvaluateBool

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantBool.h, строка 31 · prototype

```
FBoolEvalResult UE::Mutable::Private::ASTOpConstantBool::EvaluateBool(ASTOpList & Facts,FEvaluateBoolCache *) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530044)

<a id="sym-530054"></a>

## UE::Mutable::Private::ASTOpConstantBool::IsConstantBool

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantBool.h, строка 33 · prototype

```
bool UE::Mutable::Private::ASTOpConstantBool::IsConstantBool(const Ptr<ASTOp> & Op,bool & bOutValue)
```

[Разбор связанной реализации](symbols-0531.md#sym-530045)

<a id="sym-530055"></a>

## UE::Mutable::Private::ASTOpConstantColor::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantColor.cpp, строка 14 · function

```
void UE::Mutable::Private::ASTOpConstantColor::ForEachChild(const TFunctionRef<void (ASTChild &)>)
```

AST · строки 14–16

```
15 Пустое тело функции.
```

<a id="sym-530056"></a>

## UE::Mutable::Private::ASTOpConstantColor::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantColor.cpp, строка 19 · function

```
bool UE::Mutable::Private::ASTOpConstantColor::IsEqual(const ASTOp & OtherUntyped) const
```

AST · строки 19–35

```
21 Если (OtherUntyped.GetOpType() == GetOpType())
23   Объявляет — const ASTOpConstantColor* other = static_cast<const ASTOpConstantColor*>(&OtherUntyped);
27   Если (FMath::IsNaN(Value[0]) || FMath::IsNaN(other->Value[0]))
29     Возвращает FMath::IsNaN(Value[0]) == FMath::IsNaN(other->Value[0])
32   Возвращает Value == other->Value
34 Возвращает false
```

<a id="sym-530057"></a>

## UE::Mutable::Private::ASTOpConstantColor::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantColor.cpp, строка 38 · function

```
uint32 UE::Mutable::Private::ASTOpConstantColor::Hash() const
```

AST · строки 38–45

```
40 Объявляет — uint32 Result = GetTypeHash(GetOpType());
42 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Value))
44 Возвращает Result
```

<a id="sym-530058"></a>

## UE::Mutable::Private::ASTOpConstantColor::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantColor.cpp, строка 48 · function

```
UE::Mutable::Private::Ptr<ASTOp> UE::Mutable::Private::ASTOpConstantColor::Clone(MapChildFuncRef) const
```

AST · строки 48–53

```
50 Объявляет — Ptr<ASTOpConstantColor> New = new ASTOpConstantColor();
51 Записывает в New->Value значение Value
52 Возвращает New
```

<a id="sym-530059"></a>

## UE::Mutable::Private::ASTOpConstantColor::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantColor.cpp, строка 56 · function

```
void UE::Mutable::Private::ASTOpConstantColor::Link(FProgram & Program,FLinkerOptions *)
```

AST · строки 56–70

```
58 Если (!LinkedAddress)
60   Объявляет — FOperation::ColorConstantArgs Args;
61   Вызывает FMemory::Memzero(Args)
62   Записывает в Args.Value значение Value
64   Операция — ++Program.NumOps
65   Записывает в LinkedAddress значение MakeProgramAddress(GetOpType(), Program.ByteCode.Num())
67   Вызывает AppendCode(Program.ByteCode, GetOpType())
68   Вызывает AppendCode(Program.ByteCode, Args)
```

<a id="sym-530060"></a>

## UE::Mutable::Private::ASTOpConstantColor::IsColorConstant

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantColor.cpp, строка 73 · function

```
bool UE::Mutable::Private::ASTOpConstantColor::IsColorConstant(FVector4f & OutColor) const
```

AST · строки 73–77

```
75 Записывает в OutColor значение Value
76 Возвращает true
```

<a id="sym-530061"></a>

## UE::Mutable::Private::ASTOpConstantColor::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantColor.h, строка 23 · function

```
EOpType UE::Mutable::Private::ASTOpConstantColor::GetOpType() const
```

AST · строки 23–23

```
23 Возвращает EOpType::CO_CONSTANT
```

<a id="sym-530062"></a>

## UE::Mutable::Private::ASTOpConstantColor::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantColor.h, строка 24 · prototype

```
uint32 UE::Mutable::Private::ASTOpConstantColor::Hash() const
```

[Разбор связанной реализации](symbols-0531.md#sym-530057)

<a id="sym-530063"></a>

## UE::Mutable::Private::ASTOpConstantColor::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantColor.h, строка 25 · prototype

```
void UE::Mutable::Private::ASTOpConstantColor::ForEachChild(const TFunctionRef<void (ASTChild &)>)
```

[Разбор связанной реализации](symbols-0531.md#sym-530055)

<a id="sym-530064"></a>

## UE::Mutable::Private::ASTOpConstantColor::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantColor.h, строка 26 · prototype

```
bool UE::Mutable::Private::ASTOpConstantColor::IsEqual(const ASTOp &) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530056)

<a id="sym-530065"></a>

## UE::Mutable::Private::ASTOpConstantColor::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantColor.h, строка 27 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpConstantColor::Clone(MapChildFuncRef) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530058)

<a id="sym-530066"></a>

## UE::Mutable::Private::ASTOpConstantColor::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantColor.h, строка 28 · prototype

```
void UE::Mutable::Private::ASTOpConstantColor::Link(FProgram &,FLinkerOptions *)
```

[Разбор связанной реализации](symbols-0531.md#sym-530059)

<a id="sym-530067"></a>

## UE::Mutable::Private::ASTOpConstantColor::IsColorConstant

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantColor.h, строка 29 · prototype

```
bool UE::Mutable::Private::ASTOpConstantColor::IsColorConstant(FVector4f & OutColor) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530060)

<a id="sym-530068"></a>

## UE::Mutable::Private::ASTOpConstantExtensionData::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantExtensionData.cpp, строка 14 · function

```
bool UE::Mutable::Private::ASTOpConstantExtensionData::IsEqual(const ASTOp & OtherUntyped) const
```

AST · строки 14–23

```
16 Если (OtherUntyped.GetOpType() == GetOpType())
18   Объявляет — const ASTOpConstantExtensionData* Other = static_cast<const ASTOpConstantExtensionData*>(&OtherUntyped);
19   Возвращает Other->ExtensionDataId == ExtensionDataId
22 Возвращает false
```

<a id="sym-530069"></a>

## UE::Mutable::Private::ASTOpConstantExtensionData::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantExtensionData.cpp, строка 27 · function

```
UE::Mutable::Private::Ptr<ASTOp> UE::Mutable::Private::ASTOpConstantExtensionData::Clone(MapChildFuncRef MapChild) const
```

AST · строки 27–33

```
29 Объявляет — Ptr<ASTOpConstantExtensionData> Result = new ASTOpConstantExtensionData();
30 Записывает в Result->ExtensionDataId значение ExtensionDataId
32 Возвращает Result
```

<a id="sym-530070"></a>

## UE::Mutable::Private::ASTOpConstantExtensionData::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantExtensionData.cpp, строка 37 · function

```
uint32 UE::Mutable::Private::ASTOpConstantExtensionData::Hash() const
```

AST · строки 37–44

```
39 Объявляет — uint32 Result = GetTypeHash(GetOpType());
41 Записывает в Result значение HashCombineFast(Result, GetTypeHash(ExtensionDataId))
43 Возвращает Result
```

<a id="sym-530071"></a>

## UE::Mutable::Private::ASTOpConstantExtensionData::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantExtensionData.cpp, строка 48 · function

```
void UE::Mutable::Private::ASTOpConstantExtensionData::Link(FProgram & Program,FLinkerOptions * Options)
```

AST · строки 48–63

```
50 Если (!LinkedAddress)
52   Объявляет — FOperation::ExternalDataConstantArgs Args;
53   Вызывает FMemory::Memzero(Args)
55   Записывает в Args.ExternalObjectId значение ExtensionDataId
57   Операция — ++Program.NumOps
58   Записывает в LinkedAddress значение MakeProgramAddress(GetOpType(), Program.ByteCode.Num())
60   Вызывает AppendCode(Program.ByteCode, GetOpType())
61   Вызывает AppendCode(Program.ByteCode, Args)
```

<a id="sym-530072"></a>

## UE::Mutable::Private::ASTOpConstantExtensionData::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantExtensionData.h, строка 24 · function

```
EOpType UE::Mutable::Private::ASTOpConstantExtensionData::GetOpType() const
```

AST · строки 24–24

```
24 Возвращает EOpType::ED_CONSTANT
```

<a id="sym-530073"></a>

## UE::Mutable::Private::ASTOpConstantExtensionData::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantExtensionData.h, строка 25 · function

```
void UE::Mutable::Private::ASTOpConstantExtensionData::ForEachChild(const TFunctionRef<void (ASTChild &)>)
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-530074"></a>

## UE::Mutable::Private::ASTOpConstantExtensionData::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantExtensionData.h, строка 26 · prototype

```
bool UE::Mutable::Private::ASTOpConstantExtensionData::IsEqual(const ASTOp & OtherUntyped) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530068)

<a id="sym-530075"></a>

## UE::Mutable::Private::ASTOpConstantExtensionData::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantExtensionData.h, строка 27 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpConstantExtensionData::Clone(MapChildFuncRef MapChild) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530069)

<a id="sym-530076"></a>

## UE::Mutable::Private::ASTOpConstantExtensionData::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantExtensionData.h, строка 28 · prototype

```
uint32 UE::Mutable::Private::ASTOpConstantExtensionData::Hash() const
```

[Разбор связанной реализации](symbols-0531.md#sym-530070)

<a id="sym-530077"></a>

## UE::Mutable::Private::ASTOpConstantExtensionData::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantExtensionData.h, строка 29 · prototype

```
void UE::Mutable::Private::ASTOpConstantExtensionData::Link(FProgram & Program,FLinkerOptions *)
```

[Разбор связанной реализации](symbols-0531.md#sym-530071)

<a id="sym-530078"></a>

## UE::Mutable::Private::ASTOpConstantInt::ASTOpConstantInt

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantInt.cpp, строка 14 · function

```
UE::Mutable::Private::ASTOpConstantInt::ASTOpConstantInt(int32 InValue)
```

Выполняет присваивание Value из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 14–17

```
16 Записывает в Value значение InValue
```

<a id="sym-530079"></a>

## UE::Mutable::Private::ASTOpConstantInt::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantInt.cpp, строка 20 · function

```
void UE::Mutable::Private::ASTOpConstantInt::ForEachChild(const TFunctionRef<void (ASTChild &)>)
```

AST · строки 20–22

```
21 Пустое тело функции.
```

<a id="sym-530080"></a>

## UE::Mutable::Private::ASTOpConstantInt::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantInt.cpp, строка 25 · function

```
bool UE::Mutable::Private::ASTOpConstantInt::IsEqual(const ASTOp & OtherUntyped) const
```

AST · строки 25–33

```
27 Если (OtherUntyped.GetOpType() == GetOpType())
29   Объявляет — const ASTOpConstantInt* Other = static_cast<const ASTOpConstantInt*>(&OtherUntyped);
30   Возвращает Value == Other->Value
32 Возвращает false
```

<a id="sym-530081"></a>

## UE::Mutable::Private::ASTOpConstantInt::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantInt.cpp, строка 36 · function

```
uint32 UE::Mutable::Private::ASTOpConstantInt::Hash() const
```

AST · строки 36–43

```
38 Объявляет — uint32 Result = GetTypeHash(GetOpType());
40 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Value))
42 Возвращает Result
```

<a id="sym-530082"></a>

## UE::Mutable::Private::ASTOpConstantInt::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantInt.cpp, строка 46 · function

```
UE::Mutable::Private::Ptr<ASTOp> UE::Mutable::Private::ASTOpConstantInt::Clone(MapChildFuncRef) const
```

AST · строки 46–51

```
48 Объявляет — Ptr<ASTOpConstantInt> New = new ASTOpConstantInt();
49 Записывает в New->Value значение Value
50 Возвращает New
```

<a id="sym-530083"></a>

## UE::Mutable::Private::ASTOpConstantInt::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantInt.cpp, строка 54 · function

```
void UE::Mutable::Private::ASTOpConstantInt::Link(FProgram & Program,FLinkerOptions *)
```

AST · строки 54–68

```
56 Если (!LinkedAddress)
58   Объявляет — FOperation::IntConstantArgs Args;
59   Вызывает FMemory::Memzero(Args)
60   Записывает в Args.Value значение Value
62   Операция — ++Program.NumOps
63   Записывает в LinkedAddress значение MakeProgramAddress(GetOpType(), Program.ByteCode.Num())
65   Вызывает AppendCode(Program.ByteCode, GetOpType())
66   Вызывает AppendCode(Program.ByteCode, Args)
```

<a id="sym-530084"></a>

## UE::Mutable::Private::ASTOpConstantInt::EvaluateInt

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantInt.cpp, строка 71 · function

```
int32 UE::Mutable::Private::ASTOpConstantInt::EvaluateInt(ASTOpList &,bool & bOutUnknown) const
```

AST · строки 71–75

```
73 Записывает в bOutUnknown значение false
74 Возвращает Value
```

<a id="sym-530085"></a>

## UE::Mutable::Private::ASTOpConstantInt::ASTOpConstantInt

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantInt.h, строка 23 · prototype

```
UE::Mutable::Private::ASTOpConstantInt::ASTOpConstantInt(int Value=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-530086"></a>

## UE::Mutable::Private::ASTOpConstantInt::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantInt.h, строка 25 · function

```
EOpType UE::Mutable::Private::ASTOpConstantInt::GetOpType() const
```

AST · строки 25–25

```
25 Возвращает EOpType::NU_CONSTANT
```

<a id="sym-530087"></a>

## UE::Mutable::Private::ASTOpConstantInt::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantInt.h, строка 26 · prototype

```
uint32 UE::Mutable::Private::ASTOpConstantInt::Hash() const
```

[Разбор связанной реализации](symbols-0531.md#sym-530081)

<a id="sym-530088"></a>

## UE::Mutable::Private::ASTOpConstantInt::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantInt.h, строка 27 · prototype

```
void UE::Mutable::Private::ASTOpConstantInt::ForEachChild(const TFunctionRef<void (ASTChild &)>)
```

[Разбор связанной реализации](symbols-0531.md#sym-530079)

<a id="sym-530089"></a>

## UE::Mutable::Private::ASTOpConstantInt::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantInt.h, строка 28 · prototype

```
bool UE::Mutable::Private::ASTOpConstantInt::IsEqual(const ASTOp &) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530080)

<a id="sym-530090"></a>

## UE::Mutable::Private::ASTOpConstantInt::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantInt.h, строка 29 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpConstantInt::Clone(MapChildFuncRef) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530082)

<a id="sym-530091"></a>

## UE::Mutable::Private::ASTOpConstantInt::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantInt.h, строка 30 · prototype

```
void UE::Mutable::Private::ASTOpConstantInt::Link(FProgram &,FLinkerOptions *)
```

[Разбор связанной реализации](symbols-0531.md#sym-530083)

<a id="sym-530092"></a>

## UE::Mutable::Private::ASTOpConstantInt::EvaluateInt

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantInt.h, строка 31 · prototype

```
int32 UE::Mutable::Private::ASTOpConstantInt::EvaluateInt(ASTOpList & Facts,bool & bOutUnknown) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530084)

<a id="sym-530093"></a>

## UE::Mutable::Private::ASTOpConstantMatrix::ASTOpConstantMatrix

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantMatrix.cpp, строка 5 · function

```
UE::Mutable::Private::ASTOpConstantMatrix::ASTOpConstantMatrix(FMatrix44f InitValue)
```

Границы Ctags · строки 5–7

```
6 Пустое тело функции.
```

<a id="sym-530094"></a>

## UE::Mutable::Private::ASTOpConstantMatrix::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantMatrix.cpp, строка 9 · function

```
uint32 UE::Mutable::Private::ASTOpConstantMatrix::Hash() const
```

Границы Ctags · строки 9–16

```
11 Объявляет — uint32 Result = GetTypeHash(GetOpType());
13 Записывает в Result значение HashCombineFast(Result, value.ComputeHash())
15 Возвращает Result
```

<a id="sym-530095"></a>

## UE::Mutable::Private::ASTOpConstantMatrix::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantMatrix.cpp, строка 18 · function

```
bool UE::Mutable::Private::ASTOpConstantMatrix::IsEqual(const ASTOp & otherUntyped) const
```

Границы Ctags · строки 18–27

```
20 Если (otherUntyped.GetOpType() == GetOpType())
22   Объявляет — const ASTOpConstantMatrix* other = static_cast<const ASTOpConstantMatrix*>(&otherUntyped);
23   Возвращает value == other->value
26 Возвращает false
```

<a id="sym-530096"></a>

## UE::Mutable::Private::ASTOpConstantMatrix::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantMatrix.cpp, строка 29 · function

```
UE::Mutable::Private::Ptr<UE::Mutable::Private::ASTOp> UE::Mutable::Private::ASTOpConstantMatrix::Clone(MapChildFuncRef mapChild) const
```

Границы Ctags · строки 29–34

```
31 Объявляет — Ptr<ASTOpConstantMatrix> n = new ASTOpConstantMatrix();
32 Записывает в n->value значение value
33 Возвращает n
```

<a id="sym-530097"></a>

## UE::Mutable::Private::ASTOpConstantMatrix::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantMatrix.cpp, строка 36 · function

```
void UE::Mutable::Private::ASTOpConstantMatrix::Link(FProgram & Program,FLinkerOptions * Options)
```

Границы Ctags · строки 36–50

```
38 Если (!LinkedAddress)
40   Объявляет — FOperation::MatrixConstantArgs Args;
41   Вызывает FMemory::Memzero(Args)
42   Записывает в Args.value значение Program.AddConstant(value)
44   Операция — ++Program.NumOps
45   Записывает в LinkedAddress значение MakeProgramAddress(GetOpType(), Program.ByteCode.Num())
47   Вызывает AppendCode(Program.ByteCode, GetOpType())
48   Вызывает AppendCode(Program.ByteCode, Args)
```

<a id="sym-530098"></a>

## UE::Mutable::Private::ASTOpConstantMatrix::ASTOpConstantMatrix

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantMatrix.h, строка 28 · prototype

```
UE::Mutable::Private::ASTOpConstantMatrix::ASTOpConstantMatrix(FMatrix44f value=FMatrix44f::Identity)
```

[Разбор связанной реализации](symbols-0531.md#sym-530093)

<a id="sym-530099"></a>

## UE::Mutable::Private::ASTOpConstantMatrix::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantMatrix.h, строка 30 · function

```
EOpType UE::Mutable::Private::ASTOpConstantMatrix::GetOpType() const
```

AST · строки 30–30

```
30 Возвращает EOpType::MA_CONSTANT
```

<a id="sym-530100"></a>

## UE::Mutable::Private::ASTOpConstantMatrix::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantMatrix.h, строка 31 · prototype

```
uint32 UE::Mutable::Private::ASTOpConstantMatrix::Hash() const
```

[Разбор связанной реализации](symbols-0531.md#sym-530094)

<a id="sym-530101"></a>

## UE::Mutable::Private::ASTOpConstantMatrix::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantMatrix.h, строка 32 · function

```
void UE::Mutable::Private::ASTOpConstantMatrix::ForEachChild(const TFunctionRef<void (ASTChild &)>)
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-530102"></a>

## UE::Mutable::Private::ASTOpConstantMatrix::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantMatrix.h, строка 33 · prototype

```
bool UE::Mutable::Private::ASTOpConstantMatrix::IsEqual(const ASTOp & otherUntyped) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530095)

<a id="sym-530103"></a>

## UE::Mutable::Private::ASTOpConstantMatrix::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantMatrix.h, строка 34 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpConstantMatrix::Clone(MapChildFuncRef mapChild) const
```

Реализация для этой записи пока не установлена.

<a id="sym-530104"></a>

## UE::Mutable::Private::ASTOpConstantMatrix::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantMatrix.h, строка 35 · prototype

```
void UE::Mutable::Private::ASTOpConstantMatrix::Link(FProgram & program,FLinkerOptions * Options)
```

[Разбор связанной реализации](symbols-0531.md#sym-530097)

<a id="sym-530105"></a>

## UE::Mutable::Private::ASTOpConstantProjector::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantProjector.cpp, строка 17 · function

```
void UE::Mutable::Private::ASTOpConstantProjector::ForEachChild(const TFunctionRef<void (ASTChild &)>)
```

AST · строки 17–19

```
18 Пустое тело функции.
```

<a id="sym-530106"></a>

## UE::Mutable::Private::ASTOpConstantProjector::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantProjector.cpp, строка 22 · function

```
uint32 UE::Mutable::Private::ASTOpConstantProjector::Hash() const
```

AST · строки 22–30

```
24 Объявляет — uint32 Result = GetTypeHash(GetOpType());
26 Записывает в Result значение HashCombineFast(Result, GetTypeHash(value.position))
27 Записывает в Result значение HashCombineFast(Result, GetTypeHash(value.direction))
29 Возвращает Result
```

<a id="sym-530107"></a>

## UE::Mutable::Private::ASTOpConstantProjector::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantProjector.cpp, строка 33 · function

```
bool UE::Mutable::Private::ASTOpConstantProjector::IsEqual(const ASTOp & otherUntyped) const
```

AST · строки 33–41

```
35 Если (otherUntyped.GetOpType() == GetOpType())
37   Объявляет — const ASTOpConstantProjector* other = static_cast<const ASTOpConstantProjector*>(&otherUntyped);
38   Возвращает value == other->value
40 Возвращает false
```

<a id="sym-530108"></a>

## UE::Mutable::Private::ASTOpConstantProjector::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantProjector.cpp, строка 44 · function

```
UE::Mutable::Private::Ptr<ASTOp> UE::Mutable::Private::ASTOpConstantProjector::Clone(MapChildFuncRef) const
```

AST · строки 44–49

```
46 Объявляет — Ptr<ASTOpConstantProjector> n = new ASTOpConstantProjector();
47 Записывает в n->value значение value
48 Возвращает n
```

<a id="sym-530109"></a>

## UE::Mutable::Private::ASTOpConstantProjector::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantProjector.cpp, строка 52 · function

```
void UE::Mutable::Private::ASTOpConstantProjector::Link(FProgram & Program,FLinkerOptions *)
```

AST · строки 52–66

```
54 Если (!LinkedAddress)
56   Объявляет — FOperation::ResourceConstantArgs Args;
57   Вызывает FMemory::Memzero(Args)
58   Записывает в Args.value значение Program.AddConstant(value)
60   Операция — ++Program.NumOps
61   Записывает в LinkedAddress значение MakeProgramAddress(GetOpType(), Program.ByteCode.Num())
63   Вызывает AppendCode(Program.ByteCode, GetOpType())
64   Вызывает AppendCode(Program.ByteCode, Args)
```

<a id="sym-530110"></a>

## UE::Mutable::Private::ASTOpConstantProjector::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantProjector.h, строка 29 · function

```
EOpType UE::Mutable::Private::ASTOpConstantProjector::GetOpType() const
```

AST · строки 29–29

```
29 Возвращает EOpType::PR_CONSTANT
```

<a id="sym-530111"></a>

## UE::Mutable::Private::ASTOpConstantProjector::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantProjector.h, строка 30 · prototype

```
uint32 UE::Mutable::Private::ASTOpConstantProjector::Hash() const
```

[Разбор связанной реализации](symbols-0531.md#sym-530106)

<a id="sym-530112"></a>

## UE::Mutable::Private::ASTOpConstantProjector::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantProjector.h, строка 31 · prototype

```
void UE::Mutable::Private::ASTOpConstantProjector::ForEachChild(const TFunctionRef<void (ASTChild &)>)
```

[Разбор связанной реализации](symbols-0531.md#sym-530105)

<a id="sym-530113"></a>

## UE::Mutable::Private::ASTOpConstantProjector::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantProjector.h, строка 32 · prototype

```
bool UE::Mutable::Private::ASTOpConstantProjector::IsEqual(const ASTOp & otherUntyped) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530107)

<a id="sym-530114"></a>

## UE::Mutable::Private::ASTOpConstantProjector::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantProjector.h, строка 33 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpConstantProjector::Clone(MapChildFuncRef mapChild) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530108)

<a id="sym-530115"></a>

## UE::Mutable::Private::ASTOpConstantProjector::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantProjector.h, строка 34 · prototype

```
void UE::Mutable::Private::ASTOpConstantProjector::Link(FProgram & program,FLinkerOptions *)
```

[Разбор связанной реализации](symbols-0531.md#sym-530109)

<a id="sym-530116"></a>

## UE::Mutable::Private::ASTOpConstantResource::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantResource.cpp, строка 24 · function

```
void UE::Mutable::Private::ASTOpConstantResource::ForEachChild(const TFunctionRef<void (ASTChild &)> f)
```

AST · строки 24–31

```
27 Перебор — for (TPair<FParameterKey, ASTChild >& Element : ImageOperations)
29   Вызывает f(Element.Value)
```

<a id="sym-530117"></a>

## UE::Mutable::Private::ASTOpConstantResource::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantResource.cpp, строка 35 · function

```
bool UE::Mutable::Private::ASTOpConstantResource::IsEqual(const ASTOp & OtherUntyped) const
```

AST · строки 35–46

```
37 Если (OtherUntyped.GetOpType()==GetOpType())
39   Объявляет — const ASTOpConstantResource* Other = static_cast<const ASTOpConstantResource*>(&OtherUntyped);
40   Возвращает Type == Other->Type && ValueHash == Other->ValueHash && Value == Other->Value && SourceDataDescriptor == Other->SourceDataDescriptor && ImageOperations == Other->ImageOperations
45 Возвращает false
```

<a id="sym-530118"></a>

## UE::Mutable::Private::ASTOpConstantResource::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantResource.cpp, строка 50 · function

```
UE::Mutable::Private::Ptr<ASTOp> UE::Mutable::Private::ASTOpConstantResource::Clone(MapChildFuncRef MapChild) const
```

AST · строки 50–64

```
52 Объявляет — Ptr<ASTOpConstantResource> n = new ASTOpConstantResource();
53 Записывает в n->Type значение Type
54 Записывает в n->Value значение Value
55 Записывает в n->ValueHash значение ValueHash
56 Записывает в n->SourceDataDescriptor значение SourceDataDescriptor
58 Перебор — for (const TPair<FParameterKey, ASTChild>& ImageOperation : ImageOperations)
60   Вызывает n->ImageOperations.Add(ImageOperation.Key, ASTChild(n, MapChild(ImageOperation.Value.child())))
63 Возвращает n
```

<a id="sym-530119"></a>

## UE::Mutable::Private::ASTOpConstantResource::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantResource.cpp, строка 68 · function

```
uint32 UE::Mutable::Private::ASTOpConstantResource::Hash() const
```

AST · строки 68–75

```
70 Объявляет — uint32 Result = GetTypeHash(GetOpType());
72 Записывает в Result значение HashCombineFast(Result, GetTypeHash(ValueHash))
74 Возвращает Result
```

<a id="sym-530120"></a>

## UE::Mutable::Private::__anon219b91120111::AddConstantMesh

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantResource.cpp, строка 81 · function

```
int32 UE::Mutable::Private::__anon219b91120111::AddConstantMesh(FProgram & Program,const TManagedPtr<const FMesh> & MeshData,FLinkerOptions & Options)
```

AST с фрагментами · строки 81–301

```
83 Объявляет — auto AddMeshToProgram = [&Options, &Program](const TManagedPtr<FMesh>& Mesh) { // Use a map-based deduplication int32 MeshIndex = -1; TManagedPtr<const FMesh> MeshKey = Mesh; const int32* MeshIndexPtr = Options.MeshConstantMap.Find(MeshKey); if (!MeshIndexPtr) { MeshIndex = Program.ConstantMeshesPermanent.Add(Mesh); Options.MeshConstantMap.Add(Mesh, MeshIndex); } else { MeshIndex = *MeshIndexPtr; } check(MeshIndex >= 0) return Program.ConstantMeshContentIndices.Add(FConstantResourceIndex{(uint32)MeshIndex, 0}); };
105 Операция — static_assert(EMeshContentFlags::GeometryData < EMeshContentFlags::PoseData);
106 Операция — static_assert(EMeshContentFlags::PoseData < EMeshContentFlags::PhysicsData);
107 Операция — static_assert(EMeshContentFlags::PhysicsData < EMeshContentFlags::MetaData);
109 Объявляет — int32 FirstIndex = Program.ConstantMeshContentIndices.Num();
110 Объявляет — EMeshContentFlags MeshContentFlags = EMeshContentFlags::None;
113 Объявляет — const EMeshCopyFlags GeometryDataCopyFlags = EMeshCopyFlags::WithSurfaces | EMeshCopyFlags::WithVertexBuffers | EMeshCopyFlags::WithIndexBuffers | EMeshCopyFlags::WithLayouts | EMeshCopyFlags::WithClothData | EMeshCopyFlags::WithMorphData | EMeshCopyFlags::WithSkinWeightProfileData;
122 Объявляет — TManagedPtr<FMesh> MeshGeometryData = MeshData->Clone(GeometryDataCopyFlags);
125 Перебор — for (const TPair<EMeshBufferType, FMeshBufferSet>& AdditionalBuffer : MeshData->AdditionalBuffers)
127   Объявляет — const bool bIsGeometryBufferType = AdditionalBuffer.Key == EMeshBufferType::MeshLaplacianData || AdditionalBuffer.Key == EMeshBufferType::MeshLaplacianOffsets || AdditionalBuffer.Key == EMeshBufferType::UniqueVertexMap;
132   Если (bIsGeometryBufferType)
134     Вызывает MeshGeometryData->AdditionalBuffers.Emplace(AdditionalBuffer)
138 Записывает в MeshGeometryData->MeshIDPrefix значение 0
140 Если (MeshGeometryData->ClothSections.Num())
142   Вызывает MeshGeometryData->ClothSections[0].ClothingAsset.Reset()
145 Вызывает AddMeshToProgram(MeshGeometryData)
146 Вызывает EnumAddFlags(MeshContentFlags, EMeshContentFlags::GeometryData)
151 Объявляет — const EMeshCopyFlags PoseDataCopyFlags = EMeshCopyFlags::WithPoses | EMeshCopyFlags::WithBoneMap;
155 Объявляет — TManagedPtr<FMesh> MeshPoseData = MeshData->Clone(PoseDataCopyFlags);
157 Если (MeshData->Skeleton)
159   Вызывает MUTABLE_CPUPROFILER_SCOPE(ConvertBoneNamesToIds_Pose)
161   Объявляет — const TArray<FName>& BoneNames = MeshData->Skeleton->BoneNames;
163   Перебор — for (FBoneIdOrIndex& Bone : MeshPoseData->BoneMap)
165     Записывает в Bone.Id значение Program.AddConstant(BoneNames[Bone.Index])
168   Перебор — for (FMesh::FBonePose& BonePose : MeshPoseData->BonePoses)
170     Записывает в BonePose.BoneId.Id значение Program.AddConstant(BoneNames[BonePose.BoneId.Index])
174 Перебор — for (const TPair<EMeshBufferType, FMeshBufferSet>& AdditionalBuffer : MeshData->AdditionalBuffers)
176   Объявляет — const bool bIsPoseBufferType = AdditionalBuffer.Key == EMeshBufferType::SkeletonDeformBinding;
179   Если (bIsPoseBufferType)
181     Вызывает MeshPoseData->AdditionalBuffers.Emplace(AdditionalBuffer)
185 Записывает в MeshPoseData->MeshIDPrefix значение 0
186 Вызывает AddMeshToProgram(MeshPoseData)
187 Вызывает EnumAddFlags(MeshContentFlags, EMeshContentFlags::PoseData)
192 Объявляет — const EMeshCopyFlags PhysicsDataCopyFlags = EMeshCopyFlags::WithAdditionalPhysics | EMeshCopyFlags::WithPhysicsBody;
196 Объявляет — TManagedPtr<FMesh> MeshPhysicsData = MeshData->Clone(PhysicsDataCopyFlags);
198 Если (MeshPhysicsData->PhysicsBody)
200   Объявляет — TManagedPtr<FPhysicsBody> PhysicsBody = StaticCastManagedPtr<const FPhysicsBody>(MeshData->PhysicsBody)->Clone();
201   Записывает в MeshPhysicsData->PhysicsBody значение PhysicsBody
203   Вызывает PhysicsBody->BoneIds.Reset(PhysicsBody->GetBodyCount())
204   Перебор — for (FName BoneName : PhysicsBody->BodiesBoneNames)
206     Вызывает PhysicsBody->BoneIds.Add(Program.AddConstant(BoneName))
211 Перебор — for (const TPair<EMeshBufferType, FMeshBufferSet>& AdditionalBuffer : MeshData->AdditionalBuffers)
213   Объявляет — const bool bIsPhysicsBufferType = AdditionalBuffer.Key == EMeshBufferType::PhysicsBodyDeformBinding || AdditionalBuffer.Key == EMeshBufferType::PhysicsBodyDeformSelection || AdditionalBuffer.Key == EMeshBufferType::PhysicsBodyDeformOffsets;
218   Если (bIsPhysicsBufferType)
220     Вызывает MeshPhysicsData->AdditionalBuffers.Emplace(AdditionalBuffer)
224 Записывает в MeshPhysicsData->MeshIDPrefix значение 0
225 Вызывает AddMeshToProgram(MeshPhysicsData)
226 Вызывает EnumAddFlags(MeshContentFlags, EMeshContentFlags::PhysicsData)
231 Объявляет — const EMeshCopyFlags MetadataDataCopyFlags = EMeshCopyFlags::WithSurfaces | EMeshCopyFlags::WithMorphMetaData | EMeshCopyFlags::WithSkinWeightProfileMetaData;
236 Объявляет — TManagedPtr<FMesh> MeshMetadataData = MeshData->Clone(MetadataDataCopyFlags);
240 Объявляет — FMeshBufferSet VertexMeshFormat;
241 Объявляет — const FMeshBufferSet& VertexBufferSet = MeshData->VertexBuffers;
243 Записывает в VertexMeshFormat.ElementCount значение VertexBufferSet.ElementCount
245 Объявляет — const int32 NumVertexBuffers = VertexBufferSet.Buffers.Num();
246 Вызывает VertexMeshFormat.Buffers.SetNum(NumVertexBuffers)
248 Цикл — for (int32 BufferIndex = 0; BufferIndex < NumVertexBuffers; ++BufferIndex)
250   Записывает в VertexMeshFormat.Buffers[BufferIndex].Channels значение VertexBufferSet.Buffers[BufferIndex].Channels
251   Записывает в VertexMeshFormat.Buffers[BufferIndex].ElementSize значение VertexBufferSet.Buffers[BufferIndex].ElementSize
254 Записывает в MeshMetadataData->VertexBuffers значение MoveTemp(VertexMeshFormat)
255 Вызывает EnumAddFlags(MeshMetadataData->VertexBuffers.Flags, EMeshBufferSetFlags::IsDescriptor)
259 Объявляет — FMeshBufferSet IndexMeshFormat;
260 Объявляет — const FMeshBufferSet& IndexBufferSet = MeshData->IndexBuffers;
262 Записывает в IndexMeshFormat.ElementCount значение IndexBufferSet.ElementCount
264 Объявляет — const int32 NumIndexBuffers = IndexBufferSet.Buffers.Num();
265 Вызывает IndexMeshFormat.Buffers.SetNum(NumIndexBuffers)
267 Цикл — for (int32 BufferIndex = 0; BufferIndex < NumIndexBuffers; ++BufferIndex)
269   Записывает в IndexMeshFormat.Buffers[BufferIndex].Channels значение IndexBufferSet.Buffers[BufferIndex].Channels
270   Записывает в IndexMeshFormat.Buffers[BufferIndex].ElementSize значение IndexBufferSet.Buffers[BufferIndex].ElementSize
273 Записывает в MeshMetadataData->IndexBuffers значение MoveTemp(IndexMeshFormat)
274 Вызывает EnumAddFlags(MeshMetadataData->IndexBuffers.Flags, EMeshBufferSetFlags::IsDescriptor)
278 Вызывает MeshMetadataData->ClothSections.SetNum(MeshData->ClothSections.Num())
279 Цикл — for (int32 ClothSectionIndex = 0; ClothSectionIndex < MeshMetadataData->ClothSections.Num(); ++ClothSectionIndex)
281   Записывает в MeshMetadataData->ClothSections[ClothSectionIndex].AssetLODIndex значение MeshData->ClothSections[ClothSectionIndex].AssetLODIndex
284 Записывает в MeshMetadataData->MeshIDPrefix значение 0
285 Вызывает AddMeshToProgram(MeshMetadataData)
286 Вызывает EnumAddFlags(MeshContentFlags, EMeshContentFlags::MetaData)
291 Вызывает check(Program.ConstantMeshContentIndices.Num() - FirstIndex == 4)
293 Объявляет — FMeshContentRange MeshContentRange;
295 Вызывает FMemory::Memzero(MeshContentRange)
296 Вызывает MeshContentRange.SetFirstIndex((uint32)FirstIndex)
297 Вызывает MeshContentRange.SetContentFlags(MeshContentFlags)
298 Записывает в MeshContentRange.MeshIDPrefix значение MeshData->MeshIDPrefix
300 Возвращает Program.ConstantMeshes.Add(MeshContentRange)
```

<a id="sym-530121"></a>

## UE::Mutable::Private::__anon219b91120111::AddConstantMesh::__anon219b91120202

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantResource.cpp, строка 84 · function

```
UE::Mutable::Private::__anon219b91120111::AddConstantMesh::__anon219b91120202(const TManagedPtr<FMesh>& Mesh)
```

Лямбда AST с фрагментами · строки 84–101

```
83 Захват лямбды — [&Options, &Program]
86 Объявляет — int32 MeshIndex = -1;
87 Объявляет — TManagedPtr<const FMesh> MeshKey = Mesh;
88 Объявляет — const int32* MeshIndexPtr = Options.MeshConstantMap.Find(MeshKey);
89 Если (!MeshIndexPtr)
91   Записывает в MeshIndex значение Program.ConstantMeshesPermanent.Add(Mesh)
92   Вызывает Options.MeshConstantMap.Add(Mesh, MeshIndex)
94 Иначе
96   Записывает в MeshIndex значение *MeshIndexPtr
99 Вызывает check(MeshIndex >= 0)
100 Возвращает Program.ConstantMeshContentIndices.Add(FConstantResourceIndex{(uint32)MeshIndex, 0})
```

<a id="sym-530122"></a>

## UE::Mutable::Private::__anon219b91120111::AddConstantImage

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantResource.cpp, строка 304 · function

```
uint32 UE::Mutable::Private::__anon219b91120111::AddConstantImage(FProgram & Program,const TManagedPtr<const FImage> & Image,const FSourceDataDescriptor & SourceDataDescriptor,FLinkerOptions & Options)
```

AST · строки 304–450

```
306 Вызывает MUTABLE_CPUPROFILER_SCOPE(AddConstantImage)
308 Вызывает check(Image->GetSizeX() * Image->GetSizeY() > 0)
310 Объявляет — FImageOperator& ImOp = Options.ImageOperator;
312 Если (!Options.bSeparateImageMips)
315   Объявляет — int32 ImageIndex = Program.ConstantImageLODsPermanent.Add(Image);
316   Вызывает Options.ImageConstantMipMap.Add(Image, ImageIndex)
318   Объявляет — FImageLODRange LODRange { .FirstIndex = Program.ConstantImageLODIndices.Add({ uint32(ImageIndex), 0 }), .ImageSizeX = Image->GetSizeX(), .ImageSizeY = Image->GetSizeY(), .LODCount = (uint8)Image->GetLODCount(), .NumLODsInTail = (uint8)Image->GetLODCount(), .Flags = Image->Flags, .ImageFormat = Image->GetFormat(), };
329   Возвращает Program.ConstantImages.Add(LODRange)
332 Объявляет — auto AddImageToProgram = [&Program, &Options](const TManagedPtr<FImage>& Image) -> int32 { MUTABLE_CPUPROFILER_SCOPE(Deduplicate); const int32* FoundStoreIndex = Options.ImageConstantMipMap.Find(Image); if (FoundStoreIndex) { return Program.ConstantImageLODIndices.Add({ uint32(*FoundStoreIndex), 0 }); } else { int32 StoreIndex = Program.ConstantImageLODsPermanent.Add(Image); Options.ImageConstantMipMap.Add(Image, StoreIndex); return Program.ConstantImageLODIndices.Add({ uint32(StoreIndex), 0 }); } };
350 Объявляет — int32 LODsToStore = Image->GetLODCount();
351 Если (SourceDataDescriptor.bNoMipmaps)
353   Записывает в LODsToStore значение FMath::Min(LODsToStore, 1)
355 Иначе
355   Если (!(Image->Flags & FImage::IF_CANNOT_BE_SCALED))
357     Записывает в LODsToStore значение FImage::GetMipmapCount(Image->GetSizeX(), Image->GetSizeY())
362 Объявляет — const int32 FirstLODToStoreInTail = FMath::Min(LODsToStore, Image->DataStorage.ComputeFirstCompactedTailLOD());
365 Объявляет — FImageLODRange LODRange { .FirstIndex = Program.ConstantImageLODIndices.Num(), .ImageSizeX = Image->GetSizeX(), .ImageSizeY = Image->GetSizeY(), .LODCount = (uint8)LODsToStore, // The last image is always considered part of the tail. .NumLODsInTail = (uint8)FMath::Max(1, LODsToStore - FirstLODToStoreInTail), .Flags = Image->Flags, .ImageFormat = Image->GetFormat(), };
377 Объявляет — constexpr int32 MaxQuality = 4;
379 Объявляет — int32 LOD = 0;
382 Цикл — for (; LOD < FirstLODToStoreInTail && LOD < Image->GetLODCount(); ++LOD)
384   Вызывает AddImageToProgram(ImOp.ExtractMip(Image.Get(), LOD))
387 Если (LOD < LODsToStore)
389   Объявляет — EImageFormat ImageUnCompressedFormat = GetUncompressedFormat(Image->GetFormat());
392   Записывает в ImageUnCompressedFormat значение ImageUnCompressedFormat == EImageFormat::RGB_UByte ? EImageFormat::RGBA_UByte : ImageUnCompressedFormat
396   Объявляет — TManagedPtr<const FImage> RawImage = Image;
397   Если (ImageUnCompressedFormat != Image->GetFormat())
399     Объявляет — int32 FirstLODToDecompress = FMath::Min(Image->GetLODCount() - 1, LOD);
400     Записывает в RawImage значение ImOp.ImagePixelFormat(MaxQuality, RawImage.Get(), ImageUnCompressedFormat, FirstLODToDecompress)
401     Записывает в RawImage значение ImOp.ExtractMip(RawImage.Get(), LOD - FirstLODToDecompress)
403   Иначе
405     Записывает в RawImage значение ImOp.ExtractMip(RawImage.Get(), LOD)
409   Цикл — for (; LOD < FirstLODToStoreInTail; ++LOD)
411     Вызывает AddImageToProgram(ImOp.ImagePixelFormat(MaxQuality, RawImage.Get(), Image->GetFormat()))
415     Записывает в RawImage значение ImOp.ExtractMip(RawImage.Get(), 1)
419   Объявляет — const int32 RawImageLOD = LOD;
420   Если (LOD < LODsToStore)
422     Объявляет — TManagedPtr<FImage> ImageToStore = ImOp.ExtractMip(RawImage.Get(), LOD - RawImageLOD);
423     Вызывает ImageToStore->DataStorage.SetNumLODs(LODRange.NumLODsInTail)
424     Операция — ++LOD
426     Цикл — for (; LOD < LODsToStore; ++LOD)
428       Объявляет — TManagedPtr<FImage> SrcLODImage = ImOp.ExtractMip(RawImage.Get(), LOD - RawImageLOD);
430       Объявляет — const int32 DestLOD = LOD - FirstLODToStoreInTail;
434       Если (ImageToStore->DataStorage.GetLOD(DestLOD).IsEmpty())
436         Вызывает ImageToStore->DataStorage.ResizeLOD(DestLOD, SrcLODImage->DataStorage.GetLOD(0).Num())
439       Объявляет — TArrayView<uint8> SrcView = SrcLODImage->DataStorage.GetLOD(0);
440       Объявляет — TArrayView<uint8> DestView = ImageToStore->DataStorage.GetLOD(DestLOD);
442       Вызывает check(DestView.Num() == SrcView.Num())
443       Вызывает FMemory::Memcpy(DestView.GetData(), SrcView.GetData(), DestView.Num())
446     Вызывает AddImageToProgram(ImOp.ImagePixelFormat(MaxQuality, ImageToStore.Get(), Image->GetFormat()))
449 Возвращает Program.ConstantImages.Add(LODRange)
```

<a id="sym-530123"></a>

## UE::Mutable::Private::__anon219b91120111::AddConstantImage::__anon219b91120302

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantResource.cpp, строка 333 · function

```
int32 UE::Mutable::Private::__anon219b91120111::AddConstantImage::__anon219b91120302(const TManagedPtr<FImage>& Image)
```

Лямбда AST · строки 333–347

```
332 Захват лямбды — [&Program, &Options]
334 Вызывает MUTABLE_CPUPROFILER_SCOPE(Deduplicate)
335 Объявляет — const int32* FoundStoreIndex = Options.ImageConstantMipMap.Find(Image);
336 Если (FoundStoreIndex)
338   Возвращает Program.ConstantImageLODIndices.Add({ uint32(*FoundStoreIndex), 0 })
340 Иначе
342   Объявляет — int32 StoreIndex = Program.ConstantImageLODsPermanent.Add(Image);
343   Вызывает Options.ImageConstantMipMap.Add(Image, StoreIndex)
345   Возвращает Program.ConstantImageLODIndices.Add({ uint32(StoreIndex), 0 })
```

<a id="sym-530124"></a>

## UE::Mutable::Private::ASTOpConstantResource::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantResource.cpp, строка 453 · function

```
void UE::Mutable::Private::ASTOpConstantResource::Link(FProgram & Program,FLinkerOptions * Options)
```

AST · строки 453–583

```
455 Вызывает MUTABLE_CPUPROFILER_SCOPE(ASTOpConstantResource_Link)
457 Если (!LinkedAddress && !bLinkedAndNull)
459   Выбор ветви — switch (Type)
461     Ветка EOpType::ME_CONSTANT
463       Объявляет — FOperation::MeshConstantArgs Args;
464       Вызывает FMemory::Memzero(Args)
466       Объявляет — TManagedPtr<const FMesh> MeshValue = StaticCastManagedPtr<const FMesh>(Value);
467       Вызывает check(MeshValue)
469       Записывает в Args.Skeleton значение -1
470       Если (TManagedPtr<const FSkeleton> MeshSkeleton = MeshValue->GetSkeleton())
472         Записывает в Args.Skeleton значение Program.AddConstant(MeshSkeleton)
476       Вызывает check(!MeshValue->PassthroughObject)
478       Записывает в Args.Value значение AddConstantMesh(Program, MeshValue, *Options)
479       Записывает в Args.ClothID значение MeshValue->ClothSections.Num() ? MeshValue->ClothSections[0].ClothingAsset.GetId() : PASSTHROUGH_ID_INVALID
481       Объявляет — int32 DataDescIndex = Options->AdditionalData.SourceMeshPerConstant.Add(SourceDataDescriptor);
482       Вызывает check(DataDescIndex == Args.Value)
484       Операция — ++Program.NumOps
485       Записывает в LinkedAddress значение MakeProgramAddress(GetOpType(), Program.ByteCode.Num())
487       Вызывает AppendCode(Program.ByteCode, Type)
488       Вызывает AppendCode(Program.ByteCode, Args)
490       Выходит из ближайшего цикла или switch — break;
493     Ветка EOpType::IM_CONSTANT
495       Объявляет — FOperation::ResourceConstantArgs Args;
496       Вызывает FMemory::Memzero(Args)
498       Объявляет — TManagedPtr<const FImage> pTyped = StaticCastManagedPtr<const FImage>(Value);
499       Вызывает check(pTyped)
501       Если (pTyped->GetSizeX() * pTyped->GetSizeY() == 0)
505         Записывает в LinkedAddress значение 0
506         Записывает в bLinkedAndNull значение true
508       Иначе
510         Вызывает check(!pTyped->PassthroughObject)
512         Записывает в Args.value значение AddConstantImage(Program, pTyped, SourceDataDescriptor, *Options)
514         Объявляет — int32 DataDescIndex = Options->AdditionalData.SourceImagePerConstant.Add(SourceDataDescriptor);
515         Вызывает check(DataDescIndex == Args.value)
517         Операция — ++Program.NumOps
518         Записывает в LinkedAddress значение MakeProgramAddress(GetOpType(), Program.ByteCode.Num())
520         Вызывает AppendCode(Program.ByteCode, Type)
521         Вызывает AppendCode(Program.ByteCode, Args)
524       Выходит из ближайшего цикла или switch — break;
527     Ветка EOpType::LA_CONSTANT
529       Объявляет — FOperation::ResourceConstantArgs Args;
530       Вызывает FMemory::Memzero(Args)
532       Объявляет — TManagedPtr<const FLayout> pTyped = StaticCastManagedPtr<const FLayout>(Value);
533       Вызывает check(pTyped)
534       Записывает в Args.value значение Program.AddConstant(pTyped)
536       Операция — ++Program.NumOps
537       Записывает в LinkedAddress значение MakeProgramAddress(GetOpType(), Program.ByteCode.Num())
539       Вызывает AppendCode(Program.ByteCode, Type)
540       Вызывает AppendCode(Program.ByteCode, Args)
542       Выходит из ближайшего цикла или switch — break;
545     Ветка EOpType::MI_CONSTANT
547       Объявляет — FOperation::MaterialConstantArgs Args;
548       Вызывает FMemory::Memzero(Args)
550       Объявляет — TManagedPtr<FMaterial> MaterialValue = StaticCastManagedPtr<const FMaterial>(Value)->Clone();
551       Вызывает check(MaterialValue)
554       Перебор — for (const TPair<FParameterKey, ASTChild>& ImageOperation : ImageOperations)
556         Объявляет — TVariant<FOperation::ADDRESS, TManagedPtr<const FImage>> NewImage;
557         Вызывает NewImage.Set<FOperation::ADDRESS>(ImageOperation.Value->LinkedAddress)
559         Объявляет — FMaterial::FImageParameterData ImageParameterData;
560         Записывает в ImageParameterData.ImageParameter значение NewImage
562         Вызывает MaterialValue->ImageParameters.Add(ImageOperation.Key, ImageParameterData)
565       Записывает в Args.ID значение MaterialValue->PassthroughObject.Reset()
566       Записывает в Args.Value значение Program.AddConstant(MaterialValue)
568       Операция — ++Program.NumOps
569       Записывает в LinkedAddress значение MakeProgramAddress(GetOpType(), Program.ByteCode.Num())
571       Вызывает AppendCode(Program.ByteCode, GetOpType())
572       Вызывает AppendCode(Program.ByteCode, Args)
574       Выходит из ближайшего цикла или switch — break;
576     Ветка default
577       Вызывает unimplemented()
581   Записывает в Value значение nullptr
```

<a id="sym-530125"></a>

## UE::Mutable::Private::ASTOpConstantResource::GetImageDesc

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantResource.cpp, строка 585 · function

```
FImageDesc UE::Mutable::Private::ASTOpConstantResource::GetImageDesc(bool,class FGetImageDescContext * Context) const
```

AST · строки 585–617

```
587 Объявляет — FImageDesc Result;
589 Если (Type == EOpType::IM_CONSTANT)
592   Объявляет — TManagedPtr<const FImage> ConstImage = StaticCastManagedPtr<const FImage>(Value);
593   Если (ensure(ConstImage))
595     Записывает в Result.m_format значение ConstImage->GetFormat()
596     Записывает в Result.m_lods значение ConstImage->GetLODCount()
597     Записывает в Result.m_size значение ConstImage->GetSize()
600 Иначе
600   Если (Type == EOpType::MI_CONSTANT)
602     Если (Context)
604       Если (const ASTChild* Image = ImageOperations.Find(Context->ParameterKey))
606         Вызывает check(Image->Child)
607         Записывает в Result значение Image->Child->GetImageDesc()
611   Иначе
613     Вызывает check(false)
616 Возвращает Result
```

<a id="sym-530126"></a>

## UE::Mutable::Private::ASTOpConstantResource::GetBlockLayoutSize

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantResource.cpp, строка 620 · function

```
void UE::Mutable::Private::ASTOpConstantResource::GetBlockLayoutSize(uint64 BlockId,int32 * BlockX,int32 * BlockY,FBlockLayoutSizeCache *)
```

AST · строки 620–649

```
622 Выбор ветви — switch (Type)
624   Ветка EOpType::LA_CONSTANT
626     Объявляет — TManagedPtr<const FLayout> pLayout = StaticCastManagedPtr<const FLayout>(Value);
627     Вызывает check(pLayout)
629     Если (pLayout)
631       Объявляет — int relId = pLayout->FindBlock(BlockId);
632       Если (relId >= 0)
634         Записывает в *BlockX значение pLayout->Blocks[relId].Size[0]
635         Записывает в *BlockY значение pLayout->Blocks[relId].Size[1]
637       Иначе
639         Записывает в *BlockX значение 0
640         Записывает в *BlockY значение 0
644     Выходит из ближайшего цикла или switch — break;
646   Ветка default
647     Вызывает check(false)
```

<a id="sym-530127"></a>

## UE::Mutable::Private::ASTOpConstantResource::GetLayoutBlockSize

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantResource.cpp, строка 653 · function

```
void UE::Mutable::Private::ASTOpConstantResource::GetLayoutBlockSize(int32 * pBlockX,int32 * pBlockY)
```

AST · строки 653–669

```
655 Выбор ветви — switch (Type)
658   Ветка EOpType::IM_CONSTANT
661     Записывает в *pBlockX значение 0
662     Записывает в *pBlockY значение 0
663     Выходит из ближайшего цикла или switch — break;
666   Ветка default
667     Вызывает checkf(false, TEXT("Instruction not supported"))
```

<a id="sym-530128"></a>

## UE::Mutable::Private::ASTOpConstantResource::GetNonBlackRect

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantResource.cpp, строка 673 · function

```
bool UE::Mutable::Private::ASTOpConstantResource::GetNonBlackRect(FImageRect & maskUsage) const
```

AST · строки 673–684

```
675 Если (Type == EOpType::IM_CONSTANT)
678   Объявляет — TManagedPtr<const FImage> pMask = StaticCastManagedPtr<const FImage>(Value);
679   Вызывает pMask->GetNonBlackRect(maskUsage)
680   Возвращает true
683 Возвращает false
```

<a id="sym-530129"></a>

## UE::Mutable::Private::ASTOpConstantResource::IsImagePlainConstant

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantResource.cpp, строка 688 · function

```
bool UE::Mutable::Private::ASTOpConstantResource::IsImagePlainConstant(FVector4f & color) const
```

AST · строки 688–732

```
690 Объявляет — bool res = false;
691 Выбор ветви — switch (Type)
694   Ветка EOpType::IM_CONSTANT
696     Объявляет — TManagedPtr<const FImage> pImage = StaticCastManagedPtr<const FImage>(Value);
697     Если (pImage->GetSizeX() <= 0 || pImage->GetSizeY() <= 0)
699       Записывает в res значение true
700       Записывает в color значение FVector4f(0.0f,0.0f,0.0f,1.0f)
702     Иначе
702       Если (pImage->Flags & FImage::IF_IS_PLAIN_COLOR_VALID)
704         Если (pImage->Flags & FImage::IF_IS_PLAIN_COLOR)
706           Записывает в res значение true
707           Записывает в color значение pImage->Sample(FVector2f(0, 0))
709         Иначе
711           Записывает в res значение false
714       Иначе
716         Если (pImage->IsPlainColor(color))
718           Записывает в res значение true
719           Обновляет pImage->Flags операцией |= с FImage::IF_IS_PLAIN_COLOR
722         Обновляет pImage->Flags операцией |= с FImage::IF_IS_PLAIN_COLOR_VALID
724     Выходит из ближайшего цикла или switch — break;
727   Ветка default
728     Выходит из ближайшего цикла или switch — break;
731 Возвращает res
```

<a id="sym-530130"></a>

## UE::Mutable::Private::ASTOpConstantResource::~ASTOpConstantResource

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantResource.cpp, строка 736 · function

```
UE::Mutable::Private::ASTOpConstantResource::~ASTOpConstantResource()
```

AST · строки 736–738

```
737 Пустое тело функции.
```

<a id="sym-530131"></a>

## UE::Mutable::Private::ASTOpConstantResource::GetValueHash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantResource.cpp, строка 742 · function

```
uint32 UE::Mutable::Private::ASTOpConstantResource::GetValueHash() const
```

AST · строки 742–745

```
744 Возвращает ValueHash
```

<a id="sym-530132"></a>

## UE::Mutable::Private::ASTOpConstantResource::GetValue

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantResource.cpp, строка 749 · function

```
TManagedPtr<const FResource> UE::Mutable::Private::ASTOpConstantResource::GetValue() const
```

AST · строки 749–752

```
751 Возвращает Value
```

<a id="sym-530133"></a>

## UE::Mutable::Private::ASTOpConstantResource::SetValue

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantResource.cpp, строка 756 · function

```
void UE::Mutable::Private::ASTOpConstantResource::SetValue(const TManagedPtr<const FResource> & InValue)
```

AST · строки 756–834

```
758 Вызывает MUTABLE_CPUPROFILER_SCOPE(ASTOpConstantResource_SetValue)
760 Выбор ветви — switch (Type)
762   Ветка EOpType::IM_CONSTANT
764     Объявляет — TManagedPtr<const FImage> Resource = StaticCastManagedPtr<const FImage>(InValue);
766     Объявляет — FOutputHashStream stream;
768     Вызывает MUTABLE_CPUPROFILER_SCOPE(Serialize)
769     Объявляет — FOutputArchive arch(&stream);
770     Вызывает FImage::Serialise(Resource.Get(), arch)
773     Записывает в ValueHash значение stream.GetHash()
775     Записывает в Value значение Resource
776     Выходит из ближайшего цикла или switch — break;
779   Ветка EOpType::ME_CONSTANT
781     Объявляет — TManagedPtr<const FMesh> Resource = StaticCastManagedPtr<const FMesh>(InValue);
783     Объявляет — FOutputHashStream stream;
785     Вызывает MUTABLE_CPUPROFILER_SCOPE(Serialize)
786     Объявляет — FOutputArchive arch(&stream);
787     Вызывает FMesh::Serialise(Resource.Get(), arch)
790     Записывает в ValueHash значение stream.GetHash()
792     Записывает в Value значение Resource
793     Выходит из ближайшего цикла или switch — break;
796   Ветка EOpType::LA_CONSTANT
798     Объявляет — TManagedPtr<const FLayout> Resource = StaticCastManagedPtr<const FLayout>(InValue);
800     Объявляет — FOutputHashStream stream;
802     Вызывает MUTABLE_CPUPROFILER_SCOPE(Serialize)
803     Объявляет — FOutputArchive arch(&stream);
804     Вызывает FLayout::Serialise(Resource.Get(), arch)
807     Записывает в ValueHash значение stream.GetHash()
809     Записывает в Value значение Resource
810     Выходит из ближайшего цикла или switch — break;
813   Ветка EOpType::MI_CONSTANT
815     Объявляет — TManagedPtr<const FMaterial> Resource = StaticCastManagedPtr<const FMaterial>(InValue);
817     Объявляет — FOutputHashStream stream;
819     Вызывает MUTABLE_CPUPROFILER_SCOPE(Serialize)
820     Объявляет — FOutputArchive arch(&stream);
821     Вызывает FMaterial::Serialise(Resource.Get(), arch)
824     Записывает в ValueHash значение stream.GetHash()
825     Записывает в Value значение Resource
827     Выходит из ближайшего цикла или switch — break;
830   Ветка default
831     Записывает в Value значение InValue
832     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-530134"></a>

## UE::Mutable::Private::ASTOpConstantResource::GetImageSizeExpression

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantResource.cpp, строка 837 · function

```
UE::Mutable::Private::Ptr<ImageSizeExpression> UE::Mutable::Private::ASTOpConstantResource::GetImageSizeExpression() const
```

AST · строки 837–849

```
839 Если (Type==EOpType::IM_CONSTANT)
841   Объявляет — Ptr<ImageSizeExpression> Res = new ImageSizeExpression;
842   Записывает в Res->type значение ImageSizeExpression::ISET_CONSTANT
843   Объявляет — TManagedPtr<const FImage> Const = StaticCastManagedPtr<const FImage>(Value);
844   Записывает в Res->size значение Const->GetSize()
845   Возвращает Res
848 Возвращает nullptr
```

<a id="sym-530135"></a>

## UE::Mutable::Private::ASTOpConstantResource::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantResource.cpp, строка 852 · function

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpConstantResource::GetSourceDataDescriptor(FGetSourceDataDescriptorContext *) const
```

AST · строки 852–855

```
854 Возвращает SourceDataDescriptor
```

<a id="sym-530136"></a>

## UE::Mutable::Private::ASTOpConstantResource::IsClosedMesh

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantResource.cpp, строка 858 · function

```
ASTOp::EClosedMeshTest UE::Mutable::Private::ASTOpConstantResource::IsClosedMesh(TMap<const ASTOp *,EClosedMeshTest> * Cache) const
```

AST · строки 858–892

```
860 Если (Cache)
862   Объявляет — const ASTOp::EClosedMeshTest* Cached = Cache->Find(this);
863   Если (Cached)
865     Возвращает *Cached
869 Объявляет — ASTOp::EClosedMeshTest Result = EClosedMeshTest::Unknown;
870 Если (Type == EOpType::ME_CONSTANT)
872   Объявляет — TManagedPtr<const FMesh> Mesh = StaticCastManagedPtr<const FMesh>(Value);
873   Если (Mesh)
875     Если (Mesh->IsClosed())
877       Записывает в Result значение EClosedMeshTest::Yes
879     Иначе
881       Записывает в Result значение EClosedMeshTest::No
886 Если (Cache)
888   Вызывает Cache->Add(this,Result)
891 Возвращает Result
```

<a id="sym-530137"></a>

## UE::Mutable::Private::ASTOpConstantResource::GetValueHash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantResource.h, строка 49 · prototype

```
uint32 UE::Mutable::Private::ASTOpConstantResource::GetValueHash() const
```

[Разбор связанной реализации](symbols-0531.md#sym-530131)

Комментарий исходника

```
! Get a hash of the stored value.
```

<a id="sym-530138"></a>

## UE::Mutable::Private::ASTOpConstantResource::GetValue

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantResource.h, строка 52 · prototype

```
TManagedPtr<const FResource> UE::Mutable::Private::ASTOpConstantResource::GetValue() const
```

[Разбор связанной реализации](symbols-0531.md#sym-530132)

Комментарий исходника

```
! Get a pointer to the stored value.
```

<a id="sym-530139"></a>

## UE::Mutable::Private::ASTOpConstantResource::SetValue

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantResource.h, строка 55 · prototype

```
void UE::Mutable::Private::ASTOpConstantResource::SetValue(const TManagedPtr<const FResource> & Value)
```

[Разбор связанной реализации](symbols-0531.md#sym-530133)

Комментарий исходника

```
Set the value to store in this op.
```

<a id="sym-530140"></a>

## UE::Mutable::Private::ASTOpConstantResource::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantResource.h, строка 59 · function

```
EOpType UE::Mutable::Private::ASTOpConstantResource::GetOpType() const
```

AST · строки 59–59

```
59 Возвращает Type
```

<a id="sym-530141"></a>

## UE::Mutable::Private::ASTOpConstantResource::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantResource.h, строка 60 · prototype

```
void UE::Mutable::Private::ASTOpConstantResource::ForEachChild(const TFunctionRef<void (ASTChild &)>)
```

[Разбор связанной реализации](symbols-0531.md#sym-530116)

<a id="sym-530142"></a>

## UE::Mutable::Private::ASTOpConstantResource::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantResource.h, строка 61 · prototype

```
bool UE::Mutable::Private::ASTOpConstantResource::IsEqual(const ASTOp & otherUntyped) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530117)

<a id="sym-530143"></a>

## UE::Mutable::Private::ASTOpConstantResource::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantResource.h, строка 62 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpConstantResource::Clone(MapChildFuncRef mapChild) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530118)

<a id="sym-530144"></a>

## UE::Mutable::Private::ASTOpConstantResource::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantResource.h, строка 63 · prototype

```
uint32 UE::Mutable::Private::ASTOpConstantResource::Hash() const
```

[Разбор связанной реализации](symbols-0531.md#sym-530119)

<a id="sym-530145"></a>

## UE::Mutable::Private::ASTOpConstantResource::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantResource.h, строка 64 · prototype

```
void UE::Mutable::Private::ASTOpConstantResource::Link(FProgram & program,FLinkerOptions *)
```

[Разбор связанной реализации](symbols-0531.md#sym-530124)

<a id="sym-530146"></a>

## UE::Mutable::Private::ASTOpConstantResource::GetImageDesc

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantResource.h, строка 65 · prototype

```
FImageDesc UE::Mutable::Private::ASTOpConstantResource::GetImageDesc(bool,class FGetImageDescContext *) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530125)

<a id="sym-530147"></a>

## UE::Mutable::Private::ASTOpConstantResource::GetBlockLayoutSize

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantResource.h, строка 66 · prototype

```
void UE::Mutable::Private::ASTOpConstantResource::GetBlockLayoutSize(uint64 BlockId,int32 * pBlockX,int32 * pBlockY,FBlockLayoutSizeCache * cache)
```

[Разбор связанной реализации](symbols-0531.md#sym-530126)

<a id="sym-530148"></a>

## UE::Mutable::Private::ASTOpConstantResource::GetLayoutBlockSize

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantResource.h, строка 67 · prototype

```
void UE::Mutable::Private::ASTOpConstantResource::GetLayoutBlockSize(int32 * pBlockX,int32 * pBlockY)
```

[Разбор связанной реализации](symbols-0531.md#sym-530127)

<a id="sym-530149"></a>

## UE::Mutable::Private::ASTOpConstantResource::GetNonBlackRect

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantResource.h, строка 68 · prototype

```
bool UE::Mutable::Private::ASTOpConstantResource::GetNonBlackRect(FImageRect & maskUsage) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530128)

<a id="sym-530150"></a>

## UE::Mutable::Private::ASTOpConstantResource::IsImagePlainConstant

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantResource.h, строка 69 · prototype

```
bool UE::Mutable::Private::ASTOpConstantResource::IsImagePlainConstant(FVector4f & color) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530129)

<a id="sym-530151"></a>

## UE::Mutable::Private::ASTOpConstantResource::GetImageSizeExpression

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantResource.h, строка 70 · prototype

```
Ptr<ImageSizeExpression> UE::Mutable::Private::ASTOpConstantResource::GetImageSizeExpression() const
```

[Разбор связанной реализации](symbols-0531.md#sym-530134)

<a id="sym-530152"></a>

## UE::Mutable::Private::ASTOpConstantResource::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantResource.h, строка 71 · prototype

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpConstantResource::GetSourceDataDescriptor(FGetSourceDataDescriptorContext *) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530135)

<a id="sym-530153"></a>

## UE::Mutable::Private::ASTOpConstantResource::IsClosedMesh

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantResource.h, строка 72 · prototype

```
EClosedMeshTest UE::Mutable::Private::ASTOpConstantResource::IsClosedMesh(TMap<const ASTOp *,EClosedMeshTest> * Cache) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530136)

<a id="sym-530154"></a>

## UE::Mutable::Private::ASTOpConstantScalar::ASTOpConstantScalar

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantScalar.cpp, строка 14 · function

```
UE::Mutable::Private::ASTOpConstantScalar::ASTOpConstantScalar(float InValue)
```

Выполняет присваивание Value из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 14–17

```
16 Записывает в Value значение InValue
```

<a id="sym-530155"></a>

## UE::Mutable::Private::ASTOpConstantScalar::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantScalar.cpp, строка 20 · function

```
void UE::Mutable::Private::ASTOpConstantScalar::ForEachChild(const TFunctionRef<void (ASTChild &)>)
```

AST · строки 20–22

```
21 Пустое тело функции.
```

<a id="sym-530156"></a>

## UE::Mutable::Private::ASTOpConstantScalar::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantScalar.cpp, строка 25 · function

```
bool UE::Mutable::Private::ASTOpConstantScalar::IsEqual(const ASTOp & OtherUntyped) const
```

AST · строки 25–33

```
27 Если (OtherUntyped.GetOpType() == GetOpType())
29   Объявляет — const ASTOpConstantScalar* other = static_cast<const ASTOpConstantScalar*>(&OtherUntyped);
30   Возвращает Value == other->Value
32 Возвращает false
```

<a id="sym-530157"></a>

## UE::Mutable::Private::ASTOpConstantScalar::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantScalar.cpp, строка 36 · function

```
uint32 UE::Mutable::Private::ASTOpConstantScalar::Hash() const
```

AST · строки 36–43

```
38 Объявляет — uint32 Result = GetTypeHash(GetOpType());
40 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Value))
42 Возвращает Result
```

<a id="sym-530158"></a>

## UE::Mutable::Private::ASTOpConstantScalar::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantScalar.cpp, строка 46 · function

```
UE::Mutable::Private::Ptr<ASTOp> UE::Mutable::Private::ASTOpConstantScalar::Clone(MapChildFuncRef) const
```

AST · строки 46–51

```
48 Объявляет — Ptr<ASTOpConstantScalar> New = new ASTOpConstantScalar();
49 Записывает в New->Value значение Value
50 Возвращает New
```

<a id="sym-530159"></a>

## UE::Mutable::Private::ASTOpConstantScalar::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantScalar.cpp, строка 54 · function

```
void UE::Mutable::Private::ASTOpConstantScalar::Link(FProgram & Program,FLinkerOptions *)
```

AST · строки 54–68

```
56 Если (!LinkedAddress)
58   Объявляет — FOperation::ScalarConstantArgs Args;
59   Вызывает FMemory::Memzero(Args)
60   Записывает в Args.Value значение Value
62   Операция — ++Program.NumOps
63   Записывает в LinkedAddress значение MakeProgramAddress(GetOpType(), Program.ByteCode.Num())
65   Вызывает AppendCode(Program.ByteCode, GetOpType())
66   Вызывает AppendCode(Program.ByteCode, Args)
```

<a id="sym-530160"></a>

## UE::Mutable::Private::ASTOpConstantScalar::EvaluateInt

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantScalar.cpp, строка 71 · function

```
int32 UE::Mutable::Private::ASTOpConstantScalar::EvaluateInt(ASTOpList &,bool & bOutUnknown) const
```

AST · строки 71–75

```
73 Записывает в bOutUnknown значение false
74 Возвращает Value
```

<a id="sym-530161"></a>

## UE::Mutable::Private::ASTOpConstantScalar::ASTOpConstantScalar

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantScalar.h, строка 23 · prototype

```
UE::Mutable::Private::ASTOpConstantScalar::ASTOpConstantScalar(float Value=0.0f)
```

[Разбор связанной реализации](symbols-0531.md#sym-530154)

<a id="sym-530162"></a>

## UE::Mutable::Private::ASTOpConstantScalar::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantScalar.h, строка 25 · function

```
EOpType UE::Mutable::Private::ASTOpConstantScalar::GetOpType() const
```

AST · строки 25–25

```
25 Возвращает EOpType::SC_CONSTANT
```

<a id="sym-530163"></a>

## UE::Mutable::Private::ASTOpConstantScalar::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantScalar.h, строка 26 · prototype

```
uint32 UE::Mutable::Private::ASTOpConstantScalar::Hash() const
```

[Разбор связанной реализации](symbols-0531.md#sym-530157)

<a id="sym-530164"></a>

## UE::Mutable::Private::ASTOpConstantScalar::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantScalar.h, строка 27 · prototype

```
void UE::Mutable::Private::ASTOpConstantScalar::ForEachChild(const TFunctionRef<void (ASTChild &)>)
```

[Разбор связанной реализации](symbols-0531.md#sym-530155)

<a id="sym-530165"></a>

## UE::Mutable::Private::ASTOpConstantScalar::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantScalar.h, строка 28 · prototype

```
bool UE::Mutable::Private::ASTOpConstantScalar::IsEqual(const ASTOp &) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530156)

<a id="sym-530166"></a>

## UE::Mutable::Private::ASTOpConstantScalar::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantScalar.h, строка 29 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpConstantScalar::Clone(MapChildFuncRef) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530158)

<a id="sym-530167"></a>

## UE::Mutable::Private::ASTOpConstantScalar::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantScalar.h, строка 30 · prototype

```
void UE::Mutable::Private::ASTOpConstantScalar::Link(FProgram &,FLinkerOptions *)
```

[Разбор связанной реализации](symbols-0531.md#sym-530159)

<a id="sym-530168"></a>

## UE::Mutable::Private::ASTOpConstantScalar::EvaluateInt

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantScalar.h, строка 31 · prototype

```
int32 UE::Mutable::Private::ASTOpConstantScalar::EvaluateInt(ASTOpList & Facts,bool & bOutUnknown) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530160)

<a id="sym-530169"></a>

## UE::Mutable::Private::ASTOpConstantString::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantString.cpp, строка 18 · function

```
void UE::Mutable::Private::ASTOpConstantString::ForEachChild(const TFunctionRef<void (ASTChild &)>)
```

AST · строки 18–20

```
19 Пустое тело функции.
```

<a id="sym-530170"></a>

## UE::Mutable::Private::ASTOpConstantString::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantString.cpp, строка 23 · function

```
uint32 UE::Mutable::Private::ASTOpConstantString::Hash() const
```

AST · строки 23–30

```
25 Объявляет — uint32 Result = GetTypeHash(GetOpType());
27 Записывает в Result значение HashCombineFast(Result, GetTypeHash(value))
29 Возвращает Result
```

<a id="sym-530171"></a>

## UE::Mutable::Private::ASTOpConstantString::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantString.cpp, строка 33 · function

```
bool UE::Mutable::Private::ASTOpConstantString::IsEqual(const ASTOp & otherUntyped) const
```

AST · строки 33–41

```
35 Если (otherUntyped.GetOpType() == GetOpType())
37   Объявляет — const ASTOpConstantString* other = static_cast<const ASTOpConstantString*>(&otherUntyped);
38   Возвращает value == other->value
40 Возвращает false
```

<a id="sym-530172"></a>

## UE::Mutable::Private::ASTOpConstantString::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantString.cpp, строка 44 · function

```
UE::Mutable::Private::Ptr<ASTOp> UE::Mutable::Private::ASTOpConstantString::Clone(MapChildFuncRef) const
```

AST · строки 44–49

```
46 Объявляет — Ptr<ASTOpConstantString> n = new ASTOpConstantString();
47 Записывает в n->value значение value
48 Возвращает n
```

<a id="sym-530173"></a>

## UE::Mutable::Private::ASTOpConstantString::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantString.cpp, строка 52 · function

```
void UE::Mutable::Private::ASTOpConstantString::Link(FProgram & Program,FLinkerOptions *)
```

AST · строки 52–66

```
54 Если (!LinkedAddress)
56   Объявляет — FOperation::ResourceConstantArgs Args;
57   Вызывает FMemory::Memzero(Args)
58   Записывает в Args.value значение Program.AddConstant(value)
60   Операция — ++Program.NumOps
61   Записывает в LinkedAddress значение MakeProgramAddress(GetOpType(), Program.ByteCode.Num())
63   Вызывает AppendCode(Program.ByteCode, EOpType::ST_CONSTANT)
64   Вызывает AppendCode(Program.ByteCode, Args)
```

<a id="sym-530174"></a>

## UE::Mutable::Private::ASTOpConstantString::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantString.h, строка 26 · function

```
EOpType UE::Mutable::Private::ASTOpConstantString::GetOpType() const
```

AST · строки 26–26

```
26 Возвращает EOpType::ST_CONSTANT
```

<a id="sym-530175"></a>

## UE::Mutable::Private::ASTOpConstantString::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantString.h, строка 27 · prototype

```
uint32 UE::Mutable::Private::ASTOpConstantString::Hash() const
```

[Разбор связанной реализации](symbols-0531.md#sym-530170)

<a id="sym-530176"></a>

## UE::Mutable::Private::ASTOpConstantString::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantString.h, строка 28 · prototype

```
void UE::Mutable::Private::ASTOpConstantString::ForEachChild(const TFunctionRef<void (ASTChild &)>)
```

[Разбор связанной реализации](symbols-0531.md#sym-530169)

<a id="sym-530177"></a>

## UE::Mutable::Private::ASTOpConstantString::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantString.h, строка 29 · prototype

```
bool UE::Mutable::Private::ASTOpConstantString::IsEqual(const ASTOp & otherUntyped) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530171)

<a id="sym-530178"></a>

## UE::Mutable::Private::ASTOpConstantString::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantString.h, строка 30 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpConstantString::Clone(MapChildFuncRef mapChild) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530172)

<a id="sym-530179"></a>

## UE::Mutable::Private::ASTOpConstantString::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpConstantString.h, строка 31 · prototype

```
void UE::Mutable::Private::ASTOpConstantString::Link(FProgram & program,FLinkerOptions * Options)
```

[Разбор связанной реализации](symbols-0531.md#sym-530173)

<a id="sym-530180"></a>

## UE::Mutable::Private::ASTOpEntry::ASTOpEntry

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpEntry.cpp, строка 10 · function

```
UE::Mutable::Private::ASTOpEntry::ASTOpEntry()
```

AST · строки 10–13

```
11 Инициализирует — : A(this)
12 Пустое тело функции.
```

<a id="sym-530181"></a>

## UE::Mutable::Private::ASTOpEntry::~ASTOpEntry

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpEntry.cpp, строка 16 · function

```
UE::Mutable::Private::ASTOpEntry::~ASTOpEntry()
```

Передаёт управление ASTOp::RemoveChildren без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 16–20

```
19 Вызывает ASTOp::RemoveChildren()
```

<a id="sym-530182"></a>

## UE::Mutable::Private::ASTOpEntry::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpEntry.cpp, строка 23 · function

```
EOpType UE::Mutable::Private::ASTOpEntry::GetOpType() const
```

AST · строки 23–26

```
25 Возвращает EOpType::NONE
```

<a id="sym-530183"></a>

## UE::Mutable::Private::ASTOpEntry::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpEntry.cpp, строка 29 · function

```
bool UE::Mutable::Private::ASTOpEntry::IsEqual(const ASTOp & OtherUntyped) const
```

AST · строки 29–38

```
31 Если (OtherUntyped.GetOpType() == GetOpType())
33   Объявляет — const ASTOpEntry* Other = static_cast<const ASTOpEntry*>(&OtherUntyped);
34   Возвращает A == Other->A
37 Возвращает false
```

<a id="sym-530184"></a>

## UE::Mutable::Private::ASTOpEntry::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpEntry.cpp, строка 41 · function

```
uint32 UE::Mutable::Private::ASTOpEntry::Hash() const
```

AST · строки 41–48

```
43 Объявляет — uint32 Result = GetTypeHash(GetOpType());
45 Записывает в Result значение HashCombineFast(Result, GetTypeHash(A))
47 Возвращает Result
```

<a id="sym-530185"></a>

## UE::Mutable::Private::ASTOpEntry::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpEntry.cpp, строка 51 · function

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpEntry::Clone(MapChildFuncRef MapChild) const
```

AST · строки 51–58

```
53 Объявляет — Ptr<ASTOpEntry> New = new ASTOpEntry();
55 Записывает в New->A значение MapChild(A.child())
57 Возвращает New
```

<a id="sym-530186"></a>

## UE::Mutable::Private::ASTOpEntry::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpEntry.cpp, строка 61 · function

```
void UE::Mutable::Private::ASTOpEntry::ForEachChild(const TFunctionRef<void (ASTChild &)> Func)
```

Передаёт управление Func с аргументами A. Сам вызов записан как отдельная инструкция.

AST · строки 61–64

```
63 Вызывает Func(A)
```

<a id="sym-530187"></a>

## UE::Mutable::Private::ASTOpEntry::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpEntry.cpp, строка 67 · function

```
void UE::Mutable::Private::ASTOpEntry::Link(FProgram & Program,FLinkerOptions *)
```

AST · строки 67–76

```
69 Если (!LinkedAddress)
71   Если (A)
73     Записывает в LinkedAddress значение A->LinkedAddress
```

<a id="sym-530188"></a>

## UE::Mutable::Private::ASTOpEntry::ASTOpEntry

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpEntry.h, строка 20 · prototype

```
UE::Mutable::Private::ASTOpEntry::ASTOpEntry()
```

[Разбор связанной реализации](symbols-0531.md#sym-530180)

<a id="sym-530189"></a>

## UE::Mutable::Private::ASTOpEntry::ASTOpEntry

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpEntry.h, строка 21 · prototype

```
UE::Mutable::Private::ASTOpEntry::ASTOpEntry(const ASTOpEntry &)
```

Явное объявление · строки 21–21

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-530190"></a>

## UE::Mutable::Private::ASTOpEntry::~ASTOpEntry

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpEntry.h, строка 22 · prototype

```
UE::Mutable::Private::ASTOpEntry::~ASTOpEntry()
```

[Разбор связанной реализации](symbols-0531.md#sym-530181)

<a id="sym-530191"></a>

## UE::Mutable::Private::ASTOpEntry::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpEntry.h, строка 25 · prototype

```
EOpType UE::Mutable::Private::ASTOpEntry::GetOpType() const
```

[Разбор связанной реализации](symbols-0531.md#sym-530182)

Комментарий исходника

```
ASTOp interface
```

<a id="sym-530192"></a>

## UE::Mutable::Private::ASTOpEntry::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpEntry.h, строка 26 · prototype

```
uint32 UE::Mutable::Private::ASTOpEntry::Hash() const
```

[Разбор связанной реализации](symbols-0531.md#sym-530184)

<a id="sym-530193"></a>

## UE::Mutable::Private::ASTOpEntry::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpEntry.h, строка 27 · prototype

```
bool UE::Mutable::Private::ASTOpEntry::IsEqual(const ASTOp &) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530183)

<a id="sym-530194"></a>

## UE::Mutable::Private::ASTOpEntry::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpEntry.h, строка 28 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpEntry::Clone(MapChildFuncRef) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530185)

<a id="sym-530195"></a>

## UE::Mutable::Private::ASTOpEntry::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpEntry.h, строка 29 · prototype

```
void UE::Mutable::Private::ASTOpEntry::ForEachChild(const TFunctionRef<void (ASTChild &)>)
```

[Разбор связанной реализации](symbols-0531.md#sym-530186)

<a id="sym-530196"></a>

## UE::Mutable::Private::ASTOpEntry::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpEntry.h, строка 30 · prototype

```
void UE::Mutable::Private::ASTOpEntry::Link(FProgram &,FLinkerOptions *)
```

[Разбор связанной реализации](symbols-0531.md#sym-530187)

<a id="sym-530197"></a>

## UE::Mutable::Private::ASTOpExternal::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpExternal.cpp, строка 8 · function

```
EOpType UE::Mutable::Private::ASTOpExternal::GetOpType() const
```

AST · строки 8–11

```
10 Возвращает Type
```

<a id="sym-530198"></a>

## UE::Mutable::Private::ASTOpExternal::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpExternal.cpp, строка 14 · function

```
uint32 UE::Mutable::Private::ASTOpExternal::Hash() const
```

AST · строки 14–24

```
16 Объявляет — uint32 Result = GetTypeHash(OperationInstancedStruct);
18 Перебор — for (const ASTChild& Input : Inputs)
20   Записывает в Result значение HashCombineFast(Result, GetTypeHash(Input))
23 Возвращает Result
```

<a id="sym-530199"></a>

## UE::Mutable::Private::ASTOpExternal::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpExternal.cpp, строка 27 · function

```
void UE::Mutable::Private::ASTOpExternal::ForEachChild(const TFunctionRef<void (ASTChild &)> Func)
```

AST · строки 27–33

```
29 Перебор — for (ASTChild& Input : Inputs)
31   Вызывает Func(Input)
```

<a id="sym-530200"></a>

## UE::Mutable::Private::ASTOpExternal::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpExternal.cpp, строка 36 · function

```
bool UE::Mutable::Private::ASTOpExternal::IsEqual(const ASTOp & OtherUntyped) const
```

AST · строки 36–64

```
38 Если (OtherUntyped.GetOpType() == GetOpType())
40   Объявляет — const ASTOpExternal* Other = static_cast<const ASTOpExternal*>(&OtherUntyped);
42   Если (OperationInstancedStruct != Other->OperationInstancedStruct)
44     Возвращает false
47   Если (Inputs.Num() != Other->Inputs.Num())
49     Возвращает false
52   Цикл — for (int Index = 0; Index < Inputs.Num(); Index++)
54     Если (Inputs[Index] != Other->Inputs[Index])
56       Возвращает false
60   Возвращает true
63 Возвращает false
```

<a id="sym-530201"></a>

## UE::Mutable::Private::ASTOpExternal::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpExternal.cpp, строка 67 · function

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpExternal::Clone(MapChildFuncRef MapChild) const
```

AST · строки 67–79

```
69 Объявляет — Ptr<ASTOpExternal> New = new ASTOpExternal();
70 Записывает в New->Type значение Type
71 Записывает в New->OperationInstancedStruct значение OperationInstancedStruct
73 Перебор — for (const ASTChild& Input : Inputs)
75   Вызывает New->Inputs.Emplace(New, MapChild(Input.child()))
78 Возвращает New
```

<a id="sym-530202"></a>

## UE::Mutable::Private::ASTOpExternal::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpExternal.cpp, строка 82 · function

```
void UE::Mutable::Private::ASTOpExternal::Link(FProgram & Program,FLinkerOptions * Options)
```

AST · строки 82–108

```
84 Если (!LinkedAddress)
86   Объявляет — FOperation::ExternalArgs Args;
87   Вызывает FMemory::Memzero(Args)
88   Записывает в Args.NumOperants значение Inputs.Num()
90   Вызывает check(Type != EOpType::NONE)
92   Операция — ++Program.NumOps
93   Записывает в LinkedAddress значение MakeProgramAddress(Type, Program.ByteCode.Num())
95   Вызывает AppendCode(Program.ByteCode, Type)
96   Вызывает AppendCode(Program.ByteCode, Args)
98   Перебор — for (const ASTChild& Input : Inputs)
100     Вызывает AppendCode(Program.ByteCode, Input->LinkedAddress)
103   Если (Options->ExternalOperations)
105     Вызывает Options->ExternalOperations->Add(LinkedAddress, OperationInstancedStruct)
```

<a id="sym-530203"></a>

## UE::Mutable::Private::ASTOpExternal::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpExternal.h, строка 19 · prototype

```
EOpType UE::Mutable::Private::ASTOpExternal::GetOpType() const
```

[Разбор связанной реализации](symbols-0531.md#sym-530197)

<a id="sym-530204"></a>

## UE::Mutable::Private::ASTOpExternal::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpExternal.h, строка 20 · prototype

```
uint32 UE::Mutable::Private::ASTOpExternal::Hash() const
```

[Разбор связанной реализации](symbols-0531.md#sym-530198)

<a id="sym-530205"></a>

## UE::Mutable::Private::ASTOpExternal::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpExternal.h, строка 21 · prototype

```
void UE::Mutable::Private::ASTOpExternal::ForEachChild(const TFunctionRef<void (ASTChild &)>)
```

[Разбор связанной реализации](symbols-0531.md#sym-530199)

<a id="sym-530206"></a>

## UE::Mutable::Private::ASTOpExternal::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpExternal.h, строка 22 · prototype

```
bool UE::Mutable::Private::ASTOpExternal::IsEqual(const ASTOp &) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530200)

<a id="sym-530207"></a>

## UE::Mutable::Private::ASTOpExternal::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpExternal.h, строка 23 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpExternal::Clone(MapChildFuncRef) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530201)

<a id="sym-530208"></a>

## UE::Mutable::Private::ASTOpExternal::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpExternal.h, строка 24 · prototype

```
void UE::Mutable::Private::ASTOpExternal::Link(FProgram &,FLinkerOptions *)
```

[Разбор связанной реализации](symbols-0531.md#sym-530202)

<a id="sym-530209"></a>

## UE::Mutable::Private::ASTOpImageBinarize::ASTOpImageBinarize

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageBinarize.cpp, строка 27 · function

```
UE::Mutable::Private::ASTOpImageBinarize::ASTOpImageBinarize()
```

AST · строки 27–31

```
28 Инициализирует — : Base(this), Threshold(this)
30 Пустое тело функции.
```

<a id="sym-530210"></a>

## UE::Mutable::Private::ASTOpImageBinarize::~ASTOpImageBinarize

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageBinarize.cpp, строка 34 · function

```
UE::Mutable::Private::ASTOpImageBinarize::~ASTOpImageBinarize()
```

Передаёт управление ASTOp::RemoveChildren без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 34–38

```
37 Вызывает ASTOp::RemoveChildren()
```

<a id="sym-530211"></a>

## UE::Mutable::Private::ASTOpImageBinarize::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageBinarize.cpp, строка 41 · function

```
bool UE::Mutable::Private::ASTOpImageBinarize::IsEqual(const ASTOp & InOther) const
```

AST · строки 41–50

```
43 Если (InOther.GetOpType()==GetOpType())
45   Объявляет — const ASTOpImageBinarize* Other = static_cast<const ASTOpImageBinarize*>(&InOther);
46   Возвращает Base == Other->Base && Threshold == Other->Threshold
49 Возвращает false
```

<a id="sym-530212"></a>

## UE::Mutable::Private::ASTOpImageBinarize::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageBinarize.cpp, строка 53 · function

```
uint32 UE::Mutable::Private::ASTOpImageBinarize::Hash() const
```

AST · строки 53–61

```
55 Объявляет — uint32 Result = GetTypeHash(GetOpType());
57 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Base))
58 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Threshold))
60 Возвращает Result
```

<a id="sym-530213"></a>

## UE::Mutable::Private::ASTOpImageBinarize::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageBinarize.cpp, строка 64 · function

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpImageBinarize::Clone(MapChildFuncRef MapChild) const
```

AST · строки 64–70

```
66 Объявляет — Ptr<ASTOpImageBinarize> New = new ASTOpImageBinarize();
67 Записывает в New->Base значение MapChild(Base.child())
68 Записывает в New->Threshold значение MapChild(Threshold.child())
69 Возвращает New
```

<a id="sym-530214"></a>

## UE::Mutable::Private::ASTOpImageBinarize::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageBinarize.cpp, строка 73 · function

```
void UE::Mutable::Private::ASTOpImageBinarize::ForEachChild(const TFunctionRef<void (ASTChild &)> Func)
```

AST · строки 73–77

```
75 Вызывает Func(Base)
76 Вызывает Func(Threshold)
```

<a id="sym-530215"></a>

## UE::Mutable::Private::ASTOpImageBinarize::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageBinarize.cpp, строка 80 · function

```
void UE::Mutable::Private::ASTOpImageBinarize::Link(FProgram & Program,FLinkerOptions *)
```

AST · строки 80–103

```
83 Если (!LinkedAddress)
85   Объявляет — FOperation::ImageBinariseArgs Args;
86   Вызывает FMemory::Memzero(Args)
88   Если (Base)
90     Записывает в Args.Base значение Base->LinkedAddress
92   Если (Threshold)
94     Записывает в Args.Threshold значение Threshold->LinkedAddress
97   Операция — ++Program.NumOps
98   Записывает в LinkedAddress значение MakeProgramAddress(GetOpType(), Program.ByteCode.Num())
100   Вызывает AppendCode(Program.ByteCode, GetOpType())
101   Вызывает AppendCode(Program.ByteCode, Args)
```

<a id="sym-530216"></a>

## UE::Mutable::Private::ASTOpImageBinarize::GetImageDesc

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageBinarize.cpp, строка 106 · function

```
FImageDesc UE::Mutable::Private::ASTOpImageBinarize::GetImageDesc(bool bReturnBestOption,FGetImageDescContext * Context) const
```

AST · строки 106–139

```
108 Объявляет — FImageDesc Result;
111 Объявляет — FGetImageDescContext LocalContext;
112 Если (!Context)
114   Записывает в Context значение &LocalContext
116 Иначе
119   Объявляет — FImageDesc* PtrValue = Context->m_results.Find(this);
120   Если (PtrValue)
122     Возвращает *PtrValue
127 Если (Base)
129   Записывает в Result значение Base->GetImageDesc(bReturnBestOption, Context)
133 Если (Context)
135   Вызывает Context->m_results.Add(this, Result)
138 Возвращает Result
```

<a id="sym-530217"></a>

## UE::Mutable::Private::ASTOpImageBinarize::GetImageSizeExpression

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageBinarize.cpp, строка 142 · function

```
Ptr<ImageSizeExpression> UE::Mutable::Private::ASTOpImageBinarize::GetImageSizeExpression() const
```

AST · строки 142–150

```
144 Если (Base)
146   Возвращает Base->GetImageSizeExpression()
149 Возвращает new ImageSizeExpression
```

<a id="sym-530218"></a>

## UE::Mutable::Private::ASTOpImageBinarize::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageBinarize.cpp, строка 153 · function

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpImageBinarize::GetSourceDataDescriptor(FGetSourceDataDescriptorContext * Context) const
```

AST · строки 153–161

```
155 Если (Base)
157   Возвращает Base->GetSourceDataDescriptor(Context)
160 Возвращает {}
```

<a id="sym-530219"></a>

## UE::Mutable::Private::ASTOpImageBinarize::ASTOpImageBinarize

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageBinarize.h, строка 26 · prototype

```
UE::Mutable::Private::ASTOpImageBinarize::ASTOpImageBinarize()
```

[Разбор связанной реализации](symbols-0531.md#sym-530209)

<a id="sym-530220"></a>

## UE::Mutable::Private::ASTOpImageBinarize::ASTOpImageBinarize

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageBinarize.h, строка 27 · prototype

```
UE::Mutable::Private::ASTOpImageBinarize::ASTOpImageBinarize(const ASTOpImageBinarize &)
```

Явное объявление · строки 27–27

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-530221"></a>

## UE::Mutable::Private::ASTOpImageBinarize::~ASTOpImageBinarize

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageBinarize.h, строка 28 · prototype

```
UE::Mutable::Private::ASTOpImageBinarize::~ASTOpImageBinarize()
```

[Разбор связанной реализации](symbols-0531.md#sym-530210)

<a id="sym-530222"></a>

## UE::Mutable::Private::ASTOpImageBinarize::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageBinarize.h, строка 30 · function

```
EOpType UE::Mutable::Private::ASTOpImageBinarize::GetOpType() const
```

AST · строки 30–30

```
30 Возвращает EOpType::IM_BINARISE
```

<a id="sym-530223"></a>

## UE::Mutable::Private::ASTOpImageBinarize::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageBinarize.h, строка 31 · prototype

```
uint32 UE::Mutable::Private::ASTOpImageBinarize::Hash() const
```

[Разбор связанной реализации](symbols-0531.md#sym-530212)

<a id="sym-530224"></a>

## UE::Mutable::Private::ASTOpImageBinarize::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageBinarize.h, строка 32 · prototype

```
bool UE::Mutable::Private::ASTOpImageBinarize::IsEqual(const ASTOp &) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530211)

<a id="sym-530225"></a>

## UE::Mutable::Private::ASTOpImageBinarize::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageBinarize.h, строка 33 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpImageBinarize::Clone(MapChildFuncRef) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530213)

<a id="sym-530226"></a>

## UE::Mutable::Private::ASTOpImageBinarize::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageBinarize.h, строка 34 · prototype

```
void UE::Mutable::Private::ASTOpImageBinarize::ForEachChild(const TFunctionRef<void (ASTChild &)>)
```

[Разбор связанной реализации](symbols-0531.md#sym-530214)

<a id="sym-530227"></a>

## UE::Mutable::Private::ASTOpImageBinarize::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageBinarize.h, строка 35 · prototype

```
void UE::Mutable::Private::ASTOpImageBinarize::Link(FProgram &,FLinkerOptions *)
```

[Разбор связанной реализации](symbols-0531.md#sym-530215)

<a id="sym-530228"></a>

## UE::Mutable::Private::ASTOpImageBinarize::GetImageDesc

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageBinarize.h, строка 36 · prototype

```
FImageDesc UE::Mutable::Private::ASTOpImageBinarize::GetImageDesc(bool bReturnBestOption,FGetImageDescContext *) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530216)

<a id="sym-530229"></a>

## UE::Mutable::Private::ASTOpImageBinarize::GetImageSizeExpression

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageBinarize.h, строка 37 · prototype

```
Ptr<ImageSizeExpression> UE::Mutable::Private::ASTOpImageBinarize::GetImageSizeExpression() const
```

[Разбор связанной реализации](symbols-0531.md#sym-530217)

<a id="sym-530230"></a>

## UE::Mutable::Private::ASTOpImageBinarize::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageBinarize.h, строка 38 · prototype

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpImageBinarize::GetSourceDataDescriptor(FGetSourceDataDescriptorContext *) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530218)

<a id="sym-530231"></a>

## UE::Mutable::Private::ASTOpImageBlankLayout::ASTOpImageBlankLayout

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageBlankLayout.cpp, строка 21 · function

```
UE::Mutable::Private::ASTOpImageBlankLayout::ASTOpImageBlankLayout()
```

AST · строки 21–24

```
22 Инициализирует — : Layout(this)
23 Пустое тело функции.
```

<a id="sym-530232"></a>

## UE::Mutable::Private::ASTOpImageBlankLayout::~ASTOpImageBlankLayout

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageBlankLayout.cpp, строка 27 · function

```
UE::Mutable::Private::ASTOpImageBlankLayout::~ASTOpImageBlankLayout()
```

Передаёт управление ASTOp::RemoveChildren без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 27–31

```
30 Вызывает ASTOp::RemoveChildren()
```

<a id="sym-530233"></a>

## UE::Mutable::Private::ASTOpImageBlankLayout::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageBlankLayout.cpp, строка 34 · function

```
bool UE::Mutable::Private::ASTOpImageBlankLayout::IsEqual(const ASTOp & InOther) const
```

AST · строки 34–47

```
36 Если (InOther.GetOpType() == GetOpType())
38   Объявляет — const ASTOpImageBlankLayout* Other = static_cast<const ASTOpImageBlankLayout*>(&InOther);
39   Возвращает Layout == Other->Layout && BlockSize == Other->BlockSize && Format == Other->Format && GenerateMipmaps == Other->GenerateMipmaps && MipmapCount == Other->MipmapCount
46 Возвращает false
```

<a id="sym-530234"></a>

## UE::Mutable::Private::ASTOpImageBlankLayout::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageBlankLayout.cpp, строка 50 · function

```
uint32 UE::Mutable::Private::ASTOpImageBlankLayout::Hash() const
```

AST · строки 50–61

```
52 Объявляет — uint32 Result = GetTypeHash(GetOpType());
54 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Layout))
55 Записывает в Result значение HashCombineFast(Result, GetTypeHash(BlockSize))
56 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Format))
57 Записывает в Result значение HashCombineFast(Result, GetTypeHash(GenerateMipmaps))
58 Записывает в Result значение HashCombineFast(Result, GetTypeHash(MipmapCount))
60 Возвращает Result
```

<a id="sym-530235"></a>

## UE::Mutable::Private::ASTOpImageBlankLayout::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageBlankLayout.cpp, строка 64 · function

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpImageBlankLayout::Clone(MapChildFuncRef MapChild) const
```

AST · строки 64–73

```
66 Объявляет — Ptr<ASTOpImageBlankLayout> n = new ASTOpImageBlankLayout();
67 Записывает в n->Layout значение MapChild(Layout.child())
68 Записывает в n->BlockSize значение BlockSize
69 Записывает в n->Format значение Format
70 Записывает в n->GenerateMipmaps значение GenerateMipmaps
71 Записывает в n->MipmapCount значение MipmapCount
72 Возвращает n
```

<a id="sym-530236"></a>

## UE::Mutable::Private::ASTOpImageBlankLayout::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageBlankLayout.cpp, строка 76 · function

```
void UE::Mutable::Private::ASTOpImageBlankLayout::ForEachChild(const TFunctionRef<void (ASTChild &)> Func)
```

Передаёт управление Func с аргументами Layout. Сам вызов записан как отдельная инструкция.

AST · строки 76–79

```
78 Вызывает Func(Layout)
```

<a id="sym-530237"></a>

## UE::Mutable::Private::ASTOpImageBlankLayout::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageBlankLayout.cpp, строка 82 · function

```
void UE::Mutable::Private::ASTOpImageBlankLayout::Link(FProgram & Program,FLinkerOptions *)
```

AST · строки 82–108

```
85 Если (!LinkedAddress)
87   Объявляет — FOperation::ImageBlankLayoutArgs Args;
88   Вызывает FMemory::Memzero(Args)
90   Если (Layout)
92     Записывает в Args.Layout значение Layout->LinkedAddress
95   Записывает в Args.BlockSize[0] значение BlockSize[0]
96   Записывает в Args.BlockSize[1] значение BlockSize[1]
97   Записывает в Args.Format значение Format
98   Записывает в Args.GenerateMipmaps значение GenerateMipmaps
99   Записывает в Args.MipmapCount значение MipmapCount
101   Операция — ++Program.NumOps
102   Записывает в LinkedAddress значение MakeProgramAddress(GetOpType(), Program.ByteCode.Num())
104   Вызывает AppendCode(Program.ByteCode, GetOpType())
105   Вызывает AppendCode(Program.ByteCode, Args)
```

<a id="sym-530238"></a>

## UE::Mutable::Private::ASTOpImageBlankLayout::GetImageDesc

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageBlankLayout.cpp, строка 111 · function

```
FImageDesc UE::Mutable::Private::ASTOpImageBlankLayout::GetImageDesc(bool bReturnBestOption,FGetImageDescContext * Context) const
```

AST · строки 111–144

```
113 Объявляет — FImageDesc Result;
116 Объявляет — FGetImageDescContext LocalContext;
117 Если (!Context)
119   Записывает в Context значение &LocalContext
121 Иначе
124   Объявляет — FImageDesc* PtrValue = Context->m_results.Find(this);
125   Если (PtrValue)
127     Возвращает *PtrValue
134 Записывает в Result.m_size значение FImageSize(0, 0)
135 Записывает в Result.m_format значение Format
138 Если (Context)
140   Вызывает Context->m_results.Add(this, Result)
143 Возвращает Result
```

<a id="sym-530239"></a>

## UE::Mutable::Private::ASTOpImageBlankLayout::GetImageSizeExpression

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageBlankLayout.cpp, строка 147 · function

```
Ptr<ImageSizeExpression> UE::Mutable::Private::ASTOpImageBlankLayout::GetImageSizeExpression() const
```

AST · строки 147–155

```
149 Объявляет — Ptr<ImageSizeExpression> Res = new ImageSizeExpression;
150 Записывает в Res->type значение ImageSizeExpression::ISET_LAYOUTFACTOR
151 Записывает в Res->layout значение Layout.child()
152 Записывает в Res->factor[0] значение BlockSize[0]
153 Записывает в Res->factor[1] значение BlockSize[1]
154 Возвращает Res
```

<a id="sym-530240"></a>

## UE::Mutable::Private::ASTOpImageBlankLayout::GetLayoutBlockSize

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageBlankLayout.cpp, строка 158 · function

```
void UE::Mutable::Private::ASTOpImageBlankLayout::GetLayoutBlockSize(int32 * OutBlockX,int32 * OutBlockY)
```

AST · строки 158–162

```
160 Записывает в *OutBlockX значение int32(BlockSize[0])
161 Записывает в *OutBlockY значение int32(BlockSize[1])
```

<a id="sym-530241"></a>

## UE::Mutable::Private::ASTOpImageBlankLayout::IsImagePlainConstant

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageBlankLayout.cpp, строка 165 · function

```
bool UE::Mutable::Private::ASTOpImageBlankLayout::IsImagePlainConstant(FVector4f & OutColor) const
```

AST · строки 165–172

```
167 Записывает в OutColor[0] значение 0
168 Записывает в OutColor[1] значение 0
169 Записывает в OutColor[2] значение 0
170 Записывает в OutColor[3] значение 0
171 Возвращает true
```

<a id="sym-530242"></a>

## UE::Mutable::Private::ASTOpImageBlankLayout::ASTOpImageBlankLayout

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageBlankLayout.h, строка 36 · prototype

```
UE::Mutable::Private::ASTOpImageBlankLayout::ASTOpImageBlankLayout()
```

[Разбор связанной реализации](symbols-0531.md#sym-530231)

<a id="sym-530243"></a>

## UE::Mutable::Private::ASTOpImageBlankLayout::ASTOpImageBlankLayout

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageBlankLayout.h, строка 37 · prototype

```
UE::Mutable::Private::ASTOpImageBlankLayout::ASTOpImageBlankLayout(const ASTOpImageBlankLayout &)
```

Явное объявление · строки 37–37

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-530244"></a>

## UE::Mutable::Private::ASTOpImageBlankLayout::~ASTOpImageBlankLayout

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageBlankLayout.h, строка 38 · prototype

```
UE::Mutable::Private::ASTOpImageBlankLayout::~ASTOpImageBlankLayout()
```

[Разбор связанной реализации](symbols-0531.md#sym-530232)

<a id="sym-530245"></a>

## UE::Mutable::Private::ASTOpImageBlankLayout::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageBlankLayout.h, строка 40 · function

```
EOpType UE::Mutable::Private::ASTOpImageBlankLayout::GetOpType() const
```

AST · строки 40–40

```
40 Возвращает EOpType::IM_BLANKLAYOUT
```

<a id="sym-530246"></a>

## UE::Mutable::Private::ASTOpImageBlankLayout::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageBlankLayout.h, строка 41 · prototype

```
uint32 UE::Mutable::Private::ASTOpImageBlankLayout::Hash() const
```

[Разбор связанной реализации](symbols-0531.md#sym-530234)

<a id="sym-530247"></a>

## UE::Mutable::Private::ASTOpImageBlankLayout::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageBlankLayout.h, строка 42 · prototype

```
bool UE::Mutable::Private::ASTOpImageBlankLayout::IsEqual(const ASTOp &) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530233)

<a id="sym-530248"></a>

## UE::Mutable::Private::ASTOpImageBlankLayout::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageBlankLayout.h, строка 43 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpImageBlankLayout::Clone(MapChildFuncRef) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530235)

<a id="sym-530249"></a>

## UE::Mutable::Private::ASTOpImageBlankLayout::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageBlankLayout.h, строка 44 · prototype

```
void UE::Mutable::Private::ASTOpImageBlankLayout::ForEachChild(const TFunctionRef<void (ASTChild &)>)
```

[Разбор связанной реализации](symbols-0531.md#sym-530236)

<a id="sym-530250"></a>

## UE::Mutable::Private::ASTOpImageBlankLayout::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageBlankLayout.h, строка 45 · prototype

```
void UE::Mutable::Private::ASTOpImageBlankLayout::Link(FProgram &,FLinkerOptions *)
```

[Разбор связанной реализации](symbols-0531.md#sym-530237)

<a id="sym-530251"></a>

## UE::Mutable::Private::ASTOpImageBlankLayout::GetImageDesc

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageBlankLayout.h, строка 46 · prototype

```
FImageDesc UE::Mutable::Private::ASTOpImageBlankLayout::GetImageDesc(bool bReturnBestOption,FGetImageDescContext *) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530238)

<a id="sym-530252"></a>

## UE::Mutable::Private::ASTOpImageBlankLayout::GetImageSizeExpression

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageBlankLayout.h, строка 47 · prototype

```
Ptr<ImageSizeExpression> UE::Mutable::Private::ASTOpImageBlankLayout::GetImageSizeExpression() const
```

[Разбор связанной реализации](symbols-0531.md#sym-530239)

<a id="sym-530253"></a>

## UE::Mutable::Private::ASTOpImageBlankLayout::GetLayoutBlockSize

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageBlankLayout.h, строка 48 · prototype

```
void UE::Mutable::Private::ASTOpImageBlankLayout::GetLayoutBlockSize(int * OutBlockX,int * OutBlockY)
```

Реализация для этой записи пока не установлена.

<a id="sym-530254"></a>

## UE::Mutable::Private::ASTOpImageBlankLayout::IsImagePlainConstant

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageBlankLayout.h, строка 49 · prototype

```
bool UE::Mutable::Private::ASTOpImageBlankLayout::IsImagePlainConstant(FVector4f & color) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530241)

<a id="sym-530255"></a>

## UE::Mutable::Private::ASTOpImageColorMap::ASTOpImageColorMap

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageColorMap.cpp, строка 27 · function

```
UE::Mutable::Private::ASTOpImageColorMap::ASTOpImageColorMap()
```

AST · строки 27–32

```
28 Инициализирует — : Base(this), Mask(this), Map(this)
31 Пустое тело функции.
```

<a id="sym-530256"></a>

## UE::Mutable::Private::ASTOpImageColorMap::~ASTOpImageColorMap

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageColorMap.cpp, строка 35 · function

```
UE::Mutable::Private::ASTOpImageColorMap::~ASTOpImageColorMap()
```

Передаёт управление ASTOp::RemoveChildren без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 35–39

```
38 Вызывает ASTOp::RemoveChildren()
```

<a id="sym-530257"></a>

## UE::Mutable::Private::ASTOpImageColorMap::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageColorMap.cpp, строка 42 · function

```
bool UE::Mutable::Private::ASTOpImageColorMap::IsEqual(const ASTOp & InOther) const
```

AST · строки 42–52

```
44 Если (InOther.GetOpType()==GetOpType())
46   Объявляет — const ASTOpImageColorMap* Other = static_cast<const ASTOpImageColorMap*>(&InOther);
47   Возвращает Base == Other->Base && Mask == Other->Mask && Map == Other->Map
51 Возвращает false
```

<a id="sym-530258"></a>

## UE::Mutable::Private::ASTOpImageColorMap::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageColorMap.cpp, строка 55 · function

```
uint32 UE::Mutable::Private::ASTOpImageColorMap::Hash() const
```

AST · строки 55–64

```
57 Объявляет — uint32 Result = GetTypeHash(GetOpType());
59 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Base))
60 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Mask))
61 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Map))
63 Возвращает Result
```

<a id="sym-530259"></a>

## UE::Mutable::Private::ASTOpImageColorMap::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageColorMap.cpp, строка 67 · function

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpImageColorMap::Clone(MapChildFuncRef MapChild) const
```

AST · строки 67–74

```
69 Объявляет — Ptr<ASTOpImageColorMap> New = new ASTOpImageColorMap();
70 Записывает в New->Base значение MapChild(Base.child())
71 Записывает в New->Mask значение MapChild(Mask.child())
72 Записывает в New->Map значение MapChild(Map.child())
73 Возвращает New
```

<a id="sym-530260"></a>

## UE::Mutable::Private::ASTOpImageColorMap::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageColorMap.cpp, строка 77 · function

```
void UE::Mutable::Private::ASTOpImageColorMap::ForEachChild(const TFunctionRef<void (ASTChild &)> Func)
```

AST · строки 77–82

```
79 Вызывает Func(Base)
80 Вызывает Func(Mask)
81 Вызывает Func(Map)
```

<a id="sym-530261"></a>

## UE::Mutable::Private::ASTOpImageColorMap::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageColorMap.cpp, строка 85 · function

```
void UE::Mutable::Private::ASTOpImageColorMap::Link(FProgram & Program,FLinkerOptions *)
```

AST · строки 85–112

```
88 Если (!LinkedAddress)
90   Объявляет — FOperation::ImageColorMapArgs Args;
91   Вызывает FMemory::Memzero(Args)
93   Если (Base)
95     Записывает в Args.Base значение Base->LinkedAddress
97   Если (Mask)
99     Записывает в Args.Mask значение Mask->LinkedAddress
101   Если (Map)
103     Записывает в Args.Map значение Map->LinkedAddress
106   Операция — ++Program.NumOps
107   Записывает в LinkedAddress значение MakeProgramAddress(GetOpType(), Program.ByteCode.Num())
109   Вызывает AppendCode(Program.ByteCode, GetOpType())
110   Вызывает AppendCode(Program.ByteCode, Args)
```

<a id="sym-530262"></a>

## UE::Mutable::Private::ASTOpImageColorMap::GetImageDesc

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageColorMap.cpp, строка 115 · function

```
FImageDesc UE::Mutable::Private::ASTOpImageColorMap::GetImageDesc(bool bReturnBestOption,FGetImageDescContext * Context) const
```

AST · строки 115–148

```
117 Объявляет — FImageDesc Result;
120 Объявляет — FGetImageDescContext LocalContext;
121 Если (!Context)
123   Записывает в Context значение &LocalContext
125 Иначе
128   Объявляет — FImageDesc* PtrValue = Context->m_results.Find(this);
129   Если (PtrValue)
131     Возвращает *PtrValue
136 Если (Base)
138   Записывает в Result значение Base->GetImageDesc(bReturnBestOption, Context)
142 Если (Context)
144   Вызывает Context->m_results.Add(this, Result)
147 Возвращает Result
```

<a id="sym-530263"></a>

## UE::Mutable::Private::ASTOpImageColorMap::GetImageSizeExpression

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageColorMap.cpp, строка 151 · function

```
Ptr<ImageSizeExpression> UE::Mutable::Private::ASTOpImageColorMap::GetImageSizeExpression() const
```

AST · строки 151–159

```
153 Если (Base)
155   Возвращает Base->GetImageSizeExpression()
158 Возвращает new ImageSizeExpression
```

<a id="sym-530264"></a>

## UE::Mutable::Private::ASTOpImageColorMap::IsImagePlainConstant

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageColorMap.cpp, строка 162 · function

```
bool UE::Mutable::Private::ASTOpImageColorMap::IsImagePlainConstant(FVector4f & OutColor) const
```

AST · строки 162–167

```
165 Объявляет — bool bResult = false;
166 Возвращает bResult
```

<a id="sym-530265"></a>

## UE::Mutable::Private::ASTOpImageColorMap::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageColorMap.cpp, строка 170 · function

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpImageColorMap::GetSourceDataDescriptor(FGetSourceDataDescriptorContext * Context) const
```

AST · строки 170–178

```
172 Если (Base)
174   Возвращает Base->GetSourceDataDescriptor(Context)
177 Возвращает {}
```

<a id="sym-530266"></a>

## UE::Mutable::Private::ASTOpImageColorMap::ASTOpImageColorMap

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageColorMap.h, строка 27 · prototype

```
UE::Mutable::Private::ASTOpImageColorMap::ASTOpImageColorMap()
```

[Разбор связанной реализации](symbols-0531.md#sym-530255)

<a id="sym-530267"></a>

## UE::Mutable::Private::ASTOpImageColorMap::ASTOpImageColorMap

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageColorMap.h, строка 28 · prototype

```
UE::Mutable::Private::ASTOpImageColorMap::ASTOpImageColorMap(const ASTOpImageColorMap &)
```

Явное объявление · строки 28–28

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-530268"></a>

## UE::Mutable::Private::ASTOpImageColorMap::~ASTOpImageColorMap

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageColorMap.h, строка 29 · prototype

```
UE::Mutable::Private::ASTOpImageColorMap::~ASTOpImageColorMap()
```

[Разбор связанной реализации](symbols-0531.md#sym-530256)

<a id="sym-530269"></a>

## UE::Mutable::Private::ASTOpImageColorMap::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageColorMap.h, строка 31 · function

```
EOpType UE::Mutable::Private::ASTOpImageColorMap::GetOpType() const
```

AST · строки 31–31

```
31 Возвращает EOpType::IM_COLORMAP
```

<a id="sym-530270"></a>

## UE::Mutable::Private::ASTOpImageColorMap::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageColorMap.h, строка 32 · prototype

```
uint32 UE::Mutable::Private::ASTOpImageColorMap::Hash() const
```

[Разбор связанной реализации](symbols-0531.md#sym-530258)

<a id="sym-530271"></a>

## UE::Mutable::Private::ASTOpImageColorMap::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageColorMap.h, строка 33 · prototype

```
bool UE::Mutable::Private::ASTOpImageColorMap::IsEqual(const ASTOp &) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530257)

<a id="sym-530272"></a>

## UE::Mutable::Private::ASTOpImageColorMap::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageColorMap.h, строка 34 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpImageColorMap::Clone(MapChildFuncRef) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530259)

<a id="sym-530273"></a>

## UE::Mutable::Private::ASTOpImageColorMap::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageColorMap.h, строка 35 · prototype

```
void UE::Mutable::Private::ASTOpImageColorMap::ForEachChild(const TFunctionRef<void (ASTChild &)>)
```

[Разбор связанной реализации](symbols-0531.md#sym-530260)

<a id="sym-530274"></a>

## UE::Mutable::Private::ASTOpImageColorMap::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageColorMap.h, строка 36 · prototype

```
void UE::Mutable::Private::ASTOpImageColorMap::Link(FProgram &,FLinkerOptions *)
```

[Разбор связанной реализации](symbols-0531.md#sym-530261)

<a id="sym-530275"></a>

## UE::Mutable::Private::ASTOpImageColorMap::GetImageDesc

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageColorMap.h, строка 37 · prototype

```
FImageDesc UE::Mutable::Private::ASTOpImageColorMap::GetImageDesc(bool bReturnBestOption,FGetImageDescContext *) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530262)

<a id="sym-530276"></a>

## UE::Mutable::Private::ASTOpImageColorMap::GetImageSizeExpression

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageColorMap.h, строка 38 · prototype

```
Ptr<ImageSizeExpression> UE::Mutable::Private::ASTOpImageColorMap::GetImageSizeExpression() const
```

[Разбор связанной реализации](symbols-0531.md#sym-530263)

<a id="sym-530277"></a>

## UE::Mutable::Private::ASTOpImageColorMap::IsImagePlainConstant

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageColorMap.h, строка 39 · prototype

```
bool UE::Mutable::Private::ASTOpImageColorMap::IsImagePlainConstant(FVector4f & color) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530264)

<a id="sym-530278"></a>

## UE::Mutable::Private::ASTOpImageColorMap::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageColorMap.h, строка 40 · prototype

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpImageColorMap::GetSourceDataDescriptor(FGetSourceDataDescriptorContext *) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530265)

<a id="sym-530279"></a>

## UE::Mutable::Private::ASTOpImageCompose::ASTOpImageCompose

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageCompose.cpp, строка 27 · function

```
UE::Mutable::Private::ASTOpImageCompose::ASTOpImageCompose()
```

AST · строки 27–33

```
28 Инициализирует — : Layout(this) , Base(this) , BlockImage(this) , Mask(this)
32 Пустое тело функции.
```

<a id="sym-530280"></a>

## UE::Mutable::Private::ASTOpImageCompose::~ASTOpImageCompose

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageCompose.cpp, строка 37 · function

```
UE::Mutable::Private::ASTOpImageCompose::~ASTOpImageCompose()
```

Передаёт управление ASTOp::RemoveChildren без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 37–41

```
40 Вызывает ASTOp::RemoveChildren()
```

<a id="sym-530281"></a>

## UE::Mutable::Private::ASTOpImageCompose::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageCompose.cpp, строка 45 · function

```
bool UE::Mutable::Private::ASTOpImageCompose::IsEqual(const ASTOp & otherUntyped) const
```

AST · строки 45–57

```
47 Если (otherUntyped.GetOpType() == GetOpType())
49   Объявляет — const ASTOpImageCompose* other = static_cast<const ASTOpImageCompose*>(&otherUntyped);
50   Возвращает Layout == other->Layout && Base ==other->Base && BlockImage == other->BlockImage && Mask == other->Mask && BlockId == other->BlockId
56 Возвращает false
```

<a id="sym-530282"></a>

## UE::Mutable::Private::ASTOpImageCompose::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageCompose.cpp, строка 61 · function

```
uint32 UE::Mutable::Private::ASTOpImageCompose::Hash() const
```

AST · строки 61–72

```
63 Объявляет — uint32 Result = GetTypeHash(GetOpType());
65 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Layout))
66 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Base))
67 Записывает в Result значение HashCombineFast(Result, GetTypeHash(BlockImage))
68 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Mask))
69 Записывает в Result значение HashCombineFast(Result, BlockId)
71 Возвращает Result
```

<a id="sym-530283"></a>

## UE::Mutable::Private::ASTOpImageCompose::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageCompose.cpp, строка 76 · function

```
UE::Mutable::Private::Ptr<ASTOp> UE::Mutable::Private::ASTOpImageCompose::Clone(MapChildFuncRef mapChild) const
```

AST · строки 76–85

```
78 Объявляет — UE::Mutable::Private::Ptr<ASTOpImageCompose> n = new ASTOpImageCompose();
79 Записывает в n->Layout значение mapChild(Layout.child())
80 Записывает в n->Base значение mapChild(Base.child())
81 Записывает в n->BlockImage значение mapChild(BlockImage.child())
82 Записывает в n->Mask значение mapChild(Mask.child())
83 Записывает в n->BlockId значение BlockId
84 Возвращает n
```

<a id="sym-530284"></a>

## UE::Mutable::Private::ASTOpImageCompose::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageCompose.cpp, строка 89 · function

```
void UE::Mutable::Private::ASTOpImageCompose::ForEachChild(const TFunctionRef<void (ASTChild &)> f)
```

AST · строки 89–95

```
91 Вызывает f(Layout)
92 Вызывает f(Base)
93 Вызывает f(BlockImage)
94 Вызывает f(Mask)
```

<a id="sym-530285"></a>

## UE::Mutable::Private::ASTOpImageCompose::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageCompose.cpp, строка 99 · function

```
void UE::Mutable::Private::ASTOpImageCompose::Link(FProgram & Program,FLinkerOptions *)
```

AST · строки 99–136

```
102 Если (!LinkedAddress)
104   Объявляет — FOperation::ImageComposeArgs Args;
105   Вызывает FMemory::Memzero(Args)
107   Если (Layout)
109     Записывает в Args.layout значение Layout->LinkedAddress
112   Если (Base)
114     Записывает в Args.base значение Base->LinkedAddress
117   Если (BlockImage)
119     Записывает в Args.blockImage значение BlockImage->LinkedAddress
122   Если (Mask)
124     Записывает в Args.mask значение Mask->LinkedAddress
127   Записывает в Args.BlockId значение BlockId
129   Операция — ++Program.NumOps
130   Записывает в LinkedAddress значение MakeProgramAddress(GetOpType(), Program.ByteCode.Num())
132   Вызывает AppendCode(Program.ByteCode, GetOpType())
133   Вызывает AppendCode(Program.ByteCode,Args)
```

<a id="sym-530286"></a>

## UE::Mutable::Private::ASTOpImageCompose::GetImageDesc

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageCompose.cpp, строка 139 · function

```
FImageDesc UE::Mutable::Private::ASTOpImageCompose::GetImageDesc(bool returnBestOption,FGetImageDescContext * Context) const
```

AST · строки 139–179

```
141 Объявляет — FImageDesc Result;
144 Объявляет — FGetImageDescContext LocalContext;
145 Если (!Context)
147   Записывает в Context значение &LocalContext
149 Иначе
152   Объявляет — FImageDesc* PtrValue = Context->m_results.Find(this);
153   Если (PtrValue)
155     Возвращает *PtrValue
160 Если (Base)
162   Записывает в Result значение Base->GetImageDesc( returnBestOption, Context)
165 Если (BlockImage)
167   Объявляет — FImageDesc BlockDesc = BlockImage->GetImageDesc(returnBestOption, Context);
168   Записывает в Result.m_format значение GetMostGenericFormat(Result.m_format,BlockDesc.m_format)
169   Записывает в Result.FormatIfAlpha значение GetMostGenericFormat(Result.FormatIfAlpha,BlockDesc.FormatIfAlpha)
173 Записывает в Context->bIsFormatFromImageParameter значение false
176 Вызывает Context->m_results.Add(this, Result)
178 Возвращает Result
```

<a id="sym-530287"></a>

## UE::Mutable::Private::ASTOpImageCompose::GetImageSizeExpression

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageCompose.cpp, строка 182 · function

```
UE::Mutable::Private::Ptr<ImageSizeExpression> UE::Mutable::Private::ASTOpImageCompose::GetImageSizeExpression() const
```

AST · строки 182–190

```
184 Если ( Base )
186   Возвращает Base->GetImageSizeExpression()
189 Возвращает nullptr
```

<a id="sym-530288"></a>

## UE::Mutable::Private::ASTOpImageCompose::IsImagePlainConstant

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageCompose.cpp, строка 193 · function

```
bool UE::Mutable::Private::ASTOpImageCompose::IsImagePlainConstant(FVector4f & color) const
```

AST · строки 193–210

```
195 Объявляет — bool res = false;
197 Если (BlockImage.child())
199   Вызывает BlockImage->IsImagePlainConstant(color)
202 Если (res && Base.child())
204   Объявляет — FVector4f baseColor;
205   Записывает в res значение Base->IsImagePlainConstant(baseColor)
206   Обновляет res операцией &= с (color == baseColor)
209 Возвращает res
```

<a id="sym-530289"></a>

## UE::Mutable::Private::ASTOpImageCompose::GetLayoutBlockSize

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageCompose.cpp, строка 213 · function

```
void UE::Mutable::Private::ASTOpImageCompose::GetLayoutBlockSize(int32 * pBlockX,int32 * pBlockY)
```

AST · строки 213–247

```
216 Если (Base)
218   Вызывает Base->GetLayoutBlockSize(pBlockX,pBlockY)
222 Если (*pBlockX == 0)
225   Объявляет — int32 layoutBlocksX = 0;
226   Объявляет — int32 layoutBlocksY = 0;
227   Если (Layout.child())
229     Вызывает MUTABLE_CPUPROFILER_SCOPE(GetLayoutBlockSize_GetBlockLayoutSize)
230     Объявляет — FBlockLayoutSizeCache cache;
231     Вызывает Layout->GetBlockLayoutSizeCached(BlockId, &layoutBlocksX, &layoutBlocksY, &cache)
234   Если (layoutBlocksX > 0 && layoutBlocksY > 0 && BlockImage.child())
236     Объявляет — FImageDesc blockDesc = BlockImage->GetImageDesc();
238     Записывает в *pBlockX значение blockDesc.m_size[0] / layoutBlocksX
239     Записывает в *pBlockY значение blockDesc.m_size[1] / layoutBlocksY
241   Иначе
243     Записывает в *pBlockX значение 0
244     Записывает в *pBlockY значение 0
```

<a id="sym-530290"></a>

## UE::Mutable::Private::ASTOpImageCompose::OptimiseSemantic

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageCompose.cpp, строка 250 · function

```
UE::Mutable::Private::Ptr<ASTOp> UE::Mutable::Private::ASTOpImageCompose::OptimiseSemantic(const FModelOptimizationOptions & options,int32 Pass) const
```

AST · строки 250–313

```
252 Объявляет — UE::Mutable::Private::Ptr<ASTOp> at;
254 Объявляет — UE::Mutable::Private::Ptr<ASTOp> baseAt = Base.child();
255 Объявляет — UE::Mutable::Private::Ptr<ASTOp> blockAt = BlockImage.child();
256 Объявляет — UE::Mutable::Private::Ptr<ASTOp> layoutAt = Layout.child();
257 Если (layoutAt && layoutAt->GetOpType() == EOpType::LA_CONSTANT && baseAt && blockAt)
265   Объявляет — const ASTOpConstantResource* typedLayout = static_cast<const ASTOpConstantResource*>(layoutAt.get());
266   Объявляет — const UE::Mutable::Private::FLayout* pLayout = static_cast<const UE::Mutable::Private::FLayout*>(typedLayout->GetValue().Get());
269   Если (pLayout->GetBlockCount() == 1 && pLayout->Blocks[0].Min == FIntVector2(0, 0) && pLayout->Blocks[0].Size == pLayout->Size && pLayout->Blocks[0].Id == BlockId )
280     Объявляет — UE::Mutable::Private::FImageDesc BaseDesc = baseAt->GetImageDesc(true);
281     Объявляет — UE::Mutable::Private::FImageDesc BlockDesc = blockAt->GetImageDesc(true);
283     Записывает в at значение blockAt
286     Если (BaseDesc.m_format != BlockDesc.m_format && BaseDesc.m_format != EImageFormat::None)
290       Объявляет — UE::Mutable::Private::Ptr<ASTOpImagePixelFormat> Reformat = new ASTOpImagePixelFormat;
291       Записывает в Reformat->Format значение BaseDesc.m_format
292       Записывает в Reformat->FormatIfAlpha значение BaseDesc.FormatIfAlpha
293       Записывает в Reformat->Source значение at
294       Записывает в at значение Reformat
297     Если (BaseDesc.m_size != BlockDesc.m_size && BaseDesc.m_size[0] != 0 && BaseDesc.m_size[1] != 0)
303       Объявляет — UE::Mutable::Private::Ptr<ASTOpImageResize> Resize = new ASTOpImageResize;
304       Записывает в Resize->Size[0] значение BaseDesc.m_size[0]
305       Записывает в Resize->Size[1] значение BaseDesc.m_size[1]
306       Записывает в Resize->Source значение at
307       Записывает в at значение Resize
312 Возвращает at
```

<a id="sym-530291"></a>

## UE::Mutable::Private::ASTOpImageCompose::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageCompose.cpp, строка 316 · function

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpImageCompose::GetSourceDataDescriptor(FGetSourceDataDescriptorContext * Context) const
```

AST · строки 316–356

```
319 Объявляет — TUniquePtr<FGetSourceDataDescriptorContext> LocalContext;
320 Если (!Context)
322   Вызывает LocalContext.Reset(new FGetSourceDataDescriptorContext)
323   Записывает в Context значение LocalContext.Get()
326 Объявляет — FSourceDataDescriptor* Found = Context->Cache.Find(this);
327 Если (Found)
329   Возвращает *Found
333 Объявляет — FSourceDataDescriptor Result;
335 Если (Base)
337   Объявляет — FSourceDataDescriptor SourceDesc = Base->GetSourceDataDescriptor(Context);
338   Вызывает Result.CombineWith(SourceDesc)
341 Если (BlockImage)
343   Объявляет — FSourceDataDescriptor SourceDesc = BlockImage->GetSourceDataDescriptor(Context);
344   Вызывает Result.CombineWith(SourceDesc)
347 Если (Mask)
349   Объявляет — FSourceDataDescriptor SourceDesc = Mask->GetSourceDataDescriptor(Context);
350   Вызывает Result.CombineWith(SourceDesc)
353 Вызывает Context->Cache.Add(this, Result)
355 Возвращает Result
```

<a id="sym-530292"></a>

## UE::Mutable::Private::ASTOpImageCompose::ASTOpImageCompose

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageCompose.h, строка 28 · prototype

```
UE::Mutable::Private::ASTOpImageCompose::ASTOpImageCompose()
```

[Разбор связанной реализации](symbols-0531.md#sym-530279)

<a id="sym-530293"></a>

## UE::Mutable::Private::ASTOpImageCompose::ASTOpImageCompose

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageCompose.h, строка 29 · prototype

```
UE::Mutable::Private::ASTOpImageCompose::ASTOpImageCompose(const ASTOpImageCompose &)
```

Явное объявление · строки 29–29

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-530294"></a>

## UE::Mutable::Private::ASTOpImageCompose::~ASTOpImageCompose

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageCompose.h, строка 30 · prototype

```
UE::Mutable::Private::ASTOpImageCompose::~ASTOpImageCompose()
```

[Разбор связанной реализации](symbols-0531.md#sym-530280)

<a id="sym-530295"></a>

## UE::Mutable::Private::ASTOpImageCompose::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageCompose.h, строка 32 · function

```
EOpType UE::Mutable::Private::ASTOpImageCompose::GetOpType() const
```

AST · строки 32–32

```
32 Возвращает EOpType::IM_COMPOSE
```

<a id="sym-530296"></a>

## UE::Mutable::Private::ASTOpImageCompose::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageCompose.h, строка 33 · prototype

```
uint32 UE::Mutable::Private::ASTOpImageCompose::Hash() const
```

[Разбор связанной реализации](symbols-0531.md#sym-530282)

<a id="sym-530297"></a>

## UE::Mutable::Private::ASTOpImageCompose::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageCompose.h, строка 34 · prototype

```
bool UE::Mutable::Private::ASTOpImageCompose::IsEqual(const ASTOp & otherUntyped) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530281)

<a id="sym-530298"></a>

## UE::Mutable::Private::ASTOpImageCompose::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageCompose.h, строка 35 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpImageCompose::Clone(MapChildFuncRef mapChild) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530283)

<a id="sym-530299"></a>

## UE::Mutable::Private::ASTOpImageCompose::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageCompose.h, строка 36 · prototype

```
void UE::Mutable::Private::ASTOpImageCompose::ForEachChild(const TFunctionRef<void (ASTChild &)>)
```

[Разбор связанной реализации](symbols-0531.md#sym-530284)

<a id="sym-530300"></a>

## UE::Mutable::Private::ASTOpImageCompose::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageCompose.h, строка 37 · prototype

```
void UE::Mutable::Private::ASTOpImageCompose::Link(FProgram & program,FLinkerOptions * Options)
```

[Разбор связанной реализации](symbols-0531.md#sym-530285)

<a id="sym-530301"></a>

## UE::Mutable::Private::ASTOpImageCompose::OptimiseSemantic

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageCompose.h, строка 39 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpImageCompose::OptimiseSemantic(const FModelOptimizationOptions & options,int32 Pass) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530290)

Комментарий исходника

```
TODO: virtual Ptr<ASTOp> OptimiseSink(const FModelOptimizationOptions& options, FOptimizeSinkContext& context) const override;
```

<a id="sym-530302"></a>

## UE::Mutable::Private::ASTOpImageCompose::GetImageDesc

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageCompose.h, строка 40 · prototype

```
FImageDesc UE::Mutable::Private::ASTOpImageCompose::GetImageDesc(bool returnBestOption,FGetImageDescContext * context) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530286)

<a id="sym-530303"></a>

## UE::Mutable::Private::ASTOpImageCompose::GetLayoutBlockSize

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageCompose.h, строка 41 · prototype

```
void UE::Mutable::Private::ASTOpImageCompose::GetLayoutBlockSize(int32 * OutBlockX,int32 * OutBlockY)
```

[Разбор связанной реализации](symbols-0531.md#sym-530289)

<a id="sym-530304"></a>

## UE::Mutable::Private::ASTOpImageCompose::IsImagePlainConstant

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageCompose.h, строка 42 · prototype

```
bool UE::Mutable::Private::ASTOpImageCompose::IsImagePlainConstant(FVector4f & OutColor) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530288)

<a id="sym-530305"></a>

## UE::Mutable::Private::ASTOpImageCompose::GetImageSizeExpression

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageCompose.h, строка 43 · prototype

```
Ptr<ImageSizeExpression> UE::Mutable::Private::ASTOpImageCompose::GetImageSizeExpression() const
```

[Разбор связанной реализации](symbols-0531.md#sym-530287)

<a id="sym-530306"></a>

## UE::Mutable::Private::ASTOpImageCompose::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageCompose.h, строка 44 · prototype

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpImageCompose::GetSourceDataDescriptor(FGetSourceDataDescriptorContext *) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530291)

<a id="sym-530307"></a>

## UE::Mutable::Private::ASTOpImageConform::ASTOpImageConform

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageConform.cpp, строка 32 · function

```
UE::Mutable::Private::ASTOpImageConform::ASTOpImageConform()
```

AST · строки 32–35

```
33 Инициализирует — : Source(this)
34 Пустое тело функции.
```

<a id="sym-530308"></a>

## UE::Mutable::Private::ASTOpImageConform::~ASTOpImageConform

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageConform.cpp, строка 38 · function

```
UE::Mutable::Private::ASTOpImageConform::~ASTOpImageConform()
```

Передаёт управление ASTOp::RemoveChildren без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 38–42

```
41 Вызывает ASTOp::RemoveChildren()
```

<a id="sym-530309"></a>

## UE::Mutable::Private::ASTOpImageConform::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageConform.cpp, строка 45 · function

```
bool UE::Mutable::Private::ASTOpImageConform::IsEqual(const ASTOp & OtherUntyped) const
```

AST · строки 45–54

```
47 Если (OtherUntyped.GetOpType() == GetOpType())
49   Объявляет — const ASTOpImageConform* Other = static_cast<const ASTOpImageConform*>(&OtherUntyped);
50   Возвращает Source == Other->Source && ConformDescriptor == Other->ConformDescriptor
53 Возвращает false
```

<a id="sym-530310"></a>

## UE::Mutable::Private::ASTOpImageConform::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageConform.cpp, строка 57 · function

```
uint32 UE::Mutable::Private::ASTOpImageConform::Hash() const
```

AST · строки 57–65

```
59 Объявляет — uint32 Result = GetTypeHash(GetOpType());
61 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Source))
62 Записывает в Result значение HashCombineFast(Result, GetTypeHash(ConformDescriptor))
64 Возвращает Result
```

<a id="sym-530311"></a>

## UE::Mutable::Private::ASTOpImageConform::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageConform.cpp, строка 68 · function

```
UE::Mutable::Private::Ptr<ASTOp> UE::Mutable::Private::ASTOpImageConform::Clone(MapChildFuncRef mapChild) const
```

AST · строки 68–75

```
70 Объявляет — UE::Mutable::Private::Ptr<ASTOpImageConform> New = new ASTOpImageConform();
71 Записывает в New->Source значение mapChild(Source.child())
72 Записывает в New->ConformDescriptor значение ConformDescriptor
74 Возвращает New
```

<a id="sym-530312"></a>

## UE::Mutable::Private::ASTOpImageConform::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageConform.cpp, строка 78 · function

```
void UE::Mutable::Private::ASTOpImageConform::ForEachChild(const TFunctionRef<void (ASTChild &)> Func)
```

Передаёт управление Func с аргументами Source. Сам вызов записан как отдельная инструкция.

AST · строки 78–81

```
80 Вызывает Func(Source)
```

<a id="sym-530313"></a>

## UE::Mutable::Private::ASTOpImageConform::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageConform.cpp, строка 84 · function

```
void UE::Mutable::Private::ASTOpImageConform::Link(FProgram & Program,FLinkerOptions *)
```

AST · строки 84–111

```
87 Если (!LinkedAddress)
89   Объявляет — FOperation::ImageConformArgs Args;
90   Вызывает FMemory::Memzero(Args)
93   Записывает в Args.ConformDescriptor.m_size значение ConformDescriptor.m_size
94   Записывает в Args.ConformDescriptor.m_format значение ConformDescriptor.m_format
95   Записывает в Args.ConformDescriptor.FormatIfAlpha значение ConformDescriptor.FormatIfAlpha
97   Записывает в Args.ConformDescriptor.m_lods значение ConformDescriptor.m_lods
99   Если (Source)
101     Записывает в Args.Source значение Source->LinkedAddress
104   Операция — ++Program.NumOps
105   Записывает в LinkedAddress значение MakeProgramAddress(GetOpType(), Program.ByteCode.Num())
107   Вызывает AppendCode(Program.ByteCode, GetOpType())
108   Вызывает AppendCode(Program.ByteCode, Args)
```

<a id="sym-530314"></a>

## UE::Mutable::Private::ASTOpImageConform::GetImageDesc

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageConform.cpp, строка 113 · function

```
FImageDesc UE::Mutable::Private::ASTOpImageConform::GetImageDesc(bool bReturnBestOption,FGetImageDescContext * Context) const
```

AST · строки 113–177

```
115 Объявляет — FImageDesc Result;
118 Объявляет — FGetImageDescContext LocalContext;
119 Если (!Context)
121   Записывает в Context значение &LocalContext
123 Иначе
126   Объявляет — FImageDesc* PtrValue = Context->m_results.Find(this);
127   Если (PtrValue)
129     Возвращает *PtrValue
133 Если (Source.child())
135   Записывает в Result значение Source.child()->GetImageDesc(bReturnBestOption, Context)
138 Если (ConformDescriptor.FormatIfAlpha != EImageFormat::None && GetImageFormatData(Result.m_format).Channels > 3)
141   Записывает в Result.m_format значение ConformDescriptor.FormatIfAlpha
143 Иначе
143   Если (ConformDescriptor.m_format != EImageFormat::None)
145     Записывает в Result.m_format значение ConformDescriptor.m_format
148 Если (ConformDescriptor.FormatIfAlpha != EImageFormat::None)
150   Записывает в Result.FormatIfAlpha значение ConformDescriptor.FormatIfAlpha
153 Если (ConformDescriptor.m_size != FImageSize(0, 0))
155   Записывает в Result.m_size значение ConformDescriptor.m_size
158 Если (ConformDescriptor.m_lods != 0)
160   Если (ConformDescriptor.m_lods == 0xFF)
162     Записывает в Result.m_lods значение FImage::GetMipmapCount(Result.m_size.X, Result.m_size.Y)
164   Иначе
166     Записывает в Result.m_lods значение ConformDescriptor.m_lods
171 Записывает в Context->bIsFormatFromImageParameter значение false
174 Вызывает Context->m_results.Add(this, Result)
176 Возвращает Result
```

<a id="sym-530315"></a>

## UE::Mutable::Private::ASTOpImageConform::GetLayoutBlockSize

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageConform.cpp, строка 180 · function

```
void UE::Mutable::Private::ASTOpImageConform::GetLayoutBlockSize(int32 * OutBlockX,int32 * OutBlockY)
```

AST · строки 180–209

```
183 Записывает в *OutBlockX значение 0
184 Записывает в *OutBlockY значение 0
187 Если (Source)
189   Вызывает Source->GetLayoutBlockSize(OutBlockX, OutBlockY)
191   Если (ConformDescriptor.m_size != FImageSize(0,0) && *OutBlockX > 0 && *OutBlockY > 0)
193     Объявляет — FImageDesc SourceDesc = Source->GetImageDesc(false);
194     Если (SourceDesc.m_size[0] > 0 && SourceDesc.m_size[1] > 0)
196       Объявляет — float FactorX = float(ConformDescriptor.m_size.X) / float(SourceDesc.m_size[0]);
197       Объявляет — float FactorY = float(ConformDescriptor.m_size.Y) / float(SourceDesc.m_size[1]);
198       Записывает в *OutBlockX значение int32(*OutBlockX * FactorX)
199       Записывает в *OutBlockY значение int32(*OutBlockY * FactorY)
201     Иначе
203       Записывает в *OutBlockX значение 0
204       Записывает в *OutBlockY значение 0
```

<a id="sym-530316"></a>

## UE::Mutable::Private::ASTOpImageConform::IsImagePlainConstant

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageConform.cpp, строка 212 · function

```
bool UE::Mutable::Private::ASTOpImageConform::IsImagePlainConstant(FVector4f & color) const
```

AST · строки 212–220

```
214 Объявляет — bool res = false;
215 Если (Source.child())
217   Возвращает Source.child()->IsImagePlainConstant(color)
219 Возвращает res
```

<a id="sym-530317"></a>

## UE::Mutable::Private::ASTOpImageConform::GetImageSizeExpression

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageConform.cpp, строка 223 · function

```
UE::Mutable::Private::Ptr<ImageSizeExpression> UE::Mutable::Private::ASTOpImageConform::GetImageSizeExpression() const
```

AST · строки 223–247

```
225 Объявляет — UE::Mutable::Private::Ptr<ImageSizeExpression> Result;
227 Если (ConformDescriptor.m_size == FImageSize(0,0))
229   Если (Source.child())
231     Записывает в Result значение Source.child()->GetImageSizeExpression()
233   Иначе
235     Записывает в Result значение new ImageSizeExpression
238 Иначе
240   Записывает в Result значение new ImageSizeExpression
241   Записывает в Result->type значение ImageSizeExpression::ISET_CONSTANT
242   Записывает в Result->size[0] значение ConformDescriptor.m_size.X
243   Записывает в Result->size[1] значение ConformDescriptor.m_size.Y
246 Возвращает Result
```

<a id="sym-530318"></a>

## UE::Mutable::Private::ASTOpImageConform::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageConform.cpp, строка 250 · function

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpImageConform::GetSourceDataDescriptor(FGetSourceDataDescriptorContext * Context) const
```

AST · строки 250–258

```
252 Если (Source)
254   Возвращает Source->GetSourceDataDescriptor(Context)
257 Возвращает {}
```

<a id="sym-530319"></a>

## UE::Mutable::Private::ASTOpImageConform::ASTOpImageConform

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageConform.h, строка 25 · prototype

```
UE::Mutable::Private::ASTOpImageConform::ASTOpImageConform()
```

[Разбор связанной реализации](symbols-0531.md#sym-530307)

<a id="sym-530320"></a>

## UE::Mutable::Private::ASTOpImageConform::ASTOpImageConform

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageConform.h, строка 26 · prototype

```
UE::Mutable::Private::ASTOpImageConform::ASTOpImageConform(const ASTOpImageConform &)
```

Явное объявление · строки 26–26

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-530321"></a>

## UE::Mutable::Private::ASTOpImageConform::~ASTOpImageConform

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageConform.h, строка 27 · prototype

```
UE::Mutable::Private::ASTOpImageConform::~ASTOpImageConform()
```

[Разбор связанной реализации](symbols-0531.md#sym-530308)

<a id="sym-530322"></a>

## UE::Mutable::Private::ASTOpImageConform::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageConform.h, строка 29 · function

```
EOpType UE::Mutable::Private::ASTOpImageConform::GetOpType() const
```

AST · строки 29–29

```
29 Возвращает EOpType::IM_CONFORM
```

<a id="sym-530323"></a>

## UE::Mutable::Private::ASTOpImageConform::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageConform.h, строка 30 · prototype

```
uint32 UE::Mutable::Private::ASTOpImageConform::Hash() const
```

[Разбор связанной реализации](symbols-0531.md#sym-530310)

<a id="sym-530324"></a>

## UE::Mutable::Private::ASTOpImageConform::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageConform.h, строка 31 · prototype

```
bool UE::Mutable::Private::ASTOpImageConform::IsEqual(const ASTOp & otherUntyped) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530309)

<a id="sym-530325"></a>

## UE::Mutable::Private::ASTOpImageConform::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageConform.h, строка 32 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpImageConform::Clone(MapChildFuncRef mapChild) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530311)

<a id="sym-530326"></a>

## UE::Mutable::Private::ASTOpImageConform::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageConform.h, строка 33 · prototype

```
void UE::Mutable::Private::ASTOpImageConform::ForEachChild(const TFunctionRef<void (ASTChild &)>)
```

[Разбор связанной реализации](symbols-0531.md#sym-530312)

<a id="sym-530327"></a>

## UE::Mutable::Private::ASTOpImageConform::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageConform.h, строка 34 · prototype

```
void UE::Mutable::Private::ASTOpImageConform::Link(FProgram & program,FLinkerOptions * Options)
```

[Разбор связанной реализации](symbols-0531.md#sym-530313)

<a id="sym-530328"></a>

## UE::Mutable::Private::ASTOpImageConform::GetImageDesc

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageConform.h, строка 37 · prototype

```
FImageDesc UE::Mutable::Private::ASTOpImageConform::GetImageDesc(bool returnBestOption,FGetImageDescContext * context) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530314)

Комментарий исходника

```
virtual Ptr<ASTOp> OptimiseSemantic(const FModelOptimizationOptions& options, int32 Pass) const override;
virtual Ptr<ASTOp> OptimiseSink(const FModelOptimizationOptions& options, FOptimizeSinkContext& context) const override;
```

<a id="sym-530329"></a>

## UE::Mutable::Private::ASTOpImageConform::GetLayoutBlockSize

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageConform.h, строка 38 · prototype

```
void UE::Mutable::Private::ASTOpImageConform::GetLayoutBlockSize(int * pBlockX,int * pBlockY)
```

Реализация для этой записи пока не установлена.

<a id="sym-530330"></a>

## UE::Mutable::Private::ASTOpImageConform::IsImagePlainConstant

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageConform.h, строка 39 · prototype

```
bool UE::Mutable::Private::ASTOpImageConform::IsImagePlainConstant(FVector4f & color) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530316)

<a id="sym-530331"></a>

## UE::Mutable::Private::ASTOpImageConform::GetImageSizeExpression

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageConform.h, строка 40 · prototype

```
Ptr<ImageSizeExpression> UE::Mutable::Private::ASTOpImageConform::GetImageSizeExpression() const
```

[Разбор связанной реализации](symbols-0531.md#sym-530317)

<a id="sym-530332"></a>

## UE::Mutable::Private::ASTOpImageConform::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageConform.h, строка 41 · prototype

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpImageConform::GetSourceDataDescriptor(FGetSourceDataDescriptorContext *) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530318)

<a id="sym-530333"></a>

## UE::Mutable::Private::ASTOpImageCrop::ASTOpImageCrop

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageCrop.cpp, строка 24 · function

```
UE::Mutable::Private::ASTOpImageCrop::ASTOpImageCrop()
```

AST · строки 24–27

```
25 Инициализирует — : Source(this)
26 Пустое тело функции.
```

<a id="sym-530334"></a>

## UE::Mutable::Private::ASTOpImageCrop::~ASTOpImageCrop

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageCrop.cpp, строка 30 · function

```
UE::Mutable::Private::ASTOpImageCrop::~ASTOpImageCrop()
```

Передаёт управление ASTOp::RemoveChildren без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 30–34

```
33 Вызывает ASTOp::RemoveChildren()
```

<a id="sym-530335"></a>

## UE::Mutable::Private::ASTOpImageCrop::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageCrop.cpp, строка 37 · function

```
bool UE::Mutable::Private::ASTOpImageCrop::IsEqual(const ASTOp & InOther) const
```

AST · строки 37–47

```
39 Если (InOther.GetOpType()==GetOpType())
41   Объявляет — const ASTOpImageCrop* other = static_cast<const ASTOpImageCrop*>(&InOther);
42   Возвращает Source == other->Source && Min == other->Min && Size == other->Size
46 Возвращает false
```

<a id="sym-530336"></a>

## UE::Mutable::Private::ASTOpImageCrop::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageCrop.cpp, строка 50 · function

```
uint32 UE::Mutable::Private::ASTOpImageCrop::Hash() const
```

AST · строки 50–59

```
52 Объявляет — uint32 Result = GetTypeHash(GetOpType());
54 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Source))
55 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Min))
56 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Size))
58 Возвращает Result
```

<a id="sym-530337"></a>

## UE::Mutable::Private::ASTOpImageCrop::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageCrop.cpp, строка 62 · function

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpImageCrop::Clone(MapChildFuncRef MapChild) const
```

AST · строки 62–69

```
64 Объявляет — Ptr<ASTOpImageCrop> n = new ASTOpImageCrop();
65 Записывает в n->Source значение MapChild(Source.child())
66 Записывает в n->Min значение Min
67 Записывает в n->Size значение Size
68 Возвращает n
```

<a id="sym-530338"></a>

## UE::Mutable::Private::ASTOpImageCrop::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageCrop.cpp, строка 72 · function

```
void UE::Mutable::Private::ASTOpImageCrop::ForEachChild(const TFunctionRef<void (ASTChild &)> Func)
```

Передаёт управление Func с аргументами Source. Сам вызов записан как отдельная инструкция.

AST · строки 72–75

```
74 Вызывает Func(Source)
```

<a id="sym-530339"></a>

## UE::Mutable::Private::ASTOpImageCrop::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageCrop.cpp, строка 78 · function

```
void UE::Mutable::Private::ASTOpImageCrop::Link(FProgram & Program,FLinkerOptions *)
```

AST · строки 78–103

```
81 Если (!LinkedAddress)
83   Объявляет — FOperation::ImageCropArgs Args;
84   Вызывает FMemory::Memzero(Args)
86   Если (Source)
88     Записывает в Args.source значение Source->LinkedAddress
91   Записывает в Args.minX значение Min[0]
92   Записывает в Args.minY значение Min[1]
93   Записывает в Args.sizeX значение Size[0]
94   Записывает в Args.sizeY значение Size[1]
96   Операция — ++Program.NumOps
97   Записывает в LinkedAddress значение MakeProgramAddress(GetOpType(), Program.ByteCode.Num())
99   Вызывает AppendCode(Program.ByteCode, GetOpType())
100   Вызывает AppendCode(Program.ByteCode, Args)
```

<a id="sym-530340"></a>

## UE::Mutable::Private::ASTOpImageCrop::GetImageDesc

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageCrop.cpp, строка 106 · function

```
FImageDesc UE::Mutable::Private::ASTOpImageCrop::GetImageDesc(bool bReturnBestOption,FGetImageDescContext * Context) const
```

AST · строки 106–142

```
108 Объявляет — FImageDesc Result;
111 Объявляет — FGetImageDescContext LocalContext;
112 Если (!Context)
114   Записывает в Context значение &LocalContext
116 Иначе
119   Объявляет — FImageDesc* PtrValue = Context->m_results.Find(this);
120   Если (PtrValue)
122     Возвращает *PtrValue
127 Если (Source)
129   Записывает в Result значение Source->GetImageDesc(bReturnBestOption, Context)
131   Записывает в Result.m_size[0] значение Size[0]
132   Записывает в Result.m_size[1] значение Size[1]
136 Если (Context)
138   Вызывает Context->m_results.Add(this, Result)
141 Возвращает Result
```

<a id="sym-530341"></a>

## UE::Mutable::Private::ASTOpImageCrop::GetImageSizeExpression

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageCrop.cpp, строка 145 · function

```
Ptr<ImageSizeExpression> UE::Mutable::Private::ASTOpImageCrop::GetImageSizeExpression() const
```

AST · строки 145–152

```
147 Объявляет — Ptr<ImageSizeExpression> Res = new ImageSizeExpression;
148 Записывает в Res->type значение ImageSizeExpression::ISET_CONSTANT
149 Записывает в Res->size[0] значение Size[0]
150 Записывает в Res->size[1] значение Size[1]
151 Возвращает Res
```

<a id="sym-530342"></a>

## UE::Mutable::Private::ASTOpImageCrop::GetLayoutBlockSize

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageCrop.cpp, строка 155 · function

```
void UE::Mutable::Private::ASTOpImageCrop::GetLayoutBlockSize(int32 * OutBlockX,int32 * OutBlockY)
```

AST · строки 155–166

```
158 Записывает в *OutBlockX значение 0
159 Записывает в *OutBlockY значение 0
162 Если (Source)
164   Вызывает Source->GetLayoutBlockSize( OutBlockX, OutBlockY )
```

<a id="sym-530343"></a>

## UE::Mutable::Private::ASTOpImageCrop::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageCrop.cpp, строка 169 · function

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpImageCrop::GetSourceDataDescriptor(FGetSourceDataDescriptorContext * Context) const
```

AST · строки 169–177

```
171 Если (Source)
173   Возвращает Source->GetSourceDataDescriptor(Context)
176 Возвращает {}
```

<a id="sym-530344"></a>

## UE::Mutable::Private::ASTOpImageCrop::OptimiseSemantic

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageCrop.cpp, строка 180 · function

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpImageCrop::OptimiseSemantic(const FModelOptimizationOptions & options,int32 Pass) const
```

AST · строки 180–206

```
182 Объявляет — Ptr<ASTOp> Result;
184 Объявляет — Ptr<ASTOp> SourceAt = Source.child();
187 Объявляет — EOpType sourceType = SourceAt->GetOpType();
188 Выбор ветви — switch (sourceType)
190   Ветка EOpType::IM_PLAINCOLOR
192     Объявляет — Ptr<ASTOpImagePlainColor> NewOp = UE::Mutable::Private::Clone<ASTOpImagePlainColor>(SourceAt.get());
193     Записывает в NewOp->Size[0] значение Size[0]
194     Записывает в NewOp->Size[1] значение Size[1]
195     Записывает в NewOp->LODs значение 1
196     Записывает в Result значение NewOp
197     Выходит из ближайшего цикла или switch — break;
200   Ветка default
201     Выходит из ближайшего цикла или switch — break;
205 Возвращает Result
```

<a id="sym-530345"></a>

## UE::Mutable::Private::ASTOpImageCrop::OptimiseSink

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageCrop.cpp, строка 209 · function

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpImageCrop::OptimiseSink(const FModelOptimizationOptions &,FOptimizeSinkContext & context) const
```

AST · строки 209–231

```
211 Объявляет — Ptr<ASTOp> Result;
213 Объявляет — Ptr<ASTOp> SourceAt = Source.child();
215 Выбор ветви — switch (SourceAt->GetOpType())
218   Ветка EOpType::NONE
219     Выходит из ближайшего цикла или switch — break;
221   Ветка default
223     Записывает в Result значение context.ImageCropSinker.Apply(this)
225     Выходит из ближайшего цикла или switch — break;
230 Возвращает Result
```

<a id="sym-530346"></a>

## UE::Mutable::Private::Sink_ImageCropAST::Apply

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageCrop.cpp, строка 234 · function

```
Ptr<ASTOp> UE::Mutable::Private::Sink_ImageCropAST::Apply(const ASTOpImageCrop * InRoot)
```

AST · строки 234–251

```
236 Вызывает check(InRoot->GetOpType() == EOpType::IM_CROP)
238 Записывает в Root значение InRoot
239 Вызывает OldToNew.Reset()
241 Записывает в InitialSource значение InRoot->Source.child()
242 Объявляет — Ptr<ASTOp> newSource = Visit(InitialSource, InRoot);
245 Если (newSource != InitialSource)
247   Возвращает newSource
250 Возвращает nullptr
```

<a id="sym-530347"></a>

## UE::Mutable::Private::Sink_ImageCropAST::Visit

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageCrop.cpp, строка 254 · function

```
Ptr<ASTOp> UE::Mutable::Private::Sink_ImageCropAST::Visit(Ptr<ASTOp> at,const ASTOpImageCrop * currentCropOp)
```

AST · строки 254–513

```
256 Если (!at)
256   Возвращает nullptr
259 Объявляет — const Ptr<ASTOp>* Cached = OldToNew.Find({ at, currentCropOp });
260 Если (Cached)
262   Возвращает *Cached
265 Объявляет — bool skipSinking = false;
266 Объявляет — Ptr<ASTOp> newAt = at;
267 Выбор ветви — switch (at->GetOpType())
270   Ветка EOpType::IM_CONDITIONAL
273     Объявляет — Ptr<ASTOpConditional> newOp = UE::Mutable::Private::Clone<ASTOpConditional>(at);
274     Записывает в newOp->yes значение Visit(newOp->yes.child(), currentCropOp)
275     Записывает в newOp->no значение Visit(newOp->no.child(), currentCropOp)
276     Записывает в newAt значение newOp
277     Выходит из ближайшего цикла или switch — break;
280   Ветка EOpType::IM_SWITCH
283     Объявляет — Ptr<ASTOpSwitch> newOp = UE::Mutable::Private::Clone<ASTOpSwitch>(at);
284     Записывает в newOp->Default значение Visit(newOp->Default.child(), currentCropOp)
285     Перебор — for (auto& c : newOp->Cases)
287       Записывает в c.Branch значение Visit(c.Branch.child(), currentCropOp)
289     Записывает в newAt значение newOp
290     Выходит из ближайшего цикла или switch — break;
293   Ветка EOpType::IM_PIXELFORMAT
295     Объявляет — Ptr<ASTOpImagePixelFormat> nop = UE::Mutable::Private::Clone<ASTOpImagePixelFormat>(at);
296     Записывает в nop->Source значение Visit(nop->Source.child(), currentCropOp)
297     Записывает в newAt значение nop
298     Выходит из ближайшего цикла или switch — break;
301   Ветка EOpType::IM_PATCH
303     Объявляет — const ASTOpImagePatch* typedPatch = static_cast<const ASTOpImagePatch*>(at.get());
305     Объявляет — Ptr<ASTOp> rectOp = typedPatch->patch.child();
306     Объявляет — ASTOp::FGetImageDescContext context;
307     Объявляет — FImageDesc patchDesc = rectOp->GetImageDesc(false, &context);
308     Объявляет — box<FIntVector2> patchBox;
309     Записывает в patchBox.min[0] значение typedPatch->location[0]
310     Записывает в patchBox.min[1] значение typedPatch->location[1]
311     Записывает в patchBox.size[0] значение patchDesc.m_size[0]
312     Записывает в patchBox.size[1] значение patchDesc.m_size[1]
314     Объявляет — box<FIntVector2> cropBox;
315     Записывает в cropBox.min[0] значение currentCropOp->Min[0]
316     Записывает в cropBox.min[1] значение currentCropOp->Min[1]
317     Записывает в cropBox.size[0] значение currentCropOp->Size[0]
318     Записывает в cropBox.size[1] значение currentCropOp->Size[1]
320     Если (!patchBox.IntersectsExclusive(cropBox))
323       Записывает в newAt значение Visit(typedPatch->base.child(), currentCropOp)
325     Иначе
329       Объявляет — Ptr<ASTOpImagePatch> newOp = UE::Mutable::Private::Clone<ASTOpImagePatch>(at);
330       Записывает в newOp->base значение Visit(newOp->base.child(), currentCropOp)
332       Объявляет — box<FIntVector2> ibox = patchBox.Intersect2i(cropBox);
333       Вызывает check(ibox.size[0] > 0 && ibox.size[1] > 0)
335       Объявляет — Ptr<ASTOpImageCrop> patchCropOp = UE::Mutable::Private::Clone<ASTOpImageCrop>(currentCropOp);
336       Записывает в patchCropOp->Min[0] значение ibox.min[0] - patchBox.min[0]
337       Записывает в patchCropOp->Min[1] значение ibox.min[1] - patchBox.min[1]
338       Записывает в patchCropOp->Size[0] значение ibox.size[0]
339       Записывает в patchCropOp->Size[1] значение ibox.size[1]
340       Записывает в newOp->patch значение Visit(newOp->patch.child(), patchCropOp.get())
342       Записывает в newOp->location[0] значение ibox.min[0] - cropBox.min[0]
343       Записывает в newOp->location[1] значение ibox.min[1] - cropBox.min[1]
344       Записывает в newAt значение newOp
347     Выходит из ближайшего цикла или switch — break;
350   Ветка EOpType::IM_CROP
353     Объявляет — const ASTOpImageCrop* childCrop = static_cast<const ASTOpImageCrop*>(at.get());
355     Объявляет — box<FIntVector2> childCropBox;
356     Записывает в childCropBox.min[0] значение childCrop->Min[0]
357     Записывает в childCropBox.min[1] значение childCrop->Min[1]
358     Записывает в childCropBox.size[0] значение childCrop->Size[0]
359     Записывает в childCropBox.size[1] значение childCrop->Size[1]
361     Объявляет — box<FIntVector2> cropBox;
362     Записывает в cropBox.min[0] значение currentCropOp->Min[0]
363     Записывает в cropBox.min[1] значение currentCropOp->Min[1]
364     Записывает в cropBox.size[0] значение currentCropOp->Size[0]
365     Записывает в cropBox.size[1] значение currentCropOp->Size[1]
369     Объявляет — box<FIntVector2> ibox;
370     Записывает в ibox.min значение childCropBox.min + cropBox.min
371     Записывает в ibox.size[0] значение FMath::Min(cropBox.size[0], childCropBox.size[0])
372     Записывает в ibox.size[1] значение FMath::Min(cropBox.size[1], childCropBox.size[1])
378     Если (ibox == childCropBox)
381       Записывает в skipSinking значение true
383     Иначе
383       Если (ibox == cropBox)
386         Объявляет — Ptr<ASTOp> childSource = childCrop->Source.child();
387         Записывает в newAt значение Visit(childSource, currentCropOp)
389       Иначе
392         Объявляет — Ptr<ASTOpImageCrop> newCropOp = UE::Mutable::Private::Clone<ASTOpImageCrop>(currentCropOp);
393         Записывает в newCropOp->Min[0] значение ibox.min[0]
394         Записывает в newCropOp->Min[1] значение ibox.min[1]
395         Записывает в newCropOp->Size[0] значение ibox.size[0]
396         Записывает в newCropOp->Size[1] значение ibox.size[1]
398         Объявляет — Ptr<ASTOp> childSource = childCrop->Source.child();
399         Записывает в newAt значение Visit(childSource, newCropOp.get())
401     Выходит из ближайшего цикла или switch — break;
404   Ветка EOpType::IM_LAYER
407     Объявляет — Ptr<ASTOpImageLayer> nop = UE::Mutable::Private::Clone<ASTOpImageLayer>(at);
409     Объявляет — Ptr<ASTOp> aOp = nop->base.child();
410     Записывает в nop->base значение Visit(aOp, currentCropOp)
412     Объявляет — Ptr<ASTOp> bOp = nop->blend.child();
413     Записывает в nop->blend значение Visit(bOp, currentCropOp)
415     Объявляет — Ptr<ASTOp> mOp = nop->mask.child();
416     Записывает в nop->mask значение Visit(mOp, currentCropOp)
418     Записывает в newAt значение nop
419     Выходит из ближайшего цикла или switch — break;
422   Ветка EOpType::IM_LAYERCOLOR
425     Объявляет — Ptr<ASTOpImageLayerColor> nop = UE::Mutable::Private::Clone<ASTOpImageLayerColor>(at);
427     Объявляет — Ptr<ASTOp> aOp = nop->base.child();
428     Записывает в nop->base значение Visit(aOp, currentCropOp)
430     Объявляет — Ptr<ASTOp> mOp = nop->mask.child();
431     Записывает в nop->mask значение Visit(mOp, currentCropOp)
433     Записывает в newAt значение nop
434     Выходит из ближайшего цикла или switch — break;
437   Ветка EOpType::IM_DISPLACE
440     Объявляет — Ptr<ASTOpImageDisplace> nop = UE::Mutable::Private::Clone<ASTOpImageDisplace>(at);
442     Объявляет — Ptr<ASTOp> aOp = nop->Source.child();
443     Записывает в nop->Source значение Visit(aOp, currentCropOp)
445     Объявляет — Ptr<ASTOp> bOp = nop->DisplacementMap.child();
446     Записывает в nop->DisplacementMap значение Visit(bOp, currentCropOp)
448     Записывает в newAt значение nop
449     Выходит из ближайшего цикла или switch — break;
452   Ветка EOpType::IM_RASTERMESH
456     Объявляет — Ptr<ASTOpImageRasterMesh> nop = UE::Mutable::Private::Clone<ASTOpImageRasterMesh>(at);
458     Объявляет — bool bRasterHasCrop = nop->UncroppedSizeX != 0;
459     Если (!bRasterHasCrop)
461       Объявляет — box<FIntVector2> cropBox;
462       Записывает в cropBox.min[0] значение currentCropOp->Min[0]
463       Записывает в cropBox.min[1] значение currentCropOp->Min[1]
464       Записывает в cropBox.size[0] значение currentCropOp->Size[0]
465       Записывает в cropBox.size[1] значение currentCropOp->Size[1]
467       Записывает в nop->UncroppedSizeX значение nop->SizeX
468       Записывает в nop->UncroppedSizeY значение nop->SizeY
469       Записывает в nop->CropMinX значение cropBox.min[0]
470       Записывает в nop->CropMinY значение cropBox.min[1]
471       Записывает в nop->SizeX значение cropBox.size[0]
472       Записывает в nop->SizeY значение cropBox.size[1]
474       Записывает в newAt значение nop
476     Выходит из ближайшего цикла или switch — break;
479   Ветка EOpType::IM_INTERPOLATE
482     Объявляет — Ptr<ASTOpImageInterpolate> NewOp = UE::Mutable::Private::Clone<ASTOpImageInterpolate>(at);
484     Цикл — for (int32 v = 0; v < MUTABLE_OP_MAX_INTERPOLATE_COUNT; ++v)
486       Объявляет — Ptr<ASTOp> child = NewOp->Targets[v].child();
487       Объявляет — Ptr<ASTOp> bOp = Visit(child, currentCropOp);
488       Записывает в NewOp->Targets[v] значение bOp
491     Записывает в newAt значение NewOp
492     Выходит из ближайшего цикла или switch — break;
495   Ветка default
496     Выходит из ближайшего цикла или switch — break;
500 Если (at == newAt && at != InitialSource && !skipSinking)
502   Объявляет — Ptr<ASTOpImageCrop> newOp = UE::Mutable::Private::Clone<ASTOpImageCrop>(currentCropOp);
503   Вызывает check(newOp->GetOpType() == EOpType::IM_CROP)
505   Записывает в newOp->Source значение at
507   Записывает в newAt значение newOp
510 Вызывает OldToNew.Add({ at, currentCropOp }, newAt)
512 Возвращает newAt
```

<a id="sym-530348"></a>

## UE::Mutable::Private::ASTOpImageCrop::ASTOpImageCrop

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageCrop.h, строка 27 · prototype

```
UE::Mutable::Private::ASTOpImageCrop::ASTOpImageCrop()
```

[Разбор связанной реализации](symbols-0531.md#sym-530333)

<a id="sym-530349"></a>

## UE::Mutable::Private::ASTOpImageCrop::ASTOpImageCrop

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageCrop.h, строка 28 · prototype

```
UE::Mutable::Private::ASTOpImageCrop::ASTOpImageCrop(const ASTOpImageCrop &)
```

Явное объявление · строки 28–28

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-530350"></a>

## UE::Mutable::Private::ASTOpImageCrop::~ASTOpImageCrop

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageCrop.h, строка 29 · prototype

```
UE::Mutable::Private::ASTOpImageCrop::~ASTOpImageCrop()
```

[Разбор связанной реализации](symbols-0531.md#sym-530334)

<a id="sym-530351"></a>

## UE::Mutable::Private::ASTOpImageCrop::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageCrop.h, строка 31 · function

```
EOpType UE::Mutable::Private::ASTOpImageCrop::GetOpType() const
```

AST · строки 31–31

```
31 Возвращает EOpType::IM_CROP
```

<a id="sym-530352"></a>

## UE::Mutable::Private::ASTOpImageCrop::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageCrop.h, строка 32 · prototype

```
uint32 UE::Mutable::Private::ASTOpImageCrop::Hash() const
```

[Разбор связанной реализации](symbols-0531.md#sym-530336)

<a id="sym-530353"></a>

## UE::Mutable::Private::ASTOpImageCrop::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageCrop.h, строка 33 · prototype

```
bool UE::Mutable::Private::ASTOpImageCrop::IsEqual(const ASTOp &) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530335)

<a id="sym-530354"></a>

## UE::Mutable::Private::ASTOpImageCrop::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageCrop.h, строка 34 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpImageCrop::Clone(MapChildFuncRef) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530337)

<a id="sym-530355"></a>

## UE::Mutable::Private::ASTOpImageCrop::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageCrop.h, строка 35 · prototype

```
void UE::Mutable::Private::ASTOpImageCrop::ForEachChild(const TFunctionRef<void (ASTChild &)>)
```

[Разбор связанной реализации](symbols-0531.md#sym-530338)

<a id="sym-530356"></a>

## UE::Mutable::Private::ASTOpImageCrop::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageCrop.h, строка 36 · prototype

```
void UE::Mutable::Private::ASTOpImageCrop::Link(FProgram &,FLinkerOptions *)
```

[Разбор связанной реализации](symbols-0531.md#sym-530339)

<a id="sym-530357"></a>

## UE::Mutable::Private::ASTOpImageCrop::GetImageDesc

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageCrop.h, строка 37 · prototype

```
FImageDesc UE::Mutable::Private::ASTOpImageCrop::GetImageDesc(bool bReturnBestOption,FGetImageDescContext *) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530340)

<a id="sym-530358"></a>

## UE::Mutable::Private::ASTOpImageCrop::GetImageSizeExpression

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageCrop.h, строка 38 · prototype

```
Ptr<ImageSizeExpression> UE::Mutable::Private::ASTOpImageCrop::GetImageSizeExpression() const
```

[Разбор связанной реализации](symbols-0531.md#sym-530341)

<a id="sym-530359"></a>

## UE::Mutable::Private::ASTOpImageCrop::GetLayoutBlockSize

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageCrop.h, строка 39 · prototype

```
void UE::Mutable::Private::ASTOpImageCrop::GetLayoutBlockSize(int * OutBlockX,int * OutBlockY)
```

Реализация для этой записи пока не установлена.

<a id="sym-530360"></a>

## UE::Mutable::Private::ASTOpImageCrop::OptimiseSemantic

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageCrop.h, строка 41 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpImageCrop::OptimiseSemantic(const FModelOptimizationOptions &,int32 Pass) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530344)

Комментарий исходника

```
TODO: virtual bool IsImagePlainConstant(FVector4f& color) const override;
```

<a id="sym-530361"></a>

## UE::Mutable::Private::ASTOpImageCrop::OptimiseSink

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageCrop.h, строка 42 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpImageCrop::OptimiseSink(const FModelOptimizationOptions &,FOptimizeSinkContext &) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530345)

<a id="sym-530362"></a>

## UE::Mutable::Private::ASTOpImageCrop::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageCrop.h, строка 43 · prototype

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpImageCrop::GetSourceDataDescriptor(FGetSourceDataDescriptorContext *) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530343)

<a id="sym-530363"></a>

## UE::Mutable::Private::ASTOpImageDisplace::ASTOpImageDisplace

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageDisplace.cpp, строка 27 · function

```
UE::Mutable::Private::ASTOpImageDisplace::ASTOpImageDisplace()
```

AST · строки 27–31

```
28 Инициализирует — : Source(this), DisplacementMap(this)
30 Пустое тело функции.
```

<a id="sym-530364"></a>

## UE::Mutable::Private::ASTOpImageDisplace::~ASTOpImageDisplace

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageDisplace.cpp, строка 34 · function

```
UE::Mutable::Private::ASTOpImageDisplace::~ASTOpImageDisplace()
```

Передаёт управление ASTOp::RemoveChildren без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 34–38

```
37 Вызывает ASTOp::RemoveChildren()
```

<a id="sym-530365"></a>

## UE::Mutable::Private::ASTOpImageDisplace::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageDisplace.cpp, строка 41 · function

```
bool UE::Mutable::Private::ASTOpImageDisplace::IsEqual(const ASTOp & InOther) const
```

AST · строки 41–50

```
43 Если (InOther.GetOpType()==GetOpType())
45   Объявляет — const ASTOpImageDisplace* Other = static_cast<const ASTOpImageDisplace*>(&InOther);
46   Возвращает Source == Other->Source && DisplacementMap == Other->DisplacementMap
49 Возвращает false
```

<a id="sym-530366"></a>

## UE::Mutable::Private::ASTOpImageDisplace::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageDisplace.cpp, строка 53 · function

```
uint32 UE::Mutable::Private::ASTOpImageDisplace::Hash() const
```

AST · строки 53–61

```
55 Объявляет — uint32 Result = GetTypeHash(GetOpType());
57 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Source))
58 Записывает в Result значение HashCombineFast(Result, GetTypeHash(DisplacementMap))
60 Возвращает Result
```

<a id="sym-530367"></a>

## UE::Mutable::Private::ASTOpImageDisplace::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageDisplace.cpp, строка 64 · function

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpImageDisplace::Clone(MapChildFuncRef MapChild) const
```

AST · строки 64–70

```
66 Объявляет — Ptr<ASTOpImageDisplace> New = new ASTOpImageDisplace();
67 Записывает в New->Source значение MapChild(Source.child())
68 Записывает в New->DisplacementMap значение MapChild(DisplacementMap.child())
69 Возвращает New
```

<a id="sym-530368"></a>

## UE::Mutable::Private::ASTOpImageDisplace::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageDisplace.cpp, строка 73 · function

```
void UE::Mutable::Private::ASTOpImageDisplace::ForEachChild(const TFunctionRef<void (ASTChild &)> Func)
```

AST · строки 73–77

```
75 Вызывает Func(Source)
76 Вызывает Func(DisplacementMap)
```

<a id="sym-530369"></a>

## UE::Mutable::Private::ASTOpImageDisplace::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageDisplace.cpp, строка 80 · function

```
void UE::Mutable::Private::ASTOpImageDisplace::Link(FProgram & Program,FLinkerOptions *)
```

AST · строки 80–103

```
83 Если (!LinkedAddress)
85   Объявляет — FOperation::ImageDisplaceArgs Args;
86   Вызывает FMemory::Memzero(Args)
88   Если (Source)
90     Записывает в Args.Source значение Source->LinkedAddress
92   Если (DisplacementMap)
94     Записывает в Args.DisplacementMap значение DisplacementMap->LinkedAddress
97   Операция — ++Program.NumOps
98   Записывает в LinkedAddress значение MakeProgramAddress(GetOpType(), Program.ByteCode.Num())
100   Вызывает AppendCode(Program.ByteCode, GetOpType())
101   Вызывает AppendCode(Program.ByteCode, Args)
```

<a id="sym-530370"></a>

## UE::Mutable::Private::ASTOpImageDisplace::GetImageDesc

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageDisplace.cpp, строка 106 · function

```
FImageDesc UE::Mutable::Private::ASTOpImageDisplace::GetImageDesc(bool bReturnBestOption,FGetImageDescContext * Context) const
```

AST · строки 106–139

```
108 Объявляет — FImageDesc Result;
111 Объявляет — FGetImageDescContext LocalContext;
112 Если (!Context)
114   Записывает в Context значение &LocalContext
116 Иначе
119   Объявляет — FImageDesc* PtrValue = Context->m_results.Find(this);
120   Если (PtrValue)
122     Возвращает *PtrValue
127 Если (Source)
129   Записывает в Result значение Source->GetImageDesc(bReturnBestOption, Context)
133 Если (Context)
135   Вызывает Context->m_results.Add(this, Result)
138 Возвращает Result
```

<a id="sym-530371"></a>

## UE::Mutable::Private::ASTOpImageDisplace::GetImageSizeExpression

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageDisplace.cpp, строка 142 · function

```
Ptr<ImageSizeExpression> UE::Mutable::Private::ASTOpImageDisplace::GetImageSizeExpression() const
```

AST · строки 142–150

```
144 Если (Source)
146   Возвращает Source->GetImageSizeExpression()
149 Возвращает new ImageSizeExpression
```

<a id="sym-530372"></a>

## UE::Mutable::Private::ASTOpImageDisplace::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageDisplace.cpp, строка 153 · function

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpImageDisplace::GetSourceDataDescriptor(FGetSourceDataDescriptorContext * Context) const
```

AST · строки 153–161

```
155 Если (Source)
157   Возвращает Source->GetSourceDataDescriptor(Context)
160 Возвращает {}
```

<a id="sym-530373"></a>

## UE::Mutable::Private::ASTOpImageDisplace::OptimiseSink

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageDisplace.cpp, строка 164 · function

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpImageDisplace::OptimiseSink(const FModelOptimizationOptions &,FOptimizeSinkContext & context) const
```

AST · строки 164–273

```
166 Объявляет — Ptr<ASTOp> at;
168 Объявляет — Ptr<ASTOp> OriginalAt = at;
169 Объявляет — Ptr<ASTOp> sourceAt = Source.child();
170 Объявляет — Ptr<ASTOp> displaceMapAt = DisplacementMap.child();
172 Выбор ветви — switch (sourceAt->GetOpType())
175   Ветка EOpType::IM_CONDITIONAL
177     Если (displaceMapAt->GetOpType() == EOpType::IM_CONDITIONAL)
179       Объявляет — const ASTOpConditional* typedSource = static_cast<const ASTOpConditional*>(sourceAt.get());
180       Объявляет — const ASTOpConditional* typedDisplacementMap = static_cast<const ASTOpConditional*>(displaceMapAt.get());
182       Если (typedSource->condition == typedDisplacementMap->condition)
184         Объявляет — Ptr<ASTOpConditional> nop = UE::Mutable::Private::Clone<ASTOpConditional>(sourceAt);
186         Объявляет — Ptr<ASTOpImageDisplace> aOp = UE::Mutable::Private::Clone<ASTOpImageDisplace>(this);
187         Записывает в aOp->Source значение typedSource->yes.child()
188         Записывает в aOp->DisplacementMap значение typedDisplacementMap->yes.child()
189         Записывает в nop->yes значение aOp
191         Объявляет — Ptr<ASTOpImageDisplace> bOp = UE::Mutable::Private::Clone<ASTOpImageDisplace>(this);
192         Записывает в bOp->Source значение typedSource->no.child()
193         Записывает в bOp->DisplacementMap значение typedDisplacementMap->no.child()
194         Записывает в nop->no значение bOp
196         Записывает в at значение nop
199     Выходит из ближайшего цикла или switch — break;
202   Ветка EOpType::IM_SWITCH
204     Если (displaceMapAt->GetOpType() == EOpType::IM_SWITCH)
206       Объявляет — const ASTOpSwitch* typedSource = static_cast<const ASTOpSwitch*>(sourceAt.get());
207       Объявляет — const ASTOpSwitch* typedDisplacementMap = static_cast<const ASTOpSwitch*>(displaceMapAt.get());
209       Если (typedSource->IsCompatibleWith(typedDisplacementMap))
212         Объявляет — auto nop = UE::Mutable::Private::Clone<ASTOpSwitch>(sourceAt);
214         Если (nop->Default)
216           Объявляет — Ptr<ASTOpImageDisplace> defOp = UE::Mutable::Private::Clone<ASTOpImageDisplace>(this);
217           Записывает в defOp->Source значение typedSource->Default.child()
218           Записывает в defOp->DisplacementMap значение typedDisplacementMap->Default.child()
219           Записывает в nop->Default значение defOp
223         Цикл — for (size_t v = 0; v < nop->Cases.Num(); ++v)
225           Если (nop->Cases[v].Branch)
227             Объявляет — Ptr<ASTOpImageDisplace> bOp = UE::Mutable::Private::Clone<ASTOpImageDisplace>(this);
228             Записывает в bOp->Source значение typedSource->Cases[v].Branch.child()
229             Записывает в bOp->DisplacementMap значение typedDisplacementMap->FindBranch(typedSource->Cases[v].Condition)
230             Записывает в nop->Cases[v].Branch значение bOp
234         Записывает в at значение nop
239     Если (OriginalAt == at)
242       Объявляет — Ptr<ASTOpSwitch> nop = UE::Mutable::Private::Clone<ASTOpSwitch>(sourceAt.get());
244       Если (nop->Default)
246         Объявляет — Ptr<ASTOpImageDisplace> defOp = UE::Mutable::Private::Clone<ASTOpImageDisplace>(this);
247         Записывает в defOp->Source значение nop->Default.child()
248         Записывает в nop->Default значение defOp
252       Цикл — for (size_t o = 0; o < nop->Cases.Num(); ++o)
254         Если (nop->Cases[o].Branch)
256           Объявляет — Ptr<ASTOpImageDisplace> bOp = UE::Mutable::Private::Clone<ASTOpImageDisplace>(this);
257           Записывает в bOp->Source значение nop->Cases[o].Branch.child()
258           Записывает в nop->Cases[o].Branch значение bOp
262       Записывает в at значение nop
265     Выходит из ближайшего цикла или switch — break;
268   Ветка default
269     Выходит из ближайшего цикла или switch — break;
272 Возвращает at
```

<a id="sym-530374"></a>

## UE::Mutable::Private::ASTOpImageDisplace::ASTOpImageDisplace

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageDisplace.h, строка 26 · prototype

```
UE::Mutable::Private::ASTOpImageDisplace::ASTOpImageDisplace()
```

[Разбор связанной реализации](symbols-0531.md#sym-530363)

<a id="sym-530375"></a>

## UE::Mutable::Private::ASTOpImageDisplace::ASTOpImageDisplace

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageDisplace.h, строка 27 · prototype

```
UE::Mutable::Private::ASTOpImageDisplace::ASTOpImageDisplace(const ASTOpImageDisplace &)
```

Явное объявление · строки 27–27

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-530376"></a>

## UE::Mutable::Private::ASTOpImageDisplace::~ASTOpImageDisplace

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageDisplace.h, строка 28 · prototype

```
UE::Mutable::Private::ASTOpImageDisplace::~ASTOpImageDisplace()
```

[Разбор связанной реализации](symbols-0531.md#sym-530364)

<a id="sym-530377"></a>

## UE::Mutable::Private::ASTOpImageDisplace::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageDisplace.h, строка 30 · function

```
EOpType UE::Mutable::Private::ASTOpImageDisplace::GetOpType() const
```

AST · строки 30–30

```
30 Возвращает EOpType::IM_DISPLACE
```

<a id="sym-530378"></a>

## UE::Mutable::Private::ASTOpImageDisplace::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageDisplace.h, строка 31 · prototype

```
uint32 UE::Mutable::Private::ASTOpImageDisplace::Hash() const
```

[Разбор связанной реализации](symbols-0531.md#sym-530366)

<a id="sym-530379"></a>

## UE::Mutable::Private::ASTOpImageDisplace::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageDisplace.h, строка 32 · prototype

```
bool UE::Mutable::Private::ASTOpImageDisplace::IsEqual(const ASTOp &) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530365)

<a id="sym-530380"></a>

## UE::Mutable::Private::ASTOpImageDisplace::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageDisplace.h, строка 33 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpImageDisplace::Clone(MapChildFuncRef) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530367)

<a id="sym-530381"></a>

## UE::Mutable::Private::ASTOpImageDisplace::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageDisplace.h, строка 34 · prototype

```
void UE::Mutable::Private::ASTOpImageDisplace::ForEachChild(const TFunctionRef<void (ASTChild &)>)
```

[Разбор связанной реализации](symbols-0531.md#sym-530368)

<a id="sym-530382"></a>

## UE::Mutable::Private::ASTOpImageDisplace::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageDisplace.h, строка 35 · prototype

```
void UE::Mutable::Private::ASTOpImageDisplace::Link(FProgram &,FLinkerOptions *)
```

[Разбор связанной реализации](symbols-0531.md#sym-530369)

<a id="sym-530383"></a>

## UE::Mutable::Private::ASTOpImageDisplace::GetImageDesc

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageDisplace.h, строка 36 · prototype

```
FImageDesc UE::Mutable::Private::ASTOpImageDisplace::GetImageDesc(bool bReturnBestOption,FGetImageDescContext *) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530370)

<a id="sym-530384"></a>

## UE::Mutable::Private::ASTOpImageDisplace::GetImageSizeExpression

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageDisplace.h, строка 37 · prototype

```
Ptr<ImageSizeExpression> UE::Mutable::Private::ASTOpImageDisplace::GetImageSizeExpression() const
```

[Разбор связанной реализации](symbols-0531.md#sym-530371)

<a id="sym-530385"></a>

## UE::Mutable::Private::ASTOpImageDisplace::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageDisplace.h, строка 38 · prototype

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpImageDisplace::GetSourceDataDescriptor(FGetSourceDataDescriptorContext *) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530372)

<a id="sym-530386"></a>

## UE::Mutable::Private::ASTOpImageDisplace::OptimiseSink

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageDisplace.h, строка 39 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpImageDisplace::OptimiseSink(const FModelOptimizationOptions &,FOptimizeSinkContext &) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530373)

<a id="sym-530387"></a>

## UE::Mutable::Private::ASTOpImageInterpolate::ASTOpImageInterpolate

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageInterpolate.cpp, строка 29 · function

```
UE::Mutable::Private::ASTOpImageInterpolate::ASTOpImageInterpolate()
```

AST · строки 29–32

```
30 Инициализирует — : Factor(this), Targets{ ASTChild(this),ASTChild(this),ASTChild(this),ASTChild(this),ASTChild(this),ASTChild(this) }
31 Пустое тело функции.
```

<a id="sym-530388"></a>

## UE::Mutable::Private::ASTOpImageInterpolate::~ASTOpImageInterpolate

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageInterpolate.cpp, строка 35 · function

```
UE::Mutable::Private::ASTOpImageInterpolate::~ASTOpImageInterpolate()
```

Передаёт управление ASTOp::RemoveChildren без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 35–39

```
38 Вызывает ASTOp::RemoveChildren()
```

<a id="sym-530389"></a>

## UE::Mutable::Private::ASTOpImageInterpolate::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageInterpolate.cpp, строка 42 · function

```
bool UE::Mutable::Private::ASTOpImageInterpolate::IsEqual(const ASTOp & OtherUntyped) const
```

AST · строки 42–57

```
44 Если (OtherUntyped.GetOpType()==GetOpType())
46   Объявляет — const ASTOpImageInterpolate* Other = static_cast<const ASTOpImageInterpolate*>(&OtherUntyped);
47   Цикл — for (int32 i = 0; i<MUTABLE_OP_MAX_INTERPOLATE_COUNT; ++i)
49     Если (!(Targets[i] == Other->Targets[i]))
51       Возвращает false
54   Возвращает Factor == Other->Factor
56 Возвращает false
```

<a id="sym-530390"></a>

## UE::Mutable::Private::ASTOpImageInterpolate::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageInterpolate.cpp, строка 60 · function

```
uint32 UE::Mutable::Private::ASTOpImageInterpolate::Hash() const
```

AST · строки 60–73

```
62 Объявляет — uint32 Result = GetTypeHash(GetOpType());
64 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Targets[0]))
65 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Targets[1]))
66 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Targets[2]))
67 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Targets[3]))
68 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Targets[4]))
69 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Targets[5]))
70 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Factor))
72 Возвращает Result
```

<a id="sym-530391"></a>

## UE::Mutable::Private::ASTOpImageInterpolate::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageInterpolate.cpp, строка 76 · function

```
UE::Mutable::Private::Ptr<ASTOp> UE::Mutable::Private::ASTOpImageInterpolate::Clone(MapChildFuncRef MapChild) const
```

AST · строки 76–86

```
78 Объявляет — UE::Mutable::Private::Ptr<ASTOpImageInterpolate> n = new ASTOpImageInterpolate();
79 Записывает в n->Factor значение MapChild(Factor.child())
80 Цикл — for (int32 i = 0; i < MUTABLE_OP_MAX_INTERPOLATE_COUNT; ++i)
82   Записывает в n->Targets[i] значение MapChild(Targets[i].child())
84 Записывает в n->Factor значение Factor.child()
85 Возвращает n
```

<a id="sym-530392"></a>

## UE::Mutable::Private::ASTOpImageInterpolate::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageInterpolate.cpp, строка 89 · function

```
void UE::Mutable::Private::ASTOpImageInterpolate::ForEachChild(const TFunctionRef<void (ASTChild &)> Func)
```

AST · строки 89–96

```
91 Вызывает Func(Factor)
92 Цикл — for (int32 i = 0; i < MUTABLE_OP_MAX_INTERPOLATE_COUNT; ++i)
94   Вызывает Func(Targets[i])
```

<a id="sym-530393"></a>

## UE::Mutable::Private::ASTOpImageInterpolate::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageInterpolate.cpp, строка 99 · function

```
void UE::Mutable::Private::ASTOpImageInterpolate::Link(FProgram & Program,FLinkerOptions *)
```

AST · строки 99–126

```
102 Если (!LinkedAddress)
104   Объявляет — FOperation::ImageInterpolateArgs Args;
105   Вызывает FMemory::Memzero(Args)
107   Если (Factor)
109     Записывает в Args.Factor значение Factor->LinkedAddress
112   Цикл — for (int32 i = 0; i < MUTABLE_OP_MAX_INTERPOLATE_COUNT; ++i)
114     Если (Targets[i])
116       Записывает в Args.Targets[i] значение Targets[i]->LinkedAddress
120   Операция — ++Program.NumOps
121   Записывает в LinkedAddress значение MakeProgramAddress(GetOpType(), Program.ByteCode.Num())
123   Вызывает AppendCode(Program.ByteCode, GetOpType())
124   Вызывает AppendCode(Program.ByteCode, Args)
```

<a id="sym-530394"></a>

## UE::Mutable::Private::ASTOpImageInterpolate::GetImageDesc

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageInterpolate.cpp, строка 130 · function

```
FImageDesc UE::Mutable::Private::ASTOpImageInterpolate::GetImageDesc(bool bReturnBestOption,FGetImageDescContext * Context) const
```

AST · строки 130–162

```
132 Объявляет — FImageDesc res;
135 Объявляет — FGetImageDescContext localContext;
136 Если (!Context)
138   Записывает в Context значение &localContext
140 Иначе
143   Объявляет — FImageDesc* PtrValue = Context->m_results.Find(this);
144   Если (PtrValue)
146     Возвращает *PtrValue
150 Если (Targets[0])
152   Записывает в res значение Targets[0]->GetImageDesc(bReturnBestOption, Context)
156 Если (Context)
158   Вызывает Context->m_results.Add(this, res)
161 Возвращает res
```

<a id="sym-530395"></a>

## UE::Mutable::Private::ASTOpImageInterpolate::GetLayoutBlockSize

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageInterpolate.cpp, строка 165 · function

```
void UE::Mutable::Private::ASTOpImageInterpolate::GetLayoutBlockSize(int32 * pBlockX,int32 * pBlockY)
```

AST · строки 165–172

```
167 Если (Targets[0].child())
170   Вызывает Targets[0].child()->GetLayoutBlockSize(pBlockX, pBlockY)
```

<a id="sym-530396"></a>

## UE::Mutable::Private::ASTOpImageInterpolate::GetImageSizeExpression

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageInterpolate.cpp, строка 175 · function

```
UE::Mutable::Private::Ptr<ImageSizeExpression> UE::Mutable::Private::ASTOpImageInterpolate::GetImageSizeExpression() const
```

AST · строки 175–189

```
177 Объявляет — UE::Mutable::Private::Ptr<ImageSizeExpression> pRes;
179 Если (Targets[0].child())
181   Записывает в pRes значение Targets[0].child()->GetImageSizeExpression()
183 Иначе
185   Записывает в pRes значение new ImageSizeExpression
188 Возвращает pRes
```

<a id="sym-530397"></a>

## UE::Mutable::Private::ASTOpImageInterpolate::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageInterpolate.cpp, строка 192 · function

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpImageInterpolate::GetSourceDataDescriptor(FGetSourceDataDescriptorContext * Context) const
```

AST · строки 192–223

```
195 Объявляет — TUniquePtr<FGetSourceDataDescriptorContext> LocalContext;
196 Если (!Context)
198   Вызывает LocalContext.Reset(new FGetSourceDataDescriptorContext)
199   Записывает в Context значение LocalContext.Get()
202 Объявляет — FSourceDataDescriptor* Found= Context->Cache.Find(this);
203 Если (Found)
205   Возвращает *Found
209 Объявляет — FSourceDataDescriptor Result;
211 Цикл — for( int32 TargetIndex=0; TargetIndex<MUTABLE_OP_MAX_INTERPOLATE_COUNT; ++TargetIndex)
213   Если (Targets[TargetIndex])
215     Объявляет — FSourceDataDescriptor TargetDesc = Targets[TargetIndex]->GetSourceDataDescriptor(Context);
216     Вызывает Result.CombineWith(TargetDesc)
220 Вызывает Context->Cache.Add(this,Result)
222 Возвращает Result
```

<a id="sym-530398"></a>

## UE::Mutable::Private::ASTOpImageInterpolate::ASTOpImageInterpolate

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageInterpolate.h, строка 25 · prototype

```
UE::Mutable::Private::ASTOpImageInterpolate::ASTOpImageInterpolate()
```

[Разбор связанной реализации](symbols-0531.md#sym-530387)

<a id="sym-530399"></a>

## UE::Mutable::Private::ASTOpImageInterpolate::ASTOpImageInterpolate

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageInterpolate.h, строка 26 · prototype

```
UE::Mutable::Private::ASTOpImageInterpolate::ASTOpImageInterpolate(const ASTOpImageInterpolate &)
```

Явное объявление · строки 26–26

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-530400"></a>

## UE::Mutable::Private::ASTOpImageInterpolate::~ASTOpImageInterpolate

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageInterpolate.h, строка 27 · prototype

```
UE::Mutable::Private::ASTOpImageInterpolate::~ASTOpImageInterpolate()
```

[Разбор связанной реализации](symbols-0531.md#sym-530388)

<a id="sym-530401"></a>

## UE::Mutable::Private::ASTOpImageInterpolate::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageInterpolate.h, строка 29 · function

```
EOpType UE::Mutable::Private::ASTOpImageInterpolate::GetOpType() const
```

AST · строки 29–29

```
29 Возвращает EOpType::IM_INTERPOLATE
```

<a id="sym-530402"></a>

## UE::Mutable::Private::ASTOpImageInterpolate::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageInterpolate.h, строка 30 · prototype

```
uint32 UE::Mutable::Private::ASTOpImageInterpolate::Hash() const
```

[Разбор связанной реализации](symbols-0531.md#sym-530390)

<a id="sym-530403"></a>

## UE::Mutable::Private::ASTOpImageInterpolate::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageInterpolate.h, строка 31 · prototype

```
bool UE::Mutable::Private::ASTOpImageInterpolate::IsEqual(const ASTOp &) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530389)

<a id="sym-530404"></a>

## UE::Mutable::Private::ASTOpImageInterpolate::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageInterpolate.h, строка 32 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpImageInterpolate::Clone(MapChildFuncRef) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530391)

<a id="sym-530405"></a>

## UE::Mutable::Private::ASTOpImageInterpolate::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageInterpolate.h, строка 33 · prototype

```
void UE::Mutable::Private::ASTOpImageInterpolate::ForEachChild(const TFunctionRef<void (ASTChild &)>)
```

[Разбор связанной реализации](symbols-0531.md#sym-530392)

<a id="sym-530406"></a>

## UE::Mutable::Private::ASTOpImageInterpolate::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageInterpolate.h, строка 34 · prototype

```
void UE::Mutable::Private::ASTOpImageInterpolate::Link(FProgram &,FLinkerOptions *)
```

[Разбор связанной реализации](symbols-0531.md#sym-530393)

<a id="sym-530407"></a>

## UE::Mutable::Private::ASTOpImageInterpolate::GetImageDesc

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageInterpolate.h, строка 35 · prototype

```
FImageDesc UE::Mutable::Private::ASTOpImageInterpolate::GetImageDesc(bool bReturnBestOption,FGetImageDescContext *) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530394)

<a id="sym-530408"></a>

## UE::Mutable::Private::ASTOpImageInterpolate::GetLayoutBlockSize

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageInterpolate.h, строка 36 · prototype

```
void UE::Mutable::Private::ASTOpImageInterpolate::GetLayoutBlockSize(int32 * OutBlockX,int32 * OutBlockY)
```

[Разбор связанной реализации](symbols-0531.md#sym-530395)

<a id="sym-530409"></a>

## UE::Mutable::Private::ASTOpImageInterpolate::GetImageSizeExpression

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageInterpolate.h, строка 37 · prototype

```
Ptr<ImageSizeExpression> UE::Mutable::Private::ASTOpImageInterpolate::GetImageSizeExpression() const
```

[Разбор связанной реализации](symbols-0531.md#sym-530396)

<a id="sym-530410"></a>

## UE::Mutable::Private::ASTOpImageInterpolate::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageInterpolate.h, строка 38 · prototype

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpImageInterpolate::GetSourceDataDescriptor(FGetSourceDataDescriptorContext *) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530397)

<a id="sym-530411"></a>

## UE::Mutable::Private::ASTOpImageInvert::ASTOpImageInvert

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageInvert.cpp, строка 27 · function

```
UE::Mutable::Private::ASTOpImageInvert::ASTOpImageInvert()
```

AST · строки 27–30

```
28 Инициализирует — : Base(this)
29 Пустое тело функции.
```

<a id="sym-530412"></a>

## UE::Mutable::Private::ASTOpImageInvert::~ASTOpImageInvert

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageInvert.cpp, строка 33 · function

```
UE::Mutable::Private::ASTOpImageInvert::~ASTOpImageInvert()
```

Передаёт управление ASTOp::RemoveChildren без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 33–37

```
36 Вызывает ASTOp::RemoveChildren()
```

<a id="sym-530413"></a>

## UE::Mutable::Private::ASTOpImageInvert::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageInvert.cpp, строка 40 · function

```
bool UE::Mutable::Private::ASTOpImageInvert::IsEqual(const ASTOp & InOther) const
```

AST · строки 40–48

```
42 Если (InOther.GetOpType()==GetOpType())
44   Объявляет — const ASTOpImageInvert* Other = static_cast<const ASTOpImageInvert*>(&InOther);
45   Возвращает Base == Other->Base
47 Возвращает false
```

<a id="sym-530414"></a>

## UE::Mutable::Private::ASTOpImageInvert::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageInvert.cpp, строка 51 · function

```
uint32 UE::Mutable::Private::ASTOpImageInvert::Hash() const
```

AST · строки 51–58

```
53 Объявляет — uint32 Result = GetTypeHash(GetOpType());
55 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Base))
57 Возвращает Result
```

<a id="sym-530415"></a>

## UE::Mutable::Private::ASTOpImageInvert::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageInvert.cpp, строка 61 · function

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpImageInvert::Clone(MapChildFuncRef MapChild) const
```

AST · строки 61–66

```
63 Объявляет — Ptr<ASTOpImageInvert> New = new ASTOpImageInvert();
64 Записывает в New->Base значение MapChild(Base.child())
65 Возвращает New
```

<a id="sym-530416"></a>

## UE::Mutable::Private::ASTOpImageInvert::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageInvert.cpp, строка 69 · function

```
void UE::Mutable::Private::ASTOpImageInvert::ForEachChild(const TFunctionRef<void (ASTChild &)> Func)
```

Передаёт управление Func с аргументами Base. Сам вызов записан как отдельная инструкция.

AST · строки 69–72

```
71 Вызывает Func(Base)
```

<a id="sym-530417"></a>

## UE::Mutable::Private::ASTOpImageInvert::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageInvert.cpp, строка 75 · function

```
void UE::Mutable::Private::ASTOpImageInvert::Link(FProgram & Program,FLinkerOptions *)
```

AST · строки 75–94

```
78 Если (!LinkedAddress)
80   Объявляет — FOperation::ImageInvertArgs Args;
81   Вызывает FMemory::Memzero(Args)
83   Если (Base)
85     Записывает в Args.Base значение Base->LinkedAddress
88   Операция — ++Program.NumOps
89   Записывает в LinkedAddress значение MakeProgramAddress(GetOpType(), Program.ByteCode.Num())
91   Вызывает AppendCode(Program.ByteCode, GetOpType())
92   Вызывает AppendCode(Program.ByteCode, Args)
```

<a id="sym-530418"></a>

## UE::Mutable::Private::ASTOpImageInvert::GetImageDesc

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageInvert.cpp, строка 97 · function

```
FImageDesc UE::Mutable::Private::ASTOpImageInvert::GetImageDesc(bool bReturnBestOption,FGetImageDescContext * Context) const
```

AST · строки 97–130

```
99 Объявляет — FImageDesc Result;
102 Объявляет — FGetImageDescContext LocalContext;
103 Если (!Context)
105   Записывает в Context значение &LocalContext
107 Иначе
110   Объявляет — FImageDesc* PtrValue = Context->m_results.Find(this);
111   Если (PtrValue)
113     Возвращает *PtrValue
118 Если (Base)
120   Записывает в Result значение Base->GetImageDesc(bReturnBestOption, Context)
124 Если (Context)
126   Вызывает Context->m_results.Add(this, Result)
129 Возвращает Result
```

<a id="sym-530419"></a>

## UE::Mutable::Private::ASTOpImageInvert::GetImageSizeExpression

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageInvert.cpp, строка 133 · function

```
Ptr<ImageSizeExpression> UE::Mutable::Private::ASTOpImageInvert::GetImageSizeExpression() const
```

AST · строки 133–141

```
135 Если (Base)
137   Возвращает Base->GetImageSizeExpression()
140 Возвращает new ImageSizeExpression
```

<a id="sym-530420"></a>

## UE::Mutable::Private::ASTOpImageInvert::IsImagePlainConstant

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageInvert.cpp, строка 144 · function

```
bool UE::Mutable::Private::ASTOpImageInvert::IsImagePlainConstant(FVector4f & OutColor) const
```

AST · строки 144–161

```
146 Объявляет — bool bResult = true;
147 Записывает в OutColor значение FVector4f(1.0f,1.0f,1.0f,1.0f)
149 Если (Base)
151   Записывает в bResult значение Base->IsImagePlainConstant(OutColor)
152   Если (bResult)
154     Записывает в OutColor[0] значение 1.0f - OutColor[0]
155     Записывает в OutColor[1] значение 1.0f - OutColor[1]
156     Записывает в OutColor[2] значение 1.0f - OutColor[2]
160 Возвращает bResult
```

<a id="sym-530421"></a>

## UE::Mutable::Private::ASTOpImageInvert::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageInvert.cpp, строка 164 · function

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpImageInvert::GetSourceDataDescriptor(FGetSourceDataDescriptorContext * Context) const
```

AST · строки 164–172

```
166 Если (Base)
168   Возвращает Base->GetSourceDataDescriptor(Context)
171 Возвращает {}
```

<a id="sym-530422"></a>

## UE::Mutable::Private::ASTOpImageInvert::ASTOpImageInvert

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageInvert.h, строка 25 · prototype

```
UE::Mutable::Private::ASTOpImageInvert::ASTOpImageInvert()
```

[Разбор связанной реализации](symbols-0531.md#sym-530411)

<a id="sym-530423"></a>

## UE::Mutable::Private::ASTOpImageInvert::ASTOpImageInvert

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageInvert.h, строка 26 · prototype

```
UE::Mutable::Private::ASTOpImageInvert::ASTOpImageInvert(const ASTOpImageInvert &)
```

Явное объявление · строки 26–26

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-530424"></a>

## UE::Mutable::Private::ASTOpImageInvert::~ASTOpImageInvert

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageInvert.h, строка 27 · prototype

```
UE::Mutable::Private::ASTOpImageInvert::~ASTOpImageInvert()
```

[Разбор связанной реализации](symbols-0531.md#sym-530412)

<a id="sym-530425"></a>

## UE::Mutable::Private::ASTOpImageInvert::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageInvert.h, строка 29 · function

```
EOpType UE::Mutable::Private::ASTOpImageInvert::GetOpType() const
```

AST · строки 29–29

```
29 Возвращает EOpType::IM_INVERT
```

<a id="sym-530426"></a>

## UE::Mutable::Private::ASTOpImageInvert::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageInvert.h, строка 30 · prototype

```
uint32 UE::Mutable::Private::ASTOpImageInvert::Hash() const
```

[Разбор связанной реализации](symbols-0531.md#sym-530414)

<a id="sym-530427"></a>

## UE::Mutable::Private::ASTOpImageInvert::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageInvert.h, строка 31 · prototype

```
bool UE::Mutable::Private::ASTOpImageInvert::IsEqual(const ASTOp &) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530413)

<a id="sym-530428"></a>

## UE::Mutable::Private::ASTOpImageInvert::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageInvert.h, строка 32 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpImageInvert::Clone(MapChildFuncRef) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530415)

<a id="sym-530429"></a>

## UE::Mutable::Private::ASTOpImageInvert::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageInvert.h, строка 33 · prototype

```
void UE::Mutable::Private::ASTOpImageInvert::ForEachChild(const TFunctionRef<void (ASTChild &)>)
```

[Разбор связанной реализации](symbols-0531.md#sym-530416)

<a id="sym-530430"></a>

## UE::Mutable::Private::ASTOpImageInvert::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageInvert.h, строка 34 · prototype

```
void UE::Mutable::Private::ASTOpImageInvert::Link(FProgram &,FLinkerOptions *)
```

[Разбор связанной реализации](symbols-0531.md#sym-530417)

<a id="sym-530431"></a>

## UE::Mutable::Private::ASTOpImageInvert::GetImageDesc

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageInvert.h, строка 35 · prototype

```
FImageDesc UE::Mutable::Private::ASTOpImageInvert::GetImageDesc(bool bReturnBestOption,FGetImageDescContext *) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530418)

<a id="sym-530432"></a>

## UE::Mutable::Private::ASTOpImageInvert::GetImageSizeExpression

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageInvert.h, строка 36 · prototype

```
Ptr<ImageSizeExpression> UE::Mutable::Private::ASTOpImageInvert::GetImageSizeExpression() const
```

[Разбор связанной реализации](symbols-0531.md#sym-530419)

<a id="sym-530433"></a>

## UE::Mutable::Private::ASTOpImageInvert::IsImagePlainConstant

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageInvert.h, строка 37 · prototype

```
bool UE::Mutable::Private::ASTOpImageInvert::IsImagePlainConstant(FVector4f & color) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530420)

<a id="sym-530434"></a>

## UE::Mutable::Private::ASTOpImageInvert::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageInvert.h, строка 38 · prototype

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpImageInvert::GetSourceDataDescriptor(FGetSourceDataDescriptorContext *) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530421)

<a id="sym-530435"></a>

## UE::Mutable::Private::ASTOpImageLayer::ASTOpImageLayer

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageLayer.cpp, строка 23 · function

```
UE::Mutable::Private::ASTOpImageLayer::ASTOpImageLayer()
```

AST · строки 23–28

```
24 Инициализирует — : base(this) , blend(this) , mask(this)
27 Пустое тело функции.
```

<a id="sym-530436"></a>

## UE::Mutable::Private::ASTOpImageLayer::~ASTOpImageLayer

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageLayer.cpp, строка 31 · function

```
UE::Mutable::Private::ASTOpImageLayer::~ASTOpImageLayer()
```

Передаёт управление ASTOp::RemoveChildren без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 31–35

```
34 Вызывает ASTOp::RemoveChildren()
```

<a id="sym-530437"></a>

## UE::Mutable::Private::ASTOpImageLayer::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageLayer.cpp, строка 38 · function

```
bool UE::Mutable::Private::ASTOpImageLayer::IsEqual(const ASTOp & InOtherUntyped) const
```

AST · строки 38–52

```
40 Если (InOtherUntyped.GetOpType() == GetOpType())
42   Объявляет — const ASTOpImageLayer* Other = static_cast<const ASTOpImageLayer*>(&InOtherUntyped);
43   Возвращает base == Other->base && blend == Other->blend && mask == Other->mask && blendType == Other->blendType && blendTypeAlpha == Other->blendTypeAlpha && BlendAlphaSourceChannel == Other->BlendAlphaSourceChannel && Flags == Other->Flags
51 Возвращает false
```

<a id="sym-530438"></a>

## UE::Mutable::Private::ASTOpImageLayer::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageLayer.cpp, строка 55 · function

```
uint32 UE::Mutable::Private::ASTOpImageLayer::Hash() const
```

AST · строки 55–64

```
57 Объявляет — uint32 Result = GetTypeHash(GetOpType());
59 Записывает в Result значение HashCombineFast(Result, GetTypeHash(base))
60 Записывает в Result значение HashCombineFast(Result, GetTypeHash(blend))
61 Записывает в Result значение HashCombineFast(Result, GetTypeHash(mask))
63 Возвращает Result
```

<a id="sym-530439"></a>

## UE::Mutable::Private::ASTOpImageLayer::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageLayer.cpp, строка 67 · function

```
UE::Mutable::Private::Ptr<ASTOp> UE::Mutable::Private::ASTOpImageLayer::Clone(MapChildFuncRef mapChild) const
```

AST · строки 67–78

```
69 Объявляет — Ptr<ASTOpImageLayer> n = new ASTOpImageLayer();
70 Записывает в n->base значение mapChild(base.child())
71 Записывает в n->blend значение mapChild(blend.child())
72 Записывает в n->mask значение mapChild(mask.child())
73 Записывает в n->blendType значение blendType
74 Записывает в n->blendTypeAlpha значение blendTypeAlpha
75 Записывает в n->BlendAlphaSourceChannel значение BlendAlphaSourceChannel
76 Записывает в n->Flags значение Flags
77 Возвращает n
```

<a id="sym-530440"></a>

## UE::Mutable::Private::ASTOpImageLayer::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageLayer.cpp, строка 81 · function

```
void UE::Mutable::Private::ASTOpImageLayer::ForEachChild(const TFunctionRef<void (ASTChild &)> f)
```

AST · строки 81–86

```
83 Вызывает f(base)
84 Вызывает f(blend)
85 Вызывает f(mask)
```

<a id="sym-530441"></a>

## UE::Mutable::Private::ASTOpImageLayer::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageLayer.cpp, строка 89 · function

```
void UE::Mutable::Private::ASTOpImageLayer::Link(FProgram & Program,FLinkerOptions *)
```

AST · строки 89–123

```
92 Если (!LinkedAddress)
94   Объявляет — FOperation::ImageLayerArgs Args;
95   Вызывает FMemory::Memzero(Args)
97   Записывает в Args.blendType значение (uint8)blendType
98   Записывает в Args.blendTypeAlpha значение (uint8)blendTypeAlpha
99   Записывает в Args.BlendAlphaSourceChannel значение BlendAlphaSourceChannel
100   Записывает в Args.flags значение Flags
102   Если (base)
104     Записывает в Args.base значение base->LinkedAddress
107   Если (blend)
109     Записывает в Args.blended значение blend->LinkedAddress
112   Если (mask)
114     Записывает в Args.mask значение mask->LinkedAddress
117   Операция — ++Program.NumOps
118   Записывает в LinkedAddress значение MakeProgramAddress(GetOpType(), Program.ByteCode.Num())
120   Вызывает AppendCode(Program.ByteCode, GetOpType())
121   Вызывает AppendCode(Program.ByteCode, Args)
```

<a id="sym-530442"></a>

## UE::Mutable::Private::ASTOpImageLayer::GetImageDesc

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageLayer.cpp, строка 126 · function

```
FImageDesc UE::Mutable::Private::ASTOpImageLayer::GetImageDesc(bool returnBestOption,FGetImageDescContext * context) const
```

AST · строки 126–160

```
128 Объявляет — FImageDesc res;
131 Объявляет — FGetImageDescContext localContext;
132 Если (!context)
134   Записывает в context значение &localContext
136 Иначе
139   Объявляет — FImageDesc* PtrValue = context->m_results.Find(this);
140   Если (PtrValue)
142     Возвращает *PtrValue
147 Если (base)
149   Записывает в res значение base->GetImageDesc(returnBestOption, context)
154 Если (context)
156   Вызывает context->m_results.Add(this, res)
159 Возвращает res
```

<a id="sym-530443"></a>

## UE::Mutable::Private::ASTOpImageLayer::GetLayoutBlockSize

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageLayer.cpp, строка 163 · function

```
void UE::Mutable::Private::ASTOpImageLayer::GetLayoutBlockSize(int * pBlockX,int * pBlockY)
```

AST · строки 163–169

```
165 Если (base)
167   Вызывает base->GetLayoutBlockSize(pBlockX, pBlockY)
```

<a id="sym-530444"></a>

## UE::Mutable::Private::ASTOpImageLayer::GetImageSizeExpression

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageLayer.cpp, строка 172 · function

```
UE::Mutable::Private::Ptr<ImageSizeExpression> UE::Mutable::Private::ASTOpImageLayer::GetImageSizeExpression() const
```

AST · строки 172–180

```
174 Если (base)
176   Возвращает base->GetImageSizeExpression()
179 Возвращает nullptr
```

<a id="sym-530445"></a>

## UE::Mutable::Private::ASTOpImageLayer::OptimiseSemantic

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageLayer.cpp, строка 183 · function

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpImageLayer::OptimiseSemantic(const FModelOptimizationOptions & options,int32 Pass) const
```

AST · строки 183–535

```
185 Объявляет — Ptr<ASTOp> at;
187 Объявляет — Ptr<ASTOp> baseAt = base.child();
188 Объявляет — Ptr<ASTOp> blendAt = blend.child();
189 Объявляет — Ptr<ASTOp> maskAt = mask.child();
191 Если (!baseAt)
193   Возвращает at
197 Если (!at && blendAt && blendAt->GetOpType() == EOpType::IM_PLAINCOLOR)
200   Если (Flags == 0)
202     Объявляет — const ASTOpImagePlainColor* BlendPlainColor = static_cast<const ASTOpImagePlainColor*>(blendAt.get());
204     Объявляет — Ptr<ASTOpImageLayerColor> NewLayerColor = new ASTOpImageLayerColor;
205     Записывает в NewLayerColor->base значение baseAt
206     Записывает в NewLayerColor->mask значение maskAt
207     Записывает в NewLayerColor->blendType значение blendType
208     Записывает в NewLayerColor->blendTypeAlpha значение blendTypeAlpha
209     Записывает в NewLayerColor->BlendAlphaSourceChannel значение BlendAlphaSourceChannel
210     Записывает в NewLayerColor->color значение BlendPlainColor->Color.child()
211     Записывает в at значение NewLayerColor
216 Если (!at && maskAt)
218   Объявляет — FVector4f color;
219   Если (maskAt->IsImagePlainConstant(color))
222     Если (FMath::IsNearlyZero(color[0]))
225       Записывает в at значение base.child()
227     Иначе
227       Если (FMath::IsNearlyEqual(color[0], 1, UE_SMALL_NUMBER))
230         Объявляет — Ptr<ASTOpImageLayer> NewOp = UE::Mutable::Private::Clone<ASTOpImageLayer>(this);
231         Записывает в NewOp->mask значение nullptr
232         Записывает в at значение NewOp
240 Если (!at && maskAt && blendAt && Flags==0 )
246   Объявляет — Ptr<ASTOp> CurrentMask = maskAt;
247   Объявляет — Ptr<ASTOp> CurrentBlend = blendAt;
249   Объявляет — bool bMatchingAlphaExpression = true;
250   Цикл с условием — while (bMatchingAlphaExpression)
252     Записывает в bMatchingAlphaExpression значение false
255     Объявляет — bool bUpdated = true;
256     Цикл с условием — while (bUpdated)
258       Записывает в bUpdated значение false
259       Если (!CurrentBlend)
261         Выходит из ближайшего цикла или switch — break;
264       Выбор ветви — switch (CurrentBlend->GetOpType())
266         Ветка EOpType::IM_LAYERCOLOR
268           Объявляет — const ASTOpImageLayerColor* BlendLayer = static_cast<const ASTOpImageLayerColor*>(CurrentBlend.get());
269           Если (BlendLayer->blendTypeAlpha == EBlendType::BT_NONE)
271             Записывает в CurrentBlend значение BlendLayer->base.child()
272             Записывает в bUpdated значение true
274           Выходит из ближайшего цикла или switch — break;
277         Ветка EOpType::IM_LAYER
279           Объявляет — const ASTOpImageLayer* BlendLayer = static_cast<const ASTOpImageLayer*>(CurrentBlend.get());
280           Если (BlendLayer->blendTypeAlpha == EBlendType::BT_NONE)
282             Записывает в CurrentBlend значение BlendLayer->base.child()
283             Записывает в bUpdated значение true
285           Выходит из ближайшего цикла или switch — break;
288         Ветка default
289           Выходит из ближайшего цикла или switch — break;
294     Если (CurrentMask->GetOpType() != CurrentBlend->GetOpType())
296       Выходит из ближайшего цикла или switch — break;
299     Выбор ветви — switch (CurrentMask->GetOpType())
302       Ветка EOpType::IM_DISPLACE
304         Объявляет — const ASTOpImageDisplace* MaskDisplace = static_cast<const ASTOpImageDisplace*>(CurrentMask.get());
305         Объявляет — const ASTOpImageDisplace* BlendDisplace = static_cast<const ASTOpImageDisplace*>(CurrentBlend.get());
306         Если (MaskDisplace && BlendDisplace && MaskDisplace->DisplacementMap.child() == BlendDisplace->DisplacementMap.child())
312           Записывает в CurrentMask значение MaskDisplace->Source.child()
313           Записывает в CurrentBlend значение BlendDisplace->Source.child()
314           Записывает в bMatchingAlphaExpression значение true
316         Выходит из ближайшего цикла или switch — break;
319       Ветка EOpType::IM_RASTERMESH
321         Объявляет — const ASTOpImageRasterMesh* MaskRaster = static_cast<const ASTOpImageRasterMesh*>(CurrentMask.get());
322         Объявляет — const ASTOpImageRasterMesh* BlendRaster = static_cast<const ASTOpImageRasterMesh*>(CurrentBlend.get());
323         Если (MaskRaster && BlendRaster && MaskRaster->mesh.child() == BlendRaster->mesh.child() && MaskRaster->projector.child() == BlendRaster->projector.child() && MaskRaster->mask.child() == BlendRaster->mask.child() && MaskRaster->angleFadeProperties.child() == BlendRaster->angleFadeProperties.child() && MaskRaster->BlockId == BlendRaster->BlockId && MaskRaster->LayoutIndex == BlendRaster->LayoutIndex )
338           Записывает в CurrentMask значение MaskRaster->image.child()
339           Записывает в CurrentBlend значение BlendRaster->image.child()
340           Записывает в bMatchingAlphaExpression значение true
342         Выходит из ближайшего цикла или switch — break;
345       Ветка EOpType::IM_RESIZE
347         Объявляет — const ASTOpImageResize* MaskResize = static_cast<const ASTOpImageResize*>(CurrentMask.get());
348         Объявляет — const ASTOpImageResize* BlendResize = static_cast<const ASTOpImageResize*>(CurrentBlend.get());
349         Если (MaskResize && BlendResize && MaskResize->Size[0] == BlendResize->Size[0] && MaskResize->Size[1] == BlendResize->Size[1])
355           Записывает в CurrentMask значение MaskResize->Source.child()
356           Записывает в CurrentBlend значение BlendResize->Source.child()
357           Записывает в bMatchingAlphaExpression значение true
359         Выходит из ближайшего цикла или switch — break;
362       Ветка default
364         Выходит из ближайшего цикла или switch — break;
368   Если (CurrentMask && CurrentMask->GetOpType() == EOpType::IM_SWIZZLE)
371     Объявляет — const ASTOpImageSwizzle* MaskSwizzle = static_cast<const ASTOpImageSwizzle*>(CurrentMask.get());
372     Если (MaskSwizzle->SourceChannels[0] == 3 && !MaskSwizzle->SourceChannels[1] && !MaskSwizzle->SourceChannels[2] && !MaskSwizzle->SourceChannels[3] && MaskSwizzle->Sources[0].child() == CurrentBlend )
384       Объявляет — Ptr<ASTOpImageLayer> NewLayer = UE::Mutable::Private::Clone<ASTOpImageLayer>(this);
385       Записывает в NewLayer->mask значение nullptr
386       Обновляет NewLayer->Flags операцией |= с FOperation::ImageLayerArgs::F_USE_MASK_FROM_BLENDED
387       Записывает в at значение NewLayer
393 Если (!at)
396   Если (baseAt->GetOpType() == EOpType::IM_SWIZZLE)
398     Объявляет — const ASTOpImageSwizzle* TypedBase = static_cast<const ASTOpImageSwizzle*>(baseAt.get());
399     Объявляет — bool bAreAllAlpha = true;
400     Цикл — for (int32 c=0; c<MUTABLE_OP_MAX_SWIZZLE_CHANNELS; ++c)
402       Если (TypedBase->Sources[c] && TypedBase->SourceChannels[c] != 3)
404         Записывает в bAreAllAlpha значение false
405         Выходит из ближайшего цикла или switch — break;
409     Если (bAreAllAlpha)
416   Если (!at && maskAt && maskAt->GetOpType() == EOpType::IM_SWIZZLE)
418     Объявляет — const ASTOpImageSwizzle* TypedBase = static_cast<const ASTOpImageSwizzle*>(maskAt.get());
419     Объявляет — bool bAreAllAlpha = true;
420     Цикл — for (int32 c = 0; c < MUTABLE_OP_MAX_SWIZZLE_CHANNELS; ++c)
422       Если (TypedBase->Sources[c] && TypedBase->SourceChannels[c] != 3)
424         Записывает в bAreAllAlpha значение false
425         Выходит из ближайшего цикла или switch — break;
429     Если (bAreAllAlpha)
436   Если (Pass>0 && !at && blendAt && blendAt->GetOpType() == EOpType::IM_SWIZZLE && Flags==0)
438     Объявляет — const ASTOpImageSwizzle* TypedBlend = static_cast<const ASTOpImageSwizzle*>(blendAt.get());
439     Если (TypedBlend->Format==EImageFormat::L_UByte && TypedBlend->SourceChannels[0]==3)
443       Объявляет — const FImageDesc SourceImageDesc = TypedBlend->Sources[0]->GetImageDesc(true);
444       Если (ensure(SourceImageDesc.m_format == EImageFormat::RGBA_UByte))
446         Объявляет — Ptr<ASTOpImageLayer> nop = UE::Mutable::Private::Clone<ASTOpImageLayer>(this);
447         Записывает в nop->Flags значение Flags | FOperation::ImageLayerArgs::FLAGS::F_BLENDED_RGB_FROM_ALPHA
448         Записывает в nop->blend значение TypedBlend->Sources[0].child()
449         Записывает в at значение nop
456 Если (!at && maskAt)
458   Объявляет — FImageRect sourceMaskUsage;
459   Объявляет — FImageDesc maskDesc;
461   Объявляет — bool validUsageRect = false;
465   Записывает в validUsageRect значение maskAt->GetNonBlackRect(sourceMaskUsage)
466   Если (validUsageRect)
468     Вызывает check(sourceMaskUsage.size[0] > 0)
469     Вызывает check(sourceMaskUsage.size[1] > 0)
471     Объявляет — FGetImageDescContext context;
472     Записывает в maskDesc значение maskAt->GetImageDesc(false, &context)
476   Если (validUsageRect)
480     Объявляет — constexpr int blockSize = 4 * 4;
482     Объявляет — FImageRect maskUsage;
483     Записывает в maskUsage.min[0] значение (sourceMaskUsage.min[0] / blockSize) * blockSize
484     Записывает в maskUsage.min[1] значение (sourceMaskUsage.min[1] / blockSize) * blockSize
485     Объявляет — FImageSize minOffset = sourceMaskUsage.min - maskUsage.min;
486     Записывает в maskUsage.size[0] значение ((sourceMaskUsage.size[0] + minOffset[0] + blockSize - 1) / blockSize) * blockSize
487     Записывает в maskUsage.size[1] значение ((sourceMaskUsage.size[1] + minOffset[1] + blockSize - 1) / blockSize) * blockSize
490     Объявляет — float ratio = float(maskUsage.size[0] * maskUsage.size[1]) / float(maskDesc.m_size[0] * maskDesc.m_size[1]);
492     Объявляет — float acceptableCropRatio = options.AcceptableCropRatio;
493     Если (ratio < acceptableCropRatio)
495       Вызывает check(maskUsage.size[0] > 0)
496       Вызывает check(maskUsage.size[1] > 0)
498       Объявляет — Ptr<ASTOpImageCrop> cropMask = new ASTOpImageCrop();
499       Записывает в cropMask->Source значение mask.child()
500       Записывает в cropMask->Min[0] значение maskUsage.min[0]
501       Записывает в cropMask->Min[1] значение maskUsage.min[1]
502       Записывает в cropMask->Size[0] значение maskUsage.size[0]
503       Записывает в cropMask->Size[1] значение maskUsage.size[1]
505       Объявляет — Ptr<ASTOpImageCrop> cropBlended = new ASTOpImageCrop();
506       Записывает в cropBlended->Source значение blend.child()
507       Записывает в cropBlended->Min[0] значение maskUsage.min[0]
508       Записывает в cropBlended->Min[1] значение maskUsage.min[1]
509       Записывает в cropBlended->Size[0] значение maskUsage.size[0]
510       Записывает в cropBlended->Size[1] значение maskUsage.size[1]
512       Объявляет — Ptr<ASTOpImageCrop> cropBase = new ASTOpImageCrop();
513       Записывает в cropBase->Source значение base.child()
514       Записывает в cropBase->Min[0] значение maskUsage.min[0]
515       Записывает в cropBase->Min[1] значение maskUsage.min[1]
516       Записывает в cropBase->Size[0] значение maskUsage.size[0]
517       Записывает в cropBase->Size[1] значение maskUsage.size[1]
519       Объявляет — Ptr<ASTOpImageLayer> newLayer = UE::Mutable::Private::Clone<ASTOpImageLayer>(this);
520       Записывает в newLayer->base значение cropBase
521       Записывает в newLayer->blend значение cropBlended
522       Записывает в newLayer->mask значение cropMask
524       Объявляет — Ptr<ASTOpImagePatch> patch = new ASTOpImagePatch();
525       Записывает в patch->base значение baseAt
526       Записывает в patch->patch значение newLayer
527       Записывает в patch->location[0] значение maskUsage.min[0]
528       Записывает в patch->location[1] значение maskUsage.min[1]
529       Записывает в at значение patch
534 Возвращает at
```

<a id="sym-530446"></a>

## UE::Mutable::Private::ASTOpImageLayer::OptimiseSink

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageLayer.cpp, строка 538 · function

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpImageLayer::OptimiseSink(const FModelOptimizationOptions & options,FOptimizeSinkContext & context) const
```

AST · строки 538–689

```
540 Объявляет — Ptr<ASTOp> at;
544 Объявляет — Ptr<ASTOp> baseAt = base.child();
545 Объявляет — Ptr<ASTOp> blendAt = blend.child();
546 Объявляет — Ptr<ASTOp> maskAt = mask.child();
548 Если (!baseAt)
550   Возвращает at
554 Если (!at && blendAt)
556   Объявляет — EOpType BlendType = blendAt->GetOpType();
557   Выбор ветви — switch (BlendType)
561     Ветка EOpType::IM_SWITCH
563       Объявляет — const ASTOpSwitch* BlendSwitch = static_cast<const ASTOpSwitch*>(blendAt.get());
566       Объявляет — bool bWorthSinking = false;
567       Цикл — for (int32 v = 0; v < BlendSwitch->Cases.Num(); ++v)
569         Если (BlendSwitch->Cases[v].Branch)
572           Если (BlendSwitch->Cases[v].Branch->GetOpType() == EOpType::IM_PLAINCOLOR)
574             Записывает в bWorthSinking значение true
575             Выходит из ближайшего цикла или switch — break;
580       Если (bWorthSinking)
582         Объявляет — bool bMaskIsCompatibleSwitch = false;
583         Объявляет — const ASTOpSwitch* MaskSwitch = nullptr;
584         Если (maskAt && maskAt->GetOpType()== EOpType::IM_SWITCH)
586           Записывает в MaskSwitch значение static_cast<const ASTOpSwitch*>(maskAt.get())
587           Записывает в bMaskIsCompatibleSwitch значение MaskSwitch->IsCompatibleWith(BlendSwitch)
590         Объявляет — Ptr<ASTOpSwitch> NewSwitch = UE::Mutable::Private::Clone<ASTOpSwitch>(BlendSwitch);
592         Если (NewSwitch->Default)
594           Объявляет — Ptr<ASTOpImageLayer> defOp = UE::Mutable::Private::Clone<ASTOpImageLayer>(this);
595           Записывает в defOp->blend значение BlendSwitch->Default.child()
596           Если (bMaskIsCompatibleSwitch)
598             Записывает в defOp->mask значение MaskSwitch->Default.child()
600           Записывает в NewSwitch->Default значение defOp
603         Цикл — for (int32 v = 0; v < NewSwitch->Cases.Num(); ++v)
605           Если (NewSwitch->Cases[v].Branch)
607             Объявляет — Ptr<ASTOpImageLayer> BranchOp = UE::Mutable::Private::Clone<ASTOpImageLayer>(this);
608             Записывает в BranchOp->blend значение BlendSwitch->Cases[v].Branch.child()
609             Если (bMaskIsCompatibleSwitch)
611               Записывает в BranchOp->mask значение MaskSwitch->Cases[v].Branch.child()
613             Записывает в NewSwitch->Cases[v].Branch значение BranchOp
617         Записывает в at значение NewSwitch
620       Выходит из ближайшего цикла или switch — break;
623     Ветка default
624       Выходит из ближайшего цикла или switch — break;
630 Если (!at && maskAt)
632   Объявляет — EOpType MaskType = maskAt->GetOpType();
633   Выбор ветви — switch (MaskType)
636     Ветка EOpType::IM_SWITCH
638       Объявляет — const ASTOpSwitch* MaskSwitch = static_cast<const ASTOpSwitch*>(maskAt.get());
641       Объявляет — bool bWorthSinking = false;
642       Цикл — for (int32 v = 0; v < MaskSwitch->Cases.Num(); ++v)
644         Если (MaskSwitch->Cases[v].Branch)
647           Если (MaskSwitch->Cases[v].Branch->GetOpType() == EOpType::IM_PLAINCOLOR)
649             Записывает в bWorthSinking значение true
650             Выходит из ближайшего цикла или switch — break;
655       Если (bWorthSinking)
657         Объявляет — Ptr<ASTOpSwitch> NewSwitch = UE::Mutable::Private::Clone<ASTOpSwitch>(MaskSwitch);
659         Если (NewSwitch->Default)
661           Объявляет — Ptr<ASTOpImageLayer> defOp = UE::Mutable::Private::Clone<ASTOpImageLayer>(this);
662           Записывает в defOp->mask значение MaskSwitch->Default.child()
663           Записывает в NewSwitch->Default значение defOp
666         Цикл — for (int32 v = 0; v < NewSwitch->Cases.Num(); ++v)
668           Если (NewSwitch->Cases[v].Branch)
670             Объявляет — Ptr<ASTOpImageLayer> BranchOp = UE::Mutable::Private::Clone<ASTOpImageLayer>(this);
671             Записывает в BranchOp->mask значение MaskSwitch->Cases[v].Branch.child()
672             Записывает в NewSwitch->Cases[v].Branch значение BranchOp
676         Записывает в at значение NewSwitch
679       Выходит из ближайшего цикла или switch — break;
682     Ветка default
683       Выходит из ближайшего цикла или switch — break;
688 Возвращает at
```

<a id="sym-530447"></a>

## UE::Mutable::Private::ASTOpImageLayer::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageLayer.cpp, строка 692 · function

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpImageLayer::GetSourceDataDescriptor(FGetSourceDataDescriptorContext * Context) const
```

AST · строки 692–732

```
695 Объявляет — TUniquePtr<FGetSourceDataDescriptorContext> LocalContext;
696 Если (!Context)
698   Вызывает LocalContext.Reset(new FGetSourceDataDescriptorContext)
699   Записывает в Context значение LocalContext.Get()
702 Объявляет — FSourceDataDescriptor* Found = Context->Cache.Find(this);
703 Если (Found)
705   Возвращает *Found
709 Объявляет — FSourceDataDescriptor Result;
711 Если (base)
713   Объявляет — FSourceDataDescriptor SourceDesc = base->GetSourceDataDescriptor(Context);
714   Вызывает Result.CombineWith(SourceDesc)
717 Если (blend)
719   Объявляет — FSourceDataDescriptor SourceDesc = blend->GetSourceDataDescriptor(Context);
720   Вызывает Result.CombineWith(SourceDesc)
723 Если (mask)
725   Объявляет — FSourceDataDescriptor SourceDesc = mask->GetSourceDataDescriptor(Context);
726   Вызывает Result.CombineWith(SourceDesc)
729 Вызывает Context->Cache.Add(this, Result)
731 Возвращает Result
```

<a id="sym-530448"></a>

## UE::Mutable::Private::ASTOpImageLayer::ASTOpImageLayer

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageLayer.h, строка 42 · prototype

```
UE::Mutable::Private::ASTOpImageLayer::ASTOpImageLayer()
```

[Разбор связанной реализации](symbols-0531.md#sym-530435)

<a id="sym-530449"></a>

## UE::Mutable::Private::ASTOpImageLayer::ASTOpImageLayer

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageLayer.h, строка 43 · prototype

```
UE::Mutable::Private::ASTOpImageLayer::ASTOpImageLayer(const ASTOpImageLayer &)
```

Явное объявление · строки 43–43

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-530450"></a>

## UE::Mutable::Private::ASTOpImageLayer::~ASTOpImageLayer

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageLayer.h, строка 44 · prototype

```
UE::Mutable::Private::ASTOpImageLayer::~ASTOpImageLayer()
```

[Разбор связанной реализации](symbols-0531.md#sym-530436)

<a id="sym-530451"></a>

## UE::Mutable::Private::ASTOpImageLayer::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageLayer.h, строка 46 · function

```
EOpType UE::Mutable::Private::ASTOpImageLayer::GetOpType() const
```

AST · строки 46–46

```
46 Возвращает EOpType::IM_LAYER
```

<a id="sym-530452"></a>

## UE::Mutable::Private::ASTOpImageLayer::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageLayer.h, строка 47 · prototype

```
uint32 UE::Mutable::Private::ASTOpImageLayer::Hash() const
```

[Разбор связанной реализации](symbols-0531.md#sym-530438)

<a id="sym-530453"></a>

## UE::Mutable::Private::ASTOpImageLayer::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageLayer.h, строка 48 · prototype

```
bool UE::Mutable::Private::ASTOpImageLayer::IsEqual(const ASTOp & otherUntyped) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530437)

<a id="sym-530454"></a>

## UE::Mutable::Private::ASTOpImageLayer::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageLayer.h, строка 49 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpImageLayer::Clone(MapChildFuncRef mapChild) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530439)

<a id="sym-530455"></a>

## UE::Mutable::Private::ASTOpImageLayer::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageLayer.h, строка 50 · prototype

```
void UE::Mutable::Private::ASTOpImageLayer::ForEachChild(const TFunctionRef<void (ASTChild &)>)
```

[Разбор связанной реализации](symbols-0531.md#sym-530440)

<a id="sym-530456"></a>

## UE::Mutable::Private::ASTOpImageLayer::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageLayer.h, строка 51 · prototype

```
void UE::Mutable::Private::ASTOpImageLayer::Link(FProgram & program,FLinkerOptions *)
```

[Разбор связанной реализации](symbols-0531.md#sym-530441)

<a id="sym-530457"></a>

## UE::Mutable::Private::ASTOpImageLayer::GetImageDesc

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageLayer.h, строка 52 · prototype

```
FImageDesc UE::Mutable::Private::ASTOpImageLayer::GetImageDesc(bool returnBestOption,FGetImageDescContext *) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530442)

<a id="sym-530458"></a>

## UE::Mutable::Private::ASTOpImageLayer::GetLayoutBlockSize

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageLayer.h, строка 53 · prototype

```
void UE::Mutable::Private::ASTOpImageLayer::GetLayoutBlockSize(int * pBlockX,int * pBlockY)
```

[Разбор связанной реализации](symbols-0531.md#sym-530443)

<a id="sym-530459"></a>

## UE::Mutable::Private::ASTOpImageLayer::GetImageSizeExpression

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageLayer.h, строка 54 · prototype

```
Ptr<ImageSizeExpression> UE::Mutable::Private::ASTOpImageLayer::GetImageSizeExpression() const
```

[Разбор связанной реализации](symbols-0531.md#sym-530444)

<a id="sym-530460"></a>

## UE::Mutable::Private::ASTOpImageLayer::OptimiseSemantic

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageLayer.h, строка 55 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpImageLayer::OptimiseSemantic(const FModelOptimizationOptions &,int32 Pass) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530445)

<a id="sym-530461"></a>

## UE::Mutable::Private::ASTOpImageLayer::OptimiseSink

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageLayer.h, строка 56 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpImageLayer::OptimiseSink(const FModelOptimizationOptions &,FOptimizeSinkContext &) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530446)

<a id="sym-530462"></a>

## UE::Mutable::Private::ASTOpImageLayer::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageLayer.h, строка 57 · prototype

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpImageLayer::GetSourceDataDescriptor(FGetSourceDataDescriptorContext *) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530447)

<a id="sym-530463"></a>

## UE::Mutable::Private::ASTOpImageLayerColor::ASTOpImageLayerColor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageLayerColor.cpp, строка 20 · function

```
UE::Mutable::Private::ASTOpImageLayerColor::ASTOpImageLayerColor()
```

AST · строки 20–25

```
21 Инициализирует — : base(this) , color(this) , mask(this)
24 Пустое тело функции.
```

<a id="sym-530464"></a>

## UE::Mutable::Private::ASTOpImageLayerColor::~ASTOpImageLayerColor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageLayerColor.cpp, строка 29 · function

```
UE::Mutable::Private::ASTOpImageLayerColor::~ASTOpImageLayerColor()
```

Передаёт управление ASTOp::RemoveChildren без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 29–33

```
32 Вызывает ASTOp::RemoveChildren()
```

<a id="sym-530465"></a>

## UE::Mutable::Private::ASTOpImageLayerColor::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageLayerColor.cpp, строка 37 · function

```
bool UE::Mutable::Private::ASTOpImageLayerColor::IsEqual(const ASTOp & InOtherUntyped) const
```

AST · строки 37–51

```
39 Если (InOtherUntyped.GetOpType()==GetOpType())
41   Объявляет — const ASTOpImageLayerColor* Other = static_cast<const ASTOpImageLayerColor*>(&InOtherUntyped);
42   Возвращает base == Other->base && color == Other->color && mask == Other->mask && blendType == Other->blendType && blendTypeAlpha == Other->blendTypeAlpha && BlendAlphaSourceChannel == Other->BlendAlphaSourceChannel && Flags == Other->Flags
50 Возвращает false
```

<a id="sym-530466"></a>

## UE::Mutable::Private::ASTOpImageLayerColor::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageLayerColor.cpp, строка 55 · function

```
uint32 UE::Mutable::Private::ASTOpImageLayerColor::Hash() const
```

AST · строки 55–64

```
57 Объявляет — uint32 Result = GetTypeHash(GetOpType());
59 Записывает в Result значение HashCombineFast(Result, GetTypeHash(base))
60 Записывает в Result значение HashCombineFast(Result, GetTypeHash(color))
61 Записывает в Result значение HashCombineFast(Result, GetTypeHash(mask))
63 Возвращает Result
```

<a id="sym-530467"></a>

## UE::Mutable::Private::ASTOpImageLayerColor::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageLayerColor.cpp, строка 68 · function

```
UE::Mutable::Private::Ptr<ASTOp> UE::Mutable::Private::ASTOpImageLayerColor::Clone(MapChildFuncRef mapChild) const
```

AST · строки 68–79

```
70 Объявляет — Ptr<ASTOpImageLayerColor> n = new ASTOpImageLayerColor();
71 Записывает в n->base значение mapChild(base.child())
72 Записывает в n->color значение mapChild(color.child())
73 Записывает в n->mask значение mapChild(mask.child())
74 Записывает в n->blendType значение blendType
75 Записывает в n->blendTypeAlpha значение blendTypeAlpha
76 Записывает в n->BlendAlphaSourceChannel значение BlendAlphaSourceChannel
77 Записывает в n->Flags значение Flags
78 Возвращает n
```

<a id="sym-530468"></a>

## UE::Mutable::Private::ASTOpImageLayerColor::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageLayerColor.cpp, строка 83 · function

```
void UE::Mutable::Private::ASTOpImageLayerColor::ForEachChild(const TFunctionRef<void (ASTChild &)> f)
```

AST · строки 83–88

```
85 Вызывает f(base)
86 Вызывает f(color)
87 Вызывает f(mask)
```

<a id="sym-530469"></a>

## UE::Mutable::Private::ASTOpImageLayerColor::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageLayerColor.cpp, строка 91 · function

```
void UE::Mutable::Private::ASTOpImageLayerColor::Link(FProgram & Program,FLinkerOptions *)
```

AST · строки 91–126

```
94 Если (!LinkedAddress)
96   Объявляет — FOperation::ImageLayerColorArgs Args;
97   Вызывает FMemory::Memzero(Args)
99   Записывает в Args.blendType значение (uint8)blendType
100   Записывает в Args.blendTypeAlpha значение (uint8)blendTypeAlpha
101   Записывает в Args.BlendAlphaSourceChannel значение BlendAlphaSourceChannel
102   Записывает в Args.flags значение Flags
104   Вызывает check(base)
105   Если (base)
107     Записывает в Args.base значение base->LinkedAddress
110   Если (color)
112     Записывает в Args.color значение color->LinkedAddress
115   Если (mask)
117     Записывает в Args.mask значение mask->LinkedAddress
120   Операция — ++Program.NumOps
121   Записывает в LinkedAddress значение MakeProgramAddress(GetOpType(), Program.ByteCode.Num())
123   Вызывает AppendCode(Program.ByteCode, GetOpType())
124   Вызывает AppendCode(Program.ByteCode, Args)
```

<a id="sym-530470"></a>

## UE::Mutable::Private::ASTOpImageLayerColor::GetImageDesc

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageLayerColor.cpp, строка 130 · function

```
FImageDesc UE::Mutable::Private::ASTOpImageLayerColor::GetImageDesc(bool returnBestOption,FGetImageDescContext * context) const
```

AST · строки 130–164

```
132 Объявляет — FImageDesc res;
135 Объявляет — FGetImageDescContext localContext;
136 Если (!context)
138   Записывает в context значение &localContext
140 Иначе
143   Объявляет — FImageDesc* PtrValue = context->m_results.Find(this);
144   Если (PtrValue)
146     Возвращает *PtrValue
151 Если (base)
153   Записывает в res значение base->GetImageDesc(returnBestOption, context)
158 Если (context)
160   Вызывает context->m_results.Add(this, res)
163 Возвращает res
```

<a id="sym-530471"></a>

## UE::Mutable::Private::ASTOpImageLayerColor::GetLayoutBlockSize

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageLayerColor.cpp, строка 168 · function

```
void UE::Mutable::Private::ASTOpImageLayerColor::GetLayoutBlockSize(int * pBlockX,int * pBlockY)
```

AST · строки 168–174

```
170 Если (base)
172   Вызывает base->GetLayoutBlockSize(pBlockX, pBlockY)
```

<a id="sym-530472"></a>

## UE::Mutable::Private::ASTOpImageLayerColor::GetImageSizeExpression

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageLayerColor.cpp, строка 178 · function

```
UE::Mutable::Private::Ptr<ImageSizeExpression> UE::Mutable::Private::ASTOpImageLayerColor::GetImageSizeExpression() const
```

AST · строки 178–186

```
180 Если (base)
182   Возвращает base->GetImageSizeExpression()
185 Возвращает nullptr
```

<a id="sym-530473"></a>

## UE::Mutable::Private::ASTOpImageLayerColor::OptimiseSemantic

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageLayerColor.cpp, строка 190 · function

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpImageLayerColor::OptimiseSemantic(const FModelOptimizationOptions & options,int32 Pass) const
```

AST · строки 190–331

```
192 Объявляет — Ptr<ASTOp> at;
195 Если (mask.child() && !(Flags & FOperation::ImageLayerArgs::F_USE_MASK_FROM_BLENDED) )
197   Объявляет — FVector4f Color;
198   Если (mask.child()->IsImagePlainConstant(Color))
201     Если (FMath::IsNearlyZero(Color[0]))
204       Записывает в at значение base.child()
206     Иначе
206       Если (FMath::IsNearlyEqual(Color[0], 1, UE_SMALL_NUMBER))
209         Объявляет — Ptr<ASTOpImageLayerColor> NewOp = UE::Mutable::Private::Clone<ASTOpImageLayerColor>(this);
210         Записывает в NewOp->mask значение nullptr
211         Записывает в at значение NewOp
217 Если (!at)
219   Объявляет — bool bRGBUnchanged = blendType == EBlendType::BT_NONE;
220   Объявляет — bool bAlphaUnchanged = blendTypeAlpha == EBlendType::BT_NONE;
222   Объявляет — FVector4f ColorConst(0,0,0,1);
223   Если (!color || color.child()->GetOpType()==EOpType::CO_CONSTANT)
225     Если (color)
227       Объявляет — const ASTOpConstantColor* TypedColor = static_cast<const ASTOpConstantColor*>(color.child().get());
228       Записывает в ColorConst значение TypedColor->Value
231     Если (!bAlphaUnchanged)
234       Выбор ветви — switch (blendTypeAlpha)
236         Ветка EBlendType::BT_LIGHTEN
236           Записывает в bAlphaUnchanged значение FMath::IsNearlyEqual(ColorConst[BlendAlphaSourceChannel], 0.0f)
236           Выходит из ближайшего цикла или switch — break;
237         Ветка EBlendType::BT_MULTIPLY
237           Записывает в bAlphaUnchanged значение FMath::IsNearlyEqual(ColorConst[BlendAlphaSourceChannel], 1.0f)
237           Выходит из ближайшего цикла или switch — break;
238         Ветка default
238           Выходит из ближайшего цикла или switch — break;
242     Если (!bRGBUnchanged)
244       Если (Flags & FOperation::ImageLayerArgs::FLAGS::F_BASE_RGB_FROM_ALPHA)
246         Выбор ветви — switch (blendType)
248           Ветка EBlendType::BT_LIGHTEN
248             Записывает в bRGBUnchanged значение FMath::IsNearlyZero(ColorConst[3])
248             Выходит из ближайшего цикла или switch — break;
249           Ветка EBlendType::BT_MULTIPLY
249             Записывает в bRGBUnchanged значение FMath::IsNearlyEqual(ColorConst[3],1.0f)
249             Выходит из ближайшего цикла или switch — break;
250           Ветка default
250             Выходит из ближайшего цикла или switch — break;
253       Иначе
256         Объявляет — FImageDesc BaseDesc = base->GetImageDesc();
257         Объявляет — const FImageFormatData& FormatDesc = GetImageFormatData(BaseDesc.m_format);
258         Если (FormatDesc.Channels == 1)
261           Выбор ветви — switch (blendType)
263             Ветка EBlendType::BT_LIGHTEN
263               Записывает в bRGBUnchanged значение FMath::IsNearlyZero(ColorConst[0])
263               Выходит из ближайшего цикла или switch — break;
264             Ветка EBlendType::BT_MULTIPLY
264               Записывает в bRGBUnchanged значение FMath::IsNearlyEqual(ColorConst[0],1.0)
264               Выходит из ближайшего цикла или switch — break;
265             Ветка default
265               Выходит из ближайшего цикла или switch — break;
268         Иначе
271           Выбор ветви — switch (blendType)
273             Ветка EBlendType::BT_LIGHTEN
273               Записывает в bRGBUnchanged значение ColorConst.IsNearlyZero3(UE_SMALL_NUMBER)
273               Выходит из ближайшего цикла или switch — break;
274             Ветка EBlendType::BT_MULTIPLY
274               Записывает в bRGBUnchanged значение FVector3f(ColorConst).Equals(FVector3f(1, 1, 1))
274               Выходит из ближайшего цикла или switch — break;
275             Ветка default
275               Выходит из ближайшего цикла или switch — break;
282   Если (bRGBUnchanged && bAlphaUnchanged)
285     Записывает в at значение base.child()
291 Если (!at)
294   Если (base.child()->GetOpType() == EOpType::IM_SWIZZLE)
296     Объявляет — const ASTOpImageSwizzle* TypedBase = static_cast<const ASTOpImageSwizzle*>(base.child().get());
297     Объявляет — bool bAreAllSameAlpha = true;
298     Объявляет — Ptr<ASTOp> Source = nullptr;
299     Цикл — for (int32 c = 0; c < MUTABLE_OP_MAX_SWIZZLE_CHANNELS; ++c)
301       Объявляет — Ptr<ASTOp> ThisSource = TypedBase->Sources[c].child();
302       Если (!Source)
304         Записывает в Source значение ThisSource
306       Иначе
306         Если (ThisSource && ThisSource!=Source)
308           Записывает в bAreAllSameAlpha значение false
309           Выходит из ближайшего цикла или switch — break;
313       Если (ThisSource && TypedBase->SourceChannels[c] != 3)
315         Записывает в bAreAllSameAlpha значение false
316         Выходит из ближайшего цикла или switch — break;
320     Если (bAreAllSameAlpha)
322       Объявляет — Ptr<ASTOpImageLayerColor> NewOp = UE::Mutable::Private::Clone<ASTOpImageLayerColor>(this);
323       Обновляет NewOp->Flags операцией |= с FOperation::ImageLayerArgs::FLAGS::F_BASE_RGB_FROM_ALPHA
324       Записывает в NewOp->base значение Source
325       Записывает в at значение NewOp
330 Возвращает at
```

<a id="sym-530474"></a>

## UE::Mutable::Private::ASTOpImageLayerColor::OptimiseSink

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageLayerColor.cpp, строка 335 · function

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpImageLayerColor::OptimiseSink(const FModelOptimizationOptions & options,FOptimizeSinkContext & context) const
```

AST · строки 335–453

```
337 Объявляет — Ptr<ASTOp> at;
341 Объявляет — auto baseAt = base.child();
342 Объявляет — auto maskAt = mask.child();
345 Объявляет — EOpType baseType = baseAt->GetOpType();
346 Выбор ветви — switch (baseType)
368   Ветка EOpType::IM_SWITCH
375     Объявляет — const ASTOpSwitch* baseSwitch = static_cast<const ASTOpSwitch*>(baseAt.get());
378     Если (maskAt)
380       Выходит из ближайшего цикла или switch — break;
384     Объявляет — Ptr<ASTOpSwitch> nop = UE::Mutable::Private::Clone<ASTOpSwitch>(baseSwitch);
386     Если (nop->Default)
388       Объявляет — Ptr<ASTOpImageLayerColor> defOp = UE::Mutable::Private::Clone<ASTOpImageLayerColor>(this);
389       Записывает в defOp->base значение nop->Default.child()
390       Записывает в nop->Default значение defOp
393     Цикл — for (int32 v = 0; v < nop->Cases.Num(); ++v)
395       Если (nop->Cases[v].Branch)
397         Объявляет — Ptr<ASTOpImageLayerColor> bOp = UE::Mutable::Private::Clone<ASTOpImageLayerColor>(this);
398         Записывает в bOp->base значение nop->Cases[v].Branch.child()
399         Записывает в nop->Cases[v].Branch значение bOp
403     Записывает в at значение nop
404     Выходит из ближайшего цикла или switch — break;
407   Ветка EOpType::IM_DISPLACE
411     Если (maskAt)
413       Выходит из ближайшего цикла или switch — break;
416     Объявляет — Ptr<ASTOpImageDisplace> NewDisplace = UE::Mutable::Private::Clone<ASTOpImageDisplace>(baseAt);
418     Объявляет — Ptr<ASTOp> SourceOp = NewDisplace->Source.child();
419     Объявляет — Ptr<ASTOpImageLayerColor> NewSource = UE::Mutable::Private::Clone<ASTOpImageLayerColor>(this);
420     Записывает в NewSource->base значение SourceOp
421     Записывает в NewDisplace->Source значение NewSource
423     Записывает в at значение NewDisplace
424     Выходит из ближайшего цикла или switch — break;
427   Ветка EOpType::IM_RASTERMESH
430     Если (maskAt)
432       Выходит из ближайшего цикла или switch — break;
435     Объявляет — Ptr<ASTOpImageRasterMesh> NewRaster = UE::Mutable::Private::Clone<ASTOpImageRasterMesh>(baseAt);
437     Объявляет — Ptr<ASTOp> sourceOp = NewRaster->image.child();
438     Объявляет — Ptr<ASTOpImageLayerColor> NewSource = UE::Mutable::Private::Clone<ASTOpImageLayerColor>(this);
439     Записывает в NewSource->base значение sourceOp
440     Записывает в NewRaster->image значение NewSource
442     Записывает в at значение NewRaster
443     Выходит из ближайшего цикла или switch — break;
447   Ветка default
448     Выходит из ближайшего цикла или switch — break;
452 Возвращает at
```

<a id="sym-530475"></a>

## UE::Mutable::Private::ASTOpImageLayerColor::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageLayerColor.cpp, строка 456 · function

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpImageLayerColor::GetSourceDataDescriptor(FGetSourceDataDescriptorContext * Context) const
```

AST · строки 456–490

```
459 Объявляет — TUniquePtr<FGetSourceDataDescriptorContext> LocalContext;
460 Если (!Context)
462   Вызывает LocalContext.Reset(new FGetSourceDataDescriptorContext)
463   Записывает в Context значение LocalContext.Get()
466 Объявляет — FSourceDataDescriptor* Found = Context->Cache.Find(this);
467 Если (Found)
469   Возвращает *Found
473 Объявляет — FSourceDataDescriptor Result;
475 Если (base)
477   Объявляет — FSourceDataDescriptor SourceDesc = base->GetSourceDataDescriptor(Context);
478   Вызывает Result.CombineWith(SourceDesc)
481 Если (mask)
483   Объявляет — FSourceDataDescriptor SourceDesc = mask->GetSourceDataDescriptor(Context);
484   Вызывает Result.CombineWith(SourceDesc)
487 Вызывает Context->Cache.Add(this, Result)
489 Возвращает Result
```

<a id="sym-530476"></a>

## UE::Mutable::Private::ASTOpImageLayerColor::ASTOpImageLayerColor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageLayerColor.h, строка 42 · prototype

```
UE::Mutable::Private::ASTOpImageLayerColor::ASTOpImageLayerColor()
```

[Разбор связанной реализации](symbols-0531.md#sym-530463)

<a id="sym-530477"></a>

## UE::Mutable::Private::ASTOpImageLayerColor::ASTOpImageLayerColor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageLayerColor.h, строка 43 · prototype

```
UE::Mutable::Private::ASTOpImageLayerColor::ASTOpImageLayerColor(const ASTOpImageLayerColor &)
```

Явное объявление · строки 43–43

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-530478"></a>

## UE::Mutable::Private::ASTOpImageLayerColor::~ASTOpImageLayerColor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageLayerColor.h, строка 44 · prototype

```
UE::Mutable::Private::ASTOpImageLayerColor::~ASTOpImageLayerColor()
```

[Разбор связанной реализации](symbols-0531.md#sym-530464)

<a id="sym-530479"></a>

## UE::Mutable::Private::ASTOpImageLayerColor::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageLayerColor.h, строка 46 · function

```
EOpType UE::Mutable::Private::ASTOpImageLayerColor::GetOpType() const
```

AST · строки 46–46

```
46 Возвращает EOpType::IM_LAYERCOLOR
```

<a id="sym-530480"></a>

## UE::Mutable::Private::ASTOpImageLayerColor::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageLayerColor.h, строка 47 · prototype

```
uint32 UE::Mutable::Private::ASTOpImageLayerColor::Hash() const
```

[Разбор связанной реализации](symbols-0531.md#sym-530466)

<a id="sym-530481"></a>

## UE::Mutable::Private::ASTOpImageLayerColor::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageLayerColor.h, строка 48 · prototype

```
bool UE::Mutable::Private::ASTOpImageLayerColor::IsEqual(const ASTOp & otherUntyped) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530465)

<a id="sym-530482"></a>

## UE::Mutable::Private::ASTOpImageLayerColor::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageLayerColor.h, строка 49 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpImageLayerColor::Clone(MapChildFuncRef mapChild) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530467)

<a id="sym-530483"></a>

## UE::Mutable::Private::ASTOpImageLayerColor::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageLayerColor.h, строка 50 · prototype

```
void UE::Mutable::Private::ASTOpImageLayerColor::ForEachChild(const TFunctionRef<void (ASTChild &)>)
```

[Разбор связанной реализации](symbols-0531.md#sym-530468)

<a id="sym-530484"></a>

## UE::Mutable::Private::ASTOpImageLayerColor::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageLayerColor.h, строка 51 · prototype

```
void UE::Mutable::Private::ASTOpImageLayerColor::Link(FProgram & program,FLinkerOptions * Options)
```

[Разбор связанной реализации](symbols-0531.md#sym-530469)

<a id="sym-530485"></a>

## UE::Mutable::Private::ASTOpImageLayerColor::GetImageDesc

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageLayerColor.h, строка 52 · prototype

```
FImageDesc UE::Mutable::Private::ASTOpImageLayerColor::GetImageDesc(bool returnBestOption,FGetImageDescContext * context) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530470)

<a id="sym-530486"></a>

## UE::Mutable::Private::ASTOpImageLayerColor::GetLayoutBlockSize

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageLayerColor.h, строка 53 · prototype

```
void UE::Mutable::Private::ASTOpImageLayerColor::GetLayoutBlockSize(int * pBlockX,int * pBlockY)
```

[Разбор связанной реализации](symbols-0531.md#sym-530471)

<a id="sym-530487"></a>

## UE::Mutable::Private::ASTOpImageLayerColor::GetImageSizeExpression

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageLayerColor.h, строка 54 · prototype

```
Ptr<ImageSizeExpression> UE::Mutable::Private::ASTOpImageLayerColor::GetImageSizeExpression() const
```

[Разбор связанной реализации](symbols-0531.md#sym-530472)

<a id="sym-530488"></a>

## UE::Mutable::Private::ASTOpImageLayerColor::OptimiseSemantic

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageLayerColor.h, строка 55 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpImageLayerColor::OptimiseSemantic(const FModelOptimizationOptions & options,int32 Pass) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530473)

<a id="sym-530489"></a>

## UE::Mutable::Private::ASTOpImageLayerColor::OptimiseSink

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageLayerColor.h, строка 56 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpImageLayerColor::OptimiseSink(const FModelOptimizationOptions &,FOptimizeSinkContext &) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530474)

<a id="sym-530490"></a>

## UE::Mutable::Private::ASTOpImageLayerColor::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageLayerColor.h, строка 57 · prototype

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpImageLayerColor::GetSourceDataDescriptor(FGetSourceDataDescriptorContext *) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530475)

<a id="sym-530491"></a>

## UE::Mutable::Private::ASTOpImageLuminance::ASTOpImageLuminance

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageLuminance.cpp, строка 27 · function

```
UE::Mutable::Private::ASTOpImageLuminance::ASTOpImageLuminance()
```

AST · строки 27–30

```
28 Инициализирует — : Base(this)
29 Пустое тело функции.
```

<a id="sym-530492"></a>

## UE::Mutable::Private::ASTOpImageLuminance::~ASTOpImageLuminance

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageLuminance.cpp, строка 33 · function

```
UE::Mutable::Private::ASTOpImageLuminance::~ASTOpImageLuminance()
```

Передаёт управление ASTOp::RemoveChildren без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 33–37

```
36 Вызывает ASTOp::RemoveChildren()
```

<a id="sym-530493"></a>

## UE::Mutable::Private::ASTOpImageLuminance::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageLuminance.cpp, строка 40 · function

```
bool UE::Mutable::Private::ASTOpImageLuminance::IsEqual(const ASTOp & InOther) const
```

AST · строки 40–48

```
42 Если (InOther.GetOpType()==GetOpType())
44   Объявляет — const ASTOpImageLuminance* Other = static_cast<const ASTOpImageLuminance*>(&InOther);
45   Возвращает Base == Other->Base
47 Возвращает false
```

<a id="sym-530494"></a>

## UE::Mutable::Private::ASTOpImageLuminance::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageLuminance.cpp, строка 51 · function

```
uint32 UE::Mutable::Private::ASTOpImageLuminance::Hash() const
```

AST · строки 51–58

```
53 Объявляет — uint32 Result = GetTypeHash(GetOpType());
55 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Base))
57 Возвращает Result
```

<a id="sym-530495"></a>

## UE::Mutable::Private::ASTOpImageLuminance::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageLuminance.cpp, строка 61 · function

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpImageLuminance::Clone(MapChildFuncRef MapChild) const
```

AST · строки 61–66

```
63 Объявляет — Ptr<ASTOpImageLuminance> New = new ASTOpImageLuminance();
64 Записывает в New->Base значение MapChild(Base.child())
65 Возвращает New
```

<a id="sym-530496"></a>

## UE::Mutable::Private::ASTOpImageLuminance::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageLuminance.cpp, строка 69 · function

```
void UE::Mutable::Private::ASTOpImageLuminance::ForEachChild(const TFunctionRef<void (ASTChild &)> Func)
```

Передаёт управление Func с аргументами Base. Сам вызов записан как отдельная инструкция.

AST · строки 69–72

```
71 Вызывает Func(Base)
```

<a id="sym-530497"></a>

## UE::Mutable::Private::ASTOpImageLuminance::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageLuminance.cpp, строка 75 · function

```
void UE::Mutable::Private::ASTOpImageLuminance::Link(FProgram & Program,FLinkerOptions *)
```

AST · строки 75–94

```
78 Если (!LinkedAddress)
80   Объявляет — FOperation::ImageLuminanceArgs Args;
81   Вызывает FMemory::Memzero(Args)
83   Если (Base)
85     Записывает в Args.Base значение Base->LinkedAddress
88   Операция — ++Program.NumOps
89   Записывает в LinkedAddress значение MakeProgramAddress(GetOpType(), Program.ByteCode.Num())
91   Вызывает AppendCode(Program.ByteCode, GetOpType())
92   Вызывает AppendCode(Program.ByteCode, Args)
```

<a id="sym-530498"></a>

## UE::Mutable::Private::ASTOpImageLuminance::GetImageDesc

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageLuminance.cpp, строка 97 · function

```
FImageDesc UE::Mutable::Private::ASTOpImageLuminance::GetImageDesc(bool bReturnBestOption,FGetImageDescContext * Context) const
```

AST · строки 97–130

```
99 Объявляет — FImageDesc Result;
102 Объявляет — FGetImageDescContext LocalContext;
103 Если (!Context)
105   Записывает в Context значение &LocalContext
107 Иначе
110   Объявляет — FImageDesc* PtrValue = Context->m_results.Find(this);
111   Если (PtrValue)
113     Возвращает *PtrValue
118 Если (Base)
120   Записывает в Result значение Base->GetImageDesc(bReturnBestOption, Context)
124 Если (Context)
126   Вызывает Context->m_results.Add(this, Result)
129 Возвращает Result
```

<a id="sym-530499"></a>

## UE::Mutable::Private::ASTOpImageLuminance::GetImageSizeExpression

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageLuminance.cpp, строка 133 · function

```
Ptr<ImageSizeExpression> UE::Mutable::Private::ASTOpImageLuminance::GetImageSizeExpression() const
```

AST · строки 133–141

```
135 Если (Base)
137   Возвращает Base->GetImageSizeExpression()
140 Возвращает new ImageSizeExpression
```

<a id="sym-530500"></a>

## UE::Mutable::Private::ASTOpImageLuminance::IsImagePlainConstant

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageLuminance.cpp, строка 144 · function

```
bool UE::Mutable::Private::ASTOpImageLuminance::IsImagePlainConstant(FVector4f & OutColor) const
```

AST · строки 144–161

```
146 Объявляет — bool bResult = true;
147 Записывает в OutColor значение FVector4f(0.0f,0.0f,0.0f,1.0f)
149 Если (Base)
151   Записывает в bResult значение Base->IsImagePlainConstant(OutColor)
152   Если (bResult)
154     Объявляет — float Luminance = OutColor[0] * 77.0f + OutColor[1] * 150.0f + OutColor[2] * 29.0f;
155     Обновляет Luminance операцией /= с 255.0f
156     Записывает в OutColor значение FVector4f(Luminance, Luminance, Luminance, OutColor[3])
160 Возвращает bResult
```

<a id="sym-530501"></a>

## UE::Mutable::Private::ASTOpImageLuminance::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageLuminance.cpp, строка 164 · function

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpImageLuminance::GetSourceDataDescriptor(FGetSourceDataDescriptorContext * Context) const
```

AST · строки 164–172

```
166 Если (Base)
168   Возвращает Base->GetSourceDataDescriptor(Context)
171 Возвращает {}
```

<a id="sym-530502"></a>

## UE::Mutable::Private::ASTOpImageLuminance::ASTOpImageLuminance

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageLuminance.h, строка 25 · prototype

```
UE::Mutable::Private::ASTOpImageLuminance::ASTOpImageLuminance()
```

[Разбор связанной реализации](symbols-0531.md#sym-530491)

<a id="sym-530503"></a>

## UE::Mutable::Private::ASTOpImageLuminance::ASTOpImageLuminance

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageLuminance.h, строка 26 · prototype

```
UE::Mutable::Private::ASTOpImageLuminance::ASTOpImageLuminance(const ASTOpImageLuminance &)
```

Явное объявление · строки 26–26

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-530504"></a>

## UE::Mutable::Private::ASTOpImageLuminance::~ASTOpImageLuminance

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageLuminance.h, строка 27 · prototype

```
UE::Mutable::Private::ASTOpImageLuminance::~ASTOpImageLuminance()
```

[Разбор связанной реализации](symbols-0531.md#sym-530492)

<a id="sym-530505"></a>

## UE::Mutable::Private::ASTOpImageLuminance::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageLuminance.h, строка 29 · function

```
EOpType UE::Mutable::Private::ASTOpImageLuminance::GetOpType() const
```

AST · строки 29–29

```
29 Возвращает EOpType::IM_LUMINANCE
```

<a id="sym-530506"></a>

## UE::Mutable::Private::ASTOpImageLuminance::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageLuminance.h, строка 30 · prototype

```
uint32 UE::Mutable::Private::ASTOpImageLuminance::Hash() const
```

[Разбор связанной реализации](symbols-0531.md#sym-530494)

<a id="sym-530507"></a>

## UE::Mutable::Private::ASTOpImageLuminance::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageLuminance.h, строка 31 · prototype

```
bool UE::Mutable::Private::ASTOpImageLuminance::IsEqual(const ASTOp &) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530493)

<a id="sym-530508"></a>

## UE::Mutable::Private::ASTOpImageLuminance::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageLuminance.h, строка 32 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpImageLuminance::Clone(MapChildFuncRef) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530495)

<a id="sym-530509"></a>

## UE::Mutable::Private::ASTOpImageLuminance::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageLuminance.h, строка 33 · prototype

```
void UE::Mutable::Private::ASTOpImageLuminance::ForEachChild(const TFunctionRef<void (ASTChild &)>)
```

[Разбор связанной реализации](symbols-0531.md#sym-530496)

<a id="sym-530510"></a>

## UE::Mutable::Private::ASTOpImageLuminance::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageLuminance.h, строка 34 · prototype

```
void UE::Mutable::Private::ASTOpImageLuminance::Link(FProgram &,FLinkerOptions *)
```

[Разбор связанной реализации](symbols-0531.md#sym-530497)

<a id="sym-530511"></a>

## UE::Mutable::Private::ASTOpImageLuminance::GetImageDesc

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageLuminance.h, строка 35 · prototype

```
FImageDesc UE::Mutable::Private::ASTOpImageLuminance::GetImageDesc(bool bReturnBestOption,FGetImageDescContext *) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530498)

<a id="sym-530512"></a>

## UE::Mutable::Private::ASTOpImageLuminance::GetImageSizeExpression

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageLuminance.h, строка 36 · prototype

```
Ptr<ImageSizeExpression> UE::Mutable::Private::ASTOpImageLuminance::GetImageSizeExpression() const
```

[Разбор связанной реализации](symbols-0531.md#sym-530499)

<a id="sym-530513"></a>

## UE::Mutable::Private::ASTOpImageLuminance::IsImagePlainConstant

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageLuminance.h, строка 37 · prototype

```
bool UE::Mutable::Private::ASTOpImageLuminance::IsImagePlainConstant(FVector4f & color) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530500)

<a id="sym-530514"></a>

## UE::Mutable::Private::ASTOpImageLuminance::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageLuminance.h, строка 38 · prototype

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpImageLuminance::GetSourceDataDescriptor(FGetSourceDataDescriptorContext *) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530501)

<a id="sym-530515"></a>

## UE::Mutable::Private::ASTOpImageMakeGrowMap::ASTOpImageMakeGrowMap

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageMakeGrowMap.cpp, строка 24 · function

```
UE::Mutable::Private::ASTOpImageMakeGrowMap::ASTOpImageMakeGrowMap()
```

AST · строки 24–27

```
25 Инициализирует — : Mask(this)
26 Пустое тело функции.
```

<a id="sym-530516"></a>

## UE::Mutable::Private::ASTOpImageMakeGrowMap::~ASTOpImageMakeGrowMap

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageMakeGrowMap.cpp, строка 30 · function

```
UE::Mutable::Private::ASTOpImageMakeGrowMap::~ASTOpImageMakeGrowMap()
```

Передаёт управление ASTOp::RemoveChildren без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 30–34

```
33 Вызывает ASTOp::RemoveChildren()
```

<a id="sym-530517"></a>

## UE::Mutable::Private::ASTOpImageMakeGrowMap::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageMakeGrowMap.cpp, строка 37 · function

```
bool UE::Mutable::Private::ASTOpImageMakeGrowMap::IsEqual(const ASTOp & otherUntyped) const
```

AST · строки 37–46

```
39 Если (otherUntyped.GetOpType()==GetOpType())
41   Объявляет — const ASTOpImageMakeGrowMap* other = static_cast<const ASTOpImageMakeGrowMap*>(&otherUntyped);
42   Возвращает Mask == other->Mask && Border == other->Border
45 Возвращает false
```

<a id="sym-530518"></a>

## UE::Mutable::Private::ASTOpImageMakeGrowMap::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageMakeGrowMap.cpp, строка 49 · function

```
uint32 UE::Mutable::Private::ASTOpImageMakeGrowMap::Hash() const
```

AST · строки 49–57

```
51 Объявляет — uint32 Result = GetTypeHash(GetOpType());
53 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Mask))
54 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Border))
56 Возвращает Result
```

<a id="sym-530519"></a>

## UE::Mutable::Private::ASTOpImageMakeGrowMap::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageMakeGrowMap.cpp, строка 60 · function

```
UE::Mutable::Private::Ptr<ASTOp> UE::Mutable::Private::ASTOpImageMakeGrowMap::Clone(MapChildFuncRef mapChild) const
```

AST · строки 60–66

```
62 Объявляет — UE::Mutable::Private::Ptr<ASTOpImageMakeGrowMap> n = new ASTOpImageMakeGrowMap();
63 Записывает в n->Mask значение mapChild(Mask.child())
64 Записывает в n->Border значение Border
65 Возвращает n
```

<a id="sym-530520"></a>

## UE::Mutable::Private::ASTOpImageMakeGrowMap::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageMakeGrowMap.cpp, строка 69 · function

```
void UE::Mutable::Private::ASTOpImageMakeGrowMap::ForEachChild(const TFunctionRef<void (ASTChild &)> f)
```

Передаёт управление f с аргументами Mask. Сам вызов записан как отдельная инструкция.

AST · строки 69–72

```
71 Вызывает f(Mask)
```

<a id="sym-530521"></a>

## UE::Mutable::Private::ASTOpImageMakeGrowMap::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageMakeGrowMap.cpp, строка 75 · function

```
void UE::Mutable::Private::ASTOpImageMakeGrowMap::Link(FProgram & Program,FLinkerOptions *)
```

AST · строки 75–95

```
78 Если (!LinkedAddress)
80   Объявляет — FOperation::ImageMakeGrowMapArgs Args;
81   Вызывает FMemory::Memzero(Args)
83   Записывает в Args.border значение Border
84   Если (Mask)
86     Записывает в Args.mask значение Mask->LinkedAddress
89   Операция — ++Program.NumOps
90   Записывает в LinkedAddress значение MakeProgramAddress(GetOpType(), Program.ByteCode.Num())
92   Вызывает AppendCode(Program.ByteCode, GetOpType())
93   Вызывает AppendCode(Program.ByteCode, Args)
```

<a id="sym-530522"></a>

## UE::Mutable::Private::ASTOpImageMakeGrowMap::OptimiseSink

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageMakeGrowMap.cpp, строка 98 · function

```
UE::Mutable::Private::Ptr<ASTOp> UE::Mutable::Private::ASTOpImageMakeGrowMap::OptimiseSink(const FModelOptimizationOptions & options,FOptimizeSinkContext & context) const
```

AST · строки 98–155

```
100 Объявляет — UE::Mutable::Private::Ptr<ASTOp> at;
102 Выбор ветви — switch (Mask.child()->GetOpType())
105   Ветка EOpType::IM_CONDITIONAL
108     Объявляет — Ptr<ASTOpConditional> nop = UE::Mutable::Private::Clone<ASTOpConditional>(Mask.child());
110     Объявляет — Ptr<ASTOpImageMakeGrowMap> aOp = UE::Mutable::Private::Clone<ASTOpImageMakeGrowMap>(this);
111     Записывает в aOp->Mask значение nop->yes.child()
112     Записывает в nop->yes значение aOp
114     Объявляет — Ptr<ASTOpImageMakeGrowMap> bOp = UE::Mutable::Private::Clone<ASTOpImageMakeGrowMap>(this);
115     Записывает в bOp->Mask значение nop->no.child()
116     Записывает в nop->no значение bOp
118     Записывает в at значение nop
119     Выходит из ближайшего цикла или switch — break;
122   Ветка EOpType::IM_SWITCH
125     Объявляет — Ptr<ASTOpSwitch> nop = UE::Mutable::Private::Clone<ASTOpSwitch>(Mask.child());
127     Если (nop->Default)
129       Объявляет — Ptr<ASTOpImageMakeGrowMap> defOp = UE::Mutable::Private::Clone<ASTOpImageMakeGrowMap>(this);
130       Записывает в defOp->Mask значение nop->Default.child()
131       Записывает в nop->Default значение defOp
135     Цикл — for (size_t v = 0; v < nop->Cases.Num(); ++v)
137       Если (nop->Cases[v].Branch)
139         Объявляет — Ptr<ASTOpImageMakeGrowMap> bOp = UE::Mutable::Private::Clone<ASTOpImageMakeGrowMap>(this);
140         Записывает в bOp->Mask значение nop->Cases[v].Branch.child()
141         Записывает в nop->Cases[v].Branch значение bOp
145     Записывает в at значение nop
146     Выходит из ближайшего цикла или switch — break;
149   Ветка default
150     Выходит из ближайшего цикла или switch — break;
154 Возвращает at
```

<a id="sym-530523"></a>

## UE::Mutable::Private::ASTOpImageMakeGrowMap::GetImageDesc

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageMakeGrowMap.cpp, строка 159 · function

```
FImageDesc UE::Mutable::Private::ASTOpImageMakeGrowMap::GetImageDesc(bool returnBestOption,FGetImageDescContext * context) const
```

AST · строки 159–188

```
161 Объявляет — FImageDesc res;
164 Объявляет — FGetImageDescContext localContext;
165 Если (!context)
167   Записывает в context значение &localContext
169 Иначе
172   Объявляет — FImageDesc* PtrValue = context->m_results.Find(this);
173   Если (PtrValue)
175     Возвращает *PtrValue
179 Если (Mask.child())
181   Записывает в res значение Mask.child()->GetImageDesc(returnBestOption, context)
185 Вызывает context->m_results.Add(this, res)
187 Возвращает res
```

<a id="sym-530524"></a>

## UE::Mutable::Private::ASTOpImageMakeGrowMap::GetLayoutBlockSize

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageMakeGrowMap.cpp, строка 191 · function

```
void UE::Mutable::Private::ASTOpImageMakeGrowMap::GetLayoutBlockSize(int * pBlockX,int * pBlockY)
```

AST · строки 191–198

```
193 Если (Mask.child())
196   Вызывает Mask.child()->GetLayoutBlockSize(pBlockX, pBlockY)
```

<a id="sym-530525"></a>

## UE::Mutable::Private::ASTOpImageMakeGrowMap::IsImagePlainConstant

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageMakeGrowMap.cpp, строка 201 · function

```
bool UE::Mutable::Private::ASTOpImageMakeGrowMap::IsImagePlainConstant(FVector4f & color) const
```

AST · строки 201–209

```
203 Объявляет — bool res = false;
204 Если (Mask.child())
206   Вызывает Mask.child()->IsImagePlainConstant(color)
208 Возвращает res
```

<a id="sym-530526"></a>

## UE::Mutable::Private::ASTOpImageMakeGrowMap::GetImageSizeExpression

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageMakeGrowMap.cpp, строка 212 · function

```
UE::Mutable::Private::Ptr<ImageSizeExpression> UE::Mutable::Private::ASTOpImageMakeGrowMap::GetImageSizeExpression() const
```

AST · строки 212–226

```
214 Объявляет — UE::Mutable::Private::Ptr<ImageSizeExpression> pRes;
216 Если (Mask.child())
218   Записывает в pRes значение Mask.child()->GetImageSizeExpression()
220 Иначе
222   Записывает в pRes значение new ImageSizeExpression
225 Возвращает pRes
```

<a id="sym-530527"></a>

## UE::Mutable::Private::ASTOpImageMakeGrowMap::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageMakeGrowMap.cpp, строка 229 · function

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpImageMakeGrowMap::GetSourceDataDescriptor(FGetSourceDataDescriptorContext * Context) const
```

AST · строки 229–237

```
231 Если (Mask)
233   Возвращает Mask->GetSourceDataDescriptor(Context)
236 Возвращает {}
```

<a id="sym-530528"></a>

## UE::Mutable::Private::ASTOpImageMakeGrowMap::ASTOpImageMakeGrowMap

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageMakeGrowMap.h, строка 26 · prototype

```
UE::Mutable::Private::ASTOpImageMakeGrowMap::ASTOpImageMakeGrowMap()
```

[Разбор связанной реализации](symbols-0531.md#sym-530515)

<a id="sym-530529"></a>

## UE::Mutable::Private::ASTOpImageMakeGrowMap::ASTOpImageMakeGrowMap

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageMakeGrowMap.h, строка 27 · prototype

```
UE::Mutable::Private::ASTOpImageMakeGrowMap::ASTOpImageMakeGrowMap(const ASTOpImageMakeGrowMap &)
```

Явное объявление · строки 27–27

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-530530"></a>

## UE::Mutable::Private::ASTOpImageMakeGrowMap::~ASTOpImageMakeGrowMap

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageMakeGrowMap.h, строка 28 · prototype

```
UE::Mutable::Private::ASTOpImageMakeGrowMap::~ASTOpImageMakeGrowMap()
```

[Разбор связанной реализации](symbols-0531.md#sym-530516)

<a id="sym-530531"></a>

## UE::Mutable::Private::ASTOpImageMakeGrowMap::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageMakeGrowMap.h, строка 30 · function

```
EOpType UE::Mutable::Private::ASTOpImageMakeGrowMap::GetOpType() const
```

AST · строки 30–30

```
30 Возвращает EOpType::IM_MAKEGROWMAP
```

<a id="sym-530532"></a>

## UE::Mutable::Private::ASTOpImageMakeGrowMap::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageMakeGrowMap.h, строка 31 · prototype

```
uint32 UE::Mutable::Private::ASTOpImageMakeGrowMap::Hash() const
```

[Разбор связанной реализации](symbols-0531.md#sym-530518)

<a id="sym-530533"></a>

## UE::Mutable::Private::ASTOpImageMakeGrowMap::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageMakeGrowMap.h, строка 32 · prototype

```
bool UE::Mutable::Private::ASTOpImageMakeGrowMap::IsEqual(const ASTOp & otherUntyped) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530517)

<a id="sym-530534"></a>

## UE::Mutable::Private::ASTOpImageMakeGrowMap::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageMakeGrowMap.h, строка 33 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpImageMakeGrowMap::Clone(MapChildFuncRef mapChild) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530519)

<a id="sym-530535"></a>

## UE::Mutable::Private::ASTOpImageMakeGrowMap::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageMakeGrowMap.h, строка 34 · prototype

```
void UE::Mutable::Private::ASTOpImageMakeGrowMap::ForEachChild(const TFunctionRef<void (ASTChild &)>)
```

[Разбор связанной реализации](symbols-0531.md#sym-530520)

<a id="sym-530536"></a>

## UE::Mutable::Private::ASTOpImageMakeGrowMap::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageMakeGrowMap.h, строка 35 · prototype

```
void UE::Mutable::Private::ASTOpImageMakeGrowMap::Link(FProgram & program,FLinkerOptions * Options)
```

[Разбор связанной реализации](symbols-0531.md#sym-530521)

<a id="sym-530537"></a>

## UE::Mutable::Private::ASTOpImageMakeGrowMap::OptimiseSink

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageMakeGrowMap.h, строка 36 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpImageMakeGrowMap::OptimiseSink(const FModelOptimizationOptions & options,FOptimizeSinkContext & context) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530522)

<a id="sym-530538"></a>

## UE::Mutable::Private::ASTOpImageMakeGrowMap::GetImageDesc

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageMakeGrowMap.h, строка 37 · prototype

```
FImageDesc UE::Mutable::Private::ASTOpImageMakeGrowMap::GetImageDesc(bool returnBestOption,FGetImageDescContext * context) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530523)

<a id="sym-530539"></a>

## UE::Mutable::Private::ASTOpImageMakeGrowMap::GetLayoutBlockSize

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageMakeGrowMap.h, строка 38 · prototype

```
void UE::Mutable::Private::ASTOpImageMakeGrowMap::GetLayoutBlockSize(int * pBlockX,int * pBlockY)
```

[Разбор связанной реализации](symbols-0531.md#sym-530524)

<a id="sym-530540"></a>

## UE::Mutable::Private::ASTOpImageMakeGrowMap::IsImagePlainConstant

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageMakeGrowMap.h, строка 39 · prototype

```
bool UE::Mutable::Private::ASTOpImageMakeGrowMap::IsImagePlainConstant(FVector4f & color) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530525)

<a id="sym-530541"></a>

## UE::Mutable::Private::ASTOpImageMakeGrowMap::GetImageSizeExpression

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageMakeGrowMap.h, строка 40 · prototype

```
Ptr<ImageSizeExpression> UE::Mutable::Private::ASTOpImageMakeGrowMap::GetImageSizeExpression() const
```

[Разбор связанной реализации](symbols-0531.md#sym-530526)

<a id="sym-530542"></a>

## UE::Mutable::Private::ASTOpImageMakeGrowMap::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageMakeGrowMap.h, строка 41 · prototype

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpImageMakeGrowMap::GetSourceDataDescriptor(FGetSourceDataDescriptorContext *) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530527)

<a id="sym-530543"></a>

## UE::Mutable::Private::ASTOpImageMipmap::ASTOpImageMipmap

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageMipmap.cpp, строка 28 · function

```
UE::Mutable::Private::ASTOpImageMipmap::ASTOpImageMipmap()
```

AST · строки 28–31

```
29 Инициализирует — : Source(this)
30 Пустое тело функции.
```

<a id="sym-530544"></a>

## UE::Mutable::Private::ASTOpImageMipmap::~ASTOpImageMipmap

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageMipmap.cpp, строка 34 · function

```
UE::Mutable::Private::ASTOpImageMipmap::~ASTOpImageMipmap()
```

Передаёт управление ASTOp::RemoveChildren без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 34–38

```
37 Вызывает ASTOp::RemoveChildren()
```

<a id="sym-530545"></a>

## UE::Mutable::Private::ASTOpImageMipmap::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageMipmap.cpp, строка 41 · function

```
bool UE::Mutable::Private::ASTOpImageMipmap::IsEqual(const ASTOp & otherUntyped) const
```

AST · строки 41–55

```
43 Если (otherUntyped.GetOpType()==GetOpType())
45   Объявляет — const ASTOpImageMipmap* other = static_cast<const ASTOpImageMipmap*>(&otherUntyped);
46   Возвращает Source == other->Source && Levels == other->Levels && BlockLevels == other->BlockLevels && bOnlyTail == other->bOnlyTail && bPreventSplitTail == other->bPreventSplitTail && AddressMode == other->AddressMode && FilterType == other->FilterType
54 Возвращает false
```

<a id="sym-530546"></a>

## UE::Mutable::Private::ASTOpImageMipmap::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageMipmap.cpp, строка 58 · function

```
uint32 UE::Mutable::Private::ASTOpImageMipmap::Hash() const
```

AST · строки 58–66

```
60 Объявляет — uint32 Result = GetTypeHash(GetOpType());
62 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Source))
63 Записывает в Result значение HashCombineFast(Result, Levels)
65 Возвращает Result
```

<a id="sym-530547"></a>

## UE::Mutable::Private::ASTOpImageMipmap::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageMipmap.cpp, строка 69 · function

```
UE::Mutable::Private::Ptr<ASTOp> UE::Mutable::Private::ASTOpImageMipmap::Clone(MapChildFuncRef mapChild) const
```

AST · строки 69–81

```
71 Объявляет — UE::Mutable::Private::Ptr<ASTOpImageMipmap> n = new ASTOpImageMipmap();
72 Записывает в n->Source значение mapChild(Source.child())
73 Записывает в n->Levels значение Levels
74 Записывает в n->BlockLevels значение BlockLevels
75 Записывает в n->bOnlyTail значение bOnlyTail
76 Записывает в n->bPreventSplitTail значение bPreventSplitTail
77 Записывает в n->AddressMode значение AddressMode
78 Записывает в n->FilterType значение FilterType
80 Возвращает n
```

<a id="sym-530548"></a>

## UE::Mutable::Private::ASTOpImageMipmap::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageMipmap.cpp, строка 84 · function

```
void UE::Mutable::Private::ASTOpImageMipmap::ForEachChild(const TFunctionRef<void (ASTChild &)> f)
```

Передаёт управление f с аргументами Source. Сам вызов записан как отдельная инструкция.

AST · строки 84–87

```
86 Вызывает f(Source)
```

<a id="sym-530549"></a>

## UE::Mutable::Private::ASTOpImageMipmap::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageMipmap.cpp, строка 90 · function

```
void UE::Mutable::Private::ASTOpImageMipmap::Link(FProgram & Program,FLinkerOptions *)
```

AST · строки 90–115

```
93 Если (!LinkedAddress)
95   Объявляет — FOperation::ImageMipmapArgs Args;
96   Вызывает FMemory::Memzero(Args)
98   Записывает в Args.levels значение Levels
99   Записывает в Args.blockLevels значение BlockLevels
100   Записывает в Args.onlyTail значение bOnlyTail
101   Записывает в Args.AddressMode значение AddressMode
102   Записывает в Args.FilterType значение FilterType
104   Если (Source)
106     Записывает в Args.source значение Source->LinkedAddress
109   Операция — ++Program.NumOps
110   Записывает в LinkedAddress значение MakeProgramAddress(GetOpType(), Program.ByteCode.Num())
112   Вызывает AppendCode(Program.ByteCode, GetOpType())
113   Вызывает AppendCode(Program.ByteCode, Args)
```

<a id="sym-530550"></a>

## UE::Mutable::Private::ASTOpImageMipmap::OptimiseSemantic

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageMipmap.cpp, строка 118 · function

```
UE::Mutable::Private::Ptr<ASTOp> UE::Mutable::Private::ASTOpImageMipmap::OptimiseSemantic(const FModelOptimizationOptions &,int32 Pass) const
```

AST · строки 118–136

```
120 Объявляет — UE::Mutable::Private::Ptr<ASTOp> at;
135 Возвращает at
```

<a id="sym-530551"></a>

## UE::Mutable::Private::ASTOpImageMipmap::OptimiseSink

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageMipmap.cpp, строка 139 · function

```
UE::Mutable::Private::Ptr<ASTOp> UE::Mutable::Private::ASTOpImageMipmap::OptimiseSink(const FModelOptimizationOptions &,FOptimizeSinkContext & context) const
```

AST · строки 139–206

```
141 Объявляет — UE::Mutable::Private::Ptr<ASTOp> at;
143 Объявляет — UE::Mutable::Private::Ptr<ASTOp> sourceAt = Source.child();
144 Выбор ветви — switch (sourceAt->GetOpType())
147   Ветка EOpType::IM_BLANKLAYOUT
150     Объявляет — Ptr<ASTOpImageBlankLayout> NewOp = UE::Mutable::Private::Clone<ASTOpImageBlankLayout>(sourceAt);
151     Записывает в NewOp->GenerateMipmaps значение 1
152     Записывает в NewOp->MipmapCount значение Levels
153     Записывает в at значение NewOp
154     Выходит из ближайшего цикла или switch — break;
157   Ветка EOpType::IM_PLAINCOLOR
160     Объявляет — Ptr<ASTOpImagePlainColor> mop = UE::Mutable::Private::Clone<ASTOpImagePlainColor>(sourceAt);
161     Записывает в mop->LODs значение Levels
162     Записывает в at значение mop
163     Выходит из ближайшего цикла или switch — break;
166   Ветка EOpType::IM_PIXELFORMAT
170     Объявляет — UE::Mutable::Private::Ptr<ASTOpImageMipmap> mop = UE::Mutable::Private::Clone<ASTOpImageMipmap>(this);
171     Объявляет — UE::Mutable::Private::Ptr<ASTOpImagePixelFormat> fop = UE::Mutable::Private::Clone<ASTOpImagePixelFormat>(sourceAt);
172     Объявляет — bool isCompressedFormat = IsCompressedFormat(fop->Format);
173     Если (isCompressedFormat && !mop->bOnlyTail)
175       Записывает в mop->Source значение fop->Source.child()
176       Записывает в fop->Source значение mop
178       Записывает в at значение fop
180     Выходит из ближайшего цикла или switch — break;
183   Ветка EOpType::IM_CONFORM
185     Объявляет — UE::Mutable::Private::Ptr<ASTOpImageConform> ConformOp = UE::Mutable::Private::Clone<ASTOpImageConform>(sourceAt);
189     Записывает в ConformOp->ConformDescriptor.m_lods значение Levels == 0 ? 0xFF : Levels
190     Записывает в at значение ConformOp
192     Выходит из ближайшего цикла или switch — break;
195   Ветка default
197     Записывает в at значение context.ImageMipmapSinker.Apply(this)
199     Выходит из ближайшего цикла или switch — break;
205 Возвращает at
```

<a id="sym-530552"></a>

## UE::Mutable::Private::ASTOpImageMipmap::GetImageDesc

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageMipmap.cpp, строка 210 · function

```
FImageDesc UE::Mutable::Private::ASTOpImageMipmap::GetImageDesc(bool returnBestOption,FGetImageDescContext * Context) const
```

AST · строки 210–251

```
212 Объявляет — FImageDesc Result;
215 Объявляет — FGetImageDescContext LocalContext;
216 Если (!Context)
218   Записывает в Context значение &LocalContext
220 Иначе
223   Объявляет — FImageDesc* PtrValue = Context->m_results.Find(this);
224   Если (PtrValue)
226     Возвращает *PtrValue
230 Если (Source.child())
232   Записывает в Result значение Source.child()->GetImageDesc(returnBestOption, Context)
235 Объявляет — int mipLevels = Levels;
237 Если (mipLevels == 0)
239   Записывает в mipLevels значение FMath::Max( (int)ceilf(logf((float)Result.m_size[0]) / logf(2.0f)), (int)ceilf(logf((float)Result.m_size[1]) / logf(2.0f)) )
245 Записывает в Result.m_lods значение FMath::Max(Result.m_lods, (uint8)mipLevels)
248 Вызывает Context->m_results.Add(this, Result)
250 Возвращает Result
```

<a id="sym-530553"></a>

## UE::Mutable::Private::ASTOpImageMipmap::GetLayoutBlockSize

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageMipmap.cpp, строка 254 · function

```
void UE::Mutable::Private::ASTOpImageMipmap::GetLayoutBlockSize(int * pBlockX,int * pBlockY)
```

AST · строки 254–261

```
256 Если (Source.child())
259   Вызывает Source.child()->GetLayoutBlockSize(pBlockX, pBlockY)
```

<a id="sym-530554"></a>

## UE::Mutable::Private::ASTOpImageMipmap::IsImagePlainConstant

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageMipmap.cpp, строка 264 · function

```
bool UE::Mutable::Private::ASTOpImageMipmap::IsImagePlainConstant(FVector4f & color) const
```

AST · строки 264–272

```
266 Объявляет — bool res = false;
267 Если (Source.child())
269   Вызывает Source.child()->IsImagePlainConstant(color)
271 Возвращает res
```

<a id="sym-530555"></a>

## UE::Mutable::Private::ASTOpImageMipmap::GetImageSizeExpression

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageMipmap.cpp, строка 275 · function

```
UE::Mutable::Private::Ptr<ImageSizeExpression> UE::Mutable::Private::ASTOpImageMipmap::GetImageSizeExpression() const
```

AST · строки 275–289

```
277 Объявляет — UE::Mutable::Private::Ptr<ImageSizeExpression> pRes;
279 Если (Source.child())
281   Записывает в pRes значение Source.child()->GetImageSizeExpression()
283 Иначе
285   Записывает в pRes значение new ImageSizeExpression
288 Возвращает pRes
```

<a id="sym-530556"></a>

## UE::Mutable::Private::ASTOpImageMipmap::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageMipmap.cpp, строка 292 · function

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpImageMipmap::GetSourceDataDescriptor(FGetSourceDataDescriptorContext * Context) const
```

AST · строки 292–300

```
294 Если (Source)
296   Возвращает Source->GetSourceDataDescriptor(Context)
299 Возвращает {}
```

<a id="sym-530557"></a>

## UE::Mutable::Private::Sink_ImageMipmapAST::Apply

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageMipmap.cpp, строка 306 · function

```
UE::Mutable::Private::Ptr<ASTOp> UE::Mutable::Private::Sink_ImageMipmapAST::Apply(const ASTOpImageMipmap * InRoot)
```

AST · строки 306–355

```
308 Записывает в Root значение InRoot
309 Вызывает OldToNew.Empty()
311 Если (Root->bOnlyTail)
313   Возвращает nullptr
316 Объявляет — UE::Mutable::Private::Ptr<ASTOp> newSource;
317 Записывает в InitialSource значение Root->Source.child()
321 Если (!Root->bPreventSplitTail)
324   Объявляет — UE::Mutable::Private::Ptr<ASTOpImageMipmap> newMip = UE::Mutable::Private::Clone<ASTOpImageMipmap>(Root);
325   Записывает в newMip->Levels значение Root->BlockLevels
326   Записывает в newMip->BlockLevels значение Root->BlockLevels
327   Записывает в newMip->bOnlyTail значение false
328   Записывает в newMip->bPreventSplitTail значение true
331   Объявляет — UE::Mutable::Private::Ptr<ASTOpImageMipmap> topMipOp = UE::Mutable::Private::Clone<ASTOpImageMipmap>(Root);
332   Записывает в topMipOp->bOnlyTail значение true
333   Записывает в topMipOp->bPreventSplitTail значение true
336   Записывает в topMipOp->Source значение Visit(InitialSource, newMip.get())
338   Записывает в newSource значение topMipOp
340 Иначе
343   Записывает в newSource значение Visit(InitialSource, Root)
346 Записывает в Root значение nullptr
349 Если (newSource != InitialSource)
351   Возвращает newSource
354 Возвращает nullptr
```

<a id="sym-530558"></a>

## UE::Mutable::Private::Sink_ImageMipmapAST::Visit

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageMipmap.cpp, строка 361 · function

```
UE::Mutable::Private::Ptr<ASTOp> UE::Mutable::Private::Sink_ImageMipmapAST::Visit(UE::Mutable::Private::Ptr<ASTOp> at,const ASTOpImageMipmap * currentMipmapOp)
```

AST · строки 361–536

```
363 Если (!at)
363   Возвращает nullptr
366 Объявляет — const Ptr<ASTOp>* Cached = OldToNew.Find({ at,currentMipmapOp });
367 Если (Cached)
369   Возвращает *Cached
372 Объявляет — UE::Mutable::Private::Ptr<ASTOp> newAt = at;
373 Выбор ветви — switch (at->GetOpType())
376   Ветка EOpType::IM_CONDITIONAL
379     Объявляет — Ptr<ASTOpConditional> newOp = UE::Mutable::Private::Clone<ASTOpConditional>(at);
380     Записывает в newOp->yes значение Visit(newOp->yes.child(), currentMipmapOp)
381     Записывает в newOp->no значение Visit(newOp->no.child(), currentMipmapOp)
382     Записывает в newAt значение newOp
383     Выходит из ближайшего цикла или switch — break;
386   Ветка EOpType::IM_SWITCH
389     Объявляет — Ptr<ASTOpSwitch> newOp = UE::Mutable::Private::Clone<ASTOpSwitch>(at);
390     Записывает в newOp->Default значение Visit(newOp->Default.child(), currentMipmapOp)
391     Перебор — for (ASTOpSwitch::FCase& c : newOp->Cases)
393       Записывает в c.Branch значение Visit(c.Branch.child(), currentMipmapOp)
395     Записывает в newAt значение newOp
396     Выходит из ближайшего цикла или switch — break;
399   Ветка EOpType::IM_COMPOSE
401     Объявляет — const ASTOpImageCompose* typedAt = static_cast<const ASTOpImageCompose*>(at.get());
402     Если (!currentMipmapOp->bOnlyTail && // Don't move the mipmapping if we are composing with a mask. // TODO: allow mipmapping in the masks, RLE formats, etc. !typedAt->Mask )
409       Объявляет — Ptr<ASTOpImageCompose> newOp = UE::Mutable::Private::Clone<ASTOpImageCompose>(at);
411       Объявляет — Ptr<ASTOp> baseOp = newOp->Base.child();
412       Записывает в newOp->Base значение Visit(baseOp, currentMipmapOp)
414       Объявляет — Ptr<ASTOp> blockOp = newOp->BlockImage.child();
415       Записывает в newOp->BlockImage значение Visit(blockOp, currentMipmapOp)
417       Записывает в newAt значение newOp
420     Выходит из ближайшего цикла или switch — break;
423   Ветка EOpType::IM_MULTICOMPOSE
425     Объявляет — const ASTOpImageMultiCompose* typedAt = static_cast<const ASTOpImageMultiCompose*>(at.get());
426     Если (!currentMipmapOp->bOnlyTail //&& // Don't move the mipmapping if we are composing with a mask. // TODO: allow mipmapping in the masks, RLE formats, etc. //!typedAt->Mask )
433       Объявляет — Ptr<ASTOpImageMultiCompose> NewOp = UE::Mutable::Private::Clone<ASTOpImageMultiCompose>(at);
435       Объявляет — Ptr<ASTOp> BaseOp = NewOp->Base.child();
436       Записывает в NewOp->Base значение Visit(BaseOp, currentMipmapOp)
438       Объявляет — Ptr<ASTOp> SourceImageOp = NewOp->SourceImage.child();
439       Записывает в NewOp->SourceImage значение Visit(SourceImageOp, currentMipmapOp)
441       Записывает в newAt значение NewOp
444     Выходит из ближайшего цикла или switch — break;
447   Ветка EOpType::IM_PATCH
449     Если (!currentMipmapOp->bOnlyTail)
456       Объявляет — const ASTOpImagePatch* typedSource = static_cast<const ASTOpImagePatch*>(at.get());
457       Объявляет — Ptr<ASTOp> rectOp = typedSource->patch.child();
458       Объявляет — ASTOp::FGetImageDescContext context;
459       Объявляет — FImageDesc patchDesc = rectOp->GetImageDesc(false, &context);
462       Объявляет — uint8 PatchBlockLevels = 0;
464       Объявляет — uint16 minX = typedSource->location[0];
465       Объявляет — uint16 minY = typedSource->location[1];
466       Объявляет — uint16 sizeX = patchDesc.m_size[0];
467       Объявляет — uint16 sizeY = patchDesc.m_size[1];
468       Цикл с условием — while (minX && minY && sizeX && sizeY && minX % 2 == 0 && minY % 2 == 0 && sizeX % 2 == 0 && sizeY % 2 == 0)
472         Операция — PatchBlockLevels++
473         Обновляет minX операцией /= с 2
474         Обновляет minY операцией /= с 2
475         Обновляет sizeX операцией /= с 2
476         Обновляет sizeY операцией /= с 2
480       Если (currentMipmapOp->Levels!= PatchBlockLevels || currentMipmapOp->BlockLevels!= PatchBlockLevels)
482         Объявляет — UE::Mutable::Private::Ptr<ASTOpImageMipmap> newMip = UE::Mutable::Private::Clone<ASTOpImageMipmap>(currentMipmapOp);
483         Записывает в newMip->Levels значение PatchBlockLevels
484         Записывает в newMip->BlockLevels значение PatchBlockLevels
485         Записывает в newMip->bOnlyTail значение false
487         Объявляет — Ptr<ASTOpImagePatch> newOp = UE::Mutable::Private::Clone<ASTOpImagePatch>(at);
488         Записывает в newOp->base значение Visit(newOp->base.child(), newMip.get())
489         Записывает в newOp->patch значение Visit(newOp->patch.child(), newMip.get())
490         Записывает в newAt значение newOp
492         Если (currentMipmapOp->Levels != currentMipmapOp->BlockLevels // If the current levels are all of them, we will want to rebuild the mips after patch. // This happens if ignoring layouts, in which case there is no top-most mipmap to ensure the tail already. || currentMipmapOp->BlockLevels == 0 )
499           Объявляет — UE::Mutable::Private::Ptr<ASTOpImageMipmap> topMipOp = UE::Mutable::Private::Clone<ASTOpImageMipmap>(currentMipmapOp);
500           Записывает в topMipOp->Source значение newOp
501           Записывает в topMipOp->bOnlyTail значение true
502           Записывает в newAt значение topMipOp
505       Иначе
508         Объявляет — Ptr<ASTOpImagePatch> newOp = UE::Mutable::Private::Clone<ASTOpImagePatch>(at);
509         Записывает в newOp->base значение Visit(newOp->base.child(), currentMipmapOp)
510         Записывает в newOp->patch значение Visit(newOp->patch.child(), currentMipmapOp)
511         Записывает в newAt значение newOp
515     Выходит из ближайшего цикла или switch — break;
518   Ветка default
519     Выходит из ближайшего цикла или switch — break;
523 Если (at == newAt && at != InitialSource)
525   Объявляет — UE::Mutable::Private::Ptr<ASTOpImageMipmap> newOp = UE::Mutable::Private::Clone<ASTOpImageMipmap>(currentMipmapOp);
526   Вызывает check(newOp->GetOpType() == EOpType::IM_MIPMAP)
528   Записывает в newOp->Source значение at
530   Записывает в newAt значение newOp
533 Вызывает OldToNew.Add({ at,currentMipmapOp }, newAt)
535 Возвращает newAt
```

<a id="sym-530559"></a>

## UE::Mutable::Private::ASTOpImageMipmap::ASTOpImageMipmap

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageMipmap.h, строка 40 · prototype

```
UE::Mutable::Private::ASTOpImageMipmap::ASTOpImageMipmap()
```

[Разбор связанной реализации](symbols-0531.md#sym-530543)

<a id="sym-530560"></a>

## UE::Mutable::Private::ASTOpImageMipmap::ASTOpImageMipmap

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageMipmap.h, строка 41 · prototype

```
UE::Mutable::Private::ASTOpImageMipmap::ASTOpImageMipmap(const ASTOpImageMipmap &)
```

Явное объявление · строки 41–41

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-530561"></a>

## UE::Mutable::Private::ASTOpImageMipmap::~ASTOpImageMipmap

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageMipmap.h, строка 42 · prototype

```
UE::Mutable::Private::ASTOpImageMipmap::~ASTOpImageMipmap()
```

[Разбор связанной реализации](symbols-0531.md#sym-530544)

<a id="sym-530562"></a>

## UE::Mutable::Private::ASTOpImageMipmap::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageMipmap.h, строка 44 · function

```
EOpType UE::Mutable::Private::ASTOpImageMipmap::GetOpType() const
```

AST · строки 44–44

```
44 Возвращает EOpType::IM_MIPMAP
```

<a id="sym-530563"></a>

## UE::Mutable::Private::ASTOpImageMipmap::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageMipmap.h, строка 45 · prototype

```
uint32 UE::Mutable::Private::ASTOpImageMipmap::Hash() const
```

[Разбор связанной реализации](symbols-0531.md#sym-530546)

<a id="sym-530564"></a>

## UE::Mutable::Private::ASTOpImageMipmap::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageMipmap.h, строка 46 · prototype

```
bool UE::Mutable::Private::ASTOpImageMipmap::IsEqual(const ASTOp & otherUntyped) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530545)

<a id="sym-530565"></a>

## UE::Mutable::Private::ASTOpImageMipmap::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageMipmap.h, строка 47 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpImageMipmap::Clone(MapChildFuncRef mapChild) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530547)

<a id="sym-530566"></a>

## UE::Mutable::Private::ASTOpImageMipmap::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageMipmap.h, строка 48 · prototype

```
void UE::Mutable::Private::ASTOpImageMipmap::ForEachChild(const TFunctionRef<void (ASTChild &)>)
```

[Разбор связанной реализации](symbols-0531.md#sym-530548)

<a id="sym-530567"></a>

## UE::Mutable::Private::ASTOpImageMipmap::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageMipmap.h, строка 49 · prototype

```
void UE::Mutable::Private::ASTOpImageMipmap::Link(FProgram & program,FLinkerOptions * Options)
```

[Разбор связанной реализации](symbols-0531.md#sym-530549)

<a id="sym-530568"></a>

## UE::Mutable::Private::ASTOpImageMipmap::OptimiseSemantic

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageMipmap.h, строка 50 · prototype

```
UE::Mutable::Private::Ptr<ASTOp> UE::Mutable::Private::ASTOpImageMipmap::OptimiseSemantic(const FModelOptimizationOptions & options,int32 Pass) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530550)

<a id="sym-530569"></a>

## UE::Mutable::Private::ASTOpImageMipmap::OptimiseSink

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageMipmap.h, строка 51 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpImageMipmap::OptimiseSink(const FModelOptimizationOptions & options,FOptimizeSinkContext & context) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530551)

<a id="sym-530570"></a>

## UE::Mutable::Private::ASTOpImageMipmap::GetImageDesc

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageMipmap.h, строка 52 · prototype

```
FImageDesc UE::Mutable::Private::ASTOpImageMipmap::GetImageDesc(bool returnBestOption,FGetImageDescContext * context) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530552)

<a id="sym-530571"></a>

## UE::Mutable::Private::ASTOpImageMipmap::GetLayoutBlockSize

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageMipmap.h, строка 53 · prototype

```
void UE::Mutable::Private::ASTOpImageMipmap::GetLayoutBlockSize(int * pBlockX,int * pBlockY)
```

[Разбор связанной реализации](symbols-0531.md#sym-530553)

<a id="sym-530572"></a>

## UE::Mutable::Private::ASTOpImageMipmap::IsImagePlainConstant

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageMipmap.h, строка 54 · prototype

```
bool UE::Mutable::Private::ASTOpImageMipmap::IsImagePlainConstant(FVector4f & color) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530554)

<a id="sym-530573"></a>

## UE::Mutable::Private::ASTOpImageMipmap::GetImageSizeExpression

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageMipmap.h, строка 55 · prototype

```
Ptr<ImageSizeExpression> UE::Mutable::Private::ASTOpImageMipmap::GetImageSizeExpression() const
```

[Разбор связанной реализации](symbols-0531.md#sym-530555)

<a id="sym-530574"></a>

## UE::Mutable::Private::ASTOpImageMipmap::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageMipmap.h, строка 56 · prototype

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpImageMipmap::GetSourceDataDescriptor(FGetSourceDataDescriptorContext *) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530556)

<a id="sym-530575"></a>

## UE::Mutable::Private::ASTOpImageMultiCompose::ASTOpImageMultiCompose

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageMultiCompose.cpp, строка 23 · function

```
UE::Mutable::Private::ASTOpImageMultiCompose::ASTOpImageMultiCompose()
```

AST · строки 23–29

```
24 Инициализирует — : Layout(this) , Base(this) , SourceLayout(this) , SourceImage(this)
28 Пустое тело функции.
```

<a id="sym-530576"></a>

## UE::Mutable::Private::ASTOpImageMultiCompose::~ASTOpImageMultiCompose

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageMultiCompose.cpp, строка 32 · function

```
UE::Mutable::Private::ASTOpImageMultiCompose::~ASTOpImageMultiCompose()
```

Передаёт управление ASTOp::RemoveChildren без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 32–36

```
35 Вызывает ASTOp::RemoveChildren()
```

<a id="sym-530577"></a>

## UE::Mutable::Private::ASTOpImageMultiCompose::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageMultiCompose.cpp, строка 39 · function

```
bool UE::Mutable::Private::ASTOpImageMultiCompose::IsEqual(const ASTOp & OtherUntyped) const
```

AST · строки 39–57

```
41 Если (OtherUntyped.GetOpType() == GetOpType())
43   Объявляет — const ASTOpImageMultiCompose* Other = static_cast<const ASTOpImageMultiCompose*>(&OtherUntyped);
44   Возвращает Layout == Other->Layout && Base == Other->Base && SourceLayout == Other->SourceLayout && SourceImage == Other->SourceImage && LayoutBlockSizeInPixelsX == Other->LayoutBlockSizeInPixelsX && LayoutBlockSizeInPixelsY == Other->LayoutBlockSizeInPixelsY && SourceSizeX == Other->SourceSizeX && SourceSizeY == Other->SourceSizeY
56 Возвращает false
```

<a id="sym-530578"></a>

## UE::Mutable::Private::ASTOpImageMultiCompose::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageMultiCompose.cpp, строка 60 · function

```
uint32 UE::Mutable::Private::ASTOpImageMultiCompose::Hash() const
```

AST · строки 60–70

```
62 Объявляет — uint32 Result = GetTypeHash(GetOpType());
64 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Layout))
65 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Base))
66 Записывает в Result значение HashCombineFast(Result, GetTypeHash(SourceLayout))
67 Записывает в Result значение HashCombineFast(Result, GetTypeHash(SourceImage))
69 Возвращает Result
```

<a id="sym-530579"></a>

## UE::Mutable::Private::ASTOpImageMultiCompose::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageMultiCompose.cpp, строка 73 · function

```
UE::Mutable::Private::Ptr<ASTOp> UE::Mutable::Private::ASTOpImageMultiCompose::Clone(MapChildFuncRef MapChild) const
```

AST · строки 73–88

```
75 Объявляет — UE::Mutable::Private::Ptr<ASTOpImageMultiCompose> Clone = new ASTOpImageMultiCompose();
76 Записывает в Clone->Layout значение MapChild(Layout.child())
77 Записывает в Clone->Base значение MapChild(Base.child())
78 Записывает в Clone->SourceLayout значение MapChild(SourceLayout.child())
79 Записывает в Clone->SourceImage значение MapChild(SourceImage.child())
81 Записывает в Clone->LayoutBlockSizeInPixelsX значение LayoutBlockSizeInPixelsX
82 Записывает в Clone->LayoutBlockSizeInPixelsY значение LayoutBlockSizeInPixelsY
84 Записывает в Clone->SourceSizeX значение SourceSizeX
85 Записывает в Clone->SourceSizeY значение SourceSizeY
87 Возвращает Clone
```

<a id="sym-530580"></a>

## UE::Mutable::Private::ASTOpImageMultiCompose::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageMultiCompose.cpp, строка 91 · function

```
void UE::Mutable::Private::ASTOpImageMultiCompose::ForEachChild(const TFunctionRef<void (ASTChild &)> Function)
```

AST · строки 91–97

```
93 Вызывает Function(Layout)
94 Вызывает Function(Base)
95 Вызывает Function(SourceLayout)
96 Вызывает Function(SourceImage)
```

<a id="sym-530581"></a>

## UE::Mutable::Private::ASTOpImageMultiCompose::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageMultiCompose.cpp, строка 100 · function

```
void UE::Mutable::Private::ASTOpImageMultiCompose::Link(FProgram & Program,FLinkerOptions *)
```

AST · строки 100–141

```
103 Если (!LinkedAddress)
105   Объявляет — FOperation::ImageMultiComposeArgs Args;
106   Вызывает FMemory::Memzero(Args)
108   Если (Layout)
110     Записывает в Args.Layout значение Layout->LinkedAddress
113   Если (Base)
115     Записывает в Args.Base значение Base->LinkedAddress
118   Если (SourceLayout)
120     Записывает в Args.SourceLayout значение SourceLayout->LinkedAddress
123   Если (SourceImage)
125     Записывает в Args.SourceImage значение SourceImage->LinkedAddress
128   Записывает в Args.LayoutBlockSizeInPixelsX значение LayoutBlockSizeInPixelsX
129   Записывает в Args.LayoutBlockSizeInPixelsY значение LayoutBlockSizeInPixelsY
131   Записывает в Args.SourceSizeX значение SourceSizeX
132   Записывает в Args.SourceSizeY значение SourceSizeY
134   Операция — ++Program.NumOps
135   Записывает в LinkedAddress значение MakeProgramAddress(GetOpType(), Program.ByteCode.Num())
137   Вызывает AppendCode(Program.ByteCode, GetOpType())
138   Вызывает AppendCode(Program.ByteCode, Args)
```

<a id="sym-530582"></a>

## UE::Mutable::Private::ASTOpImageMultiCompose::GetImageDesc

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageMultiCompose.cpp, строка 144 · function

```
FImageDesc UE::Mutable::Private::ASTOpImageMultiCompose::GetImageDesc(bool bReturnBestOption,FGetImageDescContext * Context) const
```

AST · строки 144–183

```
146 Объявляет — FImageDesc Result;
149 Объявляет — FGetImageDescContext LocalContext;
150 Если (!Context)
152   Записывает в Context значение &LocalContext
154 Иначе
157   Объявляет — FImageDesc* PtrValue = Context->m_results.Find(this);
158   Если (PtrValue)
160     Возвращает *PtrValue
165 Если (Base)
167   Записывает в Result значение Base->GetImageDesc(bReturnBestOption, Context)
170 Если (SourceImage)
172   Объявляет — FImageDesc SourceImageDesc = SourceImage->GetImageDesc(bReturnBestOption, Context);
173   Записывает в Result.m_format значение GetMostGenericFormat(Result.m_format, SourceImageDesc.m_format)
177 Если (Context)
179   Вызывает Context->m_results.Add(this, Result)
182 Возвращает Result
```

<a id="sym-530583"></a>

## UE::Mutable::Private::ASTOpImageMultiCompose::GetImageSizeExpression

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageMultiCompose.cpp, строка 186 · function

```
UE::Mutable::Private::Ptr<ImageSizeExpression> UE::Mutable::Private::ASTOpImageMultiCompose::GetImageSizeExpression() const
```

AST · строки 186–194

```
188 Если ( Base )
190   Возвращает Base->GetImageSizeExpression()
193 Возвращает nullptr
```

<a id="sym-530584"></a>

## UE::Mutable::Private::ASTOpImageMultiCompose::IsImagePlainConstant

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageMultiCompose.cpp, строка 197 · function

```
bool UE::Mutable::Private::ASTOpImageMultiCompose::IsImagePlainConstant(FVector4f & Color) const
```

AST · строки 197–214

```
199 Объявляет — bool bIsImagePlainConstant = false;
201 Если (SourceImage.child())
203   Записывает в bIsImagePlainConstant значение SourceImage->IsImagePlainConstant(Color)
206 Если (bIsImagePlainConstant && Base.child())
208   Объявляет — FVector4f BaseColor;
209   Записывает в bIsImagePlainConstant значение Base->IsImagePlainConstant(BaseColor)
210   Обновляет bIsImagePlainConstant операцией &= с (Color == BaseColor)
213 Возвращает bIsImagePlainConstant
```

<a id="sym-530585"></a>

## UE::Mutable::Private::ASTOpImageMultiCompose::GetLayoutBlockSize

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageMultiCompose.cpp, строка 217 · function

```
void UE::Mutable::Private::ASTOpImageMultiCompose::GetLayoutBlockSize(int32 * BlockX,int32 * BlockY)
```

AST · строки 217–231

```
220 Если (Base)
222   Вызывает Base->GetLayoutBlockSize(BlockX, BlockY)
226 Если (*BlockX == 0)
228   Записывает в *BlockX значение static_cast<int32>(LayoutBlockSizeInPixelsX)
229   Записывает в *BlockY значение static_cast<int32>(LayoutBlockSizeInPixelsY)
```

<a id="sym-530586"></a>

## UE::Mutable::Private::ASTOpImageMultiCompose::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageMultiCompose.cpp, строка 234 · function

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpImageMultiCompose::GetSourceDataDescriptor(FGetSourceDataDescriptorContext * Context) const
```

AST · строки 234–274

```
237 Объявляет — TUniquePtr<FGetSourceDataDescriptorContext> LocalContext;
238 Если (!Context)
240   Вызывает LocalContext.Reset(new FGetSourceDataDescriptorContext)
241   Записывает в Context значение LocalContext.Get()
244 Объявляет — FSourceDataDescriptor* Found = Context->Cache.Find(this);
245 Если (Found)
247   Возвращает *Found
251 Объявляет — FSourceDataDescriptor Result;
253 Если (Base)
255   Объявляет — FSourceDataDescriptor SourceDesc = Base->GetSourceDataDescriptor(Context);
256   Вызывает Result.CombineWith(SourceDesc)
259 Если (SourceImage)
261   Объявляет — FSourceDataDescriptor SourceDesc = SourceImage->GetSourceDataDescriptor(Context);
262   Вызывает Result.CombineWith(SourceDesc)
271 Вызывает Context->Cache.Add(this, Result)
273 Возвращает Result
```

<a id="sym-530587"></a>

## UE::Mutable::Private::ASTOpImageMultiCompose::ASTOpImageMultiCompose

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageMultiCompose.h, строка 35 · prototype

```
UE::Mutable::Private::ASTOpImageMultiCompose::ASTOpImageMultiCompose()
```

[Разбор связанной реализации](symbols-0531.md#sym-530575)

<a id="sym-530588"></a>

## UE::Mutable::Private::ASTOpImageMultiCompose::ASTOpImageMultiCompose

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageMultiCompose.h, строка 36 · prototype

```
UE::Mutable::Private::ASTOpImageMultiCompose::ASTOpImageMultiCompose(const ASTOpImageMultiCompose &)
```

Явное объявление · строки 36–36

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-530589"></a>

## UE::Mutable::Private::ASTOpImageMultiCompose::~ASTOpImageMultiCompose

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageMultiCompose.h, строка 37 · prototype

```
UE::Mutable::Private::ASTOpImageMultiCompose::~ASTOpImageMultiCompose()
```

[Разбор связанной реализации](symbols-0531.md#sym-530576)

<a id="sym-530590"></a>

## UE::Mutable::Private::ASTOpImageMultiCompose::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageMultiCompose.h, строка 39 · function

```
EOpType UE::Mutable::Private::ASTOpImageMultiCompose::GetOpType() const
```

AST · строки 39–39

```
39 Возвращает EOpType::IM_MULTICOMPOSE
```

<a id="sym-530591"></a>

## UE::Mutable::Private::ASTOpImageMultiCompose::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageMultiCompose.h, строка 40 · prototype

```
uint32 UE::Mutable::Private::ASTOpImageMultiCompose::Hash() const
```

[Разбор связанной реализации](symbols-0531.md#sym-530578)

<a id="sym-530592"></a>

## UE::Mutable::Private::ASTOpImageMultiCompose::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageMultiCompose.h, строка 41 · prototype

```
bool UE::Mutable::Private::ASTOpImageMultiCompose::IsEqual(const ASTOp & otherUntyped) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530577)

<a id="sym-530593"></a>

## UE::Mutable::Private::ASTOpImageMultiCompose::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageMultiCompose.h, строка 42 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpImageMultiCompose::Clone(MapChildFuncRef mapChild) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530579)

<a id="sym-530594"></a>

## UE::Mutable::Private::ASTOpImageMultiCompose::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageMultiCompose.h, строка 43 · prototype

```
void UE::Mutable::Private::ASTOpImageMultiCompose::ForEachChild(const TFunctionRef<void (ASTChild &)>)
```

[Разбор связанной реализации](symbols-0531.md#sym-530580)

<a id="sym-530595"></a>

## UE::Mutable::Private::ASTOpImageMultiCompose::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageMultiCompose.h, строка 44 · prototype

```
void UE::Mutable::Private::ASTOpImageMultiCompose::Link(FProgram & program,FLinkerOptions * Options)
```

[Разбор связанной реализации](symbols-0531.md#sym-530581)

<a id="sym-530596"></a>

## UE::Mutable::Private::ASTOpImageMultiCompose::GetImageDesc

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageMultiCompose.h, строка 47 · prototype

```
FImageDesc UE::Mutable::Private::ASTOpImageMultiCompose::GetImageDesc(bool returnBestOption,FGetImageDescContext * context) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530582)

Комментарий исходника

```
virtual Ptr<ASTOp> OptimiseSink(const FModelOptimizationOptions& options, FOptimizeSinkContext& context) const override;
virtual Ptr<ASTOp> OptimiseSemantic(const FModelOptimizationOptions& options, int32 Pass) const override;
```

<a id="sym-530597"></a>

## UE::Mutable::Private::ASTOpImageMultiCompose::GetLayoutBlockSize

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageMultiCompose.h, строка 48 · prototype

```
void UE::Mutable::Private::ASTOpImageMultiCompose::GetLayoutBlockSize(int32 * OutBlockX,int32 * OutBlockY)
```

[Разбор связанной реализации](symbols-0531.md#sym-530585)

<a id="sym-530598"></a>

## UE::Mutable::Private::ASTOpImageMultiCompose::IsImagePlainConstant

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageMultiCompose.h, строка 49 · prototype

```
bool UE::Mutable::Private::ASTOpImageMultiCompose::IsImagePlainConstant(FVector4f & OutColor) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530584)

<a id="sym-530599"></a>

## UE::Mutable::Private::ASTOpImageMultiCompose::GetImageSizeExpression

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageMultiCompose.h, строка 50 · prototype

```
Ptr<ImageSizeExpression> UE::Mutable::Private::ASTOpImageMultiCompose::GetImageSizeExpression() const
```

[Разбор связанной реализации](symbols-0531.md#sym-530583)

<a id="sym-530600"></a>

## UE::Mutable::Private::ASTOpImageMultiCompose::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageMultiCompose.h, строка 51 · prototype

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpImageMultiCompose::GetSourceDataDescriptor(FGetSourceDataDescriptorContext *) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530586)

<a id="sym-530601"></a>

## UE::Mutable::Private::ASTOpImageMultiLayer::ASTOpImageMultiLayer

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageMultiLayer.cpp, строка 16 · function

```
UE::Mutable::Private::ASTOpImageMultiLayer::ASTOpImageMultiLayer()
```

AST · строки 16–22

```
17 Инициализирует — : base(this) , blend(this) , mask(this) , range(this, nullptr, FString(), FString())
21 Пустое тело функции.
```

<a id="sym-530602"></a>

## UE::Mutable::Private::ASTOpImageMultiLayer::~ASTOpImageMultiLayer

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageMultiLayer.cpp, строка 26 · function

```
UE::Mutable::Private::ASTOpImageMultiLayer::~ASTOpImageMultiLayer()
```

Передаёт управление ASTOp::RemoveChildren без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 26–30

```
29 Вызывает ASTOp::RemoveChildren()
```

<a id="sym-530603"></a>

## UE::Mutable::Private::ASTOpImageMultiLayer::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageMultiLayer.cpp, строка 34 · function

```
bool UE::Mutable::Private::ASTOpImageMultiLayer::IsEqual(const ASTOp & InOtherUntyped) const
```

AST · строки 34–49

```
36 Если (InOtherUntyped.GetOpType()==GetOpType())
38   Объявляет — const ASTOpImageMultiLayer* Other = static_cast<const ASTOpImageMultiLayer*>(&InOtherUntyped);
39   Возвращает base == Other->base && blend == Other->blend && mask == Other->mask && range == Other->range && blendType == Other->blendType && blendTypeAlpha == Other->blendTypeAlpha && BlendAlphaSourceChannel == Other->BlendAlphaSourceChannel && bUseMaskFromBlended == Other->bUseMaskFromBlended
48 Возвращает false
```

<a id="sym-530604"></a>

## UE::Mutable::Private::ASTOpImageMultiLayer::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageMultiLayer.cpp, строка 53 · function

```
uint32 UE::Mutable::Private::ASTOpImageMultiLayer::Hash() const
```

AST · строки 53–62

```
55 Объявляет — uint32 Result = GetTypeHash(GetOpType());
57 Записывает в Result значение HashCombineFast(Result, GetTypeHash(base))
58 Записывает в Result значение HashCombineFast(Result, GetTypeHash(blend))
59 Записывает в Result значение HashCombineFast(Result, GetTypeHash(mask))
61 Возвращает Result
```

<a id="sym-530605"></a>

## UE::Mutable::Private::ASTOpImageMultiLayer::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageMultiLayer.cpp, строка 66 · function

```
UE::Mutable::Private::Ptr<ASTOp> UE::Mutable::Private::ASTOpImageMultiLayer::Clone(MapChildFuncRef mapChild) const
```

AST · строки 66–80

```
68 Объявляет — Ptr<ASTOpImageMultiLayer> n = new ASTOpImageMultiLayer();
69 Записывает в n->base значение mapChild(base.child())
70 Записывает в n->blend значение mapChild(blend.child())
71 Записывает в n->mask значение mapChild(mask.child())
72 Записывает в n->range.rangeName значение range.rangeName
73 Записывает в n->range.rangeUID значение range.rangeUID
74 Записывает в n->range.rangeSize значение mapChild(range.rangeSize.child())
75 Записывает в n->blendType значение blendType
76 Записывает в n->blendTypeAlpha значение blendTypeAlpha
77 Записывает в n->BlendAlphaSourceChannel значение BlendAlphaSourceChannel
78 Записывает в n->bUseMaskFromBlended значение bUseMaskFromBlended
79 Возвращает n
```

<a id="sym-530606"></a>

## UE::Mutable::Private::ASTOpImageMultiLayer::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageMultiLayer.cpp, строка 84 · function

```
void UE::Mutable::Private::ASTOpImageMultiLayer::ForEachChild(const TFunctionRef<void (ASTChild &)> f)
```

AST · строки 84–90

```
86 Вызывает f(base)
87 Вызывает f(blend)
88 Вызывает f(mask)
89 Вызывает f(range.rangeSize)
```

<a id="sym-530607"></a>

## UE::Mutable::Private::ASTOpImageMultiLayer::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageMultiLayer.cpp, строка 94 · function

```
void UE::Mutable::Private::ASTOpImageMultiLayer::Link(FProgram & Program,FLinkerOptions *)
```

AST · строки 94–133

```
97 Если (!LinkedAddress)
99   Объявляет — FOperation::ImageMultiLayerArgs Args;
100   Вызывает FMemory::Memzero(Args)
102   Записывает в Args.blendType значение (uint8)blendType
103   Записывает в Args.blendTypeAlpha значение (uint8)blendTypeAlpha
104   Записывает в Args.BlendAlphaSourceChannel значение BlendAlphaSourceChannel
105   Записывает в Args.bUseMaskFromBlended значение bUseMaskFromBlended
107   Если (base)
109     Записывает в Args.base значение base->LinkedAddress
112   Если (blend)
114     Записывает в Args.blended значение blend->LinkedAddress
117   Если (mask)
119     Записывает в Args.mask значение mask->LinkedAddress
122   Если (range.rangeSize)
124     Вызывает LinkRange(Program, range, Args.rangeSize, Args.rangeId)
127   Операция — ++Program.NumOps
128   Записывает в LinkedAddress значение MakeProgramAddress(GetOpType(), Program.ByteCode.Num())
130   Вызывает AppendCode(Program.ByteCode, GetOpType())
131   Вызывает AppendCode(Program.ByteCode, Args)
```

<a id="sym-530608"></a>

## UE::Mutable::Private::ASTOpImageMultiLayer::GetImageDesc

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageMultiLayer.cpp, строка 137 · function

```
FImageDesc UE::Mutable::Private::ASTOpImageMultiLayer::GetImageDesc(bool returnBestOption,FGetImageDescContext * context) const
```

AST · строки 137–171

```
139 Объявляет — FImageDesc res;
142 Объявляет — FGetImageDescContext localContext;
143 Если (!context)
145   Записывает в context значение &localContext
147 Иначе
150   Объявляет — FImageDesc* PtrValue = context->m_results.Find(this);
151   Если (PtrValue)
153     Возвращает *PtrValue
158 Если (base)
160   Записывает в res значение base->GetImageDesc(returnBestOption, context)
165 Если (context)
167   Вызывает context->m_results.Add(this, res)
170 Возвращает res
```

<a id="sym-530609"></a>

## UE::Mutable::Private::ASTOpImageMultiLayer::GetLayoutBlockSize

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageMultiLayer.cpp, строка 175 · function

```
void UE::Mutable::Private::ASTOpImageMultiLayer::GetLayoutBlockSize(int * pBlockX,int * pBlockY)
```

AST · строки 175–181

```
177 Если (base)
179   Вызывает base->GetLayoutBlockSize(pBlockX, pBlockY)
```

<a id="sym-530610"></a>

## UE::Mutable::Private::ASTOpImageMultiLayer::GetImageSizeExpression

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageMultiLayer.cpp, строка 185 · function

```
UE::Mutable::Private::Ptr<ImageSizeExpression> UE::Mutable::Private::ASTOpImageMultiLayer::GetImageSizeExpression() const
```

AST · строки 185–193

```
187 Если (base)
189   Возвращает base->GetImageSizeExpression()
192 Возвращает nullptr
```

<a id="sym-530611"></a>

## UE::Mutable::Private::ASTOpImageMultiLayer::ASTOpImageMultiLayer

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageMultiLayer.h, строка 43 · prototype

```
UE::Mutable::Private::ASTOpImageMultiLayer::ASTOpImageMultiLayer()
```

[Разбор связанной реализации](symbols-0531.md#sym-530601)

<a id="sym-530612"></a>

## UE::Mutable::Private::ASTOpImageMultiLayer::ASTOpImageMultiLayer

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageMultiLayer.h, строка 44 · prototype

```
UE::Mutable::Private::ASTOpImageMultiLayer::ASTOpImageMultiLayer(const ASTOpImageMultiLayer &)
```

Явное объявление · строки 44–44

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-530613"></a>

## UE::Mutable::Private::ASTOpImageMultiLayer::~ASTOpImageMultiLayer

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageMultiLayer.h, строка 45 · prototype

```
UE::Mutable::Private::ASTOpImageMultiLayer::~ASTOpImageMultiLayer()
```

[Разбор связанной реализации](symbols-0531.md#sym-530602)

<a id="sym-530614"></a>

## UE::Mutable::Private::ASTOpImageMultiLayer::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageMultiLayer.h, строка 47 · function

```
EOpType UE::Mutable::Private::ASTOpImageMultiLayer::GetOpType() const
```

AST · строки 47–47

```
47 Возвращает EOpType::IM_MULTILAYER
```

<a id="sym-530615"></a>

## UE::Mutable::Private::ASTOpImageMultiLayer::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageMultiLayer.h, строка 48 · prototype

```
uint32 UE::Mutable::Private::ASTOpImageMultiLayer::Hash() const
```

[Разбор связанной реализации](symbols-0531.md#sym-530604)

<a id="sym-530616"></a>

## UE::Mutable::Private::ASTOpImageMultiLayer::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageMultiLayer.h, строка 49 · prototype

```
bool UE::Mutable::Private::ASTOpImageMultiLayer::IsEqual(const ASTOp & otherUntyped) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530603)

<a id="sym-530617"></a>

## UE::Mutable::Private::ASTOpImageMultiLayer::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageMultiLayer.h, строка 50 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpImageMultiLayer::Clone(MapChildFuncRef mapChild) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530605)

<a id="sym-530618"></a>

## UE::Mutable::Private::ASTOpImageMultiLayer::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageMultiLayer.h, строка 51 · prototype

```
void UE::Mutable::Private::ASTOpImageMultiLayer::ForEachChild(const TFunctionRef<void (ASTChild &)>)
```

[Разбор связанной реализации](symbols-0531.md#sym-530606)

<a id="sym-530619"></a>

## UE::Mutable::Private::ASTOpImageMultiLayer::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageMultiLayer.h, строка 52 · prototype

```
void UE::Mutable::Private::ASTOpImageMultiLayer::Link(FProgram & program,FLinkerOptions * Options)
```

[Разбор связанной реализации](symbols-0531.md#sym-530607)

<a id="sym-530620"></a>

## UE::Mutable::Private::ASTOpImageMultiLayer::GetImageDesc

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageMultiLayer.h, строка 53 · prototype

```
FImageDesc UE::Mutable::Private::ASTOpImageMultiLayer::GetImageDesc(bool returnBestOption,FGetImageDescContext * context) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530608)

<a id="sym-530621"></a>

## UE::Mutable::Private::ASTOpImageMultiLayer::GetLayoutBlockSize

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageMultiLayer.h, строка 54 · prototype

```
void UE::Mutable::Private::ASTOpImageMultiLayer::GetLayoutBlockSize(int * pBlockX,int * pBlockY)
```

[Разбор связанной реализации](symbols-0531.md#sym-530609)

<a id="sym-530622"></a>

## UE::Mutable::Private::ASTOpImageMultiLayer::GetImageSizeExpression

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageMultiLayer.h, строка 55 · prototype

```
Ptr<ImageSizeExpression> UE::Mutable::Private::ASTOpImageMultiLayer::GetImageSizeExpression() const
```

[Разбор связанной реализации](symbols-0531.md#sym-530610)

<a id="sym-530623"></a>

## UE::Mutable::Private::ASTOpImageNormalComposite::ASTOpImageNormalComposite

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageNormalComposite.cpp, строка 17 · function

```
UE::Mutable::Private::ASTOpImageNormalComposite::ASTOpImageNormalComposite()
```

AST · строки 17–23

```
18 Инициализирует — : Base(this) , Normal(this) , Mode(ECompositeImageMode::CIM_Disabled) , Power(1.0f)
22 Пустое тело функции.
```

<a id="sym-530624"></a>

## UE::Mutable::Private::ASTOpImageNormalComposite::~ASTOpImageNormalComposite

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageNormalComposite.cpp, строка 26 · function

```
UE::Mutable::Private::ASTOpImageNormalComposite::~ASTOpImageNormalComposite()
```

Передаёт управление ASTOp::RemoveChildren без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 26–30

```
29 Вызывает ASTOp::RemoveChildren()
```

<a id="sym-530625"></a>

## UE::Mutable::Private::ASTOpImageNormalComposite::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageNormalComposite.cpp, строка 33 · function

```
bool UE::Mutable::Private::ASTOpImageNormalComposite::IsEqual(const ASTOp & OtherUntyped) const
```

AST · строки 33–45

```
35 Если (OtherUntyped.GetOpType()==GetOpType())
37   Объявляет — const ASTOpImageNormalComposite* Other = static_cast<const ASTOpImageNormalComposite*>(&OtherUntyped);
38   Возвращает Base == Other->Base && Normal == Other->Normal && Power == Other->Power && Mode == Other->Mode
44 Возвращает false
```

<a id="sym-530626"></a>

## UE::Mutable::Private::ASTOpImageNormalComposite::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageNormalComposite.cpp, строка 48 · function

```
uint32 UE::Mutable::Private::ASTOpImageNormalComposite::Hash() const
```

AST · строки 48–56

```
50 Объявляет — uint32 Result = GetTypeHash(GetOpType());
52 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Base))
53 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Normal))
55 Возвращает Result
```

<a id="sym-530627"></a>

## UE::Mutable::Private::ASTOpImageNormalComposite::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageNormalComposite.cpp, строка 59 · function

```
UE::Mutable::Private::Ptr<ASTOp> UE::Mutable::Private::ASTOpImageNormalComposite::Clone(MapChildFuncRef mapChild) const
```

AST · строки 59–68

```
61 Объявляет — Ptr<ASTOpImageNormalComposite> N = new ASTOpImageNormalComposite();
62 Записывает в N->Base значение mapChild(Base.child())
63 Записывает в N->Normal значение mapChild(Normal.child())
64 Записывает в N->Mode значение Mode
65 Записывает в N->Power значение Power
67 Возвращает N
```

<a id="sym-530628"></a>

## UE::Mutable::Private::ASTOpImageNormalComposite::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageNormalComposite.cpp, строка 71 · function

```
void UE::Mutable::Private::ASTOpImageNormalComposite::ForEachChild(const TFunctionRef<void (ASTChild &)> f)
```

AST · строки 71–75

```
73 Вызывает f(Base)
74 Вызывает f(Normal)
```

<a id="sym-530629"></a>

## UE::Mutable::Private::ASTOpImageNormalComposite::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageNormalComposite.cpp, строка 78 · function

```
void UE::Mutable::Private::ASTOpImageNormalComposite::Link(FProgram & Program,FLinkerOptions *)
```

AST · строки 78–106

```
81 Если (!LinkedAddress)
83   Объявляет — FOperation::ImageNormalCompositeArgs Args;
84   Вызывает FMemory::Memzero(Args)
86   Если (Base)
88     Записывает в Args.base значение Base->LinkedAddress
91   Если (Normal)
93     Записывает в Args.normal значение Normal->LinkedAddress
96   Записывает в Args.power значение Power
97   Записывает в Args.mode значение Mode
99   Операция — ++Program.NumOps
100   Записывает в LinkedAddress значение MakeProgramAddress(GetOpType(), Program.ByteCode.Num())
102   Вызывает AppendCode(Program.ByteCode, GetOpType())
103   Вызывает AppendCode(Program.ByteCode, Args)
```

<a id="sym-530630"></a>

## UE::Mutable::Private::ASTOpImageNormalComposite::GetImageDesc

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageNormalComposite.cpp, строка 109 · function

```
FImageDesc UE::Mutable::Private::ASTOpImageNormalComposite::GetImageDesc(bool returnBestOption,FGetImageDescContext * context) const
```

AST · строки 109–140

```
111 Объявляет — FImageDesc res;
114 Объявляет — FGetImageDescContext localContext;
115 Если (!context)
117   Записывает в context значение &localContext
119 Иначе
122   Объявляет — FImageDesc* PtrValue = context->m_results.Find(this);
123   Если (PtrValue)
125     Возвращает *PtrValue
129 Если (Base)
131   Записывает в res значение Base->GetImageDesc(returnBestOption, context)
134 Если (context)
136   Вызывает context->m_results.Add(this, res)
139 Возвращает res
```

<a id="sym-530631"></a>

## UE::Mutable::Private::ASTOpImageNormalComposite::GetLayoutBlockSize

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageNormalComposite.cpp, строка 142 · function

```
void UE::Mutable::Private::ASTOpImageNormalComposite::GetLayoutBlockSize(int * pBlockX,int * pBlockY)
```

AST · строки 142–148

```
144 Если (Base)
146   Вызывает Base->GetLayoutBlockSize(pBlockX, pBlockY)
```

<a id="sym-530632"></a>

## UE::Mutable::Private::ASTOpImageNormalComposite::GetImageSizeExpression

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageNormalComposite.cpp, строка 150 · function

```
UE::Mutable::Private::Ptr<ImageSizeExpression> UE::Mutable::Private::ASTOpImageNormalComposite::GetImageSizeExpression() const
```

AST · строки 150–158

```
152 Если (Base)
154   Возвращает Base->GetImageSizeExpression()
157 Возвращает nullptr
```

<a id="sym-530633"></a>

## UE::Mutable::Private::ASTOpImageNormalComposite::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageNormalComposite.cpp, строка 161 · function

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpImageNormalComposite::GetSourceDataDescriptor(FGetSourceDataDescriptorContext * Context) const
```

AST · строки 161–195

```
164 Объявляет — TUniquePtr<FGetSourceDataDescriptorContext> LocalContext;
165 Если (!Context)
167   Вызывает LocalContext.Reset(new FGetSourceDataDescriptorContext)
168   Записывает в Context значение LocalContext.Get()
171 Объявляет — FSourceDataDescriptor* Found = Context->Cache.Find(this);
172 Если (Found)
174   Возвращает *Found
178 Объявляет — FSourceDataDescriptor Result;
180 Если (Base)
182   Объявляет — FSourceDataDescriptor SourceDesc = Base->GetSourceDataDescriptor(Context);
183   Вызывает Result.CombineWith(SourceDesc)
186 Если (Normal)
188   Объявляет — FSourceDataDescriptor SourceDesc = Normal->GetSourceDataDescriptor(Context);
189   Вызывает Result.CombineWith(SourceDesc)
192 Вызывает Context->Cache.Add(this, Result)
194 Возвращает Result
```

<a id="sym-530634"></a>

## UE::Mutable::Private::ASTOpImageNormalComposite::ASTOpImageNormalComposite

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageNormalComposite.h, строка 26 · prototype

```
UE::Mutable::Private::ASTOpImageNormalComposite::ASTOpImageNormalComposite()
```

[Разбор связанной реализации](symbols-0531.md#sym-530623)

<a id="sym-530635"></a>

## UE::Mutable::Private::ASTOpImageNormalComposite::ASTOpImageNormalComposite

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageNormalComposite.h, строка 27 · prototype

```
UE::Mutable::Private::ASTOpImageNormalComposite::ASTOpImageNormalComposite(const ASTOpImageNormalComposite &)
```

Явное объявление · строки 27–27

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-530636"></a>

## UE::Mutable::Private::ASTOpImageNormalComposite::~ASTOpImageNormalComposite

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageNormalComposite.h, строка 28 · prototype

```
UE::Mutable::Private::ASTOpImageNormalComposite::~ASTOpImageNormalComposite()
```

[Разбор связанной реализации](symbols-0531.md#sym-530624)

<a id="sym-530637"></a>

## UE::Mutable::Private::ASTOpImageNormalComposite::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageNormalComposite.h, строка 30 · function

```
EOpType UE::Mutable::Private::ASTOpImageNormalComposite::GetOpType() const
```

AST · строки 30–30

```
30 Возвращает EOpType::IM_NORMALCOMPOSITE
```

<a id="sym-530638"></a>

## UE::Mutable::Private::ASTOpImageNormalComposite::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageNormalComposite.h, строка 31 · prototype

```
uint32 UE::Mutable::Private::ASTOpImageNormalComposite::Hash() const
```

[Разбор связанной реализации](symbols-0531.md#sym-530626)

<a id="sym-530639"></a>

## UE::Mutable::Private::ASTOpImageNormalComposite::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageNormalComposite.h, строка 32 · prototype

```
bool UE::Mutable::Private::ASTOpImageNormalComposite::IsEqual(const ASTOp & otherUntyped) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530625)

<a id="sym-530640"></a>

## UE::Mutable::Private::ASTOpImageNormalComposite::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageNormalComposite.h, строка 33 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpImageNormalComposite::Clone(MapChildFuncRef mapChild) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530627)

<a id="sym-530641"></a>

## UE::Mutable::Private::ASTOpImageNormalComposite::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageNormalComposite.h, строка 34 · prototype

```
void UE::Mutable::Private::ASTOpImageNormalComposite::ForEachChild(const TFunctionRef<void (ASTChild &)>)
```

[Разбор связанной реализации](symbols-0531.md#sym-530628)

<a id="sym-530642"></a>

## UE::Mutable::Private::ASTOpImageNormalComposite::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageNormalComposite.h, строка 35 · prototype

```
void UE::Mutable::Private::ASTOpImageNormalComposite::Link(FProgram & program,FLinkerOptions * Options)
```

[Разбор связанной реализации](symbols-0531.md#sym-530629)

<a id="sym-530643"></a>

## UE::Mutable::Private::ASTOpImageNormalComposite::GetImageDesc

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageNormalComposite.h, строка 36 · prototype

```
FImageDesc UE::Mutable::Private::ASTOpImageNormalComposite::GetImageDesc(bool returnBestOption,FGetImageDescContext * context) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530630)

<a id="sym-530644"></a>

## UE::Mutable::Private::ASTOpImageNormalComposite::GetLayoutBlockSize

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageNormalComposite.h, строка 37 · prototype

```
void UE::Mutable::Private::ASTOpImageNormalComposite::GetLayoutBlockSize(int * pBlockX,int * pBlockY)
```

[Разбор связанной реализации](symbols-0531.md#sym-530631)

<a id="sym-530645"></a>

## UE::Mutable::Private::ASTOpImageNormalComposite::GetImageSizeExpression

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageNormalComposite.h, строка 38 · prototype

```
Ptr<ImageSizeExpression> UE::Mutable::Private::ASTOpImageNormalComposite::GetImageSizeExpression() const
```

[Разбор связанной реализации](symbols-0531.md#sym-530632)

<a id="sym-530646"></a>

## UE::Mutable::Private::ASTOpImageNormalComposite::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageNormalComposite.h, строка 39 · prototype

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpImageNormalComposite::GetSourceDataDescriptor(FGetSourceDataDescriptorContext *) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530633)

<a id="sym-530647"></a>

## UE::Mutable::Private::ASTOpImageParameterConvert::ASTOpImageParameterConvert

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageParameterConvert.cpp, строка 11 · function

```
UE::Mutable::Private::ASTOpImageParameterConvert::ASTOpImageParameterConvert()
```

AST · строки 11–14

```
11 Инициализирует — : ImageParameter(this)
13 Пустое тело функции.
```

<a id="sym-530648"></a>

## UE::Mutable::Private::ASTOpImageParameterConvert::~ASTOpImageParameterConvert

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageParameterConvert.cpp, строка 16 · function

```
UE::Mutable::Private::ASTOpImageParameterConvert::~ASTOpImageParameterConvert()
```

Передаёт управление RemoveChildren без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 16–20

```
19 Вызывает RemoveChildren()
```

<a id="sym-530649"></a>

## UE::Mutable::Private::ASTOpImageParameterConvert::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageParameterConvert.cpp, строка 23 · function

```
void UE::Mutable::Private::ASTOpImageParameterConvert::ForEachChild(const TFunctionRef<void (ASTChild &)> Func)
```

Передаёт управление Func с аргументами ImageParameter. Сам вызов записан как отдельная инструкция.

AST · строки 23–26

```
25 Вызывает Func(ImageParameter)
```

<a id="sym-530650"></a>

## UE::Mutable::Private::ASTOpImageParameterConvert::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageParameterConvert.cpp, строка 29 · function

```
bool UE::Mutable::Private::ASTOpImageParameterConvert::IsEqual(const ASTOp & OtherUntyped) const
```

AST · строки 29–40

```
31 Если (OtherUntyped.GetOpType() == GetOpType())
33   Объявляет — const ASTOpImageParameterConvert* Other = static_cast<const ASTOpImageParameterConvert*>(&OtherUntyped);
34   Возвращает Type == Other->Type && ImageParameter == Other->ImageParameter && ImageDescriptor == Other->ImageDescriptor
39 Возвращает false
```

<a id="sym-530651"></a>

## UE::Mutable::Private::ASTOpImageParameterConvert::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageParameterConvert.cpp, строка 43 · function

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpImageParameterConvert::Clone(MapChildFuncRef MapChild) const
```

AST · строки 43–51

```
45 Объявляет — Ptr<ASTOpImageParameterConvert> New = new ASTOpImageParameterConvert();
46 Записывает в New->Type значение Type
47 Записывает в New->ImageParameter значение ASTChild(New, MapChild(ImageParameter.child()))
48 Записывает в New->ImageDescriptor значение ImageDescriptor
50 Возвращает New
```

<a id="sym-530652"></a>

## UE::Mutable::Private::ASTOpImageParameterConvert::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageParameterConvert.cpp, строка 54 · function

```
EOpType UE::Mutable::Private::ASTOpImageParameterConvert::GetOpType() const
```

AST · строки 54–57

```
56 Возвращает Type
```

<a id="sym-530653"></a>

## UE::Mutable::Private::ASTOpImageParameterConvert::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageParameterConvert.cpp, строка 60 · function

```
uint32 UE::Mutable::Private::ASTOpImageParameterConvert::Hash() const
```

AST · строки 60–67

```
62 Объявляет — uint32 Result = GetTypeHash(GetOpType());
64 Записывает в Result значение HashCombineFast(Result, GetTypeHash(ImageParameter))
66 Возвращает Result
```

<a id="sym-530654"></a>

## UE::Mutable::Private::ASTOpImageParameterConvert::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageParameterConvert.cpp, строка 70 · function

```
void UE::Mutable::Private::ASTOpImageParameterConvert::Link(FProgram & Program,FLinkerOptions *)
```

AST · строки 70–86

```
72 Если (!LinkedAddress)
74   Объявляет — FOperation::ImageParameterConvertArgs Args;
75   Вызывает FMemory::Memzero(Args)
77   Вызывает check(ImageParameter->LinkedAddress)
78   Записывает в Args.ImageParameter значение ImageParameter->LinkedAddress
80   Операция — ++Program.NumOps
81   Записывает в LinkedAddress значение MakeProgramAddress(GetOpType(), Program.ByteCode.Num())
83   Вызывает AppendCode(Program.ByteCode, GetOpType())
84   Вызывает AppendCode(Program.ByteCode, Args)
```

<a id="sym-530655"></a>

## UE::Mutable::Private::ASTOpImageParameterConvert::GetImageDesc

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageParameterConvert.cpp, строка 89 · function

```
FImageDesc UE::Mutable::Private::ASTOpImageParameterConvert::GetImageDesc(bool,FGetImageDescContext * Context) const
```

AST · строки 89–97

```
91 Если (Context)
93   Записывает в Context->bIsFormatFromImageParameter значение true
96 Возвращает ImageDescriptor
```

<a id="sym-530656"></a>

## UE::Mutable::Private::ASTOpImageParameterConvert::ASTOpImageParameterConvert

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageParameterConvert.h, строка 28 · prototype

```
UE::Mutable::Private::ASTOpImageParameterConvert::ASTOpImageParameterConvert()
```

[Разбор связанной реализации](symbols-0531.md#sym-530647)

<a id="sym-530657"></a>

## UE::Mutable::Private::ASTOpImageParameterConvert::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageParameterConvert.h, строка 32 · prototype

```
EOpType UE::Mutable::Private::ASTOpImageParameterConvert::GetOpType() const
```

[Разбор связанной реализации](symbols-0531.md#sym-530652)

Комментарий исходника

```
ASTOp interface.
```

<a id="sym-530658"></a>

## UE::Mutable::Private::ASTOpImageParameterConvert::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageParameterConvert.h, строка 33 · prototype

```
uint32 UE::Mutable::Private::ASTOpImageParameterConvert::Hash() const
```

[Разбор связанной реализации](symbols-0531.md#sym-530653)

<a id="sym-530659"></a>

## UE::Mutable::Private::ASTOpImageParameterConvert::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageParameterConvert.h, строка 34 · prototype

```
void UE::Mutable::Private::ASTOpImageParameterConvert::ForEachChild(const TFunctionRef<void (ASTChild &)>)
```

[Разбор связанной реализации](symbols-0531.md#sym-530649)

<a id="sym-530660"></a>

## UE::Mutable::Private::ASTOpImageParameterConvert::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageParameterConvert.h, строка 35 · prototype

```
bool UE::Mutable::Private::ASTOpImageParameterConvert::IsEqual(const ASTOp &) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530650)

<a id="sym-530661"></a>

## UE::Mutable::Private::ASTOpImageParameterConvert::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageParameterConvert.h, строка 36 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpImageParameterConvert::Clone(MapChildFuncRef) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530651)

<a id="sym-530662"></a>

## UE::Mutable::Private::ASTOpImageParameterConvert::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageParameterConvert.h, строка 37 · prototype

```
void UE::Mutable::Private::ASTOpImageParameterConvert::Link(FProgram &,FLinkerOptions *)
```

[Разбор связанной реализации](symbols-0531.md#sym-530654)

<a id="sym-530663"></a>

## UE::Mutable::Private::ASTOpImageParameterConvert::GetImageDesc

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageParameterConvert.h, строка 38 · prototype

```
FImageDesc UE::Mutable::Private::ASTOpImageParameterConvert::GetImageDesc(bool,FGetImageDescContext *) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530655)

<a id="sym-530664"></a>

## UE::Mutable::Private::ASTOpImagePatch::ASTOpImagePatch

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImagePatch.cpp, строка 14 · function

```
UE::Mutable::Private::ASTOpImagePatch::ASTOpImagePatch()
```

AST · строки 14–18

```
15 Инициализирует — : base(this) , patch(this)
17 Пустое тело функции.
```

<a id="sym-530665"></a>

## UE::Mutable::Private::ASTOpImagePatch::~ASTOpImagePatch

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImagePatch.cpp, строка 22 · function

```
UE::Mutable::Private::ASTOpImagePatch::~ASTOpImagePatch()
```

Передаёт управление ASTOp::RemoveChildren без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 22–26

```
25 Вызывает ASTOp::RemoveChildren()
```

<a id="sym-530666"></a>

## UE::Mutable::Private::ASTOpImagePatch::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImagePatch.cpp, строка 30 · function

```
bool UE::Mutable::Private::ASTOpImagePatch::IsEqual(const ASTOp & otherUntyped) const
```

AST · строки 30–40

```
32 Если (otherUntyped.GetOpType()==GetOpType())
34   Объявляет — const ASTOpImagePatch* other = static_cast<const ASTOpImagePatch*>(&otherUntyped);
35   Возвращает base == other->base && patch == other->patch && location == other->location
39 Возвращает false
```

<a id="sym-530667"></a>

## UE::Mutable::Private::ASTOpImagePatch::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImagePatch.cpp, строка 44 · function

```
uint32 UE::Mutable::Private::ASTOpImagePatch::Hash() const
```

AST · строки 44–52

```
46 Объявляет — uint32 Result = GetTypeHash(GetOpType());
48 Записывает в Result значение HashCombineFast(Result, GetTypeHash(base))
49 Записывает в Result значение HashCombineFast(Result, GetTypeHash(patch))
51 Возвращает Result
```

<a id="sym-530668"></a>

## UE::Mutable::Private::ASTOpImagePatch::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImagePatch.cpp, строка 56 · function

```
UE::Mutable::Private::Ptr<ASTOp> UE::Mutable::Private::ASTOpImagePatch::Clone(MapChildFuncRef mapChild) const
```

AST · строки 56–63

```
58 Объявляет — Ptr<ASTOpImagePatch> n = new ASTOpImagePatch();
59 Записывает в n->base значение mapChild(base.child())
60 Записывает в n->patch значение mapChild(patch.child())
61 Записывает в n->location значение location
62 Возвращает n
```

<a id="sym-530669"></a>

## UE::Mutable::Private::ASTOpImagePatch::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImagePatch.cpp, строка 67 · function

```
void UE::Mutable::Private::ASTOpImagePatch::ForEachChild(const TFunctionRef<void (ASTChild &)> f)
```

AST · строки 67–71

```
69 Вызывает f(base)
70 Вызывает f(patch)
```

<a id="sym-530670"></a>

## UE::Mutable::Private::ASTOpImagePatch::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImagePatch.cpp, строка 74 · function

```
void UE::Mutable::Private::ASTOpImagePatch::Link(FProgram & Program,FLinkerOptions *)
```

AST · строки 74–101

```
77 Если (!LinkedAddress)
79   Объявляет — FOperation::ImagePatchArgs Args;
80   Вызывает FMemory::Memzero(Args)
82   Если (base)
84     Записывает в Args.base значение base->LinkedAddress
87   Если (patch)
89     Записывает в Args.patch значение patch->LinkedAddress
92   Записывает в Args.minX значение location[0]
93   Записывает в Args.minY значение location[1]
95   Операция — ++Program.NumOps
96   Записывает в LinkedAddress значение MakeProgramAddress(GetOpType(), Program.ByteCode.Num())
98   Вызывает AppendCode(Program.ByteCode, GetOpType())
99   Вызывает AppendCode(Program.ByteCode, Args)
```

<a id="sym-530671"></a>

## UE::Mutable::Private::ASTOpImagePatch::GetImageDesc

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImagePatch.cpp, строка 105 · function

```
FImageDesc UE::Mutable::Private::ASTOpImagePatch::GetImageDesc(bool returnBestOption,FGetImageDescContext * Context) const
```

AST · строки 105–135

```
107 Объявляет — FImageDesc Result;
110 Объявляет — FGetImageDescContext LocalContext;
111 Если (!Context)
113   Записывает в Context значение &LocalContext
115 Иначе
118   Объявляет — FImageDesc* PtrValue = Context->m_results.Find(this);
119   Если (PtrValue)
121     Возвращает *PtrValue
126 Если (base)
128   Записывает в Result значение base->GetImageDesc(returnBestOption, Context)
132 Вызывает Context->m_results.Add(this, Result)
134 Возвращает Result
```

<a id="sym-530672"></a>

## UE::Mutable::Private::ASTOpImagePatch::GetImageSizeExpression

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImagePatch.cpp, строка 139 · function

```
UE::Mutable::Private::Ptr<ImageSizeExpression> UE::Mutable::Private::ASTOpImagePatch::GetImageSizeExpression() const
```

AST · строки 139–147

```
141 Если (base)
143   Возвращает base->GetImageSizeExpression()
146 Возвращает nullptr
```

<a id="sym-530673"></a>

## UE::Mutable::Private::ASTOpImagePatch::GetLayoutBlockSize

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImagePatch.cpp, строка 151 · function

```
void UE::Mutable::Private::ASTOpImagePatch::GetLayoutBlockSize(int * pBlockX,int * pBlockY)
```

AST · строки 151–167

```
154 Записывает в *pBlockX значение 0
155 Записывает в *pBlockY значение 0
158 Если (base)
160   Вызывает base->GetLayoutBlockSize( pBlockX, pBlockY )
163 Если (patch && *pBlockX == 0 && *pBlockY == 0)
165   Вызывает patch->GetLayoutBlockSize(pBlockX, pBlockY)
```

<a id="sym-530674"></a>

## UE::Mutable::Private::ASTOpImagePatch::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImagePatch.cpp, строка 170 · function

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpImagePatch::GetSourceDataDescriptor(FGetSourceDataDescriptorContext * Context) const
```

AST · строки 170–204

```
173 Объявляет — TUniquePtr<FGetSourceDataDescriptorContext> LocalContext;
174 Если (!Context)
176   Вызывает LocalContext.Reset(new FGetSourceDataDescriptorContext)
177   Записывает в Context значение LocalContext.Get()
180 Объявляет — FSourceDataDescriptor* Found = Context->Cache.Find(this);
181 Если (Found)
183   Возвращает *Found
187 Объявляет — FSourceDataDescriptor Result;
189 Если (base)
191   Объявляет — FSourceDataDescriptor SourceDesc = base->GetSourceDataDescriptor(Context);
192   Вызывает Result.CombineWith(SourceDesc)
195 Если (patch)
197   Объявляет — FSourceDataDescriptor SourceDesc = patch->GetSourceDataDescriptor(Context);
198   Вызывает Result.CombineWith(SourceDesc)
201 Вызывает Context->Cache.Add(this, Result)
203 Возвращает Result
```

<a id="sym-530675"></a>

## UE::Mutable::Private::ASTOpImagePatch::ASTOpImagePatch

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImagePatch.h, строка 27 · prototype

```
UE::Mutable::Private::ASTOpImagePatch::ASTOpImagePatch()
```

[Разбор связанной реализации](symbols-0531.md#sym-530664)

<a id="sym-530676"></a>

## UE::Mutable::Private::ASTOpImagePatch::ASTOpImagePatch

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImagePatch.h, строка 28 · prototype

```
UE::Mutable::Private::ASTOpImagePatch::ASTOpImagePatch(const ASTOpImagePatch &)
```

Явное объявление · строки 28–28

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-530677"></a>

## UE::Mutable::Private::ASTOpImagePatch::~ASTOpImagePatch

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImagePatch.h, строка 29 · prototype

```
UE::Mutable::Private::ASTOpImagePatch::~ASTOpImagePatch()
```

[Разбор связанной реализации](symbols-0531.md#sym-530665)

<a id="sym-530678"></a>

## UE::Mutable::Private::ASTOpImagePatch::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImagePatch.h, строка 31 · function

```
EOpType UE::Mutable::Private::ASTOpImagePatch::GetOpType() const
```

AST · строки 31–31

```
31 Возвращает EOpType::IM_PATCH
```

<a id="sym-530679"></a>

## UE::Mutable::Private::ASTOpImagePatch::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImagePatch.h, строка 32 · prototype

```
uint32 UE::Mutable::Private::ASTOpImagePatch::Hash() const
```

[Разбор связанной реализации](symbols-0531.md#sym-530667)

<a id="sym-530680"></a>

## UE::Mutable::Private::ASTOpImagePatch::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImagePatch.h, строка 33 · prototype

```
bool UE::Mutable::Private::ASTOpImagePatch::IsEqual(const ASTOp &) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530666)

<a id="sym-530681"></a>

## UE::Mutable::Private::ASTOpImagePatch::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImagePatch.h, строка 34 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpImagePatch::Clone(MapChildFuncRef) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530668)

<a id="sym-530682"></a>

## UE::Mutable::Private::ASTOpImagePatch::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImagePatch.h, строка 35 · prototype

```
void UE::Mutable::Private::ASTOpImagePatch::ForEachChild(const TFunctionRef<void (ASTChild &)>)
```

[Разбор связанной реализации](symbols-0531.md#sym-530669)

<a id="sym-530683"></a>

## UE::Mutable::Private::ASTOpImagePatch::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImagePatch.h, строка 36 · prototype

```
void UE::Mutable::Private::ASTOpImagePatch::Link(FProgram &,FLinkerOptions *)
```

[Разбор связанной реализации](symbols-0531.md#sym-530670)

<a id="sym-530684"></a>

## UE::Mutable::Private::ASTOpImagePatch::GetImageDesc

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImagePatch.h, строка 37 · prototype

```
FImageDesc UE::Mutable::Private::ASTOpImagePatch::GetImageDesc(bool bReturnBestOption,FGetImageDescContext *) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530671)

<a id="sym-530685"></a>

## UE::Mutable::Private::ASTOpImagePatch::GetImageSizeExpression

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImagePatch.h, строка 38 · prototype

```
Ptr<ImageSizeExpression> UE::Mutable::Private::ASTOpImagePatch::GetImageSizeExpression() const
```

[Разбор связанной реализации](symbols-0531.md#sym-530672)

<a id="sym-530686"></a>

## UE::Mutable::Private::ASTOpImagePatch::GetLayoutBlockSize

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImagePatch.h, строка 39 · prototype

```
void UE::Mutable::Private::ASTOpImagePatch::GetLayoutBlockSize(int32 * OutBlockX,int32 * OutBlockY)
```

Реализация для этой записи пока не установлена.

<a id="sym-530687"></a>

## UE::Mutable::Private::ASTOpImagePatch::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImagePatch.h, строка 41 · prototype

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpImagePatch::GetSourceDataDescriptor(FGetSourceDataDescriptorContext *) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530674)

Комментарий исходника

```
TODO: virtual bool IsImagePlainConstant(FVector4f& color) const override;
```

<a id="sym-530688"></a>

## UE::Mutable::Private::ASTOpImagePixelFormat::ASTOpImagePixelFormat

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImagePixelFormat.cpp, строка 38 · function

```
UE::Mutable::Private::ASTOpImagePixelFormat::ASTOpImagePixelFormat()
```

AST · строки 38–41

```
39 Инициализирует — : Source(this)
40 Пустое тело функции.
```

<a id="sym-530689"></a>

## UE::Mutable::Private::ASTOpImagePixelFormat::~ASTOpImagePixelFormat

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImagePixelFormat.cpp, строка 44 · function

```
UE::Mutable::Private::ASTOpImagePixelFormat::~ASTOpImagePixelFormat()
```

Передаёт управление ASTOp::RemoveChildren без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 44–48

```
47 Вызывает ASTOp::RemoveChildren()
```

<a id="sym-530690"></a>

## UE::Mutable::Private::ASTOpImagePixelFormat::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImagePixelFormat.cpp, строка 51 · function

```
bool UE::Mutable::Private::ASTOpImagePixelFormat::IsEqual(const ASTOp & otherUntyped) const
```

AST · строки 51–59

```
53 Если (otherUntyped.GetOpType()==GetOpType())
55   Объявляет — const ASTOpImagePixelFormat* other = static_cast<const ASTOpImagePixelFormat*>(&otherUntyped);
56   Возвращает Source == other->Source && Format == other->Format && FormatIfAlpha == other->FormatIfAlpha
58 Возвращает false
```

<a id="sym-530691"></a>

## UE::Mutable::Private::ASTOpImagePixelFormat::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImagePixelFormat.cpp, строка 62 · function

```
uint32 UE::Mutable::Private::ASTOpImagePixelFormat::Hash() const
```

AST · строки 62–70

```
64 Объявляет — uint32 Result = GetTypeHash(GetOpType());
66 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Source))
67 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Format))
69 Возвращает Result
```

<a id="sym-530692"></a>

## UE::Mutable::Private::ASTOpImagePixelFormat::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImagePixelFormat.cpp, строка 73 · function

```
UE::Mutable::Private::Ptr<ASTOp> UE::Mutable::Private::ASTOpImagePixelFormat::Clone(MapChildFuncRef mapChild) const
```

AST · строки 73–80

```
75 Объявляет — UE::Mutable::Private::Ptr<ASTOpImagePixelFormat> n = new ASTOpImagePixelFormat();
76 Записывает в n->Source значение mapChild(Source.child())
77 Записывает в n->Format значение Format
78 Записывает в n->FormatIfAlpha значение FormatIfAlpha
79 Возвращает n
```

<a id="sym-530693"></a>

## UE::Mutable::Private::ASTOpImagePixelFormat::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImagePixelFormat.cpp, строка 83 · function

```
void UE::Mutable::Private::ASTOpImagePixelFormat::ForEachChild(const TFunctionRef<void (ASTChild &)> f)
```

Передаёт управление f с аргументами Source. Сам вызов записан как отдельная инструкция.

AST · строки 83–86

```
85 Вызывает f(Source)
```

<a id="sym-530694"></a>

## UE::Mutable::Private::ASTOpImagePixelFormat::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImagePixelFormat.cpp, строка 89 · function

```
void UE::Mutable::Private::ASTOpImagePixelFormat::Link(FProgram & Program,FLinkerOptions *)
```

AST · строки 89–111

```
92 Если (!LinkedAddress)
94   Объявляет — FOperation::ImagePixelFormatArgs Args;
95   Вызывает FMemory::Memzero(Args)
97   Записывает в Args.format значение Format
98   Записывает в Args.formatIfAlpha значение FormatIfAlpha
99   Если (Source)
101     Записывает в Args.source значение Source->LinkedAddress
104   Операция — ++Program.NumOps
105   Записывает в LinkedAddress значение MakeProgramAddress(GetOpType(), Program.ByteCode.Num())
107   Вызывает AppendCode(Program.ByteCode, GetOpType())
108   Вызывает AppendCode(Program.ByteCode, Args)
```

<a id="sym-530695"></a>

## UE::Mutable::Private::ASTOpImagePixelFormat::OptimiseSemantic

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImagePixelFormat.cpp, строка 114 · function

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpImagePixelFormat::OptimiseSemantic(const FModelOptimizationOptions & options,int32 Pass) const
```

AST · строки 114–132

```
116 Объявляет — UE::Mutable::Private::Ptr<ASTOp> NewOp;
119 Если (Source)
121   Объявляет — FGetImageDescContext Context;
122   Объявляет — FImageDesc SourceDesc = Source->GetImageDesc(false, &Context);
124   Объявляет — const bool bIsFixedFormat = SourceDesc.m_format == SourceDesc.FormatIfAlpha || SourceDesc.FormatIfAlpha == EImageFormat::None;
125   Если (!Context.bIsFormatFromImageParameter && bIsFixedFormat && SourceDesc.m_format == Format)
127     Записывает в NewOp значение Source.child()
131 Возвращает NewOp
```

<a id="sym-530696"></a>

## UE::Mutable::Private::ASTOpImagePixelFormat::OptimiseSink

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImagePixelFormat.cpp, строка 135 · function

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpImagePixelFormat::OptimiseSink(const FModelOptimizationOptions & options,FOptimizeSinkContext & context) const
```

AST · строки 135–266

```
137 Объявляет — Ptr<ASTOp> at;
139 Объявляет — Ptr<ASTOp> sourceAt = Source.child();
141 Объявляет — EImageFormat format = Format;
142 Объявляет — bool bIsCompressedFormat = IsCompressedFormat(Format);
146 Объявляет — EOpType sourceType = sourceAt ? sourceAt->GetOpType() : EOpType::NONE;
147 Выбор ветви — switch (sourceType)
149   Ветка EOpType::IM_PIXELFORMAT
152     Объявляет — const ASTOpImagePixelFormat* typedSource = static_cast<const ASTOpImagePixelFormat*>(sourceAt.get());
153     Объявляет — UE::Mutable::Private::Ptr<ASTOpImagePixelFormat> formatOp = UE::Mutable::Private::Clone<ASTOpImagePixelFormat>(this);
154     Записывает в formatOp->Source значение typedSource->Source.child()
155     Записывает в at значение formatOp
156     Выходит из ближайшего цикла или switch — break;
159   Ветка EOpType::IM_DISPLACE
162     Если (!bIsCompressedFormat)
164       Объявляет — UE::Mutable::Private::Ptr<ASTOpImageDisplace> newOp = UE::Mutable::Private::Clone<ASTOpImageDisplace>(sourceAt);
166       Объявляет — UE::Mutable::Private::Ptr<ASTOpImagePixelFormat> fop = UE::Mutable::Private::Clone<ASTOpImagePixelFormat>(this);
167       Записывает в fop->Source значение newOp->Source.child()
168       Записывает в newOp->Source значение fop
170       Записывает в at значение newOp
172     Выходит из ближайшего цикла или switch — break;
175   Ветка EOpType::IM_INVERT
178     Если (!bIsCompressedFormat)
180       Объявляет — UE::Mutable::Private::Ptr<ASTOpImageInvert> newOp = UE::Mutable::Private::Clone<ASTOpImageInvert>(sourceAt);
182       Объявляет — UE::Mutable::Private::Ptr<ASTOpImagePixelFormat> fop = UE::Mutable::Private::Clone<ASTOpImagePixelFormat>(this);
183       Записывает в fop->Source значение newOp->Base.child()
184       Записывает в newOp->Base значение fop
186       Записывает в at значение newOp
188     Выходит из ближайшего цикла или switch — break;
191   Ветка EOpType::IM_RASTERMESH
194     Если (!bIsCompressedFormat && static_cast<const ASTOpImageRasterMesh*>(sourceAt.get())->image)
198       Объявляет — Ptr<ASTOpImageRasterMesh> newOp = UE::Mutable::Private::Clone<ASTOpImageRasterMesh>(sourceAt);
200       Объявляет — UE::Mutable::Private::Ptr<ASTOpImagePixelFormat> fop = UE::Mutable::Private::Clone<ASTOpImagePixelFormat>(this);
201       Записывает в fop->Source значение newOp->image.child()
202       Записывает в newOp->image значение fop
204       Записывает в at значение newOp
206     Выходит из ближайшего цикла или switch — break;
209   Ветка EOpType::IM_BLANKLAYOUT
212     Объявляет — Ptr<ASTOpImageBlankLayout> NewOp = UE::Mutable::Private::Clone<ASTOpImageBlankLayout>(sourceAt);
214     Объявляет — EImageFormat layoutFormat = NewOp->Format;
215     Если (FormatIfAlpha != EImageFormat::None && GetImageFormatData(layoutFormat).Channels > 3)
219       Записывает в format значение FormatIfAlpha
222     Записывает в NewOp->Format значение format
223     Записывает в at значение NewOp
224     Выходит из ближайшего цикла или switch — break;
227   Ветка EOpType::IM_PLAINCOLOR
230     Объявляет — Ptr<ASTOpImagePlainColor> NewOp = UE::Mutable::Private::Clone<ASTOpImagePlainColor>(sourceAt);
232     Объявляет — EImageFormat LayoutFormat = NewOp->Format;
233     Если (FormatIfAlpha != EImageFormat::None && GetImageFormatData(LayoutFormat).Channels > 3)
237       Записывает в format значение FormatIfAlpha
240     Записывает в NewOp->Format значение format
241     Записывает в at значение NewOp
242     Выходит из ближайшего цикла или switch — break;
245   Ветка EOpType::IM_CONFORM
247     Объявляет — Ptr<ASTOpImageConform> NewOp = UE::Mutable::Private::Clone<ASTOpImageConform>(sourceAt);
249     Записывает в NewOp->ConformDescriptor.m_format значение format
250     Записывает в NewOp->ConformDescriptor.FormatIfAlpha значение FormatIfAlpha
252     Записывает в at значение NewOp
253     Выходит из ближайшего цикла или switch — break;
255   Ветка default
258     Записывает в at значение context.ImagePixelFormatSinker.Apply(this)
260     Выходит из ближайшего цикла или switch — break;
265 Возвращает at
```

<a id="sym-530697"></a>

## UE::Mutable::Private::ASTOpImagePixelFormat::GetImageDesc

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImagePixelFormat.cpp, строка 270 · function

```
FImageDesc UE::Mutable::Private::ASTOpImagePixelFormat::GetImageDesc(bool returnBestOption,FGetImageDescContext * context) const
```

AST · строки 270–323

```
272 Объявляет — FImageDesc res;
275 Объявляет — FGetImageDescContext localContext;
276 Если (!context)
278   Записывает в context значение &localContext
280 Иначе
283   Объявляет — FImageDesc* PtrValue = context->m_results.Find(this);
284   Если (PtrValue)
286     Возвращает *PtrValue
290 Если (Source.child())
292   Записывает в res значение Source.child()->GetImageDesc(returnBestOption, context)
295 Если (FormatIfAlpha != EImageFormat::None && GetImageFormatData(res.m_format).Channels > 3)
298   Записывает в res.m_format значение FormatIfAlpha
300 Иначе
302   Записывает в res.m_format значение Format
303   Вызывает check(res.m_format != EImageFormat::None)
306 Если (FormatIfAlpha != EImageFormat::None && res.FormatIfAlpha != EImageFormat::None)
309   Записывает в res.FormatIfAlpha значение FormatIfAlpha
311 Иначе
313   Записывает в res.FormatIfAlpha значение EImageFormat::None
317 Записывает в context->bIsFormatFromImageParameter значение false
320 Вызывает context->m_results.Add(this, res)
322 Возвращает res
```

<a id="sym-530698"></a>

## UE::Mutable::Private::ASTOpImagePixelFormat::GetLayoutBlockSize

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImagePixelFormat.cpp, строка 326 · function

```
void UE::Mutable::Private::ASTOpImagePixelFormat::GetLayoutBlockSize(int * pBlockX,int * pBlockY)
```

AST · строки 326–332

```
328 Если (Source.child())
330   Вызывает Source.child()->GetLayoutBlockSize(pBlockX, pBlockY)
```

<a id="sym-530699"></a>

## UE::Mutable::Private::ASTOpImagePixelFormat::IsImagePlainConstant

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImagePixelFormat.cpp, строка 335 · function

```
bool UE::Mutable::Private::ASTOpImagePixelFormat::IsImagePlainConstant(FVector4f & color) const
```

AST · строки 335–343

```
337 Объявляет — bool res = false;
338 Если (Source.child())
340   Вызывает Source.child()->IsImagePlainConstant(color)
342 Возвращает res
```

<a id="sym-530700"></a>

## UE::Mutable::Private::ASTOpImagePixelFormat::GetImageSizeExpression

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImagePixelFormat.cpp, строка 346 · function

```
UE::Mutable::Private::Ptr<ImageSizeExpression> UE::Mutable::Private::ASTOpImagePixelFormat::GetImageSizeExpression() const
```

AST · строки 346–360

```
348 Объявляет — UE::Mutable::Private::Ptr<ImageSizeExpression> pRes;
350 Если (Source.child())
352   Записывает в pRes значение Source.child()->GetImageSizeExpression()
354 Иначе
356   Записывает в pRes значение new ImageSizeExpression
359 Возвращает pRes
```

<a id="sym-530701"></a>

## UE::Mutable::Private::ASTOpImagePixelFormat::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImagePixelFormat.cpp, строка 363 · function

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpImagePixelFormat::GetSourceDataDescriptor(FGetSourceDataDescriptorContext * Context) const
```

AST · строки 363–371

```
365 Если (Source)
367   Возвращает Source->GetSourceDataDescriptor(Context)
370 Возвращает {}
```

<a id="sym-530702"></a>

## UE::Mutable::Private::Sink_ImagePixelFormatAST::Apply

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImagePixelFormat.cpp, строка 377 · function

```
UE::Mutable::Private::Ptr<ASTOp> UE::Mutable::Private::Sink_ImagePixelFormatAST::Apply(const ASTOpImagePixelFormat * root)
```

AST · строки 377–396

```
379 Записывает в Root значение root
380 Вызывает OldToNew.Reset()
382 Вызывает check(root->GetOpType() == EOpType::IM_PIXELFORMAT)
384 Записывает в InitialSource значение Root->Source.child()
385 Объявляет — UE::Mutable::Private::Ptr<ASTOp> newSource = Visit(InitialSource, Root);
387 Записывает в Root значение nullptr
390 Если (newSource != InitialSource)
392   Возвращает newSource
395 Возвращает nullptr
```

<a id="sym-530703"></a>

## UE::Mutable::Private::Sink_ImagePixelFormatAST::Visit

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImagePixelFormat.cpp, строка 400 · function

```
UE::Mutable::Private::Ptr<ASTOp> UE::Mutable::Private::Sink_ImagePixelFormatAST::Visit(UE::Mutable::Private::Ptr<ASTOp> at,const ASTOpImagePixelFormat * currentFormatOp)
```

AST · строки 400–603

```
402 Если (!at)
402   Возвращает nullptr
404 Объявляет — EImageFormat format = currentFormatOp->Format;
405 Объявляет — bool bIsCompressedFormat = IsCompressedFormat(format);
406 Объявляет — bool isBlockFormat = GetImageFormatData(format).PixelsPerBlockX != 0;
409 Объявляет — const Ptr<ASTOp>* Cached = OldToNew.Find({ at,currentFormatOp });
410 Если (Cached)
412   Возвращает *Cached
415 Объявляет — UE::Mutable::Private::Ptr<ASTOp> newAt = at;
416 Выбор ветви — switch (at->GetOpType())
419   Ветка EOpType::IM_CONDITIONAL
422     Объявляет — Ptr<ASTOpConditional> newOp = UE::Mutable::Private::Clone<ASTOpConditional>(at);
423     Записывает в newOp->yes значение Visit(newOp->yes.child(), currentFormatOp)
424     Записывает в newOp->no значение Visit(newOp->no.child(), currentFormatOp)
425     Записывает в newAt значение newOp
426     Выходит из ближайшего цикла или switch — break;
429   Ветка EOpType::IM_SWITCH
432     Объявляет — Ptr<ASTOpSwitch> newOp = UE::Mutable::Private::Clone<ASTOpSwitch>(at);
433     Записывает в newOp->Default значение Visit(newOp->Default.child(), currentFormatOp)
434     Перебор — for (ASTOpSwitch::FCase& c : newOp->Cases)
436       Записывает в c.Branch значение Visit(c.Branch.child(), currentFormatOp)
438     Записывает в newAt значение newOp
439     Выходит из ближайшего цикла или switch — break;
442   Ветка EOpType::IM_COMPOSE
444     Если (isBlockFormat)
449       Объявляет — Ptr<ASTOpImageCompose> newOp = UE::Mutable::Private::Clone<ASTOpImageCompose>(at);
454       Объявляет — Ptr<ASTOp> baseOp = newOp->Base.child();
455       Записывает в newOp->Base значение Visit(baseOp, currentFormatOp)
457       Объявляет — Ptr<ASTOp> blockOp = newOp->BlockImage.child();
458       Записывает в newOp->BlockImage значение Visit(blockOp, currentFormatOp)
460       Записывает в newAt значение newOp
463     Выходит из ближайшего цикла или switch — break;
466   Ветка EOpType::IM_MULTICOMPOSE
468     Если (isBlockFormat)
473       Объявляет — Ptr<ASTOpImageMultiCompose> newOp = UE::Mutable::Private::Clone<ASTOpImageMultiCompose>(at);
478       Объявляет — Ptr<ASTOp> BaseOp = newOp->Base.child();
479       Записывает в newOp->Base значение Visit(BaseOp, currentFormatOp)
482       Объявляет — Ptr<ASTOp> SourceImageOp = newOp->SourceImage.child();
483       Записывает в newOp->SourceImage значение Visit(SourceImageOp, currentFormatOp)
485       Записывает в newAt значение newOp
488     Выходит из ближайшего цикла или switch — break;
491   Ветка EOpType::IM_PATCH
493     Если (isBlockFormat)
496       Объявляет — Ptr<ASTOpImagePatch> newOp = UE::Mutable::Private::Clone<ASTOpImagePatch>(at);
498       Записывает в newOp->base значение Visit(newOp->base.child(), currentFormatOp)
499       Записывает в newOp->patch значение Visit(newOp->patch.child(), currentFormatOp)
501       Записывает в newAt значение newOp
504     Выходит из ближайшего цикла или switch — break;
507   Ветка EOpType::IM_MIPMAP
509     Объявляет — const ASTOpImageMipmap* typedSource = static_cast<const ASTOpImageMipmap*>(at.get());
513     Если (!bIsCompressedFormat || typedSource->bOnlyTail)
515       Объявляет — Ptr<ASTOpImageMipmap> newOp = UE::Mutable::Private::Clone<ASTOpImageMipmap>(typedSource);
517       Объявляет — Ptr<ASTOp> baseOp = newOp->Source.child();
518       Записывает в newOp->Source значение Visit(baseOp, currentFormatOp)
520       Записывает в newAt значение newOp
522     Выходит из ближайшего цикла или switch — break;
525   Ветка EOpType::IM_INTERPOLATE
528     Если (!bIsCompressedFormat)
531       Объявляет — Ptr<ASTOpImageInterpolate> newOp = UE::Mutable::Private::Clone<ASTOpImageInterpolate>(at);
533       Цикл — for (int v = 0; v < MUTABLE_OP_MAX_INTERPOLATE_COUNT; ++v)
535         Объявляет — Ptr<ASTOp> Child = newOp->Targets[v].child();
536         Объявляет — Ptr<ASTOp> FormattedChild = Visit(Child, currentFormatOp);
537         Записывает в newOp->Targets[v] значение FormattedChild
540       Записывает в newAt значение newOp
542     Выходит из ближайшего цикла или switch — break;
545   Ветка EOpType::IM_LAYER
547     Если (GetOpToolsDesc(at->GetOpType()).bSupportedBasePixelFormats[(size_t)format])
550       Объявляет — Ptr<ASTOpImageLayer> nop = UE::Mutable::Private::Clone<ASTOpImageLayer>(at);
552       Записывает в nop->base значение Visit(nop->base.child(), currentFormatOp)
553       Записывает в nop->blend значение Visit(nop->blend.child(), currentFormatOp)
555       Записывает в newAt значение nop
557     Выходит из ближайшего цикла или switch — break;
560   Ветка EOpType::IM_LAYERCOLOR
562     Если (GetOpToolsDesc(at->GetOpType()).bSupportedBasePixelFormats[(size_t)format])
565       Объявляет — Ptr<ASTOpImageLayerColor> nop = UE::Mutable::Private::Clone<ASTOpImageLayerColor>(at);
567       Записывает в nop->base значение Visit(nop->base.child(), currentFormatOp)
569       Записывает в newAt значение nop
571     Выходит из ближайшего цикла или switch — break;
574   Ветка EOpType::IM_CONFORM
576     Объявляет — Ptr<ASTOpImageConform> NewOp = UE::Mutable::Private::Clone<ASTOpImageConform>(at);
578     Записывает в NewOp->ConformDescriptor.m_format значение format
579     Записывает в NewOp->ConformDescriptor.FormatIfAlpha значение currentFormatOp->FormatIfAlpha
581     Записывает в newAt значение NewOp
582     Выходит из ближайшего цикла или switch — break;
585   Ветка default
586     Выходит из ближайшего цикла или switch — break;
590 Если (at == newAt && at != InitialSource)
592   Объявляет — UE::Mutable::Private::Ptr<ASTOpImagePixelFormat> newOp = UE::Mutable::Private::Clone<ASTOpImagePixelFormat>(currentFormatOp);
593   Вызывает check(newOp->GetOpType() == EOpType::IM_PIXELFORMAT)
595   Записывает в newOp->Source значение at
597   Записывает в newAt значение newOp
600 Вызывает OldToNew.Add({ at, currentFormatOp }, newAt)
602 Возвращает newAt
```

<a id="sym-530704"></a>

## UE::Mutable::Private::ASTOpImagePixelFormat::ASTOpImagePixelFormat

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImagePixelFormat.h, строка 26 · prototype

```
UE::Mutable::Private::ASTOpImagePixelFormat::ASTOpImagePixelFormat()
```

[Разбор связанной реализации](symbols-0531.md#sym-530688)

<a id="sym-530705"></a>

## UE::Mutable::Private::ASTOpImagePixelFormat::ASTOpImagePixelFormat

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImagePixelFormat.h, строка 27 · prototype

```
UE::Mutable::Private::ASTOpImagePixelFormat::ASTOpImagePixelFormat(const ASTOpImagePixelFormat &)
```

Явное объявление · строки 27–27

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-530706"></a>

## UE::Mutable::Private::ASTOpImagePixelFormat::~ASTOpImagePixelFormat

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImagePixelFormat.h, строка 28 · prototype

```
UE::Mutable::Private::ASTOpImagePixelFormat::~ASTOpImagePixelFormat()
```

[Разбор связанной реализации](symbols-0531.md#sym-530689)

<a id="sym-530707"></a>

## UE::Mutable::Private::ASTOpImagePixelFormat::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImagePixelFormat.h, строка 30 · function

```
EOpType UE::Mutable::Private::ASTOpImagePixelFormat::GetOpType() const
```

AST · строки 30–30

```
30 Возвращает EOpType::IM_PIXELFORMAT
```

<a id="sym-530708"></a>

## UE::Mutable::Private::ASTOpImagePixelFormat::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImagePixelFormat.h, строка 31 · prototype

```
uint32 UE::Mutable::Private::ASTOpImagePixelFormat::Hash() const
```

[Разбор связанной реализации](symbols-0531.md#sym-530691)

<a id="sym-530709"></a>

## UE::Mutable::Private::ASTOpImagePixelFormat::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImagePixelFormat.h, строка 32 · prototype

```
bool UE::Mutable::Private::ASTOpImagePixelFormat::IsEqual(const ASTOp & otherUntyped) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530690)

<a id="sym-530710"></a>

## UE::Mutable::Private::ASTOpImagePixelFormat::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImagePixelFormat.h, строка 33 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpImagePixelFormat::Clone(MapChildFuncRef mapChild) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530692)

<a id="sym-530711"></a>

## UE::Mutable::Private::ASTOpImagePixelFormat::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImagePixelFormat.h, строка 34 · prototype

```
void UE::Mutable::Private::ASTOpImagePixelFormat::ForEachChild(const TFunctionRef<void (ASTChild &)>)
```

[Разбор связанной реализации](symbols-0531.md#sym-530693)

<a id="sym-530712"></a>

## UE::Mutable::Private::ASTOpImagePixelFormat::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImagePixelFormat.h, строка 35 · prototype

```
void UE::Mutable::Private::ASTOpImagePixelFormat::Link(FProgram & program,FLinkerOptions * Options)
```

[Разбор связанной реализации](symbols-0531.md#sym-530694)

<a id="sym-530713"></a>

## UE::Mutable::Private::ASTOpImagePixelFormat::OptimiseSemantic

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImagePixelFormat.h, строка 36 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpImagePixelFormat::OptimiseSemantic(const FModelOptimizationOptions & options,int32 Pass) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530695)

<a id="sym-530714"></a>

## UE::Mutable::Private::ASTOpImagePixelFormat::OptimiseSink

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImagePixelFormat.h, строка 37 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpImagePixelFormat::OptimiseSink(const FModelOptimizationOptions & options,FOptimizeSinkContext & context) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530696)

<a id="sym-530715"></a>

## UE::Mutable::Private::ASTOpImagePixelFormat::GetImageDesc

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImagePixelFormat.h, строка 38 · prototype

```
FImageDesc UE::Mutable::Private::ASTOpImagePixelFormat::GetImageDesc(bool returnBestOption,FGetImageDescContext * context) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530697)

<a id="sym-530716"></a>

## UE::Mutable::Private::ASTOpImagePixelFormat::GetLayoutBlockSize

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImagePixelFormat.h, строка 39 · prototype

```
void UE::Mutable::Private::ASTOpImagePixelFormat::GetLayoutBlockSize(int * pBlockX,int * pBlockY)
```

[Разбор связанной реализации](symbols-0531.md#sym-530698)

<a id="sym-530717"></a>

## UE::Mutable::Private::ASTOpImagePixelFormat::IsImagePlainConstant

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImagePixelFormat.h, строка 40 · prototype

```
bool UE::Mutable::Private::ASTOpImagePixelFormat::IsImagePlainConstant(FVector4f & color) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530699)

<a id="sym-530718"></a>

## UE::Mutable::Private::ASTOpImagePixelFormat::GetImageSizeExpression

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImagePixelFormat.h, строка 41 · prototype

```
Ptr<ImageSizeExpression> UE::Mutable::Private::ASTOpImagePixelFormat::GetImageSizeExpression() const
```

[Разбор связанной реализации](symbols-0531.md#sym-530700)

<a id="sym-530719"></a>

## UE::Mutable::Private::ASTOpImagePixelFormat::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImagePixelFormat.h, строка 42 · prototype

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpImagePixelFormat::GetSourceDataDescriptor(FGetSourceDataDescriptorContext *) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530701)

<a id="sym-530720"></a>

## UE::Mutable::Private::ASTOpImagePlainColor::ASTOpImagePlainColor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImagePlainColor.cpp, строка 22 · function

```
UE::Mutable::Private::ASTOpImagePlainColor::ASTOpImagePlainColor()
```

AST · строки 22–25

```
23 Инициализирует — : Color(this)
24 Пустое тело функции.
```

<a id="sym-530721"></a>

## UE::Mutable::Private::ASTOpImagePlainColor::~ASTOpImagePlainColor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImagePlainColor.cpp, строка 28 · function

```
UE::Mutable::Private::ASTOpImagePlainColor::~ASTOpImagePlainColor()
```

Передаёт управление ASTOp::RemoveChildren без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 28–32

```
31 Вызывает ASTOp::RemoveChildren()
```

<a id="sym-530722"></a>

## UE::Mutable::Private::ASTOpImagePlainColor::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImagePlainColor.cpp, строка 35 · function

```
bool UE::Mutable::Private::ASTOpImagePlainColor::IsEqual(const ASTOp & InOther) const
```

AST · строки 35–46

```
37 Если (InOther.GetOpType()==GetOpType())
39   Объявляет — const ASTOpImagePlainColor* other = static_cast<const ASTOpImagePlainColor*>(&InOther);
40   Возвращает Color == other->Color && Format == other->Format && Size == other->Size && LODs == other->LODs
45 Возвращает false
```

<a id="sym-530723"></a>

## UE::Mutable::Private::ASTOpImagePlainColor::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImagePlainColor.cpp, строка 49 · function

```
uint32 UE::Mutable::Private::ASTOpImagePlainColor::Hash() const
```

AST · строки 49–59

```
51 Объявляет — uint32 Result = GetTypeHash(GetOpType());
53 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Color))
54 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Size))
55 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Format))
56 Записывает в Result значение HashCombineFast(Result, GetTypeHash(LODs))
58 Возвращает Result
```

<a id="sym-530724"></a>

## UE::Mutable::Private::ASTOpImagePlainColor::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImagePlainColor.cpp, строка 62 · function

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpImagePlainColor::Clone(MapChildFuncRef MapChild) const
```

AST · строки 62–70

```
64 Объявляет — Ptr<ASTOpImagePlainColor> New = new ASTOpImagePlainColor();
65 Записывает в New->Color значение MapChild(Color.child())
66 Записывает в New->Format значение Format
67 Записывает в New->Size значение Size
68 Записывает в New->LODs значение LODs
69 Возвращает New
```

<a id="sym-530725"></a>

## UE::Mutable::Private::ASTOpImagePlainColor::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImagePlainColor.cpp, строка 73 · function

```
void UE::Mutable::Private::ASTOpImagePlainColor::ForEachChild(const TFunctionRef<void (ASTChild &)> Func)
```

Передаёт управление Func с аргументами Color. Сам вызов записан как отдельная инструкция.

AST · строки 73–76

```
75 Вызывает Func(Color)
```

<a id="sym-530726"></a>

## UE::Mutable::Private::ASTOpImagePlainColor::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImagePlainColor.cpp, строка 79 · function

```
void UE::Mutable::Private::ASTOpImagePlainColor::Link(FProgram & Program,FLinkerOptions *)
```

AST · строки 79–104

```
82 Если (!LinkedAddress)
84   Объявляет — FOperation::ImagePlainColorArgs Args;
85   Вызывает FMemory::Memzero(Args)
87   Если (Color)
89     Записывает в Args.Color значение Color->LinkedAddress
92   Записывает в Args.Format значение Format
93   Записывает в Args.Size[0] значение Size[0]
94   Записывает в Args.Size[1] значение Size[1]
95   Записывает в Args.LODs значение LODs
97   Операция — ++Program.NumOps
98   Записывает в LinkedAddress значение MakeProgramAddress(GetOpType(), Program.ByteCode.Num())
100   Вызывает AppendCode(Program.ByteCode, GetOpType())
101   Вызывает AppendCode(Program.ByteCode, Args)
```

<a id="sym-530727"></a>

## UE::Mutable::Private::ASTOpImagePlainColor::GetImageDesc

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImagePlainColor.cpp, строка 107 · function

```
FImageDesc UE::Mutable::Private::ASTOpImagePlainColor::GetImageDesc(bool bReturnBestOption,FGetImageDescContext * Context) const
```

AST · строки 107–138

```
109 Объявляет — FImageDesc Result;
112 Объявляет — FGetImageDescContext LocalContext;
113 Если (!Context)
115   Записывает в Context значение &LocalContext
117 Иначе
120   Объявляет — FImageDesc* PtrValue = Context->m_results.Find(this);
121   Если (PtrValue)
123     Возвращает *PtrValue
128 Записывает в Result.m_format значение Format
129 Записывает в Result.m_size[0] значение Size[0]
130 Записывает в Result.m_size[1] значение Size[1]
131 Записывает в Result.m_lods значение LODs
132 Вызывает check(Result.m_format != EImageFormat::None)
135 Вызывает Context->m_results.Add(this, Result)
137 Возвращает Result
```

<a id="sym-530728"></a>

## UE::Mutable::Private::ASTOpImagePlainColor::GetImageSizeExpression

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImagePlainColor.cpp, строка 141 · function

```
Ptr<ImageSizeExpression> UE::Mutable::Private::ASTOpImagePlainColor::GetImageSizeExpression() const
```

AST · строки 141–148

```
143 Объявляет — Ptr<ImageSizeExpression> Res = new ImageSizeExpression;
144 Записывает в Res->type значение ImageSizeExpression::ISET_CONSTANT
145 Записывает в Res->size[0] значение Size[0]
146 Записывает в Res->size[1] значение Size[1]
147 Возвращает Res
```

<a id="sym-530729"></a>

## UE::Mutable::Private::ASTOpImagePlainColor::GetLayoutBlockSize

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImagePlainColor.cpp, строка 151 · function

```
void UE::Mutable::Private::ASTOpImagePlainColor::GetLayoutBlockSize(int32 * OutBlockX,int32 * OutBlockY)
```

AST · строки 151–156

```
154 Записывает в *OutBlockX значение 0
155 Записывает в *OutBlockY значение 0
```

<a id="sym-530730"></a>

## UE::Mutable::Private::ASTOpImagePlainColor::IsImagePlainConstant

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImagePlainColor.cpp, строка 159 · function

```
bool UE::Mutable::Private::ASTOpImagePlainColor::IsImagePlainConstant(FVector4f & OutColor) const
```

AST · строки 159–170

```
161 Объявляет — bool bResult = true;
162 Записывает в OutColor значение FVector4f( 0, 0, 0, 1 )
164 Если (Color)
166   Записывает в bResult значение Color->IsColorConstant(OutColor)
169 Возвращает bResult
```

<a id="sym-530731"></a>

## UE::Mutable::Private::ASTOpImagePlainColor::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImagePlainColor.cpp, строка 173 · function

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpImagePlainColor::GetSourceDataDescriptor(FGetSourceDataDescriptorContext * Context) const
```

AST · строки 173–176

```
175 Возвращает {}
```

<a id="sym-530732"></a>

## UE::Mutable::Private::ASTOpImagePlainColor::ASTOpImagePlainColor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImagePlainColor.h, строка 28 · prototype

```
UE::Mutable::Private::ASTOpImagePlainColor::ASTOpImagePlainColor()
```

[Разбор связанной реализации](symbols-0531.md#sym-530720)

<a id="sym-530733"></a>

## UE::Mutable::Private::ASTOpImagePlainColor::ASTOpImagePlainColor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImagePlainColor.h, строка 29 · prototype

```
UE::Mutable::Private::ASTOpImagePlainColor::ASTOpImagePlainColor(const ASTOpImagePlainColor &)
```

Явное объявление · строки 29–29

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-530734"></a>

## UE::Mutable::Private::ASTOpImagePlainColor::~ASTOpImagePlainColor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImagePlainColor.h, строка 30 · prototype

```
UE::Mutable::Private::ASTOpImagePlainColor::~ASTOpImagePlainColor()
```

[Разбор связанной реализации](symbols-0531.md#sym-530721)

<a id="sym-530735"></a>

## UE::Mutable::Private::ASTOpImagePlainColor::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImagePlainColor.h, строка 32 · function

```
EOpType UE::Mutable::Private::ASTOpImagePlainColor::GetOpType() const
```

AST · строки 32–32

```
32 Возвращает EOpType::IM_PLAINCOLOR
```

<a id="sym-530736"></a>

## UE::Mutable::Private::ASTOpImagePlainColor::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImagePlainColor.h, строка 33 · prototype

```
uint32 UE::Mutable::Private::ASTOpImagePlainColor::Hash() const
```

[Разбор связанной реализации](symbols-0531.md#sym-530723)

<a id="sym-530737"></a>

## UE::Mutable::Private::ASTOpImagePlainColor::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImagePlainColor.h, строка 34 · prototype

```
bool UE::Mutable::Private::ASTOpImagePlainColor::IsEqual(const ASTOp &) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530722)

<a id="sym-530738"></a>

## UE::Mutable::Private::ASTOpImagePlainColor::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImagePlainColor.h, строка 35 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpImagePlainColor::Clone(MapChildFuncRef) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530724)

<a id="sym-530739"></a>

## UE::Mutable::Private::ASTOpImagePlainColor::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImagePlainColor.h, строка 36 · prototype

```
void UE::Mutable::Private::ASTOpImagePlainColor::ForEachChild(const TFunctionRef<void (ASTChild &)>)
```

[Разбор связанной реализации](symbols-0531.md#sym-530725)

<a id="sym-530740"></a>

## UE::Mutable::Private::ASTOpImagePlainColor::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImagePlainColor.h, строка 37 · prototype

```
void UE::Mutable::Private::ASTOpImagePlainColor::Link(FProgram &,FLinkerOptions *)
```

[Разбор связанной реализации](symbols-0531.md#sym-530726)

<a id="sym-530741"></a>

## UE::Mutable::Private::ASTOpImagePlainColor::GetImageDesc

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImagePlainColor.h, строка 38 · prototype

```
FImageDesc UE::Mutable::Private::ASTOpImagePlainColor::GetImageDesc(bool bReturnBestOption,FGetImageDescContext *) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530727)

<a id="sym-530742"></a>

## UE::Mutable::Private::ASTOpImagePlainColor::GetImageSizeExpression

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImagePlainColor.h, строка 39 · prototype

```
Ptr<ImageSizeExpression> UE::Mutable::Private::ASTOpImagePlainColor::GetImageSizeExpression() const
```

[Разбор связанной реализации](symbols-0531.md#sym-530728)

<a id="sym-530743"></a>

## UE::Mutable::Private::ASTOpImagePlainColor::GetLayoutBlockSize

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImagePlainColor.h, строка 40 · prototype

```
void UE::Mutable::Private::ASTOpImagePlainColor::GetLayoutBlockSize(int32 * OutBlockX,int32 * OutBlockY)
```

[Разбор связанной реализации](symbols-0531.md#sym-530729)

<a id="sym-530744"></a>

## UE::Mutable::Private::ASTOpImagePlainColor::IsImagePlainConstant

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImagePlainColor.h, строка 41 · prototype

```
bool UE::Mutable::Private::ASTOpImagePlainColor::IsImagePlainConstant(FVector4f & OutColor) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530730)

<a id="sym-530745"></a>

## UE::Mutable::Private::ASTOpImagePlainColor::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImagePlainColor.h, строка 42 · prototype

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpImagePlainColor::GetSourceDataDescriptor(FGetSourceDataDescriptorContext *) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530731)

<a id="sym-530746"></a>

## UE::Mutable::Private::ASTOpImageRasterMesh::ASTOpImageRasterMesh

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageRasterMesh.cpp, строка 23 · function

```
UE::Mutable::Private::ASTOpImageRasterMesh::ASTOpImageRasterMesh()
```

AST · строки 23–41

```
24 Инициализирует — : mesh(this) , image(this) , angleFadeProperties(this) , mask(this) , projector(this)
30 Записывает в BlockId значение FLayoutBlock::InvalidBlockId
31 Записывает в LayoutIndex значение -1
32 Записывает в SizeX значение SizeY = 0
33 Записывает в SourceSizeX значение SourceSizeY = 0
34 Записывает в CropMinX значение CropMinY = 0
35 Записывает в UncroppedSizeX значение UncroppedSizeY = 0
37 Записывает в bIsRGBFadingEnabled значение 1
38 Записывает в bIsAlphaFadingEnabled значение 1
39 Записывает в SamplingMethod значение ESamplingMethod::Point
40 Записывает в MinFilterMethod значение EMinFilterMethod::None
```

<a id="sym-530747"></a>

## UE::Mutable::Private::ASTOpImageRasterMesh::~ASTOpImageRasterMesh

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageRasterMesh.cpp, строка 45 · function

```
UE::Mutable::Private::ASTOpImageRasterMesh::~ASTOpImageRasterMesh()
```

Передаёт управление ASTOp::RemoveChildren без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 45–49

```
48 Вызывает ASTOp::RemoveChildren()
```

<a id="sym-530748"></a>

## UE::Mutable::Private::ASTOpImageRasterMesh::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageRasterMesh.cpp, строка 53 · function

```
bool UE::Mutable::Private::ASTOpImageRasterMesh::IsEqual(const ASTOp & InOtherUntyped) const
```

AST · строки 53–79

```
55 Если (InOtherUntyped.GetOpType()==GetOpType())
57   Объявляет — const ASTOpImageRasterMesh* Other = static_cast<const ASTOpImageRasterMesh*>(&InOtherUntyped);
58   Возвращает mesh == Other->mesh && image == Other->image && angleFadeProperties == Other->angleFadeProperties && mask == Other->mask && projector == Other->projector && BlockId == Other->BlockId && LayoutIndex == Other->LayoutIndex && SizeX == Other->SizeX && SizeY == Other->SizeY && SourceSizeX == Other->SourceSizeX && SourceSizeY == Other->SourceSizeY && CropMinX == Other->CropMinX && CropMinY == Other->CropMinY && UncroppedSizeX == Other->UncroppedSizeX && UncroppedSizeY == Other->UncroppedSizeY && bIsRGBFadingEnabled == Other->bIsRGBFadingEnabled && bIsAlphaFadingEnabled == Other->bIsAlphaFadingEnabled && SamplingMethod == Other->SamplingMethod && MinFilterMethod == Other->MinFilterMethod
78 Возвращает false
```

<a id="sym-530749"></a>

## UE::Mutable::Private::ASTOpImageRasterMesh::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageRasterMesh.cpp, строка 83 · function

```
uint32 UE::Mutable::Private::ASTOpImageRasterMesh::Hash() const
```

AST · строки 83–95

```
85 Объявляет — uint32 Result = GetTypeHash(GetOpType());
87 Записывает в Result значение HashCombineFast(Result, GetTypeHash(mesh))
88 Записывает в Result значение HashCombineFast(Result, GetTypeHash(image))
89 Записывает в Result значение HashCombineFast(Result, GetTypeHash(angleFadeProperties))
90 Записывает в Result значение HashCombineFast(Result, GetTypeHash(mask))
91 Записывает в Result значение HashCombineFast(Result, GetTypeHash(projector))
92 Записывает в Result значение HashCombineFast(Result, GetTypeHash(BlockId))
94 Возвращает Result
```

<a id="sym-530750"></a>

## UE::Mutable::Private::ASTOpImageRasterMesh::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageRasterMesh.cpp, строка 99 · function

```
UE::Mutable::Private::Ptr<ASTOp> UE::Mutable::Private::ASTOpImageRasterMesh::Clone(MapChildFuncRef mapChild) const
```

AST · строки 99–122

```
101 Объявляет — Ptr<ASTOpImageRasterMesh> n = new ASTOpImageRasterMesh();
102 Записывает в n->mesh значение mapChild(mesh.child())
103 Записывает в n->image значение mapChild(image.child())
104 Записывает в n->angleFadeProperties значение mapChild(angleFadeProperties.child())
105 Записывает в n->mask значение mapChild(mask.child())
106 Записывает в n->projector значение mapChild(projector.child())
107 Записывает в n->BlockId значение BlockId
108 Записывает в n->LayoutIndex значение LayoutIndex
109 Записывает в n->SizeX значение SizeX
110 Записывает в n->SizeY значение SizeY
111 Записывает в n->CropMinX значение CropMinX
112 Записывает в n->CropMinY значение CropMinY
113 Записывает в n->UncroppedSizeX значение UncroppedSizeX
114 Записывает в n->UncroppedSizeY значение UncroppedSizeY
115 Записывает в n->SourceSizeX значение SourceSizeX
116 Записывает в n->SourceSizeY значение SourceSizeY
117 Записывает в n->bIsRGBFadingEnabled значение bIsRGBFadingEnabled
118 Записывает в n->bIsAlphaFadingEnabled значение bIsAlphaFadingEnabled
119 Записывает в n->SamplingMethod значение SamplingMethod
120 Записывает в n->MinFilterMethod значение MinFilterMethod
121 Возвращает n
```

<a id="sym-530751"></a>

## UE::Mutable::Private::ASTOpImageRasterMesh::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageRasterMesh.cpp, строка 126 · function

```
void UE::Mutable::Private::ASTOpImageRasterMesh::ForEachChild(const TFunctionRef<void (ASTChild &)> f)
```

AST · строки 126–133

```
128 Вызывает f(mesh)
129 Вызывает f(image)
130 Вызывает f(angleFadeProperties)
131 Вызывает f(mask)
132 Вызывает f(projector)
```

<a id="sym-530752"></a>

## UE::Mutable::Private::ASTOpImageRasterMesh::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageRasterMesh.cpp, строка 137 · function

```
void UE::Mutable::Private::ASTOpImageRasterMesh::Link(FProgram & Program,FLinkerOptions *)
```

AST · строки 137–191

```
140 Если (!LinkedAddress)
142   Объявляет — FOperation::ImageRasterMeshArgs Args;
143   Вызывает FMemory::Memzero(Args)
145   Записывает в Args.BlockId значение BlockId
146   Записывает в Args.LayoutIndex значение LayoutIndex
147   Записывает в Args.sizeX значение SizeX
148   Записывает в Args.sizeY значение SizeY
149   Записывает в Args.SourceSizeX значение SourceSizeX
150   Записывает в Args.SourceSizeY значение SourceSizeY
151   Записывает в Args.CropMinX значение CropMinX
152   Записывает в Args.CropMinY значение CropMinY
153   Записывает в Args.UncroppedSizeX значение UncroppedSizeX
154   Записывает в Args.UncroppedSizeY значение UncroppedSizeY
155   Записывает в Args.bIsRGBFadingEnabled значение bIsRGBFadingEnabled
156   Записывает в Args.bIsAlphaFadingEnabled значение bIsAlphaFadingEnabled
157   Записывает в Args.SamplingMethod значение static_cast<uint8>(SamplingMethod)
158   Записывает в Args.MinFilterMethod значение static_cast<uint8>(MinFilterMethod)
160   Если (mesh)
162     Записывает в Args.mesh значение mesh->LinkedAddress
165   Если (image)
167     Записывает в Args.image значение image->LinkedAddress
170   Если (angleFadeProperties)
172     Записывает в Args.angleFadeProperties значение angleFadeProperties->LinkedAddress
175   Если (mask)
177     Записывает в Args.mask значение mask->LinkedAddress
180   Если (projector)
182     Записывает в Args.projector значение projector->LinkedAddress
185   Операция — ++Program.NumOps
186   Записывает в LinkedAddress значение MakeProgramAddress(GetOpType(), Program.ByteCode.Num())
188   Вызывает AppendCode(Program.ByteCode, GetOpType())
189   Вызывает AppendCode(Program.ByteCode, Args)
```

<a id="sym-530753"></a>

## UE::Mutable::Private::ASTOpImageRasterMesh::GetImageDesc

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageRasterMesh.cpp, строка 195 · function

```
FImageDesc UE::Mutable::Private::ASTOpImageRasterMesh::GetImageDesc(bool returnBestOption,FGetImageDescContext * Context) const
```

AST · строки 195–228

```
197 Объявляет — FImageDesc Result;
200 Объявляет — FGetImageDescContext LocalContext;
201 Если (!Context)
203   Записывает в Context значение &LocalContext
205 Иначе
208   Объявляет — FImageDesc* PtrValue = Context->m_results.Find(this);
209   Если (PtrValue)
211     Возвращает *PtrValue
216 Если (image)
218   Записывает в Result значение image->GetImageDesc( returnBestOption, Context)
219   Записывает в Result.m_size[0] значение SizeX
220   Записывает в Result.m_size[1] значение SizeY
225 Вызывает Context->m_results.Add(this, Result)
227 Возвращает Result
```

<a id="sym-530754"></a>

## UE::Mutable::Private::ASTOpImageRasterMesh::GetImageSizeExpression

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageRasterMesh.cpp, строка 232 · function

```
Ptr<ImageSizeExpression> UE::Mutable::Private::ASTOpImageRasterMesh::GetImageSizeExpression() const
```

AST · строки 232–239

```
234 Объявляет — Ptr<ImageSizeExpression> pRes = new ImageSizeExpression;
235 Записывает в pRes->type значение ImageSizeExpression::ISET_CONSTANT
236 Записывает в pRes->size[0] значение SizeX ? SizeX : 256
237 Записывает в pRes->size[1] значение SizeY ? SizeY : 256
238 Возвращает pRes
```

<a id="sym-530755"></a>

## UE::Mutable::Private::ASTOpImageRasterMesh::OptimiseSemantic

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageRasterMesh.cpp, строка 243 · function

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpImageRasterMesh::OptimiseSemantic(const FModelOptimizationOptions & options,int32 Pass) const
```

AST · строки 243–250

```
245 Объявляет — Ptr<ASTOp> at;
249 Возвращает at
```

<a id="sym-530756"></a>

## UE::Mutable::Private::ASTOpImageRasterMesh::OptimiseSink

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageRasterMesh.cpp, строка 254 · function

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpImageRasterMesh::OptimiseSink(const FModelOptimizationOptions & options,FOptimizeSinkContext & context) const
```

AST · строки 254–412

```
256 Объявляет — Ptr<ASTOp> at;
258 Объявляет — Ptr<ASTOp> OriginalAt = at;
259 Объявляет — Ptr<ASTOp> sourceAt = mesh.child();
260 Объявляет — Ptr<ASTOp> imageAt = image.child();
262 Объявляет — EOpType sourceType = sourceAt->GetOpType();
263 Выбор ветви — switch (sourceType)
266   Ветка EOpType::ME_PROJECT
272     Если (!imageAt)
275       Объявляет — const ASTOpMeshProject* MeshProjectOp = static_cast<const ASTOpMeshProject*>(sourceAt.get());
276       Объявляет — Ptr<ASTOpImageRasterMesh> NewOp = UE::Mutable::Private::Clone<ASTOpImageRasterMesh>(this);
277       Записывает в NewOp->mesh значение MeshProjectOp->Mesh.child()
278       Записывает в at значение NewOp
280     Выходит из ближайшего цикла или switch — break;
283   Ветка EOpType::ME_MORPH
286     Объявляет — const ASTOpMeshMorph* typedSource = static_cast<const ASTOpMeshMorph*>(sourceAt.get());
287     Объявляет — Ptr<ASTOpImageRasterMesh> rasterOp = UE::Mutable::Private::Clone<ASTOpImageRasterMesh>(this);
288     Записывает в rasterOp->mesh значение typedSource->Base.child()
289     Записывает в at значение rasterOp
290     Выходит из ближайшего цикла или switch — break;
293   Ветка EOpType::ME_ADDMETADATA
296     Объявляет — const ASTOpMeshAddMetadata* typedSource = static_cast<const ASTOpMeshAddMetadata*>(sourceAt.get());
297     Объявляет — Ptr<ASTOpImageRasterMesh> rasterOp = UE::Mutable::Private::Clone<ASTOpImageRasterMesh>(this);
298     Записывает в rasterOp->mesh значение typedSource->Source.child()
299     Записывает в at значение rasterOp
300     Выходит из ближайшего цикла или switch — break;
303   Ветка EOpType::ME_CONDITIONAL
305     Объявляет — auto nop = UE::Mutable::Private::Clone<ASTOpConditional>(sourceAt.get());
306     Записывает в nop->type значение EOpType::IM_CONDITIONAL
308     Объявляет — Ptr<ASTOpImageRasterMesh> aOp = UE::Mutable::Private::Clone<ASTOpImageRasterMesh>(this);
309     Записывает в aOp->mesh значение nop->yes.child()
310     Записывает в nop->yes значение aOp
312     Объявляет — Ptr<ASTOpImageRasterMesh> bOp = UE::Mutable::Private::Clone<ASTOpImageRasterMesh>(this);
313     Записывает в bOp->mesh значение nop->no.child()
314     Записывает в nop->no значение bOp
316     Записывает в at значение nop
317     Выходит из ближайшего цикла или switch — break;
320   Ветка EOpType::ME_SWITCH
323     Объявляет — auto nop = UE::Mutable::Private::Clone<ASTOpSwitch>(sourceAt.get());
324     Записывает в nop->Type значение EOpType::IM_SWITCH
326     Если (nop->Default)
328       Объявляет — Ptr<ASTOpImageRasterMesh> defOp = UE::Mutable::Private::Clone<ASTOpImageRasterMesh>(this);
329       Записывает в defOp->mesh значение nop->Default.child()
330       Записывает в nop->Default значение defOp
334     Цикл — for (size_t o = 0; o < nop->Cases.Num(); ++o)
336       Если (nop->Cases[o].Branch)
338         Объявляет — Ptr<ASTOpImageRasterMesh> bOp = UE::Mutable::Private::Clone<ASTOpImageRasterMesh>(this);
339         Записывает в bOp->mesh значение nop->Cases[o].Branch.child()
340         Записывает в nop->Cases[o].Branch значение bOp
344     Записывает в at значение nop
345     Выходит из ближайшего цикла или switch — break;
348   Ветка default
349     Выходит из ближайшего цикла или switch — break;
353 Если (OriginalAt == at && imageAt)
355   Объявляет — EOpType imageType = imageAt->GetOpType();
356   Выбор ветви — switch (imageType)
377     Ветка EOpType::IM_SWITCH
382       Объявляет — auto nop = UE::Mutable::Private::Clone<ASTOpSwitch>(imageAt.get());
384       Если (nop->Default)
386         Объявляет — Ptr<ASTOpImageRasterMesh> defOp = UE::Mutable::Private::Clone<ASTOpImageRasterMesh>(this);
387         Записывает в defOp->image значение nop->Default.child()
388         Записывает в nop->Default значение defOp
392       Цикл — for (size_t o = 0; o < nop->Cases.Num(); ++o)
394         Если (nop->Cases[o].Branch)
396           Объявляет — Ptr<ASTOpImageRasterMesh> bOp = UE::Mutable::Private::Clone<ASTOpImageRasterMesh>(this);
397           Записывает в bOp->image значение nop->Cases[o].Branch.child()
398           Записывает в nop->Cases[o].Branch значение bOp
402       Записывает в at значение nop
403       Выходит из ближайшего цикла или switch — break;
406     Ветка default
407       Выходит из ближайшего цикла или switch — break;
411 Возвращает at
```

<a id="sym-530757"></a>

## UE::Mutable::Private::ASTOpImageRasterMesh::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageRasterMesh.cpp, строка 415 · function

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpImageRasterMesh::GetSourceDataDescriptor(FGetSourceDataDescriptorContext * Context) const
```

AST · строки 415–423

```
417 Если (image)
419   Возвращает image->GetSourceDataDescriptor(Context)
422 Возвращает {}
```

<a id="sym-530758"></a>

## UE::Mutable::Private::ASTOpImageRasterMesh::ASTOpImageRasterMesh

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageRasterMesh.h, строка 49 · prototype

```
UE::Mutable::Private::ASTOpImageRasterMesh::ASTOpImageRasterMesh()
```

[Разбор связанной реализации](symbols-0531.md#sym-530746)

<a id="sym-530759"></a>

## UE::Mutable::Private::ASTOpImageRasterMesh::ASTOpImageRasterMesh

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageRasterMesh.h, строка 50 · prototype

```
UE::Mutable::Private::ASTOpImageRasterMesh::ASTOpImageRasterMesh(const ASTOpImageRasterMesh &)
```

Явное объявление · строки 50–50

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-530760"></a>

## UE::Mutable::Private::ASTOpImageRasterMesh::~ASTOpImageRasterMesh

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageRasterMesh.h, строка 51 · prototype

```
UE::Mutable::Private::ASTOpImageRasterMesh::~ASTOpImageRasterMesh()
```

[Разбор связанной реализации](symbols-0531.md#sym-530747)

<a id="sym-530761"></a>

## UE::Mutable::Private::ASTOpImageRasterMesh::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageRasterMesh.h, строка 53 · function

```
EOpType UE::Mutable::Private::ASTOpImageRasterMesh::GetOpType() const
```

AST · строки 53–53

```
53 Возвращает EOpType::IM_RASTERMESH
```

<a id="sym-530762"></a>

## UE::Mutable::Private::ASTOpImageRasterMesh::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageRasterMesh.h, строка 54 · prototype

```
uint32 UE::Mutable::Private::ASTOpImageRasterMesh::Hash() const
```

[Разбор связанной реализации](symbols-0531.md#sym-530749)

<a id="sym-530763"></a>

## UE::Mutable::Private::ASTOpImageRasterMesh::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageRasterMesh.h, строка 55 · prototype

```
bool UE::Mutable::Private::ASTOpImageRasterMesh::IsEqual(const ASTOp & otherUntyped) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530748)

<a id="sym-530764"></a>

## UE::Mutable::Private::ASTOpImageRasterMesh::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageRasterMesh.h, строка 56 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpImageRasterMesh::Clone(MapChildFuncRef mapChild) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530750)

<a id="sym-530765"></a>

## UE::Mutable::Private::ASTOpImageRasterMesh::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageRasterMesh.h, строка 57 · prototype

```
void UE::Mutable::Private::ASTOpImageRasterMesh::ForEachChild(const TFunctionRef<void (ASTChild &)>)
```

[Разбор связанной реализации](symbols-0531.md#sym-530751)

<a id="sym-530766"></a>

## UE::Mutable::Private::ASTOpImageRasterMesh::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageRasterMesh.h, строка 58 · prototype

```
void UE::Mutable::Private::ASTOpImageRasterMesh::Link(FProgram & program,FLinkerOptions * Options)
```

[Разбор связанной реализации](symbols-0531.md#sym-530752)

<a id="sym-530767"></a>

## UE::Mutable::Private::ASTOpImageRasterMesh::GetImageDesc

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageRasterMesh.h, строка 59 · prototype

```
FImageDesc UE::Mutable::Private::ASTOpImageRasterMesh::GetImageDesc(bool returnBestOption,FGetImageDescContext * context) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530753)

<a id="sym-530768"></a>

## UE::Mutable::Private::ASTOpImageRasterMesh::GetImageSizeExpression

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageRasterMesh.h, строка 60 · prototype

```
Ptr<ImageSizeExpression> UE::Mutable::Private::ASTOpImageRasterMesh::GetImageSizeExpression() const
```

[Разбор связанной реализации](symbols-0531.md#sym-530754)

<a id="sym-530769"></a>

## UE::Mutable::Private::ASTOpImageRasterMesh::OptimiseSemantic

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageRasterMesh.h, строка 61 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpImageRasterMesh::OptimiseSemantic(const FModelOptimizationOptions & options,int32 Pass) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530755)

<a id="sym-530770"></a>

## UE::Mutable::Private::ASTOpImageRasterMesh::OptimiseSink

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageRasterMesh.h, строка 62 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpImageRasterMesh::OptimiseSink(const FModelOptimizationOptions &,FOptimizeSinkContext &) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530756)

<a id="sym-530771"></a>

## UE::Mutable::Private::ASTOpImageRasterMesh::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageRasterMesh.h, строка 63 · prototype

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpImageRasterMesh::GetSourceDataDescriptor(FGetSourceDataDescriptorContext *) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530757)

<a id="sym-530772"></a>

## UE::Mutable::Private::ASTOpImageResize::ASTOpImageResize

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageResize.cpp, строка 32 · function

```
UE::Mutable::Private::ASTOpImageResize::ASTOpImageResize()
```

AST · строки 32–35

```
33 Инициализирует — : Source(this)
34 Пустое тело функции.
```

<a id="sym-530773"></a>

## UE::Mutable::Private::ASTOpImageResize::~ASTOpImageResize

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageResize.cpp, строка 38 · function

```
UE::Mutable::Private::ASTOpImageResize::~ASTOpImageResize()
```

Передаёт управление ASTOp::RemoveChildren без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 38–42

```
41 Вызывает ASTOp::RemoveChildren()
```

<a id="sym-530774"></a>

## UE::Mutable::Private::ASTOpImageResize::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageResize.cpp, строка 45 · function

```
bool UE::Mutable::Private::ASTOpImageResize::IsEqual(const ASTOp & InOther) const
```

AST · строки 45–54

```
47 Если (InOther.GetOpType()==GetOpType())
49   Объявляет — const ASTOpImageResize* Other = static_cast<const ASTOpImageResize*>(&InOther);
50   Возвращает Source == Other->Source && Size == Other->Size
53 Возвращает false
```

<a id="sym-530775"></a>

## UE::Mutable::Private::ASTOpImageResize::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageResize.cpp, строка 57 · function

```
uint32 UE::Mutable::Private::ASTOpImageResize::Hash() const
```

AST · строки 57–65

```
59 Объявляет — uint32 Result = GetTypeHash(GetOpType());
61 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Source))
62 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Size))
64 Возвращает Result
```

<a id="sym-530776"></a>

## UE::Mutable::Private::ASTOpImageResize::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageResize.cpp, строка 68 · function

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpImageResize::Clone(MapChildFuncRef MapChild) const
```

AST · строки 68–74

```
70 Объявляет — Ptr<ASTOpImageResize> New = new ASTOpImageResize();
71 Записывает в New->Source значение MapChild(Source.child())
72 Записывает в New->Size значение Size
73 Возвращает New
```

<a id="sym-530777"></a>

## UE::Mutable::Private::ASTOpImageResize::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageResize.cpp, строка 77 · function

```
void UE::Mutable::Private::ASTOpImageResize::ForEachChild(const TFunctionRef<void (ASTChild &)> Func)
```

Передаёт управление Func с аргументами Source. Сам вызов записан как отдельная инструкция.

AST · строки 77–80

```
79 Вызывает Func(Source)
```

<a id="sym-530778"></a>

## UE::Mutable::Private::ASTOpImageResize::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageResize.cpp, строка 83 · function

```
void UE::Mutable::Private::ASTOpImageResize::Link(FProgram & Program,FLinkerOptions *)
```

AST · строки 83–105

```
86 Если (!LinkedAddress)
88   Объявляет — FOperation::ImageResizeArgs Args;
89   Вызывает FMemory::Memzero(Args)
91   Если (Source)
93     Записывает в Args.Source значение Source->LinkedAddress
96   Записывает в Args.Size[0] значение Size[0]
97   Записывает в Args.Size[1] значение Size[1]
99   Операция — ++Program.NumOps
100   Записывает в LinkedAddress значение MakeProgramAddress(GetOpType(), Program.ByteCode.Num())
102   Вызывает AppendCode(Program.ByteCode, GetOpType())
103   Вызывает AppendCode(Program.ByteCode, Args)
```

<a id="sym-530779"></a>

## UE::Mutable::Private::ASTOpImageResize::GetImageDesc

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageResize.cpp, строка 108 · function

```
FImageDesc UE::Mutable::Private::ASTOpImageResize::GetImageDesc(bool bReturnBestOption,FGetImageDescContext * Context) const
```

AST · строки 108–141

```
110 Объявляет — FImageDesc Result;
113 Объявляет — FGetImageDescContext LocalContext;
114 Если (!Context)
116   Записывает в Context значение &LocalContext
118 Иначе
121   Объявляет — FImageDesc* PtrValue = Context->m_results.Find(this);
122   Если (PtrValue)
124     Возвращает *PtrValue
129 Если (Source)
131   Записывает в Result значение Source->GetImageDesc(bReturnBestOption, Context)
134 Записывает в Result.m_size[0] значение Size[0]
135 Записывает в Result.m_size[1] значение Size[1]
138 Вызывает Context->m_results.Add(this, Result)
140 Возвращает Result
```

<a id="sym-530780"></a>

## UE::Mutable::Private::ASTOpImageResize::GetImageSizeExpression

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageResize.cpp, строка 144 · function

```
Ptr<ImageSizeExpression> UE::Mutable::Private::ASTOpImageResize::GetImageSizeExpression() const
```

AST · строки 144–151

```
146 Объявляет — Ptr<ImageSizeExpression> Res = new ImageSizeExpression;
147 Записывает в Res->type значение ImageSizeExpression::ISET_CONSTANT
148 Записывает в Res->size[0] значение Size[0]
149 Записывает в Res->size[1] значение Size[1]
150 Возвращает Res
```

<a id="sym-530781"></a>

## UE::Mutable::Private::ASTOpImageResize::GetLayoutBlockSize

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageResize.cpp, строка 154 · function

```
void UE::Mutable::Private::ASTOpImageResize::GetLayoutBlockSize(int32 * OutBlockX,int32 * OutBlockY)
```

AST · строки 154–182

```
157 Записывает в *OutBlockX значение 0
158 Записывает в *OutBlockY значение 0
161 Если (Source)
163   Вызывает Source->GetLayoutBlockSize( OutBlockX, OutBlockY )
165   Если (*OutBlockX > 0 && *OutBlockY > 0)
167     Объявляет — FImageDesc SourceDesc = Source->GetImageDesc(false);
168     Если (SourceDesc.m_size[0] > 0 && SourceDesc.m_size[1] > 0)
170       Объявляет — float FactorX = float(Size[0]) / float(SourceDesc.m_size[0]);
171       Объявляет — float FactorY = float(Size[1]) / float(SourceDesc.m_size[1]);
172       Записывает в *OutBlockX значение int32(*OutBlockX * FactorX)
173       Записывает в *OutBlockY значение int32(*OutBlockY * FactorY)
175     Иначе
177       Записывает в *OutBlockX значение 0
178       Записывает в *OutBlockY значение 0
```

<a id="sym-530782"></a>

## UE::Mutable::Private::ASTOpImageResize::IsImagePlainConstant

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageResize.cpp, строка 185 · function

```
bool UE::Mutable::Private::ASTOpImageResize::IsImagePlainConstant(FVector4f & OutColor) const
```

AST · строки 185–196

```
187 Объявляет — bool bResult = true;
188 Записывает в OutColor значение FVector4f(0.0f,0.0f,0.0f,1.0f)
190 Если (Source)
192   Записывает в bResult значение Source->IsImagePlainConstant(OutColor)
195 Возвращает bResult
```

<a id="sym-530783"></a>

## UE::Mutable::Private::ASTOpImageResize::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageResize.cpp, строка 199 · function

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpImageResize::GetSourceDataDescriptor(FGetSourceDataDescriptorContext * Context) const
```

AST · строки 199–207

```
201 Если (Source)
203   Возвращает Source->GetSourceDataDescriptor(Context)
206 Возвращает {}
```

<a id="sym-530784"></a>

## UE::Mutable::Private::ASTOpImageResize::OptimiseSemantic

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageResize.cpp, строка 210 · function

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpImageResize::OptimiseSemantic(const FModelOptimizationOptions &,int32 Pass) const
```

AST · строки 210–236

```
212 Объявляет — Ptr<ASTOp> Result;
214 Объявляет — Ptr<ASTOp> SourceAt = Source.child();
217 Объявляет — EOpType SourceType = SourceAt->GetOpType();
218 Выбор ветви — switch (SourceType)
220   Ветка EOpType::IM_PLAINCOLOR
222     Объявляет — Ptr<ASTOpImagePlainColor> NewOp = UE::Mutable::Private::Clone<ASTOpImagePlainColor>(SourceAt.get());
223     Записывает в NewOp->Size[0] значение Size[0]
224     Записывает в NewOp->Size[1] значение Size[1]
225     Записывает в NewOp->LODs значение 1
226     Записывает в Result значение NewOp
227     Выходит из ближайшего цикла или switch — break;
230   Ветка default
231     Выходит из ближайшего цикла или switch — break;
235 Возвращает Result
```

<a id="sym-530785"></a>

## UE::Mutable::Private::ASTOpImageResize::OptimiseSize

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageResize.cpp, строка 239 · function

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpImageResize::OptimiseSize() const
```

AST · строки 239–565

```
241 Объявляет — Ptr<ASTOp> Result;
243 Объявляет — Ptr<ASTOp> SourceAt = Source.child();
245 Объявляет — EOpType SourceType = SourceAt->GetOpType();
246 Выбор ветви — switch (SourceType)
248   Ветка EOpType::IM_RESIZE
251     Объявляет — Ptr<const ASTOpImageResize> SourceOp = static_cast<const ASTOpImageResize*>(SourceAt.get());
253     Объявляет — Ptr<ASTOpImageResize> NewOp = UE::Mutable::Private::Clone<ASTOpImageResize>(this);
254     Записывает в NewOp->Source значение SourceOp->Source.child()
256     Записывает в Result значение NewOp
257     Выходит из ближайшего цикла или switch — break;
260   Ветка EOpType::IM_CONFORM
263     Объявляет — Ptr<const ASTOpImageConform> SourceOp = static_cast<const ASTOpImageConform*>(SourceAt.get());
265     Объявляет — Ptr<ASTOpImageConform> NewOp = UE::Mutable::Private::Clone<ASTOpImageConform>(SourceOp);
266     Записывает в NewOp->ConformDescriptor.m_size значение FImageSize(Size[0], Size[1])
268     Записывает в Result значение NewOp
269     Выходит из ближайшего цикла или switch — break;
272   Ветка EOpType::IM_PLAINCOLOR
275     Объявляет — Ptr<ASTOpImagePlainColor> SourceOp = UE::Mutable::Private::Clone<ASTOpImagePlainColor>(SourceAt.get());
276     Записывает в SourceOp->Size[0] значение Size[0]
277     Записывает в SourceOp->Size[1] значение Size[1]
278     Записывает в SourceOp->LODs значение 1
279     Записывает в Result значение SourceOp
280     Выходит из ближайшего цикла или switch — break;
283   Ветка EOpType::IM_TRANSFORM
286     Объявляет — Ptr<ASTOpImageTransform> SourceOp = UE::Mutable::Private::Clone<ASTOpImageTransform>(SourceAt.get());
287     Записывает в SourceOp->SizeX значение Size[0]
288     Записывает в SourceOp->SizeY значение Size[1]
289     Записывает в Result значение SourceOp
290     Выходит из ближайшего цикла или switch — break;
293   Ветка EOpType::IM_CONDITIONAL
296     Объявляет — Ptr<ASTOpConditional> NewOp = UE::Mutable::Private::Clone<ASTOpConditional>(SourceAt);
298     Объявляет — Ptr<ASTOpImageResize> AOp = UE::Mutable::Private::Clone<ASTOpImageResize>(this);
299     Записывает в AOp->Source значение NewOp->yes.child()
300     Записывает в NewOp->yes значение AOp
302     Объявляет — Ptr<ASTOpImageResize> BOp = UE::Mutable::Private::Clone<ASTOpImageResize>(this);
303     Записывает в BOp->Source значение NewOp->no.child()
304     Записывает в NewOp->no значение BOp
306     Записывает в Result значение NewOp
307     Выходит из ближайшего цикла или switch — break;
310   Ветка EOpType::IM_SWITCH
313     Объявляет — Ptr<ASTOpSwitch> NewOp = UE::Mutable::Private::Clone<ASTOpSwitch>(SourceAt);
315     Если (NewOp->Default)
317       Объявляет — Ptr<ASTOpImageResize> DefOp = UE::Mutable::Private::Clone<ASTOpImageResize>(this);
318       Записывает в DefOp->Source значение NewOp->Default.child()
319       Записывает в NewOp->Default значение DefOp
322     Перебор — for (ASTOpSwitch::FCase& Case : NewOp->Cases)
324       Если (Case.Branch)
326         Объявляет — Ptr<ASTOpImageResize> CaseOp = UE::Mutable::Private::Clone<ASTOpImageResize>(this);
327         Записывает в CaseOp->Source значение Case.Branch.child()
328         Записывает в Case.Branch значение CaseOp
332     Записывает в Result значение NewOp
333     Выходит из ближайшего цикла или switch — break;
336   Ветка EOpType::IM_SWIZZLE
338     Объявляет — Ptr<ASTOpImageSwizzle> NewOp = UE::Mutable::Private::Clone<ASTOpImageSwizzle>(SourceAt);
339     Цикл — for (int32 ChannelIndex = 0; ChannelIndex < MUTABLE_OP_MAX_SWIZZLE_CHANNELS; ++ChannelIndex)
341       Объявляет — Ptr<ASTOp> OldChannelOp = NewOp->Sources[ChannelIndex].child();
342       Если (OldChannelOp)
344         Объявляет — Ptr<ASTOpImageResize> ChannelResize = UE::Mutable::Private::Clone<ASTOpImageResize>(this);
345         Записывает в ChannelResize->Source значение OldChannelOp
346         Записывает в NewOp->Sources[ChannelIndex] значение ChannelResize
349     Записывает в Result значение NewOp
350     Выходит из ближайшего цикла или switch — break;
353   Ветка EOpType::IM_COMPOSE
355     Объявляет — Ptr<ASTOpImageCompose> NewOp = UE::Mutable::Private::Clone<ASTOpImageCompose>(SourceAt);
357     Объявляет — Ptr<ASTOpImageResize> BaseOp = UE::Mutable::Private::Clone<ASTOpImageResize>(this);
358     Записывает в BaseOp->Source значение NewOp->Base.child()
359     Записывает в NewOp->Base значение BaseOp
361     Объявляет — Ptr<ASTOpImageResize> BlockOp = UE::Mutable::Private::Clone<ASTOpImageResize>(this);
362     Записывает в BlockOp->Source значение NewOp->BlockImage.child()
363     Записывает в NewOp->BlockImage значение BlockOp
365     Если (NewOp->Mask)
367       Объявляет — Ptr<ASTOpImageResize> MaskOp = UE::Mutable::Private::Clone<ASTOpImageResize>(this);
368       Записывает в MaskOp->Source значение NewOp->Mask.child()
369       Записывает в NewOp->Mask значение MaskOp
372     Записывает в Result значение NewOp
373     Выходит из ближайшего цикла или switch — break;
376   Ветка EOpType::IM_MULTICOMPOSE
378     Объявляет — Ptr<ASTOpImageMultiCompose> NewOp = UE::Mutable::Private::Clone<ASTOpImageMultiCompose>(SourceAt);
380     Объявляет — Ptr<ASTOpImageResize> BaseOp = UE::Mutable::Private::Clone<ASTOpImageResize>(this);
381     Записывает в BaseOp->Source значение NewOp->Base.child()
382     Записывает в NewOp->Base значение BaseOp
384     Объявляет — Ptr<ASTOpImageResize> SourceImageOp = UE::Mutable::Private::Clone<ASTOpImageResize>(this);
385     Записывает в SourceImageOp->Source значение NewOp->SourceImage.child()
386     Записывает в NewOp->SourceImage значение SourceImageOp
395     Записывает в Result значение NewOp
396     Выходит из ближайшего цикла или switch — break;
399   Ветка EOpType::IM_RASTERMESH
401     Объявляет — Ptr<ASTOpImageRasterMesh> NewOp = UE::Mutable::Private::Clone<ASTOpImageRasterMesh>(SourceAt);
407     Записывает в NewOp->SizeX значение Size[0]
408     Записывает в NewOp->SizeY значение Size[1]
410     Если (NewOp->mask)
412       Объявляет — Ptr<ASTOpImageResize> MaskOp = UE::Mutable::Private::Clone<ASTOpImageResize>(this);
413       Записывает в MaskOp->Source значение NewOp->mask.child()
414       Записывает в NewOp->mask значение MaskOp
427     Записывает в Result значение NewOp
428     Выходит из ближайшего цикла или switch — break;
431   Ветка EOpType::IM_INTERPOLATE
433     Объявляет — Ptr<ASTOpImageInterpolate> NewOp = UE::Mutable::Private::Clone<ASTOpImageInterpolate>(SourceAt);
435     Цикл — for (int32 TargetIndex = 0; TargetIndex < MUTABLE_OP_MAX_INTERPOLATE_COUNT; ++TargetIndex)
437       Объявляет — Ptr<ASTOp> TargetAt = NewOp->Targets[TargetIndex].child();
438       Если (TargetAt)
440         Объявляет — Ptr<ASTOpImageResize> SourceOp = UE::Mutable::Private::Clone<ASTOpImageResize>(this);
441         Записывает в SourceOp->Source значение TargetAt
442         Записывает в NewOp->Targets[TargetIndex] значение SourceOp
446     Записывает в Result значение NewOp
447     Выходит из ближайшего цикла или switch — break;
450   Ветка EOpType::IM_INVERT
452     Объявляет — Ptr<ASTOpImageInvert> NewOp = UE::Mutable::Private::Clone<ASTOpImageInvert>(SourceAt);
453     Объявляет — Ptr<ASTOp> BaseAt = NewOp->Base.child();
455     Объявляет — Ptr<ASTOpImageResize> NewBase = UE::Mutable::Private::Clone<ASTOpImageResize>(this);
456     Записывает в NewBase->Source значение BaseAt
458     Записывает в NewOp->Base значение NewBase
460     Записывает в Result значение NewOp
461     Выходит из ближайшего цикла или switch — break;
464   Ветка EOpType::IM_PIXELFORMAT
469     Объявляет — Ptr<ASTOpImagePixelFormat> SourceTyped = static_cast<ASTOpImagePixelFormat*>(SourceAt.get());
470     Объявляет — FImageDesc PixelFormatSourceDesc = SourceTyped->Source->GetImageDesc();
471     Если (PixelFormatSourceDesc.m_format != EImageFormat::None && !UE::Mutable::Private::IsCompressedFormat(PixelFormatSourceDesc.m_format))
475       Объявляет — Ptr<ASTOpImagePixelFormat> NewOp = UE::Mutable::Private::Clone<ASTOpImagePixelFormat>(SourceAt);
476       Объявляет — Ptr<ASTOp> BaseAt = NewOp->Source.child();
478       Объявляет — Ptr<ASTOpImageResize> NewBase = UE::Mutable::Private::Clone<ASTOpImageResize>(this);
479       Записывает в NewBase->Source значение BaseAt
481       Записывает в NewOp->Source значение NewBase
483       Записывает в Result значение NewOp
485     Выходит из ближайшего цикла или switch — break;
488   Ветка EOpType::IM_LAYER
490     Объявляет — Ptr<ASTOpImageLayer> NewOp = UE::Mutable::Private::Clone<ASTOpImageLayer>(SourceAt);
492     Объявляет — Ptr<ASTOpImageResize> BaseOp = UE::Mutable::Private::Clone<ASTOpImageResize>(this);
493     Записывает в BaseOp->Source значение NewOp->base.child()
494     Записывает в NewOp->base значение BaseOp
496     Объявляет — Ptr<ASTOpImageResize> blendOp = UE::Mutable::Private::Clone<ASTOpImageResize>(this);
497     Записывает в blendOp->Source значение NewOp->blend.child()
498     Записывает в NewOp->blend значение blendOp
500     Объявляет — Ptr<ASTOp> MaskAt = NewOp->mask.child();
501     Если (MaskAt)
503       Объявляет — Ptr<ASTOpImageResize> ResizedMaskOp = UE::Mutable::Private::Clone<ASTOpImageResize>(this);
504       Записывает в ResizedMaskOp->Source значение MaskAt
505       Записывает в NewOp->mask значение ResizedMaskOp
508     Записывает в Result значение NewOp
509     Выходит из ближайшего цикла или switch — break;
512   Ветка EOpType::IM_LAYERCOLOR
514     Объявляет — Ptr<ASTOpImageLayerColor> NewOp = UE::Mutable::Private::Clone<ASTOpImageLayerColor>(SourceAt);
516     Объявляет — Ptr<ASTOpImageResize> BaseOp = UE::Mutable::Private::Clone<ASTOpImageResize>(this);
517     Записывает в BaseOp->Source значение NewOp->base.child()
518     Записывает в NewOp->base значение BaseOp
520     Объявляет — Ptr<ASTOp> MaskAt = NewOp->mask.child();
521     Если (MaskAt)
523       Объявляет — Ptr<ASTOpImageResize> ResizedMaskOp = UE::Mutable::Private::Clone<ASTOpImageResize>(this);
524       Записывает в ResizedMaskOp->Source значение MaskAt
525       Записывает в NewOp->mask значение ResizedMaskOp
528     Записывает в Result значение NewOp
529     Выходит из ближайшего цикла или switch — break;
532   Ветка EOpType::IM_DISPLACE
537     Объявляет — Ptr<ASTOpImageDisplace> SourceTyped = static_cast<ASTOpImageDisplace*>(SourceAt.get());
538     Объявляет — Ptr<ASTOp> OriginalDisplacementMapOp = SourceTyped->DisplacementMap.child();
539     Если (OriginalDisplacementMapOp->GetOpType() == EOpType::IM_MAKEGROWMAP)
541       Объявляет — Ptr<ASTOpImageDisplace> NewOp = UE::Mutable::Private::Clone<ASTOpImageDisplace>(SourceAt);
543       Объявляет — Ptr<ASTOpImageResize> BaseOp = UE::Mutable::Private::Clone<ASTOpImageResize>(this);
544       Записывает в BaseOp->Source значение NewOp->Source.child()
545       Записывает в NewOp->Source значение BaseOp
548       Объявляет — Ptr<ASTOpImageMakeGrowMap> MapOp = UE::Mutable::Private::Clone<ASTOpImageMakeGrowMap>(OriginalDisplacementMapOp);
549       Записывает в NewOp->DisplacementMap значение MapOp
551       Объявляет — Ptr<ASTOpImageResize> MapSourceOp = UE::Mutable::Private::Clone<ASTOpImageResize>(this);
552       Записывает в MapSourceOp->Source значение MapOp->Mask.child()
553       Записывает в MapOp->Mask значение MapSourceOp
555       Записывает в Result значение NewOp
557     Выходит из ближайшего цикла или switch — break;
560   Ветка default
561     Выходит из ближайшего цикла или switch — break;
564 Возвращает Result
```

<a id="sym-530786"></a>

## UE::Mutable::Private::ASTOpImageResize::ASTOpImageResize

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageResize.h, строка 26 · prototype

```
UE::Mutable::Private::ASTOpImageResize::ASTOpImageResize()
```

[Разбор связанной реализации](symbols-0531.md#sym-530772)

<a id="sym-530787"></a>

## UE::Mutable::Private::ASTOpImageResize::ASTOpImageResize

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageResize.h, строка 27 · prototype

```
UE::Mutable::Private::ASTOpImageResize::ASTOpImageResize(const ASTOpImageResize &)
```

Явное объявление · строки 27–27

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-530788"></a>

## UE::Mutable::Private::ASTOpImageResize::~ASTOpImageResize

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageResize.h, строка 28 · prototype

```
UE::Mutable::Private::ASTOpImageResize::~ASTOpImageResize()
```

[Разбор связанной реализации](symbols-0531.md#sym-530773)

<a id="sym-530789"></a>

## UE::Mutable::Private::ASTOpImageResize::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageResize.h, строка 30 · function

```
EOpType UE::Mutable::Private::ASTOpImageResize::GetOpType() const
```

AST · строки 30–30

```
30 Возвращает EOpType::IM_RESIZE
```

<a id="sym-530790"></a>

## UE::Mutable::Private::ASTOpImageResize::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageResize.h, строка 31 · prototype

```
uint32 UE::Mutable::Private::ASTOpImageResize::Hash() const
```

[Разбор связанной реализации](symbols-0531.md#sym-530775)

<a id="sym-530791"></a>

## UE::Mutable::Private::ASTOpImageResize::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageResize.h, строка 32 · prototype

```
bool UE::Mutable::Private::ASTOpImageResize::IsEqual(const ASTOp &) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530774)

<a id="sym-530792"></a>

## UE::Mutable::Private::ASTOpImageResize::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageResize.h, строка 33 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpImageResize::Clone(MapChildFuncRef) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530776)

<a id="sym-530793"></a>

## UE::Mutable::Private::ASTOpImageResize::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageResize.h, строка 34 · prototype

```
void UE::Mutable::Private::ASTOpImageResize::ForEachChild(const TFunctionRef<void (ASTChild &)>)
```

[Разбор связанной реализации](symbols-0531.md#sym-530777)

<a id="sym-530794"></a>

## UE::Mutable::Private::ASTOpImageResize::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageResize.h, строка 35 · prototype

```
void UE::Mutable::Private::ASTOpImageResize::Link(FProgram &,FLinkerOptions *)
```

[Разбор связанной реализации](symbols-0531.md#sym-530778)

<a id="sym-530795"></a>

## UE::Mutable::Private::ASTOpImageResize::GetImageDesc

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageResize.h, строка 36 · prototype

```
FImageDesc UE::Mutable::Private::ASTOpImageResize::GetImageDesc(bool bReturnBestOption,FGetImageDescContext *) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530779)

<a id="sym-530796"></a>

## UE::Mutable::Private::ASTOpImageResize::GetImageSizeExpression

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageResize.h, строка 37 · prototype

```
Ptr<ImageSizeExpression> UE::Mutable::Private::ASTOpImageResize::GetImageSizeExpression() const
```

[Разбор связанной реализации](symbols-0531.md#sym-530780)

<a id="sym-530797"></a>

## UE::Mutable::Private::ASTOpImageResize::GetLayoutBlockSize

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageResize.h, строка 38 · prototype

```
void UE::Mutable::Private::ASTOpImageResize::GetLayoutBlockSize(int32 * OutBlockX,int32 * OutBlockY)
```

[Разбор связанной реализации](symbols-0531.md#sym-530781)

<a id="sym-530798"></a>

## UE::Mutable::Private::ASTOpImageResize::IsImagePlainConstant

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageResize.h, строка 39 · prototype

```
bool UE::Mutable::Private::ASTOpImageResize::IsImagePlainConstant(FVector4f & color) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530782)

<a id="sym-530799"></a>

## UE::Mutable::Private::ASTOpImageResize::OptimiseSize

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageResize.h, строка 40 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpImageResize::OptimiseSize() const
```

[Разбор связанной реализации](symbols-0531.md#sym-530785)

<a id="sym-530800"></a>

## UE::Mutable::Private::ASTOpImageResize::OptimiseSemantic

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageResize.h, строка 41 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpImageResize::OptimiseSemantic(const FModelOptimizationOptions &,int32 Pass) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530784)

<a id="sym-530801"></a>

## UE::Mutable::Private::ASTOpImageResize::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageResize.h, строка 42 · prototype

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpImageResize::GetSourceDataDescriptor(FGetSourceDataDescriptorContext *) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530783)

<a id="sym-530802"></a>

## UE::Mutable::Private::ASTOpImageResizeLike::ASTOpImageResizeLike

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageResizeLike.cpp, строка 27 · function

```
UE::Mutable::Private::ASTOpImageResizeLike::ASTOpImageResizeLike()
```

AST · строки 27–31

```
28 Инициализирует — : Source(this), SizeSource(this)
30 Пустое тело функции.
```

<a id="sym-530803"></a>

## UE::Mutable::Private::ASTOpImageResizeLike::~ASTOpImageResizeLike

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageResizeLike.cpp, строка 34 · function

```
UE::Mutable::Private::ASTOpImageResizeLike::~ASTOpImageResizeLike()
```

Передаёт управление ASTOp::RemoveChildren без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 34–38

```
37 Вызывает ASTOp::RemoveChildren()
```

<a id="sym-530804"></a>

## UE::Mutable::Private::ASTOpImageResizeLike::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageResizeLike.cpp, строка 41 · function

```
bool UE::Mutable::Private::ASTOpImageResizeLike::IsEqual(const ASTOp & InOther) const
```

AST · строки 41–50

```
43 Если (InOther.GetOpType()==GetOpType())
45   Объявляет — const ASTOpImageResizeLike* Other = static_cast<const ASTOpImageResizeLike*>(&InOther);
46   Возвращает Source == Other->Source && SizeSource == Other->SizeSource
49 Возвращает false
```

<a id="sym-530805"></a>

## UE::Mutable::Private::ASTOpImageResizeLike::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageResizeLike.cpp, строка 53 · function

```
uint32 UE::Mutable::Private::ASTOpImageResizeLike::Hash() const
```

AST · строки 53–61

```
55 Объявляет — uint32 Result = GetTypeHash(GetOpType());
57 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Source))
58 Записывает в Result значение HashCombineFast(Result, GetTypeHash(SizeSource))
60 Возвращает Result
```

<a id="sym-530806"></a>

## UE::Mutable::Private::ASTOpImageResizeLike::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageResizeLike.cpp, строка 64 · function

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpImageResizeLike::Clone(MapChildFuncRef MapChild) const
```

AST · строки 64–70

```
66 Объявляет — Ptr<ASTOpImageResizeLike> New = new ASTOpImageResizeLike();
67 Записывает в New->Source значение MapChild(Source.child())
68 Записывает в New->SizeSource значение MapChild(SizeSource.child())
69 Возвращает New
```

<a id="sym-530807"></a>

## UE::Mutable::Private::ASTOpImageResizeLike::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageResizeLike.cpp, строка 73 · function

```
void UE::Mutable::Private::ASTOpImageResizeLike::ForEachChild(const TFunctionRef<void (ASTChild &)> Func)
```

AST · строки 73–77

```
75 Вызывает Func(Source)
76 Вызывает Func(SizeSource)
```

<a id="sym-530808"></a>

## UE::Mutable::Private::ASTOpImageResizeLike::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageResizeLike.cpp, строка 80 · function

```
void UE::Mutable::Private::ASTOpImageResizeLike::Link(FProgram & Program,FLinkerOptions *)
```

AST · строки 80–104

```
83 Если (!LinkedAddress)
85   Объявляет — FOperation::ImageResizeLikeArgs Args;
86   Вызывает FMemory::Memzero(Args)
88   Если (Source)
90     Записывает в Args.Source значение Source->LinkedAddress
93   Если (SizeSource)
95     Записывает в Args.SizeSource значение SizeSource->LinkedAddress
98   Операция — ++Program.NumOps
99   Записывает в LinkedAddress значение MakeProgramAddress(GetOpType(), Program.ByteCode.Num())
101   Вызывает AppendCode(Program.ByteCode, GetOpType())
102   Вызывает AppendCode(Program.ByteCode, Args)
```

<a id="sym-530809"></a>

## UE::Mutable::Private::ASTOpImageResizeLike::GetImageDesc

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageResizeLike.cpp, строка 107 · function

```
FImageDesc UE::Mutable::Private::ASTOpImageResizeLike::GetImageDesc(bool bReturnBestOption,FGetImageDescContext * Context) const
```

AST · строки 107–146

```
109 Объявляет — FImageDesc Result;
112 Объявляет — FGetImageDescContext LocalContext;
113 Если (!Context)
115   Записывает в Context значение &LocalContext
117 Иначе
120   Объявляет — FImageDesc* PtrValue = Context->m_results.Find(this);
121   Если (PtrValue)
123     Возвращает *PtrValue
128 Если (Source)
130   Записывает в Result значение Source->GetImageDesc(bReturnBestOption, Context)
133 Если (SizeSource)
135   Объявляет — FImageDesc SizeResult = SizeSource->GetImageDesc(bReturnBestOption, Context);
136   Записывает в Result.m_size значение SizeResult.m_size
140 Если (Context)
142   Вызывает Context->m_results.Add(this, Result)
145 Возвращает Result
```

<a id="sym-530810"></a>

## UE::Mutable::Private::ASTOpImageResizeLike::GetImageSizeExpression

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageResizeLike.cpp, строка 149 · function

```
Ptr<ImageSizeExpression> UE::Mutable::Private::ASTOpImageResizeLike::GetImageSizeExpression() const
```

AST · строки 149–157

```
151 Если (SizeSource)
153   Возвращает SizeSource->GetImageSizeExpression()
156 Возвращает new ImageSizeExpression
```

<a id="sym-530811"></a>

## UE::Mutable::Private::ASTOpImageResizeLike::IsImagePlainConstant

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageResizeLike.cpp, строка 160 · function

```
bool UE::Mutable::Private::ASTOpImageResizeLike::IsImagePlainConstant(FVector4f & OutColor) const
```

AST · строки 160–171

```
162 Объявляет — bool bResult = true;
163 Записывает в OutColor значение FVector4f(0.0f,0.0f,0.0f,1.0f)
165 Если (Source)
167   Записывает в bResult значение Source->IsImagePlainConstant(OutColor)
170 Возвращает bResult
```

<a id="sym-530812"></a>

## UE::Mutable::Private::ASTOpImageResizeLike::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageResizeLike.cpp, строка 174 · function

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpImageResizeLike::GetSourceDataDescriptor(FGetSourceDataDescriptorContext * Context) const
```

AST · строки 174–182

```
176 Если (Source)
178   Возвращает Source->GetSourceDataDescriptor(Context)
181 Возвращает {}
```

<a id="sym-530813"></a>

## UE::Mutable::Private::ASTOpImageResizeLike::OptimiseSize

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageResizeLike.cpp, строка 185 · function

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpImageResizeLike::OptimiseSize() const
```

AST · строки 185–232

```
187 Объявляет — Ptr<ASTOp> Result;
189 Если (!Source || !SizeSource)
191   Возвращает Result
194 Объявляет — Ptr<ImageSizeExpression> SourceSize = Source->GetImageSizeExpression();
195 Объявляет — Ptr<ImageSizeExpression> SizeSourceSize = SizeSource->GetImageSizeExpression();
197 Если (*SourceSize == *SizeSourceSize)
199   Записывает в Result значение Source.child()
202 Иначе
202   Если (SizeSourceSize->type == ImageSizeExpression::ISET_CONSTANT)
204     Объявляет — Ptr<ASTOpImageResize> NewOp = new ASTOpImageResize;
205     Записывает в NewOp->Source значение Source.child()
206     Записывает в NewOp->Size[0] значение SizeSourceSize->size[0]
207     Записывает в NewOp->Size[1] значение SizeSourceSize->size[1]
208     Записывает в Result значение NewOp
210   Иначе
210     Если (SizeSourceSize->type == ImageSizeExpression::ISET_LAYOUTFACTOR)
231 Возвращает Result
```

<a id="sym-530814"></a>

## UE::Mutable::Private::ASTOpImageResizeLike::ASTOpImageResizeLike

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageResizeLike.h, строка 26 · prototype

```
UE::Mutable::Private::ASTOpImageResizeLike::ASTOpImageResizeLike()
```

[Разбор связанной реализации](symbols-0531.md#sym-530802)

<a id="sym-530815"></a>

## UE::Mutable::Private::ASTOpImageResizeLike::ASTOpImageResizeLike

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageResizeLike.h, строка 27 · prototype

```
UE::Mutable::Private::ASTOpImageResizeLike::ASTOpImageResizeLike(const ASTOpImageResizeLike &)
```

Явное объявление · строки 27–27

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-530816"></a>

## UE::Mutable::Private::ASTOpImageResizeLike::~ASTOpImageResizeLike

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageResizeLike.h, строка 28 · prototype

```
UE::Mutable::Private::ASTOpImageResizeLike::~ASTOpImageResizeLike()
```

[Разбор связанной реализации](symbols-0531.md#sym-530803)

<a id="sym-530817"></a>

## UE::Mutable::Private::ASTOpImageResizeLike::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageResizeLike.h, строка 30 · function

```
EOpType UE::Mutable::Private::ASTOpImageResizeLike::GetOpType() const
```

AST · строки 30–30

```
30 Возвращает EOpType::IM_RESIZELIKE
```

<a id="sym-530818"></a>

## UE::Mutable::Private::ASTOpImageResizeLike::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageResizeLike.h, строка 31 · prototype

```
uint32 UE::Mutable::Private::ASTOpImageResizeLike::Hash() const
```

[Разбор связанной реализации](symbols-0531.md#sym-530805)

<a id="sym-530819"></a>

## UE::Mutable::Private::ASTOpImageResizeLike::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageResizeLike.h, строка 32 · prototype

```
bool UE::Mutable::Private::ASTOpImageResizeLike::IsEqual(const ASTOp &) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530804)

<a id="sym-530820"></a>

## UE::Mutable::Private::ASTOpImageResizeLike::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageResizeLike.h, строка 33 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpImageResizeLike::Clone(MapChildFuncRef) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530806)

<a id="sym-530821"></a>

## UE::Mutable::Private::ASTOpImageResizeLike::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageResizeLike.h, строка 34 · prototype

```
void UE::Mutable::Private::ASTOpImageResizeLike::ForEachChild(const TFunctionRef<void (ASTChild &)>)
```

[Разбор связанной реализации](symbols-0531.md#sym-530807)

<a id="sym-530822"></a>

## UE::Mutable::Private::ASTOpImageResizeLike::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageResizeLike.h, строка 35 · prototype

```
void UE::Mutable::Private::ASTOpImageResizeLike::Link(FProgram &,FLinkerOptions *)
```

[Разбор связанной реализации](symbols-0531.md#sym-530808)

<a id="sym-530823"></a>

## UE::Mutable::Private::ASTOpImageResizeLike::GetImageDesc

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageResizeLike.h, строка 36 · prototype

```
FImageDesc UE::Mutable::Private::ASTOpImageResizeLike::GetImageDesc(bool bReturnBestOption,FGetImageDescContext *) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530809)

<a id="sym-530824"></a>

## UE::Mutable::Private::ASTOpImageResizeLike::GetImageSizeExpression

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageResizeLike.h, строка 37 · prototype

```
Ptr<ImageSizeExpression> UE::Mutable::Private::ASTOpImageResizeLike::GetImageSizeExpression() const
```

[Разбор связанной реализации](symbols-0531.md#sym-530810)

<a id="sym-530825"></a>

## UE::Mutable::Private::ASTOpImageResizeLike::IsImagePlainConstant

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageResizeLike.h, строка 38 · prototype

```
bool UE::Mutable::Private::ASTOpImageResizeLike::IsImagePlainConstant(FVector4f & color) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530811)

<a id="sym-530826"></a>

## UE::Mutable::Private::ASTOpImageResizeLike::OptimiseSize

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageResizeLike.h, строка 39 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpImageResizeLike::OptimiseSize() const
```

[Разбор связанной реализации](symbols-0531.md#sym-530813)

<a id="sym-530827"></a>

## UE::Mutable::Private::ASTOpImageResizeLike::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageResizeLike.h, строка 40 · prototype

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpImageResizeLike::GetSourceDataDescriptor(FGetSourceDataDescriptorContext *) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530812)

<a id="sym-530828"></a>

## UE::Mutable::Private::ASTOpImageResizeRel::ASTOpImageResizeRel

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageResizeRel.cpp, строка 37 · function

```
UE::Mutable::Private::ASTOpImageResizeRel::ASTOpImageResizeRel()
```

AST · строки 37–40

```
38 Инициализирует — : Source(this)
39 Пустое тело функции.
```

<a id="sym-530829"></a>

## UE::Mutable::Private::ASTOpImageResizeRel::~ASTOpImageResizeRel

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageResizeRel.cpp, строка 43 · function

```
UE::Mutable::Private::ASTOpImageResizeRel::~ASTOpImageResizeRel()
```

Передаёт управление ASTOp::RemoveChildren без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 43–47

```
46 Вызывает ASTOp::RemoveChildren()
```

<a id="sym-530830"></a>

## UE::Mutable::Private::ASTOpImageResizeRel::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageResizeRel.cpp, строка 50 · function

```
bool UE::Mutable::Private::ASTOpImageResizeRel::IsEqual(const ASTOp & InOther) const
```

AST · строки 50–59

```
52 Если (InOther.GetOpType()==GetOpType())
54   Объявляет — const ASTOpImageResizeRel* Other = static_cast<const ASTOpImageResizeRel*>(&InOther);
55   Возвращает Source == Other->Source && Factor == Other->Factor
58 Возвращает false
```

<a id="sym-530831"></a>

## UE::Mutable::Private::ASTOpImageResizeRel::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageResizeRel.cpp, строка 62 · function

```
uint32 UE::Mutable::Private::ASTOpImageResizeRel::Hash() const
```

AST · строки 62–70

```
64 Объявляет — uint32 Result = GetTypeHash(GetOpType());
66 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Source))
67 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Factor))
69 Возвращает Result
```

<a id="sym-530832"></a>

## UE::Mutable::Private::ASTOpImageResizeRel::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageResizeRel.cpp, строка 73 · function

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpImageResizeRel::Clone(MapChildFuncRef MapChild) const
```

AST · строки 73–79

```
75 Объявляет — Ptr<ASTOpImageResizeRel> New = new ASTOpImageResizeRel();
76 Записывает в New->Source значение MapChild(Source.child())
77 Записывает в New->Factor значение Factor
78 Возвращает New
```

<a id="sym-530833"></a>

## UE::Mutable::Private::ASTOpImageResizeRel::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageResizeRel.cpp, строка 82 · function

```
void UE::Mutable::Private::ASTOpImageResizeRel::ForEachChild(const TFunctionRef<void (ASTChild &)> Func)
```

Передаёт управление Func с аргументами Source. Сам вызов записан как отдельная инструкция.

AST · строки 82–85

```
84 Вызывает Func(Source)
```

<a id="sym-530834"></a>

## UE::Mutable::Private::ASTOpImageResizeRel::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageResizeRel.cpp, строка 88 · function

```
void UE::Mutable::Private::ASTOpImageResizeRel::Link(FProgram & Program,FLinkerOptions *)
```

AST · строки 88–110

```
91 Если (!LinkedAddress)
93   Объявляет — FOperation::ImageResizeRelArgs Args;
94   Вызывает FMemory::Memzero(Args)
96   Если (Source)
98     Записывает в Args.Source значение Source->LinkedAddress
101   Записывает в Args.Factor[0] значение Factor[0]
102   Записывает в Args.Factor[1] значение Factor[1]
104   Операция — ++Program.NumOps
105   Записывает в LinkedAddress значение MakeProgramAddress(GetOpType(), Program.ByteCode.Num())
107   Вызывает AppendCode(Program.ByteCode, GetOpType())
108   Вызывает AppendCode(Program.ByteCode, Args)
```

<a id="sym-530835"></a>

## UE::Mutable::Private::ASTOpImageResizeRel::GetImageDesc

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageResizeRel.cpp, строка 113 · function

```
FImageDesc UE::Mutable::Private::ASTOpImageResizeRel::GetImageDesc(bool bReturnBestOption,FGetImageDescContext * Context) const
```

AST · строки 113–149

```
115 Объявляет — FImageDesc Result;
118 Объявляет — FGetImageDescContext LocalContext;
119 Если (!Context)
121   Записывает в Context значение &LocalContext
123 Иначе
126   Объявляет — FImageDesc* PtrValue = Context->m_results.Find(this);
127   Если (PtrValue)
129     Возвращает *PtrValue
134 Если (Source)
136   Записывает в Result значение Source->GetImageDesc(bReturnBestOption, Context)
139 Записывает в Result.m_size[0] значение uint16(Result.m_size[0] * Factor[0])
140 Записывает в Result.m_size[1] значение uint16(Result.m_size[1] * Factor[1])
143 Если (Context)
145   Вызывает Context->m_results.Add(this, Result)
148 Возвращает Result
```

<a id="sym-530836"></a>

## UE::Mutable::Private::ASTOpImageResizeRel::GetImageSizeExpression

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageResizeRel.cpp, строка 152 · function

```
Ptr<ImageSizeExpression> UE::Mutable::Private::ASTOpImageResizeRel::GetImageSizeExpression() const
```

AST · строки 152–177

```
154 Объявляет — Ptr<ImageSizeExpression> Res;
156 Если (Source)
158   Записывает в Res значение Source->GetImageSizeExpression()
159   Если (Res->type == ImageSizeExpression::ISET_CONSTANT)
161     Записывает в Res->size[0] значение uint16(Res->size[0] * Factor[0])
162     Записывает в Res->size[1] значение uint16(Res->size[1] * Factor[1])
164   Иначе
167     Записывает в Res значение new ImageSizeExpression()
168     Записывает в Res->type значение ImageSizeExpression::ISET_UNKNOWN
171 Иначе
173   Записывает в Res значение new ImageSizeExpression
176 Возвращает Res
```

<a id="sym-530837"></a>

## UE::Mutable::Private::ASTOpImageResizeRel::GetLayoutBlockSize

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageResizeRel.cpp, строка 180 · function

```
void UE::Mutable::Private::ASTOpImageResizeRel::GetLayoutBlockSize(int32 * OutBlockX,int32 * OutBlockY)
```

AST · строки 180–206

```
183 Записывает в *OutBlockX значение 0
184 Записывает в *OutBlockY значение 0
187 Если (Source)
189   Вызывает Source->GetLayoutBlockSize( OutBlockX, OutBlockY )
191   Если (*OutBlockX > 0 && *OutBlockY > 0)
193     Объявляет — FImageDesc SourceDesc = Source->GetImageDesc(false);
194     Если (SourceDesc.m_size[0] > 0 && SourceDesc.m_size[1] > 0)
196       Записывает в *OutBlockX значение int32(*OutBlockX * Factor[0])
197       Записывает в *OutBlockY значение int32(*OutBlockY * Factor[1])
199     Иначе
201       Записывает в *OutBlockX значение 0
202       Записывает в *OutBlockY значение 0
```

<a id="sym-530838"></a>

## UE::Mutable::Private::ASTOpImageResizeRel::IsImagePlainConstant

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageResizeRel.cpp, строка 209 · function

```
bool UE::Mutable::Private::ASTOpImageResizeRel::IsImagePlainConstant(FVector4f & OutColor) const
```

AST · строки 209–220

```
211 Объявляет — bool bResult = true;
212 Записывает в OutColor значение FVector4f(0.0f,0.0f,0.0f,1.0f)
214 Если (Source)
216   Записывает в bResult значение Source->IsImagePlainConstant(OutColor)
219 Возвращает bResult
```

<a id="sym-530839"></a>

## UE::Mutable::Private::ASTOpImageResizeRel::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageResizeRel.cpp, строка 223 · function

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpImageResizeRel::GetSourceDataDescriptor(FGetSourceDataDescriptorContext * Context) const
```

AST · строки 223–231

```
225 Если (Source)
227   Возвращает Source->GetSourceDataDescriptor(Context)
230 Возвращает {}
```

<a id="sym-530840"></a>

## UE::Mutable::Private::ASTOpImageResizeRel::OptimiseSemantic

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageResizeRel.cpp, строка 234 · function

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpImageResizeRel::OptimiseSemantic(const FModelOptimizationOptions &,int32 Pass) const
```

AST · строки 234–276

```
236 Объявляет — Ptr<ASTOp> Result;
238 Объявляет — Ptr<ASTOp> SourceAt = Source.child();
241 Объявляет — EOpType SourceType = SourceAt->GetOpType();
242 Выбор ветви — switch (SourceType)
244   Ветка EOpType::IM_RESIZE
246     Объявляет — Ptr<ASTOpImageResize> NewOp = UE::Mutable::Private::Clone<ASTOpImageResize>(SourceAt.get());
247     Записывает в NewOp->Size[0] значение int16(NewOp->Size[0] * Factor[0])
248     Записывает в NewOp->Size[1] значение int16(NewOp->Size[1] * Factor[1])
250     Записывает в Result значение NewOp
251     Выходит из ближайшего цикла или switch — break;
253   Ветка EOpType::IM_CONFORM
257     Объявляет — Ptr<ASTOpImageConform> NewOp = UE::Mutable::Private::Clone<ASTOpImageConform>(SourceAt.get());
259     Если (NewOp->ConformDescriptor.m_size != FImageSize(0,0))
261       Объявляет — FImageSize ConformSize = NewOp->ConformDescriptor.m_size;
262       Записывает в NewOp->ConformDescriptor.m_size значение FImageSize(int16(ConformSize.X * Factor[0]), int16(ConformSize.Y * Factor[1]))
264       Записывает в Result значение NewOp
266     Выходит из ближайшего цикла или switch — break;
270   Ветка default
271     Выходит из ближайшего цикла или switch — break;
275 Возвращает Result
```

<a id="sym-530841"></a>

## UE::Mutable::Private::Sink_ImageResizeRelAST::Apply

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageResizeRel.cpp, строка 283 · function

```
Ptr<ASTOp> UE::Mutable::Private::Sink_ImageResizeRelAST::Apply(const ASTOpImageResizeRel * InRoot)
```

AST · строки 283–298

```
285 Записывает в Root значение InRoot
286 Вызывает OldToNew.Empty()
288 Записывает в InitialSource значение InRoot->Source.child()
289 Объявляет — Ptr<ASTOp> newSource = Visit(InitialSource, InRoot);
292 Если (newSource != InitialSource)
294   Возвращает newSource
297 Возвращает nullptr
```

<a id="sym-530842"></a>

## UE::Mutable::Private::Sink_ImageResizeRelAST::Visit

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageResizeRel.cpp, строка 307 · function

```
Ptr<ASTOp> UE::Mutable::Private::Sink_ImageResizeRelAST::Visit(Ptr<ASTOp> at,const ASTOpImageResizeRel * CurrentSinkingOp)
```

AST · строки 307–635

```
309 Если (!at)
309   Возвращает nullptr
312 Объявляет — const Ptr<ASTOp>* Cached = OldToNew.Find({ at, CurrentSinkingOp });
313 Если (Cached)
315   Возвращает *Cached
318 Объявляет — float ScaleX = CurrentSinkingOp->Factor[0];
319 Объявляет — float ScaleY = CurrentSinkingOp->Factor[1];
321 Объявляет — Ptr<ASTOp> Result = at;
322 Выбор ветви — switch (at->GetOpType())
325   Ветка EOpType::IM_CONDITIONAL
328     Объявляет — auto NewOp = UE::Mutable::Private::Clone<ASTOpConditional>(at);
329     Записывает в NewOp->yes значение Visit(NewOp->yes.child(), CurrentSinkingOp)
330     Записывает в NewOp->no значение Visit(NewOp->no.child(), CurrentSinkingOp)
331     Записывает в Result значение NewOp
332     Выходит из ближайшего цикла или switch — break;
335   Ветка EOpType::IM_PIXELFORMAT
338     Объявляет — Ptr<ASTOpImagePixelFormat> NewOp = UE::Mutable::Private::Clone<ASTOpImagePixelFormat>(at);
339     Записывает в NewOp->Source значение Visit(NewOp->Source.child(), CurrentSinkingOp)
340     Записывает в Result значение NewOp
341     Выходит из ближайшего цикла или switch — break;
344   Ветка EOpType::IM_SWITCH
347     Объявляет — Ptr<ASTOpSwitch> NewOp = UE::Mutable::Private::Clone<ASTOpSwitch>(at);
348     Записывает в NewOp->Default значение Visit(NewOp->Default.child(), CurrentSinkingOp)
349     Перебор — for (ASTOpSwitch::FCase& c : NewOp->Cases)
351       Записывает в c.Branch значение Visit(c.Branch.child(), CurrentSinkingOp)
353     Записывает в Result значение NewOp
354     Выходит из ближайшего цикла или switch — break;
357   Ветка EOpType::IM_SWIZZLE
359     Объявляет — Ptr<ASTOpImageSwizzle> NewOp = UE::Mutable::Private::Clone<ASTOpImageSwizzle>(at);
360     Цикл — for (int32 s = 0; s < MUTABLE_OP_MAX_SWIZZLE_CHANNELS; ++s)
362       Объявляет — Ptr<ASTOp> channelOp = NewOp->Sources[s].child();
363       Если (channelOp)
365         Записывает в NewOp->Sources[s] значение Visit(channelOp, CurrentSinkingOp)
368     Записывает в Result значение NewOp
369     Выходит из ближайшего цикла или switch — break;
372   Ветка EOpType::IM_COMPOSE
376     Объявляет — bool acceptable = false;
378     Объявляет — const ASTOpImageCompose* typedAt = static_cast<const ASTOpImageCompose*>(at.get());
379     Объявляет — Ptr<ASTOp> originalBaseOp = typedAt->Base.child();
382     Объявляет — int32 layoutBlockPixelsX = 0;
383     Объявляет — int32 layoutBlockPixelsY = 0;
384     Вызывает originalBaseOp->GetLayoutBlockSize(&layoutBlockPixelsX, &layoutBlockPixelsY)
386     Объявляет — int32 scaledLayoutBlockPixelsX = int32(layoutBlockPixelsX * ScaleX);
387     Объявляет — int32 scaledLayoutBlockPixelsY = int32(layoutBlockPixelsY * ScaleY);
388     Объявляет — int32 unscaledLayoutBlockPixelsX = int32(scaledLayoutBlockPixelsX / ScaleX);
389     Объявляет — int32 unscaledLayoutBlockPixelsY = int32(scaledLayoutBlockPixelsY / ScaleY);
390     Записывает в acceptable значение (layoutBlockPixelsX != 0 && layoutBlockPixelsY != 0) && (layoutBlockPixelsX == unscaledLayoutBlockPixelsX) && (layoutBlockPixelsY == unscaledLayoutBlockPixelsY)
398     Если (acceptable)
400       Объявляет — Ptr<ASTOpImageCompose> NewOp = UE::Mutable::Private::Clone<ASTOpImageCompose>(at);
402       Объявляет — Ptr<ASTOp> baseOp = NewOp->Base.child();
403       Записывает в NewOp->Base значение Visit(baseOp, CurrentSinkingOp)
405       Объявляет — Ptr<ASTOp> blockOp = NewOp->BlockImage.child();
406       Записывает в NewOp->BlockImage значение Visit(blockOp, CurrentSinkingOp)
408       Записывает в Result значение NewOp
411     Выходит из ближайшего цикла или switch — break;
414   Ветка EOpType::IM_MULTICOMPOSE
418     Объявляет — bool bIsAcceptable = false;
420     Объявляет — const ASTOpImageMultiCompose* TypedAt = static_cast<const ASTOpImageMultiCompose*>(at.get());
421     Объявляет — Ptr<ASTOp> OriginalBaseOp = TypedAt->Base.child();
424     Объявляет — int32 LayoutBlockPixelsX = 0;
425     Объявляет — int32 LayoutBlockPixelsY = 0;
426     Вызывает OriginalBaseOp->GetLayoutBlockSize(&LayoutBlockPixelsX, &LayoutBlockPixelsY)
428     Объявляет — int32 ScaledLayoutBlockPixelsX = int32(LayoutBlockPixelsX * ScaleX);
429     Объявляет — int32 ScaledLayoutBlockPixelsY = int32(LayoutBlockPixelsY * ScaleY);
430     Объявляет — int32 UnscaledLayoutBlockPixelsX = int32(ScaledLayoutBlockPixelsX / ScaleX);
431     Объявляет — int32 UnscaledLayoutBlockPixelsY = int32(ScaledLayoutBlockPixelsY / ScaleY);
432     Записывает в bIsAcceptable значение (LayoutBlockPixelsX != 0 && LayoutBlockPixelsY != 0) && (LayoutBlockPixelsX == UnscaledLayoutBlockPixelsX) && (LayoutBlockPixelsY == UnscaledLayoutBlockPixelsY)
440     Если (bIsAcceptable)
442       Объявляет — Ptr<ASTOpImageMultiCompose> NewOp = UE::Mutable::Private::Clone<ASTOpImageMultiCompose>(at);
444       Объявляет — Ptr<ASTOp> baseOp = NewOp->Base.child();
445       Записывает в NewOp->Base значение Visit(baseOp, CurrentSinkingOp)
447       Объявляет — Ptr<ASTOp> SourceImageOp = NewOp->SourceImage.child();
448       Записывает в NewOp->SourceImage значение Visit(SourceImageOp, CurrentSinkingOp)
450       Записывает в Result значение NewOp
453     Выходит из ближайшего цикла или switch — break;
456   Ветка EOpType::IM_PATCH
458     Объявляет — Ptr<ASTOpImagePatch> NewOp = UE::Mutable::Private::Clone<ASTOpImagePatch>(at);
460     Записывает в NewOp->base значение Visit(NewOp->base.child(), CurrentSinkingOp)
461     Записывает в NewOp->patch значение Visit(NewOp->patch.child(), CurrentSinkingOp)
464     Записывает в NewOp->location[0] значение uint16(NewOp->location[0] * ScaleX)
465     Записывает в NewOp->location[1] значение uint16(NewOp->location[1] * ScaleY)
467     Записывает в Result значение NewOp
469     Выходит из ближайшего цикла или switch — break;
472   Ветка EOpType::IM_MIPMAP
474     Объявляет — Ptr<ASTOpImageMipmap> NewOp = UE::Mutable::Private::Clone<ASTOpImageMipmap>(at.get());
475     Объявляет — Ptr<ASTOp> baseOp = NewOp->Source.child();
476     Записывает в NewOp->Source значение Visit(baseOp, CurrentSinkingOp)
477     Записывает в Result значение NewOp
478     Выходит из ближайшего цикла или switch — break;
481   Ветка EOpType::IM_INTERPOLATE
483     Объявляет — Ptr<ASTOpImageInterpolate> NewOp = UE::Mutable::Private::Clone<ASTOpImageInterpolate>(at);
485     Цикл — for (int32 v = 0; v < MUTABLE_OP_MAX_INTERPOLATE_COUNT; ++v)
487       Объявляет — Ptr<ASTOp> Child = NewOp->Targets[v].child();
488       Объявляет — Ptr<ASTOp> bOp = Visit(Child, CurrentSinkingOp);
489       Записывает в NewOp->Targets[v] значение bOp
492     Записывает в Result значение NewOp
493     Выходит из ближайшего цикла или switch — break;
496   Ветка EOpType::IM_MULTILAYER
498     Объявляет — Ptr<ASTOpImageMultiLayer> nop = UE::Mutable::Private::Clone<ASTOpImageMultiLayer>(at);
499     Записывает в nop->base значение Visit(nop->base.child(), CurrentSinkingOp)
500     Записывает в nop->mask значение Visit(nop->mask.child(), CurrentSinkingOp)
501     Записывает в nop->blend значение Visit(nop->blend.child(), CurrentSinkingOp)
502     Записывает в Result значение nop
503     Выходит из ближайшего цикла или switch — break;
506   Ветка EOpType::IM_LAYER
508     Объявляет — Ptr<ASTOpImageLayer> nop = UE::Mutable::Private::Clone<ASTOpImageLayer>(at);
510     Объявляет — Ptr<ASTOp> aOp = nop->base.child();
511     Записывает в nop->base значение Visit(aOp, CurrentSinkingOp)
513     Объявляет — Ptr<ASTOp> bOp = nop->blend.child();
514     Записывает в nop->blend значение Visit(bOp, CurrentSinkingOp)
516     Объявляет — Ptr<ASTOp> mOp = nop->mask.child();
517     Записывает в nop->mask значение Visit(mOp, CurrentSinkingOp)
519     Записывает в Result значение nop
520     Выходит из ближайшего цикла или switch — break;
523   Ветка EOpType::IM_LAYERCOLOR
525     Объявляет — Ptr<ASTOpImageLayerColor> nop = UE::Mutable::Private::Clone<ASTOpImageLayerColor>(at);
527     Объявляет — Ptr<ASTOp> aOp = nop->base.child();
528     Записывает в nop->base значение Visit(aOp, CurrentSinkingOp)
530     Объявляет — Ptr<ASTOp> mOp = nop->mask.child();
531     Записывает в nop->mask значение Visit(mOp, CurrentSinkingOp)
533     Записывает в Result значение nop
534     Выходит из ближайшего цикла или switch — break;
537   Ветка EOpType::IM_DISPLACE
539     Объявляет — Ptr<ASTOpImageDisplace> nop = UE::Mutable::Private::Clone<ASTOpImageDisplace>(at);
541     Объявляет — Ptr<ASTOp> sourceOp = nop->Source.child();
542     Записывает в nop->Source значение Visit(sourceOp, CurrentSinkingOp)
544     Объявляет — Ptr<ASTOp> mapOp = nop->DisplacementMap.child();
545     Записывает в nop->DisplacementMap значение Visit(mapOp, CurrentSinkingOp)
548     Если (mapOp->GetOpType() == EOpType::IM_MAKEGROWMAP)
550       Записывает в Result значение nop
552     Иначе
557     Выходит из ближайшего цикла или switch — break;
560   Ветка EOpType::IM_MAKEGROWMAP
562     Объявляет — Ptr<ASTOpImageMakeGrowMap> nop = UE::Mutable::Private::Clone<ASTOpImageMakeGrowMap>(at);
563     Объявляет — Ptr<ASTOp> maskOp = nop->Mask.child();
564     Записывает в nop->Mask значение Visit(maskOp, CurrentSinkingOp)
565     Записывает в Result значение nop
566     Выходит из ближайшего цикла или switch — break;
569   Ветка EOpType::IM_INVERT
571     Объявляет — Ptr<ASTOpImageInvert> nop = UE::Mutable::Private::Clone<ASTOpImageInvert>(at);
572     Объявляет — Ptr<ASTOp> maskOp = nop->Base.child();
573     Записывает в nop->Base значение Visit(maskOp, CurrentSinkingOp)
574     Записывает в Result значение nop
575     Выходит из ближайшего цикла или switch — break;
578   Ветка EOpType::IM_SATURATE
580     Объявляет — Ptr<ASTOpImageSaturate> NewOp = UE::Mutable::Private::Clone<ASTOpImageSaturate>(at);
581     Записывает в NewOp->Base значение Visit(NewOp->Base.child(), CurrentSinkingOp)
582     Записывает в Result значение NewOp
583     Выходит из ближайшего цикла или switch — break;
586   Ветка EOpType::IM_TRANSFORM
589     Объявляет — const ASTOpImageTransform* TypedAt = static_cast<const ASTOpImageTransform*>(at.get());
590     Если (TypedAt->SizeX == 0 && TypedAt->SizeY == 0)
592       Объявляет — Ptr<ASTOpImageTransform> NewOp = UE::Mutable::Private::Clone<ASTOpImageTransform>(at);
593       Объявляет — Ptr<ASTOp> MaskOp = NewOp->Base.child();
594       Записывает в NewOp->Base значение Visit(MaskOp, CurrentSinkingOp)
595       Записывает в Result значение NewOp
598     Выходит из ближайшего цикла или switch — break;
601   Ветка EOpType::IM_RASTERMESH
603     Объявляет — Ptr<ASTOpImageRasterMesh> nop = UE::Mutable::Private::Clone<ASTOpImageRasterMesh>(at);
604     Объявляет — Ptr<ASTOp> maskOp = nop->mask.child();
605     Записывает в nop->mask значение Visit(maskOp, CurrentSinkingOp)
613     Записывает в nop->SizeX значение uint16(nop->SizeX * ScaleX + 0.5f)
614     Записывает в nop->SizeY значение uint16(nop->SizeY * ScaleY + 0.5f)
615     Записывает в Result значение nop
616     Выходит из ближайшего цикла или switch — break;
619   Ветка default
620     Выходит из ближайшего цикла или switch — break;
624 Если (at == Result && at != InitialSource)
626   Объявляет — Ptr<ASTOpImageResizeRel> NewOp = UE::Mutable::Private::Clone<ASTOpImageResizeRel>(CurrentSinkingOp);
627   Записывает в NewOp->Source значение at
629   Записывает в Result значение NewOp
632 Вызывает OldToNew.Add({ at, CurrentSinkingOp }, Result)
634 Возвращает Result
```

<a id="sym-530843"></a>

## UE::Mutable::Private::ASTOpImageResizeRel::OptimiseSize

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageResizeRel.cpp, строка 639 · function

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpImageResizeRel::OptimiseSize() const
```

AST · строки 639–704

```
641 Объявляет — Ptr<ASTOp> Result;
643 Объявляет — Ptr<ASTOp> SourceAt = Source.child();
646 Объявляет — EOpType SourceType = SourceAt->GetOpType();
647 Выбор ветви — switch (SourceType)
650   Ветка EOpType::IM_BLANKLAYOUT
652     Объявляет — Ptr<ASTOpImageBlankLayout> NewOp = UE::Mutable::Private::Clone<ASTOpImageBlankLayout>(SourceAt);
653     Записывает в NewOp->BlockSize[0] значение uint16(NewOp->BlockSize[0] * Factor[0] + 0.5f)
654     Записывает в NewOp->BlockSize[1] значение uint16(NewOp->BlockSize[1] * Factor[1] + 0.5f)
655     Записывает в Result значение NewOp
656     Выходит из ближайшего цикла или switch — break;
659   Ветка EOpType::IM_PLAINCOLOR
661     Объявляет — Ptr<ASTOpImagePlainColor> NewOp = UE::Mutable::Private::Clone<ASTOpImagePlainColor>(SourceAt);
662     Записывает в NewOp->Size[0] значение FMath::CeilToInt(NewOp->Size[0] * Factor[0])
663     Записывает в NewOp->Size[1] значение FMath::CeilToInt(NewOp->Size[1] * Factor[1])
664     Записывает в NewOp->LODs значение 1
665     Записывает в Result значение NewOp
666     Выходит из ближайшего цикла или switch — break;
669   Ветка EOpType::IM_TRANSFORM
672     Объявляет — const ASTOpImageTransform* typedAt = static_cast<const ASTOpImageTransform*>(SourceAt.get());
673     Если (typedAt->SizeX != 0 && typedAt->SizeY != 0)
676       Объявляет — Ptr<ASTOpImageTransform> sourceOp = UE::Mutable::Private::Clone<ASTOpImageTransform>(SourceAt.get());
677       Записывает в sourceOp->SizeX значение FMath::CeilToInt32(sourceOp->SizeX * Factor[0])
678       Записывает в sourceOp->SizeY значение FMath::CeilToInt32(sourceOp->SizeY * Factor[1])
679       Записывает в Result значение sourceOp
681     Выходит из ближайшего цикла или switch — break;
693   Ветка default
695     Объявляет — Sink_ImageResizeRelAST sinker;
696     Записывает в Result значение sinker.Apply(this)
698     Выходит из ближайшего цикла или switch — break;
703 Возвращает Result
```

<a id="sym-530844"></a>

## UE::Mutable::Private::ASTOpImageResizeRel::ASTOpImageResizeRel

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageResizeRel.h, строка 26 · prototype

```
UE::Mutable::Private::ASTOpImageResizeRel::ASTOpImageResizeRel()
```

[Разбор связанной реализации](symbols-0531.md#sym-530828)

<a id="sym-530845"></a>

## UE::Mutable::Private::ASTOpImageResizeRel::ASTOpImageResizeRel

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageResizeRel.h, строка 27 · prototype

```
UE::Mutable::Private::ASTOpImageResizeRel::ASTOpImageResizeRel(const ASTOpImageResizeRel &)
```

Явное объявление · строки 27–27

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-530846"></a>

## UE::Mutable::Private::ASTOpImageResizeRel::~ASTOpImageResizeRel

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageResizeRel.h, строка 28 · prototype

```
UE::Mutable::Private::ASTOpImageResizeRel::~ASTOpImageResizeRel()
```

[Разбор связанной реализации](symbols-0531.md#sym-530829)

<a id="sym-530847"></a>

## UE::Mutable::Private::ASTOpImageResizeRel::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageResizeRel.h, строка 30 · function

```
EOpType UE::Mutable::Private::ASTOpImageResizeRel::GetOpType() const
```

AST · строки 30–30

```
30 Возвращает EOpType::IM_RESIZEREL
```

<a id="sym-530848"></a>

## UE::Mutable::Private::ASTOpImageResizeRel::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageResizeRel.h, строка 31 · prototype

```
uint32 UE::Mutable::Private::ASTOpImageResizeRel::Hash() const
```

[Разбор связанной реализации](symbols-0531.md#sym-530831)

<a id="sym-530849"></a>

## UE::Mutable::Private::ASTOpImageResizeRel::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageResizeRel.h, строка 32 · prototype

```
bool UE::Mutable::Private::ASTOpImageResizeRel::IsEqual(const ASTOp &) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530830)

<a id="sym-530850"></a>

## UE::Mutable::Private::ASTOpImageResizeRel::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageResizeRel.h, строка 33 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpImageResizeRel::Clone(MapChildFuncRef) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530832)

<a id="sym-530851"></a>

## UE::Mutable::Private::ASTOpImageResizeRel::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageResizeRel.h, строка 34 · prototype

```
void UE::Mutable::Private::ASTOpImageResizeRel::ForEachChild(const TFunctionRef<void (ASTChild &)>)
```

[Разбор связанной реализации](symbols-0531.md#sym-530833)

<a id="sym-530852"></a>

## UE::Mutable::Private::ASTOpImageResizeRel::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageResizeRel.h, строка 35 · prototype

```
void UE::Mutable::Private::ASTOpImageResizeRel::Link(FProgram &,FLinkerOptions *)
```

[Разбор связанной реализации](symbols-0531.md#sym-530834)

<a id="sym-530853"></a>

## UE::Mutable::Private::ASTOpImageResizeRel::GetImageDesc

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageResizeRel.h, строка 36 · prototype

```
FImageDesc UE::Mutable::Private::ASTOpImageResizeRel::GetImageDesc(bool bReturnBestOption,FGetImageDescContext *) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530835)

<a id="sym-530854"></a>

## UE::Mutable::Private::ASTOpImageResizeRel::GetImageSizeExpression

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageResizeRel.h, строка 37 · prototype

```
Ptr<ImageSizeExpression> UE::Mutable::Private::ASTOpImageResizeRel::GetImageSizeExpression() const
```

[Разбор связанной реализации](symbols-0531.md#sym-530836)

<a id="sym-530855"></a>

## UE::Mutable::Private::ASTOpImageResizeRel::GetLayoutBlockSize

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageResizeRel.h, строка 38 · prototype

```
void UE::Mutable::Private::ASTOpImageResizeRel::GetLayoutBlockSize(int32 * OutBlockX,int32 * OutBlockY)
```

[Разбор связанной реализации](symbols-0531.md#sym-530837)

<a id="sym-530856"></a>

## UE::Mutable::Private::ASTOpImageResizeRel::IsImagePlainConstant

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageResizeRel.h, строка 39 · prototype

```
bool UE::Mutable::Private::ASTOpImageResizeRel::IsImagePlainConstant(FVector4f & color) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530838)

<a id="sym-530857"></a>

## UE::Mutable::Private::ASTOpImageResizeRel::OptimiseSize

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageResizeRel.h, строка 40 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpImageResizeRel::OptimiseSize() const
```

[Разбор связанной реализации](symbols-0531.md#sym-530843)

<a id="sym-530858"></a>

## UE::Mutable::Private::ASTOpImageResizeRel::OptimiseSemantic

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageResizeRel.h, строка 41 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpImageResizeRel::OptimiseSemantic(const FModelOptimizationOptions &,int32 Pass) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530840)

<a id="sym-530859"></a>

## UE::Mutable::Private::ASTOpImageResizeRel::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageResizeRel.h, строка 42 · prototype

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpImageResizeRel::GetSourceDataDescriptor(FGetSourceDataDescriptorContext *) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530839)

<a id="sym-530860"></a>

## UE::Mutable::Private::ASTOpImageSaturate::ASTOpImageSaturate

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageSaturate.cpp, строка 27 · function

```
UE::Mutable::Private::ASTOpImageSaturate::ASTOpImageSaturate()
```

AST · строки 27–31

```
28 Инициализирует — : Base(this), Factor(this)
30 Пустое тело функции.
```

<a id="sym-530861"></a>

## UE::Mutable::Private::ASTOpImageSaturate::~ASTOpImageSaturate

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageSaturate.cpp, строка 34 · function

```
UE::Mutable::Private::ASTOpImageSaturate::~ASTOpImageSaturate()
```

Передаёт управление ASTOp::RemoveChildren без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 34–38

```
37 Вызывает ASTOp::RemoveChildren()
```

<a id="sym-530862"></a>

## UE::Mutable::Private::ASTOpImageSaturate::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageSaturate.cpp, строка 41 · function

```
bool UE::Mutable::Private::ASTOpImageSaturate::IsEqual(const ASTOp & InOther) const
```

AST · строки 41–50

```
43 Если (InOther.GetOpType()==GetOpType())
45   Объявляет — const ASTOpImageSaturate* Other = static_cast<const ASTOpImageSaturate*>(&InOther);
46   Возвращает Base == Other->Base && Factor == Other->Factor
49 Возвращает false
```

<a id="sym-530863"></a>

## UE::Mutable::Private::ASTOpImageSaturate::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageSaturate.cpp, строка 53 · function

```
uint32 UE::Mutable::Private::ASTOpImageSaturate::Hash() const
```

AST · строки 53–61

```
55 Объявляет — uint32 Result = GetTypeHash(GetOpType());
57 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Base))
58 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Factor))
60 Возвращает Result
```

<a id="sym-530864"></a>

## UE::Mutable::Private::ASTOpImageSaturate::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageSaturate.cpp, строка 64 · function

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpImageSaturate::Clone(MapChildFuncRef MapChild) const
```

AST · строки 64–70

```
66 Объявляет — Ptr<ASTOpImageSaturate> New = new ASTOpImageSaturate();
67 Записывает в New->Base значение MapChild(Base.child())
68 Записывает в New->Factor значение MapChild(Factor.child())
69 Возвращает New
```

<a id="sym-530865"></a>

## UE::Mutable::Private::ASTOpImageSaturate::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageSaturate.cpp, строка 73 · function

```
void UE::Mutable::Private::ASTOpImageSaturate::ForEachChild(const TFunctionRef<void (ASTChild &)> Func)
```

AST · строки 73–77

```
75 Вызывает Func(Base)
76 Вызывает Func(Factor)
```

<a id="sym-530866"></a>

## UE::Mutable::Private::ASTOpImageSaturate::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageSaturate.cpp, строка 80 · function

```
void UE::Mutable::Private::ASTOpImageSaturate::Link(FProgram & Program,FLinkerOptions *)
```

AST · строки 80–104

```
83 Если (!LinkedAddress)
85   Объявляет — FOperation::ImageSaturateArgs Args;
86   Вызывает FMemory::Memzero(Args)
88   Если (Base)
90     Записывает в Args.Base значение Base->LinkedAddress
93   Если (Factor)
95     Записывает в Args.Factor значение Factor->LinkedAddress
98   Операция — ++Program.NumOps
99   Записывает в LinkedAddress значение MakeProgramAddress(GetOpType(), Program.ByteCode.Num())
101   Вызывает AppendCode(Program.ByteCode, GetOpType())
102   Вызывает AppendCode(Program.ByteCode, Args)
```

<a id="sym-530867"></a>

## UE::Mutable::Private::ASTOpImageSaturate::GetImageDesc

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageSaturate.cpp, строка 107 · function

```
FImageDesc UE::Mutable::Private::ASTOpImageSaturate::GetImageDesc(bool bReturnBestOption,FGetImageDescContext * Context) const
```

AST · строки 107–140

```
109 Объявляет — FImageDesc Result;
112 Объявляет — FGetImageDescContext LocalContext;
113 Если (!Context)
115   Записывает в Context значение &LocalContext
117 Иначе
120   Объявляет — FImageDesc* PtrValue = Context->m_results.Find(this);
121   Если (PtrValue)
123     Возвращает *PtrValue
128 Если (Base)
130   Записывает в Result значение Base->GetImageDesc(bReturnBestOption, Context)
134 Если (Context)
136   Вызывает Context->m_results.Add(this, Result)
139 Возвращает Result
```

<a id="sym-530868"></a>

## UE::Mutable::Private::ASTOpImageSaturate::GetImageSizeExpression

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageSaturate.cpp, строка 143 · function

```
Ptr<ImageSizeExpression> UE::Mutable::Private::ASTOpImageSaturate::GetImageSizeExpression() const
```

AST · строки 143–151

```
145 Если (Base)
147   Возвращает Base->GetImageSizeExpression()
150 Возвращает new ImageSizeExpression
```

<a id="sym-530869"></a>

## UE::Mutable::Private::ASTOpImageSaturate::IsImagePlainConstant

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageSaturate.cpp, строка 154 · function

```
bool UE::Mutable::Private::ASTOpImageSaturate::IsImagePlainConstant(FVector4f & OutColor) const
```

AST · строки 154–165

```
156 Объявляет — bool bResult = true;
157 Записывает в OutColor значение FVector4f(0.0f,0.0f,0.0f,1.0f)
159 Если (Base)
161   Записывает в bResult значение Base->IsImagePlainConstant(OutColor)
164 Возвращает bResult
```

<a id="sym-530870"></a>

## UE::Mutable::Private::ASTOpImageSaturate::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageSaturate.cpp, строка 168 · function

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpImageSaturate::GetSourceDataDescriptor(FGetSourceDataDescriptorContext * Context) const
```

AST · строки 168–176

```
170 Если (Base)
172   Возвращает Base->GetSourceDataDescriptor(Context)
175 Возвращает {}
```

<a id="sym-530871"></a>

## UE::Mutable::Private::ASTOpImageSaturate::ASTOpImageSaturate

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageSaturate.h, строка 26 · prototype

```
UE::Mutable::Private::ASTOpImageSaturate::ASTOpImageSaturate()
```

[Разбор связанной реализации](symbols-0531.md#sym-530860)

<a id="sym-530872"></a>

## UE::Mutable::Private::ASTOpImageSaturate::ASTOpImageSaturate

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageSaturate.h, строка 27 · prototype

```
UE::Mutable::Private::ASTOpImageSaturate::ASTOpImageSaturate(const ASTOpImageSaturate &)
```

Явное объявление · строки 27–27

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-530873"></a>

## UE::Mutable::Private::ASTOpImageSaturate::~ASTOpImageSaturate

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageSaturate.h, строка 28 · prototype

```
UE::Mutable::Private::ASTOpImageSaturate::~ASTOpImageSaturate()
```

[Разбор связанной реализации](symbols-0531.md#sym-530861)

<a id="sym-530874"></a>

## UE::Mutable::Private::ASTOpImageSaturate::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageSaturate.h, строка 30 · function

```
EOpType UE::Mutable::Private::ASTOpImageSaturate::GetOpType() const
```

AST · строки 30–30

```
30 Возвращает EOpType::IM_SATURATE
```

<a id="sym-530875"></a>

## UE::Mutable::Private::ASTOpImageSaturate::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageSaturate.h, строка 31 · prototype

```
uint32 UE::Mutable::Private::ASTOpImageSaturate::Hash() const
```

[Разбор связанной реализации](symbols-0531.md#sym-530863)

<a id="sym-530876"></a>

## UE::Mutable::Private::ASTOpImageSaturate::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageSaturate.h, строка 32 · prototype

```
bool UE::Mutable::Private::ASTOpImageSaturate::IsEqual(const ASTOp &) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530862)

<a id="sym-530877"></a>

## UE::Mutable::Private::ASTOpImageSaturate::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageSaturate.h, строка 33 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpImageSaturate::Clone(MapChildFuncRef) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530864)

<a id="sym-530878"></a>

## UE::Mutable::Private::ASTOpImageSaturate::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageSaturate.h, строка 34 · prototype

```
void UE::Mutable::Private::ASTOpImageSaturate::ForEachChild(const TFunctionRef<void (ASTChild &)>)
```

[Разбор связанной реализации](symbols-0531.md#sym-530865)

<a id="sym-530879"></a>

## UE::Mutable::Private::ASTOpImageSaturate::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageSaturate.h, строка 35 · prototype

```
void UE::Mutable::Private::ASTOpImageSaturate::Link(FProgram &,FLinkerOptions *)
```

[Разбор связанной реализации](symbols-0531.md#sym-530866)

<a id="sym-530880"></a>

## UE::Mutable::Private::ASTOpImageSaturate::GetImageDesc

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageSaturate.h, строка 36 · prototype

```
FImageDesc UE::Mutable::Private::ASTOpImageSaturate::GetImageDesc(bool bReturnBestOption,FGetImageDescContext *) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530867)

<a id="sym-530881"></a>

## UE::Mutable::Private::ASTOpImageSaturate::GetImageSizeExpression

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageSaturate.h, строка 37 · prototype

```
Ptr<ImageSizeExpression> UE::Mutable::Private::ASTOpImageSaturate::GetImageSizeExpression() const
```

[Разбор связанной реализации](symbols-0531.md#sym-530868)

<a id="sym-530882"></a>

## UE::Mutable::Private::ASTOpImageSaturate::IsImagePlainConstant

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageSaturate.h, строка 38 · prototype

```
bool UE::Mutable::Private::ASTOpImageSaturate::IsImagePlainConstant(FVector4f & color) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530869)

<a id="sym-530883"></a>

## UE::Mutable::Private::ASTOpImageSaturate::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageSaturate.h, строка 39 · prototype

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpImageSaturate::GetSourceDataDescriptor(FGetSourceDataDescriptorContext *) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530870)

<a id="sym-530884"></a>

## UE::Mutable::Private::ASTOpImageSwizzle::ASTOpImageSwizzle

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageSwizzle.cpp, строка 37 · function

```
UE::Mutable::Private::ASTOpImageSwizzle::ASTOpImageSwizzle()
```

AST · строки 37–40

```
38 Инициализирует — : Sources{ ASTChild(this),ASTChild(this),ASTChild(this),ASTChild(this) }
39 Пустое тело функции.
```

<a id="sym-530885"></a>

## UE::Mutable::Private::ASTOpImageSwizzle::~ASTOpImageSwizzle

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageSwizzle.cpp, строка 43 · function

```
UE::Mutable::Private::ASTOpImageSwizzle::~ASTOpImageSwizzle()
```

Передаёт управление ASTOp::RemoveChildren без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 43–47

```
46 Вызывает ASTOp::RemoveChildren()
```

<a id="sym-530886"></a>

## UE::Mutable::Private::ASTOpImageSwizzle::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageSwizzle.cpp, строка 50 · function

```
bool UE::Mutable::Private::ASTOpImageSwizzle::IsEqual(const ASTOp & otherUntyped) const
```

AST · строки 50–65

```
52 Если (otherUntyped.GetOpType()==GetOpType())
54   Объявляет — const ASTOpImageSwizzle* Other = static_cast<const ASTOpImageSwizzle*>(&otherUntyped);
55   Цикл — for (int32 i = 0; i<MUTABLE_OP_MAX_SWIZZLE_CHANNELS; ++i)
57     Если (!(Sources[i] == Other->Sources[i] && SourceChannels[i] == Other->SourceChannels[i]))
59       Возвращает false
62   Возвращает Format == Other->Format
64 Возвращает false
```

<a id="sym-530887"></a>

## UE::Mutable::Private::ASTOpImageSwizzle::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageSwizzle.cpp, строка 68 · function

```
uint32 UE::Mutable::Private::ASTOpImageSwizzle::Hash() const
```

AST · строки 68–83

```
70 Объявляет — uint32 Result = GetTypeHash(GetOpType());
72 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Sources[0]))
73 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Sources[1]))
74 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Sources[2]))
75 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Sources[3]))
76 Записывает в Result значение HashCombineFast(Result, GetTypeHash(SourceChannels[0]))
77 Записывает в Result значение HashCombineFast(Result, GetTypeHash(SourceChannels[1]))
78 Записывает в Result значение HashCombineFast(Result, GetTypeHash(SourceChannels[2]))
79 Записывает в Result значение HashCombineFast(Result, GetTypeHash(SourceChannels[3]))
80 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Format))
82 Возвращает Result
```

<a id="sym-530888"></a>

## UE::Mutable::Private::ASTOpImageSwizzle::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageSwizzle.cpp, строка 86 · function

```
UE::Mutable::Private::Ptr<ASTOp> UE::Mutable::Private::ASTOpImageSwizzle::Clone(MapChildFuncRef mapChild) const
```

AST · строки 86–96

```
88 Объявляет — UE::Mutable::Private::Ptr<ASTOpImageSwizzle> n = new ASTOpImageSwizzle();
89 Цикл — for (int32 i = 0; i < MUTABLE_OP_MAX_SWIZZLE_CHANNELS; ++i)
91   Записывает в n->Sources[i] значение mapChild(Sources[i].child())
92   Записывает в n->SourceChannels[i] значение SourceChannels[i]
94 Записывает в n->Format значение Format
95 Возвращает n
```

<a id="sym-530889"></a>

## UE::Mutable::Private::ASTOpImageSwizzle::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageSwizzle.cpp, строка 99 · function

```
void UE::Mutable::Private::ASTOpImageSwizzle::ForEachChild(const TFunctionRef<void (ASTChild &)> f)
```

AST · строки 99–105

```
101 Цикл — for (int32 i = 0; i < MUTABLE_OP_MAX_SWIZZLE_CHANNELS; ++i)
103   Вызывает f(Sources[i])
```

<a id="sym-530890"></a>

## UE::Mutable::Private::ASTOpImageSwizzle::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageSwizzle.cpp, строка 108 · function

```
void UE::Mutable::Private::ASTOpImageSwizzle::Link(FProgram & Program,FLinkerOptions *)
```

AST · строки 108–133

```
111 Если (!LinkedAddress)
113   Объявляет — FOperation::ImageSwizzleArgs Args;
114   Вызывает FMemory::Memzero(Args)
116   Записывает в Args.format значение Format
117   Цикл — for (int32 i = 0; i < MUTABLE_OP_MAX_SWIZZLE_CHANNELS; ++i)
119     Если (Sources[i])
121       Записывает в Args.sources[i] значение Sources[i]->LinkedAddress
124     Записывает в Args.sourceChannels[i] значение SourceChannels[i]
127   Операция — ++Program.NumOps
128   Записывает в LinkedAddress значение MakeProgramAddress(GetOpType(), Program.ByteCode.Num())
130   Вызывает AppendCode(Program.ByteCode, GetOpType())
131   Вызывает AppendCode(Program.ByteCode, Args)
```

<a id="sym-530891"></a>

## UE::Mutable::Private::ASTOpImageSwizzle::OptimiseSemantic

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageSwizzle.cpp, строка 136 · function

```
UE::Mutable::Private::Ptr<ASTOp> UE::Mutable::Private::ASTOpImageSwizzle::OptimiseSemantic(const FModelOptimizationOptions &,int32 Pass) const
```

AST · строки 136–196

```
138 Объявляет — Ptr<ASTOpImageSwizzle> sat;
140 Цикл — for (int c = 0; c < MUTABLE_OP_MAX_SWIZZLE_CHANNELS; ++c)
142   Объявляет — Ptr<ASTOp> candidate = Sources[c].child();
143   Если (!candidate)
145     Переходит к следующей итерации — continue;
148   Выбор ветви — switch (candidate->GetOpType())
151     Ветка EOpType::IM_SWIZZLE
153       Если (!sat)
155         Записывает в sat значение UE::Mutable::Private::Clone<ASTOpImageSwizzle>(this)
157       Объявляет — const ASTOpImageSwizzle* typedCandidate = static_cast<const ASTOpImageSwizzle*>(candidate.get());
158       Объявляет — int candidateChannel = SourceChannels[c];
160       Записывает в sat->Sources[c] значение typedCandidate->Sources[candidateChannel].child()
161       Записывает в sat->SourceChannels[c] значение typedCandidate->SourceChannels[candidateChannel]
163       Выходит из ближайшего цикла или switch — break;
167     Ветка EOpType::IM_PIXELFORMAT
170       Объявляет — ASTOpImagePixelFormat* typedCandidate = static_cast<ASTOpImagePixelFormat*>(candidate.get());
171       Объявляет — Ptr<ASTOp> formatSource = typedCandidate->Source.child();
173       Если (formatSource)
175         Объявляет — FImageDesc desc = formatSource->GetImageDesc();
176         Если (desc.m_format != EImageFormat::None && !IsCompressedFormat(desc.m_format))
178           Если (!sat)
180             Записывает в sat значение UE::Mutable::Private::Clone<ASTOpImageSwizzle>(this)
182           Записывает в sat->Sources[c] значение formatSource
186       Выходит из ближайшего цикла или switch — break;
189     Ветка default
190       Выходит из ближайшего цикла или switch — break;
195 Возвращает sat
```

<a id="sym-530892"></a>

## UE::Mutable::Private::__anon01f0811b0111::ReplaceAllSources

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageSwizzle.cpp, строка 203 · function

```
void UE::Mutable::Private::__anon01f0811b0111::ReplaceAllSources(Ptr<ASTOpImageSwizzle> & op,Ptr<ASTOp> & value)
```

AST · строки 203–213

```
205 Вызывает check(op->GetOpType() == EOpType::IM_SWIZZLE)
206 Цикл — for (int c = 0; c < MUTABLE_OP_MAX_SWIZZLE_CHANNELS; ++c)
208   Если (op->Sources[c])
210     Записывает в op->Sources[c] значение value
```

<a id="sym-530893"></a>

## UE::Mutable::Private::ASTOpImageSwizzle::OptimiseSink

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageSwizzle.cpp, строка 216 · function

```
UE::Mutable::Private::Ptr<ASTOp> UE::Mutable::Private::ASTOpImageSwizzle::OptimiseSink(const FModelOptimizationOptions & options,FOptimizeSinkContext & context) const
```

AST · строки 216–1020

```
218 Вызывает MUTABLE_CPUPROFILER_SCOPE(OptimiseSwizzleAST)
221 Объявляет — Ptr<ASTOp> at = OptimiseSemantic(options, 0);
222 Если (at)
224   Возвращает at
228 Объявляет — bool bAllChannelsAreTheSame = true;
229 Объявляет — bool bAllChannelsAreTheSameType = true;
230 Объявляет — Ptr<ASTOp> channelSourceAt;
231 Цикл — for (int c = 0; c < MUTABLE_OP_MAX_SWIZZLE_CHANNELS; ++c)
233   Объявляет — Ptr<ASTOp> candidate = Sources[c].child();
234   Если (candidate)
236     Если (!channelSourceAt)
238       Записывает в channelSourceAt значение candidate
240     Иначе
242       Записывает в bAllChannelsAreTheSame значение bAllChannelsAreTheSame && (channelSourceAt == candidate)
243       Записывает в bAllChannelsAreTheSameType значение bAllChannelsAreTheSameType && (channelSourceAt->GetOpType() == candidate->GetOpType())
248 Если (!channelSourceAt)
250   Возвращает at
254 Объявляет — bool bSameChannelOrder = true;
255 Объявляет — int32 NumChannelsInFormat = GetImageFormatData(Format).Channels;
256 Цикл — for (int32 c = 0; c < NumChannelsInFormat; ++c)
258   Если (Sources[c] && SourceChannels[c] != c)
260     Записывает в bSameChannelOrder значение false
266 Если (bAllChannelsAreTheSame && bSameChannelOrder)
268   Объявляет — FImageDesc SourceDesc = channelSourceAt->GetImageDesc();
269   Если (SourceDesc.m_format == Format)
271     Возвращает channelSourceAt
275 Объявляет — EOpType sourceType = channelSourceAt->GetOpType();
277 Если (bAllChannelsAreTheSame)
279   Записывает в at значение context.ImageSwizzleSinker.Apply(this)
282 Если (!at && bAllChannelsAreTheSameType)
288   Если (!at && Format == EImageFormat::RGBA_UByte && Sources[0] == Sources[1] && Sources[0] == Sources[2] && Sources[0] && Sources[0]->GetOpType() == EOpType::IM_MULTILAYER && Sources[3] && Sources[3]->GetOpType() == EOpType::IM_MULTILAYER && SourceChannels[0] == 0 && SourceChannels[1] == 1 && SourceChannels[2] == 2 && SourceChannels[3] == 0 )
301     Объявляет — const ASTOpImageMultiLayer* ColorMultiLayer = static_cast<const ASTOpImageMultiLayer*>(Sources[0].child().get());
302     Вызывает check(ColorMultiLayer)
303     Объявляет — const ASTOpImageMultiLayer* AlphaMultiLayer = static_cast<const ASTOpImageMultiLayer*>(Sources[3].child().get());
304     Вызывает check(AlphaMultiLayer)
306     Объявляет — bool bIsSpecialMultiLayer = !AlphaMultiLayer->mask && ColorMultiLayer->range == AlphaMultiLayer->range;
310     Если (bIsSpecialMultiLayer)
314       Объявляет — Ptr<ASTOpImageSwizzle> NewBase = UE::Mutable::Private::Clone<ASTOpImageSwizzle>(this);
315       Записывает в NewBase->Sources[0] значение ColorMultiLayer->base.child()
316       Записывает в NewBase->Sources[1] значение ColorMultiLayer->base.child()
317       Записывает в NewBase->Sources[2] значение ColorMultiLayer->base.child()
318       Записывает в NewBase->Sources[3] значение AlphaMultiLayer->base.child()
320       Объявляет — Ptr<ASTOpImageSwizzle> NewBlended = UE::Mutable::Private::Clone<ASTOpImageSwizzle>(this);
321       Записывает в NewBlended->Sources[0] значение ColorMultiLayer->blend.child()
322       Записывает в NewBlended->Sources[1] значение ColorMultiLayer->blend.child()
323       Записывает в NewBlended->Sources[2] значение ColorMultiLayer->blend.child()
324       Записывает в NewBlended->Sources[3] значение AlphaMultiLayer->blend.child()
326       Объявляет — Ptr<ASTOpImageMultiLayer> NewMultiLayer = UE::Mutable::Private::Clone<ASTOpImageMultiLayer>(ColorMultiLayer);
327       Записывает в NewMultiLayer->blendTypeAlpha значение AlphaMultiLayer->blendType
328       Записывает в NewMultiLayer->BlendAlphaSourceChannel значение 3
329       Записывает в NewMultiLayer->base значение NewBase
330       Записывает в NewMultiLayer->blend значение NewBlended
332       Если ( NewMultiLayer->mask.child() == AlphaMultiLayer->blend.child() && NewBlended->Format==EImageFormat::RGBA_UByte )
338         Записывает в NewMultiLayer->bUseMaskFromBlended значение true
339         Записывает в NewMultiLayer->mask значение nullptr
342       Записывает в at значение NewMultiLayer
347   Если (!at && Format == EImageFormat::RGBA_UByte && Sources[0] == Sources[1] && (Sources[0] == Sources[2] || !Sources[2]) && Sources[0] && Sources[0]->GetOpType() == EOpType::IM_LAYER && Sources[3] && Sources[3]->GetOpType() == EOpType::IM_LAYER && SourceChannels[0] == 0 && SourceChannels[1] == 1 && (SourceChannels[2] == 2 || !Sources[2] ) && SourceChannels[3] == 0 )
360     Объявляет — const ASTOpImageLayer* ColorLayer = static_cast<const ASTOpImageLayer*>(Sources[0].child().get());
361     Вызывает check(ColorLayer)
362     Объявляет — const ASTOpImageLayer* AlphaLayer = static_cast<const ASTOpImageLayer*>(Sources[3].child().get());
363     Вызывает check(AlphaLayer)
365     Объявляет — bool bIsSpecialMultiLayer = !AlphaLayer->mask && !ColorLayer->Flags && !AlphaLayer->Flags;
367     Если (bIsSpecialMultiLayer)
371       Объявляет — Ptr<ASTOpImageSwizzle> NewBase = UE::Mutable::Private::Clone<ASTOpImageSwizzle>(this);
372       Записывает в NewBase->Sources[0] значение ColorLayer->base.child()
373       Записывает в NewBase->Sources[1] значение ColorLayer->base.child()
374       Записывает в NewBase->Sources[2] значение Sources[2] ? ColorLayer->base.child() : nullptr
375       Записывает в NewBase->Sources[3] значение AlphaLayer->base.child()
377       Объявляет — Ptr<ASTOpImageSwizzle> NewBlended = UE::Mutable::Private::Clone<ASTOpImageSwizzle>(this);
378       Записывает в NewBlended->Sources[0] значение ColorLayer->blend.child()
379       Записывает в NewBlended->Sources[1] значение ColorLayer->blend.child()
380       Записывает в NewBlended->Sources[2] значение Sources[2] ? ColorLayer->blend.child() : nullptr
381       Записывает в NewBlended->Sources[3] значение AlphaLayer->blend.child()
383       Объявляет — Ptr<ASTOpImageLayer> NewLayer = UE::Mutable::Private::Clone<ASTOpImageLayer>(ColorLayer);
384       Записывает в NewLayer->blendTypeAlpha значение AlphaLayer->blendType
385       Записывает в NewLayer->BlendAlphaSourceChannel значение 3
386       Записывает в NewLayer->base значение NewBase
387       Записывает в NewLayer->blend значение NewBlended
389       Если (NewLayer->mask.child() == AlphaLayer->blend.child() && NewBlended->Format == EImageFormat::RGBA_UByte )
395         Обновляет NewLayer->Flags операцией |= с FOperation::ImageLayerArgs::FLAGS::F_USE_MASK_FROM_BLENDED
396         Записывает в NewLayer->mask значение nullptr
399       Записывает в at значение NewLayer
405   Если (!at && sourceType == EOpType::IM_SWITCH)
407     Объявляет — const ASTOpSwitch* FirstSwitch = static_cast<const ASTOpSwitch*>(Sources[0].child().get());
408     Вызывает check(FirstSwitch)
410     Объявляет — bool bAreAllSwitchesCompatible = true;
411     Цикл — for (int32 c = 1; c < MUTABLE_OP_MAX_SWIZZLE_CHANNELS; ++c)
413       Если (Sources[c])
415         Объявляет — const ASTOpSwitch* Typed = static_cast<const ASTOpSwitch*>(Sources[c].child().get());
416         Вызывает check(Typed)
417         Если (!Typed->IsCompatibleWith(FirstSwitch))
419           Записывает в bAreAllSwitchesCompatible значение false
420           Выходит из ближайшего цикла или switch — break;
425     Если (bAreAllSwitchesCompatible)
428       Объявляет — Ptr<ASTOpSwitch> nop = UE::Mutable::Private::Clone<ASTOpSwitch>(channelSourceAt);
430       Если (nop->Default)
432         Объявляет — Ptr<ASTOpImageSwizzle> defOp = UE::Mutable::Private::Clone<ASTOpImageSwizzle>(this);
433         Цикл — for (int c = 0; c < MUTABLE_OP_MAX_SWIZZLE_CHANNELS; ++c)
435           Объявляет — const ASTOpSwitch* ChannelSwitch = static_cast<const ASTOpSwitch*>(Sources[c].child().get());
436           Если (ChannelSwitch)
438             Записывает в defOp->Sources[c] значение ChannelSwitch->Default.child()
441         Записывает в nop->Default значение defOp
444       Цикл — for (int32 v = 0; v < nop->Cases.Num(); ++v)
446         Если (nop->Cases[v].Branch)
448           Объявляет — Ptr<ASTOpImageSwizzle> branchOp = UE::Mutable::Private::Clone<ASTOpImageSwizzle>(this);
449           Цикл — for (int c = 0; c < MUTABLE_OP_MAX_SWIZZLE_CHANNELS; ++c)
451             Объявляет — const ASTOpSwitch* ChannelSwitch = static_cast<const ASTOpSwitch*>(Sources[c].child().get());
452             Если (ChannelSwitch)
454               Записывает в branchOp->Sources[c] значение ChannelSwitch->Cases[v].Branch.child()
457           Записывает в nop->Cases[v].Branch значение branchOp
461       Записывает в at значение nop
466   Если (!at && sourceType == EOpType::IM_DISPLACE)
468     Объявляет — const ASTOpImageDisplace* FirstDisplace = static_cast<const ASTOpImageDisplace*>(Sources[0].child().get());
469     Вызывает check(FirstDisplace)
471     Объявляет — bool bAreAllDisplacesCompatible = true;
472     Цикл — for (int32 c = 1; c < MUTABLE_OP_MAX_SWIZZLE_CHANNELS; ++c)
474       Если (Sources[c])
476         Объявляет — const ASTOpImageDisplace* Typed = static_cast<const ASTOpImageDisplace*>(Sources[c].child().get());
477         Вызывает check(Typed)
478         Если (FirstDisplace->DisplacementMap != Typed->DisplacementMap)
480           Записывает в bAreAllDisplacesCompatible значение false
481           Выходит из ближайшего цикла или switch — break;
486     Если (bAreAllDisplacesCompatible)
489       Объявляет — Ptr<ASTOpImageDisplace> NewDisplace = UE::Mutable::Private::Clone<ASTOpImageDisplace>(FirstDisplace);
491       Объявляет — Ptr<ASTOpImageSwizzle> SourceOp = UE::Mutable::Private::Clone<ASTOpImageSwizzle>(this);
492       Цикл — for (int c = 0; c < MUTABLE_OP_MAX_SWIZZLE_CHANNELS; ++c)
494         Объявляет — const ASTOpImageDisplace* ChannelDisplace = static_cast<const ASTOpImageDisplace*>(Sources[c].child().get());
495         Если (ChannelDisplace)
497           Записывает в SourceOp->Sources[c] значение ChannelDisplace->Source.child()
501       Записывает в NewDisplace->Source значение SourceOp
503       Записывает в at значение NewDisplace
509   Если (!at && sourceType == EOpType::IM_RASTERMESH)
511     Объявляет — const ASTOpImageRasterMesh* FirstRasterMesh = static_cast<const ASTOpImageRasterMesh*>(Sources[0].child().get());
512     Вызывает check(FirstRasterMesh)
514     Объявляет — bool bAreAllRasterMeshesCompatible = true;
515     Цикл — for (int32 c = 1; c < MUTABLE_OP_MAX_SWIZZLE_CHANNELS; ++c)
517       Если (Sources[c])
519         Объявляет — const ASTOpImageRasterMesh* Typed = static_cast<const ASTOpImageRasterMesh*>(Sources[c].child().get());
520         Вызывает check(Typed)
523         Если (Typed->mesh.child() != FirstRasterMesh->mesh.child() || Typed->angleFadeProperties.child() != FirstRasterMesh->angleFadeProperties.child() || Typed->mask.child() != FirstRasterMesh->mask.child() || Typed->projector.child() != FirstRasterMesh->projector.child() || Typed->BlockId != FirstRasterMesh->BlockId || Typed->LayoutIndex != FirstRasterMesh->LayoutIndex || Typed->SizeX != FirstRasterMesh->SizeX || Typed->SizeY != FirstRasterMesh->SizeY || Typed->UncroppedSizeX != FirstRasterMesh->UncroppedSizeX || Typed->UncroppedSizeY != FirstRasterMesh->UncroppedSizeY || Typed->CropMinX != FirstRasterMesh->CropMinX || Typed->CropMinY != FirstRasterMesh->CropMinY // Also ignore the fading flags. They are dealt with below. //|| Typed->bIsRGBFadingEnabled != FirstRasterMesh->bIsRGBFadingEnabled //|| Typed->bIsAlphaFadingEnabled != FirstRasterMesh->bIsAlphaFadingEnabled )
540           Записывает в bAreAllRasterMeshesCompatible значение false
541           Выходит из ближайшего цикла или switch — break;
546     Если (bAreAllRasterMeshesCompatible)
549       Объявляет — Ptr<ASTOpImageRasterMesh> NewRaster = UE::Mutable::Private::Clone<ASTOpImageRasterMesh>(FirstRasterMesh);
551       Объявляет — Ptr<ASTOpImageSwizzle> NewSwizzle = UE::Mutable::Private::Clone<ASTOpImageSwizzle>(this);
552       Цикл — for (int c = 0; c < MUTABLE_OP_MAX_SWIZZLE_CHANNELS; ++c)
554         Объявляет — const ASTOpImageRasterMesh* ChannelRaster = static_cast<const ASTOpImageRasterMesh*>(Sources[c].child().get());
555         Если (ChannelRaster)
557           Записывает в NewSwizzle->Sources[c] значение ChannelRaster->image.child()
561       Записывает в NewRaster->image значение NewSwizzle
566       Если (SourceChannels[0] == 3 || SourceChannels[1] == 3 || SourceChannels[2] == 3)
568         Записывает в NewRaster->bIsRGBFadingEnabled значение NewRaster->bIsAlphaFadingEnabled
570       Иначе
570         Если (Sources[3] && SourceChannels[3] < 3)
572           Объявляет — const ASTOpImageRasterMesh* ChannelRaster = static_cast<const ASTOpImageRasterMesh*>(Sources[3].child().get());
573           Записывает в NewRaster->bIsAlphaFadingEnabled значение ChannelRaster->bIsRGBFadingEnabled
577       Записывает в at значение NewRaster
583   Если (!at && sourceType == EOpType::IM_TRANSFORM)
585     Объявляет — const ASTOpImageTransform* FirstTransform = static_cast<const ASTOpImageTransform*>(Sources[0].child().get());
586     Вызывает check(FirstTransform)
588     Объявляет — bool bAreAllTransformsCompatible = true;
589     Цикл — for (int32 c = 1; c < MUTABLE_OP_MAX_SWIZZLE_CHANNELS; ++c)
591       Если (Sources[c])
593         Объявляет — const ASTOpImageTransform* Typed = static_cast<const ASTOpImageTransform*>(Sources[c].child().get());
594         Вызывает check(Typed)
597         Если (Typed->ScaleX.child() != FirstTransform->ScaleX.child() || Typed->ScaleY.child() != FirstTransform->ScaleY.child() || Typed->OffsetX.child() != FirstTransform->OffsetX.child() || Typed->OffsetY.child() != FirstTransform->OffsetY.child() || Typed->Rotation.child() != FirstTransform->Rotation.child() || Typed->SizeX != FirstTransform->SizeX || Typed->SizeY != FirstTransform->SizeY || Typed->SourceSizeX != FirstTransform->SourceSizeX || Typed->SourceSizeY != FirstTransform->SourceSizeY || Typed->AddressMode != FirstTransform->AddressMode || Typed->bKeepAspectRatio != FirstTransform->bKeepAspectRatio )
610           Записывает в bAreAllTransformsCompatible значение false
611           Выходит из ближайшего цикла или switch — break;
616     Если (bAreAllTransformsCompatible)
619       Объявляет — Ptr<ASTOpImageTransform> NewTransform = UE::Mutable::Private::Clone<ASTOpImageTransform>(FirstTransform);
621       Объявляет — Ptr<ASTOpImageSwizzle> NewSwizzle = UE::Mutable::Private::Clone<ASTOpImageSwizzle>(this);
622       Цикл — for (int c = 0; c < MUTABLE_OP_MAX_SWIZZLE_CHANNELS; ++c)
624         Объявляет — const ASTOpImageTransform* ChannelTransform = static_cast<const ASTOpImageTransform*>(Sources[c].child().get());
625         Если (ChannelTransform)
627           Записывает в NewSwizzle->Sources[c] значение ChannelTransform->Base.child()
631       Записывает в NewTransform->Base значение NewSwizzle
633       Записывает в at значение NewTransform
685   Если (!at && sourceType == EOpType::IM_PIXELFORMAT && bSameChannelOrder)
687     Объявляет — const ASTOpImagePixelFormat* FirstFormat = static_cast<const ASTOpImagePixelFormat*>(Sources[0].child().get());
688     Вызывает check(FirstFormat)
690     Объявляет — bool bAreAllFormatsCompatible = true;
691     Цикл — for (int32 c = 1; c < MUTABLE_OP_MAX_SWIZZLE_CHANNELS; ++c)
693       Если (Sources[c])
695         Объявляет — const ASTOpImagePixelFormat* Typed = static_cast<const ASTOpImagePixelFormat*>(Sources[c].child().get());
696         Вызывает check(Typed)
698         Если (Typed->Source.child() != FirstFormat->Source.child())
700           Записывает в bAreAllFormatsCompatible значение false
701           Выходит из ближайшего цикла или switch — break;
706     Если (bAreAllFormatsCompatible)
709       Объявляет — Ptr<ASTOpImagePixelFormat> NewFormat = UE::Mutable::Private::Clone<ASTOpImagePixelFormat>(FirstFormat);
710       Записывает в NewFormat->Format значение Format
711       Записывает в at значение NewFormat
716   Если (!at && sourceType == EOpType::IM_PLAINCOLOR)
718     Объявляет — Ptr<ASTOpImagePlainColor> NewPlain = UE::Mutable::Private::Clone<ASTOpImagePlainColor>(channelSourceAt);
719     Объявляет — Ptr<ASTOpColorSwizzle> NewSwizzle = new ASTOpColorSwizzle;
720     Цикл — for (int c = 0; c < MUTABLE_OP_MAX_SWIZZLE_CHANNELS; ++c)
722       Если (Sources[c])
724         Объявляет — const ASTOpImagePlainColor* TypedPlain = static_cast<const ASTOpImagePlainColor*>(Sources[c].child().get());
725         Записывает в NewSwizzle->Sources[c] значение TypedPlain->Color.child()
727       Записывает в NewSwizzle->SourceChannels[c] значение SourceChannels[c]
729     Записывает в NewPlain->Color значение NewSwizzle
730     Записывает в NewPlain->Format значение Format
731     Записывает в at значение NewPlain
787 Если (!at && Sources[0] && (!Sources[1] || Sources[0] == Sources[1]) && (!Sources[2] || Sources[0] == Sources[2]) && Sources[0]->GetOpType() == EOpType::IM_LAYERCOLOR && !(Sources[3]==Sources[0]) )
800   Объявляет — Ptr<ASTOpImageLayerColor> NewLayerColor = UE::Mutable::Private::Clone<ASTOpImageLayerColor>(Sources[0].child());
801   Вызывает check(NewLayerColor)
803   Объявляет — Ptr<ASTOpImageSwizzle> NewSwizzle = UE::Mutable::Private::Clone<ASTOpImageSwizzle>(this);
804   Записывает в NewSwizzle->Sources[0] значение NewLayerColor->base.child()
805   Записывает в NewSwizzle->Sources[1] значение Sources[1] ? NewLayerColor->base.child() : nullptr
806   Записывает в NewSwizzle->Sources[2] значение Sources[2] ? NewLayerColor->base.child() : nullptr
808   Записывает в NewLayerColor->blendTypeAlpha значение EBlendType::BT_NONE
809   Записывает в NewLayerColor->base значение NewSwizzle
811   Записывает в at значение NewLayerColor
816 Если (!at)
818   Объявляет — Ptr<ASTOpImageSwizzle> NewSwizzle;
820   Цикл — for (int32 Channel = 0; Channel < MUTABLE_OP_MAX_SWIZZLE_CHANNELS; ++Channel)
822     Если (Sources[Channel] && SourceChannels[Channel]==3 && Sources[Channel]->GetOpType() == EOpType::IM_SATURATE)
825       Если (!NewSwizzle)
827         Записывает в NewSwizzle значение UE::Mutable::Private::Clone<ASTOpImageSwizzle>(this)
830       Объявляет — const ASTOpImageSaturate* OldSaturate = static_cast<const ASTOpImageSaturate*>(Sources[Channel].child().get());
831       Объявляет — Ptr<ASTOp> OldSaturateBase = OldSaturate->Base.child();
833       Записывает в NewSwizzle->Sources[Channel] значение OldSaturateBase
834       Записывает в at значение NewSwizzle
841 Если (!at && Sources[0] && Sources[0]->GetOpType() == EOpType::IM_SATURATE && (Sources[0] == Sources[1]) && (Sources[0] == Sources[2]) && // Actually it would be enough with all the RGB channels to be present in any order SourceChannels[0]==0 && SourceChannels[1] == 1 && SourceChannels[2] == 2 )
854   Объявляет — Ptr<ASTOpImageSaturate> NewSaturate = UE::Mutable::Private::Clone<ASTOpImageSaturate>(Sources[0].child());
855   Вызывает check(NewSaturate)
857   Объявляет — Ptr<ASTOpImageSwizzle> NewSwizzle = UE::Mutable::Private::Clone<ASTOpImageSwizzle>(this);
858   Объявляет — Ptr<ASTOp> OldSaturateBase = NewSaturate->Base.child();
859   Записывает в NewSwizzle->Sources[0] значение OldSaturateBase
860   Записывает в NewSwizzle->Sources[1] значение OldSaturateBase
861   Записывает в NewSwizzle->Sources[2] значение OldSaturateBase
864   Если (Sources[3] == Sources[0] && SourceChannels[3] == 3)
866     Записывает в NewSwizzle->Sources[3] значение OldSaturateBase
869   Записывает в NewSaturate->Base значение NewSwizzle
871   Записывает в at значение NewSaturate
892 Если (!at && (Sources[0] == Sources[1]) && (Sources[0] == Sources[2]) && SourceChannels[0] == 0 && SourceChannels[1] == 1 && SourceChannels[2] == 2 && Sources[3] && Sources[3]->GetOpType() == EOpType::IM_LAYER )
901   Объявляет — const ASTOpImageLayer* OldLayer = static_cast<const ASTOpImageLayer*>(Sources[3].child().get());
903   Объявляет — Ptr<ASTOp> SwizzleRGBOp = Sources[0].child();
904   Объявляет — Ptr<ASTOp> OldLayerBlendOp = OldLayer->blend.child();
906   Объявляет — auto DiscardNeutralOps = [](Ptr<ASTOp> Op) { bool bUpdated = true; while (bUpdated) { bUpdated = false; switch (Op->GetOpType()) { case EOpType::IM_PIXELFORMAT: { const ASTOpImagePixelFormat* Typed = static_cast<const ASTOpImagePixelFormat*>(Op.get()); Op = Typed->Source.child(); bUpdated = true; break; } default: break; } } return Op; };
928   Записывает в SwizzleRGBOp значение DiscardNeutralOps(SwizzleRGBOp)
929   Записывает в OldLayerBlendOp значение DiscardNeutralOps(OldLayerBlendOp)
931   Объявляет — bool bOldLayerBlendIsCompatibleWithSwizzleRGBs = OldLayerBlendOp == SwizzleRGBOp;
936   Если ( OldLayer->Flags==FOperation::ImageLayerArgs::FLAGS::F_BLENDED_RGB_FROM_ALPHA && bOldLayerBlendIsCompatibleWithSwizzleRGBs && OldLayer->blendType==EBlendType::BT_MULTIPLY && OldLayer->blendTypeAlpha == EBlendType::BT_NONE && SourceChannels[3]==0)
947     Объявляет — Ptr<ASTOpImagePixelFormat> NewBase = new ASTOpImagePixelFormat;
948     Записывает в NewBase->Source значение Sources[0].child()
949     Записывает в NewBase->Format значение Format
951     Объявляет — Ptr<ASTOpImageLayer> NewLayer = UE::Mutable::Private::Clone<ASTOpImageLayer>(OldLayer);
952     Записывает в NewLayer->blend значение OldLayer->base.child()
953     Записывает в NewLayer->base значение NewBase
954     Записывает в NewLayer->blendTypeAlpha значение NewLayer->blendType
955     Записывает в NewLayer->blendType значение EBlendType::BT_NONE
956     Записывает в NewLayer->BlendAlphaSourceChannel значение 0
957     Записывает в NewLayer->Flags значение 0
959     Записывает в at значение NewLayer
968 Если (!at && Sources[3] && Sources[3]->GetOpType() == EOpType::IM_LAYER )
973   Объявляет — ASTOpImageLayer* OldLayer = static_cast<ASTOpImageLayer*>(Sources[3].child().get());
976   Если (OldLayer->Flags == 0 && SourceChannels[3] == 0 && OldLayer->blend->GetOpType()==EOpType::IM_PIXELFORMAT )
982     Объявляет — const ASTOpImagePixelFormat* OldFormat = static_cast<const ASTOpImagePixelFormat*>(OldLayer->blend.child().get());
983     Если (OldFormat->Source->GetOpType() == EOpType::IM_SWIZZLE && ( OldFormat->Format == EImageFormat::RGB_UByte || OldFormat->Format == EImageFormat::RGBA_UByte ) )
992       Объявляет — const ASTOpImageSwizzle* OldChildSwizzle = static_cast<const ASTOpImageSwizzle*>(OldFormat->Source.child().get());
993       Если (OldChildSwizzle->Format == EImageFormat::L_UByte)
995         Объявляет — Ptr<ASTOpImageSwizzle> NewBaseSwizzle = new ASTOpImageSwizzle;
996         Записывает в NewBaseSwizzle->Format значение EImageFormat::L_UByte
997         Записывает в NewBaseSwizzle->Sources[0] значение OldLayer->base.child()
998         Записывает в NewBaseSwizzle->SourceChannels[0] значение SourceChannels[3]
1000         Объявляет — Ptr<ASTOpImageSwizzle> NewBlendSwizzle = new ASTOpImageSwizzle;
1001         Записывает в NewBlendSwizzle->Format значение EImageFormat::L_UByte
1002         Записывает в NewBlendSwizzle->Sources[0] значение OldLayer->blend.child()
1003         Записывает в NewBlendSwizzle->SourceChannels[0] значение SourceChannels[3]
1005         Объявляет — Ptr<ASTOpImageLayer> NewLayer = UE::Mutable::Private::Clone<ASTOpImageLayer>(OldLayer);
1006         Записывает в NewLayer->base значение NewBaseSwizzle
1007         Записывает в NewLayer->blend значение NewBlendSwizzle
1009         Объявляет — Ptr<ASTOpImageSwizzle> NewSwizzle = UE::Mutable::Private::Clone<ASTOpImageSwizzle>(this);
1010         Записывает в NewSwizzle->Sources[3] значение NewLayer
1012         Записывает в at значение NewSwizzle
1019 Возвращает at
```

<a id="sym-530894"></a>

## UE::Mutable::Private::ASTOpImageSwizzle::OptimiseSink::__anon01f0811b0202

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageSwizzle.cpp, строка 907 · function

```
UE::Mutable::Private::ASTOpImageSwizzle::OptimiseSink::__anon01f0811b0202(Ptr<ASTOp> Op)
```

Лямбда AST · строки 907–926

```
906 Захват лямбды — []
908 Объявляет — bool bUpdated = true;
909 Цикл с условием — while (bUpdated)
911   Записывает в bUpdated значение false
912   Выбор ветви — switch (Op->GetOpType())
914     Ветка EOpType::IM_PIXELFORMAT
916       Объявляет — const ASTOpImagePixelFormat* Typed = static_cast<const ASTOpImagePixelFormat*>(Op.get());
917       Записывает в Op значение Typed->Source.child()
918       Записывает в bUpdated значение true
919       Выходит из ближайшего цикла или switch — break;
922     Ветка default
922       Выходит из ближайшего цикла или switch — break;
925 Возвращает Op
```

<a id="sym-530895"></a>

## UE::Mutable::Private::ASTOpImageSwizzle::GetImageDesc

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageSwizzle.cpp, строка 1025 · function

```
FImageDesc UE::Mutable::Private::ASTOpImageSwizzle::GetImageDesc(bool returnBestOption,FGetImageDescContext * context) const
```

AST · строки 1025–1069

```
1027 Объявляет — FImageDesc res;
1030 Объявляет — FGetImageDescContext localContext;
1031 Если (!context)
1033   Записывает в context значение &localContext
1035 Иначе
1038   Объявляет — FImageDesc* PtrValue = context->m_results.Find(this);
1039   Если (PtrValue)
1041     Возвращает *PtrValue
1045 Объявляет — int32 FirstValidSourceIndex = -1;
1046 Цикл — for (int32 SourceIndex = 0; SourceIndex < MUTABLE_OP_MAX_SWIZZLE_CHANNELS; ++SourceIndex)
1048   Если (Sources[SourceIndex].child())
1050     Записывает в FirstValidSourceIndex значение SourceIndex
1051     Выходит из ближайшего цикла или switch — break;
1055 Если (FirstValidSourceIndex >= 0)
1057   Записывает в res значение Sources[FirstValidSourceIndex]->GetImageDesc(returnBestOption, context)
1058   Записывает в res.m_format значение Format
1059   Вызывает check(res.m_format != EImageFormat::None)
1063 Записывает в context->bIsFormatFromImageParameter значение false
1066 Вызывает context->m_results.Add(this, res)
1068 Возвращает res
```

<a id="sym-530896"></a>

## UE::Mutable::Private::ASTOpImageSwizzle::GetLayoutBlockSize

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageSwizzle.cpp, строка 1072 · function

```
void UE::Mutable::Private::ASTOpImageSwizzle::GetLayoutBlockSize(int * pBlockX,int * pBlockY)
```

AST · строки 1072–1079

```
1074 Если (Sources[0].child())
1077   Вызывает Sources[0].child()->GetLayoutBlockSize(pBlockX, pBlockY)
```

<a id="sym-530897"></a>

## UE::Mutable::Private::ASTOpImageSwizzle::IsImagePlainConstant

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageSwizzle.cpp, строка 1082 · function

```
bool UE::Mutable::Private::ASTOpImageSwizzle::IsImagePlainConstant(FVector4f & color) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1082–1086

```
1085 Возвращает false
```

<a id="sym-530898"></a>

## UE::Mutable::Private::ASTOpImageSwizzle::GetImageSizeExpression

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageSwizzle.cpp, строка 1089 · function

```
UE::Mutable::Private::Ptr<ImageSizeExpression> UE::Mutable::Private::ASTOpImageSwizzle::GetImageSizeExpression() const
```

AST · строки 1089–1103

```
1091 Объявляет — UE::Mutable::Private::Ptr<ImageSizeExpression> pRes;
1093 Если (Sources[0].child())
1095   Записывает в pRes значение Sources[0].child()->GetImageSizeExpression()
1097 Иначе
1099   Записывает в pRes значение new ImageSizeExpression
1102 Возвращает pRes
```

<a id="sym-530899"></a>

## UE::Mutable::Private::ASTOpImageSwizzle::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageSwizzle.cpp, строка 1106 · function

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpImageSwizzle::GetSourceDataDescriptor(FGetSourceDataDescriptorContext * Context) const
```

AST · строки 1106–1137

```
1109 Объявляет — TUniquePtr<FGetSourceDataDescriptorContext> LocalContext;
1110 Если (!Context)
1112   Вызывает LocalContext.Reset(new FGetSourceDataDescriptorContext)
1113   Записывает в Context значение LocalContext.Get()
1116 Объявляет — FSourceDataDescriptor* Found= Context->Cache.Find(this);
1117 Если (Found)
1119   Возвращает *Found
1123 Объявляет — FSourceDataDescriptor Result;
1125 Цикл — for( int32 SourceIndex=0; SourceIndex<MUTABLE_OP_MAX_SWIZZLE_CHANNELS; ++SourceIndex )
1127   Если (Sources[SourceIndex])
1129     Объявляет — FSourceDataDescriptor SourceDesc = Sources[SourceIndex]->GetSourceDataDescriptor(Context);
1130     Вызывает Result.CombineWith(SourceDesc)
1134 Вызывает Context->Cache.Add(this,Result)
1136 Возвращает Result
```

<a id="sym-530900"></a>

## UE::Mutable::Private::Sink_ImageSwizzleAST::Apply

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageSwizzle.cpp, строка 1144 · function

```
UE::Mutable::Private::Ptr<ASTOp> UE::Mutable::Private::Sink_ImageSwizzleAST::Apply(const ASTOpImageSwizzle * InRoot)
```

AST · строки 1144–1187

```
1146 Записывает в Root значение InRoot
1147 Вызывает OldToNew.Reset()
1149 Вызывает check(Root->GetOpType() == EOpType::IM_SWIZZLE)
1152 Объявляет — bool bAllChannelsAreTheSame = true;
1153 Объявляет — Ptr<ASTOp> Source;
1154 Цикл — for (int c = 0; c < MUTABLE_OP_MAX_SWIZZLE_CHANNELS; ++c)
1156   Объявляет — Ptr<ASTOp> Candidate = Root->Sources[c].child();
1157   Если (Candidate)
1159     Если (!Source)
1161       Записывает в Source значение Candidate
1163     Иначе
1165       Записывает в bAllChannelsAreTheSame значение bAllChannelsAreTheSame && (Source == Candidate)
1170 Если (!bAllChannelsAreTheSame || !Source)
1172   Возвращает nullptr
1175 Записывает в InitialSource значение Source
1176 Объявляет — UE::Mutable::Private::Ptr<ASTOp> NewSource = Visit(InitialSource, Root);
1178 Записывает в Root значение nullptr
1181 Если (NewSource != InitialSource)
1183   Возвращает NewSource
1186 Возвращает nullptr
```

<a id="sym-530901"></a>

## UE::Mutable::Private::Sink_ImageSwizzleAST::Visit

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageSwizzle.cpp, строка 1191 · function

```
UE::Mutable::Private::Ptr<ASTOp> UE::Mutable::Private::Sink_ImageSwizzleAST::Visit(UE::Mutable::Private::Ptr<ASTOp> at,const ASTOpImageSwizzle * CurrentSwizzleOp)
```

AST · строки 1191–1430

```
1193 Если (!at)
1193   Возвращает nullptr
1196 Объявляет — const Ptr<ASTOp>* Cached = OldToNew.Find({ at,CurrentSwizzleOp });
1197 Если (Cached)
1199   Возвращает *Cached
1202 Объявляет — UE::Mutable::Private::Ptr<ASTOp> newAt = at;
1203 Выбор ветви — switch (at->GetOpType())
1206   Ветка EOpType::IM_CONDITIONAL
1209     Объявляет — auto newOp = UE::Mutable::Private::Clone<ASTOpConditional>(at);
1210     Записывает в newOp->yes значение Visit(newOp->yes.child(), CurrentSwizzleOp)
1211     Записывает в newOp->no значение Visit(newOp->no.child(), CurrentSwizzleOp)
1212     Записывает в newAt значение newOp
1213     Выходит из ближайшего цикла или switch — break;
1216   Ветка EOpType::IM_SWITCH
1219     Объявляет — Ptr<ASTOpSwitch> newOp = UE::Mutable::Private::Clone<ASTOpSwitch>(at);
1220     Записывает в newOp->Default значение Visit(newOp->Default.child(), CurrentSwizzleOp)
1221     Перебор — for (ASTOpSwitch::FCase& c : newOp->Cases)
1223       Записывает в c.Branch значение Visit(c.Branch.child(), CurrentSwizzleOp)
1225     Записывает в newAt значение newOp
1226     Выходит из ближайшего цикла или switch — break;
1229   Ветка EOpType::IM_COMPOSE
1231     Объявляет — Ptr<ASTOpImageCompose> newOp = UE::Mutable::Private::Clone<ASTOpImageCompose>(at);
1232     Записывает в newOp->Base значение Visit(newOp->Base.child(), CurrentSwizzleOp)
1233     Записывает в newOp->BlockImage значение Visit(newOp->BlockImage.child(), CurrentSwizzleOp)
1234     Записывает в newAt значение newOp
1235     Выходит из ближайшего цикла или switch — break;
1238   Ветка EOpType::IM_MULTICOMPOSE
1240     Объявляет — Ptr<ASTOpImageMultiCompose> newOp = UE::Mutable::Private::Clone<ASTOpImageMultiCompose>(at);
1241     Записывает в newOp->Base значение Visit(newOp->Base.child(), CurrentSwizzleOp)
1242     Записывает в newOp->SourceImage значение Visit(newOp->SourceImage.child(), CurrentSwizzleOp)
1243     Записывает в newAt значение newOp
1244     Выходит из ближайшего цикла или switch — break;
1247   Ветка EOpType::IM_PATCH
1249     Объявляет — Ptr<ASTOpImagePatch> newOp = UE::Mutable::Private::Clone<ASTOpImagePatch>(at);
1250     Записывает в newOp->base значение Visit(newOp->base.child(), CurrentSwizzleOp)
1251     Записывает в newOp->patch значение Visit(newOp->patch.child(), CurrentSwizzleOp)
1252     Записывает в newAt значение newOp
1253     Выходит из ближайшего цикла или switch — break;
1256   Ветка EOpType::IM_MIPMAP
1258     Объявляет — Ptr<ASTOpImageMipmap> newOp = UE::Mutable::Private::Clone<ASTOpImageMipmap>(at);
1259     Записывает в newOp->Source значение Visit(newOp->Source.child(), CurrentSwizzleOp)
1260     Записывает в newAt значение newOp
1261     Выходит из ближайшего цикла или switch — break;
1264   Ветка EOpType::IM_INTERPOLATE
1266     Объявляет — Ptr<ASTOpImageInterpolate> NewOp = UE::Mutable::Private::Clone<ASTOpImageInterpolate>(at);
1268     Цикл — for (int32 v = 0; v < MUTABLE_OP_MAX_INTERPOLATE_COUNT; ++v)
1270       Записывает в NewOp->Targets[v] значение Visit(NewOp->Targets[v].child(), CurrentSwizzleOp)
1270       Операция — ;
1273     Записывает в newAt значение NewOp
1274     Выходит из ближайшего цикла или switch — break;
1277   Ветка EOpType::IM_LAYER
1279     Объявляет — Ptr<ASTOpImageLayer> nop = UE::Mutable::Private::Clone<ASTOpImageLayer>(at);
1280     Записывает в nop->base значение Visit(nop->base.child(), CurrentSwizzleOp)
1281     Записывает в nop->blend значение Visit(nop->blend.child(), CurrentSwizzleOp)
1282     Записывает в newAt значение nop
1283     Выходит из ближайшего цикла или switch — break;
1286   Ветка EOpType::IM_LAYERCOLOR
1288     Объявляет — Ptr<ASTOpImageLayerColor> nop = UE::Mutable::Private::Clone<ASTOpImageLayerColor>(at);
1289     Записывает в nop->base значение Visit(nop->base.child(), CurrentSwizzleOp)
1292     Объявляет — Ptr<ASTOpColorSwizzle> NewColorOp = new ASTOpColorSwizzle;
1293     Цикл — for (int i = 0; i < MUTABLE_OP_MAX_SWIZZLE_CHANNELS; ++i)
1295       Записывает в NewColorOp->Sources[i] значение nop->color.child()
1296       Записывает в NewColorOp->SourceChannels[i] значение CurrentSwizzleOp->SourceChannels[i]
1298     Записывает в nop->color значение NewColorOp
1300     Записывает в newAt значение nop
1301     Выходит из ближайшего цикла или switch — break;
1304   Ветка EOpType::IM_DISPLACE
1306     Объявляет — Ptr<ASTOpImageDisplace> NewOp = UE::Mutable::Private::Clone<ASTOpImageDisplace>(at);
1308     Объявляет — Ptr<ASTOp> Child = NewOp->Source.child();
1309     Объявляет — Ptr<ASTOp> NewSource = Visit(Child, CurrentSwizzleOp);
1310     Записывает в NewOp->Source значение NewSource
1312     Записывает в newAt значение NewOp
1313     Выходит из ближайшего цикла или switch — break;
1316   Ветка EOpType::IM_INVERT
1318     Объявляет — Ptr<ASTOpImageInvert> NewOp = UE::Mutable::Private::Clone<ASTOpImageInvert>(at);
1320     Объявляет — Ptr<ASTOp> Child = NewOp->Base.child();
1321     Объявляет — Ptr<ASTOp> NewSource = Visit(Child, CurrentSwizzleOp);
1322     Записывает в NewOp->Base значение NewSource
1324     Записывает в newAt значение NewOp
1325     Выходит из ближайшего цикла или switch — break;
1328   Ветка EOpType::IM_RASTERMESH
1330     Объявляет — Ptr<ASTOpImageRasterMesh> NewOp = UE::Mutable::Private::Clone<ASTOpImageRasterMesh>(at);
1332     Записывает в NewOp->image значение Visit(NewOp->image.child(), CurrentSwizzleOp)
1337     Если (CurrentSwizzleOp->SourceChannels[0] == 3 || CurrentSwizzleOp->SourceChannels[1] == 3 || CurrentSwizzleOp->SourceChannels[2] == 3)
1339       Записывает в NewOp->bIsRGBFadingEnabled значение NewOp->bIsAlphaFadingEnabled
1341     Иначе
1341       Если (CurrentSwizzleOp->Sources[3] && CurrentSwizzleOp->SourceChannels[3] < 3)
1343         Записывает в NewOp->bIsAlphaFadingEnabled значение NewOp->bIsRGBFadingEnabled
1347     Записывает в newAt значение NewOp
1348     Выходит из ближайшего цикла или switch — break;
1351   Ветка EOpType::IM_TRANSFORM
1353     Объявляет — Ptr<ASTOpImageTransform> nop = UE::Mutable::Private::Clone<ASTOpImageTransform>(at);
1354     Записывает в nop->Base значение Visit(nop->Base.child(), CurrentSwizzleOp)
1355     Записывает в newAt значение nop
1356     Выходит из ближайшего цикла или switch — break;
1359   Ветка EOpType::IM_PIXELFORMAT
1362     Объявляет — bool bSameChannelOrder = true;
1363     Объявляет — int32 NumChannelsInFormat = GetImageFormatData(CurrentSwizzleOp->Format).Channels;
1364     Цикл — for (int32 c = 0; c < NumChannelsInFormat; ++c)
1366       Если (CurrentSwizzleOp->Sources[c] && CurrentSwizzleOp->SourceChannels[c] != c)
1368         Записывает в bSameChannelOrder значение false
1372     Если (bSameChannelOrder)
1374       Объявляет — Ptr<ASTOpImagePixelFormat> NewOp = UE::Mutable::Private::Clone<ASTOpImagePixelFormat>(at);
1375       Записывает в NewOp->Format значение CurrentSwizzleOp->Format
1376       Записывает в newAt значение NewOp
1378     Выходит из ближайшего цикла или switch — break;
1381   Ветка EOpType::IM_CONFORM
1384     Объявляет — bool bSameChannelOrder = true;
1385     Объявляет — int32 NumChannelsInFormat = GetImageFormatData(CurrentSwizzleOp->Format).Channels;
1386     Цикл — for (int32 C = 0; C < NumChannelsInFormat; ++C)
1388       Если (CurrentSwizzleOp->Sources[C] && CurrentSwizzleOp->SourceChannels[C] != C)
1390         Записывает в bSameChannelOrder значение false
1394     Если (bSameChannelOrder)
1396       Объявляет — Ptr<ASTOpImageConform> NewOp = UE::Mutable::Private::Clone<ASTOpImageConform>(at);
1397       Записывает в NewOp->ConformDescriptor.m_format значение CurrentSwizzleOp->Format
1398       Записывает в NewOp->ConformDescriptor.FormatIfAlpha значение EImageFormat::None
1399       Записывает в newAt значение NewOp
1401     Выходит из ближайшего цикла или switch — break;
1403   Ветка EOpType::IM_BLANKLAYOUT
1408     Записывает в newAt значение UE::Mutable::Private::Clone<ASTOp>(at)
1409     Выходит из ближайшего цикла или switch — break;
1412   Ветка default
1413     Выходит из ближайшего цикла или switch — break;
1417 Если (at == newAt && at != InitialSource)
1419   Объявляет — UE::Mutable::Private::Ptr<ASTOpImageSwizzle> NewOp = UE::Mutable::Private::Clone<ASTOpImageSwizzle>(CurrentSwizzleOp);
1420   Вызывает check(NewOp->GetOpType() == EOpType::IM_SWIZZLE)
1422   Вызывает ReplaceAllSources(NewOp, at)
1424   Записывает в newAt значение NewOp
1427 Вызывает OldToNew.Add({ at, CurrentSwizzleOp }, newAt)
1429 Возвращает newAt
```

<a id="sym-530902"></a>

## UE::Mutable::Private::ASTOpImageSwizzle::ASTOpImageSwizzle

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageSwizzle.h, строка 28 · prototype

```
UE::Mutable::Private::ASTOpImageSwizzle::ASTOpImageSwizzle()
```

[Разбор связанной реализации](symbols-0531.md#sym-530884)

<a id="sym-530903"></a>

## UE::Mutable::Private::ASTOpImageSwizzle::ASTOpImageSwizzle

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageSwizzle.h, строка 29 · prototype

```
UE::Mutable::Private::ASTOpImageSwizzle::ASTOpImageSwizzle(const ASTOpImageSwizzle &)
```

Явное объявление · строки 29–29

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-530904"></a>

## UE::Mutable::Private::ASTOpImageSwizzle::~ASTOpImageSwizzle

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageSwizzle.h, строка 30 · prototype

```
UE::Mutable::Private::ASTOpImageSwizzle::~ASTOpImageSwizzle()
```

[Разбор связанной реализации](symbols-0531.md#sym-530885)

<a id="sym-530905"></a>

## UE::Mutable::Private::ASTOpImageSwizzle::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageSwizzle.h, строка 32 · function

```
EOpType UE::Mutable::Private::ASTOpImageSwizzle::GetOpType() const
```

AST · строки 32–32

```
32 Возвращает EOpType::IM_SWIZZLE
```

<a id="sym-530906"></a>

## UE::Mutable::Private::ASTOpImageSwizzle::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageSwizzle.h, строка 33 · prototype

```
uint32 UE::Mutable::Private::ASTOpImageSwizzle::Hash() const
```

[Разбор связанной реализации](symbols-0531.md#sym-530887)

<a id="sym-530907"></a>

## UE::Mutable::Private::ASTOpImageSwizzle::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageSwizzle.h, строка 34 · prototype

```
bool UE::Mutable::Private::ASTOpImageSwizzle::IsEqual(const ASTOp &) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530886)

<a id="sym-530908"></a>

## UE::Mutable::Private::ASTOpImageSwizzle::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageSwizzle.h, строка 35 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpImageSwizzle::Clone(MapChildFuncRef) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530888)

<a id="sym-530909"></a>

## UE::Mutable::Private::ASTOpImageSwizzle::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageSwizzle.h, строка 36 · prototype

```
void UE::Mutable::Private::ASTOpImageSwizzle::ForEachChild(const TFunctionRef<void (ASTChild &)>)
```

[Разбор связанной реализации](symbols-0531.md#sym-530889)

<a id="sym-530910"></a>

## UE::Mutable::Private::ASTOpImageSwizzle::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageSwizzle.h, строка 37 · prototype

```
void UE::Mutable::Private::ASTOpImageSwizzle::Link(FProgram &,FLinkerOptions *)
```

[Разбор связанной реализации](symbols-0531.md#sym-530890)

<a id="sym-530911"></a>

## UE::Mutable::Private::ASTOpImageSwizzle::OptimiseSemantic

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageSwizzle.h, строка 38 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpImageSwizzle::OptimiseSemantic(const FModelOptimizationOptions &,int32 Pass) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530891)

<a id="sym-530912"></a>

## UE::Mutable::Private::ASTOpImageSwizzle::OptimiseSink

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageSwizzle.h, строка 39 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpImageSwizzle::OptimiseSink(const FModelOptimizationOptions &,FOptimizeSinkContext &) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530893)

<a id="sym-530913"></a>

## UE::Mutable::Private::ASTOpImageSwizzle::GetImageDesc

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageSwizzle.h, строка 40 · prototype

```
FImageDesc UE::Mutable::Private::ASTOpImageSwizzle::GetImageDesc(bool bReturnBestOption,FGetImageDescContext *) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530895)

<a id="sym-530914"></a>

## UE::Mutable::Private::ASTOpImageSwizzle::GetLayoutBlockSize

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageSwizzle.h, строка 41 · prototype

```
void UE::Mutable::Private::ASTOpImageSwizzle::GetLayoutBlockSize(int32 * OutBlockX,int32 * OutBlockY)
```

Реализация для этой записи пока не установлена.

<a id="sym-530915"></a>

## UE::Mutable::Private::ASTOpImageSwizzle::IsImagePlainConstant

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageSwizzle.h, строка 42 · prototype

```
bool UE::Mutable::Private::ASTOpImageSwizzle::IsImagePlainConstant(FVector4f & OutColor) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530897)

<a id="sym-530916"></a>

## UE::Mutable::Private::ASTOpImageSwizzle::GetImageSizeExpression

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageSwizzle.h, строка 43 · prototype

```
Ptr<ImageSizeExpression> UE::Mutable::Private::ASTOpImageSwizzle::GetImageSizeExpression() const
```

[Разбор связанной реализации](symbols-0531.md#sym-530898)

<a id="sym-530917"></a>

## UE::Mutable::Private::ASTOpImageSwizzle::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageSwizzle.h, строка 44 · prototype

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpImageSwizzle::GetSourceDataDescriptor(FGetSourceDataDescriptorContext *) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530899)

<a id="sym-530918"></a>

## UE::Mutable::Private::ASTOpImageTransform::ASTOpImageTransform

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageTransform.cpp, строка 16 · function

```
UE::Mutable::Private::ASTOpImageTransform::ASTOpImageTransform()
```

AST · строки 16–24

```
17 Инициализирует — : Base(this) , OffsetX(this) , OffsetY(this) , ScaleX(this) , ScaleY(this) , Rotation(this)
23 Пустое тело функции.
```

<a id="sym-530919"></a>

## UE::Mutable::Private::ASTOpImageTransform::~ASTOpImageTransform

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageTransform.cpp, строка 28 · function

```
UE::Mutable::Private::ASTOpImageTransform::~ASTOpImageTransform()
```

Передаёт управление ASTOp::RemoveChildren без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 28–32

```
31 Вызывает ASTOp::RemoveChildren()
```

<a id="sym-530920"></a>

## UE::Mutable::Private::ASTOpImageTransform::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageTransform.cpp, строка 36 · function

```
bool UE::Mutable::Private::ASTOpImageTransform::IsEqual(const ASTOp & OtherUntyped) const
```

AST · строки 36–56

```
38 Если (OtherUntyped.GetOpType()==GetOpType())
40   Объявляет — auto Other = static_cast<const ASTOpImageTransform*>(&OtherUntyped);
41   Возвращает Base == Other->Base && OffsetX == Other->OffsetX && OffsetY == Other->OffsetY && ScaleX == Other->ScaleX && ScaleY == Other->ScaleY && Rotation == Other->Rotation && AddressMode == Other->AddressMode && SizeX == Other->SizeX && SizeY == Other->SizeY && SourceSizeX == Other->SourceSizeX && SourceSizeY == Other->SourceSizeY && bKeepAspectRatio == Other->bKeepAspectRatio
55 Возвращает false
```

<a id="sym-530921"></a>

## UE::Mutable::Private::ASTOpImageTransform::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageTransform.cpp, строка 60 · function

```
uint32 UE::Mutable::Private::ASTOpImageTransform::Hash() const
```

AST · строки 60–78

```
62 Объявляет — uint32 Result = GetTypeHash(GetOpType());
64 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Base))
65 Записывает в Result значение HashCombineFast(Result, GetTypeHash(OffsetX))
66 Записывает в Result значение HashCombineFast(Result, GetTypeHash(OffsetY))
67 Записывает в Result значение HashCombineFast(Result, GetTypeHash(ScaleX))
68 Записывает в Result значение HashCombineFast(Result, GetTypeHash(ScaleY))
69 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Rotation))
70 Записывает в Result значение HashCombineFast(Result, GetTypeHash(AddressMode))
71 Записывает в Result значение HashCombineFast(Result, GetTypeHash(SizeX))
72 Записывает в Result значение HashCombineFast(Result, GetTypeHash(SizeY))
73 Записывает в Result значение HashCombineFast(Result, GetTypeHash(SourceSizeX))
74 Записывает в Result значение HashCombineFast(Result, GetTypeHash(SourceSizeY))
75 Записывает в Result значение HashCombineFast(Result, GetTypeHash(bKeepAspectRatio))
77 Возвращает Result
```

<a id="sym-530922"></a>

## UE::Mutable::Private::ASTOpImageTransform::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageTransform.cpp, строка 82 · function

```
UE::Mutable::Private::Ptr<ASTOp> UE::Mutable::Private::ASTOpImageTransform::Clone(MapChildFuncRef MapChild) const
```

AST · строки 82–98

```
84 Объявляет — Ptr<ASTOpImageTransform> NewOp = new ASTOpImageTransform();
85 Записывает в NewOp->Base значение MapChild(Base.child())
86 Записывает в NewOp->OffsetX значение MapChild(OffsetX.child())
87 Записывает в NewOp->OffsetY значение MapChild(OffsetY.child())
88 Записывает в NewOp->ScaleX значение MapChild(ScaleX.child())
89 Записывает в NewOp->ScaleY значение MapChild(ScaleY.child())
90 Записывает в NewOp->Rotation значение MapChild(Rotation.child())
91 Записывает в NewOp->AddressMode значение AddressMode
92 Записывает в NewOp->SizeX значение SizeX
93 Записывает в NewOp->SizeY значение SizeY
94 Записывает в NewOp->SourceSizeX значение SourceSizeX
95 Записывает в NewOp->SourceSizeY значение SourceSizeY
96 Записывает в NewOp->bKeepAspectRatio значение bKeepAspectRatio
97 Возвращает NewOp
```

<a id="sym-530923"></a>

## UE::Mutable::Private::ASTOpImageTransform::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageTransform.cpp, строка 102 · function

```
void UE::Mutable::Private::ASTOpImageTransform::ForEachChild(const TFunctionRef<void (ASTChild &)> Func)
```

AST · строки 102–110

```
104 Вызывает Func(Base)
105 Вызывает Func(OffsetX)
106 Вызывает Func(OffsetY)
107 Вызывает Func(ScaleX)
108 Вызывает Func(ScaleY)
109 Вызывает Func(Rotation)
```

<a id="sym-530924"></a>

## UE::Mutable::Private::ASTOpImageTransform::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageTransform.cpp, строка 114 · function

```
void UE::Mutable::Private::ASTOpImageTransform::Link(FProgram & Program,FLinkerOptions *)
```

AST · строки 114–141

```
117 Если (!LinkedAddress)
119   Объявляет — FOperation::ImageTransformArgs Args;
120   Вызывает FMemory::Memzero(Args)
122   Записывает в Args.Base значение Base ? Base->LinkedAddress : 0
123   Записывает в Args.OffsetX значение OffsetX ? OffsetX->LinkedAddress : 0
124   Записывает в Args.OffsetY значение OffsetY ? OffsetY->LinkedAddress : 0
125   Записывает в Args.ScaleX значение ScaleX ? ScaleX->LinkedAddress : 0
126   Записывает в Args.ScaleY значение ScaleY ? ScaleY->LinkedAddress : 0
127   Записывает в Args.Rotation значение Rotation ? Rotation->LinkedAddress : 0
128   Записывает в Args.AddressMode значение static_cast<uint32>(AddressMode)
129   Записывает в Args.bKeepAspectRatio значение bKeepAspectRatio
130   Записывает в Args.SizeX значение SizeX
131   Записывает в Args.SizeY значение SizeY
132   Записывает в Args.SourceSizeX значение SourceSizeX
133   Записывает в Args.SourceSizeY значение SourceSizeY
135   Операция — ++Program.NumOps
136   Записывает в LinkedAddress значение MakeProgramAddress(GetOpType(), Program.ByteCode.Num())
138   Вызывает AppendCode(Program.ByteCode, GetOpType())
139   Вызывает AppendCode(Program.ByteCode, Args)
```

<a id="sym-530925"></a>

## UE::Mutable::Private::ASTOpImageTransform::GetImageDesc

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageTransform.cpp, строка 144 · function

```
FImageDesc UE::Mutable::Private::ASTOpImageTransform::GetImageDesc(bool bReturnBestOption,FGetImageDescContext * Context) const
```

AST · строки 144–187

```
146 Объявляет — FImageDesc Result;
149 Объявляет — FGetImageDescContext LocalContext;
150 Если (!Context)
152   Записывает в Context значение &LocalContext
154 Иначе
157   Объявляет — FImageDesc* PtrValue = Context->m_results.Find(this);
158   Если (PtrValue)
160     Возвращает *PtrValue
166 Если (Base)
168   Записывает в Result значение Base->GetImageDesc(bReturnBestOption, Context)
170   Записывает в Result.m_format значение GetUncompressedFormat(Result.m_format)
171   Записывает в Result.FormatIfAlpha значение GetUncompressedFormat(Result.FormatIfAlpha)
172   Записывает в Result.m_lods значение 1
174   Если (!(SizeX == 0 && SizeY == 0))
176     Записывает в Result.m_size значение FImageSize(SizeX, SizeY)
181 Записывает в Context->bIsFormatFromImageParameter значение false
184 Вызывает Context->m_results.Add(this, Result)
186 Возвращает Result
```

<a id="sym-530926"></a>

## UE::Mutable::Private::ASTOpImageTransform::GetLayoutBlockSize

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageTransform.cpp, строка 191 · function

```
void UE::Mutable::Private::ASTOpImageTransform::GetLayoutBlockSize(int * pBlockX,int * pBlockY)
```

AST · строки 191–197

```
193 Если (Base)
195   Вызывает Base->GetLayoutBlockSize(pBlockX, pBlockY)
```

<a id="sym-530927"></a>

## UE::Mutable::Private::ASTOpImageTransform::GetImageSizeExpression

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageTransform.cpp, строка 201 · function

```
UE::Mutable::Private::Ptr<ImageSizeExpression> UE::Mutable::Private::ASTOpImageTransform::GetImageSizeExpression() const
```

AST · строки 201–221

```
203 Если (Base)
205   Если (!(SizeX == 0 && SizeY == 0))
207     Объявляет — Ptr<ImageSizeExpression> SizeExpr = new ImageSizeExpression;
208     Записывает в SizeExpr->type значение ImageSizeExpression::ISET_CONSTANT
209     Записывает в SizeExpr->size[0] значение SizeX
210     Записывает в SizeExpr->size[1] значение SizeY
212     Возвращает SizeExpr
214   Иначе
216     Возвращает Base->GetImageSizeExpression()
220 Возвращает nullptr
```

<a id="sym-530928"></a>

## UE::Mutable::Private::ASTOpImageTransform::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageTransform.cpp, строка 224 · function

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpImageTransform::GetSourceDataDescriptor(FGetSourceDataDescriptorContext * Context) const
```

AST · строки 224–232

```
226 Если (Base)
228   Возвращает Base->GetSourceDataDescriptor(Context)
231 Возвращает {}
```

<a id="sym-530929"></a>

## UE::Mutable::Private::ASTOpImageTransform::ASTOpImageTransform

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageTransform.h, строка 42 · prototype

```
UE::Mutable::Private::ASTOpImageTransform::ASTOpImageTransform()
```

[Разбор связанной реализации](symbols-0531.md#sym-530918)

<a id="sym-530930"></a>

## UE::Mutable::Private::ASTOpImageTransform::ASTOpImageTransform

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageTransform.h, строка 43 · prototype

```
UE::Mutable::Private::ASTOpImageTransform::ASTOpImageTransform(const ASTOpImageTransform &)
```

Явное объявление · строки 43–43

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-530931"></a>

## UE::Mutable::Private::ASTOpImageTransform::~ASTOpImageTransform

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageTransform.h, строка 44 · prototype

```
UE::Mutable::Private::ASTOpImageTransform::~ASTOpImageTransform()
```

[Разбор связанной реализации](symbols-0531.md#sym-530919)

<a id="sym-530932"></a>

## UE::Mutable::Private::ASTOpImageTransform::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageTransform.h, строка 46 · function

```
EOpType UE::Mutable::Private::ASTOpImageTransform::GetOpType() const
```

AST · строки 46–46

```
46 Возвращает EOpType::IM_TRANSFORM
```

<a id="sym-530933"></a>

## UE::Mutable::Private::ASTOpImageTransform::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageTransform.h, строка 47 · prototype

```
uint32 UE::Mutable::Private::ASTOpImageTransform::Hash() const
```

[Разбор связанной реализации](symbols-0531.md#sym-530921)

<a id="sym-530934"></a>

## UE::Mutable::Private::ASTOpImageTransform::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageTransform.h, строка 48 · prototype

```
bool UE::Mutable::Private::ASTOpImageTransform::IsEqual(const ASTOp & OtherUntyped) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530920)

<a id="sym-530935"></a>

## UE::Mutable::Private::ASTOpImageTransform::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageTransform.h, строка 49 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpImageTransform::Clone(MapChildFuncRef MapChild) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530922)

<a id="sym-530936"></a>

## UE::Mutable::Private::ASTOpImageTransform::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageTransform.h, строка 50 · prototype

```
void UE::Mutable::Private::ASTOpImageTransform::ForEachChild(const TFunctionRef<void (ASTChild &)>)
```

[Разбор связанной реализации](symbols-0531.md#sym-530923)

<a id="sym-530937"></a>

## UE::Mutable::Private::ASTOpImageTransform::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageTransform.h, строка 51 · prototype

```
void UE::Mutable::Private::ASTOpImageTransform::Link(FProgram & Program,FLinkerOptions * Options)
```

[Разбор связанной реализации](symbols-0531.md#sym-530924)

<a id="sym-530938"></a>

## UE::Mutable::Private::ASTOpImageTransform::GetImageDesc

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageTransform.h, строка 52 · prototype

```
FImageDesc UE::Mutable::Private::ASTOpImageTransform::GetImageDesc(bool bReturnBestOption,FGetImageDescContext * Context) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530925)

<a id="sym-530939"></a>

## UE::Mutable::Private::ASTOpImageTransform::GetLayoutBlockSize

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageTransform.h, строка 53 · prototype

```
void UE::Mutable::Private::ASTOpImageTransform::GetLayoutBlockSize(int * pBlockX,int * pBlockY)
```

[Разбор связанной реализации](symbols-0531.md#sym-530926)

<a id="sym-530940"></a>

## UE::Mutable::Private::ASTOpImageTransform::GetImageSizeExpression

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageTransform.h, строка 54 · prototype

```
Ptr<ImageSizeExpression> UE::Mutable::Private::ASTOpImageTransform::GetImageSizeExpression() const
```

[Разбор связанной реализации](symbols-0531.md#sym-530927)

<a id="sym-530941"></a>

## UE::Mutable::Private::ASTOpImageTransform::GetSourceDataDescriptor

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpImageTransform.h, строка 55 · prototype

```
FSourceDataDescriptor UE::Mutable::Private::ASTOpImageTransform::GetSourceDataDescriptor(FGetSourceDataDescriptorContext *) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530928)

<a id="sym-530942"></a>

## UE::Mutable::Private::ASTOpLODNew::ASTOpLODNew

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpLODNew.cpp, строка 12 · function

```
UE::Mutable::Private::ASTOpLODNew::ASTOpLODNew()
```

AST · строки 12–14

```
13 Пустое тело функции.
```

<a id="sym-530943"></a>

## UE::Mutable::Private::ASTOpLODNew::~ASTOpLODNew

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpLODNew.cpp, строка 17 · function

```
UE::Mutable::Private::ASTOpLODNew::~ASTOpLODNew()
```

Передаёт управление ASTOp::RemoveChildren без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 17–21

```
20 Вызывает ASTOp::RemoveChildren()
```

<a id="sym-530944"></a>

## UE::Mutable::Private::ASTOpLODNew::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpLODNew.cpp, строка 24 · function

```
EOpType UE::Mutable::Private::ASTOpLODNew::GetOpType() const
```

AST · строки 24–27

```
26 Возвращает EOpType::LD_NEW
```

<a id="sym-530945"></a>

## UE::Mutable::Private::ASTOpLODNew::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpLODNew.cpp, строка 30 · function

```
bool UE::Mutable::Private::ASTOpLODNew::IsEqual(const ASTOp & OtherUntyped) const
```

AST · строки 30–38

```
32 Если (OtherUntyped.GetOpType() == GetOpType())
34   Объявляет — const ASTOpLODNew* Other = static_cast<const ASTOpLODNew*>(&OtherUntyped);
35   Возвращает Meshes == Other->Meshes
37 Возвращает false
```

<a id="sym-530946"></a>

## UE::Mutable::Private::ASTOpLODNew::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpLODNew.cpp, строка 41 · function

```
uint32 UE::Mutable::Private::ASTOpLODNew::Hash() const
```

AST · строки 41–48

```
43 Объявляет — uint32 Result = GetTypeHash(GetOpType());
45 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Meshes))
47 Возвращает Result
```

<a id="sym-530947"></a>

## UE::Mutable::Private::ASTOpLODNew::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpLODNew.cpp, строка 51 · function

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpLODNew::Clone(MapChildFuncRef MapChild) const
```

AST · строки 51–61

```
53 Объявляет — Ptr<ASTOpLODNew> New = new ASTOpLODNew();
55 Перебор — for (const ASTChild& LOD : Meshes)
57   Вызывает New->Meshes.Emplace(New, MapChild(LOD.child()))
60 Возвращает New
```

<a id="sym-530948"></a>

## UE::Mutable::Private::ASTOpLODNew::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpLODNew.cpp, строка 64 · function

```
void UE::Mutable::Private::ASTOpLODNew::ForEachChild(const TFunctionRef<void (ASTChild &)> Func)
```

AST · строки 64–70

```
66 Перебор — for (ASTChild& LOD : Meshes)
68   Вызывает Func(LOD)
```

<a id="sym-530949"></a>

## UE::Mutable::Private::ASTOpLODNew::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpLODNew.cpp, строка 73 · function

```
void UE::Mutable::Private::ASTOpLODNew::Link(FProgram & Program,FLinkerOptions *)
```

AST · строки 73–100

```
76 Если (LinkedAddress)
78   Завершает вызов без значения
81 Объявляет — FOperation::FLODNewArgs Args;
82 Вызывает FMemory::Memzero(Args)
84 Объявляет — TArray<FOperation::ADDRESS> LODAddresses;
85 Перебор — for (const ASTChild& Mesh : Meshes)
87   Если (Mesh)
89     Вызывает LODAddresses.Add(Mesh->LinkedAddress)
93 Записывает в Args.Meshes значение Program.AddConstant(LODAddresses)
95 Операция — ++Program.NumOps
96 Записывает в LinkedAddress значение MakeProgramAddress(GetOpType(), (FOperation::ADDRESS)Program.ByteCode.Num())
98 Вызывает AppendCode(Program.ByteCode, GetOpType())
99 Вызывает AppendCode(Program.ByteCode, Args)
```

<a id="sym-530950"></a>

## UE::Mutable::Private::ASTOpLODNew::ASTOpLODNew

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpLODNew.h, строка 25 · prototype

```
UE::Mutable::Private::ASTOpLODNew::ASTOpLODNew()
```

[Разбор связанной реализации](symbols-0531.md#sym-530942)

<a id="sym-530951"></a>

## UE::Mutable::Private::ASTOpLODNew::ASTOpLODNew

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpLODNew.h, строка 26 · prototype

```
UE::Mutable::Private::ASTOpLODNew::ASTOpLODNew(const ASTOpLODNew &)
```

Явное объявление · строки 26–26

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-530952"></a>

## UE::Mutable::Private::ASTOpLODNew::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpLODNew.h, строка 29 · prototype

```
EOpType UE::Mutable::Private::ASTOpLODNew::GetOpType() const
```

[Разбор связанной реализации](symbols-0531.md#sym-530944)

<a id="sym-530953"></a>

## UE::Mutable::Private::ASTOpLODNew::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpLODNew.h, строка 30 · prototype

```
uint32 UE::Mutable::Private::ASTOpLODNew::Hash() const
```

[Разбор связанной реализации](symbols-0531.md#sym-530946)

<a id="sym-530954"></a>

## UE::Mutable::Private::ASTOpLODNew::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpLODNew.h, строка 31 · prototype

```
void UE::Mutable::Private::ASTOpLODNew::ForEachChild(const TFunctionRef<void (ASTChild &)>)
```

[Разбор связанной реализации](symbols-0531.md#sym-530948)

<a id="sym-530955"></a>

## UE::Mutable::Private::ASTOpLODNew::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpLODNew.h, строка 32 · prototype

```
bool UE::Mutable::Private::ASTOpLODNew::IsEqual(const ASTOp & OtherUntyped) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530945)

<a id="sym-530956"></a>

## UE::Mutable::Private::ASTOpLODNew::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpLODNew.h, строка 33 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpLODNew::Clone(MapChildFuncRef MapChild) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530947)

<a id="sym-530957"></a>

## UE::Mutable::Private::ASTOpLODNew::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpLODNew.h, строка 34 · prototype

```
void UE::Mutable::Private::ASTOpLODNew::Link(FProgram & Program,FLinkerOptions * Options)
```

[Разбор связанной реализации](symbols-0531.md#sym-530949)

<a id="sym-530958"></a>

## UE::Mutable::Private::ASTOpLayoutFromMesh::ASTOpLayoutFromMesh

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpLayoutFromMesh.cpp, строка 33 · function

```
UE::Mutable::Private::ASTOpLayoutFromMesh::ASTOpLayoutFromMesh()
```

AST · строки 33–36

```
34 Инициализирует — : Mesh(this)
35 Пустое тело функции.
```

<a id="sym-530959"></a>

## UE::Mutable::Private::ASTOpLayoutFromMesh::~ASTOpLayoutFromMesh

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpLayoutFromMesh.cpp, строка 39 · function

```
UE::Mutable::Private::ASTOpLayoutFromMesh::~ASTOpLayoutFromMesh()
```

Передаёт управление ASTOp::RemoveChildren без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 39–43

```
42 Вызывает ASTOp::RemoveChildren()
```

<a id="sym-530960"></a>

## UE::Mutable::Private::ASTOpLayoutFromMesh::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpLayoutFromMesh.cpp, строка 46 · function

```
bool UE::Mutable::Private::ASTOpLayoutFromMesh::IsEqual(const ASTOp & OtherUntyped) const
```

AST · строки 46–54

```
48 Если (OtherUntyped.GetOpType() == GetOpType())
50   Объявляет — const ASTOpLayoutFromMesh* Other = static_cast<const ASTOpLayoutFromMesh*>(&OtherUntyped);
51   Возвращает Mesh == Other->Mesh && LayoutIndex == Other->LayoutIndex
53 Возвращает false
```

<a id="sym-530961"></a>

## UE::Mutable::Private::ASTOpLayoutFromMesh::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpLayoutFromMesh.cpp, строка 57 · function

```
uint32 UE::Mutable::Private::ASTOpLayoutFromMesh::Hash() const
```

AST · строки 57–65

```
59 Объявляет — uint32 Result = GetTypeHash(GetOpType());
61 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Mesh))
62 Записывает в Result значение HashCombineFast(Result, GetTypeHash(LayoutIndex))
64 Возвращает Result
```

<a id="sym-530962"></a>

## UE::Mutable::Private::ASTOpLayoutFromMesh::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpLayoutFromMesh.cpp, строка 68 · function

```
UE::Mutable::Private::Ptr<ASTOp> UE::Mutable::Private::ASTOpLayoutFromMesh::Clone(MapChildFuncRef MapChild) const
```

AST · строки 68–74

```
70 Объявляет — UE::Mutable::Private::Ptr<ASTOpLayoutFromMesh> New = new ASTOpLayoutFromMesh();
71 Записывает в New->Mesh значение MapChild(Mesh.child())
72 Записывает в New->LayoutIndex значение LayoutIndex
73 Возвращает New
```

<a id="sym-530963"></a>

## UE::Mutable::Private::ASTOpLayoutFromMesh::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpLayoutFromMesh.cpp, строка 77 · function

```
void UE::Mutable::Private::ASTOpLayoutFromMesh::ForEachChild(const TFunctionRef<void (ASTChild &)> Func)
```

Передаёт управление Func с аргументами Mesh. Сам вызов записан как отдельная инструкция.

AST · строки 77–80

```
79 Вызывает Func(Mesh)
```

<a id="sym-530964"></a>

## UE::Mutable::Private::ASTOpLayoutFromMesh::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpLayoutFromMesh.cpp, строка 83 · function

```
void UE::Mutable::Private::ASTOpLayoutFromMesh::Link(FProgram & Program,FLinkerOptions *)
```

AST · строки 83–104

```
86 Если (!LinkedAddress)
88   Объявляет — FOperation::LayoutFromMeshArgs Args;
89   Вызывает FMemory::Memzero(Args)
91   Записывает в Args.LayoutIndex значение LayoutIndex
92   Если (Mesh)
94     Записывает в Args.Mesh значение Mesh->LinkedAddress
97   Операция — ++Program.NumOps
98   Записывает в LinkedAddress значение MakeProgramAddress(GetOpType(), Program.ByteCode.Num())
100   Вызывает AppendCode(Program.ByteCode, GetOpType())
101   Вызывает AppendCode(Program.ByteCode, Args)
```

<a id="sym-530965"></a>

## UE::Mutable::Private::ASTOpLayoutFromMesh::GetBlockLayoutSize

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpLayoutFromMesh.cpp, строка 107 · function

```
void UE::Mutable::Private::ASTOpLayoutFromMesh::GetBlockLayoutSize(uint64 BlockId,int32 * pBlockX,int32 * pBlockY,FBlockLayoutSizeCache * cache)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 107–111

```
110 Вызывает check(false)
```

<a id="sym-530966"></a>

## UE::Mutable::Private::__anon96b4a47f0111::FSinkLayoutFromMesh::Apply

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpLayoutFromMesh.cpp, строка 123 · function

```
UE::Mutable::Private::Ptr<ASTOp> UE::Mutable::Private::__anon96b4a47f0111::FSinkLayoutFromMesh::Apply(const ASTOpLayoutFromMesh * InRoot)
```

AST · строки 123–140

```
125 Записывает в InitialRoot значение InRoot
126 Вызывает check(InitialRoot)
128 Вызывает OldToNew.Empty()
130 Записывает в InitialSource значение InitialRoot->Mesh.child()
131 Объявляет — UE::Mutable::Private::Ptr<ASTOp> NewSource = Visit(InitialSource, InitialRoot);
134 Если (NewSource != InitialSource)
136   Возвращает NewSource
139 Возвращает nullptr
```

<a id="sym-530967"></a>

## UE::Mutable::Private::__anon96b4a47f0111::FSinkLayoutFromMesh::Visit

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpLayoutFromMesh.cpp, строка 149 · function

```
UE::Mutable::Private::Ptr<ASTOp> UE::Mutable::Private::__anon96b4a47f0111::FSinkLayoutFromMesh::Visit(const UE::Mutable::Private::Ptr<ASTOp> & at,const ASTOpLayoutFromMesh * CurrentSinkingOp)
```

AST · строки 149–252

```
151 Если (!at)
151   Возвращает nullptr
154 Объявляет — const Ptr<ASTOp>* Cached = OldToNew.Find({ at,CurrentSinkingOp });
155 Если (Cached)
157   Возвращает *Cached
160 Объявляет — UE::Mutable::Private::Ptr<ASTOp> newAt = at;
161 Выбор ветви — switch (at->GetOpType())
164   Ветка EOpType::ME_MORPH
167     Объявляет — const ASTOpMeshMorph* Typed = static_cast<const ASTOpMeshMorph*>(at.get());
168     Записывает в newAt значение Visit(Typed->Base.child(), CurrentSinkingOp)
169     Выходит из ближайшего цикла или switch — break;
172   Ветка EOpType::ME_FORMAT
175     Объявляет — const ASTOpMeshFormat* Typed = static_cast<const ASTOpMeshFormat*>(at.get());
176     Записывает в newAt значение Visit(Typed->Source.child(), CurrentSinkingOp)
177     Выходит из ближайшего цикла или switch — break;
180   Ветка EOpType::ME_APPLYSHAPE
183     Объявляет — const ASTOpMeshApplyShape* Typed = static_cast<const ASTOpMeshApplyShape*>(at.get());
184     Записывает в newAt значение Visit(Typed->Mesh.child(), CurrentSinkingOp)
185     Выходит из ближайшего цикла или switch — break;
188   Ветка EOpType::ME_BINDSHAPE
191     Объявляет — const ASTOpMeshBindShape* Typed = static_cast<const ASTOpMeshBindShape*>(at.get());
192     Записывает в newAt значение Visit(Typed->Mesh.child(), CurrentSinkingOp)
193     Выходит из ближайшего цикла или switch — break;
196   Ветка EOpType::ME_ADDMETADATA
199     Объявляет — const ASTOpMeshAddMetadata* Typed = static_cast<const ASTOpMeshAddMetadata*>(at.get());
200     Записывает в newAt значение Visit(Typed->Source.child(), CurrentSinkingOp)
201     Выходит из ближайшего цикла или switch — break;
204   Ветка EOpType::ME_CONDITIONAL
206     Объявляет — Ptr<ASTOpConditional> NewConditional = UE::Mutable::Private::Clone<ASTOpConditional>(at);
207     Записывает в NewConditional->type значение EOpType::LA_CONDITIONAL
208     Записывает в NewConditional->yes значение Visit(NewConditional->yes.child(), CurrentSinkingOp)
209     Записывает в NewConditional->no значение Visit(NewConditional->no.child(), CurrentSinkingOp)
210     Записывает в newAt значение NewConditional
211     Выходит из ближайшего цикла или switch — break;
214   Ветка EOpType::ME_SWITCH
216     Объявляет — Ptr<ASTOpSwitch> NewOp = UE::Mutable::Private::Clone<ASTOpSwitch>(at);
217     Записывает в NewOp->Type значение EOpType::LA_SWITCH
218     Записывает в NewOp->Default значение Visit(NewOp->Default.child(), CurrentSinkingOp)
219     Перебор — for (ASTOpSwitch::FCase& c : NewOp->Cases)
221       Записывает в c.Branch значение Visit(c.Branch.child(), CurrentSinkingOp)
223     Записывает в newAt значение NewOp
224     Выходит из ближайшего цикла или switch — break;
227   Ветка EOpType::ME_MERGE
229     Объявляет — const ASTOpMeshMerge* Typed = static_cast<const ASTOpMeshMerge*>(at.get());
231     Объявляет — Ptr<ASTOpLayoutMerge> NewMerge = new ASTOpLayoutMerge;
232     Записывает в NewMerge->Base значение Visit(Typed->Base.child(), CurrentSinkingOp)
233     Записывает в NewMerge->Added значение Visit(Typed->Added.child(), CurrentSinkingOp)
234     Записывает в newAt значение NewMerge
235     Выходит из ближайшего цикла или switch — break;
238   Ветка default
239     Если (at != InitialSource)
241       Объявляет — UE::Mutable::Private::Ptr<ASTOpLayoutFromMesh> NewOp = UE::Mutable::Private::Clone<ASTOpLayoutFromMesh>(CurrentSinkingOp);
242       Записывает в NewOp->Mesh значение at
243       Записывает в newAt значение NewOp
245     Выходит из ближайшего цикла или switch — break;
249 Вызывает OldToNew.Add({ at,CurrentSinkingOp }, newAt)
251 Возвращает newAt
```

<a id="sym-530968"></a>

## UE::Mutable::Private::ASTOpLayoutFromMesh::OptimiseSink

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpLayoutFromMesh.cpp, строка 259 · function

```
UE::Mutable::Private::Ptr<ASTOp> UE::Mutable::Private::ASTOpLayoutFromMesh::OptimiseSink(const FModelOptimizationOptions & options,FOptimizeSinkContext & context) const
```

AST · строки 259–267

```
261 Вызывает MUTABLE_CPUPROFILER_SCOPE(ASTOpLayoutFromMesh_Sink)
263 Объявляет — FSinkLayoutFromMesh Sinker;
264 Объявляет — UE::Mutable::Private::Ptr<ASTOp> at = Sinker.Apply(this);
266 Возвращает at
```

<a id="sym-530969"></a>

## UE::Mutable::Private::ASTOpLayoutFromMesh::ASTOpLayoutFromMesh

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpLayoutFromMesh.h, строка 24 · prototype

```
UE::Mutable::Private::ASTOpLayoutFromMesh::ASTOpLayoutFromMesh()
```

[Разбор связанной реализации](symbols-0531.md#sym-530958)

<a id="sym-530970"></a>

## UE::Mutable::Private::ASTOpLayoutFromMesh::ASTOpLayoutFromMesh

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpLayoutFromMesh.h, строка 25 · prototype

```
UE::Mutable::Private::ASTOpLayoutFromMesh::ASTOpLayoutFromMesh(const ASTOpLayoutFromMesh &)
```

Явное объявление · строки 25–25

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-530971"></a>

## UE::Mutable::Private::ASTOpLayoutFromMesh::~ASTOpLayoutFromMesh

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpLayoutFromMesh.h, строка 26 · prototype

```
UE::Mutable::Private::ASTOpLayoutFromMesh::~ASTOpLayoutFromMesh()
```

[Разбор связанной реализации](symbols-0531.md#sym-530959)

<a id="sym-530972"></a>

## UE::Mutable::Private::ASTOpLayoutFromMesh::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpLayoutFromMesh.h, строка 28 · function

```
EOpType UE::Mutable::Private::ASTOpLayoutFromMesh::GetOpType() const
```

AST · строки 28–28

```
28 Возвращает EOpType::LA_FROMMESH
```

<a id="sym-530973"></a>

## UE::Mutable::Private::ASTOpLayoutFromMesh::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpLayoutFromMesh.h, строка 29 · prototype

```
uint32 UE::Mutable::Private::ASTOpLayoutFromMesh::Hash() const
```

[Разбор связанной реализации](symbols-0531.md#sym-530961)

<a id="sym-530974"></a>

## UE::Mutable::Private::ASTOpLayoutFromMesh::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpLayoutFromMesh.h, строка 30 · prototype

```
bool UE::Mutable::Private::ASTOpLayoutFromMesh::IsEqual(const ASTOp & otherUntyped) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530960)

<a id="sym-530975"></a>

## UE::Mutable::Private::ASTOpLayoutFromMesh::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpLayoutFromMesh.h, строка 31 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpLayoutFromMesh::Clone(MapChildFuncRef mapChild) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530962)

<a id="sym-530976"></a>

## UE::Mutable::Private::ASTOpLayoutFromMesh::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpLayoutFromMesh.h, строка 32 · prototype

```
void UE::Mutable::Private::ASTOpLayoutFromMesh::ForEachChild(const TFunctionRef<void (ASTChild &)>)
```

[Разбор связанной реализации](symbols-0531.md#sym-530963)

<a id="sym-530977"></a>

## UE::Mutable::Private::ASTOpLayoutFromMesh::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpLayoutFromMesh.h, строка 33 · prototype

```
void UE::Mutable::Private::ASTOpLayoutFromMesh::Link(FProgram & program,FLinkerOptions * Options)
```

[Разбор связанной реализации](symbols-0531.md#sym-530964)

<a id="sym-530978"></a>

## UE::Mutable::Private::ASTOpLayoutFromMesh::OptimiseSink

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpLayoutFromMesh.h, строка 34 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpLayoutFromMesh::OptimiseSink(const FModelOptimizationOptions & options,FOptimizeSinkContext & context) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530968)

<a id="sym-530979"></a>

## UE::Mutable::Private::ASTOpLayoutFromMesh::GetBlockLayoutSize

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpLayoutFromMesh.h, строка 35 · prototype

```
void UE::Mutable::Private::ASTOpLayoutFromMesh::GetBlockLayoutSize(uint64 BlockId,int32 * pBlockX,int32 * pBlockY,FBlockLayoutSizeCache * cache)
```

[Разбор связанной реализации](symbols-0531.md#sym-530965)

<a id="sym-530980"></a>

## UE::Mutable::Private::ASTOpLayoutMerge::ASTOpLayoutMerge

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpLayoutMerge.cpp, строка 26 · function

```
UE::Mutable::Private::ASTOpLayoutMerge::ASTOpLayoutMerge()
```

AST · строки 26–30

```
27 Инициализирует — : Base(this) , Added(this)
29 Пустое тело функции.
```

<a id="sym-530981"></a>

## UE::Mutable::Private::ASTOpLayoutMerge::~ASTOpLayoutMerge

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpLayoutMerge.cpp, строка 33 · function

```
UE::Mutable::Private::ASTOpLayoutMerge::~ASTOpLayoutMerge()
```

Передаёт управление ASTOp::RemoveChildren без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 33–37

```
36 Вызывает ASTOp::RemoveChildren()
```

<a id="sym-530982"></a>

## UE::Mutable::Private::ASTOpLayoutMerge::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpLayoutMerge.cpp, строка 40 · function

```
bool UE::Mutable::Private::ASTOpLayoutMerge::IsEqual(const ASTOp & otherUntyped) const
```

AST · строки 40–48

```
42 Если (otherUntyped.GetOpType()==GetOpType())
44   Объявляет — const ASTOpLayoutMerge* other = static_cast<const ASTOpLayoutMerge*>(&otherUntyped);
45   Возвращает Base == other->Base && Added == other->Added
47 Возвращает false
```

<a id="sym-530983"></a>

## UE::Mutable::Private::ASTOpLayoutMerge::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpLayoutMerge.cpp, строка 51 · function

```
uint32 UE::Mutable::Private::ASTOpLayoutMerge::Hash() const
```

AST · строки 51–59

```
53 Объявляет — uint32 Result = GetTypeHash(GetOpType());
55 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Base))
56 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Added))
58 Возвращает Result
```

<a id="sym-530984"></a>

## UE::Mutable::Private::ASTOpLayoutMerge::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpLayoutMerge.cpp, строка 62 · function

```
UE::Mutable::Private::Ptr<ASTOp> UE::Mutable::Private::ASTOpLayoutMerge::Clone(MapChildFuncRef mapChild) const
```

AST · строки 62–68

```
64 Объявляет — UE::Mutable::Private::Ptr<ASTOpLayoutMerge> n = new ASTOpLayoutMerge();
65 Записывает в n->Base значение mapChild(Base.child())
66 Записывает в n->Added значение mapChild(Added.child())
67 Возвращает n
```

<a id="sym-530985"></a>

## UE::Mutable::Private::ASTOpLayoutMerge::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpLayoutMerge.cpp, строка 71 · function

```
void UE::Mutable::Private::ASTOpLayoutMerge::ForEachChild(const TFunctionRef<void (ASTChild &)> f)
```

AST · строки 71–75

```
73 Вызывает f(Base)
74 Вызывает f(Added)
```

<a id="sym-530986"></a>

## UE::Mutable::Private::ASTOpLayoutMerge::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpLayoutMerge.cpp, строка 78 · function

```
void UE::Mutable::Private::ASTOpLayoutMerge::Link(FProgram & Program,FLinkerOptions *)
```

AST · строки 78–102

```
81 Если (!LinkedAddress)
83   Объявляет — FOperation::LayoutMergeArgs Args;
84   Вызывает FMemory::Memzero(Args)
86   Если (Base)
88     Записывает в Args.Base значение Base->LinkedAddress
91   Если (Added)
93     Записывает в Args.Added значение Added->LinkedAddress
96   Операция — ++Program.NumOps
97   Записывает в LinkedAddress значение MakeProgramAddress(GetOpType(), Program.ByteCode.Num())
99   Вызывает AppendCode(Program.ByteCode, GetOpType())
100   Вызывает AppendCode(Program.ByteCode, Args)
```

<a id="sym-530987"></a>

## UE::Mutable::Private::ASTOpLayoutMerge::GetBlockLayoutSize

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpLayoutMerge.cpp, строка 105 · function

```
void UE::Mutable::Private::ASTOpLayoutMerge::GetBlockLayoutSize(uint64 BlockId,int32 * pBlockX,int32 * pBlockY,FBlockLayoutSizeCache * cache)
```

AST · строки 105–116

```
107 Если (Base)
109   Вызывает Base->GetBlockLayoutSize(BlockId, pBlockX, pBlockY, cache)
112 Если (!*pBlockX && Added)
114   Вызывает Added->GetBlockLayoutSize(BlockId, pBlockX, pBlockY, cache)
```

<a id="sym-530988"></a>

## UE::Mutable::Private::ASTOpLayoutMerge::ASTOpLayoutMerge

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpLayoutMerge.h, строка 24 · prototype

```
UE::Mutable::Private::ASTOpLayoutMerge::ASTOpLayoutMerge()
```

[Разбор связанной реализации](symbols-0531.md#sym-530980)

<a id="sym-530989"></a>

## UE::Mutable::Private::ASTOpLayoutMerge::ASTOpLayoutMerge

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpLayoutMerge.h, строка 25 · prototype

```
UE::Mutable::Private::ASTOpLayoutMerge::ASTOpLayoutMerge(const ASTOpLayoutMerge &)
```

Явное объявление · строки 25–25

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-530990"></a>

## UE::Mutable::Private::ASTOpLayoutMerge::~ASTOpLayoutMerge

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpLayoutMerge.h, строка 26 · prototype

```
UE::Mutable::Private::ASTOpLayoutMerge::~ASTOpLayoutMerge()
```

[Разбор связанной реализации](symbols-0531.md#sym-530981)

<a id="sym-530991"></a>

## UE::Mutable::Private::ASTOpLayoutMerge::GetOpType

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpLayoutMerge.h, строка 28 · function

```
EOpType UE::Mutable::Private::ASTOpLayoutMerge::GetOpType() const
```

AST · строки 28–28

```
28 Возвращает EOpType::LA_MERGE
```

<a id="sym-530992"></a>

## UE::Mutable::Private::ASTOpLayoutMerge::Hash

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpLayoutMerge.h, строка 29 · prototype

```
uint32 UE::Mutable::Private::ASTOpLayoutMerge::Hash() const
```

[Разбор связанной реализации](symbols-0531.md#sym-530983)

<a id="sym-530993"></a>

## UE::Mutable::Private::ASTOpLayoutMerge::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpLayoutMerge.h, строка 30 · prototype

```
bool UE::Mutable::Private::ASTOpLayoutMerge::IsEqual(const ASTOp & otherUntyped) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530982)

<a id="sym-530994"></a>

## UE::Mutable::Private::ASTOpLayoutMerge::Clone

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpLayoutMerge.h, строка 31 · prototype

```
Ptr<ASTOp> UE::Mutable::Private::ASTOpLayoutMerge::Clone(MapChildFuncRef mapChild) const
```

[Разбор связанной реализации](symbols-0531.md#sym-530984)

<a id="sym-530995"></a>

## UE::Mutable::Private::ASTOpLayoutMerge::ForEachChild

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpLayoutMerge.h, строка 32 · prototype

```
void UE::Mutable::Private::ASTOpLayoutMerge::ForEachChild(const TFunctionRef<void (ASTChild &)>)
```

[Разбор связанной реализации](symbols-0531.md#sym-530985)

<a id="sym-530996"></a>

## UE::Mutable::Private::ASTOpLayoutMerge::Link

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpLayoutMerge.h, строка 33 · prototype

```
void UE::Mutable::Private::ASTOpLayoutMerge::Link(FProgram & program,FLinkerOptions * Options)
```

[Разбор связанной реализации](symbols-0531.md#sym-530986)

<a id="sym-530997"></a>

## UE::Mutable::Private::ASTOpLayoutMerge::GetBlockLayoutSize

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpLayoutMerge.h, строка 34 · prototype

```
void UE::Mutable::Private::ASTOpLayoutMerge::GetBlockLayoutSize(uint64 BlockId,int32 * pBlockX,int32 * pBlockY,FBlockLayoutSizeCache * cache)
```

[Разбор связанной реализации](symbols-0531.md#sym-530987)

<a id="sym-530998"></a>

## UE::Mutable::Private::ASTOpLayoutPack::ASTOpLayoutPack

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpLayoutPack.cpp, строка 25 · function

```
UE::Mutable::Private::ASTOpLayoutPack::ASTOpLayoutPack()
```

AST · строки 25–28

```
26 Инициализирует — : Source(this)
27 Пустое тело функции.
```

<a id="sym-530999"></a>

## UE::Mutable::Private::ASTOpLayoutPack::~ASTOpLayoutPack

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpLayoutPack.cpp, строка 31 · function

```
UE::Mutable::Private::ASTOpLayoutPack::~ASTOpLayoutPack()
```

Передаёт управление ASTOp::RemoveChildren без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 31–35

```
34 Вызывает ASTOp::RemoveChildren()
```

<a id="sym-531000"></a>

## UE::Mutable::Private::ASTOpLayoutPack::IsEqual

Plugins/Mutable/Source/MutableTools/Private/MuT/ASTOpLayoutPack.cpp, строка 38 · function

```
bool UE::Mutable::Private::ASTOpLayoutPack::IsEqual(const ASTOp & otherUntyped) const
```

AST · строки 38–46

```
40 Если (otherUntyped.GetOpType()==GetOpType())
42   Объявляет — const ASTOpLayoutPack* other = static_cast<const ASTOpLayoutPack*>(&otherUntyped);
43   Возвращает Source == other->Source
45 Возвращает false
```

