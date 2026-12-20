# Записи 1995001–1996000

[По модулям](README.md) · [Предыдущий том](symbols-1995.md) · [Следующий том](symbols-1997.md)

<a id="sym-1995001"></a>

## base::UTF8ToUTF16

Source/ThirdParty/WebRTC/5414/Include/base/strings/utf_string_conversions.h, строка 40 · prototype

```
BASE_EXPORT bool base::UTF8ToUTF16(const char * src,size_t src_len,std::u16string * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995002"></a>

## base::UTF8ToUTF16

Source/ThirdParty/WebRTC/5414/Include/base/strings/utf_string_conversions.h, строка 43 · prototype

```
BASE_EXPORT std::u16string base::UTF8ToUTF16(StringPiece utf8)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995003"></a>

## base::UTF16ToUTF8

Source/ThirdParty/WebRTC/5414/Include/base/strings/utf_string_conversions.h, строка 44 · prototype

```
BASE_EXPORT bool base::UTF16ToUTF8(const char16_t * src,size_t src_len,std::string * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995004"></a>

## base::UTF16ToUTF8

Source/ThirdParty/WebRTC/5414/Include/base/strings/utf_string_conversions.h, строка 47 · prototype

```
BASE_EXPORT std::string base::UTF16ToUTF8(StringPiece16 utf16)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995005"></a>

## base::ASCIIToUTF16

Source/ThirdParty/WebRTC/5414/Include/base/strings/utf_string_conversions.h, строка 51 · prototype

```
BASE_EXPORT std::u16string base::ASCIIToUTF16(StringPiece ascii)
```

Комментарий исходника

```
This converts an ASCII string, typically a hardcoded constant, to a UTF16
string.
```

<a id="sym-1995006"></a>

## base::UTF16ToASCII

Source/ThirdParty/WebRTC/5414/Include/base/strings/utf_string_conversions.h, строка 55 · prototype

```
BASE_EXPORT std::string base::UTF16ToASCII(StringPiece16 utf16)
```

Комментарий исходника

```
Converts to 7-bit ASCII by truncating. The result must be known to be ASCII
beforehand.
```

<a id="sym-1995007"></a>

## base::ASCIIToWide

Source/ThirdParty/WebRTC/5414/Include/base/strings/utf_string_conversions.h, строка 60 · prototype

```
BASE_EXPORT std::wstring base::ASCIIToWide(StringPiece ascii)
```

Комментарий исходника

```
This converts an ASCII string, typically a hardcoded constant, to a wide
string.
```

<a id="sym-1995008"></a>

## base::WideToASCII

Source/ThirdParty/WebRTC/5414/Include/base/strings/utf_string_conversions.h, строка 64 · prototype

```
BASE_EXPORT std::string base::WideToASCII(WStringPiece wide)
```

Комментарий исходника

```
Converts to 7-bit ASCII by truncating. The result must be known to be ASCII
beforehand.
```

<a id="sym-1995009"></a>

## base::WideToUTF16

Source/ThirdParty/WebRTC/5414/Include/base/strings/utf_string_conversions.h, строка 72 · function

```
std::u16string base::WideToUTF16(const wchar_t (& str)[N])
```

AST · строки 72–75

```
73 Операция — static_assert(N == 0, "Error: Use the u\"...\" prefix instead.");
74 Возвращает std::u16string()
```

<a id="sym-1995010"></a>

## base::UTF8ToUTF16

Source/ThirdParty/WebRTC/5414/Include/base/strings/utf_string_conversions.h, строка 78 · function

```
std::u16string base::UTF8ToUTF16(const char (& str)[N])
```

AST · строки 78–81

```
79 Операция — static_assert(N == 0, "Error: Use the u\"...\" prefix instead.");
80 Возвращает std::u16string()
```

<a id="sym-1995011"></a>

## base::ASCIIToUTF16

Source/ThirdParty/WebRTC/5414/Include/base/strings/utf_string_conversions.h, строка 84 · function

```
std::u16string base::ASCIIToUTF16(const char (& str)[N])
```

AST · строки 84–87

```
85 Операция — static_assert(N == 0, "Error: Use the u\"...\" prefix instead.");
86 Возвращает std::u16string()
```

<a id="sym-1995012"></a>

## base::ASCIIToUTF16

Source/ThirdParty/WebRTC/5414/Include/base/strings/utf_string_conversions.h, строка 92 · function

```
std::u16string base::ASCIIToUTF16(char (& str)[N])
```

AST · строки 92–94

```
93 Возвращает ASCIIToUTF16(StringPiece(str))
```

<a id="sym-1995013"></a>

## base::MatcherStringPattern::MatcherStringPattern

Source/ThirdParty/WebRTC/5414/Include/base/substring_set_matcher/matcher_string_pattern.h, строка 28 · prototype

```
base::MatcherStringPattern::MatcherStringPattern(std::string pattern,ID id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995014"></a>

## base::MatcherStringPattern::MatcherStringPattern

Source/ThirdParty/WebRTC/5414/Include/base/substring_set_matcher/matcher_string_pattern.h, строка 30 · prototype

```
base::MatcherStringPattern::MatcherStringPattern(const MatcherStringPattern &)
```

Явное объявление · строки 30–30

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1995015"></a>

## base::MatcherStringPattern::operator =

Source/ThirdParty/WebRTC/5414/Include/base/substring_set_matcher/matcher_string_pattern.h, строка 31 · prototype

```
MatcherStringPattern & base::MatcherStringPattern::operator =(const MatcherStringPattern &)
```

Явное объявление · строки 31–31

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1995016"></a>

## base::MatcherStringPattern::~MatcherStringPattern

Source/ThirdParty/WebRTC/5414/Include/base/substring_set_matcher/matcher_string_pattern.h, строка 33 · prototype

```
base::MatcherStringPattern::~MatcherStringPattern()
```

Реализация для этой записи пока не установлена.

<a id="sym-1995017"></a>

## base::MatcherStringPattern::MatcherStringPattern

Source/ThirdParty/WebRTC/5414/Include/base/substring_set_matcher/matcher_string_pattern.h, строка 34 · prototype

```
base::MatcherStringPattern::MatcherStringPattern(MatcherStringPattern &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995018"></a>

## base::MatcherStringPattern::operator =

Source/ThirdParty/WebRTC/5414/Include/base/substring_set_matcher/matcher_string_pattern.h, строка 35 · prototype

```
MatcherStringPattern & base::MatcherStringPattern::operator =(MatcherStringPattern &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995019"></a>

## base::MatcherStringPattern::pattern

Source/ThirdParty/WebRTC/5414/Include/base/substring_set_matcher/matcher_string_pattern.h, строка 36 · function

```
const std::string & base::MatcherStringPattern::pattern() const
```

Границы Ctags · строки 36–36

```
36 Возвращает pattern_
```

<a id="sym-1995020"></a>

## base::MatcherStringPattern::id

Source/ThirdParty/WebRTC/5414/Include/base/substring_set_matcher/matcher_string_pattern.h, строка 37 · function

```
ID base::MatcherStringPattern::id() const
```

AST · строки 37–37

```
37 Возвращает id_
```

<a id="sym-1995021"></a>

## base::MatcherStringPattern::operator <

Source/ThirdParty/WebRTC/5414/Include/base/substring_set_matcher/matcher_string_pattern.h, строка 39 · prototype

```
bool base::MatcherStringPattern::operator <(const MatcherStringPattern & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1995022"></a>

## base::SubstringSetMatcher::SubstringSetMatcher

Source/ThirdParty/WebRTC/5414/Include/base/substring_set_matcher/substring_set_matcher.h, строка 25 · prototype

```
base::SubstringSetMatcher::SubstringSetMatcher()
```

Вхождение вызова · строки 25–25

```
25 В теле другой функции вызывается SubstringSetMatcher(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1995023"></a>

## base::SubstringSetMatcher::SubstringSetMatcher

Source/ThirdParty/WebRTC/5414/Include/base/substring_set_matcher/substring_set_matcher.h, строка 26 · prototype

```
base::SubstringSetMatcher::SubstringSetMatcher(const SubstringSetMatcher &)
```

Явное объявление · строки 26–26

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1995024"></a>

## base::SubstringSetMatcher::operator =

Source/ThirdParty/WebRTC/5414/Include/base/substring_set_matcher/substring_set_matcher.h, строка 27 · prototype

```
SubstringSetMatcher & base::SubstringSetMatcher::operator =(const SubstringSetMatcher &)
```

Явное объявление · строки 27–27

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1995025"></a>

## base::SubstringSetMatcher::~SubstringSetMatcher

Source/ThirdParty/WebRTC/5414/Include/base/substring_set_matcher/substring_set_matcher.h, строка 29 · prototype

```
base::SubstringSetMatcher::~SubstringSetMatcher()
```

Реализация для этой записи пока не установлена.

<a id="sym-1995026"></a>

## base::SubstringSetMatcher::Build

Source/ThirdParty/WebRTC/5414/Include/base/substring_set_matcher/substring_set_matcher.h, строка 44 · prototype

```
bool base::SubstringSetMatcher::Build(const std::vector<MatcherStringPattern> & patterns)
```

Комментарий исходника

```
Registers all |patterns|. Each pattern needs to have a unique ID and all
pattern strings must be unique. Build() should be called exactly once
(before it is called, the tree is empty).

Complexity:
Let n = number of patterns.
Let S = sum of pattern lengths.
Let k = range of char. Generally 256.
Complexity = O(nlogn + S * logk)
nlogn comes from sorting the patterns.
log(k) comes from our usage of std::map to store edges.

Returns true on success (may fail if e.g. if the tree gets too many nodes).
```

<a id="sym-1995027"></a>

## base::SubstringSetMatcher::Build

Source/ThirdParty/WebRTC/5414/Include/base/substring_set_matcher/substring_set_matcher.h, строка 45 · prototype

```
bool base::SubstringSetMatcher::Build(std::vector<const MatcherStringPattern * > patterns)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995028"></a>

## base::SubstringSetMatcher::Match

Source/ThirdParty/WebRTC/5414/Include/base/substring_set_matcher/substring_set_matcher.h, строка 55 · prototype

```
bool base::SubstringSetMatcher::Match(const std::string & text,std::set<MatcherStringPattern::ID> * matches) const
```

Комментарий исходника

```
Matches |text| against all registered MatcherStringPatterns. Stores the IDs
of matching patterns in |matches|. |matches| is not cleared before adding
to it.
Complexity:
Let t = length of |text|.
Let k = range of char. Generally 256.
Let z = number of matches returned.
Complexity = O(t * logk + zlogz)
```

<a id="sym-1995029"></a>

## base::SubstringSetMatcher::AnyMatch

Source/ThirdParty/WebRTC/5414/Include/base/substring_set_matcher/substring_set_matcher.h, строка 62 · prototype

```
bool base::SubstringSetMatcher::AnyMatch(const std::string & text) const
```

Комментарий исходника

```
As Match(), except it returns immediately on the first match.
This allows true/false matching to be done without any dynamic
memory allocation.
Complexity = O(t * logk)
```

<a id="sym-1995030"></a>

## base::SubstringSetMatcher::IsEmpty

Source/ThirdParty/WebRTC/5414/Include/base/substring_set_matcher/substring_set_matcher.h, строка 65 · function

```
bool base::SubstringSetMatcher::IsEmpty() const
```

AST · строки 65–65

```
65 Возвращает is_empty_
```

<a id="sym-1995031"></a>

## base::SubstringSetMatcher::EstimateMemoryUsage

Source/ThirdParty/WebRTC/5414/Include/base/substring_set_matcher/substring_set_matcher.h, строка 69 · prototype

```
size_t base::SubstringSetMatcher::EstimateMemoryUsage() const
```

Комментарий исходника

```
Returns the dynamically allocated memory usage in bytes. See
base/trace_event/memory_usage_estimator.h for details.
```

<a id="sym-1995032"></a>

## base::SubstringSetMatcher::AhoCorasickNode::AhoCorasickNode

Source/ThirdParty/WebRTC/5414/Include/base/substring_set_matcher/substring_set_matcher.h, строка 161 · prototype

```
base::SubstringSetMatcher::AhoCorasickNode::AhoCorasickNode()
```

Реализация для этой записи пока не установлена.

<a id="sym-1995033"></a>

## base::SubstringSetMatcher::AhoCorasickNode::~AhoCorasickNode

Source/ThirdParty/WebRTC/5414/Include/base/substring_set_matcher/substring_set_matcher.h, строка 162 · prototype

```
base::SubstringSetMatcher::AhoCorasickNode::~AhoCorasickNode()
```

Реализация для этой записи пока не установлена.

<a id="sym-1995034"></a>

## base::SubstringSetMatcher::AhoCorasickNode::AhoCorasickNode

Source/ThirdParty/WebRTC/5414/Include/base/substring_set_matcher/substring_set_matcher.h, строка 163 · prototype

```
base::SubstringSetMatcher::AhoCorasickNode::AhoCorasickNode(AhoCorasickNode && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995035"></a>

## base::SubstringSetMatcher::AhoCorasickNode::operator =

Source/ThirdParty/WebRTC/5414/Include/base/substring_set_matcher/substring_set_matcher.h, строка 164 · prototype

```
AhoCorasickNode & base::SubstringSetMatcher::AhoCorasickNode::operator =(AhoCorasickNode && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995036"></a>

## base::SubstringSetMatcher::AhoCorasickNode::GetEdge

Source/ThirdParty/WebRTC/5414/Include/base/substring_set_matcher/substring_set_matcher.h, строка 166 · function

```
NodeID base::SubstringSetMatcher::AhoCorasickNode::GetEdge(uint32_t label) const
```

AST · строки 166–178

```
167 Если (edges_capacity_ != 0)
168   Возвращает GetEdgeNoInline(label)
170 Операция — static_assert(kNumInlineEdges == 2, "Code below needs updating");
171 Если (edges_.inline_edges[0].label == label)
172   Возвращает edges_.inline_edges[0].node_id
174 Если (edges_.inline_edges[1].label == label)
175   Возвращает edges_.inline_edges[1].node_id
177 Возвращает kInvalidNodeID
```

<a id="sym-1995037"></a>

## base::SubstringSetMatcher::AhoCorasickNode::GetEdgeNoInline

Source/ThirdParty/WebRTC/5414/Include/base/substring_set_matcher/substring_set_matcher.h, строка 179 · prototype

```
NodeID base::SubstringSetMatcher::AhoCorasickNode::GetEdgeNoInline(uint32_t label) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 168](symbols-1996.md#sym-1995036)

<a id="sym-1995038"></a>

## base::SubstringSetMatcher::AhoCorasickNode::SetEdge

Source/ThirdParty/WebRTC/5414/Include/base/substring_set_matcher/substring_set_matcher.h, строка 180 · prototype

```
void base::SubstringSetMatcher::AhoCorasickNode::SetEdge(uint32_t label,NodeID node)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 205](symbols-1996.md#sym-1995042) · [строка 226](symbols-1996.md#sym-1995045)

<a id="sym-1995039"></a>

## base::SubstringSetMatcher::AhoCorasickNode::edges

Source/ThirdParty/WebRTC/5414/Include/base/substring_set_matcher/substring_set_matcher.h, строка 181 · function

```
const AhoCorasickEdge * base::SubstringSetMatcher::AhoCorasickNode::edges() const
```

AST · строки 181–187

```
184 Вызывает DCHECK_EQ(0u, reinterpret_cast<uintptr_t>(edges_.inline_edges) % alignof(AhoCorasickEdge))
186 Возвращает edges_capacity_ == 0 ? edges_.inline_edges : edges_.edges
```

<a id="sym-1995040"></a>

## base::SubstringSetMatcher::AhoCorasickNode::failure

Source/ThirdParty/WebRTC/5414/Include/base/substring_set_matcher/substring_set_matcher.h, строка 189 · function

```
NodeID base::SubstringSetMatcher::AhoCorasickNode::failure() const
```

AST · строки 189–199

```
193 Объявляет — const AhoCorasickEdge& first_edge = *edges();
194 Если (first_edge.label == kFailureNodeLabel)
195   Возвращает first_edge.node_id
196 Иначе
197   Возвращает kRootID
```

<a id="sym-1995041"></a>

## base::SubstringSetMatcher::AhoCorasickNode::SetFailure

Source/ThirdParty/WebRTC/5414/Include/base/substring_set_matcher/substring_set_matcher.h, строка 200 · prototype

```
void base::SubstringSetMatcher::AhoCorasickNode::SetFailure(NodeID failure)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995042"></a>

## base::SubstringSetMatcher::AhoCorasickNode::SetMatchID

Source/ThirdParty/WebRTC/5414/Include/base/substring_set_matcher/substring_set_matcher.h, строка 202 · function

```
void base::SubstringSetMatcher::AhoCorasickNode::SetMatchID(MatcherStringPattern::ID id)
```

AST · строки 202–207

```
203 Вызывает DCHECK(!IsEndOfPattern())
204 Вызывает DCHECK(id < kInvalidNodeID)
205 Вызывает SetEdge(kMatchIDLabel, static_cast<NodeID>(id))
206 Записывает в has_outputs_ значение true
```

<a id="sym-1995043"></a>

## base::SubstringSetMatcher::AhoCorasickNode::IsEndOfPattern

Source/ThirdParty/WebRTC/5414/Include/base/substring_set_matcher/substring_set_matcher.h, строка 210 · function

```
bool base::SubstringSetMatcher::AhoCorasickNode::IsEndOfPattern() const
```

AST · строки 210–216

```
211 Если (!has_outputs_)
213   Возвращает false
215 Возвращает GetEdge(kMatchIDLabel) != kInvalidNodeID
```

<a id="sym-1995044"></a>

## base::SubstringSetMatcher::AhoCorasickNode::GetMatchID

Source/ThirdParty/WebRTC/5414/Include/base/substring_set_matcher/substring_set_matcher.h, строка 219 · function

```
MatcherStringPattern::ID base::SubstringSetMatcher::AhoCorasickNode::GetMatchID() const
```

AST · строки 219–222

```
220 Вызывает DCHECK(IsEndOfPattern())
221 Возвращает GetEdge(kMatchIDLabel)
```

<a id="sym-1995045"></a>

## base::SubstringSetMatcher::AhoCorasickNode::SetOutputLink

Source/ThirdParty/WebRTC/5414/Include/base/substring_set_matcher/substring_set_matcher.h, строка 224 · function

```
void base::SubstringSetMatcher::AhoCorasickNode::SetOutputLink(NodeID node)
```

AST · строки 224–229

```
225 Если (node != kInvalidNodeID)
226   Вызывает SetEdge(kOutputLinkLabel, node)
227   Записывает в has_outputs_ значение true
```

<a id="sym-1995046"></a>

## base::SubstringSetMatcher::AhoCorasickNode::output_link

Source/ThirdParty/WebRTC/5414/Include/base/substring_set_matcher/substring_set_matcher.h, строка 230 · function

```
NodeID base::SubstringSetMatcher::AhoCorasickNode::output_link() const
```

Возвращает результат GetEdge с аргументами kOutputLinkLabel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 230–230

```
230 Возвращает GetEdge(kOutputLinkLabel)
```

<a id="sym-1995047"></a>

## base::SubstringSetMatcher::AhoCorasickNode::EstimateMemoryUsage

Source/ThirdParty/WebRTC/5414/Include/base/substring_set_matcher/substring_set_matcher.h, строка 232 · prototype

```
size_t base::SubstringSetMatcher::AhoCorasickNode::EstimateMemoryUsage() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1995048"></a>

## base::SubstringSetMatcher::AhoCorasickNode::num_edges

Source/ThirdParty/WebRTC/5414/Include/base/substring_set_matcher/substring_set_matcher.h, строка 233 · function

```
size_t base::SubstringSetMatcher::AhoCorasickNode::num_edges() const
```

AST · строки 233–239

```
234 Если (edges_capacity_ == 0)
235   Возвращает kNumInlineEdges - num_free_edges_
236 Иначе
237   Возвращает edges_capacity_ - num_free_edges_
```

<a id="sym-1995049"></a>

## base::SubstringSetMatcher::AhoCorasickNode::has_outputs

Source/ThirdParty/WebRTC/5414/Include/base/substring_set_matcher/substring_set_matcher.h, строка 241 · function

```
bool base::SubstringSetMatcher::AhoCorasickNode::has_outputs() const
```

AST · строки 241–241

```
241 Возвращает has_outputs_
```

<a id="sym-1995050"></a>

## base::SubstringSetMatcher::GetTreeSize

Source/ThirdParty/WebRTC/5414/Include/base/substring_set_matcher/substring_set_matcher.h, строка 311 · prototype

```
NodeID base::SubstringSetMatcher::GetTreeSize(const std::vector<const MatcherStringPattern * > & patterns) const
```

Комментарий исходника

```
Given the set of patterns, compute how many nodes will the corresponding
Aho-Corasick tree have. Note that |patterns| need to be sorted.
```

<a id="sym-1995051"></a>

## base::SubstringSetMatcher::BuildAhoCorasickTree

Source/ThirdParty/WebRTC/5414/Include/base/substring_set_matcher/substring_set_matcher.h, строка 314 · prototype

```
void base::SubstringSetMatcher::BuildAhoCorasickTree(const SubstringPatternVector & patterns)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995052"></a>

## base::SubstringSetMatcher::InsertPatternIntoAhoCorasickTree

Source/ThirdParty/WebRTC/5414/Include/base/substring_set_matcher/substring_set_matcher.h, строка 318 · prototype

```
void base::SubstringSetMatcher::InsertPatternIntoAhoCorasickTree(const MatcherStringPattern * pattern)
```

Комментарий исходника

```
Inserts a path for |pattern->pattern()| into the tree and adds
|pattern->id()| to the set of matches.
```

<a id="sym-1995053"></a>

## base::SubstringSetMatcher::CreateFailureAndOutputEdges

Source/ThirdParty/WebRTC/5414/Include/base/substring_set_matcher/substring_set_matcher.h, строка 320 · prototype

```
void base::SubstringSetMatcher::CreateFailureAndOutputEdges()
```

Реализация для этой записи пока не установлена.

<a id="sym-1995054"></a>

## base::SubstringSetMatcher::AccumulateMatchesForNode

Source/ThirdParty/WebRTC/5414/Include/base/substring_set_matcher/substring_set_matcher.h, строка 324 · prototype

```
void base::SubstringSetMatcher::AccumulateMatchesForNode(const AhoCorasickNode * node,std::set<MatcherStringPattern::ID> * matches) const
```

Комментарий исходника

```
Adds all pattern IDs to |matches| which are a suffix of the string
represented by |node|.
```

<a id="sym-1995055"></a>

## base::SupportsUserData::SupportsUserData

Source/ThirdParty/WebRTC/5414/Include/base/supports_user_data.h, строка 21 · prototype

```
base::SupportsUserData::SupportsUserData()
```

Вхождение вызова · строки 21–21

```
21 В теле другой функции вызывается SupportsUserData(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1995056"></a>

## base::SupportsUserData::SupportsUserData

Source/ThirdParty/WebRTC/5414/Include/base/supports_user_data.h, строка 22 · prototype

```
base::SupportsUserData::SupportsUserData(SupportsUserData &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995057"></a>

## base::SupportsUserData::operator =

Source/ThirdParty/WebRTC/5414/Include/base/supports_user_data.h, строка 23 · prototype

```
SupportsUserData & base::SupportsUserData::operator =(SupportsUserData &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995058"></a>

## base::SupportsUserData::SupportsUserData

Source/ThirdParty/WebRTC/5414/Include/base/supports_user_data.h, строка 24 · prototype

```
base::SupportsUserData::SupportsUserData(const SupportsUserData &)
```

Явное объявление · строки 24–24

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1995059"></a>

## base::SupportsUserData::operator =

Source/ThirdParty/WebRTC/5414/Include/base/supports_user_data.h, строка 25 · prototype

```
SupportsUserData & base::SupportsUserData::operator =(const SupportsUserData &)
```

Явное объявление · строки 25–25

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1995060"></a>

## base::SupportsUserData::Data::~Data

Source/ThirdParty/WebRTC/5414/Include/base/supports_user_data.h, строка 32 · prototype

```
base::SupportsUserData::Data::~Data()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1995061"></a>

## base::SupportsUserData::Data::Clone

Source/ThirdParty/WebRTC/5414/Include/base/supports_user_data.h, строка 35 · prototype

```
std::unique_ptr<Data> base::SupportsUserData::Data::Clone()
```

Комментарий исходника

```
Returns a copy of |this|; null if copy is not supported.
```

<a id="sym-1995062"></a>

## base::SupportsUserData::GetUserData

Source/ThirdParty/WebRTC/5414/Include/base/supports_user_data.h, строка 42 · prototype

```
Data * base::SupportsUserData::GetUserData(const void * key) const
```

Комментарий исходника

```
The user data allows the clients to associate data with this object.
|key| must not be null--that value is too vulnerable for collision.
NOTE: SetUserData() with an empty unique_ptr behaves the same as
RemoveUserData().
```

<a id="sym-1995063"></a>

## base::SupportsUserData::SetUserData

Source/ThirdParty/WebRTC/5414/Include/base/supports_user_data.h, строка 43 · prototype

```
void base::SupportsUserData::SetUserData(const void * key,std::unique_ptr<Data> data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995064"></a>

## base::SupportsUserData::RemoveUserData

Source/ThirdParty/WebRTC/5414/Include/base/supports_user_data.h, строка 44 · prototype

```
void base::SupportsUserData::RemoveUserData(const void * key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995065"></a>

## base::SupportsUserData::CloneDataFrom

Source/ThirdParty/WebRTC/5414/Include/base/supports_user_data.h, строка 49 · prototype

```
void base::SupportsUserData::CloneDataFrom(const SupportsUserData & other)
```

Комментарий исходника

```
Adds all data from |other|, that is clonable, to |this|. That is, this
iterates over the data in |other|, and any data that returns non-null from
Clone() is added to |this|.
```

<a id="sym-1995066"></a>

## base::SupportsUserData::DetachFromSequence

Source/ThirdParty/WebRTC/5414/Include/base/supports_user_data.h, строка 55 · prototype

```
void base::SupportsUserData::DetachFromSequence()
```

Комментарий исходника

```
SupportsUserData is not thread-safe, and on debug build will assert it is
only used on one execution sequence. Calling this method allows the caller
to hand the SupportsUserData instance across execution sequences. Use only
if you are taking full control of the synchronization of that hand over.
```

<a id="sym-1995067"></a>

## base::SupportsUserData::~SupportsUserData

Source/ThirdParty/WebRTC/5414/Include/base/supports_user_data.h, строка 58 · prototype

```
base::SupportsUserData::~SupportsUserData()
```

Реализация для этой записи пока не установлена.

<a id="sym-1995068"></a>

## base::SupportsUserData::ClearAllUserData

Source/ThirdParty/WebRTC/5414/Include/base/supports_user_data.h, строка 62 · prototype

```
void base::SupportsUserData::ClearAllUserData()
```

Комментарий исходника

```
Clear all user data from this object. This can be used if the subclass
needs to provide reset functionality.
```

<a id="sym-1995069"></a>

## base::SupportsUserData::SEQUENCE_CHECKER

Source/ThirdParty/WebRTC/5414/Include/base/supports_user_data.h, строка 70 · prototype

```
base::SupportsUserData::SEQUENCE_CHECKER(sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1776)

Комментарий исходника

```
Guards usage of |user_data_|
```

<a id="sym-1995070"></a>

## base::UserDataAdapter::Get

Source/ThirdParty/WebRTC/5414/Include/base/supports_user_data.h, строка 78 · function

```
T * base::UserDataAdapter::Get(const SupportsUserData * supports_user_data,const void * key)
```

AST · строки 78–82

```
79 Объявляет — UserDataAdapter* data = static_cast<UserDataAdapter*>(supports_user_data->GetUserData(key));
81 Возвращает data ? static_cast<T*>(data->object_.get()) : nullptr
```

<a id="sym-1995071"></a>

## base::UserDataAdapter::UserDataAdapter

Source/ThirdParty/WebRTC/5414/Include/base/supports_user_data.h, строка 84 · function

```
base::UserDataAdapter::UserDataAdapter(T * object)
```

AST · строки 84–84

```
84 Инициализирует — : object_(object)
84 Пустое тело функции.
```

<a id="sym-1995072"></a>

## base::UserDataAdapter::UserDataAdapter

Source/ThirdParty/WebRTC/5414/Include/base/supports_user_data.h, строка 85 · prototype

```
base::UserDataAdapter::UserDataAdapter(const UserDataAdapter &)
```

Явное объявление · строки 85–85

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1995073"></a>

## base::UserDataAdapter::operator =

Source/ThirdParty/WebRTC/5414/Include/base/supports_user_data.h, строка 86 · prototype

```
UserDataAdapter & base::UserDataAdapter::operator =(const UserDataAdapter &)
```

Явное объявление · строки 86–86

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1995074"></a>

## base::UserDataAdapter::~UserDataAdapter

Source/ThirdParty/WebRTC/5414/Include/base/supports_user_data.h, строка 87 · prototype

```
base::UserDataAdapter::~UserDataAdapter()
```

Явное объявление · строки 87–87

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1995075"></a>

## base::UserDataAdapter::release

Source/ThirdParty/WebRTC/5414/Include/base/supports_user_data.h, строка 89 · function

```
T * base::UserDataAdapter::release()
```

Возвращает результат object_.release без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–89

```
89 Возвращает object_.release()
```

<a id="sym-1995076"></a>

## base::SyncSocket::SyncSocket

Source/ThirdParty/WebRTC/5414/Include/base/sync_socket.h, строка 33 · prototype

```
base::SyncSocket::SyncSocket()
```

Вхождение вызова · строки 33–33

```
33 В теле другой функции вызывается SyncSocket(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1995077"></a>

## base::SyncSocket::SyncSocket

Source/ThirdParty/WebRTC/5414/Include/base/sync_socket.h, строка 36 · prototype

```
base::SyncSocket::SyncSocket(Handle handle)
```

Комментарий исходника

```
Creates a SyncSocket from a Handle.
```

<a id="sym-1995078"></a>

## base::SyncSocket::SyncSocket

Source/ThirdParty/WebRTC/5414/Include/base/sync_socket.h, строка 37 · prototype

```
base::SyncSocket::SyncSocket(ScopedHandle handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995079"></a>

## base::SyncSocket::SyncSocket

Source/ThirdParty/WebRTC/5414/Include/base/sync_socket.h, строка 38 · prototype

```
base::SyncSocket::SyncSocket(const SyncSocket &)
```

Явное объявление · строки 38–38

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1995080"></a>

## base::SyncSocket::operator =

Source/ThirdParty/WebRTC/5414/Include/base/sync_socket.h, строка 39 · prototype

```
SyncSocket & base::SyncSocket::operator =(const SyncSocket &)
```

Явное объявление · строки 39–39

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1995081"></a>

## base::SyncSocket::~SyncSocket

Source/ThirdParty/WebRTC/5414/Include/base/sync_socket.h, строка 40 · prototype

```
base::SyncSocket::~SyncSocket()
```

Реализация для этой записи пока не установлена.

<a id="sym-1995082"></a>

## base::SyncSocket::CreatePair

Source/ThirdParty/WebRTC/5414/Include/base/sync_socket.h, строка 45 · prototype

```
bool base::SyncSocket::CreatePair(SyncSocket * socket_a,SyncSocket * socket_b)
```

Комментарий исходника

```
Initializes and connects a pair of sockets.
|socket_a| and |socket_b| must not hold a valid handle.  Upon successful
return, the sockets will both be valid and connected.
```

<a id="sym-1995083"></a>

## base::SyncSocket::Close

Source/ThirdParty/WebRTC/5414/Include/base/sync_socket.h, строка 48 · prototype

```
void base::SyncSocket::Close()
```

Комментарий исходника

```
Closes the SyncSocket.
```

<a id="sym-1995084"></a>

## base::SyncSocket::Send

Source/ThirdParty/WebRTC/5414/Include/base/sync_socket.h, строка 56 · prototype

```
size_t base::SyncSocket::Send(const void * buffer,size_t length)
```

Комментарий исходника

```
Sends the message to the remote peer of the SyncSocket.
Note it is not safe to send messages from the same socket handle by
multiple threads simultaneously.
buffer is a pointer to the data to send.
length is the length of the data to send (must be non-zero).
Returns the number of bytes sent, or 0 upon failure.
```

<a id="sym-1995085"></a>

## base::SyncSocket::Receive

Source/ThirdParty/WebRTC/5414/Include/base/sync_socket.h, строка 62 · prototype

```
size_t base::SyncSocket::Receive(void * buffer,size_t length)
```

Комментарий исходника

```
Receives a message from an SyncSocket.
buffer is a pointer to the buffer to receive data.
length is the number of bytes of data to receive (must be non-zero).
Returns the number of bytes received, or 0 upon failure.
```

<a id="sym-1995086"></a>

## base::SyncSocket::ReceiveWithTimeout

Source/ThirdParty/WebRTC/5414/Include/base/sync_socket.h, строка 67 · prototype

```
size_t base::SyncSocket::ReceiveWithTimeout(void * buffer,size_t length,TimeDelta timeout)
```

Комментарий исходника

```
Same as Receive() but only blocks for data until |timeout| has elapsed or
|buffer| |length| is exhausted.  Currently only timeouts less than one
second are allowed.  Return the amount of data read.
```

<a id="sym-1995087"></a>

## base::SyncSocket::Peek

Source/ThirdParty/WebRTC/5414/Include/base/sync_socket.h, строка 73 · prototype

```
size_t base::SyncSocket::Peek()
```

Комментарий исходника

```
Returns the number of bytes available. If non-zero, Receive() will not
not block when called.
```

<a id="sym-1995088"></a>

## base::SyncSocket::IsValid

Source/ThirdParty/WebRTC/5414/Include/base/sync_socket.h, строка 76 · prototype

```
bool base::SyncSocket::IsValid() const
```

Комментарий исходника

```
Returns true if the Handle is valid, and false if it is not.
```

<a id="sym-1995089"></a>

## base::SyncSocket::handle

Source/ThirdParty/WebRTC/5414/Include/base/sync_socket.h, строка 80 · prototype

```
Handle base::SyncSocket::handle() const
```

Комментарий исходника

```
Extracts the contained handle.  Used for transferring between
processes.
```

<a id="sym-1995090"></a>

## base::SyncSocket::Release

Source/ThirdParty/WebRTC/5414/Include/base/sync_socket.h, строка 83 · prototype

```
Handle base::SyncSocket::Release()
```

Комментарий исходника

```
Extracts and takes ownership of the contained handle.
```

<a id="sym-1995091"></a>

## base::SyncSocket::Take

Source/ThirdParty/WebRTC/5414/Include/base/sync_socket.h, строка 84 · prototype

```
ScopedHandle base::SyncSocket::Take()
```

Реализация для этой записи пока не установлена.

<a id="sym-1995092"></a>

## base::CancelableSyncSocket::CancelableSyncSocket

Source/ThirdParty/WebRTC/5414/Include/base/sync_socket.h, строка 95 · prototype

```
base::CancelableSyncSocket::CancelableSyncSocket()
```

Вхождение вызова · строки 95–95

```
95 В теле другой функции вызывается CancelableSyncSocket(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1995093"></a>

## base::CancelableSyncSocket::CancelableSyncSocket

Source/ThirdParty/WebRTC/5414/Include/base/sync_socket.h, строка 96 · prototype

```
base::CancelableSyncSocket::CancelableSyncSocket(Handle handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995094"></a>

## base::CancelableSyncSocket::CancelableSyncSocket

Source/ThirdParty/WebRTC/5414/Include/base/sync_socket.h, строка 97 · prototype

```
base::CancelableSyncSocket::CancelableSyncSocket(ScopedHandle handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995095"></a>

## base::CancelableSyncSocket::CancelableSyncSocket

Source/ThirdParty/WebRTC/5414/Include/base/sync_socket.h, строка 98 · prototype

```
base::CancelableSyncSocket::CancelableSyncSocket(const CancelableSyncSocket &)
```

Явное объявление · строки 98–98

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1995096"></a>

## base::CancelableSyncSocket::operator =

Source/ThirdParty/WebRTC/5414/Include/base/sync_socket.h, строка 99 · prototype

```
CancelableSyncSocket & base::CancelableSyncSocket::operator =(const CancelableSyncSocket &)
```

Явное объявление · строки 99–99

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1995097"></a>

## base::CancelableSyncSocket::~CancelableSyncSocket

Source/ThirdParty/WebRTC/5414/Include/base/sync_socket.h, строка 100 · prototype

```
base::CancelableSyncSocket::~CancelableSyncSocket()
```

Явное объявление · строки 100–100

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1995098"></a>

## base::CancelableSyncSocket::CreatePair

Source/ThirdParty/WebRTC/5414/Include/base/sync_socket.h, строка 104 · prototype

```
bool base::CancelableSyncSocket::CreatePair(CancelableSyncSocket * socket_a,CancelableSyncSocket * socket_b)
```

Комментарий исходника

```
Initializes a pair of cancelable sockets.  See documentation for
SyncSocket::CreatePair for more details.
```

<a id="sym-1995099"></a>

## base::CancelableSyncSocket::Shutdown

Source/ThirdParty/WebRTC/5414/Include/base/sync_socket.h, строка 109 · prototype

```
bool base::CancelableSyncSocket::Shutdown()
```

Комментарий исходника

```
A way to shut down a socket even if another thread is currently performing
a blocking Receive or Send.
```

<a id="sym-1995100"></a>

## base::CancelableSyncSocket::Close

Source/ThirdParty/WebRTC/5414/Include/base/sync_socket.h, строка 118 · prototype

```
void base::CancelableSyncSocket::Close()
```

Комментарий исходника

```
Since the Linux and Mac implementations actually use a socket, shutting
them down from another thread is pretty simple - we can just call
shutdown().  However, the Windows implementation relies on named pipes
and there isn't a way to cancel a blocking synchronous Read that is
supported on <Vista. So, for Windows only, we override these
SyncSocket methods in order to support shutting down the 'socket'.
```

<a id="sym-1995101"></a>

## base::CancelableSyncSocket::Receive

Source/ThirdParty/WebRTC/5414/Include/base/sync_socket.h, строка 119 · prototype

```
size_t base::CancelableSyncSocket::Receive(void * buffer,size_t length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995102"></a>

## base::CancelableSyncSocket::ReceiveWithTimeout

Source/ThirdParty/WebRTC/5414/Include/base/sync_socket.h, строка 120 · prototype

```
size_t base::CancelableSyncSocket::ReceiveWithTimeout(void * buffer,size_t length,TimeDelta timeout)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995103"></a>

## base::CancelableSyncSocket::Send

Source/ThirdParty/WebRTC/5414/Include/base/sync_socket.h, строка 130 · prototype

```
size_t base::CancelableSyncSocket::Send(const void * buffer,size_t length)
```

Комментарий исходника

```
Send() is overridden to catch cases where the remote end is not responding
and we fill the local socket buffer. When the buffer is full, this
implementation of Send() will not block indefinitely as
SyncSocket::Send will, but instead return 0, as no bytes could be sent.
Note that the socket will not be closed in this case.
```

<a id="sym-1995104"></a>

## base::AtomicFlag::AtomicFlag

Source/ThirdParty/WebRTC/5414/Include/base/synchronization/atomic_flag.h, строка 22 · prototype

```
base::AtomicFlag::AtomicFlag()
```

Вхождение вызова · строки 22–22

```
22 В теле другой функции вызывается AtomicFlag(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1995105"></a>

## base::AtomicFlag::AtomicFlag

Source/ThirdParty/WebRTC/5414/Include/base/synchronization/atomic_flag.h, строка 24 · prototype

```
base::AtomicFlag::AtomicFlag(const AtomicFlag &)
```

Явное объявление · строки 24–24

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1995106"></a>

## base::AtomicFlag::operator =

Source/ThirdParty/WebRTC/5414/Include/base/synchronization/atomic_flag.h, строка 25 · prototype

```
AtomicFlag & base::AtomicFlag::operator =(const AtomicFlag &)
```

Явное объявление · строки 25–25

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1995107"></a>

## base::AtomicFlag::~AtomicFlag

Source/ThirdParty/WebRTC/5414/Include/base/synchronization/atomic_flag.h, строка 27 · prototype

```
base::AtomicFlag::~AtomicFlag()
```

Реализация для этой записи пока не установлена.

<a id="sym-1995108"></a>

## base::AtomicFlag::Set

Source/ThirdParty/WebRTC/5414/Include/base/synchronization/atomic_flag.h, строка 30 · prototype

```
void base::AtomicFlag::Set()
```

Комментарий исходника

```
Set the flag. Must always be called from the same sequence.
```

<a id="sym-1995109"></a>

## base::AtomicFlag::IsSet

Source/ThirdParty/WebRTC/5414/Include/base/synchronization/atomic_flag.h, строка 35 · function

```
bool base::AtomicFlag::IsSet() const
```

AST · строки 35–38

```
37 Возвращает flag_.load(std::memory_order_acquire) != 0
```

<a id="sym-1995110"></a>

## base::AtomicFlag::UnsafeResetForTesting

Source/ThirdParty/WebRTC/5414/Include/base/synchronization/atomic_flag.h, строка 42 · prototype

```
void base::AtomicFlag::UnsafeResetForTesting()
```

Комментарий исходника

```
Resets the flag. Be careful when using this: callers might not expect
IsSet() to return false after returning true once.
```

<a id="sym-1995111"></a>

## base::AtomicFlag::SEQUENCE_CHECKER

Source/ThirdParty/WebRTC/5414/Include/base/synchronization/atomic_flag.h, строка 46 · prototype

```
base::AtomicFlag::SEQUENCE_CHECKER(set_sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1776)

<a id="sym-1995112"></a>

## base::ConditionVariable::ConditionVariable

Source/ThirdParty/WebRTC/5414/Include/base/synchronization/condition_variable.h, строка 87 · prototype

```
base::ConditionVariable::ConditionVariable(Lock * user_lock)
```

Комментарий исходника

```
Construct a cv for use with ONLY one user lock.
```

<a id="sym-1995113"></a>

## base::ConditionVariable::ConditionVariable

Source/ThirdParty/WebRTC/5414/Include/base/synchronization/condition_variable.h, строка 89 · prototype

```
base::ConditionVariable::ConditionVariable(const ConditionVariable &)
```

Явное объявление · строки 89–89

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1995114"></a>

## base::ConditionVariable::operator =

Source/ThirdParty/WebRTC/5414/Include/base/synchronization/condition_variable.h, строка 90 · prototype

```
ConditionVariable & base::ConditionVariable::operator =(const ConditionVariable &)
```

Явное объявление · строки 90–90

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1995115"></a>

## base::ConditionVariable::~ConditionVariable

Source/ThirdParty/WebRTC/5414/Include/base/synchronization/condition_variable.h, строка 92 · prototype

```
base::ConditionVariable::~ConditionVariable()
```

Реализация для этой записи пока не установлена.

<a id="sym-1995116"></a>

## base::ConditionVariable::Wait

Source/ThirdParty/WebRTC/5414/Include/base/synchronization/condition_variable.h, строка 97 · prototype

```
void NOT_TAIL_CALLED base::ConditionVariable::Wait()
```

Комментарий исходника

```
Wait() releases the caller's critical section atomically as it starts to
sleep, and the reacquires it when it is signaled. The wait functions are
susceptible to spurious wakeups. (See usage note 1 for more details.)
```

<a id="sym-1995117"></a>

## base::ConditionVariable::TimedWait

Source/ThirdParty/WebRTC/5414/Include/base/synchronization/condition_variable.h, строка 98 · prototype

```
void NOT_TAIL_CALLED base::ConditionVariable::TimedWait(const TimeDelta & max_time)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995118"></a>

## base::ConditionVariable::Broadcast

Source/ThirdParty/WebRTC/5414/Include/base/synchronization/condition_variable.h, строка 102 · prototype

```
void base::ConditionVariable::Broadcast()
```

Комментарий исходника

```
Broadcast() revives all waiting threads. (See usage note 2 for more
details.)
```

<a id="sym-1995119"></a>

## base::ConditionVariable::Signal

Source/ThirdParty/WebRTC/5414/Include/base/synchronization/condition_variable.h, строка 104 · prototype

```
void base::ConditionVariable::Signal()
```

Комментарий исходника

```
Signal() revives one waiting thread.
```

<a id="sym-1995120"></a>

## base::ConditionVariable::declare_only_used_while_idle

Source/ThirdParty/WebRTC/5414/Include/base/synchronization/condition_variable.h, строка 113 · function

```
void base::ConditionVariable::declare_only_used_while_idle()
```

Выполняет присваивание waiting_is_blocking_ из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 113–113

```
113 Записывает в waiting_is_blocking_ значение false
```

<a id="sym-1995121"></a>

## base::Lock::Lock

Source/ThirdParty/WebRTC/5414/Include/base/synchronization/lock.h, строка 27 · function

```
base::Lock::Lock()
```

AST · строки 27–27

```
27 Инициализирует — : lock_()
27 Пустое тело функции.
```

<a id="sym-1995122"></a>

## base::Lock::Lock

Source/ThirdParty/WebRTC/5414/Include/base/synchronization/lock.h, строка 29 · prototype

```
base::Lock::Lock(const Lock &)
```

Явное объявление · строки 29–29

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1995123"></a>

## base::Lock::operator =

Source/ThirdParty/WebRTC/5414/Include/base/synchronization/lock.h, строка 30 · prototype

```
Lock & base::Lock::operator =(const Lock &)
```

Явное объявление · строки 30–30

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1995124"></a>

## base::Lock::~Lock

Source/ThirdParty/WebRTC/5414/Include/base/synchronization/lock.h, строка 32 · function

```
base::Lock::~Lock()
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-1995125"></a>

## base::Lock::Acquire

Source/ThirdParty/WebRTC/5414/Include/base/synchronization/lock.h, строка 34 · function

```
void base::Lock::Acquire()
```

Передаёт управление lock_.Lock без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 34–34

```
34 Вызывает lock_.Lock()
```

<a id="sym-1995126"></a>

## base::Lock::Release

Source/ThirdParty/WebRTC/5414/Include/base/synchronization/lock.h, строка 35 · function

```
void base::Lock::Release()
```

Передаёт управление lock_.Unlock без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 35–35

```
35 Вызывает lock_.Unlock()
```

<a id="sym-1995127"></a>

## base::Lock::Try

Source/ThirdParty/WebRTC/5414/Include/base/synchronization/lock.h, строка 41 · function

```
bool base::Lock::Try()
```

Возвращает результат lock_.Try без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 41–41

```
41 Возвращает lock_.Try()
```

<a id="sym-1995128"></a>

## base::Lock::AssertAcquired

Source/ThirdParty/WebRTC/5414/Include/base/synchronization/lock.h, строка 44 · function

```
void base::Lock::AssertAcquired() const
```

Границы Ctags · строки 44–44

```
44 Пустое тело функции.
```

<a id="sym-1995129"></a>

## base::Lock::HandlesMultipleThreadPriorities

Source/ThirdParty/WebRTC/5414/Include/base/synchronization/lock.h, строка 74 · function

```
bool base::Lock::HandlesMultipleThreadPriorities()
```

AST · строки 74–87

```
75 Ветка препроцессора — #if BUILDFLAG(IS_WIN)
79   Возвращает true
80   Ветка препроцессора — #elif BUILDFLAG(IS_POSIX) || BUILDFLAG(IS_FUCHSIA)
83     Возвращает internal::LockImpl::PriorityInheritanceAvailable()
84     Ветка препроцессора — #else
85       Операция — #error Unsupported platform
```

<a id="sym-1995130"></a>

## base::Lock::CheckHeldAndUnmark

Source/ThirdParty/WebRTC/5414/Include/base/synchronization/lock.h, строка 101 · prototype

```
void base::Lock::CheckHeldAndUnmark()
```

Комментарий исходника

```
Members and routines taking care of locks assertions.
Note that this checks for recursive locks and allows them
if the variable is set.  This is allowed by the underlying implementation
on windows but not on Posix, so we're doing unneeded checks on Posix.
It's worth it to share the code.
```

<a id="sym-1995131"></a>

## base::Lock::CheckUnheldAndMark

Source/ThirdParty/WebRTC/5414/Include/base/synchronization/lock.h, строка 102 · prototype

```
void base::Lock::CheckUnheldAndMark()
```

Реализация для этой записи пока не установлена.

<a id="sym-1995132"></a>

## base::internal::LockImpl::LockImpl

Source/ThirdParty/WebRTC/5414/Include/base/synchronization/lock_impl.h, строка 39 · prototype

```
base::internal::LockImpl::LockImpl(const LockImpl &)
```

Явное объявление · строки 39–39

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1995133"></a>

## base::internal::LockImpl::operator =

Source/ThirdParty/WebRTC/5414/Include/base/synchronization/lock_impl.h, строка 40 · prototype

```
LockImpl & base::internal::LockImpl::operator =(const LockImpl &)
```

Явное объявление · строки 40–40

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1995134"></a>

## base::internal::LockImpl::LockImpl

Source/ThirdParty/WebRTC/5414/Include/base/synchronization/lock_impl.h, строка 54 · prototype

```
base::internal::LockImpl::LockImpl()
```

Вхождение вызова · строки 54–54

```
54 В теле другой функции вызывается LockImpl(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1995135"></a>

## base::internal::LockImpl::~LockImpl

Source/ThirdParty/WebRTC/5414/Include/base/synchronization/lock_impl.h, строка 55 · prototype

```
base::internal::LockImpl::~LockImpl()
```

Реализация для этой записи пока не установлена.

<a id="sym-1995136"></a>

## base::internal::LockImpl::Try

Source/ThirdParty/WebRTC/5414/Include/base/synchronization/lock_impl.h, строка 59 · prototype

```
bool base::internal::LockImpl::Try()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1996.md#sym-1995143) · [вариант 2](symbols-1996.md#sym-1995147)

Комментарий исходника

```
If the lock is not held, take it and return true.  If the lock is already
held by something else, immediately return false.
```

<a id="sym-1995137"></a>

## base::internal::LockImpl::Lock

Source/ThirdParty/WebRTC/5414/Include/base/synchronization/lock_impl.h, строка 62 · prototype

```
void base::internal::LockImpl::Lock()
```

[Разбор связанной реализации](symbols-1996.md#sym-1995142)

Комментарий исходника

```
Take the lock, blocking until it is available if necessary.
```

<a id="sym-1995138"></a>

## base::internal::LockImpl::Unlock

Source/ThirdParty/WebRTC/5414/Include/base/synchronization/lock_impl.h, строка 66 · prototype

```
void base::internal::LockImpl::Unlock()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1996.md#sym-1995144) · [вариант 2](symbols-1996.md#sym-1995148)

Комментарий исходника

```
Release the lock.  This must only be called by the lock's holder: after
a successful call to Try, or a call to Lock.
```

<a id="sym-1995139"></a>

## base::internal::LockImpl::native_handle

Source/ThirdParty/WebRTC/5414/Include/base/synchronization/lock_impl.h, строка 71 · function

```
NativeHandle * base::internal::LockImpl::native_handle()
```

Применяет унарный оператор & к native_handle_ и возвращает результат.

AST · строки 71–71

```
71 Возвращает &native_handle_
```

<a id="sym-1995140"></a>

## base::internal::LockImpl::PriorityInheritanceAvailable

Source/ThirdParty/WebRTC/5414/Include/base/synchronization/lock_impl.h, строка 75 · prototype

```
bool base::internal::LockImpl::PriorityInheritanceAvailable()
```

Комментарий исходника

```
Whether this lock will attempt to use priority inheritance.
```

<a id="sym-1995141"></a>

## base::internal::LockImpl::LockInternalWithTracking

Source/ThirdParty/WebRTC/5414/Include/base/synchronization/lock_impl.h, строка 78 · prototype

```
void base::internal::LockImpl::LockInternalWithTracking()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 96](symbols-1996.md#sym-1995142)

<a id="sym-1995142"></a>

## base::internal::LockImpl::Lock

Source/ThirdParty/WebRTC/5414/Include/base/synchronization/lock_impl.h, строка 82 · function

```
void base::internal::LockImpl::Lock()
```

AST · строки 82–97

```
93 Если (LIKELY(Try()))
94   Завершает вызов без значения
96 Вызывает LockInternalWithTracking()
```

<a id="sym-1995143"></a>

## base::internal::LockImpl::Try

Source/ThirdParty/WebRTC/5414/Include/base/synchronization/lock_impl.h, строка 100 · function

```
bool base::internal::LockImpl::Try()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BASE_SYNCHRONIZATION_LOCK_IMPL_H_
#if BUILDFLAG(IS_WIN)
```

AST · строки 100–103

```
101 Возвращает !!::TryAcquireSRWLockExclusive( reinterpret_cast<PSRWLOCK>(&native_handle_))
```

<a id="sym-1995144"></a>

## base::internal::LockImpl::Unlock

Source/ThirdParty/WebRTC/5414/Include/base/synchronization/lock_impl.h, строка 105 · function

```
void base::internal::LockImpl::Unlock()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BASE_SYNCHRONIZATION_LOCK_IMPL_H_
#if BUILDFLAG(IS_WIN)
```

AST · строки 105–107

```
106 Вызывает ::ReleaseSRWLockExclusive(reinterpret_cast<PSRWLOCK>(&native_handle_))
```

<a id="sym-1995145"></a>

## base::internal::dcheck_trylock_result

Source/ThirdParty/WebRTC/5414/Include/base/synchronization/lock_impl.h, строка 112 · prototype

```
BASE_EXPORT void base::internal::dcheck_trylock_result(int rv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995146"></a>

## base::internal::dcheck_unlock_result

Source/ThirdParty/WebRTC/5414/Include/base/synchronization/lock_impl.h, строка 113 · prototype

```
BASE_EXPORT void base::internal::dcheck_unlock_result(int rv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995147"></a>

## base::internal::LockImpl::Try

Source/ThirdParty/WebRTC/5414/Include/base/synchronization/lock_impl.h, строка 116 · function

```
bool base::internal::LockImpl::Try()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BASE_SYNCHRONIZATION_LOCK_IMPL_H_
#if BUILDFLAG(IS_WIN) → #elif BUILDFLAG(IS_POSIX) || BUILDFLAG(IS_FUCHSIA)
```

AST · строки 116–122

```
117 Объявляет — int rv = pthread_mutex_trylock(&native_handle_);
118 Ветка препроцессора — #if DCHECK_IS_ON()
119   Вызывает dcheck_trylock_result(rv)
121 Возвращает rv == 0
```

<a id="sym-1995148"></a>

## base::internal::LockImpl::Unlock

Source/ThirdParty/WebRTC/5414/Include/base/synchronization/lock_impl.h, строка 124 · function

```
void base::internal::LockImpl::Unlock()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BASE_SYNCHRONIZATION_LOCK_IMPL_H_
#if BUILDFLAG(IS_WIN) → #elif BUILDFLAG(IS_POSIX) || BUILDFLAG(IS_FUCHSIA)
```

AST · строки 124–129

```
125 Объявляет — [[maybe_unused]] int rv = pthread_mutex_unlock(&native_handle_);
126 Ветка препроцессора — #if DCHECK_IS_ON()
127   Вызывает dcheck_unlock_result(rv)
```

<a id="sym-1995149"></a>

## base::internal::BasicAutoLock::EXCLUSIVE_LOCK_FUNCTION

Source/ThirdParty/WebRTC/5414/Include/base/synchronization/lock_impl.h, строка 138 · function

```
LockType & lock base::internal::BasicAutoLock::EXCLUSIVE_LOCK_FUNCTION(lock)
```

AST · строки 138–141

```
139 Инициализирует — : lock_(lock)
140 Вызывает lock_.Acquire()
```

<a id="sym-1995150"></a>

## base::internal::BasicAutoLock::BasicAutoLock

Source/ThirdParty/WebRTC/5414/Include/base/synchronization/lock_impl.h, строка 143 · function

```
base::internal::BasicAutoLock::BasicAutoLock(LockType & lock,const AlreadyAcquired &)
```

Передаёт управление lock_.AssertAcquired без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 143–147

```
146 Вызывает lock_.AssertAcquired()
```

<a id="sym-1995151"></a>

## base::internal::BasicAutoLock::BasicAutoLock

Source/ThirdParty/WebRTC/5414/Include/base/synchronization/lock_impl.h, строка 149 · prototype

```
base::internal::BasicAutoLock::BasicAutoLock(const BasicAutoLock &)
```

Явное объявление · строки 149–149

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1995152"></a>

## base::internal::BasicAutoLock::operator =

Source/ThirdParty/WebRTC/5414/Include/base/synchronization/lock_impl.h, строка 150 · prototype

```
BasicAutoLock & base::internal::BasicAutoLock::operator =(const BasicAutoLock &)
```

Явное объявление · строки 150–150

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1995153"></a>

## base::internal::BasicAutoLock::UNLOCK_FUNCTION

Source/ThirdParty/WebRTC/5414/Include/base/synchronization/lock_impl.h, строка 152 · function

```
~BasicAutoLock () base::internal::BasicAutoLock::UNLOCK_FUNCTION()
```

AST · строки 152–155

```
153 Вызывает lock_.AssertAcquired()
154 Вызывает lock_.Release()
```

<a id="sym-1995154"></a>

## base::internal::BasicAutoTryLock::EXCLUSIVE_LOCK_FUNCTION

Source/ThirdParty/WebRTC/5414/Include/base/synchronization/lock_impl.h, строка 165 · function

```
LockType & lock base::internal::BasicAutoTryLock::EXCLUSIVE_LOCK_FUNCTION(lock)
```

AST · строки 165–166

```
166 Инициализирует — : lock_(lock), is_acquired_(lock_.Try())
166 Пустое тело функции.
```

<a id="sym-1995155"></a>

## base::internal::BasicAutoTryLock::BasicAutoTryLock

Source/ThirdParty/WebRTC/5414/Include/base/synchronization/lock_impl.h, строка 168 · prototype

```
base::internal::BasicAutoTryLock::BasicAutoTryLock(const BasicAutoTryLock &)
```

Явное объявление · строки 168–168

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1995156"></a>

## base::internal::BasicAutoTryLock::operator =

Source/ThirdParty/WebRTC/5414/Include/base/synchronization/lock_impl.h, строка 169 · prototype

```
BasicAutoTryLock & base::internal::BasicAutoTryLock::operator =(const BasicAutoTryLock &)
```

Явное объявление · строки 169–169

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1995157"></a>

## base::internal::BasicAutoTryLock::UNLOCK_FUNCTION

Source/ThirdParty/WebRTC/5414/Include/base/synchronization/lock_impl.h, строка 171 · function

```
~BasicAutoTryLock () base::internal::BasicAutoTryLock::UNLOCK_FUNCTION()
```

AST · строки 171–176

```
172 Если (is_acquired_)
173   Вызывает lock_.AssertAcquired()
174   Вызывает lock_.Release()
```

<a id="sym-1995158"></a>

## base::internal::BasicAutoTryLock::is_acquired

Source/ThirdParty/WebRTC/5414/Include/base/synchronization/lock_impl.h, строка 178 · function

```
bool base::internal::BasicAutoTryLock::is_acquired() const
```

AST · строки 178–178

```
178 Возвращает is_acquired_
```

<a id="sym-1995159"></a>

## base::internal::BasicAutoUnlock::BasicAutoUnlock

Source/ThirdParty/WebRTC/5414/Include/base/synchronization/lock_impl.h, строка 189 · function

```
base::internal::BasicAutoUnlock::BasicAutoUnlock(LockType & lock)
```

AST · строки 189–193

```
189 Инициализирует — : lock_(lock)
191 Вызывает lock_.AssertAcquired()
192 Вызывает lock_.Release()
```

<a id="sym-1995160"></a>

## base::internal::BasicAutoUnlock::BasicAutoUnlock

Source/ThirdParty/WebRTC/5414/Include/base/synchronization/lock_impl.h, строка 195 · prototype

```
base::internal::BasicAutoUnlock::BasicAutoUnlock(const BasicAutoUnlock &)
```

Явное объявление · строки 195–195

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1995161"></a>

## base::internal::BasicAutoUnlock::operator =

Source/ThirdParty/WebRTC/5414/Include/base/synchronization/lock_impl.h, строка 196 · prototype

```
BasicAutoUnlock & base::internal::BasicAutoUnlock::operator =(const BasicAutoUnlock &)
```

Явное объявление · строки 196–196

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1995162"></a>

## base::internal::BasicAutoUnlock::~BasicAutoUnlock

Source/ThirdParty/WebRTC/5414/Include/base/synchronization/lock_impl.h, строка 198 · function

```
base::internal::BasicAutoUnlock::~BasicAutoUnlock()
```

Передаёт управление lock_.Acquire без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 198–198

```
198 Вызывает lock_.Acquire()
```

<a id="sym-1995163"></a>

## base::internal::BasicAutoLockMaybe::EXCLUSIVE_LOCK_FUNCTION

Source/ThirdParty/WebRTC/5414/Include/base/synchronization/lock_impl.h, строка 208 · function

```
LockType * lock base::internal::BasicAutoLockMaybe::EXCLUSIVE_LOCK_FUNCTION(lock)
```

AST · строки 208–212

```
209 Инициализирует — : lock_(lock)
210 Если (lock_)
211   Вызывает lock_->Acquire()
```

<a id="sym-1995164"></a>

## base::internal::BasicAutoLockMaybe::BasicAutoLockMaybe

Source/ThirdParty/WebRTC/5414/Include/base/synchronization/lock_impl.h, строка 214 · prototype

```
base::internal::BasicAutoLockMaybe::BasicAutoLockMaybe(const BasicAutoLockMaybe &)
```

Явное объявление · строки 214–214

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1995165"></a>

## base::internal::BasicAutoLockMaybe::operator =

Source/ThirdParty/WebRTC/5414/Include/base/synchronization/lock_impl.h, строка 215 · prototype

```
BasicAutoLockMaybe & base::internal::BasicAutoLockMaybe::operator =(const BasicAutoLockMaybe &)
```

Явное объявление · строки 215–215

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1995166"></a>

## base::internal::BasicAutoLockMaybe::UNLOCK_FUNCTION

Source/ThirdParty/WebRTC/5414/Include/base/synchronization/lock_impl.h, строка 217 · function

```
~BasicAutoLockMaybe () base::internal::BasicAutoLockMaybe::UNLOCK_FUNCTION()
```

AST · строки 217–222

```
218 Если (lock_)
219   Вызывает lock_->AssertAcquired()
220   Вызывает lock_->Release()
```

<a id="sym-1995167"></a>

## base::internal::BasicReleasableAutoLock::EXCLUSIVE_LOCK_FUNCTION

Source/ThirdParty/WebRTC/5414/Include/base/synchronization/lock_impl.h, строка 233 · function

```
LockType * lock base::internal::BasicReleasableAutoLock::EXCLUSIVE_LOCK_FUNCTION(lock)
```

AST · строки 233–237

```
234 Инициализирует — : lock_(lock)
235 Вызывает DCHECK(lock_)
236 Вызывает lock_->Acquire()
```

<a id="sym-1995168"></a>

## base::internal::BasicReleasableAutoLock::BasicReleasableAutoLock

Source/ThirdParty/WebRTC/5414/Include/base/synchronization/lock_impl.h, строка 239 · prototype

```
base::internal::BasicReleasableAutoLock::BasicReleasableAutoLock(const BasicReleasableAutoLock &)
```

Явное объявление · строки 239–239

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1995169"></a>

## base::internal::BasicReleasableAutoLock::operator =

Source/ThirdParty/WebRTC/5414/Include/base/synchronization/lock_impl.h, строка 240 · prototype

```
BasicReleasableAutoLock & base::internal::BasicReleasableAutoLock::operator =(const BasicReleasableAutoLock &)
```

Явное объявление · строки 240–240

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1995170"></a>

## base::internal::BasicReleasableAutoLock::UNLOCK_FUNCTION

Source/ThirdParty/WebRTC/5414/Include/base/synchronization/lock_impl.h, строка 242 · function

```
~BasicReleasableAutoLock () base::internal::BasicReleasableAutoLock::UNLOCK_FUNCTION()
```

AST · строки 242–247

```
243 Если (lock_)
244   Вызывает lock_->AssertAcquired()
245   Вызывает lock_->Release()
```

<a id="sym-1995171"></a>

## base::internal::BasicReleasableAutoLock::Release

Source/ThirdParty/WebRTC/5414/Include/base/synchronization/lock_impl.h, строка 249 · function

```
void base::internal::BasicReleasableAutoLock::Release()
```

Границы Ctags · строки 249–254

```
250 Вызывает DCHECK(lock_)
251 Вызывает lock_->AssertAcquired()
252 Вызывает lock_->Release()
253 Записывает в lock_ значение nullptr
```

<a id="sym-1995172"></a>

## base::WaitableEvent::WaitableEvent

Source/ThirdParty/WebRTC/5414/Include/base/synchronization/waitable_event.h, строка 65 · prototype

```
base::WaitableEvent::WaitableEvent(ResetPolicy reset_policy=ResetPolicy::MANUAL,InitialState initial_state=InitialState::NOT_SIGNALED)
```

Комментарий исходника

```
Constructs a WaitableEvent with policy and initial state as detailed in
the above enums.
```

<a id="sym-1995173"></a>

## base::WaitableEvent::WaitableEvent

Source/ThirdParty/WebRTC/5414/Include/base/synchronization/waitable_event.h, строка 72 · prototype

```
base::WaitableEvent::WaitableEvent(win::ScopedHandle event_handle)
```

Комментарий исходника

```
Create a WaitableEvent from an Event HANDLE which has already been
created. This objects takes ownership of the HANDLE and will close it when
deleted.
```

<a id="sym-1995174"></a>

## base::WaitableEvent::WaitableEvent

Source/ThirdParty/WebRTC/5414/Include/base/synchronization/waitable_event.h, строка 75 · prototype

```
base::WaitableEvent::WaitableEvent(const WaitableEvent &)
```

Явное объявление · строки 75–75

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1995175"></a>

## base::WaitableEvent::operator =

Source/ThirdParty/WebRTC/5414/Include/base/synchronization/waitable_event.h, строка 76 · prototype

```
WaitableEvent & base::WaitableEvent::operator =(const WaitableEvent &)
```

Явное объявление · строки 76–76

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1995176"></a>

## base::WaitableEvent::~WaitableEvent

Source/ThirdParty/WebRTC/5414/Include/base/synchronization/waitable_event.h, строка 78 · prototype

```
base::WaitableEvent::~WaitableEvent()
```

Реализация для этой записи пока не установлена.

<a id="sym-1995177"></a>

## base::WaitableEvent::Reset

Source/ThirdParty/WebRTC/5414/Include/base/synchronization/waitable_event.h, строка 81 · prototype

```
void base::WaitableEvent::Reset()
```

Комментарий исходника

```
Put the event in the un-signaled state.
```

<a id="sym-1995178"></a>

## base::WaitableEvent::Signal

Source/ThirdParty/WebRTC/5414/Include/base/synchronization/waitable_event.h, строка 85 · prototype

```
void base::WaitableEvent::Signal()
```

Комментарий исходника

```
Put the event in the signaled state.  Causing any thread blocked on Wait
to be woken up.
```

<a id="sym-1995179"></a>

## base::WaitableEvent::IsSignaled

Source/ThirdParty/WebRTC/5414/Include/base/synchronization/waitable_event.h, строка 89 · prototype

```
bool base::WaitableEvent::IsSignaled()
```

Комментарий исходника

```
Returns true if the event is in the signaled state, else false.  If this
is not a manual reset event, then this test will cause a reset.
```

<a id="sym-1995180"></a>

## base::WaitableEvent::Wait

Source/ThirdParty/WebRTC/5414/Include/base/synchronization/waitable_event.h, строка 99 · prototype

```
void NOT_TAIL_CALLED base::WaitableEvent::Wait()
```

Комментарий исходника

```
Wait indefinitely for the event to be signaled. Wait's return "happens
after" |Signal| has completed. This means that it's safe for a
WaitableEvent to synchronise its own destruction, like this:

WaitableEvent *e = new WaitableEvent;
SendToOtherThread(e);
e->Wait();
delete e;
```

<a id="sym-1995181"></a>

## base::WaitableEvent::TimedWait

Source/ThirdParty/WebRTC/5414/Include/base/synchronization/waitable_event.h, строка 107 · prototype

```
bool NOT_TAIL_CALLED base::WaitableEvent::TimedWait(TimeDelta wait_delta)
```

Комментарий исходника

```
Wait up until wait_delta has passed for the event to be signaled
(real-time; ignores time overrides).  Returns true if the event was
signaled. Handles spurious wakeups and guarantees that |wait_delta| will
have elapsed if this returns false.

TimedWait can synchronise its own destruction like |Wait|.
```

<a id="sym-1995182"></a>

## base::WaitableEvent::handle

Source/ThirdParty/WebRTC/5414/Include/base/synchronization/waitable_event.h, строка 110 · function

```
HANDLE base::WaitableEvent::handle() const
```

Возвращает результат handle_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–110

```
110 Возвращает handle_.get()
```

<a id="sym-1995183"></a>

## base::WaitableEvent::declare_only_used_while_idle

Source/ThirdParty/WebRTC/5414/Include/base/synchronization/waitable_event.h, строка 119 · function

```
void base::WaitableEvent::declare_only_used_while_idle()
```

Выполняет присваивание waiting_is_blocking_ из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 119–119

```
119 Записывает в waiting_is_blocking_ значение false
```

<a id="sym-1995184"></a>

## base::WaitableEvent::WaitMany

Source/ThirdParty/WebRTC/5414/Include/base/synchronization/waitable_event.h, строка 133 · prototype

```
size_t NOT_TAIL_CALLED base::WaitableEvent::WaitMany(WaitableEvent ** waitables,size_t count)
```

Комментарий исходника

```
Wait, synchronously, on multiple events.
waitables: an array of WaitableEvent pointers
count: the number of elements in @waitables

returns: the index of a WaitableEvent which has been signaled.

You MUST NOT delete any of the WaitableEvent objects while this wait is
happening, however WaitMany's return "happens after" the |Signal| call
that caused it has completed, like |Wait|.

If more than one WaitableEvent is signaled to unblock WaitMany, the lowest
index among them is returned.
```

<a id="sym-1995185"></a>

## base::WaitableEvent::Waiter::Fire

Source/ThirdParty/WebRTC/5414/Include/base/synchronization/waitable_event.h, строка 156 · prototype

```
bool base::WaitableEvent::Waiter::Fire(WaitableEvent * signaling_event)
```

Явное объявление · строки 156–156

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1995186"></a>

## base::WaitableEvent::Waiter::Compare

Source/ThirdParty/WebRTC/5414/Include/base/synchronization/waitable_event.h, строка 162 · prototype

```
bool base::WaitableEvent::Waiter::Compare(void * tag)
```

Явное объявление · строки 162–162

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1995187"></a>

## base::WaitableEvent::Waiter::~Waiter

Source/ThirdParty/WebRTC/5414/Include/base/synchronization/waitable_event.h, строка 165 · prototype

```
base::WaitableEvent::Waiter::~Waiter()
```

Явное объявление · строки 165–165

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1995188"></a>

## base::WaitableEvent::SignalImpl

Source/ThirdParty/WebRTC/5414/Include/base/synchronization/waitable_event.h, строка 173 · prototype

```
void base::WaitableEvent::SignalImpl()
```

Комментарий исходника

```
The platform specific portions of Signal and TimedWait (which do the actual
signaling and waiting).
```

<a id="sym-1995189"></a>

## base::WaitableEvent::TimedWaitImpl

Source/ThirdParty/WebRTC/5414/Include/base/synchronization/waitable_event.h, строка 174 · prototype

```
bool base::WaitableEvent::TimedWaitImpl(TimeDelta wait_delta)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995190"></a>

## base::WaitableEvent::PeekPort

Source/ThirdParty/WebRTC/5414/Include/base/synchronization/waitable_event.h, строка 183 · prototype

```
bool base::WaitableEvent::PeekPort(mach_port_t port,bool dequeue)
```

Комментарий исходника

```
Peeks the message queue named by |port| and returns true if a message
is present and false if not. If |dequeue| is true, the messsage will be
drained from the queue. If |dequeue| is false, the queue will only be
peeked. |port| must be a receive right.
```

<a id="sym-1995191"></a>

## base::WaitableEvent::ReceiveRight::ReceiveRight

Source/ThirdParty/WebRTC/5414/Include/base/synchronization/waitable_event.h, строка 193 · prototype

```
base::WaitableEvent::ReceiveRight::ReceiveRight(mach_port_t name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995192"></a>

## base::WaitableEvent::ReceiveRight::ReceiveRight

Source/ThirdParty/WebRTC/5414/Include/base/synchronization/waitable_event.h, строка 195 · prototype

```
base::WaitableEvent::ReceiveRight::ReceiveRight(const ReceiveRight &)
```

Явное объявление · строки 195–195

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1995193"></a>

## base::WaitableEvent::ReceiveRight::operator =

Source/ThirdParty/WebRTC/5414/Include/base/synchronization/waitable_event.h, строка 196 · prototype

```
ReceiveRight & base::WaitableEvent::ReceiveRight::operator =(const ReceiveRight &)
```

Явное объявление · строки 196–196

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1995194"></a>

## base::WaitableEvent::ReceiveRight::Name

Source/ThirdParty/WebRTC/5414/Include/base/synchronization/waitable_event.h, строка 198 · function

```
mach_port_t base::WaitableEvent::ReceiveRight::Name() const
```

Возвращает результат right_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 198–198

```
198 Возвращает right_.get()
```

<a id="sym-1995195"></a>

## base::WaitableEvent::ReceiveRight::~ReceiveRight

Source/ThirdParty/WebRTC/5414/Include/base/synchronization/waitable_event.h, строка 202 · prototype

```
base::WaitableEvent::ReceiveRight::~ReceiveRight()
```

Реализация для этой записи пока не установлена.

<a id="sym-1995196"></a>

## base::WaitableEvent::WaitableEventKernel::WaitableEventKernel

Source/ThirdParty/WebRTC/5414/Include/base/synchronization/waitable_event.h, строка 231 · prototype

```
base::WaitableEvent::WaitableEventKernel::WaitableEventKernel(ResetPolicy reset_policy,InitialState initial_state)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995197"></a>

## base::WaitableEvent::WaitableEventKernel::Dequeue

Source/ThirdParty/WebRTC/5414/Include/base/synchronization/waitable_event.h, строка 233 · prototype

```
bool base::WaitableEvent::WaitableEventKernel::Dequeue(Waiter * waiter,void * tag)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995198"></a>

## base::WaitableEvent::WaitableEventKernel::~WaitableEventKernel

Source/ThirdParty/WebRTC/5414/Include/base/synchronization/waitable_event.h, строка 242 · prototype

```
base::WaitableEvent::WaitableEventKernel::~WaitableEventKernel()
```

Реализация для этой записи пока не установлена.

<a id="sym-1995199"></a>

## base::WaitableEvent::EnqueueMany

Source/ThirdParty/WebRTC/5414/Include/base/synchronization/waitable_event.h, строка 252 · prototype

```
size_t base::WaitableEvent::EnqueueMany(WaiterAndIndex * waitables,size_t count,Waiter * waiter)
```

Комментарий исходника

```
When dealing with arrays of WaitableEvent*, we want to sort by the address
of the WaitableEvent in order to have a globally consistent locking order.
In that case we keep them, in sorted order, in an array of pairs where the
second element is the index of the WaitableEvent in the original,
unsorted, array.
```

<a id="sym-1995200"></a>

## base::WaitableEvent::SignalAll

Source/ThirdParty/WebRTC/5414/Include/base/synchronization/waitable_event.h, строка 255 · prototype

```
bool base::WaitableEvent::SignalAll()
```

Реализация для этой записи пока не установлена.

<a id="sym-1995201"></a>

## base::WaitableEvent::SignalOne

Source/ThirdParty/WebRTC/5414/Include/base/synchronization/waitable_event.h, строка 256 · prototype

```
bool base::WaitableEvent::SignalOne()
```

Реализация для этой записи пока не установлена.

<a id="sym-1995202"></a>

## base::WaitableEvent::Enqueue

Source/ThirdParty/WebRTC/5414/Include/base/synchronization/waitable_event.h, строка 257 · prototype

```
void base::WaitableEvent::Enqueue(Waiter * waiter)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995203"></a>

## base::WaitableEventWatcher::WaitableEventWatcher

Source/ThirdParty/WebRTC/5414/Include/base/synchronization/waitable_event_watcher.h, строка 81 · prototype

```
base::WaitableEventWatcher::WaitableEventWatcher()
```

Реализация для этой записи пока не установлена.

<a id="sym-1995204"></a>

## base::WaitableEventWatcher::WaitableEventWatcher

Source/ThirdParty/WebRTC/5414/Include/base/synchronization/waitable_event_watcher.h, строка 83 · prototype

```
base::WaitableEventWatcher::WaitableEventWatcher(const WaitableEventWatcher &)
```

Явное объявление · строки 83–83

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1995205"></a>

## base::WaitableEventWatcher::operator =

Source/ThirdParty/WebRTC/5414/Include/base/synchronization/waitable_event_watcher.h, строка 84 · prototype

```
WaitableEventWatcher & base::WaitableEventWatcher::operator =(const WaitableEventWatcher &)
```

Явное объявление · строки 84–84

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1995206"></a>

## base::WaitableEventWatcher::~WaitableEventWatcher

Source/ThirdParty/WebRTC/5414/Include/base/synchronization/waitable_event_watcher.h, строка 89 · prototype

```
base::WaitableEventWatcher::~WaitableEventWatcher()
```

Реализация для этой записи пока не установлена.

<a id="sym-1995207"></a>

## base::WaitableEventWatcher::StartWatching

Source/ThirdParty/WebRTC/5414/Include/base/synchronization/waitable_event_watcher.h, строка 95 · prototype

```
bool base::WaitableEventWatcher::StartWatching(WaitableEvent * event,EventCallback callback,scoped_refptr<SequencedTaskRunner> task_runner)
```

Комментарий исходника

```
When |event| is signaled, |callback| is called on the sequence that called
StartWatching().
|task_runner| is used for asynchronous executions of calling |callback|.
```

<a id="sym-1995208"></a>

## base::WaitableEventWatcher::StopWatching

Source/ThirdParty/WebRTC/5414/Include/base/synchronization/waitable_event_watcher.h, строка 106 · prototype

```
void base::WaitableEventWatcher::StopWatching()
```

Комментарий исходника

```
Cancel the current watch. Must be called from the same sequence which
started the watch.

Does nothing if no event is being watched, nor if the watch has completed.
The callback will *not* be called for the current watch after this
function returns. Since the callback runs on the same sequence as this
function, it cannot be called during this function either.
```

<a id="sym-1995209"></a>

## base::WaitableEventWatcher::OnObjectSignaled

Source/ThirdParty/WebRTC/5414/Include/base/synchronization/waitable_event_watcher.h, строка 110 · prototype

```
void base::WaitableEventWatcher::OnObjectSignaled(HANDLE h)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995210"></a>

## base::ByteSwap

Source/ThirdParty/WebRTC/5414/Include/base/sys_byteorder.h, строка 35 · function

```
BASE_BYTESWAPS_CONSTEXPR uint16_t base::ByteSwap(uint16_t x)
```

AST · строки 35–41

```
36 Ветка препроцессора — #if defined(COMPILER_MSVC) && !defined(__clang__)
37   Возвращает _byteswap_ushort(x)
38   Ветка препроцессора — #else
39     Возвращает __builtin_bswap16(x)
```

<a id="sym-1995211"></a>

## base::ByteSwap

Source/ThirdParty/WebRTC/5414/Include/base/sys_byteorder.h, строка 43 · function

```
BASE_BYTESWAPS_CONSTEXPR uint32_t base::ByteSwap(uint32_t x)
```

AST · строки 43–49

```
44 Ветка препроцессора — #if defined(COMPILER_MSVC) && !defined(__clang__)
45   Возвращает _byteswap_ulong(x)
46   Ветка препроцессора — #else
47     Возвращает __builtin_bswap32(x)
```

<a id="sym-1995212"></a>

## base::ByteSwap

Source/ThirdParty/WebRTC/5414/Include/base/sys_byteorder.h, строка 51 · function

```
BASE_BYTESWAPS_CONSTEXPR uint64_t base::ByteSwap(uint64_t x)
```

AST · строки 51–64

```
59 Ветка препроцессора — #if defined(COMPILER_MSVC) && !defined(__clang__)
60   Возвращает _byteswap_uint64(x)
61   Ветка препроцессора — #else
62     Возвращает __builtin_bswap64(x)
```

<a id="sym-1995213"></a>

## base::ByteSwapUintPtrT

Source/ThirdParty/WebRTC/5414/Include/base/sys_byteorder.h, строка 66 · function

```
BASE_BYTESWAPS_CONSTEXPR uintptr_t base::ByteSwapUintPtrT(uintptr_t x)
```

AST · строки 66–77

```
72 Операция — static_assert(sizeof(uintptr_t) == 4 || sizeof(uintptr_t) == 8, "Unsupported uintptr_t size");
74 Если (sizeof(uintptr_t) == 4)
75   Возвращает ByteSwap(static_cast<uint32_t>(x))
76 Возвращает ByteSwap(static_cast<uint64_t>(x))
```

<a id="sym-1995214"></a>

## base::ByteSwapToLE16

Source/ThirdParty/WebRTC/5414/Include/base/sys_byteorder.h, строка 81 · function

```
BASE_BYTESWAPS_CONSTEXPR uint16_t base::ByteSwapToLE16(uint16_t x)
```

AST · строки 81–87

```
82 Ветка препроцессора — #if defined(ARCH_CPU_LITTLE_ENDIAN)
83   Возвращает x
84   Ветка препроцессора — #else
85     Возвращает ByteSwap(x)
```

<a id="sym-1995215"></a>

## base::ByteSwapToLE32

Source/ThirdParty/WebRTC/5414/Include/base/sys_byteorder.h, строка 88 · function

```
BASE_BYTESWAPS_CONSTEXPR uint32_t base::ByteSwapToLE32(uint32_t x)
```

AST · строки 88–94

```
89 Ветка препроцессора — #if defined(ARCH_CPU_LITTLE_ENDIAN)
90   Возвращает x
91   Ветка препроцессора — #else
92     Возвращает ByteSwap(x)
```

<a id="sym-1995216"></a>

## base::ByteSwapToLE64

Source/ThirdParty/WebRTC/5414/Include/base/sys_byteorder.h, строка 95 · function

```
BASE_BYTESWAPS_CONSTEXPR uint64_t base::ByteSwapToLE64(uint64_t x)
```

AST · строки 95–101

```
96 Ветка препроцессора — #if defined(ARCH_CPU_LITTLE_ENDIAN)
97   Возвращает x
98   Ветка препроцессора — #else
99     Возвращает ByteSwap(x)
```

<a id="sym-1995217"></a>

## base::NetToHost16

Source/ThirdParty/WebRTC/5414/Include/base/sys_byteorder.h, строка 105 · function

```
BASE_BYTESWAPS_CONSTEXPR uint16_t base::NetToHost16(uint16_t x)
```

AST · строки 105–111

```
106 Ветка препроцессора — #if defined(ARCH_CPU_LITTLE_ENDIAN)
107   Возвращает ByteSwap(x)
108   Ветка препроцессора — #else
109     Возвращает x
```

<a id="sym-1995218"></a>

## base::NetToHost32

Source/ThirdParty/WebRTC/5414/Include/base/sys_byteorder.h, строка 112 · function

```
BASE_BYTESWAPS_CONSTEXPR uint32_t base::NetToHost32(uint32_t x)
```

AST · строки 112–118

```
113 Ветка препроцессора — #if defined(ARCH_CPU_LITTLE_ENDIAN)
114   Возвращает ByteSwap(x)
115   Ветка препроцессора — #else
116     Возвращает x
```

<a id="sym-1995219"></a>

## base::NetToHost64

Source/ThirdParty/WebRTC/5414/Include/base/sys_byteorder.h, строка 119 · function

```
BASE_BYTESWAPS_CONSTEXPR uint64_t base::NetToHost64(uint64_t x)
```

AST · строки 119–125

```
120 Ветка препроцессора — #if defined(ARCH_CPU_LITTLE_ENDIAN)
121   Возвращает ByteSwap(x)
122   Ветка препроцессора — #else
123     Возвращает x
```

<a id="sym-1995220"></a>

## base::HostToNet16

Source/ThirdParty/WebRTC/5414/Include/base/sys_byteorder.h, строка 129 · function

```
BASE_BYTESWAPS_CONSTEXPR uint16_t base::HostToNet16(uint16_t x)
```

AST · строки 129–135

```
130 Ветка препроцессора — #if defined(ARCH_CPU_LITTLE_ENDIAN)
131   Возвращает ByteSwap(x)
132   Ветка препроцессора — #else
133     Возвращает x
```

<a id="sym-1995221"></a>

## base::HostToNet32

Source/ThirdParty/WebRTC/5414/Include/base/sys_byteorder.h, строка 136 · function

```
BASE_BYTESWAPS_CONSTEXPR uint32_t base::HostToNet32(uint32_t x)
```

AST · строки 136–142

```
137 Ветка препроцессора — #if defined(ARCH_CPU_LITTLE_ENDIAN)
138   Возвращает ByteSwap(x)
139   Ветка препроцессора — #else
140     Возвращает x
```

<a id="sym-1995222"></a>

## base::HostToNet64

Source/ThirdParty/WebRTC/5414/Include/base/sys_byteorder.h, строка 143 · function

```
BASE_BYTESWAPS_CONSTEXPR uint64_t base::HostToNet64(uint64_t x)
```

AST · строки 143–149

```
144 Ветка препроцессора — #if defined(ARCH_CPU_LITTLE_ENDIAN)
145   Возвращает ByteSwap(x)
146   Ветка препроцессора — #else
147     Возвращает x
```

<a id="sym-1995223"></a>

## logging::SetEventSource

Source/ThirdParty/WebRTC/5414/Include/base/syslog_logging.h, строка 28 · prototype

```
void BASE_EXPORT logging::SetEventSource(const std::string & name,uint16_t category,uint32_t event_id)
```

Комментарий исходника

```
Sets the name, category and event id of the event source for logging to the
Windows Event Log. Call this function once before using the SYSLOG macro or
otherwise it will behave as a regular LOG macro.
```

<a id="sym-1995224"></a>

## logging::ResetEventSourceForTesting

Source/ThirdParty/WebRTC/5414/Include/base/syslog_logging.h, строка 34 · prototype

```
void BASE_EXPORT logging::ResetEventSourceForTesting()
```

Комментарий исходника

```
The event source may get set more than once in tests.  This function allows
a test to reset the source when needed.
```

<a id="sym-1995225"></a>

## logging::EventLogMessage::EventLogMessage

Source/ThirdParty/WebRTC/5414/Include/base/syslog_logging.h, строка 41 · prototype

```
logging::EventLogMessage::EventLogMessage(const char * file,int line,LogSeverity severity)
```

Вхождение вызова · строки 41–41

```
41 В теле другой функции вызывается EventLogMessage(const char* file, int line, LogSeverity severity). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1995226"></a>

## logging::EventLogMessage::EventLogMessage

Source/ThirdParty/WebRTC/5414/Include/base/syslog_logging.h, строка 42 · prototype

```
logging::EventLogMessage::EventLogMessage(const EventLogMessage &)
```

Явное объявление · строки 42–42

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1995227"></a>

## logging::EventLogMessage::operator =

Source/ThirdParty/WebRTC/5414/Include/base/syslog_logging.h, строка 43 · prototype

```
EventLogMessage & logging::EventLogMessage::operator =(const EventLogMessage &)
```

Явное объявление · строки 43–43

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1995228"></a>

## logging::EventLogMessage::~EventLogMessage

Source/ThirdParty/WebRTC/5414/Include/base/syslog_logging.h, строка 44 · prototype

```
logging::EventLogMessage::~EventLogMessage()
```

Реализация для этой записи пока не установлена.

<a id="sym-1995229"></a>

## logging::EventLogMessage::stream

Source/ThirdParty/WebRTC/5414/Include/base/syslog_logging.h, строка 46 · function

```
std::ostream & logging::EventLogMessage::stream()
```

Возвращает результат log_message_.stream без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 46–46

```
46 Возвращает log_message_.stream()
```

<a id="sym-1995230"></a>

## logging::SetSyslogLoggingForTesting

Source/ThirdParty/WebRTC/5414/Include/base/syslog_logging.h, строка 52 · prototype

```
void BASE_EXPORT logging::SetSyslogLoggingForTesting(bool logging_enabled)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995231"></a>

## base::BASE_DECLARE_FEATURE

Source/ThirdParty/WebRTC/5414/Include/base/system/sys_info.h, строка 30 · prototype

```
BASE_EXPORT base::BASE_DECLARE_FEATURE(kNumberOfCoresWithCpuSecurityMitigation)
```

[Одноимённые определения макроса](macros.md#macro-42)

Комментарий исходника

```
When enabled, NumberOfProcessors() returns the number of physical processors
instead of the number of logical processors if CPU security mitigations are
enabled for the current process.
```

<a id="sym-1995232"></a>

## base::debug::FORWARD_DECLARE_TEST

Source/ThirdParty/WebRTC/5414/Include/base/system/sys_info.h, строка 34 · prototype

```
base::debug::FORWARD_DECLARE_TEST(SystemMetricsTest,ParseMeminfo)
```

[Одноимённые определения макроса](macros.md#macro-558)

<a id="sym-1995233"></a>

## base::SysInfo::NumberOfProcessors

Source/ThirdParty/WebRTC/5414/Include/base/system/sys_info.h, строка 47 · prototype

```
int base::SysInfo::NumberOfProcessors()
```

Комментарий исходника

```
Returns the number of processors/cores available for the current
application. This is typically the number of logical cores installed on the
system, but could instead be the number of physical cores when
SetIsCpuSecurityMitigationsEnabled() has been invoked to indicate that CPU
security mitigations are enabled on Mac.
```

<a id="sym-1995234"></a>

## base::SysInfo::AmountOfPhysicalMemory

Source/ThirdParty/WebRTC/5414/Include/base/system/sys_info.h, строка 52 · prototype

```
uint64_t base::SysInfo::AmountOfPhysicalMemory()
```

Комментарий исходника

```
Return the number of bytes of physical memory on the current machine.
If low-end device mode is manually enabled via command line flag, this
will return the lesser of the actual physical memory, or 512MB.
```

<a id="sym-1995235"></a>

## base::SysInfo::AmountOfAvailablePhysicalMemory

Source/ThirdParty/WebRTC/5414/Include/base/system/sys_info.h, строка 59 · prototype

```
uint64_t base::SysInfo::AmountOfAvailablePhysicalMemory()
```

Комментарий исходника

```
Return the number of bytes of current available physical memory on the
machine.
(The amount of memory that can be allocated without any significant
impact on the system. It can lead to freeing inactive file-backed
and/or speculative file-backed memory).
```

<a id="sym-1995236"></a>

## base::SysInfo::AmountOfVirtualMemory

Source/ThirdParty/WebRTC/5414/Include/base/system/sys_info.h, строка 64 · prototype

```
uint64_t base::SysInfo::AmountOfVirtualMemory()
```

Комментарий исходника

```
Return the number of bytes of virtual memory of this process. A return
value of zero means that there is no limit on the available virtual
memory.
```

<a id="sym-1995237"></a>

## base::SysInfo::AmountOfPhysicalMemoryMB

Source/ThirdParty/WebRTC/5414/Include/base/system/sys_info.h, строка 67 · function

```
int base::SysInfo::AmountOfPhysicalMemoryMB()
```

AST · строки 67–69

```
68 Возвращает static_cast<int>(AmountOfPhysicalMemory() / 1024 / 1024)
```

<a id="sym-1995238"></a>

## base::SysInfo::AmountOfVirtualMemoryMB

Source/ThirdParty/WebRTC/5414/Include/base/system/sys_info.h, строка 73 · function

```
int base::SysInfo::AmountOfVirtualMemoryMB()
```

AST · строки 73–75

```
74 Возвращает static_cast<int>(AmountOfVirtualMemory() / 1024 / 1024)
```

<a id="sym-1995239"></a>

## base::SysInfo::AmountOfFreeDiskSpace

Source/ThirdParty/WebRTC/5414/Include/base/system/sys_info.h, строка 79 · prototype

```
int64_t base::SysInfo::AmountOfFreeDiskSpace(const FilePath & path)
```

Комментарий исходника

```
Return the available disk space in bytes on the volume containing |path|,
or -1 on failure.
```

<a id="sym-1995240"></a>

## base::SysInfo::AmountOfTotalDiskSpace

Source/ThirdParty/WebRTC/5414/Include/base/system/sys_info.h, строка 83 · prototype

```
int64_t base::SysInfo::AmountOfTotalDiskSpace(const FilePath & path)
```

Комментарий исходника

```
Return the total disk space in bytes on the volume containing |path|, or -1
on failure.
```

<a id="sym-1995241"></a>

## base::SysInfo::SetAmountOfTotalDiskSpace

Source/ThirdParty/WebRTC/5414/Include/base/system/sys_info.h, строка 88 · prototype

```
void base::SysInfo::SetAmountOfTotalDiskSpace(const FilePath & path,int64_t bytes)
```

Комментарий исходника

```
Sets the total amount of disk space to report under the specified |path|.
If |bytes| is -ve then any existing entry for |path| is removed.
```

<a id="sym-1995242"></a>

## base::SysInfo::Uptime

Source/ThirdParty/WebRTC/5414/Include/base/system/sys_info.h, строка 92 · prototype

```
TimeDelta base::SysInfo::Uptime()
```

Комментарий исходника

```
Returns system uptime.
```

<a id="sym-1995243"></a>

## base::SysInfo::HardwareModelName

Source/ThirdParty/WebRTC/5414/Include/base/system/sys_info.h, строка 99 · prototype

```
std::string base::SysInfo::HardwareModelName()
```

Комментарий исходника

```
Returns a descriptive string for the current machine model or an empty
string if the machine model is unknown or an error occurred.
e.g. "MacPro1,1" on Mac, "iPhone9,3" on iOS or "Nexus 5" on Android. Only
implemented on OS X, iOS, Android, Chrome OS and Windows. This returns an
empty string on other platforms.
```

<a id="sym-1995244"></a>

## base::SysInfo::GetHardwareInfo

Source/ThirdParty/WebRTC/5414/Include/base/system/sys_info.h, строка 109 · prototype

```
void base::SysInfo::GetHardwareInfo(base::OnceCallback<void (HardwareInfo)> callback)
```

Комментарий исходника

```
Returns via |callback| a struct containing descriptive UTF-8 strings for
the current machine manufacturer and model, or empty strings if the
information is unknown or an error occurred. Implemented on Windows, OS X,
iOS, Linux, Chrome OS and Android.
```

<a id="sym-1995245"></a>

## base::SysInfo::OperatingSystemName

Source/ThirdParty/WebRTC/5414/Include/base/system/sys_info.h, строка 112 · prototype

```
std::string base::SysInfo::OperatingSystemName()
```

Комментарий исходника

```
Returns the name of the host operating system.
```

<a id="sym-1995246"></a>

## base::SysInfo::OperatingSystemVersion

Source/ThirdParty/WebRTC/5414/Include/base/system/sys_info.h, строка 115 · prototype

```
std::string base::SysInfo::OperatingSystemVersion()
```

Комментарий исходника

```
Returns the version of the host operating system.
```

<a id="sym-1995247"></a>

## base::SysInfo::OperatingSystemVersionNumbers

Source/ThirdParty/WebRTC/5414/Include/base/system/sys_info.h, строка 123 · prototype

```
void base::SysInfo::OperatingSystemVersionNumbers(int32_t * major_version,int32_t * minor_version,int32_t * bugfix_version)
```

Комментарий исходника

```
Retrieves detailed numeric values for the OS version.
DON'T USE THIS ON THE MAC OR WINDOWS to determine the current OS release
for OS version-specific feature checks and workarounds. If you must use
an OS version check instead of a feature check, use the base::mac::IsOS*
family from base/mac/mac_util.h, or base::win::GetVersion from
base/win/windows_version.h.
```

<a id="sym-1995248"></a>

## base::SysInfo::OperatingSystemArchitecture

Source/ThirdParty/WebRTC/5414/Include/base/system/sys_info.h, строка 131 · prototype

```
std::string base::SysInfo::OperatingSystemArchitecture()
```

Комментарий исходника

```
Returns the architecture of the running operating system.
Exact return value may differ across platforms.
e.g. a 32-bit x86 kernel on a 64-bit capable CPU will return "x86",
whereas a x86-64 kernel on the same CPU will return "x86_64"
```

<a id="sym-1995249"></a>

## base::SysInfo::ProcessCPUArchitecture

Source/ThirdParty/WebRTC/5414/Include/base/system/sys_info.h, строка 138 · prototype

```
std::string base::SysInfo::ProcessCPUArchitecture()
```

Комментарий исходника

```
Returns the architecture of the running process, which might be different
than the architecture returned by OperatingSystemArchitecture() (e.g.
macOS Rosetta, a 32-bit binary on a 64-bit OS, etc).
Will return one of: "x86", "x86_64", "ARM", "ARM_64", or an empty string if
none of the above.
```

<a id="sym-1995250"></a>

## base::SysInfo::CPUModelName

Source/ThirdParty/WebRTC/5414/Include/base/system/sys_info.h, строка 144 · prototype

```
std::string base::SysInfo::CPUModelName()
```

Комментарий исходника

```
Avoid using this. Use base/cpu.h to get information about the CPU instead.
http://crbug.com/148884
Returns the CPU model name of the system. If it can not be figured out,
an empty string is returned.
```

<a id="sym-1995251"></a>

## base::SysInfo::VMAllocationGranularity

Source/ThirdParty/WebRTC/5414/Include/base/system/sys_info.h, строка 148 · prototype

```
size_t base::SysInfo::VMAllocationGranularity()
```

Комментарий исходника

```
Return the smallest amount of memory (in bytes) which the VM system will
allocate.
```

<a id="sym-1995252"></a>

## base::SysInfo::GetLsbReleaseValue

Source/ThirdParty/WebRTC/5414/Include/base/system/sys_info.h, строка 152 · prototype

```
bool base::SysInfo::GetLsbReleaseValue(const std::string & key,std::string * value)
```

Комментарий исходника

```
Set |value| and return true if LsbRelease contains information about |key|.
```

<a id="sym-1995253"></a>

## base::SysInfo::GetLsbReleaseBoard

Source/ThirdParty/WebRTC/5414/Include/base/system/sys_info.h, строка 168 · prototype

```
std::string base::SysInfo::GetLsbReleaseBoard()
```

Комментарий исходника

```
Convenience function for GetLsbReleaseValue("CHROMEOS_RELEASE_BOARD",...).
Returns "unknown" if CHROMEOS_RELEASE_BOARD is not set. Otherwise, returns
the full name of the board. Note that the returned value often differs
between developers' systems and devices that use official builds. E.g. for
a developer-built image, the function could return 'glimmer', while in an
official build, it may be something like 'glimmer-signed-mp-v4keys'.

NOTE: Strings returned by this function should be treated as opaque values
within Chrome (e.g. for reporting metrics elsewhere). If you need to make
Chrome behave differently for different Chrome OS devices, either directly
check for the hardware feature that you care about (preferred) or add a
command-line flag to Chrome and pass it from session_manager (based on
whether a USE flag is set or not). See https://goo.gl/BbBkzg for more
details.
```

<a id="sym-1995254"></a>

## base::SysInfo::GetLsbReleaseTime

Source/ThirdParty/WebRTC/5414/Include/base/system/sys_info.h, строка 172 · prototype

```
Time base::SysInfo::GetLsbReleaseTime()
```

Комментарий исходника

```
Returns the creation time of /etc/lsb-release. (Used to get the date and
time of the Chrome OS build).
```

<a id="sym-1995255"></a>

## base::SysInfo::IsRunningOnChromeOS

Source/ThirdParty/WebRTC/5414/Include/base/system/sys_info.h, строка 175 · prototype

```
bool base::SysInfo::IsRunningOnChromeOS()
```

Комментарий исходника

```
Returns true when actually running in a Chrome OS environment.
```

<a id="sym-1995256"></a>

## base::SysInfo::SetChromeOSVersionInfoForTest

Source/ThirdParty/WebRTC/5414/Include/base/system/sys_info.h, строка 180 · prototype

```
void base::SysInfo::SetChromeOSVersionInfoForTest(const std::string & lsb_release,const Time & lsb_release_time)
```

Комментарий исходника

```
Overrides |lsb_release| and |lsb_release_time|. Overrides cannot be nested.
Call ResetChromeOSVersionInfoForTest() to restore the previous values.
Prefer base::test::ScopedChromeOSVersionInfo to calling this function.
```

<a id="sym-1995257"></a>

## base::SysInfo::ResetChromeOSVersionInfoForTest

Source/ThirdParty/WebRTC/5414/Include/base/system/sys_info.h, строка 184 · prototype

```
void base::SysInfo::ResetChromeOSVersionInfoForTest()
```

Комментарий исходника

```
Undoes the function above.
```

<a id="sym-1995258"></a>

## base::SysInfo::KernelVersion

Source/ThirdParty/WebRTC/5414/Include/base/system/sys_info.h, строка 187 · prototype

```
std::string base::SysInfo::KernelVersion()
```

Комментарий исходника

```
Returns the kernel version of the host operating system.
```

<a id="sym-1995259"></a>

## base::SysInfo::CrashIfChromeOSNonTestImage

Source/ThirdParty/WebRTC/5414/Include/base/system/sys_info.h, строка 191 · prototype

```
void base::SysInfo::CrashIfChromeOSNonTestImage()
```

Комментарий исходника

```
Crashes if running on Chrome OS non-test image. Use only for really
sensitive and risky use cases.
```

<a id="sym-1995260"></a>

## base::SysInfo::GetAndroidBuildCodename

Source/ThirdParty/WebRTC/5414/Include/base/system/sys_info.h, строка 196 · prototype

```
std::string base::SysInfo::GetAndroidBuildCodename()
```

Комментарий исходника

```
Returns the Android build's codename.
```

<a id="sym-1995261"></a>

## base::SysInfo::GetAndroidBuildID

Source/ThirdParty/WebRTC/5414/Include/base/system/sys_info.h, строка 199 · prototype

```
std::string base::SysInfo::GetAndroidBuildID()
```

Комментарий исходника

```
Returns the Android build ID.
```

<a id="sym-1995262"></a>

## base::SysInfo::GetAndroidHardwareEGL

Source/ThirdParty/WebRTC/5414/Include/base/system/sys_info.h, строка 202 · prototype

```
std::string base::SysInfo::GetAndroidHardwareEGL()
```

Комментарий исходника

```
Returns the Android hardware EGL system property.
```

<a id="sym-1995263"></a>

## base::SysInfo::DalvikHeapSizeMB

Source/ThirdParty/WebRTC/5414/Include/base/system/sys_info.h, строка 204 · prototype

```
int base::SysInfo::DalvikHeapSizeMB()
```

Реализация для этой записи пока не установлена.

<a id="sym-1995264"></a>

## base::SysInfo::DalvikHeapGrowthLimitMB

Source/ThirdParty/WebRTC/5414/Include/base/system/sys_info.h, строка 205 · prototype

```
int base::SysInfo::DalvikHeapGrowthLimitMB()
```

Реализация для этой записи пока не установлена.

<a id="sym-1995265"></a>

## base::SysInfo::GetIOSBuildNumber

Source/ThirdParty/WebRTC/5414/Include/base/system/sys_info.h, строка 214 · prototype

```
std::string base::SysInfo::GetIOSBuildNumber()
```

Комментарий исходника

```
Returns the iOS build number string which is normally an alphanumeric
string like 12E456. This build number can differentiate between different
versions of iOS that may have the same major/minor/bugfix version numbers.
For example, iOS beta releases have the same version number but different
build number strings.
```

<a id="sym-1995266"></a>

## base::SysInfo::IsLowEndDevice

Source/ThirdParty/WebRTC/5414/Include/base/system/sys_info.h, строка 227 · prototype

```
bool base::SysInfo::IsLowEndDevice()
```

Комментарий исходника

```
Returns true for low-end devices that may require extreme tradeoffs,
including user-visible changes, for acceptable performance.
For general memory optimizations, consider |AmountOfPhysicalMemoryMB|.

On Android this returns:
true when memory <= 1GB on Android O and later.
true when memory <= 512MB on Android N and earlier.
This is not the same as "low-memory" and will be false on a large number of
<=1GB pre-O Android devices. See: |detectLowEndDevice| in SysUtils.java.
On Desktop this returns true when memory <= 2GB.
```

<a id="sym-1995267"></a>

## base::SysInfo::SetIsCpuSecurityMitigationsEnabled

Source/ThirdParty/WebRTC/5414/Include/base/system/sys_info.h, строка 233 · prototype

```
void base::SysInfo::SetIsCpuSecurityMitigationsEnabled(bool is_enabled)
```

Комментарий исходника

```
Sets whether CPU security mitigations are enabled for the current process.
This is used to control the behavior of NumberOfProcessors(), see comment
on that method.
```

<a id="sym-1995268"></a>

## base::SysInfo::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/system/sys_info.h, строка 237 · prototype

```
base::SysInfo::FRIEND_TEST_ALL_PREFIXES(SysInfoTest,AmountOfAvailablePhysicalMemory)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-1995269"></a>

## base::SysInfo::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/system/sys_info.h, строка 238 · prototype

```
base::SysInfo::FRIEND_TEST_ALL_PREFIXES(debug::SystemMetricsTest,ParseMeminfo)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-1995270"></a>

## base::SysInfo::AmountOfPhysicalMemoryImpl

Source/ThirdParty/WebRTC/5414/Include/base/system/sys_info.h, строка 240 · prototype

```
uint64_t base::SysInfo::AmountOfPhysicalMemoryImpl()
```

Реализация для этой записи пока не установлена.

<a id="sym-1995271"></a>

## base::SysInfo::AmountOfAvailablePhysicalMemoryImpl

Source/ThirdParty/WebRTC/5414/Include/base/system/sys_info.h, строка 241 · prototype

```
uint64_t base::SysInfo::AmountOfAvailablePhysicalMemoryImpl()
```

Реализация для этой записи пока не установлена.

<a id="sym-1995272"></a>

## base::SysInfo::IsLowEndDeviceImpl

Source/ThirdParty/WebRTC/5414/Include/base/system/sys_info.h, строка 242 · prototype

```
bool base::SysInfo::IsLowEndDeviceImpl()
```

Реализация для этой записи пока не установлена.

<a id="sym-1995273"></a>

## base::SysInfo::GetHardwareInfoSync

Source/ThirdParty/WebRTC/5414/Include/base/system/sys_info.h, строка 243 · prototype

```
HardwareInfo base::SysInfo::GetHardwareInfoSync()
```

Реализация для этой записи пока не установлена.

<a id="sym-1995274"></a>

## base::SysInfo::AmountOfAvailablePhysicalMemory

Source/ThirdParty/WebRTC/5414/Include/base/system/sys_info.h, строка 247 · prototype

```
uint64_t base::SysInfo::AmountOfAvailablePhysicalMemory(const SystemMemoryInfoKB & meminfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995275"></a>

## base::internal::LazySysInfoValue::LazySysInfoValue

Source/ThirdParty/WebRTC/5414/Include/base/system/sys_info_internal.h, строка 18 · function

```
base::internal::LazySysInfoValue::LazySysInfoValue()
```

AST · строки 18–18

```
18 Инициализирует — : value_(F())
18 Пустое тело функции.
```

<a id="sym-1995276"></a>

## base::internal::LazySysInfoValue::LazySysInfoValue

Source/ThirdParty/WebRTC/5414/Include/base/system/sys_info_internal.h, строка 20 · prototype

```
base::internal::LazySysInfoValue::LazySysInfoValue(const LazySysInfoValue &)
```

Явное объявление · строки 20–20

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1995277"></a>

## base::internal::LazySysInfoValue::operator =

Source/ThirdParty/WebRTC/5414/Include/base/system/sys_info_internal.h, строка 21 · prototype

```
LazySysInfoValue & base::internal::LazySysInfoValue::operator =(const LazySysInfoValue &)
```

Явное объявление · строки 21–21

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1995278"></a>

## base::internal::LazySysInfoValue::~LazySysInfoValue

Source/ThirdParty/WebRTC/5414/Include/base/system/sys_info_internal.h, строка 23 · prototype

```
base::internal::LazySysInfoValue::~LazySysInfoValue()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1995279"></a>

## base::internal::LazySysInfoValue::value

Source/ThirdParty/WebRTC/5414/Include/base/system/sys_info_internal.h, строка 25 · function

```
T base::internal::LazySysInfoValue::value()
```

AST · строки 25–25

```
25 Возвращает value_
```

<a id="sym-1995280"></a>

## base::internal::NumberOfPhysicalProcessors

Source/ThirdParty/WebRTC/5414/Include/base/system/sys_info_internal.h, строка 32 · prototype

```
BASE_EXPORT absl::optional<int> base::internal::NumberOfPhysicalProcessors()
```

Комментарий исходника

```
Exposed for testing.
```

<a id="sym-1995281"></a>

## base::internal::NumberOfProcessors

Source/ThirdParty/WebRTC/5414/Include/base/system/sys_info_internal.h, строка 34 · prototype

```
BASE_EXPORT int base::internal::NumberOfProcessors()
```

Реализация для этой записи пока не установлена.

<a id="sym-1995282"></a>

## base::SystemMonitor::SystemMonitor

Source/ThirdParty/WebRTC/5414/Include/base/system/system_monitor.h, строка 28 · prototype

```
base::SystemMonitor::SystemMonitor()
```

Комментарий исходника

```
Create SystemMonitor. Only one SystemMonitor instance per application
is allowed.
```

<a id="sym-1995283"></a>

## base::SystemMonitor::SystemMonitor

Source/ThirdParty/WebRTC/5414/Include/base/system/system_monitor.h, строка 30 · prototype

```
base::SystemMonitor::SystemMonitor(const SystemMonitor &)
```

Явное объявление · строки 30–30

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1995284"></a>

## base::SystemMonitor::operator =

Source/ThirdParty/WebRTC/5414/Include/base/system/system_monitor.h, строка 31 · prototype

```
SystemMonitor & base::SystemMonitor::operator =(const SystemMonitor &)
```

Явное объявление · строки 31–31

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1995285"></a>

## base::SystemMonitor::~SystemMonitor

Source/ThirdParty/WebRTC/5414/Include/base/system/system_monitor.h, строка 33 · prototype

```
base::SystemMonitor::~SystemMonitor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1995286"></a>

## base::SystemMonitor::Get

Source/ThirdParty/WebRTC/5414/Include/base/system/system_monitor.h, строка 36 · prototype

```
SystemMonitor * base::SystemMonitor::Get()
```

Комментарий исходника

```
Get the application-wide SystemMonitor (if not present, returns NULL).
```

<a id="sym-1995287"></a>

## base::SystemMonitor::DevicesChangedObserver::OnDevicesChanged

Source/ThirdParty/WebRTC/5414/Include/base/system/system_monitor.h, строка 42 · function

```
void base::SystemMonitor::DevicesChangedObserver::OnDevicesChanged(DeviceType device_type)
```

AST · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-1995288"></a>

## base::SystemMonitor::DevicesChangedObserver::~DevicesChangedObserver

Source/ThirdParty/WebRTC/5414/Include/base/system/system_monitor.h, строка 45 · prototype

```
base::SystemMonitor::DevicesChangedObserver::~DevicesChangedObserver()
```

Явное объявление · строки 45–45

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1995289"></a>

## base::SystemMonitor::AddDevicesChangedObserver

Source/ThirdParty/WebRTC/5414/Include/base/system/system_monitor.h, строка 51 · prototype

```
void base::SystemMonitor::AddDevicesChangedObserver(DevicesChangedObserver * obs)
```

Комментарий исходника

```
Add a new observer.
Can be called from any thread.
Must not be called from within a notification callback.
```

<a id="sym-1995290"></a>

## base::SystemMonitor::RemoveDevicesChangedObserver

Source/ThirdParty/WebRTC/5414/Include/base/system/system_monitor.h, строка 56 · prototype

```
void base::SystemMonitor::RemoveDevicesChangedObserver(DevicesChangedObserver * obs)
```

Комментарий исходника

```
Remove an existing observer.
Can be called from any thread.
Must not be called from within a notification callback.
```

<a id="sym-1995291"></a>

## base::SystemMonitor::ProcessDevicesChanged

Source/ThirdParty/WebRTC/5414/Include/base/system/system_monitor.h, строка 63 · prototype

```
void base::SystemMonitor::ProcessDevicesChanged(DeviceType device_type)
```

Комментарий исходника

```
Cross-platform handling of a device change event.
```

<a id="sym-1995292"></a>

## base::SystemMonitor::NotifyDevicesChanged

Source/ThirdParty/WebRTC/5414/Include/base/system/system_monitor.h, строка 67 · prototype

```
void base::SystemMonitor::NotifyDevicesChanged(DeviceType device_type)
```

Комментарий исходника

```
Functions to trigger notifications.
```

<a id="sym-1995293"></a>

## base::BindPostTask

Source/ThirdParty/WebRTC/5414/Include/base/task/bind_post_task.h, строка 66 · function

```
OnceCallback<void (Args...)> base::BindPostTask(scoped_refptr<TaskRunner> task_runner,OnceCallback<ReturnType (Args...)> callback,const Location & location=FROM_HERE)
```

AST · строки 66–81

```
70 Операция — static_assert(std::is_same<ReturnType, void>::value, "OnceCallback must have void return type in order to produce a " "closure for PostTask(). Use base::IgnoreResult() to drop the " "return value if desired.");
75 Операция — using Helper = internal::BindPostTaskTrampoline<OnceCallback<void(Args...)>>;
77 Возвращает base::BindOnce( &Helper::template Run<Args...>, std::make_unique<Helper>(std::move(task_runner), location, std::move(callback)))
```

<a id="sym-1995294"></a>

## base::BindPostTask

Source/ThirdParty/WebRTC/5414/Include/base/task/bind_post_task.h, строка 87 · function

```
RepeatingCallback<void (Args...)> base::BindPostTask(scoped_refptr<TaskRunner> task_runner,RepeatingCallback<ReturnType (Args...)> callback,const Location & location=FROM_HERE)
```

AST · строки 87–103

```
91 Операция — static_assert(std::is_same<ReturnType, void>::value, "RepeatingCallback must have void return type in order to " "produce a closure for PostTask(). Use base::IgnoreResult() to " "drop the return value if desired.");
96 Операция — using Helper = internal::BindPostTaskTrampoline<RepeatingCallback<void(Args...)>>;
99 Возвращает base::BindRepeating( &Helper::template Run<Args...>, std::make_unique<Helper>(std::move(task_runner), location, std::move(callback)))
```

<a id="sym-1995295"></a>

## base::internal::BindPostTaskTrampoline::BindPostTaskTrampoline

Source/ThirdParty/WebRTC/5414/Include/base/task/bind_post_task_internal.h, строка 24 · function

```
base::internal::BindPostTaskTrampoline::BindPostTaskTrampoline(scoped_refptr<TaskRunner> task_runner,const Location & location,CallbackType callback)
```

AST · строки 24–34

```
27 Инициализирует — : task_runner_(std::move(task_runner)), location_(location), callback_(std::move(callback))
30 Вызывает DCHECK(task_runner_)
33 Вызывает CHECK(callback_)
```

<a id="sym-1995296"></a>

## base::internal::BindPostTaskTrampoline::BindPostTaskTrampoline

Source/ThirdParty/WebRTC/5414/Include/base/task/bind_post_task_internal.h, строка 36 · prototype

```
base::internal::BindPostTaskTrampoline::BindPostTaskTrampoline(const BindPostTaskTrampoline & other)
```

Явное объявление · строки 36–36

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1995297"></a>

## base::internal::BindPostTaskTrampoline::operator =

Source/ThirdParty/WebRTC/5414/Include/base/task/bind_post_task_internal.h, строка 37 · prototype

```
BindPostTaskTrampoline & base::internal::BindPostTaskTrampoline::operator =(const BindPostTaskTrampoline & other)
```

Явное объявление · строки 37–37

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1995298"></a>

## base::internal::BindPostTaskTrampoline::~BindPostTaskTrampoline

Source/ThirdParty/WebRTC/5414/Include/base/task/bind_post_task_internal.h, строка 40 · function

```
base::internal::BindPostTaskTrampoline::~BindPostTaskTrampoline()
```

AST · строки 40–56

```
41 Если (callback_)
52   Вызывает task_runner_->PostTask( location_, base::BindOnce(&DestroyCallbackOnTaskRunner, std::move(callback_)))
```

<a id="sym-1995299"></a>

## base::internal::BindPostTaskTrampoline::Run

Source/ThirdParty/WebRTC/5414/Include/base/task/bind_post_task_internal.h, строка 59 · function

```
void base::internal::BindPostTaskTrampoline::Run(Args...args)
```

AST · строки 59–63

```
61 Вызывает task_runner_->PostTask(location_, GetClosure(&callback_, std::forward<Args>(args)...))
```

<a id="sym-1995300"></a>

## base::internal::BindPostTaskTrampoline::GetClosure

Source/ThirdParty/WebRTC/5414/Include/base/task/bind_post_task_internal.h, строка 66 · function

```
OnceClosure base::internal::BindPostTaskTrampoline::GetClosure(OnceClosure * callback)
```

Возвращает результат std::move с аргументами *callback. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–69

```
68 Возвращает std::move(*callback)
```

<a id="sym-1995301"></a>

## base::internal::BindPostTaskTrampoline::GetClosure

Source/ThirdParty/WebRTC/5414/Include/base/task/bind_post_task_internal.h, строка 72 · function

```
OnceClosure base::internal::BindPostTaskTrampoline::GetClosure(OnceCallback<void (Args...)> * callback,Args &&...args)
```

AST · строки 72–75

```
74 Возвращает base::BindOnce(std::move(*callback), std::forward<Args>(args)...)
```

<a id="sym-1995302"></a>

## base::internal::BindPostTaskTrampoline::GetClosure

Source/ThirdParty/WebRTC/5414/Include/base/task/bind_post_task_internal.h, строка 77 · function

```
OnceClosure base::internal::BindPostTaskTrampoline::GetClosure(RepeatingClosure * callback)
```

AST · строки 77–80

```
79 Возвращает *callback
```

<a id="sym-1995303"></a>

## base::internal::BindPostTaskTrampoline::GetClosure

Source/ThirdParty/WebRTC/5414/Include/base/task/bind_post_task_internal.h, строка 83 · function

```
OnceClosure base::internal::BindPostTaskTrampoline::GetClosure(RepeatingCallback<void (Args...)> * callback,Args &&...args)
```

AST · строки 83–86

```
85 Возвращает base::BindOnce(*callback, std::forward<Args>(args)...)
```

<a id="sym-1995304"></a>

## base::internal::BindPostTaskTrampoline::DestroyCallbackOnTaskRunner

Source/ThirdParty/WebRTC/5414/Include/base/task/bind_post_task_internal.h, строка 88 · function

```
void base::internal::BindPostTaskTrampoline::DestroyCallbackOnTaskRunner(CallbackType callback)
```

AST · строки 88–88

```
88 Пустое тело функции.
```

<a id="sym-1995305"></a>

## base::CancelableTaskTracker::CancelableTaskTracker

Source/ThirdParty/WebRTC/5414/Include/base/task/cancelable_task_tracker.h, строка 69 · prototype

```
base::CancelableTaskTracker::CancelableTaskTracker()
```

Вхождение вызова · строки 69–69

```
69 В теле другой функции вызывается CancelableTaskTracker(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1995306"></a>

## base::CancelableTaskTracker::CancelableTaskTracker

Source/ThirdParty/WebRTC/5414/Include/base/task/cancelable_task_tracker.h, строка 71 · prototype

```
base::CancelableTaskTracker::CancelableTaskTracker(const CancelableTaskTracker &)
```

Явное объявление · строки 71–71

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1995307"></a>

## base::CancelableTaskTracker::operator =

Source/ThirdParty/WebRTC/5414/Include/base/task/cancelable_task_tracker.h, строка 72 · prototype

```
CancelableTaskTracker & base::CancelableTaskTracker::operator =(const CancelableTaskTracker &)
```

Явное объявление · строки 72–72

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1995308"></a>

## base::CancelableTaskTracker::~CancelableTaskTracker

Source/ThirdParty/WebRTC/5414/Include/base/task/cancelable_task_tracker.h, строка 75 · prototype

```
base::CancelableTaskTracker::~CancelableTaskTracker()
```

Комментарий исходника

```
Cancels all tracked tasks.
```

<a id="sym-1995309"></a>

## base::CancelableTaskTracker::PostTask

Source/ThirdParty/WebRTC/5414/Include/base/task/cancelable_task_tracker.h, строка 77 · prototype

```
TaskId base::CancelableTaskTracker::PostTask(TaskRunner * task_runner,const Location & from_here,OnceClosure task)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995310"></a>

## base::CancelableTaskTracker::PostTaskAndReply

Source/ThirdParty/WebRTC/5414/Include/base/task/cancelable_task_tracker.h, строка 81 · prototype

```
TaskId base::CancelableTaskTracker::PostTaskAndReply(TaskRunner * task_runner,const Location & from_here,OnceClosure task,OnceClosure reply)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 92](symbols-1996.md#sym-1995311)

<a id="sym-1995311"></a>

## base::CancelableTaskTracker::PostTaskAndReplyWithResult

Source/ThirdParty/WebRTC/5414/Include/base/task/cancelable_task_tracker.h, строка 87 · function

```
TaskId base::CancelableTaskTracker::PostTaskAndReplyWithResult(TaskRunner * task_runner,const Location & from_here,OnceCallback<TaskReturnType ()> task,OnceCallback<void (ReplyArgType)> reply)
```

AST · строки 87–98

```
91 Объявляет — auto* result = new std::unique_ptr<TaskReturnType>();
92 Возвращает PostTaskAndReply( task_runner, from_here, BindOnce(&internal::ReturnAsParamAdapter<TaskReturnType>, std::move(task), Unretained(result)), BindOnce(&internal::ReplyAdapter<TaskReturnType, ReplyArgType>, std::move(reply), Owned(result)))
```

<a id="sym-1995312"></a>

## base::CancelableTaskTracker::NewTrackedTaskId

Source/ThirdParty/WebRTC/5414/Include/base/task/cancelable_task_tracker.h, строка 109 · prototype

```
TaskId base::CancelableTaskTracker::NewTrackedTaskId(IsCanceledCallback * is_canceled_cb)
```

Комментарий исходника

```
Creates a tracked TaskId and an associated IsCanceledCallback. Client can
later call TryCancel() with the returned TaskId, and run |is_canceled_cb|
from any thread to check whether the TaskId is canceled.

The returned task ID is tracked until the last copy of
|is_canceled_cb| is destroyed.

Note. This function is used to address some special cancelation requirement
in existing code. You SHOULD NOT need this function in new code.
```

<a id="sym-1995313"></a>

## base::CancelableTaskTracker::TryCancel

Source/ThirdParty/WebRTC/5414/Include/base/task/cancelable_task_tracker.h, строка 118 · prototype

```
void base::CancelableTaskTracker::TryCancel(TaskId id)
```

Комментарий исходника

```
After calling this function, |task| and |reply| will not run. If the
cancelation happens when |task| is running or has finished running, |reply|
will not run. If |reply| is running or has finished running, cancellation
is a noop.

Note. It's OK to cancel a |task| for more than once. The later calls are
noops.
```

<a id="sym-1995314"></a>

## base::CancelableTaskTracker::TryCancelAll

Source/ThirdParty/WebRTC/5414/Include/base/task/cancelable_task_tracker.h, строка 122 · prototype

```
void base::CancelableTaskTracker::TryCancelAll()
```

Комментарий исходника

```
It's OK to call this function for more than once. The later calls are
noops.
```

<a id="sym-1995315"></a>

## base::CancelableTaskTracker::HasTrackedTasks

Source/ThirdParty/WebRTC/5414/Include/base/task/cancelable_task_tracker.h, строка 126 · prototype

```
bool base::CancelableTaskTracker::HasTrackedTasks() const
```

Комментарий исходника

```
Returns true iff there are in-flight tasks that are still being
tracked.
```

<a id="sym-1995316"></a>

## base::CancelableTaskTracker::RunIfNotCanceled

Source/ThirdParty/WebRTC/5414/Include/base/task/cancelable_task_tracker.h, строка 135 · prototype

```
void base::CancelableTaskTracker::RunIfNotCanceled(const scoped_refptr<SequencedTaskRunner> & origin_task_runner,const scoped_refptr<TaskCancellationFlag> & flag,OnceClosure task)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995317"></a>

## base::CancelableTaskTracker::RunThenUntrackIfNotCanceled

Source/ThirdParty/WebRTC/5414/Include/base/task/cancelable_task_tracker.h, строка 139 · prototype

```
void base::CancelableTaskTracker::RunThenUntrackIfNotCanceled(const scoped_refptr<SequencedTaskRunner> & origin_task_runner,const scoped_refptr<TaskCancellationFlag> & flag,OnceClosure task,OnceClosure untrack)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995318"></a>

## base::CancelableTaskTracker::IsCanceled

Source/ThirdParty/WebRTC/5414/Include/base/task/cancelable_task_tracker.h, строка 144 · prototype

```
bool base::CancelableTaskTracker::IsCanceled(const scoped_refptr<SequencedTaskRunner> & origin_task_runner,const scoped_refptr<TaskCancellationFlag> & flag,const ScopedClosureRunner & cleanup_runner)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995319"></a>

## base::CancelableTaskTracker::Track

Source/ThirdParty/WebRTC/5414/Include/base/task/cancelable_task_tracker.h, строка 149 · prototype

```
void base::CancelableTaskTracker::Track(TaskId id,scoped_refptr<TaskCancellationFlag> flag)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995320"></a>

## base::CancelableTaskTracker::Untrack

Source/ThirdParty/WebRTC/5414/Include/base/task/cancelable_task_tracker.h, строка 150 · prototype

```
void base::CancelableTaskTracker::Untrack(TaskId id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995321"></a>

## base::CancelableTaskTracker::SEQUENCE_CHECKER

Source/ThirdParty/WebRTC/5414/Include/base/task/cancelable_task_tracker.h, строка 160 · prototype

```
base::CancelableTaskTracker::SEQUENCE_CHECKER(sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1776)

<a id="sym-1995322"></a>

## base::internal::CheckedLock::CheckedLock

Source/ThirdParty/WebRTC/5414/Include/base/task/common/checked_lock.h, строка 70 · prototype

```
base::internal::CheckedLock::CheckedLock()
```

Явное объявление · строки 70–70

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1995323"></a>

## base::internal::CheckedLock::CheckedLock

Source/ThirdParty/WebRTC/5414/Include/base/task/common/checked_lock.h, строка 71 · function

```
base::internal::CheckedLock::CheckedLock(const CheckedLock * predecessor)
```

AST · строки 71–72

```
72 Инициализирует — : CheckedLockImpl(predecessor)
72 Пустое тело функции.
```

<a id="sym-1995324"></a>

## base::internal::CheckedLock::CheckedLock

Source/ThirdParty/WebRTC/5414/Include/base/task/common/checked_lock.h, строка 73 · function

```
base::internal::CheckedLock::CheckedLock(UniversalPredecessor universal_predecessor)
```

AST · строки 73–74

```
74 Инициализирует — : CheckedLockImpl(universal_predecessor)
74 Пустое тело функции.
```

<a id="sym-1995325"></a>

## base::internal::CheckedLock::CheckedLock

Source/ThirdParty/WebRTC/5414/Include/base/task/common/checked_lock.h, строка 75 · function

```
base::internal::CheckedLock::CheckedLock(UniversalSuccessor universal_successor)
```

AST · строки 75–76

```
76 Инициализирует — : CheckedLockImpl(universal_successor)
76 Пустое тело функции.
```

<a id="sym-1995326"></a>

## base::internal::AnnotateAcquiredLockAlias::AnnotateAcquiredLockAlias

Source/ThirdParty/WebRTC/5414/Include/base/task/common/checked_lock.h, строка 123 · function

```
base::internal::AnnotateAcquiredLockAlias::AnnotateAcquiredLockAlias(const CheckedLock & acquired_lock,const CheckedLock & lock_alias)
```

Границы Ctags · строки 123–129

```
127 Вызывает DCHECK_EQ(&acquired_lock, &lock_alias)
128 Вызывает acquired_lock_.AssertAcquired()
```

<a id="sym-1995327"></a>

## base::internal::AnnotateAcquiredLockAlias::AnnotateAcquiredLockAlias

Source/ThirdParty/WebRTC/5414/Include/base/task/common/checked_lock.h, строка 131 · prototype

```
base::internal::AnnotateAcquiredLockAlias::AnnotateAcquiredLockAlias(const AnnotateAcquiredLockAlias &)
```

Явное объявление · строки 131–131

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1995328"></a>

## base::internal::AnnotateAcquiredLockAlias::operator =

Source/ThirdParty/WebRTC/5414/Include/base/task/common/checked_lock.h, строка 132 · prototype

```
AnnotateAcquiredLockAlias & base::internal::AnnotateAcquiredLockAlias::operator =(const AnnotateAcquiredLockAlias &)
```

Явное объявление · строки 132–132

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1995329"></a>

## base::internal::AnnotateAcquiredLockAlias::UNLOCK_FUNCTION

Source/ThirdParty/WebRTC/5414/Include/base/task/common/checked_lock.h, строка 135 · function

```
~AnnotateAcquiredLockAlias () base::internal::AnnotateAcquiredLockAlias::UNLOCK_FUNCTION()
```

Передаёт управление acquired_lock_.AssertAcquired без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 135–137

```
136 Вызывает acquired_lock_.AssertAcquired()
```

<a id="sym-1995330"></a>

## base::internal::CheckedLockImpl::CheckedLockImpl

Source/ThirdParty/WebRTC/5414/Include/base/task/common/checked_lock_impl.h, строка 28 · prototype

```
base::internal::CheckedLockImpl::CheckedLockImpl()
```

Вхождение вызова · строки 28–28

```
28 В теле другой функции вызывается CheckedLockImpl(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1995331"></a>

## base::internal::CheckedLockImpl::CheckedLockImpl

Source/ThirdParty/WebRTC/5414/Include/base/task/common/checked_lock_impl.h, строка 29 · prototype

```
base::internal::CheckedLockImpl::CheckedLockImpl(const CheckedLockImpl * predecessor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995332"></a>

## base::internal::CheckedLockImpl::CheckedLockImpl

Source/ThirdParty/WebRTC/5414/Include/base/task/common/checked_lock_impl.h, строка 30 · prototype

```
base::internal::CheckedLockImpl::CheckedLockImpl(UniversalPredecessor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995333"></a>

## base::internal::CheckedLockImpl::CheckedLockImpl

Source/ThirdParty/WebRTC/5414/Include/base/task/common/checked_lock_impl.h, строка 31 · prototype

```
base::internal::CheckedLockImpl::CheckedLockImpl(UniversalSuccessor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995334"></a>

## base::internal::CheckedLockImpl::CheckedLockImpl

Source/ThirdParty/WebRTC/5414/Include/base/task/common/checked_lock_impl.h, строка 33 · prototype

```
base::internal::CheckedLockImpl::CheckedLockImpl(const CheckedLockImpl &)
```

Явное объявление · строки 33–33

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1995335"></a>

## base::internal::CheckedLockImpl::operator =

Source/ThirdParty/WebRTC/5414/Include/base/task/common/checked_lock_impl.h, строка 34 · prototype

```
CheckedLockImpl & base::internal::CheckedLockImpl::operator =(const CheckedLockImpl &)
```

Явное объявление · строки 34–34

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1995336"></a>

## base::internal::CheckedLockImpl::~CheckedLockImpl

Source/ThirdParty/WebRTC/5414/Include/base/task/common/checked_lock_impl.h, строка 36 · prototype

```
base::internal::CheckedLockImpl::~CheckedLockImpl()
```

Реализация для этой записи пока не установлена.

<a id="sym-1995337"></a>

## base::internal::CheckedLockImpl::AssertNoLockHeldOnCurrentThread

Source/ThirdParty/WebRTC/5414/Include/base/task/common/checked_lock_impl.h, строка 38 · prototype

```
void base::internal::CheckedLockImpl::AssertNoLockHeldOnCurrentThread()
```

Реализация для этой записи пока не установлена.

<a id="sym-1995338"></a>

## base::internal::CheckedLockImpl::Acquire

Source/ThirdParty/WebRTC/5414/Include/base/task/common/checked_lock_impl.h, строка 40 · prototype

```
void base::internal::CheckedLockImpl::Acquire()
```

Реализация для этой записи пока не установлена.

<a id="sym-1995339"></a>

## base::internal::CheckedLockImpl::Release

Source/ThirdParty/WebRTC/5414/Include/base/task/common/checked_lock_impl.h, строка 41 · prototype

```
void base::internal::CheckedLockImpl::Release()
```

Реализация для этой записи пока не установлена.

<a id="sym-1995340"></a>

## base::internal::CheckedLockImpl::AssertAcquired

Source/ThirdParty/WebRTC/5414/Include/base/task/common/checked_lock_impl.h, строка 43 · prototype

```
void base::internal::CheckedLockImpl::AssertAcquired() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1995341"></a>

## base::internal::CheckedLockImpl::CreateConditionVariable

Source/ThirdParty/WebRTC/5414/Include/base/task/common/checked_lock_impl.h, строка 45 · prototype

```
std::unique_ptr<ConditionVariable> base::internal::CheckedLockImpl::CreateConditionVariable()
```

Реализация для этой записи пока не установлена.

<a id="sym-1995342"></a>

## base::internal::CheckedLockImpl::is_universal_predecessor

Source/ThirdParty/WebRTC/5414/Include/base/task/common/checked_lock_impl.h, строка 47 · function

```
bool base::internal::CheckedLockImpl::is_universal_predecessor() const
```

AST · строки 47–47

```
47 Возвращает is_universal_predecessor_
```

<a id="sym-1995343"></a>

## base::internal::CheckedLockImpl::is_universal_successor

Source/ThirdParty/WebRTC/5414/Include/base/task/common/checked_lock_impl.h, строка 48 · function

```
bool base::internal::CheckedLockImpl::is_universal_successor() const
```

AST · строки 48–48

```
48 Возвращает is_universal_successor_
```

<a id="sym-1995344"></a>

## base::LazyNow::LazyNow

Source/ThirdParty/WebRTC/5414/Include/base/task/common/lazy_now.h, строка 22 · prototype

```
base::LazyNow::LazyNow(TimeTicks now)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995345"></a>

## base::LazyNow::LazyNow

Source/ThirdParty/WebRTC/5414/Include/base/task/common/lazy_now.h, строка 23 · prototype

```
base::LazyNow::LazyNow(absl::optional<TimeTicks> now,const TickClock * tick_clock)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995346"></a>

## base::LazyNow::LazyNow

Source/ThirdParty/WebRTC/5414/Include/base/task/common/lazy_now.h, строка 24 · prototype

```
base::LazyNow::LazyNow(const TickClock * tick_clock)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995347"></a>

## base::LazyNow::LazyNow

Source/ThirdParty/WebRTC/5414/Include/base/task/common/lazy_now.h, строка 25 · prototype

```
base::LazyNow::LazyNow(const LazyNow &)
```

Явное объявление · строки 25–25

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1995348"></a>

## base::LazyNow::operator =

Source/ThirdParty/WebRTC/5414/Include/base/task/common/lazy_now.h, строка 26 · prototype

```
LazyNow & base::LazyNow::operator =(const LazyNow &)
```

Явное объявление · строки 26–26

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1995349"></a>

## base::LazyNow::LazyNow

Source/ThirdParty/WebRTC/5414/Include/base/task/common/lazy_now.h, строка 28 · prototype

```
base::LazyNow::LazyNow(LazyNow && move_from)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995350"></a>

## base::LazyNow::Now

Source/ThirdParty/WebRTC/5414/Include/base/task/common/lazy_now.h, строка 31 · prototype

```
TimeTicks base::LazyNow::Now()
```

Комментарий исходника

```
Result will not be updated on any subsesequent calls.
```

<a id="sym-1995351"></a>

## base::LazyNow::has_value

Source/ThirdParty/WebRTC/5414/Include/base/task/common/lazy_now.h, строка 33 · function

```
bool base::LazyNow::has_value() const
```

AST · строки 33–33

```
33 Возвращает !!now_
```

<a id="sym-1995352"></a>

## base::internal::OperationsController::OperationToken::~OperationToken

Source/ThirdParty/WebRTC/5414/Include/base/task/common/operations_controller.h, строка 66 · function

```
base::internal::OperationsController::OperationToken::~OperationToken()
```

AST · строки 66–69

```
67 Если (outer_)
68   Вызывает outer_->DecrementBy(1)
```

<a id="sym-1995353"></a>

## base::internal::OperationsController::OperationToken::OperationToken

Source/ThirdParty/WebRTC/5414/Include/base/task/common/operations_controller.h, строка 70 · prototype

```
base::internal::OperationsController::OperationToken::OperationToken(const OperationToken &)
```

Явное объявление · строки 70–70

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1995354"></a>

## base::internal::OperationsController::OperationToken::OperationToken

Source/ThirdParty/WebRTC/5414/Include/base/task/common/operations_controller.h, строка 71 · function

```
base::internal::OperationsController::OperationToken::OperationToken(OperationToken && other)
```

AST · строки 71–74

```
72 Записывает в this->outer_ значение other.outer_
73 Записывает в other.outer_ значение nullptr
```

<a id="sym-1995355"></a>

## base::internal::OperationsController::OperationToken::operator bool

Source/ThirdParty/WebRTC/5414/Include/base/task/common/operations_controller.h, строка 76 · function

```
base::internal::OperationsController::OperationToken::operator bool() const
```

Границы Ctags · строки 76–76

```
76 Возвращает !!outer_
```

<a id="sym-1995356"></a>

## base::internal::OperationsController::OperationToken::OperationToken

Source/ThirdParty/WebRTC/5414/Include/base/task/common/operations_controller.h, строка 80 · function

```
base::internal::OperationsController::OperationToken::OperationToken(OperationsController * outer)
```

AST · строки 80–80

```
80 Инициализирует — : outer_(outer)
80 Пустое тело функции.
```

<a id="sym-1995357"></a>

## base::internal::OperationsController::OperationsController

Source/ThirdParty/WebRTC/5414/Include/base/task/common/operations_controller.h, строка 87 · prototype

```
base::internal::OperationsController::OperationsController()
```

Реализация для этой записи пока не установлена.

<a id="sym-1995358"></a>

## base::internal::OperationsController::~OperationsController

Source/ThirdParty/WebRTC/5414/Include/base/task/common/operations_controller.h, строка 91 · prototype

```
base::internal::OperationsController::~OperationsController()
```

Комментарий исходника

```
Users must call ShutdownAndWaitForZeroOperations() before destroying an
instance of this class if StartAcceptingOperations() was called.
```

<a id="sym-1995359"></a>

## base::internal::OperationsController::OperationsController

Source/ThirdParty/WebRTC/5414/Include/base/task/common/operations_controller.h, строка 93 · prototype

```
base::internal::OperationsController::OperationsController(const OperationsController &)
```

Явное объявление · строки 93–93

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1995360"></a>

## base::internal::OperationsController::operator =

Source/ThirdParty/WebRTC/5414/Include/base/task/common/operations_controller.h, строка 94 · prototype

```
OperationsController & base::internal::OperationsController::operator =(const OperationsController &)
```

Явное объявление · строки 94–94

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1995361"></a>

## base::internal::OperationsController::StartAcceptingOperations

Source/ThirdParty/WebRTC/5414/Include/base/task/common/operations_controller.h, строка 100 · prototype

```
bool base::internal::OperationsController::StartAcceptingOperations()
```

Комментарий исходника

```
Starts to accept operations (before this point TryBeginOperation() returns
an invalid token). Returns true if an attempt to perform an operation was
made and denied before StartAcceptingOperations() was called. Can be called
at most once, never after ShutdownAndWaitForZeroOperations().
```

<a id="sym-1995362"></a>

## base::internal::OperationsController::TryBeginOperation

Source/ThirdParty/WebRTC/5414/Include/base/task/common/operations_controller.h, строка 107 · prototype

```
OperationToken base::internal::OperationsController::TryBeginOperation()
```

Комментарий исходника

```
Returns a RAII like object that implicitly converts to true if operations
are allowed i.e. if this call happens-after StartAcceptingOperations() and
happens-before Shutdown(), otherwise the object will convert to false. On
successful return, this OperationsController will keep track of the
operation until the returned object goes out of scope.
```

<a id="sym-1995363"></a>

## base::internal::OperationsController::ShutdownAndWaitForZeroOperations

Source/ThirdParty/WebRTC/5414/Include/base/task/common/operations_controller.h, строка 113 · prototype

```
void base::internal::OperationsController::ShutdownAndWaitForZeroOperations()
```

Комментарий исходника

```
Prevents further calls to TryBeginOperation() from succeeding and waits for
all the ongoing operations to complete.

Attention: Can only be called once.
```

<a id="sym-1995364"></a>

## base::internal::OperationsController::ExtractCount

Source/ThirdParty/WebRTC/5414/Include/base/task/common/operations_controller.h, строка 143 · function

```
uint32_t base::internal::OperationsController::ExtractCount(uint32_t value)
```

AST · строки 143–143

```
143 Возвращает value & kCountBitMask
```

<a id="sym-1995365"></a>

## base::internal::OperationsController::ExtractState

Source/ThirdParty/WebRTC/5414/Include/base/task/common/operations_controller.h, строка 144 · prototype

```
State base::internal::OperationsController::ExtractState(uint32_t value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995366"></a>

## base::internal::OperationsController::DecrementBy

Source/ThirdParty/WebRTC/5414/Include/base/task/common/operations_controller.h, строка 147 · prototype

```
void base::internal::OperationsController::DecrementBy(uint32_t n)
```

Комментарий исходника

```
Decrements the counter by |n| and signals |shutdown_complete_| if needed.
```

<a id="sym-1995367"></a>

## base::ScopedDeferTaskPosting::PostOrDefer

Source/ThirdParty/WebRTC/5414/Include/base/task/common/scoped_defer_task_posting.h, строка 28 · prototype

```
void base::ScopedDeferTaskPosting::PostOrDefer(scoped_refptr<SequencedTaskRunner> task_runner,const Location & from_here,OnceClosure task,base::TimeDelta delay)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995368"></a>

## base::ScopedDeferTaskPosting::IsPresent

Source/ThirdParty/WebRTC/5414/Include/base/task/common/scoped_defer_task_posting.h, строка 33 · prototype

```
bool base::ScopedDeferTaskPosting::IsPresent()
```

Реализация для этой записи пока не установлена.

<a id="sym-1995369"></a>

## base::ScopedDeferTaskPosting::ScopedDeferTaskPosting

Source/ThirdParty/WebRTC/5414/Include/base/task/common/scoped_defer_task_posting.h, строка 35 · prototype

```
base::ScopedDeferTaskPosting::ScopedDeferTaskPosting()
```

Вхождение вызова · строки 35–35

```
35 В теле другой функции вызывается ScopedDeferTaskPosting(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1995370"></a>

## base::ScopedDeferTaskPosting::ScopedDeferTaskPosting

Source/ThirdParty/WebRTC/5414/Include/base/task/common/scoped_defer_task_posting.h, строка 37 · prototype

```
base::ScopedDeferTaskPosting::ScopedDeferTaskPosting(const ScopedDeferTaskPosting &)
```

Явное объявление · строки 37–37

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1995371"></a>

## base::ScopedDeferTaskPosting::operator =

Source/ThirdParty/WebRTC/5414/Include/base/task/common/scoped_defer_task_posting.h, строка 38 · prototype

```
ScopedDeferTaskPosting & base::ScopedDeferTaskPosting::operator =(const ScopedDeferTaskPosting &)
```

Явное объявление · строки 38–38

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1995372"></a>

## base::ScopedDeferTaskPosting::~ScopedDeferTaskPosting

Source/ThirdParty/WebRTC/5414/Include/base/task/common/scoped_defer_task_posting.h, строка 40 · prototype

```
base::ScopedDeferTaskPosting::~ScopedDeferTaskPosting()
```

Реализация для этой записи пока не установлена.

<a id="sym-1995373"></a>

## base::ScopedDeferTaskPosting::Get

Source/ThirdParty/WebRTC/5414/Include/base/task/common/scoped_defer_task_posting.h, строка 43 · prototype

```
ScopedDeferTaskPosting * base::ScopedDeferTaskPosting::Get()
```

Реализация для этой записи пока не установлена.

<a id="sym-1995374"></a>

## base::ScopedDeferTaskPosting::Set

Source/ThirdParty/WebRTC/5414/Include/base/task/common/scoped_defer_task_posting.h, строка 46 · prototype

```
bool base::ScopedDeferTaskPosting::Set(ScopedDeferTaskPosting * scope)
```

Комментарий исходника

```
Returns whether the |scope| was set as active, which happens only
when the scope wasn't set before.
```

<a id="sym-1995375"></a>

## base::ScopedDeferTaskPosting::DeferTaskPosting

Source/ThirdParty/WebRTC/5414/Include/base/task/common/scoped_defer_task_posting.h, строка 48 · prototype

```
void base::ScopedDeferTaskPosting::DeferTaskPosting(scoped_refptr<SequencedTaskRunner> task_runner,const Location & from_here,OnceClosure task,base::TimeDelta delay)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995376"></a>

## base::ScopedDeferTaskPosting::DeferredTask::DeferredTask

Source/ThirdParty/WebRTC/5414/Include/base/task/common/scoped_defer_task_posting.h, строка 54 · prototype

```
base::ScopedDeferTaskPosting::DeferredTask::DeferredTask(scoped_refptr<SequencedTaskRunner> task_runner,Location from_here,OnceClosure task,base::TimeDelta delay)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995377"></a>

## base::ScopedDeferTaskPosting::DeferredTask::DeferredTask

Source/ThirdParty/WebRTC/5414/Include/base/task/common/scoped_defer_task_posting.h, строка 59 · prototype

```
base::ScopedDeferTaskPosting::DeferredTask::DeferredTask(const DeferredTask &)
```

Явное объявление · строки 59–59

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1995378"></a>

## base::ScopedDeferTaskPosting::DeferredTask::operator =

Source/ThirdParty/WebRTC/5414/Include/base/task/common/scoped_defer_task_posting.h, строка 60 · prototype

```
DeferredTask & base::ScopedDeferTaskPosting::DeferredTask::operator =(const DeferredTask &)
```

Явное объявление · строки 60–60

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1995379"></a>

## base::ScopedDeferTaskPosting::DeferredTask::DeferredTask

Source/ThirdParty/WebRTC/5414/Include/base/task/common/scoped_defer_task_posting.h, строка 62 · prototype

```
base::ScopedDeferTaskPosting::DeferredTask::DeferredTask(DeferredTask && task)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995380"></a>

## base::ScopedDeferTaskPosting::DeferredTask::~DeferredTask

Source/ThirdParty/WebRTC/5414/Include/base/task/common/scoped_defer_task_posting.h, строка 64 · prototype

```
base::ScopedDeferTaskPosting::DeferredTask::~DeferredTask()
```

Реализация для этой записи пока не установлена.

<a id="sym-1995381"></a>

## base::TaskAnnotator::ObserverForTesting::BeforeRunTask

Source/ThirdParty/WebRTC/5414/Include/base/task/common/task_annotator.h, строка 31 · prototype

```
void base::TaskAnnotator::ObserverForTesting::BeforeRunTask(const PendingTask * pending_task)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1995382"></a>

## base::TaskAnnotator::CurrentTaskForThread

Source/ThirdParty/WebRTC/5414/Include/base/task/common/task_annotator.h, строка 43 · prototype

```
const PendingTask * base::TaskAnnotator::CurrentTaskForThread()
```

Реализация для этой записи пока не установлена.

<a id="sym-1995383"></a>

## base::TaskAnnotator::TaskAnnotator

Source/ThirdParty/WebRTC/5414/Include/base/task/common/task_annotator.h, строка 45 · prototype

```
base::TaskAnnotator::TaskAnnotator()
```

Вхождение вызова · строки 45–45

```
45 В теле другой функции вызывается TaskAnnotator(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1995384"></a>

## base::TaskAnnotator::TaskAnnotator

Source/ThirdParty/WebRTC/5414/Include/base/task/common/task_annotator.h, строка 47 · prototype

```
base::TaskAnnotator::TaskAnnotator(const TaskAnnotator &)
```

Явное объявление · строки 47–47

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1995385"></a>

## base::TaskAnnotator::operator =

Source/ThirdParty/WebRTC/5414/Include/base/task/common/task_annotator.h, строка 48 · prototype

```
TaskAnnotator & base::TaskAnnotator::operator =(const TaskAnnotator &)
```

Явное объявление · строки 48–48

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1995386"></a>

## base::TaskAnnotator::~TaskAnnotator

Source/ThirdParty/WebRTC/5414/Include/base/task/common/task_annotator.h, строка 50 · prototype

```
base::TaskAnnotator::~TaskAnnotator()
```

Реализация для этой записи пока не установлена.

<a id="sym-1995387"></a>

## base::TaskAnnotator::WillQueueTask

Source/ThirdParty/WebRTC/5414/Include/base/task/common/task_annotator.h, строка 55 · prototype

```
void base::TaskAnnotator::WillQueueTask(perfetto::StaticString trace_event_name,PendingTask * pending_task)
```

Комментарий исходника

```
Called to indicate that a task is about to be queued to run in the future,
giving one last chance for this TaskAnnotator to add metadata to
|pending_task| before it is moved into the queue.
```

<a id="sym-1995388"></a>

## base::TaskAnnotator::GetTaskTraceID

Source/ThirdParty/WebRTC/5414/Include/base/task/common/task_annotator.h, строка 63 · prototype

```
uint64_t base::TaskAnnotator::GetTaskTraceID(const PendingTask & task) const
```

Комментарий исходника

```
Creates a process-wide unique ID to represent this task in trace events.
This will be mangled with a Process ID hash to reduce the likelyhood of
colliding with TaskAnnotator pointers on other processes. Callers may use
this when generating their own flow events (i.e. when passing
|queue_function == nullptr| in above methods).
```

<a id="sym-1995389"></a>

## base::TaskAnnotator::RunTask

Source/ThirdParty/WebRTC/5414/Include/base/task/common/task_annotator.h, строка 70 · function

```
void base::TaskAnnotator::RunTask(perfetto::StaticString event_name,PendingTask & pending_task,Args &&...args)
```

AST · строки 70–82

```
73 Вызывает TRACE_EVENT( "toplevel", event_name, [&](perfetto::EventContext& ctx) { EmitTaskLocation(ctx, pending_task); MaybeEmitIncomingTaskFlow(ctx, pending_task); MaybeEmitIPCHashAndDelay(ctx, pending_task); }, std::forward<Args>(args)...)
81 Вызывает RunTaskImpl(pending_task)
```

<a id="sym-1995390"></a>

## base::TaskAnnotator::RunTask::__anon2ab983c70102

Source/ThirdParty/WebRTC/5414/Include/base/task/common/task_annotator.h, строка 75 · function

```
base::TaskAnnotator::RunTask::__anon2ab983c70102(perfetto::EventContext& ctx)
```

Лямбда AST · строки 75–79

```
75 Захват лямбды — [&]
76 Вызывает EmitTaskLocation(ctx, pending_task)
77 Вызывает MaybeEmitIncomingTaskFlow(ctx, pending_task)
78 Вызывает MaybeEmitIPCHashAndDelay(ctx, pending_task)
```

<a id="sym-1995391"></a>

## base::TaskAnnotator::RunTaskImpl

Source/ThirdParty/WebRTC/5414/Include/base/task/common/task_annotator.h, строка 88 · prototype

```
void NOT_TAIL_CALLED base::TaskAnnotator::RunTaskImpl(PendingTask & pending_task)
```

Комментарий исходника

```
Run a previously queued task.
```

<a id="sym-1995392"></a>

## base::TaskAnnotator::RegisterObserverForTesting

Source/ThirdParty/WebRTC/5414/Include/base/task/common/task_annotator.h, строка 93 · prototype

```
void base::TaskAnnotator::RegisterObserverForTesting(ObserverForTesting * observer)
```

Комментарий исходника

```
Registers an ObserverForTesting that will be invoked by all TaskAnnotators'
RunTask(). This registration and the implementation of BeforeRunTask() are
responsible to ensure thread-safety.
```

<a id="sym-1995393"></a>

## base::TaskAnnotator::ClearObserverForTesting

Source/ThirdParty/WebRTC/5414/Include/base/task/common/task_annotator.h, строка 94 · prototype

```
void base::TaskAnnotator::ClearObserverForTesting()
```

Реализация для этой записи пока не установлена.

<a id="sym-1995394"></a>

## base::TaskAnnotator::EmitTaskLocation

Source/ThirdParty/WebRTC/5414/Include/base/task/common/task_annotator.h, строка 99 · prototype

```
void base::TaskAnnotator::EmitTaskLocation(perfetto::EventContext & ctx,const PendingTask & task)
```

Комментарий исходника

```
TRACE_EVENT argument helper, writing the task location data into
EventContext.
```

<a id="sym-1995395"></a>

## base::TaskAnnotator::MaybeEmitIncomingTaskFlow

Source/ThirdParty/WebRTC/5414/Include/base/task/common/task_annotator.h, строка 104 · prototype

```
void base::TaskAnnotator::MaybeEmitIncomingTaskFlow(perfetto::EventContext & ctx,const PendingTask & task) const
```

Комментарий исходника

```
TRACE_EVENT argument helper, writing the incoming task flow information
into EventContext if toplevel.flow category is enabled.
```

<a id="sym-1995396"></a>

## base::TaskAnnotator::MaybeEmitIPCHashAndDelay

Source/ThirdParty/WebRTC/5414/Include/base/task/common/task_annotator.h, строка 107 · prototype

```
void base::TaskAnnotator::MaybeEmitIPCHashAndDelay(perfetto::EventContext & ctx,const PendingTask & task) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1995397"></a>

## base::TaskAnnotator::ScopedSetIpcHash::ScopedSetIpcHash

Source/ThirdParty/WebRTC/5414/Include/base/task/common/task_annotator.h, строка 114 · prototype

```
base::TaskAnnotator::ScopedSetIpcHash::ScopedSetIpcHash(uint32_t ipc_hash)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995398"></a>

## base::TaskAnnotator::ScopedSetIpcHash::ScopedSetIpcHash

Source/ThirdParty/WebRTC/5414/Include/base/task/common/task_annotator.h, строка 118 · prototype

```
base::TaskAnnotator::ScopedSetIpcHash::ScopedSetIpcHash(const char * ipc_interface_name)
```

Комментарий исходника

```
Compile-time-const string identifying the current IPC context. Not always
available due to binary size constraints, so IPC hash might be set instead.
```

<a id="sym-1995399"></a>

## base::TaskAnnotator::ScopedSetIpcHash::ScopedSetIpcHash

Source/ThirdParty/WebRTC/5414/Include/base/task/common/task_annotator.h, строка 120 · prototype

```
base::TaskAnnotator::ScopedSetIpcHash::ScopedSetIpcHash(const ScopedSetIpcHash &)
```

Явное объявление · строки 120–120

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1995400"></a>

## base::TaskAnnotator::ScopedSetIpcHash::operator =

Source/ThirdParty/WebRTC/5414/Include/base/task/common/task_annotator.h, строка 121 · prototype

```
ScopedSetIpcHash & base::TaskAnnotator::ScopedSetIpcHash::operator =(const ScopedSetIpcHash &)
```

Явное объявление · строки 121–121

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1995401"></a>

## base::TaskAnnotator::ScopedSetIpcHash::~ScopedSetIpcHash

Source/ThirdParty/WebRTC/5414/Include/base/task/common/task_annotator.h, строка 123 · prototype

```
base::TaskAnnotator::ScopedSetIpcHash::~ScopedSetIpcHash()
```

Реализация для этой записи пока не установлена.

<a id="sym-1995402"></a>

## base::TaskAnnotator::ScopedSetIpcHash::GetIpcHash

Source/ThirdParty/WebRTC/5414/Include/base/task/common/task_annotator.h, строка 125 · function

```
uint32_t base::TaskAnnotator::ScopedSetIpcHash::GetIpcHash() const
```

AST · строки 125–125

```
125 Возвращает ipc_hash_
```

<a id="sym-1995403"></a>

## base::TaskAnnotator::ScopedSetIpcHash::GetIpcInterfaceName

Source/ThirdParty/WebRTC/5414/Include/base/task/common/task_annotator.h, строка 126 · function

```
const char * base::TaskAnnotator::ScopedSetIpcHash::GetIpcInterfaceName() const
```

AST · строки 126–126

```
126 Возвращает ipc_interface_name_
```

<a id="sym-1995404"></a>

## base::TaskAnnotator::ScopedSetIpcHash::MD5HashMetricName

Source/ThirdParty/WebRTC/5414/Include/base/task/common/task_annotator.h, строка 128 · prototype

```
uint32_t base::TaskAnnotator::ScopedSetIpcHash::MD5HashMetricName(base::StringPiece name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995405"></a>

## base::TaskAnnotator::ScopedSetIpcHash::ScopedSetIpcHash

Source/ThirdParty/WebRTC/5414/Include/base/task/common/task_annotator.h, строка 131 · prototype

```
base::TaskAnnotator::ScopedSetIpcHash::ScopedSetIpcHash(uint32_t ipc_hash,const char * ipc_interface_name)
```

Вхождение вызова · строки 131–131

```
131 В теле другой функции вызывается ScopedSetIpcHash(uint32_t ipc_hash, const char* ipc_interface_name). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1995406"></a>

## base::TaskAnnotator::LongTaskTracker::LongTaskTracker

Source/ThirdParty/WebRTC/5414/Include/base/task/common/task_annotator.h, строка 139 · prototype

```
base::TaskAnnotator::LongTaskTracker::LongTaskTracker(const TickClock * tick_clock,PendingTask & pending_task,TaskAnnotator * task_annotator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995407"></a>

## base::TaskAnnotator::LongTaskTracker::LongTaskTracker

Source/ThirdParty/WebRTC/5414/Include/base/task/common/task_annotator.h, строка 143 · prototype

```
base::TaskAnnotator::LongTaskTracker::LongTaskTracker(const LongTaskTracker &)
```

Явное объявление · строки 143–143

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1995408"></a>

## base::TaskAnnotator::LongTaskTracker::~LongTaskTracker

Source/ThirdParty/WebRTC/5414/Include/base/task/common/task_annotator.h, строка 145 · prototype

```
base::TaskAnnotator::LongTaskTracker::~LongTaskTracker()
```

Реализация для этой записи пока не установлена.

<a id="sym-1995409"></a>

## base::TaskAnnotator::LongTaskTracker::BeginTrackingTask

Source/ThirdParty/WebRTC/5414/Include/base/task/common/task_annotator.h, строка 147 · prototype

```
void base::TaskAnnotator::LongTaskTracker::BeginTrackingTask()
```

Реализация для этой записи пока не установлена.

<a id="sym-1995410"></a>

## base::TaskAnnotator::LongTaskTracker::EndTrackingTask

Source/ThirdParty/WebRTC/5414/Include/base/task/common/task_annotator.h, строка 148 · prototype

```
void base::TaskAnnotator::LongTaskTracker::EndTrackingTask()
```

Реализация для этой записи пока не установлена.

<a id="sym-1995411"></a>

## base::CurrentThread::CurrentThread

Source/ThirdParty/WebRTC/5414/Include/base/task/current_thread.h, строка 59 · prototype

```
base::CurrentThread::CurrentThread(const CurrentThread & other)
```

Явное объявление · строки 59–59

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1995412"></a>

## base::CurrentThread::CurrentThread

Source/ThirdParty/WebRTC/5414/Include/base/task/current_thread.h, строка 60 · prototype

```
base::CurrentThread::CurrentThread(CurrentThread && other)
```

Явное объявление · строки 60–60

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1995413"></a>

## base::CurrentThread::operator =

Source/ThirdParty/WebRTC/5414/Include/base/task/current_thread.h, строка 61 · prototype

```
CurrentThread & base::CurrentThread::operator =(const CurrentThread & other)
```

Явное объявление · строки 61–61

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1995414"></a>

## base::CurrentThread::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/task/current_thread.h, строка 63 · prototype

```
bool base::CurrentThread::operator ==(const CurrentThread & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1995415"></a>

## base::CurrentThread::Get

Source/ThirdParty/WebRTC/5414/Include/base/task/current_thread.h, строка 67 · prototype

```
CurrentThread base::CurrentThread::Get()
```

Комментарий исходника

```
Returns a proxy object to interact with the Task related APIs for the
current thread. It must only be used on the thread it was obtained.
```

<a id="sym-1995416"></a>

## base::CurrentThread::GetNull

Source/ThirdParty/WebRTC/5414/Include/base/task/current_thread.h, строка 71 · prototype

```
CurrentThread base::CurrentThread::GetNull()
```

Комментарий исходника

```
Return an empty CurrentThread. No methods should be called on this
object.
```

<a id="sym-1995417"></a>

## base::CurrentThread::IsSet

Source/ThirdParty/WebRTC/5414/Include/base/task/current_thread.h, строка 76 · prototype

```
bool base::CurrentThread::IsSet()
```

Комментарий исходника

```
Returns true if the current thread is registered to expose CurrentThread
API. Prefer this to verifying the boolean value of Get() (so that Get() can
ultimately DCHECK it's only invoked when IsSet()).
```

<a id="sym-1995418"></a>

## base::CurrentThread::operator ->

Source/ThirdParty/WebRTC/5414/Include/base/task/current_thread.h, строка 81 · function

```
CurrentThread * base::CurrentThread::operator ->()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 81–81

```
81 Возвращает this
```

<a id="sym-1995419"></a>

## base::CurrentThread::operator bool

Source/ThirdParty/WebRTC/5414/Include/base/task/current_thread.h, строка 82 · function

```
base::CurrentThread::operator bool() const
```

Границы Ctags · строки 82–82

```
82 Возвращает !!current_
```

<a id="sym-1995420"></a>

## base::CurrentThread::DestructionObserver::WillDestroyCurrentMessageLoop

Source/ThirdParty/WebRTC/5414/Include/base/task/current_thread.h, строка 99 · prototype

```
void base::CurrentThread::DestructionObserver::WillDestroyCurrentMessageLoop()
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1995421"></a>

## base::CurrentThread::DestructionObserver::~DestructionObserver

Source/ThirdParty/WebRTC/5414/Include/base/task/current_thread.h, строка 102 · prototype

```
base::CurrentThread::DestructionObserver::~DestructionObserver()
```

Явное объявление · строки 102–102

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1995422"></a>

## base::CurrentThread::AddDestructionObserver

Source/ThirdParty/WebRTC/5414/Include/base/task/current_thread.h, строка 107 · prototype

```
void base::CurrentThread::AddDestructionObserver(DestructionObserver * destruction_observer)
```

Комментарий исходника

```
Add a DestructionObserver, which will start receiving notifications
immediately.
```

<a id="sym-1995423"></a>

## base::CurrentThread::RemoveDestructionObserver

Source/ThirdParty/WebRTC/5414/Include/base/task/current_thread.h, строка 111 · prototype

```
void base::CurrentThread::RemoveDestructionObserver(DestructionObserver * destruction_observer)
```

Комментарий исходника

```
Remove a DestructionObserver.  It is safe to call this method while a
DestructionObserver is receiving a notification callback.
```

<a id="sym-1995424"></a>

## base::CurrentThread::SetTaskRunner

Source/ThirdParty/WebRTC/5414/Include/base/task/current_thread.h, строка 116 · prototype

```
void base::CurrentThread::SetTaskRunner(scoped_refptr<SingleThreadTaskRunner> task_runner)
```

Комментарий исходника

```
Forwards to SequenceManager::SetTaskRunner().
DEPRECATED(https://crbug.com/825327): only owners of the SequenceManager
instance should replace its TaskRunner.
```

<a id="sym-1995425"></a>

## base::CurrentThread::AddTaskObserver

Source/ThirdParty/WebRTC/5414/Include/base/task/current_thread.h, строка 121 · prototype

```
void base::CurrentThread::AddTaskObserver(TaskObserver * task_observer)
```

Комментарий исходника

```
Forwards to SequenceManager::(Add|Remove)TaskObserver.
DEPRECATED(https://crbug.com/825327): only owners of the SequenceManager
instance should add task observers on it.
```

<a id="sym-1995426"></a>

## base::CurrentThread::RemoveTaskObserver

Source/ThirdParty/WebRTC/5414/Include/base/task/current_thread.h, строка 122 · prototype

```
void base::CurrentThread::RemoveTaskObserver(TaskObserver * task_observer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995427"></a>

## base::CurrentThread::SetAddQueueTimeToTasks

Source/ThirdParty/WebRTC/5414/Include/base/task/current_thread.h, строка 126 · prototype

```
void base::CurrentThread::SetAddQueueTimeToTasks(bool enable)
```

Комментарий исходника

```
When this functionality is enabled, the queue time will be recorded for
posted tasks.
```

<a id="sym-1995428"></a>

## base::CurrentThread::RegisterOnNextIdleCallback

Source/ThirdParty/WebRTC/5414/Include/base/task/current_thread.h, строка 133 · prototype

```
void base::CurrentThread::RegisterOnNextIdleCallback(OnceClosure on_next_idle_callback)
```

Комментарий исходника

```
Registers a OnceClosure to be called on this thread the next time it goes
idle. This is meant for internal usage; callers should use BEST_EFFORT
tasks instead of this for generic work that needs to wait until quiescence
to run. There can only be one OnNextIdleCallback at a time. Can be called
with a null callback to clear any potentially pending callbacks.
```

<a id="sym-1995429"></a>

## base::CurrentThread::ScopedAllowApplicationTasksInNativeNestedLoop::ScopedAllowApplicationTasksInNativeNestedLoop

Source/ThirdParty/WebRTC/5414/Include/base/task/current_thread.h, строка 156 · prototype

```
base::CurrentThread::ScopedAllowApplicationTasksInNativeNestedLoop::ScopedAllowApplicationTasksInNativeNestedLoop()
```

Вхождение вызова · строки 156–156

```
156 В теле другой функции вызывается ScopedAllowApplicationTasksInNativeNestedLoop(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1995430"></a>

## base::CurrentThread::ScopedAllowApplicationTasksInNativeNestedLoop::~ScopedAllowApplicationTasksInNativeNestedLoop

Source/ThirdParty/WebRTC/5414/Include/base/task/current_thread.h, строка 157 · prototype

```
base::CurrentThread::ScopedAllowApplicationTasksInNativeNestedLoop::~ScopedAllowApplicationTasksInNativeNestedLoop()
```

Реализация для этой записи пока не установлена.

<a id="sym-1995431"></a>

## base::CurrentThread::NestableTasksAllowed

Source/ThirdParty/WebRTC/5414/Include/base/task/current_thread.h, строка 174 · prototype

```
bool base::CurrentThread::NestableTasksAllowed() const
```

Комментарий исходника

```
Returns true if nestable tasks are allowed on the current thread at this
time (i.e. if a nested loop would start from the callee's point in the
stack, would it be allowed to run application tasks).
```

<a id="sym-1995432"></a>

## base::CurrentThread::IsBoundToCurrentThread

Source/ThirdParty/WebRTC/5414/Include/base/task/current_thread.h, строка 177 · prototype

```
bool base::CurrentThread::IsBoundToCurrentThread() const
```

Комментарий исходника

```
Returns true if this instance is bound to the current thread.
```

<a id="sym-1995433"></a>

## base::CurrentThread::IsIdleForTesting

Source/ThirdParty/WebRTC/5414/Include/base/task/current_thread.h, строка 183 · prototype

```
bool base::CurrentThread::IsIdleForTesting()
```

Комментарий исходника

```
Returns true if the current thread is idle (ignoring delayed tasks). This
is the same condition which triggers DoWork() to return false: i.e. out of
tasks which can be processed at the current run-level -- there might be
deferred non-nestable tasks remaining if currently in a nested run level.
```

<a id="sym-1995434"></a>

## base::CurrentThread::EnableMessagePumpTimeKeeperMetrics

Source/ThirdParty/WebRTC/5414/Include/base/task/current_thread.h, строка 187 · prototype

```
void base::CurrentThread::EnableMessagePumpTimeKeeperMetrics(const char * thread_name)
```

Комментарий исходника

```
Enables ThreadControllerWithMessagePumpImpl's TimeKeeper metrics.
`thread_name` will be used as a suffix.
```

<a id="sym-1995435"></a>

## base::CurrentThread::CurrentThread

Source/ThirdParty/WebRTC/5414/Include/base/task/current_thread.h, строка 190 · function

```
base::CurrentThread::CurrentThread(sequence_manager::internal::SequenceManagerImpl * sequence_manager)
```

AST · строки 190–192

```
192 Инициализирует — : current_(sequence_manager)
192 Пустое тело функции.
```

<a id="sym-1995436"></a>

## base::CurrentThread::GetCurrentSequenceManagerImpl

Source/ThirdParty/WebRTC/5414/Include/base/task/current_thread.h, строка 195 · prototype

```
sequence_manager::internal::SequenceManagerImpl * base::CurrentThread::GetCurrentSequenceManagerImpl()
```

Реализация для этой записи пока не установлена.

<a id="sym-1995437"></a>

## base::CurrentUIThread::Get

Source/ThirdParty/WebRTC/5414/Include/base/task/current_thread.h, строка 214 · prototype

```
CurrentUIThread base::CurrentUIThread::Get()
```

Комментарий исходника

```
Returns an interface for the CurrentUIThread of the current thread.
Asserts that IsSet().
```

<a id="sym-1995438"></a>

## base::CurrentUIThread::IsSet

Source/ThirdParty/WebRTC/5414/Include/base/task/current_thread.h, строка 217 · prototype

```
bool base::CurrentUIThread::IsSet()
```

Комментарий исходника

```
Returns true if the current thread is running a CurrentUIThread.
```

<a id="sym-1995439"></a>

## base::CurrentUIThread::operator ->

Source/ThirdParty/WebRTC/5414/Include/base/task/current_thread.h, строка 219 · function

```
CurrentUIThread * base::CurrentUIThread::operator ->()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 219–219

```
219 Возвращает this
```

<a id="sym-1995440"></a>

## base::CurrentUIThread::WatchFileDescriptor

Source/ThirdParty/WebRTC/5414/Include/base/task/current_thread.h, строка 226 · prototype

```
bool base::CurrentUIThread::WatchFileDescriptor(int fd,bool persistent,MessagePumpForUI::Mode mode,MessagePumpForUI::FdWatchController * controller,MessagePumpForUI::FdWatcher * delegate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995441"></a>

## base::CurrentUIThread::Attach

Source/ThirdParty/WebRTC/5414/Include/base/task/current_thread.h, строка 238 · prototype

```
void base::CurrentUIThread::Attach()
```

Комментарий исходника

```
Forwards to SequenceManager::Attach().
TODO(https://crbug.com/825327): Plumb the actual SequenceManager* to
callers and remove ability to access this method from
CurrentUIThread.
```

<a id="sym-1995442"></a>

## base::CurrentUIThread::Abort

Source/ThirdParty/WebRTC/5414/Include/base/task/current_thread.h, строка 246 · prototype

```
void base::CurrentUIThread::Abort()
```

Комментарий исходника

```
Forwards to MessagePumpForUI::Abort().
TODO(https://crbug.com/825327): Plumb the actual MessagePumpForUI* to
callers and remove ability to access this method from
CurrentUIThread.
```

<a id="sym-1995443"></a>

## base::CurrentUIThread::AddMessagePumpObserver

Source/ThirdParty/WebRTC/5414/Include/base/task/current_thread.h, строка 250 · prototype

```
void base::CurrentUIThread::AddMessagePumpObserver(MessagePumpForUI::Observer * observer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995444"></a>

## base::CurrentUIThread::RemoveMessagePumpObserver

Source/ThirdParty/WebRTC/5414/Include/base/task/current_thread.h, строка 251 · prototype

```
void base::CurrentUIThread::RemoveMessagePumpObserver(MessagePumpForUI::Observer * observer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995445"></a>

## base::CurrentUIThread::CurrentUIThread

Source/ThirdParty/WebRTC/5414/Include/base/task/current_thread.h, строка 255 · function

```
base::CurrentUIThread::CurrentUIThread(sequence_manager::internal::SequenceManagerImpl * current)
```

AST · строки 255–257

```
257 Инициализирует — : CurrentThread(current)
257 Пустое тело функции.
```

<a id="sym-1995446"></a>

## base::CurrentUIThread::GetMessagePumpForUI

Source/ThirdParty/WebRTC/5414/Include/base/task/current_thread.h, строка 259 · prototype

```
MessagePumpForUI * base::CurrentUIThread::GetMessagePumpForUI() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1995447"></a>

## base::CurrentIOThread::Get

Source/ThirdParty/WebRTC/5414/Include/base/task/current_thread.h, строка 269 · prototype

```
CurrentIOThread base::CurrentIOThread::Get()
```

Комментарий исходника

```
Returns an interface for the CurrentIOThread of the current thread.
Asserts that IsSet().
```

<a id="sym-1995448"></a>

## base::CurrentIOThread::IsSet

Source/ThirdParty/WebRTC/5414/Include/base/task/current_thread.h, строка 272 · prototype

```
bool base::CurrentIOThread::IsSet()
```

Комментарий исходника

```
Returns true if the current thread is running a CurrentIOThread.
```

<a id="sym-1995449"></a>

## base::CurrentIOThread::operator ->

Source/ThirdParty/WebRTC/5414/Include/base/task/current_thread.h, строка 274 · function

```
CurrentIOThread * base::CurrentIOThread::operator ->()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 274–274

```
274 Возвращает this
```

<a id="sym-1995450"></a>

## base::CurrentIOThread::RegisterIOHandler

Source/ThirdParty/WebRTC/5414/Include/base/task/current_thread.h, строка 280 · prototype

```
HRESULT base::CurrentIOThread::RegisterIOHandler(HANDLE file,MessagePumpForIO::IOHandler * handler)
```

Комментарий исходника

```
Please see MessagePumpWin for definitions of these methods.
```

<a id="sym-1995451"></a>

## base::CurrentIOThread::RegisterJobObject

Source/ThirdParty/WebRTC/5414/Include/base/task/current_thread.h, строка 281 · prototype

```
bool base::CurrentIOThread::RegisterJobObject(HANDLE job,MessagePumpForIO::IOHandler * handler)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995452"></a>

## base::CurrentIOThread::WatchFileDescriptor

Source/ThirdParty/WebRTC/5414/Include/base/task/current_thread.h, строка 285 · prototype

```
bool base::CurrentIOThread::WatchFileDescriptor(int fd,bool persistent,MessagePumpForIO::Mode mode,MessagePumpForIO::FdWatchController * controller,MessagePumpForIO::FdWatcher * delegate)
```

Комментарий исходника

```
Please see WatchableIOMessagePumpPosix for definition.
Prefer base::FileDescriptorWatcher for non-critical IO.
```

<a id="sym-1995453"></a>

## base::CurrentIOThread::WatchMachReceivePort

Source/ThirdParty/WebRTC/5414/Include/base/task/current_thread.h, строка 293 · prototype

```
bool base::CurrentIOThread::WatchMachReceivePort(mach_port_t port,MessagePumpForIO::MachPortWatchController * controller,MessagePumpForIO::MachPortWatcher * delegate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995454"></a>

## base::CurrentIOThread::WatchZxHandle

Source/ThirdParty/WebRTC/5414/Include/base/task/current_thread.h, строка 301 · prototype

```
bool base::CurrentIOThread::WatchZxHandle(zx_handle_t handle,bool persistent,zx_signals_t signals,MessagePumpForIO::ZxHandleWatchController * controller,MessagePumpForIO::ZxHandleWatcher * delegate)
```

Комментарий исходника

```
Additional watch API for native platform resources.
```

<a id="sym-1995455"></a>

## base::CurrentIOThread::CurrentIOThread

Source/ThirdParty/WebRTC/5414/Include/base/task/current_thread.h, строка 311 · function

```
base::CurrentIOThread::CurrentIOThread(sequence_manager::internal::SequenceManagerImpl * current)
```

AST · строки 311–313

```
313 Инициализирует — : CurrentThread(current)
313 Пустое тело функции.
```

<a id="sym-1995456"></a>

## base::CurrentIOThread::GetMessagePumpForIO

Source/ThirdParty/WebRTC/5414/Include/base/task/current_thread.h, строка 315 · prototype

```
MessagePumpForIO * base::CurrentIOThread::GetMessagePumpForIO() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1995457"></a>

## base::DefaultDelayedTaskHandleDelegate::DefaultDelayedTaskHandleDelegate

Source/ThirdParty/WebRTC/5414/Include/base/task/default_delayed_task_handle_delegate.h, строка 20 · prototype

```
base::DefaultDelayedTaskHandleDelegate::DefaultDelayedTaskHandleDelegate()
```

Вхождение вызова · строки 20–20

```
20 В теле другой функции вызывается DefaultDelayedTaskHandleDelegate(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1995458"></a>

## base::DefaultDelayedTaskHandleDelegate::IsValid

Source/ThirdParty/WebRTC/5414/Include/base/task/default_delayed_task_handle_delegate.h, строка 24 · prototype

```
bool base::DefaultDelayedTaskHandleDelegate::IsValid() const
```

Комментарий исходника

```
DelayedTaskHandle::Delegate:
```

<a id="sym-1995459"></a>

## base::DefaultDelayedTaskHandleDelegate::CancelTask

Source/ThirdParty/WebRTC/5414/Include/base/task/default_delayed_task_handle_delegate.h, строка 25 · prototype

```
void base::DefaultDelayedTaskHandleDelegate::CancelTask()
```

Реализация для этой записи пока не установлена.

<a id="sym-1995460"></a>

## base::DefaultDelayedTaskHandleDelegate::BindCallback

Source/ThirdParty/WebRTC/5414/Include/base/task/default_delayed_task_handle_delegate.h, строка 29 · prototype

```
OnceClosure base::DefaultDelayedTaskHandleDelegate::BindCallback(OnceClosure callback)
```

Комментарий исходника

```
Returns a new callback bound to this object such that it can be cancelled
by invalidating |weak_ptr_factory_|.
```

<a id="sym-1995461"></a>

## base::DefaultDelayedTaskHandleDelegate::RunTask

Source/ThirdParty/WebRTC/5414/Include/base/task/default_delayed_task_handle_delegate.h, строка 33 · prototype

```
void base::DefaultDelayedTaskHandleDelegate::RunTask(OnceClosure callback)
```

Комментарий исходника

```
Runs |callback|.
```

<a id="sym-1995462"></a>

## base::DeferredSequencedTaskRunner::DeferredSequencedTaskRunner

Source/ThirdParty/WebRTC/5414/Include/base/task/deferred_sequenced_task_runner.h, строка 28 · prototype

```
base::DeferredSequencedTaskRunner::DeferredSequencedTaskRunner(scoped_refptr<SequencedTaskRunner> target_runner)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995463"></a>

## base::DeferredSequencedTaskRunner::DeferredSequencedTaskRunner

Source/ThirdParty/WebRTC/5414/Include/base/task/deferred_sequenced_task_runner.h, строка 33 · prototype

```
base::DeferredSequencedTaskRunner::DeferredSequencedTaskRunner()
```

Комментарий исходника

```
Use this constructor when you don't have the target SequencedTaskRunner.
When using this call StartWithTaskRunner().
```

<a id="sym-1995464"></a>

## base::DeferredSequencedTaskRunner::DeferredSequencedTaskRunner

Source/ThirdParty/WebRTC/5414/Include/base/task/deferred_sequenced_task_runner.h, строка 34 · prototype

```
base::DeferredSequencedTaskRunner::DeferredSequencedTaskRunner(const DeferredSequencedTaskRunner &)
```

Явное объявление · строки 34–34

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1995465"></a>

## base::DeferredSequencedTaskRunner::operator =

Source/ThirdParty/WebRTC/5414/Include/base/task/deferred_sequenced_task_runner.h, строка 35 · prototype

```
DeferredSequencedTaskRunner & base::DeferredSequencedTaskRunner::operator =(const DeferredSequencedTaskRunner &)
```

Явное объявление · строки 35–35

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1995466"></a>

## base::DeferredSequencedTaskRunner::PostDelayedTask

Source/ThirdParty/WebRTC/5414/Include/base/task/deferred_sequenced_task_runner.h, строка 39 · prototype

```
bool base::DeferredSequencedTaskRunner::PostDelayedTask(const Location & from_here,OnceClosure task,TimeDelta delay)
```

Комментарий исходника

```
TaskRunner implementation
```

<a id="sym-1995467"></a>

## base::DeferredSequencedTaskRunner::RunsTasksInCurrentSequence

Source/ThirdParty/WebRTC/5414/Include/base/task/deferred_sequenced_task_runner.h, строка 44 · prototype

```
bool base::DeferredSequencedTaskRunner::RunsTasksInCurrentSequence() const
```

Комментарий исходника

```
SequencedTaskRunner implementation
```

<a id="sym-1995468"></a>

## base::DeferredSequencedTaskRunner::PostNonNestableDelayedTask

Source/ThirdParty/WebRTC/5414/Include/base/task/deferred_sequenced_task_runner.h, строка 45 · prototype

```
bool base::DeferredSequencedTaskRunner::PostNonNestableDelayedTask(const Location & from_here,OnceClosure task,TimeDelta delay)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995469"></a>

## base::DeferredSequencedTaskRunner::Start

Source/ThirdParty/WebRTC/5414/Include/base/task/deferred_sequenced_task_runner.h, строка 53 · prototype

```
void base::DeferredSequencedTaskRunner::Start()
```

Комментарий исходника

```
Start the execution - posts all queued tasks to the target executor. The
deferred tasks are posted with their initial delay, meaning that the task
execution delay is actually measured from Start.
Fails when called a second time.
```

<a id="sym-1995470"></a>

## base::DeferredSequencedTaskRunner::StartWithTaskRunner

Source/ThirdParty/WebRTC/5414/Include/base/task/deferred_sequenced_task_runner.h, строка 56 · prototype

```
void base::DeferredSequencedTaskRunner::StartWithTaskRunner(scoped_refptr<SequencedTaskRunner> target_task_runner)
```

Комментарий исходника

```
Same as Start(), but must be used with the no-arg constructor.
```

<a id="sym-1995471"></a>

## base::DeferredSequencedTaskRunner::DeferredTask::DeferredTask

Source/ThirdParty/WebRTC/5414/Include/base/task/deferred_sequenced_task_runner.h, строка 61 · prototype

```
base::DeferredSequencedTaskRunner::DeferredTask::DeferredTask()
```

Реализация для этой записи пока не установлена.

<a id="sym-1995472"></a>

## base::DeferredSequencedTaskRunner::DeferredTask::DeferredTask

Source/ThirdParty/WebRTC/5414/Include/base/task/deferred_sequenced_task_runner.h, строка 62 · prototype

```
base::DeferredSequencedTaskRunner::DeferredTask::DeferredTask(DeferredTask && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995473"></a>

## base::DeferredSequencedTaskRunner::DeferredTask::~DeferredTask

Source/ThirdParty/WebRTC/5414/Include/base/task/deferred_sequenced_task_runner.h, строка 63 · prototype

```
base::DeferredSequencedTaskRunner::DeferredTask::~DeferredTask()
```

Реализация для этой записи пока не установлена.

<a id="sym-1995474"></a>

## base::DeferredSequencedTaskRunner::DeferredTask::operator =

Source/ThirdParty/WebRTC/5414/Include/base/task/deferred_sequenced_task_runner.h, строка 64 · prototype

```
DeferredTask & base::DeferredSequencedTaskRunner::DeferredTask::operator =(DeferredTask && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995475"></a>

## base::DeferredSequencedTaskRunner::StartImpl

Source/ThirdParty/WebRTC/5414/Include/base/task/deferred_sequenced_task_runner.h, строка 76 · prototype

```
void base::DeferredSequencedTaskRunner::StartImpl()
```

Комментарий исходника

```
Both variants of Start() call into this.
```

<a id="sym-1995476"></a>

## base::DeferredSequencedTaskRunner::QueueDeferredTask

Source/ThirdParty/WebRTC/5414/Include/base/task/deferred_sequenced_task_runner.h, строка 79 · prototype

```
void base::DeferredSequencedTaskRunner::QueueDeferredTask(const Location & from_here,OnceClosure task,TimeDelta delay,bool is_non_nestable)
```

Комментарий исходника

```
Creates a |Task| object and adds it to |deferred_tasks_queue_|.
```

<a id="sym-1995477"></a>

## base::DeferredSequencedTaskRunner::GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/base/task/deferred_sequenced_task_runner.h, строка 88 · prototype

```
bool started_ base::DeferredSequencedTaskRunner::GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-609)

<a id="sym-1995478"></a>

## base::DeferredSequencedTaskRunner::GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/base/task/deferred_sequenced_task_runner.h, строка 89 · prototype

```
scoped_refptr<SequencedTaskRunner> target_task_runner_ base::DeferredSequencedTaskRunner::GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-609)

<a id="sym-1995479"></a>

## base::DeferredSequencedTaskRunner::GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/base/task/deferred_sequenced_task_runner.h, строка 90 · prototype

```
std::vector<DeferredTask> deferred_tasks_queue_ base::DeferredSequencedTaskRunner::GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-609)

<a id="sym-1995480"></a>

## base::DelayedTaskHandle::Delegate::~Delegate

Source/ThirdParty/WebRTC/5414/Include/base/task/delayed_task_handle.h, строка 22 · prototype

```
base::DelayedTaskHandle::Delegate::~Delegate()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1995481"></a>

## base::DelayedTaskHandle::Delegate::IsValid

Source/ThirdParty/WebRTC/5414/Include/base/task/delayed_task_handle.h, строка 25 · prototype

```
bool base::DelayedTaskHandle::Delegate::IsValid() const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1995482"></a>

## base::DelayedTaskHandle::Delegate::CancelTask

Source/ThirdParty/WebRTC/5414/Include/base/task/delayed_task_handle.h, строка 29 · prototype

```
void base::DelayedTaskHandle::Delegate::CancelTask()
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1995483"></a>

## base::DelayedTaskHandle::DelayedTaskHandle

Source/ThirdParty/WebRTC/5414/Include/base/task/delayed_task_handle.h, строка 33 · prototype

```
base::DelayedTaskHandle::DelayedTaskHandle()
```

Комментарий исходника

```
Construct a default, invalid, task handle.
```

<a id="sym-1995484"></a>

## base::DelayedTaskHandle::DelayedTaskHandle

Source/ThirdParty/WebRTC/5414/Include/base/task/delayed_task_handle.h, строка 36 · prototype

```
base::DelayedTaskHandle::DelayedTaskHandle(std::unique_ptr<Delegate> delegate)
```

Комментарий исходника

```
Construct a valid task handle with the specified |delegate|.
```

<a id="sym-1995485"></a>

## base::DelayedTaskHandle::~DelayedTaskHandle

Source/ThirdParty/WebRTC/5414/Include/base/task/delayed_task_handle.h, строка 38 · prototype

```
base::DelayedTaskHandle::~DelayedTaskHandle()
```

Реализация для этой записи пока не установлена.

<a id="sym-1995486"></a>

## base::DelayedTaskHandle::DelayedTaskHandle

Source/ThirdParty/WebRTC/5414/Include/base/task/delayed_task_handle.h, строка 40 · prototype

```
base::DelayedTaskHandle::DelayedTaskHandle(DelayedTaskHandle &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995487"></a>

## base::DelayedTaskHandle::operator =

Source/ThirdParty/WebRTC/5414/Include/base/task/delayed_task_handle.h, строка 41 · prototype

```
DelayedTaskHandle & base::DelayedTaskHandle::operator =(DelayedTaskHandle &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995488"></a>

## base::DelayedTaskHandle::IsValid

Source/ThirdParty/WebRTC/5414/Include/base/task/delayed_task_handle.h, строка 44 · prototype

```
bool base::DelayedTaskHandle::IsValid() const
```

Комментарий исходника

```
Returns true if the task handle is valid.
```

<a id="sym-1995489"></a>

## base::DelayedTaskHandle::CancelTask

Source/ThirdParty/WebRTC/5414/Include/base/task/delayed_task_handle.h, строка 47 · prototype

```
void base::DelayedTaskHandle::CancelTask()
```

Комментарий исходника

```
Cancels the task.
```

<a id="sym-1995490"></a>

## base::internal::LazyThreadPoolTaskRunner::CreateInternal

Source/ThirdParty/WebRTC/5414/Include/base/task/lazy_thread_pool_task_runner.h, строка 140 · function

```
LazyThreadPoolTaskRunner base::internal::LazyThreadPoolTaskRunner::CreateInternal(const TaskTraits & traits,SingleThreadTaskRunnerThreadMode thread_mode=SingleThreadTaskRunnerThreadMode::SHARED)
```

Возвращает результат LazyThreadPoolTaskRunner с аргументами traits, thread_mode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 140–145

```
144 Возвращает LazyThreadPoolTaskRunner(traits, thread_mode)
```

<a id="sym-1995491"></a>

## base::internal::LazyThreadPoolTaskRunner::Get

Source/ThirdParty/WebRTC/5414/Include/base/task/lazy_thread_pool_task_runner.h, строка 149 · prototype

```
scoped_refptr<TaskRunnerType> base::internal::LazyThreadPoolTaskRunner::Get()
```

Комментарий исходника

```
Returns the TaskRunner held by this instance. Creates it if it didn't
already exist. Thread-safe.
```

<a id="sym-1995492"></a>

## base::internal::LazyThreadPoolTaskRunner::LazyThreadPoolTaskRunner

Source/ThirdParty/WebRTC/5414/Include/base/task/lazy_thread_pool_task_runner.h, строка 152 · function

```
base::internal::LazyThreadPoolTaskRunner::LazyThreadPoolTaskRunner(const TaskTraits & traits,SingleThreadTaskRunnerThreadMode thread_mode=SingleThreadTaskRunnerThreadMode::SHARED)
```

AST · строки 152–156

```
156 Инициализирует — : traits_(traits), thread_mode_(thread_mode)
156 Пустое тело функции.
```

<a id="sym-1995493"></a>

## base::internal::LazyThreadPoolTaskRunner::Reset

Source/ThirdParty/WebRTC/5414/Include/base/task/lazy_thread_pool_task_runner.h, строка 159 · prototype

```
void base::internal::LazyThreadPoolTaskRunner::Reset()
```

Комментарий исходника

```
Releases the TaskRunner held by this instance.
```

<a id="sym-1995494"></a>

## base::internal::LazyThreadPoolTaskRunner::Create

Source/ThirdParty/WebRTC/5414/Include/base/task/lazy_thread_pool_task_runner.h, строка 162 · prototype

```
scoped_refptr<TaskRunnerType> base::internal::LazyThreadPoolTaskRunner::Create()
```

Комментарий исходника

```
Creates and returns a new TaskRunner.
```

<a id="sym-1995495"></a>

## base::internal::LazyThreadPoolTaskRunner::CreateRaw

Source/ThirdParty/WebRTC/5414/Include/base/task/lazy_thread_pool_task_runner.h, строка 168 · prototype

```
TaskRunnerType * base::internal::LazyThreadPoolTaskRunner::CreateRaw(void * void_self)
```

Комментарий исходника

```
Creates a new TaskRunner via Create(), adds an explicit ref to it, and
returns it raw. Used as an adapter for lazy instance helpers. Static and
takes |this| as an explicit param to match the void* signature of
GetOrCreateLazyPointer().
```

<a id="sym-1995496"></a>

## base::internal::ScopedLazyTaskRunnerListForTesting::ScopedLazyTaskRunnerListForTesting

Source/ThirdParty/WebRTC/5414/Include/base/task/lazy_thread_pool_task_runner.h, строка 195 · prototype

```
base::internal::ScopedLazyTaskRunnerListForTesting::ScopedLazyTaskRunnerListForTesting()
```

Вхождение вызова · строки 195–195

```
195 В теле другой функции вызывается ScopedLazyTaskRunnerListForTesting(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1995497"></a>

## base::internal::ScopedLazyTaskRunnerListForTesting::ScopedLazyTaskRunnerListForTesting

Source/ThirdParty/WebRTC/5414/Include/base/task/lazy_thread_pool_task_runner.h, строка 197 · prototype

```
base::internal::ScopedLazyTaskRunnerListForTesting::ScopedLazyTaskRunnerListForTesting(const ScopedLazyTaskRunnerListForTesting &)
```

Явное объявление · строки 197–197

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1995498"></a>

## base::internal::ScopedLazyTaskRunnerListForTesting::operator =

Source/ThirdParty/WebRTC/5414/Include/base/task/lazy_thread_pool_task_runner.h, строка 199 · prototype

```
ScopedLazyTaskRunnerListForTesting & base::internal::ScopedLazyTaskRunnerListForTesting::operator =(const ScopedLazyTaskRunnerListForTesting &)
```

Явное объявление · строки 199–199

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1995499"></a>

## base::internal::ScopedLazyTaskRunnerListForTesting::~ScopedLazyTaskRunnerListForTesting

Source/ThirdParty/WebRTC/5414/Include/base/task/lazy_thread_pool_task_runner.h, строка 202 · prototype

```
base::internal::ScopedLazyTaskRunnerListForTesting::~ScopedLazyTaskRunnerListForTesting()
```

Реализация для этой записи пока не установлена.

<a id="sym-1995500"></a>

## base::internal::ScopedLazyTaskRunnerListForTesting::AddCallback

Source/ThirdParty/WebRTC/5414/Include/base/task/lazy_thread_pool_task_runner.h, строка 213 · prototype

```
void base::internal::ScopedLazyTaskRunnerListForTesting::AddCallback(OnceClosure callback)
```

Комментарий исходника

```
Add |callback| to the list of callbacks to run on destruction.
```

<a id="sym-1995501"></a>

## base::internal::ScopedLazyTaskRunnerListForTesting::GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/base/task/lazy_thread_pool_task_runner.h, строка 218 · prototype

```
std::vector<OnceClosure> callbacks_ base::internal::ScopedLazyTaskRunnerListForTesting::GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-609)

Комментарий исходника

```
List of callbacks to run on destruction.
```

<a id="sym-1995502"></a>

## base::JobDelegate::JobDelegate

Source/ThirdParty/WebRTC/5414/Include/base/task/post_job.h, строка 35 · prototype

```
base::JobDelegate::JobDelegate(internal::JobTaskSource * task_source,internal::PooledTaskRunnerDelegate * pooled_task_runner_delegate)
```

Комментарий исходника

```
A JobDelegate is instantiated for each worker task that is run.
|task_source| is the task source whose worker task is running with this
delegate and |pooled_task_runner_delegate| is used by ShouldYield() to
check whether the pool wants this worker task to yield (null if this worker
should never yield -- e.g. when the main thread is a worker).
```

<a id="sym-1995503"></a>

## base::JobDelegate::JobDelegate

Source/ThirdParty/WebRTC/5414/Include/base/task/post_job.h, строка 38 · prototype

```
base::JobDelegate::JobDelegate(const JobDelegate &)
```

Явное объявление · строки 38–38

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1995504"></a>

## base::JobDelegate::operator =

Source/ThirdParty/WebRTC/5414/Include/base/task/post_job.h, строка 39 · prototype

```
JobDelegate & base::JobDelegate::operator =(const JobDelegate &)
```

Явное объявление · строки 39–39

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1995505"></a>

## base::JobDelegate::~JobDelegate

Source/ThirdParty/WebRTC/5414/Include/base/task/post_job.h, строка 41 · prototype

```
base::JobDelegate::~JobDelegate()
```

Реализация для этой записи пока не установлена.

<a id="sym-1995506"></a>

## base::JobDelegate::ShouldYield

Source/ThirdParty/WebRTC/5414/Include/base/task/post_job.h, строка 46 · prototype

```
bool base::JobDelegate::ShouldYield()
```

Комментарий исходника

```
Returns true if this thread *must* return from the worker task on the
current thread ASAP. Workers should periodically invoke ShouldYield (or
YieldIfNeeded()) as often as is reasonable.
```

<a id="sym-1995507"></a>

## base::JobDelegate::YieldIfNeeded

Source/ThirdParty/WebRTC/5414/Include/base/task/post_job.h, строка 53 · prototype

```
void base::JobDelegate::YieldIfNeeded()
```

Комментарий исходника

```
If ShouldYield(), this will pause the current thread (allowing it to be
replaced in the pool); no-ops otherwise. If it pauses, it will resume and
return from this call whenever higher priority work completes.
Prefer ShouldYield() over this (only use YieldIfNeeded() when unwinding
the stack is not possible).
```

<a id="sym-1995508"></a>

## base::JobDelegate::NotifyConcurrencyIncrease

Source/ThirdParty/WebRTC/5414/Include/base/task/post_job.h, строка 57 · prototype

```
void base::JobDelegate::NotifyConcurrencyIncrease()
```

Комментарий исходника

```
Notifies the scheduler that max concurrency was increased, and the number
of worker should be adjusted accordingly. See PostJob() for more details.
```

<a id="sym-1995509"></a>

## base::JobDelegate::GetTaskId

Source/ThirdParty/WebRTC/5414/Include/base/task/post_job.h, строка 62 · prototype

```
uint8_t base::JobDelegate::GetTaskId()
```

Комментарий исходника

```
Returns a task_id unique among threads currently running this job, such
that GetTaskId() < worker count. To achieve this, the same task_id may be
reused by a different thread after a worker_task returns.
```

<a id="sym-1995510"></a>

## base::JobDelegate::IsJoiningThread

Source/ThirdParty/WebRTC/5414/Include/base/task/post_job.h, строка 66 · function

```
bool base::JobDelegate::IsJoiningThread() const
```

Результат определяет оператор == для левого операнда pooled_task_runner_delegate_ и правого операнда nullptr.

AST · строки 66–68

```
67 Возвращает pooled_task_runner_delegate_ == nullptr
```

<a id="sym-1995511"></a>

## base::JobHandle::JobHandle

Source/ThirdParty/WebRTC/5414/Include/base/task/post_job.h, строка 89 · prototype

```
base::JobHandle::JobHandle()
```

Вхождение вызова · строки 89–89

```
89 В теле другой функции вызывается JobHandle(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1995512"></a>

## base::JobHandle::JobHandle

Source/ThirdParty/WebRTC/5414/Include/base/task/post_job.h, строка 91 · prototype

```
base::JobHandle::JobHandle(const JobHandle &)
```

Явное объявление · строки 91–91

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1995513"></a>

## base::JobHandle::operator =

Source/ThirdParty/WebRTC/5414/Include/base/task/post_job.h, строка 92 · prototype

```
JobHandle & base::JobHandle::operator =(const JobHandle &)
```

Явное объявление · строки 92–92

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1995514"></a>

## base::JobHandle::~JobHandle

Source/ThirdParty/WebRTC/5414/Include/base/task/post_job.h, строка 96 · prototype

```
base::JobHandle::~JobHandle()
```

Комментарий исходника

```
A job must either be joined, canceled or detached before the JobHandle is
destroyed.
```

<a id="sym-1995515"></a>

## base::JobHandle::JobHandle

Source/ThirdParty/WebRTC/5414/Include/base/task/post_job.h, строка 98 · prototype

```
base::JobHandle::JobHandle(JobHandle &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995516"></a>

## base::JobHandle::operator =

Source/ThirdParty/WebRTC/5414/Include/base/task/post_job.h, строка 99 · prototype

```
JobHandle & base::JobHandle::operator =(JobHandle &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995517"></a>

## base::JobHandle::operator bool

Source/ThirdParty/WebRTC/5414/Include/base/task/post_job.h, строка 102 · function

```
base::JobHandle::operator bool() const
```

Результат определяет оператор != для левого операнда task_source_ и правого операнда nullptr.

Границы Ctags · строки 102–102

```
102 Возвращает task_source_ != nullptr
```

<a id="sym-1995518"></a>

## base::JobHandle::IsActive

Source/ThirdParty/WebRTC/5414/Include/base/task/post_job.h, строка 105 · prototype

```
bool base::JobHandle::IsActive() const
```

Комментарий исходника

```
Returns true if there's any work pending or any worker running.
```

<a id="sym-1995519"></a>

## base::JobHandle::UpdatePriority

Source/ThirdParty/WebRTC/5414/Include/base/task/post_job.h, строка 108 · prototype

```
void base::JobHandle::UpdatePriority(TaskPriority new_priority)
```

Комментарий исходника

```
Update this Job's priority.
```

<a id="sym-1995520"></a>

## base::JobHandle::NotifyConcurrencyIncrease

Source/ThirdParty/WebRTC/5414/Include/base/task/post_job.h, строка 112 · prototype

```
void base::JobHandle::NotifyConcurrencyIncrease()
```

Комментарий исходника

```
Notifies the scheduler that max concurrency was increased, and the number
of workers should be adjusted accordingly. See PostJob() for more details.
```

<a id="sym-1995521"></a>

## base::JobHandle::Join

Source/ThirdParty/WebRTC/5414/Include/base/task/post_job.h, строка 119 · prototype

```
void base::JobHandle::Join()
```

Комментарий исходника

```
Contributes to the job on this thread. Doesn't return until all tasks have
completed and max concurrency becomes 0. This also promotes this Job's
priority to be at least as high as the calling thread's priority. When
called immediately, prefer CreateJob(...).Join() over PostJob(...).Join()
to avoid having too many workers scheduled for executing the workload.
```

<a id="sym-1995522"></a>

## base::JobHandle::Cancel

Source/ThirdParty/WebRTC/5414/Include/base/task/post_job.h, строка 123 · prototype

```
void base::JobHandle::Cancel()
```

Комментарий исходника

```
Forces all existing workers to yield ASAP. Waits until they have all
returned from the Job's callback before returning.
```

<a id="sym-1995523"></a>

## base::JobHandle::CancelAndDetach

Source/ThirdParty/WebRTC/5414/Include/base/task/post_job.h, строка 128 · prototype

```
void base::JobHandle::CancelAndDetach()
```

Комментарий исходника

```
Forces all existing workers to yield ASAP but doesn’t wait for them.
Warning, this is dangerous if the Job's callback is bound to or has access
to state which may be deleted after this call.
```

<a id="sym-1995524"></a>

## base::JobHandle::Detach

Source/ThirdParty/WebRTC/5414/Include/base/task/post_job.h, строка 131 · prototype

```
void base::JobHandle::Detach()
```

Комментарий исходника

```
Can be invoked before ~JobHandle() to avoid waiting on the job completing.
```

<a id="sym-1995525"></a>

## base::JobHandle::JobHandle

Source/ThirdParty/WebRTC/5414/Include/base/task/post_job.h, строка 136 · prototype

```
base::JobHandle::JobHandle(scoped_refptr<internal::JobTaskSource> task_source)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995526"></a>

## base::PostJob

Source/ThirdParty/WebRTC/5414/Include/base/task/post_job.h, строка 195 · prototype

```
JobHandle BASE_EXPORT base::PostJob(const Location & from_here,const TaskTraits & traits,RepeatingCallback<void (JobDelegate *)> worker_task,MaxConcurrencyCallback max_concurrency_callback)
```

Комментарий исходника

```
Posts a repeating |worker_task| with specific |traits| to run in parallel on
base::ThreadPool.
Returns a JobHandle associated with the Job, which can be joined, canceled or
detached.
ThreadPool APIs, including PostJob() and methods of the returned JobHandle,
must never be called while holding a lock that could be acquired by
|worker_task| or |max_concurrency_callback| -- that could result in a
deadlock. This is because [1] |max_concurrency_callback| may be invoked while
holding internal ThreadPool lock (A), hence |max_concurrency_callback| can
only use a lock (B) if that lock is *never* held while calling back into a
ThreadPool entry point from any thread (A=>B/B=>A deadlock) and [2]
|worker_task| or |max_concurrency_callback| is invoked synchronously from
JobHandle::Join() (A=>JobHandle::Join()=>A deadlock).
To avoid scheduling overhead, |worker_task| should do as much work as
possible in a loop when invoked, and JobDelegate::ShouldYield() should be
periodically invoked to conditionally exit and let the scheduler prioritize
work.

A canonical implementation of |worker_task| looks like:
void WorkerTask(JobDelegate* job_delegate) {
while (!job_delegate->ShouldYield()) {
auto work_item = worker_queue.TakeWorkItem(); // Smallest unit of work.
if (!work_item)
return:
ProcessWork(work_item);
}
}

|max_concurrency_callback| controls the maximum number of threads calling
|worker_task| concurrently. |worker_task| is only invoked if the number of
threads previously running |worker_task| was less than the value returned by
|max_concurrency_callback|. In general, |max_concurrency_callback| should
return the latest number of incomplete work items (smallest unit of work)
left to processed. JobHandle/JobDelegate::NotifyConcurrencyIncrease() *must*
be invoked shortly after |max_concurrency_callback| starts returning a value
larger than previously returned values. This usually happens when new work
items are added and the API user wants additional threads to invoke
|worker_task| concurrently. The callbacks may be called concurrently on any
thread until the job is complete. If the job handle is detached, the
callbacks may still be called, so they must not access global state that
could be destroyed.

|traits| requirements:
- base::ThreadPolicy must be specified if the priority of the task runner
will ever be increased from BEST_EFFORT.
```

<a id="sym-1995527"></a>

## base::CreateJob

Source/ThirdParty/WebRTC/5414/Include/base/task/post_job.h, строка 205 · prototype

```
JobHandle BASE_EXPORT base::CreateJob(const Location & from_here,const TaskTraits & traits,RepeatingCallback<void (JobDelegate *)> worker_task,MaxConcurrencyCallback max_concurrency_callback)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995528"></a>

## base::internal::ReturnAsParamAdapter

Source/ThirdParty/WebRTC/5414/Include/base/task/post_task_and_reply_with_result_internal.h, строка 21 · function

```
void base::internal::ReturnAsParamAdapter(OnceCallback<ReturnType ()> func,std::unique_ptr<ReturnType> * result)
```

AST · строки 21–24

```
23 Вызывает result->reset(new ReturnType(std::move(func).Run()))
```

<a id="sym-1995529"></a>

## base::internal::ReplyAdapter

Source/ThirdParty/WebRTC/5414/Include/base/task/post_task_and_reply_with_result_internal.h, строка 28 · function

```
void base::internal::ReplyAdapter(OnceCallback<void (ReplyArgType)> callback,std::unique_ptr<TaskReturnType> * result)
```

AST · строки 28–32

```
30 Вызывает DCHECK(result->get())
31 Вызывает std::move(callback).Run(std::move(**result))
```

<a id="sym-1995530"></a>

## base::internal::ScopedSetTaskPriorityForCurrentThread::ScopedSetTaskPriorityForCurrentThread

Source/ThirdParty/WebRTC/5414/Include/base/task/scoped_set_task_priority_for_current_thread.h, строка 18 · prototype

```
base::internal::ScopedSetTaskPriorityForCurrentThread::ScopedSetTaskPriorityForCurrentThread(TaskPriority priority)
```

Комментарий исходника

```
Within the scope of this object, GetTaskPriorityForCurrentThread() will
return |priority|.
```

<a id="sym-1995531"></a>

## base::internal::ScopedSetTaskPriorityForCurrentThread::ScopedSetTaskPriorityForCurrentThread

Source/ThirdParty/WebRTC/5414/Include/base/task/scoped_set_task_priority_for_current_thread.h, строка 20 · prototype

```
base::internal::ScopedSetTaskPriorityForCurrentThread::ScopedSetTaskPriorityForCurrentThread(const ScopedSetTaskPriorityForCurrentThread &)
```

Явное объявление · строки 20–20

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1995532"></a>

## base::internal::ScopedSetTaskPriorityForCurrentThread::operator =

Source/ThirdParty/WebRTC/5414/Include/base/task/scoped_set_task_priority_for_current_thread.h, строка 22 · prototype

```
ScopedSetTaskPriorityForCurrentThread & base::internal::ScopedSetTaskPriorityForCurrentThread::operator =(const ScopedSetTaskPriorityForCurrentThread &)
```

Явное объявление · строки 22–22

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1995533"></a>

## base::internal::ScopedSetTaskPriorityForCurrentThread::~ScopedSetTaskPriorityForCurrentThread

Source/ThirdParty/WebRTC/5414/Include/base/task/scoped_set_task_priority_for_current_thread.h, строка 25 · prototype

```
base::internal::ScopedSetTaskPriorityForCurrentThread::~ScopedSetTaskPriorityForCurrentThread()
```

Реализация для этой записи пока не установлена.

<a id="sym-1995534"></a>

## base::internal::GetTaskPriorityForCurrentThread

Source/ThirdParty/WebRTC/5414/Include/base/task/scoped_set_task_priority_for_current_thread.h, строка 33 · prototype

```
BASE_EXPORT TaskPriority base::internal::GetTaskPriorityForCurrentThread()
```

Комментарий исходника

```
Returns the priority of the task running on the current thread,
or TaskPriority::USER_BLOCKING by default if none.
```

<a id="sym-1995535"></a>

## base::sequence_manager::internal::AssociatedThreadId::AssociatedThreadId

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/associated_thread_id.h, строка 30 · prototype

```
base::sequence_manager::internal::AssociatedThreadId::AssociatedThreadId()
```

Вхождение вызова · строки 30–30

```
30 В теле другой функции вызывается AssociatedThreadId(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1995536"></a>

## base::sequence_manager::internal::AssociatedThreadId::THREAD_CHECKER

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/associated_thread_id.h, строка 33 · prototype

```
base::sequence_manager::internal::AssociatedThreadId::THREAD_CHECKER(thread_checker)
```

[Одноимённые определения макроса](macros.md#macro-1873)

Комментарий исходника

```
TODO(eseckler): Replace thread_checker with sequence_checker everywhere.
```

<a id="sym-1995537"></a>

## base::sequence_manager::internal::AssociatedThreadId::SEQUENCE_CHECKER

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/associated_thread_id.h, строка 34 · prototype

```
base::sequence_manager::internal::AssociatedThreadId::SEQUENCE_CHECKER(sequence_checker)
```

[Одноимённые определения макроса](macros.md#macro-1776)

<a id="sym-1995538"></a>

## base::sequence_manager::internal::AssociatedThreadId::CreateUnbound

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/associated_thread_id.h, строка 36 · function

```
scoped_refptr<AssociatedThreadId> base::sequence_manager::internal::AssociatedThreadId::CreateUnbound()
```

AST · строки 36–38

```
37 Возвращает MakeRefCounted<AssociatedThreadId>()
```

<a id="sym-1995539"></a>

## base::sequence_manager::internal::AssociatedThreadId::CreateBound

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/associated_thread_id.h, строка 40 · function

```
scoped_refptr<AssociatedThreadId> base::sequence_manager::internal::AssociatedThreadId::CreateBound()
```

AST · строки 40–44

```
41 Объявляет — auto associated_thread = MakeRefCounted<AssociatedThreadId>();
42 Вызывает associated_thread->BindToCurrentThread()
43 Возвращает associated_thread
```

<a id="sym-1995540"></a>

## base::sequence_manager::internal::AssociatedThreadId::BindToCurrentThread

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/associated_thread_id.h, строка 51 · prototype

```
void base::sequence_manager::internal::AssociatedThreadId::BindToCurrentThread()
```

Комментарий исходника

```
Rebind the associated thread to the current thread. This allows creating
the SequenceManager and TaskQueues on a different thread/sequence than the
one it will manage.

Can only be called once.
```

<a id="sym-1995541"></a>

## base::sequence_manager::internal::AssociatedThreadId::GetBoundThreadId

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/associated_thread_id.h, строка 62 · function

```
absl::optional<PlatformThreadId> base::sequence_manager::internal::AssociatedThreadId::GetBoundThreadId() const
```

AST · строки 62–69

```
63 Объявляет — auto thread_id = thread_id_.load(std::memory_order_acquire);
64 Если (thread_id == kInvalidThreadId)
65   Возвращает absl::nullopt
66 Иначе
67   Возвращает thread_id
```

<a id="sym-1995542"></a>

## base::sequence_manager::internal::AssociatedThreadId::IsBound

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/associated_thread_id.h, строка 79 · function

```
bool base::sequence_manager::internal::AssociatedThreadId::IsBound() const
```

AST · строки 79–81

```
80 Возвращает thread_id_.load(std::memory_order_acquire) != kInvalidThreadId
```

<a id="sym-1995543"></a>

## base::sequence_manager::internal::AssociatedThreadId::IsBoundToCurrentThread

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/associated_thread_id.h, строка 92 · function

```
bool base::sequence_manager::internal::AssociatedThreadId::IsBoundToCurrentThread() const
```

AST · строки 92–95

```
93 Возвращает thread_id_.load(std::memory_order_relaxed) == PlatformThread::CurrentId()
```

<a id="sym-1995544"></a>

## base::sequence_manager::internal::AssociatedThreadId::~AssociatedThreadId

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/associated_thread_id.h, строка 102 · prototype

```
base::sequence_manager::internal::AssociatedThreadId::~AssociatedThreadId()
```

Реализация для этой записи пока не установлена.

<a id="sym-1995545"></a>

## base::sequence_manager::internal::AtomicFlagSet::AtomicFlagSet

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/atomic_flag_set.h, строка 31 · prototype

```
base::sequence_manager::internal::AtomicFlagSet::AtomicFlagSet(scoped_refptr<const AssociatedThreadId> associated_thread)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995546"></a>

## base::sequence_manager::internal::AtomicFlagSet::AtomicFlagSet

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/atomic_flag_set.h, строка 33 · prototype

```
base::sequence_manager::internal::AtomicFlagSet::AtomicFlagSet(const AtomicFlagSet &)
```

Явное объявление · строки 33–33

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1995547"></a>

## base::sequence_manager::internal::AtomicFlagSet::operator =

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/atomic_flag_set.h, строка 34 · prototype

```
AtomicFlagSet & base::sequence_manager::internal::AtomicFlagSet::operator =(const AtomicFlagSet &)
```

Явное объявление · строки 34–34

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1995548"></a>

## base::sequence_manager::internal::AtomicFlagSet::~AtomicFlagSet

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/atomic_flag_set.h, строка 36 · prototype

```
base::sequence_manager::internal::AtomicFlagSet::~AtomicFlagSet()
```

Комментарий исходника

```
AtomicFlags need to be released (or deleted) before this can be deleted.
```

<a id="sym-1995549"></a>

## base::sequence_manager::internal::AtomicFlagSet::AtomicFlag::AtomicFlag

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/atomic_flag_set.h, строка 42 · prototype

```
base::sequence_manager::internal::AtomicFlagSet::AtomicFlag::AtomicFlag()
```

Вхождение вызова · строки 42–42

```
42 В теле другой функции вызывается AtomicFlag(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1995550"></a>

## base::sequence_manager::internal::AtomicFlagSet::AtomicFlag::~AtomicFlag

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/atomic_flag_set.h, строка 45 · prototype

```
base::sequence_manager::internal::AtomicFlagSet::AtomicFlag::~AtomicFlag()
```

Комментарий исходника

```
Automatically releases the AtomicFlag.
```

<a id="sym-1995551"></a>

## base::sequence_manager::internal::AtomicFlagSet::AtomicFlag::AtomicFlag

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/atomic_flag_set.h, строка 47 · prototype

```
base::sequence_manager::internal::AtomicFlagSet::AtomicFlag::AtomicFlag(const AtomicFlag &)
```

Явное объявление · строки 47–47

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1995552"></a>

## base::sequence_manager::internal::AtomicFlagSet::AtomicFlag::AtomicFlag

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/atomic_flag_set.h, строка 48 · prototype

```
base::sequence_manager::internal::AtomicFlagSet::AtomicFlag::AtomicFlag(AtomicFlag && other)
```

Вхождение вызова · строки 48–48

```
48 В теле другой функции вызывается AtomicFlag(AtomicFlag&& other). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1995553"></a>

## base::sequence_manager::internal::AtomicFlagSet::AtomicFlag::SetActive

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/atomic_flag_set.h, строка 59 · prototype

```
void base::sequence_manager::internal::AtomicFlagSet::AtomicFlag::SetActive(bool active)
```

Комментарий исходника

```
Can be called on any thread. Marks whether the flag is active or not,
which controls whether RunActiveCallbacks() will fire the associated
callback or not. In the absence of external synchronization, the value
set by this call might not immediately be visible to a thread calling
RunActiveCallbacks(); the only guarantee is that a value set by this will
eventually be visible to other threads due to cache coherency. Release /
acquire semantics are used on the underlying atomic operations so if
RunActiveCallbacks sees the value set by a call to SetActive(), it will
also see the memory changes that happened prior to that SetActive() call.
```

<a id="sym-1995554"></a>

## base::sequence_manager::internal::AtomicFlagSet::AtomicFlag::ReleaseAtomicFlag

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/atomic_flag_set.h, строка 63 · prototype

```
void base::sequence_manager::internal::AtomicFlagSet::AtomicFlag::ReleaseAtomicFlag()
```

Комментарий исходника

```
Releases the flag. Must be called on the associated thread. SetActive
can't be called after this.
```

<a id="sym-1995555"></a>

## base::sequence_manager::internal::AtomicFlagSet::AtomicFlag::AtomicFlag

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/atomic_flag_set.h, строка 68 · prototype

```
base::sequence_manager::internal::AtomicFlagSet::AtomicFlag::AtomicFlag(AtomicFlagSet * outer,Group * element,size_t flag_bit)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995556"></a>

## base::sequence_manager::internal::AtomicFlagSet::AddFlag

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/atomic_flag_set.h, строка 78 · prototype

```
AtomicFlag base::sequence_manager::internal::AtomicFlagSet::AddFlag(RepeatingClosure callback)
```

Комментарий исходника

```
Adds a new flag to the set. The |callback| will be fired by
RunActiveCallbacks if the flag is active. Must be called on the associated
thread.
```

<a id="sym-1995557"></a>

## base::sequence_manager::internal::AtomicFlagSet::RunActiveCallbacks

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/atomic_flag_set.h, строка 82 · prototype

```
void base::sequence_manager::internal::AtomicFlagSet::RunActiveCallbacks() const
```

Комментарий исходника

```
Runs the registered callback for all flags marked as active and atomically
resets all flags to inactive. Must be called on the associated thread.
```

<a id="sym-1995558"></a>

## base::sequence_manager::internal::AtomicFlagSet::GetAllocListForTesting

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/atomic_flag_set.h, строка 85 · function

```
Group * base::sequence_manager::internal::AtomicFlagSet::GetAllocListForTesting() const
```

Возвращает результат alloc_list_head_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–85

```
85 Возвращает alloc_list_head_.get()
```

<a id="sym-1995559"></a>

## base::sequence_manager::internal::AtomicFlagSet::GetPartiallyFreeListForTesting

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/atomic_flag_set.h, строка 87 · function

```
Group * base::sequence_manager::internal::AtomicFlagSet::GetPartiallyFreeListForTesting() const
```

AST · строки 87–89

```
88 Возвращает partially_free_list_head_
```

<a id="sym-1995560"></a>

## base::sequence_manager::internal::AtomicFlagSet::Group::Group

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/atomic_flag_set.h, строка 94 · prototype

```
base::sequence_manager::internal::AtomicFlagSet::Group::Group()
```

Вхождение вызова · строки 94–94

```
94 В теле другой функции вызывается Group(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1995561"></a>

## base::sequence_manager::internal::AtomicFlagSet::Group::Group

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/atomic_flag_set.h, строка 95 · prototype

```
base::sequence_manager::internal::AtomicFlagSet::Group::Group(const Group &)
```

Явное объявление · строки 95–95

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1995562"></a>

## base::sequence_manager::internal::AtomicFlagSet::Group::operator =

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/atomic_flag_set.h, строка 96 · prototype

```
Group & base::sequence_manager::internal::AtomicFlagSet::Group::operator =(const Group &)
```

Явное объявление · строки 96–96

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1995563"></a>

## base::sequence_manager::internal::AtomicFlagSet::Group::~Group

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/atomic_flag_set.h, строка 97 · prototype

```
base::sequence_manager::internal::AtomicFlagSet::Group::~Group()
```

Реализация для этой записи пока не установлена.

<a id="sym-1995564"></a>

## base::sequence_manager::internal::AtomicFlagSet::Group::IsFull

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/atomic_flag_set.h, строка 109 · prototype

```
bool base::sequence_manager::internal::AtomicFlagSet::Group::IsFull() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1995565"></a>

## base::sequence_manager::internal::AtomicFlagSet::Group::IsEmpty

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/atomic_flag_set.h, строка 111 · prototype

```
bool base::sequence_manager::internal::AtomicFlagSet::Group::IsEmpty() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1995566"></a>

## base::sequence_manager::internal::AtomicFlagSet::Group::FindFirstUnallocatedFlag

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/atomic_flag_set.h, строка 115 · prototype

```
int base::sequence_manager::internal::AtomicFlagSet::Group::FindFirstUnallocatedFlag() const
```

Комментарий исходника

```
Returns the index of the first unallocated flag. Must not be called when
all flags are set.
```

<a id="sym-1995567"></a>

## base::sequence_manager::internal::AtomicFlagSet::Group::IndexOfFirstFlagSet

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/atomic_flag_set.h, строка 119 · prototype

```
int base::sequence_manager::internal::AtomicFlagSet::Group::IndexOfFirstFlagSet(size_t flag)
```

Комментарий исходника

```
Computes the index of the |flag_callbacks| based on the number of leading
zero bits in |flag|.
```

<a id="sym-1995568"></a>

## base::sequence_manager::internal::AtomicFlagSet::AddToAllocList

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/atomic_flag_set.h, строка 123 · prototype

```
void base::sequence_manager::internal::AtomicFlagSet::AddToAllocList(std::unique_ptr<Group> element)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995569"></a>

## base::sequence_manager::internal::AtomicFlagSet::RemoveFromAllocList

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/atomic_flag_set.h, строка 126 · prototype

```
void base::sequence_manager::internal::AtomicFlagSet::RemoveFromAllocList(Group * element)
```

Комментарий исходника

```
This deletes |element|.
```

<a id="sym-1995570"></a>

## base::sequence_manager::internal::AtomicFlagSet::AddToPartiallyFreeList

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/atomic_flag_set.h, строка 128 · prototype

```
void base::sequence_manager::internal::AtomicFlagSet::AddToPartiallyFreeList(Group * element)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995571"></a>

## base::sequence_manager::internal::AtomicFlagSet::RemoveFromPartiallyFreeList

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/atomic_flag_set.h, строка 131 · prototype

```
void base::sequence_manager::internal::AtomicFlagSet::RemoveFromPartiallyFreeList(Group * element)
```

Комментарий исходника

```
This does not delete |element|.
```

<a id="sym-1995572"></a>

## base::sequence_manager::internal::DelayedTaskHandleDelegate::DelayedTaskHandleDelegate

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/delayed_task_handle_delegate.h, строка 22 · prototype

```
base::sequence_manager::internal::DelayedTaskHandleDelegate::DelayedTaskHandleDelegate(TaskQueueImpl * outer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995573"></a>

## base::sequence_manager::internal::DelayedTaskHandleDelegate::DelayedTaskHandleDelegate

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/delayed_task_handle_delegate.h, строка 24 · prototype

```
base::sequence_manager::internal::DelayedTaskHandleDelegate::DelayedTaskHandleDelegate(const DelayedTaskHandleDelegate &)
```

Явное объявление · строки 24–24

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1995574"></a>

## base::sequence_manager::internal::DelayedTaskHandleDelegate::operator =

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/delayed_task_handle_delegate.h, строка 25 · prototype

```
DelayedTaskHandleDelegate & base::sequence_manager::internal::DelayedTaskHandleDelegate::operator =(const DelayedTaskHandleDelegate &)
```

Явное объявление · строки 25–25

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1995575"></a>

## base::sequence_manager::internal::DelayedTaskHandleDelegate::AsWeakPtr

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/delayed_task_handle_delegate.h, строка 30 · prototype

```
WeakPtr<DelayedTaskHandleDelegate> base::sequence_manager::internal::DelayedTaskHandleDelegate::AsWeakPtr()
```

Реализация для этой записи пока не установлена.

<a id="sym-1995576"></a>

## base::sequence_manager::internal::DelayedTaskHandleDelegate::IsValid

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/delayed_task_handle_delegate.h, строка 33 · prototype

```
bool base::sequence_manager::internal::DelayedTaskHandleDelegate::IsValid() const
```

Комментарий исходника

```
DelayedTaskHandle::Delegate:
```

<a id="sym-1995577"></a>

## base::sequence_manager::internal::DelayedTaskHandleDelegate::CancelTask

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/delayed_task_handle_delegate.h, строка 34 · prototype

```
void base::sequence_manager::internal::DelayedTaskHandleDelegate::CancelTask()
```

Реализация для этой записи пока не установлена.

<a id="sym-1995578"></a>

## base::sequence_manager::internal::DelayedTaskHandleDelegate::SetHeapHandle

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/delayed_task_handle_delegate.h, строка 36 · prototype

```
void base::sequence_manager::internal::DelayedTaskHandleDelegate::SetHeapHandle(HeapHandle heap_handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995579"></a>

## base::sequence_manager::internal::DelayedTaskHandleDelegate::ClearHeapHandle

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/delayed_task_handle_delegate.h, строка 37 · prototype

```
void base::sequence_manager::internal::DelayedTaskHandleDelegate::ClearHeapHandle()
```

Реализация для этой записи пока не установлена.

<a id="sym-1995580"></a>

## base::sequence_manager::internal::DelayedTaskHandleDelegate::GetHeapHandle

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/delayed_task_handle_delegate.h, строка 38 · prototype

```
HeapHandle base::sequence_manager::internal::DelayedTaskHandleDelegate::GetHeapHandle()
```

Реализация для этой записи пока не установлена.

<a id="sym-1995581"></a>

## base::sequence_manager::internal::DelayedTaskHandleDelegate::WillRunTask

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/delayed_task_handle_delegate.h, строка 41 · prototype

```
void base::sequence_manager::internal::DelayedTaskHandleDelegate::WillRunTask()
```

Комментарий исходника

```
Indicates that this task will be executed. This will invalidate the handle.
```

<a id="sym-1995582"></a>

## base::sequence_manager::internal::DelayedTaskHandleDelegate::GUARDED_BY_CONTEXT

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/delayed_task_handle_delegate.h, строка 46 · prototype

```
const raw_ptr<TaskQueueImpl,DanglingUntriaged> outer_ base::sequence_manager::internal::DelayedTaskHandleDelegate::GUARDED_BY_CONTEXT(sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-610)

<a id="sym-1995583"></a>

## base::sequence_manager::internal::DelayedTaskHandleDelegate::GUARDED_BY_CONTEXT

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/delayed_task_handle_delegate.h, строка 50 · prototype

```
HeapHandle heap_handle_ base::sequence_manager::internal::DelayedTaskHandleDelegate::GUARDED_BY_CONTEXT(sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-610)

Комментарий исходника

```
The HeapHandle to the task, if the task is in the DelayedIncomingQueue,
invalid otherwise.
```

<a id="sym-1995584"></a>

## base::sequence_manager::internal::DelayedTaskHandleDelegate::SEQUENCE_CHECKER

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/delayed_task_handle_delegate.h, строка 52 · prototype

```
base::sequence_manager::internal::DelayedTaskHandleDelegate::SEQUENCE_CHECKER(sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1776)

<a id="sym-1995585"></a>

## base::sequence_manager::internal::DelayedTaskHandleDelegate::GUARDED_BY_CONTEXT

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/delayed_task_handle_delegate.h, строка 57 · function

```
WeakPtrFactory<DelayedTaskHandleDelegate> weak_ptr_factory_ base::sequence_manager::internal::DelayedTaskHandleDelegate::GUARDED_BY_CONTEXT(sequence_checker_)
```

Текст тела в диапазоне Ctags · строки 57–57

```
57 Строка реализации — this
```

<a id="sym-1995586"></a>

## base::sequence_manager::EnqueueOrder::EnqueueOrder

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/enqueue_order.h, строка 23 · function

```
base::sequence_manager::EnqueueOrder::EnqueueOrder()
```

AST · строки 23–23

```
23 Инициализирует — : value_(kNone)
23 Пустое тело функции.
```

<a id="sym-1995587"></a>

## base::sequence_manager::EnqueueOrder::~EnqueueOrder

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/enqueue_order.h, строка 24 · prototype

```
base::sequence_manager::EnqueueOrder::~EnqueueOrder()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1995588"></a>

## base::sequence_manager::EnqueueOrder::none

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/enqueue_order.h, строка 26 · function

```
EnqueueOrder base::sequence_manager::EnqueueOrder::none()
```

Возвращает результат EnqueueOrder с аргументами kNone. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–26

```
26 Возвращает EnqueueOrder(kNone)
```

<a id="sym-1995589"></a>

## base::sequence_manager::EnqueueOrder::blocking_fence

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/enqueue_order.h, строка 27 · function

```
EnqueueOrder base::sequence_manager::EnqueueOrder::blocking_fence()
```

Возвращает результат EnqueueOrder с аргументами kBlockingFence. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает EnqueueOrder(kBlockingFence)
```

<a id="sym-1995590"></a>

## base::sequence_manager::EnqueueOrder::max

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/enqueue_order.h, строка 30 · function

```
EnqueueOrder base::sequence_manager::EnqueueOrder::max()
```

AST · строки 30–32

```
31 Возвращает EnqueueOrder(std::numeric_limits<uint64_t>::max())
```

<a id="sym-1995591"></a>

## base::sequence_manager::EnqueueOrder::operator uint64_t

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/enqueue_order.h, строка 36 · function

```
base::sequence_manager::EnqueueOrder::operator uint64_t() const
```

Границы Ctags · строки 36–36

```
36 Возвращает value_
```

<a id="sym-1995592"></a>

## base::sequence_manager::EnqueueOrder::FromIntForTesting

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/enqueue_order.h, строка 38 · function

```
EnqueueOrder base::sequence_manager::EnqueueOrder::FromIntForTesting(uint64_t value)
```

Возвращает результат EnqueueOrder с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–40

```
39 Возвращает EnqueueOrder(value)
```

<a id="sym-1995593"></a>

## base::sequence_manager::EnqueueOrder::EnqueueOrder

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/enqueue_order.h, строка 47 · function

```
base::sequence_manager::EnqueueOrder::EnqueueOrder(uint64_t value)
```

AST · строки 47–47

```
47 Инициализирует — : value_(value)
47 Пустое тело функции.
```

<a id="sym-1995594"></a>

## base::sequence_manager::internal::EnqueueOrderGenerator::EnqueueOrderGenerator

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/enqueue_order_generator.h, строка 23 · prototype

```
base::sequence_manager::internal::EnqueueOrderGenerator::EnqueueOrderGenerator()
```

Вхождение вызова · строки 23–23

```
23 В теле другой функции вызывается EnqueueOrderGenerator(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1995595"></a>

## base::sequence_manager::internal::EnqueueOrderGenerator::EnqueueOrderGenerator

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/enqueue_order_generator.h, строка 24 · prototype

```
base::sequence_manager::internal::EnqueueOrderGenerator::EnqueueOrderGenerator(const EnqueueOrderGenerator &)
```

Явное объявление · строки 24–24

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1995596"></a>

## base::sequence_manager::internal::EnqueueOrderGenerator::operator =

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/enqueue_order_generator.h, строка 25 · prototype

```
EnqueueOrderGenerator & base::sequence_manager::internal::EnqueueOrderGenerator::operator =(const EnqueueOrderGenerator &)
```

Явное объявление · строки 25–25

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1995597"></a>

## base::sequence_manager::internal::EnqueueOrderGenerator::~EnqueueOrderGenerator

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/enqueue_order_generator.h, строка 26 · prototype

```
base::sequence_manager::internal::EnqueueOrderGenerator::~EnqueueOrderGenerator()
```

Реализация для этой записи пока не установлена.

<a id="sym-1995598"></a>

## base::sequence_manager::internal::EnqueueOrderGenerator::GenerateNext

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/enqueue_order_generator.h, строка 29 · function

```
EnqueueOrder base::sequence_manager::internal::EnqueueOrderGenerator::GenerateNext()
```

AST · строки 29–32

```
30 Возвращает EnqueueOrder(std::atomic_fetch_add_explicit( &counter_, uint64_t(1), std::memory_order_relaxed))
```

<a id="sym-1995599"></a>

## base::sequence_manager::internal::Fence::Fence

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/fence.h, строка 32 · prototype

```
base::sequence_manager::internal::Fence::Fence(const TaskOrder & task_order)
```

Комментарий исходника

```
Creates a `Fence` with the same `TaskOrder` as `task_order`, which is
useful for creating a fence relative to a particular `Task`.
`task_order.enqueue_order()` must be "set", i.e. it cannot be
`EnqueueOrder::none()`.
```

<a id="sym-1995600"></a>

## base::sequence_manager::internal::Fence::Fence

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/fence.h, строка 33 · prototype

```
base::sequence_manager::internal::Fence::Fence(const Fence & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995601"></a>

## base::sequence_manager::internal::Fence::operator =

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/fence.h, строка 34 · prototype

```
Fence & base::sequence_manager::internal::Fence::operator =(const Fence & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995602"></a>

## base::sequence_manager::internal::Fence::~Fence

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/fence.h, строка 35 · prototype

```
base::sequence_manager::internal::Fence::~Fence()
```

Реализация для этой записи пока не установлена.

<a id="sym-1995603"></a>

## base::sequence_manager::internal::Fence::BlockingFence

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/fence.h, строка 39 · prototype

```
Fence base::sequence_manager::internal::Fence::BlockingFence()
```

Комментарий исходника

```
Creates a blocking fence which has a `TaskOrder` that is less than that of
all tasks.
```

<a id="sym-1995604"></a>

## base::sequence_manager::internal::Fence::task_order

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/fence.h, строка 41 · function

```
const TaskOrder & base::sequence_manager::internal::Fence::task_order() const
```

Границы Ctags · строки 41–41

```
41 Возвращает task_order_
```

<a id="sym-1995605"></a>

## base::sequence_manager::internal::Fence::IsBlockingFence

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/fence.h, строка 44 · function

```
bool base::sequence_manager::internal::Fence::IsBlockingFence() const
```

AST · строки 44–46

```
45 Возвращает task_order_.enqueue_order() == EnqueueOrder::blocking_fence()
```

<a id="sym-1995606"></a>

## base::sequence_manager::internal::Fence::Fence

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/fence.h, строка 51 · prototype

```
base::sequence_manager::internal::Fence::Fence(EnqueueOrder enqueue_order,TimeTicks delayed_run_time,int sequence_num)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995607"></a>

## base::sequence_manager::internal::Fence::CreateWithEnqueueOrder

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/fence.h, строка 57 · prototype

```
Fence base::sequence_manager::internal::Fence::CreateWithEnqueueOrder(EnqueueOrder enqueue_order)
```

Комментарий исходника

```
Creates a `Fence` with `enqueue_order` and a null delayed run time.
`enqueue_order` cannot be EnqueueOrder::none().
```

<a id="sym-1995608"></a>

## base::sequence_manager::HierarchicalTimingWheelHandle::HierarchicalTimingWheelHandle

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/hierarchical_timing_wheel.h, строка 29 · prototype

```
base::sequence_manager::HierarchicalTimingWheelHandle::HierarchicalTimingWheelHandle()
```

Реализация для этой записи пока не установлена.

<a id="sym-1995609"></a>

## base::sequence_manager::HierarchicalTimingWheelHandle::HierarchicalTimingWheelHandle

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/hierarchical_timing_wheel.h, строка 31 · prototype

```
base::sequence_manager::HierarchicalTimingWheelHandle::HierarchicalTimingWheelHandle(const HierarchicalTimingWheelHandle & other)
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1995610"></a>

## base::sequence_manager::HierarchicalTimingWheelHandle::HierarchicalTimingWheelHandle

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/hierarchical_timing_wheel.h, строка 33 · prototype

```
base::sequence_manager::HierarchicalTimingWheelHandle::HierarchicalTimingWheelHandle(HierarchicalTimingWheelHandle && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995611"></a>

## base::sequence_manager::HierarchicalTimingWheelHandle::operator =

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/hierarchical_timing_wheel.h, строка 35 · prototype

```
HierarchicalTimingWheelHandle & base::sequence_manager::HierarchicalTimingWheelHandle::operator =(const HierarchicalTimingWheelHandle & other)
```

Явное объявление · строки 35–35

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1995612"></a>

## base::sequence_manager::HierarchicalTimingWheelHandle::operator =

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/hierarchical_timing_wheel.h, строка 37 · prototype

```
HierarchicalTimingWheelHandle & base::sequence_manager::HierarchicalTimingWheelHandle::operator =(HierarchicalTimingWheelHandle && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995613"></a>

## base::sequence_manager::HierarchicalTimingWheelHandle::~HierarchicalTimingWheelHandle

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/hierarchical_timing_wheel.h, строка 40 · prototype

```
base::sequence_manager::HierarchicalTimingWheelHandle::~HierarchicalTimingWheelHandle()
```

Реализация для этой записи пока не установлена.

<a id="sym-1995614"></a>

## base::sequence_manager::HierarchicalTimingWheelHandle::GetTimingWheelHandle

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/hierarchical_timing_wheel.h, строка 43 · prototype

```
internal::TimingWheelHandle base::sequence_manager::HierarchicalTimingWheelHandle::GetTimingWheelHandle() const
```

Комментарий исходника

```
TimingWheel contract
```

<a id="sym-1995615"></a>

## base::sequence_manager::HierarchicalTimingWheelHandle::SetTimingWheelHandle

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/hierarchical_timing_wheel.h, строка 44 · prototype

```
void base::sequence_manager::HierarchicalTimingWheelHandle::SetTimingWheelHandle(internal::TimingWheelHandle timing_wheel_handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995616"></a>

## base::sequence_manager::HierarchicalTimingWheelHandle::ClearTimingWheelHandle

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/hierarchical_timing_wheel.h, строка 45 · prototype

```
void base::sequence_manager::HierarchicalTimingWheelHandle::ClearTimingWheelHandle()
```

Реализация для этой записи пока не установлена.

<a id="sym-1995617"></a>

## base::sequence_manager::HierarchicalTimingWheelHandle::GetHeapHandle

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/hierarchical_timing_wheel.h, строка 48 · prototype

```
HeapHandle base::sequence_manager::HierarchicalTimingWheelHandle::GetHeapHandle()
```

Комментарий исходника

```
IntrusiveHeap contract
```

<a id="sym-1995618"></a>

## base::sequence_manager::HierarchicalTimingWheelHandle::SetHeapHandle

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/hierarchical_timing_wheel.h, строка 49 · prototype

```
void base::sequence_manager::HierarchicalTimingWheelHandle::SetHeapHandle(HeapHandle handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995619"></a>

## base::sequence_manager::HierarchicalTimingWheelHandle::ClearHeapHandle

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/hierarchical_timing_wheel.h, строка 50 · prototype

```
void base::sequence_manager::HierarchicalTimingWheelHandle::ClearHeapHandle()
```

Реализация для этой записи пока не установлена.

<a id="sym-1995620"></a>

## base::sequence_manager::HierarchicalTimingWheelHandle::GetHierarchyIndex

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/hierarchical_timing_wheel.h, строка 52 · prototype

```
size_t base::sequence_manager::HierarchicalTimingWheelHandle::GetHierarchyIndex() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1995621"></a>

## base::sequence_manager::HierarchicalTimingWheelHandle::SetHierarchyIndex

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/hierarchical_timing_wheel.h, строка 53 · prototype

```
void base::sequence_manager::HierarchicalTimingWheelHandle::SetHierarchyIndex(size_t hierarchy_index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995622"></a>

## base::sequence_manager::HierarchicalTimingWheelHandle::ClearHierarchyIndex

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/hierarchical_timing_wheel.h, строка 54 · prototype

```
void base::sequence_manager::HierarchicalTimingWheelHandle::ClearHierarchyIndex()
```

Реализация для этой записи пока не установлена.

<a id="sym-1995623"></a>

## base::sequence_manager::HierarchicalTimingWheelHandle::Invalid

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/hierarchical_timing_wheel.h, строка 57 · prototype

```
HierarchicalTimingWheelHandle base::sequence_manager::HierarchicalTimingWheelHandle::Invalid()
```

Комментарий исходника

```
Gets a default constructed HierarchicalTimingWheelHandle.
```

<a id="sym-1995624"></a>

## base::sequence_manager::HierarchicalTimingWheelHandle::IsValid

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/hierarchical_timing_wheel.h, строка 59 · prototype

```
bool base::sequence_manager::HierarchicalTimingWheelHandle::IsValid() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1995625"></a>

## base::sequence_manager::DefaultHierarchicalTimingWheelHandleAccessor::SetTimingWheelHandle

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/hierarchical_timing_wheel.h, строка 81 · function

```
void base::sequence_manager::DefaultHierarchicalTimingWheelHandleAccessor::SetTimingWheelHandle(T * element,internal::TimingWheelHandle handle) const
```

AST · строки 81–85

```
83 Объявляет — HierarchicalTimingWheelHandle* htw_handle = element->handle();
84 Вызывает htw_handle->SetTimingWheelHandle(handle)
```

<a id="sym-1995626"></a>

## base::sequence_manager::DefaultHierarchicalTimingWheelHandleAccessor::ClearTimingWheelHandle

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/hierarchical_timing_wheel.h, строка 87 · function

```
void base::sequence_manager::DefaultHierarchicalTimingWheelHandleAccessor::ClearTimingWheelHandle(T * element) const
```

AST · строки 87–90

```
88 Объявляет — HierarchicalTimingWheelHandle* htw_handle = element->handle();
89 Вызывает htw_handle->ClearTimingWheelHandle()
```

<a id="sym-1995627"></a>

## base::sequence_manager::DefaultHierarchicalTimingWheelHandleAccessor::GetHeapHandle

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/hierarchical_timing_wheel.h, строка 92 · function

```
HeapHandle base::sequence_manager::DefaultHierarchicalTimingWheelHandleAccessor::GetHeapHandle(const T * element) const
```

AST · строки 92–95

```
93 Объявляет — HierarchicalTimingWheelHandle* htw_handle = element->handle();
94 Возвращает htw_handle->GetHeapHandle()
```

<a id="sym-1995628"></a>

## base::sequence_manager::DefaultHierarchicalTimingWheelHandleAccessor::SetHeapHandle

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/hierarchical_timing_wheel.h, строка 97 · function

```
void base::sequence_manager::DefaultHierarchicalTimingWheelHandleAccessor::SetHeapHandle(T * element,HeapHandle handle) const
```

AST · строки 97–100

```
98 Объявляет — HierarchicalTimingWheelHandle* htw_handle = element->handle();
99 Вызывает htw_handle->SetHeapHandle(handle)
```

<a id="sym-1995629"></a>

## base::sequence_manager::DefaultHierarchicalTimingWheelHandleAccessor::ClearHeapHandle

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/hierarchical_timing_wheel.h, строка 102 · function

```
void base::sequence_manager::DefaultHierarchicalTimingWheelHandleAccessor::ClearHeapHandle(T * element) const
```

AST · строки 102–105

```
103 Объявляет — HierarchicalTimingWheelHandle* htw_handle = element->handle();
104 Вызывает htw_handle->ClearHeapHandle()
```

<a id="sym-1995630"></a>

## base::sequence_manager::DefaultHierarchicalTimingWheelHandleAccessor::SetHierarchyIndex

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/hierarchical_timing_wheel.h, строка 107 · function

```
void base::sequence_manager::DefaultHierarchicalTimingWheelHandleAccessor::SetHierarchyIndex(T * element,size_t hierarchy_index) const
```

AST · строки 107–110

```
108 Объявляет — HierarchicalTimingWheelHandle* htw_handle = element->handle();
109 Вызывает htw_handle->SetHierarchyIndex(hierarchy_index)
```

<a id="sym-1995631"></a>

## base::sequence_manager::DefaultHierarchicalTimingWheelHandleAccessor::ClearHierarchyIndex

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/hierarchical_timing_wheel.h, строка 112 · function

```
void base::sequence_manager::DefaultHierarchicalTimingWheelHandleAccessor::ClearHierarchyIndex(T * element) const
```

AST · строки 112–115

```
113 Объявляет — HierarchicalTimingWheelHandle* htw_handle = element->handle();
114 Вызывает htw_handle->ClearHierarchyIndex()
```

<a id="sym-1995632"></a>

## base::sequence_manager::GetDelayedRunTime::operator ()

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/hierarchical_timing_wheel.h, строка 122 · function

```
TimeTicks base::sequence_manager::GetDelayedRunTime::operator ()(const T & element)
```

AST · строки 122–122

```
122 Возвращает element.delayed_run_time
```

<a id="sym-1995633"></a>

## base::sequence_manager::Compare::operator ()

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/hierarchical_timing_wheel.h, строка 128 · function

```
bool base::sequence_manager::Compare::operator ()(const T & lhs,const T & rhs) const
```

Результат определяет оператор > для левого операнда lhs.delayed_run_time и правого операнда rhs.delayed_run_time.

AST · строки 128–130

```
129 Возвращает lhs.delayed_run_time > rhs.delayed_run_time
```

<a id="sym-1995634"></a>

## base::sequence_manager::HierarchicalTimingWheel::HierarchicalTimingWheel

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/hierarchical_timing_wheel.h, строка 207 · function

```
base::sequence_manager::HierarchicalTimingWheel::HierarchicalTimingWheel(TimeTicks last_wakeup,const HierarchicalTimingWheelHandleAccessor & hierarchical_timing_wheel_handle_accessor=HierarchicalTimingWheelHandleAccessor (),const GetDelayedRunTime & get_delayed_run_time=GetDelayedRunTime (),const Compare compare=Compare ())
```

AST · строки 207–219

```
214 Инициализирует — : small_delay_heap_(compare, hierarchical_timing_wheel_handle_accessor), large_delay_heap_(compare, hierarchical_timing_wheel_handle_accessor), last_wakeup_(last_wakeup), hierarchical_timing_wheel_handle_accessor_( hierarchical_timing_wheel_handle_accessor), get_delayed_run_time_(get_delayed_run_time)
219 Пустое тело функции.
```

<a id="sym-1995635"></a>

## base::sequence_manager::HierarchicalTimingWheel::HierarchicalTimingWheel

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/hierarchical_timing_wheel.h, строка 221 · prototype

```
base::sequence_manager::HierarchicalTimingWheel::HierarchicalTimingWheel(HierarchicalTimingWheel &&)
```

Явное объявление · строки 221–221

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1995636"></a>

## base::sequence_manager::HierarchicalTimingWheel::operator =

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/hierarchical_timing_wheel.h, строка 222 · prototype

```
HierarchicalTimingWheel & base::sequence_manager::HierarchicalTimingWheel::operator =(HierarchicalTimingWheel &&)
```

Явное объявление · строки 222–222

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1995637"></a>

## base::sequence_manager::HierarchicalTimingWheel::HierarchicalTimingWheel

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/hierarchical_timing_wheel.h, строка 224 · prototype

```
base::sequence_manager::HierarchicalTimingWheel::HierarchicalTimingWheel(const HierarchicalTimingWheel &)
```

Явное объявление · строки 224–224

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1995638"></a>

## base::sequence_manager::HierarchicalTimingWheel::operator =

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/hierarchical_timing_wheel.h, строка 225 · prototype

```
HierarchicalTimingWheel & base::sequence_manager::HierarchicalTimingWheel::operator =(const HierarchicalTimingWheel &)
```

Явное объявление · строки 225–225

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1995639"></a>

## base::sequence_manager::HierarchicalTimingWheel::~HierarchicalTimingWheel

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/hierarchical_timing_wheel.h, строка 227 · prototype

```
base::sequence_manager::HierarchicalTimingWheel::~HierarchicalTimingWheel()
```

Явное объявление · строки 227–227

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1995640"></a>

## base::sequence_manager::HierarchicalTimingWheel::Size

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/hierarchical_timing_wheel.h, строка 229 · function

```
size_t base::sequence_manager::HierarchicalTimingWheel::Size()
```

AST · строки 229–235

```
230 Возвращает small_delay_heap_.size() + large_delay_heap_.size() + std::accumulate(std::begin(wheels_), std::end(wheels_), 0, [](size_t i, auto& wheel) { return wheel.total_elements() + i; })
```

<a id="sym-1995641"></a>

## base::sequence_manager::HierarchicalTimingWheel::Size::__anon560b6d230202

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/hierarchical_timing_wheel.h, строка 232 · function

```
base::sequence_manager::HierarchicalTimingWheel::Size::__anon560b6d230202(size_t i, auto& wheel)
```

Лямбда AST · строки 232–234

```
232 Захват лямбды — []
233 Возвращает wheel.total_elements() + i
```

<a id="sym-1995642"></a>

## base::sequence_manager::HierarchicalTimingWheel::Insert

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/hierarchical_timing_wheel.h, строка 239 · function

```
std::vector<T>::const_iterator base::sequence_manager::HierarchicalTimingWheel::Insert(T element)
```

AST · строки 239–258

```
240 Вызывает DCHECK(get_delayed_run_time_(element) > last_wakeup_)
242 Объявляет — const TimeDelta delay = get_delayed_run_time_(element) - last_wakeup_;
243 Объявляет — const size_t hierarchy_index = FindHierarchyIndex(delay);
245 Если (IsHeap(hierarchy_index))
246   Объявляет — auto& heap = GetHeapForHierarchyIndex(hierarchy_index);
247   Вызывает hierarchical_timing_wheel_handle_accessor_.SetHierarchyIndex( &element, hierarchy_index)
249   Объявляет — auto it = heap.insert(std::move(element));
250   Возвращает it
251 Иначе
252   Объявляет — auto& wheel = GetTimingWheelForHierarchyIndex(hierarchy_index);
253   Вызывает hierarchical_timing_wheel_handle_accessor_.SetHierarchyIndex( &element, hierarchy_index)
255   Объявляет — auto it = wheel.Insert(std::move(element), delay);
256   Возвращает it
```

<a id="sym-1995643"></a>

## base::sequence_manager::HierarchicalTimingWheel::Update

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/hierarchical_timing_wheel.h, строка 263 · function

```
std::vector<T> base::sequence_manager::HierarchicalTimingWheel::Update(TimeTicks now)
```

AST · строки 263–315

```
264 Вызывает DCHECK(now >= last_wakeup_)
265 Объявляет — std::vector<T> expired_elements;
268 Цикл с условием — while (!small_delay_heap_.empty() && get_delayed_run_time_(small_delay_heap_.top()) <= now)
270   Объявляет — T element = small_delay_heap_.take_top();
273   Вызывает hierarchical_timing_wheel_handle_accessor_.ClearHierarchyIndex(&element)
275   Вызывает expired_elements.push_back(std::move(element))
280 Объявляет — std::vector<T> elements;
281 Объявляет — const TimeDelta time_delta = now - last_wakeup_;
282 Объявляет — const size_t timing_wheels_delay_upperbound = SmallestBucketDeltaInMicroseconds * Pow(WheelSize, TotalWheels);
284 Объявляет — const TimeTicks timing_wheels_maximum_delayed_run_time = now + Milliseconds(timing_wheels_delay_upperbound);
286 Записывает в last_wakeup_ значение now
288 Цикл — for (size_t wheel_index = 0; wheel_index < TotalWheels; wheel_index++)
289   Вызывает wheels_[wheel_index].AdvanceTimeAndRemoveExpiredElements(time_delta, elements)
295 Цикл с условием — while (!large_delay_heap_.empty() && get_delayed_run_time_(large_delay_heap_.top()) < timing_wheels_maximum_delayed_run_time)
298   Вызывает elements.push_back(std::move(large_delay_heap_.take_top()))
302 Перебор — for (auto& element : elements)
303   Если (now >= get_delayed_run_time_(element))
304     Вызывает hierarchical_timing_wheel_handle_accessor_.ClearHierarchyIndex( &element)
306     Вызывает expired_elements.emplace_back(std::move(element))
307   Иначе
310     Вызывает Insert(std::move(element))
314 Возвращает expired_elements
```

<a id="sym-1995644"></a>

## base::sequence_manager::HierarchicalTimingWheel::Remove

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/hierarchical_timing_wheel.h, строка 319 · function

```
void base::sequence_manager::HierarchicalTimingWheel::Remove(HierarchicalTimingWheelHandle & handle)
```

AST · строки 319–328

```
320 Вызывает DCHECK(handle.IsValid())
321 Если (handle.GetTimingWheelHandle().IsValid())
322   Объявляет — auto& wheel = GetTimingWheelForHierarchyIndex(handle.GetHierarchyIndex());
323   Вызывает wheel.Remove(handle.GetTimingWheelHandle())
324 Иначе
325   Объявляет — auto& heap = GetHeapForHierarchyIndex(handle.GetHierarchyIndex());
326   Вызывает heap.erase(handle.GetHeapHandle())
```

<a id="sym-1995645"></a>

## base::sequence_manager::HierarchicalTimingWheel::Top

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/hierarchical_timing_wheel.h, строка 332 · function

```
std::vector<T>::const_reference base::sequence_manager::HierarchicalTimingWheel::Top()
```

AST · строки 332–349

```
333 Вызывает DCHECK_NE(Size(), 0u)
336 Если (!small_delay_heap_.empty())
337   Возвращает small_delay_heap_.top()
341 Цикл — for (size_t i = 0; i < TotalWheels; i++)
342   Если (wheels_[i].total_elements() != 0)
343     Возвращает wheels_[i].Top()
348 Возвращает large_delay_heap_.top()
```

<a id="sym-1995646"></a>

## base::sequence_manager::HierarchicalTimingWheel::IsHeap

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/hierarchical_timing_wheel.h, строка 352 · function

```
bool base::sequence_manager::HierarchicalTimingWheel::IsHeap(size_t hierarchy_index)
```

AST · строки 352–354

```
353 Возвращает hierarchy_index == 0 or hierarchy_index == TotalWheels + 1
```

<a id="sym-1995647"></a>

## base::sequence_manager::HierarchicalTimingWheel::GetHeapForHierarchyIndex

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/hierarchical_timing_wheel.h, строка 356 · function

```
auto & base::sequence_manager::HierarchicalTimingWheel::GetHeapForHierarchyIndex(size_t hierarchy_index)
```

Границы Ctags · строки 356–359

```
357 Вызывает DCHECK(hierarchy_index == 0 || hierarchy_index == TotalWheels + 1)
358 Возвращает hierarchy_index == 0 ? small_delay_heap_ : large_delay_heap_
```

<a id="sym-1995648"></a>

## base::sequence_manager::HierarchicalTimingWheel::GetTimingWheelForHierarchyIndex

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/hierarchical_timing_wheel.h, строка 361 · function

```
auto & base::sequence_manager::HierarchicalTimingWheel::GetTimingWheelForHierarchyIndex(size_t hierarchy_index)
```

Границы Ctags · строки 361–365

```
362 Вызывает DCHECK(hierarchy_index > 0)
363 Вызывает DCHECK(hierarchy_index < TotalWheels + 1)
364 Возвращает wheels_[hierarchy_index - 1]
```

<a id="sym-1995649"></a>

## base::sequence_manager::HierarchicalTimingWheel::FindHierarchyIndex

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/hierarchical_timing_wheel.h, строка 369 · function

```
size_t base::sequence_manager::HierarchicalTimingWheel::FindHierarchyIndex(TimeDelta delay)
```

AST · строки 369–383

```
370 Вызывает DCHECK(!delay.is_zero())
372 Если (delay < Microseconds(SmallestBucketDeltaInMicroseconds))
373   Возвращает 0
375 Цикл — for (size_t i = 0; i < TotalWheels; i++)
376   Если (delay < (wheels_[i].time_delta_per_bucket() * WheelSize))
377     Возвращает i + 1
382 Возвращает TotalWheels + 1
```

<a id="sym-1995650"></a>

## base::sequence_manager::HierarchicalTimingWheel::Pow

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/hierarchical_timing_wheel.h, строка 388 · function

```
std::size_t base::sequence_manager::HierarchicalTimingWheel::Pow(size_t a,size_t b)
```

AST · строки 388–394

```
389 Объявляет — size_t res = 1;
390 Цикл — for (size_t i = 0; i < b; i++)
391   Обновляет res операцией *= с a
393 Возвращает res
```

<a id="sym-1995651"></a>

## base::sequence_manager::HierarchicalTimingWheel::MakeWheels

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/hierarchical_timing_wheel.h, строка 404 · function

```
std::array<Wheel,TotalWheels> base::sequence_manager::HierarchicalTimingWheel::MakeWheels(std::index_sequence<I...>)
```

AST · строки 404–407

```
405 Возвращает {(Wheel(Microseconds(SmallestBucketDeltaInMicroseconds * Pow(WheelSize, I))))...}
```

<a id="sym-1995652"></a>

## base::sequence_manager::internal::LazilyDeallocatedDeque::LazilyDeallocatedDeque

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/lazily_deallocated_deque.h, строка 57 · prototype

```
base::sequence_manager::internal::LazilyDeallocatedDeque::LazilyDeallocatedDeque()
```

Явное объявление · строки 57–57

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1995653"></a>

## base::sequence_manager::internal::LazilyDeallocatedDeque::LazilyDeallocatedDeque

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/lazily_deallocated_deque.h, строка 58 · prototype

```
base::sequence_manager::internal::LazilyDeallocatedDeque::LazilyDeallocatedDeque(const LazilyDeallocatedDeque &)
```

Явное объявление · строки 58–58

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1995654"></a>

## base::sequence_manager::internal::LazilyDeallocatedDeque::operator =

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/lazily_deallocated_deque.h, строка 59 · prototype

```
LazilyDeallocatedDeque & base::sequence_manager::internal::LazilyDeallocatedDeque::operator =(const LazilyDeallocatedDeque &)
```

Явное объявление · строки 59–59

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1995655"></a>

## base::sequence_manager::internal::LazilyDeallocatedDeque::~LazilyDeallocatedDeque

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/lazily_deallocated_deque.h, строка 60 · function

```
base::sequence_manager::internal::LazilyDeallocatedDeque::~LazilyDeallocatedDeque()
```

Передаёт управление clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 60–60

```
60 Вызывает clear()
```

<a id="sym-1995656"></a>

## base::sequence_manager::internal::LazilyDeallocatedDeque::empty

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/lazily_deallocated_deque.h, строка 62 · function

```
bool base::sequence_manager::internal::LazilyDeallocatedDeque::empty() const
```

Результат определяет оператор == для левого операнда size_ и правого операнда 0.

AST · строки 62–62

```
62 Возвращает size_ == 0
```

<a id="sym-1995657"></a>

## base::sequence_manager::internal::LazilyDeallocatedDeque::max_size

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/lazily_deallocated_deque.h, строка 64 · function

```
size_t base::sequence_manager::internal::LazilyDeallocatedDeque::max_size() const
```

AST · строки 64–64

```
64 Возвращает max_size_
```

<a id="sym-1995658"></a>

## base::sequence_manager::internal::LazilyDeallocatedDeque::size

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/lazily_deallocated_deque.h, строка 66 · function

```
size_t base::sequence_manager::internal::LazilyDeallocatedDeque::size() const
```

AST · строки 66–66

```
66 Возвращает size_
```

<a id="sym-1995659"></a>

## base::sequence_manager::internal::LazilyDeallocatedDeque::capacity

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/lazily_deallocated_deque.h, строка 68 · function

```
size_t base::sequence_manager::internal::LazilyDeallocatedDeque::capacity() const
```

AST · строки 68–74

```
69 Объявляет — size_t capacity = 0;
70 Цикл — for (const Ring* iter = head_.get(); iter; iter = iter->next_.get())
71   Обновляет capacity операцией += с iter->capacity()
73 Возвращает capacity
```

<a id="sym-1995660"></a>

## base::sequence_manager::internal::LazilyDeallocatedDeque::clear

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/lazily_deallocated_deque.h, строка 76 · function

```
void base::sequence_manager::internal::LazilyDeallocatedDeque::clear()
```

AST · строки 76–83

```
77 Цикл с условием — while (head_)
78   Записывает в head_ значение std::move(head_->next_)
81 Записывает в tail_ значение nullptr
82 Записывает в size_ значение 0
```

<a id="sym-1995661"></a>

## base::sequence_manager::internal::LazilyDeallocatedDeque::push_front

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/lazily_deallocated_deque.h, строка 86 · function

```
void base::sequence_manager::internal::LazilyDeallocatedDeque::push_front(T t)
```

AST · строки 86–106

```
87 Если (!head_)
88   Вызывает DCHECK(!tail_)
89   Записывает в head_ значение std::make_unique<Ring>(kMinimumRingSize)
90   Записывает в tail_ значение head_.get()
94 Если (!head_->CanPush())
96   Объявляет — size_t size = size_;
97   Вызывает base::debug::Alias(&size)
99   Объявляет — std::unique_ptr<Ring> new_ring = std::make_unique<Ring>(kMinimumRingSize);
100   Записывает в new_ring->next_ значение std::move(head_)
101   Записывает в head_ значение std::move(new_ring)
104 Вызывает head_->push_front(std::move(t))
105 Записывает в max_size_ значение std::max(max_size_, ++size_)
```

<a id="sym-1995662"></a>

## base::sequence_manager::internal::LazilyDeallocatedDeque::push_back

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/lazily_deallocated_deque.h, строка 109 · function

```
void base::sequence_manager::internal::LazilyDeallocatedDeque::push_back(T t)
```

AST · строки 109–131

```
110 Если (!head_)
111   Вызывает DCHECK(!tail_)
112   Записывает в head_ значение std::make_unique<Ring>(kMinimumRingSize)
113   Записывает в tail_ значение head_.get()
117 Если (!tail_->CanPush())
119   Объявляет — size_t size = size_;
120   Вызывает base::debug::Alias(&size)
124   Записывает в tail_->next_ значение std::make_unique<Ring>(2 + tail_->capacity() + (tail_->capacity() / 2))
126   Записывает в tail_ значение tail_->next_.get()
129 Вызывает tail_->push_back(std::move(t))
130 Записывает в max_size_ значение std::max(max_size_, ++size_)
```

<a id="sym-1995663"></a>

## base::sequence_manager::internal::LazilyDeallocatedDeque::front

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/lazily_deallocated_deque.h, строка 133 · function

```
T & base::sequence_manager::internal::LazilyDeallocatedDeque::front()
```

Границы Ctags · строки 133–136

```
134 Вызывает DCHECK(head_)
135 Возвращает head_->front()
```

<a id="sym-1995664"></a>

## base::sequence_manager::internal::LazilyDeallocatedDeque::front

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/lazily_deallocated_deque.h, строка 138 · function

```
const T & base::sequence_manager::internal::LazilyDeallocatedDeque::front() const
```

Границы Ctags · строки 138–141

```
139 Вызывает DCHECK(head_)
140 Возвращает head_->front()
```

<a id="sym-1995665"></a>

## base::sequence_manager::internal::LazilyDeallocatedDeque::back

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/lazily_deallocated_deque.h, строка 143 · function

```
T & base::sequence_manager::internal::LazilyDeallocatedDeque::back()
```

Границы Ctags · строки 143–146

```
144 Вызывает DCHECK(tail_)
145 Возвращает tail_->back()
```

<a id="sym-1995666"></a>

## base::sequence_manager::internal::LazilyDeallocatedDeque::back

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/lazily_deallocated_deque.h, строка 148 · function

```
const T & base::sequence_manager::internal::LazilyDeallocatedDeque::back() const
```

Границы Ctags · строки 148–151

```
149 Вызывает DCHECK(tail_)
150 Возвращает tail_->back()
```

<a id="sym-1995667"></a>

## base::sequence_manager::internal::LazilyDeallocatedDeque::pop_front

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/lazily_deallocated_deque.h, строка 153 · function

```
void base::sequence_manager::internal::LazilyDeallocatedDeque::pop_front()
```

AST · строки 153–168

```
154 Вызывает DCHECK(head_)
155 Вызывает DCHECK(!head_->empty())
156 Вызывает DCHECK(tail_)
157 Вызывает DCHECK_GT(size_, 0u)
158 Вызывает head_->pop_front()
163 Если (head_->empty() && head_->next_)
164   Записывает в head_ значение std::move(head_->next_)
167 Операция — --size_
```

<a id="sym-1995668"></a>

## base::sequence_manager::internal::LazilyDeallocatedDeque::swap

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/lazily_deallocated_deque.h, строка 170 · function

```
void base::sequence_manager::internal::LazilyDeallocatedDeque::swap(LazilyDeallocatedDeque & other)
```

AST · строки 170–176

```
171 Вызывает std::swap(head_, other.head_)
172 Вызывает std::swap(tail_, other.tail_)
173 Вызывает std::swap(size_, other.size_)
174 Вызывает std::swap(max_size_, other.max_size_)
175 Вызывает std::swap(next_resize_time_, other.next_resize_time_)
```

<a id="sym-1995669"></a>

## base::sequence_manager::internal::LazilyDeallocatedDeque::MaybeShrinkQueue

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/lazily_deallocated_deque.h, строка 178 · function

```
void base::sequence_manager::internal::LazilyDeallocatedDeque::MaybeShrinkQueue()
```

AST · строки 178–205

```
179 Если (!tail_)
180   Завершает вызов без значения
182 Вызывает DCHECK_GE(max_size_, size_)
185 Объявляет — TimeTicks current_time = now_source();
186 Если (current_time < next_resize_time_)
187   Завершает вызов без значения
190 Объявляет — size_t new_capacity = max_size_ + 1;
191 Если (new_capacity < kMinimumRingSize)
192   Записывает в new_capacity значение kMinimumRingSize
196 Записывает в max_size_ значение size_
200 Если (new_capacity + kReclaimThreshold >= capacity())
201   Завершает вызов без значения
203 Вызывает SetCapacity(new_capacity)
204 Записывает в next_resize_time_ значение current_time + Seconds(kMinimumShrinkIntervalInSeconds)
```

<a id="sym-1995670"></a>

## base::sequence_manager::internal::LazilyDeallocatedDeque::SetCapacity

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/lazily_deallocated_deque.h, строка 207 · function

```
void base::sequence_manager::internal::LazilyDeallocatedDeque::SetCapacity(size_t new_capacity)
```

AST · строки 207–226

```
208 Объявляет — std::unique_ptr<Ring> new_ring = std::make_unique<Ring>(new_capacity);
210 Вызывает DCHECK_GE(new_capacity, size_ + 1)
213 Объявляет — size_t real_size = size_;
215 Цикл с условием — while (!empty())
216   Вызывает DCHECK(new_ring->CanPush())
217   Вызывает new_ring->push_back(std::move(head_->front()))
218   Вызывает pop_front()
221 Записывает в size_ значение real_size
223 Вызывает DCHECK_EQ(head_.get(), tail_)
224 Записывает в head_ значение std::move(new_ring)
225 Записывает в tail_ значение head_.get()
```

<a id="sym-1995671"></a>

## base::sequence_manager::internal::LazilyDeallocatedDeque::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/lazily_deallocated_deque.h, строка 229 · prototype

```
base::sequence_manager::internal::LazilyDeallocatedDeque::FRIEND_TEST_ALL_PREFIXES(LazilyDeallocatedDequeTest,RingPushFront)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-1995672"></a>

## base::sequence_manager::internal::LazilyDeallocatedDeque::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/lazily_deallocated_deque.h, строка 230 · prototype

```
base::sequence_manager::internal::LazilyDeallocatedDeque::FRIEND_TEST_ALL_PREFIXES(LazilyDeallocatedDequeTest,RingPushBack)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-1995673"></a>

## base::sequence_manager::internal::LazilyDeallocatedDeque::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/lazily_deallocated_deque.h, строка 231 · prototype

```
base::sequence_manager::internal::LazilyDeallocatedDeque::FRIEND_TEST_ALL_PREFIXES(LazilyDeallocatedDequeTest,RingCanPush)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-1995674"></a>

## base::sequence_manager::internal::LazilyDeallocatedDeque::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/lazily_deallocated_deque.h, строка 232 · prototype

```
base::sequence_manager::internal::LazilyDeallocatedDeque::FRIEND_TEST_ALL_PREFIXES(LazilyDeallocatedDequeTest,RingPushPopPushPop)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-1995675"></a>

## base::sequence_manager::internal::LazilyDeallocatedDeque::Ring::Ring

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/lazily_deallocated_deque.h, строка 235 · function

```
base::sequence_manager::internal::LazilyDeallocatedDeque::Ring::Ring(size_t capacity)
```

AST · строки 235–242

```
236 Инициализирует — : capacity_(capacity), front_index_(0), back_index_(0), data_(reinterpret_cast<T*>(new char[sizeof(T) * capacity])), next_(nullptr)
241 Вызывает DCHECK_GE(capacity_, kMinimumRingSize)
```

<a id="sym-1995676"></a>

## base::sequence_manager::internal::LazilyDeallocatedDeque::Ring::Ring

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/lazily_deallocated_deque.h, строка 243 · prototype

```
base::sequence_manager::internal::LazilyDeallocatedDeque::Ring::Ring(const Ring &)
```

Явное объявление · строки 243–243

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1995677"></a>

## base::sequence_manager::internal::LazilyDeallocatedDeque::Ring::operator =

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/lazily_deallocated_deque.h, строка 244 · prototype

```
Ring & base::sequence_manager::internal::LazilyDeallocatedDeque::Ring::operator =(const Ring &)
```

Явное объявление · строки 244–244

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1995678"></a>

## base::sequence_manager::internal::LazilyDeallocatedDeque::Ring::~Ring

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/lazily_deallocated_deque.h, строка 245 · function

```
base::sequence_manager::internal::LazilyDeallocatedDeque::Ring::~Ring()
```

AST · строки 245–254

```
246 Цикл с условием — while (!empty())
247   Вызывает pop_front()
251 Объявляет — char* memory = reinterpret_cast<char*>(data_.get());
252 Записывает в data_ значение nullptr
253 Операция — delete[] memory
```

<a id="sym-1995679"></a>

## base::sequence_manager::internal::LazilyDeallocatedDeque::Ring::empty

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/lazily_deallocated_deque.h, строка 256 · function

```
bool base::sequence_manager::internal::LazilyDeallocatedDeque::Ring::empty() const
```

Результат определяет оператор == для левого операнда back_index_ и правого операнда front_index_.

AST · строки 256–256

```
256 Возвращает back_index_ == front_index_
```

<a id="sym-1995680"></a>

## base::sequence_manager::internal::LazilyDeallocatedDeque::Ring::capacity

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/lazily_deallocated_deque.h, строка 258 · function

```
size_t base::sequence_manager::internal::LazilyDeallocatedDeque::Ring::capacity() const
```

AST · строки 258–258

```
258 Возвращает capacity_
```

<a id="sym-1995681"></a>

## base::sequence_manager::internal::LazilyDeallocatedDeque::Ring::CanPush

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/lazily_deallocated_deque.h, строка 260 · function

```
bool base::sequence_manager::internal::LazilyDeallocatedDeque::Ring::CanPush() const
```

AST · строки 260–262

```
261 Возвращает front_index_ != CircularIncrement(back_index_)
```

<a id="sym-1995682"></a>

## base::sequence_manager::internal::LazilyDeallocatedDeque::Ring::push_front

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/lazily_deallocated_deque.h, строка 264 · function

```
void base::sequence_manager::internal::LazilyDeallocatedDeque::Ring::push_front(T && t)
```

AST · строки 264–269

```
266 Вызывает DCHECK_NE(CircularDecrement(front_index_), back_index_)
267 Операция — new (&data_[front_index_]) T(std::move(t))
268 Записывает в front_index_ значение CircularDecrement(front_index_)
```

<a id="sym-1995683"></a>

## base::sequence_manager::internal::LazilyDeallocatedDeque::Ring::push_back

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/lazily_deallocated_deque.h, строка 271 · function

```
void base::sequence_manager::internal::LazilyDeallocatedDeque::Ring::push_back(T && t)
```

AST · строки 271–275

```
272 Записывает в back_index_ значение CircularIncrement(back_index_)
273 Вызывает DCHECK(!empty())
274 Операция — new (&data_[back_index_]) T(std::move(t))
```

<a id="sym-1995684"></a>

## base::sequence_manager::internal::LazilyDeallocatedDeque::Ring::CanPop

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/lazily_deallocated_deque.h, строка 277 · function

```
bool base::sequence_manager::internal::LazilyDeallocatedDeque::Ring::CanPop() const
```

Результат определяет оператор != для левого операнда front_index_ и правого операнда back_index_.

AST · строки 277–277

```
277 Возвращает front_index_ != back_index_
```

<a id="sym-1995685"></a>

## base::sequence_manager::internal::LazilyDeallocatedDeque::Ring::pop_front

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/lazily_deallocated_deque.h, строка 279 · function

```
void base::sequence_manager::internal::LazilyDeallocatedDeque::Ring::pop_front()
```

AST · строки 279–283

```
280 Вызывает DCHECK(!empty())
281 Записывает в front_index_ значение CircularIncrement(front_index_)
282 Вызывает data_[front_index_].~T()
```

<a id="sym-1995686"></a>

## base::sequence_manager::internal::LazilyDeallocatedDeque::Ring::front

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/lazily_deallocated_deque.h, строка 285 · function

```
T & base::sequence_manager::internal::LazilyDeallocatedDeque::Ring::front()
```

Границы Ctags · строки 285–288

```
286 Вызывает DCHECK(!empty())
287 Возвращает data_[CircularIncrement(front_index_)]
```

<a id="sym-1995687"></a>

## base::sequence_manager::internal::LazilyDeallocatedDeque::Ring::front

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/lazily_deallocated_deque.h, строка 290 · function

```
const T & base::sequence_manager::internal::LazilyDeallocatedDeque::Ring::front() const
```

Границы Ctags · строки 290–293

```
291 Вызывает DCHECK(!empty())
292 Возвращает data_[CircularIncrement(front_index_)]
```

<a id="sym-1995688"></a>

## base::sequence_manager::internal::LazilyDeallocatedDeque::Ring::back

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/lazily_deallocated_deque.h, строка 295 · function

```
T & base::sequence_manager::internal::LazilyDeallocatedDeque::Ring::back()
```

Границы Ctags · строки 295–298

```
296 Вызывает DCHECK(!empty())
297 Возвращает data_[back_index_]
```

<a id="sym-1995689"></a>

## base::sequence_manager::internal::LazilyDeallocatedDeque::Ring::back

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/lazily_deallocated_deque.h, строка 300 · function

```
const T & base::sequence_manager::internal::LazilyDeallocatedDeque::Ring::back() const
```

Границы Ctags · строки 300–303

```
301 Вызывает DCHECK(!empty())
302 Возвращает data_[back_index_]
```

<a id="sym-1995690"></a>

## base::sequence_manager::internal::LazilyDeallocatedDeque::Ring::CircularDecrement

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/lazily_deallocated_deque.h, строка 305 · function

```
size_t base::sequence_manager::internal::LazilyDeallocatedDeque::Ring::CircularDecrement(size_t index) const
```

AST · строки 305–309

```
306 Если (index == 0)
307   Возвращает capacity_ - 1
308 Возвращает index - 1
```

<a id="sym-1995691"></a>

## base::sequence_manager::internal::LazilyDeallocatedDeque::Ring::CircularIncrement

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/lazily_deallocated_deque.h, строка 311 · function

```
size_t base::sequence_manager::internal::LazilyDeallocatedDeque::Ring::CircularIncrement(size_t index) const
```

AST · строки 311–317

```
312 Вызывает DCHECK_LT(index, capacity_)
313 Операция — ++index
314 Если (index == capacity_)
315   Возвращает 0
316 Возвращает index
```

<a id="sym-1995692"></a>

## base::sequence_manager::internal::LazilyDeallocatedDeque::Iterator::operator ->

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/lazily_deallocated_deque.h, строка 333 · function

```
const T & base::sequence_manager::internal::LazilyDeallocatedDeque::Iterator::operator ->() const
```

Возвращает результат индексирования ring_->data_ значением index_. Проверка допустимости индекса внутри оператора [] зависит от типа ring_->data_.

Границы Ctags · строки 333–333

```
333 Возвращает ring_->data_[index_]
```

<a id="sym-1995693"></a>

## base::sequence_manager::internal::LazilyDeallocatedDeque::Iterator::operator *

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/lazily_deallocated_deque.h, строка 334 · function

```
const T & base::sequence_manager::internal::LazilyDeallocatedDeque::Iterator::operator *() const
```

Возвращает результат индексирования ring_->data_ значением index_. Проверка допустимости индекса внутри оператора [] зависит от типа ring_->data_.

Границы Ctags · строки 334–334

```
334 Возвращает ring_->data_[index_]
```

<a id="sym-1995694"></a>

## base::sequence_manager::internal::LazilyDeallocatedDeque::Iterator::operator ++

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/lazily_deallocated_deque.h, строка 336 · function

```
Iterator & base::sequence_manager::internal::LazilyDeallocatedDeque::Iterator::operator ++()
```

Границы Ctags · строки 336–344

```
337 Если (index_ == ring_->back_index_)
338   Записывает в ring_ значение ring_->next_.get()
339   Записывает в index_ значение ring_ ? ring_->CircularIncrement(ring_->front_index_) : 0
340 Иначе
341   Записывает в index_ значение ring_->CircularIncrement(index_)
343 Возвращает *this
```

<a id="sym-1995695"></a>

## base::sequence_manager::internal::LazilyDeallocatedDeque::Iterator::operator bool

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/lazily_deallocated_deque.h, строка 346 · function

```
base::sequence_manager::internal::LazilyDeallocatedDeque::Iterator::operator bool() const
```

Границы Ctags · строки 346–346

```
346 Возвращает !!ring_
```

<a id="sym-1995696"></a>

## base::sequence_manager::internal::LazilyDeallocatedDeque::Iterator::Iterator

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/lazily_deallocated_deque.h, строка 349 · function

```
base::sequence_manager::internal::LazilyDeallocatedDeque::Iterator::Iterator(const Ring * ring)
```

AST · строки 349–358

```
350 Если (!ring || ring->empty())
351   Записывает в ring_ значение nullptr
352   Записывает в index_ значение 0
353   Завершает вызов без значения
356 Записывает в ring_ значение ring
357 Записывает в index_ значение ring_->CircularIncrement(ring->front_index_)
```

<a id="sym-1995697"></a>

## base::sequence_manager::internal::LazilyDeallocatedDeque::begin

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/lazily_deallocated_deque.h, строка 366 · function

```
Iterator base::sequence_manager::internal::LazilyDeallocatedDeque::begin() const
```

AST · строки 366–366

```
366 Возвращает Iterator(head_.get())
```

<a id="sym-1995698"></a>

## base::sequence_manager::internal::LazilyDeallocatedDeque::end

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/lazily_deallocated_deque.h, строка 368 · function

```
Iterator base::sequence_manager::internal::LazilyDeallocatedDeque::end() const
```

Возвращает результат Iterator с аргументами nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 368–368

```
368 Возвращает Iterator(nullptr)
```

<a id="sym-1995699"></a>

## base::sequence_manager::NativeWorkHandle::~NativeWorkHandle

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager.h, строка 37 · prototype

```
base::sequence_manager::NativeWorkHandle::~NativeWorkHandle()
```

Реализация для этой записи пока не установлена.

<a id="sym-1995700"></a>

## base::sequence_manager::NativeWorkHandle::NativeWorkHandle

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager.h, строка 38 · prototype

```
base::sequence_manager::NativeWorkHandle::NativeWorkHandle(const NativeWorkHandle &)
```

Явное объявление · строки 38–38

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1995701"></a>

## base::sequence_manager::NativeWorkHandle::NativeWorkHandle

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager.h, строка 41 · prototype

```
base::sequence_manager::NativeWorkHandle::NativeWorkHandle()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1995702"></a>

## base::sequence_manager::SequenceManager::Observer::~Observer

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager.h, строка 53 · prototype

```
base::sequence_manager::SequenceManager::Observer::~Observer()
```

Явное объявление · строки 53–53

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1995703"></a>

## base::sequence_manager::SequenceManager::Observer::OnBeginNestedRunLoop

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager.h, строка 55 · prototype

```
void base::sequence_manager::SequenceManager::Observer::OnBeginNestedRunLoop()
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1995704"></a>

## base::sequence_manager::SequenceManager::Observer::OnExitNestedRunLoop

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager.h, строка 56 · prototype

```
void base::sequence_manager::SequenceManager::Observer::OnExitNestedRunLoop()
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1995705"></a>

## base::sequence_manager::SequenceManager::MetricRecordingSettings::MetricRecordingSettings

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager.h, строка 62 · prototype

```
base::sequence_manager::SequenceManager::MetricRecordingSettings::MetricRecordingSettings(double task_sampling_rate_for_recording_cpu_time)
```

Комментарий исходника

```
This parameter will be updated for consistency on creation (setting
value to 0 when ThreadTicks are not supported).
```

<a id="sym-1995706"></a>

## base::sequence_manager::SequenceManager::MetricRecordingSettings::records_cpu_time_for_some_tasks

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager.h, строка 73 · function

```
bool base::sequence_manager::SequenceManager::MetricRecordingSettings::records_cpu_time_for_some_tasks() const
```

Результат определяет оператор > для левого операнда task_sampling_rate_for_recording_cpu_time и правого операнда 0.0.

AST · строки 73–75

```
74 Возвращает task_sampling_rate_for_recording_cpu_time > 0.0
```

<a id="sym-1995707"></a>

## base::sequence_manager::SequenceManager::MetricRecordingSettings::records_cpu_time_for_all_tasks

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager.h, строка 77 · function

```
bool base::sequence_manager::SequenceManager::MetricRecordingSettings::records_cpu_time_for_all_tasks() const
```

Результат определяет оператор == для левого операнда task_sampling_rate_for_recording_cpu_time и правого операнда 1.0.

AST · строки 77–79

```
78 Возвращает task_sampling_rate_for_recording_cpu_time == 1.0
```

<a id="sym-1995708"></a>

## base::sequence_manager::SequenceManager::Settings::Settings

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager.h, строка 87 · prototype

```
base::sequence_manager::SequenceManager::Settings::Settings()
```

Вхождение вызова · строки 87–87

```
87 В теле другой функции вызывается Settings(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1995709"></a>

## base::sequence_manager::SequenceManager::Settings::Settings

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager.h, строка 88 · prototype

```
base::sequence_manager::SequenceManager::Settings::Settings(const Settings &)
```

Явное объявление · строки 88–88

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1995710"></a>

## base::sequence_manager::SequenceManager::Settings::operator =

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager.h, строка 89 · prototype

```
Settings & base::sequence_manager::SequenceManager::Settings::operator =(const Settings &)
```

Явное объявление · строки 89–89

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1995711"></a>

## base::sequence_manager::SequenceManager::Settings::Settings

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager.h, строка 92 · prototype

```
base::sequence_manager::SequenceManager::Settings::Settings(Settings && move_from)
```

Комментарий исходника

```
In the future MessagePump (which is move-only) will also be a setting,
so we are making Settings move-only in preparation.
```

<a id="sym-1995712"></a>

## base::sequence_manager::SequenceManager::Settings::~Settings

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager.h, строка 94 · prototype

```
base::sequence_manager::SequenceManager::Settings::~Settings()
```

Реализация для этой записи пока не установлена.

<a id="sym-1995713"></a>

## base::sequence_manager::SequenceManager::~SequenceManager

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager.h, строка 141 · prototype

```
base::sequence_manager::SequenceManager::~SequenceManager()
```

Явное объявление · строки 141–141

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1995714"></a>

## base::sequence_manager::SequenceManager::BindToCurrentThread

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager.h, строка 146 · prototype

```
void base::sequence_manager::SequenceManager::BindToCurrentThread()
```

Явное объявление · строки 146–146

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1995715"></a>

## base::sequence_manager::SequenceManager::GetTaskRunnerForCurrentTask

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager.h, строка 150 · prototype

```
scoped_refptr<SequencedTaskRunner> base::sequence_manager::SequenceManager::GetTaskRunnerForCurrentTask()
```

Явное объявление · строки 150–150

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1995716"></a>

## base::sequence_manager::SequenceManager::BindToMessagePump

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager.h, строка 155 · prototype

```
void base::sequence_manager::SequenceManager::BindToMessagePump(std::unique_ptr<MessagePump> message_pump)
```

Явное объявление · строки 155–155

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1995717"></a>

## base::sequence_manager::SequenceManager::SetObserver

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager.h, строка 160 · prototype

```
void base::sequence_manager::SequenceManager::SetObserver(Observer * observer)
```

Явное объявление · строки 160–160

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1995718"></a>

## base::sequence_manager::SequenceManager::AddTaskTimeObserver

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager.h, строка 163 · prototype

```
void base::sequence_manager::SequenceManager::AddTaskTimeObserver(TaskTimeObserver * task_time_observer)
```

Явное объявление · строки 163–163

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1995719"></a>

## base::sequence_manager::SequenceManager::RemoveTaskTimeObserver

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager.h, строка 164 · prototype

```
void base::sequence_manager::SequenceManager::RemoveTaskTimeObserver(TaskTimeObserver * task_time_observer)
```

Явное объявление · строки 164–164

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1995720"></a>

## base::sequence_manager::SequenceManager::SetTimeDomain

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager.h, строка 174 · prototype

```
void base::sequence_manager::SequenceManager::SetTimeDomain(TimeDomain * time_domain)
```

Явное объявление · строки 174–174

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1995721"></a>

## base::sequence_manager::SequenceManager::ResetTimeDomain

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager.h, строка 177 · prototype

```
void base::sequence_manager::SequenceManager::ResetTimeDomain()
```

Явное объявление · строки 177–177

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1995722"></a>

## base::sequence_manager::SequenceManager::GetTickClock

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager.h, строка 179 · prototype

```
const TickClock * base::sequence_manager::SequenceManager::GetTickClock() const
```

Явное объявление · строки 179–179

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1995723"></a>

## base::sequence_manager::SequenceManager::NowTicks

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager.h, строка 180 · prototype

```
TimeTicks base::sequence_manager::SequenceManager::NowTicks() const
```

Явное объявление · строки 180–180

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1995724"></a>

## base::sequence_manager::SequenceManager::GetNextDelayedWakeUp

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager.h, строка 185 · prototype

```
absl::optional<WakeUp> base::sequence_manager::SequenceManager::GetNextDelayedWakeUp() const
```

Явное объявление · строки 185–185

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1995725"></a>

## base::sequence_manager::SequenceManager::SetDefaultTaskRunner

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager.h, строка 189 · prototype

```
void base::sequence_manager::SequenceManager::SetDefaultTaskRunner(scoped_refptr<SingleThreadTaskRunner> task_runner)
```

Явное объявление · строки 189–189

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1995726"></a>

## base::sequence_manager::SequenceManager::ReclaimMemory

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager.h, строка 194 · prototype

```
void base::sequence_manager::SequenceManager::ReclaimMemory()
```

Явное объявление · строки 194–194

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1995727"></a>

## base::sequence_manager::SequenceManager::GetAndClearSystemIsQuiescentBit

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager.h, строка 198 · prototype

```
bool base::sequence_manager::SequenceManager::GetAndClearSystemIsQuiescentBit()
```

Явное объявление · строки 198–198

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1995728"></a>

## base::sequence_manager::SequenceManager::SetWorkBatchSize

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager.h, строка 203 · prototype

```
void base::sequence_manager::SequenceManager::SetWorkBatchSize(int work_batch_size)
```

Явное объявление · строки 203–203

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1995729"></a>

## base::sequence_manager::SequenceManager::SetTimerSlack

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager.h, строка 207 · prototype

```
void base::sequence_manager::SequenceManager::SetTimerSlack(TimerSlack timer_slack)
```

Явное объявление · строки 207–207

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1995730"></a>

## base::sequence_manager::SequenceManager::EnableCrashKeys

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager.h, строка 212 · prototype

```
void base::sequence_manager::SequenceManager::EnableCrashKeys(const char * async_stack_crash_key)
```

Явное объявление · строки 212–212

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1995731"></a>

## base::sequence_manager::SequenceManager::GetMetricRecordingSettings

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager.h, строка 215 · prototype

```
const MetricRecordingSettings & base::sequence_manager::SequenceManager::GetMetricRecordingSettings() const
```

Явное объявление · строки 215–215

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1995732"></a>

## base::sequence_manager::SequenceManager::CreateTaskQueueWithType

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager.h, строка 221 · function

```
scoped_refptr<TaskQueueType> base::sequence_manager::SequenceManager::CreateTaskQueueWithType(const TaskQueue::Spec & spec,Args &&...args)
```

AST · строки 221–226

```
224 Возвращает WrapRefCounted(new TaskQueueType(CreateTaskQueueImpl(spec), spec, std::forward<Args>(args)...))
```

<a id="sym-1995733"></a>

## base::sequence_manager::SequenceManager::CreateTaskQueue

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager.h, строка 231 · prototype

```
scoped_refptr<TaskQueue> base::sequence_manager::SequenceManager::CreateTaskQueue(const TaskQueue::Spec & spec)
```

Явное объявление · строки 231–231

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1995734"></a>

## base::sequence_manager::SequenceManager::IsIdleForTesting

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager.h, строка 240 · prototype

```
bool base::sequence_manager::SequenceManager::IsIdleForTesting()
```

Явное объявление · строки 240–240

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1995735"></a>

## base::sequence_manager::SequenceManager::GetPendingTaskCountForTesting

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager.h, строка 243 · prototype

```
size_t base::sequence_manager::SequenceManager::GetPendingTaskCountForTesting() const
```

Явное объявление · строки 243–243

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1995736"></a>

## base::sequence_manager::SequenceManager::DescribeAllPendingTasks

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager.h, строка 246 · prototype

```
std::string base::sequence_manager::SequenceManager::DescribeAllPendingTasks() const
```

Явное объявление · строки 246–246

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1995737"></a>

## base::sequence_manager::SequenceManager::OnNativeWorkPending

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager.h, строка 256 · prototype

```
std::unique_ptr<NativeWorkHandle> base::sequence_manager::SequenceManager::OnNativeWorkPending(TaskQueue::QueuePriority priority)
```

Явное объявление · строки 256–256

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1995738"></a>

## base::sequence_manager::SequenceManager::PrioritizeYieldingToNative

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager.h, строка 262 · prototype

```
void base::sequence_manager::SequenceManager::PrioritizeYieldingToNative(base::TimeTicks prioritize_until)
```

Явное объявление · строки 262–262

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1995739"></a>

## base::sequence_manager::SequenceManager::EnablePeriodicYieldingToNative

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager.h, строка 268 · prototype

```
void base::sequence_manager::SequenceManager::EnablePeriodicYieldingToNative(base::TimeDelta interval)
```

Явное объявление · строки 268–268

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1995740"></a>

## base::sequence_manager::SequenceManager::AddTaskObserver

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager.h, строка 272 · prototype

```
void base::sequence_manager::SequenceManager::AddTaskObserver(TaskObserver * task_observer)
```

Явное объявление · строки 272–272

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1995741"></a>

## base::sequence_manager::SequenceManager::RemoveTaskObserver

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager.h, строка 276 · prototype

```
void base::sequence_manager::SequenceManager::RemoveTaskObserver(TaskObserver * task_observer)
```

Явное объявление · строки 276–276

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1995742"></a>

## base::sequence_manager::SequenceManager::CreateTaskQueueImpl

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager.h, строка 279 · prototype

```
std::unique_ptr<internal::TaskQueueImpl> base::sequence_manager::SequenceManager::CreateTaskQueueImpl(const TaskQueue::Spec & spec)
```

Явное объявление · строки 279–279

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1995743"></a>

## base::sequence_manager::SequenceManager::Settings::Builder::Builder

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager.h, строка 285 · prototype

```
base::sequence_manager::SequenceManager::Settings::Builder::Builder()
```

Вхождение вызова · строки 285–285

```
285 В теле другой функции вызывается Builder(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1995744"></a>

## base::sequence_manager::SequenceManager::Settings::Builder::~Builder

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager.h, строка 286 · prototype

```
base::sequence_manager::SequenceManager::Settings::Builder::~Builder()
```

Реализация для этой записи пока не установлена.

<a id="sym-1995745"></a>

## base::sequence_manager::SequenceManager::Settings::Builder::SetMessagePumpType

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager.h, строка 289 · prototype

```
Builder & base::sequence_manager::SequenceManager::Settings::Builder::SetMessagePumpType(MessagePumpType message_loop_type)
```

Комментарий исходника

```
Sets the MessagePumpType which is used to create a MessagePump.
```

<a id="sym-1995746"></a>

## base::sequence_manager::SequenceManager::Settings::Builder::SetRandomisedSamplingEnabled

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager.h, строка 291 · prototype

```
Builder & base::sequence_manager::SequenceManager::Settings::Builder::SetRandomisedSamplingEnabled(bool randomised_sampling_enabled)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995747"></a>

## base::sequence_manager::SequenceManager::Settings::Builder::SetTickClock

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager.h, строка 294 · prototype

```
Builder & base::sequence_manager::SequenceManager::Settings::Builder::SetTickClock(const TickClock * clock)
```

Комментарий исходника

```
Sets the TickClock the SequenceManager uses to obtain Now.
```

<a id="sym-1995748"></a>

## base::sequence_manager::SequenceManager::Settings::Builder::SetAddQueueTimeToTasks

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager.h, строка 297 · prototype

```
Builder & base::sequence_manager::SequenceManager::Settings::Builder::SetAddQueueTimeToTasks(bool add_queue_time_to_tasks)
```

Комментарий исходника

```
Whether or not queueing timestamp will be added to tasks.
```

<a id="sym-1995749"></a>

## base::sequence_manager::SequenceManager::Settings::Builder::SetTaskLogging

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager.h, строка 301 · prototype

```
Builder & base::sequence_manager::SequenceManager::Settings::Builder::SetTaskLogging(TaskLogging task_execution_logging)
```

Комментарий исходника

```
Controls task execution logging.
```

<a id="sym-1995750"></a>

## base::sequence_manager::SequenceManager::Settings::Builder::SetLogPostTask

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager.h, строка 304 · prototype

```
Builder & base::sequence_manager::SequenceManager::Settings::Builder::SetLogPostTask(bool log_post_task)
```

Комментарий исходника

```
Whether or not PostTask will emit a debug log.
```

<a id="sym-1995751"></a>

## base::sequence_manager::SequenceManager::Settings::Builder::SetLogTaskDelayExpiry

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager.h, строка 308 · prototype

```
Builder & base::sequence_manager::SequenceManager::Settings::Builder::SetLogTaskDelayExpiry(bool log_task_delay_expiry)
```

Комментарий исходника

```
Whether or not debug logs will be emitted when a delayed task becomes
eligible to run.
```

<a id="sym-1995752"></a>

## base::sequence_manager::SequenceManager::Settings::Builder::SetPerPriorityCrossThreadTaskDelay

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager.h, строка 312 · prototype

```
Builder & base::sequence_manager::SequenceManager::Settings::Builder::SetPerPriorityCrossThreadTaskDelay(std::array<TimeDelta,TaskQueue::kQueuePriorityCount> per_priority_cross_thread_task_delay)
```

Комментарий исходника

```
Scheduler policy induced raciness is an area of concern. This lets us
apply an extra delay per priority for cross thread posting.
```

<a id="sym-1995753"></a>

## base::sequence_manager::SequenceManager::Settings::Builder::SetPerPrioritySameThreadTaskDelay

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager.h, строка 318 · prototype

```
Builder & base::sequence_manager::SequenceManager::Settings::Builder::SetPerPrioritySameThreadTaskDelay(std::array<TimeDelta,TaskQueue::kQueuePriorityCount> per_priority_same_thread_task_delay)
```

Комментарий исходника

```
Scheduler policy induced raciness is an area of concern. This lets us
apply an extra delay per priority for same thread posting.
```

<a id="sym-1995754"></a>

## base::sequence_manager::SequenceManager::Settings::Builder::SetRandomTaskSelectionSeed

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager.h, строка 325 · prototype

```
Builder & base::sequence_manager::SequenceManager::Settings::Builder::SetRandomTaskSelectionSeed(uint64_t random_task_selection_seed)
```

Комментарий исходника

```
If not zero this seeds a PRNG used by the task selection logic to choose a
random TaskQueue for a given priority rather than the TaskQueue with the
oldest EnqueueOrder.
```

<a id="sym-1995755"></a>

## base::sequence_manager::SequenceManager::Settings::Builder::Build

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager.h, строка 328 · prototype

```
Settings base::sequence_manager::SequenceManager::Settings::Builder::Build()
```

Реализация для этой записи пока не установлена.

<a id="sym-1995756"></a>

## base::sequence_manager::CreateSequenceManagerOnCurrentThread

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager.h, строка 338 · prototype

```
BASE_EXPORT std::unique_ptr<SequenceManager> base::sequence_manager::CreateSequenceManagerOnCurrentThread(SequenceManager::Settings settings)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995757"></a>

## base::sequence_manager::CreateSequenceManagerOnCurrentThreadWithPump

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager.h, строка 344 · prototype

```
BASE_EXPORT std::unique_ptr<SequenceManager> base::sequence_manager::CreateSequenceManagerOnCurrentThreadWithPump(std::unique_ptr<MessagePump> message_pump,SequenceManager::Settings settings=SequenceManager::Settings ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1995758"></a>

## base::sequence_manager::CreateUnboundSequenceManager

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager.h, строка 352 · prototype

```
BASE_EXPORT std::unique_ptr<SequenceManager> base::sequence_manager::CreateUnboundSequenceManager(SequenceManager::Settings settings=SequenceManager::Settings ())
```

Комментарий исходника

```
Create an unbound SequenceManager (typically for a future thread or because
additional setup is required before binding). The SequenceManager can be
initialized on the current thread and then needs to be bound and initialized
on the target thread by calling one of the Bind*() methods.
```

<a id="sym-1995759"></a>

## base::sequence_manager::internal::SequenceManagerImpl::SequenceManagerImpl

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager_impl.h, строка 86 · prototype

```
base::sequence_manager::internal::SequenceManagerImpl::SequenceManagerImpl(const SequenceManagerImpl &)
```

Явное объявление · строки 86–86

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1995760"></a>

## base::sequence_manager::internal::SequenceManagerImpl::operator =

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager_impl.h, строка 87 · prototype

```
SequenceManagerImpl & base::sequence_manager::internal::SequenceManagerImpl::operator =(const SequenceManagerImpl &)
```

Явное объявление · строки 87–87

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1995761"></a>

## base::sequence_manager::internal::SequenceManagerImpl::CreateOnCurrentThread

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager_impl.h, строка 94 · prototype

```
std::unique_ptr<SequenceManagerImpl> base::sequence_manager::internal::SequenceManagerImpl::CreateOnCurrentThread(SequenceManager::Settings settings=SequenceManager::Settings ())
```

Комментарий исходника

```
Assume direct control over current thread and create a SequenceManager.
This function should be called only once per thread.
This function assumes that a task execution environment is already
initialized for the current thread.
```

<a id="sym-1995762"></a>

## base::sequence_manager::internal::SequenceManagerImpl::CreateUnbound

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager_impl.h, строка 101 · prototype

```
std::unique_ptr<SequenceManagerImpl> base::sequence_manager::internal::SequenceManagerImpl::CreateUnbound(SequenceManager::Settings settings)
```

Комментарий исходника

```
Create an unbound SequenceManager (typically for a future thread). The
SequenceManager can be initialized on the current thread and then needs to
be bound and initialized on the target thread by calling one of the Bind*()
methods.
```

<a id="sym-1995763"></a>

## base::sequence_manager::internal::SequenceManagerImpl::InitializeFeatures

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager_impl.h, строка 106 · prototype

```
void base::sequence_manager::internal::SequenceManagerImpl::InitializeFeatures()
```

Комментарий исходника

```
Initializes the state of all the sequence manager features. Must be invoked
after FeatureList initialization.
```

<a id="sym-1995764"></a>

## base::sequence_manager::internal::SequenceManagerImpl::ApplyNoWakeUpsForCanceledTasks

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager_impl.h, строка 111 · prototype

```
void base::sequence_manager::internal::SequenceManagerImpl::ApplyNoWakeUpsForCanceledTasks()
```

Комментарий исходника

```
Sets the global cached state of the NoWakeUpsForCanceledTasks feature
according to its enabled state. Must be invoked after FeatureList
initialization.
```

<a id="sym-1995765"></a>

## base::sequence_manager::internal::SequenceManagerImpl::ResetNoWakeUpsForCanceledTasksForTesting

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager_impl.h, строка 115 · prototype

```
void base::sequence_manager::internal::SequenceManagerImpl::ResetNoWakeUpsForCanceledTasksForTesting()
```

Комментарий исходника

```
Resets the global cached state of the NoWakeUpsForCanceledTasks feature
according to its default state.
```

<a id="sym-1995766"></a>

## base::sequence_manager::internal::SequenceManagerImpl::MaybeEmitTaskDetails

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager_impl.h, строка 117 · prototype

```
void base::sequence_manager::internal::SequenceManagerImpl::MaybeEmitTaskDetails(perfetto::EventContext & ctx,const SequencedTaskSource::SelectedTask & selected_task)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995767"></a>

## base::sequence_manager::internal::SequenceManagerImpl::BindToCurrentThread

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager_impl.h, строка 122 · prototype

```
void base::sequence_manager::internal::SequenceManagerImpl::BindToCurrentThread()
```

Комментарий исходника

```
SequenceManager implementation:
```

<a id="sym-1995768"></a>

## base::sequence_manager::internal::SequenceManagerImpl::GetTaskRunnerForCurrentTask

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager_impl.h, строка 123 · prototype

```
scoped_refptr<SequencedTaskRunner> base::sequence_manager::internal::SequenceManagerImpl::GetTaskRunnerForCurrentTask()
```

Реализация для этой записи пока не установлена.

<a id="sym-1995769"></a>

## base::sequence_manager::internal::SequenceManagerImpl::BindToMessagePump

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager_impl.h, строка 124 · prototype

```
void base::sequence_manager::internal::SequenceManagerImpl::BindToMessagePump(std::unique_ptr<MessagePump> message_pump)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995770"></a>

## base::sequence_manager::internal::SequenceManagerImpl::SetObserver

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager_impl.h, строка 125 · prototype

```
void base::sequence_manager::internal::SequenceManagerImpl::SetObserver(Observer * observer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995771"></a>

## base::sequence_manager::internal::SequenceManagerImpl::AddTaskTimeObserver

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager_impl.h, строка 126 · prototype

```
void base::sequence_manager::internal::SequenceManagerImpl::AddTaskTimeObserver(TaskTimeObserver * task_time_observer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995772"></a>

## base::sequence_manager::internal::SequenceManagerImpl::RemoveTaskTimeObserver

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager_impl.h, строка 127 · prototype

```
void base::sequence_manager::internal::SequenceManagerImpl::RemoveTaskTimeObserver(TaskTimeObserver * task_time_observer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995773"></a>

## base::sequence_manager::internal::SequenceManagerImpl::SetTimeDomain

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager_impl.h, строка 128 · prototype

```
void base::sequence_manager::internal::SequenceManagerImpl::SetTimeDomain(TimeDomain * time_domain)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995774"></a>

## base::sequence_manager::internal::SequenceManagerImpl::ResetTimeDomain

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager_impl.h, строка 129 · prototype

```
void base::sequence_manager::internal::SequenceManagerImpl::ResetTimeDomain()
```

Реализация для этой записи пока не установлена.

<a id="sym-1995775"></a>

## base::sequence_manager::internal::SequenceManagerImpl::GetTickClock

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager_impl.h, строка 130 · prototype

```
const TickClock * base::sequence_manager::internal::SequenceManagerImpl::GetTickClock() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1995776"></a>

## base::sequence_manager::internal::SequenceManagerImpl::NowTicks

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager_impl.h, строка 131 · prototype

```
TimeTicks base::sequence_manager::internal::SequenceManagerImpl::NowTicks() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1995777"></a>

## base::sequence_manager::internal::SequenceManagerImpl::SetDefaultTaskRunner

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager_impl.h, строка 132 · prototype

```
void base::sequence_manager::internal::SequenceManagerImpl::SetDefaultTaskRunner(scoped_refptr<SingleThreadTaskRunner> task_runner)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995778"></a>

## base::sequence_manager::internal::SequenceManagerImpl::ReclaimMemory

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager_impl.h, строка 134 · prototype

```
void base::sequence_manager::internal::SequenceManagerImpl::ReclaimMemory()
```

Реализация для этой записи пока не установлена.

<a id="sym-1995779"></a>

## base::sequence_manager::internal::SequenceManagerImpl::GetAndClearSystemIsQuiescentBit

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager_impl.h, строка 135 · prototype

```
bool base::sequence_manager::internal::SequenceManagerImpl::GetAndClearSystemIsQuiescentBit()
```

Реализация для этой записи пока не установлена.

<a id="sym-1995780"></a>

## base::sequence_manager::internal::SequenceManagerImpl::SetWorkBatchSize

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager_impl.h, строка 136 · prototype

```
void base::sequence_manager::internal::SequenceManagerImpl::SetWorkBatchSize(int work_batch_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995781"></a>

## base::sequence_manager::internal::SequenceManagerImpl::SetTimerSlack

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager_impl.h, строка 137 · prototype

```
void base::sequence_manager::internal::SequenceManagerImpl::SetTimerSlack(TimerSlack timer_slack)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995782"></a>

## base::sequence_manager::internal::SequenceManagerImpl::EnableCrashKeys

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager_impl.h, строка 138 · prototype

```
void base::sequence_manager::internal::SequenceManagerImpl::EnableCrashKeys(const char * async_stack_crash_key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995783"></a>

## base::sequence_manager::internal::SequenceManagerImpl::GetMetricRecordingSettings

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager_impl.h, строка 139 · prototype

```
const MetricRecordingSettings & base::sequence_manager::internal::SequenceManagerImpl::GetMetricRecordingSettings() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1995784"></a>

## base::sequence_manager::internal::SequenceManagerImpl::GetPendingTaskCountForTesting

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager_impl.h, строка 140 · prototype

```
size_t base::sequence_manager::internal::SequenceManagerImpl::GetPendingTaskCountForTesting() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1995785"></a>

## base::sequence_manager::internal::SequenceManagerImpl::CreateTaskQueue

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager_impl.h, строка 141 · prototype

```
scoped_refptr<TaskQueue> base::sequence_manager::internal::SequenceManagerImpl::CreateTaskQueue(const TaskQueue::Spec & spec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995786"></a>

## base::sequence_manager::internal::SequenceManagerImpl::DescribeAllPendingTasks

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager_impl.h, строка 143 · prototype

```
std::string base::sequence_manager::internal::SequenceManagerImpl::DescribeAllPendingTasks() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1995787"></a>

## base::sequence_manager::internal::SequenceManagerImpl::OnNativeWorkPending

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager_impl.h, строка 144 · prototype

```
std::unique_ptr<NativeWorkHandle> base::sequence_manager::internal::SequenceManagerImpl::OnNativeWorkPending(TaskQueue::QueuePriority priority)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995788"></a>

## base::sequence_manager::internal::SequenceManagerImpl::PrioritizeYieldingToNative

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager_impl.h, строка 146 · prototype

```
void base::sequence_manager::internal::SequenceManagerImpl::PrioritizeYieldingToNative(base::TimeTicks prioritize_until)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995789"></a>

## base::sequence_manager::internal::SequenceManagerImpl::EnablePeriodicYieldingToNative

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager_impl.h, строка 147 · prototype

```
void base::sequence_manager::internal::SequenceManagerImpl::EnablePeriodicYieldingToNative(base::TimeDelta interval)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995790"></a>

## base::sequence_manager::internal::SequenceManagerImpl::AddTaskObserver

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager_impl.h, строка 148 · prototype

```
void base::sequence_manager::internal::SequenceManagerImpl::AddTaskObserver(TaskObserver * task_observer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995791"></a>

## base::sequence_manager::internal::SequenceManagerImpl::RemoveTaskObserver

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager_impl.h, строка 149 · prototype

```
void base::sequence_manager::internal::SequenceManagerImpl::RemoveTaskObserver(TaskObserver * task_observer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995792"></a>

## base::sequence_manager::internal::SequenceManagerImpl::GetNextDelayedWakeUp

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager_impl.h, строка 150 · prototype

```
absl::optional<WakeUp> base::sequence_manager::internal::SequenceManagerImpl::GetNextDelayedWakeUp() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1995793"></a>

## base::sequence_manager::internal::SequenceManagerImpl::SelectNextTask

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager_impl.h, строка 153 · prototype

```
absl::optional<SelectedTask> base::sequence_manager::internal::SequenceManagerImpl::SelectNextTask(LazyNow & lazy_now,SelectTaskOption option=SelectTaskOption::kDefault)
```

Комментарий исходника

```
SequencedTaskSource implementation:
```

<a id="sym-1995794"></a>

## base::sequence_manager::internal::SequenceManagerImpl::DidRunTask

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager_impl.h, строка 156 · prototype

```
void base::sequence_manager::internal::SequenceManagerImpl::DidRunTask(LazyNow & lazy_now)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995795"></a>

## base::sequence_manager::internal::SequenceManagerImpl::RemoveAllCanceledDelayedTasksFromFront

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager_impl.h, строка 157 · prototype

```
void base::sequence_manager::internal::SequenceManagerImpl::RemoveAllCanceledDelayedTasksFromFront(LazyNow * lazy_now)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995796"></a>

## base::sequence_manager::internal::SequenceManagerImpl::GetPendingWakeUp

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager_impl.h, строка 158 · prototype

```
absl::optional<WakeUp> base::sequence_manager::internal::SequenceManagerImpl::GetPendingWakeUp(LazyNow * lazy_now,SelectTaskOption option=SelectTaskOption::kDefault) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1995797"></a>

## base::sequence_manager::internal::SequenceManagerImpl::HasPendingHighResolutionTasks

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager_impl.h, строка 161 · prototype

```
bool base::sequence_manager::internal::SequenceManagerImpl::HasPendingHighResolutionTasks()
```

Реализация для этой записи пока не установлена.

<a id="sym-1995798"></a>

## base::sequence_manager::internal::SequenceManagerImpl::OnSystemIdle

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager_impl.h, строка 162 · prototype

```
bool base::sequence_manager::internal::SequenceManagerImpl::OnSystemIdle()
```

Реализация для этой записи пока не установлена.

<a id="sym-1995799"></a>

## base::sequence_manager::internal::SequenceManagerImpl::AddDestructionObserver

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager_impl.h, строка 164 · prototype

```
void base::sequence_manager::internal::SequenceManagerImpl::AddDestructionObserver(CurrentThread::DestructionObserver * destruction_observer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995800"></a>

## base::sequence_manager::internal::SequenceManagerImpl::RemoveDestructionObserver

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager_impl.h, строка 166 · prototype

```
void base::sequence_manager::internal::SequenceManagerImpl::RemoveDestructionObserver(CurrentThread::DestructionObserver * destruction_observer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995801"></a>

## base::sequence_manager::internal::SequenceManagerImpl::RegisterOnNextIdleCallback

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager_impl.h, строка 168 · prototype

```
void base::sequence_manager::internal::SequenceManagerImpl::RegisterOnNextIdleCallback(OnceClosure on_next_idle_callback)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995802"></a>

## base::sequence_manager::internal::SequenceManagerImpl::SetTaskRunner

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager_impl.h, строка 170 · prototype

```
void base::sequence_manager::internal::SequenceManagerImpl::SetTaskRunner(scoped_refptr<SingleThreadTaskRunner> task_runner)
```

Комментарий исходника

```
TODO(alexclarke): Remove this as part of https://crbug.com/825327.
```

<a id="sym-1995803"></a>

## base::sequence_manager::internal::SequenceManagerImpl::GetTaskRunner

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager_impl.h, строка 172 · prototype

```
scoped_refptr<SingleThreadTaskRunner> base::sequence_manager::internal::SequenceManagerImpl::GetTaskRunner()
```

Комментарий исходника

```
TODO(alexclarke): Remove this as part of https://crbug.com/825327.
```

<a id="sym-1995804"></a>

## base::sequence_manager::internal::SequenceManagerImpl::IsBoundToCurrentThread

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager_impl.h, строка 173 · prototype

```
bool base::sequence_manager::internal::SequenceManagerImpl::IsBoundToCurrentThread() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1995805"></a>

## base::sequence_manager::internal::SequenceManagerImpl::GetMessagePump

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager_impl.h, строка 174 · prototype

```
MessagePump * base::sequence_manager::internal::SequenceManagerImpl::GetMessagePump() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1995806"></a>

## base::sequence_manager::internal::SequenceManagerImpl::IsType

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager_impl.h, строка 175 · prototype

```
bool base::sequence_manager::internal::SequenceManagerImpl::IsType(MessagePumpType type) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1995807"></a>

## base::sequence_manager::internal::SequenceManagerImpl::SetAddQueueTimeToTasks

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager_impl.h, строка 176 · prototype

```
void base::sequence_manager::internal::SequenceManagerImpl::SetAddQueueTimeToTasks(bool enable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995808"></a>

## base::sequence_manager::internal::SequenceManagerImpl::SetTaskExecutionAllowed

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager_impl.h, строка 177 · prototype

```
void base::sequence_manager::internal::SequenceManagerImpl::SetTaskExecutionAllowed(bool allowed)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995809"></a>

## base::sequence_manager::internal::SequenceManagerImpl::IsTaskExecutionAllowed

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager_impl.h, строка 178 · prototype

```
bool base::sequence_manager::internal::SequenceManagerImpl::IsTaskExecutionAllowed() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1995810"></a>

## base::sequence_manager::internal::SequenceManagerImpl::AttachToMessagePump

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager_impl.h, строка 180 · prototype

```
void base::sequence_manager::internal::SequenceManagerImpl::AttachToMessagePump()
```

Реализация для этой записи пока не установлена.

<a id="sym-1995811"></a>

## base::sequence_manager::internal::SequenceManagerImpl::IsIdleForTesting

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager_impl.h, строка 182 · prototype

```
bool base::sequence_manager::internal::SequenceManagerImpl::IsIdleForTesting()
```

Реализация для этой записи пока не установлена.

<a id="sym-1995812"></a>

## base::sequence_manager::internal::SequenceManagerImpl::EnableMessagePumpTimeKeeperMetrics

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager_impl.h, строка 183 · prototype

```
void base::sequence_manager::internal::SequenceManagerImpl::EnableMessagePumpTimeKeeperMetrics(const char * thread_name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995813"></a>

## base::sequence_manager::internal::SequenceManagerImpl::ScheduleWork

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager_impl.h, строка 186 · prototype

```
void base::sequence_manager::internal::SequenceManagerImpl::ScheduleWork()
```

Комментарий исходника

```
Requests that a task to process work is scheduled.
```

<a id="sym-1995814"></a>

## base::sequence_manager::internal::SequenceManagerImpl::currently_executing_task_queue

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager_impl.h, строка 190 · prototype

```
internal::TaskQueueImpl * base::sequence_manager::internal::SequenceManagerImpl::currently_executing_task_queue() const
```

Комментарий исходника

```
Returns the currently executing TaskQueue if any. Must be called on the
thread this class was created on.
```

<a id="sym-1995815"></a>

## base::sequence_manager::internal::SequenceManagerImpl::UnregisterTaskQueueImpl

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager_impl.h, строка 194 · prototype

```
void base::sequence_manager::internal::SequenceManagerImpl::UnregisterTaskQueueImpl(std::unique_ptr<internal::TaskQueueImpl> task_queue)
```

Комментарий исходника

```
Unregisters a TaskQueue previously created by |NewTaskQueue()|.
No tasks will run on this queue after this call.
```

<a id="sym-1995816"></a>

## base::sequence_manager::internal::SequenceManagerImpl::ShutdownTaskQueueGracefully

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager_impl.h, строка 198 · prototype

```
void base::sequence_manager::internal::SequenceManagerImpl::ShutdownTaskQueueGracefully(std::unique_ptr<internal::TaskQueueImpl> task_queue)
```

Комментарий исходника

```
Schedule a call to UnregisterTaskQueueImpl as soon as it's safe to do so.
```

<a id="sym-1995817"></a>

## base::sequence_manager::internal::SequenceManagerImpl::associated_thread

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager_impl.h, строка 201 · function

```
scoped_refptr<const AssociatedThreadId> base::sequence_manager::internal::SequenceManagerImpl::associated_thread() const
```

AST · строки 201–203

```
202 Возвращает associated_thread_
```

<a id="sym-1995818"></a>

## base::sequence_manager::internal::SequenceManagerImpl::settings

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager_impl.h, строка 205 · function

```
const Settings & base::sequence_manager::internal::SequenceManagerImpl::settings() const
```

Границы Ctags · строки 205–205

```
205 Возвращает settings_
```

<a id="sym-1995819"></a>

## base::sequence_manager::internal::SequenceManagerImpl::GetWeakPtr

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager_impl.h, строка 207 · prototype

```
WeakPtr<SequenceManagerImpl> base::sequence_manager::internal::SequenceManagerImpl::GetWeakPtr()
```

Реализация для этой записи пока не установлена.

<a id="sym-1995820"></a>

## base::sequence_manager::internal::SequenceManagerImpl::CreateThreadControllerImplForCurrentThread

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager_impl.h, строка 214 · prototype

```
std::unique_ptr<ThreadControllerImpl> base::sequence_manager::internal::SequenceManagerImpl::CreateThreadControllerImplForCurrentThread(const TickClock * clock)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995821"></a>

## base::sequence_manager::internal::SequenceManagerImpl::SequenceManagerImpl

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager_impl.h, строка 218 · prototype

```
base::sequence_manager::internal::SequenceManagerImpl::SequenceManagerImpl(std::unique_ptr<internal::ThreadController> controller,SequenceManager::Settings settings=Settings ())
```

Комментарий исходника

```
Create a task queue manager where |controller| controls the thread
on which the tasks are eventually run.
```

<a id="sym-1995822"></a>

## base::sequence_manager::internal::SequenceManagerImpl::GetCurrent

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager_impl.h, строка 231 · prototype

```
SequenceManagerImpl * base::sequence_manager::internal::SequenceManagerImpl::GetCurrent()
```

Комментарий исходника

```
Returns the SequenceManager running the
current thread. It must only be used on the thread it was obtained.
Only to be used by CurrentThread for the moment
```

<a id="sym-1995823"></a>

## base::sequence_manager::internal::SequenceManagerImpl::ExecutingTask::ExecutingTask

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager_impl.h, строка 250 · function

```
base::sequence_manager::internal::SequenceManagerImpl::ExecutingTask::ExecutingTask(Task && task,internal::TaskQueueImpl * task_queue,TaskQueue::TaskTiming task_timing)
```

AST · строки 250–258

```
253 Инициализирует — : pending_task(std::move(task)), task_queue(task_queue), task_queue_name(task_queue->GetProtoName()), task_timing(task_timing), priority(task_queue->GetQueuePriority()), task_type(pending_task.task_type)
258 Пустое тело функции.
```

<a id="sym-1995824"></a>

## base::sequence_manager::internal::SequenceManagerImpl::MainThreadOnly::MainThreadOnly

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager_impl.h, строка 276 · prototype

```
base::sequence_manager::internal::SequenceManagerImpl::MainThreadOnly::MainThreadOnly(SequenceManagerImpl * sequence_manager,const scoped_refptr<AssociatedThreadId> & associated_thread,const SequenceManager::Settings & settings,const base::TickClock * clock)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995825"></a>

## base::sequence_manager::internal::SequenceManagerImpl::MainThreadOnly::~MainThreadOnly

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager_impl.h, строка 281 · prototype

```
base::sequence_manager::internal::SequenceManagerImpl::MainThreadOnly::~MainThreadOnly()
```

Реализация для этой записи пока не установлена.

<a id="sym-1995826"></a>

## base::sequence_manager::internal::SequenceManagerImpl::CompleteInitializationOnBoundThread

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager_impl.h, строка 349 · prototype

```
void base::sequence_manager::internal::SequenceManagerImpl::CompleteInitializationOnBoundThread()
```

Реализация для этой записи пока не установлена.

<a id="sym-1995827"></a>

## base::sequence_manager::internal::SequenceManagerImpl::OnTaskQueueEnabled

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager_impl.h, строка 352 · prototype

```
void base::sequence_manager::internal::SequenceManagerImpl::OnTaskQueueEnabled(internal::TaskQueueImpl * queue)
```

Комментарий исходника

```
TaskQueueSelector::Observer:
```

<a id="sym-1995828"></a>

## base::sequence_manager::internal::SequenceManagerImpl::OnBeginNestedRunLoop

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager_impl.h, строка 355 · prototype

```
void base::sequence_manager::internal::SequenceManagerImpl::OnBeginNestedRunLoop()
```

Комментарий исходника

```
RunLoop::NestingObserver:
```

<a id="sym-1995829"></a>

## base::sequence_manager::internal::SequenceManagerImpl::OnExitNestedRunLoop

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager_impl.h, строка 356 · prototype

```
void base::sequence_manager::internal::SequenceManagerImpl::OnExitNestedRunLoop()
```

Реализация для этой записи пока не установлена.

<a id="sym-1995830"></a>

## base::sequence_manager::internal::SequenceManagerImpl::SetNextWakeUp

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager_impl.h, строка 361 · prototype

```
void base::sequence_manager::internal::SequenceManagerImpl::SetNextWakeUp(LazyNow * lazy_now,absl::optional<WakeUp> wake_up)
```

Комментарий исходника

```
Schedules next wake-up at the given time, canceling any previous requests.
Use absl::nullopt to cancel a wake-up. Must be called on the thread this
class was created on.
```

<a id="sym-1995831"></a>

## base::sequence_manager::internal::SequenceManagerImpl::WillQueueTask

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager_impl.h, строка 366 · prototype

```
void base::sequence_manager::internal::SequenceManagerImpl::WillQueueTask(Task * pending_task)
```

Комментарий исходника

```
Called by the task queue to inform this SequenceManager of a task that's
about to be queued. This SequenceManager may use this opportunity to add
metadata to |pending_task| before it is moved into the queue.
```

<a id="sym-1995832"></a>

## base::sequence_manager::internal::SequenceManagerImpl::MoveReadyDelayedTasksToWorkQueues

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager_impl.h, строка 372 · prototype

```
void base::sequence_manager::internal::SequenceManagerImpl::MoveReadyDelayedTasksToWorkQueues(LazyNow * lazy_now)
```

Комментарий исходника

```
Enqueues onto delayed WorkQueues all delayed tasks which must run now
(cannot be postponed) and possibly some delayed tasks which can run now but
could be postponed (due to how tasks are stored, it is not possible to
retrieve all such tasks efficiently) and reloads any empty work queues.
```

<a id="sym-1995833"></a>

## base::sequence_manager::internal::SequenceManagerImpl::NotifyWillProcessTask

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager_impl.h, строка 374 · prototype

```
void base::sequence_manager::internal::SequenceManagerImpl::NotifyWillProcessTask(ExecutingTask * task,LazyNow * time_before_task)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995834"></a>

## base::sequence_manager::internal::SequenceManagerImpl::NotifyDidProcessTask

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager_impl.h, строка 375 · prototype

```
void base::sequence_manager::internal::SequenceManagerImpl::NotifyDidProcessTask(ExecutingTask * task,LazyNow * time_after_task)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995835"></a>

## base::sequence_manager::internal::SequenceManagerImpl::GetNextSequenceNumber

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager_impl.h, строка 377 · prototype

```
EnqueueOrder base::sequence_manager::internal::SequenceManagerImpl::GetNextSequenceNumber()
```

Реализация для этой записи пока не установлена.

<a id="sym-1995836"></a>

## base::sequence_manager::internal::SequenceManagerImpl::GetAddQueueTimeToTasks

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager_impl.h, строка 379 · prototype

```
bool base::sequence_manager::internal::SequenceManagerImpl::GetAddQueueTimeToTasks()
```

Реализация для этой записи пока не установлена.

<a id="sym-1995837"></a>

## base::sequence_manager::internal::SequenceManagerImpl::AsValueWithSelectorResultForTracing

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager_impl.h, строка 382 · prototype

```
std::unique_ptr<trace_event::ConvertableToTraceFormat> base::sequence_manager::internal::SequenceManagerImpl::AsValueWithSelectorResultForTracing(internal::WorkQueue * selected_work_queue,bool force_verbose) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1995838"></a>

## base::sequence_manager::internal::SequenceManagerImpl::AsValueWithSelectorResult

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager_impl.h, строка 384 · prototype

```
Value::Dict base::sequence_manager::internal::SequenceManagerImpl::AsValueWithSelectorResult(internal::WorkQueue * selected_work_queue,bool force_verbose) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1995839"></a>

## base::sequence_manager::internal::SequenceManagerImpl::GetFlagToRequestReloadForEmptyQueue

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager_impl.h, строка 393 · prototype

```
AtomicFlagSet::AtomicFlag base::sequence_manager::internal::SequenceManagerImpl::GetFlagToRequestReloadForEmptyQueue(TaskQueueImpl * task_queue)
```

Комментарий исходника

```
Used in construction of TaskQueueImpl to obtain an AtomicFlag which it can
use to request reload by ReloadEmptyWorkQueues. The lifetime of
TaskQueueImpl is managed by this class and the handle will be released by
TaskQueueImpl::UnregisterTaskQueue which is always called before the
queue's destruction.
```

<a id="sym-1995840"></a>

## base::sequence_manager::internal::SequenceManagerImpl::ReloadEmptyWorkQueues

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager_impl.h, строка 398 · prototype

```
void base::sequence_manager::internal::SequenceManagerImpl::ReloadEmptyWorkQueues() const
```

Комментарий исходника

```
Calls |TakeImmediateIncomingQueueTasks| on all queues with their reload
flag set in |empty_queues_to_reload_|.
```

<a id="sym-1995841"></a>

## base::sequence_manager::internal::SequenceManagerImpl::CreateTaskQueueImpl

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager_impl.h, строка 400 · prototype

```
std::unique_ptr<internal::TaskQueueImpl> base::sequence_manager::internal::SequenceManagerImpl::CreateTaskQueueImpl(const TaskQueue::Spec & spec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995842"></a>

## base::sequence_manager::internal::SequenceManagerImpl::MaybeReclaimMemory

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager_impl.h, строка 405 · prototype

```
void base::sequence_manager::internal::SequenceManagerImpl::MaybeReclaimMemory()
```

Комментарий исходника

```
Periodically reclaims memory by sweeping away canceled tasks and shrinking
buffers.
```

<a id="sym-1995843"></a>

## base::sequence_manager::internal::SequenceManagerImpl::CleanUpQueues

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager_impl.h, строка 408 · prototype

```
void base::sequence_manager::internal::SequenceManagerImpl::CleanUpQueues()
```

Комментарий исходника

```
Deletes queues marked for deletion and empty queues marked for shutdown.
```

<a id="sym-1995844"></a>

## base::sequence_manager::internal::SequenceManagerImpl::RemoveAllCanceledTasksFromFrontOfWorkQueues

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager_impl.h, строка 410 · prototype

```
void base::sequence_manager::internal::SequenceManagerImpl::RemoveAllCanceledTasksFromFrontOfWorkQueues()
```

Реализация для этой записи пока не установлена.

<a id="sym-1995845"></a>

## base::sequence_manager::internal::SequenceManagerImpl::ShouldRecordTaskTiming

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager_impl.h, строка 412 · prototype

```
TaskQueue::TaskTiming::TimeRecordingPolicy base::sequence_manager::internal::SequenceManagerImpl::ShouldRecordTaskTiming(const internal::TaskQueueImpl * task_queue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995846"></a>

## base::sequence_manager::internal::SequenceManagerImpl::ShouldRecordCPUTimeForTask

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager_impl.h, строка 414 · prototype

```
bool base::sequence_manager::internal::SequenceManagerImpl::ShouldRecordCPUTimeForTask()
```

Реализация для этой записи пока не установлена.

<a id="sym-1995847"></a>

## base::sequence_manager::internal::SequenceManagerImpl::RecordCrashKeys

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager_impl.h, строка 418 · prototype

```
void base::sequence_manager::internal::SequenceManagerImpl::RecordCrashKeys(const PendingTask &)
```

Комментарий исходника

```
Write the async stack trace onto a crash key as whitespace-delimited hex
addresses.
```

<a id="sym-1995848"></a>

## base::sequence_manager::internal::SequenceManagerImpl::SelectNextTaskImpl

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager_impl.h, строка 422 · prototype

```
absl::optional<SelectedTask> base::sequence_manager::internal::SequenceManagerImpl::SelectNextTaskImpl(LazyNow & lazy_now,SelectTaskOption option)
```

Комментарий исходника

```
Helper to terminate all scoped trace events to allow starting new ones
in SelectNextTask().
```

<a id="sym-1995849"></a>

## base::sequence_manager::internal::SequenceManagerImpl::ShouldRunTaskOfPriority

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager_impl.h, строка 427 · prototype

```
bool base::sequence_manager::internal::SequenceManagerImpl::ShouldRunTaskOfPriority(TaskQueue::QueuePriority priority) const
```

Комментарий исходника

```
Check if a task of priority |priority| should run given the pending set of
native work.
```

<a id="sym-1995850"></a>

## base::sequence_manager::internal::SequenceManagerImpl::GetNextDelayedWakeUpWithOption

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager_impl.h, строка 432 · prototype

```
absl::optional<WakeUp> base::sequence_manager::internal::SequenceManagerImpl::GetNextDelayedWakeUpWithOption(SelectTaskOption option) const
```

Комментарий исходника

```
Returns a wake-up for the next delayed task which is not ripe for
execution, or nullopt if `option` is `kSkipDelayedTask` or there
are no such tasks (immediate tasks don't count).
```

<a id="sym-1995851"></a>

## base::sequence_manager::internal::SequenceManagerImpl::AdjustWakeUp

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager_impl.h, строка 439 · prototype

```
absl::optional<WakeUp> base::sequence_manager::internal::SequenceManagerImpl::AdjustWakeUp(absl::optional<WakeUp> wake_up,LazyNow * lazy_now) const
```

Комментарий исходника

```
Given a `wake_up` describing when the next delayed task should run, returns
a wake up that should be scheduled on the thread. `is_immediate()` if the
wake up should run immediately. `nullopt` if no wake up is required because
`wake_up` is `nullopt` or a `time_domain` is used.
```

<a id="sym-1995852"></a>

## base::sequence_manager::internal::SequenceManagerImpl::MaybeAddLeewayToTask

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager_impl.h, строка 442 · prototype

```
void base::sequence_manager::internal::SequenceManagerImpl::MaybeAddLeewayToTask(Task & task) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1995853"></a>

## base::sequence_manager::internal::SequenceManagerImpl::LogTaskDebugInfo

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager_impl.h, строка 445 · prototype

```
void base::sequence_manager::internal::SequenceManagerImpl::LogTaskDebugInfo(const internal::WorkQueue * work_queue) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1995854"></a>

## base::sequence_manager::internal::SequenceManagerImpl::InitializeTaskTiming

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager_impl.h, строка 450 · prototype

```
TaskQueue::TaskTiming base::sequence_manager::internal::SequenceManagerImpl::InitializeTaskTiming(internal::TaskQueueImpl * task_queue)
```

Комментарий исходника

```
Determines if wall time or thread time should be recorded for the next
task.
```

<a id="sym-1995855"></a>

## base::sequence_manager::internal::SequenceManagerImpl::main_thread_only

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager_impl.h, строка 468 · function

```
MainThreadOnly & base::sequence_manager::internal::SequenceManagerImpl::main_thread_only()
```

Границы Ctags · строки 468–471

```
469 Вызывает DCHECK_CALLED_ON_VALID_THREAD(associated_thread_->thread_checker)
470 Возвращает main_thread_only_
```

<a id="sym-1995856"></a>

## base::sequence_manager::internal::SequenceManagerImpl::main_thread_only

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager_impl.h, строка 472 · function

```
const MainThreadOnly & base::sequence_manager::internal::SequenceManagerImpl::main_thread_only() const
```

Границы Ctags · строки 472–475

```
473 Вызывает DCHECK_CALLED_ON_VALID_THREAD(associated_thread_->thread_checker)
474 Возвращает main_thread_only_
```

<a id="sym-1995857"></a>

## base::sequence_manager::internal::SequenceManagerImpl::main_thread_clock

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager_impl.h, строка 481 · function

```
const base::TickClock * base::sequence_manager::internal::SequenceManagerImpl::main_thread_clock() const
```

AST · строки 481–484

```
482 Вызывает DCHECK_CALLED_ON_VALID_THREAD(associated_thread_->thread_checker)
483 Возвращает clock_.load(std::memory_order_relaxed)
```

<a id="sym-1995858"></a>

## base::sequence_manager::internal::SequenceManagerImpl::any_thread_clock

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequence_manager_impl.h, строка 485 · function

```
const base::TickClock * base::sequence_manager::internal::SequenceManagerImpl::any_thread_clock() const
```

Возвращает результат clock_.load с аргументами std::memory_order_acquire. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 485–492

```
491 Возвращает clock_.load(std::memory_order_acquire)
```

<a id="sym-1995859"></a>

## base::sequence_manager::internal::SequencedTaskSource::SelectedTask::SelectedTask

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequenced_task_source.h, строка 33 · prototype

```
base::sequence_manager::internal::SequencedTaskSource::SelectedTask::SelectedTask(const SelectedTask &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995860"></a>

## base::sequence_manager::internal::SequencedTaskSource::SelectedTask::SelectedTask

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequenced_task_source.h, строка 34 · prototype

```
base::sequence_manager::internal::SequencedTaskSource::SelectedTask::SelectedTask(Task & task,TaskExecutionTraceLogger task_execution_trace_logger,TaskQueue::QueuePriority priority,QueueName task_queue_name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995861"></a>

## base::sequence_manager::internal::SequencedTaskSource::SelectedTask::~SelectedTask

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequenced_task_source.h, строка 38 · prototype

```
base::sequence_manager::internal::SequencedTaskSource::SelectedTask::~SelectedTask()
```

Реализация для этой записи пока не установлена.

<a id="sym-1995862"></a>

## base::sequence_manager::internal::SequencedTaskSource::~SequencedTaskSource

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequenced_task_source.h, строка 49 · prototype

```
base::sequence_manager::internal::SequencedTaskSource::~SequencedTaskSource()
```

Явное объявление · строки 49–49

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1995863"></a>

## base::sequence_manager::internal::SequencedTaskSource::SelectNextTask

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequenced_task_source.h, строка 55 · prototype

```
absl::optional<SelectedTask> base::sequence_manager::internal::SequencedTaskSource::SelectNextTask(LazyNow & lazy_now,SelectTaskOption option=SelectTaskOption::kDefault)
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1995864"></a>

## base::sequence_manager::internal::SequencedTaskSource::DidRunTask

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequenced_task_source.h, строка 61 · prototype

```
void base::sequence_manager::internal::SequencedTaskSource::DidRunTask(LazyNow & lazy_now)
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1995865"></a>

## base::sequence_manager::internal::SequencedTaskSource::RemoveAllCanceledDelayedTasksFromFront

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequenced_task_source.h, строка 66 · prototype

```
void base::sequence_manager::internal::SequencedTaskSource::RemoveAllCanceledDelayedTasksFromFront(LazyNow * lazy_now)
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1995866"></a>

## base::sequence_manager::internal::SequencedTaskSource::GetPendingWakeUp

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequenced_task_source.h, строка 72 · prototype

```
absl::optional<WakeUp> base::sequence_manager::internal::SequencedTaskSource::GetPendingWakeUp(LazyNow * lazy_now,SelectTaskOption option=SelectTaskOption::kDefault) const
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1995867"></a>

## base::sequence_manager::internal::SequencedTaskSource::HasPendingHighResolutionTasks

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequenced_task_source.h, строка 78 · prototype

```
bool base::sequence_manager::internal::SequencedTaskSource::HasPendingHighResolutionTasks()
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1995868"></a>

## base::sequence_manager::internal::SequencedTaskSource::OnSystemIdle

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/sequenced_task_source.h, строка 83 · prototype

```
bool base::sequence_manager::internal::SequencedTaskSource::OnSystemIdle()
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1995869"></a>

## base::sequence_manager::TaskOrder::TaskOrder

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_order.h, строка 51 · prototype

```
base::sequence_manager::TaskOrder::TaskOrder(const TaskOrder & other)
```

Вхождение вызова · строки 51–51

```
51 В теле другой функции вызывается TaskOrder(const TaskOrder& other). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1995870"></a>

## base::sequence_manager::TaskOrder::operator =

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_order.h, строка 52 · prototype

```
TaskOrder & base::sequence_manager::TaskOrder::operator =(const TaskOrder & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995871"></a>

## base::sequence_manager::TaskOrder::~TaskOrder

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_order.h, строка 53 · prototype

```
base::sequence_manager::TaskOrder::~TaskOrder()
```

Реализация для этой записи пока не установлена.

<a id="sym-1995872"></a>

## base::sequence_manager::TaskOrder::enqueue_order

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_order.h, строка 55 · function

```
EnqueueOrder base::sequence_manager::TaskOrder::enqueue_order() const
```

AST · строки 55–55

```
55 Возвращает enqueue_order_
```

<a id="sym-1995873"></a>

## base::sequence_manager::TaskOrder::sequence_num

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_order.h, строка 57 · function

```
int base::sequence_manager::TaskOrder::sequence_num() const
```

AST · строки 57–57

```
57 Возвращает sequence_num_
```

<a id="sym-1995874"></a>

## base::sequence_manager::TaskOrder::delayed_run_time

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_order.h, строка 60 · function

```
TimeTicks base::sequence_manager::TaskOrder::delayed_run_time() const
```

AST · строки 60–60

```
60 Возвращает delayed_run_time_
```

<a id="sym-1995875"></a>

## base::sequence_manager::TaskOrder::CreateForTesting

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_order.h, строка 62 · prototype

```
TaskOrder base::sequence_manager::TaskOrder::CreateForTesting(EnqueueOrder enqueue_order,TimeTicks delayed_run_time,int sequence_num)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995876"></a>

## base::sequence_manager::TaskOrder::CreateForTesting

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_order.h, строка 65 · prototype

```
TaskOrder base::sequence_manager::TaskOrder::CreateForTesting(EnqueueOrder enqueue_order)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995877"></a>

## base::sequence_manager::TaskOrder::operator >

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_order.h, строка 67 · prototype

```
bool base::sequence_manager::TaskOrder::operator >(const TaskOrder & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1995878"></a>

## base::sequence_manager::TaskOrder::operator <

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_order.h, строка 68 · prototype

```
bool base::sequence_manager::TaskOrder::operator <(const TaskOrder & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1995879"></a>

## base::sequence_manager::TaskOrder::operator <=

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_order.h, строка 69 · prototype

```
bool base::sequence_manager::TaskOrder::operator <=(const TaskOrder & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1995880"></a>

## base::sequence_manager::TaskOrder::operator >=

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_order.h, строка 70 · prototype

```
bool base::sequence_manager::TaskOrder::operator >=(const TaskOrder & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1995881"></a>

## base::sequence_manager::TaskOrder::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_order.h, строка 71 · prototype

```
bool base::sequence_manager::TaskOrder::operator ==(const TaskOrder & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1995882"></a>

## base::sequence_manager::TaskOrder::operator !=

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_order.h, строка 72 · prototype

```
bool base::sequence_manager::TaskOrder::operator !=(const TaskOrder & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1995883"></a>

## base::sequence_manager::TaskOrder::TaskOrder

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_order.h, строка 75 · prototype

```
base::sequence_manager::TaskOrder::TaskOrder(EnqueueOrder enqueue_order,TimeTicks delayed_run_time,int sequence_num)
```

Вхождение вызова · строки 75–77

```
75 В теле другой функции вызывается TaskOrder(EnqueueOrder enqueue_order, TimeTicks delayed_run_time, int sequence_num). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1995884"></a>

## base::sequence_manager::TaskQueue::Throttler::OnWakeUp

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue.h, строка 65 · prototype

```
void base::sequence_manager::TaskQueue::Throttler::OnWakeUp(LazyNow * lazy_now)
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1995885"></a>

## base::sequence_manager::TaskQueue::Throttler::OnHasImmediateTask

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue.h, строка 76 · prototype

```
void base::sequence_manager::TaskQueue::Throttler::OnHasImmediateTask()
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1995886"></a>

## base::sequence_manager::TaskQueue::Throttler::GetNextAllowedWakeUp

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue.h, строка 87 · prototype

```
absl::optional<WakeUp> base::sequence_manager::TaskQueue::Throttler::GetNextAllowedWakeUp(LazyNow * lazy_now,absl::optional<WakeUp> next_desired_wake_up,bool has_ready_task)
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1995887"></a>

## base::sequence_manager::TaskQueue::Throttler::~Throttler

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue.h, строка 93 · prototype

```
base::sequence_manager::TaskQueue::Throttler::~Throttler()
```

Явное объявление · строки 93–93

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1995888"></a>

## base::sequence_manager::TaskQueue::ShutdownTaskQueue

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue.h, строка 97 · prototype

```
void base::sequence_manager::TaskQueue::ShutdownTaskQueue()
```

Комментарий исходника

```
Shuts down the queue. All tasks currently queued will be discarded.
```

<a id="sym-1995889"></a>

## base::sequence_manager::TaskQueue::ShutdownTaskQueueGracefully

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue.h, строка 100 · prototype

```
void base::sequence_manager::TaskQueue::ShutdownTaskQueueGracefully()
```

Комментарий исходника

```
Shuts down the queue when there are no more tasks queued.
```

<a id="sym-1995890"></a>

## base::sequence_manager::TaskQueue::PriorityToString

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue.h, строка 130 · prototype

```
const char * base::sequence_manager::TaskQueue::PriorityToString(QueuePriority priority)
```

Комментарий исходника

```
Can be called on any thread.
```

<a id="sym-1995891"></a>

## base::sequence_manager::TaskQueue::Spec::Spec

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue.h, строка 134 · function

```
base::sequence_manager::TaskQueue::Spec::Spec(QueueName name)
```

AST · строки 134–134

```
134 Инициализирует — : name(name)
134 Пустое тело функции.
```

<a id="sym-1995892"></a>

## base::sequence_manager::TaskQueue::Spec::SetShouldMonitorQuiescence

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue.h, строка 136 · function

```
Spec base::sequence_manager::TaskQueue::Spec::SetShouldMonitorQuiescence(bool should_monitor)
```

AST · строки 136–139

```
137 Записывает в should_monitor_quiescence значение should_monitor
138 Возвращает *this
```

<a id="sym-1995893"></a>

## base::sequence_manager::TaskQueue::Spec::SetShouldNotifyObservers

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue.h, строка 141 · function

```
Spec base::sequence_manager::TaskQueue::Spec::SetShouldNotifyObservers(bool run_observers)
```

AST · строки 141–144

```
142 Записывает в should_notify_observers значение run_observers
143 Возвращает *this
```

<a id="sym-1995894"></a>

## base::sequence_manager::TaskQueue::Spec::SetDelayedFencesAllowed

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue.h, строка 148 · function

```
Spec base::sequence_manager::TaskQueue::Spec::SetDelayedFencesAllowed(bool allow_delayed_fences)
```

AST · строки 148–151

```
149 Записывает в delayed_fence_allowed значение allow_delayed_fences
150 Возвращает *this
```

<a id="sym-1995895"></a>

## base::sequence_manager::TaskQueue::Spec::SetNonWaking

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue.h, строка 153 · function

```
Spec base::sequence_manager::TaskQueue::Spec::SetNonWaking(bool non_waking_in)
```

AST · строки 153–156

```
154 Записывает в non_waking значение non_waking_in
155 Возвращает *this
```

<a id="sym-1995896"></a>

## base::sequence_manager::TaskQueue::TaskQueue

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue.h, строка 166 · prototype

```
base::sequence_manager::TaskQueue::TaskQueue(std::unique_ptr<internal::TaskQueueImpl> impl,const TaskQueue::Spec & spec)
```

Комментарий исходника

```
TODO(altimin): Make this private after TaskQueue/TaskQueueImpl refactoring.
```

<a id="sym-1995897"></a>

## base::sequence_manager::TaskQueue::TaskQueue

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue.h, строка 168 · prototype

```
base::sequence_manager::TaskQueue::TaskQueue(const TaskQueue &)
```

Явное объявление · строки 168–168

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1995898"></a>

## base::sequence_manager::TaskQueue::operator =

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue.h, строка 169 · prototype

```
TaskQueue & base::sequence_manager::TaskQueue::operator =(const TaskQueue &)
```

Явное объявление · строки 169–169

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1995899"></a>

## base::sequence_manager::TaskQueue::TaskTiming::TaskTiming

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue.h, строка 185 · prototype

```
base::sequence_manager::TaskQueue::TaskTiming::TaskTiming(bool has_wall_time,bool has_thread_time)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995900"></a>

## base::sequence_manager::TaskQueue::TaskTiming::has_wall_time

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue.h, строка 187 · function

```
bool base::sequence_manager::TaskQueue::TaskTiming::has_wall_time() const
```

AST · строки 187–187

```
187 Возвращает has_wall_time_
```

<a id="sym-1995901"></a>

## base::sequence_manager::TaskQueue::TaskTiming::has_thread_time

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue.h, строка 188 · function

```
bool base::sequence_manager::TaskQueue::TaskTiming::has_thread_time() const
```

AST · строки 188–188

```
188 Возвращает has_thread_time_
```

<a id="sym-1995902"></a>

## base::sequence_manager::TaskQueue::TaskTiming::start_time

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue.h, строка 190 · function

```
base::TimeTicks base::sequence_manager::TaskQueue::TaskTiming::start_time() const
```

AST · строки 190–193

```
191 Вызывает DCHECK(has_wall_time())
192 Возвращает start_time_
```

<a id="sym-1995903"></a>

## base::sequence_manager::TaskQueue::TaskTiming::end_time

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue.h, строка 194 · function

```
base::TimeTicks base::sequence_manager::TaskQueue::TaskTiming::end_time() const
```

AST · строки 194–197

```
195 Вызывает DCHECK(has_wall_time())
196 Возвращает end_time_
```

<a id="sym-1995904"></a>

## base::sequence_manager::TaskQueue::TaskTiming::wall_duration

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue.h, строка 198 · function

```
base::TimeDelta base::sequence_manager::TaskQueue::TaskTiming::wall_duration() const
```

AST · строки 198–201

```
199 Вызывает DCHECK(has_wall_time())
200 Возвращает end_time_ - start_time_
```

<a id="sym-1995905"></a>

## base::sequence_manager::TaskQueue::TaskTiming::start_thread_time

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue.h, строка 202 · function

```
base::ThreadTicks base::sequence_manager::TaskQueue::TaskTiming::start_thread_time() const
```

AST · строки 202–205

```
203 Вызывает DCHECK(has_thread_time())
204 Возвращает start_thread_time_
```

<a id="sym-1995906"></a>

## base::sequence_manager::TaskQueue::TaskTiming::end_thread_time

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue.h, строка 206 · function

```
base::ThreadTicks base::sequence_manager::TaskQueue::TaskTiming::end_thread_time() const
```

AST · строки 206–209

```
207 Вызывает DCHECK(has_thread_time())
208 Возвращает end_thread_time_
```

<a id="sym-1995907"></a>

## base::sequence_manager::TaskQueue::TaskTiming::thread_duration

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue.h, строка 210 · function

```
base::TimeDelta base::sequence_manager::TaskQueue::TaskTiming::thread_duration() const
```

AST · строки 210–213

```
211 Вызывает DCHECK(has_thread_time())
212 Возвращает end_thread_time_ - start_thread_time_
```

<a id="sym-1995908"></a>

## base::sequence_manager::TaskQueue::TaskTiming::state

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue.h, строка 215 · function

```
State base::sequence_manager::TaskQueue::TaskTiming::state() const
```

AST · строки 215–215

```
215 Возвращает state_
```

<a id="sym-1995909"></a>

## base::sequence_manager::TaskQueue::TaskTiming::RecordTaskStart

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue.h, строка 217 · prototype

```
void base::sequence_manager::TaskQueue::TaskTiming::RecordTaskStart(LazyNow * now)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995910"></a>

## base::sequence_manager::TaskQueue::TaskTiming::RecordTaskEnd

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue.h, строка 218 · prototype

```
void base::sequence_manager::TaskQueue::TaskTiming::RecordTaskEnd(LazyNow * now)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995911"></a>

## base::sequence_manager::TaskQueue::QueueEnabledVoter::~QueueEnabledVoter

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue.h, строка 237 · prototype

```
base::sequence_manager::TaskQueue::QueueEnabledVoter::~QueueEnabledVoter()
```

Реализация для этой записи пока не установлена.

<a id="sym-1995912"></a>

## base::sequence_manager::TaskQueue::QueueEnabledVoter::QueueEnabledVoter

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue.h, строка 239 · prototype

```
base::sequence_manager::TaskQueue::QueueEnabledVoter::QueueEnabledVoter(const QueueEnabledVoter &)
```

Явное объявление · строки 239–239

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1995913"></a>

## base::sequence_manager::TaskQueue::QueueEnabledVoter::operator =

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue.h, строка 240 · prototype

```
const QueueEnabledVoter & base::sequence_manager::TaskQueue::QueueEnabledVoter::operator =(const QueueEnabledVoter &)
```

Явное объявление · строки 240–240

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1995914"></a>

## base::sequence_manager::TaskQueue::QueueEnabledVoter::SetVoteToEnable

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue.h, строка 247 · prototype

```
void base::sequence_manager::TaskQueue::QueueEnabledVoter::SetVoteToEnable(bool enabled)
```

Комментарий исходника

```
Votes to enable or disable the associated TaskQueue. The TaskQueue will
only be enabled if all the voters agree it should be enabled, or if there
are no voters.
NOTE this must be called on the thread the associated TaskQueue was
created on.
```

<a id="sym-1995915"></a>

## base::sequence_manager::TaskQueue::QueueEnabledVoter::IsVotingToEnable

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue.h, строка 249 · function

```
bool base::sequence_manager::TaskQueue::QueueEnabledVoter::IsVotingToEnable() const
```

AST · строки 249–249

```
249 Возвращает enabled_
```

<a id="sym-1995916"></a>

## base::sequence_manager::TaskQueue::QueueEnabledVoter::QueueEnabledVoter

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue.h, строка 253 · prototype

```
base::sequence_manager::TaskQueue::QueueEnabledVoter::QueueEnabledVoter(scoped_refptr<TaskQueue> task_queue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995917"></a>

## base::sequence_manager::TaskQueue::CreateQueueEnabledVoter

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue.h, строка 263 · prototype

```
std::unique_ptr<QueueEnabledVoter> base::sequence_manager::TaskQueue::CreateQueueEnabledVoter()
```

Комментарий исходника

```
Returns an interface that allows the caller to vote on whether or not this
TaskQueue is enabled. The TaskQueue will be enabled if there are no voters
or if all agree it should be enabled.
NOTE this must be called on the thread this TaskQueue was created by.
```

<a id="sym-1995918"></a>

## base::sequence_manager::TaskQueue::IsQueueEnabled

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue.h, строка 266 · prototype

```
bool base::sequence_manager::TaskQueue::IsQueueEnabled() const
```

Комментарий исходника

```
NOTE this must be called on the thread this TaskQueue was created by.
```

<a id="sym-1995919"></a>

## base::sequence_manager::TaskQueue::IsEmpty

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue.h, строка 269 · prototype

```
bool base::sequence_manager::TaskQueue::IsEmpty() const
```

Комментарий исходника

```
Returns true if the queue is completely empty.
```

<a id="sym-1995920"></a>

## base::sequence_manager::TaskQueue::GetNumberOfPendingTasks

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue.h, строка 272 · prototype

```
size_t base::sequence_manager::TaskQueue::GetNumberOfPendingTasks() const
```

Комментарий исходника

```
Returns the number of pending tasks in the queue.
```

<a id="sym-1995921"></a>

## base::sequence_manager::TaskQueue::HasTaskToRunImmediatelyOrReadyDelayedTask

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue.h, строка 278 · prototype

```
bool base::sequence_manager::TaskQueue::HasTaskToRunImmediatelyOrReadyDelayedTask() const
```

Комментарий исходника

```
Returns true iff this queue has immediate tasks or delayed tasks that are
ripe for execution. Ignores the queue's enabled state and fences.
NOTE: this must be called on the thread this TaskQueue was created by.
TODO(etiennep): Rename to HasReadyTask() and add LazyNow parameter.
```

<a id="sym-1995922"></a>

## base::sequence_manager::TaskQueue::GetNextDesiredWakeUp

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue.h, строка 285 · prototype

```
absl::optional<WakeUp> base::sequence_manager::TaskQueue::GetNextDesiredWakeUp()
```

Комментарий исходника

```
Returns a wake-up for the next pending delayed task (pending delayed tasks
that are ripe may be ignored), ignoring Throttler is any. If there are no
such tasks (immediate tasks don't count) or the queue is disabled it
returns nullopt.
NOTE: this must be called on the thread this TaskQueue was created by.
```

<a id="sym-1995923"></a>

## base::sequence_manager::TaskQueue::GetName

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue.h, строка 288 · prototype

```
const char * base::sequence_manager::TaskQueue::GetName() const
```

Комментарий исходника

```
Can be called on any thread.
```

<a id="sym-1995924"></a>

## base::sequence_manager::TaskQueue::WriteIntoTrace

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue.h, строка 291 · prototype

```
void base::sequence_manager::TaskQueue::WriteIntoTrace(perfetto::TracedValue context) const
```

Комментарий исходника

```
Serialise this object into a trace.
```

<a id="sym-1995925"></a>

## base::sequence_manager::TaskQueue::SetQueuePriority

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue.h, строка 295 · prototype

```
void base::sequence_manager::TaskQueue::SetQueuePriority(QueuePriority priority)
```

Комментарий исходника

```
Set the priority of the queue to |priority|. NOTE this must be called on
the thread this TaskQueue was created by.
```

<a id="sym-1995926"></a>

## base::sequence_manager::TaskQueue::GetQueuePriority

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue.h, строка 298 · prototype

```
QueuePriority base::sequence_manager::TaskQueue::GetQueuePriority() const
```

Комментарий исходника

```
Returns the current queue priority.
```

<a id="sym-1995927"></a>

## base::sequence_manager::TaskQueue::AddTaskObserver

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue.h, строка 302 · prototype

```
void base::sequence_manager::TaskQueue::AddTaskObserver(TaskObserver * task_observer)
```

Комментарий исходника

```
These functions can only be called on the same thread that the task queue
manager executes its tasks on.
```

<a id="sym-1995928"></a>

## base::sequence_manager::TaskQueue::RemoveTaskObserver

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue.h, строка 303 · prototype

```
void base::sequence_manager::TaskQueue::RemoveTaskObserver(TaskObserver * task_observer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995929"></a>

## base::sequence_manager::TaskQueue::InsertFence

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue.h, строка 327 · prototype

```
void base::sequence_manager::TaskQueue::InsertFence(InsertFencePosition position)
```

Комментарий исходника

```
Inserts a barrier into the task queue which prevents tasks with an enqueue
order greater than the fence from running until either the fence has been
removed or a subsequent fence has unblocked some tasks within the queue.
Note: delayed tasks get their enqueue order set once their delay has
expired, and non-delayed tasks get their enqueue order set when posted.

Fences come in three flavours:
- Regular (InsertFence(NOW)) - all tasks posted after this moment
are blocked.
- Fully blocking (InsertFence(kBeginningOfTime)) - all tasks including
already posted are blocked.
- Delayed (InsertFenceAt(timestamp)) - blocks all tasks posted after given
point in time (must be in the future).

Only one fence can be scheduled at a time. Inserting a new fence
will automatically remove the previous one, regardless of fence type.
```

<a id="sym-1995930"></a>

## base::sequence_manager::TaskQueue::InsertFenceAt

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue.h, строка 332 · prototype

```
void base::sequence_manager::TaskQueue::InsertFenceAt(TimeTicks time)
```

Комментарий исходника

```
Delayed fences are only allowed for queues created with
SetDelayedFencesAllowed(true) because this feature implies sampling Now()
(which isn't free) for every PostTask, even those with zero delay.
```

<a id="sym-1995931"></a>

## base::sequence_manager::TaskQueue::RemoveFence

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue.h, строка 336 · prototype

```
void base::sequence_manager::TaskQueue::RemoveFence()
```

Комментарий исходника

```
Removes any previously added fence and unblocks execution of any tasks
blocked by it.
```

<a id="sym-1995932"></a>

## base::sequence_manager::TaskQueue::HasActiveFence

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue.h, строка 341 · prototype

```
bool base::sequence_manager::TaskQueue::HasActiveFence()
```

Комментарий исходника

```
Returns true if the queue has a fence but it isn't necessarily blocking
execution of tasks (it may be the case if tasks enqueue order hasn't
reached the number set for a fence).
```

<a id="sym-1995933"></a>

## base::sequence_manager::TaskQueue::BlockedByFence

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue.h, строка 344 · prototype

```
bool base::sequence_manager::TaskQueue::BlockedByFence() const
```

Комментарий исходника

```
Returns true if the queue has a fence which is blocking execution of tasks.
```

<a id="sym-1995934"></a>

## base::sequence_manager::TaskQueue::SetThrottler

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue.h, строка 349 · prototype

```
void base::sequence_manager::TaskQueue::SetThrottler(Throttler * throttler)
```

Комментарий исходника

```
Associates |throttler| to this queue. Only one throttler can be associated
with this queue. |throttler| must outlive this TaskQueue, or remain valid
until ResetThrottler().
```

<a id="sym-1995935"></a>

## base::sequence_manager::TaskQueue::ResetThrottler

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue.h, строка 351 · prototype

```
void base::sequence_manager::TaskQueue::ResetThrottler()
```

Комментарий исходника

```
Disassociates the current throttler from this queue, if any.
```

<a id="sym-1995936"></a>

## base::sequence_manager::TaskQueue::UpdateWakeUp

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue.h, строка 356 · prototype

```
void base::sequence_manager::TaskQueue::UpdateWakeUp(LazyNow * lazy_now)
```

Комментарий исходника

```
Updates the task queue's next wake up time in its time domain, taking into
account the desired run time of queued tasks and policies enforced by the
throttler if any.
```

<a id="sym-1995937"></a>

## base::sequence_manager::TaskQueue::SetShouldReportPostedTasksWhenDisabled

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue.h, строка 362 · prototype

```
void base::sequence_manager::TaskQueue::SetShouldReportPostedTasksWhenDisabled(bool should_report)
```

Комментарий исходника

```
Controls whether or not the queue will emit traces events when tasks are
posted to it while disabled. This only applies for the current or next
period during which the queue is disabled. When the queue is re-enabled
this will revert back to the default value of false.
```

<a id="sym-1995938"></a>

## base::sequence_manager::TaskQueue::CreateTaskRunner

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue.h, строка 370 · prototype

```
scoped_refptr<SingleThreadTaskRunner> base::sequence_manager::TaskQueue::CreateTaskRunner(TaskType task_type)
```

Комментарий исходника

```
Create a task runner for this TaskQueue which will annotate all
posted tasks with the given task type.
May be called on any thread.
NOTE: Task runners don't hold a reference to a TaskQueue, hence,
it's required to retain that reference to prevent automatic graceful
shutdown. Unique ownership of task queues will fix this issue soon.
```

<a id="sym-1995939"></a>

## base::sequence_manager::TaskQueue::task_runner

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue.h, строка 373 · function

```
const scoped_refptr<SingleThreadTaskRunner> & base::sequence_manager::TaskQueue::task_runner() const
```

Границы Ctags · строки 373–375

```
374 Возвращает default_task_runner_
```

<a id="sym-1995940"></a>

## base::sequence_manager::TaskQueue::HasImpl

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue.h, строка 380 · function

```
bool base::sequence_manager::TaskQueue::HasImpl()
```

AST · строки 380–380

```
380 Возвращает !!impl_
```

<a id="sym-1995941"></a>

## base::sequence_manager::TaskQueue::SetOnTaskStartedHandler

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue.h, строка 392 · prototype

```
void base::sequence_manager::TaskQueue::SetOnTaskStartedHandler(OnTaskStartedHandler handler)
```

Комментарий исходника

```
Sets a handler to subscribe for notifications about started and completed
tasks.
```

<a id="sym-1995942"></a>

## base::sequence_manager::TaskQueue::SetOnTaskCompletedHandler

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue.h, строка 399 · prototype

```
void base::sequence_manager::TaskQueue::SetOnTaskCompletedHandler(OnTaskCompletedHandler handler)
```

Комментарий исходника

```
|task_timing| may be passed in Running state and may not have the end time,
so that the handler can run an additional task that is counted as a part of
the main task.
The handler can call TaskTiming::RecordTaskEnd, which is optional, to
finalize the task, and use the resulting timing.
```

<a id="sym-1995943"></a>

## base::sequence_manager::TaskQueue::OnTaskPostedCallbackHandle::OnTaskPostedCallbackHandle

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue.h, строка 405 · prototype

```
base::sequence_manager::TaskQueue::OnTaskPostedCallbackHandle::OnTaskPostedCallbackHandle(const OnTaskPostedCallbackHandle &)
```

Явное объявление · строки 405–405

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1995944"></a>

## base::sequence_manager::TaskQueue::OnTaskPostedCallbackHandle::operator =

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue.h, строка 406 · prototype

```
OnTaskPostedCallbackHandle & base::sequence_manager::TaskQueue::OnTaskPostedCallbackHandle::operator =(const OnTaskPostedCallbackHandle &)
```

Явное объявление · строки 406–406

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1995945"></a>

## base::sequence_manager::TaskQueue::OnTaskPostedCallbackHandle::~OnTaskPostedCallbackHandle

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue.h, строка 408 · prototype

```
base::sequence_manager::TaskQueue::OnTaskPostedCallbackHandle::~OnTaskPostedCallbackHandle()
```

Явное объявление · строки 408–408

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1995946"></a>

## base::sequence_manager::TaskQueue::OnTaskPostedCallbackHandle::OnTaskPostedCallbackHandle

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue.h, строка 411 · prototype

```
base::sequence_manager::TaskQueue::OnTaskPostedCallbackHandle::OnTaskPostedCallbackHandle()
```

Явное объявление · строки 411–411

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1995947"></a>

## base::sequence_manager::TaskQueue::AddOnTaskPostedHandler

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue.h, строка 423 · prototype

```
std::unique_ptr<OnTaskPostedCallbackHandle> base::sequence_manager::TaskQueue::AddOnTaskPostedHandler(OnTaskPostedHandler handler)
```

Комментарий исходника

```
Add a callback for adding custom functionality for processing posted task.
Callback will be dispatched while holding a scheduler lock. As a result,
callback should not call scheduler APIs directly, as this can lead to
deadlocks. For example, PostTask should not be called directly and
ScopedDeferTaskPosting::PostOrDefer should be used instead. `handler` must
not be a null callback. Must be called on the thread this task queue is
associated with, and the handle returned must be destroyed on the same
thread.
```

<a id="sym-1995948"></a>

## base::sequence_manager::TaskQueue::SetTaskExecutionTraceLogger

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue.h, строка 427 · prototype

```
void base::sequence_manager::TaskQueue::SetTaskExecutionTraceLogger(TaskExecutionTraceLogger logger)
```

Комментарий исходника

```
Set a callback to fill trace event arguments associated with the task
execution.
```

<a id="sym-1995949"></a>

## base::sequence_manager::TaskQueue::AsWeakPtr

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue.h, строка 429 · function

```
base::WeakPtr<TaskQueue> base::sequence_manager::TaskQueue::AsWeakPtr()
```

Возвращает результат weak_ptr_factory_.GetWeakPtr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 429–431

```
430 Возвращает weak_ptr_factory_.GetWeakPtr()
```

<a id="sym-1995950"></a>

## base::sequence_manager::TaskQueue::~TaskQueue

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue.h, строка 434 · prototype

```
base::sequence_manager::TaskQueue::~TaskQueue()
```

Реализация для этой записи пока не установлена.

<a id="sym-1995951"></a>

## base::sequence_manager::TaskQueue::GetTaskQueueImpl

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue.h, строка 436 · function

```
internal::TaskQueueImpl * base::sequence_manager::TaskQueue::GetTaskQueueImpl() const
```

Возвращает результат impl_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 436–436

```
436 Возвращает impl_.get()
```

<a id="sym-1995952"></a>

## base::sequence_manager::TaskQueue::AddQueueEnabledVoter

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue.h, строка 443 · prototype

```
void base::sequence_manager::TaskQueue::AddQueueEnabledVoter(bool voter_is_enabled)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995953"></a>

## base::sequence_manager::TaskQueue::RemoveQueueEnabledVoter

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue.h, строка 444 · prototype

```
void base::sequence_manager::TaskQueue::RemoveQueueEnabledVoter(bool voter_is_enabled)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995954"></a>

## base::sequence_manager::TaskQueue::AreAllQueueEnabledVotersEnabled

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue.h, строка 445 · prototype

```
bool base::sequence_manager::TaskQueue::AreAllQueueEnabledVotersEnabled() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1995955"></a>

## base::sequence_manager::TaskQueue::OnQueueEnabledVoteChanged

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue.h, строка 446 · prototype

```
void base::sequence_manager::TaskQueue::OnQueueEnabledVoteChanged(bool enabled)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995956"></a>

## base::sequence_manager::TaskQueue::IsOnMainThread

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue.h, строка 448 · prototype

```
bool base::sequence_manager::TaskQueue::IsOnMainThread() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1995957"></a>

## base::sequence_manager::TaskQueue::TakeTaskQueueImpl

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue.h, строка 454 · prototype

```
std::unique_ptr<internal::TaskQueueImpl> base::sequence_manager::TaskQueue::TakeTaskQueueImpl()
```

Комментарий исходника

```
TaskQueue has ownership of an underlying implementation but in certain
cases (e.g. detached frames) their lifetime may diverge.
This method should be used to take away the impl for graceful shutdown.
TaskQueue will disregard any calls or posting tasks thereafter.
```

<a id="sym-1995958"></a>

## base::sequence_manager::internal::TaskQueueImpl::InitializeFeatures

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 81 · prototype

```
void base::sequence_manager::internal::TaskQueueImpl::InitializeFeatures()
```

Комментарий исходника

```
Initializes the state of all the task queue features. Must be invoked
after FeatureList initialization and while Chrome is still single-threaded.
```

<a id="sym-1995959"></a>

## base::sequence_manager::internal::TaskQueueImpl::ApplyRemoveCanceledTasksInTaskQueue

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 86 · prototype

```
void base::sequence_manager::internal::TaskQueueImpl::ApplyRemoveCanceledTasksInTaskQueue()
```

Комментарий исходника

```
Sets the global cached state of the RemoveCanceledTasksInTaskQueue feature
according to its enabled state. Must be invoked after FeatureList
initialization.
```

<a id="sym-1995960"></a>

## base::sequence_manager::internal::TaskQueueImpl::ResetRemoveCanceledTasksInTaskQueueForTesting

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 90 · prototype

```
void base::sequence_manager::internal::TaskQueueImpl::ResetRemoveCanceledTasksInTaskQueueForTesting()
```

Комментарий исходника

```
Resets the global cached state of the RemoveCanceledTasksInTaskQueue
feature according to its default state.
```

<a id="sym-1995961"></a>

## base::sequence_manager::internal::TaskQueueImpl::TaskQueueImpl

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 92 · prototype

```
base::sequence_manager::internal::TaskQueueImpl::TaskQueueImpl(SequenceManagerImpl * sequence_manager,WakeUpQueue * wake_up_queue,const TaskQueue::Spec & spec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995962"></a>

## base::sequence_manager::internal::TaskQueueImpl::TaskQueueImpl

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 96 · prototype

```
base::sequence_manager::internal::TaskQueueImpl::TaskQueueImpl(const TaskQueueImpl &)
```

Явное объявление · строки 96–96

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1995963"></a>

## base::sequence_manager::internal::TaskQueueImpl::operator =

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 97 · prototype

```
TaskQueueImpl & base::sequence_manager::internal::TaskQueueImpl::operator =(const TaskQueueImpl &)
```

Явное объявление · строки 97–97

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1995964"></a>

## base::sequence_manager::internal::TaskQueueImpl::~TaskQueueImpl

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 98 · prototype

```
base::sequence_manager::internal::TaskQueueImpl::~TaskQueueImpl()
```

Реализация для этой записи пока не установлена.

<a id="sym-1995965"></a>

## base::sequence_manager::internal::TaskQueueImpl::CreateTaskRunner

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 128 · prototype

```
scoped_refptr<SingleThreadTaskRunner> base::sequence_manager::internal::TaskQueueImpl::CreateTaskRunner(TaskType task_type) const
```

Комментарий исходника

```
May be called from any thread.
```

<a id="sym-1995966"></a>

## base::sequence_manager::internal::TaskQueueImpl::GetName

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 132 · prototype

```
const char * base::sequence_manager::internal::TaskQueueImpl::GetName() const
```

Комментарий исходника

```
TaskQueue implementation.
```

<a id="sym-1995967"></a>

## base::sequence_manager::internal::TaskQueueImpl::GetProtoName

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 133 · prototype

```
QueueName base::sequence_manager::internal::TaskQueueImpl::GetProtoName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1995968"></a>

## base::sequence_manager::internal::TaskQueueImpl::IsQueueEnabled

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 134 · prototype

```
bool base::sequence_manager::internal::TaskQueueImpl::IsQueueEnabled() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1995969"></a>

## base::sequence_manager::internal::TaskQueueImpl::SetQueueEnabled

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 135 · prototype

```
void base::sequence_manager::internal::TaskQueueImpl::SetQueueEnabled(bool enabled)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995970"></a>

## base::sequence_manager::internal::TaskQueueImpl::SetShouldReportPostedTasksWhenDisabled

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 136 · prototype

```
void base::sequence_manager::internal::TaskQueueImpl::SetShouldReportPostedTasksWhenDisabled(bool should_report)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995971"></a>

## base::sequence_manager::internal::TaskQueueImpl::IsEmpty

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 137 · prototype

```
bool base::sequence_manager::internal::TaskQueueImpl::IsEmpty() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1995972"></a>

## base::sequence_manager::internal::TaskQueueImpl::GetNumberOfPendingTasks

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 138 · prototype

```
size_t base::sequence_manager::internal::TaskQueueImpl::GetNumberOfPendingTasks() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1995973"></a>

## base::sequence_manager::internal::TaskQueueImpl::HasTaskToRunImmediatelyOrReadyDelayedTask

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 139 · prototype

```
bool base::sequence_manager::internal::TaskQueueImpl::HasTaskToRunImmediatelyOrReadyDelayedTask() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1995974"></a>

## base::sequence_manager::internal::TaskQueueImpl::GetNextDesiredWakeUp

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 140 · prototype

```
absl::optional<WakeUp> base::sequence_manager::internal::TaskQueueImpl::GetNextDesiredWakeUp()
```

Реализация для этой записи пока не установлена.

<a id="sym-1995975"></a>

## base::sequence_manager::internal::TaskQueueImpl::SetQueuePriority

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 141 · prototype

```
void base::sequence_manager::internal::TaskQueueImpl::SetQueuePriority(TaskQueue::QueuePriority priority)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995976"></a>

## base::sequence_manager::internal::TaskQueueImpl::GetQueuePriority

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 142 · prototype

```
TaskQueue::QueuePriority base::sequence_manager::internal::TaskQueueImpl::GetQueuePriority() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1995977"></a>

## base::sequence_manager::internal::TaskQueueImpl::AddTaskObserver

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 143 · prototype

```
void base::sequence_manager::internal::TaskQueueImpl::AddTaskObserver(TaskObserver * task_observer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995978"></a>

## base::sequence_manager::internal::TaskQueueImpl::RemoveTaskObserver

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 144 · prototype

```
void base::sequence_manager::internal::TaskQueueImpl::RemoveTaskObserver(TaskObserver * task_observer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995979"></a>

## base::sequence_manager::internal::TaskQueueImpl::InsertFence

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 145 · prototype

```
void base::sequence_manager::internal::TaskQueueImpl::InsertFence(TaskQueue::InsertFencePosition position)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995980"></a>

## base::sequence_manager::internal::TaskQueueImpl::InsertFenceAt

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 146 · prototype

```
void base::sequence_manager::internal::TaskQueueImpl::InsertFenceAt(TimeTicks time)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995981"></a>

## base::sequence_manager::internal::TaskQueueImpl::RemoveFence

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 147 · prototype

```
void base::sequence_manager::internal::TaskQueueImpl::RemoveFence()
```

Реализация для этой записи пока не установлена.

<a id="sym-1995982"></a>

## base::sequence_manager::internal::TaskQueueImpl::HasActiveFence

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 148 · prototype

```
bool base::sequence_manager::internal::TaskQueueImpl::HasActiveFence()
```

Реализация для этой записи пока не установлена.

<a id="sym-1995983"></a>

## base::sequence_manager::internal::TaskQueueImpl::BlockedByFence

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 149 · prototype

```
bool base::sequence_manager::internal::TaskQueueImpl::BlockedByFence() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1995984"></a>

## base::sequence_manager::internal::TaskQueueImpl::SetThrottler

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 150 · prototype

```
void base::sequence_manager::internal::TaskQueueImpl::SetThrottler(TaskQueue::Throttler * throttler)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995985"></a>

## base::sequence_manager::internal::TaskQueueImpl::ResetThrottler

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 151 · prototype

```
void base::sequence_manager::internal::TaskQueueImpl::ResetThrottler()
```

Реализация для этой записи пока не установлена.

<a id="sym-1995986"></a>

## base::sequence_manager::internal::TaskQueueImpl::UnregisterTaskQueue

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 153 · prototype

```
void base::sequence_manager::internal::TaskQueueImpl::UnregisterTaskQueue()
```

Реализация для этой записи пока не установлена.

<a id="sym-1995987"></a>

## base::sequence_manager::internal::TaskQueueImpl::CouldTaskRun

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 158 · prototype

```
bool base::sequence_manager::internal::TaskQueueImpl::CouldTaskRun(EnqueueOrder enqueue_order) const
```

Комментарий исходника

```
Returns true if a (potentially hypothetical) task with the specified
|enqueue_order| could run on the queue. Must be called from the main
thread.
```

<a id="sym-1995988"></a>

## base::sequence_manager::internal::TaskQueueImpl::WasBlockedOrLowPriority

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 163 · prototype

```
bool base::sequence_manager::internal::TaskQueueImpl::WasBlockedOrLowPriority(EnqueueOrder enqueue_order) const
```

Комментарий исходника

```
Returns true if a task with |enqueue_order| obtained from this queue was
ever in the queue while it was disabled, blocked by a fence, or less
important than kNormalPriority.
```

<a id="sym-1995989"></a>

## base::sequence_manager::internal::TaskQueueImpl::ReloadEmptyImmediateWorkQueue

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 166 · prototype

```
void base::sequence_manager::internal::TaskQueueImpl::ReloadEmptyImmediateWorkQueue()
```

Комментарий исходника

```
Must only be called from the thread this task queue was created on.
```

<a id="sym-1995990"></a>

## base::sequence_manager::internal::TaskQueueImpl::AsValue

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 168 · prototype

```
Value::Dict base::sequence_manager::internal::TaskQueueImpl::AsValue(TimeTicks now,bool force_verbose) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1995991"></a>

## base::sequence_manager::internal::TaskQueueImpl::GetQuiescenceMonitored

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 170 · function

```
bool base::sequence_manager::internal::TaskQueueImpl::GetQuiescenceMonitored() const
```

AST · строки 170–170

```
170 Возвращает should_monitor_quiescence_
```

<a id="sym-1995992"></a>

## base::sequence_manager::internal::TaskQueueImpl::GetShouldNotifyObservers

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 171 · function

```
bool base::sequence_manager::internal::TaskQueueImpl::GetShouldNotifyObservers() const
```

AST · строки 171–171

```
171 Возвращает should_notify_observers_
```

<a id="sym-1995993"></a>

## base::sequence_manager::internal::TaskQueueImpl::NotifyWillProcessTask

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 173 · prototype

```
void base::sequence_manager::internal::TaskQueueImpl::NotifyWillProcessTask(const Task & task,bool was_blocked_or_low_priority)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995994"></a>

## base::sequence_manager::internal::TaskQueueImpl::NotifyDidProcessTask

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 175 · prototype

```
void base::sequence_manager::internal::TaskQueueImpl::NotifyDidProcessTask(const Task & task)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995995"></a>

## base::sequence_manager::internal::TaskQueueImpl::HasTaskToRunImmediately

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 182 · prototype

```
bool base::sequence_manager::internal::TaskQueueImpl::HasTaskToRunImmediately() const
```

Комментарий исходника

```
Returns true iff this queue has work that can execute now, i.e. immediate
tasks or delayed tasks that have been transferred to the work queue by
MoveReadyDelayedTasksToWorkQueue(). Delayed tasks that are still in the
incoming queue are not taken into account. Ignores the queue's enabled
state and fences.
```

<a id="sym-1995996"></a>

## base::sequence_manager::internal::TaskQueueImpl::HasTaskToRunImmediatelyLocked

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 183 · prototype

```
bool base::sequence_manager::internal::TaskQueueImpl::HasTaskToRunImmediatelyLocked() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1995997"></a>

## base::sequence_manager::internal::TaskQueueImpl::has_pending_high_resolution_tasks

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 186 · function

```
bool base::sequence_manager::internal::TaskQueueImpl::has_pending_high_resolution_tasks() const
```

AST · строки 186–189

```
187 Возвращает main_thread_only() .delayed_incoming_queue.has_pending_high_resolution_tasks()
```

<a id="sym-1995998"></a>

## base::sequence_manager::internal::TaskQueueImpl::delayed_work_queue

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 191 · function

```
WorkQueue * base::sequence_manager::internal::TaskQueueImpl::delayed_work_queue()
```

AST · строки 191–193

```
192 Возвращает main_thread_only().delayed_work_queue.get()
```

<a id="sym-1995999"></a>

## base::sequence_manager::internal::TaskQueueImpl::delayed_work_queue

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 195 · function

```
const WorkQueue * base::sequence_manager::internal::TaskQueueImpl::delayed_work_queue() const
```

AST · строки 195–197

```
196 Возвращает main_thread_only().delayed_work_queue.get()
```

<a id="sym-1996000"></a>

## base::sequence_manager::internal::TaskQueueImpl::immediate_work_queue

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 199 · function

```
WorkQueue * base::sequence_manager::internal::TaskQueueImpl::immediate_work_queue()
```

AST · строки 199–201

```
200 Возвращает main_thread_only().immediate_work_queue.get()
```

