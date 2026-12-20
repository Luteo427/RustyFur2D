# Записи 18001–19000

[По модулям](README.md) · [Предыдущий том](symbols-0018.md) · [Следующий том](symbols-0020.md)

<a id="sym-18001"></a>

## UhtTokenDelegate

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReader.cs, строка 408 · method

```
UhtTokenDelegate(ref UhtToken token)
```

Явное объявление · строки 408–408

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-18002"></a>

## UhtTokensUntilDelegate

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReader.cs, строка 415 · method

```
UhtTokensUntilDelegate(ref UhtToken token)
```

Явное объявление · строки 415–415

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-18003"></a>

## UhtTokensDelegate

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReader.cs, строка 421 · method

```
UhtTokensDelegate(IEnumerable<UhtToken> tokens)
```

Явное объявление · строки 421–421

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-18004"></a>

## UhtTokenListDelegate

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReader.cs, строка 427 · method

```
UhtTokenListDelegate(UhtTokenList tokenList)
```

Явное объявление · строки 427–427

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-18005"></a>

## UhtTokenConstFloatDelegate

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReader.cs, строка 433 · method

```
UhtTokenConstFloatDelegate(float value)
```

Явное объявление · строки 433–433

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-18006"></a>

## UhtTokenConstDoubleDelegate

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReader.cs, строка 439 · method

```
UhtTokenConstDoubleDelegate(double value)
```

Явное объявление · строки 439–439

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-18007"></a>

## UhtTokenDisableComments

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReader.cs, строка 452 · method

```
UhtTokenDisableComments(IUhtTokenReader tokenReader)
```

Границы Ctags · строки 452–456

```
454 Записывает в _tokenReader значение tokenReader
455 Вызывает _tokenReader.DisableComments()
```

<a id="sym-18008"></a>

## Dispose

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReader.cs, строка 461 · method

```
Dispose()
```

AST · строки 461–464

```
463 Вызывает _tokenReader.EnableComments()
```

<a id="sym-18009"></a>

## UhtTokenSaveState

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReader.cs, строка 479 · method

```
UhtTokenSaveState(IUhtTokenReader tokenReader)
```

Границы Ctags · строки 479–484

```
481 Записывает в _tokenReader значение tokenReader
482 Записывает в _handled значение false
483 Вызывает _tokenReader.SaveState()
```

<a id="sym-18010"></a>

## Dispose

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReader.cs, строка 489 · method

```
Dispose()
```

AST · строки 489–495

```
491 Если !_handled
493   Вызывает RestoreState()
```

<a id="sym-18011"></a>

## RestoreState

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReader.cs, строка 501 · method

```
RestoreState()
```

AST · строки 501–509

```
503 Если _handled
505   Выбрасывает исключение — throw new UhtIceException("Can not call RestoreState/AbandonState more than once");
507 Вызывает _tokenReader.RestoreState()
508 Записывает в _handled значение true
```

<a id="sym-18012"></a>

## AbandonState

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReader.cs, строка 515 · method

```
AbandonState()
```

AST · строки 515–523

```
517 Если _handled
519   Выбрасывает исключение — throw new UhtIceException("Can not call RestoreState/AbandonState more than once");
521 Вызывает _tokenReader.AbandonState()
522 Записывает в _handled значение true
```

<a id="sym-18013"></a>

## TryOptionalConstFloat

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReaderFloatExtensions.cs, строка 19 · method

```
TryOptionalConstFloat(this IUhtTokenReader tokenReader, out float value)
```

AST · строки 19–29

```
21 Объявляет — ref UhtToken token = ref tokenReader.PeekToken();
22 Если token.IsConstFloat() && token.GetConstFloat(out value)
24   Вызывает tokenReader.ConsumeToken()
25   Возвращает true
27 Записывает в value значение 0
28 Возвращает false
```

<a id="sym-18014"></a>

## OptionalConstFloat

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReaderFloatExtensions.cs, строка 36 · method

```
OptionalConstFloat(this IUhtTokenReader tokenReader)
```

AST · строки 36–40

```
38 Вызывает tokenReader.TryOptionalConstFloat(out float _)
39 Возвращает tokenReader
```

<a id="sym-18015"></a>

## OptionalConstFloat

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReaderFloatExtensions.cs, строка 48 · method

```
OptionalConstFloat(this IUhtTokenReader tokenReader, UhtTokenConstFloatDelegate floatDelegate)
```

AST · строки 48–55

```
50 Если tokenReader.TryOptionalConstFloat(out float value)
52   Вызывает floatDelegate(value)
54 Возвращает tokenReader
```

<a id="sym-18016"></a>

## RequireConstFloat

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReaderFloatExtensions.cs, строка 63 · method

```
RequireConstFloat(this IUhtTokenReader tokenReader, object? exceptionContext = null)
```

AST · строки 63–70

```
65 Если !tokenReader.TryOptionalConstFloat(out float _)
67   Выбрасывает исключение — throw new UhtTokenException(tokenReader, tokenReader.PeekToken(), "constant float", exceptionContext);
69 Возвращает tokenReader
```

<a id="sym-18017"></a>

## GetConstFloat

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReaderFloatExtensions.cs, строка 78 · method

```
GetConstFloat(this IUhtTokenReader tokenReader, object? exceptionContext = null)
```

AST · строки 78–85

```
80 Если !tokenReader.TryOptionalConstFloat(out float value)
82   Выбрасывает исключение — throw new UhtTokenException(tokenReader, tokenReader.PeekToken(), "constant float", exceptionContext);
84 Возвращает value
```

<a id="sym-18018"></a>

## TryOptionalLeadingSignConstFloat

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReaderFloatExtensions.cs, строка 93 · method

```
TryOptionalLeadingSignConstFloat(this IUhtTokenReader tokenReader, out float value)
```

AST · строки 93–102

```
95 Объявляет — float localValue = 0;
96 Объявляет — bool results = tokenReader.TryOptionalLeadingSignConstNumeric((ref UhtToken token) => { return (token.IsConstInt() || token.IsConstFloat()) && token.GetConstFloat(out localValue); });
100 Записывает в value значение localValue
101 Возвращает results
```

<a id="sym-18019"></a>

## TryOptionalConstFloatExpression

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReaderFloatExtensions.cs, строка 110 · method

```
TryOptionalConstFloatExpression(this IUhtTokenReader tokenReader, out float value)
```

AST · строки 110–119

```
112 Объявляет — float localValue = 0;
113 Объявляет — bool results = tokenReader.TryOptionalLeadingSignConstNumeric((ref UhtToken token) => { return (token.IsConstInt() || token.IsConstFloat()) && token.GetConstFloat(out localValue); });
117 Записывает в value значение localValue
118 Возвращает results
```

<a id="sym-18020"></a>

## GetConstFloatExpression

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReaderFloatExtensions.cs, строка 126 · method

```
GetConstFloatExpression(this IUhtTokenReader tokenReader)
```

AST · строки 126–133

```
128 Если !tokenReader.TryOptionalConstFloatExpression(out float localValue)
130   Выбрасывает исключение — throw new UhtTokenException(tokenReader, tokenReader.PeekToken(), "constant float", null);
132 Возвращает localValue
```

<a id="sym-18021"></a>

## TryOptionalConstDoubleExpression

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReaderFloatExtensions.cs, строка 141 · method

```
TryOptionalConstDoubleExpression(this IUhtTokenReader tokenReader, out double value)
```

AST · строки 141–150

```
143 Объявляет — double localValue = 0;
144 Объявляет — bool results = tokenReader.TryOptionalLeadingSignConstNumeric((ref UhtToken token) => { return (token.IsConstInt() || token.IsConstFloat()) && token.GetConstDouble(out localValue); });
148 Записывает в value значение localValue
149 Возвращает results
```

<a id="sym-18022"></a>

## RequireConstDoubleExpression

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReaderFloatExtensions.cs, строка 158 · method

```
RequireConstDoubleExpression(this IUhtTokenReader tokenReader, UhtTokenConstDoubleDelegate doubleDelegate)
```

AST · строки 158–166

```
160 Если !tokenReader.TryOptionalConstDoubleExpression(out double localValue)
162   Выбрасывает исключение — throw new UhtTokenException(tokenReader, tokenReader.PeekToken(), "constant double", null);
164 Вызывает doubleDelegate(localValue)
165 Возвращает tokenReader
```

<a id="sym-18023"></a>

## GetConstDoubleExpression

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReaderFloatExtensions.cs, строка 173 · method

```
GetConstDoubleExpression(this IUhtTokenReader tokenReader)
```

AST · строки 173–180

```
175 Если !tokenReader.TryOptionalConstDoubleExpression(out double localValue)
177   Выбрасывает исключение — throw new UhtTokenException(tokenReader, tokenReader.PeekToken(), "constant double", null);
179 Возвращает localValue
```

<a id="sym-18024"></a>

## TryOptionalList

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReaderFlowControlExtensions.cs, строка 26 · method

```
TryOptionalList(this IUhtTokenReader tokenReader, char initiator, char terminator, char separator, bool allowTrailingSeparator, Action action)
```

AST · строки 26–34

```
28 Если tokenReader.TryOptional(initiator)
30   Вызывает tokenReader.RequireList(terminator, separator, allowTrailingSeparator, action)
31   Возвращает true
33 Возвращает false
```

<a id="sym-18025"></a>

## RequireList

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReaderFlowControlExtensions.cs, строка 46 · method

```
RequireList(this IUhtTokenReader tokenReader, char initiator, char terminator, char separator, bool allowTrailingSeparator, Action action)
```

AST · строки 46–49

```
48 Возвращает tokenReader.RequireList(initiator, terminator, separator, allowTrailingSeparator, null, action)
```

<a id="sym-18026"></a>

## RequireList

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReaderFlowControlExtensions.cs, строка 62 · method

```
RequireList(this IUhtTokenReader tokenReader, char initiator, char terminator, char separator, bool allowTrailingSeparator, object? exceptionContext, Action action)
```

AST · строки 62–66

```
64 Вызывает tokenReader.Require(initiator)
65 Возвращает tokenReader.RequireList(terminator, separator, allowTrailingSeparator, exceptionContext, action)
```

<a id="sym-18027"></a>

## RequireList

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReaderFlowControlExtensions.cs, строка 77 · method

```
RequireList(this IUhtTokenReader tokenReader, char terminator, char separator, bool allowTrailingSeparator, Action action)
```

AST · строки 77–80

```
79 Возвращает tokenReader.RequireList(terminator, separator, allowTrailingSeparator, null, action)
```

<a id="sym-18028"></a>

## RequireList

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReaderFlowControlExtensions.cs, строка 92 · method

```
RequireList(this IUhtTokenReader tokenReader, char terminator, char separator, bool allowTrailingSeparator, object? exceptionContext, Action action)
```

AST · строки 92–130

```
95 Если tokenReader.TryOptional(terminator)
97   Возвращает tokenReader
101 Цикл с условием — while (true)
105   Вызывает action()
108   Если tokenReader.IsEOF
110     Выбрасывает исключение — throw new UhtTokenException(tokenReader, tokenReader.GetToken(), $"'{separator}' or '{terminator}'", exceptionContext);
114   Если tokenReader.TryOptional(separator)
116     Если allowTrailingSeparator && tokenReader.TryOptional(terminator)
118       Возвращает tokenReader
120     Переходит к следующей итерации — continue;
124   Если !tokenReader.TryOptional(terminator)
126     Выбрасывает исключение — throw new UhtTokenException(tokenReader, tokenReader.GetToken(), $"'{separator}' or '{terminator}'", exceptionContext);
128   Возвращает tokenReader
```

<a id="sym-18029"></a>

## TryOptionalList

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReaderFlowControlExtensions.cs, строка 142 · method

```
TryOptionalList(this IUhtTokenReader tokenReader, char initiator, char terminator, char separator, bool allowTrailingSeparator, UhtTokensDelegate tokensDelegate)
```

AST · строки 142–150

```
144 Если tokenReader.TryOptional(initiator)
146   Вызывает tokenReader.RequireList(terminator, separator, allowTrailingSeparator, tokensDelegate)
147   Возвращает true
149 Возвращает false
```

<a id="sym-18030"></a>

## RequireList

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReaderFlowControlExtensions.cs, строка 162 · method

```
RequireList(this IUhtTokenReader tokenReader, char initiator, char terminator, char separator, bool allowTrailingSeparator, UhtTokensDelegate tokensDelegate)
```

AST · строки 162–165

```
164 Возвращает tokenReader.RequireList(initiator, terminator, separator, allowTrailingSeparator, null, tokensDelegate)
```

<a id="sym-18031"></a>

## RequireList

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReaderFlowControlExtensions.cs, строка 178 · method

```
RequireList(this IUhtTokenReader tokenReader, char initiator, char terminator, char separator, bool allowTrailingSeparator, object? exceptionContext, UhtTokensDelegate tokensDelegate)
```

AST · строки 178–182

```
180 Вызывает tokenReader.Require(initiator)
181 Возвращает tokenReader.RequireList(terminator, separator, allowTrailingSeparator, exceptionContext, tokensDelegate)
```

<a id="sym-18032"></a>

## RequireList

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReaderFlowControlExtensions.cs, строка 193 · method

```
RequireList(this IUhtTokenReader tokenReader, char terminator, char separator, bool allowTrailingSeparator, UhtTokensDelegate tokensDelegate)
```

AST · строки 193–196

```
195 Возвращает tokenReader.RequireList(terminator, separator, allowTrailingSeparator, null, tokensDelegate)
```

<a id="sym-18033"></a>

## RequireList

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReaderFlowControlExtensions.cs, строка 208 · method

```
RequireList(this IUhtTokenReader tokenReader, char terminator, char separator, bool allowTrailingSeparator, object? exceptionContext, UhtTokensDelegate tokensDelegate)
```

AST · строки 208–255

```
211 Если tokenReader.TryOptional(terminator)
213   Возвращает tokenReader
217 Цикл с условием — while (true)
219   Объявляет — List<UhtToken> tokens = [];
222   Цикл с условием — while (true)
225     Если tokenReader.IsEOF
227       Выбрасывает исключение — throw new UhtTokenException(tokenReader, tokenReader.GetToken(), $"'{separator}' or '{terminator}'", exceptionContext);
231     Если tokenReader.TryOptional(separator)
233       Вызывает tokensDelegate(tokens)
234       Если tokenReader.TryOptional(terminator)
236         Если allowTrailingSeparator
238           Возвращает tokenReader
240         Выбрасывает исключение — throw new UhtException(tokenReader, $"A separator '{separator}' followed immediately by the terminator '{terminator}' is invalid");
242       Выходит из ближайшего цикла или switch — break;
246     Если tokenReader.TryOptional(terminator)
248       Вызывает tokensDelegate(tokens)
249       Возвращает tokenReader
252     Вызывает tokens.Add(tokenReader.GetToken())
```

<a id="sym-18034"></a>

## RequireList

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReaderFlowControlExtensions.cs, строка 265 · method

```
RequireList(this IUhtTokenReader tokenReader, char initiator, char terminator, object? exceptionContext = null)
```

AST · строки 265–289

```
267 Вызывает tokenReader.Require(initiator)
270 Цикл с условием — while (true)
274   Если tokenReader.IsEOF
276     Выбрасывает исключение — throw new UhtTokenException(tokenReader, tokenReader.GetToken(), $"'{terminator}'", exceptionContext);
280   Если tokenReader.TryOptional(terminator)
282     Выходит из ближайшего цикла или switch — break;
286   Вызывает tokenReader.ConsumeToken()
288 Возвращает tokenReader
```

<a id="sym-18035"></a>

## While

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReaderFlowControlExtensions.cs, строка 298 · method

```
While(this IUhtTokenReader tokenReader, string text, Action action)
```

AST · строки 298–305

```
300 Цикл с условием — while (tokenReader.TryOptional(text))
302   Вызывает action()
304 Возвращает tokenReader
```

<a id="sym-18036"></a>

## While

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReaderFlowControlExtensions.cs, строка 314 · method

```
While(this IUhtTokenReader tokenReader, char text, Action action)
```

AST · строки 314–321

```
316 Цикл с условием — while (tokenReader.TryOptional(text))
318   Вызывает action()
320 Возвращает tokenReader
```

<a id="sym-18037"></a>

## ConsumeUntil

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReaderFlowControlExtensions.cs, строка 329 · method

```
ConsumeUntil(this IUhtTokenReader tokenReader, string[] terminators)
```

AST · строки 329–346

```
331 Объявляет — int consumedTokens = 0;
332 Цикл с условием — while (!tokenReader.IsEOF)
334   Объявляет — ref UhtToken token = ref tokenReader.PeekToken();
335   Перебор — foreach (string candidate in terminators)
337     Если (token.IsIdentifier() || token.IsSymbol()) && token.IsValue(candidate)
339       Возвращает consumedTokens
342   Вызывает tokenReader.ConsumeToken()
343   Операция — ++consumedTokens
345 Возвращает consumedTokens
```

<a id="sym-18038"></a>

## ConsumeUntil

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReaderFlowControlExtensions.cs, строка 354 · method

```
ConsumeUntil(this IUhtTokenReader tokenReader, char terminator)
```

AST · строки 354–365

```
356 Цикл с условием — while (!tokenReader.IsEOF)
358   Если tokenReader.TryOptional(terminator)
360     Выходит из ближайшего цикла или switch — break;
362   Вызывает tokenReader.ConsumeToken()
364 Возвращает tokenReader
```

<a id="sym-18039"></a>

## ExceptionIf

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReaderFlowControlExtensions.cs, строка 375 · method

```
ExceptionIf(this IUhtTokenReader tokenReader, string candidate, string message)
```

AST · строки 375–383

```
377 Объявляет — UhtToken token = tokenReader.PeekToken();
378 Если (token.IsIdentifier() || token.IsSymbol()) && token.IsValue(candidate)
380   Выбрасывает исключение — throw new UhtException(tokenReader, message);
382 Возвращает tokenReader
```

<a id="sym-18040"></a>

## TryOptional

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReaderGeneralExtensions.cs, строка 23 · method

```
TryOptional(this IUhtTokenReader tokenReader, string text)
```

AST · строки 23–32

```
25 Объявляет — ref UhtToken token = ref tokenReader.PeekToken();
26 Если token.IsIdentifier(text) || token.IsSymbol(text)
28   Вызывает tokenReader.ConsumeToken()
29   Возвращает true
31 Возвращает false
```

<a id="sym-18041"></a>

## TryOptional

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReaderGeneralExtensions.cs, строка 40 · method

```
TryOptional(this IUhtTokenReader tokenReader, StringView text)
```

AST · строки 40–49

```
42 Объявляет — ref UhtToken token = ref tokenReader.PeekToken();
43 Если token.IsIdentifier(text) || token.IsSymbol(text)
45   Вызывает tokenReader.ConsumeToken()
46   Возвращает true
48 Возвращает false
```

<a id="sym-18042"></a>

## TryPeekOptional

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReaderGeneralExtensions.cs, строка 57 · method

```
TryPeekOptional(this IUhtTokenReader tokenReader, string text)
```

AST · строки 57–61

```
59 Объявляет — ref UhtToken token = ref tokenReader.PeekToken();
60 Возвращает token.IsIdentifier(text) || token.IsSymbol(text)
```

<a id="sym-18043"></a>

## TryOptional

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReaderGeneralExtensions.cs, строка 69 · method

```
TryOptional(this IUhtTokenReader tokenReader, char text)
```

AST · строки 69–78

```
71 Объявляет — ref UhtToken token = ref tokenReader.PeekToken();
72 Если token.IsSymbol(text)
74   Вызывает tokenReader.ConsumeToken()
75   Возвращает true
77 Возвращает false
```

<a id="sym-18044"></a>

## TryOptional

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReaderGeneralExtensions.cs, строка 87 · method

```
TryOptional(this IUhtTokenReader tokenReader, char text, out UhtToken outToken)
```

AST · строки 87–98

```
89 Объявляет — ref UhtToken token = ref tokenReader.PeekToken();
90 Если token.IsSymbol(text)
92   Записывает в outToken значение token
93   Вызывает tokenReader.ConsumeToken()
94   Возвращает true
96 Записывает в outToken значение new UhtToken()
97 Возвращает false
```

<a id="sym-18045"></a>

## TryPeekOptional

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReaderGeneralExtensions.cs, строка 106 · method

```
TryPeekOptional(this IUhtTokenReader tokenReader, char text)
```

AST · строки 106–110

```
108 Объявляет — ref UhtToken token = ref tokenReader.PeekToken();
109 Возвращает token.IsSymbol(text)
```

<a id="sym-18046"></a>

## Optional

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReaderGeneralExtensions.cs, строка 118 · method

```
Optional(this IUhtTokenReader tokenReader, string text)
```

AST · строки 118–126

```
120 Объявляет — ref UhtToken token = ref tokenReader.PeekToken();
121 Если token.IsIdentifier(text) || token.IsSymbol(text)
123   Вызывает tokenReader.ConsumeToken()
125 Возвращает tokenReader
```

<a id="sym-18047"></a>

## Optional

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReaderGeneralExtensions.cs, строка 135 · method

```
Optional(this IUhtTokenReader tokenReader, string text, Action action)
```

AST · строки 135–144

```
137 Объявляет — ref UhtToken token = ref tokenReader.PeekToken();
138 Если token.IsIdentifier(text) || token.IsSymbol(text)
140   Вызывает tokenReader.ConsumeToken()
141   Вызывает action()
143 Возвращает tokenReader
```

<a id="sym-18048"></a>

## Optional

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReaderGeneralExtensions.cs, строка 152 · method

```
Optional(this IUhtTokenReader tokenReader, char text)
```

AST · строки 152–160

```
154 Объявляет — ref UhtToken token = ref tokenReader.PeekToken();
155 Если token.IsSymbol(text)
157   Вызывает tokenReader.ConsumeToken()
159 Возвращает tokenReader
```

<a id="sym-18049"></a>

## Optional

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReaderGeneralExtensions.cs, строка 169 · method

```
Optional(this IUhtTokenReader tokenReader, char text, Action action)
```

AST · строки 169–178

```
171 Объявляет — ref UhtToken token = ref tokenReader.PeekToken();
172 Если token.IsSymbol(text)
174   Вызывает tokenReader.ConsumeToken()
175   Вызывает action()
177 Возвращает tokenReader
```

<a id="sym-18050"></a>

## OptionalStartsWith

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReaderGeneralExtensions.cs, строка 186 · method

```
OptionalStartsWith(this IUhtTokenReader tokenReader, string text)
```

AST · строки 186–194

```
188 Объявляет — ref UhtToken token = ref tokenReader.PeekToken();
189 Если token.IsIdentifier() && token.ValueStartsWith(text)
191   Вызывает tokenReader.ConsumeToken()
193 Возвращает tokenReader
```

<a id="sym-18051"></a>

## OptionalStartsWith

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReaderGeneralExtensions.cs, строка 203 · method

```
OptionalStartsWith(this IUhtTokenReader tokenReader, string text, UhtTokenDelegate tokenDelegate)
```

AST · строки 203–213

```
205 Объявляет — ref UhtToken token = ref tokenReader.PeekToken();
206 Если token.IsIdentifier() && token.ValueStartsWith(text)
208   Объявляет — UhtToken currentToken = token;
209   Вызывает tokenReader.ConsumeToken()
210   Вызывает tokenDelegate(ref currentToken)
212 Возвращает tokenReader
```

<a id="sym-18052"></a>

## OptionalEndsWith

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReaderGeneralExtensions.cs, строка 222 · method

```
OptionalEndsWith(this IUhtTokenReader tokenReader, string text, Action<string> action)
```

AST · строки 222–231

```
224 Объявляет — ref UhtToken token = ref tokenReader.PeekToken();
225 Если token.IsIdentifier() && token.Value.Span.EndsWith(text, StringComparison.Ordinal)
227   Вызывает tokenReader.ConsumeToken()
228   Вызывает action(token.Value.Span.ToString())
230 Возвращает tokenReader
```

<a id="sym-18053"></a>

## OptionalAttributes

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReaderGeneralExtensions.cs, строка 240 · method

```
OptionalAttributes(this IUhtTokenReader tokenReader, bool enableAlignAs, Action<string>? attributeAction = null)
```

AST · строки 240–373

```
242 Цикл — for (; ; )
244   Объявляет — UhtToken token = tokenReader.PeekToken();
245   Если token.IsIdentifier("DEPRECATED") || token.IsIdentifier("UE_DEPRECATED") || token.IsIdentifier("UE_DEPRECATED_FORGAME") || token.IsIdentifier("UE_DEPRECATED_FORENGINE")
247     Вызывает tokenReader.ConsumeToken()
248     Вызывает tokenReader.Require('(', "deprecation macro")
249     Записывает в token значение tokenReader.GetToken()
250     Если !token.IsConstFloat() && !token.IsIdentifier("all", ignoreCase: true)
252       Выбрасывает исключение — throw new UhtTokenException(tokenReader, token, "'all' or constant float version in deprecation macro");
254     Вызывает tokenReader.Require(',', "deprecation macro") .RequireConstString("message in deprecation macro") .Require(')', "deprecation macro")
257     Вызывает attributeAction?.Invoke("deprecated")
259   Иначе
259     Если token.IsIdentifier("UE_EXPERIMENTAL")
261       Вызывает tokenReader.ConsumeToken()
262       Вызывает tokenReader .Require('(', "experimental macro") .RequireConstFloat() .Require(',', "experimental macro") .RequireConstString("message in experimental macro") .Require(')', "experimental macro")
268       Вызывает attributeAction?.Invoke("experimental")
270     Иначе
270       Если token.IsIdentifier("UE_INTERNAL")
272         Вызывает tokenReader.ConsumeToken()
274       Иначе
274         Если token.IsIdentifier("UE_NODISCARD_CTOR")
276           Вызывает tokenReader.ConsumeToken()
277           Вызывает attributeAction?.Invoke("nodiscard")
279         Иначе
279           Если token.IsIdentifier("UE_NO_UNIQUE_ADDRESS")
281             Вызывает tokenReader.ConsumeToken()
282             Вызывает attributeAction?.Invoke("no_unique_address")
284           Иначе
284             Если token.IsIdentifier("AUTORTFM_DISABLE") || token.IsIdentifier("AUTORTFM_ENABLE") || token.IsIdentifier("AUTORTFM_INFER") || token.IsIdentifier("AUTORTFM_OPEN") || token.IsIdentifier("AUTORTFM_OPEN_NO_VALIDATION")
286               Вызывает tokenReader.ConsumeToken()
288             Иначе
288               Если token.IsSymbol("[[")
290                 Вызывает tokenReader.ConsumeToken()
292                 Объявляет — StringBuilder identifierBuilder = StringBuilderCache.Small.Borrow();
293                 Защищённый блок — try
295                   Если tokenReader.TryOptional("using")
297                     Вызывает tokenReader .RequireCppIdentifier(UhtCppIdentifierOptions.None, x => x.Join(identifierBuilder, "::")) .Require(':')
301                   Если identifierBuilder.Length > 0
303                     Вызывает identifierBuilder.Append("::")
305                   Объявляет — int identifierBuilderLength = identifierBuilder.Length;
308                   Цикл — for (; ; )
310                     Записывает в token значение tokenReader.GetToken()
311                     Если token.IsIdentifier()
313                       Вызывает tokenReader.RequireCppIdentifier(ref token, UhtCppIdentifierOptions.None, x => x.Join(identifierBuilder, "::"))
315                       Если tokenReader.TryOptional('(')
317                         Объявляет — int nestingCount = 1;
318                         Цикл с условием — while (nestingCount > 0)
320                           Если tokenReader.IsEOF
322                             Выбрасывает исключение — throw new UhtTokenException(tokenReader, tokenReader.GetToken(), ")");
324                           Иначе
324                             Если tokenReader.TryOptional(')')
326                               Операция — nestingCount--
328                             Иначе
328                               Если tokenReader.TryOptional('(')
330                                 Операция — nestingCount++
332                           Вызывает tokenReader.ConsumeToken()
336                       Вызывает attributeAction?.Invoke(identifierBuilder.ToString())
337                       Записывает в identifierBuilder.Length значение identifierBuilderLength
339                     Иначе
339                       Если token.IsSymbol(',')
342                       Иначе
342                         Если token.IsSymbol(']')
345                           Вызывает tokenReader.Require(']')
346                           Выходит из ближайшего цикла или switch — break;
349                         Иначе
350                           Выбрасывает исключение — throw new UhtTokenException(tokenReader, token, "]], ',', or identifier");
354                 finally
356                   Вызывает StringBuilderCache.Small.Return(identifierBuilder)
359               Иначе
359                 Если enableAlignAs && token.IsIdentifier("alignas")
361                   Вызывает tokenReader.ConsumeToken()
362                   Вызывает tokenReader .Require('(', "alignment specifier") .RequireConstInt("alignment specifier") .Require(')', "alignment specifier")
368                 Иначе
369                   Выходит из ближайшего цикла или switch — break;
372 Возвращает tokenReader
```

<a id="sym-18054"></a>

## Require

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReaderGeneralExtensions.cs, строка 383 · method

```
Require(this IUhtTokenReader tokenReader, string text, object? exceptionContext = null)
```

AST · строки 383–395

```
385 Объявляет — ref UhtToken token = ref tokenReader.PeekToken();
386 Если token.IsIdentifier(text) || token.IsSymbol(text)
388   Вызывает tokenReader.ConsumeToken()
391 Иначе
392   Выбрасывает исключение — throw new UhtTokenException(tokenReader, token, text, exceptionContext);
394 Возвращает tokenReader
```

<a id="sym-18055"></a>

## Require

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReaderGeneralExtensions.cs, строка 405 · method

```
Require(this IUhtTokenReader tokenReader, string text, UhtTokenDelegate tokenDelegate)
```

AST · строки 405–408

```
407 Возвращает tokenReader.Require(text, null, tokenDelegate)
```

<a id="sym-18056"></a>

## Require

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReaderGeneralExtensions.cs, строка 419 · method

```
Require(this IUhtTokenReader tokenReader, string text, object? exceptionContext, UhtTokenDelegate tokenDelegate)
```

AST · строки 419–433

```
421 Объявляет — ref UhtToken token = ref tokenReader.PeekToken();
422 Если token.IsIdentifier(text) || token.IsSymbol(text)
424   Объявляет — UhtToken currentToken = token;
425   Вызывает tokenReader.ConsumeToken()
426   Вызывает tokenDelegate(ref currentToken)
429 Иначе
430   Выбрасывает исключение — throw new UhtTokenException(tokenReader, token, text, exceptionContext);
432 Возвращает tokenReader
```

<a id="sym-18057"></a>

## Require

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReaderGeneralExtensions.cs, строка 443 · method

```
Require(this IUhtTokenReader tokenReader, char text, object? exceptionContext = null)
```

AST · строки 443–455

```
445 Объявляет — ref UhtToken token = ref tokenReader.PeekToken();
446 Если token.IsSymbol(text)
448   Вызывает tokenReader.ConsumeToken()
451 Иначе
452   Выбрасывает исключение — throw new UhtTokenException(tokenReader, token, text, exceptionContext);
454 Возвращает tokenReader
```

<a id="sym-18058"></a>

## Require

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReaderGeneralExtensions.cs, строка 465 · method

```
Require(this IUhtTokenReader tokenReader, char text, UhtTokenDelegate tokenDelegate)
```

AST · строки 465–468

```
467 Возвращает tokenReader.Require(text, null, tokenDelegate)
```

<a id="sym-18059"></a>

## Require

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReaderGeneralExtensions.cs, строка 479 · method

```
Require(this IUhtTokenReader tokenReader, char text, object? exceptionContext, UhtTokenDelegate tokenDelegate)
```

AST · строки 479–493

```
481 Объявляет — ref UhtToken token = ref tokenReader.PeekToken();
482 Если token.IsSymbol(text)
484   Объявляет — UhtToken currentToken = token;
485   Вызывает tokenReader.ConsumeToken()
486   Вызывает tokenDelegate(ref currentToken)
489 Иначе
490   Выбрасывает исключение — throw new UhtTokenException(tokenReader, token, text, exceptionContext);
492 Возвращает tokenReader
```

<a id="sym-18060"></a>

## HasAnyFlags

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReaderIdentifierExtensions.cs, строка 41 · method

```
HasAnyFlags(this UhtCppIdentifierOptions inFlags, UhtCppIdentifierOptions testFlags)
```

AST · строки 41–44

```
43 Возвращает (inFlags & testFlags) != 0
```

<a id="sym-18061"></a>

## HasAllFlags

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReaderIdentifierExtensions.cs, строка 52 · method

```
HasAllFlags(this UhtCppIdentifierOptions inFlags, UhtCppIdentifierOptions testFlags)
```

AST · строки 52–55

```
54 Возвращает (inFlags & testFlags) == testFlags
```

<a id="sym-18062"></a>

## HasExactFlags

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReaderIdentifierExtensions.cs, строка 64 · method

```
HasExactFlags(this UhtCppIdentifierOptions inFlags, UhtCppIdentifierOptions testFlags, UhtCppIdentifierOptions matchFlags)
```

AST · строки 64–67

```
66 Возвращает (inFlags & testFlags) == matchFlags
```

<a id="sym-18063"></a>

## TryOptionalIdentifier

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReaderIdentifierExtensions.cs, строка 80 · method

```
TryOptionalIdentifier(this IUhtTokenReader tokenReader)
```

AST · строки 80–89

```
82 Объявляет — ref UhtToken token = ref tokenReader.PeekToken();
83 Если token.IsIdentifier()
85   Вызывает tokenReader.ConsumeToken()
86   Возвращает true
88 Возвращает false
```

<a id="sym-18064"></a>

## TryOptionalIdentifier

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReaderIdentifierExtensions.cs, строка 97 · method

```
TryOptionalIdentifier(this IUhtTokenReader tokenReader, out UhtToken identifier)
```

AST · строки 97–108

```
99 Объявляет — ref UhtToken token = ref tokenReader.PeekToken();
100 Если token.IsIdentifier()
102   Записывает в identifier значение token
103   Вызывает tokenReader.ConsumeToken()
104   Возвращает true
106 Записывает в identifier значение new UhtToken()
107 Возвращает false
```

<a id="sym-18065"></a>

## OptionalIdentifier

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReaderIdentifierExtensions.cs, строка 116 · method

```
OptionalIdentifier(this IUhtTokenReader tokenReader, UhtTokenDelegate tokenDelegate)
```

AST · строки 116–126

```
118 Объявляет — ref UhtToken token = ref tokenReader.PeekToken();
119 Если token.IsIdentifier()
121   Объявляет — UhtToken tokenCopy = token;
122   Вызывает tokenReader.ConsumeToken()
123   Вызывает tokenDelegate(ref tokenCopy)
125 Возвращает tokenReader
```

<a id="sym-18066"></a>

## OptionalNamespace

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReaderIdentifierExtensions.cs, строка 134 · method

```
OptionalNamespace(this IUhtTokenReader tokenReader, string namespaceText)
```

AST · строки 134–141

```
136 Если tokenReader.TryOptional(namespaceText)
138   Вызывает tokenReader.Require("::")
140 Возвращает tokenReader
```

<a id="sym-18067"></a>

## RequireIdentifier

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReaderIdentifierExtensions.cs, строка 150 · method

```
RequireIdentifier(this IUhtTokenReader tokenReader, object? exceptionContext = null)
```

AST · строки 150–159

```
152 Объявляет — ref UhtToken token = ref tokenReader.PeekToken();
153 Если token.IsIdentifier()
155   Вызывает tokenReader.ConsumeToken()
156   Возвращает tokenReader
158 Выбрасывает исключение — throw new UhtTokenException(tokenReader, token, "an identifier", exceptionContext);
```

<a id="sym-18068"></a>

## RequireIdentifier

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReaderIdentifierExtensions.cs, строка 167 · method

```
RequireIdentifier(this IUhtTokenReader tokenReader, UhtTokenDelegate tokenDelegate)
```

AST · строки 167–170

```
169 Возвращает tokenReader.RequireIdentifier(null, tokenDelegate)
```

<a id="sym-18069"></a>

## RequireIdentifier

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReaderIdentifierExtensions.cs, строка 180 · method

```
RequireIdentifier(this IUhtTokenReader tokenReader, object? exceptionContext, UhtTokenDelegate tokenDelegate)
```

AST · строки 180–191

```
182 Объявляет — ref UhtToken token = ref tokenReader.PeekToken();
183 Если token.IsIdentifier()
185   Объявляет — UhtToken currentToken = token;
186   Вызывает tokenReader.ConsumeToken()
187   Вызывает tokenDelegate(ref currentToken)
188   Возвращает tokenReader
190 Выбрасывает исключение — throw new UhtTokenException(tokenReader, token, "an identifier", exceptionContext);
```

<a id="sym-18070"></a>

## GetIdentifier

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReaderIdentifierExtensions.cs, строка 200 · method

```
GetIdentifier(this IUhtTokenReader tokenReader, object? exceptionContext = null)
```

AST · строки 200–210

```
202 Объявляет — ref UhtToken token = ref tokenReader.PeekToken();
203 Если token.IsIdentifier()
205   Объявляет — UhtToken currentToken = token;
206   Вызывает tokenReader.ConsumeToken()
207   Возвращает currentToken
209 Выбрасывает исключение — throw new UhtTokenException(tokenReader, token, exceptionContext ?? "an identifier");
```

<a id="sym-18071"></a>

## RequireCppIdentifier

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReaderIdentifierExtensions.cs, строка 219 · method

```
RequireCppIdentifier(this IUhtTokenReader tokenReader, UhtCppIdentifierOptions options, UhtTokenListDelegate tokenListDelegate)
```

AST · строки 219–225

```
221 Объявляет — UhtTokenList tokenList = tokenReader.GetCppIdentifier(options);
222 Вызывает tokenListDelegate(tokenList)
223 Вызывает UhtTokenListCache.Return(tokenList)
224 Возвращает tokenReader
```

<a id="sym-18072"></a>

## RequireCppIdentifier

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReaderIdentifierExtensions.cs, строка 235 · method

```
RequireCppIdentifier(this IUhtTokenReader tokenReader, ref UhtToken initialIdentifier, UhtCppIdentifierOptions options, UhtTokenListDelegate tokenListDelegate)
```

AST · строки 235–241

```
237 Объявляет — UhtTokenList tokenList = tokenReader.GetCppIdentifier(ref initialIdentifier, options);
238 Вызывает tokenListDelegate(tokenList)
239 Вызывает UhtTokenListCache.Return(tokenList)
240 Возвращает tokenReader
```

<a id="sym-18073"></a>

## GetCppIdentifier

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReaderIdentifierExtensions.cs, строка 249 · method

```
GetCppIdentifier(this IUhtTokenReader tokenReader, UhtCppIdentifierOptions options = UhtCppIdentifierOptions.None)
```

AST · строки 249–254

```
251 Вызывает tokenReader.Optional("::")
252 Объявляет — UhtToken token = tokenReader.GetIdentifier();
253 Возвращает tokenReader.GetCppIdentifier(ref token, options)
```

<a id="sym-18074"></a>

## GetCppIdentifier

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReaderIdentifierExtensions.cs, строка 263 · method

```
GetCppIdentifier(this IUhtTokenReader tokenReader, ref UhtToken initialIdentifier, UhtCppIdentifierOptions options = UhtCppIdentifierOptions.None)
```

AST · строки 263–316

```
265 Объявляет — UhtTokenList listHead = UhtTokenListCache.Borrow(initialIdentifier);
266 Объявляет — UhtTokenList listTail = listHead;
268 Если options.HasAnyFlags(UhtCppIdentifierOptions.AllowTemplates)
270   Цикл с условием — while (true)
272     Если tokenReader.TryPeekOptional('<')
274       Записывает в listTail.Next значение UhtTokenListCache.Borrow(tokenReader.GetToken())
275       Записывает в listTail значение listTail.Next
276       Объявляет — int nestedScopes = 1;
277       Цикл с условием — while (nestedScopes > 0)
279         Объявляет — UhtToken token = tokenReader.GetToken();
280         Если token.TokenType.IsEndType()
282           Выбрасывает исключение — throw new UhtTokenException(tokenReader, token, new List<string> { "<", ">" }, "template");
284         Записывает в listTail.Next значение UhtTokenListCache.Borrow(token)
285         Записывает в listTail значение listTail.Next
286         Если token.IsSymbol('<')
288           Операция — ++nestedScopes
290         Иначе
290           Если token.IsSymbol('>')
292             Операция — --nestedScopes
297     Если !tokenReader.TryPeekOptional("::")
299       Выходит из ближайшего цикла или switch — break;
301     Записывает в listTail.Next значение UhtTokenListCache.Borrow(tokenReader.GetToken())
302     Записывает в listTail значение listTail.Next
303     Записывает в listTail.Next значение UhtTokenListCache.Borrow(tokenReader.GetIdentifier())
304     Записывает в listTail значение listTail.Next
307 Иначе
307   Если tokenReader.PeekToken().IsSymbol("::")
309     Вызывает tokenReader.While("::", () => { listTail.Next = UhtTokenListCache.Borrow(tokenReader.GetIdentifier()); listTail = listTail.Next; })
315 Возвращает listHead
```

<a id="sym-18075"></a>

## UhtParseMergedSignToken

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReaderIntegerExtensions.cs, строка 14 · method

```
UhtParseMergedSignToken(ref UhtToken token)
```

Явное объявление · строки 14–14

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-18076"></a>

## TryOptionalConstInt

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReaderIntegerExtensions.cs, строка 27 · method

```
TryOptionalConstInt(this IUhtTokenReader tokenReader, out int value)
```

AST · строки 27–37

```
29 Объявляет — ref UhtToken token = ref tokenReader.PeekToken();
30 Если token.GetConstInt(out value)
32   Вызывает tokenReader.ConsumeToken()
33   Возвращает true
35 Записывает в value значение 0
36 Возвращает false
```

<a id="sym-18077"></a>

## OptionalConstInt

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReaderIntegerExtensions.cs, строка 44 · method

```
OptionalConstInt(this IUhtTokenReader tokenReader)
```

AST · строки 44–48

```
46 Вызывает tokenReader.TryOptionalConstInt(out int _)
47 Возвращает tokenReader
```

<a id="sym-18078"></a>

## RequireConstInt

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReaderIntegerExtensions.cs, строка 56 · method

```
RequireConstInt(this IUhtTokenReader tokenReader, object? exceptionContext = null)
```

AST · строки 56–63

```
58 Если !tokenReader.TryOptionalConstInt(out int _)
60   Выбрасывает исключение — throw new UhtTokenException(tokenReader, tokenReader.PeekToken(), "constant integer", exceptionContext);
62 Возвращает tokenReader
```

<a id="sym-18079"></a>

## GetConstInt

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReaderIntegerExtensions.cs, строка 71 · method

```
GetConstInt(this IUhtTokenReader tokenReader, object? exceptionContext = null)
```

AST · строки 71–78

```
73 Если !tokenReader.TryOptionalConstInt(out int value)
75   Выбрасывает исключение — throw new UhtTokenException(tokenReader, tokenReader.PeekToken(), "constant integer", exceptionContext);
77 Возвращает value
```

<a id="sym-18080"></a>

## TryOptionalConstLong

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReaderIntegerExtensions.cs, строка 86 · method

```
TryOptionalConstLong(this IUhtTokenReader tokenReader, out long value)
```

AST · строки 86–96

```
88 Объявляет — ref UhtToken token = ref tokenReader.PeekToken();
89 Если token.GetConstLong(out value)
91   Вызывает tokenReader.ConsumeToken()
92   Возвращает true
94 Записывает в value значение 0
95 Возвращает false
```

<a id="sym-18081"></a>

## OptionalConstLong

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReaderIntegerExtensions.cs, строка 103 · method

```
OptionalConstLong(this IUhtTokenReader tokenReader)
```

AST · строки 103–112

```
105 Объявляет — ref UhtToken token = ref tokenReader.PeekToken();
107 Если token.GetConstLong(out long _)
109   Вызывает tokenReader.ConsumeToken()
111 Возвращает tokenReader
```

<a id="sym-18082"></a>

## RequireConstLong

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReaderIntegerExtensions.cs, строка 120 · method

```
RequireConstLong(this IUhtTokenReader tokenReader, object? exceptionContext = null)
```

AST · строки 120–127

```
122 Если !tokenReader.TryOptionalConstLong(out long _)
124   Выбрасывает исключение — throw new UhtTokenException(tokenReader, tokenReader.PeekToken(), "constant long integer", exceptionContext);
126 Возвращает tokenReader
```

<a id="sym-18083"></a>

## GetConstLong

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReaderIntegerExtensions.cs, строка 135 · method

```
GetConstLong(this IUhtTokenReader tokenReader, object? exceptionContext = null)
```

AST · строки 135–142

```
137 Если !tokenReader.TryOptionalConstLong(out long value)
139   Выбрасывает исключение — throw new UhtTokenException(tokenReader, tokenReader.PeekToken(), "constant long integer", exceptionContext);
141 Возвращает value
```

<a id="sym-18084"></a>

## TryOptionalLeadingSignConstNumeric

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReaderIntegerExtensions.cs, строка 150 · method

```
TryOptionalLeadingSignConstNumeric(this IUhtTokenReader tokenReader, UhtParseMergedSignToken tokenDelegate)
```

AST · строки 150–174

```
152 Объявляет — using UhtTokenSaveState savedState = new(tokenReader);
154 Объявляет — char sign = ' ';
155 Объявляет — UhtToken token = tokenReader.PeekToken();
156 Если token.IsSymbol() && token.Value.Length == 1 && UhtFCString.IsSign(token.Value.Span[0])
158   Записывает в sign значение token.Value.Span[0]
159   Вызывает tokenReader.ConsumeToken()
160   Записывает в token значение tokenReader.PeekToken()
161   Если UhtFCString.IsSign(token.Value.Span[0])
163     Возвращает false
165   Записывает в token.Value значение new StringView($"{sign}{token.Value}")
167 Если tokenDelegate(ref token)
169   Вызывает tokenReader.ConsumeToken()
170   Вызывает savedState.AbandonState()
171   Возвращает true
173 Возвращает false
```

<a id="sym-18085"></a>

## TryOptionalConstIntExpression

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReaderIntegerExtensions.cs, строка 182 · method

```
TryOptionalConstIntExpression(this IUhtTokenReader tokenReader, out int value)
```

AST · строки 182–191

```
184 Объявляет — int localValue = 0;
185 Объявляет — bool results = tokenReader.TryOptionalLeadingSignConstNumeric((ref UhtToken token) => { return token.IsConstInt() && token.GetConstInt(out localValue); });
189 Записывает в value значение localValue
190 Возвращает results
```

<a id="sym-18086"></a>

## GetConstIntExpression

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReaderIntegerExtensions.cs, строка 198 · method

```
GetConstIntExpression(this IUhtTokenReader tokenReader)
```

AST · строки 198–206

```
200 Объявляет — int localValue = 0;
201 Объявляет — bool results = tokenReader.TryOptionalLeadingSignConstNumeric((ref UhtToken token) => { return token.IsConstInt() && token.GetConstInt(out localValue); });
205 Возвращает localValue
```

<a id="sym-18087"></a>

## TryOptionalConstLongExpression

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReaderIntegerExtensions.cs, строка 214 · method

```
TryOptionalConstLongExpression(this IUhtTokenReader tokenReader, out long value)
```

AST · строки 214–223

```
216 Объявляет — long localValue = 0;
217 Объявляет — bool results = tokenReader.TryOptionalLeadingSignConstNumeric((ref UhtToken token) => { return token.IsConstInt() && token.GetConstLong(out localValue); });
221 Записывает в value значение localValue
222 Возвращает results
```

<a id="sym-18088"></a>

## GetConstLongExpression

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReaderIntegerExtensions.cs, строка 230 · method

```
GetConstLongExpression(this IUhtTokenReader tokenReader)
```

AST · строки 230–238

```
232 Объявляет — int localValue = 0;
233 Объявляет — bool results = tokenReader.TryOptionalLeadingSignConstNumeric((ref UhtToken token) => { return token.IsConstInt() && token.GetConstInt(out localValue); });
237 Возвращает localValue
```

<a id="sym-18089"></a>

## SkipOne

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReaderSkipExtensions.cs, строка 19 · method

```
SkipOne(this IUhtTokenReader tokenReader)
```

AST · строки 19–24

```
21 Вызывает tokenReader.PeekToken()
22 Вызывает tokenReader.ConsumeToken()
23 Возвращает tokenReader
```

<a id="sym-18090"></a>

## SkipBrackets

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReaderSkipExtensions.cs, строка 36 · method

```
SkipBrackets(this IUhtTokenReader tokenReader, char initiator, char terminator, int initialNesting, object? exceptionContext = null)
```

AST · строки 36–62

```
38 Объявляет — int nesting = initialNesting;
39 Если nesting == 0
41   Вызывает tokenReader.Require(initiator, exceptionContext)
42   Операция — ++nesting
45 Тело цикла — do
47   Объявляет — UhtToken skipToken = tokenReader.GetToken();
48   Если skipToken.TokenType.IsEndType()
50     Выбрасывает исключение — throw new UhtTokenException(tokenReader, skipToken, terminator, exceptionContext);
52   Иначе
52     Если skipToken.IsSymbol(initiator)
54       Операция — ++nesting
56     Иначе
56       Если skipToken.IsSymbol(terminator)
58         Операция — --nesting
45 Условие продолжения — nesting != 0
61 Возвращает tokenReader
```

<a id="sym-18091"></a>

## SkipBrackets

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReaderSkipExtensions.cs, строка 75 · method

```
SkipBrackets(this IUhtTokenReader tokenReader, char initiator, char terminator, int initialNesting, Action<UhtToken> callback, object? exceptionContext = null)
```

AST · строки 75–111

```
77 Объявляет — int nesting = initialNesting;
78 Если nesting == 0
80   Объявляет — ref UhtToken token = ref tokenReader.PeekToken();
81   Если token.IsSymbol(initiator)
83     Вызывает callback(token)
84     Вызывает tokenReader.ConsumeToken()
87   Иначе
88     Выбрасывает исключение — throw new UhtTokenException(tokenReader, token, initiator, exceptionContext);
90   Операция — ++nesting
93 Тело цикла — do
95   Объявляет — UhtToken skipToken = tokenReader.GetToken();
96   Если skipToken.TokenType.IsEndType()
98     Выбрасывает исключение — throw new UhtTokenException(tokenReader, skipToken, terminator, exceptionContext);
100   Иначе
100     Если skipToken.IsSymbol(initiator)
102       Операция — ++nesting
104     Иначе
104       Если skipToken.IsSymbol(terminator)
106         Операция — --nesting
108   Вызывает callback(skipToken)
93 Условие продолжения — nesting != 0
110 Возвращает tokenReader
```

<a id="sym-18092"></a>

## SkipUntil

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReaderSkipExtensions.cs, строка 120 · method

```
SkipUntil(this IUhtTokenReader tokenReader, char terminator, object? exceptionContext = null)
```

AST · строки 120–136

```
122 Цикл с условием — while (true)
124   Объявляет — ref UhtToken skipToken = ref tokenReader.PeekToken();
125   Если skipToken.TokenType.IsEndType()
127     Выбрасывает исключение — throw new UhtTokenException(tokenReader, skipToken, terminator, exceptionContext);
129   Иначе
129     Если skipToken.IsSymbol(terminator)
131       Выходит из ближайшего цикла или switch — break;
133   Вызывает tokenReader.ConsumeToken()
135 Возвращает tokenReader
```

<a id="sym-18093"></a>

## TryOptionalConstString

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReaderStringExtensions.cs, строка 20 · method

```
TryOptionalConstString(this IUhtTokenReader tokenReader, out StringView value)
```

AST · строки 20–31

```
22 Объявляет — ref UhtToken token = ref tokenReader.PeekToken();
23 Если token.IsConstString()
25   Записывает в value значение token.GetTokenString()
26   Вызывает tokenReader.ConsumeToken()
27   Возвращает true
29 Записывает в value значение ""
30 Возвращает false
```

<a id="sym-18094"></a>

## OptionalConstString

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReaderStringExtensions.cs, строка 38 · method

```
OptionalConstString(this IUhtTokenReader tokenReader)
```

AST · строки 38–46

```
40 Объявляет — ref UhtToken token = ref tokenReader.PeekToken();
41 Если token.IsConstString()
43   Вызывает tokenReader.ConsumeToken()
45 Возвращает tokenReader
```

<a id="sym-18095"></a>

## RequireConstString

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReaderStringExtensions.cs, строка 54 · method

```
RequireConstString(this IUhtTokenReader tokenReader, object? exceptionContext)
```

AST · строки 54–63

```
56 Объявляет — ref UhtToken token = ref tokenReader.PeekToken();
57 Если token.IsConstString()
59   Вызывает tokenReader.ConsumeToken()
60   Возвращает tokenReader
62 Выбрасывает исключение — throw new UhtTokenException(tokenReader, token, "constant string", exceptionContext);
```

<a id="sym-18096"></a>

## GetConstString

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReaderStringExtensions.cs, строка 71 · method

```
GetConstString(this IUhtTokenReader tokenReader, object? exceptionContext = null)
```

AST · строки 71–81

```
73 Объявляет — ref UhtToken token = ref tokenReader.PeekToken();
74 Если token.IsConstString()
76   Объявляет — StringView output = token.GetTokenString();
77   Вызывает tokenReader.ConsumeToken()
78   Возвращает output
80 Выбрасывает исключение — throw new UhtTokenException(tokenReader, token, "constant string", exceptionContext);
```

<a id="sym-18097"></a>

## GetConstQuotedString

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReaderStringExtensions.cs, строка 90 · method

```
GetConstQuotedString(this IUhtTokenReader tokenReader, object? exceptionContext = null)
```

AST · строки 90–100

```
92 Объявляет — ref UhtToken token = ref tokenReader.PeekToken();
93 Если token.TokenType == UhtTokenType.StringConst
95   Объявляет — StringView output = token.Value;
96   Вызывает tokenReader.ConsumeToken()
97   Возвращает output
99 Выбрасывает исключение — throw new UhtTokenException(tokenReader, token, "constant quoted string", exceptionContext);
```

<a id="sym-18098"></a>

## GetWrappedConstString

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReaderStringExtensions.cs, строка 108 · method

```
GetWrappedConstString(this IUhtTokenReader tokenReader, object? exceptionContext = null)
```

AST · строки 108–123

```
110 Объявляет — ref UhtToken token = ref tokenReader.PeekToken();
111 Если token.IsIdentifier("TEXT")
113   Вызывает tokenReader.ConsumeToken()
114   Вызывает tokenReader.Require('(')
115   Объявляет — StringView output = tokenReader.GetConstString(exceptionContext);
116   Вызывает tokenReader.Require(')')
117   Возвращает output
120 Иначе
121   Возвращает tokenReader.GetConstString(exceptionContext)
```

<a id="sym-18099"></a>

## GetTypedConstString

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReaderStringExtensions.cs, строка 132 · method

```
GetTypedConstString(this IUhtTokenReader tokenReader, string typeName, object? exceptionContext = null)
```

AST · строки 132–149

```
134 Объявляет — StringView output = new();
135 Если tokenReader.TryOptional(typeName)
137   Вызывает tokenReader.Require('(')
138   Если !tokenReader.PeekToken().IsSymbol(')')
140     Записывает в output значение tokenReader.GetWrappedConstString(exceptionContext)
142   Вызывает tokenReader.Require(')')
145 Иначе
146   Записывает в output значение tokenReader.GetWrappedConstString(exceptionContext)
148 Возвращает output
```

<a id="sym-18100"></a>

## TryOptionalAPIMacro

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReaderUtilityExtensions.cs, строка 44 · method

```
TryOptionalAPIMacro(this IUhtTokenReader tokenReader, out UhtToken apiMacroToken)
```

AST · строки 44–55

```
46 Объявляет — ref UhtToken token = ref tokenReader.PeekToken();
47 Если token.IsIdentifier() && token.Value.Span.EndsWith("_API", StringComparison.Ordinal)
49   Записывает в apiMacroToken значение token
50   Вызывает tokenReader.ConsumeToken()
51   Возвращает true
53 Записывает в apiMacroToken значение new UhtToken()
54 Возвращает false
```

<a id="sym-18101"></a>

## CheckForUEMacro

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReaderUtilityExtensions.cs, строка 64 · method

```
CheckForUEMacro(IUhtMessageSite messageSite, ref UhtToken token, bool generateError)
```

AST · строки 64–87

```
66 Объявляет — ReadOnlySpan<char> span = token.Value.Span;
67 Если span[0] == 'G' || span[0] == 'R' || span[0] == 'U'
69   Если s_skipDeclarationWarningStrings.Contains(token.Value)
71     Если generateError
73       Вызывает messageSite.LogWarning($"The identifier \'{token.Value}\' was detected in a block being skipped. Was this intentional?")
75     Возвращает true
77   Если s_skipTypeWarningStrings.Contains(token.Value)
79     Если generateError
81       Вызывает messageSite.LogDeprecation($"The identifier \'{token.Value}\' was detected in a block being skipped and is now being flagged. This will be a warning in a future version of Unreal.")
83     Возвращает true
86 Возвращает false
```

<a id="sym-18102"></a>

## SkipDeclaration

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReaderUtilityExtensions.cs, строка 95 · method

```
SkipDeclaration(this UhtParsingScope topScope, UhtToken token)
```

AST · строки 95–192

```
97 Объявляет — IUhtTokenReader tokenReader = topScope.TokenReader;
100 Объявляет — using UhtTokenDisableComments disableComments = new(tokenReader);
106 Объявляет — bool mightBeMacro = false;
107 Объявляет — bool mightBeClassOrStruct = false;
108 Если token.IsIdentifier()
110   Записывает в mightBeMacro значение true
111   Если token.IsValue("class") || token.IsValue("struct")
113     Записывает в mightBeClassOrStruct значение true
117 Объявляет — bool peekedToken = false;
118 Цикл с условием — while (!token.TokenType.IsEndType())
120   Если peekedToken
124     Вызывает CheckForUEMacro(tokenReader, ref token, true)
131     Если token.IsSymbol('}')
133       Выходит из ближайшего цикла или switch — break;
135     Вызывает tokenReader.ConsumeToken()
138   Если token.IsIdentifier()
140     Если token.IsValue("PURE_VIRTUAL")
142       Вызывает tokenReader.SkipBrackets('(', ')', 0, (x) => { CheckForUEMacro(tokenReader, ref x, true); })
143       Выходит из ближайшего цикла или switch — break;
145     Иначе
145       Если mightBeMacro && (!IsProbablyAMacro(token.Value) || token.IsValue("DECLARE_FUNCTION"))
147         Записывает в mightBeMacro значение false
150   Иначе
150     Если token.IsSymbol()
152       Если token.IsValue(';')
154         Выходит из ближайшего цикла или switch — break;
156       Иначе
156         Если token.IsValue('(')
158           Записывает в mightBeClassOrStruct значение false
159           Вызывает tokenReader.SkipBrackets('(', ')', 1, (x) => { CheckForUEMacro(tokenReader, ref x, true); })
161           Если mightBeMacro && !tokenReader.TryPeekOptional('{')
163             Выходит из ближайшего цикла или switch — break;
166         Иначе
166           Если token.IsValue('{')
168             Вызывает tokenReader.SkipBrackets('{', '}', 1, (x) => { CheckForUEMacro(tokenReader, ref x, true); })
169             Если mightBeClassOrStruct
171               Если tokenReader.TryOptionalIdentifier()
173                 Вызывает tokenReader.Require(';')
176             Выходит из ближайшего цикла или switch — break;
178       Записывает в mightBeMacro значение false
181     Иначе
182       Записывает в mightBeMacro значение false
184   Записывает в peekedToken значение true
185   Записывает в token значение tokenReader.PeekToken()
189 Цикл с условием — while (tokenReader.TryOptional(';'))
```

<a id="sym-18103"></a>

## IsProbablyAMacro

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReaderUtilityExtensions.cs, строка 194 · method

```
IsProbablyAMacro(StringView identifier)
```

AST · строки 194–227

```
196 Объявляет — ReadOnlySpan<char> span = identifier.Span;
197 Если span.Length == 0
199   Возвращает false
203 Объявляет — char firstChar = span[0];
204 Если firstChar != '_' && (firstChar < 'A' || firstChar > 'Z')
206   Возвращает false
210 Если span.StartsWith("DECLARE_MULTICAST_DELEGATE", StringComparison.Ordinal) || span.StartsWith("DECLARE_DELEGATE", StringComparison.Ordinal) || span.StartsWith("DECLARE_EVENT", StringComparison.Ordinal)
214   Возвращает true
218 Перебор — foreach (char ch in span[1..])
220   Если ch != '_' && (ch < 'A' || ch > 'Z') && (ch < '0' || ch > '9')
222     Возвращает false
226 Возвращает true
```

<a id="sym-18104"></a>

## UhtTokenReplayReader

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReplayReader.cs, строка 41 · method

```
UhtTokenReplayReader(IUhtMessageSite messageSite, ReadOnlyMemory<char> data, ReadOnlyMemory<UhtToken> tokens, UhtTokenType endTokenType)
```

Границы Ctags · строки 41–48

```
43 Записывает в _messageSite значение messageSite
44 Записывает в _tokens значение tokens
45 Записывает в _data значение data
46 Записывает в _endTokenType значение endTokenType
47 Записывает в _currentToken значение new UhtToken(endTokenType)
```

<a id="sym-18105"></a>

## UhtTokenReplayReader

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReplayReader.cs, строка 53 · method

```
UhtTokenReplayReader()
```

Границы Ctags · строки 53–58

```
55 Записывает в _messageSite значение new UhtEmptyMessageSite()
56 Записывает в _tokens значение Array.Empty<UhtToken>().AsMemory()
57 Записывает в _data значение Array.Empty<char>().AsMemory()
```

<a id="sym-18106"></a>

## Reset

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReplayReader.cs, строка 68 · method

```
Reset(IUhtMessageSite messageSite, ReadOnlyMemory<char> data, ReadOnlyMemory<UhtToken> tokens, UhtTokenType endTokenType)
```

AST · строки 68–79

```
70 Записывает в _messageSite значение messageSite
71 Записывает в _tokens значение tokens
72 Записывает в _data значение data
73 Записывает в _currentTokenIndex значение -1
74 Записывает в _hasToken значение false
75 Записывает в _currentToken значение new UhtToken(endTokenType)
76 Записывает в _savedStateCount значение 0
77 Записывает в _endTokenType значение endTokenType
78 Возвращает this
```

<a id="sym-18107"></a>

## ClearComments

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReplayReader.cs, строка 138 · method

```
ClearComments()
```

AST · строки 138–141

```
140 Выбрасывает исключение — throw new NotImplementedException();
```

<a id="sym-18108"></a>

## ConsumeToken

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReplayReader.cs, строка 144 · method

```
ConsumeToken()
```

AST · строки 144–147

```
146 Записывает в _hasToken значение false
```

<a id="sym-18109"></a>

## DisableComments

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReplayReader.cs, строка 150 · method

```
DisableComments()
```

AST · строки 150–153

```
152 Выбрасывает исключение — throw new NotImplementedException();
```

<a id="sym-18110"></a>

## EnableComments

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReplayReader.cs, строка 156 · method

```
EnableComments()
```

AST · строки 156–159

```
158 Выбрасывает исключение — throw new NotImplementedException();
```

<a id="sym-18111"></a>

## CommitPendingComments

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReplayReader.cs, строка 162 · method

```
CommitPendingComments()
```

AST · строки 162–165

```
164 Выбрасывает исключение — throw new NotImplementedException();
```

<a id="sym-18112"></a>

## GetLine

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReplayReader.cs, строка 168 · method

```
GetLine()
```

AST · строки 168–171

```
170 Выбрасывает исключение — throw new NotImplementedException();
```

<a id="sym-18113"></a>

## GetRawString

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReplayReader.cs, строка 174 · method

```
GetRawString(char terminator, UhtRawStringOptions options)
```

AST · строки 174–177

```
176 Выбрасывает исключение — throw new NotImplementedException();
```

<a id="sym-18114"></a>

## GetStringView

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReplayReader.cs, строка 180 · method

```
GetStringView(int startPos, int count)
```

AST · строки 180–183

```
182 Возвращает new StringView(_data, startPos, count)
```

<a id="sym-18115"></a>

## GetToken

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReplayReader.cs, строка 186 · method

```
GetToken()
```

AST · строки 186–191

```
188 Объявляет — UhtToken token = PeekToken();
189 Вызывает ConsumeToken()
190 Возвращает token
```

<a id="sym-18116"></a>

## GetReplayTokenIndex

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReplayReader.cs, строка 194 · method

```
GetReplayTokenIndex()
```

AST · строки 194–197

```
196 Возвращает _hasToken ? _currentTokenIndex : _currentTokenIndex + 1
```

<a id="sym-18117"></a>

## IsFirstTokenInLine

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReplayReader.cs, строка 200 · method

```
IsFirstTokenInLine(ref UhtToken token)
```

AST · строки 200–203

```
202 Выбрасывает исключение — throw new NotImplementedException();
```

<a id="sym-18118"></a>

## PeekToken

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReplayReader.cs, строка 206 · method

```
PeekToken()
```

AST · строки 206–213

```
208 Если !_hasToken
210   Вызывает GetTokenInternal()
212 Возвращает ref _currentToken
```

<a id="sym-18119"></a>

## SkipWhitespaceAndComments

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReplayReader.cs, строка 216 · method

```
SkipWhitespaceAndComments()
```

AST · строки 216–219

```
218 Выбрасывает исключение — throw new NotImplementedException();
```

<a id="sym-18120"></a>

## SaveState

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReplayReader.cs, строка 222 · method

```
SaveState()
```

AST · строки 222–230

```
224 Если _savedStateCount == MaxSavedStates
226   Выбрасывает исключение — throw new UhtIceException("Token reader saved states full");
228 Записывает в _savedStates[_savedStateCount] значение new SavedState { TokenIndex = _currentTokenIndex, HasToken = _hasToken }
229 Операция — ++_savedStateCount
```

<a id="sym-18121"></a>

## RestoreState

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReplayReader.cs, строка 233 · method

```
RestoreState()
```

AST · строки 233–247

```
235 Если _savedStateCount == 0
237   Выбрасывает исключение — throw new UhtIceException("Attempt to restore a state when none have been saved");
240 Операция — --_savedStateCount
241 Записывает в _currentTokenIndex значение _savedStates[_savedStateCount].TokenIndex
242 Записывает в _hasToken значение _savedStates[_savedStateCount].HasToken
243 Если _hasToken
245   Записывает в _currentToken значение _tokens.Span[_currentTokenIndex]
```

<a id="sym-18122"></a>

## AbandonState

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReplayReader.cs, строка 250 · method

```
AbandonState()
```

AST · строки 250–258

```
252 Если _savedStateCount == 0
254   Выбрасывает исключение — throw new UhtIceException("Attempt to abandon a state when none have been saved");
257 Операция — --_savedStateCount
```

<a id="sym-18123"></a>

## EnableRecording

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReplayReader.cs, строка 261 · method

```
EnableRecording()
```

AST · строки 261–264

```
263 Выбрасывает исключение — throw new NotImplementedException();
```

<a id="sym-18124"></a>

## DisableRecording

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReplayReader.cs, строка 267 · method

```
DisableRecording()
```

AST · строки 267–270

```
269 Выбрасывает исключение — throw new NotImplementedException();
```

<a id="sym-18125"></a>

## RecordToken

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReplayReader.cs, строка 273 · method

```
RecordToken(ref UhtToken token)
```

AST · строки 273–276

```
275 Выбрасывает исключение — throw new NotImplementedException();
```

<a id="sym-18126"></a>

## GetTokenInternal

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReplayReader.cs, строка 304 · method

```
GetTokenInternal()
```

AST · строки 304–326

```
306 Если _currentTokenIndex < _tokens.Length
308   Операция — ++_currentTokenIndex
310 Если _currentTokenIndex < _tokens.Length
312   Записывает в _currentToken значение _tokens.Span[_currentTokenIndex]
314 Иначе
314   Если _tokens.Length == 0
316     Записывает в _currentToken значение new UhtToken()
319   Иначе
320     Объявляет — UhtToken lastToken = _tokens.Span[_tokens.Length - 1];
321     Объявляет — int endPos = lastToken.InputEndPos;
322     Записывает в _currentToken значение new UhtToken(_endTokenType, endPos, lastToken.InputLine, endPos, lastToken.InputLine, new StringView(_data[endPos..endPos]))
324 Записывает в _hasToken значение true
325 Возвращает ref _currentToken
```

<a id="sym-18127"></a>

## UhtTokenReplayReaderBorrower

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReplayReader.cs, строка 351 · method

```
UhtTokenReplayReaderBorrower(IUhtMessageSite messageSite, ReadOnlyMemory<char> data, ReadOnlyMemory<UhtToken> tokens, UhtTokenType endTokenType)
```

Границы Ctags · строки 351–356

```
353 Объявляет — Stack<UhtTokenReplayReader> stack = s_tlsStack.Value!;
354 Записывает в _reader значение stack.Count > 0 ? _reader = stack.Pop() : new()
355 Вызывает _reader.Reset(messageSite, data, tokens, endTokenType)
```

<a id="sym-18128"></a>

## Dispose

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReplayReader.cs, строка 359 · method

```
Dispose()
```

AST · строки 359–362

```
361 Вызывает s_tlsStack.Value!.Push(_reader)
```

<a id="sym-18129"></a>

## UhtAnsiStrProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtAnsiStrProperty.cs, строка 43 · method

```
UhtAnsiStrProperty(UhtPropertySettings propertySettings)
```

Границы Ctags · строки 43–48

```
46 Обновляет PropertyCaps операцией |= с UhtPropertyCaps.PassCppArgsByRef
```

<a id="sym-18130"></a>

## UhtAnsiStrProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtAnsiStrProperty.cs, строка 55 · method

```
UhtAnsiStrProperty(UhtInputCacheReader reader, UhtType outer)
```

Границы Ctags · строки 55–57

```
56 Пустое тело функции.
```

<a id="sym-18131"></a>

## Write

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtAnsiStrProperty.cs, строка 63 · method

```
Write(UhtInputCacheWriter writer)
```

AST · строки 63–66

```
65 Вызывает base.Write(writer)
```

<a id="sym-18132"></a>

## AppendNullConstructorArg

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtAnsiStrProperty.cs, строка 69 · method

```
AppendNullConstructorArg(StringBuilder builder, bool isInitializer)
```

AST · строки 69–73

```
71 Вызывает builder.Append("TEXT(\"\")")
72 Возвращает builder
```

<a id="sym-18133"></a>

## SanitizeDefaultValue

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtAnsiStrProperty.cs, строка 76 · method

```
SanitizeDefaultValue(IUhtTokenReader defaultValueReader, StringBuilder innerDefaultValue)
```

AST · строки 76–81

```
78 Объявляет — StringView value = defaultValueReader.GetTypedConstString("FAnsiString");
79 Вызывает innerDefaultValue.Append(value)
80 Возвращает true
```

<a id="sym-18134"></a>

## IsSameType

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtAnsiStrProperty.cs, строка 84 · method

```
IsSameType(UhtProperty other)
```

AST · строки 84–87

```
86 Возвращает other is UhtAnsiStrProperty
```

<a id="sym-18135"></a>

## ValidateFunctionArgument

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtAnsiStrProperty.cs, строка 90 · method

```
ValidateFunctionArgument(UhtFunction function, UhtValidationOptions options)
```

AST · строки 90–104

```
92 Вызывает base.ValidateFunctionArgument(function, options)
94 Если function.FunctionFlags.HasAnyFlags(EFunctionFlags.Net)
96   Если !function.FunctionFlags.HasAnyFlags(EFunctionFlags.NetRequest)
98     Если RefQualifier != UhtPropertyRefQualifier.ConstRef && !IsStaticArray
100       Вызывает this.LogError("Replicated FAnsiString parameters must be passed by const reference")
```

<a id="sym-18136"></a>

## AnsiStrProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtAnsiStrProperty.cs, строка 109 · method

```
AnsiStrProperty(UhtPropertyResolveArgs args)
```

AST · строки 109–140

```
111 Объявляет — UhtPropertySettings propertySettings = args.PropertySettings;
112 Объявляет — IUhtTokenReader tokenReader = args.TokenReader;
114 Если !args.SkipExpectedType()
116   Возвращает null
118 Объявляет — UhtAnsiStrProperty property = new(propertySettings);
119 Если property.PropertyCategory != UhtPropertyCategory.Member
121   Если tokenReader.TryOptional('&')
123     Если property.PropertyFlags.HasAnyFlags(EPropertyFlags.ConstParm)
125       Обновляет property.PropertyFlags операцией &= с ~EPropertyFlags.ConstParm
128       Записывает в property.RefQualifier значение UhtPropertyRefQualifier.ConstRef
131     Иначе
132       Обновляет property.PropertyFlags операцией |= с EPropertyFlags.OutParm
135       Записывает в property.RefQualifier значение UhtPropertyRefQualifier.NonConstRef
139 Возвращает property
```

<a id="sym-18137"></a>

## UhtArrayProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtArrayProperty.cs, строка 46 · method

```
UhtArrayProperty(UhtPropertySettings propertySettings, UhtProperty value)
```

Границы Ctags · строки 46–66

```
49 Обновляет PropertyFlags операцией |= с ValueProperty.PropertyFlags & (EPropertyFlags.UObjectWrapper | EPropertyFlags.TObjectPtr)
51 Если ValueProperty.MetaData.ContainsKey(UhtNames.NativeConst)
53   Вызывает MetaData.Add(UhtNames.NativeConstTemplateArg, "")
54   Вызывает ValueProperty.MetaData.Remove(UhtNames.NativeConst)
57 Обновляет PropertyCaps операцией |= с UhtPropertyCaps.PassCppArgsByRef | UhtPropertyCaps.SupportsRigVM | UhtPropertyCaps.IsRigVMArray | UhtPropertyCaps.SupportsVerse
58 Обновляет PropertyCaps операцией &= с ~(UhtPropertyCaps.CanBeContainerValue | UhtPropertyCaps.CanBeContainerKey)
59 Вызывает UpdateCaps()
61 Записывает в ValueProperty.SourceName значение SourceName
62 Записывает в ValueProperty.EngineName значение EngineName
63 Записывает в ValueProperty.PropertyFlags значение (ValueProperty.PropertyFlags & EPropertyFlags.PropagateKeepInInner) | (PropertyFlags & EPropertyFlags.PropagateToArrayInner)
64 Записывает в ValueProperty.Outer значение this
65 Вызывает ValueProperty.MetaData.Clear()
```

<a id="sym-18138"></a>

## UhtArrayProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtArrayProperty.cs, строка 73 · method

```
UhtArrayProperty(UhtInputCacheReader reader, UhtType outer)
```

Границы Ctags · строки 73–75

```
74 Пустое тело функции.
```

<a id="sym-18139"></a>

## Write

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtArrayProperty.cs, строка 81 · method

```
Write(UhtInputCacheWriter writer)
```

AST · строки 81–84

```
83 Вызывает base.Write(writer)
```

<a id="sym-18140"></a>

## ResolveSelf

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtArrayProperty.cs, строка 87 · method

```
ResolveSelf(UhtResolvePhase phase)
```

AST · строки 87–102

```
89 Объявляет — bool results = base.ResolveSelf(phase);
90 Выбор ветви — switch (phase)
91   Операция — { case UhtResolvePhase.Final: PropertyFlags |= ResolveAndReturnNewFlags(ValueProperty, phase); MetaData.Add(ValueProperty.MetaData); ValueProperty.PropertyFlags = PropertyFlags & EPropertyFlags.PropagateToArrayInner; ValueProperty.MetaData.Clear(); PropagateFlagsFromInnerAndHandlePersistentInstanceMetadata(this, MetaData, ValueProperty); UpdateCaps(); break; }
101 Возвращает results
```

<a id="sym-18141"></a>

## UpdateCaps

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtArrayProperty.cs, строка 104 · method

```
UpdateCaps()
```

AST · строки 104–112

```
106 Обновляет PropertyCaps операцией &= с ~(UhtPropertyCaps.IsParameterSupportedByBlueprint | UhtPropertyCaps.IsMemberSupportedByBlueprint | UhtPropertyCaps.CanExposeOnSpawn)
107 Обновляет PropertyCaps операцией |= с ValueProperty.PropertyCaps & UhtPropertyCaps.CanExposeOnSpawn
108 Если ValueProperty.PropertyCaps.HasAnyFlags(UhtPropertyCaps.IsParameterSupportedByBlueprint)
110   Обновляет PropertyCaps операцией |= с UhtPropertyCaps.IsParameterSupportedByBlueprint | UhtPropertyCaps.IsMemberSupportedByBlueprint
```

<a id="sym-18142"></a>

## EnumerateReferencedTypes

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtArrayProperty.cs, строка 115 · method

```
EnumerateReferencedTypes()
```

AST · строки 115–121

```
117 Перебор — foreach (UhtType type in ValueProperty.EnumerateReferencedTypes())
119   Передаёт управление итератору — yield return type;
```

<a id="sym-18143"></a>

## AppendText

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtArrayProperty.cs, строка 124 · method

```
AppendText(StringBuilder builder, UhtPropertyTextType textType, bool isTemplateArgument)
```

AST · строки 124–145

```
126 Выбор ветви — switch (textType)
127   Операция — { case UhtPropertyTextType.SparseShort: builder.Append("TArray"); break; case UhtPropertyTextType.FunctionThunkParameterArgType: builder.AppendFunctionThunkParameterArrayType(ValueProperty, true); break; case UhtPropertyTextType.VerseMangledType: builder.Append("[]").AppendPropertyText(ValueProperty, textType, true); break; default: builder.Append("TArray<").AppendPropertyText(ValueProperty, textType, true).Append('>'); break; }
144 Возвращает builder
```

<a id="sym-18144"></a>

## EnumerateChildProperties

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtArrayProperty.cs, строка 148 · method

```
EnumerateChildProperties(UhtCppIdentifier identifier, UhtChildPropertyOrder order)
```

AST · строки 148–151

```
150 Передаёт управление итератору — yield return new(ValueProperty, identifier.AppendSuffix("_Inner"));
```

<a id="sym-18145"></a>

## AppendParamsDefExtra

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtArrayProperty.cs, строка 154 · method

```
AppendParamsDefExtra(StringBuilder builder, IUhtPropertyMemberContext context, UhtCppIdentifier identifier)
```

AST · строки 154–157

```
156 Возвращает builder.Append(Allocator == UhtPropertyAllocator.MemoryImage ? "EArrayPropertyFlags::UsesMemoryImageAllocator" : "EArrayPropertyFlags::None").Append(", ")
```

<a id="sym-18146"></a>

## AppendConstInitDefExtra

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtArrayProperty.cs, строка 160 · method

```
AppendConstInitDefExtra(StringBuilder builder, IUhtPropertyMemberContext context, UhtCppIdentifier identifier)
```

AST · строки 160–165

```
162 Вызывает builder.Append(Allocator == UhtPropertyAllocator.MemoryImage ? "EArrayPropertyFlags::UsesMemoryImageAllocator" : "EArrayPropertyFlags::None").Append(", ")
163 Вызывает base.AppendConstInitDefExtra(builder, context, identifier)
164 Возвращает builder
```

<a id="sym-18147"></a>

## AppendObjectHashes

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtArrayProperty.cs, строка 168 · method

```
AppendObjectHashes(StringBuilder builder, int startingLength, IUhtPropertyMemberContext context)
```

AST · строки 168–171

```
170 Вызывает ValueProperty.AppendObjectHashes(builder, startingLength, context)
```

<a id="sym-18148"></a>

## AppendNullConstructorArg

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtArrayProperty.cs, строка 174 · method

```
AppendNullConstructorArg(StringBuilder builder, bool isInitializer)
```

AST · строки 174–178

```
176 Вызывает builder.AppendPropertyText(this, UhtPropertyTextType.Construction).Append("()")
177 Возвращает builder
```

<a id="sym-18149"></a>

## SanitizeDefaultValue

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtArrayProperty.cs, строка 181 · method

```
SanitizeDefaultValue(IUhtTokenReader defaultValueReader, StringBuilder innerDefaultValue)
```

AST · строки 181–184

```
183 Возвращает false
```

<a id="sym-18150"></a>

## ValidateFunctionArgument

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtArrayProperty.cs, строка 187 · method

```
ValidateFunctionArgument(UhtFunction function, UhtValidationOptions options)
```

AST · строки 187–201

```
189 Вызывает base.ValidateFunctionArgument(function, options)
191 Если function.FunctionFlags.HasAnyFlags(EFunctionFlags.Net)
193   Если !function.FunctionFlags.HasAnyFlags(EFunctionFlags.NetRequest)
195     Если RefQualifier != UhtPropertyRefQualifier.ConstRef && !IsStaticArray
197       Вызывает this.LogError("Replicated TArray parameters must be passed by const reference")
```

<a id="sym-18151"></a>

## Validate

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtArrayProperty.cs, строка 204 · method

```
Validate(UhtStruct outerStruct, UhtProperty outermostProperty, UhtValidationOptions options)
```

AST · строки 204–223

```
206 Вызывает base.Validate(outerStruct, outermostProperty, options)
208 Если Allocator != UhtPropertyAllocator.Default
210   Если PropertyFlags.HasAnyFlags(EPropertyFlags.Net)
212     Вызывает this.LogError("Replicated arrays with MemoryImageAllocators are not yet supported")
216 Если ValueProperty is UhtStructProperty structProperty
218   Если structProperty.ScriptStruct == outerStruct
220     Вызывает this.LogError($"'Struct' recursion via arrays is unsupported for properties.")
```

<a id="sym-18152"></a>

## IsSameType

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtArrayProperty.cs, строка 226 · method

```
IsSameType(UhtProperty other)
```

AST · строки 226–233

```
228 Если other is UhtArrayProperty otherArray
230   Возвращает ValueProperty.IsSameType(otherArray.ValueProperty)
232 Возвращает false
```

<a id="sym-18153"></a>

## ArrayProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtArrayProperty.cs, строка 238 · method

```
ArrayProperty(UhtPropertyResolveArgs args)
```

AST · строки 238–285

```
240 Объявляет — UhtPropertySettings propertySettings = args.PropertySettings;
241 Объявляет — IUhtTokenReader tokenReader = args.TokenReader;
243 Объявляет — using UhtMessageContext tokenContext = new("TArray");
244 Если !args.SkipExpectedType()
246   Возвращает null
248 Вызывает tokenReader.Require('<')
251 Объявляет — UhtProperty? value = args.ParseTemplateParam(propertySettings.SourceName);
252 Если value == null
254   Возвращает null
257 Если !value.PropertyCaps.HasAnyFlags(UhtPropertyCaps.CanBeContainerValue)
259   Вызывает tokenReader.LogError($"The type \'{value.GetUserFacingDecl()}\' can not be used as a value in a TArray")
262 Если tokenReader.TryOptional(',')
265   Объявляет — UhtToken allocatorToken = tokenReader.GetIdentifier();
266   Если allocatorToken.IsIdentifier("FMemoryImageAllocator")
268     Записывает в propertySettings.Allocator значение UhtPropertyAllocator.MemoryImage
270   Иначе
270     Если allocatorToken.IsIdentifier("TMemoryImageAllocator")
272       Вызывает tokenReader.RequireList('<', '>', "TMemoryImageAllocator template arguments")
273       Записывает в propertySettings.Allocator значение UhtPropertyAllocator.MemoryImage
276     Иначе
277       Выбрасывает исключение — throw new UhtException(tokenReader, $"Found '{allocatorToken.Value}' - explicit allocators are not supported in TArray properties.");
280 Вызывает tokenReader.Require('>')
284 Возвращает new UhtArrayProperty(propertySettings, value)
```

<a id="sym-18154"></a>

## UhtBoolProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtBoolProperty.cs, строка 147 · method

```
UhtBoolProperty(UhtPropertySettings propertySettings, UhtBoolType boolType)
```

Границы Ctags · строки 147–156

```
149 Обновляет PropertyCaps операцией |= с UhtPropertyCaps.RequiresNullConstructorArg | UhtPropertyCaps.IsParameterSupportedByBlueprint | UhtPropertyCaps.IsMemberSupportedByBlueprint | UhtPropertyCaps.SupportsRigVM | UhtPropertyCaps.SupportsVerse
151 Если boolType == UhtBoolType.Native || boolType == UhtBoolType.UInt8
153   Обновляет PropertyCaps операцией |= с UhtPropertyCaps.CanExposeOnSpawn
155 Записывает в BoolType значение boolType
```

<a id="sym-18155"></a>

## UhtBoolProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtBoolProperty.cs, строка 163 · method

```
UhtBoolProperty(UhtInputCacheReader reader, UhtType outer)
```

Границы Ctags · строки 163–166

```
165 Записывает в BoolType значение (UhtBoolType)reader.ReadUInt8()
```

<a id="sym-18156"></a>

## Write

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtBoolProperty.cs, строка 172 · method

```
Write(UhtInputCacheWriter writer)
```

AST · строки 172–176

```
174 Вызывает base.Write(writer)
175 Вызывает writer.WriteUInt8((byte)BoolType)
```

<a id="sym-18157"></a>

## AppendText

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtBoolProperty.cs, строка 179 · method

```
AppendText(StringBuilder builder, UhtPropertyTextType textType, bool isTemplateArgument = false)
```

AST · строки 179–211

```
181 Выбор ветви — switch (textType)
182   Операция — { case UhtPropertyTextType.Generic: case UhtPropertyTextType.Construction: case UhtPropertyTextType.FunctionThunkParameterArrayType: case UhtPropertyTextType.FunctionThunkRetVal: case UhtPropertyTextType.RigVMType: case UhtPropertyTextType.ExportMember: case UhtPropertyTextType.GenericFunctionArgOrRetVal: builder.Append(CppTypeText); break; default: case UhtPropertyTextType.Sparse: case UhtPropertyTextType.SparseShort: case UhtPropertyTextType.GenericFunctionArgOrRetValImpl: case UhtPropertyTextType.ClassFunctionArgOrRetVal: case UhtPropertyTextType.EventFunctionArgOrRetVal: case UhtPropertyTextType.InterfaceFunctionArgOrRetVal: case UhtPropertyTextType.EventParameterMember: case UhtPropertyTextType.EventParameterFunctionMember: case UhtPropertyTextType.GetterSetterArg: builder.Append("bool"); break; case UhtPropertyTextType.VerseMangledType: builder.Append("logic"); break; }
210 Возвращает builder
```

<a id="sym-18158"></a>

## AppendCommonDecl

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtBoolProperty.cs, строка 214 · method

```
AppendCommonDecl(StringBuilder builder, IUhtPropertyMemberContext context, UhtCppIdentifier identifier, int tabs)
```

AST · строки 214–217

```
216 Возвращает AppendSetBit(builder, context, identifier, tabs)
```

<a id="sym-18159"></a>

## AppendParamsDefExtra

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtBoolProperty.cs, строка 220 · method

```
AppendParamsDefExtra(StringBuilder builder, IUhtPropertyMemberContext context, UhtCppIdentifier identifier)
```

AST · строки 220–233

```
222 Вызывает builder.Append("sizeof(").Append(CppTypeText).Append("), ")
224 Если Outer == context.OuterStruct
226   Вызывает builder.Append($"sizeof({context.OuterIdentifier}), &{identifier.MakeStatics()}_SetBit, ")
229 Иначе
230   Вызывает builder.Append("0, nullptr, ")
232 Возвращает builder
```

<a id="sym-18160"></a>

## AppendConstInitDefImpl

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtBoolProperty.cs, строка 236 · method

```
AppendConstInitDefImpl(StringBuilder builder, IUhtPropertyMemberContext context, UhtCppIdentifier identifier, Action<StringBuilder>? outerFunc, string? offset, int tabs)
```

AST · строки 236–243

```
238 Если !String.IsNullOrEmpty(offset) && IsBitfield
240   Выбрасывает исключение — throw new ArgumentException("Cannot create bool property initialization for a bitfield at a specified offset");
242 Возвращает base.AppendConstInitDefImpl(builder, context, identifier, outerFunc, IsBitfield ? "0" : offset, tabs)
```

<a id="sym-18161"></a>

## AppendConstInitDefExtra

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtBoolProperty.cs, строка 246 · method

```
AppendConstInitDefExtra(StringBuilder builder, IUhtPropertyMemberContext context, UhtCppIdentifier identifier)
```

AST · строки 246–259

```
248 Вызывает builder.Append("(int32)sizeof(").Append(CppTypeText).Append("), ")
249 Вызывает builder.Append(IsNativeBool ? "true, " : "false, ")
250 Если Outer == context.OuterStruct
252   Вызывает builder.Append($"&{identifier.MakeStatics()}_SetBit, ")
255 Иначе
256   Вызывает builder.Append("nullptr, ")
258 Возвращает builder
```

<a id="sym-18162"></a>

## AppendFullDecl

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtBoolProperty.cs, строка 262 · method

```
AppendFullDecl(StringBuilder builder, UhtPropertyTextType textType, bool skipParameterName = false)
```

AST · строки 262–288

```
264 Вызывает AppendText(builder, textType)
267 Если textType.IsParameter() && PropertyFlags.HasAnyFlags(EPropertyFlags.OutParm)
269   Вызывает builder.Append('&')
272 Вызывает builder.Append(' ')
274 Если !skipParameterName
276   Вызывает builder.Append(SourceName)
279 Если ArrayDimensions != null
281   Вызывает builder.Append('[').Append(ArrayDimensions).Append(']')
283 Иначе
283   Если textType == UhtPropertyTextType.ExportMember && !IsNativeBool
285     Вызывает builder.Append(":1")
287 Возвращает builder
```

<a id="sym-18163"></a>

## AppendNullConstructorArg

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtBoolProperty.cs, строка 291 · method

```
AppendNullConstructorArg(StringBuilder builder, bool isInitializer)
```

AST · строки 291–295

```
293 Вызывает builder.Append("false")
294 Возвращает builder
```

<a id="sym-18164"></a>

## AppendTypedVerseArgumentUnmarshal

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtBoolProperty.cs, строка 298 · method

```
AppendTypedVerseArgumentUnmarshal(StringBuilder builder)
```

AST · строки 298–301

```
300 Возвращает builder.Append($"V_MARSHAL_PARAM_BOOL({SourceName})")
```

<a id="sym-18165"></a>

## SanitizeDefaultValue

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtBoolProperty.cs, строка 304 · method

```
SanitizeDefaultValue(IUhtTokenReader defaultValueReader, StringBuilder innerDefaultValue)
```

AST · строки 304–313

```
306 Объявляет — UhtToken identifier = defaultValueReader.GetIdentifier();
307 Если identifier.IsValue("true") || identifier.IsValue("false")
309   Вызывает innerDefaultValue.Append(identifier.Value.ToString())
310   Возвращает true
312 Возвращает false
```

<a id="sym-18166"></a>

## IsSameType

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtBoolProperty.cs, строка 316 · method

```
IsSameType(UhtProperty other)
```

AST · строки 316–320

```
319 Возвращает other is UhtBoolProperty
```

<a id="sym-18167"></a>

## AppendSetBit

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtBoolProperty.cs, строка 322 · method

```
AppendSetBit(StringBuilder builder, IUhtPropertyMemberContext context, UhtCppIdentifier identifier, int tabs)
```

AST · строки 322–332

```
324 Если Outer == context.OuterStruct
326   Вызывает builder.AppendTabs(tabs).Append($"static void {identifier}_SetBit(void* Obj)\r\n")
327   Вызывает builder.AppendTabs(tabs).Append("{\r\n")
328   Вызывает builder.AppendTabs(tabs + 1).Append($"(({context.OuterIdentifier}*)Obj)->{SourceName} = 1;\r\n")
329   Вызывает builder.AppendTabs(tabs).Append("}\r\n")
331 Возвращает builder
```

<a id="sym-18168"></a>

## BoolProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtBoolProperty.cs, строка 338 · method

```
BoolProperty(UhtPropertyResolveArgs args)
```

AST · строки 338–346

```
340 Если args.PropertySettings.IsBitfield
342   Вызывает args.TokenReader.LogError("bool bitfields are not supported.")
343   Возвращает null
345 Возвращает new UhtBoolProperty(args.PropertySettings, UhtBoolType.Native)
```

<a id="sym-18169"></a>

## UhtByteProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtByteProperty.cs, строка 94 · method

```
UhtByteProperty(UhtPropertySettings propertySettings, UhtByteCppForm cppForm = UhtByteCppForm.UnsignedInt8, UhtEnum? enumObj = null)
```

Границы Ctags · строки 94–109

```
96 Записывает в CppForm значение cppForm
97 Записывает в Enum значение enumObj
98 Обновляет PropertyCaps операцией |= с UhtPropertyCaps.CanExposeOnSpawn | UhtPropertyCaps.IsParameterSupportedByBlueprint | UhtPropertyCaps.IsMemberSupportedByBlueprint | UhtPropertyCaps.SupportsRigVM
100 Если cppForm == UhtByteCppForm.Utf8Char
102   Обновляет PropertyCaps операцией |= с UhtPropertyCaps.SupportsVerse
104 Если Enum != null
106   Обновляет PropertyCaps операцией |= с UhtPropertyCaps.IsRigVMEnum
107   Обновляет PropertyCaps операцией |= с UhtPropertyCaps.IsRigVMEnumAsByte
```

<a id="sym-18170"></a>

## UhtByteProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtByteProperty.cs, строка 116 · method

```
UhtByteProperty(UhtInputCacheReader reader, UhtType outer)
```

Границы Ctags · строки 116–120

```
118 Записывает в Enum значение reader.ReadType() as UhtEnum
119 Записывает в CppForm значение (UhtByteCppForm)reader.ReadUInt8()
```

<a id="sym-18171"></a>

## Write

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtByteProperty.cs, строка 126 · method

```
Write(UhtInputCacheWriter writer)
```

AST · строки 126–131

```
128 Вызывает base.Write(writer)
129 Вызывает writer.WriteType(Enum)
130 Вызывает writer.WriteUInt8((byte)CppForm)
```

<a id="sym-18172"></a>

## EnumerateReferencedTypes

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtByteProperty.cs, строка 134 · method

```
EnumerateReferencedTypes()
```

AST · строки 134–140

```
136 Если Enum != null
138   Передаёт управление итератору — yield return Enum;
```

<a id="sym-18173"></a>

## CollectReferencesInternal

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtByteProperty.cs, строка 143 · method

```
CollectReferencesInternal(IUhtReferenceCollector collector, bool addForwardDeclarations, bool isTemplateProperty)
```

AST · строки 143–147

```
145 Вызывает base.CollectReferencesInternal(collector, addForwardDeclarations, isTemplateProperty)
146 Вызывает collector.AddObjectReference(Enum, UhtSingletonType.Registered)
```

<a id="sym-18174"></a>

## AppendText

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtByteProperty.cs, строка 150 · method

```
AppendText(StringBuilder builder, UhtPropertyTextType textType, bool isTemplateArgument)
```

AST · строки 150–174

```
152 Если Enum != null
154   Возвращает UhtEnumProperty.AppendEnumText(builder, this, Enum, textType, isTemplateArgument)
157 Иначе
158   Выбор ветви — switch (textType)
159     Операция — { case UhtPropertyTextType.VerseMangledType: if (CppForm == UhtByteCppForm.Utf8Char) { return builder.Append("char"); } else { return base.AppendText(builder, textType, isTemplateArgument); } default: return base.AppendText(builder, textType, isTemplateArgument); }
```

<a id="sym-18175"></a>

## AppendParamsDefExtra

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtByteProperty.cs, строка 177 · method

```
AppendParamsDefExtra(StringBuilder builder, IUhtPropertyMemberContext context, UhtCppIdentifier identifier)
```

AST · строки 177–180

```
179 Возвращает AppendParamsDefRef(builder, context, Enum, UhtSingletonType.Registered, true)
```

<a id="sym-18176"></a>

## AppendConstInitDefExtra

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtByteProperty.cs, строка 183 · method

```
AppendConstInitDefExtra(StringBuilder builder, IUhtPropertyMemberContext context, UhtCppIdentifier identifier)
```

AST · строки 183–186

```
185 Возвращает builder.Append($"{ConstInitSingletonRef(context, Enum, true)}, ")
```

<a id="sym-18177"></a>

## AppendObjectHashes

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtByteProperty.cs, строка 189 · method

```
AppendObjectHashes(StringBuilder builder, int startingLength, IUhtPropertyMemberContext context)
```

AST · строки 189–192

```
191 Вызывает builder.AppendObjectHash(startingLength, this, context, Enum)
```

<a id="sym-18178"></a>

## AppendFunctionThunkParameterArg

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtByteProperty.cs, строка 195 · method

```
AppendFunctionThunkParameterArg(StringBuilder builder)
```

AST · строки 195–205

```
197 Если Enum != null
199   Возвращает UhtEnumProperty.AppendEnumFunctionThunkParameterArg(builder, this, Enum)
202 Иначе
203   Возвращает base.AppendFunctionThunkParameterArg(builder)
```

<a id="sym-18179"></a>

## SanitizeDefaultValue

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtByteProperty.cs, строка 208 · method

```
SanitizeDefaultValue(IUhtTokenReader defaultValueReader, StringBuilder innerDefaultValue)
```

AST · строки 208–218

```
210 Если Enum != null
212   Возвращает UhtEnumProperty.SanitizeEnumDefaultValue(this, Enum, defaultValueReader, innerDefaultValue)
215 Объявляет — int value = defaultValueReader.GetConstIntExpression();
216 Вызывает innerDefaultValue.Append(value)
217 Возвращает value >= Byte.MinValue && value <= Byte.MaxValue
```

<a id="sym-18180"></a>

## IsSameType

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtByteProperty.cs, строка 221 · method

```
IsSameType(UhtProperty other)
```

AST · строки 221–232

```
223 Если other is UhtByteProperty otherByte
225   Возвращает Enum == otherByte.Enum
227 Иначе
227   Если other is UhtEnumProperty otherEnum
229     Возвращает Enum == otherEnum.Enum
231 Возвращает false
```

<a id="sym-18181"></a>

## ValidateFunctionArgument

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtByteProperty.cs, строка 235 · method

```
ValidateFunctionArgument(UhtFunction function, UhtValidationOptions options)
```

AST · строки 235–246

```
237 Вызывает base.ValidateFunctionArgument(function, options)
239 Если function.FunctionFlags.HasAnyFlags(EFunctionFlags.BlueprintEvent | EFunctionFlags.BlueprintCallable)
241   Если Enum != null && Enum.CppForm == UhtEnumCppForm.EnumClass && Enum.UnderlyingType != UhtEnumUnderlyingType.Uint8
243     Вызывает this.LogError("Invalid enum param for Blueprints - currently only uint8 supported")
```

<a id="sym-18182"></a>

## UInt8Property

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtByteProperty.cs, строка 252 · method

```
UInt8Property(UhtPropertyResolveArgs args)
```

AST · строки 252–262

```
254 Если args.PropertySettings.IsBitfield
256   Возвращает new UhtBoolProperty(args.PropertySettings, UhtBoolType.UInt8)
259 Иначе
260   Возвращает new UhtByteProperty(args.PropertySettings)
```

<a id="sym-18183"></a>

## VerseChar8Property

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtByteProperty.cs, строка 267 · method

```
VerseChar8Property(UhtPropertyResolveArgs args)
```

AST · строки 267–278

```
269 Если args.PropertySettings.IsBitfield
271   Возвращает new UhtBoolProperty(args.PropertySettings, UhtBoolType.UInt8)
274 Иначе
275   Объявляет — UhtByteProperty property = new(args.PropertySettings, UhtByteCppForm.Utf8Char);
276   Возвращает property
```

<a id="sym-18184"></a>

## UhtClassProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtClassProperty.cs, строка 31 · method

```
UhtClassProperty(UhtPropertySettings propertySettings, UhtObjectCppForm cppForm, UhtClass referencedClass, EPropertyFlags extraFlags = EPropertyFlags.None)
```

Границы Ctags · строки 31–38

```
34 Если !cppForm.IsValidForClassProperty()
36   Выбрасывает исключение — throw new UhtIceException($"Improper UhtObjectCppForm.{cppForm} for an UhtClassProperty");
```

<a id="sym-18185"></a>

## UhtClassProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtClassProperty.cs, строка 48 · method

```
UhtClassProperty(UhtNoValidateConstruct _, UhtPropertySettings propertySettings, UhtObjectCppForm cppForm, UhtClass referencedClass, EPropertyFlags extraFlags)
```

Границы Ctags · строки 48–53

```
51 Обновляет PropertyCaps операцией |= с UhtPropertyCaps.CanHaveConfig
52 Обновляет PropertyCaps операцией &= с ~(UhtPropertyCaps.CanBeInstanced)
```

<a id="sym-18186"></a>

## UhtClassProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtClassProperty.cs, строка 60 · method

```
UhtClassProperty(UhtInputCacheReader reader, UhtType outer)
```

Границы Ctags · строки 60–62

```
61 Пустое тело функции.
```

<a id="sym-18187"></a>

## Write

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtClassProperty.cs, строка 68 · method

```
Write(UhtInputCacheWriter writer)
```

AST · строки 68–71

```
70 Вызывает base.Write(writer)
```

<a id="sym-18188"></a>

## CollectReferencesInternal

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtClassProperty.cs, строка 74 · method

```
CollectReferencesInternal(IUhtReferenceCollector collector, bool addForwardDeclarations, bool isTemplateProperty)
```

AST · строки 74–81

```
76 Вызывает base.CollectReferencesInternal(collector, addForwardDeclarations, isTemplateProperty)
77 Если addForwardDeclarations && MetaClass != null
79   Вызывает collector.AddForwardDeclaration(MetaClass)
```

<a id="sym-18189"></a>

## AppendText

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtClassProperty.cs, строка 84 · method

```
AppendText(StringBuilder builder, UhtPropertyTextType textType, bool isTemplateArgument)
```

AST · строки 84–150

```
86 Выбор ветви — switch (textType)
87   Операция — { case UhtPropertyTextType.Generic: case UhtPropertyTextType.Sparse: case UhtPropertyTextType.SparseShort: case UhtPropertyTextType.GenericFunctionArgOrRetVal: case UhtPropertyTextType.GenericFunctionArgOrRetValImpl: case UhtPropertyTextType.ClassFunctionArgOrRetVal: case UhtPropertyTextType.EventFunctionArgOrRetVal: case UhtPropertyTextType.InterfaceFunctionArgOrRetVal: case UhtPropertyTextType.ExportMember: case UhtPropertyTextType.Construction: case UhtPropertyTextType.RigVMType: case UhtPropertyTextType.GetterSetterArg: AppendTemplateType(builder); break; case UhtPropertyTextType.EventParameterMember: case UhtPropertyTextType.EventParameterFunctionMember: if (CppForm != UhtObjectCppForm.NativeClass) { AppendTemplateType(builder); } else { builder.Append("UClass*"); } break; case UhtPropertyTextType.FunctionThunkRetVal: if (PropertyFlags.HasAnyFlags(EPropertyFlags.ConstParm)) { builder.Append("const "); } if (CppForm != UhtObjectCppForm.NativeClass) { AppendTemplateType(builder); } else { builder.Append("UClass*"); } break; case UhtPropertyTextType.FunctionThunkParameterArgType: if ((PropertyFlags.HasAnyFlags(EPropertyFlags.OutParm) && CppForm != UhtObjectCppForm.NativeClass) || isTemplateArgument) { AppendTemplateType(builder); } else { builder.Append(Class.Namespace.FullSourceName).Append(Class.SourceName); } break; case UhtPropertyTextType.FunctionThunkParameterArrayType: AppendTemplateType(builder); break; case UhtPropertyTextType.VerseMangledType: AppendVerseMangledType(builder, ReferencedClass); break; }
149 Возвращает builder
```

<a id="sym-18190"></a>

## AppendParamsDefExtra

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtClassProperty.cs, строка 153 · method

```
AppendParamsDefExtra(StringBuilder builder, IUhtPropertyMemberContext context, UhtCppIdentifier identifier)
```

AST · строки 153–158

```
155 Вызывает AppendParamsDefRef(builder, context, Class, Exporters.CodeGen.UhtSingletonType.Unregistered)
156 Вызывает AppendParamsDefRef(builder, context, MetaClass, Exporters.CodeGen.UhtSingletonType.Unregistered)
157 Возвращает builder
```

<a id="sym-18191"></a>

## AppendConstInitDefExtra

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtClassProperty.cs, строка 161 · method

```
AppendConstInitDefExtra(StringBuilder builder, IUhtPropertyMemberContext context, UhtCppIdentifier identifier)
```

AST · строки 161–164

```
163 Возвращает builder.Append($"{ConstInitSingletonRef(context, Class, true)}, {ConstInitSingletonRef(context, MetaClass, true)}, ")
```

<a id="sym-18192"></a>

## Validate

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtClassProperty.cs, строка 167 · method

```
Validate(UhtStruct outerStruct, UhtProperty outermostProperty, UhtValidationOptions options)
```

AST · строки 167–177

```
169 Вызывает base.Validate(outerStruct, outermostProperty, options)
173 Если !options.HasAnyFlags(UhtValidationOptions.IsKey) && PropertyCategory != UhtPropertyCategory.Member && CppForm == UhtObjectCppForm.TObjectPtrClass
175   Вызывает outerStruct.LogError("UFunctions cannot take a TObjectPtr as a function parameter or return value.")
```

<a id="sym-18193"></a>

## UhtContainerBaseProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtContainerProperty.cs, строка 24 · method

```
UhtContainerBaseProperty(UhtPropertySettings propertySettings, UhtProperty value)
```

Границы Ctags · строки 24–29

```
26 Записывает в ValueProperty значение value
27 Записывает в PropertyCaps значение (PropertyCaps & ~(UhtPropertyCaps.CanBeInstanced | UhtPropertyCaps.CanHaveConfig)) | (ValueProperty.PropertyCaps & (UhtPropertyCaps.CanBeInstanced | UhtPropertyCaps.CanHaveConfig))
```

<a id="sym-18194"></a>

## UhtContainerBaseProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtContainerProperty.cs, строка 36 · method

```
UhtContainerBaseProperty(UhtInputCacheReader reader, UhtType outer)
```

Границы Ctags · строки 36–39

```
38 Записывает в ValueProperty значение (reader.ReadType() as UhtProperty)!
```

<a id="sym-18195"></a>

## Write

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtContainerProperty.cs, строка 45 · method

```
Write(UhtInputCacheWriter writer)
```

AST · строки 45–49

```
47 Вызывает base.Write(writer)
48 Вызывает writer.WriteType(ValueProperty)
```

<a id="sym-18196"></a>

## CollectReferencesInternal

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtContainerProperty.cs, строка 52 · method

```
CollectReferencesInternal(IUhtReferenceCollector collector, bool addForwardDeclarations, bool isTemplateProperty)
```

AST · строки 52–56

```
54 Вызывает base.CollectReferencesInternal(collector, addForwardDeclarations, isTemplateProperty)
55 Вызывает ValueProperty.CollectReferencesInternal(collector, addForwardDeclarations, true)
```

<a id="sym-18197"></a>

## NeedsGCBarrierWhenPassedToFunctionImpl

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtContainerProperty.cs, строка 59 · method

```
NeedsGCBarrierWhenPassedToFunctionImpl(UhtFunction function)
```

AST · строки 59–62

```
61 Возвращает ValueProperty.NeedsGCBarrierWhenPassedToFunction(function)
```

<a id="sym-18198"></a>

## Validate

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtContainerProperty.cs, строка 65 · method

```
Validate(UhtStruct outerStruct, UhtProperty outermostProperty, UhtValidationOptions options)
```

AST · строки 65–69

```
67 Вызывает base.Validate(outerStruct, outermostProperty, options)
68 Вызывает ValueProperty.Validate(outerStruct, outermostProperty, options | UhtValidationOptions.IsValue)
```

<a id="sym-18199"></a>

## PropagateFlagsFromInnerAndHandlePersistentInstanceMetadata

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtContainerProperty.cs, строка 77 · method

```
PropagateFlagsFromInnerAndHandlePersistentInstanceMetadata(UhtProperty container, UhtMetaData? metaData, UhtProperty inner)
```

AST · строки 77–90

```
80 Если inner.PropertyFlags.HasAnyFlags(EPropertyFlags.ContainsInstancedReference | EPropertyFlags.InstancedReference)
82   Обновляет container.PropertyFlags операцией |= с EPropertyFlags.ContainsInstancedReference
83   Обновляет container.PropertyFlags операцией &= с ~(EPropertyFlags.InstancedReference | EPropertyFlags.PersistentInstance)
85   Если metaData != null && inner.PropertyFlags.HasAnyFlags(EPropertyFlags.PersistentInstance)
87     Вызывает inner.MetaData.Add(metaData)
```

<a id="sym-18200"></a>

## ResolveAndReturnNewFlags

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtContainerProperty.cs, строка 98 · method

```
ResolveAndReturnNewFlags(UhtProperty child, UhtResolvePhase phase)
```

AST · строки 98–104

```
100 Объявляет — EPropertyFlags oldFlags = child.PropertyFlags;
101 Вызывает child.Resolve(phase)
102 Объявляет — EPropertyFlags newFlags = child.PropertyFlags;
103 Возвращает newFlags & ~oldFlags
```

<a id="sym-18201"></a>

## ScanForInstancedReferenced

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtContainerProperty.cs, строка 107 · method

```
ScanForInstancedReferenced(bool deepScan)
```

AST · строки 107–110

```
109 Возвращает ValueProperty.ScanForInstancedReferenced(deepScan)
```

<a id="sym-18202"></a>

## IsAllowedInOptionalClass

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtContainerProperty.cs, строка 113 · method

```
IsAllowedInOptionalClass([NotNullWhen(false)] out string? propPath)
```

AST · строки 113–116

```
115 Возвращает ValueProperty.IsAllowedInOptionalClass(out propPath)
```

<a id="sym-18203"></a>

## UhtDelegateProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtDelegateProperty.cs, строка 51 · method

```
UhtDelegateProperty(UhtPropertySettings propertySettings, UhtFunction function)
```

Границы Ctags · строки 51–57

```
53 Записывает в Function значение function
54 Вызывает HeaderFile.AddReferencedHeader(function)
55 Обновляет PropertyCaps операцией |= с UhtPropertyCaps.PassCppArgsByRef | UhtPropertyCaps.IsParameterSupportedByBlueprint | UhtPropertyCaps.IsMemberSupportedByBlueprint
```

<a id="sym-18204"></a>

## UhtDelegateProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtDelegateProperty.cs, строка 64 · method

```
UhtDelegateProperty(UhtInputCacheReader reader, UhtType outer)
```

Границы Ctags · строки 64–67

```
66 Записывает в Function значение (reader.ReadType() as UhtFunction)!
```

<a id="sym-18205"></a>

## Write

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtDelegateProperty.cs, строка 73 · method

```
Write(UhtInputCacheWriter writer)
```

AST · строки 73–77

```
75 Вызывает base.Write(writer)
76 Вызывает writer.WriteType(Function)
```

<a id="sym-18206"></a>

## ResolveSelf

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtDelegateProperty.cs, строка 80 · method

```
ResolveSelf(UhtResolvePhase phase)
```

AST · строки 80–90

```
82 Объявляет — bool results = base.ResolveSelf(phase);
83 Выбор ветви — switch (phase)
84   Операция — { case UhtResolvePhase.Final: PropertyFlags |= EPropertyFlags.InstancedReference & ~DisallowPropertyFlags; break; }
89 Возвращает results
```

<a id="sym-18207"></a>

## ScanForInstancedReferenced

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtDelegateProperty.cs, строка 93 · method

```
ScanForInstancedReferenced(bool deepScan)
```

AST · строки 93–96

```
95 Возвращает true
```

<a id="sym-18208"></a>

## CollectReferencesInternal

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtDelegateProperty.cs, строка 99 · method

```
CollectReferencesInternal(IUhtReferenceCollector collector, bool addForwardDeclarations, bool isTemplateProperty)
```

AST · строки 99–103

```
101 Вызывает base.CollectReferencesInternal(collector, addForwardDeclarations, isTemplateProperty)
102 Вызывает collector.AddObjectReference(Function, UhtSingletonType.Registered)
```

<a id="sym-18209"></a>

## AppendText

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtDelegateProperty.cs, строка 106 · method

```
AppendText(StringBuilder builder, UhtPropertyTextType textType, bool isTemplateArgument)
```

AST · строки 106–121

```
108 Выбор ветви — switch (textType)
109   Операция — { case UhtPropertyTextType.ExportMember: case UhtPropertyTextType.RigVMType: case UhtPropertyTextType.EventParameterFunctionMember: builder.Append(CppTypeText); break; default: builder.Append(Function.SourceName); break; }
120 Возвращает builder
```

<a id="sym-18210"></a>

## AppendParamsDefExtra

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtDelegateProperty.cs, строка 124 · method

```
AppendParamsDefExtra(StringBuilder builder, IUhtPropertyMemberContext context, UhtCppIdentifier identifier)
```

AST · строки 124–127

```
126 Возвращает AppendParamsDefRef(builder, context, Function, UhtSingletonType.Registered)
```

<a id="sym-18211"></a>

## AppendConstInitDefExtra

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtDelegateProperty.cs, строка 130 · method

```
AppendConstInitDefExtra(StringBuilder builder, IUhtPropertyMemberContext context, UhtCppIdentifier identifier)
```

AST · строки 130–133

```
132 Возвращает builder.Append($"{ConstInitSingletonRef(context, Function, true)}, ")
```

<a id="sym-18212"></a>

## AppendFunctionThunkParameterArg

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtDelegateProperty.cs, строка 136 · method

```
AppendFunctionThunkParameterArg(StringBuilder builder)
```

AST · строки 136–139

```
138 Возвращает builder.Append(Function.SourceName).Append('(').AppendFunctionThunkParameterName(this).Append(')')
```

<a id="sym-18213"></a>

## AppendObjectHashes

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtDelegateProperty.cs, строка 142 · method

```
AppendObjectHashes(StringBuilder builder, int startingLength, IUhtPropertyMemberContext context)
```

AST · строки 142–145

```
144 Вызывает builder.AppendObjectHash(startingLength, this, context, Function)
```

<a id="sym-18214"></a>

## AppendNullConstructorArg

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtDelegateProperty.cs, строка 148 · method

```
AppendNullConstructorArg(StringBuilder builder, bool isInitializer)
```

AST · строки 148–152

```
150 Вызывает builder.AppendPropertyText(this, UhtPropertyTextType.Construction).Append("()")
151 Возвращает builder
```

<a id="sym-18215"></a>

## SanitizeDefaultValue

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtDelegateProperty.cs, строка 155 · method

```
SanitizeDefaultValue(IUhtTokenReader defaultValueReader, StringBuilder innerDefaultValue)
```

AST · строки 155–158

```
157 Возвращает false
```

<a id="sym-18216"></a>

## IsSameType

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtDelegateProperty.cs, строка 161 · method

```
IsSameType(UhtProperty other)
```

AST · строки 161–168

```
163 Если other is UhtDelegateProperty otherObject
165   Возвращает Function == otherObject.Function
167 Возвращает false
```

<a id="sym-18217"></a>

## ValidateFunctionArgument

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtDelegateProperty.cs, строка 171 · method

```
ValidateFunctionArgument(UhtFunction function, UhtValidationOptions options)
```

AST · строки 171–189

```
173 Вызывает base.ValidateFunctionArgument(function, options)
175 Если function.FunctionFlags.HasAnyFlags(EFunctionFlags.Net)
177   Если function.FunctionFlags.HasAnyFlags(EFunctionFlags.NetRequest)
179     Если !PropertyFlags.HasAnyFlags(EPropertyFlags.RepSkip)
181       Вызывает this.LogError("Service request functions cannot contain delegate parameters, unless marked NotReplicated")
185   Иначе
186     Вызывает this.LogError("Replicated functions cannot contain delegate parameters (this would be insecure)")
```

<a id="sym-18218"></a>

## UhtDoubleProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtDoubleProperty.cs, строка 36 · method

```
UhtDoubleProperty(UhtPropertySettings propertySettings)
```

Границы Ctags · строки 36–39

```
38 Обновляет PropertyCaps операцией |= с UhtPropertyCaps.IsParameterSupportedByBlueprint | UhtPropertyCaps.IsMemberSupportedByBlueprint | UhtPropertyCaps.SupportsRigVM | UhtPropertyCaps.SupportsVerse
```

<a id="sym-18219"></a>

## UhtDoubleProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtDoubleProperty.cs, строка 46 · method

```
UhtDoubleProperty(UhtInputCacheReader reader, UhtType outer)
```

Границы Ctags · строки 46–48

```
47 Пустое тело функции.
```

<a id="sym-18220"></a>

## Write

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtDoubleProperty.cs, строка 54 · method

```
Write(UhtInputCacheWriter writer)
```

AST · строки 54–57

```
56 Вызывает base.Write(writer)
```

<a id="sym-18221"></a>

## AppendText

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtDoubleProperty.cs, строка 60 · method

```
AppendText(StringBuilder builder, UhtPropertyTextType textType, bool isTemplateArgument = false)
```

AST · строки 60–71

```
62 Выбор ветви — switch (textType)
63   Операция — { case UhtPropertyTextType.VerseMangledType: builder.Append("float"); return builder; default: return base.AppendText(builder, textType, isTemplateArgument); }
```

<a id="sym-18222"></a>

## SanitizeDefaultValue

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtDoubleProperty.cs, строка 74 · method

```
SanitizeDefaultValue(IUhtTokenReader defaultValueReader, StringBuilder innerDefaultValue)
```

AST · строки 74–78

```
76 Вызывает innerDefaultValue.AppendFormat(CultureInfo.InvariantCulture, "{0:F6}", defaultValueReader.GetConstFloatExpression())
77 Возвращает true
```

<a id="sym-18223"></a>

## IsSameType

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtDoubleProperty.cs, строка 81 · method

```
IsSameType(UhtProperty other)
```

AST · строки 81–84

```
83 Возвращает other is UhtDoubleProperty
```

<a id="sym-18224"></a>

## DoubleProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtDoubleProperty.cs, строка 90 · method

```
DoubleProperty(UhtPropertyResolveArgs args)
```

AST · строки 90–93

```
92 Возвращает new UhtDoubleProperty(args.PropertySettings)
```

<a id="sym-18225"></a>

## UhtEnumProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtEnumProperty.cs, строка 66 · method

```
UhtEnumProperty(UhtPropertySettings propertySettings, UhtEnum enumObj)
```

Границы Ctags · строки 66–80

```
68 Обновляет PropertyCaps операцией |= с UhtPropertyCaps.RequiresNullConstructorArg | UhtPropertyCaps.CanExposeOnSpawn | UhtPropertyCaps.IsParameterSupportedByBlueprint | UhtPropertyCaps.IsMemberSupportedByBlueprint | UhtPropertyCaps.SupportsRigVM | UhtPropertyCaps.IsRigVMEnum | UhtPropertyCaps.SupportsVerse
70 Записывает в Enum значение enumObj
71 Вызывает HeaderFile.AddReferencedHeader(enumObj)
72 Если Enum.CppForm == UhtEnumCppForm.EnumClass
74   Записывает в UnderlyingProperty значение CreateUnderlyingProperty()
77 Иначе
78   Записывает в UnderlyingProperty значение null
```

<a id="sym-18226"></a>

## UhtEnumProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtEnumProperty.cs, строка 87 · method

```
UhtEnumProperty(UhtInputCacheReader reader, UhtType outer)
```

Границы Ctags · строки 87–91

```
89 Записывает в Enum значение (reader.ReadType() as UhtEnum)!
90 Записывает в UnderlyingProperty значение reader.ReadType() as UhtNumericProperty
```

<a id="sym-18227"></a>

## Write

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtEnumProperty.cs, строка 97 · method

```
Write(UhtInputCacheWriter writer)
```

AST · строки 97–102

```
99 Вызывает base.Write(writer)
100 Вызывает writer.WriteType(Enum)
101 Вызывает writer.WriteType(UnderlyingProperty)
```

<a id="sym-18228"></a>

## CollectReferencesInternal

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtEnumProperty.cs, строка 105 · method

```
CollectReferencesInternal(IUhtReferenceCollector collector, bool addForwardDeclarations, bool isTemplateProperty)
```

AST · строки 105–113

```
107 Вызывает base.CollectReferencesInternal(collector, addForwardDeclarations, isTemplateProperty)
108 Вызывает collector.AddObjectReference(Enum, UhtSingletonType.Registered)
109 Если addForwardDeclarations && Enum.CppForm == UhtEnumCppForm.EnumClass
111   Вызывает collector.AddForwardDeclaration(Enum)
```

<a id="sym-18229"></a>

## EnumerateReferencedTypes

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtEnumProperty.cs, строка 116 · method

```
EnumerateReferencedTypes()
```

AST · строки 116–119

```
118 Передаёт управление итератору — yield return Enum;
```

<a id="sym-18230"></a>

## AppendEnumText

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtEnumProperty.cs, строка 130 · method

```
AppendEnumText(StringBuilder builder, UhtProperty property, UhtEnum enumObj, UhtPropertyTextType textType, bool isTemplateArgument)
```

AST · строки 130–186

```
132 Выбор ветви — switch (textType)
133   Операция — { case UhtPropertyTextType.GenericFunctionArgOrRetVal: case UhtPropertyTextType.GenericFunctionArgOrRetValImpl: case UhtPropertyTextType.ClassFunctionArgOrRetVal: case UhtPropertyTextType.InterfaceFunctionArgOrRetVal: case UhtPropertyTextType.EventFunctionArgOrRetVal: if (enumObj.CppForm == UhtEnumCppForm.EnumClass || (!isTemplateArgument && (property.PropertyFlags.HasAnyFlags(EPropertyFlags.ReturnParm) || !property.PropertyFlags.HasAnyFlags(EPropertyFlags.OutParm)))) { builder.Append(enumObj.FullyQualifiedCppType); } else { builder.Append("TEnumAsByte<").Append(enumObj.FullyQualifiedCppType).Append('>'); } break; case UhtPropertyTextType.FunctionThunkParameterArgType: builder.Append(enumObj.FullyQualifiedSourceName); break; case UhtPropertyTextType.RigVMType: if (enumObj.CppForm == UhtEnumCppForm.EnumClass || !isTemplateArgument) { builder.Append(enumObj.FullyQualifiedCppType); } else { builder.Append("TEnumAsByte<").Append(enumObj.FullyQualifiedCppType).Append('>'); } break; case UhtPropertyTextType.GetterSetterArg: builder.Append(enumObj.Namespace.FullSourceName).Append(enumObj.CppType); break; case UhtPropertyTextType.VerseMangledType: builder.AppendVerseScopeAndName(enumObj, UhtVerseNameMode.Default); break; default: if (enumObj.CppForm == UhtEnumCppForm.EnumClass) { builder.Append(enumObj.FullyQualifiedCppType); } else { builder.Append("TEnumAsByte<").Append(enumObj.FullyQualifiedCppType).Append('>'); } break; }
185 Возвращает builder
```

<a id="sym-18231"></a>

## AppendEnumFunctionThunkParameterArg

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtEnumProperty.cs, строка 195 · method

```
AppendEnumFunctionThunkParameterArg(StringBuilder builder, UhtProperty property, UhtEnum enumObj)
```

AST · строки 195–210

```
197 Если !property.PropertyFlags.HasAnyFlags(EPropertyFlags.OutParm)
199   Вызывает builder.Append(enumObj.FullyQualifiedCppType).Append('(').AppendFunctionThunkParameterName(property).Append(')')
201 Иначе
201   Если enumObj.CppForm == UhtEnumCppForm.EnumClass
203     Вызывает builder.Append($"({enumObj.FullyQualifiedCppType}&)(").AppendFunctionThunkParameterName(property).Append(')')
206   Иначе
207     Вызывает builder.Append($"(TEnumAsByte<{enumObj.FullyQualifiedCppType}>&)(").AppendFunctionThunkParameterName(property).Append(')')
209 Возвращает builder
```

<a id="sym-18232"></a>

## SanitizeEnumDefaultValue

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtEnumProperty.cs, строка 220 · method

```
SanitizeEnumDefaultValue(UhtProperty property, UhtEnum enumObj, IUhtTokenReader defaultValueReader, StringBuilder innerDefaultValue)
```

AST · строки 220–237

```
222 Объявляет — UhtTokenList cppIdentifier = defaultValueReader.GetCppIdentifier(UhtCppIdentifierOptions.None);
223 Объявляет — UhtTokenList startingPoint = cppIdentifier.Next ?? cppIdentifier;
224 Вызывает startingPoint.Join(innerDefaultValue, "::")
225 Вызывает UhtTokenListCache.Return(cppIdentifier)
227 Объявляет — int entryIndex = enumObj.GetIndexByName(innerDefaultValue.ToString());
228 Если entryIndex == -1
230   Возвращает false
232 Если enumObj.MetaData.ContainsKey(UhtNames.Hidden, entryIndex)
234   Вызывает property.LogError($"Hidden enum entries cannot be used as default values: '{property.SourceName}' '{innerDefaultValue}'")
236 Возвращает true
```

<a id="sym-18233"></a>

## AppendText

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtEnumProperty.cs, строка 240 · method

```
AppendText(StringBuilder builder, UhtPropertyTextType textType, bool isTemplateArgument)
```

AST · строки 240–243

```
242 Возвращает AppendEnumText(builder, this, Enum, textType, isTemplateArgument)
```

<a id="sym-18234"></a>

## EnumerateChildProperties

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtEnumProperty.cs, строка 246 · method

```
EnumerateChildProperties(UhtCppIdentifier identifier, UhtChildPropertyOrder order)
```

AST · строки 246–252

```
248 Если Enum.CppForm == UhtEnumCppForm.EnumClass && UnderlyingProperty != null
250   Передаёт управление итератору — yield return new(UnderlyingProperty, identifier.AppendSuffix("_Underlying"));
```

<a id="sym-18235"></a>

## AppendParamsDefExtra

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtEnumProperty.cs, строка 255 · method

```
AppendParamsDefExtra(StringBuilder builder, IUhtPropertyMemberContext context, UhtCppIdentifier identifier)
```

AST · строки 255–258

```
257 Возвращает AppendParamsDefRef(builder, context, Enum, UhtSingletonType.Registered)
```

<a id="sym-18236"></a>

## AppendConstInitDefExtra

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtEnumProperty.cs, строка 261 · method

```
AppendConstInitDefExtra(StringBuilder builder, IUhtPropertyMemberContext context, UhtCppIdentifier identifier)
```

AST · строки 261–278

```
263 Вызывает base.AppendConstInitDefExtra(builder, context, identifier)
264 Если Enum.CppForm == UhtEnumCppForm.EnumClass
266   Если UnderlyingProperty == null
268     Вызывает builder.Append("0, ")
271   Иначе
272     Вызывает builder.Append("(int32)sizeof(")
273     Вызывает UnderlyingProperty.AppendText(builder, UhtPropertyTextType.Generic).Append("), ")
276 Вызывает builder.Append($"{ConstInitSingletonRef(context, Enum, true)}, ")
277 Возвращает builder
```

<a id="sym-18237"></a>

## AppendFunctionThunkParameterArg

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtEnumProperty.cs, строка 281 · method

```
AppendFunctionThunkParameterArg(StringBuilder builder)
```

AST · строки 281–284

```
283 Возвращает AppendEnumFunctionThunkParameterArg(builder, this, Enum)
```

<a id="sym-18238"></a>

## AppendObjectHashes

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtEnumProperty.cs, строка 287 · method

```
AppendObjectHashes(StringBuilder builder, int startingLength, IUhtPropertyMemberContext context)
```

AST · строки 287–290

```
289 Вызывает builder.AppendObjectHash(startingLength, this, context, Enum)
```

<a id="sym-18239"></a>

## AppendNullConstructorArg

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtEnumProperty.cs, строка 293 · method

```
AppendNullConstructorArg(StringBuilder builder, bool isInitializer)
```

AST · строки 293–304

```
295 Если Enum.CppForm != UhtEnumCppForm.EnumClass
297   Вызывает builder.Append('0')
300 Иначе
301   Вызывает builder.Append('(').Append(Enum.CppType).Append(")0")
303 Возвращает builder
```

<a id="sym-18240"></a>

## SanitizeDefaultValue

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtEnumProperty.cs, строка 307 · method

```
SanitizeDefaultValue(IUhtTokenReader defaultValueReader, StringBuilder innerDefaultValue)
```

AST · строки 307–310

```
309 Возвращает SanitizeEnumDefaultValue(this, Enum, defaultValueReader, innerDefaultValue)
```

<a id="sym-18241"></a>

## IsSameType

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtEnumProperty.cs, строка 313 · method

```
IsSameType(UhtProperty other)
```

AST · строки 313–324

```
315 Если other is UhtEnumProperty otherEnum
317   Возвращает Enum == otherEnum.Enum
319 Иначе
319   Если other is UhtByteProperty otherByte
321     Возвращает Enum == otherByte.Enum
323 Возвращает false
```

<a id="sym-18242"></a>

## CreateUnderlyingProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtEnumProperty.cs, строка 326 · method

```
CreateUnderlyingProperty()
```

AST · строки 326–352

```
328 Объявляет — UhtPropertySettings propertySettings = new();
329 Вызывает propertySettings.Reset(this, 0, PropertyCategory, 0)
330 Записывает в propertySettings.SourceName значение "UnderlyingType"
331 Выбор ветви — switch (UnderlyingType)
332   Операция — { case UhtEnumUnderlyingType.Int8: return new UhtInt8Property(propertySettings); case UhtEnumUnderlyingType.Int16: return new UhtInt16Property(propertySettings); case UhtEnumUnderlyingType.Int32: return new UhtIntProperty(propertySettings); case UhtEnumUnderlyingType.Int64: return new UhtInt64Property(propertySettings); case UhtEnumUnderlyingType.Uint8: return new UhtByteProperty(propertySettings); case UhtEnumUnderlyingType.Uint16: return new UhtUInt16Property(propertySettings); case UhtEnumUnderlyingType.Uint32: return new UhtUInt32Property(propertySettings); case UhtEnumUnderlyingType.Uint64: return new UhtUInt64Property(propertySettings); default: throw new UhtIceException($"Unexpected underlying enum type: '{UnderlyingType}'"); }
```

<a id="sym-18243"></a>

## EnumProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtEnumProperty.cs, строка 358 · method

```
EnumProperty(UhtPropertyResolveArgs args)
```

AST · строки 358–373

```
360 Объявляет — UhtType outer = args.PropertySettings.Outer;
361 Объявляет — UhtEnum? enumObj = null;
362 Объявляет — using UhtMessageContext tokenContext = new("TEnumAsByte");
363 Вызывает args.TokenReader .Require("TEnumAsByte") .Require('<') .Optional("enum") .RequireCppIdentifier(UhtCppIdentifierOptions.None, tokenList => { enumObj = outer.FindType(UhtFindOptions.Enum | UhtFindOptions.SourceName, tokenList, args.TokenReader) as UhtEnum; }) .Require('>')
372 Возвращает enumObj != null ? new UhtByteProperty(args.PropertySettings, UhtByteCppForm.UnsignedInt8, enumObj) : null
```

<a id="sym-18244"></a>

## UhtFieldPathProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtFieldPathProperty.cs, строка 48 · method

```
UhtFieldPathProperty(UhtPropertySettings propertySettings, string fieldClassName)
```

Границы Ctags · строки 48–52

```
50 Записывает в FieldClassName значение fieldClassName
51 Обновляет PropertyCaps операцией |= с UhtPropertyCaps.IsParameterSupportedByBlueprint | UhtPropertyCaps.IsMemberSupportedByBlueprint
```

<a id="sym-18245"></a>

## UhtFieldPathProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtFieldPathProperty.cs, строка 59 · method

```
UhtFieldPathProperty(UhtInputCacheReader reader, UhtType outer)
```

Границы Ctags · строки 59–62

```
61 Записывает в FieldClassName значение reader.ReadString()
```

<a id="sym-18246"></a>

## Write

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtFieldPathProperty.cs, строка 68 · method

```
Write(UhtInputCacheWriter writer)
```

AST · строки 68–72

```
70 Вызывает base.Write(writer)
71 Вызывает writer.WriteString(FieldClassName)
```

<a id="sym-18247"></a>

## CollectReferencesInternal

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtFieldPathProperty.cs, строка 75 · method

```
CollectReferencesInternal(IUhtReferenceCollector collector, bool addForwardDeclarations, bool isTemplateProperty)
```

AST · строки 75–82

```
77 Вызывает base.CollectReferencesInternal(collector, addForwardDeclarations, isTemplateProperty)
78 Если addForwardDeclarations
80   Вызывает collector.AddForwardDeclaration(null, $"class F{FieldClassName};")
```

<a id="sym-18248"></a>

## AppendText

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtFieldPathProperty.cs, строка 85 · method

```
AppendText(StringBuilder builder, UhtPropertyTextType textType, bool isTemplateArgument)
```

AST · строки 85–98

```
87 Выбор ветви — switch (textType)
88   Операция — { case UhtPropertyTextType.SparseShort: builder.Append("TFieldPath"); break; default: builder.Append("TFieldPath<F").Append(FieldClassName).Append('>'); break; }
97 Возвращает builder
```

<a id="sym-18249"></a>

## AppendParamsDefExtra

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtFieldPathProperty.cs, строка 101 · method

```
AppendParamsDefExtra(StringBuilder builder, IUhtPropertyMemberContext context, UhtCppIdentifier identifier)
```

AST · строки 101–104

```
103 Возвращает builder.Append("&F").Append(FieldClassName).Append("::StaticClass, ")
```

<a id="sym-18250"></a>

## AppendConstInitDefExtra

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtFieldPathProperty.cs, строка 107 · method

```
AppendConstInitDefExtra(StringBuilder builder, IUhtPropertyMemberContext context, UhtCppIdentifier identifier)
```

AST · строки 107–110

```
109 Возвращает builder.Append($"UE_IF(IS_MONOLITHIC, &F{FieldClassName}::ConstInitClass, UTF8TEXT(").AppendUTF8LiteralString(FieldClassName).Append(")), ")
```

<a id="sym-18251"></a>

## AppendNullConstructorArg

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtFieldPathProperty.cs, строка 113 · method

```
AppendNullConstructorArg(StringBuilder builder, bool isInitializer)
```

AST · строки 113–117

```
115 Вызывает builder.Append("nullptr")
116 Возвращает builder
```

<a id="sym-18252"></a>

## SanitizeDefaultValue

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtFieldPathProperty.cs, строка 120 · method

```
SanitizeDefaultValue(IUhtTokenReader defaultValueReader, StringBuilder innerDefaultValue)
```

AST · строки 120–123

```
122 Возвращает false
```

<a id="sym-18253"></a>

## IsSameType

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtFieldPathProperty.cs, строка 126 · method

```
IsSameType(UhtProperty other)
```

AST · строки 126–133

```
128 Если other is UhtFieldPathProperty otherFieldPath
130   Возвращает FieldClassName == otherFieldPath.FieldClassName
132 Возвращает false
```

<a id="sym-18254"></a>

## FieldPathProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtFieldPathProperty.cs, строка 139 · method

```
FieldPathProperty(UhtPropertyResolveArgs args)
```

AST · строки 139–155

```
141 Объявляет — using UhtMessageContext tokenContext = new("TFieldPath");
142 Объявляет — UhtToken identifier = new();
143 Вызывает args.TokenReader .Require("TFieldPath") .Require('<') .RequireIdentifier((ref UhtToken token) => identifier = token) .Require('>')
149 Объявляет — StringView fieldClassName = new(identifier.Value, 1);
150 Если !args.Session.IsValidPropertyTypeName(fieldClassName)
152   Выбрасывает исключение — throw new UhtException($"Undefined property type: {identifier.Value}");
154 Возвращает new UhtFieldPathProperty(args.PropertySettings, fieldClassName.ToString())
```

<a id="sym-18255"></a>

## UhtFloatProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtFloatProperty.cs, строка 35 · method

```
UhtFloatProperty(UhtPropertySettings propertySettings)
```

Границы Ctags · строки 35–38

```
37 Обновляет PropertyCaps операцией |= с UhtPropertyCaps.CanExposeOnSpawn | UhtPropertyCaps.IsParameterSupportedByBlueprint | UhtPropertyCaps.IsMemberSupportedByBlueprint | UhtPropertyCaps.SupportsRigVM
```

<a id="sym-18256"></a>

## UhtFloatProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtFloatProperty.cs, строка 45 · method

```
UhtFloatProperty(UhtInputCacheReader reader, UhtType outer)
```

Границы Ctags · строки 45–47

```
46 Пустое тело функции.
```

<a id="sym-18257"></a>

## Write

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtFloatProperty.cs, строка 53 · method

```
Write(UhtInputCacheWriter writer)
```

AST · строки 53–56

```
55 Вызывает base.Write(writer)
```

<a id="sym-18258"></a>

## SanitizeDefaultValue

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtFloatProperty.cs, строка 59 · method

```
SanitizeDefaultValue(IUhtTokenReader defaultValueReader, StringBuilder innerDefaultValue)
```

AST · строки 59–63

```
61 Вызывает innerDefaultValue.AppendFormat(CultureInfo.InvariantCulture, "{0:F6}", defaultValueReader.GetConstFloatExpression())
62 Возвращает true
```

<a id="sym-18259"></a>

## IsSameType

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtFloatProperty.cs, строка 66 · method

```
IsSameType(UhtProperty other)
```

AST · строки 66–69

```
68 Возвращает other is UhtFloatProperty
```

<a id="sym-18260"></a>

## FloatProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtFloatProperty.cs, строка 75 · method

```
FloatProperty(UhtPropertyResolveArgs args)
```

AST · строки 75–78

```
77 Возвращает new UhtFloatProperty(args.PropertySettings)
```

<a id="sym-18261"></a>

## UhtInt16Property

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtInt16Property.cs, строка 34 · method

```
UhtInt16Property(UhtPropertySettings propertySettings)
```

Границы Ctags · строки 34–36

```
35 Пустое тело функции.
```

<a id="sym-18262"></a>

## UhtInt16Property

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtInt16Property.cs, строка 43 · method

```
UhtInt16Property(UhtInputCacheReader reader, UhtType outer)
```

Границы Ctags · строки 43–45

```
44 Пустое тело функции.
```

<a id="sym-18263"></a>

## Write

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtInt16Property.cs, строка 51 · method

```
Write(UhtInputCacheWriter writer)
```

AST · строки 51–54

```
53 Вызывает base.Write(writer)
```

<a id="sym-18264"></a>

## SanitizeDefaultValue

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtInt16Property.cs, строка 57 · method

```
SanitizeDefaultValue(IUhtTokenReader defaultValueReader, StringBuilder innerDefaultValue)
```

AST · строки 57–60

```
59 Возвращает false
```

<a id="sym-18265"></a>

## IsSameType

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtInt16Property.cs, строка 63 · method

```
IsSameType(UhtProperty other)
```

AST · строки 63–66

```
65 Возвращает other is UhtInt16Property
```

<a id="sym-18266"></a>

## Int16Property

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtInt16Property.cs, строка 72 · method

```
Int16Property(UhtPropertyResolveArgs args)
```

AST · строки 72–75

```
74 Возвращает new UhtInt16Property(args.PropertySettings)
```

<a id="sym-18267"></a>

## UhtInt64Property

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtInt64Property.cs, строка 28 · method

```
UhtInt64Property(UhtPropertySettings propertySettings)
```

Границы Ctags · строки 28–31

```
30 Обновляет PropertyCaps операцией |= с UhtPropertyCaps.CanExposeOnSpawn | UhtPropertyCaps.IsParameterSupportedByBlueprint | UhtPropertyCaps.IsMemberSupportedByBlueprint | UhtPropertyCaps.SupportsVerse
```

<a id="sym-18268"></a>

## UhtInt64Property

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtInt64Property.cs, строка 38 · method

```
UhtInt64Property(UhtInputCacheReader reader, UhtType outer)
```

Границы Ctags · строки 38–40

```
39 Пустое тело функции.
```

<a id="sym-18269"></a>

## Write

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtInt64Property.cs, строка 46 · method

```
Write(UhtInputCacheWriter writer)
```

AST · строки 46–49

```
48 Вызывает base.Write(writer)
```

<a id="sym-18270"></a>

## AppendText

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtInt64Property.cs, строка 52 · method

```
AppendText(StringBuilder builder, UhtPropertyTextType textType, bool isTemplateArgument = false)
```

AST · строки 52–63

```
54 Выбор ветви — switch (textType)
55   Операция — { case UhtPropertyTextType.VerseMangledType: builder.Append("int"); return builder; default: return base.AppendText(builder, textType, isTemplateArgument); }
```

<a id="sym-18271"></a>

## SanitizeDefaultValue

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtInt64Property.cs, строка 72 · method

```
SanitizeDefaultValue(IUhtTokenReader defaultValueReader, StringBuilder innerDefaultValue)
```

AST · строки 72–76

```
74 Вызывает innerDefaultValue.Append(defaultValueReader.GetConstLongExpression())
75 Возвращает true
```

<a id="sym-18272"></a>

## IsSameType

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtInt64Property.cs, строка 79 · method

```
IsSameType(UhtProperty other)
```

AST · строки 79–82

```
81 Возвращает other is UhtInt64Property
```

<a id="sym-18273"></a>

## Int64Property

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtInt64Property.cs, строка 88 · method

```
Int64Property(UhtPropertyResolveArgs args)
```

AST · строки 88–91

```
90 Возвращает new UhtInt64Property(args.PropertySettings)
```

<a id="sym-18274"></a>

## UhtInt8Property

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtInt8Property.cs, строка 28 · method

```
UhtInt8Property(UhtPropertySettings propertySettings)
```

Границы Ctags · строки 28–30

```
29 Пустое тело функции.
```

<a id="sym-18275"></a>

## UhtInt8Property

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtInt8Property.cs, строка 37 · method

```
UhtInt8Property(UhtInputCacheReader reader, UhtType outer)
```

Границы Ctags · строки 37–39

```
38 Пустое тело функции.
```

<a id="sym-18276"></a>

## Write

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtInt8Property.cs, строка 45 · method

```
Write(UhtInputCacheWriter writer)
```

AST · строки 45–48

```
47 Вызывает base.Write(writer)
```

<a id="sym-18277"></a>

## SanitizeDefaultValue

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtInt8Property.cs, строка 57 · method

```
SanitizeDefaultValue(IUhtTokenReader defaultValueReader, StringBuilder innerDefaultValue)
```

AST · строки 57–60

```
59 Возвращает false
```

<a id="sym-18278"></a>

## IsSameType

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtInt8Property.cs, строка 63 · method

```
IsSameType(UhtProperty other)
```

AST · строки 63–66

```
65 Возвращает other is UhtInt8Property
```

<a id="sym-18279"></a>

## Int8Property

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtInt8Property.cs, строка 72 · method

```
Int8Property(UhtPropertyResolveArgs args)
```

AST · строки 72–75

```
74 Возвращает new UhtInt8Property(args.PropertySettings)
```

<a id="sym-18280"></a>

## UhtIntProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtIntProperty.cs, строка 34 · method

```
UhtIntProperty(UhtPropertySettings propertySettings)
```

Границы Ctags · строки 34–37

```
36 Обновляет PropertyCaps операцией |= с UhtPropertyCaps.CanExposeOnSpawn | UhtPropertyCaps.IsParameterSupportedByBlueprint | UhtPropertyCaps.IsMemberSupportedByBlueprint | UhtPropertyCaps.SupportsRigVM
```

<a id="sym-18281"></a>

## UhtIntProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtIntProperty.cs, строка 44 · method

```
UhtIntProperty(UhtInputCacheReader reader, UhtType outer)
```

Границы Ctags · строки 44–46

```
45 Пустое тело функции.
```

<a id="sym-18282"></a>

## Write

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtIntProperty.cs, строка 52 · method

```
Write(UhtInputCacheWriter writer)
```

AST · строки 52–55

```
54 Вызывает base.Write(writer)
```

<a id="sym-18283"></a>

## SanitizeDefaultValue

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtIntProperty.cs, строка 58 · method

```
SanitizeDefaultValue(IUhtTokenReader defaultValueReader, StringBuilder innerDefaultValue)
```

AST · строки 58–62

```
60 Вызывает innerDefaultValue.Append(defaultValueReader.GetConstIntExpression())
61 Возвращает true
```

<a id="sym-18284"></a>

## IsSameType

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtIntProperty.cs, строка 65 · method

```
IsSameType(UhtProperty other)
```

AST · строки 65–68

```
67 Возвращает other is UhtIntProperty
```

<a id="sym-18285"></a>

## Int32Property

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtIntProperty.cs, строка 74 · method

```
Int32Property(UhtPropertyResolveArgs args)
```

AST · строки 74–77

```
76 Возвращает new UhtIntProperty(args.PropertySettings)
```

<a id="sym-18286"></a>

## IntProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtIntProperty.cs, строка 84 · method

```
IntProperty(UhtPropertyResolveArgs args)
```

AST · строки 84–87

```
86 Возвращает new UhtIntProperty(args.PropertySettings)
```

<a id="sym-18287"></a>

## UhtInterfaceProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtInterfaceProperty.cs, строка 54 · method

```
UhtInterfaceProperty(UhtPropertySettings propertySettings, UhtClass interfaceClass)
```

Границы Ctags · строки 54–64

```
56 Записывает в InterfaceClass значение interfaceClass
57 Обновляет PropertyFlags операцией |= с EPropertyFlags.UObjectWrapper
58 Обновляет PropertyCaps операцией |= с UhtPropertyCaps.CanExposeOnSpawn | UhtPropertyCaps.IsParameterSupportedByBlueprint | UhtPropertyCaps.IsMemberSupportedByBlueprint | UhtPropertyCaps.PassCppArgsByRef
59 Обновляет PropertyCaps операцией &= с ~(UhtPropertyCaps.CanHaveConfig | UhtPropertyCaps.CanBeContainerKey)
60 Если Session.Config!.AreRigVMUInterfacePropertiesEnabled
62   Обновляет PropertyCaps операцией |= с UhtPropertyCaps.SupportsRigVM
```

<a id="sym-18288"></a>

## UhtInterfaceProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtInterfaceProperty.cs, строка 71 · method

```
UhtInterfaceProperty(UhtInputCacheReader reader, UhtType outer)
```

Границы Ctags · строки 71–74

```
73 Записывает в InterfaceClass значение (reader.ReadType() as UhtClass)!
```

<a id="sym-18289"></a>

## Write

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtInterfaceProperty.cs, строка 80 · method

```
Write(UhtInputCacheWriter writer)
```

AST · строки 80–84

```
82 Вызывает base.Write(writer)
83 Вызывает writer.WriteType(InterfaceClass)
```

<a id="sym-18290"></a>

## ResolveSelf

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtInterfaceProperty.cs, строка 87 · method

```
ResolveSelf(UhtResolvePhase phase)
```

AST · строки 87–100

```
89 Объявляет — bool results = base.ResolveSelf(phase);
90 Выбор ветви — switch (phase)
91   Операция — { case UhtResolvePhase.Final: if (InterfaceClass.HierarchyHasAnyClassFlags(EClassFlags.DefaultToInstanced)) { PropertyFlags |= (EPropertyFlags.InstancedReference | EPropertyFlags.ExportObject) & ~DisallowPropertyFlags; } break; }
99 Возвращает results
```

<a id="sym-18291"></a>

## ScanForInstancedReferenced

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtInterfaceProperty.cs, строка 103 · method

```
ScanForInstancedReferenced(bool deepScan)
```

AST · строки 103–106

```
105 Возвращает !DisallowPropertyFlags.HasAnyFlags(EPropertyFlags.InstancedReference) && InterfaceClass.HierarchyHasAnyClassFlags(EClassFlags.DefaultToInstanced)
```

<a id="sym-18292"></a>

## CollectReferencesInternal

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtInterfaceProperty.cs, строка 109 · method

```
CollectReferencesInternal(IUhtReferenceCollector collector, bool addForwardDeclarations, bool isTemplateProperty)
```

AST · строки 109–125

```
111 Вызывает base.CollectReferencesInternal(collector, addForwardDeclarations, isTemplateProperty)
112 Вызывает collector.AddObjectReference(InterfaceClass.AlternateObject ?? InterfaceClass, UhtSingletonType.Unregistered)
113 Если addForwardDeclarations
115   Объявляет — UhtClass? exportClass = InterfaceClass;
116   Цикл с условием — while (exportClass != null && !exportClass.ClassFlags.HasAnyFlags(EClassFlags.Native))
118     Записывает в exportClass значение exportClass.SuperClass
120   Если exportClass != null
122     Вызывает collector.AddForwardDeclaration(exportClass)
```

<a id="sym-18293"></a>

## EnumerateReferencedTypes

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtInterfaceProperty.cs, строка 128 · method

```
EnumerateReferencedTypes()
```

AST · строки 128–131

```
130 Передаёт управление итератору — yield return InterfaceClass;
```

<a id="sym-18294"></a>

## AppendText

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtInterfaceProperty.cs, строка 134 · method

```
AppendText(StringBuilder builder, UhtPropertyTextType textType, bool isTemplateArgument)
```

AST · строки 134–151

```
136 Выбор ветви — switch (textType)
137   Операция — { case UhtPropertyTextType.SparseShort: builder.Append("TScriptInterface"); break; case UhtPropertyTextType.FunctionThunkParameterArgType: builder.Append(InterfaceClass.SourceName); break; default: builder.Append("TScriptInterface<").Append(InterfaceClass.SourceName).Append('>'); break; }
150 Возвращает builder
```

<a id="sym-18295"></a>

## AppendParamsDefExtra

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtInterfaceProperty.cs, строка 154 · method

```
AppendParamsDefExtra(StringBuilder builder, IUhtPropertyMemberContext context, UhtCppIdentifier identifier)
```

AST · строки 154–158

```
157 Возвращает AppendParamsDefRef(builder, context, InterfaceClass.AlternateObject ?? InterfaceClass, UhtSingletonType.Unregistered)
```

<a id="sym-18296"></a>

## AppendConstInitDefExtra

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtInterfaceProperty.cs, строка 161 · method

```
AppendConstInitDefExtra(StringBuilder builder, IUhtPropertyMemberContext context, UhtCppIdentifier identifier)
```

AST · строки 161–164

```
163 Возвращает builder.Append($"{ConstInitSingletonRef(context, InterfaceClass.AlternateObject ?? InterfaceClass, true)}, ")
```

<a id="sym-18297"></a>

## AppendNullConstructorArg

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtInterfaceProperty.cs, строка 167 · method

```
AppendNullConstructorArg(StringBuilder builder, bool isInitializer)
```

AST · строки 167–171

```
169 Вызывает builder.Append("NULL")
170 Возвращает builder
```

<a id="sym-18298"></a>

## SanitizeDefaultValue

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtInterfaceProperty.cs, строка 174 · method

```
SanitizeDefaultValue(IUhtTokenReader defaultValueReader, StringBuilder innerDefaultValue)
```

AST · строки 174–177

```
176 Возвращает false
```

<a id="sym-18299"></a>

## Validate

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtInterfaceProperty.cs, строка 180 · method

```
Validate(UhtStruct outerStruct, UhtProperty outermostProperty, UhtValidationOptions options)
```

AST · строки 180–187

```
182 Вызывает base.Validate(outerStruct, outermostProperty, options)
183 Если PointerType == UhtPointerType.Native
185   Вызывает this.LogError($"Property and function argument pointers cannot be interfaces - did you mean TScriptInterface<{InterfaceClass.SourceName}>?")
```

<a id="sym-18300"></a>

## IsSameType

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtInterfaceProperty.cs, строка 190 · method

```
IsSameType(UhtProperty other)
```

AST · строки 190–197

```
192 Если other is UhtInterfaceProperty otherObject
194   Возвращает InterfaceClass == otherObject.InterfaceClass
196 Возвращает false
```

<a id="sym-18301"></a>

## FScriptInterfaceProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtInterfaceProperty.cs, строка 210 · method

```
FScriptInterfaceProperty(UhtPropertyResolveArgs args)
```

AST · строки 210–213

```
212 Возвращает new UhtInterfaceProperty(args.PropertySettings, args.Session.IInterface)
```

<a id="sym-18302"></a>

## TScriptInterfaceProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtInterfaceProperty.cs, строка 218 · method

```
TScriptInterfaceProperty(UhtPropertyResolveArgs args)
```

AST · строки 218–231

```
220 Объявляет — UhtClass? propertyClass = args.ParseTemplateObject(UhtTemplateObjectMode.PreserveNativeInterface);
221 Если propertyClass == null
223   Возвращает null
226 Если propertyClass.ClassFlags.HasAnyFlags(EClassFlags.Interface)
228   Возвращает new UhtInterfaceProperty(args.PropertySettings, propertyClass)
230 Возвращает new UhtObjectProperty(args.PropertySettings, UhtObjectCppForm.NativeObject, propertyClass, EPropertyFlags.UObjectWrapper)
```

<a id="sym-18303"></a>

## UhtLargeWorldCoordinatesRealProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtLargeWorldCoordinatesRealProperty.cs, строка 35 · method

```
UhtLargeWorldCoordinatesRealProperty(UhtPropertySettings propertySettings)
```

Границы Ctags · строки 35–38

```
37 Обновляет PropertyCaps операцией |= с UhtPropertyCaps.IsParameterSupportedByBlueprint | UhtPropertyCaps.IsMemberSupportedByBlueprint
```

<a id="sym-18304"></a>

## UhtLargeWorldCoordinatesRealProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtLargeWorldCoordinatesRealProperty.cs, строка 45 · method

```
UhtLargeWorldCoordinatesRealProperty(UhtInputCacheReader reader, UhtType outer)
```

Границы Ctags · строки 45–47

```
46 Пустое тело функции.
```

<a id="sym-18305"></a>

## Write

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtLargeWorldCoordinatesRealProperty.cs, строка 53 · method

```
Write(UhtInputCacheWriter writer)
```

AST · строки 53–56

```
55 Вызывает base.Write(writer)
```

<a id="sym-18306"></a>

## SanitizeDefaultValue

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtLargeWorldCoordinatesRealProperty.cs, строка 59 · method

```
SanitizeDefaultValue(IUhtTokenReader defaultValueReader, StringBuilder innerDefaultValue)
```

AST · строки 59–63

```
61 Вызывает innerDefaultValue.AppendFormat(CultureInfo.InvariantCulture, "{0:F6}", defaultValueReader.GetConstFloatExpression())
62 Возвращает true
```

<a id="sym-18307"></a>

## IsSameType

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtLargeWorldCoordinatesRealProperty.cs, строка 66 · method

```
IsSameType(UhtProperty other)
```

AST · строки 66–69

```
68 Возвращает other is UhtLargeWorldCoordinatesRealProperty
```

<a id="sym-18308"></a>

## LargeWorldCoordinatesRealProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtLargeWorldCoordinatesRealProperty.cs, строка 75 · method

```
LargeWorldCoordinatesRealProperty(UhtPropertyResolveArgs args)
```

AST · строки 75–82

```
77 Если !args.PropertySettings.Outer.HeaderFile.IsNoExportTypes
79   Вызывает args.TokenReader.LogError("FLargeWorldCoordinatesReal is intended for LWC support only and should not be used outside of NoExportTypes.h")
81 Возвращает new UhtLargeWorldCoordinatesRealProperty(args.PropertySettings)
```

<a id="sym-18309"></a>

## UhtLazyObjectPtrProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtLazyObjectPtrProperty.cs, строка 47 · method

```
UhtLazyObjectPtrProperty(UhtPropertySettings propertySettings, UhtClass referencedClass)
```

Границы Ctags · строки 47–52

```
50 Обновляет PropertyFlags операцией |= с EPropertyFlags.UObjectWrapper
51 Обновляет PropertyCaps операцией |= с UhtPropertyCaps.PassCppArgsByRef | UhtPropertyCaps.RequiresNullConstructorArg
```

<a id="sym-18310"></a>

## UhtLazyObjectPtrProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtLazyObjectPtrProperty.cs, строка 59 · method

```
UhtLazyObjectPtrProperty(UhtInputCacheReader reader, UhtType outer)
```

Границы Ctags · строки 59–61

```
60 Пустое тело функции.
```

<a id="sym-18311"></a>

## Write

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtLazyObjectPtrProperty.cs, строка 67 · method

```
Write(UhtInputCacheWriter writer)
```

AST · строки 67–70

```
69 Вызывает base.Write(writer)
```

<a id="sym-18312"></a>

## AppendText

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtLazyObjectPtrProperty.cs, строка 73 · method

```
AppendText(StringBuilder builder, UhtPropertyTextType textType, bool isTemplateArgument)
```

AST · строки 73–82

```
75 Выбор ветви — switch (textType)
76   Операция — { default: builder.Append("TLazyObjectPtr<").Append(Class.SourceName).Append('>'); break; }
81 Возвращает builder
```

<a id="sym-18313"></a>

## AppendParamsDefExtra

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtLazyObjectPtrProperty.cs, строка 85 · method

```
AppendParamsDefExtra(StringBuilder builder, IUhtPropertyMemberContext context, UhtCppIdentifier identifier)
```

AST · строки 85–88

```
87 Возвращает AppendParamsDefRef(builder, context, Class, Exporters.CodeGen.UhtSingletonType.Unregistered)
```

<a id="sym-18314"></a>

## AppendConstInitDefExtra

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtLazyObjectPtrProperty.cs, строка 91 · method

```
AppendConstInitDefExtra(StringBuilder builder, IUhtPropertyMemberContext context, UhtCppIdentifier identifier)
```

AST · строки 91–94

```
93 Возвращает builder.Append($"{ConstInitSingletonRef(context, Class, true)}, ")
```

<a id="sym-18315"></a>

## AppendNullConstructorArg

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtLazyObjectPtrProperty.cs, строка 97 · method

```
AppendNullConstructorArg(StringBuilder builder, bool isInitializer)
```

AST · строки 97–101

```
99 Вызывает builder.Append("NULL")
100 Возвращает builder
```

<a id="sym-18316"></a>

## IsSameType

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtLazyObjectPtrProperty.cs, строка 104 · method

```
IsSameType(UhtProperty other)
```

AST · строки 104–111

```
106 Если other is UhtLazyObjectPtrProperty otherObject
108   Возвращает Class == otherObject.Class && MetaClass == otherObject.MetaClass
110 Возвращает false
```

<a id="sym-18317"></a>

## Validate

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtLazyObjectPtrProperty.cs, строка 114 · method

```
Validate(UhtStruct outerStruct, UhtProperty outermostProperty, UhtValidationOptions options)
```

AST · строки 114–124

```
116 Вызывает base.Validate(outerStruct, outermostProperty, options)
120 Если PropertyCategory != UhtPropertyCategory.Member
122   Вызывает outerStruct.LogError("UFunctions cannot take a lazy pointer as a parameter.")
```

<a id="sym-18318"></a>

## LazyObjectPtrProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtLazyObjectPtrProperty.cs, строка 130 · method

```
LazyObjectPtrProperty(UhtPropertyResolveArgs args)
```

AST · строки 130–144

```
132 Объявляет — UhtClass? propertyClass = args.ParseTemplateObject(UhtTemplateObjectMode.Normal);
133 Если propertyClass == null
135   Возвращает null
138 Если propertyClass.IsChildOf(propertyClass.Session.UClass)
140   Вызывает args.TokenReader.LogError("Class variables cannot be lazy, they are always strong.")
143 Возвращает new UhtLazyObjectPtrProperty(args.PropertySettings, propertyClass)
```

<a id="sym-18319"></a>

## UhtMapProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtMapProperty.cs, строка 52 · method

```
UhtMapProperty(UhtPropertySettings propertySettings, UhtProperty key, UhtProperty value)
```

Границы Ctags · строки 52–83

```
54 Записывает в KeyProperty значение key
57 Обновляет PropertyFlags операцией |= с ValueProperty.PropertyFlags & (EPropertyFlags.UObjectWrapper | EPropertyFlags.TObjectPtr)
60 Записывает в KeyProperty.PropertyFlags значение (ValueProperty.PropertyFlags & ~EPropertyFlags.UObjectWrapper) | (KeyProperty.PropertyFlags & EPropertyFlags.UObjectWrapper)
61 Записывает в KeyProperty.DisallowPropertyFlags значение ~(EPropertyFlags.ContainsInstancedReference | EPropertyFlags.InstancedReference | EPropertyFlags.UObjectWrapper)
63 Обновляет PropertyCaps операцией |= с UhtPropertyCaps.PassCppArgsByRef | UhtPropertyCaps.SupportsVerse
64 Обновляет PropertyCaps операцией &= с ~(UhtPropertyCaps.CanBeContainerValue | UhtPropertyCaps.CanBeContainerKey)
65 Вызывает UpdateCaps()
67 Записывает в PropertyFlags значение ValueProperty.PropertyFlags
68 Записывает в ValueProperty.SourceName значение SourceName
69 Записывает в ValueProperty.EngineName значение EngineName
70 Обновляет ValueProperty.PropertyFlags операцией &= с EPropertyFlags.PropagateKeepInInner | EPropertyFlags.PropagateToMapValue
71 Записывает в ValueProperty.Outer значение this
72 Вызывает ValueProperty.MetaData.Clear()
73 Записывает в KeyProperty.SourceName значение $"{SourceName}_Key"
74 Записывает в KeyProperty.EngineName значение $"{EngineName}_Key"
75 Обновляет KeyProperty.PropertyFlags операцией &= с EPropertyFlags.PropagateKeepInInner | EPropertyFlags.PropagateToMapKey
76 Записывает в KeyProperty.Outer значение this
77 Вызывает KeyProperty.MetaData.Clear()
82 Обновляет KeyProperty.PropertyFlags операцией &= с ~EPropertyFlags.Deprecated
```

<a id="sym-18320"></a>

## UhtMapProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtMapProperty.cs, строка 90 · method

```
UhtMapProperty(UhtInputCacheReader reader, UhtType outer)
```

Границы Ctags · строки 90–93

```
92 Записывает в KeyProperty значение (reader.ReadType() as UhtProperty)!
```

<a id="sym-18321"></a>

## Write

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtMapProperty.cs, строка 99 · method

```
Write(UhtInputCacheWriter writer)
```

AST · строки 99–103

```
101 Вызывает base.Write(writer)
102 Вызывает writer.WriteType(KeyProperty)
```

<a id="sym-18322"></a>

## ResolveSelf

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtMapProperty.cs, строка 106 · method

```
ResolveSelf(UhtResolvePhase phase)
```

AST · строки 106–128

```
108 Объявляет — bool results = base.ResolveSelf(phase);
109 Выбор ветви — switch (phase)
110   Операция — { case UhtResolvePhase.Final: KeyProperty.Resolve(phase); KeyProperty.MetaData.Clear(); EPropertyFlags newFlags = ResolveAndReturnNewFlags(ValueProperty, phase); PropertyFlags |= newFlags; KeyProperty.PropertyFlags |= newFlags; MetaData.Add(ValueProperty.MetaData); ValueProperty.MetaData.Clear(); ValueProperty.PropertyFlags = (ValueProperty.PropertyFlags & EPropertyFlags.PropagateKeepInInner) | (PropertyFlags & EPropertyFlags.PropagateToMapValue); UpdateCaps(); PropagateFlagsFromInnerAndHandlePersistentInstanceMetadata(this, null, KeyProperty); PropagateFlagsFromInnerAndHandlePersistentInstanceMetadata(this, MetaData, ValueProperty); break; }
127 Возвращает results
```

<a id="sym-18323"></a>

## UpdateCaps

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtMapProperty.cs, строка 130 · method

```
UpdateCaps()
```

AST · строки 130–138

```
132 Обновляет PropertyCaps операцией &= с ~(UhtPropertyCaps.IsParameterSupportedByBlueprint | UhtPropertyCaps.IsMemberSupportedByBlueprint | UhtPropertyCaps.CanExposeOnSpawn)
133 Обновляет PropertyCaps операцией |= с ValueProperty.PropertyCaps & UhtPropertyCaps.CanExposeOnSpawn
134 Если KeyProperty.PropertyCaps.HasAnyFlags(UhtPropertyCaps.IsParameterSupportedByBlueprint) && ValueProperty.PropertyCaps.HasAnyFlags(UhtPropertyCaps.IsParameterSupportedByBlueprint)
136   Обновляет PropertyCaps операцией |= с UhtPropertyCaps.IsParameterSupportedByBlueprint | UhtPropertyCaps.IsMemberSupportedByBlueprint
```

<a id="sym-18324"></a>

## CollectReferencesInternal

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtMapProperty.cs, строка 141 · method

```
CollectReferencesInternal(IUhtReferenceCollector collector, bool addForwardDeclarations, bool isTemplateProperty)
```

AST · строки 141–145

```
143 Вызывает base.CollectReferencesInternal(collector, addForwardDeclarations, isTemplateProperty)
144 Вызывает KeyProperty.CollectReferencesInternal(collector, addForwardDeclarations, true)
```

<a id="sym-18325"></a>

## EnumerateReferencedTypes

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtMapProperty.cs, строка 148 · method

```
EnumerateReferencedTypes()
```

AST · строки 148–158

```
150 Перебор — foreach (UhtType type in ValueProperty.EnumerateReferencedTypes())
152   Передаёт управление итератору — yield return type;
154 Перебор — foreach (UhtType type in KeyProperty.EnumerateReferencedTypes())
156   Передаёт управление итератору — yield return type;
```

<a id="sym-18326"></a>

## AppendText

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtMapProperty.cs, строка 161 · method

```
AppendText(StringBuilder builder, UhtPropertyTextType textType, bool isTemplateArgument)
```

AST · строки 161–182

```
163 Выбор ветви — switch (textType)
164   Операция — { case UhtPropertyTextType.SparseShort: builder.Append("TMap"); break; case UhtPropertyTextType.FunctionThunkParameterArgType: builder.AppendFunctionThunkParameterArrayType(KeyProperty, true).Append(',').AppendFunctionThunkParameterArrayType(ValueProperty, true); break; case UhtPropertyTextType.VerseMangledType: builder.Append('[').AppendPropertyText(KeyProperty, textType, true).Append(']').AppendPropertyText(ValueProperty, textType, true); break; default: builder.Append("TMap<").AppendPropertyText(KeyProperty, textType, true).Append(',').AppendPropertyText(ValueProperty, textType, true).Append('>'); break; }
181 Возвращает builder
```

<a id="sym-18327"></a>

## EnumerateChildProperties

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtMapProperty.cs, строка 185 · method

```
EnumerateChildProperties(UhtCppIdentifier identifier, UhtChildPropertyOrder order)
```

AST · строки 185–198

```
188 Если order == UhtChildPropertyOrder.Forward
190   Передаёт управление итератору — yield return new(KeyProperty, identifier.AppendSuffix("_Key_KeyProp"), "0");
191   Передаёт управление итератору — yield return new(ValueProperty, identifier.AppendSuffix("_ValueProp"), "1");
194 Иначе
195   Передаёт управление итератору — yield return new(ValueProperty, identifier.AppendSuffix("_ValueProp"), "1");
196   Передаёт управление итератору — yield return new(KeyProperty, identifier.AppendSuffix("_Key_KeyProp"), "0");
```

<a id="sym-18328"></a>

## AppendParamsDefExtra

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtMapProperty.cs, строка 201 · method

```
AppendParamsDefExtra(StringBuilder builder, IUhtPropertyMemberContext context, UhtCppIdentifier identifier)
```

AST · строки 201–204

```
203 Возвращает builder.Append(Allocator == UhtPropertyAllocator.MemoryImage ? "EMapPropertyFlags::UsesMemoryImageAllocator" : "EMapPropertyFlags::None").Append(", ")
```

<a id="sym-18329"></a>

## AppendConstInitDefExtra

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtMapProperty.cs, строка 207 · method

```
AppendConstInitDefExtra(StringBuilder builder, IUhtPropertyMemberContext context, UhtCppIdentifier identifier)
```

AST · строки 207–216

```
209 Вызывает base.AppendConstInitDefExtra(builder, context, identifier)
210 Вызывает builder.Append(Allocator == UhtPropertyAllocator.MemoryImage ? "EMapPropertyFlags::UsesMemoryImageAllocator" : "EMapPropertyFlags::None").Append(", ")
211 Вызывает builder.Append("(int32)sizeof(").AppendPropertyText(KeyProperty, UhtPropertyTextType.Generic).Append("), ")
212 Вызывает builder.Append("(int16)alignof(").AppendPropertyText(KeyProperty, UhtPropertyTextType.Generic).Append("), ")
213 Вызывает builder.Append("(int32)sizeof(").AppendPropertyText(ValueProperty, UhtPropertyTextType.Generic).Append("), ")
214 Вызывает builder.Append("(int16)alignof(").AppendPropertyText(ValueProperty, UhtPropertyTextType.Generic).Append("), ")
215 Возвращает builder
```

<a id="sym-18330"></a>

## AppendObjectHashes

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtMapProperty.cs, строка 219 · method

```
AppendObjectHashes(StringBuilder builder, int startingLength, IUhtPropertyMemberContext context)
```

AST · строки 219–223

```
221 Вызывает KeyProperty.AppendObjectHashes(builder, startingLength, context)
222 Вызывает ValueProperty.AppendObjectHashes(builder, startingLength, context)
```

<a id="sym-18331"></a>

## AppendNullConstructorArg

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtMapProperty.cs, строка 226 · method

```
AppendNullConstructorArg(StringBuilder builder, bool isInitializer)
```

AST · строки 226–230

```
228 Вызывает builder.AppendPropertyText(this, UhtPropertyTextType.Construction).Append("()")
229 Возвращает builder
```

<a id="sym-18332"></a>

## SanitizeDefaultValue

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtMapProperty.cs, строка 233 · method

```
SanitizeDefaultValue(IUhtTokenReader defaultValueReader, StringBuilder innerDefaultValue)
```

AST · строки 233–236

```
235 Возвращает false
```

<a id="sym-18333"></a>

## IsSameType

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtMapProperty.cs, строка 239 · method

```
IsSameType(UhtProperty other)
```

AST · строки 239–247

```
241 Если other is UhtMapProperty otherMap
243   Возвращает ValueProperty.IsSameType(otherMap.ValueProperty) && KeyProperty.IsSameType(otherMap.KeyProperty)
246 Возвращает false
```

<a id="sym-18334"></a>

## ValidateDeprecated

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtMapProperty.cs, строка 250 · method

```
ValidateDeprecated()
```

AST · строки 250–254

```
252 Вызывает base.ValidateDeprecated()
253 Вызывает KeyProperty.ValidateDeprecated()
```

<a id="sym-18335"></a>

## NeedsGCBarrierWhenPassedToFunctionImpl

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtMapProperty.cs, строка 257 · method

```
NeedsGCBarrierWhenPassedToFunctionImpl(UhtFunction function)
```

AST · строки 257–260

```
259 Возвращает KeyProperty.NeedsGCBarrierWhenPassedToFunction(function) || ValueProperty.NeedsGCBarrierWhenPassedToFunction(function)
```

<a id="sym-18336"></a>

## Validate

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtMapProperty.cs, строка 263 · method

```
Validate(UhtStruct outerStruct, UhtProperty outermostProperty, UhtValidationOptions options)
```

AST · строки 263–267

```
265 Вызывает base.Validate(outerStruct, outermostProperty, options)
266 Вызывает KeyProperty.Validate(outerStruct, outermostProperty, options | UhtValidationOptions.IsKey)
```

<a id="sym-18337"></a>

## ValidateStructPropertyOkForNet

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtMapProperty.cs, строка 270 · method

```
ValidateStructPropertyOkForNet(UhtProperty referencingProperty)
```

AST · строки 270–278

```
272 Если !PropertyFlags.HasAnyFlags(EPropertyFlags.RepSkip)
274   Вызывает referencingProperty.LogError($"Maps are not supported for Replication or RPCs.  Map '{SourceName}' in '{Outer?.SourceName}'.  Origin '{referencingProperty.SourceName}'")
275   Возвращает false
277 Возвращает true
```

<a id="sym-18338"></a>

## ValidateFunctionArgument

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtMapProperty.cs, строка 281 · method

```
ValidateFunctionArgument(UhtFunction function, UhtValidationOptions options)
```

AST · строки 281–292

```
283 Вызывает base.ValidateFunctionArgument(function, options)
285 Если function.FunctionFlags.HasAnyFlags(EFunctionFlags.Net)
287   Если !function.FunctionFlags.HasAnyFlags(EFunctionFlags.NetRequest | EFunctionFlags.NetResponse)
289     Вызывает this.LogError("Maps are not supported in an RPC.")
```

<a id="sym-18339"></a>

## MapProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtMapProperty.cs, строка 297 · method

```
MapProperty(UhtPropertyResolveArgs args)
```

AST · строки 297–357

```
299 Объявляет — UhtPropertySettings propertySettings = args.PropertySettings;
300 Объявляет — IUhtTokenReader tokenReader = args.TokenReader;
302 Объявляет — using UhtMessageContext tokenContext = new("TMap");
303 Если !args.SkipExpectedType()
305   Возвращает null
307 Вызывает tokenReader.Require('<')
310 Объявляет — UhtProperty? key = args.ParseTemplateParam("Key");
311 Если key == null
313   Возвращает null
316 Если !key.PropertyCaps.HasAnyFlags(UhtPropertyCaps.CanBeContainerKey)
318   Вызывает tokenReader.LogError($"The type \'{key.GetUserFacingDecl()}\' can not be used as a key in a TMap")
321 Если propertySettings.PropertyFlags.HasAnyFlags(EPropertyFlags.Net)
323   Вызывает tokenReader.LogError("Replicated maps are not supported.")
326 Вызывает tokenReader.Require(',')
329 Объявляет — UhtProperty? value = args.ParseTemplateParam("Value");
330 Если value == null
332   Возвращает null
335 Если !value.PropertyCaps.HasAnyFlags(UhtPropertyCaps.CanBeContainerValue)
337   Вызывает tokenReader.LogError($"The type \'{value.GetUserFacingDecl()}\' can not be used as a value in a TMap")
340 Если tokenReader.TryOptional(',')
342   Объявляет — UhtToken allocatorToken = tokenReader.GetIdentifier();
343   Если allocatorToken.IsIdentifier("FMemoryImageSetAllocator")
345     Записывает в propertySettings.Allocator значение UhtPropertyAllocator.MemoryImage
348   Иначе
349     Вызывает tokenReader.LogError($"Found '{allocatorToken.Value}' - explicit allocators are not supported in TMap properties.")
352 Вызывает tokenReader.Require('>')
356 Возвращает new UhtMapProperty(propertySettings, key, value)
```

<a id="sym-18340"></a>

## UhtMulticastDelegateProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtMulticastDelegateProperty.cs, строка 42 · method

```
UhtMulticastDelegateProperty(UhtPropertySettings propertySettings, UhtFunction function)
```

Границы Ctags · строки 42–49

```
44 Записывает в Function значение function
45 Вызывает HeaderFile.AddReferencedHeader(function)
46 Обновляет PropertyCaps операцией |= с UhtPropertyCaps.PassCppArgsByRef | UhtPropertyCaps.CanBeBlueprintAssignable | UhtPropertyCaps.CanBeBlueprintCallable | UhtPropertyCaps.CanBeBlueprintAuthorityOnly | UhtPropertyCaps.IsMemberSupportedByBlueprint
48 Обновляет PropertyCaps операцией &= с ~(UhtPropertyCaps.IsParameterSupportedByBlueprint)
```

<a id="sym-18341"></a>

## UhtMulticastDelegateProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtMulticastDelegateProperty.cs, строка 56 · method

```
UhtMulticastDelegateProperty(UhtInputCacheReader reader, UhtType outer)
```

Границы Ctags · строки 56–59

```
58 Записывает в Function значение (reader.ReadType() as UhtFunction)!
```

<a id="sym-18342"></a>

## Write

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtMulticastDelegateProperty.cs, строка 65 · method

```
Write(UhtInputCacheWriter writer)
```

AST · строки 65–69

```
67 Вызывает base.Write(writer)
68 Вызывает writer.WriteType(Function)
```

<a id="sym-18343"></a>

## ResolveSelf

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtMulticastDelegateProperty.cs, строка 72 · method

```
ResolveSelf(UhtResolvePhase phase)
```

AST · строки 72–82

```
74 Объявляет — bool results = base.ResolveSelf(phase);
75 Выбор ветви — switch (phase)
76   Операция — { case UhtResolvePhase.Final: PropertyFlags |= EPropertyFlags.InstancedReference & ~DisallowPropertyFlags; break; }
81 Возвращает results
```

<a id="sym-18344"></a>

## ScanForInstancedReferenced

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtMulticastDelegateProperty.cs, строка 85 · method

```
ScanForInstancedReferenced(bool deepScan)
```

AST · строки 85–88

```
87 Возвращает true
```

<a id="sym-18345"></a>

## CollectReferencesInternal

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtMulticastDelegateProperty.cs, строка 91 · method

```
CollectReferencesInternal(IUhtReferenceCollector collector, bool addForwardDeclarations, bool isTemplateProperty)
```

AST · строки 91–95

```
93 Вызывает base.CollectReferencesInternal(collector, addForwardDeclarations, isTemplateProperty)
94 Вызывает collector.AddObjectReference(Function, UhtSingletonType.Registered)
```

<a id="sym-18346"></a>

## AppendText

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtMulticastDelegateProperty.cs, строка 98 · method

```
AppendText(StringBuilder builder, UhtPropertyTextType textType, bool isTemplateArgument)
```

AST · строки 98–114

```
100 Выбор ветви — switch (textType)
101   Операция — { case UhtPropertyTextType.EventParameterFunctionMember: case UhtPropertyTextType.ExportMember: case UhtPropertyTextType.RigVMType: case UhtPropertyTextType.FunctionThunkParameterArgType: builder.Append(CppTypeText); break; default: builder.Append(Function.SourceName); break; }
113 Возвращает builder
```

<a id="sym-18347"></a>

## AppendObjectHashes

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtMulticastDelegateProperty.cs, строка 117 · method

```
AppendObjectHashes(StringBuilder builder, int startingLength, IUhtPropertyMemberContext context)
```

AST · строки 117–120

```
119 Вызывает builder.AppendObjectHash(startingLength, this, context, Function)
```

<a id="sym-18348"></a>

## AppendFunctionThunkParameterArg

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtMulticastDelegateProperty.cs, строка 123 · method

```
AppendFunctionThunkParameterArg(StringBuilder builder)
```

AST · строки 123–126

```
125 Возвращает builder.Append(Function.SourceName).Append('(').AppendFunctionThunkParameterName(this).Append(')')
```

<a id="sym-18349"></a>

## AppendNullConstructorArg

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtMulticastDelegateProperty.cs, строка 129 · method

```
AppendNullConstructorArg(StringBuilder builder, bool isInitializer)
```

AST · строки 129–133

```
131 Вызывает builder.AppendPropertyText(this, UhtPropertyTextType.Construction).Append("()")
132 Возвращает builder
```

<a id="sym-18350"></a>

## SanitizeDefaultValue

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtMulticastDelegateProperty.cs, строка 136 · method

```
SanitizeDefaultValue(IUhtTokenReader defaultValueReader, StringBuilder innerDefaultValue)
```

AST · строки 136–139

```
138 Возвращает false
```

<a id="sym-18351"></a>

## IsSameType

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtMulticastDelegateProperty.cs, строка 142 · method

```
IsSameType(UhtProperty other)
```

AST · строки 142–149

```
144 Если other is UhtMulticastDelegateProperty otherObject
146   Возвращает Function == otherObject.Function
148 Возвращает false
```

<a id="sym-18352"></a>

## UhtMulticastInlineDelegateProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtMulticastInlineDelegateProperty.cs, строка 32 · method

```
UhtMulticastInlineDelegateProperty(UhtPropertySettings propertySettings, UhtFunction function)
```

Границы Ctags · строки 32–34

```
33 Пустое тело функции.
```

<a id="sym-18353"></a>

## UhtMulticastInlineDelegateProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtMulticastInlineDelegateProperty.cs, строка 41 · method

```
UhtMulticastInlineDelegateProperty(UhtInputCacheReader reader, UhtType outer)
```

Границы Ctags · строки 41–43

```
42 Пустое тело функции.
```

<a id="sym-18354"></a>

## Write

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtMulticastInlineDelegateProperty.cs, строка 49 · method

```
Write(UhtInputCacheWriter writer)
```

AST · строки 49–52

```
51 Вызывает base.Write(writer)
```

<a id="sym-18355"></a>

## AppendText

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtMulticastInlineDelegateProperty.cs, строка 55 · method

```
AppendText(StringBuilder builder, UhtPropertyTextType textType, bool isTemplateArgument)
```

AST · строки 55–68

```
57 Выбор ветви — switch (textType)
58   Операция — { case UhtPropertyTextType.FunctionThunkParameterArgType: builder.Append("FMulticastInlineDelegateProperty"); break; default: base.AppendText(builder, textType, isTemplateArgument); break; }
67 Возвращает builder
```

<a id="sym-18356"></a>

## AppendParamsDefExtra

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtMulticastInlineDelegateProperty.cs, строка 71 · method

```
AppendParamsDefExtra(StringBuilder builder, IUhtPropertyMemberContext context, UhtCppIdentifier identifier)
```

AST · строки 71–74

```
73 Возвращает AppendParamsDefRef(builder, context, Function, Exporters.CodeGen.UhtSingletonType.Registered)
```

<a id="sym-18357"></a>

## AppendConstInitDefExtra

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtMulticastInlineDelegateProperty.cs, строка 77 · method

```
AppendConstInitDefExtra(StringBuilder builder, IUhtPropertyMemberContext context, UhtCppIdentifier identifier)
```

AST · строки 77–80

```
79 Возвращает builder.Append($"{ConstInitSingletonRef(context, Function, true)}, ")
```

<a id="sym-18358"></a>

## UhtMulticastSparseDelegateProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtMulticastSparseDelegateProperty.cs, строка 32 · method

```
UhtMulticastSparseDelegateProperty(UhtPropertySettings propertySettings, UhtFunction function)
```

Границы Ctags · строки 32–34

```
33 Пустое тело функции.
```

<a id="sym-18359"></a>

## UhtMulticastSparseDelegateProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtMulticastSparseDelegateProperty.cs, строка 41 · method

```
UhtMulticastSparseDelegateProperty(UhtInputCacheReader reader, UhtType outer)
```

Границы Ctags · строки 41–43

```
42 Пустое тело функции.
```

<a id="sym-18360"></a>

## Write

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtMulticastSparseDelegateProperty.cs, строка 49 · method

```
Write(UhtInputCacheWriter writer)
```

AST · строки 49–52

```
51 Вызывает base.Write(writer)
```

<a id="sym-18361"></a>

## AppendText

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtMulticastSparseDelegateProperty.cs, строка 55 · method

```
AppendText(StringBuilder builder, UhtPropertyTextType textType, bool isTemplateArgument)
```

AST · строки 55–68

```
57 Выбор ветви — switch (textType)
58   Операция — { case UhtPropertyTextType.FunctionThunkParameterArgType: builder.Append("FMulticastSparseDelegateProperty"); break; default: base.AppendText(builder, textType, isTemplateArgument); break; }
67 Возвращает builder
```

<a id="sym-18362"></a>

## AppendParamsDefExtra

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtMulticastSparseDelegateProperty.cs, строка 71 · method

```
AppendParamsDefExtra(StringBuilder builder, IUhtPropertyMemberContext context, UhtCppIdentifier identifier)
```

AST · строки 71–74

```
73 Возвращает AppendParamsDefRef(builder, context, Function, Exporters.CodeGen.UhtSingletonType.Registered)
```

<a id="sym-18363"></a>

## AppendConstInitDefExtra

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtMulticastSparseDelegateProperty.cs, строка 77 · method

```
AppendConstInitDefExtra(StringBuilder builder, IUhtPropertyMemberContext context, UhtCppIdentifier identifier)
```

AST · строки 77–80

```
79 Возвращает builder.Append($"{ConstInitSingletonRef(context, Function, true)}, ")
```

<a id="sym-18364"></a>

## UhtNameProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtNameProperty.cs, строка 44 · method

```
UhtNameProperty(UhtPropertySettings propertySettings)
```

Границы Ctags · строки 44–48

```
46 Обновляет PropertyCaps операцией |= с UhtPropertyCaps.CanExposeOnSpawn | UhtPropertyCaps.IsParameterSupportedByBlueprint | UhtPropertyCaps.IsMemberSupportedByBlueprint | UhtPropertyCaps.SupportsRigVM
```

<a id="sym-18365"></a>

## UhtNameProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtNameProperty.cs, строка 55 · method

```
UhtNameProperty(UhtInputCacheReader reader, UhtType outer)
```

Границы Ctags · строки 55–57

```
56 Пустое тело функции.
```

<a id="sym-18366"></a>

## Write

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtNameProperty.cs, строка 63 · method

```
Write(UhtInputCacheWriter writer)
```

AST · строки 63–66

```
65 Вызывает base.Write(writer)
```

<a id="sym-18367"></a>

## AppendNullConstructorArg

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtNameProperty.cs, строка 69 · method

```
AppendNullConstructorArg(StringBuilder builder, bool isInitializer)
```

AST · строки 69–73

```
71 Вызывает builder.Append("NAME_None")
72 Возвращает builder
```

<a id="sym-18368"></a>

## SanitizeDefaultValue

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtNameProperty.cs, строка 76 · method

```
SanitizeDefaultValue(IUhtTokenReader defaultValueReader, StringBuilder innerDefaultValue)
```

AST · строки 76–88

```
78 Если defaultValueReader.TryOptional("NAME_None")
80   Вызывает innerDefaultValue.Append("None")
83 Иначе
84   Объявляет — StringView value = defaultValueReader.GetTypedConstString("FName");
85   Вызывает innerDefaultValue.Append(value)
87 Возвращает true
```

<a id="sym-18369"></a>

## IsSameType

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtNameProperty.cs, строка 91 · method

```
IsSameType(UhtProperty other)
```

AST · строки 91–94

```
93 Возвращает other is UhtNameProperty
```

<a id="sym-18370"></a>

## NameProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtNameProperty.cs, строка 100 · method

```
NameProperty(UhtPropertyResolveArgs args)
```

AST · строки 100–103

```
102 Возвращает new UhtNameProperty(args.PropertySettings)
```

<a id="sym-18371"></a>

## UhtNumericProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtNumericProperty.cs, строка 25 · method

```
UhtNumericProperty(UhtPropertySettings propertySettings)
```

Границы Ctags · строки 25–28

```
27 Обновляет PropertyCaps операцией |= с UhtPropertyCaps.RequiresNullConstructorArg
```

<a id="sym-18372"></a>

## UhtNumericProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtNumericProperty.cs, строка 35 · method

```
UhtNumericProperty(UhtInputCacheReader reader, UhtType outer)
```

Границы Ctags · строки 35–37

```
36 Пустое тело функции.
```

<a id="sym-18373"></a>

## Write

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtNumericProperty.cs, строка 43 · method

```
Write(UhtInputCacheWriter writer)
```

AST · строки 43–46

```
45 Вызывает base.Write(writer)
```

<a id="sym-18374"></a>

## AppendNullConstructorArg

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtNumericProperty.cs, строка 49 · method

```
AppendNullConstructorArg(StringBuilder builder, bool isInitializer)
```

AST · строки 49–53

```
51 Вызывает builder.Append('0')
52 Возвращает builder
```

<a id="sym-18375"></a>

## UhtObjectProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtObjectProperty.cs, строка 29 · method

```
UhtObjectProperty(UhtPropertySettings propertySettings, UhtObjectCppForm cppForm, UhtClass referencedClass, EPropertyFlags extraFlags = EPropertyFlags.None)
```

Границы Ctags · строки 29–36

```
32 Если !cppForm.IsValidForObjectProperty()
34   Выбрасывает исключение — throw new UhtIceException($"Improper UhtObjectCppForm.{cppForm} for an UhtObjectProperty");
```

<a id="sym-18376"></a>

## UhtObjectProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtObjectProperty.cs, строка 46 · method

```
UhtObjectProperty(UhtNoValidateConstruct _, UhtPropertySettings propertySettings, UhtObjectCppForm cppForm, UhtClass referencedClass, EPropertyFlags extraFlags)
```

Границы Ctags · строки 46–51

```
49 Обновляет PropertyCaps операцией |= с UhtPropertyCaps.RequiresNullConstructorArg | UhtPropertyCaps.CanBeInstanced | UhtPropertyCaps.CanExposeOnSpawn | UhtPropertyCaps.IsParameterSupportedByBlueprint | UhtPropertyCaps.IsMemberSupportedByBlueprint | UhtPropertyCaps.SupportsRigVM
```

<a id="sym-18377"></a>

## UhtObjectProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtObjectProperty.cs, строка 58 · method

```
UhtObjectProperty(UhtInputCacheReader reader, UhtType outer)
```

Границы Ctags · строки 58–60

```
59 Пустое тело функции.
```

<a id="sym-18378"></a>

## Write

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtObjectProperty.cs, строка 66 · method

```
Write(UhtInputCacheWriter writer)
```

AST · строки 66–69

```
68 Вызывает base.Write(writer)
```

<a id="sym-18379"></a>

## ResolveSelf

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtObjectProperty.cs, строка 72 · method

```
ResolveSelf(UhtResolvePhase phase)
```

AST · строки 72–86

```
74 Объявляет — bool results = base.ResolveSelf(phase);
75 Выбор ветви — switch (phase)
76   Операция — { case UhtResolvePhase.Final: if (Class.HierarchyHasAnyClassFlags(EClassFlags.DefaultToInstanced)) { PropertyFlags |= EPropertyFlags.InstancedReference; MetaData.Add(UhtNames.EditInline, true); } break; }
85 Возвращает results
```

<a id="sym-18380"></a>

## ScanForInstancedReferenced

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtObjectProperty.cs, строка 89 · method

```
ScanForInstancedReferenced(bool deepScan)
```

AST · строки 89–92

```
91 Возвращает Class.HierarchyHasAnyClassFlags(EClassFlags.DefaultToInstanced)
```

<a id="sym-18381"></a>

## AppendText

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtObjectProperty.cs, строка 95 · method

```
AppendText(StringBuilder builder, UhtPropertyTextType textType, bool isTemplateArgument)
```

AST · строки 95–153

```
97 Выбор ветви — switch (textType)
98   Операция — { case UhtPropertyTextType.GetterSetterArg: if (isTemplateArgument) { AppendTemplateType(builder); } else { builder.Append(Class.Namespace.FullSourceName).Append(Class.SourceName).Append('*'); } break; case UhtPropertyTextType.FunctionThunkRetVal: if (isTemplateArgument) { AppendTemplateType(builder); } else { if (PropertyFlags.HasAnyFlags(EPropertyFlags.ConstParm)) { builder.Append("const "); } AppendTemplateType(builder); } break; case UhtPropertyTextType.FunctionThunkParameterArrayType: AppendTemplateType(builder); break; case UhtPropertyTextType.FunctionThunkParameterArgType: if (isTemplateArgument) { AppendTemplateType(builder); } else if (CppForm == UhtObjectCppForm.TInterfaceInstance) { builder.Append(Class.Namespace.FullSourceName).AppendClassSourceNameOrInterfaceProxyName(ReferencedClass); } else { builder.Append(Class.Namespace.FullSourceName).Append(Class.SourceName); } break; case UhtPropertyTextType.VerseMangledType: AppendVerseMangledType(builder, ReferencedClass); break; default: AppendTemplateType(builder); break; }
152 Возвращает builder
```

<a id="sym-18382"></a>

## AppendParamsDefExtra

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtObjectProperty.cs, строка 156 · method

```
AppendParamsDefExtra(StringBuilder builder, IUhtPropertyMemberContext context, UhtCppIdentifier identifier)
```

AST · строки 156–159

```
158 Возвращает AppendParamsDefRef(builder, context, Class, Exporters.CodeGen.UhtSingletonType.Unregistered)
```

<a id="sym-18383"></a>

## AppendConstInitDefExtra

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtObjectProperty.cs, строка 162 · method

```
AppendConstInitDefExtra(StringBuilder builder, IUhtPropertyMemberContext context, UhtCppIdentifier identifier)
```

AST · строки 162–165

```
164 Возвращает builder.Append($"{ConstInitSingletonRef(context, Class, true)}, ")
```

<a id="sym-18384"></a>

## AppendNullConstructorArg

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtObjectProperty.cs, строка 168 · method

```
AppendNullConstructorArg(StringBuilder builder, bool isInitializer)
```

AST · строки 168–172

```
170 Вызывает builder.Append("NULL")
171 Возвращает builder
```

<a id="sym-18385"></a>

## IsSameType

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtObjectProperty.cs, строка 175 · method

```
IsSameType(UhtProperty other)
```

AST · строки 175–182

```
177 Если other is UhtObjectProperty otherObject
179   Возвращает CppForm.GetSameTypeCppForm() == otherObject.CppForm.GetSameTypeCppForm() && Class == otherObject.Class && MetaClass == otherObject.MetaClass
181 Возвращает false
```

<a id="sym-18386"></a>

## Validate

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtObjectProperty.cs, строка 185 · method

```
Validate(UhtStruct outerStruct, UhtProperty outermostProperty, UhtValidationOptions options)
```

AST · строки 185–202

```
187 Вызывает base.Validate(outerStruct, outermostProperty, options)
191 Если PropertyCategory != UhtPropertyCategory.Member && (CppForm == UhtObjectCppForm.TObjectPtrObject || CppForm == UhtObjectCppForm.TObjectPtrClass)
194   Если !options.HasAnyFlags(UhtValidationOptions.IsKey) || !outerStruct.SourceName.Equals("GetMappingContexts", StringComparison.Ordinal) || outerStruct.Outer == null || !outerStruct.Outer.SourceName.Equals("UPlayerMappableInputConfig", StringComparison.Ordinal)
199     Вызывает outerStruct.LogError("UFunctions cannot take a TObjectPtr as a function parameter or return value.")
```

<a id="sym-18387"></a>

## ValidateMember

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtObjectProperty.cs, строка 205 · method

```
ValidateMember(UhtStruct structObj, UhtValidationOptions options)
```

AST · строки 205–212

```
207 Вызывает base.ValidateMember(structObj, options)
208 Если Class.NativeInterface != null && (CppForm == UhtObjectCppForm.TObjectPtrObject || CppForm == UhtObjectCppForm.TObjectPtrClass)
210   Вызывает this.LogError($"UPROPERTY pointers cannot be interfaces - did you mean TScriptInterface<{Class.Namespace.FullSourceName}{Class.SourceName}>?")
```

<a id="sym-18388"></a>

## IsValidForObjectProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtObjectPropertyBase.cs, строка 118 · method

```
IsValidForObjectProperty(this UhtObjectCppForm cppForm)
```

AST · строки 118–145

```
120 Выбор ветви — switch (cppForm)
121   Операция — { case UhtObjectCppForm.NativeObject: case UhtObjectCppForm.TObjectPtrObject: case UhtObjectCppForm.TSoftObjectPtr: case UhtObjectCppForm.TInterfaceInstance: return true; case UhtObjectCppForm.NativeClass: case UhtObjectCppForm.TObjectPtrClass: case UhtObjectCppForm.TSoftClassPtr: case UhtObjectCppForm.TSubclassOf: case UhtObjectCppForm.VerseType: case UhtObjectCppForm.VerseSubtype: case UhtObjectCppForm.VerseCastableType: case UhtObjectCppForm.VerseCastableSubtype: case UhtObjectCppForm.VerseConcreteType: case UhtObjectCppForm.VerseConcreteSubtype: case UhtObjectCppForm.VerseCastableConcreteType: case UhtObjectCppForm.VerseCastableConcreteSubtype: return false; default: throw new NotImplementedException(); }
```

<a id="sym-18389"></a>

## IsValidForClassProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtObjectPropertyBase.cs, строка 153 · method

```
IsValidForClassProperty(this UhtObjectCppForm cppForm)
```

AST · строки 153–180

```
155 Выбор ветви — switch (cppForm)
156   Операция — { case UhtObjectCppForm.NativeClass: case UhtObjectCppForm.TObjectPtrClass: case UhtObjectCppForm.TSoftClassPtr: case UhtObjectCppForm.TSubclassOf: return true; case UhtObjectCppForm.NativeObject: case UhtObjectCppForm.TObjectPtrObject: case UhtObjectCppForm.TSoftObjectPtr: case UhtObjectCppForm.TInterfaceInstance: case UhtObjectCppForm.VerseType: case UhtObjectCppForm.VerseSubtype: case UhtObjectCppForm.VerseCastableType: case UhtObjectCppForm.VerseCastableSubtype: case UhtObjectCppForm.VerseConcreteType: case UhtObjectCppForm.VerseConcreteSubtype: case UhtObjectCppForm.VerseCastableConcreteType: case UhtObjectCppForm.VerseCastableConcreteSubtype: return false; default: throw new NotImplementedException(); }
```

<a id="sym-18390"></a>

## IsValidForVerseClassProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtObjectPropertyBase.cs, строка 188 · method

```
IsValidForVerseClassProperty(this UhtObjectCppForm cppForm)
```

AST · строки 188–215

```
190 Выбор ветви — switch (cppForm)
191   Операция — { case UhtObjectCppForm.VerseType: case UhtObjectCppForm.VerseSubtype: case UhtObjectCppForm.VerseCastableType: case UhtObjectCppForm.VerseCastableSubtype: case UhtObjectCppForm.VerseConcreteType: case UhtObjectCppForm.VerseConcreteSubtype: case UhtObjectCppForm.VerseCastableConcreteType: case UhtObjectCppForm.VerseCastableConcreteSubtype: return true; case UhtObjectCppForm.NativeClass: case UhtObjectCppForm.TObjectPtrClass: case UhtObjectCppForm.TSoftClassPtr: case UhtObjectCppForm.TSubclassOf: case UhtObjectCppForm.NativeObject: case UhtObjectCppForm.TObjectPtrObject: case UhtObjectCppForm.TSoftObjectPtr: case UhtObjectCppForm.TInterfaceInstance: return false; default: throw new NotImplementedException(); }
```

<a id="sym-18391"></a>

## GetSameTypeCppForm

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtObjectPropertyBase.cs, строка 222 · method

```
GetSameTypeCppForm(this UhtObjectCppForm cppForm)
```

AST · строки 222–249

```
224 Выбор ветви — switch (cppForm)
225   Операция — { case UhtObjectCppForm.NativeObject: case UhtObjectCppForm.NativeClass: case UhtObjectCppForm.TObjectPtrObject: case UhtObjectCppForm.TObjectPtrClass: return UhtObjectCppForm.NativeObject; case UhtObjectCppForm.TSoftObjectPtr: case UhtObjectCppForm.TSoftClassPtr: case UhtObjectCppForm.TInterfaceInstance: case UhtObjectCppForm.TSubclassOf: case UhtObjectCppForm.VerseType: case UhtObjectCppForm.VerseSubtype: case UhtObjectCppForm.VerseCastableType: case UhtObjectCppForm.VerseCastableSubtype: case UhtObjectCppForm.VerseConcreteType: case UhtObjectCppForm.VerseConcreteSubtype: case UhtObjectCppForm.VerseCastableConcreteType: case UhtObjectCppForm.VerseCastableConcreteSubtype: return cppForm; default: throw new NotImplementedException(); }
```

<a id="sym-18392"></a>

## NeedsWhereClause

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtObjectPropertyBase.cs, строка 256 · method

```
NeedsWhereClause(this UhtObjectCppForm cppForm)
```

AST · строки 256–283

```
258 Выбор ветви — switch (cppForm)
259   Операция — { case UhtObjectCppForm.NativeObject: case UhtObjectCppForm.NativeClass: case UhtObjectCppForm.TObjectPtrObject: case UhtObjectCppForm.TObjectPtrClass: case UhtObjectCppForm.TSoftObjectPtr: case UhtObjectCppForm.TSoftClassPtr: case UhtObjectCppForm.TInterfaceInstance: case UhtObjectCppForm.TSubclassOf: return false; case UhtObjectCppForm.VerseType: case UhtObjectCppForm.VerseSubtype: case UhtObjectCppForm.VerseCastableType: case UhtObjectCppForm.VerseCastableSubtype: case UhtObjectCppForm.VerseConcreteType: case UhtObjectCppForm.VerseConcreteSubtype: case UhtObjectCppForm.VerseCastableConcreteType: case UhtObjectCppForm.VerseCastableConcreteSubtype: return true; default: throw new NotImplementedException(); }
```

<a id="sym-18393"></a>

## GetCodeGenParamsStruct

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtObjectPropertyBase.cs, строка 291 · method

```
GetCodeGenParamsStruct(this UhtObjectCppForm cppForm)
```

AST · строки 291–324

```
293 Возвращает cppForm switch { UhtObjectCppForm.NativeClass or UhtObjectCppForm.TObjectPtrClass or UhtObjectCppForm.TSubclassOf => "FClassPropertyParams", UhtObjectCppForm.VerseType or UhtObjectCppForm.VerseSubtype or UhtObjectCppForm.VerseCastableType or UhtObjectCppForm.VerseCastableSubtype or UhtObjectCppForm.VerseConcreteType or UhtObjectCppForm.VerseConcreteSubtype or UhtObjectCppForm.VerseCastableConcreteType or UhtObjectCppForm.VerseCastableConcreteSubtype => "FVerseClassPropertyParams", UhtObjectCppForm.NativeObject or UhtObjectCppForm.TObjectPtrObject or UhtObjectCppForm.TInterfaceInstance => "FObjectPropertyParams", UhtObjectCppForm.TSoftObjectPtr => "FSoftObjectPropertyParams", UhtObjectCppForm.TSoftClassPtr => "FSoftClassPropertyParams", _ => throw new NotImplementedException(), }
```

<a id="sym-18394"></a>

## GetCodeGenParamsFlags

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtObjectPropertyBase.cs, строка 332 · method

```
GetCodeGenParamsFlags(this UhtObjectCppForm cppForm)
```

AST · строки 332–369

```
334 Возвращает cppForm switch { UhtObjectCppForm.NativeClass or UhtObjectCppForm.TSubclassOf => "UECodeGen_Private::EPropertyGenFlags::Class", UhtObjectCppForm.TObjectPtrClass => "UECodeGen_Private::EPropertyGenFlags::Class | UECodeGen_Private::EPropertyGenFlags::ObjectPtr", UhtObjectCppForm.VerseType or UhtObjectCppForm.VerseSubtype or UhtObjectCppForm.VerseCastableType or UhtObjectCppForm.VerseCastableSubtype or UhtObjectCppForm.VerseConcreteType or UhtObjectCppForm.VerseConcreteSubtype or UhtObjectCppForm.VerseCastableConcreteType or UhtObjectCppForm.VerseCastableConcreteSubtype => "UECodeGen_Private::EPropertyGenFlags::VerseType", UhtObjectCppForm.NativeObject or UhtObjectCppForm.TInterfaceInstance => "UECodeGen_Private::EPropertyGenFlags::Object", UhtObjectCppForm.TObjectPtrObject => "UECodeGen_Private::EPropertyGenFlags::Object | UECodeGen_Private::EPropertyGenFlags::ObjectPtr", UhtObjectCppForm.TSoftObjectPtr => "UECodeGen_Private::EPropertyGenFlags::SoftObject", UhtObjectCppForm.TSoftClassPtr => "UECodeGen_Private::EPropertyGenFlags::SoftClass", _ => throw new NotImplementedException(), }
```

<a id="sym-18395"></a>

## GetPGetMacroText

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtObjectPropertyBase.cs, строка 377 · method

```
GetPGetMacroText(this UhtObjectCppForm cppForm)
```

AST · строки 377–428

```
379 Выбор ветви — switch (cppForm)
380   Операция — { case UhtObjectCppForm.NativeObject: case UhtObjectCppForm.NativeClass: return "OBJECT"; case UhtObjectCppForm.TObjectPtrObject: case UhtObjectCppForm.TObjectPtrClass: return "OBJECTPTR"; case UhtObjectCppForm.TSoftObjectPtr: return "SOFTOBJECT"; case UhtObjectCppForm.TSoftClassPtr: return "SOFTCLASS"; case UhtObjectCppForm.TSubclassOf: return "OBJECT"; case UhtObjectCppForm.VerseType: return "VERSETYPE"; case UhtObjectCppForm.VerseSubtype: return "VERSESUBTYPE"; case UhtObjectCppForm.VerseCastableType: return "VERSECASTABLETYPE"; case UhtObjectCppForm.VerseCastableSubtype: return "VERSECASTABLESUBTYPE"; case UhtObjectCppForm.VerseConcreteType: return "VERSECONCRETETYPE"; case UhtObjectCppForm.VerseConcreteSubtype: return "VERSECONCRETESUBTYPE"; case UhtObjectCppForm.VerseCastableConcreteType: return "VERSECASTABLECONCRETETYPE"; case UhtObjectCppForm.VerseCastableConcreteSubtype: return "VERSECASTABLECONCRETESUBTYPE"; case UhtObjectCppForm.TInterfaceInstance: return "INTERFACEINSTANCE"; default: throw new NotImplementedException(); }
```

<a id="sym-18396"></a>

## GetPGetArgumentType

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtObjectPropertyBase.cs, строка 436 · method

```
GetPGetArgumentType(this UhtObjectCppForm cppForm)
```

AST · строки 436–463

```
438 Выбор ветви — switch (cppForm)
439   Операция — { case UhtObjectCppForm.VerseType: case UhtObjectCppForm.VerseCastableType: case UhtObjectCppForm.VerseConcreteType: case UhtObjectCppForm.VerseCastableConcreteType: return UhtPGetArgumentType.None; case UhtObjectCppForm.NativeObject: case UhtObjectCppForm.NativeClass: case UhtObjectCppForm.TObjectPtrObject: case UhtObjectCppForm.TObjectPtrClass: case UhtObjectCppForm.TSoftObjectPtr: case UhtObjectCppForm.TSoftClassPtr: case UhtObjectCppForm.TSubclassOf: case UhtObjectCppForm.VerseSubtype: case UhtObjectCppForm.VerseCastableSubtype: case UhtObjectCppForm.VerseConcreteSubtype: case UhtObjectCppForm.VerseCastableConcreteSubtype: case UhtObjectCppForm.TInterfaceInstance: return UhtPGetArgumentType.TypeText; default: throw new NotImplementedException(); }
```

<a id="sym-18397"></a>

## GetPGetPassAsNoPtr

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtObjectPropertyBase.cs, строка 471 · method

```
GetPGetPassAsNoPtr(this UhtObjectCppForm cppForm)
```

AST · строки 471–498

```
473 Выбор ветви — switch (cppForm)
474   Операция — { case UhtObjectCppForm.NativeObject: case UhtObjectCppForm.NativeClass: case UhtObjectCppForm.TObjectPtrObject: case UhtObjectCppForm.TObjectPtrClass: case UhtObjectCppForm.TSoftObjectPtr: case UhtObjectCppForm.TSoftClassPtr: case UhtObjectCppForm.TInterfaceInstance: case UhtObjectCppForm.VerseType: case UhtObjectCppForm.VerseSubtype: case UhtObjectCppForm.VerseCastableType: case UhtObjectCppForm.VerseCastableSubtype: case UhtObjectCppForm.VerseConcreteType: case UhtObjectCppForm.VerseConcreteSubtype: case UhtObjectCppForm.VerseCastableConcreteType: case UhtObjectCppForm.VerseCastableConcreteSubtype: return false; case UhtObjectCppForm.TSubclassOf: return true; default: throw new NotImplementedException(); }
```

<a id="sym-18398"></a>

## InitializeProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtObjectPropertyBase.cs, строка 505 · method

```
InitializeProperty(this UhtObjectCppForm cppForm, UhtObjectPropertyBase property)
```

AST · строки 505–562

```
507 Выбор ветви — switch (cppForm)
508   Операция — { case UhtObjectCppForm.NativeObject: return (property.ReferencedClass, null); case UhtObjectCppForm.NativeClass: return (property.ReferencedClass, property.Session.UObject); case UhtObjectCppForm.TObjectPtrObject: property.PropertyFlags |= EPropertyFlags.TObjectPtr | EPropertyFlags.UObjectWrapper; property.PropertyCaps |= UhtPropertyCaps.PassCppArgsByRef; return (property.ReferencedClass, null); case UhtObjectCppForm.TObjectPtrClass: property.PropertyFlags |= EPropertyFlags.TObjectPtr | EPropertyFlags.UObjectWrapper; property.PropertyCaps |= UhtPropertyCaps.PassCppArgsByRef; return (property.ReferencedClass, property.Session.UObject); case UhtObjectCppForm.TSoftObjectPtr: property.PropertyFlags |= EPropertyFlags.UObjectWrapper; return (property.ReferencedClass, null); case UhtObjectCppForm.TSoftClassPtr: property.PropertyFlags |= EPropertyFlags.UObjectWrapper; return (property.Session.UClass, property.ReferencedClass); case UhtObjectCppForm.TInterfaceInstance: property.PropertyCaps |= UhtPropertyCaps.SupportsVerse; property.MetaData.Add("ObjectMustImplement", property.ReferencedClass.PathName); return (property.Session.UObject, null); case UhtObjectCppForm.VerseType: case UhtObjectCppForm.VerseSubtype: case UhtObjectCppForm.VerseCastableType: case UhtObjectCppForm.VerseCastableSubtype: case UhtObjectCppForm.VerseConcreteType: case UhtObjectCppForm.VerseConcreteSubtype: case UhtObjectCppForm.VerseCastableConcreteType: case UhtObjectCppForm.VerseCastableConcreteSubtype: property.PropertyCaps |= UhtPropertyCaps.SupportsVerse; property.MetaData.Add("AllowAbstract", "True"); if (property.ReferencedClass.ClassType == UhtClassType.Interface) { property.MetaData.Add("MustImplement", property.ReferencedClass.PathName); return (property.Session.UClass, property.Session.UObject); } return (property.Session.UClass, property.ReferencedClass); case UhtObjectCppForm.TSubclassOf: property.PropertyFlags |= EPropertyFlags.UObjectWrapper; return (property.Session.UClass, property.ReferencedClass); default: throw new NotImplementedException(); }
```

<a id="sym-18399"></a>

## UhtNoValidateConstruct

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtObjectPropertyBase.cs, строка 569 · method

```
UhtNoValidateConstruct()
```

Границы Ctags · строки 569–569

```
569 Пустое тело функции.
```

<a id="sym-18400"></a>

## UhtObjectPropertyBase

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtObjectPropertyBase.cs, строка 631 · method

```
UhtObjectPropertyBase(UhtNoValidateConstruct _, UhtPropertySettings propertySettings, UhtObjectCppForm cppForm, UhtClass referencedClass, EPropertyFlags extraFlags = EPropertyFlags.None)
```

Границы Ctags · строки 631–660

```
633 Записывает в CppForm значение cppForm
634 Записывает в ReferencedClass значение referencedClass
635 Обновляет PropertyFlags операцией |= с extraFlags
638 Записывает в (Class, MetaClass) значение CppForm.InitializeProperty(this)
645 Если propertySettings.PropertyCategory != UhtPropertyCategory.Member && Class.ClassFlags.HasAnyFlags(EClassFlags.Const) && !propertySettings.Options.HasAnyFlags(UhtPropertyOptions.NoAutoConst)
647   Обновляет PropertyFlags операцией |= с EPropertyFlags.ConstParm
650 Если PropertyExportFlags.HasAnyFlags(UhtPropertyExportFlags.TNonNullPtr)
652   Обновляет PropertyCaps операцией |= с UhtPropertyCaps.SupportsVerse
655 Обновляет PropertyCaps операцией &= с ~(UhtPropertyCaps.CanHaveConfig)
656 Если Session.Config!.AreRigVMUObjectPropertiesEnabled
658   Обновляет PropertyCaps операцией |= с UhtPropertyCaps.SupportsRigVM
```

<a id="sym-18401"></a>

## UhtObjectPropertyBase

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtObjectPropertyBase.cs, строка 667 · method

```
UhtObjectPropertyBase(UhtInputCacheReader reader, UhtType outer)
```

Границы Ctags · строки 667–673

```
669 Записывает в ReferencedClass значение (reader.ReadType() as UhtClass)!
670 Записывает в Class значение (reader.ReadType() as UhtClass)!
671 Записывает в MetaClass значение reader.ReadType() as UhtClass
672 Записывает в CppForm значение (UhtObjectCppForm)reader.ReadUInt8()
```

<a id="sym-18402"></a>

## Write

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtObjectPropertyBase.cs, строка 679 · method

```
Write(UhtInputCacheWriter writer)
```

AST · строки 679–686

```
681 Вызывает base.Write(writer)
682 Вызывает writer.WriteType(ReferencedClass)
683 Вызывает writer.WriteType(Class)
684 Вызывает writer.WriteType(MetaClass)
685 Вызывает writer.WriteUInt8((byte)CppForm)
```

<a id="sym-18403"></a>

## ResolveSelf

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtObjectPropertyBase.cs, строка 689 · method

```
ResolveSelf(UhtResolvePhase phase)
```

AST · строки 689–702

```
691 Объявляет — bool results = base.ResolveSelf(phase);
692 Выбор ветви — switch (phase)
693   Операция — { case UhtResolvePhase.Final: if (Class.HierarchyHasAnyClassFlags(EClassFlags.DefaultToInstanced)) { PropertyFlags |= (EPropertyFlags.InstancedReference | EPropertyFlags.ExportObject) & ~DisallowPropertyFlags; } break; }
701 Возвращает results
```

<a id="sym-18404"></a>

## ScanForInstancedReferenced

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtObjectPropertyBase.cs, строка 705 · method

```
ScanForInstancedReferenced(bool deepScan)
```

AST · строки 705–708

```
707 Возвращает !DisallowPropertyFlags.HasAnyFlags(EPropertyFlags.InstancedReference) && Class.HierarchyHasAnyClassFlags(EClassFlags.DefaultToInstanced)
```

<a id="sym-18405"></a>

## CollectReferencesInternal

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtObjectPropertyBase.cs, строка 711 · method

```
CollectReferencesInternal(IUhtReferenceCollector collector, bool addForwardDeclarations, bool isTemplateProperty)
```

AST · строки 711–720

```
713 Вызывает base.CollectReferencesInternal(collector, addForwardDeclarations, isTemplateProperty)
714 Вызывает collector.AddObjectReference(Class, UhtSingletonType.Unregistered)
715 Вызывает collector.AddObjectReference(MetaClass, UhtSingletonType.Unregistered)
716 Если addForwardDeclarations
718   Вызывает collector.AddForwardDeclaration(Class)
```

<a id="sym-18406"></a>

## EnumerateReferencedTypes

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtObjectPropertyBase.cs, строка 723 · method

```
EnumerateReferencedTypes()
```

AST · строки 723–730

```
725 Передаёт управление итератору — yield return Class;
726 Если MetaClass != null
728   Передаёт управление итератору — yield return MetaClass;
```

<a id="sym-18407"></a>

## SanitizeDefaultValue

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtObjectPropertyBase.cs, строка 733 · method

```
SanitizeDefaultValue(IUhtTokenReader defaultValueReader, StringBuilder innerDefaultValue)
```

AST · строки 733–749

```
735 Если defaultValueReader.TryOptional("NULL") || defaultValueReader.TryOptional("nullptr") || (defaultValueReader.TryOptionalConstInt(out int value) && value == 0)
739   Вызывает innerDefaultValue.Append("None")
740   Возвращает true
742 Если defaultValueReader.TryOptional("{")
744   Вызывает defaultValueReader.Require("}")
745   Вызывает innerDefaultValue.Append("None")
746   Возвращает true
748 Возвращает false
```

<a id="sym-18408"></a>

## ValidateDeprecated

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtObjectPropertyBase.cs, строка 752 · method

```
ValidateDeprecated()
```

AST · строки 752–756

```
754 Вызывает ValidateDeprecatedClass(Class)
755 Вызывает ValidateDeprecatedClass(MetaClass)
```

<a id="sym-18409"></a>

## NeedsGCBarrierWhenPassedToFunctionImpl

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtObjectPropertyBase.cs, строка 766 · method

```
NeedsGCBarrierWhenPassedToFunctionImpl(UhtFunction function)
```

AST · строки 766–771

```
768 Объявляет — Type type = GetType();
769 Возвращает type == typeof(UhtObjectProperty) || (type == typeof(UhtClassProperty) && CppForm != UhtObjectCppForm.TSubclassOf)
```

<a id="sym-18410"></a>

## AppendVerseMangledType

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtObjectPropertyBase.cs, строка 779 · method

```
AppendVerseMangledType(StringBuilder builder, UhtClass type)
```

AST · строки 779–809

```
781 Выбор ветви — switch (CppForm)
782   Операция — { case UhtObjectCppForm.VerseType: case UhtObjectCppForm.VerseSubtype: case UhtObjectCppForm.VerseCastableType: case UhtObjectCppForm.VerseCastableSubtype: case UhtObjectCppForm.VerseConcreteType: case UhtObjectCppForm.VerseConcreteSubtype: case UhtObjectCppForm.VerseCastableConcreteType: case UhtObjectCppForm.VerseCastableConcreteSubtype: builder.Append(SourceName); break; case UhtObjectCppForm.NativeObject: case UhtObjectCppForm.NativeClass: case UhtObjectCppForm.TObjectPtrObject: case UhtObjectCppForm.TObjectPtrClass: case UhtObjectCppForm.TSoftObjectPtr: case UhtObjectCppForm.TSoftClassPtr: case UhtObjectCppForm.TInterfaceInstance: case UhtObjectCppForm.TSubclassOf: builder.AppendVerseScopeAndName(type, UhtVerseNameMode.Default); break; default: throw new NotImplementedException(); }
808 Возвращает builder
```

<a id="sym-18411"></a>

## AppendTemplateType

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtObjectPropertyBase.cs, строка 817 · method

```
AppendTemplateType(StringBuilder builder)
```

AST · строки 817–906

```
819 Объявляет — bool isNonNullPtr = PropertyExportFlags.HasAnyFlags(UhtPropertyExportFlags.TNonNullPtr);
820 Объявляет — bool isIsWrappedType = isNonNullPtr;
821 Если isNonNullPtr
823   Вызывает builder.Append("TNonNullPtr<")
825 Выбор ветви — switch (CppForm)
826   Операция — { case UhtObjectCppForm.NativeObject: case UhtObjectCppForm.NativeClass: builder.Append(Class.Namespace.FullSourceName).Append(Class.SourceName); if (!isIsWrappedType) { builder.Append('*'); } break; case UhtObjectCppForm.TObjectPtrObject: case UhtObjectCppForm.TObjectPtrClass: builder.Append("TObjectPtr<").Append(Class.Namespace.FullSourceName).Append(Class.SourceName).Append('>'); break; case UhtObjectCppForm.TSoftObjectPtr: builder.Append("TSoftObjectPtr<").Append(Class.Namespace.FullSourceName).Append(Class.SourceName).Append('>'); break; case UhtObjectCppForm.TSoftClassPtr: builder.Append("TSoftObjectPtr<").Append(Class.Namespace.FullSourceName).Append(Class.SourceName).Append('>'); break; case UhtObjectCppForm.TSubclassOf: builder.Append("TSubclassOf<"); if (MetaClass != null) { builder.Append(MetaClass.Namespace.FullSourceName).Append(MetaClass.SourceName); } else { builder.Append("UClass"); } builder.Append('>'); break; case UhtObjectCppForm.VerseType: builder.Append("verse::type"); break; case UhtObjectCppForm.VerseSubtype: builder.Append("verse::subtype<").Append(Class.Namespace.FullSourceName).Append(Class.SourceName).Append('>'); break; case UhtObjectCppForm.VerseCastableType: builder.Append("verse::castable_type"); break; case UhtObjectCppForm.VerseCastableSubtype: builder.Append("verse::castable_subtype<").Append(Class.Namespace.FullSourceName).Append(Class.SourceName).Append('>'); break; case UhtObjectCppForm.VerseConcreteType: builder.Append("verse::concrete_type"); break; case UhtObjectCppForm.VerseConcreteSubtype: builder.Append("verse::concrete_subtype<").Append(Class.Namespace.FullSourceName).Append(Class.SourceName).Append('>'); break; case UhtObjectCppForm.VerseCastableConcreteType: builder.Append("verse::castable_concrete_type"); break; case UhtObjectCppForm.VerseCastableConcreteSubtype: builder.Append("verse::castable_concrete_subtype<").Append(Class.Namespace.FullSourceName).Append(Class.SourceName).Append('>'); break; case UhtObjectCppForm.TInterfaceInstance: builder.Append("TInterfaceInstance<").Append(ReferencedClass.Namespace.FullSourceName).AppendClassSourceNameOrInterfaceProxyName(ReferencedClass).Append('>'); break; default: throw new NotImplementedException(); }
901 Если isNonNullPtr
903   Вызывает builder.Append('>')
905 Возвращает builder
```

<a id="sym-18412"></a>

## SubclassOfProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtObjectPropertyBase.cs, строка 912 · method

```
SubclassOfProperty(UhtPropertyResolveArgs args)
```

AST · строки 912–922

```
914 Объявляет — UhtClass? metaClass = args.ParseTemplateClass();
915 Если metaClass == null
917   Возвращает null
921 Возвращает new UhtClassProperty(args.PropertySettings, UhtObjectCppForm.TSubclassOf, metaClass)
```

<a id="sym-18413"></a>

## TNonNullPtrType

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtObjectPropertyBase.cs, строка 927 · method

```
TNonNullPtrType(UhtPropertyResolveArgs args)
```

AST · строки 927–930

```
929 Возвращает args.ParseWrappedType(EPropertyFlags.NonNullable, UhtPropertyExportFlags.TNonNullPtr)
```

<a id="sym-18414"></a>

## ObjectPtrProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtObjectPropertyBase.cs, строка 935 · method

```
ObjectPtrProperty(UhtPropertyResolveArgs args)
```

AST · строки 935–950

```
937 Возвращает args.ParseTemplateObjectProperty(UhtTemplateObjectMode.Normal, (referencedClass, typeStartPos) => { args.ConditionalLogPointerUsage(args.Config.ObjectPtrMemberBehavior, "ObjectPtr", typeStartPos, null); if (referencedClass.IsChildOf(args.Session.UClass)) { // UObject specifies that there is no limiter return new UhtClassProperty(args.PropertySettings, UhtObjectCppForm.TObjectPtrClass, referencedClass); } else { return new UhtObjectProperty(args.PropertySettings, UhtObjectCppForm.TObjectPtrObject, referencedClass); } })
```

<a id="sym-18415"></a>

## VerseTypeProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtObjectPropertyBase.cs, строка 955 · method

```
VerseTypeProperty(UhtPropertyResolveArgs args)
```

AST · строки 955–958

```
957 Возвращает new UhtVerseClassProperty(args.PropertySettings, UhtObjectCppForm.VerseType, args.Session.UObject)
```

<a id="sym-18416"></a>

## VerseSubTypeProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtObjectPropertyBase.cs, строка 963 · method

```
VerseSubTypeProperty(UhtPropertyResolveArgs args)
```

AST · строки 963–969

```
965 Возвращает args.ParseTemplateObjectProperty(UhtTemplateObjectMode.Normal, (referencedClass, typeStartPos) => { return new UhtVerseClassProperty(args.PropertySettings, UhtObjectCppForm.VerseSubtype, referencedClass); })
```

<a id="sym-18417"></a>

## VerseCastableTypeProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtObjectPropertyBase.cs, строка 974 · method

```
VerseCastableTypeProperty(UhtPropertyResolveArgs args)
```

AST · строки 974–977

```
976 Возвращает new UhtVerseClassProperty(args.PropertySettings, UhtObjectCppForm.VerseCastableType, args.Session.UObject)
```

<a id="sym-18418"></a>

## VerseCastableSubtypeProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtObjectPropertyBase.cs, строка 982 · method

```
VerseCastableSubtypeProperty(UhtPropertyResolveArgs args)
```

AST · строки 982–988

```
984 Возвращает args.ParseTemplateObjectProperty(UhtTemplateObjectMode.Normal, (referencedClass, typeStartPos) => { return new UhtVerseClassProperty(args.PropertySettings, UhtObjectCppForm.VerseCastableSubtype, referencedClass); })
```

<a id="sym-18419"></a>

## VerseConcreteTypeProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtObjectPropertyBase.cs, строка 993 · method

```
VerseConcreteTypeProperty(UhtPropertyResolveArgs args)
```

AST · строки 993–996

```
995 Возвращает new UhtVerseClassProperty(args.PropertySettings, UhtObjectCppForm.VerseConcreteType, args.Session.UObject)
```

<a id="sym-18420"></a>

## VerseConcreteSubtypeProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtObjectPropertyBase.cs, строка 1001 · method

```
VerseConcreteSubtypeProperty(UhtPropertyResolveArgs args)
```

AST · строки 1001–1007

```
1003 Возвращает args.ParseTemplateObjectProperty(UhtTemplateObjectMode.Normal, (referencedClass, typeStartPos) => { return new UhtVerseClassProperty(args.PropertySettings, UhtObjectCppForm.VerseConcreteSubtype, referencedClass); })
```

<a id="sym-18421"></a>

## VerseCastableConcreteTypeProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtObjectPropertyBase.cs, строка 1012 · method

```
VerseCastableConcreteTypeProperty(UhtPropertyResolveArgs args)
```

AST · строки 1012–1015

```
1014 Возвращает new UhtVerseClassProperty(args.PropertySettings, UhtObjectCppForm.VerseCastableConcreteType, args.Session.UObject)
```

<a id="sym-18422"></a>

## VerseCastableConcreteSubtypeProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtObjectPropertyBase.cs, строка 1020 · method

```
VerseCastableConcreteSubtypeProperty(UhtPropertyResolveArgs args)
```

AST · строки 1020–1026

```
1022 Возвращает args.ParseTemplateObjectProperty(UhtTemplateObjectMode.Normal, (referencedClass, typeStartPos) => { return new UhtVerseClassProperty(args.PropertySettings, UhtObjectCppForm.VerseCastableConcreteSubtype, referencedClass); })
```

<a id="sym-18423"></a>

## TInterfaceInstanceProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtObjectPropertyBase.cs, строка 1031 · method

```
TInterfaceInstanceProperty(UhtPropertyResolveArgs args)
```

AST · строки 1031–1037

```
1033 Возвращает args.ParseTemplateObjectProperty(UhtTemplateObjectMode.NativeInterfaceProxy, (referencedClass, typeStartPos) => { return new UhtObjectProperty(args.PropertySettings, UhtObjectCppForm.TInterfaceInstance, referencedClass); })
```

<a id="sym-18424"></a>

## UhtOptionalProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtOptionalProperty.cs, строка 46 · method

```
UhtOptionalProperty(UhtPropertySettings propertySettings, UhtProperty value)
```

Границы Ctags · строки 46–66

```
49 Обновляет PropertyFlags операцией |= с ValueProperty.PropertyFlags & (EPropertyFlags.UObjectWrapper | EPropertyFlags.TObjectPtr)
51 Если ValueProperty.MetaData.ContainsKey(UhtNames.NativeConst)
53   Вызывает MetaData.Add(UhtNames.NativeConstTemplateArg, "")
54   Вызывает ValueProperty.MetaData.Remove(UhtNames.NativeConst)
57 Обновляет PropertyCaps операцией |= с UhtPropertyCaps.PassCppArgsByRef | UhtPropertyCaps.SupportsVerse
58 Обновляет PropertyCaps операцией &= с ~(UhtPropertyCaps.CanBeContainerKey)
59 Вызывает UpdateCaps()
61 Записывает в ValueProperty.SourceName значение SourceName
62 Записывает в ValueProperty.EngineName значение EngineName
63 Записывает в ValueProperty.PropertyFlags значение (ValueProperty.PropertyFlags & EPropertyFlags.PropagateKeepInInner) | (PropertyFlags & EPropertyFlags.PropagateToOptionalInner)
64 Записывает в ValueProperty.Outer значение this
65 Вызывает ValueProperty.MetaData.Clear()
```

<a id="sym-18425"></a>

## UhtOptionalProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtOptionalProperty.cs, строка 73 · method

```
UhtOptionalProperty(UhtInputCacheReader reader, UhtType outer)
```

Границы Ctags · строки 73–75

```
74 Пустое тело функции.
```

<a id="sym-18426"></a>

## Write

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtOptionalProperty.cs, строка 81 · method

```
Write(UhtInputCacheWriter writer)
```

AST · строки 81–84

```
83 Вызывает base.Write(writer)
```

<a id="sym-18427"></a>

## ResolveSelf

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtOptionalProperty.cs, строка 87 · method

```
ResolveSelf(UhtResolvePhase phase)
```

AST · строки 87–102

```
89 Объявляет — bool results = base.ResolveSelf(phase);
90 Выбор ветви — switch (phase)
91   Операция — { case UhtResolvePhase.Final: PropertyFlags |= ResolveAndReturnNewFlags(ValueProperty, phase); MetaData.Add(ValueProperty.MetaData); ValueProperty.PropertyFlags = (ValueProperty.PropertyFlags & EPropertyFlags.PropagateKeepInInner) | (PropertyFlags & EPropertyFlags.PropagateToOptionalInner); ValueProperty.MetaData.Clear(); PropagateFlagsFromInnerAndHandlePersistentInstanceMetadata(this, MetaData, ValueProperty); UpdateCaps(); break; }
101 Возвращает results
```

<a id="sym-18428"></a>

## UpdateCaps

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtOptionalProperty.cs, строка 104 · method

```
UpdateCaps()
```

AST · строки 104–112

```
106 Обновляет PropertyCaps операцией &= с ~(UhtPropertyCaps.IsParameterSupportedByBlueprint | UhtPropertyCaps.IsMemberSupportedByBlueprint | UhtPropertyCaps.CanExposeOnSpawn)
107 Обновляет PropertyCaps операцией |= с ValueProperty.PropertyCaps & UhtPropertyCaps.CanExposeOnSpawn
108 Если ValueProperty.PropertyCaps.HasAnyFlags(UhtPropertyCaps.IsParameterSupportedByBlueprint)
110   Обновляет PropertyCaps операцией |= с UhtPropertyCaps.IsParameterSupportedByBlueprint | UhtPropertyCaps.IsMemberSupportedByBlueprint
```

<a id="sym-18429"></a>

## EnumerateReferencedTypes

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtOptionalProperty.cs, строка 115 · method

```
EnumerateReferencedTypes()
```

AST · строки 115–121

```
117 Перебор — foreach (UhtType type in ValueProperty.EnumerateReferencedTypes())
119   Передаёт управление итератору — yield return type;
```

<a id="sym-18430"></a>

## AppendText

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtOptionalProperty.cs, строка 124 · method

```
AppendText(StringBuilder builder, UhtPropertyTextType textType, bool isTemplateArgument)
```

AST · строки 124–150

```
126 Выбор ветви — switch (textType)
127   Операция — { case UhtPropertyTextType.SparseShort: builder.Append("TOptional"); break; case UhtPropertyTextType.FunctionThunkParameterArgType: builder.AppendFunctionThunkParameterArrayType(ValueProperty, true); break; case UhtPropertyTextType.VerseMangledType: builder.Append('?'); if (PropertyExportFlags.HasAnyFlags(UhtPropertyExportFlags.VerseNamed)) { builder.Append($"{VerseName}:"); } builder.AppendPropertyVerseMangledType(ValueProperty); break; default: builder.Append("TOptional<").AppendPropertyText(ValueProperty, textType, true).Append('>'); break; }
149 Возвращает builder
```

<a id="sym-18431"></a>

## EnumerateChildProperties

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtOptionalProperty.cs, строка 153 · method

```
EnumerateChildProperties(UhtCppIdentifier identifier, UhtChildPropertyOrder order)
```

AST · строки 153–156

```
155 Передаёт управление итератору — yield return new(ValueProperty, identifier.AppendSuffix("_Inner"), "0");
```

<a id="sym-18432"></a>

## AppendObjectHashes

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtOptionalProperty.cs, строка 159 · method

```
AppendObjectHashes(StringBuilder builder, int startingLength, IUhtPropertyMemberContext context)
```

AST · строки 159–162

```
161 Вызывает ValueProperty.AppendObjectHashes(builder, startingLength, context)
```

<a id="sym-18433"></a>

## AppendNullConstructorArg

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtOptionalProperty.cs, строка 165 · method

```
AppendNullConstructorArg(StringBuilder builder, bool isInitializer)
```

AST · строки 165–169

```
167 Вызывает builder.AppendPropertyText(this, UhtPropertyTextType.Construction).Append("()")
168 Возвращает builder
```

<a id="sym-18434"></a>

## SanitizeDefaultValue

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtOptionalProperty.cs, строка 172 · method

```
SanitizeDefaultValue(IUhtTokenReader defaultValueReader, StringBuilder innerDefaultValue)
```

AST · строки 172–175

```
174 Возвращает false
```

<a id="sym-18435"></a>

## ValidateFunctionArgument

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtOptionalProperty.cs, строка 178 · method

```
ValidateFunctionArgument(UhtFunction function, UhtValidationOptions options)
```

AST · строки 178–192

```
180 Вызывает base.ValidateFunctionArgument(function, options)
182 Если function.FunctionFlags.HasAnyFlags(EFunctionFlags.Net)
184   Если !function.FunctionFlags.HasAnyFlags(EFunctionFlags.NetRequest)
186     Если RefQualifier != UhtPropertyRefQualifier.ConstRef && !IsStaticArray
188       Вызывает this.LogError("Replicated TOptional parameters must be passed by const reference")
```

<a id="sym-18436"></a>

## Validate

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtOptionalProperty.cs, строка 195 · method

```
Validate(UhtStruct outerStruct, UhtProperty outermostProperty, UhtValidationOptions options)
```

AST · строки 195–211

```
197 Вызывает base.Validate(outerStruct, outermostProperty, options)
199 Если PropertyFlags.HasAnyFlags(EPropertyFlags.Net)
201   Вызывает this.LogError("Replicated Optionals with MemoryImageAllocators are not yet supported")
204 Если ValueProperty is UhtStructProperty structProperty
206   Если structProperty.ScriptStruct == outerStruct
208     Вызывает this.LogError($"'Struct' recursion via optionals is unsupported for properties.")
```

<a id="sym-18437"></a>

## IsSameType

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtOptionalProperty.cs, строка 214 · method

```
IsSameType(UhtProperty other)
```

AST · строки 214–221

```
216 Если other is UhtOptionalProperty otherOptional
218   Возвращает ValueProperty.IsSameType(otherOptional.ValueProperty)
220 Возвращает false
```

<a id="sym-18438"></a>

## OptionalProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtOptionalProperty.cs, строка 226 · method

```
OptionalProperty(UhtPropertyResolveArgs args)
```

AST · строки 226–255

```
228 Объявляет — UhtPropertySettings propertySettings = args.PropertySettings;
229 Объявляет — IUhtTokenReader tokenReader = args.TokenReader;
231 Объявляет — using UhtMessageContext tokenContext = new("TOptional");
232 Если !args.SkipExpectedType()
234   Возвращает null
236 Вызывает tokenReader.Require('<')
239 Объявляет — UhtProperty? value = args.ParseTemplateParam(propertySettings.SourceName);
240 Если value == null
242   Возвращает null
245 Если !value.PropertyCaps.HasAnyFlags(UhtPropertyCaps.CanBeOptionalValue)
247   Вызывает tokenReader.LogError($"The type \'{value.GetUserFacingDecl()}\' can not be used as a value in a TOptional")
250 Вызывает tokenReader.Require('>')
254 Возвращает new UhtOptionalProperty(propertySettings, value)
```

<a id="sym-18439"></a>

## UhtSetProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtSetProperty.cs, строка 45 · method

```
UhtSetProperty(UhtPropertySettings propertySettings, UhtProperty value)
```

Границы Ctags · строки 45–59

```
48 Обновляет PropertyFlags операцией |= с ValueProperty.PropertyFlags & (EPropertyFlags.UObjectWrapper | EPropertyFlags.TObjectPtr)
50 Обновляет PropertyCaps операцией |= с UhtPropertyCaps.PassCppArgsByRef
51 Обновляет PropertyCaps операцией &= с ~(UhtPropertyCaps.CanBeContainerValue | UhtPropertyCaps.CanBeContainerKey)
52 Вызывает UpdateCaps()
54 Записывает в ValueProperty.SourceName значение SourceName
55 Записывает в ValueProperty.EngineName значение EngineName
56 Записывает в ValueProperty.PropertyFlags значение (ValueProperty.PropertyFlags & EPropertyFlags.PropagateKeepInInner) | (PropertyFlags & EPropertyFlags.PropagateToSetElement)
57 Записывает в ValueProperty.Outer значение this
58 Вызывает ValueProperty.MetaData.Clear()
```

<a id="sym-18440"></a>

## UhtSetProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtSetProperty.cs, строка 66 · method

```
UhtSetProperty(UhtInputCacheReader reader, UhtType outer)
```

Границы Ctags · строки 66–68

```
67 Пустое тело функции.
```

<a id="sym-18441"></a>

## Write

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtSetProperty.cs, строка 74 · method

```
Write(UhtInputCacheWriter writer)
```

AST · строки 74–77

```
76 Вызывает base.Write(writer)
```

<a id="sym-18442"></a>

## ResolveSelf

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtSetProperty.cs, строка 80 · method

```
ResolveSelf(UhtResolvePhase phase)
```

AST · строки 80–95

```
82 Объявляет — bool results = base.ResolveSelf(phase);
83 Выбор ветви — switch (phase)
84   Операция — { case UhtResolvePhase.Final: PropertyFlags |= ResolveAndReturnNewFlags(ValueProperty, phase); MetaData.Add(ValueProperty.MetaData); ValueProperty.MetaData.Clear(); ValueProperty.PropertyFlags = (ValueProperty.PropertyFlags & EPropertyFlags.PropagateKeepInInner) | (PropertyFlags & EPropertyFlags.PropagateToSetElement); UpdateCaps(); PropagateFlagsFromInnerAndHandlePersistentInstanceMetadata(this, MetaData, ValueProperty); break; }
94 Возвращает results
```

<a id="sym-18443"></a>

## UpdateCaps

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtSetProperty.cs, строка 97 · method

```
UpdateCaps()
```

AST · строки 97–105

```
99 Обновляет PropertyCaps операцией &= с ~(UhtPropertyCaps.IsParameterSupportedByBlueprint | UhtPropertyCaps.IsMemberSupportedByBlueprint | UhtPropertyCaps.CanExposeOnSpawn)
100 Обновляет PropertyCaps операцией |= с ValueProperty.PropertyCaps & UhtPropertyCaps.CanExposeOnSpawn
101 Если ValueProperty.PropertyCaps.HasAnyFlags(UhtPropertyCaps.IsParameterSupportedByBlueprint)
103   Обновляет PropertyCaps операцией |= с UhtPropertyCaps.IsParameterSupportedByBlueprint | UhtPropertyCaps.IsMemberSupportedByBlueprint
```

<a id="sym-18444"></a>

## EnumerateReferencedTypes

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtSetProperty.cs, строка 108 · method

```
EnumerateReferencedTypes()
```

AST · строки 108–114

```
110 Перебор — foreach (UhtType type in ValueProperty.EnumerateReferencedTypes())
112   Передаёт управление итератору — yield return type;
```

<a id="sym-18445"></a>

## AppendText

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtSetProperty.cs, строка 117 · method

```
AppendText(StringBuilder builder, UhtPropertyTextType textType, bool isTemplateArgument)
```

AST · строки 117–134

```
119 Выбор ветви — switch (textType)
120   Операция — { case UhtPropertyTextType.SparseShort: builder.Append("TSet"); break; case UhtPropertyTextType.FunctionThunkParameterArgType: builder.AppendFunctionThunkParameterArrayType(ValueProperty, true); break; default: builder.Append("TSet<").AppendPropertyText(ValueProperty, textType, true).Append('>'); break; }
133 Возвращает builder
```

<a id="sym-18446"></a>

## EnumerateChildProperties

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtSetProperty.cs, строка 137 · method

```
EnumerateChildProperties(UhtCppIdentifier identifier, UhtChildPropertyOrder order)
```

AST · строки 137–140

```
139 Передаёт управление итератору — yield return new(ValueProperty, identifier.AppendSuffix("_ElementProp"));
```

<a id="sym-18447"></a>

## AppendCommonDef

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtSetProperty.cs, строка 143 · method

```
AppendCommonDef(StringBuilder builder, IUhtPropertyMemberContext context, UhtCppIdentifier identifier, int tabs)
```

AST · строки 143–156

```
145 Если ValueProperty is UhtStructProperty structProperty
147   Вызывает builder .AppendTabs(tabs) .Append("static_assert(TModels_V<CGetTypeHashable, ") .Append(structProperty.ScriptStruct.FullyQualifiedSourceName) .Append(">, \"The structure '") .Append(structProperty.ScriptStruct.FullyQualifiedSourceName) .Append("' is used in a TSet but does not have a GetValueTypeHash defined\");\r\n")
155 Возвращает builder
```

<a id="sym-18448"></a>

## AppendConstInitDefExtra

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtSetProperty.cs, строка 159 · method

```
AppendConstInitDefExtra(StringBuilder builder, IUhtPropertyMemberContext context, UhtCppIdentifier identifier)
```

AST · строки 159–165

```
161 Вызывает base.AppendConstInitDefExtra(builder, context, identifier)
162 Вызывает builder.Append("(int32)sizeof(").AppendPropertyText(ValueProperty, UhtPropertyTextType.Generic).Append("), ")
163 Вызывает builder.Append("(int32)alignof(").AppendPropertyText(ValueProperty, UhtPropertyTextType.Generic).Append("), ")
164 Возвращает builder
```

<a id="sym-18449"></a>

## AppendObjectHashes

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtSetProperty.cs, строка 168 · method

```
AppendObjectHashes(StringBuilder builder, int startingLength, IUhtPropertyMemberContext context)
```

AST · строки 168–171

```
170 Вызывает ValueProperty.AppendObjectHashes(builder, startingLength, context)
```

<a id="sym-18450"></a>

## AppendNullConstructorArg

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtSetProperty.cs, строка 174 · method

```
AppendNullConstructorArg(StringBuilder builder, bool isInitializer)
```

AST · строки 174–178

```
176 Вызывает builder.AppendPropertyText(this, UhtPropertyTextType.Construction).Append("()")
177 Возвращает builder
```

<a id="sym-18451"></a>

## SanitizeDefaultValue

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtSetProperty.cs, строка 181 · method

```
SanitizeDefaultValue(IUhtTokenReader defaultValueReader, StringBuilder innerDefaultValue)
```

AST · строки 181–184

```
183 Возвращает false
```

<a id="sym-18452"></a>

## IsSameType

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtSetProperty.cs, строка 187 · method

```
IsSameType(UhtProperty other)
```

AST · строки 187–194

```
189 Если other is UhtSetProperty otherSet
191   Возвращает ValueProperty.IsSameType(otherSet.ValueProperty)
193 Возвращает false
```

<a id="sym-18453"></a>

## ValidateStructPropertyOkForNet

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtSetProperty.cs, строка 197 · method

```
ValidateStructPropertyOkForNet(UhtProperty referencingProperty)
```

AST · строки 197–205

```
199 Если !PropertyFlags.HasAnyFlags(EPropertyFlags.RepSkip)
201   Вызывает referencingProperty.LogError($"Sets are not supported for Replication or RPCs.  Set '{SourceName}' in '{Outer?.SourceName}'.  Origin '{referencingProperty.SourceName}'")
202   Возвращает false
204 Возвращает true
```

<a id="sym-18454"></a>

## ValidateFunctionArgument

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtSetProperty.cs, строка 208 · method

```
ValidateFunctionArgument(UhtFunction function, UhtValidationOptions options)
```

AST · строки 208–219

```
210 Вызывает base.ValidateFunctionArgument(function, options)
212 Если function.FunctionFlags.HasAnyFlags(EFunctionFlags.Net)
214   Если !function.FunctionFlags.HasAnyFlags(EFunctionFlags.NetRequest | EFunctionFlags.NetResponse)
216     Вызывает this.LogError("Sets are not supported in an RPC.")
```

<a id="sym-18455"></a>

## SetProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtSetProperty.cs, строка 224 · method

```
SetProperty(UhtPropertyResolveArgs args)
```

AST · строки 224–265

```
226 Объявляет — UhtPropertySettings propertySettings = args.PropertySettings;
227 Объявляет — IUhtTokenReader tokenReader = args.TokenReader;
229 Объявляет — using UhtMessageContext tokenContext = new("TSet");
230 Если !args.SkipExpectedType()
232   Возвращает null
234 Вызывает tokenReader.Require('<')
237 Объявляет — UhtProperty? value = args.ParseTemplateParam("Value");
238 Если value == null
240   Возвращает null
243 Если !value.PropertyCaps.HasAnyFlags(UhtPropertyCaps.CanBeContainerKey)
245   Вызывает tokenReader.LogError($"The type \'{value.GetUserFacingDecl()}\' can not be used as a key in a TSet")
248 Если propertySettings.PropertyFlags.HasAnyFlags(EPropertyFlags.Net)
250   Вызывает tokenReader.LogError("Replicated sets are not supported.")
253 Если tokenReader.TryOptional(',')
256   Объявляет — UhtToken keyFuncToken = tokenReader.GetIdentifier();
257   Выбрасывает исключение — throw new UhtException(tokenReader, $"Found '{keyFuncToken.Value}' - explicit KeyFuncs are not supported in TSet properties.");
260 Вызывает tokenReader.Require('>')
264 Возвращает new UhtSetProperty(propertySettings, value)
```

<a id="sym-18456"></a>

## UhtSoftClassProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtSoftClassProperty.cs, строка 32 · method

```
UhtSoftClassProperty(UhtPropertySettings propertySettings, UhtClass referencedClass)
```

Границы Ctags · строки 32–35

```
34 Пустое тело функции.
```

<a id="sym-18457"></a>

## UhtSoftClassProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtSoftClassProperty.cs, строка 42 · method

```
UhtSoftClassProperty(UhtInputCacheReader reader, UhtType outer)
```

Границы Ctags · строки 42–44

```
43 Пустое тело функции.
```

<a id="sym-18458"></a>

## Write

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtSoftClassProperty.cs, строка 50 · method

```
Write(UhtInputCacheWriter writer)
```

AST · строки 50–53

```
52 Вызывает base.Write(writer)
```

<a id="sym-18459"></a>

## CollectReferencesInternal

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtSoftClassProperty.cs, строка 56 · method

```
CollectReferencesInternal(IUhtReferenceCollector collector, bool addForwardDeclarations, bool isTemplateProperty)
```

AST · строки 56–64

```
58 Вызывает base.CollectReferencesInternal(collector, addForwardDeclarations, isTemplateProperty)
59 Вызывает collector.AddObjectReference(MetaClass, UhtSingletonType.Unregistered)
60 Если addForwardDeclarations && MetaClass != null
62   Вызывает collector.AddForwardDeclaration(MetaClass)
```

<a id="sym-18460"></a>

## AppendText

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtSoftClassProperty.cs, строка 67 · method

```
AppendText(StringBuilder builder, UhtPropertyTextType textType, bool isTemplateArgument)
```

AST · строки 67–76

```
69 Выбор ветви — switch (textType)
70   Операция — { default: builder.Append("TSoftClassPtr<").Append(MetaClass?.SourceName).Append("> "); break; }
75 Возвращает builder
```

<a id="sym-18461"></a>

## AppendParamsDefExtra

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtSoftClassProperty.cs, строка 79 · method

```
AppendParamsDefExtra(StringBuilder builder, IUhtPropertyMemberContext context, UhtCppIdentifier identifier)
```

AST · строки 79–82

```
81 Возвращает AppendParamsDefRef(builder, context, MetaClass, UhtSingletonType.Unregistered)
```

<a id="sym-18462"></a>

## AppendConstInitDefExtra

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtSoftClassProperty.cs, строка 85 · method

```
AppendConstInitDefExtra(StringBuilder builder, IUhtPropertyMemberContext context, UhtCppIdentifier identifier)
```

AST · строки 85–88

```
87 Возвращает builder.Append($"{ConstInitSingletonRef(context, Session.UClass, true)}, {ConstInitSingletonRef(context, MetaClass, true)}, ")
```

<a id="sym-18463"></a>

## SoftClassPtrProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtSoftClassProperty.cs, строка 94 · method

```
SoftClassPtrProperty(UhtPropertyResolveArgs args)
```

AST · строки 94–104

```
96 Объявляет — UhtClass? metaClass = args.ParseTemplateClass();
97 Если metaClass == null
99   Возвращает null
103 Возвращает new UhtSoftClassProperty(args.PropertySettings, metaClass)
```

<a id="sym-18464"></a>

## UhtSoftObjectProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtSoftObjectProperty.cs, строка 31 · method

```
UhtSoftObjectProperty(UhtPropertySettings propertySettings, UhtClass referencedClass)
```

Границы Ctags · строки 31–34

```
33 Пустое тело функции.
```

<a id="sym-18465"></a>

## UhtSoftObjectProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtSoftObjectProperty.cs, строка 42 · method

```
UhtSoftObjectProperty(UhtPropertySettings propertySettings, UhtObjectCppForm cppForm, UhtClass referencedClass)
```

Границы Ctags · строки 42–47

```
45 Обновляет PropertyCaps операцией |= с UhtPropertyCaps.PassCppArgsByRef | UhtPropertyCaps.RequiresNullConstructorArg | UhtPropertyCaps.CanExposeOnSpawn | UhtPropertyCaps.CanHaveConfig | UhtPropertyCaps.IsParameterSupportedByBlueprint | UhtPropertyCaps.IsMemberSupportedByBlueprint
```

<a id="sym-18466"></a>

## UhtSoftObjectProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtSoftObjectProperty.cs, строка 54 · method

```
UhtSoftObjectProperty(UhtInputCacheReader reader, UhtType outer)
```

Границы Ctags · строки 54–56

```
55 Пустое тело функции.
```

<a id="sym-18467"></a>

## Write

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtSoftObjectProperty.cs, строка 62 · method

```
Write(UhtInputCacheWriter writer)
```

AST · строки 62–65

```
64 Вызывает base.Write(writer)
```

<a id="sym-18468"></a>

## AppendNullConstructorArg

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtSoftObjectProperty.cs, строка 68 · method

```
AppendNullConstructorArg(StringBuilder builder, bool isInitializer)
```

AST · строки 68–72

```
70 Вызывает builder.Append("NULL")
71 Возвращает builder
```

<a id="sym-18469"></a>

## AppendText

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtSoftObjectProperty.cs, строка 75 · method

```
AppendText(StringBuilder builder, UhtPropertyTextType textType, bool isTemplateArgument)
```

AST · строки 75–84

```
77 Выбор ветви — switch (textType)
78   Операция — { default: builder.Append("TSoftObjectPtr<").Append(Class.SourceName).Append('>'); break; }
83 Возвращает builder
```

<a id="sym-18470"></a>

## AppendParamsDefExtra

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtSoftObjectProperty.cs, строка 87 · method

```
AppendParamsDefExtra(StringBuilder builder, IUhtPropertyMemberContext context, UhtCppIdentifier identifier)
```

AST · строки 87–90

```
89 Возвращает AppendParamsDefRef(builder, context, Class, Exporters.CodeGen.UhtSingletonType.Unregistered)
```

<a id="sym-18471"></a>

## AppendConstInitDefExtra

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtSoftObjectProperty.cs, строка 93 · method

```
AppendConstInitDefExtra(StringBuilder builder, IUhtPropertyMemberContext context, UhtCppIdentifier identifier)
```

AST · строки 93–96

```
95 Возвращает builder.Append($"{ConstInitSingletonRef(context, Class, true)}, ")
```

<a id="sym-18472"></a>

## IsSameType

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtSoftObjectProperty.cs, строка 99 · method

```
IsSameType(UhtProperty other)
```

AST · строки 99–106

```
101 Если other is UhtSoftObjectProperty otherObject
103   Возвращает Class == otherObject.Class && MetaClass == otherObject.MetaClass
105 Возвращает false
```

<a id="sym-18473"></a>

## SoftObjectPtrProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtSoftObjectProperty.cs, строка 112 · method

```
SoftObjectPtrProperty(UhtPropertyResolveArgs args)
```

AST · строки 112–126

```
114 Объявляет — UhtClass? propertyClass = args.ParseTemplateObject(UhtTemplateObjectMode.Normal);
115 Если propertyClass == null
117   Возвращает null
120 Если propertyClass.IsChildOf(propertyClass.Session.UClass)
122   Вызывает args.TokenReader.LogError("Class variables cannot be stored in TSoftObjectPtr, use TSoftClassPtr instead.")
125 Возвращает new UhtSoftObjectProperty(args.PropertySettings, propertyClass)
```

<a id="sym-18474"></a>

## UhtStrProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtStrProperty.cs, строка 43 · method

```
UhtStrProperty(UhtPropertySettings propertySettings)
```

Границы Ctags · строки 43–47

```
45 Обновляет PropertyCaps операцией |= с UhtPropertyCaps.PassCppArgsByRef | UhtPropertyCaps.CanExposeOnSpawn | UhtPropertyCaps.IsParameterSupportedByBlueprint | UhtPropertyCaps.IsMemberSupportedByBlueprint | UhtPropertyCaps.SupportsRigVM
```

<a id="sym-18475"></a>

## UhtStrProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtStrProperty.cs, строка 54 · method

```
UhtStrProperty(UhtInputCacheReader reader, UhtType outer)
```

Границы Ctags · строки 54–56

```
55 Пустое тело функции.
```

<a id="sym-18476"></a>

## Write

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtStrProperty.cs, строка 62 · method

```
Write(UhtInputCacheWriter writer)
```

AST · строки 62–65

```
64 Вызывает base.Write(writer)
```

<a id="sym-18477"></a>

## AppendNullConstructorArg

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtStrProperty.cs, строка 68 · method

```
AppendNullConstructorArg(StringBuilder builder, bool isInitializer)
```

AST · строки 68–72

```
70 Вызывает builder.Append("TEXT(\"\")")
71 Возвращает builder
```

<a id="sym-18478"></a>

## SanitizeDefaultValue

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtStrProperty.cs, строка 75 · method

```
SanitizeDefaultValue(IUhtTokenReader defaultValueReader, StringBuilder innerDefaultValue)
```

AST · строки 75–80

```
77 Объявляет — StringView value = defaultValueReader.GetTypedConstString("FString");
78 Вызывает innerDefaultValue.Append(value)
79 Возвращает true
```

<a id="sym-18479"></a>

## IsSameType

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtStrProperty.cs, строка 83 · method

```
IsSameType(UhtProperty other)
```

AST · строки 83–86

```
85 Возвращает other is UhtStrProperty
```

<a id="sym-18480"></a>

## ValidateFunctionArgument

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtStrProperty.cs, строка 89 · method

```
ValidateFunctionArgument(UhtFunction function, UhtValidationOptions options)
```

AST · строки 89–103

```
91 Вызывает base.ValidateFunctionArgument(function, options)
93 Если function.FunctionFlags.HasAnyFlags(EFunctionFlags.Net)
95   Если !function.FunctionFlags.HasAnyFlags(EFunctionFlags.NetRequest)
97     Если RefQualifier != UhtPropertyRefQualifier.ConstRef && !IsStaticArray
99       Вызывает this.LogError("Replicated FString parameters must be passed by const reference")
```

<a id="sym-18481"></a>

## StrProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtStrProperty.cs, строка 109 · method

```
StrProperty(UhtPropertyResolveArgs args)
```

AST · строки 109–142

```
111 Объявляет — UhtPropertySettings propertySettings = args.PropertySettings;
112 Объявляет — IUhtTokenReader tokenReader = args.TokenReader;
114 Если !args.SkipExpectedType()
116   Возвращает null
118 Объявляет — UhtStrProperty property = new(propertySettings);
119 Если property.PropertyCategory != UhtPropertyCategory.Member
121   Если tokenReader.TryOptional('&')
123     Если property.PropertyFlags.HasAnyFlags(EPropertyFlags.ConstParm)
126       Обновляет property.PropertyFlags операцией &= с ~EPropertyFlags.ConstParm
129       Записывает в property.RefQualifier значение UhtPropertyRefQualifier.ConstRef
132     Иначе
134       Обновляет property.PropertyFlags операцией |= с EPropertyFlags.OutParm
137       Записывает в property.RefQualifier значение UhtPropertyRefQualifier.NonConstRef
141 Возвращает property
```

<a id="sym-18482"></a>

## UhtStructProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtStructProperty.cs, строка 55 · method

```
UhtStructProperty(UhtPropertySettings propertySettings, UhtScriptStruct scriptStruct)
```

Границы Ctags · строки 55–62

```
57 Записывает в ScriptStruct значение scriptStruct
58 Вызывает HeaderFile.AddReferencedHeader(scriptStruct)
59 Обновляет PropertyCaps операцией |= с UhtPropertyCaps.SupportsRigVM | UhtPropertyCaps.SupportsVerse
61 Вызывает UpdateCaps()
```

<a id="sym-18483"></a>

## UhtStructProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtStructProperty.cs, строка 69 · method

```
UhtStructProperty(UhtInputCacheReader reader, UhtType outer)
```

Границы Ctags · строки 69–72

```
71 Записывает в ScriptStruct значение (reader.ReadType() as UhtScriptStruct)!
```

<a id="sym-18484"></a>

## Write

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtStructProperty.cs, строка 78 · method

```
Write(UhtInputCacheWriter writer)
```

AST · строки 78–82

```
80 Вызывает base.Write(writer)
81 Вызывает writer.WriteType(ScriptStruct)
```

<a id="sym-18485"></a>

## ResolveSelf

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtStructProperty.cs, строка 85 · method

```
ResolveSelf(UhtResolvePhase phase)
```

AST · строки 85–100

```
87 Объявляет — bool results = base.ResolveSelf(phase);
88 Выбор ветви — switch (phase)
89   Операция — { case UhtResolvePhase.Final: ScriptStruct.Resolve(phase); if (ScanForInstancedReferenced(true)) { PropertyFlags |= EPropertyFlags.ContainsInstancedReference; } UpdateCaps(); break; }
99 Возвращает results
```

<a id="sym-18486"></a>

## UpdateCaps

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtStructProperty.cs, строка 102 · method

```
UpdateCaps()
```

AST · строки 102–122

```
104 Если ScriptStruct.HasNoOpConstructor
106   Обновляет PropertyCaps операцией |= с UhtPropertyCaps.RequiresNullConstructorArg
110 Объявляет — const UhtPropertyCaps BlueprintCaps = UhtPropertyCaps.CanExposeOnSpawn | UhtPropertyCaps.IsParameterSupportedByBlueprint | UhtPropertyCaps.IsMemberSupportedByBlueprint;
111 Если !PropertyCaps.HasExactFlags(BlueprintCaps, BlueprintCaps)
113   Если ScriptStruct.MetaData.GetBoolean(UhtNames.BlueprintType)
115     Обновляет PropertyCaps операцией |= с BlueprintCaps
117   Иначе
117     Если ScriptStruct.MetaData.GetBooleanHierarchical(UhtNames.BlueprintType)
119       Обновляет PropertyCaps операцией |= с UhtPropertyCaps.IsParameterSupportedByBlueprint | UhtPropertyCaps.IsMemberSupportedByBlueprint
```

<a id="sym-18487"></a>

## ScanForInstancedReferenced

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtStructProperty.cs, строка 125 · method

```
ScanForInstancedReferenced(bool deepScan)
```

AST · строки 125–128

```
127 Возвращает ScriptStruct.ScanForInstancedReferenced(deepScan)
```

<a id="sym-18488"></a>

## CollectReferencesInternal

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtStructProperty.cs, строка 131 · method

```
CollectReferencesInternal(IUhtReferenceCollector collector, bool addForwardDeclarations, bool isTemplateProperty)
```

AST · строки 131–139

```
133 Вызывает base.CollectReferencesInternal(collector, addForwardDeclarations, isTemplateProperty)
134 Вызывает collector.AddObjectReference(ScriptStruct, UhtSingletonType.Registered)
135 Если addForwardDeclarations && !ScriptStruct.IsCoreType
137   Вызывает collector.AddForwardDeclaration(ScriptStruct)
```

<a id="sym-18489"></a>

## EnumerateReferencedTypes

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtStructProperty.cs, строка 142 · method

```
EnumerateReferencedTypes()
```

AST · строки 142–145

```
144 Передаёт управление итератору — yield return ScriptStruct;
```

<a id="sym-18490"></a>

## AppendText

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtStructProperty.cs, строка 148 · method

```
AppendText(StringBuilder builder, UhtPropertyTextType textType, bool isTemplateArgument)
```

AST · строки 148–161

```
150 Выбор ветви — switch (textType)
151   Операция — { case UhtPropertyTextType.VerseMangledType: builder.AppendVerseScopeAndName(ScriptStruct, UhtVerseNameMode.Default); break; default: builder.Append(ScriptStruct.FullyQualifiedSourceName); break; }
160 Возвращает builder
```

<a id="sym-18491"></a>

## AppendParamsDefExtra

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtStructProperty.cs, строка 164 · method

```
AppendParamsDefExtra(StringBuilder builder, IUhtPropertyMemberContext context, UhtCppIdentifier identifier)
```

AST · строки 164–167

```
166 Возвращает AppendParamsDefRef(builder, context, ScriptStruct, UhtSingletonType.Registered)
```

<a id="sym-18492"></a>

## AppendConstInitDefExtra

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtStructProperty.cs, строка 170 · method

```
AppendConstInitDefExtra(StringBuilder builder, IUhtPropertyMemberContext context, UhtCppIdentifier identifier)
```

AST · строки 170–175

```
172 Вызывает builder.Append($"(int32)Align(sizeof({ScriptStruct.Namespace.FullSourceName}{ScriptStruct.SourceName}), alignof({ScriptStruct.Namespace.FullSourceName}{ScriptStruct.SourceName})), ")
173 Вызывает builder.Append($"{ConstInitSingletonRef(context, ScriptStruct, true)}, ")
174 Возвращает builder
```

<a id="sym-18493"></a>

## AppendObjectHashes

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtStructProperty.cs, строка 178 · method

```
AppendObjectHashes(StringBuilder builder, int startingLength, IUhtPropertyMemberContext context)
```

AST · строки 178–181

```
180 Вызывает builder.AppendObjectHash(startingLength, this, context, ScriptStruct)
```

<a id="sym-18494"></a>

## AppendNullConstructorArg

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtStructProperty.cs, строка 184 · method

```
AppendNullConstructorArg(StringBuilder builder, bool isInitializer)
```

AST · строки 184–204

```
186 Объявляет — bool hasNoOpConstructor = ScriptStruct.HasNoOpConstructor;
187 Если isInitializer && hasNoOpConstructor
189   Вызывает builder.Append("ForceInit")
192 Иначе
193   Вызывает builder.AppendPropertyText(this, UhtPropertyTextType.Construction)
194   Если hasNoOpConstructor
196     Вызывает builder.Append("(ForceInit)")
199   Иначе
200     Вызывает builder.Append("()")
203 Возвращает builder
```

<a id="sym-18495"></a>

## SanitizeDefaultValue

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtStructProperty.cs, строка 207 · method

```
SanitizeDefaultValue(IUhtTokenReader defaultValueReader, StringBuilder innerDefaultValue)
```

AST · строки 207–214

```
209 Если !Session.TryGetStructDefaultValue(ScriptStruct.SourceName, out UhtStructDefaultValue structDefaultValue)
211   Записывает в structDefaultValue значение Session.DefaultStructDefaultValue
213 Возвращает structDefaultValue.Delegate(this, defaultValueReader, innerDefaultValue)
```

<a id="sym-18496"></a>

## IsSameType

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtStructProperty.cs, строка 217 · method

```
IsSameType(UhtProperty other)
```

AST · строки 217–224

```
219 Если other is UhtStructProperty otherObject
221   Возвращает ScriptStruct == otherObject.ScriptStruct
223 Возвращает false
```

<a id="sym-18497"></a>

## ValidateFunctionArgument

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtStructProperty.cs, строка 227 · method

```
ValidateFunctionArgument(UhtFunction function, UhtValidationOptions options)
```

AST · строки 227–238

```
229 Вызывает base.ValidateFunctionArgument(function, options)
231 Если function.FunctionFlags.HasAnyFlags(EFunctionFlags.Net)
233   Если !function.FunctionFlags.HasAnyFlags(EFunctionFlags.NetRequest | EFunctionFlags.NetResponse)
235     Вызывает Session.ValidateScriptStructOkForNet(this, ScriptStruct)
```

<a id="sym-18498"></a>

## ValidateMember

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtStructProperty.cs, строка 241 · method

```
ValidateMember(UhtStruct structObj, UhtValidationOptions options)
```

AST · строки 241–248

```
243 Вызывает base.ValidateMember(structObj, options)
244 Если PropertyFlags.HasAnyFlags(EPropertyFlags.Net)
246   Вызывает Session.ValidateScriptStructOkForNet(this, ScriptStruct)
```

<a id="sym-18499"></a>

## ValidateStructPropertyOkForNet

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtStructProperty.cs, строка 251 · method

```
ValidateStructPropertyOkForNet(UhtProperty referencingProperty)
```

AST · строки 251–254

```
253 Возвращает referencingProperty.Session.ValidateScriptStructOkForNet(referencingProperty, ScriptStruct)
```

<a id="sym-18500"></a>

## IsAllowedInOptionalClass

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtStructProperty.cs, строка 257 · method

```
IsAllowedInOptionalClass([NotNullWhen(false)] out string? propPath)
```

AST · строки 257–281

```
259 Перебор — foreach (UhtType child in ScriptStruct.Children)
261   Если child is UhtProperty property
266     Объявляет — bool bPropertyHasAllowed = property.MetaData.ContainsKey("AllowedInOptional") || property.Deprecated;
267     Если property.PropertyFlags.HasAnyFlags(EPropertyFlags.EditorOnly) && !bPropertyHasAllowed
269       Записывает в propPath значение SourceName + " / " + property.SourceName
270       Возвращает false
272     Если !property.IsAllowedInOptionalClass(out string? innerPropPath)
274       Записывает в propPath значение SourceName + " / " + innerPropPath
275       Возвращает false
279 Записывает в propPath значение null
280 Возвращает true
```

<a id="sym-18501"></a>

## DefaultDefaultValue

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtStructProperty.cs, строка 289 · method

```
DefaultDefaultValue(IUhtTokenReader defaultValueReader, StringBuilder innerDefaultValue)
```

AST · строки 289–298

```
291 Вызывает defaultValueReader .Require(ScriptStruct.SourceName)
293 Вызывает defaultValueReader .Require('(') .Require(')')
296 Вызывает innerDefaultValue.Append("()")
297 Возвращает true
```

<a id="sym-18502"></a>

## VectorStructDefaultValue

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtStructProperty.cs, строка 304 · method

```
VectorStructDefaultValue(UhtStructProperty property, IUhtTokenReader defaultValueReader, StringBuilder innerDefaultValue)
```

AST · строки 304–341

```
306 Объявляет — const string Format = "{0:F6},{1:F6},{2:F6}";
308 Вызывает defaultValueReader.Require("FVector")
309 Если defaultValueReader.TryOptional("::")
311   Выбор ветви — switch (defaultValueReader.GetIdentifier().Value.ToString())
312     Операция — { case "ZeroVector": return true; case "UpVector": innerDefaultValue.AppendFormat(CultureInfo.InvariantCulture, Format, 0, 0, 1); return true; case "ForwardVector": innerDefaultValue.AppendFormat(CultureInfo.InvariantCulture, Format, 1, 0, 0); return true; case "RightVector": innerDefaultValue.AppendFormat(CultureInfo.InvariantCulture, Format, 0, 1, 0); return true; default: return false; }
321 Иначе
322   Вызывает defaultValueReader.Require("(")
323   Если defaultValueReader.TryOptional("ForceInit")
327   Иначе
328     Объявляет — double x, y, z;
329     Записывает в x значение y = z = defaultValueReader.GetConstDoubleExpression()
330     Если defaultValueReader.TryOptional(',')
332       Записывает в y значение defaultValueReader.GetConstDoubleExpression()
333       Вызывает defaultValueReader.Require(',')
334       Записывает в z значение defaultValueReader.GetConstDoubleExpression()
336     Вызывает innerDefaultValue.AppendFormat(CultureInfo.InvariantCulture, Format, x, y, z)
338   Вызывает defaultValueReader.Require(")")
339   Возвращает true
```

<a id="sym-18503"></a>

## RotatorStructDefaultValue

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtStructProperty.cs, строка 346 · method

```
RotatorStructDefaultValue(UhtStructProperty property, IUhtTokenReader defaultValueReader, StringBuilder innerDefaultValue)
```

AST · строки 346–375

```
348 Вызывает defaultValueReader.Require("FRotator")
349 Если defaultValueReader.TryOptional("::")
351   Выбор ветви — switch (defaultValueReader.GetIdentifier().Value.ToString())
352     Операция — { case "ZeroRotator": return true; default: return false; }
358 Иначе
359   Вызывает defaultValueReader.Require("(")
360   Если defaultValueReader.TryOptional("ForceInit")
364   Иначе
365     Объявляет — double x = defaultValueReader.GetConstDoubleExpression();
366     Вызывает defaultValueReader.Require(',')
367     Объявляет — double y = defaultValueReader.GetConstDoubleExpression();
368     Вызывает defaultValueReader.Require(',')
369     Объявляет — double z = defaultValueReader.GetConstDoubleExpression();
370     Вызывает innerDefaultValue.AppendFormat(CultureInfo.InvariantCulture, "{0:F6},{1:F6},{2:F6}", x, y, z)
372   Вызывает defaultValueReader.Require(")")
373   Возвращает true
```

<a id="sym-18504"></a>

## Vector2DStructDefaultValue

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtStructProperty.cs, строка 380 · method

```
Vector2DStructDefaultValue(UhtStructProperty property, IUhtTokenReader defaultValueReader, StringBuilder innerDefaultValue)
```

AST · строки 380–410

```
382 Объявляет — const string Format = "(X={0:F3},Y={1:F3})";
384 Вызывает defaultValueReader.Require("FVector2D")
385 Если defaultValueReader.TryOptional("::")
387   Выбор ветви — switch (defaultValueReader.GetIdentifier().Value.ToString())
388     Операция — { case "ZeroVector": return true; case "UnitVector": innerDefaultValue.AppendFormat(CultureInfo.InvariantCulture, Format, 1.0, 1.0); return true; default: return false; }
395 Иначе
396   Вызывает defaultValueReader.Require("(")
397   Если defaultValueReader.TryOptional("ForceInit")
401   Иначе
402     Объявляет — double x = defaultValueReader.GetConstDoubleExpression();
403     Вызывает defaultValueReader.Require(',')
404     Объявляет — double y = defaultValueReader.GetConstDoubleExpression();
405     Вызывает innerDefaultValue.AppendFormat(CultureInfo.InvariantCulture, Format, x, y)
407   Вызывает defaultValueReader.Require(")")
408   Возвращает true
```

<a id="sym-18505"></a>

## LinearColorStructDefaultValue

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtStructProperty.cs, строка 415 · method

```
LinearColorStructDefaultValue(UhtStructProperty property, IUhtTokenReader defaultValueReader, StringBuilder innerDefaultValue)
```

AST · строки 415–458

```
417 Объявляет — const string Format = "(R={0:F6},G={1:F6},B={2:F6},A={3:F6})";
419 Вызывает defaultValueReader.Require("FLinearColor")
420 Если defaultValueReader.TryOptional("::")
422   Выбор ветви — switch (defaultValueReader.GetIdentifier().Value.ToString())
423     Операция — { case "White": innerDefaultValue.AppendFormat(CultureInfo.InvariantCulture, Format, 1.0, 1.0, 1.0, 1.0); return true; case "Gray": innerDefaultValue.AppendFormat(CultureInfo.InvariantCulture, Format, 0.5, 0.5, 0.5, 1.0); return true; case "Black": innerDefaultValue.AppendFormat(CultureInfo.InvariantCulture, Format, 0.0, 0.0, 0.0, 1.0); return true; case "Transparent": innerDefaultValue.AppendFormat(CultureInfo.InvariantCulture, Format, 0.0, 0.0, 0.0, 0.0); return true; case "Red": innerDefaultValue.AppendFormat(CultureInfo.InvariantCulture, Format, 1.0, 0.0, 0.0, 1.0); return true; case "Green": innerDefaultValue.AppendFormat(CultureInfo.InvariantCulture, Format, 0.0, 1.0, 0.0, 1.0); return true; case "Blue": innerDefaultValue.AppendFormat(CultureInfo.InvariantCulture, Format, 0.0, 0.0, 1.0, 1.0); return true; case "Yellow": innerDefaultValue.AppendFormat(CultureInfo.InvariantCulture, Format, 1.0, 1.0, 0.0, 1.0); return true; default: return false; }
436 Иначе
437   Вызывает defaultValueReader.Require("(")
438   Если defaultValueReader.TryOptional("ForceInit")
442   Иначе
443     Объявляет — double r = defaultValueReader.GetConstDoubleExpression();
444     Вызывает defaultValueReader.Require(',')
445     Объявляет — double g = defaultValueReader.GetConstDoubleExpression();
446     Вызывает defaultValueReader.Require(',')
447     Объявляет — double b = defaultValueReader.GetConstDoubleExpression();
448     Объявляет — double a = 1.0;
449     Если defaultValueReader.TryOptional(',')
451       Записывает в a значение defaultValueReader.GetConstDoubleExpression()
453     Вызывает innerDefaultValue.AppendFormat(CultureInfo.InvariantCulture, Format, r, g, b, a)
455   Вызывает defaultValueReader.Require(")")
456   Возвращает true
```

<a id="sym-18506"></a>

## ColorStructDefaultValue

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtStructProperty.cs, строка 463 · method

```
ColorStructDefaultValue(UhtStructProperty property, IUhtTokenReader defaultValueReader, StringBuilder innerDefaultValue)
```

AST · строки 463–506

```
465 Объявляет — const string Format = "(R={0},G={1},B={2},A={3})";
467 Вызывает defaultValueReader.Require("FColor")
468 Если defaultValueReader.TryOptional("::")
470   Выбор ветви — switch (defaultValueReader.GetIdentifier().Value.ToString())
471     Операция — { case "White": innerDefaultValue.AppendFormat(CultureInfo.InvariantCulture, Format, 255, 255, 255, 255); return true; case "Black": innerDefaultValue.AppendFormat(CultureInfo.InvariantCulture, Format, 0, 0, 0, 255); return true; case "Red": innerDefaultValue.AppendFormat(CultureInfo.InvariantCulture, Format, 255, 0, 0, 255); return true; case "Green": innerDefaultValue.AppendFormat(CultureInfo.InvariantCulture, Format, 0, 255, 0, 255); return true; case "Blue": innerDefaultValue.AppendFormat(CultureInfo.InvariantCulture, Format, 0, 0, 255, 255); return true; case "Yellow": innerDefaultValue.AppendFormat(CultureInfo.InvariantCulture, Format, 255, 255, 0, 255); return true; case "Cyan": innerDefaultValue.AppendFormat(CultureInfo.InvariantCulture, Format, 0, 255, 255, 255); return true; case "Magenta": innerDefaultValue.AppendFormat(CultureInfo.InvariantCulture, Format, 255, 0, 255, 255); return true; default: return false; }
484 Иначе
485   Вызывает defaultValueReader.Require("(")
486   Если defaultValueReader.TryOptional("ForceInit")
490   Иначе
491     Объявляет — int r = defaultValueReader.GetConstIntExpression();
492     Вызывает defaultValueReader.Require(',')
493     Объявляет — int g = defaultValueReader.GetConstIntExpression();
494     Вызывает defaultValueReader.Require(',')
495     Объявляет — int b = defaultValueReader.GetConstIntExpression();
496     Объявляет — int a = 255;
497     Если defaultValueReader.TryOptional(',')
499       Записывает в a значение defaultValueReader.GetConstIntExpression()
501     Вызывает innerDefaultValue.AppendFormat(CultureInfo.InvariantCulture, Format, r, g, b, a)
503   Вызывает defaultValueReader.Require(")")
504   Возвращает true
```

<a id="sym-18507"></a>

## DefaultStructDefaultValue

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtStructProperty.cs, строка 510 · method

```
DefaultStructDefaultValue(UhtStructProperty property, IUhtTokenReader defaultValueReader, StringBuilder innerDefaultValue)
```

AST · строки 510–513

```
512 Возвращает property.DefaultDefaultValue(defaultValueReader, innerDefaultValue)
```

<a id="sym-18508"></a>

## UhtTemplateStructProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtStructProperty.cs, строка 543 · method

```
UhtTemplateStructProperty(UhtPropertySettings propertySettings, UhtScriptStruct scriptStruct, string templateWrapperName, UhtScriptStruct templateArgumentStruct)
```

Границы Ctags · строки 543–547

```
545 Записывает в TemplateWrapperName значение templateWrapperName
546 Записывает в TemplateArgumentStruct значение templateArgumentStruct
```

<a id="sym-18509"></a>

## UhtTemplateStructProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtStructProperty.cs, строка 554 · method

```
UhtTemplateStructProperty(UhtInputCacheReader reader, UhtType outer)
```

Границы Ctags · строки 554–558

```
556 Записывает в TemplateWrapperName значение reader.ReadString()
557 Записывает в TemplateArgumentStruct значение (reader.ReadType() as UhtScriptStruct)!
```

<a id="sym-18510"></a>

## Write

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtStructProperty.cs, строка 564 · method

```
Write(UhtInputCacheWriter writer)
```

AST · строки 564–569

```
566 Вызывает base.Write(writer)
567 Вызывает writer.WriteString(TemplateWrapperName)
568 Вызывает writer.WriteType(TemplateArgumentStruct)
```

<a id="sym-18511"></a>

## CollectReferencesInternal

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtStructProperty.cs, строка 572 · method

```
CollectReferencesInternal(IUhtReferenceCollector collector, bool addForwardDeclarations, bool isTemplateProperty)
```

AST · строки 572–582

```
574 Вызывает base.CollectReferencesInternal(collector, addForwardDeclarations, isTemplateProperty)
575 Если addForwardDeclarations && !TemplateArgumentStruct.IsCoreType
577   Если RootProperty.Outer is UhtField
579     Вызывает collector.AddForwardDeclaration(TemplateArgumentStruct)
```

<a id="sym-18512"></a>

## AppendText

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtStructProperty.cs, строка 585 · method

```
AppendText(StringBuilder builder, UhtPropertyTextType textType, bool isTemplateArgument)
```

AST · строки 585–597

```
587 Выбор ветви — switch (textType)
588   Операция — { case UhtPropertyTextType.GetterSetterArg: builder.Append(TemplateWrapperName).Append('<').Append(TemplateArgumentStruct.SourceName).Append('>'); break; default: builder.Append(TemplateWrapperName).Append('<').Append(TemplateArgumentStruct.FullyQualifiedSourceName).Append('>'); break; }
596 Возвращает builder
```

<a id="sym-18513"></a>

## DefaultDefaultValue

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtStructProperty.cs, строка 600 · method

```
DefaultDefaultValue(IUhtTokenReader defaultValueReader, StringBuilder innerDefaultValue)
```

AST · строки 600–613

```
602 Вызывает defaultValueReader .Require(TemplateWrapperName) .Require('<') .Optional("struct") .Require(TemplateArgumentStruct.SourceName) .Require('>')
608 Вызывает defaultValueReader .Require('(') .Require(')')
611 Вызывает innerDefaultValue.Append("()")
612 Возвращает true
```

<a id="sym-18514"></a>

## InstancedStructProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtStructProperty.cs, строка 619 · method

```
InstancedStructProperty(UhtPropertyResolveArgs args)
```

AST · строки 619–637

```
621 Объявляет — UhtScriptStruct? baseScriptStruct = args.ParseTemplateScriptStruct();
622 Если baseScriptStruct == null || baseScriptStruct.Session.FInstancedStruct == null
624   Возвращает null
627 Объявляет — UhtPropertySettings rootSettings = args.PropertySettings.RootSettings;
628 Если rootSettings.MetaData.ContainsKey("BaseStruct")
630   Вызывает args.TokenReader.LogError("BaseStruct metadata is implicitly set from the TInstancedStruct template argument and should not be explicitly specified.")
631   Возвращает null
635 Вызывает rootSettings.MetaData.Add("BaseStruct", baseScriptStruct.PathName)
636 Возвращает new UhtTemplateStructProperty(args.PropertySettings, baseScriptStruct.Session.FInstancedStruct, "TInstancedStruct", baseScriptStruct)
```

<a id="sym-18515"></a>

## SubScriptStructOfProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtStructProperty.cs, строка 642 · method

```
SubScriptStructOfProperty(UhtPropertyResolveArgs args)
```

AST · строки 642–665

```
644 Объявляет — UhtScriptStruct? baseScriptStruct = args.ParseTemplateScriptStruct();
645 Если baseScriptStruct == null || baseScriptStruct.Session.FSubScriptStructOf == null
647   Возвращает null
650 Объявляет — UhtPropertySettings rootSettings = args.PropertySettings.RootSettings;
651 Если rootSettings.MetaData.ContainsKey("MetaStruct")
653   Вызывает args.TokenReader.LogError("MetaStruct metadata is implicitly set from the TSubScriptStructOf template argument and should not be explicitly specified.")
654   Возвращает null
656 Если rootSettings.MetaData.ContainsKey("BaseStruct")
658   Вызывает args.TokenReader.LogError("BaseStruct metadata is implicitly set from the TSubScriptStructOf template argument and should not be explicitly specified.")
659   Возвращает null
663 Вызывает rootSettings.MetaData.Add("MetaStruct", baseScriptStruct.PathName)
664 Возвращает new UhtTemplateStructProperty(args.PropertySettings, baseScriptStruct.Session.FSubScriptStructOf, "TSubScriptStructOf", baseScriptStruct)
```

<a id="sym-18516"></a>

## StateTreePropertyRefProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtStructProperty.cs, строка 670 · method

```
StateTreePropertyRefProperty(UhtPropertyResolveArgs args)
```

AST · строки 670–759

```
672 Объявляет — const string RefTypeName = "RefType";
673 Объявляет — const string IsRefToArrayName = "IsRefToArray";
675 Объявляет — UhtPropertySettings propertySettings = args.PropertySettings;
676 Объявляет — IUhtTokenReader tokenReader = args.TokenReader;
678 Если args.Session.FStateTreePropertyRef == null
680   Возвращает null
683 Объявляет — UhtPropertySettings rootSettings = propertySettings.RootSettings;
684 Если rootSettings.MetaData.ContainsKey(RefTypeName)
686   Вызывает tokenReader.LogError("{0} metadata is implicitly set from the TStateTreePropertyRef template argument and should not be explicitly specified.", RefTypeName)
687   Возвращает null
690 Если rootSettings.MetaData.ContainsKey(IsRefToArrayName)
692   Вызывает tokenReader.LogError("{0} metadata is implicitly set from the TStateTreePropertyRef template argument and should not be explicitly specified.", IsRefToArrayName)
693   Возвращает null
696 Если !args.SkipExpectedType()
698   Возвращает null
701 Вызывает tokenReader.Require('<')
703 Объявляет — bool isRefToArray = tokenReader.TryOptional("TArray");
704 Объявляет — bool isByteEnum = tokenReader.TryOptional("TEnumAsByte");
706 Если isRefToArray || isByteEnum
708   Вызывает tokenReader.Require('<')
711 Объявляет — UhtTokenList? identifier = null;
712 Вызывает tokenReader .Optional("struct") .Optional("class") .RequireCppIdentifier(UhtCppIdentifierOptions.None, token => { identifier = token; })
716 Если identifier == null
718   Выбрасывает исключение — throw new UhtIceException("Expected an identifier list");
720 Вызывает identifier.RedirectTypeIdentifier(args.Config)
722 Объявляет — UhtStructProperty instancedStructProperty = new(propertySettings, args.Session.FStateTreePropertyRef!);
725 Объявляет — UhtType? foundType = propertySettings.Outer.FindType(UhtFindOptions.SourceName | UhtFindOptions.TypesMask, identifier);
726 Если foundType is UhtStruct foundStruct
728   Если foundStruct.IsChildOf(args.Session.UObject)
730     Вызывает tokenReader.Require('*')
734   Вызывает rootSettings.MetaData.Add(RefTypeName, foundStruct.PathName)
736 Иначе
736   Если foundType is UhtEnum foundEnum
739     Вызывает rootSettings.MetaData.Add(RefTypeName, foundEnum.PathName)
742   Иначе
744     Вызывает rootSettings.MetaData.Add(RefTypeName, identifier.Join("::"))
747 Если isRefToArray || isByteEnum
749   Вызывает tokenReader.Require(">")
751 Если isRefToArray
753   Вызывает rootSettings.MetaData.Add(IsRefToArrayName, true)
756 Вызывает tokenReader.Require(">")
758 Возвращает instancedStructProperty
```

<a id="sym-18517"></a>

## UhtTextProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtTextProperty.cs, строка 43 · method

```
UhtTextProperty(UhtPropertySettings propertySettings)
```

Границы Ctags · строки 43–48

```
45 Обновляет PropertyCaps операцией |= с UhtPropertyCaps.PassCppArgsByRef | UhtPropertyCaps.CanExposeOnSpawn | UhtPropertyCaps.IsParameterSupportedByBlueprint | UhtPropertyCaps.IsMemberSupportedByBlueprint
47 Обновляет PropertyCaps операцией &= с ~(UhtPropertyCaps.CanBeContainerKey)
```

<a id="sym-18518"></a>

## UhtTextProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtTextProperty.cs, строка 55 · method

```
UhtTextProperty(UhtInputCacheReader reader, UhtType outer)
```

Границы Ctags · строки 55–57

```
56 Пустое тело функции.
```

<a id="sym-18519"></a>

## Write

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtTextProperty.cs, строка 63 · method

```
Write(UhtInputCacheWriter writer)
```

AST · строки 63–66

```
65 Вызывает base.Write(writer)
```

<a id="sym-18520"></a>

## AppendNullConstructorArg

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtTextProperty.cs, строка 69 · method

```
AppendNullConstructorArg(StringBuilder builder, bool isInitializer)
```

AST · строки 69–73

```
71 Вызывает builder.Append("FText::GetEmpty()")
72 Возвращает builder
```

<a id="sym-18521"></a>

## SanitizeDefaultValue

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtTextProperty.cs, строка 76 · method

```
SanitizeDefaultValue(IUhtTokenReader defaultValueReader, StringBuilder innerDefaultValue)
```

AST · строки 76–127

```
78 Если defaultValueReader.TryOptional("FText")
80   Если defaultValueReader.TryOptional('(')
82     Вызывает defaultValueReader.Require(')')
83     Возвращает true
85   Иначе
85     Если defaultValueReader.TryOptional("::")
89       Если defaultValueReader.TryOptional("FromString")
91         Вызывает defaultValueReader.Require('(')
92         Объявляет — StringView value = defaultValueReader.GetWrappedConstString();
93         Вызывает defaultValueReader.Require(')')
94         Вызывает innerDefaultValue.Append('\"').Append(value).Append('\"')
95         Вызывает this.LogWarning("FText::FromString should be replaced with INVTEXT for default parameter values")
98       Иначе
99         Вызывает defaultValueReader.Require("GetEmpty").Require('(').Require(')')
101       Возвращает true
104     Иначе
105       Возвращает false
109 Объявляет — UhtToken token = defaultValueReader.GetToken();
111 Если token.IsIdentifier("LOCTEXT")
114   Вызывает this.LogError($"LOCTEXT default parameter values are not supported; use NSLOCTEXT instead: {SourceName}")
115   Возвращает false
117 Иначе
117   Если token.IsIdentifier("NOTELOCTEXT")
120     Вызывает this.LogError($"NOTELOCTEXT default parameter values are not supported; use NSNOTELOCTEXT instead: {SourceName}")
121     Возвращает false
124   Иначе
125     Возвращает SanitizeDefaultValue(this, defaultValueReader, ref token, innerDefaultValue, false)
```

<a id="sym-18522"></a>

## IsSameType

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtTextProperty.cs, строка 130 · method

```
IsSameType(UhtProperty other)
```

AST · строки 130–133

```
132 Возвращает other is UhtTextProperty
```

<a id="sym-18523"></a>

## TextProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtTextProperty.cs, строка 139 · method

```
TextProperty(UhtPropertyResolveArgs args)
```

AST · строки 139–142

```
141 Возвращает new UhtTextProperty(args.PropertySettings)
```

<a id="sym-18524"></a>

## MissingPrefixTextProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtTextProperty.cs, строка 147 · method

```
MissingPrefixTextProperty(UhtPropertyResolveArgs args)
```

AST · строки 147–150

```
149 Выбрасывает исключение — throw new UhtException(args.TokenReader, "'Text' is missing a prefix, expecting 'FText'");
```

<a id="sym-18525"></a>

## InvTextDefaultValue

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtTextProperty.cs, строка 155 · method

```
InvTextDefaultValue(UhtTextProperty property, IUhtTokenReader defaultValueReader, ref UhtToken macroToken, StringBuilder innerDefaultValue)
```

AST · строки 155–162

```
157 Вызывает defaultValueReader.Require('(')
158 Объявляет — StringView value = defaultValueReader.GetConstQuotedString();
159 Вызывает defaultValueReader.Require(')')
160 Вызывает innerDefaultValue.Append("INVTEXT(").Append(value).Append(')')
161 Возвращает true
```

<a id="sym-18526"></a>

## LocTextDefaultValue

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtTextProperty.cs, строка 167 · method

```
LocTextDefaultValue(UhtTextProperty property, IUhtTokenReader defaultValueReader, ref UhtToken macroToken, StringBuilder innerDefaultValue)
```

AST · строки 167–171

```
169 Вызывает property.LogError($"LOCTEXT default parameter values are not supported; use NSLOCTEXT instead: {property.SourceName}")
170 Возвращает false
```

<a id="sym-18527"></a>

## NoteLocTextDefaultValue

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtTextProperty.cs, строка 176 · method

```
NoteLocTextDefaultValue(UhtTextProperty property, IUhtTokenReader defaultValueReader, ref UhtToken macroToken, StringBuilder innerDefaultValue)
```

AST · строки 176–180

```
178 Вызывает property.LogError($"NOTELOCTEXT default parameter values are not supported; use NSNOTELOCTEXT instead: {property.SourceName}")
179 Возвращает false
```

<a id="sym-18528"></a>

## NsLocTextDefaultValue

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtTextProperty.cs, строка 185 · method

```
NsLocTextDefaultValue(UhtTextProperty property, IUhtTokenReader defaultValueReader, ref UhtToken macroToken, StringBuilder innerDefaultValue)
```

AST · строки 185–215

```
187 Вызывает defaultValueReader.Require('(')
188 Объявляет — StringView namespaceString = defaultValueReader.GetConstQuotedString();
189 Вызывает defaultValueReader.Require(',')
190 Объявляет — StringView keyString = defaultValueReader.GetConstQuotedString();
191 Вызывает defaultValueReader.Require(',')
192 Объявляет — StringView sourceString = defaultValueReader.GetConstQuotedString();
193 Вызывает defaultValueReader.Require(')')
196 Объявляет — ReadOnlySpan<char> strippedNS = namespaceString.Span;
197 Если strippedNS.Length > 1
199   Записывает в strippedNS значение strippedNS[1..^1].Trim()
200   Если strippedNS.Length > 0
202     Если strippedNS[^1] == ']'
204       Объявляет — int index = strippedNS.LastIndexOf('[');
205       Если index != -1
207         Записывает в strippedNS значение strippedNS[..index].TrimEnd()
213 Вызывает innerDefaultValue.Append("NSLOCTEXT(\"").Append(strippedNS).Append("\", ").Append(keyString).Append(", ").Append(sourceString).Append(')')
214 Возвращает true
```

<a id="sym-18529"></a>

## NsNoteLocTextDefaultValue

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtTextProperty.cs, строка 220 · method

```
NsNoteLocTextDefaultValue(UhtTextProperty property, IUhtTokenReader defaultValueReader, ref UhtToken macroToken, StringBuilder innerDefaultValue)
```

AST · строки 220–252

```
222 Вызывает defaultValueReader.Require('(')
223 Объявляет — StringView namespaceString = defaultValueReader.GetConstQuotedString();
224 Вызывает defaultValueReader.Require(',')
225 Объявляет — StringView keyString = defaultValueReader.GetConstQuotedString();
226 Вызывает defaultValueReader.Require(',')
227 Объявляет — StringView sourceString = defaultValueReader.GetConstQuotedString();
228 Вызывает defaultValueReader.Require(',')
229 Объявляет — StringView devNotesString = defaultValueReader.GetConstQuotedString();
230 Вызывает defaultValueReader.Require(')')
233 Объявляет — ReadOnlySpan<char> strippedNS = namespaceString.Span;
234 Если strippedNS.Length > 1
236   Записывает в strippedNS значение strippedNS[1..^1].Trim()
237   Если strippedNS.Length > 0
239     Если strippedNS[^1] == ']'
241       Объявляет — int index = strippedNS.LastIndexOf('[');
242       Если index != -1
244         Записывает в strippedNS значение strippedNS[..index].TrimEnd()
250 Вызывает innerDefaultValue.Append("NSNOTELOCTEXT(\"").Append(strippedNS).Append("\", ").Append(keyString).Append(", ").Append(sourceString).Append(", ").Append(devNotesString).Append(')')
251 Возвращает true
```

<a id="sym-18530"></a>

## LocTableDefaultValue

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtTextProperty.cs, строка 257 · method

```
LocTableDefaultValue(UhtTextProperty property, IUhtTokenReader defaultValueReader, ref UhtToken macroToken, StringBuilder innerDefaultValue)
```

AST · строки 257–268

```
259 Вызывает defaultValueReader.Require('(')
260 Объявляет — StringView namespaceString = defaultValueReader.GetConstQuotedString();
261 Вызывает defaultValueReader.Require(',')
262 Объявляет — StringView keyString = defaultValueReader.GetConstQuotedString();
263 Вызывает defaultValueReader.Require(')')
266 Вызывает innerDefaultValue.Append("LOCTABLE(").Append(namespaceString).Append(", ").Append(keyString).Append(')')
267 Возвращает true
```

<a id="sym-18531"></a>

## LocGenFormatNamedDefaultValue

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtTextProperty.cs, строка 273 · method

```
LocGenFormatNamedDefaultValue(UhtTextProperty property, IUhtTokenReader defaultValueReader, ref UhtToken macroToken, StringBuilder innerDefaultValue)
```

AST · строки 273–298

```
275 Вызывает innerDefaultValue.Append("LOCGEN_FORMAT_NAMED(")
276 Вызывает defaultValueReader.Require('(')
277 Если !SanitizeDefaultValue(property, defaultValueReader, innerDefaultValue, false)
279   Возвращает false
283 Вызывает defaultValueReader.TryOptional(',')
285 Объявляет — bool success = true;
286 Вызывает defaultValueReader.RequireList(')', ',', false, () => { StringView value = defaultValueReader.GetWrappedConstString(); defaultValueReader.Require(','); innerDefaultValue.Append(", \"").Append(value).Append("\", "); if (!SanitizeDefaultValue(property, defaultValueReader, innerDefaultValue, true)) { success = false; } })
296 Вызывает innerDefaultValue.Append(')')
297 Возвращает success
```

<a id="sym-18532"></a>

## LocGenFormatOrderedDefaultValue

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtTextProperty.cs, строка 303 · method

```
LocGenFormatOrderedDefaultValue(UhtTextProperty property, IUhtTokenReader defaultValueReader, ref UhtToken macroToken, StringBuilder innerDefaultValue)
```

AST · строки 303–326

```
305 Вызывает innerDefaultValue.Append("LOCGEN_FORMAT_ORDERED(")
306 Вызывает defaultValueReader.Require('(')
307 Если !SanitizeDefaultValue(property, defaultValueReader, innerDefaultValue, false)
309   Возвращает false
313 Вызывает defaultValueReader.TryOptional(',')
315 Объявляет — bool success = true;
316 Вызывает defaultValueReader.RequireList(')', ',', false, () => { innerDefaultValue.Append(", "); if (!SanitizeDefaultValue(property, defaultValueReader, innerDefaultValue, true)) { success = false; } })
324 Вызывает innerDefaultValue.Append(')')
325 Возвращает success
```

<a id="sym-18533"></a>

## LocGenNumberDefaultValue

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtTextProperty.cs, строка 331 · method

```
LocGenNumberDefaultValue(UhtTextProperty property, IUhtTokenReader defaultValueReader, ref UhtToken macroToken, StringBuilder innerDefaultValue)
```

AST · строки 331–334

```
333 Возвращает LocGenNumberOrPercentDefaultValue(defaultValueReader, ref macroToken, innerDefaultValue, NumberStyle.None)
```

<a id="sym-18534"></a>

## LocGenNumberGroupedDefaultValue

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtTextProperty.cs, строка 339 · method

```
LocGenNumberGroupedDefaultValue(UhtTextProperty property, IUhtTokenReader defaultValueReader, ref UhtToken macroToken, StringBuilder innerDefaultValue)
```

AST · строки 339–342

```
341 Возвращает LocGenNumberOrPercentDefaultValue(defaultValueReader, ref macroToken, innerDefaultValue, NumberStyle.Grouped)
```

<a id="sym-18535"></a>

## LocGenNumberUngroupedDefaultValue

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtTextProperty.cs, строка 347 · method

```
LocGenNumberUngroupedDefaultValue(UhtTextProperty property, IUhtTokenReader defaultValueReader, ref UhtToken macroToken, StringBuilder innerDefaultValue)
```

AST · строки 347–350

```
349 Возвращает LocGenNumberOrPercentDefaultValue(defaultValueReader, ref macroToken, innerDefaultValue, NumberStyle.Ungrouped)
```

<a id="sym-18536"></a>

## LocGenNumberCustomDefaultValue

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtTextProperty.cs, строка 355 · method

```
LocGenNumberCustomDefaultValue(UhtTextProperty property, IUhtTokenReader defaultValueReader, ref UhtToken macroToken, StringBuilder innerDefaultValue)
```

AST · строки 355–358

```
357 Возвращает LocGenNumberOrPercentDefaultValue(defaultValueReader, ref macroToken, innerDefaultValue, NumberStyle.Custom)
```

<a id="sym-18537"></a>

## LocGenPercentDefaultValue

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtTextProperty.cs, строка 363 · method

```
LocGenPercentDefaultValue(UhtTextProperty property, IUhtTokenReader defaultValueReader, ref UhtToken macroToken, StringBuilder innerDefaultValue)
```

AST · строки 363–366

```
365 Возвращает LocGenNumberOrPercentDefaultValue(defaultValueReader, ref macroToken, innerDefaultValue, NumberStyle.None)
```

<a id="sym-18538"></a>

## LocGenPercentGroupedDefaultValue

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtTextProperty.cs, строка 371 · method

```
LocGenPercentGroupedDefaultValue(UhtTextProperty property, IUhtTokenReader defaultValueReader, ref UhtToken macroToken, StringBuilder innerDefaultValue)
```

AST · строки 371–374

```
373 Возвращает LocGenNumberOrPercentDefaultValue(defaultValueReader, ref macroToken, innerDefaultValue, NumberStyle.Grouped)
```

<a id="sym-18539"></a>

## LocGenPercentUngroupedDefaultValue

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtTextProperty.cs, строка 379 · method

```
LocGenPercentUngroupedDefaultValue(UhtTextProperty property, IUhtTokenReader defaultValueReader, ref UhtToken macroToken, StringBuilder innerDefaultValue)
```

AST · строки 379–382

```
381 Возвращает LocGenNumberOrPercentDefaultValue(defaultValueReader, ref macroToken, innerDefaultValue, NumberStyle.Ungrouped)
```

<a id="sym-18540"></a>

## LocGenPercentCustomDefaultValue

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtTextProperty.cs, строка 387 · method

```
LocGenPercentCustomDefaultValue(UhtTextProperty property, IUhtTokenReader defaultValueReader, ref UhtToken macroToken, StringBuilder innerDefaultValue)
```

AST · строки 387–390

```
389 Возвращает LocGenNumberOrPercentDefaultValue(defaultValueReader, ref macroToken, innerDefaultValue, NumberStyle.Custom)
```

<a id="sym-18541"></a>

## LocGenCurrencyDefaultValue

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtTextProperty.cs, строка 395 · method

```
LocGenCurrencyDefaultValue(UhtTextProperty property, IUhtTokenReader defaultValueReader, ref UhtToken macroToken, StringBuilder innerDefaultValue)
```

AST · строки 395–414

```
397 Вызывает defaultValueReader.Require('(')
399 Объявляет — UhtToken token = defaultValueReader.GetToken();
400 Если !token.GetConstDouble(out double baseValue)
402   Возвращает false
405 Вызывает defaultValueReader.Require(',')
406 Объявляет — StringView currencyCode = defaultValueReader.GetConstQuotedString();
407 Вызывает defaultValueReader.Require(',')
408 Объявляет — StringView cultureNameString = defaultValueReader.GetConstQuotedString();
409 Вызывает defaultValueReader.Require(')')
412 Вызывает innerDefaultValue.Append("LOCGEN_CURRENCY(").Append((int)baseValue).Append(", ").Append(currencyCode).Append(", ").Append(cultureNameString).Append(')')
413 Возвращает true
```

<a id="sym-18542"></a>

## LocGenDateLocalDefaultValue

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtTextProperty.cs, строка 419 · method

```
LocGenDateLocalDefaultValue(UhtTextProperty property, IUhtTokenReader defaultValueReader, ref UhtToken macroToken, StringBuilder innerDefaultValue)
```

AST · строки 419–422

```
421 Возвращает LocGenDateTimeDefaultValue(defaultValueReader, ref macroToken, innerDefaultValue, true, false, false, false)
```

<a id="sym-18543"></a>

## LocGenDateUtcDefaultValue

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtTextProperty.cs, строка 427 · method

```
LocGenDateUtcDefaultValue(UhtTextProperty property, IUhtTokenReader defaultValueReader, ref UhtToken macroToken, StringBuilder innerDefaultValue)
```

AST · строки 427–430

```
429 Возвращает LocGenDateTimeDefaultValue(defaultValueReader, ref macroToken, innerDefaultValue, true, false, true, false)
```

<a id="sym-18544"></a>

## LocGenTimeLocalDefaultValue

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtTextProperty.cs, строка 435 · method

```
LocGenTimeLocalDefaultValue(UhtTextProperty property, IUhtTokenReader defaultValueReader, ref UhtToken macroToken, StringBuilder innerDefaultValue)
```

AST · строки 435–438

```
437 Возвращает LocGenDateTimeDefaultValue(defaultValueReader, ref macroToken, innerDefaultValue, false, true, false, false)
```

<a id="sym-18545"></a>

## LocGenTimeUtcDefaultValue

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtTextProperty.cs, строка 443 · method

```
LocGenTimeUtcDefaultValue(UhtTextProperty property, IUhtTokenReader defaultValueReader, ref UhtToken macroToken, StringBuilder innerDefaultValue)
```

AST · строки 443–446

```
445 Возвращает LocGenDateTimeDefaultValue(defaultValueReader, ref macroToken, innerDefaultValue, false, true, true, false)
```

<a id="sym-18546"></a>

## LocGenDateTimeLocalDefaultValue

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtTextProperty.cs, строка 451 · method

```
LocGenDateTimeLocalDefaultValue(UhtTextProperty property, IUhtTokenReader defaultValueReader, ref UhtToken macroToken, StringBuilder innerDefaultValue)
```

AST · строки 451–454

```
453 Возвращает LocGenDateTimeDefaultValue(defaultValueReader, ref macroToken, innerDefaultValue, true, true, false, false)
```

<a id="sym-18547"></a>

## LocGenDateTimeUtcDefaultValue

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtTextProperty.cs, строка 459 · method

```
LocGenDateTimeUtcDefaultValue(UhtTextProperty property, IUhtTokenReader defaultValueReader, ref UhtToken macroToken, StringBuilder innerDefaultValue)
```

AST · строки 459–462

```
461 Возвращает LocGenDateTimeDefaultValue(defaultValueReader, ref macroToken, innerDefaultValue, true, true, true, false)
```

<a id="sym-18548"></a>

## LocGenDateTimeCustomLocalDefaultValue

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtTextProperty.cs, строка 467 · method

```
LocGenDateTimeCustomLocalDefaultValue(UhtTextProperty property, IUhtTokenReader defaultValueReader, ref UhtToken macroToken, StringBuilder innerDefaultValue)
```

AST · строки 467–470

```
469 Возвращает LocGenDateTimeDefaultValue(defaultValueReader, ref macroToken, innerDefaultValue, true, true, false, true)
```

<a id="sym-18549"></a>

## LocGenDateTimeCustomUtcDefaultValue

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtTextProperty.cs, строка 475 · method

```
LocGenDateTimeCustomUtcDefaultValue(UhtTextProperty property, IUhtTokenReader defaultValueReader, ref UhtToken macroToken, StringBuilder innerDefaultValue)
```

AST · строки 475–478

```
477 Возвращает LocGenDateTimeDefaultValue(defaultValueReader, ref macroToken, innerDefaultValue, true, true, true, true)
```

<a id="sym-18550"></a>

## LocGenToUpperDefaultValue

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtTextProperty.cs, строка 482 · method

```
LocGenToUpperDefaultValue(UhtTextProperty property, IUhtTokenReader defaultValueReader, ref UhtToken macroToken, StringBuilder innerDefaultValue)
```

AST · строки 482–485

```
484 Возвращает LocGenTransformDefaultValue(property, defaultValueReader, ref macroToken, innerDefaultValue)
```

<a id="sym-18551"></a>

## LocGenToLowerDefaultValue

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtTextProperty.cs, строка 489 · method

```
LocGenToLowerDefaultValue(UhtTextProperty property, IUhtTokenReader defaultValueReader, ref UhtToken macroToken, StringBuilder innerDefaultValue)
```

AST · строки 489–492

```
491 Возвращает LocGenTransformDefaultValue(property, defaultValueReader, ref macroToken, innerDefaultValue)
```

<a id="sym-18552"></a>

## SanitizeDefaultValue

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtTextProperty.cs, строка 496 · method

```
SanitizeDefaultValue(UhtTextProperty property, IUhtTokenReader defaultValueReader, StringBuilder innerDefaultValue, bool allowNumerics)
```

AST · строки 496–500

```
498 Объявляет — UhtToken token = defaultValueReader.GetToken();
499 Возвращает SanitizeDefaultValue(property, defaultValueReader, ref token, innerDefaultValue, allowNumerics)
```

<a id="sym-18553"></a>

## SanitizeDefaultValue

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtTextProperty.cs, строка 502 · method

```
SanitizeDefaultValue(UhtTextProperty property, IUhtTokenReader defaultValueReader, ref UhtToken token, StringBuilder innerDefaultValue, bool allowNumerics)
```

AST · строки 502–539

```
504 Выбор ветви — switch (token.TokenType)
505   Операция — { case UhtTokenType.Identifier: if (property.Session.TryGetLocTextDefaultValue(token.Value, out UhtLocTextDefaultValue locTextDefaultValue)) { if (locTextDefaultValue.Delegate(property, defaultValueReader, ref token, innerDefaultValue)) { return true; } } return false; case UhtTokenType.StringConst: innerDefaultValue.Append(token.Value); return true; case UhtTokenType.DecimalConst: if (allowNumerics) { FormatDecimal(ref token, innerDefaultValue); return true; } return false; case UhtTokenType.FloatConst: if (allowNumerics) { FormatFloat(ref token, innerDefaultValue); return true; } return false; default: return false; }
```

<a id="sym-18554"></a>

## FormatDecimal

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtTextProperty.cs, строка 541 · method

```
FormatDecimal(ref UhtToken token, StringBuilder innerDefaultValue)
```

AST · строки 541–574

```
543 Объявляет — ReadOnlySpan<char> span = token.Value.Span;
544 Объявляет — int suffixStart = span.Length;
545 Объявляет — bool isUnsigned = false;
546 Цикл с условием — while (suffixStart > 0)
548   Объявляет — char c = span[suffixStart - 1];
549   Если UhtFCString.IsUnsignedMarker(c)
551     Записывает в isUnsigned значение true
552     Операция — suffixStart--
554   Иначе
554     Если UhtFCString.IsLongMarker(c)
556       Операция — suffixStart--
559     Иначе
560       Выходит из ближайшего цикла или switch — break;
563 Если token.GetConstLong(out long value)
565   Если isUnsigned
567     Вызывает innerDefaultValue.Append((ulong)value).Append('u')
570   Иначе
571     Вызывает innerDefaultValue.Append(value)
```

<a id="sym-18555"></a>

## FormatFloat

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtTextProperty.cs, строка 576 · method

```
FormatFloat(ref UhtToken token, StringBuilder innerDefaultValue)
```

AST · строки 576–588

```
578 Объявляет — char c = token.Value.Span[^1];
579 Объявляет — bool isFloat = UhtFCString.IsFloatMarker(c);
580 Если token.GetConstDouble(out double value)
582   Вызывает innerDefaultValue.AppendFormat(CultureInfo.InvariantCulture, "{0:F6}", value)
583   Если isFloat
585     Вызывает innerDefaultValue.Append(c)
```

<a id="sym-18556"></a>

## LocGenNumberOrPercentDefaultValue

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtTextProperty.cs, строка 598 · method

```
LocGenNumberOrPercentDefaultValue(IUhtTokenReader defaultValueReader, ref UhtToken macroToken, StringBuilder innerDefaultValue, NumberStyle numberStyle)
```

AST · строки 598–706

```
600 Вызывает innerDefaultValue.Append(macroToken.Value.ToString())
601 Вызывает defaultValueReader.Require('(')
602 Вызывает innerDefaultValue.Append('(')
604 Объявляет — UhtToken token = defaultValueReader.GetToken();
605 Выбор ветви — switch (token.TokenType)
606   Операция — { case UhtTokenType.DecimalConst: FormatDecimal(ref token, innerDefaultValue); break; case UhtTokenType.FloatConst: FormatFloat(ref token, innerDefaultValue); break; default: return false; }
618 Вызывает defaultValueReader.Require(',')
619 Вызывает innerDefaultValue.Append(", ")
621 Если numberStyle == NumberStyle.Custom
623   Цикл с условием — while (true)
625     Объявляет — UhtToken customToken = defaultValueReader.GetToken();
626     Если !customToken.IsIdentifier()
628       Возвращает false
630     Вызывает innerDefaultValue.Append(customToken.Value)
632     Вызывает defaultValueReader.Require('(')
633     Вызывает innerDefaultValue.Append('(')
635     Выбор ветви — switch (customToken.Value.ToString())
636       Операция — { case "SetAlwaysSign": case "SetUseGrouping": { UhtToken booleanToken = defaultValueReader.GetToken(); if (booleanToken.IsIdentifier("true")) { innerDefaultValue.Append("true"); } else if (booleanToken.IsIdentifier("false")) { innerDefaultValue.Append("false"); } else { return false; } } break; case "SetRoundingMode": { defaultValueReader.Require("ERoundingMode"); defaultValueReader.Require("::"); StringView identifier = defaultValueReader.GetIdentifier().Value; innerDefaultValue.Append("ERoundingMode::").Append(identifier); } break; case "SetMinimumIntegralDigits": case "SetMaximumIntegralDigits": case "SetMinimumFractionalDigits": case "MaximumFractionalDigits": { UhtToken numericToken = defaultValueReader.GetToken(); if (numericToken.GetConstInt(out int value)) { innerDefaultValue.Append(value); } else { return false; } } break; default: return false; }
686     Вызывает defaultValueReader.Require(')')
687     Вызывает innerDefaultValue.Append(')')
689     Если !defaultValueReader.TryOptional('.')
691       Выходит из ближайшего цикла или switch — break;
693     Вызывает innerDefaultValue.Append('.')
696   Вызывает defaultValueReader.Require(',')
697   Вызывает innerDefaultValue.Append(", ")
700 Объявляет — StringView _ = defaultValueReader.GetConstQuotedString();
701 Вызывает innerDefaultValue.Append("\"\"")
703 Вызывает defaultValueReader.Require(')')
704 Вызывает innerDefaultValue.Append(')')
705 Возвращает true
```

<a id="sym-18557"></a>

## FormatDateTimeStyle

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtTextProperty.cs, строка 708 · method

```
FormatDateTimeStyle(IUhtTokenReader defaultValueReader, StringBuilder innerDefaultValue)
```

AST · строки 708–715

```
710 Вызывает defaultValueReader.Require(',')
711 Вызывает defaultValueReader.Require("EDateTimeStyle")
712 Вызывает defaultValueReader.Require("::")
713 Объявляет — StringView identifier = defaultValueReader.GetIdentifier().Value;
714 Вызывает innerDefaultValue.Append(", EDateTimeStyle::").Append(identifier)
```

<a id="sym-18558"></a>

## LocGenDateTimeDefaultValue

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtTextProperty.cs, строка 717 · method

```
LocGenDateTimeDefaultValue(IUhtTokenReader defaultValueReader, ref UhtToken macroToken, StringBuilder innerDefaultValue, bool isDate, bool isTime, bool isUtc, bool isCustom)
```

AST · строки 717–782

```
719 Вызывает defaultValueReader.Require('(')
720 Вызывает innerDefaultValue.Append(macroToken.Value).Append('(')
722 Объявляет — long unixTimestampValue;
723 Объявляет — UhtToken timestampToken = defaultValueReader.GetToken();
724 Выбор ветви — switch (timestampToken.TokenType)
725   Операция — { case UhtTokenType.FloatConst: if (timestampToken.GetConstDouble(out double value)) { unixTimestampValue = (long)value; break; } else { return false; } case UhtTokenType.DecimalConst: if (!timestampToken.GetConstLong(out unixTimestampValue)) { return false; } break; default: return false; }
748 Вызывает innerDefaultValue.Append(unixTimestampValue)
750 Если isCustom
752   Вызывает defaultValueReader.Require(',')
753   Объявляет — StringView customPattern = defaultValueReader.GetConstQuotedString();
754   Вызывает innerDefaultValue.Append(", ").Append(customPattern)
757 Иначе
758   Если isDate
760     Вызывает FormatDateTimeStyle(defaultValueReader, innerDefaultValue)
762   Если isTime
764     Вызывает FormatDateTimeStyle(defaultValueReader, innerDefaultValue)
768 Если isUtc
770   Вызывает defaultValueReader.Require(',')
771   Объявляет — StringView timeZone = defaultValueReader.GetConstQuotedString();
772   Вызывает innerDefaultValue.Append(", ").Append(timeZone)
775 Вызывает defaultValueReader.Require(',')
776 Объявляет — StringView _ = defaultValueReader.GetConstQuotedString();
777 Вызывает innerDefaultValue.Append(", ").Append("\"\"")
779 Вызывает defaultValueReader.Require(')')
780 Вызывает innerDefaultValue.Append(')')
781 Возвращает true
```

<a id="sym-18559"></a>

## LocGenTransformDefaultValue

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtTextProperty.cs, строка 784 · method

```
LocGenTransformDefaultValue(UhtTextProperty property, IUhtTokenReader defaultValueReader, ref UhtToken macroToken, StringBuilder innerDefaultValue)
```

AST · строки 784–795

```
786 Вызывает innerDefaultValue.Append(macroToken.Value).Append('(')
787 Вызывает defaultValueReader.Require('(')
788 Если !SanitizeDefaultValue(property, defaultValueReader, innerDefaultValue, false)
790   Возвращает false
792 Вызывает defaultValueReader.Require(')')
793 Вызывает innerDefaultValue.Append(')')
794 Возвращает true
```

<a id="sym-18560"></a>

## UhtUInt16Property

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtUInt16Property.cs, строка 35 · method

```
UhtUInt16Property(UhtPropertySettings propertySettings)
```

Границы Ctags · строки 35–37

```
36 Пустое тело функции.
```

<a id="sym-18561"></a>

## UhtUInt16Property

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtUInt16Property.cs, строка 44 · method

```
UhtUInt16Property(UhtInputCacheReader reader, UhtType outer)
```

Границы Ctags · строки 44–46

```
45 Пустое тело функции.
```

<a id="sym-18562"></a>

## Write

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtUInt16Property.cs, строка 52 · method

```
Write(UhtInputCacheWriter writer)
```

AST · строки 52–55

```
54 Вызывает base.Write(writer)
```

<a id="sym-18563"></a>

## SanitizeDefaultValue

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtUInt16Property.cs, строка 58 · method

```
SanitizeDefaultValue(IUhtTokenReader defaultValueReader, StringBuilder innerDefaultValue)
```

AST · строки 58–61

```
60 Возвращает false
```

<a id="sym-18564"></a>

## IsSameType

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtUInt16Property.cs, строка 64 · method

```
IsSameType(UhtProperty other)
```

AST · строки 64–67

```
66 Возвращает other is UhtUInt16Property
```

<a id="sym-18565"></a>

## UInt16Property

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtUInt16Property.cs, строка 73 · method

```
UInt16Property(UhtPropertyResolveArgs args)
```

AST · строки 73–83

```
75 Если args.PropertySettings.IsBitfield
77   Возвращает new UhtBoolProperty(args.PropertySettings, UhtBoolType.UInt8)
80 Иначе
81   Возвращает new UhtUInt16Property(args.PropertySettings)
```

<a id="sym-18566"></a>

## UhtUInt32Property

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtUInt32Property.cs, строка 35 · method

```
UhtUInt32Property(UhtPropertySettings propertySettings)
```

Границы Ctags · строки 35–38

```
37 Обновляет PropertyCaps операцией |= с UhtPropertyCaps.SupportsRigVM
```

<a id="sym-18567"></a>

## UhtUInt32Property

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtUInt32Property.cs, строка 45 · method

```
UhtUInt32Property(UhtInputCacheReader reader, UhtType outer)
```

Границы Ctags · строки 45–47

```
46 Пустое тело функции.
```

<a id="sym-18568"></a>

## Write

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtUInt32Property.cs, строка 53 · method

```
Write(UhtInputCacheWriter writer)
```

AST · строки 53–56

```
55 Вызывает base.Write(writer)
```

<a id="sym-18569"></a>

## SanitizeDefaultValue

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtUInt32Property.cs, строка 59 · method

```
SanitizeDefaultValue(IUhtTokenReader defaultValueReader, StringBuilder innerDefaultValue)
```

AST · строки 59–62

```
61 Возвращает false
```

<a id="sym-18570"></a>

## IsSameType

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtUInt32Property.cs, строка 65 · method

```
IsSameType(UhtProperty other)
```

AST · строки 65–68

```
67 Возвращает other is UhtUInt32Property
```

<a id="sym-18571"></a>

## UInt32Property

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtUInt32Property.cs, строка 74 · method

```
UInt32Property(UhtPropertyResolveArgs args)
```

AST · строки 74–84

```
76 Если args.PropertySettings.IsBitfield
78   Возвращает new UhtBoolProperty(args.PropertySettings, UhtBoolType.UInt8)
81 Иначе
82   Возвращает new UhtUInt32Property(args.PropertySettings)
```

<a id="sym-18572"></a>

## UnsignedProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtUInt32Property.cs, строка 90 · method

```
UnsignedProperty(UhtPropertyResolveArgs args)
```

AST · строки 90–93

```
92 Возвращает new UhtUInt32Property(args.PropertySettings)
```

<a id="sym-18573"></a>

## UhtUInt64Property

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtUInt64Property.cs, строка 35 · method

```
UhtUInt64Property(UhtPropertySettings propertySettings)
```

Границы Ctags · строки 35–37

```
36 Пустое тело функции.
```

<a id="sym-18574"></a>

## UhtUInt64Property

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtUInt64Property.cs, строка 44 · method

```
UhtUInt64Property(UhtInputCacheReader reader, UhtType outer)
```

Границы Ctags · строки 44–46

```
45 Пустое тело функции.
```

<a id="sym-18575"></a>

## Write

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtUInt64Property.cs, строка 52 · method

```
Write(UhtInputCacheWriter writer)
```

AST · строки 52–55

```
54 Вызывает base.Write(writer)
```

<a id="sym-18576"></a>

## SanitizeDefaultValue

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtUInt64Property.cs, строка 58 · method

```
SanitizeDefaultValue(IUhtTokenReader defaultValueReader, StringBuilder innerDefaultValue)
```

AST · строки 58–61

```
60 Возвращает false
```

<a id="sym-18577"></a>

## IsSameType

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtUInt64Property.cs, строка 64 · method

```
IsSameType(UhtProperty other)
```

AST · строки 64–67

```
66 Возвращает other is UhtUInt64Property
```

<a id="sym-18578"></a>

## UInt64Property

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtUInt64Property.cs, строка 73 · method

```
UInt64Property(UhtPropertyResolveArgs args)
```

AST · строки 73–83

```
75 Если args.PropertySettings.IsBitfield
77   Возвращает new UhtBoolProperty(args.PropertySettings, UhtBoolType.UInt8)
80 Иначе
81   Возвращает new UhtUInt64Property(args.PropertySettings)
```

<a id="sym-18579"></a>

## UhtUtf8StrProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtUtf8StrProperty.cs, строка 43 · method

```
UhtUtf8StrProperty(UhtPropertySettings propertySettings)
```

Границы Ctags · строки 43–48

```
46 Обновляет PropertyCaps операцией |= с UhtPropertyCaps.PassCppArgsByRef
```

<a id="sym-18580"></a>

## UhtUtf8StrProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtUtf8StrProperty.cs, строка 55 · method

```
UhtUtf8StrProperty(UhtInputCacheReader reader, UhtType outer)
```

Границы Ctags · строки 55–57

```
56 Пустое тело функции.
```

<a id="sym-18581"></a>

## Write

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtUtf8StrProperty.cs, строка 63 · method

```
Write(UhtInputCacheWriter writer)
```

AST · строки 63–66

```
65 Вызывает base.Write(writer)
```

<a id="sym-18582"></a>

## AppendNullConstructorArg

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtUtf8StrProperty.cs, строка 69 · method

```
AppendNullConstructorArg(StringBuilder builder, bool isInitializer)
```

AST · строки 69–73

```
71 Вызывает builder.Append("TEXT(\"\")")
72 Возвращает builder
```

<a id="sym-18583"></a>

## SanitizeDefaultValue

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtUtf8StrProperty.cs, строка 76 · method

```
SanitizeDefaultValue(IUhtTokenReader defaultValueReader, StringBuilder innerDefaultValue)
```

AST · строки 76–81

```
78 Объявляет — StringView value = defaultValueReader.GetTypedConstString("FUtf8String");
79 Вызывает innerDefaultValue.Append(value)
80 Возвращает true
```

<a id="sym-18584"></a>

## IsSameType

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtUtf8StrProperty.cs, строка 84 · method

```
IsSameType(UhtProperty other)
```

AST · строки 84–87

```
86 Возвращает other is UhtUtf8StrProperty
```

<a id="sym-18585"></a>

## ValidateFunctionArgument

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtUtf8StrProperty.cs, строка 90 · method

```
ValidateFunctionArgument(UhtFunction function, UhtValidationOptions options)
```

AST · строки 90–104

```
92 Вызывает base.ValidateFunctionArgument(function, options)
94 Если function.FunctionFlags.HasAnyFlags(EFunctionFlags.Net)
96   Если !function.FunctionFlags.HasAnyFlags(EFunctionFlags.NetRequest)
98     Если RefQualifier != UhtPropertyRefQualifier.ConstRef && !IsStaticArray
100       Вызывает this.LogError("Replicated FUtf8String parameters must be passed by const reference")
```

<a id="sym-18586"></a>

## Utf8StrProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtUtf8StrProperty.cs, строка 109 · method

```
Utf8StrProperty(UhtPropertyResolveArgs args)
```

AST · строки 109–140

```
111 Объявляет — UhtPropertySettings propertySettings = args.PropertySettings;
112 Объявляет — IUhtTokenReader tokenReader = args.TokenReader;
114 Если !args.SkipExpectedType()
116   Возвращает null
118 Объявляет — UhtUtf8StrProperty property = new(propertySettings);
119 Если property.PropertyCategory != UhtPropertyCategory.Member
121   Если tokenReader.TryOptional('&')
123     Если property.PropertyFlags.HasAnyFlags(EPropertyFlags.ConstParm)
125       Обновляет property.PropertyFlags операцией &= с ~EPropertyFlags.ConstParm
128       Записывает в property.RefQualifier значение UhtPropertyRefQualifier.ConstRef
131     Иначе
132       Обновляет property.PropertyFlags операцией |= с EPropertyFlags.OutParm
135       Записывает в property.RefQualifier значение UhtPropertyRefQualifier.NonConstRef
139 Возвращает property
```

<a id="sym-18587"></a>

## UhtVerseCellProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtVerseCellProperty.cs, строка 47 · method

```
UhtVerseCellProperty(UhtPropertySettings propertySettings, string type)
```

Границы Ctags · строки 47–50

```
49 Записывает в Cell значение type
```

<a id="sym-18588"></a>

## UhtVerseCellProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtVerseCellProperty.cs, строка 57 · method

```
UhtVerseCellProperty(UhtInputCacheReader reader, UhtType outer)
```

Границы Ctags · строки 57–60

```
59 Записывает в Cell значение reader.ReadString()
```

<a id="sym-18589"></a>

## Write

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtVerseCellProperty.cs, строка 66 · method

```
Write(UhtInputCacheWriter writer)
```

AST · строки 66–70

```
68 Вызывает base.Write(writer)
69 Вызывает writer.WriteString(Cell)
```

<a id="sym-18590"></a>

## AppendText

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtVerseCellProperty.cs, строка 73 · method

```
AppendText(StringBuilder builder, UhtPropertyTextType textType, bool isTemplateArgument)
```

AST · строки 73–76

```
75 Возвращает builder.Append("Verse::TWriteBarrier<").Append(Cell).Append('>')
```

<a id="sym-18591"></a>

## AppendNullConstructorArg

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtVerseCellProperty.cs, строка 79 · method

```
AppendNullConstructorArg(StringBuilder builder, bool isInitializer)
```

AST · строки 79–83

```
81 Вызывает builder.AppendPropertyText(this, UhtPropertyTextType.Construction).Append("()")
82 Возвращает builder
```

<a id="sym-18592"></a>

## SanitizeDefaultValue

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtVerseCellProperty.cs, строка 86 · method

```
SanitizeDefaultValue(IUhtTokenReader defaultValueReader, StringBuilder innerDefaultValue)
```

AST · строки 86–89

```
88 Возвращает false
```

<a id="sym-18593"></a>

## IsSameType

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtVerseCellProperty.cs, строка 92 · method

```
IsSameType(UhtProperty other)
```

AST · строки 92–95

```
94 Возвращает other is UhtVerseCellProperty
```

<a id="sym-18594"></a>

## VerseProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtVerseCellProperty.cs, строка 101 · method

```
VerseProperty(UhtPropertyResolveArgs args)
```

AST · строки 101–122

```
103 Если args.PropertySettings.PropertyCategory != UhtPropertyCategory.Member
105   Вызывает args.TokenReader.LogError("TWriteBarrier properties cannot be used as function parameters or returns")
108 Если !args.SkipExpectedType()
110   Возвращает null
113 Объявляет — UhtToken identifier = new();
114 Вызывает args.TokenReader .Require("<") .OptionalNamespace("Verse") .RequireIdentifier((ref UhtToken token) => { identifier = token; }) .Require(">")
120 Объявляет — UhtVerseCellProperty property = new(args.PropertySettings, identifier.ToString());
121 Возвращает property
```

<a id="sym-18595"></a>

## UhtVerseClassProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtVerseClassProperty.cs, строка 30 · method

```
UhtVerseClassProperty(UhtPropertySettings propertySettings, UhtObjectCppForm cppForm, UhtClass referencedClass, EPropertyFlags extraFlags = EPropertyFlags.None)
```

Границы Ctags · строки 30–37

```
33 Если !cppForm.IsValidForVerseClassProperty()
35   Выбрасывает исключение — throw new UhtIceException($"Improper UhtObjectCppForm.{cppForm} for an UhtVerseClassProperty");
```

<a id="sym-18596"></a>

## UhtVerseClassProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtVerseClassProperty.cs, строка 44 · method

```
UhtVerseClassProperty(UhtInputCacheReader reader, UhtType outer)
```

Границы Ctags · строки 44–46

```
45 Пустое тело функции.
```

<a id="sym-18597"></a>

## Write

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtVerseClassProperty.cs, строка 52 · method

```
Write(UhtInputCacheWriter writer)
```

AST · строки 52–55

```
54 Вызывает base.Write(writer)
```

<a id="sym-18598"></a>

## AppendParamsDefExtra

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtVerseClassProperty.cs, строка 58 · method

```
AppendParamsDefExtra(StringBuilder builder, IUhtPropertyMemberContext context, UhtCppIdentifier identifier)
```

AST · строки 58–64

```
60 Вызывает base.AppendParamsDefExtra(builder, context, identifier)
61 Вызывает builder.Append($"{RequiresConcreteValue()}, ")
62 Вызывает builder.Append($"{RequiresCastableValue()}, ")
63 Возвращает builder
```

<a id="sym-18599"></a>

## AppendConstInitDefExtra

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtVerseClassProperty.cs, строка 67 · method

```
AppendConstInitDefExtra(StringBuilder builder, IUhtPropertyMemberContext context, UhtCppIdentifier identifier)
```

AST · строки 67–73

```
69 Вызывает base.AppendConstInitDefExtra(builder, context, identifier)
70 Вызывает builder.Append($"{RequiresConcreteValue()}, ")
71 Вызывает builder.Append($"{RequiresCastableValue()}, ")
72 Возвращает builder
```

<a id="sym-18600"></a>

## RequiresConcreteValue

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtVerseClassProperty.cs, строка 79 · method

```
RequiresConcreteValue()
```

AST · строки 79–86

```
81 Возвращает CppForm == UhtObjectCppForm.VerseConcreteType || CppForm == UhtObjectCppForm.VerseConcreteSubtype || CppForm == UhtObjectCppForm.VerseCastableConcreteType || CppForm == UhtObjectCppForm.VerseCastableConcreteSubtype ? "true" : "false"
```

<a id="sym-18601"></a>

## RequiresCastableValue

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtVerseClassProperty.cs, строка 92 · method

```
RequiresCastableValue()
```

AST · строки 92–99

```
94 Возвращает CppForm == UhtObjectCppForm.VerseCastableType || CppForm == UhtObjectCppForm.VerseCastableSubtype || CppForm == UhtObjectCppForm.VerseCastableConcreteType || CppForm == UhtObjectCppForm.VerseCastableConcreteSubtype ? "true" : "false"
```

<a id="sym-18602"></a>

## UhtVerseStringProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtVerseStringProperty.cs, строка 49 · method

```
UhtVerseStringProperty(UhtPropertySettings propertySettings)
```

Границы Ctags · строки 49–57

```
51 Обновляет PropertyCaps операцией |= с UhtPropertyCaps.SupportsVerse
52 Объявляет — UhtPropertySettings charTypePropertySettings = new();
53 Вызывает charTypePropertySettings.Reset(this, 0, PropertyCategory, 0)
54 Записывает в charTypePropertySettings.SourceName значение propertySettings.SourceName
55 Записывает в CharTypeProperty значение new UhtByteProperty(propertySettings)
56 Обновляет CharTypeProperty.PropertyCaps операцией |= с UhtPropertyCaps.SupportsVerse
```

<a id="sym-18603"></a>

## UhtVerseStringProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtVerseStringProperty.cs, строка 64 · method

```
UhtVerseStringProperty(UhtInputCacheReader reader, UhtType outer)
```

Границы Ctags · строки 64–67

```
66 Записывает в CharTypeProperty значение (reader.ReadType() as UhtProperty)!
```

<a id="sym-18604"></a>

## Write

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtVerseStringProperty.cs, строка 73 · method

```
Write(UhtInputCacheWriter writer)
```

AST · строки 73–77

```
75 Вызывает base.Write(writer)
76 Вызывает writer.WriteType(CharTypeProperty)
```

<a id="sym-18605"></a>

## AppendText

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtVerseStringProperty.cs, строка 80 · method

```
AppendText(StringBuilder builder, UhtPropertyTextType textType, bool isTemplateArgument)
```

AST · строки 80–93

```
82 Выбор ветви — switch (textType)
83   Операция — { case UhtPropertyTextType.VerseMangledType: builder.Append("[]char"); break; default: base.AppendText(builder, textType, isTemplateArgument); break; }
92 Возвращает builder
```

<a id="sym-18606"></a>

## NeedsGCBarrierWhenPassedToFunctionImpl

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtVerseStringProperty.cs, строка 96 · method

```
NeedsGCBarrierWhenPassedToFunctionImpl(UhtFunction function)
```

AST · строки 96–99

```
98 Возвращает CharTypeProperty.NeedsGCBarrierWhenPassedToFunction(function)
```

<a id="sym-18607"></a>

## Validate

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtVerseStringProperty.cs, строка 102 · method

```
Validate(UhtStruct outerStruct, UhtProperty outermostProperty, UhtValidationOptions options)
```

AST · строки 102–106

```
104 Вызывает base.Validate(outerStruct, outermostProperty, options)
105 Вызывает CharTypeProperty.Validate(outerStruct, outermostProperty, options)
```

<a id="sym-18608"></a>

## ScanForInstancedReferenced

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtVerseStringProperty.cs, строка 109 · method

```
ScanForInstancedReferenced(bool deepScan)
```

AST · строки 109–112

```
111 Возвращает CharTypeProperty.ScanForInstancedReferenced(deepScan)
```

<a id="sym-18609"></a>

## IsAllowedInOptionalClass

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtVerseStringProperty.cs, строка 115 · method

```
IsAllowedInOptionalClass([NotNullWhen(false)] out string? propPath)
```

AST · строки 115–118

```
117 Возвращает CharTypeProperty.IsAllowedInOptionalClass(out propPath)
```

<a id="sym-18610"></a>

## EnumerateReferencedTypes

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtVerseStringProperty.cs, строка 121 · method

```
EnumerateReferencedTypes()
```

AST · строки 121–127

```
123 Перебор — foreach (UhtType type in CharTypeProperty.EnumerateReferencedTypes())
125   Передаёт управление итератору — yield return type;
```

<a id="sym-18611"></a>

## AppendNullConstructorArg

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtVerseStringProperty.cs, строка 130 · method

```
AppendNullConstructorArg(StringBuilder builder, bool isInitializer)
```

AST · строки 130–134

```
132 Вызывает builder.AppendPropertyText(this, UhtPropertyTextType.Construction).Append("()")
133 Возвращает builder
```

<a id="sym-18612"></a>

## EnumerateChildProperties

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtVerseStringProperty.cs, строка 137 · method

```
EnumerateChildProperties(UhtCppIdentifier identifier, UhtChildPropertyOrder order)
```

AST · строки 137–140

```
139 Передаёт управление итератору — yield return new(CharTypeProperty, identifier.AppendSuffix("_Inner"));
```

<a id="sym-18613"></a>

## AppendObjectHashes

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtVerseStringProperty.cs, строка 143 · method

```
AppendObjectHashes(StringBuilder builder, int startingLength, IUhtPropertyMemberContext context)
```

AST · строки 143–146

```
145 Вызывает CharTypeProperty.AppendObjectHashes(builder, startingLength, context)
```

<a id="sym-18614"></a>

## SanitizeDefaultValue

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtVerseStringProperty.cs, строка 149 · method

```
SanitizeDefaultValue(IUhtTokenReader defaultValueReader, StringBuilder innerDefaultValue)
```

AST · строки 149–152

```
151 Возвращает false
```

<a id="sym-18615"></a>

## IsSameType

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtVerseStringProperty.cs, строка 155 · method

```
IsSameType(UhtProperty other)
```

AST · строки 155–162

```
157 Если other is UhtVerseStringProperty otherString
159   Возвращает CharTypeProperty.IsSameType(otherString.CharTypeProperty)
161 Возвращает false
```

<a id="sym-18616"></a>

## VerseStringProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtVerseStringProperty.cs, строка 168 · method

```
VerseStringProperty(UhtPropertyResolveArgs args)
```

AST · строки 168–171

```
170 Возвращает new UhtVerseStringProperty(args.PropertySettings)
```

<a id="sym-18617"></a>

## UhtVerseValueProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtVerseValueProperty.cs, строка 42 · method

```
UhtVerseValueProperty(UhtPropertySettings propertySettings)
```

Границы Ctags · строки 42–45

```
44 Обновляет PropertyCaps операцией |= с UhtPropertyCaps.SupportsVerse
```

<a id="sym-18618"></a>

## UhtVerseValueProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtVerseValueProperty.cs, строка 52 · method

```
UhtVerseValueProperty(UhtInputCacheReader reader, UhtType outer)
```

Границы Ctags · строки 52–54

```
53 Пустое тело функции.
```

<a id="sym-18619"></a>

## Write

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtVerseValueProperty.cs, строка 60 · method

```
Write(UhtInputCacheWriter writer)
```

AST · строки 60–63

```
62 Вызывает base.Write(writer)
```

<a id="sym-18620"></a>

## AppendNullConstructorArg

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtVerseValueProperty.cs, строка 66 · method

```
AppendNullConstructorArg(StringBuilder builder, bool isInitializer)
```

AST · строки 66–70

```
68 Вызывает builder.AppendPropertyText(this, UhtPropertyTextType.Construction).Append("()")
69 Возвращает builder
```

<a id="sym-18621"></a>

## SanitizeDefaultValue

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtVerseValueProperty.cs, строка 73 · method

```
SanitizeDefaultValue(IUhtTokenReader defaultValueReader, StringBuilder innerDefaultValue)
```

AST · строки 73–76

```
75 Возвращает false
```

<a id="sym-18622"></a>

## IsSameType

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtVerseValueProperty.cs, строка 79 · method

```
IsSameType(UhtProperty other)
```

AST · строки 79–82

```
81 Возвращает other is UhtVerseValueProperty
```

<a id="sym-18623"></a>

## VerseProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtVerseValueProperty.cs, строка 87 · method

```
VerseProperty(UhtPropertyResolveArgs args)
```

AST · строки 87–91

```
89 Объявляет — UhtVerseValueProperty property = new(args.PropertySettings);
90 Возвращает property
```

<a id="sym-18624"></a>

## UhtVoidProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtVoidProperty.cs, строка 32 · method

```
UhtVoidProperty(UhtPropertySettings propertySettings)
```

Границы Ctags · строки 32–34

```
33 Пустое тело функции.
```

<a id="sym-18625"></a>

## UhtVoidProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtVoidProperty.cs, строка 41 · method

```
UhtVoidProperty(UhtInputCacheReader reader, UhtType outer)
```

Границы Ctags · строки 41–43

```
42 Пустое тело функции.
```

<a id="sym-18626"></a>

## Write

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtVoidProperty.cs, строка 49 · method

```
Write(UhtInputCacheWriter writer)
```

AST · строки 49–52

```
51 Вызывает base.Write(writer)
```

<a id="sym-18627"></a>

## AppendFunctionThunkParameterGet

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtVoidProperty.cs, строка 55 · method

```
AppendFunctionThunkParameterGet(StringBuilder builder)
```

AST · строки 55–58

```
57 Выбрасывает исключение — throw new NotImplementedException();
```

<a id="sym-18628"></a>

## AppendNullConstructorArg

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtVoidProperty.cs, строка 61 · method

```
AppendNullConstructorArg(StringBuilder builder, bool isInitializer)
```

AST · строки 61–64

```
63 Выбрасывает исключение — throw new NotImplementedException();
```

<a id="sym-18629"></a>

## SanitizeDefaultValue

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtVoidProperty.cs, строка 67 · method

```
SanitizeDefaultValue(IUhtTokenReader defaultValueReader, StringBuilder innerDefaultValue)
```

AST · строки 67–70

```
69 Выбрасывает исключение — throw new NotImplementedException();
```

<a id="sym-18630"></a>

## IsSameType

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtVoidProperty.cs, строка 73 · method

```
IsSameType(UhtProperty other)
```

AST · строки 73–76

```
75 Возвращает other is UhtVoidProperty
```

<a id="sym-18631"></a>

## VoidProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtVoidProperty.cs, строка 82 · method

```
VoidProperty(UhtPropertyResolveArgs args)
```

AST · строки 82–90

```
84 Если args.PropertySettings.PropertyCategory != UhtPropertyCategory.Return && !args.PropertySettings.PropertyExportFlags.HasAnyFlags(UhtPropertyExportFlags.TVerseCall)
86   Вызывает args.TokenReader.LogError("void type is only valid as a return type or TVerseCall<void>")
87   Возвращает null
89 Возвращает new UhtVoidProperty(args.PropertySettings)
```

<a id="sym-18632"></a>

## UhtWeakObjectPtrProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtWeakObjectPtrProperty.cs, строка 46 · method

```
UhtWeakObjectPtrProperty(UhtPropertySettings propertySettings, UhtClass propertyClass, EPropertyFlags extraFlags = EPropertyFlags.None)
```

Границы Ctags · строки 46–52

```
49 Обновляет PropertyFlags операцией |= с EPropertyFlags.UObjectWrapper | extraFlags
50 Обновляет PropertyCaps операцией |= с UhtPropertyCaps.PassCppArgsByRef | UhtPropertyCaps.RequiresNullConstructorArg | UhtPropertyCaps.IsMemberSupportedByBlueprint
51 Обновляет PropertyCaps операцией &= с ~(UhtPropertyCaps.IsParameterSupportedByBlueprint)
```

<a id="sym-18633"></a>

## UhtWeakObjectPtrProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtWeakObjectPtrProperty.cs, строка 59 · method

```
UhtWeakObjectPtrProperty(UhtInputCacheReader reader, UhtType outer)
```

Границы Ctags · строки 59–61

```
60 Пустое тело функции.
```

<a id="sym-18634"></a>

## Write

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtWeakObjectPtrProperty.cs, строка 67 · method

```
Write(UhtInputCacheWriter writer)
```

AST · строки 67–70

```
69 Вызывает base.Write(writer)
```

<a id="sym-18635"></a>

## AppendText

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtWeakObjectPtrProperty.cs, строка 73 · method

```
AppendText(StringBuilder builder, UhtPropertyTextType textType, bool isTemplateArgument)
```

AST · строки 73–89

```
75 Выбор ветви — switch (textType)
76   Операция — { default: if (PropertyFlags.HasAnyFlags(EPropertyFlags.AutoWeak)) { builder.Append("TAutoWeakObjectPtr<").Append(Class.SourceName).Append('>'); } else { builder.Append("TWeakObjectPtr<").Append(Class.SourceName).Append('>'); } break; }
88 Возвращает builder
```

<a id="sym-18636"></a>

## AppendParamsDefExtra

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtWeakObjectPtrProperty.cs, строка 92 · method

```
AppendParamsDefExtra(StringBuilder builder, IUhtPropertyMemberContext context, UhtCppIdentifier identifier)
```

AST · строки 92–95

```
94 Возвращает AppendParamsDefRef(builder, context, Class, Exporters.CodeGen.UhtSingletonType.Unregistered)
```

<a id="sym-18637"></a>

## AppendConstInitDefExtra

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtWeakObjectPtrProperty.cs, строка 98 · method

```
AppendConstInitDefExtra(StringBuilder builder, IUhtPropertyMemberContext context, UhtCppIdentifier identifier)
```

AST · строки 98–101

```
100 Возвращает builder.Append($"{ConstInitSingletonRef(context, Class, true)}, ")
```

<a id="sym-18638"></a>

## AppendNullConstructorArg

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtWeakObjectPtrProperty.cs, строка 104 · method

```
AppendNullConstructorArg(StringBuilder builder, bool isInitializer)
```

AST · строки 104–108

```
106 Вызывает builder.Append("NULL")
107 Возвращает builder
```

<a id="sym-18639"></a>

## IsSameType

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtWeakObjectPtrProperty.cs, строка 111 · method

```
IsSameType(UhtProperty other)
```

AST · строки 111–118

```
113 Если other is UhtWeakObjectPtrProperty otherObject
115   Возвращает Class == otherObject.Class && MetaClass == otherObject.MetaClass
117 Возвращает false
```

<a id="sym-18640"></a>

## CreateWeakProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtWeakObjectPtrProperty.cs, строка 121 · method

```
CreateWeakProperty(UhtPropertySettings propertySettings, IUhtTokenReader tokenReader, UhtClass classObj, EPropertyFlags extraFlags = EPropertyFlags.None)
```

AST · строки 121–133

```
123 Если classObj.IsChildOf(classObj.Session.UClass)
125   Вызывает tokenReader.LogError("Class variables cannot be weak, they are always strong.")
128 Если propertySettings.DisallowPropertyFlags.HasAnyFlags(EPropertyFlags.AutoWeak)
130   Возвращает new UhtObjectProperty(propertySettings, UhtObjectCppForm.NativeObject, classObj, extraFlags | EPropertyFlags.UObjectWrapper)
132 Возвращает new UhtWeakObjectPtrProperty(propertySettings, classObj, extraFlags)
```

<a id="sym-18641"></a>

## WeakObjectProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtWeakObjectPtrProperty.cs, строка 138 · method

```
WeakObjectProperty(UhtPropertyResolveArgs args)
```

AST · строки 138–147

```
140 Объявляет — UhtClass? propertyClass = args.ParseTemplateObject(UhtTemplateObjectMode.Normal);
141 Если propertyClass == null
143   Возвращает null
146 Возвращает CreateWeakProperty(args.PropertySettings, args.TokenReader, propertyClass)
```

<a id="sym-18642"></a>

## AutoWeakObjectProperty

Source/Programs/Shared/EpicGames.UHT/Types/Properties/UhtWeakObjectPtrProperty.cs, строка 152 · method

```
AutoWeakObjectProperty(UhtPropertyResolveArgs args)
```

AST · строки 152–161

```
154 Объявляет — UhtClass? propertyClass = args.ParseTemplateObject(UhtTemplateObjectMode.Normal);
155 Если propertyClass == null
157   Возвращает null
160 Возвращает CreateWeakProperty(args.PropertySettings, args.TokenReader, propertyClass, EPropertyFlags.AutoWeak)
```

<a id="sym-18643"></a>

## HasAnyFlags

Source/Programs/Shared/EpicGames.UHT/Types/UhtClass.cs, строка 125 · method

```
HasAnyFlags(this UhtClassExportFlags inFlags, UhtClassExportFlags testFlags)
```

AST · строки 125–128

```
127 Возвращает (inFlags & testFlags) != 0
```

<a id="sym-18644"></a>

## HasAllFlags

Source/Programs/Shared/EpicGames.UHT/Types/UhtClass.cs, строка 136 · method

```
HasAllFlags(this UhtClassExportFlags inFlags, UhtClassExportFlags testFlags)
```

AST · строки 136–139

```
138 Возвращает (inFlags & testFlags) == testFlags
```

<a id="sym-18645"></a>

## HasExactFlags

Source/Programs/Shared/EpicGames.UHT/Types/UhtClass.cs, строка 148 · method

```
HasExactFlags(this UhtClassExportFlags inFlags, UhtClassExportFlags testFlags, UhtClassExportFlags matchFlags)
```

AST · строки 148–151

```
150 Возвращает (inFlags & testFlags) == matchFlags
```

<a id="sym-18646"></a>

## HasAnyFlags

Source/Programs/Shared/EpicGames.UHT/Types/UhtClass.cs, строка 221 · method

```
HasAnyFlags(this UhtSerializerArchiveType inFlags, UhtSerializerArchiveType testFlags)
```

AST · строки 221–224

```
223 Возвращает (inFlags & testFlags) != 0
```

<a id="sym-18647"></a>

## HasAllFlags

Source/Programs/Shared/EpicGames.UHT/Types/UhtClass.cs, строка 232 · method

```
HasAllFlags(this UhtSerializerArchiveType inFlags, UhtSerializerArchiveType testFlags)
```

AST · строки 232–235

```
234 Возвращает (inFlags & testFlags) == testFlags
```

<a id="sym-18648"></a>

## HasExactFlags

Source/Programs/Shared/EpicGames.UHT/Types/UhtClass.cs, строка 244 · method

```
HasExactFlags(this UhtSerializerArchiveType inFlags, UhtSerializerArchiveType testFlags, UhtSerializerArchiveType matchFlags)
```

AST · строки 244–247

```
246 Возвращает (inFlags & testFlags) == matchFlags
```

<a id="sym-18649"></a>

## UhtDeclaration

Source/Programs/Shared/EpicGames.UHT/Types/UhtClass.cs, строка 277 · method

```
UhtDeclaration(UhtInputCacheReader reader)
```

Границы Ctags · строки 277–282

```
279 Записывает в CompilerDirectives значение (UhtCompilerDirective)reader.ReadUInt64()
280 Записывает в Tokens значение reader.ReadTokenArray()!
281 Записывает в Function значение reader.ReadType() as UhtFunction
```

<a id="sym-18650"></a>

## Write

Source/Programs/Shared/EpicGames.UHT/Types/UhtClass.cs, строка 288 · method

```
Write(UhtInputCacheWriter writer)
```

AST · строки 288–293

```
290 Вызывает writer.WriteUInt64((ulong)CompilerDirectives)
291 Вызывает writer.WriteVariableLengthTokenArray(Tokens)
292 Вызывает writer.WriteType(Function)
```

<a id="sym-18651"></a>

## AddClassFlags

Source/Programs/Shared/EpicGames.UHT/Types/UhtClass.cs, строка 490 · method

```
AddClassFlags(EClassFlags flags)
```

AST · строки 490–494

```
492 Обновляет ClassFlags операцией |= с flags
493 Обновляет RemovedClassFlags операцией &= с ~flags
```

<a id="sym-18652"></a>

## RemoveClassFlags

Source/Programs/Shared/EpicGames.UHT/Types/UhtClass.cs, строка 500 · method

```
RemoveClassFlags(EClassFlags flags)
```

AST · строки 500–504

```
502 Обновляет RemovedClassFlags операцией |= с flags
503 Обновляет ClassFlags операцией &= с ~flags
```

<a id="sym-18653"></a>

## UhtClass

Source/Programs/Shared/EpicGames.UHT/Types/UhtClass.cs, строка 659 · method

```
UhtClass(UhtHeaderFile headerFile, UhtNamespace namespaceObj, UhtType outer, int lineNumber)
```

Границы Ctags · строки 659–662

```
661 Записывает в ClassWithin значение this
```

<a id="sym-18654"></a>

## UhtClass

Source/Programs/Shared/EpicGames.UHT/Types/UhtClass.cs, строка 669 · method

```
UhtClass(UhtInputCacheReader reader, UhtType outer)
```

Границы Ctags · строки 669–697

```
671 Записывает в ClassWithin значение this
672 Записывает в _declarations значение reader.ReadOptionalList<UhtDeclaration>((reader) => new(reader))
673 Записывает в Config значение reader.ReadString()
674 Записывает в SerializerDefineScope значение (UhtDefineScope)reader.ReadUInt64()
675 Записывает в ClassFlags значение (EClassFlags)reader.ReadUInt64()
676 Записывает в ClassCastFlags значение (EClassCastFlags)reader.ReadUInt64()
677 Записывает в ClassExportFlags значение (UhtClassExportFlags)reader.ReadUInt64()
678 Записывает в ClassType значение (UhtClassType)reader.ReadUInt8()
679 Записывает в SerializerArchiveType значение (UhtSerializerArchiveType)reader.ReadUInt8()
680 Записывает в PrologLineNumber значение reader.ReadInt32()
681 Записывает в GeneratedBodyLineNumber значение reader.ReadInt32()
682 Записывает в GeneratedBodyAccessSpecifier значение (UhtAccessSpecifier)reader.ReadUInt8()
683 Записывает в HasGeneratedBody значение reader.ReadBoolean()
684 Записывает в RemovedClassFlags значение (EClassFlags)reader.ReadUInt64()
685 Записывает в ClassWithinIdentifier значение reader.ReadString()
686 Записывает в ShowCategories значение reader.ReadList((reader) => reader.ReadString())
687 Записывает в HideCategories значение reader.ReadList((reader) => reader.ReadString())
688 Записывает в AutoExpandCategories значение reader.ReadList((reader) => reader.ReadString())
689 Записывает в AutoCollapseCategories значение reader.ReadList((reader) => reader.ReadString())
690 Записывает в PrioritizeCategories значение reader.ReadList((reader) => reader.ReadString())
691 Записывает в ShowFunctions значение reader.ReadList((reader) => reader.ReadString())
692 Записывает в HideFunctions значение reader.ReadList((reader) => reader.ReadString())
693 Записывает в SparseClassDataTypes значение reader.ReadList((reader) => reader.ReadString())
694 Записывает в ClassGroupNames значение reader.ReadList((reader) => reader.ReadString())
695 Записывает в VerseInterfacesLine значение reader.ReadInt32()
696 Записывает в VerseInterfaceIdentifiers значение reader.ReadOptionalList((reader) => reader.ReadTokenArray())
```

<a id="sym-18655"></a>

## Write

Source/Programs/Shared/EpicGames.UHT/Types/UhtClass.cs, строка 703 · method

```
Write(UhtInputCacheWriter writer)
```

AST · строки 703–731

```
705 Вызывает base.Write(writer)
706 Вызывает writer.WriteOptionalVariableLengthArray(_declarations, (writer, x) => { x.Write(writer); })
707 Вызывает writer.WriteString(Config)
708 Вызывает writer.WriteUInt64((ulong)SerializerDefineScope)
709 Вызывает writer.WriteUInt64((ulong)ClassFlags)
710 Вызывает writer.WriteUInt64((ulong)ClassCastFlags)
711 Вызывает writer.WriteUInt64((ulong)ClassExportFlags)
712 Вызывает writer.WriteUInt8((byte)ClassType)
713 Вызывает writer.WriteUInt8((byte)SerializerArchiveType)
714 Вызывает writer.WriteInt32(PrologLineNumber)
715 Вызывает writer.WriteInt32(GeneratedBodyLineNumber)
716 Вызывает writer.WriteUInt8((byte)GeneratedBodyAccessSpecifier)
717 Вызывает writer.WriteBoolean(HasGeneratedBody)
718 Вызывает writer.WriteUInt64((ulong)RemovedClassFlags)
719 Вызывает writer.WriteString(ClassWithinIdentifier)
720 Вызывает writer.WriteVariableLengthArray(ShowCategories, (writer, x) => writer.WriteString(x))
721 Вызывает writer.WriteVariableLengthArray(HideCategories, (writer, x) => writer.WriteString(x))
722 Вызывает writer.WriteVariableLengthArray(AutoExpandCategories, (writer, x) => writer.WriteString(x))
723 Вызывает writer.WriteVariableLengthArray(AutoCollapseCategories, (writer, x) => writer.WriteString(x))
724 Вызывает writer.WriteVariableLengthArray(PrioritizeCategories, (writer, x) => writer.WriteString(x))
725 Вызывает writer.WriteVariableLengthArray(ShowFunctions, (writer, x) => writer.WriteString(x))
726 Вызывает writer.WriteVariableLengthArray(HideFunctions, (writer, x) => writer.WriteString(x))
727 Вызывает writer.WriteVariableLengthArray(SparseClassDataTypes, (writer, x) => writer.WriteString(x))
728 Вызывает writer.WriteVariableLengthArray(ClassGroupNames, (writer, x) => writer.WriteString(x))
729 Вызывает writer.WriteInt32(VerseInterfacesLine)
730 Вызывает writer.WriteOptionalVariableLengthArray(VerseInterfaceIdentifiers, (writer, x) => writer.WriteVariableLengthTokenArray(x.AsSpan()))
```

<a id="sym-18656"></a>

## AddDeclaration

Source/Programs/Shared/EpicGames.UHT/Types/UhtClass.cs, строка 739 · method

```
AddDeclaration(UhtCompilerDirective compilerDirectives, List<UhtToken> tokens, UhtFunction? function)
```

AST · строки 739–743

```
741 Обновляет _declarations операцией ??= с []
742 Вызывает _declarations.Add(new UhtDeclaration { CompilerDirectives = compilerDirectives, Tokens = [.. tokens], Function = function })
```

<a id="sym-18657"></a>

## TryGetDeclaration

Source/Programs/Shared/EpicGames.UHT/Types/UhtClass.cs, строка 751 · method

```
TryGetDeclaration(string name, out UhtFoundDeclaration foundDeclaration)
```

AST · строки 751–787

```
753 Если name.Length > 0
755   Если Declarations != null
757     Перебор — foreach (UhtDeclaration declaration in Declarations)
759       Объявляет — bool isVirtual = false;
760       Цикл — for (int index = 0; index < declaration.Tokens.Length; ++index)
762         Если declaration.Tokens[index].IsIdentifier("virtual")
764           Записывает в isVirtual значение true
766         Иначе
766           Если declaration.Tokens[index].IsIdentifier(name)
768             Записывает в foundDeclaration значение new UhtFoundDeclaration { CompilerDirectives = declaration.CompilerDirectives, Tokens = declaration.Tokens, NameTokenIndex = index, IsVirtual = isVirtual, }
775             Возвращает true
781 Если NativeInterface != null
783   Возвращает NativeInterface.TryGetDeclaration(name, out foundDeclaration)
785 Записывает в foundDeclaration значение new UhtFoundDeclaration()
786 Возвращает false
```

<a id="sym-18658"></a>

## HierarchyHasAnyClassFlags

Source/Programs/Shared/EpicGames.UHT/Types/UhtClass.cs, строка 794 · method

```
HierarchyHasAnyClassFlags(EClassFlags flagsToCheck)
```

AST · строки 794–804

```
796 Цикл — for (UhtClass? current = this; current != null; current = current.SuperClass)
798   Если current.ClassFlags.HasAnyFlags(flagsToCheck)
800     Возвращает true
803 Возвращает false
```

<a id="sym-18659"></a>

## BindSuperAndBases

Source/Programs/Shared/EpicGames.UHT/Types/UhtClass.cs, строка 815 · method

```
BindSuperAndBases()
```

AST · строки 815–824

```
817 Если this != Session.UObject
819   Вызывает BindSuper(SuperIdentifier, UhtFindOptions.Class)
821 Вызывает BindBases(BaseIdentifiers, UhtFindOptions.Class)
822 Вызывает BindVerseInterfaces()
823 Вызывает base.BindSuperAndBases()
```

<a id="sym-18660"></a>

## ResolveSuper

Source/Programs/Shared/EpicGames.UHT/Types/UhtClass.cs, строка 827 · method

```
ResolveSuper(UhtResolvePhase resolvePhase)
```

AST · строки 827–1003

```
829 Вызывает base.ResolveSuper(resolvePhase)
831 Если _verseInterfaces != null
833   Перебор — foreach (UhtClass verseInterface in _verseInterfaces)
835     Вызывает verseInterface.ResolveSuper(resolvePhase)
840 Если ClassWithin != null && ClassWithin != this
842   Вызывает ClassWithin.Resolve(resolvePhase)
845 Выбор ветви — switch (resolvePhase)
846   Операция — { case UhtResolvePhase.Bases: UhtClass? superClass = SuperClass; // Force the MatchedSerializers on for anything being exported if (!ClassExportFlags.HasAnyFlags(UhtClassExportFlags.NoExport)) { ClassFlags |= EClassFlags.MatchedSerializers; } // Roll up the verse interfaces if (_verseInterfaces != null) { _flattenedVerseInterfaces = []; _flattenedVerseInterfaces.AddRange(_verseInterfaces); int stopIndex = _flattenedVerseInterfaces.Count; for (int index = 0; index < stopIndex; index++) { UhtClass verseInterface = _flattenedVerseInterfaces[index]; if (verseInterface._flattenedVerseInterfaces != null) { foreach (UhtClass subInterface in verseInterface._flattenedVerseInterfaces) { if (!_flattenedVerseInterfaces.Contains(subInterface)) { _flattenedVerseInterfaces.Add(subInterface); } } } } } switch (ClassType) { case UhtClassType.Class: { // Validate some verse settings if (!IsVerseField && VerseInterfacesLine != 0) { this.LogError($"VINTERFACES can only appear of classes marked as Verse classes"); } // Merge the super class flags if (superClass != null) { ClassFlags |= superClass.ClassFlags & EClassFlags.ScriptInherit & ~RemovedClassFlags; } foreach (UhtStruct baseStruct in Bases) { if (baseStruct is UhtClass baseClass) { if (!baseClass.ClassFlags.HasAnyFlags(EClassFlags.Interface)) { this.LogError($"Class '{baseClass.SourceName}' is not an interface; Can only inherit from non-UObjects or UInterface derived interfaces"); } if (baseClass.IsVerseField) { if (IsVerseField) { this.LogError($"Interface '{baseClass.SourceName}' must be listed in a VINTERFACES() macro"); } else { this.LogError($"Non-Verse classes can not inherit the Verse interface '{baseClass.SourceName}"); } } ClassFlags |= baseClass.ClassFlags & EClassFlags.ScriptInherit & ~RemovedClassFlags; } } ValidateVerseInterfaces(); // These following collections only inherit from he parent if they are empty in this class if (SparseClassDataTypes.Count == 0) { AppendStringListMetaData(SuperClass, UhtNames.SparseClassDataTypes, SparseClassDataTypes); } if (PrioritizeCategories.Count == 0) { AppendStringListMetaData(SuperClass, UhtNames.PrioritizeCategories, PrioritizeCategories); } // Merge with categories inherited from the parent. MergeCategories(); SetAndValidateWithinClass(resolvePhase); SetAndValidateConfigName(); // Copy all of the lists back to the meta data MetaData.AddIfNotEmpty(UhtNames.ClassGroupNames, ClassGroupNames); MetaData.AddIfNotEmpty(UhtNames.AutoCollapseCategories, AutoCollapseCategories); MetaData.AddIfNotEmpty(UhtNames.AutoExpandCategories, AutoExpandCategories); MetaData.AddIfNotEmpty(UhtNames.PrioritizeCategories, PrioritizeCategories); MetaData.AddIfNotEmpty(UhtNames.HideCategories, HideCategories); MetaData.AddIfNotEmpty(UhtNames.ShowCategories, ShowCategories); MetaData.AddIfNotEmpty(UhtNames.SparseClassDataTypes, SparseClassDataTypes); MetaData.AddIfNotEmpty(UhtNames.HideFunctions, HideFunctions); MetaData.Add(UhtNames.IncludePath, HeaderFile.IncludeFilePath); } break; case UhtClassType.Interface: { if (IsVerseField) { ValidateVerseInterfaces(); } if (superClass != null) { ClassFlags |= superClass.ClassFlags & EClassFlags.ScriptInherit; if (!superClass.ClassFlags.HasAnyFlags(EClassFlags.Native)) { throw new UhtException(this, $"Native classes cannot extend non-native classes"); } ClassWithin = superClass.ClassWithin; } else { ClassWithin = Session.UObject; } } break; case UhtClassType.NativeInterface: if (AlternateObject is UhtClass interfaceObj && interfaceObj.IsVerseField) { if (superClass != Session.IInterface) { this.LogError($"Verse native interface must derived from IInterface"); } } break; case UhtClassType.VModule: ClassWithin = superClass != null ? superClass.ClassWithin : Session.UObject; foreach (UhtType child in Children) { if (child is UhtFunction function) { if (!function.FunctionFlags.HasAnyFlags(EFunctionFlags.Static) || !function.FunctionExportFlags.HasAnyFlags(UhtFunctionExportFlags.CppStatic)) { this.LogError($"Verse modules class's '{SourceName}' function '{function.SourceName}' must be declared as static"); } } } break; default: throw new UhtIceException("Unexpected class type"); } break; }
```

<a id="sym-18661"></a>

## ValidateVerseInterfaces

Source/Programs/Shared/EpicGames.UHT/Types/UhtClass.cs, строка 1005 · method

```
ValidateVerseInterfaces()
```

AST · строки 1005–1018

```
1007 Перебор — foreach (UhtClass verseInterface in VerseInterfaces)
1009   Если verseInterface.ClassType != UhtClassType.NativeInterface
1011     Вызывает this.LogError($"Class '{verseInterface.SourceName}' is not a native interface")
1013   Если !verseInterface.IsVerseField
1015     Вызывает this.LogError($"Class '{verseInterface.SourceName}' is not a Verse interface")
```

<a id="sym-18662"></a>

## GetNativeInterfaceName

Source/Programs/Shared/EpicGames.UHT/Types/UhtClass.cs, строка 1025 · method

```
GetNativeInterfaceName()
```

AST · строки 1025–1032

```
1027 Если ClassType != UhtClassType.Interface
1029   Выбрасывает исключение — throw new UhtIceException("Can only get the native interface name from interfaces");
1031 Возвращает "I" + SourceName[1..]
```

<a id="sym-18663"></a>

## GetInterfaceName

Source/Programs/Shared/EpicGames.UHT/Types/UhtClass.cs, строка 1039 · method

```
GetInterfaceName()
```

AST · строки 1039–1046

```
1041 Если ClassType != UhtClassType.NativeInterface
1043   Выбрасывает исключение — throw new UhtIceException("Can only get the interface name from native interfaces");
1045 Возвращает "U" + SourceName[1..]
```

<a id="sym-18664"></a>

## ResolveSelf

Source/Programs/Shared/EpicGames.UHT/Types/UhtClass.cs, строка 1049 · method

```
ResolveSelf(UhtResolvePhase phase)
```

AST · строки 1049–1286

```
1051 Объявляет — bool result = base.ResolveSelf(phase);
1053 Выбор ветви — switch (phase)
1054   Операция — { case UhtResolvePhase.InvalidCheck: switch (ClassType) { case UhtClassType.Class: break; case UhtClassType.Interface: { string nativeInterfaceName = GetNativeInterfaceName(); UhtType? nativeInterface = Session.FindType(null, UhtFindOptions.SourceName | UhtFindOptions.Class, nativeInterfaceName); if (nativeInterface == null) { this.LogError($"UInterface '{SourceName}' parsed without a corresponding '{nativeInterfaceName}'"); } else { // Move native interface children into the interface MoveChildren(nativeInterface); } } break; case UhtClassType.NativeInterface: { string interfaceName = GetInterfaceName(); UhtClass? interfaceObj = (UhtClass?)Session.FindType(null, UhtFindOptions.SourceName | UhtFindOptions.Class, interfaceName); // Only consider actual UINTERFACE classes, not regular UObject classes that happen to have a matching name if (interfaceObj?.ClassType != UhtClassType.Interface) { if (HasGeneratedBody || Children.Count != 0) { this.LogError($"Native interface '{SourceName}' parsed without a corresponding '{interfaceName}'"); } else { Session.HideTypeInSymbolTable(this); result = false; } } else { AlternateObject = interfaceObj; if (interfaceObj.IsVerseField) { VerseName = SourceName; } interfaceObj.NativeInterface = this; //COMPATIBILITY-TODO - Use the native interface access specifier interfaceObj.GeneratedBodyAccessSpecifier = GeneratedBodyAccessSpecifier; if (GeneratedBodyLineNumber == -1) { this.LogError("Expected a GENERATED_BODY() at the start of the native interface"); } } } break; case UhtClassType.VModule: break; default: throw new UhtIceException("Unexpected class type"); } break; case UhtResolvePhase.Bases: // Check to see if this class matches an entry in the ClassCastFlags. If it does, that // becomes our ClassCastFlags. If not, then we inherit the flags from the super. // Also for legacy UObject-derived property types, try replacing the U with F. e.g. UByteProperty -> FByteProperty if (Enum.TryParse<EClassCastFlags>(SourceName, false, out EClassCastFlags found) || Enum.TryParse($"F{SourceName[1..]}", false, out found)) { if (found != EClassCastFlags.None) { ClassCastFlags = found; } } if (ClassCastFlags == EClassCastFlags.None && SuperClass != null) { ClassCastFlags = SuperClass.ClassCastFlags; } // force members to be 'blueprint read only' if in a const class // This must be done after the Const flag has been propagated from the parent // and before properties have been finalized. if (ClassType == UhtClassType.Class && ClassFlags.HasAnyFlags(EClassFlags.Const)) { foreach (UhtType child in Children) { if (child is UhtProperty property) { property.PropertyFlags |= EPropertyFlags.BlueprintReadOnly; property.PropertyExportFlags |= UhtPropertyExportFlags.ImpliedBlueprintPure; } } } break; case UhtResolvePhase.Properties: UhtPropertyParser.ResolveChildren(this, UhtPropertyParseOptions.AddModuleRelativePath); break; case UhtResolvePhase.Final: Dictionary<string, List<GetterSetterToResolve>>? gsToResolve = null; foreach (UhtType child in Children) { if (child is UhtProperty property) { if (property.PropertyExportFlags.HasAnyFlags(UhtPropertyExportFlags.FieldNotify)) { ClassExportFlags |= UhtClassExportFlags.HasFieldNotify; } if (property.PropertyFlags.HasAnyFlags(EPropertyFlags.Net)) { ClassExportFlags |= UhtClassExportFlags.SelfHasReplicatedProperties; } if (!property.PropertyExportFlags.HasAnyFlags(UhtPropertyExportFlags.GetterSpecifiedNone)) { if (property.PropertyExportFlags.HasAnyFlags(UhtPropertyExportFlags.GetterSpecified)) { // if it's Auto, it will be generated so no need to look for a user implementation
									if (property.PropertyExportFlags.HasAnyFlags(UhtPropertyExportFlags.GetterSpecifiedAuto))
									{
										property.PropertyExportFlags |= UhtPropertyExportFlags.GetterFound;
										property.Getter = "Get" + property.SourceName;
									}
									else
									{
										gsToResolve = AddGetterSetter(gsToResolve, property.Getter ?? $"Get{property.SourceName}", property, false);
									}
								}
							}

							if (!property.PropertyExportFlags.HasAnyFlags(UhtPropertyExportFlags.SetterSpecifiedNone))
							{
								if (property.PropertyExportFlags.HasAnyFlags(UhtPropertyExportFlags.SetterSpecified))
								{
									// if it's Auto, it will be generated so no need to look for a user implementation if (property.PropertyExportFlags.HasAnyFlags(UhtPropertyExportFlags.SetterSpecifiedAuto)) { property.PropertyExportFlags |= UhtPropertyExportFlags.SetterFound; property.Setter = "Set" + property.SourceName; } else { gsToResolve = AddGetterSetter(gsToResolve, property.Setter ?? $"Set{property.SourceName}", property, true); } } } } else if (child is UhtFunction function) { if (function.FunctionExportFlags.HasAnyFlags(UhtFunctionExportFlags.FieldNotify)) { ClassExportFlags |= UhtClassExportFlags.HasFieldNotify; } } } if (SuperClass != null) { if (SuperClass.ClassExportFlags.HasAnyFlags(UhtClassExportFlags.HasReplciatedProperties)) { ClassExportFlags |= UhtClassExportFlags.SuperHasReplicatedProperties; } } if (!ClassFlags.HasAnyFlags(EClassFlags.Interface)) { if (ClassExportFlags.HasAnyFlags(UhtClassExportFlags.SelfHasReplicatedProperties)) { if (TryGetDeclaration("GetLifetimeReplicatedProps", out UhtFoundDeclaration _)) { ClassExportFlags |= UhtClassExportFlags.HasGetLifetimeReplicatedProps; } } } // If we have any getters/setters to resolve if (gsToResolve != null) { if (Declarations != null) { foreach (UhtDeclaration declaration in Declarations) { // Locate the index of the name int nameIndex = 0; for (; nameIndex < declaration.Tokens.Length - 1; ++nameIndex) { if (declaration.Tokens[nameIndex + 1].IsValue('(')) { break; } } string name = declaration.Tokens[nameIndex].Value.ToString(); if (gsToResolve.TryGetValue(name, out List<GetterSetterToResolve>? gsList)) { for (int index = 0; index < gsList.Count; ++index) { GetterSetterToResolve gs = gsList[index]; if (!gs.Found) { if (TryMatchGetterSetter(gs.Property, gs.Setter, declaration, nameIndex)) { gs.Found = true; gsList[index] = gs; gs.Property.PropertyExportFlags |= gs.Setter ? UhtPropertyExportFlags.SetterFound : UhtPropertyExportFlags.GetterFound; if (gs.Setter) { gs.Property.Setter = name; } else { gs.Property.Getter = name; } } } } } } } } break; }
1285 Возвращает result
```

<a id="sym-18665"></a>

## ResolveChildren

Source/Programs/Shared/EpicGames.UHT/Types/UhtClass.cs, строка 1289 · method

```
ResolveChildren(UhtResolvePhase phase)
```

AST · строки 1289–1303

```
1291 Вызывает base.ResolveChildren(phase)
1293 Выбор ветви — switch (phase)
1294   Операция — { case UhtResolvePhase.Final: LinkFunctions(); if (ScanForInstancedReferenced(false)) { ClassFlags |= EClassFlags.HasInstancedReference; } break; }
```

<a id="sym-18666"></a>

## LinkFunctions

Source/Programs/Shared/EpicGames.UHT/Types/UhtClass.cs, строка 1308 · method

```
LinkFunctions()
```

AST · строки 1308–1331

```
1310 Объявляет — List<UhtFunction> functions = [];
1311 Перебор — foreach (UhtType type in Children)
1314   Если type is UhtFunction function && !function.FunctionFlags.HasAnyFlags(EFunctionFlags.Delegate)
1316     Вызывает functions.Add(function)
1319 Вызывает functions.Sort((x, y) => StringComparerUE.OrdinalIgnoreCase.Compare(x.EngineName, y.EngineName))
1321 Объявляет — using UhtDefineScopeListBuilder<UhtFunction> functionList = new(DefineScope);
1322 Перебор — foreach (UhtFunction function in functions)
1324   Если function.NextFunction is not null
1326     Выбрасывает исключение — throw new Exception("Unexpectedly initialized next link on property");
1328   Записывает в function.NextFunction значение functionList.Add(function)
1330 Записывает в FirstFunction значение functionList.Head
```

<a id="sym-18667"></a>

## ScanForInstancedReferencedInternal

Source/Programs/Shared/EpicGames.UHT/Types/UhtClass.cs, строка 1334 · method

```
ScanForInstancedReferencedInternal(bool deepScan)
```

AST · строки 1334–1347

```
1336 Если ClassFlags.HasAnyFlags(EClassFlags.HasInstancedReference)
1338   Возвращает true
1341 Если SuperClass != null && SuperClass.ScanForInstancedReferenced(deepScan)
1343   Возвращает true
1346 Возвращает base.ScanForInstancedReferencedInternal(deepScan)
```

<a id="sym-18668"></a>

## MergeCategories

Source/Programs/Shared/EpicGames.UHT/Types/UhtClass.cs, строка 1349 · method

```
MergeCategories()
```

AST · строки 1349–1381

```
1351 Вызывает MergeShowCategories()
1354 Вызывает AppendStringListMetaData(SuperClass, UhtNames.HideFunctions, HideFunctions)
1355 Перебор — foreach (string value in ShowFunctions)
1357   Вызывает HideFunctions.RemoveSwap(value)
1359 Вызывает ShowFunctions.Clear()
1362 Объявляет — List<string> parentAutoExpandCategories = GetStringListMetaData(SuperClass, UhtNames.AutoExpandCategories);
1363 Объявляет — List<string> parentAutoCollapseCategories = GetStringListMetaData(SuperClass, UhtNames.AutoCollapseCategories);
1365 Перебор — foreach (string value in AutoExpandCategories)
1367   Вызывает AutoCollapseCategories.RemoveSwap(value)
1368   Вызывает parentAutoCollapseCategories.RemoveSwap(value)
1372 Перебор — foreach (string value in AutoCollapseCategories)
1374   Вызывает AutoExpandCategories.RemoveSwap(value)
1375   Вызывает parentAutoExpandCategories.RemoveSwap(value)
1379 Вызывает AutoCollapseCategories.AddRange(parentAutoCollapseCategories)
1380 Вызывает AutoExpandCategories.AddRange(parentAutoExpandCategories)
```

<a id="sym-18669"></a>

## MergeShowCategories

Source/Programs/Shared/EpicGames.UHT/Types/UhtClass.cs, строка 1383 · method

```
MergeShowCategories()
```

AST · строки 1383–1422

```
1387 Объявляет — List<string> outShowCategories = GetStringListMetaData(SuperClass, UhtNames.ShowCategories);
1388 Вызывает AppendStringListMetaData(SuperClass, UhtNames.HideCategories, HideCategories)
1391 Если ShowCategories.Count != 0
1393   Объявляет — StringBuilder subCategoryPath = new();
1394   Перебор — foreach (string value in ShowCategories)
1398     Если !HideCategories.RemoveSwap(value)
1400       Объявляет — string[] subCategories = value.ToString().Split('|', StringSplitOptions.RemoveEmptyEntries);
1402       Вызывает subCategoryPath.Clear()
1404       Цикл — for (int categoryPathIndex = 0; categoryPathIndex < subCategories.Length - 1; ++categoryPathIndex)
1406         Вызывает subCategoryPath.Append(subCategories[categoryPathIndex])
1408         Если HideCategories.Contains(subCategoryPath.ToString())
1410           Вызывает outShowCategories.AddUnique(value)
1411           Выходит из ближайшего цикла или switch — break;
1413         Вызывает subCategoryPath.Append('|')
1420 Вызывает ShowCategories.Clear()
1421 Вызывает ShowCategories.AddRange(outShowCategories)
```

<a id="sym-18670"></a>

## SetAndValidateWithinClass

Source/Programs/Shared/EpicGames.UHT/Types/UhtClass.cs, строка 1424 · method

```
SetAndValidateWithinClass(UhtResolvePhase resolvePhase)
```

AST · строки 1424–1467

```
1427 Объявляет — UhtClass expectedClassWithin = SuperClass != null ? SuperClass.ClassWithin : Session.UObject;
1430 Если !String.IsNullOrEmpty(ClassWithinIdentifier)
1432   Объявляет — UhtClass? specifiedClassWithin = (UhtClass?)Session.FindType(null, UhtFindOptions.EngineName | UhtFindOptions.Class, ClassWithinIdentifier);
1433   Если specifiedClassWithin == null
1435     Вызывает this.LogError($"Within class '{ClassWithinIdentifier}' not found")
1438   Иначе
1442     Если specifiedClassWithin != this
1444       Вызывает specifiedClassWithin.Resolve(resolvePhase)
1447     Если specifiedClassWithin.IsChildOf(Session.UInterface)
1449       Вызывает this.LogError("Classes cannot be 'within' interfaces")
1451     Иначе
1451       Если !specifiedClassWithin.IsChildOf(expectedClassWithin)
1453         Вызывает this.LogError($"Cannot override within class with '{specifiedClassWithin.SourceName}' since it isn't a child of parent class's expected within '{expectedClassWithin.SourceName}'")
1456       Иначе
1457         Записывает в ClassWithin значение specifiedClassWithin
1464 Иначе
1465   Записывает в ClassWithin значение expectedClassWithin
```

<a id="sym-18671"></a>

## SetAndValidateConfigName

Source/Programs/Shared/EpicGames.UHT/Types/UhtClass.cs, строка 1469 · method

```
SetAndValidateConfigName()
```

AST · строки 1469–1521

```
1473 Если SuperClass != null
1475   Обновляет ClassFlags операцией |= с SuperClass.ClassFlags & EClassFlags.Config
1479 Если !ClassFlags.HasAnyFlags(EClassFlags.Config)
1481   Перебор — foreach (UhtProperty property in Properties)
1483     Если property.PropertyFlags.HasAnyFlags(EPropertyFlags.Config)
1485       Обновляет ClassFlags операцией |= с EClassFlags.Config
1486       Выходит из ближайшего цикла или switch — break;
1491 Если Config.Length > 0
1495   Если Config.Equals("inherit", StringComparison.OrdinalIgnoreCase)
1497     Если SuperClass == null
1499       Вызывает this.LogError($"Cannot inherit config filename for class '{SourceName}' when it has no super class")
1501     Иначе
1501       Если SuperClass.Config.Length == 0
1503         Вызывает this.LogError($"Cannot inherit config filename for class '{SourceName}' when parent class '{SuperClass.SourceName}' has no config filename")
1506       Иначе
1507         Записывает в Config значение SuperClass.Config
1511 Иначе
1511   Если ClassFlags.HasAnyFlags(EClassFlags.Config) && SuperClass != null
1513     Записывает в Config значение SuperClass.Config
1516 Если ClassFlags.HasAnyFlags(EClassFlags.Config) && Config.Length == 0
1518   Вызывает this.LogError("Classes with config / globalconfig member variables need to specify config file.")
1519   Записывает в Config значение "Engine"
```

<a id="sym-18672"></a>

## AppendForwardDeclaration

Source/Programs/Shared/EpicGames.UHT/Types/UhtClass.cs, строка 1548 · method

```
AppendForwardDeclaration(StringBuilder builder)
```

AST · строки 1548–1551

```
1550 Возвращает builder.Append($"class {SourceName};")
```

<a id="sym-18673"></a>

## TryMatchGetterSetter

Source/Programs/Shared/EpicGames.UHT/Types/UhtClass.cs, строка 1561 · method

```
TryMatchGetterSetter(UhtProperty property, bool setter, UhtDeclaration declaration, int nameIndex)
```

AST · строки 1561–1774

```
1563 Объявляет — UhtToken[] tokens = declaration.Tokens;
1564 Объявляет — int tokenIndex = 0;
1565 Объявляет — int tokenCount = tokens.Length;
1568 Цикл — for (; tokenIndex < tokenCount && (tokens[tokenIndex].IsValue("virtual") || tokens[tokenIndex].Value.Span.EndsWith("_API", StringComparison.Ordinal)); ++tokenIndex)
1573 Объявляет — int typeIndex;
1574 Объявляет — int typeCount;
1577 Если setter
1581   Если tokenIndex == tokenCount || !tokens[tokenIndex].IsValue("void")
1583     Возвращает false
1585   Операция — tokenIndex++
1588   Если tokenIndex == tokenCount || tokenIndex != nameIndex
1590     Возвращает false
1592   Операция — tokenIndex++
1595   Если tokenIndex == tokenCount || !tokens[tokenIndex].IsValue('(')
1597     Возвращает false
1599   Операция — tokenIndex++
1602   Если declaration.Function != null && tokenIndex < tokenCount && tokens[tokenIndex].IsIdentifier("UPARAM")
1604     Операция — tokenIndex++
1605     Если tokenIndex == tokenCount || !tokens[tokenIndex].IsValue('(')
1607       Возвращает false
1609     Операция — tokenIndex++
1610     Объявляет — int paramCount = 1;
1611     Цикл с условием — while (tokenIndex < tokenCount && paramCount > 0)
1613       Если tokens[tokenIndex].IsValue(')')
1615         Операция — paramCount--
1617       Иначе
1617         Если tokens[tokenIndex].IsValue('(')
1619           Операция — paramCount++
1621       Операция — tokenIndex++
1623     Если paramCount > 0
1625       Возвращает false
1630   Записывает в typeIndex значение tokenIndex
1631   Цикл с условием — while (true)
1633     Если tokenIndex == tokenCount
1635       Возвращает false
1637     Если tokens[tokenIndex].IsValue(')')
1639       Записывает в typeCount значение tokenIndex - typeIndex
1640       Выходит из ближайшего цикла или switch — break;
1642     Операция — tokenIndex++
1646 Иначе
1648   Записывает в typeIndex значение tokenIndex
1649   Записывает в typeCount значение nameIndex - typeIndex
1650   Записывает в tokenIndex значение nameIndex + 1
1653   Если tokenIndex == tokenCount || !tokens[tokenIndex].IsValue('(')
1655     Возвращает false
1657   Операция — tokenIndex++
1660   Если tokenIndex == tokenCount || !tokens[tokenIndex].IsValue(')')
1662     Возвращает false
1664   Операция — tokenIndex++
1667   Если tokenIndex == tokenCount || !tokens[tokenIndex].IsValue("const")
1669     Возвращает false
1671   Операция — #pragma warning disable IDE0059 // Unnecessary assignment of a value
1672   Операция — tokenIndex++
1673   Операция — #pragma warning restore IDE0059 // Unnecessary assignment of a value
1678 Объявляет — using BorrowStringBuilder borrower = new(StringBuilderCache.Small);
1679 Объявляет — StringBuilder builder = borrower.StringBuilder;
1680 Вызывает builder.AppendPropertyText(property, UhtPropertyTextType.GetterSetterArg)
1681 Если property.IsStaticArray
1683   Если declaration.Function == null
1685     Вызывает builder.Append('*')
1688   Иначе
1689     Вызывает builder.Append('[').Append(property.ArrayDimensions).Append(']')
1692 Объявляет — string expectedType = builder.ToString();
1693 Объявляет — int typeEnd = typeIndex + typeCount;
1697 Объявляет — ReadOnlySpan<char> expectedSpan = expectedType.AsSpan().Trim();
1700 Если typeIndex < typeEnd && tokens[typeIndex].IsIdentifier("const")
1702   Операция — typeIndex++
1706 Цикл с условием — while (typeIndex < typeEnd && expectedSpan.Length > 0)
1708   Объявляет — UhtToken token = tokens[typeIndex];
1709   Объявляет — ReadOnlySpan<char> tokenSpan = token.Value.Span;
1712   Если tokenSpan.Length > expectedSpan.Length || !expectedSpan.StartsWith(tokenSpan, StringComparison.Ordinal)
1715     Возвращает false
1719   Записывает в expectedSpan значение expectedSpan[tokenSpan.Length..].TrimStart()
1720   Операция — typeIndex++
1724 Если typeIndex < typeEnd && tokens[typeIndex].IsSymbol('&')
1726   Операция — typeIndex++
1730 Если setter && typeIndex < typeEnd && tokens[typeIndex].IsIdentifier()
1732   Операция — typeIndex++
1736 Если typeIndex != typeEnd
1738   Возвращает false
1743 Объявляет — string funcType = setter ? "setter" : "getter";
1744 Объявляет — UhtPropertyExportFlags testFlag = setter ? UhtPropertyExportFlags.SetterSpecified : UhtPropertyExportFlags.GetterSpecified;
1745 Если declaration.CompilerDirectives.HasAnyFlags(UhtCompilerDirective.WithEditor)
1747   Если property.PropertyExportFlags.HasAnyFlags(testFlag)
1749     Вызывает property.LogError(tokens[0].InputLine, $"Property {property.SourceName} {funcType} function {tokens[nameIndex].Value} " + "cannot be declared within WITH_EDITOR block. Use WITH_EDITORONLY_DATA instead.")
1752   Возвращает false
1754 Если declaration.CompilerDirectives.HasAnyFlags(UhtCompilerDirective.WithEditorOnlyData) && !property.PropertyFlags.HasAnyFlags(EPropertyFlags.EditorOnly)
1756   Если property.PropertyExportFlags.HasAnyFlags(testFlag)
1758     Вызывает property.LogError(tokens[0].InputLine, $"Property {property.SourceName} is not editor-only but its {funcType} function '{tokens[nameIndex].Value}' is")
1760   Возвращает false
1762 Если declaration.Function != null
1764   Если !declaration.Function.FunctionFlags.HasAnyFlags(EFunctionFlags.Native)
1766     Вызывает property.LogError(tokens[0].InputLine, $"Property {property.SourceName} {funcType} function '{tokens[nameIndex].Value}' has to be native")
1768   Если declaration.Function.FunctionFlags.HasAnyFlags(EFunctionFlags.Net | EFunctionFlags.Event)
1770     Вызывает property.LogError(tokens[0].InputLine, $"Property {property.SourceName} {funcType} function '{tokens[nameIndex].Value}' cannot be a net or an event")
1773 Возвращает true
```

<a id="sym-18674"></a>

## Validate

Source/Programs/Shared/EpicGames.UHT/Types/UhtClass.cs, строка 1799 · method

```
Validate(UhtValidationOptions options)
```

AST · строки 1799–2060

```
1801 Записывает в options значение base.Validate(options)
1804 Если !IsVerseField
1806   Объявляет — string expectedClassName = EngineNamePrefix + EngineName;
1807   Если expectedClassName != SourceName
1809     Вызывает this.LogError($"Class '{SourceName}' has an invalid Unreal prefix, expecting '{expectedClassName}'")
1814 Если SuperClass != null
1816   Если !ClassFlags.HasAnyFlags(EClassFlags.NotPlaceable) && SuperClass.ClassFlags.HasAnyFlags(EClassFlags.NotPlaceable)
1818     Вызывает this.LogError("The 'placeable' specifier cannot override a 'nonplaceable' base class. Classes are assumed to be placeable by default. " + "Consider whether using the 'abstract' specifier on the base class would work.")
1823   Если ClassType == UhtClassType.Interface || ClassType == UhtClassType.NativeInterface
1825     Если IsVerseField
1827       Если ClassType == UhtClassType.Interface && SuperClass != Session.UInterface
1829         Вызывает this.LogError($"Verse Interface class '{SourceName}' must inherit from UInterface'")
1831       Иначе
1831         Если ClassType == UhtClassType.NativeInterface && SuperClass != Session.IInterface
1833           Вызывает this.LogError($"Verse Native Interface class '{SourceName}' must inherit from IInterface'")
1836     Иначе
1836       Если this != Session.UInterface && !SuperClass.ClassFlags.HasAnyFlags(EClassFlags.Interface)
1838         Вызывает this.LogError($"Interface class '{SourceName}' cannot inherit from non-interface class '{SuperClass.SourceName}'")
1845 Иначе
1846   Если ClassType == UhtClassType.Interface
1848     Вызывает this.LogError($"Interface '{SourceName}' must derive from an interface or UInterface")
1850   Иначе
1850     Если ClassType == UhtClassType.Class && this != Session.UObject
1852       Вызывает this.LogError($"UClass '{SourceName}' should derive from UObject or another UClass")
1856 Если ClassFlags.HasAnyFlags(EClassFlags.NeedsDeferredDependencyLoading) && !IsChildOf(Session.UClass)
1859   Вызывает this.LogError($"'NeedsDeferredDependencyLoading' is set on '{SourceName}' but the flag can only be used with classes derived from UClass.")
1862 Если ClassExportFlags.HasAnyFlags(UhtClassExportFlags.HasFieldNotify)
1864   Если Session.INotifyFieldValueChanged == null
1866     Вызывает this.LogError($"UClass '{SourceName}' has FieldNotify elements but the interface 'INotifyFieldValueChanged' is not defined.")
1868   Иначе
1868     Если !ImplementsInterface(Session.INotifyFieldValueChanged)
1870       Вызывает this.LogError($"UClass '{SourceName}' need to implement the interface INotifyFieldValueChanged' to support FieldNotify.")
1874 Вызывает ValidateProperties()
1877 Выбор ветви — switch (ClassType)
1878   Операция — { case UhtClassType.Class: { if (ClassFlags.HasAnyFlags(EClassFlags.EditInlineNew)) { // don't allow actor classes to be declared EditInlineNew
							if (IsChildOf(Session.AActor))
							{
								this.LogError("Invalid class attribute: Creating actor instances via the property window is not allowed");
							}
						}

						// Make sure both RequiredAPI and MinimalAPI aren't specified if (ClassFlags.HasAllFlags(EClassFlags.MinimalAPI | EClassFlags.RequiredAPI)) { this.LogError("MinimalAPI cannot be specified when the class is fully exported using a MODULENAME_API macro"); } // Make sure that all interface functions are implemented property // Iterate over all the bases looking for any interfaces foreach (UhtStruct baseStruct in Bases) { // Skip children that aren't interfaces or if a common ancestor
							UhtClass? baseClass = baseStruct as UhtClass;
							if (baseClass == null || baseClass.ClassType == UhtClassType.Class || IsChildOf(baseClass))
							{
								continue;
							}

							// Get the actual interface
							UhtClass interfaceClass = baseClass.AlternateObject != null ? (UhtClass)baseClass.AlternateObject : baseClass;

							// Loop through the function to make sure they are implemented
							foreach (UhtType baseChild in interfaceClass.Children)
							{
								UhtFunction? baseFunction = baseChild as UhtFunction;
								if (baseFunction == null)
								{
									continue;
								}

								// Delegate signature functions are simple stubs and aren't required to be implemented (they are not callable) bool implemented = baseFunction.FunctionFlags.HasAnyFlags(EFunctionFlags.Delegate); // Try to find an existing function foreach (UhtType child in Children) { UhtFunction? function = child as UhtFunction; if (function == null || function.SourceName != baseFunction.SourceName) { continue; } if (baseFunction.FunctionFlags.HasAnyFlags(EFunctionFlags.Event) && !function.FunctionFlags.HasAnyFlags(EFunctionFlags.Event)) { function.LogError($"Implementation of function '{function.SourceName}' must be declared as 'event' to match declaration in interface '{baseClass.SourceName}'"); } if (baseFunction.FunctionFlags.HasAnyFlags(EFunctionFlags.Delegate) && !function.FunctionFlags.HasAnyFlags(EFunctionFlags.Delegate)) { function.LogError($"Implementation of function '{function.SourceName}' must be declared as 'delegate' to match declaration in interface '{baseClass.SourceName}'"); } implemented = true; if (baseFunction.Children.Count != function.Children.Count) { function.LogError($"Implementation of function '{function.SourceName}' conflicts with interface '{baseClass.SourceName}' - different number of parameters ({function.Children.Count}/{baseFunction.Children.Count})"); continue; } for (int index = 0; index < function.Children.Count; ++index) { UhtProperty baseProperty = (UhtProperty)baseFunction.Children[index]; UhtProperty property = (UhtProperty)function.Children[index]; if (!baseProperty.MatchesType(property)) { if (baseProperty.PropertyFlags.HasAnyFlags(EPropertyFlags.ReturnParm)) { function.LogError($"Implementation of function '{function.SourceName}' conflicts only by return type with interface '{baseClass.SourceName}'"); } else { function.LogError($"Implementation of function '{function.SourceName}' conflicts type with interface '{baseClass.SourceName}' - parameter {index} '{property.SourceName}'"); } } } } // Verify that if this has blueprint-callable functions that are not implementable events, we've implemented them as a UFunction in the target class
								if (!implemented
									&& baseFunction.FunctionFlags.HasAnyFlags(EFunctionFlags.BlueprintCallable)
									&& !baseFunction.FunctionFlags.HasAnyFlags(EFunctionFlags.BlueprintEvent)
									&& !interfaceClass.CannotImplementInBlueprints())
								{
									this.LogError($"Missing UFunction implementation of function '{baseFunction.SourceName}' from interface '{baseClass.SourceName}'. This function needs a UFUNCTION() declaration.");
								}
							}
						}
					}

					if (!ClassFlags.HasAnyFlags(EClassFlags.Interface))
					{
						if (ClassExportFlags.HasAnyFlags(UhtClassExportFlags.SelfHasReplicatedProperties) &&
							!ClassExportFlags.HasAnyFlags(UhtClassExportFlags.HasGetLifetimeReplicatedProps) &&
							GeneratedCodeVersion != EGeneratedCodeVersion.V1)
						{
							this.LogError($"Class {SourceName} has Net flagged properties and should declare member function: void GetLifetimeReplicatedProps(TArray<FLifetimeProperty>& OutLifetimeProps) const override");
						}
					}
					break;

				case UhtClassType.Interface:
					{

						// Verify that our supers match
						if (NativeInterface != null && SuperClass != null)
						{
							if (SuperClass == Session.UInterface)
							{
								if (NativeInterface.SuperClass != null && NativeInterface.SuperClass != Session.IInterface)
								{
									this.LogError($"Interface {SourceName} derives from {SuperClass.SourceName}, therefore {NativeInterface.SourceName} can not derive from an another native interface");
								}
							}
							else if (SuperClass.NativeInterface != null)
							{
								if (SuperClass.NativeInterface != NativeInterface.SuperClass)
								{
									this.LogError($"Interface {SourceName} derives from {SuperClass.SourceName}, therefore {NativeInterface.SourceName} must derive from {SuperClass.NativeInterface.SourceName}");
								}
							}
						}

						// Interface with blueprint data should declare explicitly Blueprintable or NotBlueprintable to be clear
						// In the backward compatible case where they declare neither, both of these bools are false
						bool canImplementInBlueprints = CanImplementInBlueprints();
						bool cannotImplementInBlueprints = CannotImplementInBlueprints(canImplementInBlueprints);
						foreach (UhtType child in Children)
						{
							if (child is UhtFunction function)
							{
								// Verify interfaces with respect to their blueprint accessible functions
								if (function.FunctionFlags.HasAnyFlags(EFunctionFlags.BlueprintEvent) && !function.MetaData.GetBoolean(UhtNames.BlueprintInternalUseOnly))
								{
									// Ensure that blueprint events are only allowed in implementable interfaces. Internal only functions allowed
									if (cannotImplementInBlueprints)
									{
										function.LogError("Interfaces that are not implementable in blueprints cannot have Blueprint Event members.");
									}
									if (!canImplementInBlueprints)
									{
										// We do not currently warn about this case as there are a large number of existing interfaces that do not specify
										// Function.LogWarning(TEXT("Interfaces with Blueprint Events should declare Blueprintable on the interface."));
									}
								}

								if (function.FunctionFlags.HasExactFlags(EFunctionFlags.BlueprintCallable | EFunctionFlags.BlueprintEvent, EFunctionFlags.BlueprintCallable))
								{
									// Ensure that if this interface contains blueprint callable functions that are not blueprint defined, that it must be implemented natively
									if (canImplementInBlueprints)
									{
										function.LogError("Blueprint implementable interfaces cannot contain BlueprintCallable functions that are not "
											+ "BlueprintImplementableEvents. Add NotBlueprintable to the interface if you wish to keep this function.");
									}
									if (!cannotImplementInBlueprints)
									{
										// Lowered this case to a warning instead of error, they will not show up as blueprintable unless they also have events
										function.LogWarning("Interfaces with BlueprintCallable functions but no events should explicitly declare NotBlueprintable on the interface."); } } } } } break; case UhtClassType.NativeInterface: break; }
2059 Возвращает options |= UhtValidationOptions.Shadowing | UhtValidationOptions.Deprecated
```

<a id="sym-18675"></a>

## ValidateBlueprintPopertyGetter

Source/Programs/Shared/EpicGames.UHT/Types/UhtClass.cs, строка 2062 · method

```
ValidateBlueprintPopertyGetter(UhtProperty property, string functionName, UhtFunction? targetFunction)
```

AST · строки 2062–2090

```
2064 Если targetFunction == null
2066   Вызывает property.LogError($"Blueprint Property getter function '{functionName}' not found")
2067   Завершает вызов без значения
2070 Если targetFunction.ParameterProperties.Length != 0
2072   Вызывает targetFunction.LogError($"Blueprint Property getter function '{targetFunction.SourceName}' must not have parameters.")
2075 Объявляет — UhtProperty? returnProperty = targetFunction.ReturnProperty;
2076 Если returnProperty == null || !property.IsSameType(returnProperty)
2078   Вызывает targetFunction.LogError($"Blueprint Property getter function '{targetFunction.SourceName}' must have return value of type '{property.GetUserFacingDecl()}'.")
2081 Если targetFunction.FunctionFlags.HasAnyFlags(EFunctionFlags.Event)
2083   Вызывает targetFunction.LogError($"Blueprint Property getter function '{targetFunction.SourceName}' cannot be a blueprint event.")
2086 Если !targetFunction.FunctionFlags.HasAnyFlags(EFunctionFlags.BlueprintPure)
2088   Вызывает targetFunction.LogError($"Blueprint Property getter function '{targetFunction.SourceName}' must be pure.")
```

<a id="sym-18676"></a>

## ValidateBlueprintPopertySetter

Source/Programs/Shared/EpicGames.UHT/Types/UhtClass.cs, строка 2092 · method

```
ValidateBlueprintPopertySetter(UhtProperty property, string functionName, UhtFunction? targetFunction)
```

AST · строки 2092–2124

```
2094 Если targetFunction == null
2096   Вызывает property.LogError($"Blueprint Property setter function '{functionName}' not found")
2097   Завершает вызов без значения
2100 Если targetFunction.ReturnProperty != null
2102   Вызывает targetFunction.LogError($"Blueprint Property setter function '{targetFunction.SourceName}' must not have a return value.")
2105 Если targetFunction.ParameterProperties.Length != 1 || !property.IsSameType((UhtProperty)targetFunction.ParameterProperties.Span[0])
2107   Вызывает targetFunction.LogError($"Blueprint Property setter function '{targetFunction.SourceName}' must have exactly one parameter of type '{property.GetUserFacingDecl()}'.")
2110 Если targetFunction.FunctionFlags.HasAnyFlags(EFunctionFlags.Event)
2112   Вызывает targetFunction.LogError($"Blueprint Property setter function '{targetFunction.SourceName}' cannot be a blueprint event.")
2115 Если !targetFunction.FunctionFlags.HasAnyFlags(EFunctionFlags.BlueprintCallable)
2117   Вызывает targetFunction.LogError($"Blueprint Property setter function '{targetFunction.SourceName}' must be a blueprint callable.")
2120 Если targetFunction.FunctionFlags.HasAnyFlags(EFunctionFlags.BlueprintPure)
2122   Вызывает targetFunction.LogError($"Blueprint Property setter function '{targetFunction.SourceName}' must not be pure.")
```

<a id="sym-18677"></a>

## ValidateRepNotifyCallback

Source/Programs/Shared/EpicGames.UHT/Types/UhtClass.cs, строка 2126 · method

```
ValidateRepNotifyCallback(UhtProperty property, string functionName, UhtFunction? targetFunction)
```

AST · строки 2126–2172

```
2128 Если targetFunction == null
2130   Вызывает property.LogError($"Replication notification function '{functionName}' not found")
2131   Завершает вызов без значения
2134 Если targetFunction.ReturnProperty != null
2136   Вызывает targetFunction.LogError($"Replication notification function '{targetFunction.SourceName}' must not have a return value.")
2139 Объявляет — bool isArrayProperty = property.IsStaticArray || property is UhtArrayProperty;
2140 Объявляет — int maxParms = isArrayProperty ? 2 : 1;
2141 Объявляет — ReadOnlyMemory<UhtType> parameters = targetFunction.ParameterProperties;
2143 Если parameters.Length > maxParms
2145   Вызывает targetFunction.LogError($"Replication notification function '{targetFunction.SourceName}' has too many parameters.")
2148 Если parameters.Length >= 1
2150   Объявляет — UhtProperty parm = (UhtProperty)parameters.Span[0];
2152   Если !property.IsSameType(parm)
2154     Вызывает targetFunction.LogError($"Replication notification function '{targetFunction.SourceName}' first (optional) parameter must be of type '{property.GetUserFacingDecl()}'.")
2158 Если parameters.Length >= 2
2160   Объявляет — UhtProperty parm = (UhtProperty)parameters.Span[1];
2162   Объявляет — bool isValid = false;
2163   Если parm is UhtArrayProperty arrayProperty
2165     Записывает в isValid значение arrayProperty.ValueProperty is UhtByteProperty && parm.PropertyFlags.HasAllFlags(EPropertyFlags.ConstParm | EPropertyFlags.ReferenceParm)
2167   Если !isValid
2169     Вызывает targetFunction.LogError($"Replication notification function '{targetFunction.SourceName}' second (optional) parameter must be of type 'const TArray<uint8>&'.")
```

<a id="sym-18678"></a>

## ValidateProperties

Source/Programs/Shared/EpicGames.UHT/Types/UhtClass.cs, строка 2174 · method

```
ValidateProperties()
```

AST · строки 2174–2257

```
2176 Перебор — foreach (UhtType child in Children)
2178   Если child is UhtProperty property
2180     Если property.PropertyFlags.HasAnyFlags(EPropertyFlags.RepNotify)
2182       Объявляет — string name = property.RepNotifyName ?? String.Empty;
2183       Вызывает ValidateRepNotifyCallback(property, name, (UhtFunction?)FindType(UhtFindOptions.EngineName | UhtFindOptions.Function, name.ToString()))
2186     Если property.PropertyFlags.HasAnyFlags(EPropertyFlags.BlueprintVisible)
2188       Если property.MetaData.TryGetValue(UhtNames.BlueprintGetter, out string? getter) && getter.Length > 0
2190         Вызывает ValidateBlueprintPopertyGetter(property, getter, (UhtFunction?)FindType(UhtFindOptions.EngineName | UhtFindOptions.Function, getter))
2193       Если !property.PropertyFlags.HasAnyFlags(EPropertyFlags.BlueprintReadOnly)
2195         Если property.MetaData.TryGetValue(UhtNames.BlueprintSetter, out string? setter) && setter.Length > 0
2197           Вызывает ValidateBlueprintPopertySetter(property, setter, (UhtFunction?)FindType(UhtFindOptions.EngineName | UhtFindOptions.Function, setter))
2201       Если !property.PropertyFlags.HasAnyFlags(EPropertyFlags.BlueprintAssignable | EPropertyFlags.BlueprintCallable) && property is not UhtMulticastDelegateProperty
2203         Если property.IsStaticArray
2205           Вызывает property.LogError($"Static array cannot be exposed to blueprint Class: {SourceName} Property: {property.SourceName}")
2208         Если !property.PropertyCaps.HasAnyFlags(UhtPropertyCaps.IsMemberSupportedByBlueprint)
2210           Вызывает property.LogError($"Type '{property.GetUserFacingDecl()}' is not supported by blueprint. Class: {SourceName} Property: {property.SourceName}")
2216     Если ClassFlags.HasAnyFlags(EClassFlags.Optional)
2218       Если property.PropertyFlags.HasAnyFlags(EPropertyFlags.EditorOnly)
2220         Вызывает property.LogError("Cannot specify an editor only property inside an optional class (adding \"AllowedInOptional\" metadata will not remove this error, as this is a design issue).")
2222       Иначе
2222         Если !property.IsAllowedInOptionalClass(out string? propPath)
2224           Вызывает property.LogError($"Do not specify struct property ({propPath}) containing editor only properties inside an optional class. If it's needed, add \"AllowedInOptional\" metadata to the property.")
2229     Если property.PropertyExportFlags.HasExactFlags(UhtPropertyExportFlags.GetterSpecified | UhtPropertyExportFlags.GetterSpecifiedNone | UhtPropertyExportFlags.GetterFound | UhtPropertyExportFlags.GetterSpecifiedAuto, UhtPropertyExportFlags.GetterSpecified)
2231       Объявляет — using BorrowStringBuilder borrower = new(StringBuilderCache.Small);
2232       Объявляет — StringBuilder builder = borrower.StringBuilder;
2233       Объявляет — string expectedName = property.Getter ?? $"Get{property.SourceName}";
2234       Вызывает builder.AppendPropertyText(property, UhtPropertyTextType.GetterSetterArg)
2235       Если property.IsStaticArray
2237         Вызывает builder.Append($"*/[{property.ArrayDimensions}]")
2239       Объявляет — string expectedType = builder.ToString();
2240       Вызывает property.LogError($"Property '{property.SourceName}' expected a getter function '[const] {expectedType} [&] {expectedName}() const', but it was not found")
2242     Если property.PropertyExportFlags.HasExactFlags(UhtPropertyExportFlags.SetterSpecified | UhtPropertyExportFlags.SetterSpecifiedNone | UhtPropertyExportFlags.SetterFound | UhtPropertyExportFlags.SetterSpecifiedAuto, UhtPropertyExportFlags.SetterSpecified)
2244       Объявляет — using BorrowStringBuilder borrower = new(StringBuilderCache.Small);
2245       Объявляет — StringBuilder builder = borrower.StringBuilder;
2246       Объявляет — string expectedName = property.Setter ?? $"Set{property.SourceName}";
2247       Вызывает builder.AppendPropertyText(property, UhtPropertyTextType.GetterSetterArg)
2248       Если property.IsStaticArray
2250         Вызывает builder.Append($"*/[{property.ArrayDimensions}]")
2252       Объявляет — string expectedType = builder.ToString();
2253       Вызывает property.LogError($"Property '{property.SourceName}' expected a setter function 'void {expectedName}([const] {expectedType} [&] InArg)', but it was not found")
```

<a id="sym-18679"></a>

## CanImplementInBlueprints

Source/Programs/Shared/EpicGames.UHT/Types/UhtClass.cs, строка 2264 · method

```
CanImplementInBlueprints()
```

AST · строки 2264–2267

```
2266 Возвращает MetaData.GetBoolean(UhtNames.IsBlueprintBase)
```

<a id="sym-18680"></a>

## CannotImplementInBlueprints

Source/Programs/Shared/EpicGames.UHT/Types/UhtClass.cs, строка 2274 · method

```
CannotImplementInBlueprints()
```

AST · строки 2274–2277

```
2276 Возвращает CannotImplementInBlueprints(CanImplementInBlueprints())
```

<a id="sym-18681"></a>

## CannotImplementInBlueprints

Source/Programs/Shared/EpicGames.UHT/Types/UhtClass.cs, строка 2285 · method

```
CannotImplementInBlueprints(bool canImplementInBlueprints)
```

AST · строки 2285–2289

```
2287 Возвращает (!canImplementInBlueprints && MetaData.ContainsKey(UhtNames.IsBlueprintBase)) || MetaData.ContainsKey(UhtNames.CannotImplementInterfaceInBlueprint)
```

<a id="sym-18682"></a>

## CollectReferences

Source/Programs/Shared/EpicGames.UHT/Types/UhtClass.cs, строка 2293 · method

```
CollectReferences(IUhtReferenceCollector collector)
```

AST · строки 2293–2375

```
2297 Если ClassFlags.HasAnyFlags(EClassFlags.Intrinsic)
2299   Завершает вызов без значения
2303 Если HeaderFile.IsNoExportTypes && SourceName == "IInterface"
2305   Завершает вызов без значения
2308 Вызывает base.CollectReferences(collector)
2311 Вызывает collector.AddDeclaration(this, UhtSingletonType.Unregistered)
2312 Вызывает collector.AddDeclaration(this, UhtSingletonType.Registered)
2313 Вызывает collector.AddObjectReference(this, UhtSingletonType.Unregistered)
2314 Вызывает collector.AddObjectReference(this, UhtSingletonType.Registered)
2317 Если SuperClass != null
2319   Вызывает collector.AddDeclaration(SuperClass, UhtSingletonType.Registered)
2320   Вызывает collector.AddObjectReference(SuperClass, UhtSingletonType.Registered)
2324 Перебор — foreach (UhtStruct baseObj in Bases)
2326   Если baseObj is UhtClass baseClass
2328     Вызывает collector.AddObjectReference(baseClass, UhtSingletonType.Unregistered)
2333 Перебор — foreach (UhtStruct interfaceObj in FlattenedVerseInterfaces)
2335   Вызывает collector.AddObjectReference(interfaceObj, UhtSingletonType.Unregistered)
2339 Вызывает collector.AddDeclaration(Package, UhtSingletonType.Registered)
2340 Вызывает collector.AddObjectReference(Package, UhtSingletonType.Registered)
2343 Вызывает collector.AddObjectReference(Session.UClass, UhtSingletonType.ConstInit)
2344 Вызывает collector.AddObjectReference(ClassWithin, UhtSingletonType.ConstInit)
2346 Цикл — for (UhtClass? super = SuperClass; super is not null; super = super.SuperClass)
2348   Вызывает collector.AddObjectReference(super, UhtSingletonType.ConstInit)
2352 Перебор — foreach (UhtType child in Children)
2354   Вызывает child.CollectReferences(collector)
2360 Выбор ветви — switch (ClassType)
2361   Операция — { case UhtClassType.NativeInterface: if (AlternateObject != null && AlternateObject is UhtField field) { collector.AddExportType(field); } break; case UhtClassType.Interface: break; case UhtClassType.Class: case UhtClassType.VModule: collector.AddExportType(this); break; }
```

<a id="sym-18683"></a>

## ImplementsInterface

Source/Programs/Shared/EpicGames.UHT/Types/UhtClass.cs, строка 2377 · method

```
ImplementsInterface(UhtClass interfaceObj)
```

AST · строки 2377–2390

```
2379 Цикл — for (UhtClass? superClass = this; superClass != null; superClass = superClass.SuperClass)
2381   Перебор — foreach (UhtStruct structObj in superClass.Bases)
2383     Если structObj.IsChildOf(interfaceObj)
2385       Возвращает true
2389 Возвращает false
```

<a id="sym-18684"></a>

## BindVerseInterfaces

Source/Programs/Shared/EpicGames.UHT/Types/UhtClass.cs, строка 2392 · method

```
BindVerseInterfaces()
```

AST · строки 2392–2412

```
2394 Если VerseInterfaceIdentifiers != null
2396   Перебор — foreach (UhtToken[] identifier in VerseInterfaceIdentifiers)
2399     Объявляет — UhtClass? verseInterface = (UhtClass?)FindType(UhtFindOptions.Class | UhtFindOptions.SourceName | UhtFindOptions.NoSelf, identifier);
2400     Если verseInterface != null
2402       Обновляет _verseInterfaces операцией ??= с []
2403       Вызывает _verseInterfaces.Add(verseInterface)
2406     Иначе
2407       Объявляет — string fullIdentifier = String.Join("::", identifier.Select(x => x.Value));
2408       Вызывает this.LogError($"Verse interface {fullIdentifier} not found")
```

<a id="sym-18685"></a>

## UhtEnumValue

Source/Programs/Shared/EpicGames.UHT/Types/UhtEnum.cs, строка 114 · method

```
UhtEnumValue(UhtInputCacheReader reader)
```

Границы Ctags · строки 114–118

```
116 Записывает в Name значение reader.ReadString()
117 Записывает в Value значение reader.ReadInt64()
```

<a id="sym-18686"></a>

## Write

Source/Programs/Shared/EpicGames.UHT/Types/UhtEnum.cs, строка 124 · method

```
Write(UhtInputCacheWriter writer)
```

AST · строки 124–128

```
126 Вызывает writer.WriteString(Name)
127 Вызывает writer.WriteInt64(Value)
```

<a id="sym-18687"></a>

## HasAnyFlags

Source/Programs/Shared/EpicGames.UHT/Types/UhtEnum.cs, строка 162 · method

```
HasAnyFlags(this UhtEnumExportFlags inFlags, UhtEnumExportFlags testFlags)
```

AST · строки 162–165

```
164 Возвращает (inFlags & testFlags) != 0
```

<a id="sym-18688"></a>

## HasAllFlags

Source/Programs/Shared/EpicGames.UHT/Types/UhtEnum.cs, строка 173 · method

```
HasAllFlags(this UhtEnumExportFlags inFlags, UhtEnumExportFlags testFlags)
```

AST · строки 173–176

```
175 Возвращает (inFlags & testFlags) == testFlags
```

<a id="sym-18689"></a>

## HasExactFlags

Source/Programs/Shared/EpicGames.UHT/Types/UhtEnum.cs, строка 185 · method

```
HasExactFlags(this UhtEnumExportFlags inFlags, UhtEnumExportFlags testFlags, UhtEnumExportFlags matchFlags)
```

AST · строки 185–188

```
187 Возвращает (inFlags & testFlags) == matchFlags
```

<a id="sym-18690"></a>

## UhtEnum

Source/Programs/Shared/EpicGames.UHT/Types/UhtEnum.cs, строка 272 · method

```
UhtEnum(UhtHeaderFile headerFile, UhtNamespace namespaceObj, UhtType outer, int lineNumber)
```

Границы Ctags · строки 272–276

```
274 Записывает в MetaData.KeyConversion значение this
275 Записывает в EnumValues значение []
```

<a id="sym-18691"></a>

## UhtEnum

Source/Programs/Shared/EpicGames.UHT/Types/UhtEnum.cs, строка 283 · method

```
UhtEnum(UhtInputCacheReader reader, UhtType outer)
```

Границы Ctags · строки 283–292

```
285 Записывает в MetaData.KeyConversion значение this
286 Записывает в EnumFlags значение (EEnumFlags)reader.ReadUInt64()
287 Записывает в EnumExportFlags значение (UhtEnumExportFlags)reader.ReadUInt64()
288 Записывает в CppForm значение (UhtEnumCppForm)reader.ReadUInt8()
289 Записывает в UnderlyingType значение (UhtEnumUnderlyingType)reader.ReadUInt8()
290 Записывает в CppType значение reader.ReadString()!
291 Записывает в EnumValues значение reader.ReadList((reader) => new UhtEnumValue(reader))
```

<a id="sym-18692"></a>

## Write

Source/Programs/Shared/EpicGames.UHT/Types/UhtEnum.cs, строка 298 · method

```
Write(UhtInputCacheWriter writer)
```

AST · строки 298–307

```
300 Вызывает base.Write(writer)
301 Вызывает writer.WriteUInt64((ulong)EnumFlags)
302 Вызывает writer.WriteUInt64((ulong)EnumExportFlags)
303 Вызывает writer.WriteUInt8((byte)CppForm)
304 Вызывает writer.WriteUInt8((byte)UnderlyingType)
305 Вызывает writer.WriteString(CppType)
306 Вызывает writer.WriteVariableLengthArray(EnumValues, (writer, x) => x.Write(writer))
```

<a id="sym-18693"></a>

## AppendForwardDeclaration

Source/Programs/Shared/EpicGames.UHT/Types/UhtEnum.cs, строка 310 · method

```
AppendForwardDeclaration(StringBuilder builder)
```

AST · строки 310–325

```
312 Выбор ветви — switch (CppForm)
313   Операция — { case UhtEnumCppForm.EnumClass: { UhtEnumUnderlyingType underlyingType = UnderlyingType != UhtEnumUnderlyingType.Unspecified ? UnderlyingType : UhtEnumUnderlyingType.Int32; #pragma warning disable CA1308 // Normalize strings to uppercase builder.Append($"enum class {SourceName} : {underlyingType.ToString().ToLowerInvariant()};"); #pragma warning restore CA1308 // Normalize strings to uppercase } break; // no support for other types ATM }
324 Возвращает builder
```

<a id="sym-18694"></a>

## ResolveSelf

Source/Programs/Shared/EpicGames.UHT/Types/UhtEnum.cs, строка 328 · method

```
ResolveSelf(UhtResolvePhase phase)
```

AST · строки 328–371

```
330 Если phase == UhtResolvePhase.Bases && (Session.TargetSettings?.GenerateEnumMaxValues ?? false)
334   Объявляет — string prefix = GenerateEnumPrefix();
335   Объявляет — string maxName = CleanEnumValueName(prefix + "_MAX");
336   Объявляет — bool hasMax = GetIndexByName(GetFullEnumName("MAX")) != -1 || GetIndexByName(maxName) != -1;
338   Если !hasMax
340     Записывает в GeneratedMaxName значение maxName
341     Объявляет — bool hasUnparsedValue = false;
342     Объявляет — long maxValue = 0;
343     Если EnumFlags.HasAllFlags(EEnumFlags.Flags)
345       Перебор — foreach (UhtEnumValue enumValue in EnumValues)
347         Записывает в hasUnparsedValue значение hasUnparsedValue || enumValue.Value == -1
348         Если System.Numerics.BitOperations.IsPow2(enumValue.Value)
350           Обновляет maxValue операцией |= с enumValue.Value
355     Иначе
356       Записывает в maxValue значение EnumValues.Count == 0 ? 0 : EnumValues[0].Value
357       Записывает в hasUnparsedValue значение maxValue == -1
358       Цикл — for (int i = 1; i < EnumValues.Count; ++i)
360         Записывает в maxValue значение Math.Max(maxValue, EnumValues[i].Value)
361         Записывает в hasUnparsedValue значение hasUnparsedValue || EnumValues[i].Value == -1
364     Если !hasUnparsedValue
366       Записывает в GeneratedMaxValue значение maxValue + 1
370 Возвращает base.ResolveSelf(phase)
```

<a id="sym-18695"></a>

## IsValidEnumValue

Source/Programs/Shared/EpicGames.UHT/Types/UhtEnum.cs, строка 378 · method

```
IsValidEnumValue(long value)
```

AST · строки 378–388

```
380 Перебор — foreach (UhtEnumValue enumValue in EnumValues)
382   Если enumValue.Value == value
384     Возвращает true
387 Возвращает false
```

<a id="sym-18696"></a>

## GetIndexByName

Source/Programs/Shared/EpicGames.UHT/Types/UhtEnum.cs, строка 395 · method

```
GetIndexByName(string name)
```

AST · строки 395–406

```
397 Записывает в name значение CleanEnumValueName(name)
398 Цикл — for (int index = 0; index < EnumValues.Count; ++index)
400   Если EnumValues[index].Name == name
402     Возвращает index
405 Возвращает -1
```

<a id="sym-18697"></a>

## GetMetaDataKey

Source/Programs/Shared/EpicGames.UHT/Types/UhtEnum.cs, строка 414 · method

```
GetMetaDataKey(string name, int nameIndex)
```

AST · строки 414–426

```
416 Объявляет — string enumName = EnumValues[nameIndex].Name;
417 Если CppForm != UhtEnumCppForm.Regular
419   Объявляет — int scopeIndex = enumName.IndexOf("::", StringComparison.Ordinal);
420   Если scopeIndex >= 0
422     Записывает в enumName значение enumName[(scopeIndex + 2)..]
425 Возвращает $"{enumName}.{name}"
```

<a id="sym-18698"></a>

## GetFullEnumName

Source/Programs/Shared/EpicGames.UHT/Types/UhtEnum.cs, строка 434 · method

```
GetFullEnumName(string shortEnumName)
```

AST · строки 434–448

```
436 Выбор ветви — switch (CppForm)
437   Операция — { case UhtEnumCppForm.Namespaced: case UhtEnumCppForm.EnumClass: return $"{SourceName}::{shortEnumName}"; case UhtEnumCppForm.Regular: return shortEnumName; default: throw new UhtIceException("Unexpected UhtEnumCppForm value"); }
```

<a id="sym-18699"></a>

## GetShortEnumName

Source/Programs/Shared/EpicGames.UHT/Types/UhtEnum.cs, строка 455 · method

```
GetShortEnumName(string longEnumName)
```

AST · строки 455–470

```
457 Выбор ветви — switch (CppForm)
458   Операция — { case UhtEnumCppForm.Namespaced: case UhtEnumCppForm.EnumClass: int lastColons = longEnumName.LastIndexOf("::", StringComparison.Ordinal); return lastColons == -1 ? longEnumName : longEnumName[(lastColons + 2)..]; case UhtEnumCppForm.Regular: return longEnumName; default: throw new UhtIceException("Unexpected UhtEnumCppForm value"); }
```

<a id="sym-18700"></a>

## GenerateEnumPrefix

Source/Programs/Shared/EpicGames.UHT/Types/UhtEnum.cs, строка 480 · method

```
GenerateEnumPrefix()
```

AST · строки 480–534

```
482 Если EnumValues.Count == 0
484   Возвращает SourceName
486 Объявляет — string prefix = EnumValues[0].Name;
491 Цикл — for (int nameIdx = 1; nameIdx < EnumValues.Count; nameIdx++)
493   Если !prefix.Contains('_', StringComparison.InvariantCulture)
496     Возвращает SourceName
498   Объявляет — string enumItemName = EnumValues[nameIdx].Name;
501   Объявляет — int prefixIdx = 0;
502   Цикл с условием — while (prefixIdx < prefix.Length && prefixIdx < enumItemName.Length && prefix[prefixIdx] == enumItemName[prefixIdx])
504     Операция — prefixIdx++
508   Записывает в prefix значение prefix.Substring(0, prefixIdx)
512 Объявляет — int underscoreIdx = prefix.LastIndexOf('_');
515 Если underscoreIdx > 0
517   Записывает в prefix значение prefix[..underscoreIdx]
520 Иначе
524   Записывает в prefix значение ""
529 Если prefix.Length == 0
531   Записывает в prefix значение SourceName
533 Возвращает prefix
```

<a id="sym-18701"></a>

## AddEnumValue

Source/Programs/Shared/EpicGames.UHT/Types/UhtEnum.cs, строка 542 · method

```
AddEnumValue(string shortEnumName, long value)
```

AST · строки 542–547

```
544 Объявляет — int enumIndex = EnumValues.Count;
545 Вызывает EnumValues.Add(new UhtEnumValue { Name = GetFullEnumName(shortEnumName), Value = value })
546 Возвращает enumIndex
```

<a id="sym-18702"></a>

## CleanEnumValueName

Source/Programs/Shared/EpicGames.UHT/Types/UhtEnum.cs, строка 555 · method

```
CleanEnumValueName(string name)
```

AST · строки 555–559

```
557 Объявляет — int lastColons = name.LastIndexOf("::", StringComparison.Ordinal);
558 Возвращает lastColons == -1 ? GetFullEnumName(name) : GetFullEnumName(name[(lastColons + 2)..])
```

<a id="sym-18703"></a>

## ValidateDocumentationPolicy

Source/Programs/Shared/EpicGames.UHT/Types/UhtEnum.cs, строка 563 · method

```
ValidateDocumentationPolicy(UhtDocumentationPolicy policy)
```

AST · строки 563–596

```
565 Если policy.ClassOrStructCommentRequired
567   Если !MetaData.ContainsKey(UhtNames.ToolTip)
569     Вызывает this.LogError(MetaData.LineNumber, $"Enum '{SourceName}' does not provide a tooltip / comment (DocumentationPolicy)")
573 Объявляет — Dictionary<string, string> toolTips = new(StringComparer.OrdinalIgnoreCase);
574 Цикл — for (int enumIndex = 0; enumIndex < EnumValues.Count; ++enumIndex)
576   Если !MetaData.TryGetValue(UhtNames.Name, enumIndex, out string? entryName)
578     Переходит к следующей итерации — continue;
581   Если !MetaData.TryGetValue(UhtNames.ToolTip, enumIndex, out string? toolTip)
583     Вызывает this.LogError(MetaData.LineNumber, $"Enum entry '{SourceName}::{entryName}' does not provide a tooltip / comment (DocumentationPolicy)")
584     Переходит к следующей итерации — continue;
587   Если toolTips.TryGetValue(toolTip, out string? dupName)
589     Вызывает this.LogError(MetaData.LineNumber, $"Enum entries '{SourceName}::{entryName}' and '{SourceName}::{dupName}' have identical tooltips / comments (DocumentationPolicy)")
592   Иначе
593     Вызывает toolTips.Add(toolTip, entryName)
```

<a id="sym-18704"></a>

## CollectReferences

Source/Programs/Shared/EpicGames.UHT/Types/UhtEnum.cs, строка 600 · method

```
CollectReferences(IUhtReferenceCollector collector)
```

AST · строки 600–608

```
602 Вызывает collector.AddExportType(this)
603 Вызывает collector.AddDeclaration(this, UhtSingletonType.Registered)
604 Вызывает collector.AddObjectReference(this, UhtSingletonType.Registered)
605 Вызывает collector.AddObjectReference(Package, UhtSingletonType.Registered)
607 Вызывает collector.AddObjectReference(Session.UEnum, UhtSingletonType.ConstInit)
```

<a id="sym-18705"></a>

## HasAnyFlags

Source/Programs/Shared/EpicGames.UHT/Types/UhtField.cs, строка 42 · method

```
HasAnyFlags(this UhtFieldExportFlags inFlags, UhtFieldExportFlags testFlags)
```

AST · строки 42–45

```
44 Возвращает (inFlags & testFlags) != 0
```

<a id="sym-18706"></a>

## HasAllFlags

Source/Programs/Shared/EpicGames.UHT/Types/UhtField.cs, строка 53 · method

```
HasAllFlags(this UhtFieldExportFlags inFlags, UhtFieldExportFlags testFlags)
```

AST · строки 53–56

```
55 Возвращает (inFlags & testFlags) == testFlags
```

<a id="sym-18707"></a>

## HasExactFlags

Source/Programs/Shared/EpicGames.UHT/Types/UhtField.cs, строка 65 · method

```
HasExactFlags(this UhtFieldExportFlags inFlags, UhtFieldExportFlags testFlags, UhtFieldExportFlags matchFlags)
```

AST · строки 65–68

```
67 Возвращает (inFlags & testFlags) == matchFlags
```

<a id="sym-18708"></a>

## UhtField

Source/Programs/Shared/EpicGames.UHT/Types/UhtField.cs, строка 140 · method

```
UhtField(UhtHeaderFile headerFile, UhtNamespace namespaceObj, UhtType outer, int lineNumber)
```

Границы Ctags · строки 140–143

```
142 Записывает в Namespace значение namespaceObj
```

<a id="sym-18709"></a>

## UhtField

Source/Programs/Shared/EpicGames.UHT/Types/UhtField.cs, строка 150 · method

```
UhtField(UhtInputCacheReader reader, UhtType outer)
```

Границы Ctags · строки 150–156

```
152 Записывает в Namespace значение reader.ReadNamespace()
153 Записывает в FieldExportFlags значение (UhtFieldExportFlags)reader.ReadUInt64()
154 Записывает в VerseModule значение reader.ReadOptionalString()
155 Записывает в VerseName значение reader.ReadOptionalString()
```

<a id="sym-18710"></a>

## Write

Source/Programs/Shared/EpicGames.UHT/Types/UhtField.cs, строка 162 · method

```
Write(UhtInputCacheWriter writer)
```

AST · строки 162–169

```
164 Вызывает base.Write(writer)
165 Вызывает writer.WriteNamespace(Namespace)
166 Вызывает writer.WriteUInt64((ulong)FieldExportFlags)
167 Вызывает writer.WriteOptionalString(VerseModule)
168 Вызывает writer.WriteOptionalString(VerseName)
```

<a id="sym-18711"></a>

## GetVerseScopeAndName

Source/Programs/Shared/EpicGames.UHT/Types/UhtField.cs, строка 176 · method

```
GetVerseScopeAndName(UhtVerseNameMode mode)
```

AST · строки 176–181

```
178 Объявляет — StringBuilder builder = new();
179 Вызывает AppendVerseScopeAndName(builder, mode)
180 Возвращает builder.ToString()
```

<a id="sym-18712"></a>

## GetEncodedVerseScopeAndName

Source/Programs/Shared/EpicGames.UHT/Types/UhtField.cs, строка 188 · method

```
GetEncodedVerseScopeAndName(UhtVerseNameMode mode)
```

AST · строки 188–195

```
190 Объявляет — StringBuilder builder = new();
191 Вызывает AppendVerseScopeAndName(builder, mode)
192 Объявляет — string name = builder.ToString();
193 Вызывает builder.Clear().AppendEncodedVerseName(name)
194 Возвращает builder.ToString()
```

<a id="sym-18713"></a>

## GetVerseScope

Source/Programs/Shared/EpicGames.UHT/Types/UhtField.cs, строка 202 · method

```
GetVerseScope(UhtVerseNameMode mode)
```

AST · строки 202–207

```
204 Объявляет — StringBuilder builder = new();
205 Вызывает AppendVerseScope(builder, mode)
206 Возвращает builder.ToString()
```

<a id="sym-18714"></a>

## GetVerseName

Source/Programs/Shared/EpicGames.UHT/Types/UhtField.cs, строка 214 · method

```
GetVerseName(UhtVerseNameMode mode)
```

AST · строки 214–219

```
216 Объявляет — StringBuilder builder = new();
217 Вызывает AppendVerseName(builder, mode)
218 Возвращает builder.ToString()
```

<a id="sym-18715"></a>

## AppendVerseScopeAndName

Source/Programs/Shared/EpicGames.UHT/Types/UhtField.cs, строка 226 · method

```
AppendVerseScopeAndName(StringBuilder builder, UhtVerseNameMode mode)
```

AST · строки 226–249

```
228 Выбор ветви — switch (mode)
229   Операция — { case UhtVerseNameMode.Default: case UhtVerseNameMode.Qualified: builder.Append('('); AppendVerseScope(builder, mode); builder.Append(":)"); break; case UhtVerseNameMode.PackageRelative: { int length = builder.Length; AppendVerseScope(builder, mode); if (builder.Length != length) { builder.Append('/'); } } break; }
248 Вызывает AppendVerseName(builder, mode)
```

<a id="sym-18716"></a>

## AppendVerseScope

Source/Programs/Shared/EpicGames.UHT/Types/UhtField.cs, строка 256 · method

```
AppendVerseScope(StringBuilder builder, UhtVerseNameMode mode)
```

AST · строки 256–259

```
258 Вызывает AppendVerseScopeInternal(builder, mode, true)
```

<a id="sym-18717"></a>

## AppendVerseScopeInternal

Source/Programs/Shared/EpicGames.UHT/Types/UhtField.cs, строка 268 · method

```
AppendVerseScopeInternal(StringBuilder builder, UhtVerseNameMode mode, bool isTopLevel)
```

AST · строки 268–294

```
270 Если !IsVerseField
272   Выбрасывает исключение — throw new UhtException(this, "Attempt to write the Verse name on a field that isn't part of Verse");
274 Если Outer is UhtField outerField
276   Вызывает outerField.AppendVerseScopeInternal(builder, mode, false)
279 Иначе
280   Если mode != UhtVerseNameMode.PackageRelative
282     Вызывает builder.Append(Module.Module.VersePath)
284   Если !String.IsNullOrEmpty(VerseModule)
286     Если mode != UhtVerseNameMode.PackageRelative
288       Вызывает builder.Append('/')
290     Вызывает builder.Append(VerseModule)
293 Вызывает AppendVerseMyScope(builder, mode, isTopLevel)
```

<a id="sym-18718"></a>

## AppendVerseMyScope

Source/Programs/Shared/EpicGames.UHT/Types/UhtField.cs, строка 302 · method

```
AppendVerseMyScope(StringBuilder builder, UhtVerseNameMode mode, bool isTopLevel)
```

AST · строки 302–308

```
304 Если !isTopLevel
306   Вызывает builder.Append('/').Append(VerseName)
```

<a id="sym-18719"></a>

## AppendVerseName

Source/Programs/Shared/EpicGames.UHT/Types/UhtField.cs, строка 315 · method

```
AppendVerseName(StringBuilder builder, UhtVerseNameMode mode)
```

AST · строки 315–318

```
317 Вызывает builder.Append(VerseName)
```

<a id="sym-18720"></a>

## AppendForwardDeclaration

Source/Programs/Shared/EpicGames.UHT/Types/UhtField.cs, строка 325 · method

```
AppendForwardDeclaration(StringBuilder builder)
```

AST · строки 325–328

```
327 Выбрасывает исключение — throw new NotImplementedException();
```

<a id="sym-18721"></a>

## AppendVerseUEVNIPackageName

Source/Programs/Shared/EpicGames.UHT/Types/UhtField.cs, строка 343 · method

```
AppendVerseUEVNIPackageName(this StringBuilder builder, UhtField fieldObj)
```

AST · строки 343–351

```
345 Если !fieldObj.IsVerseField
347   Выбрасывает исключение — throw new UhtException(fieldObj, "Attempt to write the Verse VNI package name on a field that isn't part of Verse");
349 Объявляет — UhtModule module = fieldObj.Module;
350 Возвращает builder.Append('/').Append(module.Module.VerseMountPoint).Append("/_Verse/VNI/").Append(module.Module.Name)
```

<a id="sym-18722"></a>

## AppendVerseUEPackageName

Source/Programs/Shared/EpicGames.UHT/Types/UhtField.cs, строка 359 · method

```
AppendVerseUEPackageName(this StringBuilder builder, UhtField fieldObj)
```

AST · строки 359–367

```
361 Если !fieldObj.IsVerseField
363   Выбрасывает исключение — throw new UhtException(fieldObj, "Attempt to write the Verse package name on a field that isn't part of Verse");
365 Объявляет — UhtModule module = fieldObj.Module;
366 Возвращает builder.Append(module.Module.VerseMountPoint).Append('/').Append(module.Module.Name)
```

<a id="sym-18723"></a>

## AppendVerseScopeAndName

Source/Programs/Shared/EpicGames.UHT/Types/UhtField.cs, строка 376 · method

```
AppendVerseScopeAndName(this StringBuilder builder, UhtField fieldObj, UhtVerseNameMode mode)
```

AST · строки 376–380

```
378 Вызывает fieldObj.AppendVerseScopeAndName(builder, mode)
379 Возвращает builder
```

<a id="sym-18724"></a>

## AppendForwardDeclaration

Source/Programs/Shared/EpicGames.UHT/Types/UhtField.cs, строка 388 · method

```
AppendForwardDeclaration(this StringBuilder builder, UhtField fieldObj)
```

AST · строки 388–391

```
390 Возвращает fieldObj.AppendForwardDeclaration(builder)
```

<a id="sym-18725"></a>

## HasAnyFlags

Source/Programs/Shared/EpicGames.UHT/Types/UhtFunction.cs, строка 170 · method

```
HasAnyFlags(this UhtFunctionExportFlags inFlags, UhtFunctionExportFlags testFlags)
```

AST · строки 170–173

```
172 Возвращает (inFlags & testFlags) != 0
```

<a id="sym-18726"></a>

## HasAllFlags

Source/Programs/Shared/EpicGames.UHT/Types/UhtFunction.cs, строка 181 · method

```
HasAllFlags(this UhtFunctionExportFlags inFlags, UhtFunctionExportFlags testFlags)
```

AST · строки 181–184

```
183 Возвращает (inFlags & testFlags) == testFlags
```

<a id="sym-18727"></a>

## HasExactFlags

Source/Programs/Shared/EpicGames.UHT/Types/UhtFunction.cs, строка 193 · method

```
HasExactFlags(this UhtFunctionExportFlags inFlags, UhtFunctionExportFlags testFlags, UhtFunctionExportFlags matchFlags)
```

AST · строки 193–196

```
195 Возвращает (inFlags & testFlags) == matchFlags
```

<a id="sym-18728"></a>

## IsDelegate

Source/Programs/Shared/EpicGames.UHT/Types/UhtFunction.cs, строка 232 · method

```
IsDelegate(this UhtFunctionType functionType)
```

AST · строки 232–235

```
234 Возвращает functionType == UhtFunctionType.Delegate || functionType == UhtFunctionType.SparseDelegate
```

<a id="sym-18729"></a>

## UhtFunction

Source/Programs/Shared/EpicGames.UHT/Types/UhtFunction.cs, строка 467 · method

```
UhtFunction(UhtHeaderFile headerFile, UhtNamespace namespaceObj, UhtType outer, int lineNumber)
```

Границы Ctags · строки 467–469

```
468 Пустое тело функции.
```

<a id="sym-18730"></a>

## UhtFunction

Source/Programs/Shared/EpicGames.UHT/Types/UhtFunction.cs, строка 476 · method

```
UhtFunction(UhtInputCacheReader reader, UhtType outer)
```

Границы Ctags · строки 476–492

```
478 Записывает в _strippedFunctionName значение reader.ReadOptionalString()
479 Записывает в FunctionFlags значение (EFunctionFlags)reader.ReadUInt64()
480 Записывает в FunctionExportFlags значение (UhtFunctionExportFlags)reader.ReadUInt64()
481 Записывает в FunctionType значение (UhtFunctionType)reader.ReadUInt64()
482 Записывает в MacroLineNumber значение reader.ReadInt32()
483 Записывает в SparseOwningClassName значение reader.ReadOptionalString()
484 Записывает в SparseDelegateName значение reader.ReadOptionalString()
485 Записывает в RPCId значение reader.ReadUInt16()
486 Записывает в RPCResponseId значение reader.ReadUInt16()
487 Записывает в CppImplName значение reader.ReadString()
488 Записывает в CppValidationImplName значение reader.ReadString()
489 Записывает в MarshalAndCallName значение reader.ReadString()
490 Записывает в UnMarshalAndCallName значение reader.ReadString()
491 Записывает в EndpointName значение reader.ReadString()
```

<a id="sym-18731"></a>

## Write

Source/Programs/Shared/EpicGames.UHT/Types/UhtFunction.cs, строка 498 · method

```
Write(UhtInputCacheWriter writer)
```

AST · строки 498–515

```
500 Вызывает base.Write(writer)
501 Вызывает writer.WriteOptionalString(_strippedFunctionName)
502 Вызывает writer.WriteUInt64((ulong)FunctionFlags)
503 Вызывает writer.WriteUInt64((ulong)FunctionExportFlags)
504 Вызывает writer.WriteUInt64((ulong)FunctionType)
505 Вызывает writer.WriteInt32(MacroLineNumber)
506 Вызывает writer.WriteOptionalString(SparseOwningClassName)
507 Вызывает writer.WriteOptionalString(SparseDelegateName)
508 Вызывает writer.WriteUInt16(RPCId)
509 Вызывает writer.WriteUInt16(RPCResponseId)
510 Вызывает writer.WriteString(CppImplName)
511 Вызывает writer.WriteString(CppValidationImplName)
512 Вызывает writer.WriteString(MarshalAndCallName)
513 Вызывает writer.WriteString(UnMarshalAndCallName)
514 Вызывает writer.WriteString(EndpointName)
```

<a id="sym-18732"></a>

## AddChild

Source/Programs/Shared/EpicGames.UHT/Types/UhtFunction.cs, строка 518 · method

```
AddChild(UhtType type)
```

AST · строки 518–536

```
520 Если type is UhtProperty property
522   Если !property.PropertyFlags.HasAnyFlags(EPropertyFlags.Parm)
524     Выбрасывает исключение — throw new UhtIceException("Only properties marked as parameters can be added to functions");
526   Если property.PropertyFlags.HasAnyFlags(EPropertyFlags.ReturnParm) && HasReturnProperty
528     Выбрасывает исключение — throw new UhtIceException("Attempt to set multiple return properties on function");
532 Иначе
533   Выбрасывает исключение — throw new UhtIceException("Invalid type added");
535 Вызывает base.AddChild(type)
```

<a id="sym-18733"></a>

## AppendVerseScopeAndName

Source/Programs/Shared/EpicGames.UHT/Types/UhtFunction.cs, строка 539 · method

```
AppendVerseScopeAndName(StringBuilder builder, UhtVerseNameMode mode)
```

AST · строки 539–550

```
542 Если !FunctionExportFlags.HasAnyFlags(UhtFunctionExportFlags.VerseSuspends)
544   Вызывает base.AppendVerseScopeAndName(builder, mode)
547 Иначе
548   Вызывает AppendVerseName(builder, mode)
```

<a id="sym-18734"></a>

## AppendVerseName

Source/Programs/Shared/EpicGames.UHT/Types/UhtFunction.cs, строка 553 · method

```
AppendVerseName(StringBuilder builder, UhtVerseNameMode mode)
```

AST · строки 553–608

```
555 Объявляет — UhtProperty? returnProperty = ReturnProperty;
556 Объявляет — ReadOnlyMemory<UhtType> parameterProperties = ParameterProperties;
557 Если Session.IsIncompleteReturn(returnProperty)
559   Записывает в parameterProperties значение parameterProperties[..^1]
562 Вызывает builder.Append(VerseName)
563 Если !parameterProperties.IsEmpty
565   Объявляет — bool needsWhereClause = false;
566   Объявляет — bool isFirst = true;
567   Вызывает builder.Append('(')
568   Перебор — foreach (UhtType type in parameterProperties.Span)
570     Если type is UhtProperty property
572       Если !isFirst
574         Вызывает builder.Append(',')
576       Вызывает builder.Append(':').AppendPropertyVerseMangledType(property)
577       Если property.DefaultValueTokens != null || property.PropertyExportFlags.HasAnyFlags(UhtPropertyExportFlags.VerseDefaultValue)
579         Вызывает builder.Append(" = ...")
581       Записывает в isFirst значение false
582       Если !needsWhereClause
584         Записывает в needsWhereClause значение type is UhtObjectPropertyBase objectProperty && objectProperty.CppForm.NeedsWhereClause()
589   Если needsWhereClause
591     Записывает в isFirst значение true
592     Вызывает builder.Append(" where")
593     Перебор — foreach (UhtType type in parameterProperties.Span)
595       Если type is UhtObjectPropertyBase objectProperty && objectProperty.CppForm.NeedsWhereClause()
597         Если !isFirst
599           Вызывает builder.Append(',')
601         Вызывает builder.Append(' ').Append(objectProperty.SourceName)
602         Записывает в isFirst значение false
606   Вызывает builder.Append(')')
```

<a id="sym-18735"></a>

## ResolveSelf

Source/Programs/Shared/EpicGames.UHT/Types/UhtFunction.cs, строка 612 · method

```
ResolveSelf(UhtResolvePhase phase)
```

AST · строки 612–741

```
614 Объявляет — bool results = base.ResolveSelf(phase);
617 Объявляет — bool storeCppDefaultValueInMetaData = FunctionFlags.HasAnyFlags(EFunctionFlags.BlueprintCallable | EFunctionFlags.Exec) || MetaData.ContainsKey("AICallable");
620 Выбор ветви — switch (phase)
621   Операция — { case UhtResolvePhase.Bases: if (FunctionType == UhtFunctionType.Function && Outer is UhtClass outerClass) { // non-static functions in a const class must be const themselves if (outerClass.ClassFlags.HasAnyFlags(EClassFlags.Const)) { FunctionFlags |= EFunctionFlags.Const; } } break; case UhtResolvePhase.Properties: UhtPropertyParser.ResolveChildren(this, GetPropertyParseOptions(false)); if (storeCppDefaultValueInMetaData) { foreach (UhtProperty property in Properties) { if (property.DefaultValueTokens != null) { string key = "CPP_Default_" + property.EngineName; if (!MetaData.ContainsKey(key)) { bool parsed = false; try { // All tokens MUST be consumed from the reader StringBuilder builder = new(); using UhtTokenReplayReaderBorrower borrowedReader = new(property, HeaderFile.Data.Memory, property.DefaultValueTokens.ToArray(), UhtTokenType.EndOfDefault); parsed = property.SanitizeDefaultValue(borrowedReader.Reader, builder) && borrowedReader.Reader.IsEOF; if (parsed) { MetaData.Add(key, builder.ToString()); } } catch (Exception) { // Ignore the exception for now } if (!parsed) { StringView defaultValueText = new(HeaderFile.Data, property.DefaultValueTokens.First().InputStartPos, property.DefaultValueTokens.Last().InputEndPos - property.DefaultValueTokens.First().InputStartPos); property.LogError($"C++ Default parameter not parsed: {property.SourceName} '{defaultValueText}'"); } } } } } break; case UhtResolvePhase.Final: if (Outer is UhtClass classObj) { if (FunctionFlags.HasAnyFlags(EFunctionFlags.Native) && !FunctionExportFlags.HasAnyFlags(UhtFunctionExportFlags.CustomThunk) && CppImplName != SourceName) { if (classObj.TryGetDeclaration(CppImplName, out UhtFoundDeclaration declaration)) { FunctionExportFlags |= UhtFunctionExportFlags.ImplFound; if (declaration.IsVirtual) { FunctionExportFlags |= UhtFunctionExportFlags.ImplVirtual; } } if (classObj.TryGetDeclaration(CppValidationImplName, out declaration)) { FunctionExportFlags |= UhtFunctionExportFlags.ValidationImplFound; if (declaration.IsVirtual) { FunctionExportFlags |= UhtFunctionExportFlags.ValidationImplVirtual; } } } // If the function has already been marked as blueprint pure, don't bother. This is important to being // able to detect interfaces where the value has been specified. if (FunctionType == UhtFunctionType.Function && FunctionExportFlags.HasAnyFlags(UhtFunctionExportFlags.DeclaredConst) && !FunctionFlags.HasAnyFlags(EFunctionFlags.BlueprintPure)) { // @todo: the presence of const and one or more outputs does not guarantee that there are // no side effects. On GCC and clang we could use __attribure__((pure)) or __attribute__((const)) // or we could just rely on the use marking things BlueprintPure. Either way, checking the C++ // const identifier to determine purity is not desirable. We should remove the following logic: // If its a const BlueprintCallable function with some sort of output and is not being marked as an BlueprintPure=false function, mark it as BlueprintPure as well if (HasAnyOutputs && FunctionFlags.HasAnyFlags(EFunctionFlags.BlueprintCallable) && !FunctionExportFlags.HasAnyFlags(UhtFunctionExportFlags.ForceBlueprintImpure)) { FunctionFlags |= EFunctionFlags.BlueprintPure; FunctionExportFlags |= UhtFunctionExportFlags.AutoBlueprintPure; // Disable error for pure being set } } } foreach (UhtType type in Children) { if (type is not UhtProperty property) { continue; } if (property.PropertyFlags.HasExactFlags(EPropertyFlags.OutParm | EPropertyFlags.ReturnParm, EPropertyFlags.OutParm)) { FunctionFlags |= EFunctionFlags.HasOutParms; } // The following code is only performed on functions in a class. if (property is UhtStructProperty structProperty && Outer is UhtClass) { if (structProperty.ScriptStruct.HasDefaults) { FunctionFlags |= EFunctionFlags.HasDefaults; } } } break; }
740 Возвращает results
```

<a id="sym-18736"></a>

## Validate

Source/Programs/Shared/EpicGames.UHT/Types/UhtFunction.cs, строка 746 · method

```
Validate(UhtValidationOptions options)
```

AST · строки 746–1066

```
748 Записывает в options значение base.Validate(options)
750 Вызывает ValidateSpecifierFlags()
752 Если DefineScope.HasAnyFlags(UhtDefineScope.Tests) && Outer is UhtClass && !Outer.DefineScope.HasAnyFlags(UhtDefineScope.Tests)
754   Вызывает this.LogError($"Functions are not supported within a {UhtNames.WithTests} scope.")
758 Объявляет — bool checkForBlueprint = false;
761 Выбор ветви — switch (FunctionType)
762   Операция — { case UhtFunctionType.Function: // Get the outer class - either directly or from partial's Owner class
					UhtClass? outerClass = Outer as UhtClass;
					if (outerClass == null && Outer is UhtPartial partial)
					{
						outerClass = partial.OwnerClass;
					}

					if (FunctionFlags.HasAnyFlags(EFunctionFlags.BlueprintPure) && outerClass != null &&
						outerClass.ClassFlags.HasAnyFlags(EClassFlags.Interface) &&
						!FunctionExportFlags.HasAnyFlags(UhtFunctionExportFlags.AutoBlueprintPure))
					{
						this.LogError("BlueprintPure specifier is not allowed for interface functions");
					}

					// If this function is blueprint callable or blueprint pure, require a category 
					if (FunctionFlags.HasAnyFlags(EFunctionFlags.BlueprintCallable | EFunctionFlags.BlueprintPure))
					{
						bool blueprintAccessor = MetaData.ContainsKey(UhtNames.BlueprintSetter) || MetaData.ContainsKey(UhtNames.BlueprintGetter);
						bool hasMenuCategory = MetaData.ContainsKey(UhtNames.Category);
						bool internalOnly = MetaData.GetBoolean(UhtNames.BlueprintInternalUseOnly);

						if (!hasMenuCategory && !internalOnly && !Deprecated && !blueprintAccessor)
						{
							// To allow for quick iteration, don't enforce the requirement that game functions have to be categorized if (Module.IsPartOfEngine) { this.LogError("An explicit Category specifier is required for Blueprint accessible functions in an Engine module."); } } } // Process the virtual-ness if (FunctionExportFlags.HasAnyFlags(UhtFunctionExportFlags.Virtual)) { // if this is a BlueprintNativeEvent or BlueprintImplementableEvent in an interface, make sure it's not "virtual"
						if (FunctionFlags.HasAnyFlags(EFunctionFlags.BlueprintEvent))
						{
							if (outerClass != null && outerClass.ClassFlags.HasAnyFlags(EClassFlags.Interface))
							{
								this.LogError("BlueprintImplementableEvents in Interfaces must not be declared 'virtual'");
							}

							// if this is a BlueprintNativeEvent, make sure it's not "virtual" else if (FunctionFlags.HasAnyFlags(EFunctionFlags.Native)) { this.LogError("BlueprintNativeEvent functions must be non-virtual."); } else { this.LogWarning("BlueprintImplementableEvents should not be virtual. Use BlueprintNativeEvent instead."); } } } else { // if this is a function in an Interface, it must be marked 'virtual' unless it's an event
						if (outerClass != null && outerClass.ClassFlags.HasAnyFlags(EClassFlags.Interface) && !FunctionFlags.HasAnyFlags(EFunctionFlags.BlueprintEvent))
						{
							this.LogError("Interface functions that are not BlueprintImplementableEvents must be declared 'virtual'");
						}
					}

					// This is a final (prebinding, non-overridable) function
					if (FunctionFlags.HasAnyFlags(EFunctionFlags.Final) || FunctionExportFlags.HasAnyFlags(UhtFunctionExportFlags.Final))
					{
						if (outerClass != null && outerClass.ClassFlags.HasAnyFlags(EClassFlags.Interface))
						{
							this.LogError("Interface functions cannot be declared 'final'");
						}
						else if (FunctionFlags.HasAnyFlags(EFunctionFlags.BlueprintEvent) && !FunctionExportFlags.HasAnyFlags(UhtFunctionExportFlags.AutoFinal))
						{
							this.LogError("Blueprint events cannot be declared 'final'");
						}
					}

					if (FunctionFlags.HasAnyFlags(EFunctionFlags.RequiredAPI) &&
						outerClass != null && outerClass.ClassFlags.HasAnyFlags(EClassFlags.RequiredAPI))
					{
						this.LogError($"API must not be used on methods of a class that is marked with an API itself.");
					}

					// Make sure that blueprint pure functions have some type of output
					if (FunctionFlags.HasAnyFlags(EFunctionFlags.BlueprintPure) && !HasAnyOutputs)
					{
						this.LogError("BlueprintPure specifier is not allowed for functions with no return value and no output parameters.");
					}

					if (FunctionFlags.HasExactFlags(EFunctionFlags.Net | EFunctionFlags.NetRequest | EFunctionFlags.NetResponse, EFunctionFlags.Net) && ReturnProperty != null)
					{
						this.LogError("Replicated functions can't have return values");
					}

					checkForBlueprint = FunctionFlags.HasAnyFlags(EFunctionFlags.BlueprintCallable | EFunctionFlags.BlueprintEvent);

					if (Outer is UhtStruct outerStruct)
					{
						UhtStruct? outerSuperStruct = outerStruct.SuperStruct;
						if (outerSuperStruct != null)
						{
							// We use the engine name as the find option for a caseless compare.
							UhtType? overriddenFunction = outerSuperStruct.FindType(UhtFindOptions.EngineName | UhtFindOptions.Function, SourceName);
							if (overriddenFunction != null)
							{
								// Native function overrides should be done in CPP text, not in a UFUNCTION() declaration (you can't change flags, and it'd otherwise be a burden to keep them identical)
								this.LogError(
									$"Override of UFUNCTION '{SourceName}' in parent '{overriddenFunction.Outer?.SourceName}' cannot have a UFUNCTION() declaration above it; it will use the same parameters as the original declaration.");
							}
						}
					}

					// Make sure that the replication flags set on an overridden function match the parent function
					UhtFunction? superFunction = SuperFunction;
					if (superFunction != null)
					{
						if ((FunctionFlags & EFunctionFlags.NetFuncFlags) != (superFunction.FunctionFlags & EFunctionFlags.NetFuncFlags))
						{
							this.LogError($"Overridden function '{SourceName}' cannot specify different replication flags when overriding a function.");
						}
					}

					// if this function is an RPC in state scope, verify that it is an override
					// this is required because the networking code only checks the class for RPCs when initializing network data, not any states within it
					if (FunctionFlags.HasAnyFlags(EFunctionFlags.Net) && superFunction == null && Outer is not UhtClass)
					{
						this.LogError($"Function '{SourceName}' base implementation of RPCs cannot be in a state. Add a stub outside state scope.");
					}

					// Check implemented RPC functions
					if (CppImplName != EngineName &&
						!FunctionExportFlags.HasAnyFlags(UhtFunctionExportFlags.CustomThunk) &&
						outerClass!.GeneratedCodeVersion > EGeneratedCodeVersion.V1)
					{
						bool isNative = FunctionFlags.HasAnyFlags(EFunctionFlags.Native);
						bool isNet = FunctionFlags.HasAnyFlags(EFunctionFlags.Net);
						bool isNetValidate = FunctionFlags.HasAnyFlags(EFunctionFlags.NetValidate);
						bool isNetResponse = FunctionFlags.HasAnyFlags(EFunctionFlags.NetResponse);
						bool isBlueprintEvent = FunctionFlags.HasAnyFlags(EFunctionFlags.BlueprintEvent);

						bool needsImplementation = (isNet && !isNetResponse) || isBlueprintEvent || isNative;
						bool needsValidate = (isNative || isNet) && !isNetResponse && isNetValidate;

						bool hasImplementation = FunctionExportFlags.HasAnyFlags(UhtFunctionExportFlags.ImplFound);
						bool hasValidate = FunctionExportFlags.HasAnyFlags(UhtFunctionExportFlags.ValidationImplFound);
						bool hasVirtualImplementation = FunctionExportFlags.HasAnyFlags(UhtFunctionExportFlags.ImplVirtual);
						bool hasVirtualValidate = FunctionExportFlags.HasAnyFlags(UhtFunctionExportFlags.ValidationImplVirtual);

						if (needsImplementation || needsValidate)
						{
							// Check if functions are missing.
							if (needsImplementation && !hasImplementation)
							{
								LogRpcFunctionError(false, CppImplName);
							}

							if (needsValidate && !hasValidate)
							{
								LogRpcFunctionError(false, CppValidationImplName);
							}

							// If all needed functions are declared, check if they have virtual specifiers.
							if (needsImplementation && hasImplementation && !hasVirtualImplementation)
							{
								LogRpcFunctionError(true, CppImplName);
							}

							if (needsValidate && hasValidate && !hasVirtualValidate)
							{
								LogRpcFunctionError(true, CppValidationImplName);
							}
						}
					}

					// Validate field notify
					if (FunctionExportFlags.HasAnyFlags(UhtFunctionExportFlags.FieldNotify))
					{
						if (outerClass == null)
						{
							this.LogError($"FieldNofity function '{SourceName}' are only valid as UClass member function.");
						}

						if (ParameterProperties.Length != 0)
						{
							this.LogError($"FieldNotify function '{SourceName}' must not have parameters.");
						}

						if (ReturnProperty == null)
						{
							this.LogError($"FieldNotify function '{SourceName}' must return a value.");
						}

						if (FunctionFlags.HasAnyFlags(EFunctionFlags.Event))
						{
							this.LogError($"FieldNotify function '{SourceName}' cannot be a blueprint event.");
						}

						if (!FunctionFlags.HasAnyFlags(EFunctionFlags.BlueprintPure))
						{
							this.LogError($"FieldNotify function '{SourceName}' must be pure.");
						}
					}

					// Verse validations
					if (IsVerseField)
					{
						if (FunctionExportFlags.HasAnyFlags(UhtFunctionExportFlags.VerseDecides))
						{
							UhtProperty? returnProperty = ReturnProperty;
							if (returnProperty == null || returnProperty is not UhtOptionalProperty)
							{
								this.LogError($"Verse function '{SourceName}' marked as 'decides' must have a 'TOptional<...>' return value");
							}
						}

						if (Outer is UhtClass parent && !parent.IsVerseField)
						{
							this.LogError($"Function '{SourceName}' is marked as a Verse function but appears in a class that isn't a Verse class");
						}

						if (!FunctionExportFlags.HasAnyFlags(UhtFunctionExportFlags.VerseNativeCallable | UhtFunctionExportFlags.VerseCallable))
						{
							this.LogError($"Verse function '{SourceName}' must either be marked as NativeCallable or VerseCallable");
						}

						if (GetVerseScopeAndName(UhtVerseNameMode.Default) == SourceName)
						{
							this.LogError($"Verse function '{SourceName}' has the same name as the Verse generated name.  Change the source name and then specify the name in the UFUNCTION attributes");
						}
					}
					break;

				case UhtFunctionType.Delegate:
				case UhtFunctionType.SparseDelegate:

					// Check for shadowing if requested
					if (options.HasAnyFlags(UhtValidationOptions.Shadowing))
					{
						UhtType? existing = Outer!.FindType(UhtFindOptions.DelegateFunction | UhtFindOptions.EngineName | UhtFindOptions.SelfOnly, EngineName);
						if (existing != null && existing != this)
						{
							this.LogError($"Can't override delegate signature function '{SourceName}'"); } } // Disable shadow checks for delegates options &= ~UhtValidationOptions.Shadowing; break; }
1016 Объявляет — UhtType? existingType = Outer!.FindType(UhtFindOptions.Function | UhtFindOptions.EngineName | UhtFindOptions.SelfOnly, EngineName);
1017 Если existingType != null && existingType != this
1019   Вызывает this.LogError($"'{EngineName}' conflicts with '{existingType.FullName}'")
1023 Перебор — foreach (UhtType type in Children)
1025   Если type is UhtProperty property
1030     Если !property.PropertyFlags.HasAnyFlags(EPropertyFlags.ConstParm) && property.MustBeConstArgument(out UhtType? errorType)
1032       Если property.PropertyFlags.HasAnyFlags(EPropertyFlags.ReturnParm)
1034         Вызывает property.LogError($"Return value must be 'const' since '{errorType.SourceName}' is marked 'const'")
1037       Иначе
1038         Вызывает property.LogError($"Argument '{property.SourceName}' must be 'const' since '{errorType.SourceName}' is marked 'const'")
1043     Если checkForBlueprint
1045       Если property.IsStaticArray
1047         Вызывает this.LogError($"Static array cannot be exposed to blueprint. Function: {SourceName} Parameter {property.SourceName}")
1049       Если !property.PropertyCaps.HasAnyFlags(UhtPropertyCaps.IsParameterSupportedByBlueprint)
1051         Вызывает this.LogError($"Type '{property.GetUserFacingDecl()}' is not supported by blueprint. Function:  {SourceName} Parameter {property.SourceName}")
1057 Если !Deprecated
1059   Обновляет options операцией |= с UhtValidationOptions.Deprecated
1062 Иначе
1063   Обновляет options операцией &= с ~UhtValidationOptions.Deprecated
1065 Возвращает options
```

<a id="sym-18737"></a>

## LogRpcFunctionError

Source/Programs/Shared/EpicGames.UHT/Types/UhtFunction.cs, строка 1068 · method

```
LogRpcFunctionError(bool virtualError, string functionName)
```

AST · строки 1068–1142

```
1070 Объявляет — StringBuilder builder = new();
1072 Если virtualError
1074   Вызывает builder.Append("Declared function \"")
1077 Иначе
1078   Вызывает builder.Append($"Function {SourceName} was marked as ")
1079   Если FunctionFlags.HasAnyFlags(EFunctionFlags.Native)
1081     Вызывает builder.Append("Native, ")
1083   Если FunctionFlags.HasAnyFlags(EFunctionFlags.Net)
1085     Вызывает builder.Append("Net, ")
1087   Если FunctionFlags.HasAnyFlags(EFunctionFlags.BlueprintEvent)
1089     Вызывает builder.Append("BlueprintEvent, ")
1091   Если FunctionFlags.HasAnyFlags(EFunctionFlags.NetValidate)
1093     Вызывает builder.Append("NetValidate, ")
1095   Обновляет builder.Length операцией -= с 2
1096   Вызывает builder.Append(". Declare function \"virtual ")
1099 Объявляет — UhtProperty? returnType = ReturnProperty;
1100 Если returnType != null
1102   Вызывает builder.AppendPropertyText(returnType, UhtPropertyTextType.EventFunctionArgOrRetVal)
1103   Вызывает builder.Append(' ')
1106 Иначе
1107   Вызывает builder.Append("void ")
1110 Вызывает builder.Append(Outer!.SourceName).Append("::").Append(functionName).Append('(')
1112 Объявляет — bool first = true;
1113 Перебор — foreach (UhtType property in ParameterProperties.Span)
1115   Объявляет — UhtProperty? arg = property as UhtProperty;
1116   Если arg != null
1118     Если !first
1120       Вызывает builder.Append(", ")
1122     Записывает в first значение false
1123     Вызывает builder.AppendFullDecl(arg, UhtPropertyTextType.EventFunctionArgOrRetVal, true)
1127 Вызывает builder.Append(')')
1128 Если FunctionFlags.HasAnyFlags(EFunctionFlags.Const)
1130   Вызывает builder.Append(" const")
1133 Если virtualError
1135   Вызывает builder.Append("\" is not marked as virtual.")
1138 Иначе
1139   Вызывает builder.Append('\"')
1141 Вызывает this.LogError(builder.ToString())
```

<a id="sym-18738"></a>

## ValidateSpecifierFlags

Source/Programs/Shared/EpicGames.UHT/Types/UhtFunction.cs, строка 1144 · method

```
ValidateSpecifierFlags()
```

AST · строки 1144–1194

```
1146 Если FunctionFlags.HasAnyFlags(EFunctionFlags.Net)
1148   Если FunctionFlags.HasAnyFlags(EFunctionFlags.BlueprintEvent | EFunctionFlags.Exec)
1150     Вызывает this.LogError("Replicated functions can not be blueprint events or exec")
1153   Объявляет — bool isNetService = FunctionFlags.HasAnyFlags(EFunctionFlags.NetRequest | EFunctionFlags.NetResponse);
1154   Объявляет — bool isNetReliable = FunctionFlags.HasAnyFlags(EFunctionFlags.NetReliable);
1156   Если FunctionFlags.HasAnyFlags(EFunctionFlags.Static)
1158     Вызывает this.LogError("Static functions can't be replicated")
1161   Если !isNetReliable && !FunctionExportFlags.HasAnyFlags(UhtFunctionExportFlags.Unreliable) && !isNetService
1163     Вызывает this.LogError("Replicated function: 'reliable' or 'unreliable' is required")
1166   Если isNetReliable && FunctionExportFlags.HasAnyFlags(UhtFunctionExportFlags.Unreliable) && !isNetService
1168     Вызывает this.LogError("'reliable' and 'unreliable' are mutually exclusive")
1171 Иначе
1171   Если FunctionFlags.HasAnyFlags(EFunctionFlags.NetReliable)
1173     Вызывает this.LogError("'reliable' specified without 'client' or 'server'")
1175   Иначе
1175     Если FunctionExportFlags.HasAnyFlags(UhtFunctionExportFlags.Unreliable)
1177       Вызывает this.LogError("'unreliable' specified without 'client' or 'server'")
1180 Если FunctionExportFlags.HasAnyFlags(UhtFunctionExportFlags.SealedEvent) && !FunctionFlags.HasAnyFlags(EFunctionFlags.Event)
1182   Вызывает this.LogError("SealedEvent may only be used on events")
1185 Если FunctionExportFlags.HasAnyFlags(UhtFunctionExportFlags.SealedEvent) && FunctionFlags.HasAnyFlags(EFunctionFlags.BlueprintEvent)
1187   Вызывает this.LogError("SealedEvent cannot be used on Blueprint events")
1190 Если FunctionExportFlags.HasAnyFlags(UhtFunctionExportFlags.ForceBlueprintImpure) && FunctionFlags.HasAnyFlags(EFunctionFlags.BlueprintPure)
1192   Вызывает this.LogError("BlueprintPure (or BlueprintPure=true) and BlueprintPure=false should not both appear on the same function, they are mutually exclusive")
```

<a id="sym-18739"></a>

## ValidateDocumentationPolicy

Source/Programs/Shared/EpicGames.UHT/Types/UhtFunction.cs, строка 1197 · method

```
ValidateDocumentationPolicy(UhtDocumentationPolicy policy)
```

AST · строки 1197–1277

```
1199 Если FunctionType != UhtFunctionType.Function
1201   Завершает вызов без значения
1205 Объявляет — UhtClass? outerClass = Outer as UhtClass;
1206 Если outerClass == null && Outer is UhtPartial partial
1208   Записывает в outerClass значение partial.OwnerClass
1211 Если policy.FunctionToolTipsRequired
1213   Если !MetaData.ContainsKey(UhtNames.ToolTip)
1215     Вызывает this.LogError($"Function '{outerClass?.SourceName}::{SourceName}' does not provide a tooltip / comment (DocumentationPolicy).")
1219 Если policy.ParameterToolTipsRequired
1221   Если !MetaData.ContainsKey(UhtNames.Comment)
1223     Вызывает this.LogError($"Function '{outerClass?.SourceName}::{SourceName}' does not provide a comment (DocumentationPolicy).")
1226   Объявляет — Dictionary<StringView, StringView> paramToolTips = GetParameterToolTipsFromFunctionComment(MetaData.GetValueOrDefault(UhtNames.Comment));
1227   Объявляет — bool hasAnyParamToolTips = paramToolTips.Count > 1 || (paramToolTips.Count == 1 && !paramToolTips.ContainsKey(UhtNames.ReturnValue));
1230   Если hasAnyParamToolTips
1233     Объявляет — HashSet<StringView> existingFields = new(StringViewComparer.OrdinalIgnoreCase);
1234     Перебор — foreach (UhtType parameter in ParameterProperties.Span)
1236       Вызывает existingFields.Add(parameter.SourceName)
1237       Если !paramToolTips.ContainsKey(parameter.SourceName)
1239         Вызывает this.LogError($"Function '{outerClass?.SourceName}::{SourceName}' doesn't provide a tooltip for parameter '{parameter.SourceName}' (DocumentationPolicy).")
1244     Перебор — foreach (KeyValuePair<StringView, StringView> kvp in paramToolTips)
1246       Если kvp.Key == UhtNames.ReturnValue
1248         Переходит к следующей итерации — continue;
1251       Если !existingFields.Contains(kvp.Key)
1253         Вызывает this.LogError($"Function '{outerClass?.SourceName}::{SourceName}' provides a tooltip for an unknown parameter '{kvp.Key}'")
1258     Объявляет — Dictionary<StringView, StringView> toolTipToParam = new(StringViewComparer.OrdinalIgnoreCase);
1259     Перебор — foreach (KeyValuePair<StringView, StringView> kvp in paramToolTips)
1261       Если kvp.Key == UhtNames.ReturnValue
1263         Переходит к следующей итерации — continue;
1266       Если toolTipToParam.TryGetValue(kvp.Value, out StringView existing)
1268         Вызывает this.LogError($"Function '{outerClass?.SourceName}::{SourceName}' uses identical tooltips for parameters '{kvp.Key}' and '{existing}' (DocumentationPolicy).")
1271       Иначе
1272         Вызывает toolTipToParam.Add(kvp.Value, kvp.Key)
```

<a id="sym-18740"></a>

## AddParameterToolTip

Source/Programs/Shared/EpicGames.UHT/Types/UhtFunction.cs, строка 1285 · method

```
AddParameterToolTip(StringView name, StringView text, Dictionary<StringView, StringView> paramMap)
```

AST · строки 1285–1288

```
1287 Вызывает paramMap.TryAdd(name, new StringView(UhtFCString.TabsToSpaces(text.Memory.Trim(), 4, false)))
```

<a id="sym-18741"></a>

## AddParameterToolTip

Source/Programs/Shared/EpicGames.UHT/Types/UhtFunction.cs, строка 1295 · method

```
AddParameterToolTip(StringView text, Dictionary<StringView, StringView> paramMap)
```

AST · строки 1295–1303

```
1297 Объявляет — ReadOnlyMemory<char> trimmed = text.Memory.Trim();
1298 Объявляет — int nameEnd = trimmed.Span.IndexOf(' ');
1299 Если nameEnd >= 0
1301   Вызывает AddParameterToolTip(new StringView(trimmed, 0, nameEnd), new StringView(trimmed, nameEnd + 1), paramMap)
```

<a id="sym-18742"></a>

## GetParameterToolTipsFromFunctionComment

Source/Programs/Shared/EpicGames.UHT/Types/UhtFunction.cs, строка 1310 · method

```
GetParameterToolTipsFromFunctionComment(StringView input)
```

AST · строки 1310–1351

```
1312 Объявляет — const string ParamTag = "@param";
1313 Объявляет — const string ReturnTag = "@return";
1315 Объявляет — Dictionary<StringView, StringView> paramMap = new(StringViewComparer.OrdinalIgnoreCase);
1318 Цикл с условием — while (input.Length > 0)
1322   Объявляет — StringView line = input;
1323   Объявляет — int lineEnd = input.Span.IndexOf('\n');
1324   Если lineEnd >= 0
1326     Записывает в line значение new StringView(input, 0, lineEnd)
1327     Записывает в input значение new StringView(input, lineEnd + 1)
1330   Иначе
1331     Записывает в input значение new StringView()
1335   Объявляет — int paramStart = line.Span.IndexOf(ParamTag, StringComparison.OrdinalIgnoreCase);
1336   Если paramStart >= 0
1338     Вызывает AddParameterToolTip(new StringView(line, paramStart + ParamTag.Length), paramMap)
1339     Переходит к следующей итерации — continue;
1343   Записывает в paramStart значение line.Span.IndexOf(ReturnTag, StringComparison.OrdinalIgnoreCase)
1344   Если paramStart >= 0
1346     Вызывает AddParameterToolTip(new StringView(UhtNames.ReturnValue), new StringView(line, paramStart + ReturnTag.Length), paramMap)
1350 Возвращает paramMap
```

<a id="sym-18743"></a>

## CollectReferences

Source/Programs/Shared/EpicGames.UHT/Types/UhtFunction.cs, строка 1355 · method

```
CollectReferences(IUhtReferenceCollector collector)
```

AST · строки 1355–1386

```
1357 Если FunctionType != UhtFunctionType.Function
1359   Вызывает collector.AddExportType(this)
1360   Вызывает collector.AddSingleton(this)
1361   Вызывает collector.AddDeclaration(this, UhtSingletonType.Registered)
1362   Вызывает collector.AddObjectReference(this, UhtSingletonType.Registered)
1363   Вызывает collector.AddObjectReference(Package, UhtSingletonType.Registered)
1365 Перебор — foreach (UhtType child in Children)
1367   Вызывает child.CollectReferences(collector)
1370 Выбор ветви — switch (FunctionType)
1371   Операция — { case UhtFunctionType.Function: collector.AddObjectReference(Session.UFunction, UhtSingletonType.ConstInit); collector.AddObjectReference(this, UhtSingletonType.ConstInit); collector.AddObjectReference(Package, UhtSingletonType.ConstInit); break; case UhtFunctionType.Delegate: collector.AddObjectReference(Session.UDelegateFunction, UhtSingletonType.ConstInit); break; case UhtFunctionType.SparseDelegate: collector.AddObjectReference(Session.USparseDelegateFunction, UhtSingletonType.ConstInit); break; default: break; }
```

<a id="sym-18744"></a>

## GetPropertyParseOptions

Source/Programs/Shared/EpicGames.UHT/Types/UhtFunction.cs, строка 1394 · method

```
GetPropertyParseOptions(bool returnValue)
```

AST · строки 1394–1414

```
1396 Выбор ветви — switch (FunctionType)
1397   Операция — { case UhtFunctionType.Delegate: case UhtFunctionType.SparseDelegate: return (returnValue ? UhtPropertyParseOptions.None : UhtPropertyParseOptions.CommaSeparatedName) | UhtPropertyParseOptions.DontAddReturn; case UhtFunctionType.Function: UhtPropertyParseOptions options = UhtPropertyParseOptions.DontAddReturn; // Fetch the function name options |= returnValue ? UhtPropertyParseOptions.FunctionNameIncluded : UhtPropertyParseOptions.NameIncluded; if (FunctionFlags.HasAllFlags(EFunctionFlags.BlueprintEvent | EFunctionFlags.Native)) { options |= UhtPropertyParseOptions.NoAutoConst; } return options; default: throw new UhtIceException("Unknown enumeration value"); }
```

<a id="sym-18745"></a>

## HasAnyFlags

Source/Programs/Shared/EpicGames.UHT/Types/UhtHeaderFile.cs, строка 72 · method

```
HasAnyFlags(this UhtHeaderFileExportFlags inFlags, UhtHeaderFileExportFlags testFlags)
```

AST · строки 72–75

```
74 Возвращает (inFlags & testFlags) != 0
```

<a id="sym-18746"></a>

## HasAllFlags

Source/Programs/Shared/EpicGames.UHT/Types/UhtHeaderFile.cs, строка 83 · method

```
HasAllFlags(this UhtHeaderFileExportFlags inFlags, UhtHeaderFileExportFlags testFlags)
```

AST · строки 83–86

```
85 Возвращает (inFlags & testFlags) == testFlags
```

<a id="sym-18747"></a>

## HasExactFlags

Source/Programs/Shared/EpicGames.UHT/Types/UhtHeaderFile.cs, строка 95 · method

```
HasExactFlags(this UhtHeaderFileExportFlags inFlags, UhtHeaderFileExportFlags testFlags, UhtHeaderFileExportFlags matchFlags)
```

AST · строки 95–98

```
97 Возвращает (inFlags & testFlags) == matchFlags
```

<a id="sym-18748"></a>

## ToString

Source/Programs/Shared/EpicGames.UHT/Types/UhtHeaderFile.cs, строка 218 · method

```
ToString()
```

AST · строки 218–218

```
218 Возвращает FilePath
```

<a id="sym-18749"></a>

## UhtHeaderFile

Source/Programs/Shared/EpicGames.UHT/Types/UhtHeaderFile.cs, строка 262 · method

```
UhtHeaderFile(UhtModule module, string path)
```

Границы Ctags · строки 262–273

```
264 Записывает в Module значение module
265 Записывает в References значение new UhtReferenceCollector(module)
266 Записывает в HeaderFileTypeIndex значение Session.GetNextHeaderFileTypeIndex()
267 Записывает в _messageSite значение new UhtSimpleMessageSite(Session)
268 Записывает в _sourceFile значение new UhtSourceFile(Session, path)
269 Записывает в _messageSite.MessageSource значение _sourceFile
270 Записывает в FileNameWithoutExtension значение Path.GetFileNameWithoutExtension(_sourceFile.FilePath)
271 Записывает в GeneratedHeaderFileName значение FileNameWithoutExtension + ".generated.h"
272 Записывает в IsNoExportTypes значение String.Equals(_sourceFile.FileName, "NoExportTypes", StringComparison.OrdinalIgnoreCase)
```

<a id="sym-18750"></a>

## Read

Source/Programs/Shared/EpicGames.UHT/Types/UhtHeaderFile.cs, строка 278 · method

```
Read()
```

AST · строки 278–287

```
280 Вызывает Reset()
281 Если !IsNoExportTypes && Session.NoExportTypesHeader != null
283   Вызывает AddReferencedHeader(Session.NoExportTypesHeader, UhtHeaderReferenceType.Passive)
285 Вызывает _sourceFile.Read()
286 Вызывает Session.FilesRead.Increment()
```

<a id="sym-18751"></a>

## ReadFromCache

Source/Programs/Shared/EpicGames.UHT/Types/UhtHeaderFile.cs, строка 292 · method

```
ReadFromCache()
```

AST · строки 292–327

```
294 Вызывает Reset()
295 Объявляет — FileItem headerFile = FileItem.GetItemByFileReference(new FileReference(_sourceFile.FilePath));
296 Записывает в WasCached значение Module.TryGetCachedInput(_sourceFile.FilePath, out UhtInputCacheEntry entry)
297 Если WasCached
299   Если headerFile.LastWriteTimeUtc > entry.LastWriteTimeUtc
301     Записывает в WasCached значение false
304   Иначе
305     Записывает в InputCacheEntry значение entry
309 Если WasCached
311   Защищённый блок — try
313     Объявляет — using UhtInputCacheReader reader = new(this, entry);
314     Вызывает reader.ReadHeader()
315     Вызывает Session.FilesCacheRead.Increment()
317     Обработчик исключения — catch (Exception ex)
319       Вызывает Session.FilesCacheReadErrors.Increment()
320       Вызывает Session.Logger.LogInformation(ex, "File {FileName} failed to deserialize from input cache: {Message}", _sourceFile.FilePath, ex.Message)
324 Иначе
325   Записывает в InputCacheEntry значение new() { LastWriteTimeUtc = headerFile.LastWriteTimeUtc }
```

<a id="sym-18752"></a>

## AddReferencedHeader

Source/Programs/Shared/EpicGames.UHT/Types/UhtHeaderFile.cs, строка 334 · method

```
AddReferencedHeader(string id, UhtHeaderReferenceType referenceType)
```

AST · строки 334–344

```
336 Объявляет — UhtHeaderFile? headerFile = FindHeaderFile(id);
340 Если headerFile != null && headerFile.ModuleRelativeFilePath.EndsWith(id, StringComparison.Ordinal)
342   Вызывает AddReferencedHeader(headerFile, referenceType)
```

<a id="sym-18753"></a>

## AddReferencedHeader

Source/Programs/Shared/EpicGames.UHT/Types/UhtHeaderFile.cs, строка 350 · method

```
AddReferencedHeader(UhtType type)
```

AST · строки 350–353

```
352 Вызывает AddReferencedHeader(type.HeaderFile, UhtHeaderReferenceType.Passive)
```

<a id="sym-18754"></a>

## AddReferencedHeader

Source/Programs/Shared/EpicGames.UHT/Types/UhtHeaderFile.cs, строка 360 · method

```
AddReferencedHeader(UhtHeaderFile headerFile, UhtHeaderReferenceType referenceType)
```

AST · строки 360–392

```
364 Если referenceType != UhtHeaderReferenceType.Include && headerFile == this
366   Завершает вызов без значения
369 Под блокировкой — lock (_referencedHeaders)
372   Перебор — foreach (UhtHeaderFile reference in _referencedHeaders)
374     Если reference == headerFile
376       Завершает вызов без значения
382   Если headerFile.Module == Module
384     Обновляет headerFile.HeaderFileExportFlags операцией |= с UhtHeaderFileExportFlags.Referenced
386   Вызывает _referencedHeaders.Add(headerFile)
387   Если referenceType == UhtHeaderReferenceType.Include
389     Вызывает IncludedHeaders.Add(headerFile)
```

<a id="sym-18755"></a>

## Write

Source/Programs/Shared/EpicGames.UHT/Types/UhtHeaderFile.cs, строка 422 · method

```
Write(UhtInputCacheWriter writer)
```

AST · строки 422–428

```
424 Вызывает writer.WriteString(Data.Span)
425 Вызывает writer.WriteUInt64((ulong)HeaderFileExportFlags)
426 Вызывает writer.WriteVariableLengthArray(_referencedHeaders, (writer, x) => writer.WriteString(x.FilePath))
427 Вызывает writer.WriteVariableLengthArray(IncludedHeaders, (writer, x) => writer.WriteString(x.FilePath))
```

<a id="sym-18756"></a>

## Read

Source/Programs/Shared/EpicGames.UHT/Types/UhtHeaderFile.cs, строка 434 · method

```
Read(UhtInputCacheReader reader)
```

AST · строки 434–441

```
436 Объявляет — string source = reader.ReadString();
437 Вызывает _sourceFile.SetSource(source)
438 Записывает в HeaderFileExportFlags значение (UhtHeaderFileExportFlags)reader.ReadUInt64()
439 Вызывает ReadHeaderFiles(reader, _referencedHeaders)
440 Вызывает ReadHeaderFiles(reader, IncludedHeaders)
```

<a id="sym-18757"></a>

## AddChild

Source/Programs/Shared/EpicGames.UHT/Types/UhtHeaderFile.cs, строка 447 · method

```
AddChild(UhtType child)
```

AST · строки 447–450

```
449 Вызывает _children.Add(child)
```

<a id="sym-18758"></a>

## Resolve

Source/Programs/Shared/EpicGames.UHT/Types/UhtHeaderFile.cs, строка 456 · method

```
Resolve(UhtResolvePhase resolvePhase)
```

AST · строки 456–475

```
461 Если Session.EnableInputCacheRead && resolvePhase == UhtResolvePhase.InvalidCheck
463   Перебор — foreach (UhtHeaderFile headerFile in _referencedHeaders)
467     Если headerFile.Module == Module
469       Обновляет headerFile.HeaderFileExportFlags операцией |= с UhtHeaderFileExportFlags.Referenced
474 Вызывает UhtType.ResolveChildren(_children, resolvePhase)
```

<a id="sym-18759"></a>

## BindSuperAndBases

Source/Programs/Shared/EpicGames.UHT/Types/UhtHeaderFile.cs, строка 480 · method

```
BindSuperAndBases()
```

AST · строки 480–486

```
482 Перебор — foreach (UhtType child in Children)
484   Вызывает child.BindSuperAndBases()
```

<a id="sym-18760"></a>

## Validate

Source/Programs/Shared/EpicGames.UHT/Types/UhtHeaderFile.cs, строка 493 · method

```
Validate(UhtValidationOptions options)
```

AST · строки 493–555

```
495 Обновляет options операцией |= с UhtValidationOptions.Shadowing
497 Объявляет — Dictionary<int, UhtFunction> usedRPCIds = [];
498 Объявляет — Dictionary<int, UhtFunction> rpcsNeedingHookup = [];
499 Перебор — foreach (UhtType type in Children)
501   Если type is UhtClass classObj
503     Перебор — foreach (UhtType child in classObj.Children)
505       Если child is UhtFunction function
507         Если function.FunctionType != UhtFunctionType.Function || !function.FunctionFlags.HasAnyFlags(EFunctionFlags.Net)
509           Переходит к следующей итерации — continue;
512         Если function.RPCId > 0
514           Если usedRPCIds.TryGetValue(function.RPCId, out UhtFunction? existingFunc)
516             Вызывает function.LogError($"Function {existingFunc.SourceName} already uses identifier {function.RPCId}")
519           Иначе
520             Вызывает usedRPCIds.Add(function.RPCId, function)
523           Если function.FunctionFlags.HasAnyFlags(EFunctionFlags.NetResponse)
526             Вызывает rpcsNeedingHookup.Remove(function.RPCId)
530         Если function.RPCResponseId > 0 && function.EndpointName != "JSBridge"
533           Если !usedRPCIds.ContainsKey(function.RPCResponseId)
535             Вызывает rpcsNeedingHookup.Add(function.RPCResponseId, function)
543 Если rpcsNeedingHookup.Count > 0
545   Перебор — foreach (KeyValuePair<int, UhtFunction> kvp in rpcsNeedingHookup)
547     Вызывает kvp.Value.LogError($"Request function '{kvp.Value.SourceName}' is missing a response function with the id of '{kvp.Key}'")
551 Перебор — foreach (UhtType child in Children)
553   Вызывает UhtType.ValidateType(child, options)
```

<a id="sym-18761"></a>

## CollectReferences

Source/Programs/Shared/EpicGames.UHT/Types/UhtHeaderFile.cs, строка 560 · method

```
CollectReferences()
```

AST · строки 560–570

```
562 Перебор — foreach (UhtType child in Children)
564   Вызывает child.CollectReferences(References)
566 Перебор — foreach (UhtHeaderFile refHeaderFile in References.ReferencedHeaders)
568   Вызывает AddReferencedHeader(refHeaderFile, UhtHeaderReferenceType.Passive)
```

<a id="sym-18762"></a>

## Reset

Source/Programs/Shared/EpicGames.UHT/Types/UhtHeaderFile.cs, строка 572 · method

```
Reset()
```

AST · строки 572–577

```
574 Записывает в HeaderFileExportFlags значение UhtHeaderFileExportFlags.None
575 Вызывает _referencedHeaders.Clear()
576 Вызывает IncludedHeaders.Clear()
```

<a id="sym-18763"></a>

## FindHeaderFile

Source/Programs/Shared/EpicGames.UHT/Types/UhtHeaderFile.cs, строка 579 · method

```
FindHeaderFile(string filePath)
```

AST · строки 579–583

```
581 Объявляет — string shortPath = Path.GetFileName(filePath);
582 Возвращает Session.FindHeaderFile(shortPath)
```

<a id="sym-18764"></a>

## ReadHeaderFiles

Source/Programs/Shared/EpicGames.UHT/Types/UhtHeaderFile.cs, строка 585 · method

```
ReadHeaderFiles(UhtInputCacheReader reader, List<UhtHeaderFile> output)
```

AST · строки 585–595

```
587 Объявляет — List<UhtHeaderFile?> list = reader.ReadList<UhtHeaderFile?>((reader) => FindHeaderFile(reader.ReadString()));
588 Перебор — foreach (UhtHeaderFile? headerFile in list)
590   Если headerFile != null
592     Вызывает output.Add(headerFile)
```

<a id="sym-18765"></a>

## UhtManifestFile

Source/Programs/Shared/EpicGames.UHT/Types/UhtManifestFile.cs, строка 40 · method

```
UhtManifestFile(UhtSession session, string filePath)
```

Границы Ctags · строки 40–43

```
42 Записывает в _sourceFile значение new UhtSourceFile(session, filePath)
```

<a id="sym-18766"></a>

## Read

Source/Programs/Shared/EpicGames.UHT/Types/UhtManifestFile.cs, строка 48 · method

```
Read()
```

AST · строки 48–52

```
50 Вызывает _sourceFile.Read()
51 Записывает в Manifest значение JsonSerializer.Deserialize<UHTManifest>(_sourceFile.Data.ToString())
```

<a id="sym-18767"></a>

## GetMetaDataKey

Source/Programs/Shared/EpicGames.UHT/Types/UhtMetaData.cs, строка 25 · method

```
GetMetaDataKey(string name, int nameIndex)
```

Комментарий исходника

```
<summary>
Convert a name and index into a full meta data name
</summary>
<param name="name">Base name of the meta data</param>
<param name="nameIndex">Index of the meta data.  -1 for the root object.</param>
<returns>Complete meta data key name</returns>
```

<a id="sym-18768"></a>

## UhtMetaDataKey

Source/Programs/Shared/EpicGames.UHT/Types/UhtMetaData.cs, строка 49 · method

```
UhtMetaDataKey(string name, int index = UhtMetaData.IndexNone)
```

Границы Ctags · строки 49–53

```
51 Записывает в Name значение name
52 Записывает в Index значение index
```

<a id="sym-18769"></a>

## UhtMetaDataKey

Source/Programs/Shared/EpicGames.UHT/Types/UhtMetaData.cs, строка 59 · method

```
UhtMetaDataKey(UhtInputCacheReader reader)
```

Границы Ctags · строки 59–63

```
61 Записывает в Name значение reader.ReadString()
62 Записывает в Index значение reader.ReadInt32()
```

<a id="sym-18770"></a>

## Write

Source/Programs/Shared/EpicGames.UHT/Types/UhtMetaData.cs, строка 69 · method

```
Write(UhtInputCacheWriter writer)
```

AST · строки 69–73

```
71 Вызывает writer.WriteString(Name)
72 Вызывает writer.WriteInt32(Index)
```

<a id="sym-18771"></a>

## ToString

Source/Programs/Shared/EpicGames.UHT/Types/UhtMetaData.cs, строка 79 · method

```
ToString()
```

AST · строки 79–89

```
81 Если Index == UhtMetaData.IndexNone
83   Возвращает Name.ToString()
86 Иначе
87   Возвращает $"{Name}:{Index}"
```

<a id="sym-18772"></a>

## Compare

Source/Programs/Shared/EpicGames.UHT/Types/UhtMetaData.cs, строка 103 · method

```
Compare([AllowNull] UhtMetaDataKey x, [AllowNull] UhtMetaDataKey y)
```

AST · строки 103–114

```
105 Если x.Index < y.Index
107   Возвращает -1
109 Иначе
109   Если x.Index > y.Index
111     Возвращает 1
113 Возвращает String.Compare(x.Name, y.Name, StringComparison.OrdinalIgnoreCase)
```

<a id="sym-18773"></a>

## Equals

Source/Programs/Shared/EpicGames.UHT/Types/UhtMetaData.cs, строка 122 · method

```
Equals([AllowNull] UhtMetaDataKey x, [AllowNull] UhtMetaDataKey y)
```

AST · строки 122–125

```
124 Возвращает x.Index == y.Index && x.Name.Equals(y.Name, StringComparison.OrdinalIgnoreCase)
```

<a id="sym-18774"></a>

## GetHashCode

Source/Programs/Shared/EpicGames.UHT/Types/UhtMetaData.cs, строка 132 · method

```
GetHashCode([DisallowNull] UhtMetaDataKey obj)
```

AST · строки 132–135

```
134 Возвращает obj.Index.GetHashCode() ^ obj.Name.GetHashCode(StringComparison.OrdinalIgnoreCase)
```

<a id="sym-18775"></a>

## Read

Source/Programs/Shared/EpicGames.UHT/Types/UhtMetaData.cs, строка 211 · method

```
Read(UhtInputCacheReader reader)
```

AST · строки 211–222

```
213 Записывает в LineNumber значение reader.ReadInt32()
215 Объявляет — int count = reader.ReadInt32();
216 Цикл — for (int index = 0; index < count; index++)
218   Объявляет — UhtMetaDataKey key = new(reader);
219   Объявляет — string value = reader.ReadString();
220   Вызывает GetDictionary().Add(key, value)
```

<a id="sym-18776"></a>

## Write

Source/Programs/Shared/EpicGames.UHT/Types/UhtMetaData.cs, строка 228 · method

```
Write(UhtInputCacheWriter writer)
```

AST · строки 228–244

```
230 Вызывает writer.WriteInt32(LineNumber)
231 Если Dictionary == null
233   Вызывает writer.WriteInt32(0)
236 Иначе
237   Вызывает writer.WriteInt32(Dictionary.Count)
238   Перебор — foreach (KeyValuePair<UhtMetaDataKey, string> kvp in Dictionary)
240     Вызывает kvp.Key.Write(writer)
241     Вызывает writer.WriteString(kvp.Value)
```

<a id="sym-18777"></a>

## IsEmpty

Source/Programs/Shared/EpicGames.UHT/Types/UhtMetaData.cs, строка 250 · method

```
IsEmpty()
```

AST · строки 250–253

```
252 Возвращает Dictionary == null || Dictionary.Count == 0
```

<a id="sym-18778"></a>

## Clear

Source/Programs/Shared/EpicGames.UHT/Types/UhtMetaData.cs, строка 258 · method

```
Clear()
```

AST · строки 258–261

```
260 Вызывает Dictionary?.Clear()
```

<a id="sym-18779"></a>

## ContainsKey

Source/Programs/Shared/EpicGames.UHT/Types/UhtMetaData.cs, строка 269 · method

```
ContainsKey(string name, int nameIndex = IndexNone)
```

AST · строки 269–276

```
271 Если Dictionary == null
273   Возвращает false
275 Возвращает Dictionary.ContainsKey(new UhtMetaDataKey(name, nameIndex))
```

<a id="sym-18780"></a>

## ContainsKeyHierarchical

Source/Programs/Shared/EpicGames.UHT/Types/UhtMetaData.cs, строка 284 · method

```
ContainsKeyHierarchical(string name, int nameIndex = IndexNone)
```

AST · строки 284–294

```
286 Цикл — for (UhtMetaData? current = this; current != null; current = current.Parent)
288   Если current.ContainsKey(name, nameIndex)
290     Возвращает true
293 Возвращает false
```

<a id="sym-18781"></a>

## TryGetValue

Source/Programs/Shared/EpicGames.UHT/Types/UhtMetaData.cs, строка 302 · method

```
TryGetValue(string name, [NotNullWhen(true)] out string? value)
```

AST · строки 302–305

```
304 Возвращает TryGetValue(name, IndexNone, out value)
```

<a id="sym-18782"></a>

## TryGetValueHierarchical

Source/Programs/Shared/EpicGames.UHT/Types/UhtMetaData.cs, строка 313 · method

```
TryGetValueHierarchical(string name, [NotNullWhen(true)] out string? value)
```

AST · строки 313–316

```
315 Возвращает TryGetValueHierarchical(name, IndexNone, out value)
```

<a id="sym-18783"></a>

## TryGetValue

Source/Programs/Shared/EpicGames.UHT/Types/UhtMetaData.cs, строка 325 · method

```
TryGetValue(string name, int nameIndex, [NotNullWhen(true)] out string? value)
```

AST · строки 325–333

```
327 Если Dictionary == null
329   Записывает в value значение String.Empty
330   Возвращает false
332 Возвращает Dictionary.TryGetValue(new UhtMetaDataKey(name, nameIndex), out value)
```

<a id="sym-18784"></a>

## TryGetValueHierarchical

Source/Programs/Shared/EpicGames.UHT/Types/UhtMetaData.cs, строка 342 · method

```
TryGetValueHierarchical(string name, int nameIndex, [NotNullWhen(true)] out string? value)
```

AST · строки 342–353

```
344 Цикл — for (UhtMetaData? current = this; current != null; current = current.Parent)
346   Если current.TryGetValue(name, nameIndex, out value)
348     Возвращает true
351 Записывает в value значение String.Empty
352 Возвращает false
```

<a id="sym-18785"></a>

## GetValueOrDefault

Source/Programs/Shared/EpicGames.UHT/Types/UhtMetaData.cs, строка 361 · method

```
GetValueOrDefault(string name, int nameIndex = IndexNone)
```

AST · строки 361–368

```
363 Если TryGetValue(name, nameIndex, out string? output)
365   Возвращает output
367 Возвращает String.Empty
```

<a id="sym-18786"></a>

## GetValueOrDefaultHierarchical

Source/Programs/Shared/EpicGames.UHT/Types/UhtMetaData.cs, строка 376 · method

```
GetValueOrDefaultHierarchical(string name, int nameIndex = IndexNone)
```

AST · строки 376–383

```
378 Если TryGetValueHierarchical(name, nameIndex, out string? output)
380   Возвращает output
382 Возвращает String.Empty
```

<a id="sym-18787"></a>

## GetBoolean

Source/Programs/Shared/EpicGames.UHT/Types/UhtMetaData.cs, строка 391 · method

```
GetBoolean(string name, int nameIndex = IndexNone)
```

AST · строки 391–394

```
393 Возвращает UhtFCString.ToBool(GetValueOrDefault(name, nameIndex))
```

<a id="sym-18788"></a>

## GetBooleanHierarchical

Source/Programs/Shared/EpicGames.UHT/Types/UhtMetaData.cs, строка 402 · method

```
GetBooleanHierarchical(string name, int nameIndex = IndexNone)
```

AST · строки 402–405

```
404 Возвращает UhtFCString.ToBool(GetValueOrDefaultHierarchical(name, nameIndex))
```

<a id="sym-18789"></a>

## GetDouble

Source/Programs/Shared/EpicGames.UHT/Types/UhtMetaData.cs, строка 413 · method

```
GetDouble(string name, int nameIndex = IndexNone)
```

AST · строки 413–421

```
415 Объявляет — string value = GetValueOrDefault(name, nameIndex);
416 Если !Double.TryParse(value, out double result)
418   Записывает в result значение 0
420 Возвращает result
```

<a id="sym-18790"></a>

## GetStringArray

Source/Programs/Shared/EpicGames.UHT/Types/UhtMetaData.cs, строка 429 · method

```
GetStringArray(string name, int nameIndex = IndexNone)
```

AST · строки 429–436

```
431 Если TryGetValue(name, nameIndex, out string? temp)
433   Возвращает temp.ToString().Split(' ', StringSplitOptions.RemoveEmptyEntries)
435 Возвращает null
```

<a id="sym-18791"></a>

## GetStringArrayHierarchical

Source/Programs/Shared/EpicGames.UHT/Types/UhtMetaData.cs, строка 444 · method

```
GetStringArrayHierarchical(string name, int nameIndex = IndexNone)
```

AST · строки 444–451

```
446 Если TryGetValueHierarchical(name, nameIndex, out string? temp)
448   Возвращает temp.ToString().Split(' ', StringSplitOptions.RemoveEmptyEntries)
450 Возвращает null
```

<a id="sym-18792"></a>

## Add

Source/Programs/Shared/EpicGames.UHT/Types/UhtMetaData.cs, строка 458 · method

```
Add(string name, string value)
```

AST · строки 458–461

```
460 Вызывает Add(name, IndexNone, value)
```

<a id="sym-18793"></a>

## Add

Source/Programs/Shared/EpicGames.UHT/Types/UhtMetaData.cs, строка 469 · method

```
Add(string name, int nameIndex, string value)
```

AST · строки 469–472

```
471 Вызывает AddInternalWithRedirect(name, nameIndex, value, false)
```

<a id="sym-18794"></a>

## CheckedAdd

Source/Programs/Shared/EpicGames.UHT/Types/UhtMetaData.cs, строка 480 · method

```
CheckedAdd(string name, int nameIndex, string value)
```

AST · строки 480–483

```
482 Вызывает AddInternalWithRedirect(name, nameIndex, value, true)
```

<a id="sym-18795"></a>

## Add

Source/Programs/Shared/EpicGames.UHT/Types/UhtMetaData.cs, строка 491 · method

```
Add(string name, bool value, int nameIndex = IndexNone)
```

AST · строки 491–494

```
493 Вызывает Add(name, nameIndex, value ? "true" : "false")
```

<a id="sym-18796"></a>

## Add

Source/Programs/Shared/EpicGames.UHT/Types/UhtMetaData.cs, строка 502 · method

```
Add(string name, List<string> strings, char separator = ' ')
```

AST · строки 502–505

```
504 Вызывает Add(name, String.Join(separator, strings))
```

<a id="sym-18797"></a>

## AddIfNotEmpty

Source/Programs/Shared/EpicGames.UHT/Types/UhtMetaData.cs, строка 513 · method

```
AddIfNotEmpty(string name, List<string> strings, char separator = ' ')
```

AST · строки 513–519

```
515 Если strings.Count != 0
517   Вызывает Add(name, String.Join(separator, strings))
```

<a id="sym-18798"></a>

## Add

Source/Programs/Shared/EpicGames.UHT/Types/UhtMetaData.cs, строка 525 · method

```
Add(UhtMetaData metaData)
```

AST · строки 525–535

```
527 Если metaData.Dictionary != null
529   Объявляет — SortedList<UhtMetaDataKey, string> dictionary = GetDictionary();
530   Перебор — foreach (KeyValuePair<UhtMetaDataKey, string> kvp in metaData.Dictionary)
532     Вызывает AddInternal(dictionary, kvp.Key, kvp.Value, true)
```

<a id="sym-18799"></a>

## AddInternalWithRedirect

Source/Programs/Shared/EpicGames.UHT/Types/UhtMetaData.cs, строка 544 · method

```
AddInternalWithRedirect(string name, int nameIndex, string value, bool checkValueChange)
```

AST · строки 544–554

```
546 Если Config != null
548   Если Config.RedirectMetaDataKey(name, out string remappedName)
550     Вызывает MessageSite?.LogWarning(LineNumber, $"Remapping old metadata key '{name}' to new key '{remappedName}', please update the declaration.")
553 Вызывает AddInternal(GetDictionary(), new UhtMetaDataKey(name, nameIndex), value, checkValueChange)
```

<a id="sym-18800"></a>

## AddInternal

Source/Programs/Shared/EpicGames.UHT/Types/UhtMetaData.cs, строка 563 · method

```
AddInternal(SortedList<UhtMetaDataKey, string> dictionary, UhtMetaDataKey key, string value, bool checkValueChange)
```

AST · строки 563–576

```
565 Если checkValueChange && dictionary.TryGetValue(key, out string? oldValue)
567   Если !oldValue.Equals(value, StringComparison.OrdinalIgnoreCase)
569     Вызывает MessageSite?.LogError(LineNumber, $"Metadata key '{key.Name}' first seen with value '{oldValue}' then '{value}'")
573 Иначе
574   Записывает в dictionary[key] значение value
```

<a id="sym-18801"></a>

## Remove

Source/Programs/Shared/EpicGames.UHT/Types/UhtMetaData.cs, строка 583 · method

```
Remove(string name, int nameIndex = IndexNone)
```

AST · строки 583–586

```
585 Вызывает Dictionary?.Remove(new UhtMetaDataKey(name, nameIndex))
```

<a id="sym-18802"></a>

## GetKeyString

Source/Programs/Shared/EpicGames.UHT/Types/UhtMetaData.cs, строка 593 · method

```
GetKeyString(UhtMetaDataKey key)
```

AST · строки 593–596

```
595 Возвращает GetKeyString(key.Name, key.Index)
```

<a id="sym-18803"></a>

## GetKeyString

Source/Programs/Shared/EpicGames.UHT/Types/UhtMetaData.cs, строка 605 · method

```
GetKeyString(string name, int nameIndex)
```

AST · строки 605–619

```
607 Если nameIndex == IndexNone
609   Возвращает name
611 Иначе
611   Если KeyConversion != null
613     Возвращает KeyConversion.GetMetaDataKey(name, nameIndex)
616   Иначе
617     Выбрасывает исключение — throw new UhtIceException("Attempt to generate an indexed meta data key name but no key conversion interface was set.");
```

<a id="sym-18804"></a>

## GetSorted

Source/Programs/Shared/EpicGames.UHT/Types/UhtMetaData.cs, строка 625 · method

```
GetSorted()
```

AST · строки 625–641

```
627 Объявляет — List<KeyValuePair<string, string>> output = new(Dictionary != null ? Dictionary.Count : 0);
628 Если Dictionary != null && Dictionary.Count > 0
630   Перебор — foreach (KeyValuePair<UhtMetaDataKey, string> kvp in Dictionary)
632     Вызывает output.Add(new KeyValuePair<string, string>(GetKeyString(kvp.Key), kvp.Value))
635   Вызывает output.Sort((lhs, rhs) => { return StringComparerUE.OrdinalIgnoreCase.Compare(lhs.Key, rhs.Key); })
640 Возвращает output
```

<a id="sym-18805"></a>

## GetDictionary

Source/Programs/Shared/EpicGames.UHT/Types/UhtMetaData.cs, строка 643 · method

```
GetDictionary()
```

AST · строки 643–647

```
645 Обновляет Dictionary операцией ??= с new SortedList<UhtMetaDataKey, string>(s_comparer)
646 Возвращает Dictionary
```

<a id="sym-18806"></a>

## UhtModuleLinking

Source/Programs/Shared/EpicGames.UHT/Types/UhtModule.cs, строка 18 · method

```
UhtModuleLinking(IReadOnlyDictionary<UhtModule, int> ReferencedModules, IReadOnlyDictionary<UhtObject, int> LinkableObjects)
```

Комментарий исходника

```
<summary>
Index assignments for other modules which are a dependency of this module, and objects which are linkable in this module from others.
</summary>
<param name="ReferencedModules">Mapping of dependency module to the index to use for encoded pointers when linking to it from this module.</param>
<param name="LinkableObjects">Mapping of public linkable objects in this module to indexes that other modules can use when encoding pointers to them.</param>
```

<a id="sym-18807"></a>

## UhtModule

Source/Programs/Shared/EpicGames.UHT/Types/UhtModule.cs, строка 139 · method

```
UhtModule(UhtSession session, UHTManifest.Module module)
```

Границы Ctags · строки 139–206

```
141 Записывает в Session значение session
142 Записывает в Module значение module
143 Перебор — foreach (string dep in module.ModuleDependencies)
145   Вызывает _ubtModuleDependencies.Add(dep)
148 Объявляет — EPackageFlags packageFlags = EPackageFlags.ContainsScript | EPackageFlags.Compiling;
150 Выбор ветви — switch (module.OverrideModuleType)
151   Операция — { case EPackageOverrideType.None: switch (module.ModuleType) { case UHTModuleType.GameEditor: case UHTModuleType.EngineEditor: packageFlags |= EPackageFlags.EditorOnly; break; case UHTModuleType.GameDeveloper: case UHTModuleType.EngineDeveloper: packageFlags |= EPackageFlags.Developer; break; case UHTModuleType.GameUncooked: case UHTModuleType.EngineUncooked: packageFlags |= EPackageFlags.UncookedOnly; break; } break; case EPackageOverrideType.EditorOnly: packageFlags |= EPackageFlags.EditorOnly; break; case EPackageOverrideType.EngineDeveloper: case EPackageOverrideType.GameDeveloper: packageFlags |= EPackageFlags.Developer; break; case EPackageOverrideType.EngineUncookedOnly: case EPackageOverrideType.GameUncookedOnly: packageFlags |= EPackageFlags.UncookedOnly; break; }
187 Объявляет — string packageName;
188 Объявляет — int lastSlashIndex = Module.Name.LastIndexOf('/');
189 Если lastSlashIndex == -1
191   Записывает в packageName значение $"/Script/{Module.Name}"
192   Записывает в ShortName значение Module.Name
195 Иначе
196   Записывает в packageName значение Module.Name
197   Записывает в ShortName значение packageName[(lastSlashIndex + 1)..]
200 Записывает в Api значение $"{ShortName.ToUpperInvariant()}_API "
201 Записывает в NonAttributedApi значение $"{ShortName.ToUpperInvariant()}_NON_ATTRIBUTED_API "
203 Записывает в ScriptPackage значение new(this, packageName, packageFlags)
205 Записывает в _inputCache значение new(() => UhtInputCache.Read(this, Session.ConfigData.Span))
```

<a id="sym-18808"></a>

## PrepareHeaders

Source/Programs/Shared/EpicGames.UHT/Types/UhtModule.cs, строка 213 · method

```
PrepareHeaders(Action<UhtHeaderFile> addHeaderFileAction)
```

AST · строки 213–219

```
215 Вызывает PrepareHeaders(Module.ClassesHeaders, UhtHeaderFileType.Classes, addHeaderFileAction)
216 Вызывает PrepareHeaders(Module.PublicHeaders, UhtHeaderFileType.Public, addHeaderFileAction)
217 Вызывает PrepareHeaders(Module.InternalHeaders, UhtHeaderFileType.Internal, addHeaderFileAction)
218 Вызывает PrepareHeaders(Module.PrivateHeaders, UhtHeaderFileType.Private, addHeaderFileAction)
```

<a id="sym-18809"></a>

## CreatePackage

Source/Programs/Shared/EpicGames.UHT/Types/UhtModule.cs, строка 227 · method

```
CreatePackage(string packageName, EPackageFlags packageFlags = EPackageFlags.None)
```

AST · строки 227–243

```
229 Если packageName == ScriptPackage.SourceName
231   Возвращает ScriptPackage
233 Под блокировкой — lock (_packages)
235   Если _packages.TryGetValue(packageName, out UhtPackage? package)
237     Возвращает package
239   Записывает в package значение new(this, packageName, packageFlags)
240   Вызывает _packages.Add(packageName, package)
241   Возвращает package
```

<a id="sym-18810"></a>

## TryGetCachedInput

Source/Programs/Shared/EpicGames.UHT/Types/UhtModule.cs, строка 251 · method

```
TryGetCachedInput(string fileName, out UhtInputCacheEntry entry)
```

AST · строки 251–260

```
253 Если !Session.EnableInputCacheRead
255   Записывает в entry значение new()
256   Возвращает false
259 Возвращает _inputCache.Value.TryGetFile(fileName, out entry)
```

<a id="sym-18811"></a>

## PrepareHeaders

Source/Programs/Shared/EpicGames.UHT/Types/UhtModule.cs, строка 268 · method

```
PrepareHeaders(IEnumerable<string> headerFiles, UhtHeaderFileType headerFileType, Action<UhtHeaderFile> addHeaderFileAction)
```

AST · строки 268–315

```
270 Объявляет — string typeDirectory = headerFileType.ToString() + '/';
271 Объявляет — string normalizedModuleBaseFullFilePath = GetNormalizedFullFilePath(Module.BaseDirectory);
272 Перебор — foreach (string headerFilePath in headerFiles)
276   Объявляет — string normalizedFullFilePath = GetNormalizedFullFilePath(headerFilePath);
277   Объявляет — string fileName = Path.GetFileName(normalizedFullFilePath);
278   Объявляет — UhtHeaderFile? existingHeaderFile = Session.FindHeaderFile(fileName);
279   Если existingHeaderFile != null
281     Объявляет — string normalizedExistingFullFilePath = GetNormalizedFullFilePath(existingHeaderFile.FilePath);
282     Если !String.Equals(normalizedFullFilePath, normalizedExistingFullFilePath, StringComparison.OrdinalIgnoreCase)
284       Объявляет — IUhtMessageSite site = (IUhtMessageSite?)Session.ManifestFile ?? Session;
285       Вызывает site.LogError($"Two headers with the same name is not allowed. '{headerFilePath}' conflicts with '{existingHeaderFile.FilePath}'")
286       Переходит к следующей итерации — continue;
291   Объявляет — UhtHeaderFile headerFile = new(this, headerFilePath);
292   Записывает в headerFile.HeaderFileType значение headerFileType
293   Вызывает addHeaderFileAction(headerFile)
294   Вызывает _headers.Add(headerFile)
297   Если normalizedFullFilePath.StartsWith(normalizedModuleBaseFullFilePath, true, null)
299     Объявляет — int stripLength = normalizedModuleBaseFullFilePath.Length;
300     Если stripLength < normalizedFullFilePath.Length && normalizedFullFilePath[stripLength] == '/'
302       Операция — ++stripLength
305     Записывает в headerFile.ModuleRelativeFilePath значение normalizedFullFilePath[stripLength..]
307     Если normalizedFullFilePath[stripLength..].StartsWith(typeDirectory, true, null)
309       Обновляет stripLength операцией += с typeDirectory.Length
312     Записывает в headerFile.IncludeFilePath значение normalizedFullFilePath[stripLength..]
```

<a id="sym-18812"></a>

## GetNormalizedFullFilePath

Source/Programs/Shared/EpicGames.UHT/Types/UhtModule.cs, строка 326 · method

```
GetNormalizedFullFilePath(string filePath)
```

AST · строки 326–329

```
328 Возвращает Session.FileManager!.GetFullFilePath(filePath).Replace('\\', '/')
```

<a id="sym-18813"></a>

## UhtNamespaceElement

Source/Programs/Shared/EpicGames.UHT/Types/UhtNamespace.cs, строка 15 · method

```
UhtNamespaceElement(StringView Name, UhtNamespace? Namespace)
```

Границы Ctags · строки 15–17

```
16 Пустое тело функции.
```

<a id="sym-18814"></a>

## AppendSingleLine

Source/Programs/Shared/EpicGames.UHT/Types/UhtNamespace.cs, строка 66 · method

```
AppendSingleLine(StringBuilder builder, Action<StringBuilder> body)
```

AST · строки 66–84

```
68 Объявляет — ReadOnlySpan<char> namespaceName = FullSourceName.AsSpan();
69 Если namespaceName.EndsWith("::", StringComparison.Ordinal)
71   Записывает в namespaceName значение namespaceName[..^2]
73 Если namespaceName.Length > 0
75   Вызывает builder.Append($"namespace {namespaceName} {{ ")
77 Вызывает body(builder)
78 Если namespaceName.Length > 0
80   Вызывает builder.Append(" }")
82 Вызывает builder.Append("\r\n")
83 Возвращает builder
```

<a id="sym-18815"></a>

## AppendMultipleLines

Source/Programs/Shared/EpicGames.UHT/Types/UhtNamespace.cs, строка 92 · method

```
AppendMultipleLines(StringBuilder builder, Action<StringBuilder> body)
```

AST · строки 92–109

```
94 Объявляет — ReadOnlySpan<char> namespaceName = FullSourceName.AsSpan();
95 Если namespaceName.EndsWith("::", StringComparison.Ordinal)
97   Записывает в namespaceName значение namespaceName[..^2]
99 Если namespaceName.Length > 0
101   Вызывает builder.Append($"namespace {namespaceName}\r\n{{\r\n")
103 Вызывает body(builder)
104 Если namespaceName.Length > 0
106   Вызывает builder.Append($"}} // {namespaceName}\r\n")
108 Возвращает builder
```

<a id="sym-18816"></a>

## UhtObject

Source/Programs/Shared/EpicGames.UHT/Types/UhtObject.cs, строка 54 · method

```
UhtObject(UhtModule module)
```

Границы Ctags · строки 54–57

```
56 Записывает в ObjectTypeIndex значение Session.GetNextObjectTypeIndex()
```

<a id="sym-18817"></a>

## UhtObject

Source/Programs/Shared/EpicGames.UHT/Types/UhtObject.cs, строка 65 · method

```
UhtObject(UhtHeaderFile headerFile, UhtType outer, int lineNumber)
```

Границы Ctags · строки 65–68

```
67 Записывает в ObjectTypeIndex значение Session.GetNextObjectTypeIndex()
```

<a id="sym-18818"></a>

## UhtObject

Source/Programs/Shared/EpicGames.UHT/Types/UhtObject.cs, строка 75 · method

```
UhtObject(UhtInputCacheReader reader, UhtType outer)
```

Границы Ctags · строки 75–78

```
77 Записывает в ObjectTypeIndex значение Session.GetNextObjectTypeIndex()
```

<a id="sym-18819"></a>

## Write

Source/Programs/Shared/EpicGames.UHT/Types/UhtObject.cs, строка 84 · method

```
Write(UhtInputCacheWriter writer)
```

AST · строки 84–87

```
86 Вызывает base.Write(writer)
```

<a id="sym-18820"></a>

## UhtPackage

Source/Programs/Shared/EpicGames.UHT/Types/UhtPackage.cs, строка 49 · method

```
UhtPackage(UhtModule module, string packageName, EPackageFlags packageFlags)
```

Границы Ctags · строки 49–54

```
51 Записывает в PackageFlags значение packageFlags
52 Записывает в PackageTypeIndex значение Session.GetNextPackageTypeIndex()
53 Записывает в SourceName значение packageName
```

<a id="sym-18821"></a>

## AddChild

Source/Programs/Shared/EpicGames.UHT/Types/UhtPackage.cs, строка 57 · method

```
AddChild(UhtType type)
```

AST · строки 57–62

```
61 Вызывает type.HeaderFile.AddChild(type)
```

<a id="sym-18822"></a>

## UhtPartial

Source/Programs/Shared/EpicGames.UHT/Types/UhtPartial.cs, строка 89 · method

```
UhtPartial(UhtHeaderFile headerFile, UhtNamespace namespaceObj, UhtType outer, int lineNumber)
```

Границы Ctags · строки 89–91

```
90 Пустое тело функции.
```

<a id="sym-18823"></a>

## UhtPartial

Source/Programs/Shared/EpicGames.UHT/Types/UhtPartial.cs, строка 98 · method

```
UhtPartial(UhtInputCacheReader reader, UhtType outer)
```

Границы Ctags · строки 98–104

```
100 Записывает в _declarations значение reader.ReadOptionalList<UhtDeclaration>((reader) => new(reader))
101 Записывает в OwnerClassName значение reader.ReadString()
102 Записывает в OwnerClass значение reader.ReadType() as UhtClass
103 Записывает в MacroDeclaredLineNumber значение reader.ReadInt32()
```

<a id="sym-18824"></a>

## Write

Source/Programs/Shared/EpicGames.UHT/Types/UhtPartial.cs, строка 110 · method

```
Write(UhtInputCacheWriter writer)
```

AST · строки 110–117

```
112 Вызывает base.Write(writer)
113 Вызывает writer.WriteOptionalVariableLengthArray(_declarations, (writer, x) => { x.Write(writer); })
114 Вызывает writer.WriteString(OwnerClassName)
115 Вызывает writer.WriteType(OwnerClass)
116 Вызывает writer.WriteInt32(MacroDeclaredLineNumber)
```

<a id="sym-18825"></a>

## ResolveSelf

Source/Programs/Shared/EpicGames.UHT/Types/UhtPartial.cs, строка 122 · method

```
ResolveSelf(UhtResolvePhase resolvePhase)
```

AST · строки 122–171

```
124 Объявляет — bool result = base.ResolveSelf(resolvePhase);
126 Выбор ветви — switch (resolvePhase)
127   Операция — { case UhtResolvePhase.Bases: // Resolve the owner class reference if (!String.IsNullOrEmpty(OwnerClassName)) { OwnerClass = Session.FindType(null, UhtFindOptions.SourceName | UhtFindOptions.Class, OwnerClassName) as UhtClass; if (OwnerClass == null) { this.LogError($"Partial '{SourceName}' extends unknown class '{OwnerClassName}'"); } else if (!OwnerClass.ClassFlags.HasAnyFlags(EClassFlags.Native)) { this.LogError($"Partial '{SourceName}' can only extend native classes ('{OwnerClassName}' is not native)"); } } break; case UhtResolvePhase.Properties: // Resolve property types (convert UhtPreResolveProperty to actual property types) UhtPropertyParser.ResolveChildren(this, UhtPropertyParseOptions.AddModuleRelativePath); // Validate that partial properties are compatible with the Owner class if (OwnerClass != null) { // Partials cannot have base structs if (Super != null) { this.LogError($"Partial '{SourceName}' cannot have a base struct (partials cannot inherit from other partials or structs)"); } // Validate that all properties are compatible foreach (UhtProperty property in Properties) { // Properties must have default constructors since they're constructed via placement new
							if (property.PropertyCategory == UhtPropertyCategory.RegularParameter)
							{
								this.LogError($"Partial '{SourceName}' property '{property.SourceName}' cannot be a parameter type"); } } } break; }
170 Возвращает result
```

<a id="sym-18826"></a>

## ResolveChildren

Source/Programs/Shared/EpicGames.UHT/Types/UhtPartial.cs, строка 174 · method

```
ResolveChildren(UhtResolvePhase phase)
```

AST · строки 174–184

```
176 Вызывает base.ResolveChildren(phase)
178 Выбор ветви — switch (phase)
179   Операция — { case UhtResolvePhase.Final: LinkFunctions(); break; }
```

<a id="sym-18827"></a>

## LinkFunctions

Source/Programs/Shared/EpicGames.UHT/Types/UhtPartial.cs, строка 189 · method

```
LinkFunctions()
```

AST · строки 189–212

```
191 Объявляет — List<UhtFunction> functions = [];
192 Перебор — foreach (UhtType type in Children)
195   Если type is UhtFunction function && !function.FunctionFlags.HasAnyFlags(EFunctionFlags.Delegate)
197     Вызывает functions.Add(function)
200 Вызывает functions.Sort((x, y) => StringComparerUE.OrdinalIgnoreCase.Compare(x.EngineName, y.EngineName))
202 Объявляет — using UhtDefineScopeListBuilder<UhtFunction> functionList = new(DefineScope);
203 Перебор — foreach (UhtFunction function in functions)
205   Если function.NextFunction is not null
207     Выбрасывает исключение — throw new Exception("Unexpectedly initialized next link on property");
209   Записывает в function.NextFunction значение functionList.Add(function)
211 Записывает в FirstFunction значение functionList.Head
```

<a id="sym-18828"></a>

## AppendForwardDeclaration

Source/Programs/Shared/EpicGames.UHT/Types/UhtPartial.cs, строка 219 · method

```
AppendForwardDeclaration(StringBuilder builder)
```

AST · строки 219–222

```
221 Возвращает builder.Append($"struct {SourceName};")
```

<a id="sym-18829"></a>

## CollectReferences

Source/Programs/Shared/EpicGames.UHT/Types/UhtPartial.cs, строка 229 · method

```
CollectReferences(IUhtReferenceCollector collector)
```

AST · строки 229–241

```
231 Вызывает collector.AddExportType(this)
234 Вызывает collector.AddForwardDeclaration(OwnerClass!)
235 Вызывает collector.AddObjectReference(OwnerClass, UhtSingletonType.Registered)
237 Перебор — foreach (UhtType child in Children)
239   Вызывает child.CollectReferences(collector)
```

<a id="sym-18830"></a>

## AddDeclaration

Source/Programs/Shared/EpicGames.UHT/Types/UhtPartial.cs, строка 253 · method

```
AddDeclaration(UhtCompilerDirective compilerDirectives, List<UhtToken> tokens, UhtFunction? function)
```

AST · строки 253–257

```
255 Обновляет _declarations операцией ??= с []
256 Вызывает _declarations.Add(new UhtDeclaration { CompilerDirectives = compilerDirectives, Tokens = [.. tokens], Function = function })
```

<a id="sym-18831"></a>

## Validate

Source/Programs/Shared/EpicGames.UHT/Types/UhtPartial.cs, строка 264 · method

```
Validate(UhtValidationOptions options)
```

AST · строки 264–281

```
266 Записывает в options значение base.Validate(options)
269 Если MacroDeclaredLineNumber == -1
271   Вызывает this.LogError("Expected a GENERATED_BODY() at the start of the partial")
275 Если String.IsNullOrEmpty(OwnerClassName)
277   Вызывает this.LogError("Partial must specify the class it extends via UPARTIAL(ClassName) macro")
280 Возвращает options
```

<a id="sym-18832"></a>

## HasAnyFlags

Source/Programs/Shared/EpicGames.UHT/Types/UhtProperty.cs, строка 145 · method

```
HasAnyFlags(this UhtPropertyExportFlags inFlags, UhtPropertyExportFlags testFlags)
```

AST · строки 145–148

```
147 Возвращает (inFlags & testFlags) != 0
```

<a id="sym-18833"></a>

## HasAllFlags

Source/Programs/Shared/EpicGames.UHT/Types/UhtProperty.cs, строка 156 · method

```
HasAllFlags(this UhtPropertyExportFlags inFlags, UhtPropertyExportFlags testFlags)
```

AST · строки 156–159

```
158 Возвращает (inFlags & testFlags) == testFlags
```

<a id="sym-18834"></a>

## HasExactFlags

Source/Programs/Shared/EpicGames.UHT/Types/UhtProperty.cs, строка 168 · method

```
HasExactFlags(this UhtPropertyExportFlags inFlags, UhtPropertyExportFlags testFlags, UhtPropertyExportFlags matchFlags)
```

AST · строки 168–171

```
170 Возвращает (inFlags & testFlags) == matchFlags
```

<a id="sym-18835"></a>

## GetHintText

Source/Programs/Shared/EpicGames.UHT/Types/UhtProperty.cs, строка 212 · method

```
GetHintText(this UhtPropertyCategory propertyCategory)
```

AST · строки 212–229

```
214 Выбор ветви — switch (propertyCategory)
215   Операция — { case UhtPropertyCategory.ReplicatedParameter: case UhtPropertyCategory.RegularParameter: return "Function parameter"; case UhtPropertyCategory.Return: return "Function return type"; case UhtPropertyCategory.Member: return "Member variable declaration"; default: throw new UhtIceException("Unknown variable category"); }
```

<a id="sym-18836"></a>

## HasAnyFlags

Source/Programs/Shared/EpicGames.UHT/Types/UhtProperty.cs, строка 318 · method

```
HasAnyFlags(this UhtPropertyOptions inFlags, UhtPropertyOptions testFlags)
```

AST · строки 318–321

```
320 Возвращает (inFlags & testFlags) != 0
```

<a id="sym-18837"></a>

## HasAllFlags

Source/Programs/Shared/EpicGames.UHT/Types/UhtProperty.cs, строка 329 · method

```
HasAllFlags(this UhtPropertyOptions inFlags, UhtPropertyOptions testFlags)
```

AST · строки 329–332

```
331 Возвращает (inFlags & testFlags) == testFlags
```

<a id="sym-18838"></a>

## HasExactFlags

Source/Programs/Shared/EpicGames.UHT/Types/UhtProperty.cs, строка 341 · method

```
HasExactFlags(this UhtPropertyOptions inFlags, UhtPropertyOptions testFlags, UhtPropertyOptions matchFlags)
```

AST · строки 341–344

```
343 Возвращает (inFlags & testFlags) == matchFlags
```

<a id="sym-18839"></a>

## HasAnyFlags

Source/Programs/Shared/EpicGames.UHT/Types/UhtProperty.cs, строка 462 · method

```
HasAnyFlags(this UhtPropertyCaps inFlags, UhtPropertyCaps testFlags)
```

AST · строки 462–465

```
464 Возвращает (inFlags & testFlags) != 0
```

<a id="sym-18840"></a>

## HasAllFlags

Source/Programs/Shared/EpicGames.UHT/Types/UhtProperty.cs, строка 473 · method

```
HasAllFlags(this UhtPropertyCaps inFlags, UhtPropertyCaps testFlags)
```

AST · строки 473–476

```
475 Возвращает (inFlags & testFlags) == testFlags
```

<a id="sym-18841"></a>

## HasExactFlags

Source/Programs/Shared/EpicGames.UHT/Types/UhtProperty.cs, строка 485 · method

```
HasExactFlags(this UhtPropertyCaps inFlags, UhtPropertyCaps testFlags, UhtPropertyCaps matchFlags)
```

AST · строки 485–488

```
487 Возвращает (inFlags & testFlags) == matchFlags
```

<a id="sym-18842"></a>

## IsParameter

Source/Programs/Shared/EpicGames.UHT/Types/UhtProperty.cs, строка 608 · method

```
IsParameter(this UhtPropertyTextType textType)
```

AST · строки 608–617

```
610 Возвращает textType == UhtPropertyTextType.GenericFunctionArgOrRetVal || textType == UhtPropertyTextType.GenericFunctionArgOrRetValImpl || textType == UhtPropertyTextType.ClassFunctionArgOrRetVal || textType == UhtPropertyTextType.EventFunctionArgOrRetVal || textType == UhtPropertyTextType.InterfaceFunctionArgOrRetVal || textType == UhtPropertyTextType.SetterParameterArgType
```

<a id="sym-18843"></a>

## IsGetOrSet

Source/Programs/Shared/EpicGames.UHT/Types/UhtProperty.cs, строка 624 · method

```
IsGetOrSet(this UhtPropertyTextType textType)
```

AST · строки 624–630

```
626 Возвращает textType == UhtPropertyTextType.GetterSetterArg || textType == UhtPropertyTextType.GetterRetVal || textType == UhtPropertyTextType.SetterParameterArgType
```

<a id="sym-18844"></a>

## GetTypeHash

Source/Programs/Shared/EpicGames.UHT/Types/UhtProperty.cs, строка 677 · method

```
GetTypeHash(UhtObject obj)
```

Комментарий исходника

```
<summary>
Return the hash code for a given object
</summary>
<param name="obj">Object in question</param>
<returns>Hash code</returns>
```

<a id="sym-18845"></a>

## UhtChildProperty

Source/Programs/Shared/EpicGames.UHT/Types/UhtProperty.cs, строка 686 · method

```
UhtChildProperty(UhtProperty Property, UhtCppIdentifier Identifier, string Offset = "0")
```

Комментарий исходника

```
<summary>
Information about a child property mostly intended for code generation
</summary>
<param name="Property">Child property</param>
<param name="Identifier">Code generation identifier</param>
<param name="Offset">Offset of the element inside of the containing property</param>
```

<a id="sym-18846"></a>

## UhtPropertySettings

Source/Programs/Shared/EpicGames.UHT/Types/UhtProperty.cs, строка 827 · method

```
UhtPropertySettings()
```

Границы Ctags · строки 827–830

```
829 Пустое тело функции.
```

<a id="sym-18847"></a>

## Reset

Source/Programs/Shared/EpicGames.UHT/Types/UhtProperty.cs, строка 838 · method

```
Reset(UhtPropertySettings parentPropertySettings, string sourceName, IUhtMessageSite messageSite)
```

AST · строки 838–862

```
840 Записывает в ParentSettings значение parentPropertySettings
841 Записывает в SourceName значение sourceName
842 Записывает в EngineName значение sourceName
843 Записывает в VerseName значение String.Empty
844 Записывает в MetaData значение new UhtMetaData(messageSite, parentPropertySettings.Outer.Session.Config)
845 Записывает в Outer значение parentPropertySettings.Outer
846 Записывает в LineNumber значение parentPropertySettings.LineNumber
847 Записывает в PropertyCategory значение parentPropertySettings.PropertyCategory
848 Записывает в PropertyFlags значение parentPropertySettings.PropertyFlags
849 Записывает в DisallowPropertyFlags значение parentPropertySettings.DisallowPropertyFlags
850 Записывает в PropertyExportFlags значение UhtPropertyExportFlags.Public
851 Записывает в DefineScope значение parentPropertySettings.DefineScope
852 Записывает в RepNotifyName значение null
853 Записывает в Allocator значение UhtPropertyAllocator.Default
854 Записывает в Options значение parentPropertySettings.Options
855 Записывает в PointerType значение UhtPointerType.None
856 Записывает в ArrayDimensions значение null
857 Записывает в DefaultValueTokens значение null
858 Записывает в Setter значение null
859 Записывает в Getter значение null
860 Записывает в IsBitfield значение false
861 Записывает в TypeTokens значение parentPropertySettings.TypeTokens
```

<a id="sym-18848"></a>

## Copy

Source/Programs/Shared/EpicGames.UHT/Types/UhtProperty.cs, строка 868 · method

```
Copy(UhtPropertySettings propertySettings)
```

AST · строки 868–892

```
870 Записывает в ParentSettings значение propertySettings.ParentSettings
871 Записывает в SourceName значение propertySettings.SourceName
872 Записывает в EngineName значение propertySettings.EngineName
873 Записывает в VerseName значение propertySettings.VerseName
874 Записывает в MetaData значение propertySettings.MetaData
875 Записывает в Outer значение propertySettings.Outer
876 Записывает в LineNumber значение propertySettings.LineNumber
877 Записывает в PropertyCategory значение propertySettings.PropertyCategory
878 Записывает в PropertyFlags значение propertySettings.PropertyFlags
879 Записывает в DisallowPropertyFlags значение propertySettings.DisallowPropertyFlags
880 Записывает в PropertyExportFlags значение propertySettings.PropertyExportFlags
881 Записывает в DefineScope значение propertySettings.DefineScope
882 Записывает в RepNotifyName значение propertySettings.RepNotifyName
883 Записывает в Allocator значение propertySettings.Allocator
884 Записывает в Options значение propertySettings.Options
885 Записывает в PointerType значение propertySettings.PointerType
886 Записывает в ArrayDimensions значение propertySettings.ArrayDimensions
887 Записывает в DefaultValueTokens значение propertySettings.DefaultValueTokens
888 Записывает в Setter значение propertySettings.Setter
889 Записывает в Getter значение propertySettings.Getter
890 Записывает в IsBitfield значение propertySettings.IsBitfield
891 Записывает в TypeTokens значение propertySettings.TypeTokens
```

<a id="sym-18849"></a>

## Reset

Source/Programs/Shared/EpicGames.UHT/Types/UhtProperty.cs, строка 901 · method

```
Reset(UhtType outer, int lineNumber, UhtPropertyCategory propertyCategory, EPropertyFlags disallowPropertyFlags)
```

AST · строки 901–924

```
903 Записывает в ParentSettings значение null
904 Записывает в SourceName значение String.Empty
905 Записывает в EngineName значение String.Empty
906 Записывает в VerseName значение String.Empty
907 Записывает в MetaData значение new UhtMetaData(outer, outer.Session.Config)
908 Записывает в Outer значение outer
909 Записывает в LineNumber значение lineNumber
910 Записывает в PropertyCategory значение propertyCategory
911 Записывает в PropertyFlags значение EPropertyFlags.None
912 Записывает в DisallowPropertyFlags значение disallowPropertyFlags
913 Записывает в DefineScope значение UhtDefineScope.None
914 Записывает в PropertyExportFlags значение UhtPropertyExportFlags.Public
915 Записывает в RepNotifyName значение null
916 Записывает в Allocator значение UhtPropertyAllocator.Default
917 Записывает в PointerType значение UhtPointerType.None
918 Записывает в ArrayDimensions значение null
919 Записывает в DefaultValueTokens значение null
920 Записывает в Setter значение null
921 Записывает в Getter значение null
922 Записывает в IsBitfield значение false
923 Записывает в TypeTokens значение new()
```

<a id="sym-18850"></a>

## Reset

Source/Programs/Shared/EpicGames.UHT/Types/UhtProperty.cs, строка 932 · method

```
Reset(UhtProperty property, UhtPropertyOptions options)
```

AST · строки 932–960

```
934 Если property.Outer == null
936   Выбрасывает исключение — throw new UhtIceException("Property must have an outer specified");
938 Записывает в ParentSettings значение null
939 Записывает в SourceName значение property.SourceName
940 Записывает в EngineName значение property.EngineName
941 Записывает в VerseName значение property.VerseNameOverride
942 Записывает в MetaData значение property.MetaData
943 Записывает в Outer значение property.Outer
944 Записывает в LineNumber значение property.LineNumber
945 Записывает в PropertyCategory значение property.PropertyCategory
946 Записывает в PropertyFlags значение property.PropertyFlags
947 Записывает в DisallowPropertyFlags значение property.DisallowPropertyFlags
948 Записывает в PropertyExportFlags значение property.PropertyExportFlags
949 Записывает в DefineScope значение property.DefineScope
950 Записывает в Allocator значение property.Allocator
951 Записывает в Options значение options
952 Записывает в PointerType значение property.PointerType
953 Записывает в RepNotifyName значение property.RepNotifyName
954 Записывает в ArrayDimensions значение property.ArrayDimensions
955 Записывает в DefaultValueTokens значение property.DefaultValueTokens
956 Записывает в Setter значение property.Setter
957 Записывает в Getter значение property.Getter
958 Записывает в IsBitfield значение property.IsBitfield
959 Записывает в TypeTokens значение property.TypeTokens
```

<a id="sym-18851"></a>

## UhtProperty

Source/Programs/Shared/EpicGames.UHT/Types/UhtProperty.cs, строка 1249 · method

```
UhtProperty(UhtType outer, int lineNumber)
```

Границы Ctags · строки 1249–1253

```
1251 Записывает в PropertyFlags значение EPropertyFlags.None
1252 Записывает в PropertyCaps значение UhtPropertyCaps.CanBeContainerValue | UhtPropertyCaps.CanBeContainerKey | UhtPropertyCaps.CanBeOptionalValue | UhtPropertyCaps.CanHaveConfig
```

<a id="sym-18852"></a>

## UhtProperty

Source/Programs/Shared/EpicGames.UHT/Types/UhtProperty.cs, строка 1259 · method

```
UhtProperty(UhtPropertySettings propertySettings)
```

Границы Ctags · строки 1259–1283

```
1261 Записывает в SourceName значение propertySettings.SourceName
1263 Если propertySettings.EngineName.Length > 0 && propertySettings.SourceName != propertySettings.EngineName
1265   Записывает в EngineName значение propertySettings.EngineName
1267 Записывает в VerseNameOverride значение propertySettings.VerseName
1268 Записывает в PropertyCategory значение propertySettings.PropertyCategory
1269 Записывает в PropertyFlags значение propertySettings.PropertyFlags
1270 Записывает в DisallowPropertyFlags значение propertySettings.DisallowPropertyFlags
1271 Записывает в PropertyExportFlags значение propertySettings.PropertyExportFlags
1272 Записывает в DefineScope значение propertySettings.DefineScope
1273 Записывает в Allocator значение propertySettings.Allocator
1274 Записывает в PointerType значение propertySettings.PointerType
1275 Записывает в RepNotifyName значение propertySettings.RepNotifyName
1276 Записывает в ArrayDimensions значение propertySettings.ArrayDimensions
1277 Записывает в DefaultValueTokens значение propertySettings.DefaultValueTokens
1278 Записывает в Getter значение propertySettings.Getter
1279 Записывает в Setter значение propertySettings.Setter
1280 Записывает в IsBitfield значение propertySettings.IsBitfield
1281 Записывает в PropertyCaps значение UhtPropertyCaps.CanBeContainerValue | UhtPropertyCaps.CanBeContainerKey | UhtPropertyCaps.CanBeOptionalValue | UhtPropertyCaps.CanHaveConfig
1282 Записывает в TypeTokens значение propertySettings.TypeTokens
```

<a id="sym-18853"></a>

## UhtProperty

Source/Programs/Shared/EpicGames.UHT/Types/UhtProperty.cs, строка 1290 · method

```
UhtProperty(UhtInputCacheReader reader, UhtType outer)
```

Границы Ctags · строки 1290–1318

```
1292 Записывает в VerseNameOverride значение reader.ReadString()
1293 Записывает в PropertyCategory значение (UhtPropertyCategory)reader.ReadUInt64()
1294 Записывает в PropertyFlags значение (EPropertyFlags)reader.ReadUInt64()
1295 Записывает в PropertyCaps значение (UhtPropertyCaps)reader.ReadUInt64()
1296 Записывает в DisallowPropertyFlags значение (EPropertyFlags)reader.ReadUInt64()
1297 Записывает в PropertyExportFlags значение (UhtPropertyExportFlags)reader.ReadUInt64()
1298 Записывает в Allocator значение (UhtPropertyAllocator)reader.ReadUInt64()
1299 Записывает в RefQualifier значение (UhtPropertyRefQualifier)reader.ReadUInt64()
1300 Записывает в PointerType значение (UhtPointerType)reader.ReadUInt64()
1301 Записывает в RepNotifyName значение reader.ReadOptionalString()
1302 Записывает в ArrayDimensions значение reader.ReadOptionalString()
1303 Записывает в Setter значение reader.ReadOptionalString()
1304 Записывает в Getter значение reader.ReadOptionalString()
1305 Записывает в DefaultValueTokens значение reader.ReadOptionalTokenList()
1306 Записывает в IsBitfield значение reader.ReadBoolean()
1308 Если Outer is UhtProperty outerProperty
1310   Записывает в TypeTokens значение new(outerProperty.TypeTokens.AllTokens, outerProperty.TypeTokens.Segments, reader)
1313 Иначе
1314   Объявляет — UhtToken[] allTokens = reader.ReadTokenArray()!;
1315   Объявляет — UhtTypeSegment[] segments = reader.ReadVariableLengthArray((reader) => new UhtTypeSegment(reader))!;
1316   Записывает в TypeTokens значение new(allTokens, segments, reader)
```

<a id="sym-18854"></a>

## Write

Source/Programs/Shared/EpicGames.UHT/Types/UhtProperty.cs, строка 1324 · method

```
Write(UhtInputCacheWriter writer)
```

AST · строки 1324–1349

```
1326 Вызывает base.Write(writer)
1327 Вызывает writer.WriteString(VerseNameOverride)
1328 Вызывает writer.WriteUInt64((ulong)PropertyCategory)
1329 Вызывает writer.WriteUInt64((ulong)PropertyFlags)
1330 Вызывает writer.WriteUInt64((ulong)PropertyCaps)
1331 Вызывает writer.WriteUInt64((ulong)DisallowPropertyFlags)
1332 Вызывает writer.WriteUInt64((ulong)PropertyExportFlags)
1333 Вызывает writer.WriteUInt64((ulong)Allocator)
1334 Вызывает writer.WriteUInt64((ulong)RefQualifier)
1335 Вызывает writer.WriteUInt64((ulong)PointerType)
1336 Вызывает writer.WriteOptionalString(RepNotifyName)
1337 Вызывает writer.WriteOptionalString(ArrayDimensions)
1338 Вызывает writer.WriteOptionalString(Setter)
1339 Вызывает writer.WriteOptionalString(Getter)
1340 Вызывает writer.WriteOptionalVariableLengthTokenArray(DefaultValueTokens)
1341 Вызывает writer.WriteBoolean(IsBitfield)
1343 Если Outer is not UhtProperty
1345   Вызывает writer.WriteVariableLengthTokenArray(TypeTokens.AllTokens.Span)
1346   Вызывает writer.WriteVariableLengthArray(TypeTokens.Segments.Span, (writer, x) => x.Write(writer))
1348 Вызывает TypeTokens.Write(writer)
```

<a id="sym-18855"></a>

## AppendText

Source/Programs/Shared/EpicGames.UHT/Types/UhtProperty.cs, строка 1359 · method

```
AppendText(StringBuilder builder, UhtPropertyTextType textType, bool isTemplateArgument = false)
```

AST · строки 1359–1363

```
1362 Возвращает builder.Append(CppTypeText)
```

<a id="sym-18856"></a>

## AppendFullDecl

Source/Programs/Shared/EpicGames.UHT/Types/UhtProperty.cs, строка 1372 · method

```
AppendFullDecl(StringBuilder builder, UhtPropertyTextType textType, bool skipParameterName = false)
```

AST · строки 1372–1435

```
1374 Объявляет — UhtPropertyCaps caps = PropertyCaps;
1376 Объявляет — bool isParameter = textType.IsParameter();
1377 Объявляет — bool isGetOrSet = textType.IsGetOrSet();
1378 Объявляет — bool isInterfaceProp = this is UhtInterfaceProperty;
1386 Объявляет — bool passCppArgsByRef = caps.HasAnyFlags(UhtPropertyCaps.PassCppArgsByRef);
1387 Объявляет — bool isConstParam = isParameter && (PropertyFlags.HasAnyFlags(EPropertyFlags.ConstParm) || (isInterfaceProp && !PropertyFlags.HasAnyFlags(EPropertyFlags.OutParm)));
1388 Объявляет — bool isConstArgsByRef = isParameter && ArrayDimensions == null && passCppArgsByRef && !PropertyFlags.HasAnyFlags(EPropertyFlags.ConstParm | EPropertyFlags.OutParm);
1389 Объявляет — bool isOnConstClass = false;
1390 Если this is UhtObjectProperty objectProperty
1392   Записывает в isOnConstClass значение objectProperty.Class.ClassFlags.HasAnyFlags(EClassFlags.Const)
1394 Объявляет — bool shouldHaveRef = PropertyFlags.HasAnyFlags(EPropertyFlags.OutParm | EPropertyFlags.ReferenceParm);
1396 Объявляет — bool constAtTheBeginning = isGetOrSet | isOnConstClass || isConstArgsByRef || (isConstParam && !shouldHaveRef);
1397 Если constAtTheBeginning
1399   Вызывает builder.Append("const ")
1402 Вызывает AppendText(builder, textType)
1404 Объявляет — bool fromConstClass = false;
1405 Если textType == UhtPropertyTextType.ExportMember && Outer != null
1407   Если Outer is UhtClass outerClass
1409     Записывает в fromConstClass значение outerClass.ClassFlags.HasAnyFlags(EClassFlags.Const)
1412 Объявляет — bool constAtTheEnd = fromConstClass || (isConstParam && shouldHaveRef);
1413 Если constAtTheEnd
1415   Вызывает builder.Append(" const")
1418 Записывает в shouldHaveRef значение textType == UhtPropertyTextType.SetterParameterArgType || (textType == UhtPropertyTextType.GetterRetVal && passCppArgsByRef)
1419 Если shouldHaveRef || isParameter && ArrayDimensions == null && (passCppArgsByRef || PropertyFlags.HasAnyFlags(EPropertyFlags.OutParm | EPropertyFlags.ReferenceParm))
1421   Вызывает builder.Append('&')
1424 Вызывает builder.Append(' ')
1425 Если !skipParameterName
1427   Вызывает builder.Append(SourceName)
1430 Если ArrayDimensions != null
1432   Вызывает builder.Append('[').Append(ArrayDimensions).Append(']')
1434 Возвращает builder
```

<a id="sym-18857"></a>

## EnumerateChildProperties

Source/Programs/Shared/EpicGames.UHT/Types/UhtProperty.cs, строка 1498 · method

```
EnumerateChildProperties(UhtCppIdentifier identifier, UhtChildPropertyOrder order)
```

AST · строки 1498–1501

```
1500 Возвращает []
```

<a id="sym-18858"></a>

## AppendMetaData

Source/Programs/Shared/EpicGames.UHT/Types/UhtProperty.cs, строка 1512 · method

```
AppendMetaData(StringBuilder builder, IUhtPropertyMemberContext context, UhtCppIdentifier identifier, int tabs)
```

AST · строки 1512–1519

```
1514 Перебор — foreach (UhtChildProperty child in EnumerateChildProperties(identifier, UhtChildPropertyOrder.Reverse))
1516   Вызывает builder.AppendMetaData(child.Property, child.Identifier, tabs)
1518 Возвращает builder.AppendMetaData(this, identifier, tabs)
```

<a id="sym-18859"></a>

## AppendCommonDecl

Source/Programs/Shared/EpicGames.UHT/Types/UhtProperty.cs, строка 1532 · method

```
AppendCommonDecl(StringBuilder builder, IUhtPropertyMemberContext context, UhtCppIdentifier identifier, int tabs)
```

AST · строки 1532–1535

```
1534 Возвращает builder
```

<a id="sym-18860"></a>

## AppendCommonDef

Source/Programs/Shared/EpicGames.UHT/Types/UhtProperty.cs, строка 1545 · method

```
AppendCommonDef(StringBuilder builder, IUhtPropertyMemberContext context, UhtCppIdentifier identifier, int tabs)
```

AST · строки 1545–1548

```
1547 Возвращает builder
```

<a id="sym-18861"></a>

## AppendParamsDecl

Source/Programs/Shared/EpicGames.UHT/Types/UhtProperty.cs, строка 1558 · method

```
AppendParamsDecl(StringBuilder builder, IUhtPropertyMemberContext context, UhtCppIdentifier identifier, int tabs)
```

AST · строки 1558–1566

```
1560 Вызывает AppendCommonDecl(builder, context, identifier, tabs)
1561 Перебор — foreach (UhtChildProperty child in EnumerateChildProperties(identifier, UhtChildPropertyOrder.Reverse))
1563   Вызывает child.Property.AppendParamsDecl(builder, context, child.Identifier, tabs)
1565 Возвращает AppendParamsDecl(builder, identifier, tabs, CodeGenParamsStruct)
```

<a id="sym-18862"></a>

## AppendParamsDecl

Source/Programs/Shared/EpicGames.UHT/Types/UhtProperty.cs, строка 1576 · method

```
AppendParamsDecl(StringBuilder builder, UhtCppIdentifier identifier, int tabs, string paramsStructName)
```

AST · строки 1576–1580

```
1578 Вызывает builder.AppendTabs(tabs).Append($"static const UECodeGen_Private::{paramsStructName} {identifier};\r\n")
1579 Возвращает builder
```

<a id="sym-18863"></a>

## AppendParamsDef

Source/Programs/Shared/EpicGames.UHT/Types/UhtProperty.cs, строка 1591 · method

```
AppendParamsDef(StringBuilder builder, IUhtPropertyMemberContext context, UhtCppIdentifier identifier, string? offset, int tabs)
```

AST · строки 1591–1599

```
1593 Вызывает AppendCommonDef(builder, context, identifier, tabs)
1594 Перебор — foreach (UhtChildProperty child in EnumerateChildProperties(identifier, UhtChildPropertyOrder.Reverse))
1596   Вызывает child.Property.AppendParamsDef(builder, context, child.Identifier, child.Offset, tabs)
1598 Возвращает AppendParamsDefImpl(builder, context, identifier, offset, tabs)
```

<a id="sym-18864"></a>

## AppendParamsDefImpl

Source/Programs/Shared/EpicGames.UHT/Types/UhtProperty.cs, строка 1610 · method

```
AppendParamsDefImpl(StringBuilder builder, IUhtPropertyMemberContext context, UhtCppIdentifier identifier, string? offset, int tabs)
```

AST · строки 1610–1616

```
1612 Вызывает AppendParamsDefStart(builder, this, context, identifier, offset, tabs, CodeGenParamsStruct, CodeGenParamsFlags, CodeGenParamsAppendOffset)
1613 Вызывает AppendParamsDefExtra(builder, context, identifier)
1614 Вызывает AppendParamsDefEnd(builder, this, context, identifier)
1615 Возвращает builder
```

<a id="sym-18865"></a>

## AppendParamsDefExtra

Source/Programs/Shared/EpicGames.UHT/Types/UhtProperty.cs, строка 1625 · method

```
AppendParamsDefExtra(StringBuilder builder, IUhtPropertyMemberContext context, UhtCppIdentifier identifier)
```

AST · строки 1625–1628

```
1627 Возвращает builder
```

<a id="sym-18866"></a>

## AppendParamsDefStart

Source/Programs/Shared/EpicGames.UHT/Types/UhtProperty.cs, строка 1643 · method

```
AppendParamsDefStart(StringBuilder builder, UhtProperty property, IUhtPropertyMemberContext context, UhtCppIdentifier identifier, string? offset, int tabs, string paramsStructName, string paramsGenFlags, bool appendOffset)
```

AST · строки 1643–1686

```
1646 Вызывает builder .AppendTabs(tabs) .Append($"const UECodeGen_Private::{paramsStructName} {identifier.MakeStatics()} = {{ ") .AppendUTF8LiteralString(property.EngineName).Append(", ") .AppendNotifyFunc(property).Append(", ") .AppendFlags(property.PropertyFlags).Append(", ") .Append(paramsGenFlags).Append(", ")
1654 Если property.PropertyExportFlags.HasAnyFlags(UhtPropertyExportFlags.SetterFound)
1656   Вызывает builder.Append('&').Append(property.Outer!.SourceName).Append("::").AppendPropertySetterWrapperName(property).Append(", ")
1659 Иначе
1660   Вызывает builder.Append("nullptr, ")
1663 Если property.PropertyExportFlags.HasAnyFlags(UhtPropertyExportFlags.GetterFound)
1665   Вызывает builder.Append('&').Append(property.Outer!.SourceName).Append("::").AppendPropertyGetterWrapperName(property).Append(", ")
1668 Иначе
1669   Вызывает builder.Append("nullptr, ")
1672 Вызывает builder.AppendArrayDim(property, context).Append(", ")
1674 Если appendOffset
1676   Если !String.IsNullOrEmpty(offset)
1678     Вызывает builder.Append(offset).Append(", ")
1681   Иначе
1682     Вызывает builder.Append($"STRUCT_OFFSET({context.OuterIdentifier}, {property.SourceName}), ")
1685 Возвращает builder
```

<a id="sym-18867"></a>

## AppendParamsDefEnd

Source/Programs/Shared/EpicGames.UHT/Types/UhtProperty.cs, строка 1696 · method

```
AppendParamsDefEnd(StringBuilder builder, UhtProperty property, IUhtPropertyMemberContext context, UhtCppIdentifier identifier)
```

AST · строки 1696–1703

```
1698 Возвращает builder .AppendMetaDataParams(context.IsLegacy ? property.MetaData : null, identifier) .Append(" };") .AppendObjectHashes(property, context) .Append("\r\n")
```

<a id="sym-18868"></a>

## AppendParamsDefRef

Source/Programs/Shared/EpicGames.UHT/Types/UhtProperty.cs, строка 1714 · method

```
AppendParamsDefRef(StringBuilder builder, IUhtPropertyMemberContext context, UhtObject? obj, UhtSingletonType type, bool appendNull = false)
```

AST · строки 1714–1729

```
1716 Если obj != null
1718   Если type == UhtSingletonType.ConstInit
1720     Вызывает builder.Append('&')
1722   Вызывает builder.AppendSingletonName(context, obj, type).Append(", ")
1724 Иначе
1724   Если appendNull
1726     Вызывает builder.Append("nullptr, ")
1728 Возвращает builder
```

<a id="sym-18869"></a>

## AppendParamsPtr

Source/Programs/Shared/EpicGames.UHT/Types/UhtProperty.cs, строка 1739 · method

```
AppendParamsPtr(StringBuilder builder, IUhtPropertyMemberContext context, UhtCppIdentifier identifier, int tabs)
```

AST · строки 1739–1747

```
1741 Перебор — foreach (UhtChildProperty child in EnumerateChildProperties(identifier, UhtChildPropertyOrder.Reverse))
1743   Вызывает child.Property.AppendParamsPtr(builder, context, child.Identifier, tabs)
1745 Вызывает builder.AppendTabs(tabs).Append($"(const UECodeGen_Private::FPropertyParamsBase*)&{identifier.MakeStatics()},\r\n")
1746 Возвращает builder
```

<a id="sym-18870"></a>

## AppendConstInitDecl

Source/Programs/Shared/EpicGames.UHT/Types/UhtProperty.cs, строка 1761 · method

```
AppendConstInitDecl(StringBuilder builder, IUhtPropertyMemberContext context, UhtCppIdentifier identifier, int tabs)
```

AST · строки 1761–1770

```
1763 Вызывает AppendCommonDecl(builder, context, identifier, tabs)
1764 Перебор — foreach (UhtChildProperty child in EnumerateChildProperties(identifier, UhtChildPropertyOrder.Reverse))
1766   Вызывает child.Property.AppendConstInitDecl(builder, context, child.Identifier, tabs)
1768 Вызывает AppendConstInitDecl(builder, this, identifier, tabs, EngineClassName)
1769 Возвращает builder
```

<a id="sym-18871"></a>

## AppendConstInitDecl

Source/Programs/Shared/EpicGames.UHT/Types/UhtProperty.cs, строка 1783 · method

```
AppendConstInitDecl(StringBuilder builder, UhtProperty property, UhtCppIdentifier identifier, int tabs, string engineClassName)
```

AST · строки 1783–1788

```
1785 Объявляет — string? typePrefix = property.HasGetterOrSetter ? "TPropertyWithSetterAndGetter<" : null;
1786 Объявляет — string? typeSuffix = property.HasGetterOrSetter ? ">" : null;
1787 Возвращает builder.AppendTabs(tabs).Append($"static UE_CONSTINIT_UOBJECT_DECL TNoDestroy<{typePrefix}F{engineClassName}{typeSuffix}> {identifier};\r\n")
```

<a id="sym-18872"></a>

## AppendConstInitDef

Source/Programs/Shared/EpicGames.UHT/Types/UhtProperty.cs, строка 1800 · method

```
AppendConstInitDef(StringBuilder builder, IUhtPropertyMemberContext context, UhtCppIdentifier identifier, Action<StringBuilder>? outerFunc, string? offset, int tabs)
```

AST · строки 1800–1810

```
1802 Вызывает AppendCommonDef(builder, context, identifier, tabs)
1803 Перебор — foreach (UhtChildProperty child in EnumerateChildProperties(identifier, UhtChildPropertyOrder.Reverse))
1805   Вызывает child.Property.AppendConstInitDef(builder, context, child.Identifier, (builder) => AppendConstInitPtr(builder, identifier, tabs, ""), child.Offset, tabs)
1808 Вызывает AppendConstInitDefImpl(builder, context, identifier, outerFunc, offset, tabs)
1809 Возвращает builder
```

<a id="sym-18873"></a>

## AppendConstInitDefImpl

Source/Programs/Shared/EpicGames.UHT/Types/UhtProperty.cs, строка 1822 · method

```
AppendConstInitDefImpl(StringBuilder builder, IUhtPropertyMemberContext context, UhtCppIdentifier identifier, Action<StringBuilder>? outerFunc, string? offset, int tabs)
```

AST · строки 1822–1828

```
1824 Вызывает AppendConstInitDefStart(builder, this, context, identifier, outerFunc, offset, tabs, EngineClassName)
1825 Вызывает AppendConstInitDefExtra(builder, context, identifier)
1826 Вызывает AppendConstInitDefEnd(builder, this, context)
1827 Возвращает builder
```

<a id="sym-18874"></a>

## AppendConstInitDefExtra

Source/Programs/Shared/EpicGames.UHT/Types/UhtProperty.cs, строка 1837 · method

```
AppendConstInitDefExtra(StringBuilder builder, IUhtPropertyMemberContext context, UhtCppIdentifier identifier)
```

AST · строки 1837–1844

```
1839 Перебор — foreach (UhtChildProperty child in EnumerateChildProperties(identifier, UhtChildPropertyOrder.Forward))
1841   Вызывает child.Property.AppendConstInitPtr(builder, child.Identifier, 0, ", ")
1843 Возвращает builder
```

<a id="sym-18875"></a>

## AppendConstInitDefStart

Source/Programs/Shared/EpicGames.UHT/Types/UhtProperty.cs, строка 1858 · method

```
AppendConstInitDefStart(StringBuilder builder, UhtProperty property, IUhtPropertyMemberContext context, UhtCppIdentifier identifier, Action<StringBuilder>? outerFunc, string? offset, int tabs, string engineClassName)
```

AST · строки 1858–1950

```
1861 Объявляет — string? typePrefix = property.HasGetterOrSetter ? "TPropertyWithSetterAndGetter<" : null;
1862 Объявляет — string? typeSuffix = property.HasGetterOrSetter ? ">" : null;
1863 Вызывает builder.AppendTabs(tabs) .Append($"UE_CONSTINIT_UOBJECT_DECL TNoDestroy<{typePrefix}F{engineClassName}{typeSuffix}> {identifier.MakeStatics()}{{NoDestroyConstEval, ")
1866 Если property.HasGetterOrSetter
1868   Если property.PropertyExportFlags.HasAnyFlags(UhtPropertyExportFlags.SetterFound)
1870     Вызывает builder.Append('&').Append(property.Outer!.SourceName).Append("::").AppendPropertySetterWrapperName(property).Append(", ")
1873   Иначе
1874     Вызывает builder.Append("nullptr, ")
1877   Если property.PropertyExportFlags.HasAnyFlags(UhtPropertyExportFlags.GetterFound)
1879     Вызывает builder.Append('&').Append(property.Outer!.SourceName).Append("::").AppendPropertyGetterWrapperName(property).Append(", ")
1882   Иначе
1883     Вызывает builder.Append("nullptr, ")
1887 Вызывает builder.Append($"UE::CodeGen::ConstInit::FPropertyParams{{ .Owner = ")
1888 Если outerFunc is not null
1890   Вызывает outerFunc(builder)
1891   Вызывает builder.Append(", ")
1893 Иначе
1893   Если property.Outer is UhtPartial partial
1895     Вызывает builder.Append($"&{context.GetSingletonName(partial.OwnerClass, UhtSingletonType.ConstInit)}, ")
1897   Иначе
1897     Если property.Outer is UhtObject obj
1899       Вызывает builder.Append($"&{context.GetSingletonName(obj, UhtSingletonType.ConstInit)}, ")
1902     Иначе
1903       Выбрасывает исключение — throw new UhtException("Property had an outer which was not a UhtObject and no outerFunc was passed");
1906 Если property.NextProperty is not null
1908   Вызывает builder.Append(".NextProperty = ")
1909   Если property.NextProperty.Next.Count > 1
1912     Вызывает builder.Append($"GetNextProperty_{property.EngineName}(), ")
1915   Иначе
1917     Объявляет — UhtProperty? next = property.NextProperty.Next[0];
1918     Вызывает builder.AppendConstInitPtr(next, UhtNames.GetPropertyIdentifier(next), 0, ", ")
1921 Вызывает builder.Append(".NameUTF8 = UTF8TEXT(").AppendUTF8LiteralString(property.EngineName).Append("), ")
1922 Если property.RepNotifyName is not null
1924   Вызывает builder.Append(".RepNotifyFuncUTF8 = UTF8TEXT(").AppendUTF8LiteralString(property.RepNotifyName).Append("), ")
1926 Вызывает builder.Append(".PropertyFlags = ").AppendFlags(property.PropertyFlags).Append(", ")
1928 Вызывает builder.Append(".ArrayDim = ").AppendArrayDim(property, context).Append(", ")
1930 Если !String.IsNullOrEmpty(offset)
1932   Вызывает builder.Append($".Offset = {offset}, ")
1935 Иначе
1936   Вызывает builder.Append($".Offset = STRUCT_OFFSET({context.OuterIdentifier}, {property.SourceName}), ")
1938 Вызывает builder.Append(".ElementSize = 0, ")
1940 Если !context.IsLegacy || property.MetaData.IsEmpty()
1942   Вызывает builder.Append("IF_WITH_METADATA(.MetaData = {},)")
1945 Иначе
1946   Вызывает builder.Append($"IF_WITH_METADATA(.MetaData = MakeConstArrayView({identifier.MakeStatics()}_MetaData),)")
1948 Вызывает builder.Append("}, ")
1949 Возвращает builder
```

<a id="sym-18876"></a>

## AppendConstInitDefEnd

Source/Programs/Shared/EpicGames.UHT/Types/UhtProperty.cs, строка 1959 · method

```
AppendConstInitDefEnd(StringBuilder builder, UhtProperty property, IUhtPropertyMemberContext context)
```

AST · строки 1959–1966

```
1961 Вызывает builder .Append(" };") .AppendObjectHashes(property, context) .Append("\r\n")
1965 Возвращает builder
```

<a id="sym-18877"></a>

## AppendConstInitPtr

Source/Programs/Shared/EpicGames.UHT/Types/UhtProperty.cs, строка 1976 · method

```
AppendConstInitPtr(StringBuilder builder, UhtCppIdentifier identifier, int tabs, string? post)
```

AST · строки 1976–1980

```
1978 Вызывает builder.AppendTabs(tabs).Append($"&{identifier.MakeStatics()}{post}")
1979 Возвращает builder
```

<a id="sym-18878"></a>

## AppendGetNextProperty

Source/Programs/Shared/EpicGames.UHT/Types/UhtProperty.cs, строка 1988 · method

```
AppendGetNextProperty(StringBuilder builder, int tabs)
```

AST · строки 1988–1998

```
1990 Если NextProperty?.Next?.Count > 1
1993   Вызывает builder.AppendTabs(tabs).Append("static consteval FProperty* GetNextProperty_").Append(EngineName).Append("() {\r\n")
1994   Вызывает builder.AppendScopeLink(NextProperty, tabs + 1, "return ", ";\r\n")
1995   Вызывает builder.AppendTabs(tabs).Append("}\r\n")
1997 Возвращает builder
```

<a id="sym-18879"></a>

## AppendFunctionThunkParameterGet

Source/Programs/Shared/EpicGames.UHT/Types/UhtProperty.cs, строка 2006 · method

```
AppendFunctionThunkParameterGet(StringBuilder builder)
```

AST · строки 2006–2051

```
2008 Вызывает builder.Append("P_GET_")
2009 Если ArrayDimensions != null
2011   Вызывает builder.Append("ARRAY")
2014 Иначе
2015   Вызывает builder.Append(PGetMacroText)
2017 Если PropertyFlags.HasAnyFlags(EPropertyFlags.OutParm)
2019   Если PGetPassAsNoPtr
2021     Вызывает builder.Append("_REF_NO_PTR")
2024   Иначе
2025     Вызывает builder.Append("_REF")
2028 Вызывает builder.Append('(')
2029 Если ArrayDimensions != null
2031   Вызывает builder.AppendFunctionThunkParameterArrayType(this).Append(',')
2034 Иначе
2035   Выбор ветви — switch (PGetTypeArgument)
2036     Операция — { case UhtPGetArgumentType.None: break; case UhtPGetArgumentType.EngineClass: builder.Append('F').Append(EngineClassName).Append(','); break; case UhtPGetArgumentType.TypeText: builder.AppendFunctionThunkParameterArgType(this).Append(','); break; }
2049 Вызывает builder.AppendFunctionThunkParameterName(this).Append(')')
2050 Возвращает builder
```

<a id="sym-18880"></a>

## AppendFunctionThunkParameterArg

Source/Programs/Shared/EpicGames.UHT/Types/UhtProperty.cs, строка 2058 · method

```
AppendFunctionThunkParameterArg(StringBuilder builder)
```

AST · строки 2058–2061

```
2060 Возвращает builder.AppendFunctionThunkParameterName(this)
```

<a id="sym-18881"></a>

## AppendFunctionThunkParameterName

Source/Programs/Shared/EpicGames.UHT/Types/UhtProperty.cs, строка 2068 · method

```
AppendFunctionThunkParameterName(StringBuilder builder)
```

AST · строки 2068–2077

```
2070 Вызывает builder.Append(FunctionParameterThunkPrefix)
2071 Если PropertyFlags.HasAnyFlags(EPropertyFlags.OutParm)
2073   Вызывает builder.Append("Out_")
2075 Вызывает builder.Append(EngineName)
2076 Возвращает builder
```

<a id="sym-18882"></a>

## AppendVerseArgumentUnmarshal

Source/Programs/Shared/EpicGames.UHT/Types/UhtProperty.cs, строка 2086 · method

```
AppendVerseArgumentUnmarshal(StringBuilder builder, bool isVerseVM)
```

AST · строки 2086–2100

```
2088 Если PropertyExportFlags.HasAnyFlags(UhtPropertyExportFlags.VerseNamed)
2090   Если !isVerseVM && (PropertyExportFlags.HasAnyFlags(UhtPropertyExportFlags.VerseDefaultValue) || DefaultValueTokens != null)
2092     Возвращает AppendTypedVerseArgumentUnmarshal(builder)
2095   Иначе
2096     Возвращает builder.Append($"V_MARSHAL_PARAM_TYPED({SourceName}, V_COMMA_SEPARATED(").AppendFunctionThunkParameterArgType(this, true).Append("))")
2099 Возвращает AppendTypedVerseArgumentUnmarshal(builder)
```

<a id="sym-18883"></a>

## AppendTypedVerseArgumentUnmarshal

Source/Programs/Shared/EpicGames.UHT/Types/UhtProperty.cs, строка 2108 · method

```
AppendTypedVerseArgumentUnmarshal(StringBuilder builder)
```

AST · строки 2108–2111

```
2110 Возвращает builder.Append($"V_MARSHAL_PARAM_TYPED({SourceName}, V_COMMA_SEPARATED(").AppendFunctionThunkParameterArgType(this, true).Append("))")
```

<a id="sym-18884"></a>

## AppendNullConstructorArg

Source/Programs/Shared/EpicGames.UHT/Types/UhtProperty.cs, строка 2119 · method

```
AppendNullConstructorArg(StringBuilder builder, bool isInitializer)
```

Явное объявление · строки 2119–2119

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-18885"></a>

## GetUserFacingDecl

Source/Programs/Shared/EpicGames.UHT/Types/UhtProperty.cs, строка 2125 · method

```
GetUserFacingDecl()
```

AST · строки 2125–2130

```
2127 Объявляет — StringBuilder builder = new();
2128 Вызывает AppendText(builder, UhtPropertyTextType.Generic)
2129 Возвращает builder.ToString()
```

<a id="sym-18886"></a>

## GetRigVMType

Source/Programs/Shared/EpicGames.UHT/Types/UhtProperty.cs, строка 2136 · method

```
GetRigVMType()
```

AST · строки 2136–2141

```
2138 Объявляет — using BorrowStringBuilder borrower = new(StringBuilderCache.Small);
2139 Вызывает AppendText(borrower.StringBuilder, UhtPropertyTextType.RigVMType)
2140 Возвращает borrower.StringBuilder.ToString()
```

<a id="sym-18887"></a>

## AppendObjectHashes

Source/Programs/Shared/EpicGames.UHT/Types/UhtProperty.cs, строка 2149 · method

```
AppendObjectHashes(StringBuilder builder, int startingLength, IUhtPropertyMemberContext context)
```

AST · строки 2149–2151

```
2150 Пустое тело функции.
```

<a id="sym-18888"></a>

## GetMangledEngineName

Source/Programs/Shared/EpicGames.UHT/Types/UhtProperty.cs, строка 2157 · method

```
GetMangledEngineName()
```

AST · строки 2157–2168

```
2159 Если PropertyFlags.HasAnyFlags(EPropertyFlags.ReturnParm)
2161   Возвращает (false, EngineName)
2163 Если Outer is UhtField fieldObj && fieldObj.IsVerseField
2165   Возвращает VerseNameMangling.MangleCasedName(String.IsNullOrEmpty(VerseNameOverride) ? StrippedEngineName : VerseNameOverride)
2167 Возвращает (false, EngineName)
```

<a id="sym-18889"></a>

## SanitizeDefaultValue

Source/Programs/Shared/EpicGames.UHT/Types/UhtProperty.cs, строка 2180 · method

```
SanitizeDefaultValue(IUhtTokenReader defaultValueReader, StringBuilder innerDefaultValue)
```

Явное объявление · строки 2180–2180

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-18890"></a>

## ResolveSelf

Source/Programs/Shared/EpicGames.UHT/Types/UhtProperty.cs, строка 2185 · method

```
ResolveSelf(UhtResolvePhase phase)
```

AST · строки 2185–2283

```
2187 Объявляет — bool result = base.ResolveSelf(phase);
2189 Выбор ветви — switch (phase)
2190   Операция — { case UhtResolvePhase.Final: if (ArrayDimensions != null) { ReadOnlySpan<char> dim = ArrayDimensions.AsSpan(); bool again; do { again = false; // Remove any irrelevant whitespace dim = dim.Trim(); // Remove any outer brackets if (dim.Length > 0 && dim[0] == '(') { for (int index = 1, depth = 1; index < dim.Length; ++index) { if (dim[index] == ')') { if (--depth == 0) { if (index == dim.Length - 1) { dim = dim[1..index]; again = true; } break; } } else if (dim[index] == '(') { ++depth; } } } // Remove any well known casts if (dim.Length > 0) { foreach (string cast in s_casts) { if (dim.StartsWith(cast, StringComparison.Ordinal)) { dim = dim[cast.Length..]; again = true; break; } } } } while (again && dim.Length > 0); //COMPATIBILITY-TODO - This method is more robust, but causes differences. See UhtSession for future // plans on fix in //// Now try to see if this is an enum //UhtEnum? Enum = null; //int Sep = Dim.IndexOf("::"); //if (Sep >= 0) //{ // //COMPATIBILITY-TODO "Bob::Type::Value" did not generate a match with the old code // if (Dim.LastIndexOf("::") != Sep) // { // break; // } // Dim = Dim.Slice(0, Sep); //} //else //{ // Enum = Session.FindRegularEnumValue(Dim.ToString()); //} //if (Enum == null) //{ // Enum = Session.FindType(Outer, UhtFindOptions.Enum | UhtFindOptions.SourceName, Dim.ToString()) as UhtEnum; //} //if (Enum != null) //{ // MetaData.Add(UhtNames.ArraySizeEnum, Enum.GetPathName()); //} if (dim.Length > 0 && !UhtFCString.IsDigit(dim[0])) { UhtEnum? enumObj = Session.FindRegularEnumValue(dim.ToString()); enumObj ??= Session.FindType(Outer, UhtFindOptions.Enum | UhtFindOptions.SourceName, dim.ToString()) as UhtEnum; if (enumObj != null) { MetaData.Add(UhtNames.ArraySizeEnum, enumObj.PathName); } } } break; }
2282 Возвращает result
```

<a id="sym-18891"></a>

## ScanForInstancedReferenced

Source/Programs/Shared/EpicGames.UHT/Types/UhtProperty.cs, строка 2291 · method

```
ScanForInstancedReferenced(bool deepScan)
```

AST · строки 2291–2294

```
2293 Возвращает false
```

<a id="sym-18892"></a>

## Validate

Source/Programs/Shared/EpicGames.UHT/Types/UhtProperty.cs, строка 2299 · method

```
Validate(UhtValidationOptions options)
```

AST · строки 2299–2353

```
2301 Записывает в options значение base.Validate(options)
2304 Если Outer == null
2306   Возвращает options
2310 Если options.HasAnyFlags(UhtValidationOptions.Shadowing) && PropertyCategory != UhtPropertyCategory.Return
2314   Объявляет — UhtType? existing = Outer.FindType(UhtFindOptions.PropertyOrFunction | UhtFindOptions.EngineName | UhtFindOptions.SelfOnly, EngineName);
2315   Если existing == this
2317     Записывает в existing значение Outer.FindType(UhtFindOptions.PropertyOrFunction | UhtFindOptions.EngineName | UhtFindOptions.ParentsOnly | UhtFindOptions.NoGlobal | UhtFindOptions.NoIncludes, EngineName)
2320   Если existing != null && existing != this
2322     Если existing is UhtProperty existingProperty
2326       Объявляет — bool existingPropDeprecated = existingProperty.PropertyFlags.HasAnyFlags(EPropertyFlags.Deprecated);
2327       Объявляет — bool newPropDeprecated = PropertyCategory == UhtPropertyCategory.Member && PropertyFlags.HasAnyFlags(EPropertyFlags.Deprecated);
2335       Объявляет — bool appearsLater = existingProperty.HeaderFile == HeaderFile && existingProperty.LineNumber > LineNumber;
2336       Если !newPropDeprecated && !existingPropDeprecated && !appearsLater
2338         Вызывает LogShadowingError(existingProperty)
2341     Иначе
2341       Если existing is UhtFunction existingFunction
2343         Если PropertyCategory == UhtPropertyCategory.Member
2345           Вызывает LogShadowingError(existingFunction)
2351 Вызывает Validate((UhtStruct)Outer, this, options)
2352 Возвращает options
```

<a id="sym-18893"></a>

## LogShadowingError

Source/Programs/Shared/EpicGames.UHT/Types/UhtProperty.cs, строка 2355 · method

```
LogShadowingError(UhtType shadows)
```

AST · строки 2355–2358

```
2357 Вызывает this.LogError($"{PropertyCategory.GetHintText()}: '{SourceName}' cannot be defined in '{Outer?.SourceName}' as it is already defined in scope '{shadows.Outer?.SourceName}' (shadowing is not allowed)")
```

<a id="sym-18894"></a>

## Validate

Source/Programs/Shared/EpicGames.UHT/Types/UhtProperty.cs, строка 2367 · method

```
Validate(UhtStruct outerStruct, UhtProperty outermostProperty, UhtValidationOptions options)
```

AST · строки 2367–2487

```
2370 Если options.HasAnyFlags(UhtValidationOptions.Deprecated) && !Deprecated
2372   Вызывает ValidateDeprecated()
2376 Если ArrayDimensions != null
2378   Выбор ветви — switch (PropertyCategory)
2379     Операция — { case UhtPropertyCategory.Return: this.LogError("Arrays aren't allowed as return types"); break; case UhtPropertyCategory.RegularParameter: case UhtPropertyCategory.ReplicatedParameter: this.LogError("Arrays aren't allowed as function parameters"); break; }
2390   Если this is UhtContainerBaseProperty
2392     Вызывает this.LogError("Static arrays of containers are not allowed")
2395   Если this is UhtBoolProperty
2397     Вызывает this.LogError("Bool arrays are not allowed")
2401 Если !options.HasAnyFlags(UhtValidationOptions.IsKey) && PropertyFlags.HasAnyFlags(EPropertyFlags.PersistentInstance) && !PropertyCaps.HasAnyFlags(UhtPropertyCaps.CanBeInstanced)
2403   Вызывает this.LogError("'Instanced' is only allowed on an object property, an array of objects, a set of objects, or a map with an object value type.")
2406 Если PropertyFlags.HasAnyFlags(EPropertyFlags.Config) && !PropertyCaps.HasAnyFlags(UhtPropertyCaps.CanHaveConfig)
2408   Вызывает this.LogError("Not allowed to use 'config' with object variables")
2411 Если PropertyFlags.HasAnyFlags(EPropertyFlags.ExposeOnSpawn)
2413   Если PropertyFlags.HasAnyFlags(EPropertyFlags.DisableEditOnInstance)
2415     Вызывает this.LogWarning("Property cannot have both 'DisableEditOnInstance' and 'ExposeOnSpawn' flags")
2417   Если !PropertyFlags.HasAnyFlags(EPropertyFlags.BlueprintVisible)
2419     Вызывает this.LogWarning("Property cannot have 'ExposeOnSpawn' without 'BlueprintVisible' flag.")
2423 Если PropertyFlags.HasAnyFlags(EPropertyFlags.BlueprintAssignable) && !PropertyCaps.HasAnyFlags(UhtPropertyCaps.CanBeBlueprintAssignable)
2425   Вызывает this.LogError("'BlueprintAssignable' is only allowed on multicast delegate properties")
2428 Если PropertyFlags.HasAnyFlags(EPropertyFlags.BlueprintCallable) && !PropertyCaps.HasAnyFlags(UhtPropertyCaps.CanBeBlueprintCallable)
2430   Вызывает this.LogError("'BlueprintCallable' is only allowed on multicast delegate properties")
2433 Если PropertyFlags.HasAnyFlags(EPropertyFlags.BlueprintAuthorityOnly) && !PropertyCaps.HasAnyFlags(UhtPropertyCaps.CanBeBlueprintAuthorityOnly)
2435   Вызывает this.LogError("'BlueprintAuthorityOnly' is only allowed on multicast delegate properties")
2439 Объявляет — EPropertyFlags transients = PropertyFlags & (EPropertyFlags.DuplicateTransient | EPropertyFlags.TextExportTransient | EPropertyFlags.NonPIEDuplicateTransient);
2440 Если transients != 0 && outerStruct is not UhtClass
2442   Вызывает this.LogError($"'{String.Join(", ", transients.ToStringList(false))}' specifier(s) are only allowed on class member variables")
2445 Если PropertyExportFlags.HasAnyFlags(UhtPropertyExportFlags.TVal) && PropertyCategory != UhtPropertyCategory.Member
2447   Вызывает this.LogError($"'TVal' is only valid on member variables")
2450 Если PropertyExportFlags.HasAnyFlags(UhtPropertyExportFlags.TPtr) && PropertyCategory != UhtPropertyCategory.Member
2452   Вызывает this.LogError($"'TPtr' is only valid on member variables")
2455 Если PropertyExportFlags.HasAnyFlags(UhtPropertyExportFlags.TVerseTask)
2457   Объявляет — bool isValid = PropertyCategory == UhtPropertyCategory.Return && outerStruct.IsVerseField && outerStruct is UhtFunction function && function.FunctionExportFlags.HasAnyFlags(UhtFunctionExportFlags.VerseNativeCallable);
2458   Если !isValid
2460     Вызывает this.LogError($"'TVerseTask' is only valid on the return value for Verse native_callable functions")
2464 Если outerStruct.IsVerseField && !PropertyCaps.HasAnyFlags(UhtPropertyCaps.SupportsVerse)
2466   Вызывает this.LogError($"Property type '{outermostProperty.TypeTokens}' isn't support as a Verse type")
2469 Если !options.HasAnyFlags(UhtValidationOptions.IsKeyOrValue)
2471   Выбор ветви — switch (PropertyCategory)
2472     Операция — { case UhtPropertyCategory.Member: ValidateMember(outerStruct, options); break; case UhtPropertyCategory.RegularParameter: case UhtPropertyCategory.ReplicatedParameter: ValidateFunctionArgument((UhtFunction)outerStruct, options); break; case UhtPropertyCategory.Return: break; }
2486 Завершает вызов без значения
```

<a id="sym-18895"></a>

## ValidateDeprecated

Source/Programs/Shared/EpicGames.UHT/Types/UhtProperty.cs, строка 2492 · method

```
ValidateDeprecated()
```

AST · строки 2492–2494

```
2493 Пустое тело функции.
```

<a id="sym-18896"></a>

## ValidateFunctionArgument

Source/Programs/Shared/EpicGames.UHT/Types/UhtProperty.cs, строка 2499 · method

```
ValidateFunctionArgument(UhtFunction func, UhtValidationOptions options)
```

AST · строки 2499–2540

```
2501 Если func.FunctionFlags.HasAnyFlags(EFunctionFlags.Net)
2503   Если PropertyFlags.HasExactFlags(EPropertyFlags.ReferenceParm | EPropertyFlags.ConstParm, EPropertyFlags.ReferenceParm)
2505     Вызывает this.LogError($"Replicated parameters cannot be passed by non-const reference")
2508   Если func.FunctionFlags.HasAnyFlags(EFunctionFlags.NetRequest)
2510     Если PropertyFlags.HasExactFlags(EPropertyFlags.OutParm | EPropertyFlags.RepSkip, EPropertyFlags.OutParm)
2513       Вызывает this.LogError("Service request functions cannot contain out parameters, unless marked NotReplicated")
2517   Иначе
2518     Если PropertyFlags.HasAnyFlags(EPropertyFlags.OutParm)
2520       Вызывает this.LogError("Replicated functions cannot contain out parameters")
2523     Если PropertyFlags.HasAnyFlags(EPropertyFlags.RepSkip)
2526       Вызывает this.LogError("Only service request functions cannot contain NotReplicated parameters")
2532 Если func.FunctionFlags.HasAnyFlags(EFunctionFlags.BlueprintEvent | EFunctionFlags.BlueprintCallable)
2535   Если s_invalidParamNames.Contains(SourceName)
2537     Вызывает this.LogError($"Parameter name '{SourceName}' in function is invalid, '{SourceName}' is a reserved name.")
```

<a id="sym-18897"></a>

## ValidateMember

Source/Programs/Shared/EpicGames.UHT/Types/UhtProperty.cs, строка 2547 · method

```
ValidateMember(UhtStruct structObj, UhtValidationOptions options)
```

AST · строки 2547–2606

```
2549 Если !options.HasAnyFlags(UhtValidationOptions.IsKeyOrValue)
2552   Если !MetaData.TryGetValue(UhtNames.Category, out string? category)
2554     Если PropertyFlags.HasAnyFlags(EPropertyFlags.Edit | EPropertyFlags.BlueprintVisible)
2556       Если Module.IsPartOfEngine
2558         Вызывает this.LogError("An explicit Category specifier is required for any property exposed to the editor or Blueprints in an Engine module.")
2564   Если !String.IsNullOrEmpty(category) && !PropertyFlags.HasAnyFlags(EPropertyFlags.Edit | EPropertyFlags.BlueprintVisible | EPropertyFlags.BlueprintAssignable | EPropertyFlags.BlueprintCallable)
2567     Вызывает this.LogWarning("Property has a Category set but is not exposed to the editor or Blueprints with EditAnywhere, BlueprintReadWrite, " + "VisibleAnywhere, BlueprintReadOnly, BlueprintAssignable, BlueprintCallable keywords.")
2573 Если !PropertyFlags.HasAnyFlags(EPropertyFlags.Edit)
2575   Если PropertyFlags.HasAnyFlags(EPropertyFlags.DisableEditOnInstance)
2577     Вызывает this.LogError("Property cannot have 'DisableEditOnInstance' without being editable")
2580   Если PropertyFlags.HasAnyFlags(EPropertyFlags.DisableEditOnTemplate)
2582     Вызывает this.LogError("Property cannot have 'DisableEditOnTemplate' without being editable")
2586 Объявляет — string exposeOnSpawnValue = MetaData.GetValueOrDefault(UhtNames.ExposeOnSpawn);
2587 Если exposeOnSpawnValue.Equals("true", StringComparison.OrdinalIgnoreCase) && !PropertyCaps.HasAnyFlags(UhtPropertyCaps.CanExposeOnSpawn)
2589   Вызывает this.LogError("ExposeOnSpawn - Property cannot be exposed")
2592 Если PropertyExportFlags.HasAnyFlags(UhtPropertyExportFlags.FieldNotify)
2594   Если Outer is UhtClass classObj
2596     Если classObj.ClassType != UhtClassType.Class
2598       Вызывает this.LogError("FieldNotify are not valid on UInterface.")
2602   Иначе
2603     Вызывает this.LogError("FieldNotify property are only valid as UClass member variable.")
```

<a id="sym-18898"></a>

## ValidateStructPropertyOkForNet

Source/Programs/Shared/EpicGames.UHT/Types/UhtProperty.cs, строка 2639 · method

```
ValidateStructPropertyOkForNet(UhtProperty referencingProperty)
```

AST · строки 2639–2642

```
2641 Возвращает true
```

<a id="sym-18899"></a>

## IsAllowedInOptionalClass

Source/Programs/Shared/EpicGames.UHT/Types/UhtProperty.cs, строка 2665 · method

```
IsAllowedInOptionalClass([NotNullWhen(false)] out string? propPath)
```

AST · строки 2665–2669

```
2667 Записывает в propPath значение null
2668 Возвращает true
```

<a id="sym-18900"></a>

## CollectReferences

Source/Programs/Shared/EpicGames.UHT/Types/UhtProperty.cs, строка 2674 · method

```
CollectReferences(IUhtReferenceCollector collector)
```

AST · строки 2674–2681

```
2676 Вызывает CollectReferencesInternal(collector, PropertyFlags.HasAnyFlags(EPropertyFlags.ParmFlags), false)
2677 Если Outer is UhtObject outerObject
2679   Вызывает collector.AddObjectReference(outerObject, UhtSingletonType.ConstInit)
```

<a id="sym-18901"></a>

## CollectReferencesInternal

Source/Programs/Shared/EpicGames.UHT/Types/UhtProperty.cs, строка 2690 · method

```
CollectReferencesInternal(IUhtReferenceCollector collector, bool addForwardDeclarations, bool isTemplateProperty)
```

AST · строки 2690–2692

```
2691 Пустое тело функции.
```

<a id="sym-18902"></a>

## EnumerateReferencedTypes

Source/Programs/Shared/EpicGames.UHT/Types/UhtProperty.cs, строка 2698 · method

```
EnumerateReferencedTypes()
```

AST · строки 2698–2701

```
2700 Возвращает []
```

<a id="sym-18903"></a>

## NeedsGCBarrierWhenPassedToFunction

Source/Programs/Shared/EpicGames.UHT/Types/UhtProperty.cs, строка 2709 · method

```
NeedsGCBarrierWhenPassedToFunction(UhtFunction function)
```

AST · строки 2709–2716

```
2711 Если RefQualifier != UhtPropertyRefQualifier.NonConstRef
2713   Возвращает false
2715 Возвращает NeedsGCBarrierWhenPassedToFunctionImpl(function)
```

<a id="sym-18904"></a>

## NeedsGCBarrierWhenPassedToFunctionImpl

Source/Programs/Shared/EpicGames.UHT/Types/UhtProperty.cs, строка 2722 · method

```
NeedsGCBarrierWhenPassedToFunctionImpl(UhtFunction uhtFunction)
```

AST · строки 2722–2725

```
2724 Возвращает false
```

<a id="sym-18905"></a>

## IsSameType

Source/Programs/Shared/EpicGames.UHT/Types/UhtProperty.cs, строка 2734 · method

```
IsSameType(UhtProperty other)
```

Явное объявление · строки 2734–2734

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-18906"></a>

## MatchesType

Source/Programs/Shared/EpicGames.UHT/Types/UhtProperty.cs, строка 2741 · method

```
MatchesType(UhtProperty other)
```

AST · строки 2741–2760

```
2743 Если PropertyFlags.HasAnyFlags(EPropertyFlags.OutParm)
2745   Если !other.PropertyFlags.HasAnyFlags(EPropertyFlags.OutParm)
2747     Возвращает false
2750   Если PropertyFlags.HasAnyFlags(EPropertyFlags.ConstParm) && !other.PropertyFlags.HasAnyFlags(EPropertyFlags.ConstParm)
2752     Возвращает false
2755 Если IsStaticArray != other.IsStaticArray
2757   Возвращает false
2759 Возвращает IsSameType(other)
```

<a id="sym-18907"></a>

## AppendPropertyText

Source/Programs/Shared/EpicGames.UHT/Types/UhtProperty.cs, строка 2778 · method

```
AppendPropertyText(this StringBuilder builder, UhtProperty property, UhtPropertyTextType textType, bool isTemplateArgument = false)
```

AST · строки 2778–2786

```
2780 Если textType == UhtPropertyTextType.GetterRetVal || textType == UhtPropertyTextType.SetterParameterArgType
2782   Возвращает builder.AppendFullDecl(property, textType, true)
2785 Возвращает property.AppendText(builder, textType, isTemplateArgument)
```

<a id="sym-18908"></a>

## AppendParamsDecl

Source/Programs/Shared/EpicGames.UHT/Types/UhtProperty.cs, строка 2797 · method

```
AppendParamsDecl(this StringBuilder builder, UhtProperty property, IUhtPropertyMemberContext context, UhtCppIdentifier identifier, int tabs)
```

AST · строки 2797–2800

```
2799 Возвращает property.AppendParamsDecl(builder, context, identifier, tabs)
```

<a id="sym-18909"></a>

## AppendParamsDef

Source/Programs/Shared/EpicGames.UHT/Types/UhtProperty.cs, строка 2812 · method

```
AppendParamsDef(this StringBuilder builder, UhtProperty property, IUhtPropertyMemberContext context, UhtCppIdentifier identifier, string? offset, int tabs)
```

AST · строки 2812–2815

```
2814 Возвращает property.AppendParamsDef(builder, context, identifier, offset, tabs)
```

<a id="sym-18910"></a>

## AppendParamsPtr

Source/Programs/Shared/EpicGames.UHT/Types/UhtProperty.cs, строка 2826 · method

```
AppendParamsPtr(this StringBuilder builder, UhtProperty property, IUhtPropertyMemberContext context, UhtCppIdentifier identifier, int tabs)
```

AST · строки 2826–2829

```
2828 Возвращает property.AppendParamsPtr(builder, context, identifier, tabs)
```

<a id="sym-18911"></a>

## AppendConstInitDecl

Source/Programs/Shared/EpicGames.UHT/Types/UhtProperty.cs, строка 2840 · method

```
AppendConstInitDecl(this StringBuilder builder, UhtProperty property, IUhtPropertyMemberContext context, UhtCppIdentifier identifier, int tabs)
```

AST · строки 2840–2843

```
2842 Возвращает property.AppendConstInitDecl(builder, context, identifier, tabs)
```

<a id="sym-18912"></a>

## AppendConstInitDef

Source/Programs/Shared/EpicGames.UHT/Types/UhtProperty.cs, строка 2856 · method

```
AppendConstInitDef(this StringBuilder builder, UhtProperty property, IUhtPropertyMemberContext context, UhtCppIdentifier identifier, Action<StringBuilder>? outerFunc, string? offset, int tabs)
```

AST · строки 2856–2859

```
2858 Возвращает property.AppendConstInitDef(builder, context, identifier, outerFunc, offset, tabs)
```

<a id="sym-18913"></a>

## AppendConstInitPtr

Source/Programs/Shared/EpicGames.UHT/Types/UhtProperty.cs, строка 2870 · method

```
AppendConstInitPtr(this StringBuilder builder, UhtProperty? property, UhtCppIdentifier identifier, int tabs, string? post)
```

AST · строки 2870–2877

```
2872 Если property is null
2874   Возвращает builder.Append("nullptr").Append(post)
2876 Возвращает property.AppendConstInitPtr(builder, identifier, tabs, post)
```

<a id="sym-18914"></a>

## AppendFullDecl

Source/Programs/Shared/EpicGames.UHT/Types/UhtProperty.cs, строка 2887 · method

```
AppendFullDecl(this StringBuilder builder, UhtProperty property, UhtPropertyTextType textType, bool skipParameterName)
```

AST · строки 2887–2890

```
2889 Возвращает property.AppendFullDecl(builder, textType, skipParameterName)
```

<a id="sym-18915"></a>

## AppendFunctionThunkParameterGet

Source/Programs/Shared/EpicGames.UHT/Types/UhtProperty.cs, строка 2898 · method

```
AppendFunctionThunkParameterGet(this StringBuilder builder, UhtProperty property)
```

AST · строки 2898–2901

```
2900 Возвращает property.AppendFunctionThunkParameterGet(builder)
```

<a id="sym-18916"></a>

## AppendFunctionThunkParameterArrayType

Source/Programs/Shared/EpicGames.UHT/Types/UhtProperty.cs, строка 2910 · method

```
AppendFunctionThunkParameterArrayType(this StringBuilder builder, UhtProperty property, bool isTemplateArgument = false)
```

AST · строки 2910–2913

```
2912 Возвращает property.AppendText(builder, UhtPropertyTextType.FunctionThunkParameterArrayType, isTemplateArgument)
```

<a id="sym-18917"></a>

## AppendFunctionThunkParameterArgType

Source/Programs/Shared/EpicGames.UHT/Types/UhtProperty.cs, строка 2922 · method

```
AppendFunctionThunkParameterArgType(this StringBuilder builder, UhtProperty property, bool isTemplateArgument = false)
```

AST · строки 2922–2925

```
2924 Возвращает property.AppendText(builder, UhtPropertyTextType.FunctionThunkParameterArgType, isTemplateArgument)
```

<a id="sym-18918"></a>

## AppendFunctionThunkParameterArg

Source/Programs/Shared/EpicGames.UHT/Types/UhtProperty.cs, строка 2933 · method

```
AppendFunctionThunkParameterArg(this StringBuilder builder, UhtProperty property)
```

AST · строки 2933–2936

```
2935 Возвращает property.AppendFunctionThunkParameterArg(builder)
```

<a id="sym-18919"></a>

## AppendFunctionThunkReturn

Source/Programs/Shared/EpicGames.UHT/Types/UhtProperty.cs, строка 2944 · method

```
AppendFunctionThunkReturn(this StringBuilder builder, UhtProperty property)
```

AST · строки 2944–2947

```
2946 Возвращает property.AppendText(builder, UhtPropertyTextType.FunctionThunkRetVal)
```

<a id="sym-18920"></a>

## AppendFunctionThunkParameterName

Source/Programs/Shared/EpicGames.UHT/Types/UhtProperty.cs, строка 2955 · method

```
AppendFunctionThunkParameterName(this StringBuilder builder, UhtProperty property)
```

AST · строки 2955–2958

```
2957 Возвращает property.AppendFunctionThunkParameterName(builder)
```

<a id="sym-18921"></a>

## AppendSparse

Source/Programs/Shared/EpicGames.UHT/Types/UhtProperty.cs, строка 2966 · method

```
AppendSparse(this StringBuilder builder, UhtProperty property)
```

AST · строки 2966–2969

```
2968 Возвращает property.AppendText(builder, UhtPropertyTextType.Sparse)
```

<a id="sym-18922"></a>

## AppendNullConstructorArg

Source/Programs/Shared/EpicGames.UHT/Types/UhtProperty.cs, строка 2978 · method

```
AppendNullConstructorArg(this StringBuilder builder, UhtProperty property, bool isInitializer)
```

AST · строки 2978–2982

```
2980 Вызывает property.AppendNullConstructorArg(builder, isInitializer)
2981 Возвращает builder
```

<a id="sym-18923"></a>

## AppendNotifyFunc

Source/Programs/Shared/EpicGames.UHT/Types/UhtProperty.cs, строка 2990 · method

```
AppendNotifyFunc(this StringBuilder builder, UhtProperty property)
```

AST · строки 2990–3001

```
2992 Если property.RepNotifyName != null
2994   Вызывает builder.AppendUTF8LiteralString(property.RepNotifyName)
2997 Иначе
2998   Вызывает builder.Append("nullptr")
3000 Возвращает builder
```

<a id="sym-18924"></a>

## AppendFlags

Source/Programs/Shared/EpicGames.UHT/Types/UhtProperty.cs, строка 3009 · method

```
AppendFlags(this StringBuilder builder, EPropertyFlags propertyFlags)
```

AST · строки 3009–3013

```
3011 Обновляет propertyFlags операцией &= с ~EPropertyFlags.ComputedFlags
3012 Возвращает builder.Append("(EPropertyFlags)0x").AppendFormat(CultureInfo.InvariantCulture, "{0:x16}", (ulong)propertyFlags)
```

<a id="sym-18925"></a>

## AppendArrayDim

Source/Programs/Shared/EpicGames.UHT/Types/UhtProperty.cs, строка 3022 · method

```
AppendArrayDim(this StringBuilder builder, UhtProperty property, IUhtPropertyMemberContext context)
```

AST · строки 3022–3033

```
3024 Если property.ArrayDimensions != null
3026   Вызывает builder.Append($"CPP_ARRAY_DIM({property.SourceName}, {context.OuterIdentifier})")
3029 Иначе
3030   Вызывает builder.Append('1')
3032 Возвращает builder
```

<a id="sym-18926"></a>

## AppendObjectHash

Source/Programs/Shared/EpicGames.UHT/Types/UhtProperty.cs, строка 3044 · method

```
AppendObjectHash(this StringBuilder builder, int startingLength, UhtType referingType, IUhtPropertyMemberContext context, UhtObject? obj)
```

AST · строки 3044–3074

```
3046 Если obj == null
3048   Возвращает builder
3050 Иначе
3050   Если obj is UhtClass classObj
3052     Если classObj.ClassExportFlags.HasAnyFlags(UhtClassExportFlags.NoExport)
3054       Возвращает builder
3057   Иначе
3057     Если obj is UhtScriptStruct scriptStruct
3059       Если scriptStruct.ScriptStructFlags.HasAnyFlags(EStructFlags.NoExport)
3061         Возвращает builder
3065 Вызывает builder.Append(builder.Length == startingLength ? " // " : " ")
3066 Объявляет — IoHash hash = context.GetTypeHash(obj);
3067 Если hash == IoHash.Zero
3069   Объявляет — string type = referingType is UhtProperty ? "property" : "object";
3070   Вызывает referingType.LogError($"The {type} \"{referingType.SourceName}\" references type \"{obj.SourceName}\" but the code generation hash is zero.  Check for circular dependencies or missing includes.")
3072 Вызывает builder.Append(context.GetTypeHash(obj))
3073 Возвращает builder
```

<a id="sym-18927"></a>

## AppendObjectHash

Source/Programs/Shared/EpicGames.UHT/Types/UhtProperty.cs, строка 3084 · method

```
AppendObjectHash(this StringBuilder builder, UhtType referingType, IUhtPropertyMemberContext context, UhtObject? obj)
```

AST · строки 3084–3087

```
3086 Возвращает builder.AppendObjectHash(builder.Length, referingType, context, obj)
```

<a id="sym-18928"></a>

## AppendObjectHashes

Source/Programs/Shared/EpicGames.UHT/Types/UhtProperty.cs, строка 3096 · method

```
AppendObjectHashes(this StringBuilder builder, UhtProperty property, IUhtPropertyMemberContext context)
```

AST · строки 3096–3100

```
3098 Вызывает property.AppendObjectHashes(builder, builder.Length, context)
3099 Возвращает builder
```

<a id="sym-18929"></a>

## AppendSingletonName

Source/Programs/Shared/EpicGames.UHT/Types/UhtProperty.cs, строка 3110 · method

```
AppendSingletonName(this StringBuilder builder, IUhtSingletonNameProvider provider, UhtObject? type, UhtSingletonType singletonType)
```

AST · строки 3110–3113

```
3112 Возвращает builder.Append(provider.GetSingletonName(type, singletonType))
```

<a id="sym-18930"></a>

## AppendPropertyGetterWrapperName

Source/Programs/Shared/EpicGames.UHT/Types/UhtProperty.cs, строка 3121 · method

```
AppendPropertyGetterWrapperName(this StringBuilder builder, UhtProperty property)
```

AST · строки 3121–3124

```
3123 Возвращает builder.Append("Get").Append(property.SourceName).Append("_WrapperImpl")
```

<a id="sym-18931"></a>

## AppendPropertySetterWrapperName

Source/Programs/Shared/EpicGames.UHT/Types/UhtProperty.cs, строка 3132 · method

```
AppendPropertySetterWrapperName(this StringBuilder builder, UhtProperty property)
```

AST · строки 3132–3135

```
3134 Возвращает builder.Append("Set").Append(property.SourceName).Append("_WrapperImpl")
```

<a id="sym-18932"></a>

## AppendPropertyVerseMangledType

Source/Programs/Shared/EpicGames.UHT/Types/UhtProperty.cs, строка 3143 · method

```
AppendPropertyVerseMangledType(this StringBuilder builder, UhtProperty property)
```

AST · строки 3143–3146

```
3145 Возвращает property.AppendText(builder, UhtPropertyTextType.VerseMangledType, false)
```

<a id="sym-18933"></a>

## AppendVerseArgumentUnmarshal

Source/Programs/Shared/EpicGames.UHT/Types/UhtProperty.cs, строка 3156 · method

```
AppendVerseArgumentUnmarshal(this StringBuilder builder, UhtProperty property, bool isVerseVM)
```

AST · строки 3156–3159

```
3158 Возвращает property.AppendVerseArgumentUnmarshal(builder, isVerseVM)
```

<a id="sym-18934"></a>

## HasAnyFlags

Source/Programs/Shared/EpicGames.UHT/Types/UhtScriptStruct.cs, строка 92 · method

```
HasAnyFlags(this UhtRigVMParameterFlags inFlags, UhtRigVMParameterFlags testFlags)
```

AST · строки 92–95

```
94 Возвращает (inFlags & testFlags) != 0
```

<a id="sym-18935"></a>

## HasAllFlags

Source/Programs/Shared/EpicGames.UHT/Types/UhtScriptStruct.cs, строка 103 · method

```
HasAllFlags(this UhtRigVMParameterFlags inFlags, UhtRigVMParameterFlags testFlags)
```

AST · строки 103–106

```
105 Возвращает (inFlags & testFlags) == testFlags
```

<a id="sym-18936"></a>

## HasExactFlags

Source/Programs/Shared/EpicGames.UHT/Types/UhtScriptStruct.cs, строка 115 · method

```
HasExactFlags(this UhtRigVMParameterFlags inFlags, UhtRigVMParameterFlags testFlags, UhtRigVMParameterFlags matchFlags)
```

AST · строки 115–118

```
117 Возвращает (inFlags & testFlags) == matchFlags
```

<a id="sym-18937"></a>

## UhtRigVMParameter

Source/Programs/Shared/EpicGames.UHT/Types/UhtScriptStruct.cs, строка 228 · method

```
UhtRigVMParameter(UhtProperty property, int index)
```

Границы Ctags · строки 228–312

```
230 Записывает в Property значение property
232 Записывает в Name значение property.EngineName
233 Обновляет ParameterFlags операцией |= с property.MetaData.ContainsKey("Constant") ? UhtRigVMParameterFlags.Constant : UhtRigVMParameterFlags.None
234 Обновляет ParameterFlags операцией |= с property.MetaData.ContainsKey("Input") ? UhtRigVMParameterFlags.Input : UhtRigVMParameterFlags.None
235 Обновляет ParameterFlags операцией |= с property.MetaData.ContainsKey("Output") ? UhtRigVMParameterFlags.Output : UhtRigVMParameterFlags.None
236 Обновляет ParameterFlags операцией |= с property.IsEditorOnlyProperty ? UhtRigVMParameterFlags.EditorOnly : UhtRigVMParameterFlags.None
237 Обновляет ParameterFlags операцией |= с property.MetaData.ContainsKey("Singleton") ? UhtRigVMParameterFlags.Singleton : UhtRigVMParameterFlags.None
238 Обновляет ParameterFlags операцией |= с property.MetaData.ContainsKey("Lazy") ? UhtRigVMParameterFlags.IsLazy : UhtRigVMParameterFlags.None
239 Обновляет ParameterFlags операцией |= с property.MetaData.ContainsKey("ExternalVariable") ? UhtRigVMParameterFlags.InputVariable : UhtRigVMParameterFlags.None
245 Если InputVariable
247   Если !Input
249     Вызывает property.LogError($"RigVM Struct '{Property.Outer?.SourceName}' - Member '{Property.SourceName}' has 'ExternalVariable' metadata without 'Input'. ExternalVariable requires Input.")
251   Если Output
253     Вызывает property.LogError($"RigVM Struct '{Property.Outer?.SourceName}' - Member '{Property.SourceName}' has both 'Output' and 'ExternalVariable'. ExternalVariable is not compatible with Output.")
255   Если Constant
257     Вызывает property.LogError($"RigVM Struct '{Property.Outer?.SourceName}' - Member '{Property.SourceName}' has both 'Constant' and 'ExternalVariable'. ExternalVariable is not compatible with Constant.")
259   Если property.MetaData.ContainsKey("Visible")
264     Вызывает property.LogError($"RigVM Struct '{Property.Outer?.SourceName}' - Member '{Property.SourceName}' has both 'Visible' and 'ExternalVariable'. ExternalVariable is not compatible with Visible.")
268   Если IsLazy
270     Вызывает property.LogError($"RigVM Struct '{Property.Outer?.SourceName}' - Member '{Property.SourceName}' has both 'Lazy' and 'ExternalVariable'. ExternalVariable is not compatible with Lazy.")
274 Если property.MetaData.ContainsKey("Visible")
276   Обновляет ParameterFlags операцией |= с UhtRigVMParameterFlags.Constant | UhtRigVMParameterFlags.Input
277   Обновляет ParameterFlags операцией &= с ~UhtRigVMParameterFlags.Output
280 Если EditorOnly
282   Вызывает property.LogError($"RigVM Struct '{Property.Outer?.SourceName}' - Member '{Property.SourceName}' is editor only - WITH_EDITORONLY_DATA not allowed on structs with RIGVM_METHOD.")
285 Если property.PropertyCaps.HasAnyFlags(UhtPropertyCaps.SupportsRigVM)
287   Записывает в Type значение property.GetRigVMType()
288   Если property.PropertyCaps.HasAnyFlags(UhtPropertyCaps.IsRigVMEnum)
290     Обновляет ParameterFlags операцией |= с UhtRigVMParameterFlags.IsEnum
292   Если property.PropertyCaps.HasAnyFlags(UhtPropertyCaps.IsRigVMEnumAsByte)
294     Обновляет ParameterFlags операцией |= с UhtRigVMParameterFlags.IsEnumAsByte
295     Записывает в CastType значение $"TEnumAsByte<{Type}>"
297   Если property.PropertyCaps.HasAnyFlags(UhtPropertyCaps.IsRigVMArray)
299     Обновляет ParameterFlags операцией |= с UhtRigVMParameterFlags.IsArray
300     Если IsConst() && !IsLazy
302       Объявляет — string extendedType = ExtendedType(false);
303       Записывает в CastName значение $"{Name}_{index}_Array"
304       Записывает в CastType значение $"TArrayView<const {extendedType[1..^1]}>"
309 Иначе
310   Вызывает property.LogError($"RigVM Struct '{Property.Outer?.SourceName}' - Member '{Property.SourceName}' type '{Property.GetUserFacingDecl()}' not supported by RigVM.")
```

<a id="sym-18938"></a>

## UhtRigVMParameter

Source/Programs/Shared/EpicGames.UHT/Types/UhtScriptStruct.cs, строка 319 · method

```
UhtRigVMParameter(string name, string type)
```

Границы Ctags · строки 319–323

```
321 Записывает в Name значение name
322 Записывает в Type значение type
```

<a id="sym-18939"></a>

## UhtRigVMParameter

Source/Programs/Shared/EpicGames.UHT/Types/UhtScriptStruct.cs, строка 329 · method

```
UhtRigVMParameter(UhtInputCacheReader reader)
```

Границы Ctags · строки 329–337

```
331 Записывает в Property значение reader.ReadType() as UhtProperty
332 Записывает в Name значение reader.ReadString()
333 Записывает в Type значение reader.ReadString()
334 Записывает в CastName значение reader.ReadOptionalString()
335 Записывает в CastType значение reader.ReadOptionalString()
336 Записывает в ParameterFlags значение (UhtRigVMParameterFlags)reader.ReadUInt64()
```

<a id="sym-18940"></a>

## Write

Source/Programs/Shared/EpicGames.UHT/Types/UhtScriptStruct.cs, строка 343 · method

```
Write(UhtInputCacheWriter writer)
```

AST · строки 343–351

```
345 Вызывает writer.WriteType(Property)
346 Вызывает writer.WriteString(Name)
347 Вызывает writer.WriteString(Type)
348 Вызывает writer.WriteOptionalString(CastName)
349 Вызывает writer.WriteOptionalString(CastType)
350 Вызывает writer.WriteUInt64((ulong)ParameterFlags)
```

<a id="sym-18941"></a>

## NameOriginal

Source/Programs/Shared/EpicGames.UHT/Types/UhtScriptStruct.cs, строка 358 · method

```
NameOriginal(bool castName = false)
```

AST · строки 358–361

```
360 Возвращает castName && CastName != null ? CastName : Name
```

<a id="sym-18942"></a>

## TypeOriginal

Source/Programs/Shared/EpicGames.UHT/Types/UhtScriptStruct.cs, строка 369 · method

```
TypeOriginal(bool castType = false, bool wrapLazyType = true)
```

AST · строки 369–372

```
371 Возвращает GetLazyType(castType && CastType != null ? CastType : Type, wrapLazyType)
```

<a id="sym-18943"></a>

## Declaration

Source/Programs/Shared/EpicGames.UHT/Types/UhtScriptStruct.cs, строка 380 · method

```
Declaration(bool castType = false, bool castName = false)
```

AST · строки 380–383

```
382 Возвращает $"{TypeOriginal(castType)} {NameOriginal(castName)}"
```

<a id="sym-18944"></a>

## BaseType

Source/Programs/Shared/EpicGames.UHT/Types/UhtScriptStruct.cs, строка 390 · method

```
BaseType(bool castType = false)
```

AST · строки 390–403

```
392 Объявляет — string typeOriginal = TypeOriginal(castType, false);
394 Объявляет — int lesserPos = typeOriginal.IndexOf('<', StringComparison.Ordinal);
395 Если lesserPos >= 0
397   Возвращает typeOriginal[..lesserPos]
400 Иначе
401   Возвращает typeOriginal
```

<a id="sym-18945"></a>

## ExtendedType

Source/Programs/Shared/EpicGames.UHT/Types/UhtScriptStruct.cs, строка 410 · method

```
ExtendedType(bool castType = false)
```

AST · строки 410–423

```
412 Объявляет — string typeOriginal = TypeOriginal(castType, false);
414 Объявляет — int lesserPos = typeOriginal.IndexOf('<', StringComparison.Ordinal);
415 Если lesserPos >= 0
417   Возвращает typeOriginal[lesserPos..]
420 Иначе
421   Возвращает typeOriginal
```

<a id="sym-18946"></a>

## TypeConstRef

Source/Programs/Shared/EpicGames.UHT/Types/UhtScriptStruct.cs, строка 430 · method

```
TypeConstRef(bool castType = false)
```

AST · строки 430–444

```
432 Объявляет — string typeNoRef = TypeNoRef(castType);
433 Объявляет — int namespaceEndIndex = typeNoRef.LastIndexOf(':');
434 Объявляет — int firstTypeCharIndex = namespaceEndIndex >= 0 ? (namespaceEndIndex + 1) : 0;
436 Если typeNoRef.Length > 0 && (typeNoRef[firstTypeCharIndex] == 'T' || typeNoRef[firstTypeCharIndex] == 'F')
438   Возвращает $"const {typeNoRef}&"
441 Иначе
442   Возвращает $"const {typeNoRef}"
```

<a id="sym-18947"></a>

## TypeRef

Source/Programs/Shared/EpicGames.UHT/Types/UhtScriptStruct.cs, строка 451 · method

```
TypeRef(bool castType = false)
```

AST · строки 451–455

```
453 Объявляет — string typeNoRef = TypeNoRef(castType);
454 Возвращает $"{typeNoRef}&"
```

<a id="sym-18948"></a>

## TypeNoRef

Source/Programs/Shared/EpicGames.UHT/Types/UhtScriptStruct.cs, строка 462 · method

```
TypeNoRef(bool castType = false)
```

AST · строки 462–473

```
464 Объявляет — string typeOriginal = TypeOriginal(castType);
465 Если typeOriginal.EndsWith('&')
467   Возвращает typeOriginal[0..^1]
470 Иначе
471   Возвращает typeOriginal
```

<a id="sym-18949"></a>

## TypeVariableRef

Source/Programs/Shared/EpicGames.UHT/Types/UhtScriptStruct.cs, строка 480 · method

```
TypeVariableRef(bool castType = false)
```

AST · строки 480–483

```
482 Возвращает IsConst() ? TypeConstRef(castType) : TypeRef(castType)
```

<a id="sym-18950"></a>

## GetLazyType

Source/Programs/Shared/EpicGames.UHT/Types/UhtScriptStruct.cs, строка 491 · method

```
GetLazyType(string typeToWrap, bool wrapLazyType)
```

AST · строки 491–498

```
493 Если IsLazy && wrapLazyType
495   Возвращает $"TRigVMLazyValue<{typeToWrap}>"
497 Возвращает typeToWrap
```

<a id="sym-18951"></a>

## Variable

Source/Programs/Shared/EpicGames.UHT/Types/UhtScriptStruct.cs, строка 506 · method

```
Variable(bool castType = false, bool castName = false)
```

AST · строки 506–509

```
508 Возвращает $"{TypeVariableRef(castType)} {NameOriginal(castName)}"
```

<a id="sym-18952"></a>

## IsConst

Source/Programs/Shared/EpicGames.UHT/Types/UhtScriptStruct.cs, строка 517 · method

```
IsConst()
```

AST · строки 517–520

```
519 Возвращает Constant || (Input && !Output && !InputVariable)
```

<a id="sym-18953"></a>

## RequiresCast

Source/Programs/Shared/EpicGames.UHT/Types/UhtScriptStruct.cs, строка 526 · method

```
RequiresCast()
```

AST · строки 526–529

```
528 Возвращает !IsEmptyExecuteContext() && CastType != null && CastName != null
```

<a id="sym-18954"></a>

## IsExecuteContext

Source/Programs/Shared/EpicGames.UHT/Types/UhtScriptStruct.cs, строка 535 · method

```
IsExecuteContext()
```

AST · строки 535–550

```
537 Если Property is UhtStructProperty structProperty
539   Объявляет — UhtScriptStruct? scriptStruct = structProperty.ScriptStruct;
540   Цикл с условием — while (scriptStruct != null)
542     Если scriptStruct.SourceName == "FRigVMExecuteContext"
544       Возвращает true
546     Записывает в scriptStruct значение scriptStruct.SuperScriptStruct
549 Возвращает false
```

<a id="sym-18955"></a>

## IsEmptyExecuteContext

Source/Programs/Shared/EpicGames.UHT/Types/UhtScriptStruct.cs, строка 556 · method

```
IsEmptyExecuteContext()
```

AST · строки 556–571

```
558 Если Property is UhtStructProperty structProperty
560   Объявляет — UhtScriptStruct? scriptStruct = structProperty.ScriptStruct;
561   Цикл с условием — while (scriptStruct != null)
563     Если scriptStruct.SourceName == "FRigVMExecutePin"
565       Возвращает true
567     Записывает в scriptStruct значение scriptStruct.SuperScriptStruct
570 Возвращает false
```

<a id="sym-18956"></a>

## ReturnPrefix

Source/Programs/Shared/EpicGames.UHT/Types/UhtScriptStruct.cs, строка 602 · method

```
ReturnPrefix()
```

AST · строки 602–605

```
604 Возвращает (ReturnType.Length == 0 || ReturnType == "void") ? s_noPrefix : ReturnPrefixInternal
```

<a id="sym-18957"></a>

## UhtRigVMMethodInfo

Source/Programs/Shared/EpicGames.UHT/Types/UhtScriptStruct.cs, строка 621 · method

```
UhtRigVMMethodInfo()
```

Границы Ctags · строки 621–623

```
622 Пустое тело функции.
```

<a id="sym-18958"></a>

## UhtRigVMMethodInfo

Source/Programs/Shared/EpicGames.UHT/Types/UhtScriptStruct.cs, строка 629 · method

```
UhtRigVMMethodInfo(UhtInputCacheReader reader)
```

Границы Ctags · строки 629–636

```
631 Записывает в ReturnType значение reader.ReadString()
632 Записывает в Name значение reader.ReadString()
633 Записывает в Parameters значение reader.ReadList((reader) => new UhtRigVMParameter(reader))
634 Записывает в IsPredicate значение reader.ReadBoolean()
635 Записывает в DllStorage значение reader.ReadString()
```

<a id="sym-18959"></a>

## Write

Source/Programs/Shared/EpicGames.UHT/Types/UhtScriptStruct.cs, строка 642 · method

```
Write(UhtInputCacheWriter writer)
```

AST · строки 642–649

```
644 Вызывает writer.WriteString(ReturnType)
645 Вызывает writer.WriteString(Name)
646 Вызывает writer.WriteVariableLengthArray(Parameters, (writer, x) => x.Write(writer))
647 Вызывает writer.WriteBoolean(IsPredicate)
648 Вызывает writer.WriteString(DllStorage)
```

<a id="sym-18960"></a>

## UhtRigVMStructInfo

Source/Programs/Shared/EpicGames.UHT/Types/UhtScriptStruct.cs, строка 707 · method

```
UhtRigVMStructInfo()
```

Границы Ctags · строки 707–709

```
708 Пустое тело функции.
```

<a id="sym-18961"></a>

## UhtRigVMStructInfo

Source/Programs/Shared/EpicGames.UHT/Types/UhtScriptStruct.cs, строка 715 · method

```
UhtRigVMStructInfo(UhtInputCacheReader reader)
```

Границы Ctags · строки 715–726

```
717 Записывает в HasGetUpgradeInfoMethod значение reader.ReadBoolean()
718 Записывает в HasGetNextAggregateNameMethod значение reader.ReadBoolean()
719 Записывает в Name значение reader.ReadString()
720 Записывает в ExecuteContextType значение reader.ReadString()
721 Записывает в ExecuteContextMember значение reader.ReadString()
722 Записывает в HasAnyExecuteContextMember значение reader.ReadBoolean()
723 Записывает в IsPure значение reader.ReadBoolean()
724 Записывает в Members значение reader.ReadList((reader) => new UhtRigVMParameter(reader))
725 Записывает в Methods значение reader.ReadList((reader) => new UhtRigVMMethodInfo(reader))
```

<a id="sym-18962"></a>

## Write

Source/Programs/Shared/EpicGames.UHT/Types/UhtScriptStruct.cs, строка 732 · method

```
Write(UhtInputCacheWriter writer)
```

AST · строки 732–743

```
734 Вызывает writer.WriteBoolean(HasGetUpgradeInfoMethod)
735 Вызывает writer.WriteBoolean(HasGetNextAggregateNameMethod)
736 Вызывает writer.WriteString(Name)
737 Вызывает writer.WriteString(ExecuteContextType)
738 Вызывает writer.WriteString(ExecuteContextMember)
739 Вызывает writer.WriteBoolean(HasAnyExecuteContextMember)
740 Вызывает writer.WriteBoolean(IsPure)
741 Вызывает writer.WriteVariableLengthArray(Members, (writer, x) => x.Write(writer))
742 Вызывает writer.WriteVariableLengthArray(Methods, (writer, x) => x.Write(writer))
```

<a id="sym-18963"></a>

## HasAnyFlags

Source/Programs/Shared/EpicGames.UHT/Types/UhtScriptStruct.cs, строка 807 · method

```
HasAnyFlags(this UhtScriptStructExportFlags inFlags, UhtScriptStructExportFlags testFlags)
```

AST · строки 807–810

```
809 Возвращает (inFlags & testFlags) != 0
```

<a id="sym-18964"></a>

## HasAllFlags

Source/Programs/Shared/EpicGames.UHT/Types/UhtScriptStruct.cs, строка 818 · method

```
HasAllFlags(this UhtScriptStructExportFlags inFlags, UhtScriptStructExportFlags testFlags)
```

AST · строки 818–821

```
820 Возвращает (inFlags & testFlags) == testFlags
```

<a id="sym-18965"></a>

## HasExactFlags

Source/Programs/Shared/EpicGames.UHT/Types/UhtScriptStruct.cs, строка 830 · method

```
HasExactFlags(this UhtScriptStructExportFlags inFlags, UhtScriptStructExportFlags testFlags, UhtScriptStructExportFlags matchFlags)
```

AST · строки 830–833

```
832 Возвращает (inFlags & testFlags) == matchFlags
```

<a id="sym-18966"></a>

## UhtScriptStruct

Source/Programs/Shared/EpicGames.UHT/Types/UhtScriptStruct.cs, строка 928 · method

```
UhtScriptStruct(UhtHeaderFile headerFile, UhtNamespace namespaceObj, UhtType outer, int lineNumber)
```

Границы Ctags · строки 928–930

```
929 Пустое тело функции.
```

<a id="sym-18967"></a>

## UhtScriptStruct

Source/Programs/Shared/EpicGames.UHT/Types/UhtScriptStruct.cs, строка 937 · method

```
UhtScriptStruct(UhtInputCacheReader reader, UhtType outer)
```

Границы Ctags · строки 937–943

```
939 Записывает в ScriptStructFlags значение (EStructFlags)reader.ReadUInt64()
940 Записывает в ScriptStructExportFlags значение (UhtScriptStructExportFlags)reader.ReadUInt64()
941 Записывает в MacroDeclaredLineNumber значение reader.ReadInt32()
942 Записывает в RigVMStructInfo значение reader.ReadOptionalObject<UhtRigVMStructInfo>((reader) => new UhtRigVMStructInfo(reader))
```

<a id="sym-18968"></a>

## Write

Source/Programs/Shared/EpicGames.UHT/Types/UhtScriptStruct.cs, строка 949 · method

```
Write(UhtInputCacheWriter writer)
```

AST · строки 949–956

```
951 Вызывает base.Write(writer)
952 Вызывает writer.WriteUInt64((ulong)ScriptStructFlags)
953 Вызывает writer.WriteUInt64((ulong)ScriptStructExportFlags)
954 Вызывает writer.WriteInt32(MacroDeclaredLineNumber)
955 Вызывает writer.WriteOptionalObject(RigVMStructInfo, (reader) => RigVMStructInfo!.Write(writer))
```

<a id="sym-18969"></a>

## BindSuperAndBases

Source/Programs/Shared/EpicGames.UHT/Types/UhtScriptStruct.cs, строка 961 · method

```
BindSuperAndBases()
```

AST · строки 961–965

```
963 Вызывает BindSuper(SuperIdentifier, UhtFindOptions.ScriptStruct)
964 Вызывает base.BindSuperAndBases()
```

<a id="sym-18970"></a>

## ResolveSuper

Source/Programs/Shared/EpicGames.UHT/Types/UhtScriptStruct.cs, строка 968 · method

```
ResolveSuper(UhtResolvePhase resolvePhase)
```

AST · строки 968–984

```
970 Вызывает base.ResolveSuper(resolvePhase)
972 Выбор ветви — switch (resolvePhase)
973   Операция — { case UhtResolvePhase.Bases: // if we have a base struct, propagate inherited struct flags now UhtScriptStruct? superScriptStruct = SuperScriptStruct; if (superScriptStruct != null) { ScriptStructFlags |= superScriptStruct.ScriptStructFlags & EStructFlags.Inherit; } break; }
```

<a id="sym-18971"></a>

## ResolveSelf

Source/Programs/Shared/EpicGames.UHT/Types/UhtScriptStruct.cs, строка 987 · method

```
ResolveSelf(UhtResolvePhase resolvePhase)
```

AST · строки 987–998

```
989 Объявляет — bool result = base.ResolveSelf(resolvePhase);
991 Выбор ветви — switch (resolvePhase)
992   Операция — { case UhtResolvePhase.Properties: UhtPropertyParser.ResolveChildren(this, UhtPropertyParseOptions.AddModuleRelativePath); break; }
997 Возвращает result
```

<a id="sym-18972"></a>

## ResolveChildren

Source/Programs/Shared/EpicGames.UHT/Types/UhtScriptStruct.cs, строка 1001 · method

```
ResolveChildren(UhtResolvePhase phase)
```

AST · строки 1001–1064

```
1010 Выбор ветви — switch (phase)
1011   Операция — { case UhtResolvePhase.Properties: foreach (UhtType child in Children) { if (child is UhtProperty property) { EPropertyFlags originalFlags = property.PropertyFlags; if (property.MetaData.ContainsKey(UhtNames.Constant)) { property.PropertyFlags |= EPropertyFlags.Edit | EPropertyFlags.EditConst | EPropertyFlags.BlueprintVisible; } if (property.MetaData.ContainsKey(UhtNames.Input) || property.MetaData.ContainsKey(UhtNames.Visible)) { property.PropertyFlags |= EPropertyFlags.Edit | EPropertyFlags.BlueprintVisible; } if (property.MetaData.ContainsKey(UhtNames.Output)) { if (!property.PropertyFlags.HasAnyFlags(EPropertyFlags.BlueprintVisible)) { property.PropertyFlags |= EPropertyFlags.BlueprintVisible | EPropertyFlags.BlueprintReadOnly; } } if (originalFlags != property.PropertyFlags && property.PropertyFlags.HasAnyFlags(EPropertyFlags.BlueprintVisible | EPropertyFlags.BlueprintReadOnly)) { if (!MetaData.GetBooleanHierarchical(UhtNames.BlueprintType)) { MetaData.Add(UhtNames.BlueprintType, true); } if (!property.MetaData.ContainsKey(UhtNames.Category)) { property.MetaData.Add(UhtNames.Category, UhtNames.Pins); } } } } break; }
1052 Вызывает base.ResolveChildren(phase)
1054 Выбор ветви — switch (phase)
1055   Операция — { case UhtResolvePhase.Final: if (ScanForInstancedReferenced(false)) { ScriptStructFlags |= EStructFlags.HasInstancedReference; } CollectRigVMMembers(); break; }
```

<a id="sym-18973"></a>

## ScanForInstancedReferencedInternal

Source/Programs/Shared/EpicGames.UHT/Types/UhtScriptStruct.cs, строка 1067 · method

```
ScanForInstancedReferencedInternal(bool deepScan)
```

AST · строки 1067–1080

```
1069 Если ScriptStructFlags.HasAnyFlags(EStructFlags.HasInstancedReference)
1071   Возвращает true
1074 Если SuperScriptStruct != null && SuperScriptStruct.ScanForInstancedReferenced(deepScan)
1076   Возвращает true
1079 Возвращает base.ScanForInstancedReferencedInternal(deepScan)
```

<a id="sym-18974"></a>

## Validate

Source/Programs/Shared/EpicGames.UHT/Types/UhtScriptStruct.cs, строка 1085 · method

```
Validate(UhtValidationOptions options)
```

AST · строки 1085–1125

```
1087 Записывает в options значение base.Validate(options)
1089 Если ScriptStructFlags.HasAnyFlags(EStructFlags.Immutable)
1091   Если HeaderFile != Session.NoExportTypesHeader
1093     Вызывает this.LogError("Immutable is being phased out in favor of SerializeNative, and is only legal on the mirror structs declared in NoExportTypes.h")
1098 Если BaseIdentifiers != null && BaseIdentifiers.Count > 0
1100   Вызывает this.LogError("USTRUCTs can only have one USTRUCT base.  Wrap any extra bases in a '#if CPP' block.  Replication will not be supported on any extra bases.")
1104 Если !IsVerseField
1106   Объявляет — string expectedName = $"{EngineNamePrefix}{EngineName}";
1107   Если SourceName != expectedName
1109     Вызывает this.LogError($"Struct '{SourceName}' has an invalid Unreal prefix, expecting '{expectedName}")
1114 Если RigVMStructInfo != null && MetaData.ContainsKey(UhtNames.Deprecated) && !RigVMStructInfo.HasGetUpgradeInfoMethod
1116   Вызывает this.LogError($"RigVMStruct '{SourceName}' is marked as deprecated but is missing 'GetUpgradeInfo method.")
1117   Вызывает this.LogError("Please implement a method like below:")
1118   Вызывает this.LogError("RIGVM_METHOD()")
1119   Вызывает this.LogError("virtual FRigVMStructUpgradeInfo GetUpgradeInfo() const override;")
1122 Вызывает ValidateProperties()
1124 Возвращает options |= UhtValidationOptions.Shadowing | UhtValidationOptions.Deprecated
```

<a id="sym-18975"></a>

## ValidateProperties

Source/Programs/Shared/EpicGames.UHT/Types/UhtScriptStruct.cs, строка 1127 · method

```
ValidateProperties()
```

AST · строки 1127–1160

```
1129 Объявляет — bool hasTestedStruct = false;
1130 Перебор — foreach (UhtType child in Children)
1132   Если child is UhtProperty property
1134     Если property.PropertyFlags.HasAnyFlags(EPropertyFlags.BlueprintVisible)
1136       Если !property.PropertyFlags.HasAnyFlags(EPropertyFlags.BlueprintAssignable | EPropertyFlags.BlueprintCallable) && property is not UhtMulticastDelegateProperty
1138         Если !hasTestedStruct
1140           Записывает в hasTestedStruct значение true
1141           Если !MetaData.GetBooleanHierarchical(UhtNames.BlueprintType)
1143             Вызывает property.LogError($"Cannot expose property to blueprints in a struct that is not a BlueprintType. Struct: {SourceName} Property: {property.SourceName}")
1147         Если property.IsStaticArray
1149           Вызывает property.LogError($"Static array cannot be exposed to blueprint Class: {SourceName} Property: {property.SourceName}")
1152         Если !property.PropertyCaps.HasAnyFlags(UhtPropertyCaps.IsMemberSupportedByBlueprint)
1154           Вызывает property.LogError($"Type '{property.GetUserFacingDecl()}' is not supported by blueprint. Struct: {SourceName} Property: {property.SourceName}")
```

<a id="sym-18976"></a>

## AppendVerseMyScope

Source/Programs/Shared/EpicGames.UHT/Types/UhtScriptStruct.cs, строка 1164 · method

```
AppendVerseMyScope(StringBuilder builder, UhtVerseNameMode mode, bool isTopLevel)
```

AST · строки 1164–1170

```
1166 Если !isTopLevel || (mode == UhtVerseNameMode.Qualified && ScriptStructExportFlags.HasAnyFlags(UhtScriptStructExportFlags.IsVerseParametric))
1168   Вызывает builder.Append('/').Append(VerseName)
```

<a id="sym-18977"></a>

## AppendVerseName

Source/Programs/Shared/EpicGames.UHT/Types/UhtScriptStruct.cs, строка 1173 · method

```
AppendVerseName(StringBuilder builder, UhtVerseNameMode mode)
```

AST · строки 1173–1180

```
1175 Вызывает builder.Append(VerseName)
1176 Если mode == UhtVerseNameMode.Qualified && ScriptStructExportFlags.HasAnyFlags(UhtScriptStructExportFlags.IsVerseParametric)
1178   Вызывает builder.Append("(t)")
```

<a id="sym-18978"></a>

## AppendForwardDeclaration

Source/Programs/Shared/EpicGames.UHT/Types/UhtScriptStruct.cs, строка 1183 · method

```
AppendForwardDeclaration(StringBuilder builder)
```

AST · строки 1183–1186

```
1185 Возвращает builder.Append($"struct {SourceName};")
```

<a id="sym-18979"></a>

## CollectReferences

Source/Programs/Shared/EpicGames.UHT/Types/UhtScriptStruct.cs, строка 1189 · method

```
CollectReferences(IUhtReferenceCollector collector)
```

AST · строки 1189–1213

```
1191 Если ScriptStructFlags.HasAnyFlags(EStructFlags.NoExport)
1193   Вызывает collector.AddSingleton(this)
1195 Вызывает collector.AddExportType(this)
1196 Вызывает collector.AddDeclaration(this, UhtSingletonType.Registered)
1197 Вызывает collector.AddObjectReference(this, UhtSingletonType.Registered)
1198 Если SuperScriptStruct != null
1200   Вызывает collector.AddObjectReference(SuperScriptStruct, UhtSingletonType.Registered)
1202 Вызывает collector.AddObjectReference(Package, UhtSingletonType.Registered)
1203 Перебор — foreach (UhtType child in Children)
1205   Вызывает child.CollectReferences(collector)
1208 Вызывает collector.AddObjectReference(Session.UScriptStruct, UhtSingletonType.ConstInit)
1209 Цикл — for (UhtStruct? superStruct = SuperScriptStruct; superStruct is not null; superStruct = superStruct.SuperStruct)
1211   Вызывает collector.AddObjectReference(superStruct, UhtSingletonType.ConstInit)
```

<a id="sym-18980"></a>

## CollectRigVMMembers

Source/Programs/Shared/EpicGames.UHT/Types/UhtScriptStruct.cs, строка 1215 · method

```
CollectRigVMMembers()
```

AST · строки 1215–1282

```
1217 Если RigVMStructInfo != null
1219   Если MetaData.TryGetValueHierarchical("ExecuteContext", out string? executeContextMetadata)
1221     Записывает в RigVMStructInfo.ExecuteContextType значение executeContextMetadata
1224   Цикл — for (UhtStruct? current = this; current != null; current = current.SuperStruct)
1226     Перебор — foreach (UhtProperty property in current.Properties)
1228       Объявляет — UhtRigVMParameter parameter = new(property, RigVMStructInfo.Members.Count);
1229       Если parameter.IsExecuteContext()
1231         Если String.IsNullOrEmpty(RigVMStructInfo.ExecuteContextMember)
1233           Записывает в RigVMStructInfo.ExecuteContextMember значение parameter.Name
1235         Если RigVMStructInfo.ExecuteContextType == "FRigVMExecuteContext"
1237           Записывает в RigVMStructInfo.ExecuteContextType значение parameter.Type
1239         Иначе
1239           Если RigVMStructInfo.ExecuteContextType != parameter.Type
1241             Вызывает this.LogError($"RigVM Struct {SourceName} contains properties of varying execute context type {RigVMStructInfo.ExecuteContextType} vs {parameter.Type}.")
1243         Записывает в RigVMStructInfo.HasAnyExecuteContextMember значение true
1245       Иначе
1245         Если parameter.IsEmptyExecuteContext()
1247           Записывает в RigVMStructInfo.HasAnyExecuteContextMember значение true
1250         Иначе
1251           Если parameter.IsLazy && parameter.Output
1253             Вызывает this.LogError($"RigVM Struct {SourceName} - Member {parameter.Name} is both an output and a lazy input.")
1257           Вызывает RigVMStructInfo.Members.Add(parameter)
1262   Если RigVMStructInfo.Members.Count > 64
1264     Вызывает this.LogError($"RigVM Struct '{SourceName}' - has {RigVMStructInfo.Members.Count} members (64 is the limit).")
1271   Объявляет — bool bHasInputVariableMember = false;
1272   Перебор — foreach (UhtRigVMParameter m in RigVMStructInfo.Members)
1274     Если m.InputVariable
1274       Записывает в bHasInputVariableMember значение true
1274       Выходит из ближайшего цикла или switch — break;
1277   Если !RigVMStructInfo.HasAnyExecuteContextMember && bHasInputVariableMember
1279     Вызывает this.LogError($"RigVM Struct '{SourceName}' has one or more ExternalVariable properties but no execute context pin. ExternalVariable requires a mutable node — either declare an FRigVMExecuteContext (or subclass) member with no metadata on this struct, or inherit one from a base struct.")
```

<a id="sym-18981"></a>

## UhtSourceFile

Source/Programs/Shared/EpicGames.UHT/Types/UhtSourceFile.cs, строка 89 · method

```
UhtSourceFile(UhtSession session, string filePath)
```

Границы Ctags · строки 89–95

```
91 Записывает в Session значение session
92 Записывает в FilePath значение filePath
93 Записывает в FileName значение Path.GetFileNameWithoutExtension(FilePath)
94 Записывает в _messageSite значение new UhtSimpleMessageSite(Session, this)
```

<a id="sym-18982"></a>

## Read

Source/Programs/Shared/EpicGames.UHT/Types/UhtSourceFile.cs, строка 100 · method

```
Read()
```

AST · строки 100–103

```
102 Записывает в _sourceFragment значение Session.ReadSource(FilePath)
```

<a id="sym-18983"></a>

## SetSource

Source/Programs/Shared/EpicGames.UHT/Types/UhtSourceFile.cs, строка 109 · method

```
SetSource(StringView source)
```

AST · строки 109–112

```
111 Записывает в _sourceFragment значение new() { SourceFile = this, FilePath = FilePath, LineNumber = 0, Data = source }
```

<a id="sym-18984"></a>

## UhtStruct

Source/Programs/Shared/EpicGames.UHT/Types/UhtStruct.cs, строка 147 · method

```
UhtStruct(UhtHeaderFile headerFile, UhtNamespace namespaceObj, UhtType outer, int lineNumber)
```

Границы Ctags · строки 147–149

```
148 Пустое тело функции.
```

<a id="sym-18985"></a>

## UhtStruct

Source/Programs/Shared/EpicGames.UHT/Types/UhtStruct.cs, строка 156 · method

```
UhtStruct(UhtInputCacheReader reader, UhtType outer)
```

Границы Ctags · строки 156–161

```
158 Записывает в GeneratedCodeVersion значение (EGeneratedCodeVersion)reader.ReadUInt8()
159 Записывает в SuperIdentifier значение reader.ReadTokenArray()
160 Записывает в BaseIdentifiers значение reader.ReadOptionalList<UhtToken[]>((reader) => reader.ReadTokenArray())
```

<a id="sym-18986"></a>

## Write

Source/Programs/Shared/EpicGames.UHT/Types/UhtStruct.cs, строка 167 · method

```
Write(UhtInputCacheWriter writer)
```

AST · строки 167–173

```
169 Вызывает base.Write(writer)
170 Вызывает writer.WriteUInt8((byte)GeneratedCodeVersion)
171 Вызывает writer.WriteVariableLengthTokenArray(SuperIdentifier)
172 Вызывает writer.WriteOptionalVariableLengthArray(BaseIdentifiers, (writer, tokens) => writer.WriteVariableLengthTokenArray(tokens))
```

<a id="sym-18987"></a>

## ResolveSuper

Source/Programs/Shared/EpicGames.UHT/Types/UhtStruct.cs, строка 201 · method

```
ResolveSuper(UhtResolvePhase resolvePhase)
```

AST · строки 201–211

```
203 Вызывает Super?.Resolve(resolvePhase)
205 Перебор — foreach (UhtStruct baseStruct in Bases)
207   Вызывает baseStruct.Resolve(resolvePhase)
210 Вызывает base.ResolveSuper(resolvePhase)
```

<a id="sym-18988"></a>

## ResolveChildren

Source/Programs/Shared/EpicGames.UHT/Types/UhtStruct.cs, строка 214 · method

```
ResolveChildren(UhtResolvePhase phase)
```

AST · строки 214–235

```
216 Вызывает base.ResolveChildren(phase)
218 Если phase == UhtResolvePhase.Final
221   Объявляет — using UhtDefineScopeListBuilder<UhtProperty> propertyList = new(DefineScope);
222   Перебор — foreach (UhtType type in Children)
224     Если type is UhtProperty property
226       Если property.NextProperty is not null
228         Выбрасывает исключение — throw new Exception("Unexpectedly initialized next link on property");
230       Записывает в property.NextProperty значение propertyList.Add(property)
233   Записывает в FirstProperty значение propertyList.Head
```

<a id="sym-18989"></a>

## ScanForInstancedReferenced

Source/Programs/Shared/EpicGames.UHT/Types/UhtStruct.cs, строка 243 · method

```
ScanForInstancedReferenced(bool deepScan)
```

AST · строки 243–260

```
245 Объявляет — List<UhtType> scanForInstanceReferencedStack = s_scanForInstanceReferencedStack.Value!;
246 Если scanForInstanceReferencedStack.Contains(this)
248   Возвращает false
251 Вызывает scanForInstanceReferencedStack.Add(this)
252 Защищённый блок — try
254   Возвращает ScanForInstancedReferencedInternal(deepScan)
256 finally
258   Вызывает scanForInstanceReferencedStack.RemoveAt(scanForInstanceReferencedStack.Count - 1)
```

<a id="sym-18990"></a>

## ScanForInstancedReferencedInternal

Source/Programs/Shared/EpicGames.UHT/Types/UhtStruct.cs, строка 268 · method

```
ScanForInstancedReferencedInternal(bool deepScan)
```

AST · строки 268–285

```
270 Перебор — foreach (UhtType type in Children)
272   Если type is UhtProperty property
274     Если property.PropertyFlags.HasAnyFlags(EPropertyFlags.ContainsInstancedReference | EPropertyFlags.InstancedReference)
276       Возвращает true
278     Если deepScan && property.ScanForInstancedReferenced(deepScan)
280       Возвращает true
284 Возвращает false
```

<a id="sym-18991"></a>

## BindSuper

Source/Programs/Shared/EpicGames.UHT/Types/UhtStruct.cs, строка 295 · method

```
BindSuper(UhtToken[] superIdentifier, UhtFindOptions findOptions)
```

AST · строки 295–308

```
297 Если superIdentifier.Length > 0
299   Записывает в Super значение (UhtStruct?)FindType(findOptions | UhtFindOptions.SourceName | UhtFindOptions.NoSelf, superIdentifier)
300   Если Super == null
302     Объявляет — string fullIdentifier = String.Join("::", superIdentifier.Select(x => x.Value));
303     Выбрасывает исключение — throw new UhtException(this, $"Unable to find parent {EngineType.ShortLowercaseText()} type for '{SourceName}' named '{fullIdentifier}'");
305   Вызывает HeaderFile.AddReferencedHeader(Super)
306   Записывает в MetaData.Parent значение Super.MetaData
```

<a id="sym-18992"></a>

## Validate

Source/Programs/Shared/EpicGames.UHT/Types/UhtStruct.cs, строка 337 · method

```
Validate(UhtValidationOptions options)
```

AST · строки 337–342

```
339 Записывает в options значение base.Validate(options)
340 Вызывает ValidateSparseClassData()
341 Возвращает options
```

<a id="sym-18993"></a>

## CheckUIMinMaxRangeFromMetaData

Source/Programs/Shared/EpicGames.UHT/Types/UhtStruct.cs, строка 344 · method

```
CheckUIMinMaxRangeFromMetaData(UhtType child)
```

AST · строки 344–373

```
346 Объявляет — bool inputFlag = child.MetaData.ContainsKey(UhtNames.Input);
347 Объявляет — bool visibleFlag = child.MetaData.ContainsKey(UhtNames.Visible);
348 Если !inputFlag && !visibleFlag
350   Возвращает true
353 Объявляет — string uiMin = child.MetaData.GetValueOrDefault(UhtNames.UIMin);
354 Объявляет — string uiMax = child.MetaData.GetValueOrDefault(UhtNames.UIMax);
355 Если uiMin.Length == 0 || uiMax.Length == 0
357   Возвращает true
361 Если !Double.TryParse(uiMin, out double minValue)
363   Записывает в minValue значение 0
366 Если !Double.TryParse(uiMax, out double maxValue)
368   Записывает в maxValue значение 0
372 Возвращает minValue <= maxValue
```

<a id="sym-18994"></a>

## ValidateDocumentationPolicy

Source/Programs/Shared/EpicGames.UHT/Types/UhtStruct.cs, строка 376 · method

```
ValidateDocumentationPolicy(UhtDocumentationPolicy policy)
```

AST · строки 376–464

```
378 Если policy.ClassOrStructCommentRequired
380   Объявляет — string classTooltip = MetaData.GetValueOrDefault(UhtNames.ToolTip);
381   Если classTooltip.Length == 0 || classTooltip.Equals(EngineName, StringComparison.OrdinalIgnoreCase)
383     Вызывает this.LogError($"{EngineType.CapitalizedText()} '{SourceName}' does not provide a tooltip / comment (DocumentationPolicy).")
387 Если policy.MemberToolTipsRequired
389   Объявляет — Dictionary<string, UhtProperty> toolTipToType = [];
390   Перебор — foreach (UhtProperty property in Properties)
394     Объявляет — bool inputFlag = property.MetaData.ContainsKey(UhtNames.Input);
395     Объявляет — bool outputFlag = property.MetaData.ContainsKey(UhtNames.Output);
396     Объявляет — bool visibleFlag = property.MetaData.ContainsKey(UhtNames.Visible);
397     Если !inputFlag && !outputFlag && !visibleFlag
399       Переходит к следующей итерации — continue;
402     Объявляет — string toolTip = property.GetToolTipText();
403     Если toolTip.Length == 0 || toolTip == property.GetDisplayNameText()
405       Вызывает property.LogError($"Property '{SourceName}::{property.SourceName}' does not provide a tooltip / comment (DocumentationPolicy).")
406       Переходит к следующей итерации — continue;
409     Если toolTipToType.TryGetValue(toolTip, out UhtProperty? existing)
411       Вызывает property.LogError($"Property '{SourceName}::{existing.SourceName}' and '{SourceName}::{property.SourceName}' are using identical tooltips (DocumentationPolicy).")
414     Иначе
415       Вызывает toolTipToType.Add(toolTip, property)
420 Если policy.FloatRangesRequired
422   Перебор — foreach (UhtType child in Children)
424     Если child is UhtDoubleProperty || child is UhtFloatProperty
426       Если !CheckUIMinMaxRangeFromMetaData(child)
428         Вызывает child.LogError($"Property '{SourceName}::{child.SourceName}' does not provide a valid UIMin / UIMax (DocumentationPolicy).")
435 Если policy.FunctionToolTipsRequired
437   Если this is UhtClass
439     Объявляет — Dictionary<string, UhtType> toolTipToType = [];
440     Перебор — foreach (UhtType child in Children)
442       Если child is UhtFunction function
444         Объявляет — string toolTip = function.GetToolTipText();
445         Если toolTip.Length == 0
448           Вызывает child.LogError($"Function '{SourceName}::{function.SourceName}' does not provide a tooltip / comment (DocumentationPolicy).")
449           Переходит к следующей итерации — continue;
452         Если toolTipToType.TryGetValue(toolTip, out UhtType? existing)
454           Вызывает child.LogError($"Functions '{SourceName}::{existing.SourceName}' and '{SourceName}::{function.SourceName}' are using identical tooltips / comments (DocumentationPolicy).")
457         Иначе
458           Вызывает toolTipToType.Add(toolTip, function)
```

<a id="sym-18995"></a>

## ValidateSparseClassData

Source/Programs/Shared/EpicGames.UHT/Types/UhtStruct.cs, строка 466 · method

```
ValidateSparseClassData()
```

AST · строки 466–550

```
469 Объявляет — string[]? sparseClassDataTypes = MetaData.GetStringArray(UhtNames.SparseClassDataTypes);
470 Если sparseClassDataTypes == null
472   Завершает вызов без значения
476 Объявляет — UhtClass? classObj = this as UhtClass;
477 Если classObj == null
479   Вызывает this.LogError($"{EngineType.CapitalizedText()} '{SourceName}' contains sparse class data but is not a class.")
480   Завершает вызов без значения
484 Если sparseClassDataTypes.Length > 1
486   Вызывает this.LogError($"Class '{SourceName}' contains multiple sparse class data types")
487   Завершает вызов без значения
489 Если sparseClassDataTypes.Length == 0
491   Вызывает this.LogError($"Class '{SourceName}' has sparse class metadata but does not specify a type")
492   Завершает вызов без значения
495 Перебор — foreach (string sparseClassDataTypeName in sparseClassDataTypes)
497   Записывает в SparseClassDataStruct значение Session.FindType(null, UhtFindOptions.EngineName | UhtFindOptions.ScriptStruct, sparseClassDataTypeName) as UhtScriptStruct
500   Если SparseClassDataStruct == null
502     Вызывает this.LogError($"Unable to find sparse data type '{sparseClassDataTypeName}' for class '{SourceName}'")
503     Переходит к следующей итерации — continue;
507   Перебор — foreach (UhtProperty property in SparseClassDataStruct.Properties)
509     Если property.PropertyFlags.HasAnyFlags(EPropertyFlags.BlueprintAssignable)
511       Вызывает property.LogError($"Sparse class data types can not contain blueprint assignable delegates. Type '{SparseClassDataStruct.EngineName}' Delegate '{property.SourceName}'")
515     Если !property.PropertyFlags.HasFlag(EPropertyFlags.Deprecated) && !property.PropertyFlags.HasAllFlags(EPropertyFlags.Edit | EPropertyFlags.DisableEditOnInstance)
517       Вызывает property.LogError($"Sparse class data types must be VisibleDefaultsOnly or EditDefaultsOnly. Type '{SparseClassDataStruct.EngineName}' Property '{property.SourceName}'")
521     Если property.PropertyFlags.HasAnyFlags(EPropertyFlags.BlueprintVisible) && !property.PropertyFlags.HasAnyFlags(EPropertyFlags.BlueprintReadOnly)
523       Вызывает property.LogError($"Sparse class data types must not be BlueprintReadWrite. Type '{SparseClassDataStruct.EngineName}' Property '{property.SourceName}'")
528   Объявляет — UhtClass? superClass = classObj.SuperClass;
529   Если superClass != null
531     Объявляет — string[]? superSparseClassDataTypes = superClass.MetaData.GetStringArray(UhtNames.SparseClassDataTypes);
532     Если superSparseClassDataTypes != null
534       Перебор — foreach (string superSparseClassDataTypeName in superSparseClassDataTypes)
536         Объявляет — UhtScriptStruct? superSparseScriptStruct = Session.FindType(null, UhtFindOptions.EngineName | UhtFindOptions.ScriptStruct, superSparseClassDataTypeName) as UhtScriptStruct;
537         Если superSparseScriptStruct != null
539           Если !SparseClassDataStruct.IsChildOf(superSparseScriptStruct)
541             Вызывает this.LogError( $"Class '{SourceName}' is a child of '{superClass.SourceName}' but its sparse class data struct " + $"'{SparseClassDataStruct.EngineName}', does not inherit from '{superSparseScriptStruct.EngineName}'.")
```

<a id="sym-18996"></a>

## CollectReferences

Source/Programs/Shared/EpicGames.UHT/Types/UhtStruct.cs, строка 554 · method

```
CollectReferences(IUhtReferenceCollector collector)
```

AST · строки 554–558

```
556 Вызывает base.CollectReferences(collector)
557 Вызывает collector.AddObjectReference(SparseClassDataStruct, UhtSingletonType.ConstInit)
```

<a id="sym-18997"></a>

## ShortLowercaseText

Source/Programs/Shared/EpicGames.UHT/Types/UhtType.cs, строка 88 · method

```
ShortLowercaseText(this UhtEngineType engineType)
```

AST · строки 88–105

```
90 Выбор ветви — switch (engineType)
91   Операция — { case UhtEngineType.Package: return "package"; case UhtEngineType.Class: case UhtEngineType.Interface: case UhtEngineType.NativeInterface: return "class"; case UhtEngineType.ScriptStruct: return "struct"; case UhtEngineType.Enum: return "enum"; case UhtEngineType.Function: case UhtEngineType.SparseDelegate: case UhtEngineType.Delegate: return "function"; case UhtEngineType.Property: return "property"; default: throw new UhtIceException("Invalid engine extended type"); }
```

<a id="sym-18998"></a>

## ShortCapitalizedText

Source/Programs/Shared/EpicGames.UHT/Types/UhtType.cs, строка 113 · method

```
ShortCapitalizedText(this UhtEngineType engineType)
```

AST · строки 113–130

```
115 Выбор ветви — switch (engineType)
116   Операция — { case UhtEngineType.Package: return "Package"; case UhtEngineType.Class: case UhtEngineType.Interface: case UhtEngineType.NativeInterface: return "Class"; case UhtEngineType.ScriptStruct: return "Struct"; case UhtEngineType.Enum: return "Enum"; case UhtEngineType.Function: case UhtEngineType.SparseDelegate: case UhtEngineType.Delegate: return "Function"; case UhtEngineType.Property: return "Property"; default: throw new UhtIceException("Invalid engine extended type"); }
```

<a id="sym-18999"></a>

## LowercaseText

Source/Programs/Shared/EpicGames.UHT/Types/UhtType.cs, строка 138 · method

```
LowercaseText(this UhtEngineType engineType)
```

AST · строки 138–155

```
140 Выбор ветви — switch (engineType)
141   Операция — { case UhtEngineType.Package: return "package"; case UhtEngineType.Class: return "class"; case UhtEngineType.Interface: return "interface"; case UhtEngineType.NativeInterface: return "native interface"; case UhtEngineType.ScriptStruct: return "struct"; case UhtEngineType.Enum: return "enum"; case UhtEngineType.Function: return "function"; case UhtEngineType.Delegate: return "delegate"; case UhtEngineType.SparseDelegate: return "sparse delegate"; case UhtEngineType.Property: return "property"; default: throw new UhtIceException("Invalid engine extended type"); }
```

<a id="sym-19000"></a>

## CapitalizedText

Source/Programs/Shared/EpicGames.UHT/Types/UhtType.cs, строка 163 · method

```
CapitalizedText(this UhtEngineType engineType)
```

AST · строки 163–180

```
165 Выбор ветви — switch (engineType)
166   Операция — { case UhtEngineType.Package: return "Package"; case UhtEngineType.Class: return "Class"; case UhtEngineType.Interface: return "Interface"; case UhtEngineType.NativeInterface: return "Native interface"; case UhtEngineType.ScriptStruct: return "Struct"; case UhtEngineType.Enum: return "Enum"; case UhtEngineType.Function: return "Function"; case UhtEngineType.Delegate: return "Delegate"; case UhtEngineType.SparseDelegate: return "SparseDelegate"; case UhtEngineType.Property: return "Property"; default: throw new UhtIceException("Invalid engine extended type"); }
```

