# Записи 1752001–1753000

[По модулям](README.md) · [Предыдущий том](symbols-1752.md) · [Следующий том](symbols-1754.md)

<a id="sym-1752001"></a>

## boost::lexer::basic_state_machine::iterator::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/state_machine.hpp, строка 118 · function

```
data * boost::lexer::basic_state_machine::iterator::operator ->()
```

Применяет унарный оператор & к _data и возвращает результат.

AST · строки 118–121

```
120 Возвращает &_data
```

<a id="sym-1752002"></a>

## boost::lexer::basic_state_machine::iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/state_machine.hpp, строка 126 · function

```
iterator & boost::lexer::basic_state_machine::iterator::operator ++()
```

Границы Ctags · строки 126–130

```
128 Вызывает next ()
129 Возвращает *this
```

<a id="sym-1752003"></a>

## boost::lexer::basic_state_machine::iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/state_machine.hpp, строка 133 · function

```
iterator boost::lexer::basic_state_machine::iterator::operator ++(int)
```

AST · строки 133–139

```
135 Объявляет — iterator iter_ = *this;
137 Вызывает next ()
138 Возвращает iter_
```

<a id="sym-1752004"></a>

## boost::lexer::basic_state_machine::iterator::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/state_machine.hpp, строка 141 · function

```
void boost::lexer::basic_state_machine::iterator::clear()
```

AST · строки 141–145

```
143 Записывает в _dfas значение _states = _transitions = 0
144 Записывает в _dfa значение _state = _transition = npos
```

<a id="sym-1752005"></a>

## boost::lexer::basic_state_machine::iterator::next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/state_machine.hpp, строка 161 · function

```
void boost::lexer::basic_state_machine::iterator::next()
```

AST · строки 161–221

```
163 Объявляет — bool reset_state_ = false;
165 Если (_transition >= _transitions)
167   Записывает в _transition значение _data.transition = 0
168   Записывает в _data.state значение ++_state
169   Записывает в reset_state_ значение true
171   Если (_state >= _states)
173     Операция — ++_dfa
175     Если (_dfa >= _dfas)
177       Вызывает clear ()
178       Записывает в reset_state_ значение false
180     Иначе
182       Записывает в _states значение _data.states = _sm->_csm._sm_vector[_dfa].size ()
184       Записывает в _state значение _data.state = 0
188 Иначе
190   Записывает в _data.transition значение _transition
193 Если (reset_state_)
195   Объявляет — const typename detail::basic_char_state_machine<CharT>:: state *ptr_ = &_sm->_csm._sm_vector[_dfa][_state];
198   Записывает в _transitions значение _data.transitions = ptr_->_transitions.size ()
199   Записывает в _data.end_state значение ptr_->_end_state
200   Записывает в _data.id значение ptr_->_id
201   Записывает в _data.unique_id значение ptr_->_unique_id
202   Записывает в _data.goto_dfa значение ptr_->_state
203   Записывает в _data.bol_index значение ptr_->_bol_index
204   Записывает в _data.eol_index значение ptr_->_eol_index
205   Записывает в _token_iter значение ptr_->_transitions.begin ()
206   Записывает в _token_end значение ptr_->_transitions.end ()
209 Если (_token_iter != _token_end)
211   Записывает в _data.token значение _token_iter->second
212   Записывает в _data.goto_state значение _token_iter->first
213   Операция — ++_token_iter
214   Операция — ++_transition
216 Иначе
218   Вызывает _data.token.clear ()
219   Записывает в _data.goto_state значение npos
```

<a id="sym-1752006"></a>

## boost::lexer::basic_state_machine::basic_state_machine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/state_machine.hpp, строка 226 · function

```
boost::lexer::basic_state_machine::basic_state_machine()
```

AST · строки 226–228

```
227 Пустое тело функции.
```

<a id="sym-1752007"></a>

## boost::lexer::basic_state_machine::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/state_machine.hpp, строка 230 · function

```
void boost::lexer::basic_state_machine::clear()
```

AST · строки 230–234

```
232 Вызывает _internals.clear ()
233 Вызывает _csm.clear ()
```

<a id="sym-1752008"></a>

## boost::lexer::basic_state_machine::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/state_machine.hpp, строка 236 · function

```
bool boost::lexer::basic_state_machine::empty() const
```

AST · строки 236–242

```
239 Возвращает _internals._lookup->empty () && _internals._dfa_alphabet.empty () && _internals._dfa->empty ()
```

<a id="sym-1752009"></a>

## boost::lexer::basic_state_machine::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/state_machine.hpp, строка 244 · function

```
std::size_t boost::lexer::basic_state_machine::size() const
```

AST · строки 244–247

```
246 Возвращает _internals._dfa->size ()
```

<a id="sym-1752010"></a>

## boost::lexer::basic_state_machine::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/state_machine.hpp, строка 249 · function

```
bool boost::lexer::basic_state_machine::operator ==(const basic_state_machine & rhs_) const
```

AST · строки 249–259

```
252 Возвращает _internals._lookup == rhs_._internals._lookup && _internals._dfa_alphabet == rhs_._internals._dfa_alphabet && _internals._dfa == rhs_._internals._dfa && _internals._seen_BOL_assertion == rhs_._internals._seen_BOL_assertion && _internals._seen_EOL_assertion == rhs_._internals._seen_EOL_assertion
```

<a id="sym-1752011"></a>

## boost::lexer::basic_state_machine::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/state_machine.hpp, строка 261 · function

```
iterator boost::lexer::basic_state_machine::begin() const
```

AST · строки 261–298

```
263 Объявляет — iterator iter_;
265 Записывает в iter_._sm значение const_cast<basic_state_machine *>(this)
266 Вызывает check_for_csm ()
268 Если (!_csm.empty ())
270   Объявляет — const typename detail::basic_char_state_machine<CharT>:: state_vector *ptr_ = &_csm._sm_vector.front ();
273   Записывает в iter_._dfas значение _csm._sm_vector.size ()
274   Записывает в iter_._states значение iter_._data.states = ptr_->size ()
275   Записывает в iter_._transitions значение iter_._data.transitions = ptr_->front ()._transitions.size ()
277   Записывает в iter_._dfa значение iter_._data.dfa = 0
278   Записывает в iter_._state значение iter_._data.state = 0
279   Записывает в iter_._transition значение 0
280   Записывает в iter_._data.end_state значение ptr_->front ()._end_state
281   Записывает в iter_._data.id значение ptr_->front ()._id
282   Записывает в iter_._data.unique_id значение ptr_->front ()._unique_id
283   Записывает в iter_._data.goto_dfa значение ptr_->front ()._state
284   Записывает в iter_._data.bol_index значение ptr_->front ()._bol_index
285   Записывает в iter_._data.eol_index значение ptr_->front ()._eol_index
286   Записывает в iter_._token_iter значение ptr_->front ()._transitions.begin ()
287   Записывает в iter_._token_end значение ptr_->front ()._transitions.end ()
291   Если (iter_._transitions)
293     Операция — ++iter_
297 Возвращает iter_
```

<a id="sym-1752012"></a>

## boost::lexer::basic_state_machine::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/state_machine.hpp, строка 300 · function

```
iterator boost::lexer::basic_state_machine::end() const
```

AST · строки 300–306

```
302 Объявляет — iterator iter_;
304 Записывает в iter_._sm значение const_cast<basic_state_machine *>(this)
305 Возвращает iter_
```

<a id="sym-1752013"></a>

## boost::lexer::basic_state_machine::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/state_machine.hpp, строка 308 · function

```
void boost::lexer::basic_state_machine::swap(basic_state_machine & sm_)
```

AST · строки 308–312

```
310 Вызывает _internals.swap (sm_._internals)
311 Вызывает _csm.swap (sm_._csm)
```

<a id="sym-1752014"></a>

## boost::lexer::basic_state_machine::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/state_machine.hpp, строка 314 · function

```
const detail::internals & boost::lexer::basic_state_machine::data() const
```

Границы Ctags · строки 314–317

```
316 Возвращает _internals
```

<a id="sym-1752015"></a>

## boost::lexer::basic_state_machine::check_for_csm

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/state_machine.hpp, строка 323 · function

```
void boost::lexer::basic_state_machine::check_for_csm() const
```

AST · строки 323–329

```
325 Если (_csm.empty ())
327   Вызывает human_readable (_csm)
```

<a id="sym-1752016"></a>

## boost::lexer::basic_state_machine::human_readable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/state_machine.hpp, строка 331 · function

```
void boost::lexer::basic_state_machine::human_readable(detail::basic_char_state_machine<CharT> & sm_) const
```

AST · строки 331–423

```
333 Объявляет — const std::size_t max_ = sizeof (CharT) == 1 ? num_chars : num_wchar_ts;
335 Объявляет — const std::size_t start_states_ = _internals._dfa->size ();
337 Вызывает sm_.clear ()
338 Вызывает sm_._sm_vector.resize (start_states_)
340 Цикл — for (std::size_t start_state_index_ = 0; start_state_index_ < start_states_; ++start_state_index_)
343   Объявляет — const detail::internals::size_t_vector *lu_ = _internals._lookup[start_state_index_];
345   Объявляет — const std::size_t alphabet_ = _internals._dfa_alphabet[start_state_index_] - dfa_offset;
347   Объявляет — std::vector<std::basic_string<CharT> > chars_ (alphabet_);
348   Объявляет — const std::size_t states_ = _internals._dfa[start_state_index_]-> size () / (alphabet_ + dfa_offset);
350   Объявляет — const std::size_t *read_ptr_ = &_internals. _dfa[start_state_index_]->front () + alphabet_ + dfa_offset;
353   Вызывает sm_._sm_vector[start_state_index_].resize (states_ - 1)
355   Цикл — for (std::size_t alpha_index_ = 0; alpha_index_ < max_; ++alpha_index_)
358     Объявляет — const std::size_t col_ = lu_->at (alpha_index_);
360     Если (col_ != static_cast<std::size_t>(dead_state_index))
362       Обновляет chars_[col_ - dfa_offset] операцией += с static_cast<CharT> (alpha_index_)
367   Цикл — for (std::size_t state_index_ = 1; state_index_ < states_; ++state_index_)
370     Объявляет — typename detail::basic_char_state_machine<CharT>::state *state_ = &sm_._sm_vector[start_state_index_] [state_index_ - 1];
374     Записывает в state_->_end_state значение *read_ptr_ != 0
375     Записывает в state_->_id значение *(read_ptr_ + id_index)
376     Записывает в state_->_unique_id значение *(read_ptr_ + unique_id_index)
377     Записывает в state_->_state значение *(read_ptr_ + state_index)
378     Записывает в state_->_bol_index значение *(read_ptr_ + bol_index) - 1
379     Записывает в state_->_eol_index значение *(read_ptr_ + eol_index) - 1
380     Обновляет read_ptr_ операцией += с dfa_offset
382     Цикл — for (std::size_t col_index_ = 0; col_index_ < alphabet_; ++col_index_, ++read_ptr_)
385       Объявляет — const std::size_t transition_ = *read_ptr_;
387       Если (transition_ != 0)
389         Объявляет — const std::size_t i_ = transition_ - 1;
390         Объявляет — typename detail::basic_char_state_machine<CharT>:: state::size_t_string_token_map::iterator iter_ = state_->_transitions.find (i_);
394         Если (iter_ == state_->_transitions.end ())
396           Объявляет — basic_string_token<CharT> token_ (false, chars_[col_index_]);
398           Объявляет — typename detail::basic_char_state_machine<CharT>:: state::size_t_string_token_pair pair_ (i_, token_);
402           Вызывает state_->_transitions.insert (pair_)
404         Иначе
406           Обновляет iter_->second._charset операцией += с chars_[col_index_]
411     Цикл — for (typename detail::basic_char_state_machine<CharT>::state:: size_t_string_token_map::iterator iter_ = state_->_transitions.begin (), end_ = state_->_transitions.end (); iter_ != end_; ++iter_)
417       Вызывает std::sort (iter_->second._charset.begin (), iter_->second._charset.end ())
419       Вызывает iter_->second.normalise ()
```

<a id="sym-1752017"></a>

## boost::lexer::basic_string_token::basic_string_token

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/string_token.hpp, строка 28 · function

```
boost::lexer::basic_string_token::basic_string_token()
```

AST · строки 28–31

```
28 Инициализирует — : _negated (false)
30 Пустое тело функции.
```

<a id="sym-1752018"></a>

## boost::lexer::basic_string_token::basic_string_token

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/string_token.hpp, строка 33 · function

```
boost::lexer::basic_string_token::basic_string_token(const bool negated_,const string & charset_)
```

AST · строки 33–37

```
33 Инициализирует — : _negated (negated_), _charset (charset_)
36 Пустое тело функции.
```

<a id="sym-1752019"></a>

## boost::lexer::basic_string_token::remove_duplicates

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/string_token.hpp, строка 39 · function

```
void boost::lexer::basic_string_token::remove_duplicates()
```

AST · строки 39–50

```
41 Объявляет — const CharT *start_ = _charset.c_str ();
42 Объявляет — const CharT *end_ = start_ + _charset.size ();
47 Вызывает std::sort (const_cast<CharT *> (start_), const_cast<CharT *> (end_))
48 Вызывает _charset.erase (std::unique (_charset.begin (), _charset.end ()), _charset.end ())
```

<a id="sym-1752020"></a>

## boost::lexer::basic_string_token::normalise

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/string_token.hpp, строка 52 · function

```
void boost::lexer::basic_string_token::normalise()
```

AST · строки 52–66

```
54 Объявляет — const std::size_t max_chars_ = sizeof (CharT) == 1 ? num_chars : num_wchar_ts;
57 Если (_charset.length () == max_chars_)
59   Записывает в _negated значение !_negated
60   Вызывает _charset.clear ()
62 Иначе
62   Если (_charset.length () > max_chars_ / 2)
64     Вызывает negate ()
```

<a id="sym-1752021"></a>

## boost::lexer::basic_string_token::negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/string_token.hpp, строка 68 · function

```
void boost::lexer::basic_string_token::negate()
```

AST · строки 68–106

```
70 Объявляет — const std::size_t max_chars_ = sizeof (CharT) == 1 ? num_chars : num_wchar_ts;
72 Объявляет — CharT curr_char_ = (std::numeric_limits<CharT>::min)();
73 Объявляет — string temp_;
74 Объявляет — const CharT *curr_ = _charset.c_str ();
75 Объявляет — const CharT *chars_end_ = curr_ + _charset.size ();
77 Записывает в _negated значение !_negated
78 Вызывает temp_.resize (max_chars_ - _charset.size ())
80 Объявляет — CharT *ptr_ = const_cast<CharT *> (temp_.c_str ());
81 Объявляет — std::size_t i_ = 0;
83 Цикл с условием — while (curr_ < chars_end_)
85   Цикл с условием — while (*curr_ > curr_char_)
87     Записывает в *ptr_ значение curr_char_
88     Операция — ++ptr_
89     Операция — ++curr_char_
90     Операция — ++i_
93   Операция — ++curr_char_
94   Операция — ++curr_
95   Операция — ++i_
98 Цикл — for (; i_ < max_chars_; ++i_)
100   Записывает в *ptr_ значение curr_char_
101   Операция — ++ptr_
102   Операция — ++curr_char_
105 Записывает в _charset значение temp_
```

<a id="sym-1752022"></a>

## boost::lexer::basic_string_token::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/string_token.hpp, строка 108 · function

```
bool boost::lexer::basic_string_token::operator <(const basic_string_token & rhs_) const
```

AST · строки 108–112

```
110 Возвращает _negated < rhs_._negated || (_negated == rhs_._negated && _charset < rhs_._charset)
```

<a id="sym-1752023"></a>

## boost::lexer::basic_string_token::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/string_token.hpp, строка 114 · function

```
bool boost::lexer::basic_string_token::empty() const
```

AST · строки 114–117

```
116 Возвращает _charset.empty () && !_negated
```

<a id="sym-1752024"></a>

## boost::lexer::basic_string_token::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/string_token.hpp, строка 119 · function

```
bool boost::lexer::basic_string_token::any() const
```

AST · строки 119–122

```
121 Возвращает _charset.empty () && _negated
```

<a id="sym-1752025"></a>

## boost::lexer::basic_string_token::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/string_token.hpp, строка 124 · function

```
void boost::lexer::basic_string_token::clear()
```

AST · строки 124–128

```
126 Записывает в _negated значение false
127 Вызывает _charset.clear ()
```

<a id="sym-1752026"></a>

## boost::lexer::basic_string_token::intersect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/string_token.hpp, строка 130 · function

```
void boost::lexer::basic_string_token::intersect(basic_string_token & rhs_,basic_string_token & overlap_)
```

AST · строки 130–141

```
132 Если ((any () && rhs_.any ()) || (_negated == rhs_._negated && !any () && !rhs_.any ()))
135   Вызывает intersect_same_types (rhs_, overlap_)
137 Иначе
139   Вызывает intersect_diff_types (rhs_, overlap_)
```

<a id="sym-1752027"></a>

## boost::lexer::basic_string_token::escape_char

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/string_token.hpp, строка 143 · function

```
void boost::lexer::basic_string_token::escape_char(const CharT ch_,string & out_)
```

AST · строки 143–217

```
145 Выбор ветви — switch (ch_)
147   Ветка '\0'
148     Обновляет out_ операцией += с '\\'
149     Обновляет out_ операцией += с '0'
150     Выходит из ближайшего цикла или switch — break;
151   Ветка '\a'
152     Обновляет out_ операцией += с '\\'
153     Обновляет out_ операцией += с 'a'
154     Выходит из ближайшего цикла или switch — break;
155   Ветка '\b'
156     Обновляет out_ операцией += с '\\'
157     Обновляет out_ операцией += с 'b'
158     Выходит из ближайшего цикла или switch — break;
159   Ветка 27
160     Обновляет out_ операцией += с '\\'
161     Обновляет out_ операцией += с 'x'
162     Обновляет out_ операцией += с '1'
163     Обновляет out_ операцией += с 'b'
164     Выходит из ближайшего цикла или switch — break;
165   Ветка '\f'
166     Обновляет out_ операцией += с '\\'
167     Обновляет out_ операцией += с 'f'
168     Выходит из ближайшего цикла или switch — break;
169   Ветка '\n'
170     Обновляет out_ операцией += с '\\'
171     Обновляет out_ операцией += с 'n'
172     Выходит из ближайшего цикла или switch — break;
173   Ветка '\r'
174     Обновляет out_ операцией += с '\\'
175     Обновляет out_ операцией += с 'r'
176     Выходит из ближайшего цикла или switch — break;
177   Ветка '\t'
178     Обновляет out_ операцией += с '\\'
179     Обновляет out_ операцией += с 't'
180     Выходит из ближайшего цикла или switch — break;
181   Ветка '\v'
182     Обновляет out_ операцией += с '\\'
183     Обновляет out_ операцией += с 'v'
184     Выходит из ближайшего цикла или switch — break;
185   Ветка '\\'
186     Обновляет out_ операцией += с '\\'
187     Обновляет out_ операцией += с '\\'
188     Выходит из ближайшего цикла или switch — break;
189   Ветка '"'
190     Обновляет out_ операцией += с '\\'
191     Обновляет out_ операцией += с '"'
192     Выходит из ближайшего цикла или switch — break;
193   Ветка '\''
194     Обновляет out_ операцией += с '\\'
195     Обновляет out_ операцией += с '\''
196     Выходит из ближайшего цикла или switch — break;
197   Ветка default
199     Если (ch_ < 32 && ch_ >= 0)
201       Объявляет — std::basic_stringstream<CharT> ss_;
203       Обновляет out_ операцией += с '\\'
204       Обновляет out_ операцией += с 'x'
205       Операция — ss_ << std::hex << static_cast<std::size_t> (ch_)
207       Обновляет out_ операцией += с ss_.str ()
209     Иначе
211       Обновляет out_ операцией += с ch_
214     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1752028"></a>

## boost::lexer::basic_string_token::intersect_same_types

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/string_token.hpp, строка 220 · function

```
void boost::lexer::basic_string_token::intersect_same_types(basic_string_token & rhs_,basic_string_token & overlap_)
```

AST · строки 220–284

```
223 Если (any ())
225   Вызывает clear ()
226   Записывает в overlap_._negated значение true
227   Вызывает rhs_.clear ()
229 Иначе
231   Объявляет — typename string::iterator iter_ = _charset.begin ();
232   Объявляет — typename string::iterator end_ = _charset.end ();
233   Объявляет — typename string::iterator rhs_iter_ = rhs_._charset.begin ();
234   Объявляет — typename string::iterator rhs_end_ = rhs_._charset.end ();
236   Записывает в overlap_._negated значение _negated
238   Цикл с условием — while (iter_ != end_ && rhs_iter_ != rhs_end_)
240     Если (*iter_ < *rhs_iter_)
242       Операция — ++iter_
244     Иначе
244       Если (*iter_ > *rhs_iter_)
246         Операция — ++rhs_iter_
248       Иначе
250         Обновляет overlap_._charset операцией += с *iter_
251         Записывает в iter_ значение _charset.erase (iter_)
252         Записывает в end_ значение _charset.end ()
253         Записывает в rhs_iter_ значение rhs_._charset.erase (rhs_iter_)
254         Записывает в rhs_end_ значение rhs_._charset.end ()
258   Если (_negated)
264     Вызывает merge (_charset, overlap_._charset)
269     Вызывает merge (rhs_._charset, overlap_._charset)
270     Записывает в _negated значение false
271     Записывает в rhs_._negated значение false
272     Вызывает std::swap (_charset, rhs_._charset)
273     Вызывает normalise ()
274     Вызывает overlap_.normalise ()
275     Вызывает rhs_.normalise ()
277   Иначе
277     Если (!overlap_._charset.empty ())
279       Вызывает normalise ()
280       Вызывает overlap_.normalise ()
281       Вызывает rhs_.normalise ()
```

<a id="sym-1752029"></a>

## boost::lexer::basic_string_token::intersect_diff_types

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/string_token.hpp, строка 286 · function

```
void boost::lexer::basic_string_token::intersect_diff_types(basic_string_token & rhs_,basic_string_token & overlap_)
```

AST · строки 286–301

```
289 Если (any ())
291   Вызывает intersect_any (rhs_, overlap_)
293 Иначе
293   Если (_negated)
295     Вызывает intersect_negated (rhs_, overlap_)
297   Иначе
299     Вызывает intersect_charset (rhs_, overlap_)
```

<a id="sym-1752030"></a>

## boost::lexer::basic_string_token::intersect_any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/string_token.hpp, строка 303 · function

```
void boost::lexer::basic_string_token::intersect_any(basic_string_token & rhs_,basic_string_token & overlap_)
```

AST · строки 303–313

```
305 Если (rhs_._negated)
307   Вызывает rhs_.intersect_negated (*this, overlap_)
309 Иначе
311   Вызывает rhs_.intersect_charset (*this, overlap_)
```

<a id="sym-1752031"></a>

## boost::lexer::basic_string_token::intersect_negated

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/string_token.hpp, строка 315 · function

```
void boost::lexer::basic_string_token::intersect_negated(basic_string_token & rhs_,basic_string_token & overlap_)
```

AST · строки 315–330

```
318 Если (rhs_.any ())
320   Записывает в overlap_._negated значение true
321   Записывает в overlap_._charset значение _charset
322   Записывает в rhs_._negated значение false
323   Записывает в rhs_._charset значение _charset
324   Вызывает clear ()
326 Иначе
328   Вызывает rhs_.intersect_charset (*this, overlap_)
```

<a id="sym-1752032"></a>

## boost::lexer::basic_string_token::intersect_charset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/string_token.hpp, строка 332 · function

```
void boost::lexer::basic_string_token::intersect_charset(basic_string_token & rhs_,basic_string_token & overlap_)
```

AST · строки 332–393

```
335 Если (rhs_.any ())
337   Записывает в overlap_._charset значение _charset
338   Записывает в rhs_._negated значение true
339   Записывает в rhs_._charset значение _charset
340   Вызывает clear ()
342 Иначе
344   Объявляет — typename string::iterator iter_ = _charset.begin ();
345   Объявляет — typename string::iterator end_ = _charset.end ();
346   Объявляет — typename string::iterator rhs_iter_ = rhs_._charset.begin ();
347   Объявляет — typename string::iterator rhs_end_ = rhs_._charset.end ();
349   Цикл с условием — while (iter_ != end_ && rhs_iter_ != rhs_end_)
351     Если (*iter_ < *rhs_iter_)
353       Обновляет overlap_._charset операцией += с *iter_
354       Записывает в rhs_iter_ значение rhs_._charset.insert (rhs_iter_, *iter_)
355       Операция — ++rhs_iter_
356       Записывает в rhs_end_ значение rhs_._charset.end ()
357       Записывает в iter_ значение _charset.erase (iter_)
358       Записывает в end_ значение _charset.end ()
360     Иначе
360       Если (*iter_ > *rhs_iter_)
362         Операция — ++rhs_iter_
364       Иначе
366         Операция — ++iter_
367         Операция — ++rhs_iter_
371   Если (iter_ != end_)
375     Объявляет — string temp_ (iter_, end_);
378     Вызывает merge (temp_, overlap_._charset)
379     Вызывает _charset.erase (iter_, end_)
382   Если (!overlap_._charset.empty ())
384     Вызывает merge (overlap_._charset, rhs_._charset)
386     Вызывает rhs_._charset.erase (std::unique (rhs_._charset.begin (), rhs_._charset.end ()), rhs_._charset.end ())
388     Вызывает normalise ()
389     Вызывает overlap_.normalise ()
390     Вызывает rhs_.normalise ()
```

<a id="sym-1752033"></a>

## boost::lexer::basic_string_token::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/string_token.hpp, строка 395 · function

```
void boost::lexer::basic_string_token::merge(string & src_,string & dest_)
```

AST · строки 395–402

```
397 Объявляет — string tmp_ (src_.size () + dest_.size (), 0);
399 Вызывает std::merge (src_.begin (), src_.end (), dest_.begin (), dest_.end (), tmp_.begin ())
401 Записывает в dest_ значение tmp_
```

<a id="sym-1752034"></a>

## boost::spirit::detail::make_cons

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/make_cons.hpp, строка 52 · function

```
fusion::cons<typename as_meta_element<Car>::type,Cdr> boost::spirit::detail::make_cons(Car const & car,Cdr const & cdr)
```

AST · строки 52–57

```
54 Операция — typedef typename as_meta_element<Car>::type car_type;
55 Операция — typedef typename fusion::cons<car_type, Cdr> result;
56 Возвращает result(car, cdr)
```

<a id="sym-1752035"></a>

## boost::spirit::detail::make_cons

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/make_cons.hpp, строка 61 · function

```
fusion::cons<typename as_meta_element<Car>::type> boost::spirit::detail::make_cons(Car const & car)
```

AST · строки 61–66

```
63 Операция — typedef typename as_meta_element<Car>::type car_type;
64 Операция — typedef typename fusion::cons<car_type> result;
65 Возвращает result(car)
```

<a id="sym-1752036"></a>

## boost::spirit::detail::make_cons

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/make_cons.hpp, строка 74 · function

```
fusion::cons<typename as_meta_element<Car>::type> boost::spirit::detail::make_cons(Car & car,typename enable_if<is_function<Car>>::type * =0)
```

AST · строки 74–79

```
76 Операция — typedef typename as_meta_element<Car>::type car_type;
77 Операция — typedef typename fusion::cons<car_type> result;
78 Возвращает result(car)
```

<a id="sym-1752037"></a>

## boost::spirit::traits::pow10_helper::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/pow10.hpp, строка 32 · function

```
T boost::spirit::traits::pow10_helper::call(unsigned dim)
```

AST · строки 32–36

```
34 Объявляет — using namespace std;
35 Возвращает pow(T(10), T(dim))
```

<a id="sym-1752038"></a>

## boost::spirit::traits::pow10_helper::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/pow10.hpp, строка 42 · function

```
unused_type boost::spirit::traits::pow10_helper::call(unused_type)
```

AST · строки 42–45

```
44 Возвращает unused
```

<a id="sym-1752039"></a>

## boost::spirit::traits::pow10_helper::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/pow10.hpp, строка 52 · function

```
double boost::spirit::traits::pow10_helper::call(unsigned dim)
```

AST · строки 52–90

```
54 Объявляет — static double const exponents[] = { 1e0, 1e1, 1e2, 1e3, 1e4, 1e5, 1e6, 1e7, 1e8, 1e9, 1e10, 1e11, 1e12, 1e13, 1e14, 1e15, 1e16, 1e17, 1e18, 1e19, 1e20, 1e21, 1e22, 1e23, 1e24, 1e25, 1e26, 1e27, 1e28, 1e29, 1e30, 1e31, 1e32, 1e33, 1e34, 1e35, 1e36, 1e37, 1e38, 1e39, 1e40, 1e41, 1e42, 1e43, 1e44, 1e45, 1e46, 1e47, 1e48, 1e49, 1e50, 1e51, 1e52, 1e53, 1e54, 1e55, 1e56, 1e57, 1e58, 1e59, 1e60, 1e61, 1e62, 1e63, 1e64, 1e65, 1e66, 1e67, 1e68, 1e69, 1e70, 1e71, 1e72, 1e73, 1e74, 1e75, 1e76, 1e77, 1e78, 1e79, 1e80, 1e81, 1e82, 1e83, 1e84, 1e85, 1e86, 1e87, 1e88, 1e89, 1e90, 1e91, 1e92, 1e93, 1e94, 1e95, 1e96, 1e97, 1e98, 1e99, 1e100, 1e101, 1e102, 1e103, 1e104, 1e105, 1e106, 1e107, 1e108, 1e109, 1e110, 1e111, 1e112, 1e113, 1e114, 1e115, 1e116, 1e117, 1e118, 1e119, 1e120, 1e121, 1e122, 1e123, 1e124, 1e125, 1e126, 1e127, 1e128, 1e129, 1e130, 1e131, 1e132, 1e133, 1e134, 1e135, 1e136, 1e137, 1e138, 1e139, 1e140, 1e141, 1e142, 1e143, 1e144, 1e145, 1e146, 1e147, 1e148, 1e149, 1e150, 1e151, 1e152, 1e153, 1e154, 1e155, 1e156, 1e157, 1e158, 1e159, 1e160, 1e161, 1e162, 1e163, 1e164, 1e165, 1e166, 1e167, 1e168, 1e169, 1e170, 1e171, 1e172, 1e173, 1e174, 1e175, 1e176, 1e177, 1e178, 1e179, 1e180, 1e181, 1e182, 1e183, 1e184, 1e185, 1e186, 1e187, 1e188, 1e189, 1e190, 1e191, 1e192, 1e193, 1e194, 1e195, 1e196, 1e197, 1e198, 1e199, 1e200, 1e201, 1e202, 1e203, 1e204, 1e205, 1e206, 1e207, 1e208, 1e209, 1e210, 1e211, 1e212, 1e213, 1e214, 1e215, 1e216, 1e217, 1e218, 1e219, 1e220, 1e221, 1e222, 1e223, 1e224, 1e225, 1e226, 1e227, 1e228, 1e229, 1e230, 1e231, 1e232, 1e233, 1e234, 1e235, 1e236, 1e237, 1e238, 1e239, 1e240, 1e241, 1e242, 1e243, 1e244, 1e245, 1e246, 1e247, 1e248, 1e249, 1e250, 1e251, 1e252, 1e253, 1e254, 1e255, 1e256, 1e257, 1e258, 1e259, 1e260, 1e261, 1e262, 1e263, 1e264, 1e265, 1e266, 1e267, 1e268, 1e269, 1e270, 1e271, 1e272, 1e273, 1e274, 1e275, 1e276, 1e277, 1e278, 1e279, 1e280, 1e281, 1e282, 1e283, 1e284, 1e285, 1e286, 1e287, 1e288, 1e289, 1e290, 1e291, 1e292, 1e293, 1e294, 1e295, 1e296, 1e297, 1e298, 1e299, 1e300, 1e301, 1e302, 1e303, 1e304, 1e305, 1e306, 1e307, 1e308, };
88 Вызывает BOOST_ASSERT(dim < sizeof(exponents)/sizeof(double))
89 Возвращает exponents[dim]
```

<a id="sym-1752040"></a>

## boost::spirit::traits::pow10_helper::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/pow10.hpp, строка 96 · function

```
float boost::spirit::traits::pow10_helper::call(unsigned dim)
```

AST · строки 96–99

```
98 Возвращает pow10_helper<double>::call(dim)
```

<a id="sym-1752041"></a>

## boost::spirit::traits::pow10

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/pow10.hpp, строка 104 · function

```
T boost::spirit::traits::pow10(unsigned dim)
```

AST · строки 104–107

```
106 Возвращает pow10_helper<T>::call(dim)
```

<a id="sym-1752042"></a>

## boost::spirit::detail::what_function::what_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/what_function.hpp, строка 27 · function

```
boost::spirit::detail::what_function::what_function(info & what_,Context & context_)
```

AST · строки 27–31

```
28 Инициализирует — : what(what_), context(context_)
30 Записывает в what.value значение std::list<info>()
```

<a id="sym-1752043"></a>

## boost::spirit::detail::what_function::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/what_function.hpp, строка 34 · function

```
void boost::spirit::detail::what_function::operator ()(Component const & component) const
```

AST · строки 34–41

```
36 Ветка препроцессора — #if BOOST_WORKAROUND(BOOST_MSVC, BOOST_TESTED_AT(1600))
37   Операция — (void)component
39 Вызывает boost::get<std::list<info> >(what.value). push_back(component.what(context))
```

<a id="sym-1752044"></a>

## boost::spirit::extended_variant::extended_variant

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/extended_variant.hpp, строка 64 · function

```
boost::spirit::extended_variant::extended_variant()
```

AST · строки 64–64

```
64 Инициализирует — : var()
64 Пустое тело функции.
```

<a id="sym-1752045"></a>

## boost::spirit::extended_variant::extended_variant

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/extended_variant.hpp, строка 67 · function

```
boost::spirit::extended_variant::extended_variant(T const & var)
```

AST · строки 67–68

```
68 Инициализирует — : var(var)
68 Пустое тело функции.
```

<a id="sym-1752046"></a>

## boost::spirit::extended_variant::extended_variant

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/extended_variant.hpp, строка 71 · function

```
boost::spirit::extended_variant::extended_variant(T & var)
```

AST · строки 71–72

```
72 Инициализирует — : var(var)
72 Пустое тело функции.
```

<a id="sym-1752047"></a>

## boost::spirit::extended_variant::apply_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/extended_variant.hpp, строка 75 · function

```
F::result_type boost::spirit::extended_variant::apply_visitor(F const & v)
```

Возвращает результат var.apply_visitor с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–78

```
77 Возвращает var.apply_visitor(v)
```

<a id="sym-1752048"></a>

## boost::spirit::extended_variant::apply_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/extended_variant.hpp, строка 81 · function

```
F::result_type boost::spirit::extended_variant::apply_visitor(F const & v) const
```

Возвращает результат var.apply_visitor с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–84

```
83 Возвращает var.apply_visitor(v)
```

<a id="sym-1752049"></a>

## boost::spirit::extended_variant::apply_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/extended_variant.hpp, строка 87 · function

```
F::result_type boost::spirit::extended_variant::apply_visitor(F & v)
```

Возвращает результат var.apply_visitor с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–90

```
89 Возвращает var.apply_visitor(v)
```

<a id="sym-1752050"></a>

## boost::spirit::extended_variant::apply_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/extended_variant.hpp, строка 93 · function

```
F::result_type boost::spirit::extended_variant::apply_visitor(F & v) const
```

Возвращает результат var.apply_visitor с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–96

```
95 Возвращает var.apply_visitor(v)
```

<a id="sym-1752051"></a>

## boost::spirit::extended_variant::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/extended_variant.hpp, строка 98 · function

```
variant_type const & boost::spirit::extended_variant::get() const
```

Границы Ctags · строки 98–101

```
100 Возвращает var
```

<a id="sym-1752052"></a>

## boost::spirit::extended_variant::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/extended_variant.hpp, строка 103 · function

```
variant_type & boost::spirit::extended_variant::get()
```

Границы Ctags · строки 103–106

```
105 Возвращает var
```

<a id="sym-1752053"></a>

## boost::spirit::extended_variant::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/extended_variant.hpp, строка 108 · function

```
void boost::spirit::extended_variant::swap(extended_variant & rhs)
```

Передаёт управление var.swap с аргументами rhs.var. Сам вызов записан как отдельная инструкция.

AST · строки 108–111

```
110 Вызывает var.swap(rhs.var)
```

<a id="sym-1752054"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/extended_variant.hpp, строка 122 · function

```
T const & boost::get(boost::spirit::extended_variant<BOOST_SPIRIT_EXTENDED_VARIANT_ENUM_PARAMS (T)> const & x)
```

AST · строки 122–126

```
125 Возвращает boost::get<T>(x.get())
```

<a id="sym-1752055"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/extended_variant.hpp, строка 130 · function

```
T & boost::get(boost::spirit::extended_variant<BOOST_SPIRIT_EXTENDED_VARIANT_ENUM_PARAMS (T)> & x)
```

AST · строки 130–134

```
133 Возвращает boost::get<T>(x.get())
```

<a id="sym-1752056"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/extended_variant.hpp, строка 138 · function

```
T const * boost::get(boost::spirit::extended_variant<BOOST_SPIRIT_EXTENDED_VARIANT_ENUM_PARAMS (T)> const * x)
```

AST · строки 138–142

```
141 Возвращает boost::get<T>(&x->get())
```

<a id="sym-1752057"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/extended_variant.hpp, строка 146 · function

```
T * boost::get(boost::spirit::extended_variant<BOOST_SPIRIT_EXTENDED_VARIANT_ENUM_PARAMS (T)> * x)
```

AST · строки 146–150

```
149 Возвращает boost::get<T>(&x->get())
```

<a id="sym-1752058"></a>

## boost::spirit::info::info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/info.hpp, строка 42 · function

```
boost::spirit::info::info(utf8_string const & tag_)
```

AST · строки 42–43

```
43 Инициализирует — : tag(tag_), value(nil_())
43 Пустое тело функции.
```

<a id="sym-1752059"></a>

## boost::spirit::info::info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/info.hpp, строка 46 · function

```
boost::spirit::info::info(utf8_string const & tag_,T const & value_)
```

AST · строки 46–47

```
47 Инициализирует — : tag(tag_), value(value_)
47 Пустое тело функции.
```

<a id="sym-1752060"></a>

## boost::spirit::info::info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/info.hpp, строка 49 · function

```
boost::spirit::info::info(utf8_string const & tag_,char value_)
```

AST · строки 49–50

```
50 Инициализирует — : tag(tag_), value(utf8_string(1, value_))
50 Пустое тело функции.
```

<a id="sym-1752061"></a>

## boost::spirit::info::info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/info.hpp, строка 52 · function

```
boost::spirit::info::info(utf8_string const & tag_,wchar_t value_)
```

AST · строки 52–53

```
53 Инициализирует — : tag(tag_), value(to_utf8(value_))
53 Пустое тело функции.
```

<a id="sym-1752062"></a>

## boost::spirit::info::info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/info.hpp, строка 55 · function

```
boost::spirit::info::info(utf8_string const & tag_,ucs4_char value_)
```

AST · строки 55–56

```
56 Инициализирует — : tag(tag_), value(to_utf8(value_))
56 Пустое тело функции.
```

<a id="sym-1752063"></a>

## boost::spirit::info::info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/info.hpp, строка 59 · function

```
boost::spirit::info::info(utf8_string const & tag_,Char const * str)
```

AST · строки 59–60

```
60 Инициализирует — : tag(tag_), value(to_utf8(str))
60 Пустое тело функции.
```

<a id="sym-1752064"></a>

## boost::spirit::info::info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/info.hpp, строка 63 · function

```
boost::spirit::info::info(utf8_string const & tag_,std::basic_string<Char,Traits,Allocator> const & str)
```

AST · строки 63–65

```
65 Инициализирует — : tag(tag_), value(to_utf8(str))
65 Пустое тело функции.
```

<a id="sym-1752065"></a>

## boost::spirit::basic_info_walker::basic_info_walker

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/info.hpp, строка 81 · function

```
boost::spirit::basic_info_walker::basic_info_walker(Callback & callback_,utf8_string const & tag_,int depth_)
```

AST · строки 81–82

```
82 Инициализирует — : callback(callback_), tag(tag_), depth(depth_)
82 Пустое тело функции.
```

<a id="sym-1752066"></a>

## boost::spirit::basic_info_walker::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/info.hpp, строка 84 · function

```
void boost::spirit::basic_info_walker::operator ()(info::nil_) const
```

Передаёт управление callback.element с аргументами tag, "", depth. Сам вызов записан как отдельная инструкция.

AST · строки 84–87

```
86 Вызывает callback.element(tag, "", depth)
```

<a id="sym-1752067"></a>

## boost::spirit::basic_info_walker::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/info.hpp, строка 89 · function

```
void boost::spirit::basic_info_walker::operator ()(utf8_string const & str) const
```

Передаёт управление callback.element с аргументами tag, str, depth. Сам вызов записан как отдельная инструкция.

AST · строки 89–92

```
91 Вызывает callback.element(tag, str, depth)
```

<a id="sym-1752068"></a>

## boost::spirit::basic_info_walker::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/info.hpp, строка 94 · function

```
void boost::spirit::basic_info_walker::operator ()(info const & what) const
```

AST · строки 94–98

```
96 Вызывает boost::apply_visitor( this_type(callback, what.tag, depth+1), what.value)
```

<a id="sym-1752069"></a>

## boost::spirit::basic_info_walker::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/info.hpp, строка 100 · function

```
void boost::spirit::basic_info_walker::operator ()(std::pair<info,info> const & pair) const
```

AST · строки 100–107

```
102 Вызывает callback.element(tag, "", depth)
103 Вызывает boost::apply_visitor( this_type(callback, pair.first.tag, depth+1), pair.first.value)
105 Вызывает boost::apply_visitor( this_type(callback, pair.second.tag, depth+1), pair.second.value)
```

<a id="sym-1752070"></a>

## boost::spirit::basic_info_walker::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/info.hpp, строка 109 · function

```
void boost::spirit::basic_info_walker::operator ()(std::list<info> const & l) const
```

AST · строки 109–118

```
111 Вызывает callback.element(tag, "", depth)
112 Цикл — for (std::list<info>::const_iterator it = l.begin(), end = l.end(); it != end; ++it)
115   Вызывает boost::apply_visitor( this_type(callback, it->tag, depth+1), it->value)
```

<a id="sym-1752071"></a>

## boost::spirit::simple_printer::simple_printer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/info.hpp, строка 131 · function

```
boost::spirit::simple_printer::simple_printer(Out & out_)
```

AST · строки 131–132

```
132 Инициализирует — : out(out_)
132 Пустое тело функции.
```

<a id="sym-1752072"></a>

## boost::spirit::simple_printer::element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/info.hpp, строка 134 · function

```
void boost::spirit::simple_printer::element(string const & tag,string const & value,int) const
```

AST · строки 134–140

```
136 Если (value.empty())
137   Операция — out << '<' << tag << '>'
138 Иначе
139   Операция — out << '"' << value << '"'
```

<a id="sym-1752073"></a>

## boost::spirit::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/info.hpp, строка 149 · function

```
Out & boost::spirit::operator <<(Out & out,info const & what)
```

Границы Ctags · строки 149–155

```
151 Объявляет — simple_printer<Out> pr(out);
152 Объявляет — basic_info_walker<simple_printer<Out> > walker(pr, what.tag, 0);
153 Вызывает boost::apply_visitor(walker, what.value)
154 Возвращает out
```

<a id="sym-1752074"></a>

## boost::spirit::iterator_policies::illegal_backtracking::illegal_backtracking

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/buf_id_check_policy.hpp, строка 27 · function

```
boost::spirit::iterator_policies::illegal_backtracking::illegal_backtracking()
```

Границы Ctags · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-1752075"></a>

## boost::spirit::iterator_policies::illegal_backtracking::~illegal_backtracking

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/buf_id_check_policy.hpp, строка 28 · function

```
boost::spirit::iterator_policies::illegal_backtracking::~illegal_backtracking()
```

Границы Ctags · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-1752076"></a>

## boost::spirit::iterator_policies::illegal_backtracking::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/buf_id_check_policy.hpp, строка 30 · function

```
char const * boost::spirit::iterator_policies::illegal_backtracking::what() const
```

Границы Ctags · строки 30–33

```
32 Возвращает "boost::spirit::multi_pass::illegal_backtracking"
```

<a id="sym-1752077"></a>

## boost::spirit::iterator_policies::buf_id_check::unique::unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/buf_id_check_policy.hpp, строка 50 · function

```
boost::spirit::iterator_policies::buf_id_check::unique::unique()
```

AST · строки 50–50

```
50 Инициализирует — : buf_id(0)
50 Пустое тело функции.
```

<a id="sym-1752078"></a>

## boost::spirit::iterator_policies::buf_id_check::unique::unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/buf_id_check_policy.hpp, строка 51 · function

```
boost::spirit::iterator_policies::buf_id_check::unique::unique(unique const & x)
```

AST · строки 51–51

```
51 Инициализирует — : buf_id(x.buf_id)
51 Пустое тело функции.
```

<a id="sym-1752079"></a>

## boost::spirit::iterator_policies::buf_id_check::unique::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/buf_id_check_policy.hpp, строка 53 · function

```
void boost::spirit::iterator_policies::buf_id_check::unique::swap(unique & x)
```

Передаёт управление boost::core::invoke_swap с аргументами buf_id, x.buf_id. Сам вызов записан как отдельная инструкция.

AST · строки 53–56

```
55 Вызывает boost::core::invoke_swap(buf_id, x.buf_id)
```

<a id="sym-1752080"></a>

## boost::spirit::iterator_policies::buf_id_check::unique::docheck

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/buf_id_check_policy.hpp, строка 60 · function

```
void boost::spirit::iterator_policies::buf_id_check::unique::docheck(MultiPass const & mp)
```

AST · строки 60–64

```
62 Если (mp.buf_id != mp.shared()->shared_buf_id)
63   Вызывает boost::throw_exception(illegal_backtracking())
```

<a id="sym-1752081"></a>

## boost::spirit::iterator_policies::buf_id_check::unique::clear_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/buf_id_check_policy.hpp, строка 68 · function

```
void boost::spirit::iterator_policies::buf_id_check::unique::clear_queue(MultiPass & mp)
```

AST · строки 68–72

```
70 Операция — ++mp.shared()->shared_buf_id
71 Операция — ++mp.buf_id
```

<a id="sym-1752082"></a>

## boost::spirit::iterator_policies::buf_id_check::unique::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/buf_id_check_policy.hpp, строка 75 · function

```
void boost::spirit::iterator_policies::buf_id_check::unique::destroy(MultiPass &)
```

AST · строки 75–75

```
75 Пустое тело функции.
```

<a id="sym-1752083"></a>

## boost::spirit::iterator_policies::buf_id_check::shared::shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/buf_id_check_policy.hpp, строка 84 · function

```
boost::spirit::iterator_policies::buf_id_check::shared::shared()
```

AST · строки 84–84

```
84 Инициализирует — : shared_buf_id(0)
84 Пустое тело функции.
```

<a id="sym-1752084"></a>

## boost::spirit::iterator_policies::buffering_input_iterator::unique::unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/buffering_input_iterator_policy.hpp, строка 55 · function

```
boost::spirit::iterator_policies::buffering_input_iterator::unique::unique()
```

AST · строки 55–55

```
55 Пустое тело функции.
```

<a id="sym-1752085"></a>

## boost::spirit::iterator_policies::buffering_input_iterator::unique::unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/buffering_input_iterator_policy.hpp, строка 56 · function

```
boost::spirit::iterator_policies::buffering_input_iterator::unique::unique(T)
```

AST · строки 56–56

```
56 Пустое тело функции.
```

<a id="sym-1752086"></a>

## boost::spirit::iterator_policies::buffering_input_iterator::unique::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/buffering_input_iterator_policy.hpp, строка 58 · function

```
void boost::spirit::iterator_policies::buffering_input_iterator::unique::swap(unique &)
```

AST · строки 58–58

```
58 Пустое тело функции.
```

<a id="sym-1752087"></a>

## boost::spirit::iterator_policies::buffering_input_iterator::unique::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/buffering_input_iterator_policy.hpp, строка 62 · function

```
void boost::spirit::iterator_policies::buffering_input_iterator::unique::destroy(MultiPass &)
```

AST · строки 62–62

```
62 Пустое тело функции.
```

<a id="sym-1752088"></a>

## boost::spirit::iterator_policies::buffering_input_iterator::unique::get_input

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/buffering_input_iterator_policy.hpp, строка 65 · function

```
MultiPass::reference boost::spirit::iterator_policies::buffering_input_iterator::unique::get_input(MultiPass & mp)
```

AST · строки 65–68

```
67 Возвращает mp.shared()->get_input()
```

<a id="sym-1752089"></a>

## boost::spirit::iterator_policies::buffering_input_iterator::unique::advance_input

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/buffering_input_iterator_policy.hpp, строка 71 · function

```
void boost::spirit::iterator_policies::buffering_input_iterator::unique::advance_input(MultiPass & mp)
```

AST · строки 71–75

```
73 Вызывает BOOST_ASSERT(0 != mp.shared())
74 Вызывает mp.shared()->advance_input()
```

<a id="sym-1752090"></a>

## boost::spirit::iterator_policies::buffering_input_iterator::unique::input_at_eof

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/buffering_input_iterator_policy.hpp, строка 79 · function

```
bool boost::spirit::iterator_policies::buffering_input_iterator::unique::input_at_eof(MultiPass const & mp)
```

AST · строки 79–83

```
81 Объявляет — static T const end_iter;
82 Возвращает mp.shared()->input_ == end_iter
```

<a id="sym-1752091"></a>

## boost::spirit::iterator_policies::buffering_input_iterator::unique::input_is_valid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/buffering_input_iterator_policy.hpp, строка 86 · function

```
bool boost::spirit::iterator_policies::buffering_input_iterator::unique::input_is_valid(MultiPass const & mp,value_type const &)
```

AST · строки 86–89

```
88 Возвращает mp.shared()->input_is_valid_
```

<a id="sym-1752092"></a>

## boost::spirit::iterator_policies::buffering_input_iterator::shared::shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/buffering_input_iterator_policy.hpp, строка 102 · function

```
boost::spirit::iterator_policies::buffering_input_iterator::shared::shared(T const & input)
```

AST · строки 102–103

```
103 Инициализирует — : input_(input), curtok_(0), input_is_valid_(false)
103 Пустое тело функции.
```

<a id="sym-1752093"></a>

## boost::spirit::iterator_policies::buffering_input_iterator::shared::advance_input

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/buffering_input_iterator_policy.hpp, строка 105 · function

```
void boost::spirit::iterator_policies::buffering_input_iterator::shared::advance_input()
```

AST · строки 105–109

```
107 Операция — ++input_
108 Записывает в input_is_valid_ значение false
```

<a id="sym-1752094"></a>

## boost::spirit::iterator_policies::buffering_input_iterator::shared::get_input

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/buffering_input_iterator_policy.hpp, строка 111 · function

```
result_type & boost::spirit::iterator_policies::buffering_input_iterator::shared::get_input()
```

Границы Ctags · строки 111–118

```
113 Если (!input_is_valid_)
114   Записывает в curtok_ значение *input_
115   Записывает в input_is_valid_ значение true
117 Возвращает curtok_
```

<a id="sym-1752095"></a>

## boost::spirit::iterator_policies::multi_pass_unique::multi_pass_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/combine_policies.hpp, строка 40 · function

```
boost::spirit::iterator_policies::multi_pass_unique::multi_pass_unique()
```

AST · строки 40–40

```
40 Пустое тело функции.
```

<a id="sym-1752096"></a>

## boost::spirit::iterator_policies::multi_pass_unique::multi_pass_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/combine_policies.hpp, строка 41 · function

```
boost::spirit::iterator_policies::multi_pass_unique::multi_pass_unique(T & x)
```

AST · строки 41–41

```
41 Инициализирует — : Input(x)
41 Пустое тело функции.
```

<a id="sym-1752097"></a>

## boost::spirit::iterator_policies::multi_pass_unique::multi_pass_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/combine_policies.hpp, строка 42 · function

```
boost::spirit::iterator_policies::multi_pass_unique::multi_pass_unique(T const & x)
```

AST · строки 42–42

```
42 Инициализирует — : Input(x)
42 Пустое тело функции.
```

<a id="sym-1752098"></a>

## boost::spirit::iterator_policies::multi_pass_unique::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/combine_policies.hpp, строка 45 · function

```
void boost::spirit::iterator_policies::multi_pass_unique::destroy(MultiPass & mp)
```

AST · строки 45–51

```
47 Вызывает Ownership::destroy(mp)
48 Вызывает Checking::destroy(mp)
49 Вызывает Input::destroy(mp)
50 Вызывает Storage::destroy(mp)
```

<a id="sym-1752099"></a>

## boost::spirit::iterator_policies::multi_pass_unique::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/combine_policies.hpp, строка 53 · function

```
void boost::spirit::iterator_policies::multi_pass_unique::swap(multi_pass_unique & x)
```

AST · строки 53–59

```
55 Вызывает this->Ownership::swap(x)
56 Вызывает this->Checking::swap(x)
57 Вызывает this->Input::swap(x)
58 Вызывает this->Storage::swap(x)
```

<a id="sym-1752100"></a>

## boost::spirit::iterator_policies::multi_pass_unique::clear_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/combine_policies.hpp, строка 62 · function

```
void boost::spirit::iterator_policies::multi_pass_unique::clear_queue(MultiPass & mp)
```

AST · строки 62–66

```
64 Вызывает Checking::clear_queue(mp)
65 Вызывает Storage::clear_queue(mp)
```

<a id="sym-1752101"></a>

## boost::spirit::iterator_policies::multi_pass_unique::multi_pass_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/combine_policies.hpp, строка 76 · function

```
boost::spirit::iterator_policies::multi_pass_unique::multi_pass_unique()
```

AST · строки 76–76

```
76 Пустое тело функции.
```

<a id="sym-1752102"></a>

## boost::spirit::iterator_policies::multi_pass_unique::multi_pass_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/combine_policies.hpp, строка 77 · function

```
boost::spirit::iterator_policies::multi_pass_unique::multi_pass_unique(T const &)
```

AST · строки 77–77

```
77 Пустое тело функции.
```

<a id="sym-1752103"></a>

## boost::spirit::iterator_policies::multi_pass_unique::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/combine_policies.hpp, строка 80 · function

```
void boost::spirit::iterator_policies::multi_pass_unique::destroy(MultiPass & mp)
```

AST · строки 80–86

```
82 Вызывает Ownership::destroy(mp)
83 Вызывает Checking::destroy(mp)
84 Вызывает Input::destroy(mp)
85 Вызывает Storage::destroy(mp)
```

<a id="sym-1752104"></a>

## boost::spirit::iterator_policies::multi_pass_unique::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/combine_policies.hpp, строка 88 · function

```
void boost::spirit::iterator_policies::multi_pass_unique::swap(multi_pass_unique & x)
```

AST · строки 88–93

```
90 Вызывает this->Ownership::swap(x)
91 Вызывает this->Checking::swap(x)
92 Вызывает this->Storage::swap(x)
```

<a id="sym-1752105"></a>

## boost::spirit::iterator_policies::multi_pass_unique::clear_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/combine_policies.hpp, строка 96 · function

```
void boost::spirit::iterator_policies::multi_pass_unique::clear_queue(MultiPass & mp)
```

AST · строки 96–100

```
98 Вызывает Checking::clear_queue(mp)
99 Вызывает Storage::clear_queue(mp)
```

<a id="sym-1752106"></a>

## boost::spirit::iterator_policies::multi_pass_unique::advance_input

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/combine_policies.hpp, строка 104 · function

```
void boost::spirit::iterator_policies::multi_pass_unique::advance_input(MultiPass & mp)
```

Передаёт управление Input::advance_input с аргументами mp. Сам вызов записан как отдельная инструкция.

AST · строки 104–105

```
105 Вызывает Input::advance_input(mp)
```

<a id="sym-1752107"></a>

## boost::spirit::iterator_policies::multi_pass_unique::get_input

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/combine_policies.hpp, строка 108 · function

```
MultiPass::reference boost::spirit::iterator_policies::multi_pass_unique::get_input(MultiPass & mp)
```

Возвращает результат Input::get_input с аргументами mp. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–109

```
109 Возвращает Input::get_input(mp)
```

<a id="sym-1752108"></a>

## boost::spirit::iterator_policies::multi_pass_unique::input_at_eof

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/combine_policies.hpp, строка 112 · function

```
bool boost::spirit::iterator_policies::multi_pass_unique::input_at_eof(MultiPass const & mp)
```

Возвращает результат Input::input_at_eof с аргументами mp. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–113

```
113 Возвращает Input::input_at_eof(mp)
```

<a id="sym-1752109"></a>

## boost::spirit::iterator_policies::multi_pass_unique::input_is_valid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/combine_policies.hpp, строка 116 · function

```
bool boost::spirit::iterator_policies::multi_pass_unique::input_is_valid(MultiPass & mp,TokenType & curtok)
```

Возвращает результат Input::input_is_valid с аргументами mp, curtok. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–117

```
117 Возвращает Input::input_is_valid(mp, curtok)
```

<a id="sym-1752110"></a>

## boost::spirit::iterator_policies::multi_pass_unique::multi_pass_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/combine_policies.hpp, строка 127 · function

```
boost::spirit::iterator_policies::multi_pass_unique::multi_pass_unique()
```

AST · строки 127–127

```
127 Пустое тело функции.
```

<a id="sym-1752111"></a>

## boost::spirit::iterator_policies::multi_pass_unique::multi_pass_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/combine_policies.hpp, строка 128 · function

```
boost::spirit::iterator_policies::multi_pass_unique::multi_pass_unique(T & x)
```

AST · строки 128–128

```
128 Инициализирует — : Input(x)
128 Пустое тело функции.
```

<a id="sym-1752112"></a>

## boost::spirit::iterator_policies::multi_pass_unique::multi_pass_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/combine_policies.hpp, строка 129 · function

```
boost::spirit::iterator_policies::multi_pass_unique::multi_pass_unique(T const & x)
```

AST · строки 129–129

```
129 Инициализирует — : Input(x)
129 Пустое тело функции.
```

<a id="sym-1752113"></a>

## boost::spirit::iterator_policies::multi_pass_unique::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/combine_policies.hpp, строка 132 · function

```
void boost::spirit::iterator_policies::multi_pass_unique::destroy(MultiPass & mp)
```

AST · строки 132–137

```
134 Вызывает Ownership::destroy(mp)
135 Вызывает Input::destroy(mp)
136 Вызывает Storage::destroy(mp)
```

<a id="sym-1752114"></a>

## boost::spirit::iterator_policies::multi_pass_unique::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/combine_policies.hpp, строка 139 · function

```
void boost::spirit::iterator_policies::multi_pass_unique::swap(multi_pass_unique & x)
```

AST · строки 139–144

```
141 Вызывает this->Ownership::swap(x)
142 Вызывает this->Input::swap(x)
143 Вызывает this->Storage::swap(x)
```

<a id="sym-1752115"></a>

## boost::spirit::iterator_policies::multi_pass_unique::clear_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/combine_policies.hpp, строка 147 · function

```
void boost::spirit::iterator_policies::multi_pass_unique::clear_queue(MultiPass & mp)
```

AST · строки 147–151

```
149 Вызывает Checking::clear_queue(mp)
150 Вызывает Storage::clear_queue(mp)
```

<a id="sym-1752116"></a>

## boost::spirit::iterator_policies::multi_pass_unique::docheck

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/combine_policies.hpp, строка 155 · function

```
void boost::spirit::iterator_policies::multi_pass_unique::docheck(MultiPass const & mp)
```

Передаёт управление Checking::docheck с аргументами mp. Сам вызов записан как отдельная инструкция.

AST · строки 155–156

```
156 Вызывает Checking::docheck(mp)
```

<a id="sym-1752117"></a>

## boost::spirit::iterator_policies::multi_pass_unique::multi_pass_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/combine_policies.hpp, строка 166 · function

```
boost::spirit::iterator_policies::multi_pass_unique::multi_pass_unique()
```

AST · строки 166–166

```
166 Пустое тело функции.
```

<a id="sym-1752118"></a>

## boost::spirit::iterator_policies::multi_pass_unique::multi_pass_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/combine_policies.hpp, строка 167 · function

```
boost::spirit::iterator_policies::multi_pass_unique::multi_pass_unique(T const &)
```

AST · строки 167–167

```
167 Пустое тело функции.
```

<a id="sym-1752119"></a>

## boost::spirit::iterator_policies::multi_pass_unique::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/combine_policies.hpp, строка 170 · function

```
void boost::spirit::iterator_policies::multi_pass_unique::destroy(MultiPass & mp)
```

AST · строки 170–175

```
172 Вызывает Ownership::destroy(mp)
173 Вызывает Input::destroy(mp)
174 Вызывает Storage::destroy(mp)
```

<a id="sym-1752120"></a>

## boost::spirit::iterator_policies::multi_pass_unique::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/combine_policies.hpp, строка 177 · function

```
void boost::spirit::iterator_policies::multi_pass_unique::swap(multi_pass_unique & x)
```

AST · строки 177–181

```
179 Вызывает this->Ownership::swap(x)
180 Вызывает this->Storage::swap(x)
```

<a id="sym-1752121"></a>

## boost::spirit::iterator_policies::multi_pass_unique::clear_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/combine_policies.hpp, строка 184 · function

```
void boost::spirit::iterator_policies::multi_pass_unique::clear_queue(MultiPass & mp)
```

AST · строки 184–188

```
186 Вызывает Checking::clear_queue(mp)
187 Вызывает Storage::clear_queue(mp)
```

<a id="sym-1752122"></a>

## boost::spirit::iterator_policies::multi_pass_unique::advance_input

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/combine_policies.hpp, строка 192 · function

```
void boost::spirit::iterator_policies::multi_pass_unique::advance_input(MultiPass & mp)
```

Передаёт управление Input::advance_input с аргументами mp. Сам вызов записан как отдельная инструкция.

AST · строки 192–193

```
193 Вызывает Input::advance_input(mp)
```

<a id="sym-1752123"></a>

## boost::spirit::iterator_policies::multi_pass_unique::get_input

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/combine_policies.hpp, строка 196 · function

```
MultiPass::reference boost::spirit::iterator_policies::multi_pass_unique::get_input(MultiPass & mp)
```

Возвращает результат Input::get_input с аргументами mp. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 196–197

```
197 Возвращает Input::get_input(mp)
```

<a id="sym-1752124"></a>

## boost::spirit::iterator_policies::multi_pass_unique::input_at_eof

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/combine_policies.hpp, строка 200 · function

```
bool boost::spirit::iterator_policies::multi_pass_unique::input_at_eof(MultiPass const & mp)
```

Возвращает результат Input::input_at_eof с аргументами mp. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 200–201

```
201 Возвращает Input::input_at_eof(mp)
```

<a id="sym-1752125"></a>

## boost::spirit::iterator_policies::multi_pass_unique::input_is_valid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/combine_policies.hpp, строка 204 · function

```
bool boost::spirit::iterator_policies::multi_pass_unique::input_is_valid(MultiPass & mp,TokenType & curtok)
```

Возвращает результат Input::input_is_valid с аргументами mp, curtok. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 204–205

```
205 Возвращает Input::input_is_valid(mp, curtok)
```

<a id="sym-1752126"></a>

## boost::spirit::iterator_policies::multi_pass_unique::docheck

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/combine_policies.hpp, строка 209 · function

```
void boost::spirit::iterator_policies::multi_pass_unique::docheck(MultiPass const & mp)
```

Передаёт управление Checking::docheck с аргументами mp. Сам вызов записан как отдельная инструкция.

AST · строки 209–210

```
210 Вызывает Checking::docheck(mp)
```

<a id="sym-1752127"></a>

## boost::spirit::iterator_policies::multi_pass_unique::multi_pass_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/combine_policies.hpp, строка 220 · function

```
boost::spirit::iterator_policies::multi_pass_unique::multi_pass_unique()
```

AST · строки 220–220

```
220 Пустое тело функции.
```

<a id="sym-1752128"></a>

## boost::spirit::iterator_policies::multi_pass_unique::multi_pass_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/combine_policies.hpp, строка 221 · function

```
boost::spirit::iterator_policies::multi_pass_unique::multi_pass_unique(T & x)
```

AST · строки 221–221

```
221 Инициализирует — : Input(x)
221 Пустое тело функции.
```

<a id="sym-1752129"></a>

## boost::spirit::iterator_policies::multi_pass_unique::multi_pass_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/combine_policies.hpp, строка 222 · function

```
boost::spirit::iterator_policies::multi_pass_unique::multi_pass_unique(T const & x)
```

AST · строки 222–222

```
222 Инициализирует — : Input(x)
222 Пустое тело функции.
```

<a id="sym-1752130"></a>

## boost::spirit::iterator_policies::multi_pass_unique::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/combine_policies.hpp, строка 225 · function

```
void boost::spirit::iterator_policies::multi_pass_unique::destroy(MultiPass & mp)
```

AST · строки 225–230

```
227 Вызывает Checking::destroy(mp)
228 Вызывает Input::destroy(mp)
229 Вызывает Storage::destroy(mp)
```

<a id="sym-1752131"></a>

## boost::spirit::iterator_policies::multi_pass_unique::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/combine_policies.hpp, строка 232 · function

```
void boost::spirit::iterator_policies::multi_pass_unique::swap(multi_pass_unique & x)
```

AST · строки 232–237

```
234 Вызывает this->Checking::swap(x)
235 Вызывает this->Input::swap(x)
236 Вызывает this->Storage::swap(x)
```

<a id="sym-1752132"></a>

## boost::spirit::iterator_policies::multi_pass_unique::clear_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/combine_policies.hpp, строка 240 · function

```
void boost::spirit::iterator_policies::multi_pass_unique::clear_queue(MultiPass & mp)
```

AST · строки 240–244

```
242 Вызывает Checking::clear_queue(mp)
243 Вызывает Storage::clear_queue(mp)
```

<a id="sym-1752133"></a>

## boost::spirit::iterator_policies::multi_pass_unique::clone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/combine_policies.hpp, строка 248 · function

```
void boost::spirit::iterator_policies::multi_pass_unique::clone(MultiPass & mp)
```

Передаёт управление Ownership::clone с аргументами mp. Сам вызов записан как отдельная инструкция.

AST · строки 248–249

```
249 Вызывает Ownership::clone(mp)
```

<a id="sym-1752134"></a>

## boost::spirit::iterator_policies::multi_pass_unique::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/combine_policies.hpp, строка 252 · function

```
bool boost::spirit::iterator_policies::multi_pass_unique::release(MultiPass & mp)
```

Возвращает результат Ownership::release с аргументами mp. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 252–253

```
253 Возвращает Ownership::release(mp)
```

<a id="sym-1752135"></a>

## boost::spirit::iterator_policies::multi_pass_unique::is_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/combine_policies.hpp, строка 256 · function

```
bool boost::spirit::iterator_policies::multi_pass_unique::is_unique(MultiPass const & mp)
```

Возвращает результат Ownership::is_unique с аргументами mp. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 256–257

```
257 Возвращает Ownership::is_unique(mp)
```

<a id="sym-1752136"></a>

## boost::spirit::iterator_policies::multi_pass_unique::multi_pass_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/combine_policies.hpp, строка 267 · function

```
boost::spirit::iterator_policies::multi_pass_unique::multi_pass_unique()
```

AST · строки 267–267

```
267 Пустое тело функции.
```

<a id="sym-1752137"></a>

## boost::spirit::iterator_policies::multi_pass_unique::multi_pass_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/combine_policies.hpp, строка 268 · function

```
boost::spirit::iterator_policies::multi_pass_unique::multi_pass_unique(T const &)
```

AST · строки 268–268

```
268 Пустое тело функции.
```

<a id="sym-1752138"></a>

## boost::spirit::iterator_policies::multi_pass_unique::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/combine_policies.hpp, строка 271 · function

```
void boost::spirit::iterator_policies::multi_pass_unique::destroy(MultiPass & mp)
```

AST · строки 271–276

```
273 Вызывает Checking::destroy(mp)
274 Вызывает Input::destroy(mp)
275 Вызывает Storage::destroy(mp)
```

<a id="sym-1752139"></a>

## boost::spirit::iterator_policies::multi_pass_unique::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/combine_policies.hpp, строка 278 · function

```
void boost::spirit::iterator_policies::multi_pass_unique::swap(multi_pass_unique & x)
```

AST · строки 278–282

```
280 Вызывает this->Checking::swap(x)
281 Вызывает this->Storage::swap(x)
```

<a id="sym-1752140"></a>

## boost::spirit::iterator_policies::multi_pass_unique::clear_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/combine_policies.hpp, строка 285 · function

```
void boost::spirit::iterator_policies::multi_pass_unique::clear_queue(MultiPass & mp)
```

AST · строки 285–289

```
287 Вызывает Checking::clear_queue(mp)
288 Вызывает Storage::clear_queue(mp)
```

<a id="sym-1752141"></a>

## boost::spirit::iterator_policies::multi_pass_unique::advance_input

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/combine_policies.hpp, строка 293 · function

```
void boost::spirit::iterator_policies::multi_pass_unique::advance_input(MultiPass & mp)
```

Передаёт управление Input::advance_input с аргументами mp. Сам вызов записан как отдельная инструкция.

AST · строки 293–294

```
294 Вызывает Input::advance_input(mp)
```

<a id="sym-1752142"></a>

## boost::spirit::iterator_policies::multi_pass_unique::get_input

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/combine_policies.hpp, строка 297 · function

```
MultiPass::reference boost::spirit::iterator_policies::multi_pass_unique::get_input(MultiPass & mp)
```

Возвращает результат Input::get_input с аргументами mp. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 297–298

```
298 Возвращает Input::get_input(mp)
```

<a id="sym-1752143"></a>

## boost::spirit::iterator_policies::multi_pass_unique::input_at_eof

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/combine_policies.hpp, строка 301 · function

```
bool boost::spirit::iterator_policies::multi_pass_unique::input_at_eof(MultiPass const & mp)
```

Возвращает результат Input::input_at_eof с аргументами mp. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 301–302

```
302 Возвращает Input::input_at_eof(mp)
```

<a id="sym-1752144"></a>

## boost::spirit::iterator_policies::multi_pass_unique::input_is_valid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/combine_policies.hpp, строка 305 · function

```
bool boost::spirit::iterator_policies::multi_pass_unique::input_is_valid(MultiPass & mp,TokenType & curtok)
```

Возвращает результат Input::input_is_valid с аргументами mp, curtok. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 305–306

```
306 Возвращает Input::input_is_valid(mp, curtok)
```

<a id="sym-1752145"></a>

## boost::spirit::iterator_policies::multi_pass_unique::clone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/combine_policies.hpp, строка 310 · function

```
void boost::spirit::iterator_policies::multi_pass_unique::clone(MultiPass & mp)
```

Передаёт управление Ownership::clone с аргументами mp. Сам вызов записан как отдельная инструкция.

AST · строки 310–311

```
311 Вызывает Ownership::clone(mp)
```

<a id="sym-1752146"></a>

## boost::spirit::iterator_policies::multi_pass_unique::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/combine_policies.hpp, строка 314 · function

```
bool boost::spirit::iterator_policies::multi_pass_unique::release(MultiPass & mp)
```

Возвращает результат Ownership::release с аргументами mp. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 314–315

```
315 Возвращает Ownership::release(mp)
```

<a id="sym-1752147"></a>

## boost::spirit::iterator_policies::multi_pass_unique::is_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/combine_policies.hpp, строка 318 · function

```
bool boost::spirit::iterator_policies::multi_pass_unique::is_unique(MultiPass const & mp)
```

Возвращает результат Ownership::is_unique с аргументами mp. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 318–319

```
319 Возвращает Ownership::is_unique(mp)
```

<a id="sym-1752148"></a>

## boost::spirit::iterator_policies::multi_pass_unique::multi_pass_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/combine_policies.hpp, строка 329 · function

```
boost::spirit::iterator_policies::multi_pass_unique::multi_pass_unique()
```

AST · строки 329–329

```
329 Пустое тело функции.
```

<a id="sym-1752149"></a>

## boost::spirit::iterator_policies::multi_pass_unique::multi_pass_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/combine_policies.hpp, строка 330 · function

```
boost::spirit::iterator_policies::multi_pass_unique::multi_pass_unique(T & x)
```

AST · строки 330–330

```
330 Инициализирует — : Input(x)
330 Пустое тело функции.
```

<a id="sym-1752150"></a>

## boost::spirit::iterator_policies::multi_pass_unique::multi_pass_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/combine_policies.hpp, строка 331 · function

```
boost::spirit::iterator_policies::multi_pass_unique::multi_pass_unique(T const & x)
```

AST · строки 331–331

```
331 Инициализирует — : Input(x)
331 Пустое тело функции.
```

<a id="sym-1752151"></a>

## boost::spirit::iterator_policies::multi_pass_unique::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/combine_policies.hpp, строка 334 · function

```
void boost::spirit::iterator_policies::multi_pass_unique::destroy(MultiPass & mp)
```

AST · строки 334–338

```
336 Вызывает Input::destroy(mp)
337 Вызывает Storage::destroy(mp)
```

<a id="sym-1752152"></a>

## boost::spirit::iterator_policies::multi_pass_unique::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/combine_policies.hpp, строка 340 · function

```
void boost::spirit::iterator_policies::multi_pass_unique::swap(multi_pass_unique & x)
```

AST · строки 340–344

```
342 Вызывает this->Input::swap(x)
343 Вызывает this->Storage::swap(x)
```

<a id="sym-1752153"></a>

## boost::spirit::iterator_policies::multi_pass_unique::clear_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/combine_policies.hpp, строка 347 · function

```
void boost::spirit::iterator_policies::multi_pass_unique::clear_queue(MultiPass & mp)
```

AST · строки 347–351

```
349 Вызывает Checking::clear_queue(mp)
350 Вызывает Storage::clear_queue(mp)
```

<a id="sym-1752154"></a>

## boost::spirit::iterator_policies::multi_pass_unique::docheck

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/combine_policies.hpp, строка 355 · function

```
void boost::spirit::iterator_policies::multi_pass_unique::docheck(MultiPass const & mp)
```

Передаёт управление Checking::docheck с аргументами mp. Сам вызов записан как отдельная инструкция.

AST · строки 355–356

```
356 Вызывает Checking::docheck(mp)
```

<a id="sym-1752155"></a>

## boost::spirit::iterator_policies::multi_pass_unique::clone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/combine_policies.hpp, строка 360 · function

```
void boost::spirit::iterator_policies::multi_pass_unique::clone(MultiPass & mp)
```

Передаёт управление Ownership::clone с аргументами mp. Сам вызов записан как отдельная инструкция.

AST · строки 360–361

```
361 Вызывает Ownership::clone(mp)
```

<a id="sym-1752156"></a>

## boost::spirit::iterator_policies::multi_pass_unique::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/combine_policies.hpp, строка 364 · function

```
bool boost::spirit::iterator_policies::multi_pass_unique::release(MultiPass & mp)
```

Возвращает результат Ownership::release с аргументами mp. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 364–365

```
365 Возвращает Ownership::release(mp)
```

<a id="sym-1752157"></a>

## boost::spirit::iterator_policies::multi_pass_unique::is_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/combine_policies.hpp, строка 368 · function

```
bool boost::spirit::iterator_policies::multi_pass_unique::is_unique(MultiPass const & mp)
```

Возвращает результат Ownership::is_unique с аргументами mp. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 368–369

```
369 Возвращает Ownership::is_unique(mp)
```

<a id="sym-1752158"></a>

## boost::spirit::iterator_policies::multi_pass_unique::multi_pass_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/combine_policies.hpp, строка 379 · function

```
boost::spirit::iterator_policies::multi_pass_unique::multi_pass_unique()
```

AST · строки 379–379

```
379 Пустое тело функции.
```

<a id="sym-1752159"></a>

## boost::spirit::iterator_policies::multi_pass_unique::multi_pass_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/combine_policies.hpp, строка 380 · function

```
boost::spirit::iterator_policies::multi_pass_unique::multi_pass_unique(T const &)
```

AST · строки 380–380

```
380 Пустое тело функции.
```

<a id="sym-1752160"></a>

## boost::spirit::iterator_policies::multi_pass_unique::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/combine_policies.hpp, строка 383 · function

```
void boost::spirit::iterator_policies::multi_pass_unique::destroy(MultiPass & mp)
```

AST · строки 383–387

```
385 Вызывает Input::destroy(mp)
386 Вызывает Storage::destroy(mp)
```

<a id="sym-1752161"></a>

## boost::spirit::iterator_policies::multi_pass_unique::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/combine_policies.hpp, строка 389 · function

```
void boost::spirit::iterator_policies::multi_pass_unique::swap(multi_pass_unique & x)
```

Передаёт управление this->Storage::swap с аргументами x. Сам вызов записан как отдельная инструкция.

AST · строки 389–392

```
391 Вызывает this->Storage::swap(x)
```

<a id="sym-1752162"></a>

## boost::spirit::iterator_policies::multi_pass_unique::clear_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/combine_policies.hpp, строка 395 · function

```
void boost::spirit::iterator_policies::multi_pass_unique::clear_queue(MultiPass & mp)
```

AST · строки 395–399

```
397 Вызывает Checking::clear_queue(mp)
398 Вызывает Storage::clear_queue(mp)
```

<a id="sym-1752163"></a>

## boost::spirit::iterator_policies::multi_pass_unique::advance_input

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/combine_policies.hpp, строка 403 · function

```
void boost::spirit::iterator_policies::multi_pass_unique::advance_input(MultiPass & mp)
```

Передаёт управление Input::advance_input с аргументами mp. Сам вызов записан как отдельная инструкция.

AST · строки 403–404

```
404 Вызывает Input::advance_input(mp)
```

<a id="sym-1752164"></a>

## boost::spirit::iterator_policies::multi_pass_unique::get_input

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/combine_policies.hpp, строка 407 · function

```
MultiPass::reference boost::spirit::iterator_policies::multi_pass_unique::get_input(MultiPass & mp)
```

Возвращает результат Input::get_input с аргументами mp. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 407–408

```
408 Возвращает Input::get_input(mp)
```

<a id="sym-1752165"></a>

## boost::spirit::iterator_policies::multi_pass_unique::input_at_eof

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/combine_policies.hpp, строка 411 · function

```
bool boost::spirit::iterator_policies::multi_pass_unique::input_at_eof(MultiPass const & mp)
```

Возвращает результат Input::input_at_eof с аргументами mp. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 411–412

```
412 Возвращает Input::input_at_eof(mp)
```

<a id="sym-1752166"></a>

## boost::spirit::iterator_policies::multi_pass_unique::input_is_valid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/combine_policies.hpp, строка 415 · function

```
bool boost::spirit::iterator_policies::multi_pass_unique::input_is_valid(MultiPass & mp,TokenType & curtok)
```

Возвращает результат Input::input_is_valid с аргументами mp, curtok. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 415–416

```
416 Возвращает Input::input_is_valid(mp, curtok)
```

<a id="sym-1752167"></a>

## boost::spirit::iterator_policies::multi_pass_unique::docheck

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/combine_policies.hpp, строка 420 · function

```
void boost::spirit::iterator_policies::multi_pass_unique::docheck(MultiPass const & mp)
```

Передаёт управление Checking::docheck с аргументами mp. Сам вызов записан как отдельная инструкция.

AST · строки 420–421

```
421 Вызывает Checking::docheck(mp)
```

<a id="sym-1752168"></a>

## boost::spirit::iterator_policies::multi_pass_unique::clone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/combine_policies.hpp, строка 425 · function

```
void boost::spirit::iterator_policies::multi_pass_unique::clone(MultiPass & mp)
```

Передаёт управление Ownership::clone с аргументами mp. Сам вызов записан как отдельная инструкция.

AST · строки 425–426

```
426 Вызывает Ownership::clone(mp)
```

<a id="sym-1752169"></a>

## boost::spirit::iterator_policies::multi_pass_unique::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/combine_policies.hpp, строка 429 · function

```
bool boost::spirit::iterator_policies::multi_pass_unique::release(MultiPass & mp)
```

Возвращает результат Ownership::release с аргументами mp. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 429–430

```
430 Возвращает Ownership::release(mp)
```

<a id="sym-1752170"></a>

## boost::spirit::iterator_policies::multi_pass_unique::is_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/combine_policies.hpp, строка 433 · function

```
bool boost::spirit::iterator_policies::multi_pass_unique::is_unique(MultiPass const & mp)
```

Возвращает результат Ownership::is_unique с аргументами mp. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 433–434

```
434 Возвращает Ownership::is_unique(mp)
```

<a id="sym-1752171"></a>

## boost::spirit::iterator_policies::multi_pass_shared::multi_pass_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/combine_policies.hpp, строка 445 · function

```
boost::spirit::iterator_policies::multi_pass_shared::multi_pass_shared(T & input)
```

AST · строки 445–445

```
445 Инициализирует — : Input(input)
445 Пустое тело функции.
```

<a id="sym-1752172"></a>

## boost::spirit::iterator_policies::multi_pass_shared::multi_pass_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/combine_policies.hpp, строка 446 · function

```
boost::spirit::iterator_policies::multi_pass_shared::multi_pass_shared(T const & input)
```

AST · строки 446–446

```
446 Инициализирует — : Input(input)
446 Пустое тело функции.
```

<a id="sym-1752173"></a>

## boost::spirit::iterator_policies::default_policy::unique::unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/combine_policies.hpp, строка 480 · function

```
boost::spirit::iterator_policies::default_policy::unique::unique()
```

AST · строки 480–480

```
480 Пустое тело функции.
```

<a id="sym-1752174"></a>

## boost::spirit::iterator_policies::default_policy::unique::unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/combine_policies.hpp, строка 481 · function

```
boost::spirit::iterator_policies::default_policy::unique::unique(T & input)
```

AST · строки 481–481

```
481 Инициализирует — : unique_base_type(input)
481 Пустое тело функции.
```

<a id="sym-1752175"></a>

## boost::spirit::iterator_policies::default_policy::unique::unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/combine_policies.hpp, строка 482 · function

```
boost::spirit::iterator_policies::default_policy::unique::unique(T const & input)
```

AST · строки 482–482

```
482 Инициализирует — : unique_base_type(input)
482 Пустое тело функции.
```

<a id="sym-1752176"></a>

## boost::spirit::iterator_policies::default_policy::shared::shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/combine_policies.hpp, строка 504 · function

```
boost::spirit::iterator_policies::default_policy::shared::shared(T & input)
```

AST · строки 504–505

```
505 Инициализирует — : shared_base_type(input), inhibit_clear_queue_(false)
505 Пустое тело функции.
```

<a id="sym-1752177"></a>

## boost::spirit::iterator_policies::default_policy::shared::shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/combine_policies.hpp, строка 506 · function

```
boost::spirit::iterator_policies::default_policy::shared::shared(T const & input)
```

AST · строки 506–507

```
507 Инициализирует — : shared_base_type(input), inhibit_clear_queue_(false)
507 Пустое тело функции.
```

<a id="sym-1752178"></a>

## boost::spirit::iterator_policies::first_owner::unique::unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/first_owner_policy.hpp, строка 32 · function

```
boost::spirit::iterator_policies::first_owner::unique::unique()
```

AST · строки 32–32

```
32 Инициализирует — : first(true)
32 Пустое тело функции.
```

<a id="sym-1752179"></a>

## boost::spirit::iterator_policies::first_owner::unique::unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/first_owner_policy.hpp, строка 33 · function

```
boost::spirit::iterator_policies::first_owner::unique::unique(unique const &)
```

AST · строки 33–33

```
33 Инициализирует — : first(false)
33 Пустое тело функции.
```

<a id="sym-1752180"></a>

## boost::spirit::iterator_policies::first_owner::unique::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/first_owner_policy.hpp, строка 37 · function

```
bool boost::spirit::iterator_policies::first_owner::unique::release(MultiPass & mp)
```

AST · строки 37–40

```
39 Возвращает mp.first
```

<a id="sym-1752181"></a>

## boost::spirit::iterator_policies::first_owner::unique::is_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/first_owner_policy.hpp, строка 47 · function

```
bool boost::spirit::iterator_policies::first_owner::unique::is_unique(MultiPass const &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 47–50

```
49 Возвращает false
```

<a id="sym-1752182"></a>

## boost::spirit::detail::fsq_iterator::fsq_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/fixed_size_queue.hpp, строка 48 · function

```
boost::spirit::detail::fsq_iterator::fsq_iterator()
```

AST · строки 48–48

```
48 Пустое тело функции.
```

<a id="sym-1752183"></a>

## boost::spirit::detail::fsq_iterator::fsq_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/fixed_size_queue.hpp, строка 49 · function

```
boost::spirit::detail::fsq_iterator::fsq_iterator(position_type const & p_)
```

AST · строки 49–49

```
49 Инициализирует — : p(p_)
49 Пустое тело функции.
```

<a id="sym-1752184"></a>

## boost::spirit::detail::fsq_iterator::get_position

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/fixed_size_queue.hpp, строка 51 · function

```
position_type & boost::spirit::detail::fsq_iterator::get_position()
```

Границы Ctags · строки 51–51

```
51 Возвращает p
```

<a id="sym-1752185"></a>

## boost::spirit::detail::fsq_iterator::get_position

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/fixed_size_queue.hpp, строка 52 · function

```
position_type const & boost::spirit::detail::fsq_iterator::get_position() const
```

Границы Ctags · строки 52–52

```
52 Возвращает p
```

<a id="sym-1752186"></a>

## boost::spirit::detail::fsq_iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/fixed_size_queue.hpp, строка 57 · function

```
base_type::reference boost::spirit::detail::fsq_iterator::dereference() const
```

Возвращает результат индексирования p.self->m_queue значением p.pos. Проверка допустимости индекса внутри оператора [] зависит от типа p.self->m_queue.

AST · строки 57–60

```
59 Возвращает p.self->m_queue[p.pos]
```

<a id="sym-1752187"></a>

## boost::spirit::detail::fsq_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/fixed_size_queue.hpp, строка 62 · function

```
void boost::spirit::detail::fsq_iterator::increment()
```

AST · строки 62–67

```
64 Операция — ++p.pos
65 Если (p.pos == Queue::MAX_SIZE+1)
66   Записывает в p.pos значение 0
```

<a id="sym-1752188"></a>

## boost::spirit::detail::fsq_iterator::decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/fixed_size_queue.hpp, строка 69 · function

```
void boost::spirit::detail::fsq_iterator::decrement()
```

AST · строки 69–75

```
71 Если (p.pos == 0)
72   Записывает в p.pos значение Queue::MAX_SIZE
73 Иначе
74   Операция — --p.pos
```

<a id="sym-1752189"></a>

## boost::spirit::detail::fsq_iterator::is_eof

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/fixed_size_queue.hpp, строка 77 · function

```
bool boost::spirit::detail::fsq_iterator::is_eof() const
```

AST · строки 77–80

```
79 Возвращает p.self == 0 || p.pos == p.self->size()
```

<a id="sym-1752190"></a>

## boost::spirit::detail::fsq_iterator::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/fixed_size_queue.hpp, строка 83 · function

```
bool boost::spirit::detail::fsq_iterator::equal(fsq_iterator<Q,T_,P> const & x) const
```

AST · строки 83–92

```
85 Если (is_eof())
86   Возвращает x.is_eof()
87 Если (x.is_eof())
88   Возвращает false
90 Объявляет — position_type const &rhs_pos = x.get_position();
91 Возвращает (p.self == rhs_pos.self) && (p.pos == rhs_pos.pos)
```

<a id="sym-1752191"></a>

## boost::spirit::detail::fsq_iterator::distance_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/fixed_size_queue.hpp, строка 95 · function

```
base_type::difference_type boost::spirit::detail::fsq_iterator::distance_to(fsq_iterator<Q,T_,P> const & x) const
```

AST · строки 95–117

```
98 Операция — typedef typename base_type::difference_type difference_type;
100 Объявляет — position_type const &p2 = x.get_position();
101 Объявляет — std::size_t pos1 = p.pos;
102 Объявляет — std::size_t pos2 = p2.pos;
106 Вызывает BOOST_ASSERT(p.self == p2.self)
108 Если (pos1 < p.self->m_head)
109   Обновляет pos1 операцией += с Queue::MAX_SIZE
110 Если (pos2 < p2.self->m_head)
111   Обновляет pos2 операцией += с Queue::MAX_SIZE
113 Если (pos2 > pos1)
114   Возвращает difference_type(pos2 - pos1)
115 Иначе
116   Возвращает -difference_type(pos1 - pos2)
```

<a id="sym-1752192"></a>

## boost::spirit::detail::fsq_iterator::advance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/fixed_size_queue.hpp, строка 119 · function

```
void boost::spirit::detail::fsq_iterator::advance(typename base_type::difference_type n)
```

AST · строки 119–141

```
127 Если (n < 0)
129   Записывает в n значение -n
130   Если (p.pos < (std::size_t)n)
131     Записывает в p.pos значение Queue::MAX_SIZE+1 - (n - p.pos)
132   Иначе
133     Обновляет p.pos операцией -= с n
135 Иначе
137   Обновляет p.pos операцией += с n
138   Если (p.pos >= Queue::MAX_SIZE+1)
139     Обновляет p.pos операцией -= с Queue::MAX_SIZE+1
```

<a id="sym-1752193"></a>

## boost::spirit::detail::fixed_size_queue::position::position

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/fixed_size_queue.hpp, строка 157 · function

```
boost::spirit::detail::fixed_size_queue::position::position()
```

AST · строки 157–157

```
157 Инициализирует — : self(0), pos(0)
157 Пустое тело функции.
```

<a id="sym-1752194"></a>

## boost::spirit::detail::fixed_size_queue::position::position

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/fixed_size_queue.hpp, строка 162 · function

```
boost::spirit::detail::fixed_size_queue::position::position(const fixed_size_queue * s,std::size_t p)
```

AST · строки 162–164

```
163 Инициализирует — : self(const_cast<fixed_size_queue*>(s)), pos(p)
164 Пустое тело функции.
```

<a id="sym-1752195"></a>

## boost::spirit::detail::fixed_size_queue::position::is_initialized

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/fixed_size_queue.hpp, строка 166 · function

```
bool boost::spirit::detail::fixed_size_queue::position::is_initialized() const
```

Результат определяет оператор != для левого операнда self и правого операнда 0.

AST · строки 166–166

```
166 Возвращает self != 0
```

<a id="sym-1752196"></a>

## boost::spirit::detail::fixed_size_queue::position::set_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/fixed_size_queue.hpp, строка 167 · function

```
void boost::spirit::detail::fixed_size_queue::position::set_queue(fixed_size_queue * q)
```

Выполняет присваивание self из q. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 167–167

```
167 Записывает в self значение q
```

<a id="sym-1752197"></a>

## boost::spirit::detail::fixed_size_queue::fixed_size_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/fixed_size_queue.hpp, строка 181 · prototype

```
boost::spirit::detail::fixed_size_queue::fixed_size_queue()
```

[Разбор связанной реализации](symbols-1753.md#sym-1752215)

<a id="sym-1752198"></a>

## boost::spirit::detail::fixed_size_queue::fixed_size_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/fixed_size_queue.hpp, строка 182 · prototype

```
boost::spirit::detail::fixed_size_queue::fixed_size_queue(const fixed_size_queue & x)
```

[Разбор связанной реализации](symbols-1753.md#sym-1752216)

<a id="sym-1752199"></a>

## boost::spirit::detail::fixed_size_queue::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/fixed_size_queue.hpp, строка 183 · prototype

```
fixed_size_queue & boost::spirit::detail::fixed_size_queue::operator =(const fixed_size_queue & x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1752200"></a>

## boost::spirit::detail::fixed_size_queue::~fixed_size_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/fixed_size_queue.hpp, строка 184 · prototype

```
boost::spirit::detail::fixed_size_queue::~fixed_size_queue()
```

[Разбор связанной реализации](symbols-1753.md#sym-1752218)

<a id="sym-1752201"></a>

## boost::spirit::detail::fixed_size_queue::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/fixed_size_queue.hpp, строка 186 · prototype

```
void boost::spirit::detail::fixed_size_queue::push_back(const T & e)
```

[Разбор связанной реализации](symbols-1753.md#sym-1752219)

<a id="sym-1752202"></a>

## boost::spirit::detail::fixed_size_queue::push_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/fixed_size_queue.hpp, строка 187 · prototype

```
void boost::spirit::detail::fixed_size_queue::push_front(const T & e)
```

[Разбор связанной реализации](symbols-1753.md#sym-1752220)

<a id="sym-1752203"></a>

## boost::spirit::detail::fixed_size_queue::serve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/fixed_size_queue.hpp, строка 188 · prototype

```
void boost::spirit::detail::fixed_size_queue::serve(T & e)
```

[Разбор связанной реализации](symbols-1753.md#sym-1752221)

<a id="sym-1752204"></a>

## boost::spirit::detail::fixed_size_queue::pop_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/fixed_size_queue.hpp, строка 189 · prototype

```
void boost::spirit::detail::fixed_size_queue::pop_front()
```

[Разбор связанной реализации](symbols-1753.md#sym-1752222)

<a id="sym-1752205"></a>

## boost::spirit::detail::fixed_size_queue::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/fixed_size_queue.hpp, строка 191 · function

```
bool boost::spirit::detail::fixed_size_queue::empty() const
```

Результат определяет оператор == для левого операнда m_size и правого операнда 0.

AST · строки 191–194

```
193 Возвращает m_size == 0
```

<a id="sym-1752206"></a>

## boost::spirit::detail::fixed_size_queue::full

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/fixed_size_queue.hpp, строка 196 · function

```
bool boost::spirit::detail::fixed_size_queue::full() const
```

Результат определяет оператор == для левого операнда m_size и правого операнда N.

AST · строки 196–199

```
198 Возвращает m_size == N
```

<a id="sym-1752207"></a>

## boost::spirit::detail::fixed_size_queue::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/fixed_size_queue.hpp, строка 201 · function

```
iterator boost::spirit::detail::fixed_size_queue::begin()
```

AST · строки 201–204

```
203 Возвращает iterator(position(this, m_head))
```

<a id="sym-1752208"></a>

## boost::spirit::detail::fixed_size_queue::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/fixed_size_queue.hpp, строка 206 · function

```
const_iterator boost::spirit::detail::fixed_size_queue::begin() const
```

AST · строки 206–209

```
208 Возвращает const_iterator(position(this, m_head))
```

<a id="sym-1752209"></a>

## boost::spirit::detail::fixed_size_queue::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/fixed_size_queue.hpp, строка 211 · function

```
iterator boost::spirit::detail::fixed_size_queue::end()
```

AST · строки 211–214

```
213 Возвращает iterator(position(0, m_tail))
```

<a id="sym-1752210"></a>

## boost::spirit::detail::fixed_size_queue::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/fixed_size_queue.hpp, строка 216 · function

```
const_iterator boost::spirit::detail::fixed_size_queue::end() const
```

AST · строки 216–219

```
218 Возвращает const_iterator(position(0, m_tail))
```

<a id="sym-1752211"></a>

## boost::spirit::detail::fixed_size_queue::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/fixed_size_queue.hpp, строка 221 · function

```
std::size_t boost::spirit::detail::fixed_size_queue::size() const
```

AST · строки 221–224

```
223 Возвращает m_size
```

<a id="sym-1752212"></a>

## boost::spirit::detail::fixed_size_queue::front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/fixed_size_queue.hpp, строка 226 · function

```
T & boost::spirit::detail::fixed_size_queue::front()
```

Возвращает результат индексирования m_queue значением m_head. Проверка допустимости индекса внутри оператора [] зависит от типа m_queue.

Границы Ctags · строки 226–229

```
228 Возвращает m_queue[m_head]
```

<a id="sym-1752213"></a>

## boost::spirit::detail::fixed_size_queue::front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/fixed_size_queue.hpp, строка 231 · function

```
const T & boost::spirit::detail::fixed_size_queue::front() const
```

Возвращает результат индексирования m_queue значением m_head. Проверка допустимости индекса внутри оператора [] зависит от типа m_queue.

Границы Ctags · строки 231–234

```
233 Возвращает m_queue[m_head]
```

<a id="sym-1752214"></a>

## boost::spirit::detail::fixed_size_queue::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/fixed_size_queue.hpp, строка 239 · prototype

```
boost::spirit::detail::fixed_size_queue::BOOST_STATIC_CONSTANT(std::size_t,MAX_SIZE=N)
```

[Одноимённые определения макроса](macros.md#macro-144)

Комментарий исходника

```
Redefine the template parameters to avoid using partial template
specialization on the iterator policy to extract N.
```

<a id="sym-1752215"></a>

## boost::spirit::detail::fixed_size_queue::fixed_size_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/fixed_size_queue.hpp, строка 249 · function

```
boost::spirit::detail::fixed_size_queue::fixed_size_queue()
```

AST · строки 249–258

```
250 Инициализирует — : m_head(0) , m_tail(0) , m_size(0)
254 Вызывает BOOST_ASSERT(m_size <= N+1)
255 Операция — BOOST_SPIRIT_ASSERT_FSQ_SIZE
256 Вызывает BOOST_ASSERT(m_head <= N+1)
257 Вызывает BOOST_ASSERT(m_tail <= N+1)
```

<a id="sym-1752216"></a>

## boost::spirit::detail::fixed_size_queue::fixed_size_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/fixed_size_queue.hpp, строка 262 · function

```
boost::spirit::detail::fixed_size_queue::fixed_size_queue(const fixed_size_queue & x)
```

AST · строки 262–272

```
263 Инициализирует — : m_head(x.m_head) , m_tail(x.m_tail) , m_size(x.m_size)
267 Вызывает copy(x.begin(), x.end(), begin())
268 Вызывает BOOST_ASSERT(m_size <= N+1)
269 Операция — BOOST_SPIRIT_ASSERT_FSQ_SIZE
270 Вызывает BOOST_ASSERT(m_head <= N+1)
271 Вызывает BOOST_ASSERT(m_tail <= N+1)
```

<a id="sym-1752217"></a>

## boost::spirit::detail::fixed_size_queue::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/fixed_size_queue.hpp, строка 276 · function

```
fixed_size_queue<T,N> & boost::spirit::detail::fixed_size_queue::operator =(const fixed_size_queue & x)
```

AST · строки 276–291

```
278 Если (this != &x)
280   Записывает в m_head значение x.m_head
281   Записывает в m_tail значение x.m_tail
282   Записывает в m_size значение x.m_size
283   Вызывает copy(x.begin(), x.end(), begin())
285 Вызывает BOOST_ASSERT(m_size <= N+1)
286 Операция — BOOST_SPIRIT_ASSERT_FSQ_SIZE
287 Вызывает BOOST_ASSERT(m_head <= N+1)
288 Вызывает BOOST_ASSERT(m_tail <= N+1)
290 Возвращает *this
```

<a id="sym-1752218"></a>

## boost::spirit::detail::fixed_size_queue::~fixed_size_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/fixed_size_queue.hpp, строка 295 · function

```
boost::spirit::detail::fixed_size_queue::~fixed_size_queue()
```

AST · строки 295–301

```
297 Вызывает BOOST_ASSERT(m_size <= N+1)
298 Операция — BOOST_SPIRIT_ASSERT_FSQ_SIZE
299 Вызывает BOOST_ASSERT(m_head <= N+1)
300 Вызывает BOOST_ASSERT(m_tail <= N+1)
```

<a id="sym-1752219"></a>

## boost::spirit::detail::fixed_size_queue::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/fixed_size_queue.hpp, строка 305 · function

```
void boost::spirit::detail::fixed_size_queue::push_back(const T & e)
```

AST · строки 305–325

```
307 Вызывает BOOST_ASSERT(m_size <= N+1)
308 Операция — BOOST_SPIRIT_ASSERT_FSQ_SIZE
309 Вызывает BOOST_ASSERT(m_head <= N+1)
310 Вызывает BOOST_ASSERT(m_tail <= N+1)
312 Вызывает BOOST_ASSERT(!full())
314 Записывает в m_queue[m_tail] значение e
315 Операция — ++m_size
316 Операция — ++m_tail
317 Если (m_tail == N+1)
318   Записывает в m_tail значение 0
321 Вызывает BOOST_ASSERT(m_size <= N+1)
322 Операция — BOOST_SPIRIT_ASSERT_FSQ_SIZE
323 Вызывает BOOST_ASSERT(m_head <= N+1)
324 Вызывает BOOST_ASSERT(m_tail <= N+1)
```

<a id="sym-1752220"></a>

## boost::spirit::detail::fixed_size_queue::push_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/fixed_size_queue.hpp, строка 329 · function

```
void boost::spirit::detail::fixed_size_queue::push_front(const T & e)
```

AST · строки 329–350

```
331 Вызывает BOOST_ASSERT(m_size <= N+1)
332 Операция — BOOST_SPIRIT_ASSERT_FSQ_SIZE
333 Вызывает BOOST_ASSERT(m_head <= N+1)
334 Вызывает BOOST_ASSERT(m_tail <= N+1)
336 Вызывает BOOST_ASSERT(!full())
338 Если (m_head == 0)
339   Записывает в m_head значение N
340 Иначе
341   Операция — --m_head
343 Записывает в m_queue[m_head] значение e
344 Операция — ++m_size
346 Вызывает BOOST_ASSERT(m_size <= N+1)
347 Операция — BOOST_SPIRIT_ASSERT_FSQ_SIZE
348 Вызывает BOOST_ASSERT(m_head <= N+1)
349 Вызывает BOOST_ASSERT(m_tail <= N+1)
```

<a id="sym-1752221"></a>

## boost::spirit::detail::fixed_size_queue::serve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/fixed_size_queue.hpp, строка 355 · function

```
void boost::spirit::detail::fixed_size_queue::serve(T & e)
```

AST · строки 355–364

```
357 Вызывает BOOST_ASSERT(m_size <= N+1)
358 Операция — BOOST_SPIRIT_ASSERT_FSQ_SIZE
359 Вызывает BOOST_ASSERT(m_head <= N+1)
360 Вызывает BOOST_ASSERT(m_tail <= N+1)
362 Записывает в e значение m_queue[m_head]
363 Вызывает pop_front()
```

<a id="sym-1752222"></a>

## boost::spirit::detail::fixed_size_queue::pop_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/fixed_size_queue.hpp, строка 370 · function

```
void boost::spirit::detail::fixed_size_queue::pop_front()
```

AST · строки 370–386

```
372 Вызывает BOOST_ASSERT(m_size <= N+1)
373 Операция — BOOST_SPIRIT_ASSERT_FSQ_SIZE
374 Вызывает BOOST_ASSERT(m_head <= N+1)
375 Вызывает BOOST_ASSERT(m_tail <= N+1)
377 Операция — ++m_head
378 Если (m_head == N+1)
379   Записывает в m_head значение 0
380 Операция — --m_size
382 Вызывает BOOST_ASSERT(m_size <= N+1)
383 Операция — BOOST_SPIRIT_ASSERT_FSQ_SIZE
384 Вызывает BOOST_ASSERT(m_head <= N+1)
385 Вызывает BOOST_ASSERT(m_tail <= N+1)
```

<a id="sym-1752223"></a>

## boost::spirit::iterator_policies::fixed_size_queue::unique::unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/fixed_size_queue_policy.hpp, строка 42 · function

```
boost::spirit::iterator_policies::fixed_size_queue::unique::unique()
```

AST · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-1752224"></a>

## boost::spirit::iterator_policies::fixed_size_queue::unique::unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/fixed_size_queue_policy.hpp, строка 44 · function

```
boost::spirit::iterator_policies::fixed_size_queue::unique::unique(unique const & x)
```

AST · строки 44–45

```
45 Инициализирует — : queued_position(x.queued_position)
45 Пустое тело функции.
```

<a id="sym-1752225"></a>

## boost::spirit::iterator_policies::fixed_size_queue::unique::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/fixed_size_queue_policy.hpp, строка 47 · function

```
void boost::spirit::iterator_policies::fixed_size_queue::unique::swap(unique & x)
```

Передаёт управление boost::core::invoke_swap с аргументами queued_position, x.queued_position. Сам вызов записан как отдельная инструкция.

AST · строки 47–50

```
49 Вызывает boost::core::invoke_swap(queued_position, x.queued_position)
```

<a id="sym-1752226"></a>

## boost::spirit::iterator_policies::fixed_size_queue::unique::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/fixed_size_queue_policy.hpp, строка 57 · function

```
MultiPass::reference boost::spirit::iterator_policies::fixed_size_queue::unique::dereference(MultiPass const & mp)
```

AST · строки 57–66

```
59 Если (!mp.queued_position.get_position().is_initialized())
60   Вызывает mp.queued_position.get_position().set_queue(&mp.shared()->queued_elements)
62 Если (mp.queued_position == mp.shared()->queued_elements.end())
63   Возвращает MultiPass::get_input(mp)
65 Возвращает *mp.queued_position
```

<a id="sym-1752227"></a>

## boost::spirit::iterator_policies::fixed_size_queue::unique::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/fixed_size_queue_policy.hpp, строка 72 · function

```
void boost::spirit::iterator_policies::fixed_size_queue::unique::increment(MultiPass & mp)
```

AST · строки 72–88

```
74 Если (!mp.queued_position.get_position().is_initialized())
75   Вызывает mp.queued_position.get_position().set_queue(&mp.shared()->queued_elements)
77 Если (mp.queued_position == mp.shared()->queued_elements.end())
80   Если (mp.shared()->queued_elements.size() >= N)
81     Вызывает mp.shared()->queued_elements.pop_front()
83   Вызывает mp.shared()->queued_elements.push_back( MultiPass::get_input(mp))
85   Вызывает MultiPass::advance_input(mp)
87 Операция — ++mp.queued_position
```

<a id="sym-1752228"></a>

## boost::spirit::iterator_policies::fixed_size_queue::unique::is_eof

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/fixed_size_queue_policy.hpp, строка 94 · function

```
bool boost::spirit::iterator_policies::fixed_size_queue::unique::is_eof(MultiPass const & mp)
```

AST · строки 94–98

```
96 Возвращает mp.queued_position == mp.shared()->queued_elements.end() && MultiPass::input_at_eof(mp)
```

<a id="sym-1752229"></a>

## boost::spirit::iterator_policies::fixed_size_queue::unique::equal_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/fixed_size_queue_policy.hpp, строка 102 · function

```
bool boost::spirit::iterator_policies::fixed_size_queue::unique::equal_to(MultiPass const & mp,MultiPass const & x)
```

Результат определяет оператор == для левого операнда mp.queued_position и правого операнда x.queued_position.

AST · строки 102–105

```
104 Возвращает mp.queued_position == x.queued_position
```

<a id="sym-1752230"></a>

## boost::spirit::iterator_policies::fixed_size_queue::unique::less_than

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/fixed_size_queue_policy.hpp, строка 109 · function

```
bool boost::spirit::iterator_policies::fixed_size_queue::unique::less_than(MultiPass const & mp,MultiPass const & x)
```

Результат определяет оператор < для левого операнда mp.queued_position и правого операнда x.queued_position.

AST · строки 109–112

```
111 Возвращает mp.queued_position < x.queued_position
```

<a id="sym-1752231"></a>

## boost::spirit::iterator_policies::is_valid_test_::token_is_valid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/functor_input_policy.hpp, строка 19 · function

```
bool boost::spirit::iterator_policies::is_valid_test_::token_is_valid(Token const &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 19–22

```
21 Возвращает true
```

<a id="sym-1752232"></a>

## boost::spirit::iterator_policies::functor_input::unique::unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/functor_input_policy.hpp, строка 45 · function

```
boost::spirit::iterator_policies::functor_input::unique::unique()
```

AST · строки 45–45

```
45 Пустое тело функции.
```

<a id="sym-1752233"></a>

## boost::spirit::iterator_policies::functor_input::unique::unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/functor_input_policy.hpp, строка 46 · function

```
boost::spirit::iterator_policies::functor_input::unique::unique(Functor const & x)
```

AST · строки 46–46

```
46 Инициализирует — : ftor(x)
46 Пустое тело функции.
```

<a id="sym-1752234"></a>

## boost::spirit::iterator_policies::functor_input::unique::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/functor_input_policy.hpp, строка 48 · function

```
void boost::spirit::iterator_policies::functor_input::unique::swap(unique & x)
```

Передаёт управление boost::core::invoke_swap с аргументами ftor, x.ftor. Сам вызов записан как отдельная инструкция.

AST · строки 48–51

```
50 Вызывает boost::core::invoke_swap(ftor, x.ftor)
```

<a id="sym-1752235"></a>

## boost::spirit::iterator_policies::functor_input::unique::get_input

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/functor_input_policy.hpp, строка 63 · function

```
MultiPass::reference boost::spirit::iterator_policies::functor_input::unique::get_input(MultiPass & mp)
```

AST · строки 63–69

```
65 Объявляет — value_type& curtok = mp.shared()->curtok;
66 Если (!input_is_valid(mp, curtok))
67   Записывает в curtok значение mp.ftor()
68 Возвращает curtok
```

<a id="sym-1752236"></a>

## boost::spirit::iterator_policies::functor_input::unique::advance_input

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/functor_input_policy.hpp, строка 72 · function

```
void boost::spirit::iterator_policies::functor_input::unique::advance_input(MultiPass & mp)
```

AST · строки 72–78

```
76 Вызывает BOOST_ASSERT(0 != mp.shared())
77 Записывает в mp.shared()->curtok значение mp.ftor()
```

<a id="sym-1752237"></a>

## boost::spirit::iterator_policies::functor_input::unique::input_at_eof

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/functor_input_policy.hpp, строка 82 · function

```
bool boost::spirit::iterator_policies::functor_input::unique::input_at_eof(MultiPass const & mp)
```

AST · строки 82–85

```
84 Возвращает mp.shared()->curtok == mp.ftor.eof
```

<a id="sym-1752238"></a>

## boost::spirit::iterator_policies::functor_input::unique::input_is_valid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/functor_input_policy.hpp, строка 88 · function

```
bool boost::spirit::iterator_policies::functor_input::unique::input_is_valid(MultiPass const &,value_type const & t)
```

AST · строки 88–92

```
90 Объявляет — using namespace is_valid_test_;
91 Возвращает token_is_valid(t)
```

<a id="sym-1752239"></a>

## boost::spirit::iterator_policies::functor_input::unique::get_functor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/functor_input_policy.hpp, строка 94 · function

```
Functor & boost::spirit::iterator_policies::functor_input::unique::get_functor() const
```

Границы Ctags · строки 94–97

```
96 Возвращает ftor
```

<a id="sym-1752240"></a>

## boost::spirit::iterator_policies::functor_input::shared::shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/functor_input_policy.hpp, строка 107 · function

```
boost::spirit::iterator_policies::functor_input::shared::shared(Functor const &)
```

AST · строки 107–107

```
107 Инициализирует — : curtok(0)
107 Пустое тело функции.
```

<a id="sym-1752241"></a>

## boost::spirit::iterator_policies::input_iterator_is_valid_test_::token_is_valid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/input_iterator_policy.hpp, строка 21 · function

```
bool boost::spirit::iterator_policies::input_iterator_is_valid_test_::token_is_valid(Token const & c)
```

Выбирает возвращаемое выражение по условию c. При истинном условии вычисляется true, при ложном — false.

AST · строки 21–24

```
23 Возвращает c ? true : false
```

<a id="sym-1752242"></a>

## boost::spirit::iterator_policies::input_iterator::unique::unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/input_iterator_policy.hpp, строка 60 · function

```
boost::spirit::iterator_policies::input_iterator::unique::unique()
```

AST · строки 60–60

```
60 Пустое тело функции.
```

<a id="sym-1752243"></a>

## boost::spirit::iterator_policies::input_iterator::unique::unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/input_iterator_policy.hpp, строка 61 · function

```
boost::spirit::iterator_policies::input_iterator::unique::unique(T)
```

AST · строки 61–61

```
61 Пустое тело функции.
```

<a id="sym-1752244"></a>

## boost::spirit::iterator_policies::input_iterator::unique::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/input_iterator_policy.hpp, строка 63 · function

```
void boost::spirit::iterator_policies::input_iterator::unique::swap(unique &)
```

AST · строки 63–63

```
63 Пустое тело функции.
```

<a id="sym-1752245"></a>

## boost::spirit::iterator_policies::input_iterator::unique::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/input_iterator_policy.hpp, строка 67 · function

```
void boost::spirit::iterator_policies::input_iterator::unique::destroy(MultiPass &)
```

AST · строки 67–67

```
67 Пустое тело функции.
```

<a id="sym-1752246"></a>

## boost::spirit::iterator_policies::input_iterator::unique::get_input

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/input_iterator_policy.hpp, строка 70 · function

```
MultiPass::reference boost::spirit::iterator_policies::input_iterator::unique::get_input(MultiPass & mp)
```

AST · строки 70–73

```
72 Возвращает *mp.shared()->input_
```

<a id="sym-1752247"></a>

## boost::spirit::iterator_policies::input_iterator::unique::advance_input

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/input_iterator_policy.hpp, строка 76 · function

```
void boost::spirit::iterator_policies::input_iterator::unique::advance_input(MultiPass & mp)
```

AST · строки 76–79

```
78 Операция — ++mp.shared()->input_
```

<a id="sym-1752248"></a>

## boost::spirit::iterator_policies::input_iterator::unique::input_at_eof

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/input_iterator_policy.hpp, строка 83 · function

```
bool boost::spirit::iterator_policies::input_iterator::unique::input_at_eof(MultiPass const & mp)
```

AST · строки 83–87

```
85 Объявляет — static T const end_iter;
86 Возвращает mp.shared()->input_ == end_iter
```

<a id="sym-1752249"></a>

## boost::spirit::iterator_policies::input_iterator::unique::input_is_valid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/input_iterator_policy.hpp, строка 90 · function

```
bool boost::spirit::iterator_policies::input_iterator::unique::input_is_valid(MultiPass const &,value_type const & t)
```

AST · строки 90–94

```
92 Объявляет — using namespace input_iterator_is_valid_test_;
93 Возвращает token_is_valid(t)
```

<a id="sym-1752250"></a>

## boost::spirit::iterator_policies::input_iterator::shared::shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/input_iterator_policy.hpp, строка 103 · function

```
boost::spirit::iterator_policies::input_iterator::shared::shared(T const & input)
```

AST · строки 103–103

```
103 Инициализирует — : input_(input)
103 Пустое тело функции.
```

<a id="sym-1752251"></a>

## boost::spirit::iterator_policies::istream::unique::unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/istream_policy.hpp, строка 38 · function

```
boost::spirit::iterator_policies::istream::unique::unique()
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-1752252"></a>

## boost::spirit::iterator_policies::istream::unique::unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/istream_policy.hpp, строка 39 · function

```
boost::spirit::iterator_policies::istream::unique::unique(T &)
```

AST · строки 39–39

```
39 Пустое тело функции.
```

<a id="sym-1752253"></a>

## boost::spirit::iterator_policies::istream::unique::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/istream_policy.hpp, строка 41 · function

```
void boost::spirit::iterator_policies::istream::unique::swap(unique &)
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-1752254"></a>

## boost::spirit::iterator_policies::istream::unique::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/istream_policy.hpp, строка 45 · function

```
void boost::spirit::iterator_policies::istream::unique::destroy(MultiPass &)
```

AST · строки 45–45

```
45 Пустое тело функции.
```

<a id="sym-1752255"></a>

## boost::spirit::iterator_policies::istream::unique::get_input

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/istream_policy.hpp, строка 48 · function

```
MultiPass::reference boost::spirit::iterator_policies::istream::unique::get_input(MultiPass & mp)
```

AST · строки 48–53

```
50 Если (!mp.shared()->initialized_)
51   Вызывает mp.shared()->read_one()
52 Возвращает mp.shared()->curtok_
```

<a id="sym-1752256"></a>

## boost::spirit::iterator_policies::istream::unique::advance_input

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/istream_policy.hpp, строка 56 · function

```
void boost::spirit::iterator_policies::istream::unique::advance_input(MultiPass & mp)
```

AST · строки 56–64

```
63 Вызывает mp.shared()->peek_one()
```

<a id="sym-1752257"></a>

## boost::spirit::iterator_policies::istream::unique::input_at_eof

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/istream_policy.hpp, строка 68 · function

```
bool boost::spirit::iterator_policies::istream::unique::input_at_eof(MultiPass const & mp)
```

AST · строки 68–71

```
70 Возвращает mp.shared()->eof_reached_
```

<a id="sym-1752258"></a>

## boost::spirit::iterator_policies::istream::unique::input_is_valid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/istream_policy.hpp, строка 74 · function

```
bool boost::spirit::iterator_policies::istream::unique::input_is_valid(MultiPass const & mp,value_type const &)
```

AST · строки 74–77

```
76 Возвращает mp.shared()->initialized_
```

<a id="sym-1752259"></a>

## boost::spirit::iterator_policies::istream::shared::shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/istream_policy.hpp, строка 90 · function

```
boost::spirit::iterator_policies::istream::shared::shared(T & input)
```

AST · строки 90–95

```
91 Инициализирует — : input_(input), curtok_(-1) , initialized_(false), eof_reached_(false)
94 Вызывает peek_one()
```

<a id="sym-1752260"></a>

## boost::spirit::iterator_policies::istream::shared::read_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/istream_policy.hpp, строка 97 · function

```
void boost::spirit::iterator_policies::istream::shared::read_one()
```

AST · строки 97–106

```
99 Если (!(input_ >> curtok_))
100   Записывает в initialized_ значение false
101   Записывает в eof_reached_ значение true
103 Иначе
104   Записывает в initialized_ значение true
```

<a id="sym-1752261"></a>

## boost::spirit::iterator_policies::istream::shared::peek_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/istream_policy.hpp, строка 108 · function

```
void boost::spirit::iterator_policies::istream::shared::peek_one()
```

AST · строки 108–113

```
110 Вызывает input_.peek()
111 Записывает в initialized_ значение false
112 Записывает в eof_reached_ значение input_.eof()
```

<a id="sym-1752262"></a>

## boost::spirit::iterator_policies::lex_input::unique::unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/lex_input_policy.hpp, строка 36 · function

```
boost::spirit::iterator_policies::lex_input::unique::unique()
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-1752263"></a>

## boost::spirit::iterator_policies::lex_input::unique::unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/lex_input_policy.hpp, строка 37 · function

```
boost::spirit::iterator_policies::lex_input::unique::unique(T)
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-1752264"></a>

## boost::spirit::iterator_policies::lex_input::unique::get_input

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/lex_input_policy.hpp, строка 41 · function

```
MultiPass::reference boost::spirit::iterator_policies::lex_input::unique::get_input(MultiPass & mp)
```

AST · строки 41–50

```
43 Объявляет — value_type& curtok = mp.shared()->curtok;
44 Если (-1 == curtok)
46   Объявляет — extern int yylex();
47   Записывает в curtok значение yylex()
49 Возвращает curtok
```

<a id="sym-1752265"></a>

## boost::spirit::iterator_policies::lex_input::unique::advance_input

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/lex_input_policy.hpp, строка 53 · function

```
void boost::spirit::iterator_policies::lex_input::unique::advance_input(MultiPass & mp)
```

AST · строки 53–57

```
55 Объявляет — extern int yylex();
56 Записывает в mp.shared()->curtok значение yylex()
```

<a id="sym-1752266"></a>

## boost::spirit::iterator_policies::lex_input::unique::input_at_eof

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/lex_input_policy.hpp, строка 61 · function

```
bool boost::spirit::iterator_policies::lex_input::unique::input_at_eof(MultiPass const & mp)
```

AST · строки 61–64

```
63 Возвращает mp.shared()->curtok == 0
```

<a id="sym-1752267"></a>

## boost::spirit::iterator_policies::lex_input::unique::input_is_valid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/lex_input_policy.hpp, строка 67 · function

```
bool boost::spirit::iterator_policies::lex_input::unique::input_is_valid(MultiPass const &,value_type const & t)
```

Результат определяет оператор != для левого операнда -1 и правого операнда t.

AST · строки 67–70

```
69 Возвращает -1 != t
```

<a id="sym-1752268"></a>

## boost::spirit::iterator_policies::lex_input::shared::shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/lex_input_policy.hpp, строка 77 · function

```
boost::spirit::iterator_policies::lex_input::shared::shared(T)
```

AST · строки 77–77

```
77 Инициализирует — : curtok(-1)
77 Пустое тело функции.
```

<a id="sym-1752269"></a>

## boost::spirit::detail::default_input_policy::default_input_policy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/multi_pass.hpp, строка 26 · function

```
boost::spirit::detail::default_input_policy::default_input_policy()
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-1752270"></a>

## boost::spirit::detail::default_input_policy::default_input_policy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/multi_pass.hpp, строка 29 · function

```
boost::spirit::detail::default_input_policy::default_input_policy(Functor const &)
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-1752271"></a>

## boost::spirit::detail::default_input_policy::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/multi_pass.hpp, строка 32 · function

```
void boost::spirit::detail::default_input_policy::destroy(MultiPass &)
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-1752272"></a>

## boost::spirit::detail::default_input_policy::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/multi_pass.hpp, строка 34 · function

```
void boost::spirit::detail::default_input_policy::swap(default_input_policy &)
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-1752273"></a>

## boost::spirit::detail::default_input_policy::advance_input

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/multi_pass.hpp, строка 37 · prototype

```
void boost::spirit::detail::default_input_policy::advance_input(MultiPass & mp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1752274"></a>

## boost::spirit::detail::default_input_policy::get_input

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/multi_pass.hpp, строка 40 · prototype

```
MultiPass::reference boost::spirit::detail::default_input_policy::get_input(MultiPass & mp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1752275"></a>

## boost::spirit::detail::default_input_policy::input_at_eof

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/multi_pass.hpp, строка 43 · prototype

```
bool boost::spirit::detail::default_input_policy::input_at_eof(MultiPass const & mp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1752276"></a>

## boost::spirit::detail::default_input_policy::input_is_valid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/multi_pass.hpp, строка 46 · prototype

```
bool boost::spirit::detail::default_input_policy::input_is_valid(MultiPass & mp,TokenType & curtok)
```

Реализация для этой записи пока не установлена.

<a id="sym-1752277"></a>

## boost::spirit::detail::default_ownership_policy::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/multi_pass.hpp, строка 52 · function

```
void boost::spirit::detail::default_ownership_policy::destroy(MultiPass &)
```

AST · строки 52–52

```
52 Пустое тело функции.
```

<a id="sym-1752278"></a>

## boost::spirit::detail::default_ownership_policy::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/multi_pass.hpp, строка 54 · function

```
void boost::spirit::detail::default_ownership_policy::swap(default_ownership_policy &)
```

AST · строки 54–54

```
54 Пустое тело функции.
```

<a id="sym-1752279"></a>

## boost::spirit::detail::default_ownership_policy::clone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/multi_pass.hpp, строка 57 · function

```
void boost::spirit::detail::default_ownership_policy::clone(MultiPass &)
```

AST · строки 57–57

```
57 Пустое тело функции.
```

<a id="sym-1752280"></a>

## boost::spirit::detail::default_ownership_policy::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/multi_pass.hpp, строка 60 · prototype

```
bool boost::spirit::detail::default_ownership_policy::release(MultiPass & mp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1752281"></a>

## boost::spirit::detail::default_ownership_policy::is_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/multi_pass.hpp, строка 63 · prototype

```
bool boost::spirit::detail::default_ownership_policy::is_unique(MultiPass const & mp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1752282"></a>

## boost::spirit::detail::default_storage_policy::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/multi_pass.hpp, строка 69 · function

```
void boost::spirit::detail::default_storage_policy::destroy(MultiPass &)
```

AST · строки 69–69

```
69 Пустое тело функции.
```

<a id="sym-1752283"></a>

## boost::spirit::detail::default_storage_policy::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/multi_pass.hpp, строка 71 · function

```
void boost::spirit::detail::default_storage_policy::swap(default_storage_policy &)
```

AST · строки 71–71

```
71 Пустое тело функции.
```

<a id="sym-1752284"></a>

## boost::spirit::detail::default_storage_policy::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/multi_pass.hpp, строка 74 · prototype

```
MultiPass::reference boost::spirit::detail::default_storage_policy::dereference(MultiPass const & mp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1752285"></a>

## boost::spirit::detail::default_storage_policy::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/multi_pass.hpp, строка 77 · function

```
void boost::spirit::detail::default_storage_policy::increment(MultiPass &)
```

AST · строки 77–77

```
77 Пустое тело функции.
```

<a id="sym-1752286"></a>

## boost::spirit::detail::default_storage_policy::clear_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/multi_pass.hpp, строка 80 · function

```
void boost::spirit::detail::default_storage_policy::clear_queue(MultiPass &)
```

AST · строки 80–80

```
80 Пустое тело функции.
```

<a id="sym-1752287"></a>

## boost::spirit::detail::default_storage_policy::is_eof

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/multi_pass.hpp, строка 83 · prototype

```
bool boost::spirit::detail::default_storage_policy::is_eof(MultiPass const & mp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1752288"></a>

## boost::spirit::detail::default_storage_policy::equal_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/multi_pass.hpp, строка 86 · prototype

```
bool boost::spirit::detail::default_storage_policy::equal_to(MultiPass const & mp,MultiPass const & x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1752289"></a>

## boost::spirit::detail::default_storage_policy::less_than

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/multi_pass.hpp, строка 89 · prototype

```
bool boost::spirit::detail::default_storage_policy::less_than(MultiPass const & mp,MultiPass const & x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1752290"></a>

## boost::spirit::detail::default_checking_policy::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/multi_pass.hpp, строка 95 · function

```
void boost::spirit::detail::default_checking_policy::destroy(MultiPass &)
```

AST · строки 95–95

```
95 Пустое тело функции.
```

<a id="sym-1752291"></a>

## boost::spirit::detail::default_checking_policy::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/multi_pass.hpp, строка 97 · function

```
void boost::spirit::detail::default_checking_policy::swap(default_checking_policy &)
```

AST · строки 97–97

```
97 Пустое тело функции.
```

<a id="sym-1752292"></a>

## boost::spirit::detail::default_checking_policy::docheck

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/multi_pass.hpp, строка 100 · function

```
void boost::spirit::detail::default_checking_policy::docheck(MultiPass const &)
```

AST · строки 100–100

```
100 Пустое тело функции.
```

<a id="sym-1752293"></a>

## boost::spirit::detail::default_checking_policy::clear_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/multi_pass.hpp, строка 103 · function

```
void boost::spirit::detail::default_checking_policy::clear_queue(MultiPass &)
```

AST · строки 103–103

```
103 Пустое тело функции.
```

<a id="sym-1752294"></a>

## boost::spirit::iterator_policies::ref_counted::unique::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/ref_counted_policy.hpp, строка 31 · function

```
void boost::spirit::iterator_policies::ref_counted::unique::swap(unique &)
```

AST · строки 31–31

```
31 Пустое тело функции.
```

<a id="sym-1752295"></a>

## boost::spirit::iterator_policies::ref_counted::unique::clone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/ref_counted_policy.hpp, строка 36 · function

```
void boost::spirit::iterator_policies::ref_counted::unique::clone(MultiPass & mp)
```

AST · строки 36–40

```
38 Если (0 != mp.shared())
39   Операция — ++mp.shared()->count
```

<a id="sym-1752296"></a>

## boost::spirit::iterator_policies::ref_counted::unique::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/ref_counted_policy.hpp, строка 45 · function

```
bool boost::spirit::iterator_policies::ref_counted::unique::release(MultiPass & mp)
```

AST · строки 45–48

```
47 Возвращает 0 != mp.shared() && 0 == --mp.shared()->count
```

<a id="sym-1752297"></a>

## boost::spirit::iterator_policies::ref_counted::unique::is_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/ref_counted_policy.hpp, строка 54 · function

```
bool boost::spirit::iterator_policies::ref_counted::unique::is_unique(MultiPass const & mp)
```

AST · строки 54–57

```
56 Возвращает 0 == mp.shared() || 1 == mp.shared()->count
```

<a id="sym-1752298"></a>

## boost::spirit::iterator_policies::ref_counted::unique::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/ref_counted_policy.hpp, строка 60 · function

```
void boost::spirit::iterator_policies::ref_counted::unique::destroy(MultiPass &)
```

AST · строки 60–60

```
60 Пустое тело функции.
```

<a id="sym-1752299"></a>

## boost::spirit::iterator_policies::ref_counted::shared::shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/ref_counted_policy.hpp, строка 66 · function

```
boost::spirit::iterator_policies::ref_counted::shared::shared()
```

AST · строки 66–66

```
66 Инициализирует — : count(1)
66 Пустое тело функции.
```

<a id="sym-1752300"></a>

## boost::spirit::iterator_policies::split_functor_input_is_valid_test_::token_is_valid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/split_functor_input_policy.hpp, строка 20 · function

```
bool boost::spirit::iterator_policies::split_functor_input_is_valid_test_::token_is_valid(Token const &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 20–23

```
22 Возвращает true
```

<a id="sym-1752301"></a>

## boost::spirit::iterator_policies::split_functor_input::unique::unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/split_functor_input_policy.hpp, строка 72 · function

```
boost::spirit::iterator_policies::split_functor_input::unique::unique()
```

AST · строки 72–72

```
72 Пустое тело функции.
```

<a id="sym-1752302"></a>

## boost::spirit::iterator_policies::split_functor_input::unique::unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/split_functor_input_policy.hpp, строка 73 · function

```
boost::spirit::iterator_policies::split_functor_input::unique::unique(Functor const &)
```

AST · строки 73–73

```
73 Пустое тело функции.
```

<a id="sym-1752303"></a>

## boost::spirit::iterator_policies::split_functor_input::unique::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/split_functor_input_policy.hpp, строка 76 · function

```
void boost::spirit::iterator_policies::split_functor_input::unique::swap(unique &)
```

AST · строки 76–76

```
76 Пустое тело функции.
```

<a id="sym-1752304"></a>

## boost::spirit::iterator_policies::split_functor_input::unique::get_input

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/split_functor_input_policy.hpp, строка 80 · function

```
MultiPass::reference boost::spirit::iterator_policies::split_functor_input::unique::get_input(MultiPass & mp)
```

AST · строки 80–87

```
82 Объявляет — value_type& curtok = mp.shared()->curtok;
83 Объявляет — using namespace split_functor_input_is_valid_test_;
84 Если (!token_is_valid(curtok))
85   Вызывает functor_type::get_next(mp, curtok)
86 Возвращает curtok
```

<a id="sym-1752305"></a>

## boost::spirit::iterator_policies::split_functor_input::unique::advance_input

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/split_functor_input_policy.hpp, строка 90 · function

```
void boost::spirit::iterator_policies::split_functor_input::unique::advance_input(MultiPass & mp)
```

AST · строки 90–93

```
92 Вызывает functor_type::get_next(mp, mp.shared()->curtok)
```

<a id="sym-1752306"></a>

## boost::spirit::iterator_policies::split_functor_input::unique::input_at_eof

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/split_functor_input_policy.hpp, строка 97 · function

```
bool boost::spirit::iterator_policies::split_functor_input::unique::input_at_eof(MultiPass const & mp)
```

AST · строки 97–100

```
99 Возвращает mp.shared()->curtok == functor_type::eof
```

<a id="sym-1752307"></a>

## boost::spirit::iterator_policies::split_functor_input::unique::input_is_valid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/split_functor_input_policy.hpp, строка 103 · function

```
bool boost::spirit::iterator_policies::split_functor_input::unique::input_is_valid(MultiPass const &,value_type const & t)
```

AST · строки 103–107

```
105 Объявляет — using namespace split_functor_input_is_valid_test_;
106 Возвращает token_is_valid(t)
```

<a id="sym-1752308"></a>

## boost::spirit::iterator_policies::split_functor_input::unique::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/split_functor_input_policy.hpp, строка 110 · function

```
void boost::spirit::iterator_policies::split_functor_input::unique::destroy(MultiPass & mp)
```

Передаёт управление functor_type::destroy с аргументами mp. Сам вызов записан как отдельная инструкция.

AST · строки 110–113

```
112 Вызывает functor_type::destroy(mp)
```

<a id="sym-1752309"></a>

## boost::spirit::iterator_policies::split_functor_input::unique::unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/split_functor_input_policy.hpp, строка 125 · function

```
boost::spirit::iterator_policies::split_functor_input::unique::unique()
```

AST · строки 125–125

```
125 Пустое тело функции.
```

<a id="sym-1752310"></a>

## boost::spirit::iterator_policies::split_functor_input::unique::unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/split_functor_input_policy.hpp, строка 126 · function

```
boost::spirit::iterator_policies::split_functor_input::unique::unique(Functor const & x)
```

AST · строки 126–126

```
126 Инициализирует — : ftor(x.first)
126 Пустое тело функции.
```

<a id="sym-1752311"></a>

## boost::spirit::iterator_policies::split_functor_input::unique::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/split_functor_input_policy.hpp, строка 128 · function

```
void boost::spirit::iterator_policies::split_functor_input::unique::swap(unique & x)
```

Передаёт управление boost::core::invoke_swap с аргументами ftor, x.ftor. Сам вызов записан как отдельная инструкция.

AST · строки 128–131

```
130 Вызывает boost::core::invoke_swap(ftor, x.ftor)
```

<a id="sym-1752312"></a>

## boost::spirit::iterator_policies::split_functor_input::unique::get_input

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/split_functor_input_policy.hpp, строка 143 · function

```
MultiPass::reference boost::spirit::iterator_policies::split_functor_input::unique::get_input(MultiPass & mp)
```

AST · строки 143–150

```
145 Объявляет — value_type& curtok = mp.shared()->curtok;
146 Объявляет — using namespace split_functor_input_is_valid_test_;
147 Если (!token_is_valid(curtok))
148   Вызывает functor_type::get_next(mp, curtok)
149 Возвращает curtok
```

<a id="sym-1752313"></a>

## boost::spirit::iterator_policies::split_functor_input::unique::advance_input

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/split_functor_input_policy.hpp, строка 153 · function

```
void boost::spirit::iterator_policies::split_functor_input::unique::advance_input(MultiPass & mp)
```

AST · строки 153–156

```
155 Вызывает mp.ftor.get_next(mp, mp.shared()->curtok)
```

<a id="sym-1752314"></a>

## boost::spirit::iterator_policies::split_functor_input::unique::input_is_valid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/split_functor_input_policy.hpp, строка 159 · function

```
bool boost::spirit::iterator_policies::split_functor_input::unique::input_is_valid(MultiPass const &,value_type const & t)
```

AST · строки 159–163

```
161 Объявляет — using namespace split_functor_input_is_valid_test_;
162 Возвращает token_is_valid(t)
```

<a id="sym-1752315"></a>

## boost::spirit::iterator_policies::split_functor_input::unique::input_at_eof

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/split_functor_input_policy.hpp, строка 167 · function

```
bool boost::spirit::iterator_policies::split_functor_input::unique::input_at_eof(MultiPass const & mp)
```

AST · строки 167–170

```
169 Возвращает mp.shared()->curtok == mp.ftor.eof
```

<a id="sym-1752316"></a>

## boost::spirit::iterator_policies::split_functor_input::unique::get_functor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/split_functor_input_policy.hpp, строка 172 · function

```
Functor::first_type & boost::spirit::iterator_policies::split_functor_input::unique::get_functor() const
```

Границы Ctags · строки 172–175

```
174 Возвращает ftor
```

<a id="sym-1752317"></a>

## boost::spirit::iterator_policies::split_functor_input::shared::shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/split_functor_input_policy.hpp, строка 189 · function

```
boost::spirit::iterator_policies::split_functor_input::shared::shared(Functor const & x)
```

AST · строки 189–189

```
189 Инициализирует — : ftor(x.second), curtok(0)
189 Пустое тело функции.
```

<a id="sym-1752318"></a>

## boost::spirit::iterator_policies::split_std_deque::unique::unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/split_std_deque_policy.hpp, строка 39 · function

```
boost::spirit::iterator_policies::split_std_deque::unique::unique()
```

AST · строки 39–39

```
39 Инициализирует — : queued_position(0)
39 Пустое тело функции.
```

<a id="sym-1752319"></a>

## boost::spirit::iterator_policies::split_std_deque::unique::unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/split_std_deque_policy.hpp, строка 41 · function

```
boost::spirit::iterator_policies::split_std_deque::unique::unique(unique const & x)
```

AST · строки 41–42

```
42 Инициализирует — : queued_position(x.queued_position)
42 Пустое тело функции.
```

<a id="sym-1752320"></a>

## boost::spirit::iterator_policies::split_std_deque::unique::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/split_std_deque_policy.hpp, строка 44 · function

```
void boost::spirit::iterator_policies::split_std_deque::unique::swap(unique & x)
```

Передаёт управление boost::core::invoke_swap с аргументами queued_position, x.queued_position. Сам вызов записан как отдельная инструкция.

AST · строки 44–47

```
46 Вызывает boost::core::invoke_swap(queued_position, x.queued_position)
```

<a id="sym-1752321"></a>

## boost::spirit::iterator_policies::split_std_deque::unique::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/split_std_deque_policy.hpp, строка 54 · function

```
MultiPass::reference boost::spirit::iterator_policies::split_std_deque::unique::dereference(MultiPass const & mp)
```

AST · строки 54–74

```
56 Объявляет — queue_type& queue = mp.shared()->queued_elements;
57 Объявляет — typename queue_type::size_type size = queue.size();
59 Вызывает BOOST_ASSERT(mp.queued_position <= size)
61 Если (mp.queued_position == size)
64   Если (size >= threshold && MultiPass::is_unique(mp))
67     Вызывает queue.clear()
68     Записывает в mp.queued_position значение 0
70   Возвращает MultiPass::get_input(mp)
73 Возвращает queue[mp.queued_position]
```

<a id="sym-1752322"></a>

## boost::spirit::iterator_policies::split_std_deque::unique::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/split_std_deque_policy.hpp, строка 80 · function

```
void boost::spirit::iterator_policies::split_std_deque::unique::increment(MultiPass & mp)
```

AST · строки 80–114

```
82 Объявляет — queue_type& queue = mp.shared()->queued_elements;
83 Объявляет — typename queue_type::size_type size = queue.size();
85 Вызывает BOOST_ASSERT(mp.queued_position <= size)
92 Если (mp.queued_position == size)
95   Если (size >= threshold && MultiPass::is_unique(mp))
100     Вызывает queue.clear()
101     Записывает в mp.queued_position значение 0
103   Иначе
105     Вызывает queue.push_back(MultiPass::get_input(mp))
106     Операция — ++mp.queued_position
108   Вызывает MultiPass::advance_input(mp)
110 Иначе
112   Операция — ++mp.queued_position
```

<a id="sym-1752323"></a>

## boost::spirit::iterator_policies::split_std_deque::unique::clear_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/split_std_deque_policy.hpp, строка 118 · function

```
void boost::spirit::iterator_policies::split_std_deque::unique::clear_queue(MultiPass & mp)
```

AST · строки 118–122

```
120 Вызывает mp.shared()->queued_elements.clear()
121 Записывает в mp.queued_position значение 0
```

<a id="sym-1752324"></a>

## boost::spirit::iterator_policies::split_std_deque::unique::is_eof

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/split_std_deque_policy.hpp, строка 126 · function

```
bool boost::spirit::iterator_policies::split_std_deque::unique::is_eof(MultiPass const & mp)
```

AST · строки 126–130

```
128 Возвращает mp.queued_position == mp.shared()->queued_elements.size() && MultiPass::input_at_eof(mp)
```

<a id="sym-1752325"></a>

## boost::spirit::iterator_policies::split_std_deque::unique::equal_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/split_std_deque_policy.hpp, строка 134 · function

```
bool boost::spirit::iterator_policies::split_std_deque::unique::equal_to(MultiPass const & mp,MultiPass const & x)
```

Результат определяет оператор == для левого операнда mp.queued_position и правого операнда x.queued_position.

AST · строки 134–137

```
136 Возвращает mp.queued_position == x.queued_position
```

<a id="sym-1752326"></a>

## boost::spirit::iterator_policies::split_std_deque::unique::less_than

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/split_std_deque_policy.hpp, строка 141 · function

```
bool boost::spirit::iterator_policies::split_std_deque::unique::less_than(MultiPass const & mp,MultiPass const & x)
```

Результат определяет оператор < для левого операнда mp.queued_position и правого операнда x.queued_position.

AST · строки 141–144

```
143 Возвращает mp.queued_position < x.queued_position
```

<a id="sym-1752327"></a>

## boost::spirit::iterator_policies::split_std_deque::unique::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/split_std_deque_policy.hpp, строка 147 · function

```
void boost::spirit::iterator_policies::split_std_deque::unique::destroy(MultiPass &)
```

AST · строки 147–147

```
147 Пустое тело функции.
```

<a id="sym-1752328"></a>

## boost::spirit::iterator_policies::split_std_deque::shared::shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/detail/split_std_deque_policy.hpp, строка 157 · function

```
boost::spirit::iterator_policies::split_std_deque::shared::shared()
```

Передаёт управление queued_elements.reserve с аргументами threshold. Сам вызов записан как отдельная инструкция.

AST · строки 157–160

```
159 Вызывает queued_elements.reserve(threshold)
```

<a id="sym-1752329"></a>

## boost::spirit::basic_istream_iterator::basic_istream_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/istream_iterator.hpp, строка 53 · function

```
boost::spirit::basic_istream_iterator::basic_istream_iterator()
```

AST · строки 53–54

```
54 Инициализирует — : base_type()
54 Пустое тело функции.
```

<a id="sym-1752330"></a>

## boost::spirit::basic_istream_iterator::basic_istream_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/istream_iterator.hpp, строка 56 · function

```
boost::spirit::basic_istream_iterator::basic_istream_iterator(std::basic_istream<Elem,Traits> & x)
```

AST · строки 56–57

```
57 Инициализирует — : base_type(x)
57 Пустое тело функции.
```

<a id="sym-1752331"></a>

## boost::spirit::basic_istream_iterator::basic_istream_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/istream_iterator.hpp, строка 60 · function

```
boost::spirit::basic_istream_iterator::basic_istream_iterator(int)
```

AST · строки 60–61

```
61 Инициализирует — : base_type()
61 Пустое тело функции.
```

<a id="sym-1752332"></a>

## boost::spirit::basic_istream_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/istream_iterator.hpp, строка 64 · function

```
basic_istream_iterator boost::spirit::basic_istream_iterator::operator =(base_type const & rhs)
```

AST с фрагментами · строки 64–68

```
66 Вызывает this->base_type::operator=(rhs)
67 Возвращает *this
```

<a id="sym-1752333"></a>

## boost::spirit::line_pos_iterator::line_pos_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/line_pos_iterator.hpp, строка 38 · prototype

```
boost::spirit::line_pos_iterator::line_pos_iterator()
```

[Разбор связанной реализации](symbols-1753.md#sym-1752337)

<a id="sym-1752334"></a>

## boost::spirit::line_pos_iterator::line_pos_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/line_pos_iterator.hpp, строка 40 · prototype

```
boost::spirit::line_pos_iterator::line_pos_iterator(Iterator,std::size_t line_start=1)
```

[Разбор связанной реализации](symbols-1753.md#sym-1752338)

<a id="sym-1752335"></a>

## boost::spirit::line_pos_iterator::position

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/line_pos_iterator.hpp, строка 42 · prototype

```
std::size_t boost::spirit::line_pos_iterator::position() const
```

[Разбор связанной реализации](symbols-1753.md#sym-1752339)

<a id="sym-1752336"></a>

## boost::spirit::line_pos_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/line_pos_iterator.hpp, строка 47 · prototype

```
void boost::spirit::line_pos_iterator::increment()
```

[Разбор связанной реализации](symbols-1753.md#sym-1752340)

<a id="sym-1752337"></a>

## boost::spirit::line_pos_iterator::line_pos_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/line_pos_iterator.hpp, строка 56 · function

```
boost::spirit::line_pos_iterator::line_pos_iterator()
```

AST · строки 56–57

```
56 Инициализирует — : line_pos_iterator::iterator_adaptor_(), line(1), prev_n(), prev_r()
57 Пустое тело функции.
```

<a id="sym-1752338"></a>

## boost::spirit::line_pos_iterator::line_pos_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/line_pos_iterator.hpp, строка 60 · function

```
boost::spirit::line_pos_iterator::line_pos_iterator(Iterator base,std::size_t line_start)
```

AST · строки 60–61

```
60 Инициализирует — : line_pos_iterator::iterator_adaptor_(base), line(line_start), prev_n(), prev_r()
61 Пустое тело функции.
```

<a id="sym-1752339"></a>

## boost::spirit::line_pos_iterator::position

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/line_pos_iterator.hpp, строка 64 · function

```
std::size_t boost::spirit::line_pos_iterator::position() const
```

AST · строки 64–67

```
66 Возвращает line
```

<a id="sym-1752340"></a>

## boost::spirit::line_pos_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/line_pos_iterator.hpp, строка 70 · function

```
void boost::spirit::line_pos_iterator::increment()
```

AST · строки 70–81

```
72 Объявляет — typename std::iterator_traits<Iterator>::reference ch = *(this->base());
75 Объявляет — int newline = ((ch == '\n') & !prev_r) | ((ch == '\r') & !prev_n);
76 Обновляет line операцией += с newline
77 Записывает в prev_r значение (ch == '\r') & newline
78 Записывает в prev_n значение (ch == '\n') & newline
80 Операция — ++this->base_reference()
```

<a id="sym-1752341"></a>

## boost::spirit::get_line

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/line_pos_iterator.hpp, строка 86 · prototype

```
std::size_t boost::spirit::get_line(Iterator)
```

[Разбор связанной реализации](symbols-1753.md#sym-1752346)

Комментарий исходника

```
[line_pos_iterator_utilities
`[heading get_line]
```

<a id="sym-1752342"></a>

## boost::spirit::get_line_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/line_pos_iterator.hpp, строка 92 · prototype

```
Iterator boost::spirit::get_line_start(Iterator lower_bound,Iterator current)
```

[Разбор связанной реализации](symbols-1753.md#sym-1752350)

Комментарий исходника

```
`[heading get_line_start]
```

<a id="sym-1752343"></a>

## boost::spirit::get_line_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/line_pos_iterator.hpp, строка 98 · prototype

```
Iterator boost::spirit::get_line_end(Iterator current,Iterator upper_bound)
```

[Разбор связанной реализации](symbols-1753.md#sym-1752352)

Комментарий исходника

```
`[heading get_line_end]
```

<a id="sym-1752344"></a>

## boost::spirit::get_current_line

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/line_pos_iterator.hpp, строка 105 · prototype

```
iterator_range<Iterator> boost::spirit::get_current_line(Iterator lower_bound,Iterator current,Iterator upper_bound)
```

[Разбор связанной реализации](symbols-1753.md#sym-1752354)

<a id="sym-1752345"></a>

## boost::spirit::get_column

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/line_pos_iterator.hpp, строка 112 · prototype

```
std::size_t boost::spirit::get_column(Iterator lower_bound,Iterator current,std::size_t tabs=4)
```

[Разбор связанной реализации](symbols-1753.md#sym-1752355)

Комментарий исходника

```
`[heading get_column]
```

<a id="sym-1752346"></a>

## boost::spirit::get_line

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/line_pos_iterator.hpp, строка 118 · function

```
std::size_t boost::spirit::get_line(Iterator)
```

AST · строки 118–121

```
120 Возвращает -1
```

<a id="sym-1752347"></a>

## boost::spirit::get_line

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/line_pos_iterator.hpp, строка 124 · function

```
std::size_t boost::spirit::get_line(line_pos_iterator<Iterator> i)
```

Возвращает результат i.position без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–127

```
126 Возвращает i.position()
```

<a id="sym-1752348"></a>

## boost::spirit::detail::get_line_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/line_pos_iterator.hpp, строка 133 · function

```
Iterator boost::spirit::detail::get_line_start(Iterator lower_bound,Iterator current,std::forward_iterator_tag)
```

AST · строки 133–147

```
137 Объявляет — Iterator latest = lower_bound;
138 Цикл — for (Iterator it = lower_bound; it != current; )
139   Если ((*it == '\r') || (*it == '\n'))
140     Записывает в latest значение ++it
142   Иначе
143     Операция — ++it
146 Возвращает latest
```

<a id="sym-1752349"></a>

## boost::spirit::detail::get_line_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/line_pos_iterator.hpp, строка 152 · function

```
Iterator boost::spirit::detail::get_line_start(Iterator lower_bound,Iterator current,std::bidirectional_iterator_tag)
```

AST · строки 152–163

```
156 Цикл с условием — while (current != lower_bound)
157   Операция — --current
158   Если ((*current == '\r') || (*current == '\n'))
159     Возвращает ++current
162 Возвращает current
```

<a id="sym-1752350"></a>

## boost::spirit::get_line_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/line_pos_iterator.hpp, строка 167 · function

```
Iterator boost::spirit::get_line_start(Iterator lower_bound,Iterator current)
```

AST с фрагментами · строки 167–174

```
169 Возвращает detail::get_line_start( lower_bound, current, typename std::iterator_traits<Iterator>::iterator_category() )
```

<a id="sym-1752351"></a>

## boost::spirit::get_line_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/line_pos_iterator.hpp, строка 178 · function

```
line_pos_iterator<Iterator> boost::spirit::get_line_start(line_pos_iterator<Iterator> lower_bound,line_pos_iterator<Iterator> current)
```

AST · строки 178–184

```
182 Объявляет — Iterator it = get_line_start(lower_bound.base(), current.base());
183 Возвращает line_pos_iterator<Iterator>(it, current.position())
```

<a id="sym-1752352"></a>

## boost::spirit::get_line_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/line_pos_iterator.hpp, строка 187 · function

```
Iterator boost::spirit::get_line_end(Iterator current,Iterator upper_bound)
```

AST · строки 187–195

```
189 Цикл — for (Iterator i = current; i != upper_bound; ++i)
190   Если ((*i == '\n') || (*i == '\r'))
191     Возвращает i
194 Возвращает upper_bound
```

<a id="sym-1752353"></a>

## boost::spirit::get_line_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/line_pos_iterator.hpp, строка 199 · function

```
line_pos_iterator<Iterator> boost::spirit::get_line_end(line_pos_iterator<Iterator> current,line_pos_iterator<Iterator> upper_bound)
```

AST · строки 199–205

```
203 Объявляет — Iterator it = get_line_end(current.base(), upper_bound.base());
204 Возвращает line_pos_iterator<Iterator>(it, current.position())
```

<a id="sym-1752354"></a>

## boost::spirit::get_current_line

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/line_pos_iterator.hpp, строка 209 · function

```
iterator_range<Iterator> boost::spirit::get_current_line(Iterator lower_bound,Iterator current,Iterator upper_bound)
```

AST · строки 209–216

```
213 Объявляет — Iterator first = get_line_start(lower_bound, current);
214 Объявляет — Iterator last = get_line_end(current, upper_bound);
215 Возвращает iterator_range<Iterator>(first, last)
```

<a id="sym-1752355"></a>

## boost::spirit::get_column

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/line_pos_iterator.hpp, строка 219 · function

```
std::size_t boost::spirit::get_column(Iterator lower_bound,Iterator current,std::size_t tabs)
```

AST · строки 219–237

```
223 Объявляет — std::size_t column = 1;
224 Объявляет — Iterator first = get_line_start(lower_bound, current);
226 Цикл — for (Iterator i = first; i != current; ++i)
227   Выбор ветви — switch (*i)
228     Ветка '\t'
229       Обновляет column операцией += с tabs - (column - 1) % tabs
230       Выходит из ближайшего цикла или switch — break;
231     Ветка default
232       Операция — ++column
236 Возвращает column
```

<a id="sym-1752356"></a>

## boost::spirit::get_column

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/line_pos_iterator.hpp, строка 240 · function

```
std::size_t boost::spirit::get_column(line_pos_iterator<Iterator> lower_bound,line_pos_iterator<Iterator> current,std::size_t tabs=4)
```

AST · строки 240–245

```
244 Возвращает get_column(lower_bound.base(), current.base(), tabs)
```

<a id="sym-1752357"></a>

## boost::spirit::look_ahead::look_ahead

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/look_ahead.hpp, строка 44 · function

```
boost::spirit::look_ahead::look_ahead()
```

AST · строки 44–45

```
45 Инициализирует — : base_type()
45 Пустое тело функции.
```

<a id="sym-1752358"></a>

## boost::spirit::look_ahead::look_ahead

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/look_ahead.hpp, строка 47 · function

```
boost::spirit::look_ahead::look_ahead(T x)
```

AST · строки 47–48

```
48 Инициализирует — : base_type(x)
48 Пустое тело функции.
```

<a id="sym-1752359"></a>

## boost::spirit::look_ahead::look_ahead

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/look_ahead.hpp, строка 50 · function

```
boost::spirit::look_ahead::look_ahead(look_ahead const & x)
```

AST · строки 50–51

```
51 Инициализирует — : base_type(x)
51 Пустое тело функции.
```

<a id="sym-1752360"></a>

## boost::spirit::look_ahead::look_ahead

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/look_ahead.hpp, строка 54 · function

```
boost::spirit::look_ahead::look_ahead(int)
```

AST · строки 54–55

```
55 Инициализирует — : base_type()
55 Пустое тело функции.
```

<a id="sym-1752361"></a>

## boost::spirit::look_ahead::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/look_ahead.hpp, строка 58 · function

```
look_ahead boost::spirit::look_ahead::operator =(base_type const & rhs)
```

AST с фрагментами · строки 58–62

```
60 Вызывает this->base_type::operator=(rhs)
61 Возвращает *this
```

<a id="sym-1752362"></a>

## boost::spirit::multi_pass::multi_pass

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/multi_pass.hpp, строка 53 · function

```
boost::spirit::multi_pass::multi_pass()
```

Внешние ветви препроцессора по исходному тексту

```
#if !defined(BOOST_SPIRIT_ITERATOR_MULTI_PASS_MAR_16_2007_1124AM)
```

AST · строки 53–53

```
53 Инициализирует — : member_base(static_cast<shared_data_type*>(0))
53 Пустое тело функции.
```

<a id="sym-1752363"></a>

## boost::spirit::multi_pass::multi_pass

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/multi_pass.hpp, строка 55 · function

```
boost::spirit::multi_pass::multi_pass(T & input)
```

AST · строки 55–56

```
56 Инициализирует — : member_base(new shared_data_type(input)), policies_base_type(input)
56 Пустое тело функции.
```

<a id="sym-1752364"></a>

## boost::spirit::multi_pass::multi_pass

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/multi_pass.hpp, строка 58 · function

```
boost::spirit::multi_pass::multi_pass(T const & input)
```

AST · строки 58–59

```
59 Инициализирует — : member_base(new shared_data_type(input)), policies_base_type(input)
59 Пустое тело функции.
```

<a id="sym-1752365"></a>

## boost::spirit::multi_pass::multi_pass

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/multi_pass.hpp, строка 61 · function

```
boost::spirit::multi_pass::multi_pass(multi_pass const & x)
```

Внешние ветви препроцессора по исходному тексту

```
#if !defined(BOOST_SPIRIT_ITERATOR_MULTI_PASS_MAR_16_2007_1124AM)
```

AST · строки 61–65

```
62 Инициализирует — : member_base(x.member), policies_base_type(x)
64 Вызывает policies_base_type::clone(*this)
```

<a id="sym-1752366"></a>

## boost::spirit::multi_pass::multi_pass

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/multi_pass.hpp, строка 74 · function

```
boost::spirit::multi_pass::multi_pass(int)
```

Внешние ветви препроцессора по исходному тексту

```
#if !defined(BOOST_SPIRIT_ITERATOR_MULTI_PASS_MAR_16_2007_1124AM)
#if BOOST_WORKAROUND(__GLIBCPP__, == 20020514)
```

AST · строки 74–74

```
74 Инициализирует — : member_base(static_cast<shared_data_type*>(0))
74 Пустое тело функции.
```

<a id="sym-1752367"></a>

## boost::spirit::multi_pass::~multi_pass

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/multi_pass.hpp, строка 77 · function

```
boost::spirit::multi_pass::~multi_pass()
```

Внешние ветви препроцессора по исходному тексту

```
#if !defined(BOOST_SPIRIT_ITERATOR_MULTI_PASS_MAR_16_2007_1124AM)
```

AST · строки 77–83

```
79 Если (policies_base_type::release(*this))
80   Вызывает policies_base_type::destroy(*this)
81   Операция — delete this->member
```

<a id="sym-1752368"></a>

## boost::spirit::multi_pass::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/multi_pass.hpp, строка 85 · function

```
multi_pass & boost::spirit::multi_pass::operator =(multi_pass const & x)
```

Границы Ctags · строки 85–92

```
87 Если (this != &x)
88   Объявляет — multi_pass temp(x);
89   Вызывает temp.swap(*this)
91 Возвращает *this
```

<a id="sym-1752369"></a>

## boost::spirit::multi_pass::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/multi_pass.hpp, строка 94 · function

```
void boost::spirit::multi_pass::swap(multi_pass & x)
```

Внешние ветви препроцессора по исходному тексту

```
#if !defined(BOOST_SPIRIT_ITERATOR_MULTI_PASS_MAR_16_2007_1124AM)
```

AST · строки 94–98

```
96 Вызывает boost::core::invoke_swap(this->member, x.member)
97 Вызывает this->policies_base_type::swap(x)
```

<a id="sym-1752370"></a>

## boost::spirit::multi_pass::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/multi_pass.hpp, строка 100 · function

```
reference boost::spirit::multi_pass::operator *() const
```

AST · строки 100–104

```
102 Вызывает policies_base_type::docheck(*this)
103 Возвращает policies_base_type::dereference(*this)
```

<a id="sym-1752371"></a>

## boost::spirit::multi_pass::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/multi_pass.hpp, строка 105 · function

```
pointer boost::spirit::multi_pass::operator ->() const
```

AST с фрагментами · строки 105–108

```
107 Возвращает &(operator*())
```

<a id="sym-1752372"></a>

## boost::spirit::multi_pass::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/multi_pass.hpp, строка 110 · function

```
multi_pass & boost::spirit::multi_pass::operator ++()
```

Границы Ctags · строки 110–115

```
112 Вызывает policies_base_type::docheck(*this)
113 Вызывает policies_base_type::increment(*this)
114 Возвращает *this
```

<a id="sym-1752373"></a>

## boost::spirit::multi_pass::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/multi_pass.hpp, строка 116 · function

```
multi_pass boost::spirit::multi_pass::operator ++(int)
```

AST · строки 116–121

```
118 Объявляет — multi_pass tmp(*this);
119 Операция — ++*this
120 Возвращает tmp
```

<a id="sym-1752374"></a>

## boost::spirit::multi_pass::clear_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/multi_pass.hpp, строка 123 · function

```
void boost::spirit::multi_pass::clear_queue(BOOST_SCOPED_ENUM (traits::clear_mode)mode=traits::clear_mode::clear_if_enabled)
```

AST · строки 123–128

```
126 Если (mode == traits::clear_mode::clear_always || !inhibit_clear_queue())
127   Вызывает policies_base_type::clear_queue(*this)
```

<a id="sym-1752375"></a>

## boost::spirit::multi_pass::inhibit_clear_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/multi_pass.hpp, строка 129 · function

```
bool boost::spirit::multi_pass::inhibit_clear_queue() const
```

AST · строки 129–132

```
131 Возвращает this->member->inhibit_clear_queue_
```

<a id="sym-1752376"></a>

## boost::spirit::multi_pass::inhibit_clear_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/multi_pass.hpp, строка 133 · function

```
void boost::spirit::multi_pass::inhibit_clear_queue(bool flag)
```

Выполняет присваивание this->member->inhibit_clear_queue_ из flag. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 133–136

```
135 Записывает в this->member->inhibit_clear_queue_ значение flag
```

<a id="sym-1752377"></a>

## boost::spirit::multi_pass::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/multi_pass.hpp, строка 138 · function

```
bool boost::spirit::multi_pass::operator ==(multi_pass const & y) const
```

AST · строки 138–146

```
140 Если (is_eof())
141   Возвращает y.is_eof()
142 Если (y.is_eof())
143   Возвращает false
145 Возвращает policies_base_type::equal_to(*this, y)
```

<a id="sym-1752378"></a>

## boost::spirit::multi_pass::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/multi_pass.hpp, строка 147 · function

```
bool boost::spirit::multi_pass::operator <(multi_pass const & y) const
```

Возвращает результат policies_base_type::less_than с аргументами *this, y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 147–150

```
149 Возвращает policies_base_type::less_than(*this, y)
```

<a id="sym-1752379"></a>

## boost::spirit::multi_pass::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/multi_pass.hpp, строка 152 · function

```
bool boost::spirit::multi_pass::operator !=(multi_pass const & y) const
```

AST · строки 152–155

```
154 Возвращает !(*this == y)
```

<a id="sym-1752380"></a>

## boost::spirit::multi_pass::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/multi_pass.hpp, строка 156 · function

```
bool boost::spirit::multi_pass::operator >(multi_pass const & y) const
```

AST · строки 156–159

```
158 Возвращает y < *this
```

<a id="sym-1752381"></a>

## boost::spirit::multi_pass::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/multi_pass.hpp, строка 160 · function

```
bool boost::spirit::multi_pass::operator >=(multi_pass const & y) const
```

AST · строки 160–163

```
162 Возвращает !(*this < y)
```

<a id="sym-1752382"></a>

## boost::spirit::multi_pass::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/multi_pass.hpp, строка 164 · function

```
bool boost::spirit::multi_pass::operator <=(multi_pass const & y) const
```

AST · строки 164–167

```
166 Возвращает !(y < *this)
```

<a id="sym-1752383"></a>

## boost::spirit::multi_pass::shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/multi_pass.hpp, строка 170 · function

```
shared_data_type * boost::spirit::multi_pass::shared() const
```

AST · строки 170–170

```
170 Возвращает this->member
```

<a id="sym-1752384"></a>

## boost::spirit::multi_pass::is_eof

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/multi_pass.hpp, строка 173 · function

```
bool boost::spirit::multi_pass::is_eof() const
```

Внешние ветви препроцессора по исходному тексту

```
#if !defined(BOOST_SPIRIT_ITERATOR_MULTI_PASS_MAR_16_2007_1124AM)
```

AST · строки 173–176

```
175 Возвращает (0 == this->member) || policies_base_type::is_eof(*this)
```

<a id="sym-1752385"></a>

## boost::spirit::make_multi_pass

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/multi_pass.hpp, строка 184 · function

```
multi_pass<T,Policies> boost::spirit::make_multi_pass(T & i)
```

AST · строки 184–187

```
186 Возвращает multi_pass<T, Policies>(i)
```

<a id="sym-1752386"></a>

## boost::spirit::make_multi_pass

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/multi_pass.hpp, строка 190 · function

```
multi_pass<T,Policies> boost::spirit::make_multi_pass(T const & i)
```

AST · строки 190–193

```
192 Возвращает multi_pass<T, Policies>(i)
```

<a id="sym-1752387"></a>

## boost::spirit::make_default_multi_pass

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/multi_pass.hpp, строка 198 · function

```
multi_pass<T> boost::spirit::make_default_multi_pass(T & i)
```

AST · строки 198–201

```
200 Возвращает multi_pass<T>(i)
```

<a id="sym-1752388"></a>

## boost::spirit::make_default_multi_pass

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/multi_pass.hpp, строка 204 · function

```
multi_pass<T> boost::spirit::make_default_multi_pass(T const & i)
```

AST · строки 204–207

```
206 Возвращает multi_pass<T>(i)
```

<a id="sym-1752389"></a>

## boost::spirit::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/multi_pass.hpp, строка 212 · function

```
void boost::spirit::swap(multi_pass<T,Policies> & x,multi_pass<T,Policies> & y)
```

Передаёт управление x.swap с аргументами y. Сам вызов записан как отдельная инструкция.

AST · строки 212–215

```
214 Вызывает x.swap(y)
```

<a id="sym-1752390"></a>

## boost::spirit::traits::clear_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/multi_pass.hpp, строка 223 · function

```
void boost::spirit::traits::clear_queue(multi_pass<T,Policies> & mp,BOOST_SCOPED_ENUM (traits::clear_mode)mode)
```

Передаёт управление mp.clear_queue с аргументами mode. Сам вызов записан как отдельная инструкция.

AST · строки 223–227

```
226 Вызывает mp.clear_queue(mode)
```

<a id="sym-1752391"></a>

## boost::spirit::traits::inhibit_clear_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/multi_pass.hpp, строка 230 · function

```
void boost::spirit::traits::inhibit_clear_queue(multi_pass<T,Policies> & mp,bool flag)
```

Передаёт управление mp.inhibit_clear_queue с аргументами flag. Сам вызов записан как отдельная инструкция.

AST · строки 230–233

```
232 Вызывает mp.inhibit_clear_queue(flag)
```

<a id="sym-1752392"></a>

## boost::spirit::traits::inhibit_clear_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/multi_pass.hpp, строка 236 · function

```
bool boost::spirit::traits::inhibit_clear_queue(multi_pass<T,Policies> & mp)
```

Возвращает результат mp.inhibit_clear_queue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 236–239

```
238 Возвращает mp.inhibit_clear_queue()
```

<a id="sym-1752393"></a>

## boost::spirit::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/multi_pass_fwd.hpp, строка 61 · prototype

```
void boost::spirit::swap(multi_pass<T,Policies> & x,multi_pass<T,Policies> & y)
```

[Разбор связанной реализации](symbols-1753.md#sym-1752389)

<a id="sym-1752394"></a>

## boost::spirit::traits::clear_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/multi_pass_fwd.hpp, строка 73 · prototype

```
void boost::spirit::traits::clear_queue(multi_pass<T,Policies> &,BOOST_SCOPED_ENUM (clear_mode)mode=clear_mode::clear_if_enabled)
```

Комментарий исходника

```
multi_pass iterators require special handling (for the non-specialized
versions of these functions see support/multi_pass_wrapper.hpp)
```

<a id="sym-1752395"></a>

## boost::spirit::traits::inhibit_clear_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/multi_pass_fwd.hpp, строка 77 · prototype

```
void boost::spirit::traits::inhibit_clear_queue(multi_pass<T,Policies> &,bool)
```

[Разбор связанной реализации](symbols-1753.md#sym-1752391)

<a id="sym-1752396"></a>

## boost::spirit::traits::inhibit_clear_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/iterators/multi_pass_fwd.hpp, строка 80 · prototype

```
bool boost::spirit::traits::inhibit_clear_queue(multi_pass<T,Policies> &)
```

[Разбор связанной реализации](symbols-1753.md#sym-1752392)

<a id="sym-1752397"></a>

## boost::spirit::lazy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/lazy.hpp, строка 28 · function

```
proto::terminal<phoenix::actor<Eval>>::type boost::spirit::lazy(phoenix::actor<Eval> const & f)
```

AST · строки 28–31

```
30 Возвращает proto::terminal<phoenix::actor<Eval> >::type::make(f)
```

<a id="sym-1752398"></a>

## boost::spirit::make_component::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/make_component.hpp, строка 40 · prototype

```
result<make_component (Elements,Modifiers)>::type boost::spirit::make_component::operator ()(Elements const & elements,Modifiers const & modifiers) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1750.md#sym-1749830) · [вариант 2](symbols-1750.md#sym-1749831) · [вариант 3](symbols-1750.md#sym-1749832) · [вариант 4](symbols-1750.md#sym-1749833) · [вариант 5](symbols-1751.md#sym-1750600) · [вариант 6](symbols-1751.md#sym-1750601) · [вариант 7](symbols-1751.md#sym-1750961) · [вариант 8](symbols-1751.md#sym-1750962) · [вариант 9](symbols-1751.md#sym-1750963) · [вариант 10](symbols-1751.md#sym-1750964)

<a id="sym-1752399"></a>

## boost::spirit::detail::make_terminal_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/make_component.hpp, строка 79 · function

```
result_type boost::spirit::detail::make_terminal_impl::operator ()(typename make_terminal_impl::expr_param expr,typename make_terminal_impl::state_param,typename make_terminal_impl::data_param data) const
```

AST с фрагментами · строки 79–89

```
85 Возвращает typename make_terminal_impl::make_component_()( detail::make_cons(proto::value(expr)) , data )
```

<a id="sym-1752400"></a>

## boost::spirit::detail::make_terminal_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/make_component.hpp, строка 105 · function

```
result_type boost::spirit::detail::make_terminal_impl::operator ()(typename make_terminal_impl::expr_param expr,typename make_terminal_impl::state_param,typename make_terminal_impl::data_param data) const
```

AST с фрагментами · строки 105–115

```
111 Возвращает typename make_terminal_impl::make_component_()( detail::make_cons(expr) , data )
```

<a id="sym-1752401"></a>

## boost::spirit::detail::make_unary::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/make_component.hpp, строка 160 · function

```
result_type boost::spirit::detail::make_unary::impl::operator ()(typename impl::expr_param expr,typename impl::state_param state,typename impl::data_param data) const
```

AST с фрагментами · строки 160–171

```
166 Возвращает typename impl::make_component_()( detail::make_cons( Grammar()(proto::child(expr), state, data)) , data )
```

<a id="sym-1752402"></a>

## boost::spirit::detail::make_binary::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/make_component.hpp, строка 209 · function

```
result_type boost::spirit::detail::make_binary::impl::operator ()(typename impl::expr_param expr,typename impl::state_param state,typename impl::data_param data) const
```

AST · строки 209–226

```
215 Объявляет — elements_type elements = detail::make_cons( Grammar()( proto::child_c<0>(expr), state, data) // LHS , detail::make_cons( Grammar()( proto::child_c<1>(expr), state, data) // RHS ) );
225 Возвращает make_component_()(elements, data)
```

<a id="sym-1752403"></a>

## boost::spirit::detail::make_binary_helper::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/make_component.hpp, строка 242 · function

```
result_type boost::spirit::detail::make_binary_helper::impl::operator ()(typename impl::expr_param expr,typename impl::state_param state,typename impl::data_param data) const
```

AST · строки 242–249

```
248 Возвращает detail::make_cons(Grammar()(expr, state, data), state)
```

<a id="sym-1752404"></a>

## boost::spirit::detail::make_binary::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/make_component.hpp, строка 277 · function

```
result_type boost::spirit::detail::make_binary::impl::operator ()(typename impl::expr_param expr,typename impl::state_param state,typename impl::data_param data) const
```

AST · строки 277–285

```
283 Возвращает make_component_()( reverse_fold_tree()(expr, state, data), data)
```

<a id="sym-1752405"></a>

## boost::spirit::detail::make_directive::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/make_component.hpp, строка 329 · function

```
result_type boost::spirit::detail::make_directive::impl::operator ()(typename impl::expr_param expr,typename impl::state_param state,typename impl::data_param data) const
```

AST · строки 329–350

```
335 Объявляет — tag_type tag = proto::value(proto::child_c<0>(expr));
336 Объявляет — typename remove_reference<modifier_type>::type modifier = modify<Domain>()(tag, data);
339 Объявляет — elements_type elements = detail::make_cons( tag // LHS , detail::make_cons( Grammar()( proto::child_c<1>(expr) // RHS , state, modifier) ) );
349 Возвращает make_component_()(elements, data)
```

<a id="sym-1752406"></a>

## boost::spirit::detail::make_action::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/make_component.hpp, строка 394 · function

```
result_type boost::spirit::detail::make_action::impl::operator ()(typename impl::expr_param expr,typename impl::state_param state,typename impl::data_param data) const
```

AST с фрагментами · строки 394–409

```
400 Возвращает (*this)( expr , state , data , typename phoenix::is_actor< typename proto::result_of::child_c<Expr, 1>::type >::type() )
```

<a id="sym-1752407"></a>

## boost::spirit::detail::make_action::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/make_component.hpp, строка 411 · function

```
result_type boost::spirit::detail::make_action::impl::operator ()(typename impl::expr_param expr,typename impl::state_param state,typename impl::data_param data,mpl::false_) const
```

AST · строки 411–427

```
418 Объявляет — elements_type elements = detail::make_cons( Grammar()( proto::child_c<0>(expr), state, data) // LHS , detail::make_cons( proto::value(proto::child_c<1>(expr))) // RHS );
426 Возвращает make_component_()(elements, data)
```

<a id="sym-1752408"></a>

## boost::spirit::detail::make_action::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/make_component.hpp, строка 429 · function

```
result_type boost::spirit::detail::make_action::impl::operator ()(typename impl::expr_param expr,typename impl::state_param state,typename impl::data_param data,mpl::true_) const
```

AST · строки 429–445

```
436 Объявляет — elements_type elements = detail::make_cons( Grammar()( proto::child_c<0>(expr), state, data) // LHS , detail::make_cons( proto::child_c<1>(expr)) // RHS );
444 Возвращает make_component_()(elements, data)
```

<a id="sym-1752409"></a>

## boost::spirit::detail::compiler::compile

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/meta_compiler.hpp, строка 240 · function

```
spirit::result_of::compile<Domain,Expr,Modifiers>::type boost::spirit::detail::compiler::compile(Expr const & expr,Modifiers modifiers,mpl::true_)
```

AST · строки 240–244

```
242 Объявляет — typename meta_compiler<Domain>::meta_grammar compiler;
243 Возвращает compiler(expr, mpl::void_(), modifiers)
```

<a id="sym-1752410"></a>

## boost::spirit::detail::compiler::compile

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/meta_compiler.hpp, строка 249 · function

```
spirit::result_of::compile<Domain,Expr,Modifiers>::type boost::spirit::detail::compiler::compile(Expr const & expr,Modifiers modifiers,mpl::false_)
```

AST · строки 249–255

```
251 Объявляет — typename meta_compiler<Domain>::meta_grammar compiler;
252 Операция — typedef typename detail::as_meta_element<Expr>::type expr_;
253 Объявляет — typename proto::terminal<expr_>::type term = {expr};
254 Возвращает compiler(term, mpl::void_(), modifiers)
```

<a id="sym-1752411"></a>

## boost::spirit::compile

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/meta_compiler.hpp, строка 261 · function

```
result_of::compile<Domain,Expr,unused_type>::type boost::spirit::compile(Expr const & expr)
```

AST · строки 261–265

```
263 Операция — typedef typename proto::is_expr<Expr>::type is_expr;
264 Возвращает detail::compiler<Domain>::compile(expr, unused, is_expr())
```

<a id="sym-1752412"></a>

## boost::spirit::compile

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/meta_compiler.hpp, строка 269 · function

```
result_of::compile<Domain,Expr,Modifiers>::type boost::spirit::compile(Expr const & expr,Modifiers modifiers)
```

AST · строки 269–273

```
271 Операция — typedef typename proto::is_expr<Expr>::type is_expr;
272 Возвращает detail::compiler<Domain>::compile(expr, modifiers, is_expr())
```

<a id="sym-1752413"></a>

## boost::spirit::make_unary_composite::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/meta_compiler.hpp, строка 283 · function

```
result_type boost::spirit::make_unary_composite::operator ()(Elements const & elements,unused_type) const
```

AST · строки 283–286

```
285 Возвращает result_type(fusion::at_c<0>(elements))
```

<a id="sym-1752414"></a>

## boost::spirit::make_binary_composite::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/meta_compiler.hpp, строка 300 · function

```
result_type boost::spirit::make_binary_composite::operator ()(Elements const & elements,unused_type) const
```

AST · строки 300–306

```
302 Возвращает result_type( fusion::at_c<0>(elements) , fusion::at_c<1>(elements) )
```

<a id="sym-1752415"></a>

## boost::spirit::make_nary_composite::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/meta_compiler.hpp, строка 313 · function

```
result_type boost::spirit::make_nary_composite::operator ()(Elements const & elements,unused_type) const
```

Возвращает результат result_type с аргументами elements. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 313–316

```
315 Возвращает result_type(elements)
```

<a id="sym-1752416"></a>

## boost::spirit::compound_modifier::compound_modifier

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/modify.hpp, строка 33 · function

```
boost::spirit::compound_modifier::compound_modifier()
```

AST · строки 33–34

```
34 Инициализирует — : Current(), New()
34 Пустое тело функции.
```

<a id="sym-1752417"></a>

## boost::spirit::compound_modifier::compound_modifier

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/modify.hpp, строка 36 · function

```
boost::spirit::compound_modifier::compound_modifier(Current const & current,New const & new_)
```

AST · строки 36–37

```
37 Инициализирует — : Current(current), New(new_)
37 Пустое тело функции.
```

<a id="sym-1752418"></a>

## boost::spirit::compound_modifier::compound_modifier

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/modify.hpp, строка 46 · function

```
boost::spirit::compound_modifier::compound_modifier()
```

AST · строки 46–47

```
47 Инициализирует — : Current()
47 Пустое тело функции.
```

<a id="sym-1752419"></a>

## boost::spirit::compound_modifier::compound_modifier

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/modify.hpp, строка 49 · function

```
boost::spirit::compound_modifier::compound_modifier(Current const & current,New const &)
```

AST · строки 49–50

```
50 Инициализирует — : Current(current)
50 Пустое тело функции.
```

<a id="sym-1752420"></a>

## boost::spirit::compound_modifier::compound_modifier

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/modify.hpp, строка 57 · function

```
boost::spirit::compound_modifier::compound_modifier()
```

AST · строки 57–58

```
58 Инициализирует — : New()
58 Пустое тело функции.
```

<a id="sym-1752421"></a>

## boost::spirit::compound_modifier::compound_modifier

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/modify.hpp, строка 60 · function

```
boost::spirit::compound_modifier::compound_modifier(unused_type,New const & new_)
```

AST · строки 60–61

```
61 Инициализирует — : New(new_)
61 Пустое тело функции.
```

<a id="sym-1752422"></a>

## boost::spirit::modify::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/modify.hpp, строка 95 · function

```
result<modify (Tag,Modifiers)>::type boost::spirit::modify::operator ()(Tag tag,Modifiers modifiers) const
```

AST · строки 95–98

```
97 Возвращает op(tag, modifiers, is_modifier_directive<Domain, Tag>())
```

<a id="sym-1752423"></a>

## boost::spirit::modify::op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/modify.hpp, строка 102 · function

```
Modifiers boost::spirit::modify::op(Tag,Modifiers modifiers,mpl::false_) const
```

AST · строки 102–105

```
104 Возвращает modifiers
```

<a id="sym-1752424"></a>

## boost::spirit::modify::op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/modify.hpp, строка 109 · function

```
compound_modifier<Modifiers,Tag> boost::spirit::modify::op(Tag tag,Modifiers modifiers,mpl::true_) const
```

AST · строки 109–112

```
111 Возвращает compound_modifier<Modifiers, Tag>(modifiers, tag)
```

<a id="sym-1752425"></a>

## boost::spirit::traits::BOOST_SCOPED_ENUM_START

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/multi_pass_wrapper.hpp, строка 22 · function

```
boost::spirit::traits::BOOST_SCOPED_ENUM_START(clear_mode)
```

Текст тела в диапазоне Ctags · строки 22–26

```
24 Строка реализации — clear_if_enabled,
25 Строка реализации — clear_always
```

<a id="sym-1752426"></a>

## boost::spirit::traits::clear_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/multi_pass_wrapper.hpp, строка 30 · function

```
BOOST_SCOPED_ENUM_END void boost::spirit::traits::clear_queue(Iterator &,BOOST_SCOPED_ENUM (clear_mode)=clear_mode::clear_if_enabled)
```

AST · строки 30–32

```
32 Пустое тело функции.
```

<a id="sym-1752427"></a>

## boost::spirit::traits::inhibit_clear_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/multi_pass_wrapper.hpp, строка 35 · function

```
void boost::spirit::traits::inhibit_clear_queue(Iterator &,bool)
```

AST · строки 35–36

```
36 Пустое тело функции.
```

<a id="sym-1752428"></a>

## boost::spirit::traits::inhibit_clear_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/multi_pass_wrapper.hpp, строка 39 · function

```
bool boost::spirit::traits::inhibit_clear_queue(Iterator &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 39–42

```
41 Возвращает false
```

<a id="sym-1752429"></a>

## boost::spirit::detail::expand_arg::expand_arg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/nonterminal/expand_arg.hpp, строка 57 · function

```
boost::spirit::detail::expand_arg::expand_arg(Context & context_)
```

AST · строки 57–60

```
58 Инициализирует — : context(context_)
59 Пустое тело функции.
```

<a id="sym-1752430"></a>

## boost::spirit::detail::expand_arg::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/nonterminal/expand_arg.hpp, строка 64 · function

```
result_type<T>::type boost::spirit::detail::expand_arg::call(T const & f,mpl::false_) const
```

Возвращает результат f с аргументами unused, context. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–67

```
66 Возвращает f(unused, context)
```

<a id="sym-1752431"></a>

## boost::spirit::detail::expand_arg::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/nonterminal/expand_arg.hpp, строка 71 · function

```
result_type<T>::type boost::spirit::detail::expand_arg::call(T const & val,mpl::true_) const
```

AST · строки 71–74

```
73 Возвращает val
```

<a id="sym-1752432"></a>

## boost::spirit::detail::expand_arg::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/nonterminal/expand_arg.hpp, строка 78 · function

```
result_type<T>::type boost::spirit::detail::expand_arg::operator ()(T const & x) const
```

AST · строки 78–81

```
80 Возвращает call(x, mpl::or_<is_scalar<T>, traits::is_string<T> >())
```

<a id="sym-1752433"></a>

## boost::spirit::traits::extract_c_string::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/string_traits.hpp, строка 159 · function

```
T const * boost::spirit::traits::extract_c_string::call(T * str)
```

AST · строки 159–162

```
161 Возвращает (T const*)str
```

<a id="sym-1752434"></a>

## boost::spirit::traits::extract_c_string::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/string_traits.hpp, строка 165 · function

```
T const * boost::spirit::traits::extract_c_string::call(T const * str)
```

AST · строки 165–168

```
167 Возвращает str
```

<a id="sym-1752435"></a>

## boost::spirit::traits::extract_c_string::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/string_traits.hpp, строка 177 · function

```
extract_c_string<T>::char_type const * boost::spirit::traits::extract_c_string::call(T const str)
```

AST · строки 177–180

```
179 Возвращает extract_c_string<T>::call(str)
```

<a id="sym-1752436"></a>

## boost::spirit::traits::extract_c_string::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/string_traits.hpp, строка 189 · function

```
extract_c_string<T>::char_type const * boost::spirit::traits::extract_c_string::call(T & str)
```

AST · строки 189–192

```
191 Возвращает extract_c_string<T>::call(str)
```

<a id="sym-1752437"></a>

## boost::spirit::traits::extract_c_string::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/string_traits.hpp, строка 201 · function

```
extract_c_string<T>::char_type const * boost::spirit::traits::extract_c_string::call(T const & str)
```

AST · строки 201–204

```
203 Возвращает extract_c_string<T>::call(str)
```

<a id="sym-1752438"></a>

## boost::spirit::traits::extract_c_string::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/string_traits.hpp, строка 214 · function

```
T const * boost::spirit::traits::extract_c_string::call(string const & str)
```

Возвращает результат str.c_str без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 214–217

```
216 Возвращает str.c_str()
```

<a id="sym-1752439"></a>

## boost::spirit::traits::get_c_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/string_traits.hpp, строка 222 · function

```
extract_c_string<T * >::char_type const * boost::spirit::traits::get_c_string(T * str)
```

AST · строки 222–225

```
224 Возвращает extract_c_string<T*>::call(str)
```

<a id="sym-1752440"></a>

## boost::spirit::traits::get_c_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/string_traits.hpp, строка 229 · function

```
extract_c_string<T const * >::char_type const * boost::spirit::traits::get_c_string(T const * str)
```

AST · строки 229–232

```
231 Возвращает extract_c_string<T const*>::call(str)
```

<a id="sym-1752441"></a>

## boost::spirit::traits::get_c_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/string_traits.hpp, строка 236 · function

```
extract_c_string<String>::char_type const * boost::spirit::traits::get_c_string(String & str)
```

AST · строки 236–239

```
238 Возвращает extract_c_string<String>::call(str)
```

<a id="sym-1752442"></a>

## boost::spirit::traits::get_c_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/string_traits.hpp, строка 243 · function

```
extract_c_string<String>::char_type const * boost::spirit::traits::get_c_string(String const & str)
```

AST · строки 243–246

```
245 Возвращает extract_c_string<String>::call(str)
```

<a id="sym-1752443"></a>

## boost::spirit::traits::get_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/string_traits.hpp, строка 257 · function

```
add_const<T>::type * boost::spirit::traits::get_begin(T * str)
```

AST · строки 257–257

```
257 Возвращает str
```

<a id="sym-1752444"></a>

## boost::spirit::traits::get_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/string_traits.hpp, строка 260 · function

```
add_const<T>::type * boost::spirit::traits::get_end(T * str)
```

AST · строки 260–266

```
262 Объявляет — T* last = str;
263 Цикл с условием — while (*last)
264   Операция — last++
265 Возвращает last
```

<a id="sym-1752445"></a>

## boost::spirit::traits::get_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/string_traits.hpp, строка 269 · function

```
T const * boost::spirit::traits::get_begin(T const * str)
```

AST · строки 269–269

```
269 Возвращает str
```

<a id="sym-1752446"></a>

## boost::spirit::traits::get_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/string_traits.hpp, строка 272 · function

```
T * boost::spirit::traits::get_begin(T * str)
```

AST · строки 272–272

```
272 Возвращает str
```

<a id="sym-1752447"></a>

## boost::spirit::traits::get_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/string_traits.hpp, строка 275 · function

```
T const * boost::spirit::traits::get_end(T const * str)
```

AST · строки 275–281

```
277 Объявляет — T const* last = str;
278 Цикл с условием — while (*last)
279   Операция — last++
280 Возвращает last
```

<a id="sym-1752448"></a>

## boost::spirit::traits::get_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/string_traits.hpp, строка 284 · function

```
T * boost::spirit::traits::get_end(T * str)
```

AST · строки 284–290

```
286 Объявляет — T* last = str;
287 Цикл с условием — while (*last)
288   Операция — last++
289 Возвращает last
```

<a id="sym-1752449"></a>

## boost::spirit::traits::get_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/string_traits.hpp, строка 295 · function

```
Str::const_iterator boost::spirit::traits::get_begin(Str const & str)
```

Возвращает результат str.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 295–296

```
296 Возвращает str.begin()
```

<a id="sym-1752450"></a>

## boost::spirit::traits::get_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/string_traits.hpp, строка 300 · function

```
Str::iterator boost::spirit::traits::get_begin(Str & str BOOST_PROTO_DISABLE_IF_IS_CONST (Str))
```

Возвращает результат str.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 300–301

```
301 Возвращает str.begin()
```

<a id="sym-1752451"></a>

## boost::spirit::traits::get_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/string_traits.hpp, строка 304 · function

```
Str::const_iterator boost::spirit::traits::get_end(Str const & str)
```

Возвращает результат str.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 304–305

```
305 Возвращает str.end()
```

<a id="sym-1752452"></a>

## boost::spirit::traits::get_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/string_traits.hpp, строка 309 · function

```
Str::iterator boost::spirit::traits::get_end(Str & str BOOST_PROTO_DISABLE_IF_IS_CONST (Str))
```

Возвращает результат str.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 309–310

```
310 Возвращает str.end()
```

<a id="sym-1752453"></a>

## boost::spirit::traits::get_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/string_traits.hpp, строка 318 · function

```
disable_if<is_container<Str>,T const * >::type boost::spirit::traits::get_begin(Str const & str)
```

AST · строки 318–319

```
319 Возвращает str
```

<a id="sym-1752454"></a>

## boost::spirit::traits::get_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/string_traits.hpp, строка 323 · function

```
disable_if<is_container<Str>,T const * >::type boost::spirit::traits::get_end(Str const & str)
```

AST · строки 323–324

```
324 Возвращает get_end(get_begin<T>(str))
```

<a id="sym-1752455"></a>

## boost::spirit::terminal_ex::terminal_ex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/terminal.hpp, строка 39 · function

```
boost::spirit::terminal_ex::terminal_ex(Args const & args_)
```

AST · строки 39–40

```
40 Инициализирует — : args(args_)
40 Пустое тело функции.
```

<a id="sym-1752456"></a>

## boost::spirit::terminal_ex::terminal_ex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/terminal.hpp, строка 41 · function

```
boost::spirit::terminal_ex::terminal_ex(Args const & args_,Terminal const & term_)
```

AST · строки 41–42

```
42 Инициализирует — : args(args_), term(term_)
42 Пустое тело функции.
```

<a id="sym-1752457"></a>

## boost::spirit::lazy_terminal::lazy_terminal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/terminal.hpp, строка 56 · function

```
boost::spirit::lazy_terminal::lazy_terminal(Actor const & actor_)
```

AST · строки 56–57

```
57 Инициализирует — : actor(actor_)
57 Пустое тело функции.
```

<a id="sym-1752458"></a>

## boost::spirit::lazy_terminal::lazy_terminal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/terminal.hpp, строка 58 · function

```
boost::spirit::lazy_terminal::lazy_terminal(Actor const & actor_,Terminal const & term_)
```

AST · строки 58–59

```
59 Инициализирует — : actor(actor_), term(term_)
59 Пустое тело функции.
```

<a id="sym-1752459"></a>

## boost::spirit::make_lazy::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/terminal.hpp, строка 110 · function

```
result_type boost::spirit::make_lazy::operator ()(F f,A0 const & _0_) const
```

AST · строки 110–117

```
112 Операция — typedef typename result_type::proto_child0 child_type;
113 Возвращает result_type::make(child_type( phoenix::detail::expression::function_eval<F, A0>::make(f, _0_) , f.proto_base().child0 ))
```

<a id="sym-1752460"></a>

## boost::spirit::make_lazy::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/terminal.hpp, строка 135 · function

```
result_type boost::spirit::make_lazy::operator ()(F f,A0 const & _0_,A1 const & _1_) const
```

AST · строки 135–142

```
137 Операция — typedef typename result_type::proto_child0 child_type;
138 Возвращает result_type::make(child_type( phoenix::detail::expression::function_eval<F, A0, A1>::make(f, _0_, _1_) , f.proto_base().child0 ))
```

<a id="sym-1752461"></a>

## boost::spirit::make_lazy::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/terminal.hpp, строка 160 · function

```
result_type boost::spirit::make_lazy::operator ()(F f,A0 const & _0_,A1 const & _1_,A2 const & _2_) const
```

AST · строки 160–167

```
162 Операция — typedef typename result_type::proto_child0 child_type;
163 Возвращает result_type::make(child_type( phoenix::detail::expression::function_eval<F, A0, A1, A2>::make(f, _0_, _1_, _2_) , f.proto_base().child0 ))
```

<a id="sym-1752462"></a>

## boost::spirit::terminal::terminal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/terminal.hpp, строка 262 · function

```
boost::spirit::terminal::terminal()
```

AST · строки 262–262

```
262 Пустое тело функции.
```

<a id="sym-1752463"></a>

## boost::spirit::terminal::terminal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/terminal.hpp, строка 264 · function

```
boost::spirit::terminal::terminal(Terminal const & t)
```

AST · строки 264–266

```
265 Инициализирует — : base_type(proto::terminal<Terminal>::type::make(t))
266 Пустое тело функции.
```

<a id="sym-1752464"></a>

## boost::spirit::terminal::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/terminal.hpp, строка 413 · function

```
result<A0>::type boost::spirit::terminal::operator ()(A0 const & _0_,typename detail::contains_actor<A0>::is_false=0) const
```

AST · строки 413–423

```
416 Операция — typedef typename result<A0>::type result_type;
417 Операция — typedef typename result_type::proto_child0 child_type;
418 Возвращает result_type::make( child_type( detail::make_vector(_0_) , this->proto_base().child0) )
```

<a id="sym-1752465"></a>

## boost::spirit::terminal::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/terminal.hpp, строка 427 · function

```
result<A0,A1>::type boost::spirit::terminal::operator ()(A0 const & _0_,A1 const & _1_,typename detail::contains_actor<A0,A1>::is_false=0) const
```

AST · строки 427–437

```
430 Операция — typedef typename result<A0, A1>::type result_type;
431 Операция — typedef typename result_type::proto_child0 child_type;
432 Возвращает result_type::make( child_type( detail::make_vector(_0_, _1_) , this->proto_base().child0) )
```

<a id="sym-1752466"></a>

## boost::spirit::terminal::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/terminal.hpp, строка 441 · function

```
result<A0,A1,A2>::type boost::spirit::terminal::operator ()(A0 const & _0_,A1 const & _1_,A2 const & _2_,typename detail::contains_actor<A0,A1,A2>::is_false=0) const
```

AST · строки 441–451

```
444 Операция — typedef typename result<A0, A1, A2>::type result_type;
445 Операция — typedef typename result_type::proto_child0 child_type;
446 Возвращает result_type::make( child_type( detail::make_vector(_0_, _1_, _2_) , this->proto_base().child0) )
```

<a id="sym-1752467"></a>

## boost::spirit::terminal::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/terminal.hpp, строка 457 · function

```
result<A0>::type boost::spirit::terminal::operator ()(A0 const & _0_,typename detail::contains_actor<A0>::is_true=0) const
```

AST · строки 457–463

```
460 Возвращает make_lazy<this_type , typename phoenix::as_actor<A0>::type>()(*this , phoenix::as_actor<A0>::convert(_0_))
```

<a id="sym-1752468"></a>

## boost::spirit::terminal::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/terminal.hpp, строка 467 · function

```
result<A0,A1>::type boost::spirit::terminal::operator ()(A0 const & _0_,A1 const & _1_,typename detail::contains_actor<A0,A1>::is_true=0) const
```

AST · строки 467–475

```
470 Возвращает make_lazy<this_type , typename phoenix::as_actor<A0>::type , typename phoenix::as_actor<A1>::type>()(*this , phoenix::as_actor<A0>::convert(_0_) , phoenix::as_actor<A1>::convert(_1_))
```

<a id="sym-1752469"></a>

## boost::spirit::terminal::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/terminal.hpp, строка 479 · function

```
result<A0,A1,A2>::type boost::spirit::terminal::operator ()(A0 const & _0_,A1 const & _1_,A2 const & _2_,typename detail::contains_actor<A0,A1,A2>::is_true=0) const
```

AST · строки 479–489

```
482 Возвращает make_lazy<this_type , typename phoenix::as_actor<A0>::type , typename phoenix::as_actor<A1>::type , typename phoenix::as_actor<A2>::type>()(*this , phoenix::as_actor<A0>::convert(_0_) , phoenix::as_actor<A1>::convert(_1_) , phoenix::as_actor<A2>::convert(_2_))
```

<a id="sym-1752470"></a>

## boost::spirit::tag::stateful_tag::stateful_tag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/terminal.hpp, строка 540 · function

```
boost::spirit::tag::stateful_tag::stateful_tag()
```

AST · строки 540–540

```
540 Пустое тело функции.
```

<a id="sym-1752471"></a>

## boost::spirit::tag::stateful_tag::stateful_tag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/terminal.hpp, строка 541 · function

```
boost::spirit::tag::stateful_tag::stateful_tag(data_type const & data)
```

AST · строки 541–541

```
541 Инициализирует — : data_(data)
541 Пустое тело функции.
```

<a id="sym-1752472"></a>

## boost::spirit::stateful_tag_type::stateful_tag_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/terminal.hpp, строка 555 · function

```
boost::spirit::stateful_tag_type::stateful_tag_type()
```

AST · строки 555–555

```
555 Пустое тело функции.
```

<a id="sym-1752473"></a>

## boost::spirit::stateful_tag_type::stateful_tag_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/terminal.hpp, строка 556 · function

```
boost::spirit::stateful_tag_type::stateful_tag_type(Data const & data)
```

AST · строки 556–558

```
557 Инициализирует — : spirit::terminal<tag_type>(data)
558 Пустое тело функции.
```

<a id="sym-1752474"></a>

## boost::spirit::detail::get_stateful_data::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/terminal.hpp, строка 571 · function

```
data_type boost::spirit::detail::get_stateful_data::call(Tag_)
```

Возвращает результат data_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 571–571

```
571 Возвращает data_type()
```

<a id="sym-1752475"></a>

## boost::spirit::detail::get_stateful_data::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/terminal.hpp, строка 574 · function

```
data_type const & boost::spirit::detail::get_stateful_data::call(StatefulTag const & t)
```

Границы Ctags · строки 574–574

```
574 Возвращает t.data_
```

<a id="sym-1752476"></a>

## boost::phoenix::custom_terminal::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/terminal.hpp, строка 597 · function

```
result_type boost::phoenix::custom_terminal::operator ()(Tag const & t,Context const &)
```

AST · строки 597–600

```
599 Возвращает spirit::terminal<Tag>(t)
```

<a id="sym-1752477"></a>

## boost::spirit::unused_type::unused_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/unused.hpp, строка 29 · function

```
boost::spirit::unused_type::unused_type()
```

AST · строки 29–34

```
33 Пустое тело функции.
```

<a id="sym-1752478"></a>

## boost::spirit::unused_type::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/unused.hpp, строка 38 · function

```
unused_type const & boost::spirit::unused_type::operator =(T const &) const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

AST · строки 38–41

```
40 Возвращает *this
```

<a id="sym-1752479"></a>

## boost::spirit::unused_type::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/unused.hpp, строка 45 · function

```
unused_type & boost::spirit::unused_type::operator =(T const &)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

AST · строки 45–48

```
47 Возвращает *this
```

<a id="sym-1752480"></a>

## boost::spirit::detail::unused_only::unused_only

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/unused.hpp, строка 57 · function

```
boost::spirit::detail::unused_only::unused_only(unused_type const &)
```

AST · строки 57–57

```
57 Пустое тело функции.
```

<a id="sym-1752481"></a>

## boost::spirit::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/unused.hpp, строка 62 · function

```
Out & boost::spirit::operator <<(Out & out,detail::unused_only const &)
```

Границы Ctags · строки 62–65

```
64 Возвращает out
```

<a id="sym-1752482"></a>

## boost::spirit::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/unused.hpp, строка 68 · function

```
In & boost::spirit::operator >>(In & in,unused_type &)
```

Границы Ctags · строки 68–71

```
70 Возвращает in
```

<a id="sym-1752483"></a>

## boost::spirit::detail::utf8_put_encode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utf8.hpp, строка 28 · function

```
void boost::spirit::detail::utf8_put_encode(utf8_string & out,ucs4_char x)
```

AST · строки 28–53

```
31 Если (BOOST_UNLIKELY(x > 0x10FFFFul || (0xD7FFul < x && x < 0xE000ul)))
32   Записывает в x значение 0xFFFDul
35 Если (x < 0x80ul)
36   Вызывает out.push_back(static_cast<unsigned char>(x))
38 Иначе
38   Если (x < 0x800ul)
39     Вызывает out.push_back(static_cast<unsigned char>(0xC0ul + (x >> 6)))
40     Вызывает out.push_back(static_cast<unsigned char>(0x80ul + (x & 0x3Ful)))
42   Иначе
42     Если (x < 0x10000ul)
43       Вызывает out.push_back(static_cast<unsigned char>(0xE0ul + (x >> 12)))
44       Вызывает out.push_back(static_cast<unsigned char>(0x80ul + ((x >> 6) & 0x3Ful)))
45       Вызывает out.push_back(static_cast<unsigned char>(0x80ul + (x & 0x3Ful)))
47     Иначе
48       Вызывает out.push_back(static_cast<unsigned char>(0xF0ul + (x >> 18)))
49       Вызывает out.push_back(static_cast<unsigned char>(0x80ul + ((x >> 12) & 0x3Ful)))
50       Вызывает out.push_back(static_cast<unsigned char>(0x80ul + ((x >> 6) & 0x3Ful)))
51       Вызывает out.push_back(static_cast<unsigned char>(0x80ul + (x & 0x3Ful)))
```

<a id="sym-1752484"></a>

## boost::spirit::to_utf8

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utf8.hpp, строка 57 · function

```
utf8_string boost::spirit::to_utf8(Char value)
```

AST · строки 57–63

```
59 Объявляет — utf8_string result;
60 Операция — typedef typename make_unsigned<Char>::type UChar;
61 Вызывает detail::utf8_put_encode(result, static_cast<UChar>(value))
62 Возвращает result
```

<a id="sym-1752485"></a>

## boost::spirit::to_utf8

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utf8.hpp, строка 66 · function

```
utf8_string boost::spirit::to_utf8(Char const * str)
```

AST · строки 66–73

```
68 Объявляет — utf8_string result;
69 Операция — typedef typename make_unsigned<Char>::type UChar;
70 Цикл с условием — while (*str)
71   Вызывает detail::utf8_put_encode(result, static_cast<UChar>(*str++))
72 Возвращает result
```

<a id="sym-1752486"></a>

## boost::spirit::to_utf8

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utf8.hpp, строка 77 · function

```
utf8_string boost::spirit::to_utf8(std::basic_string<Char,Traits,Allocator> const & str)
```

AST · строки 77–85

```
79 Объявляет — utf8_string result;
80 Операция — typedef typename make_unsigned<Char>::type UChar;
81 Цикл — for (Char const* ptr = str.data(), * end = ptr + str.size(); ptr < end; ++ptr)
83   Вызывает detail::utf8_put_encode(result, static_cast<UChar>(*ptr))
84 Возвращает result
```

<a id="sym-1752487"></a>

## boost::spirit::to_utf8

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utf8.hpp, строка 89 · function

```
utf8_string boost::spirit::to_utf8(wchar_t value)
```

AST · строки 89–94

```
91 Объявляет — utf8_string result;
92 Вызывает detail::utf8_put_encode(result, static_cast<make_unsigned<wchar_t>::type>(value))
93 Возвращает result
```

<a id="sym-1752488"></a>

## boost::spirit::detail::decode_utf16

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utf8.hpp, строка 97 · function

```
ucs4_char boost::spirit::detail::decode_utf16(wchar_t const * & s)
```

AST · строки 97–115

```
99 Операция — typedef make_unsigned<wchar_t>::type uwchar_t;
101 Объявляет — uwchar_t x(*s);
102 Если (x < 0xD800ul || x > 0xDFFFul)
103   Возвращает x
106 Если (BOOST_UNLIKELY((x >> 10) != 0x36ul))
107   Возвращает 0xFFFDul
109 Объявляет — uwchar_t y(*++s);
111 Если (BOOST_UNLIKELY((y >> 10) != 0x37ul))
112   Возвращает 0xFFFDul
114 Возвращает ((x & 0x3FFul) << 10) + (y & 0x3FFul) + 0x10000ul
```

<a id="sym-1752489"></a>

## boost::spirit::to_utf8

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utf8.hpp, строка 118 · function

```
utf8_string boost::spirit::to_utf8(wchar_t const * str)
```

AST · строки 118–124

```
120 Объявляет — utf8_string result;
121 Цикл — for (ucs4_char c; (c = detail::decode_utf16(str)) != ucs4_char(); ++str)
122   Вызывает detail::utf8_put_encode(result, c)
123 Возвращает result
```

<a id="sym-1752490"></a>

## boost::spirit::to_utf8

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utf8.hpp, строка 128 · function

```
utf8_string boost::spirit::to_utf8(std::basic_string<wchar_t,Traits,Allocator> const & str)
```

AST · строки 128–131

```
130 Возвращает to_utf8(str.c_str())
```

<a id="sym-1752491"></a>

## boost::spirit::detail::list::free

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail1.hpp, строка 34 · prototype

```
void boost::spirit::detail::list::free()
```

[Разбор связанной реализации](symbols-1753.md#sym-1752542)

<a id="sym-1752492"></a>

## boost::spirit::detail::list::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail1.hpp, строка 35 · prototype

```
void boost::spirit::detail::list::copy(list const & other)
```

[Разбор связанной реализации](symbols-1753.md#sym-1752543)

<a id="sym-1752493"></a>

## boost::spirit::detail::list::default_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail1.hpp, строка 36 · prototype

```
void boost::spirit::detail::list::default_construct()
```

[Разбор связанной реализации](symbols-1753.md#sym-1752544)

<a id="sym-1752494"></a>

## boost::spirit::detail::list::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail1.hpp, строка 39 · prototype

```
void boost::spirit::detail::list::insert(T const & val,Iterator pos)
```

[Разбор связанной реализации](symbols-1753.md#sym-1752545)

<a id="sym-1752495"></a>

## boost::spirit::detail::list::push_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail1.hpp, строка 42 · prototype

```
void boost::spirit::detail::list::push_front(T const & val)
```

[Разбор связанной реализации](symbols-1753.md#sym-1752546)

<a id="sym-1752496"></a>

## boost::spirit::detail::list::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail1.hpp, строка 45 · prototype

```
void boost::spirit::detail::list::push_back(T const & val)
```

[Разбор связанной реализации](symbols-1753.md#sym-1752547)

<a id="sym-1752497"></a>

## boost::spirit::detail::list::pop_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail1.hpp, строка 47 · prototype

```
void boost::spirit::detail::list::pop_front()
```

[Разбор связанной реализации](symbols-1753.md#sym-1752548)

<a id="sym-1752498"></a>

## boost::spirit::detail::list::pop_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail1.hpp, строка 48 · prototype

```
void boost::spirit::detail::list::pop_back()
```

[Разбор связанной реализации](symbols-1753.md#sym-1752549)

<a id="sym-1752499"></a>

## boost::spirit::detail::list::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail1.hpp, строка 49 · prototype

```
node * boost::spirit::detail::list::erase(node * pos)
```

[Разбор связанной реализации](symbols-1753.md#sym-1752550)

<a id="sym-1752500"></a>

## boost::spirit::detail::fast_string::get_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail1.hpp, строка 123 · prototype

```
int boost::spirit::detail::fast_string::get_type() const
```

[Разбор связанной реализации](symbols-1753.md#sym-1752516)

<a id="sym-1752501"></a>

## boost::spirit::detail::fast_string::set_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail1.hpp, строка 124 · prototype

```
void boost::spirit::detail::fast_string::set_type(int t)
```

[Разбор связанной реализации](symbols-1753.md#sym-1752517)

<a id="sym-1752502"></a>

## boost::spirit::detail::fast_string::is_heap_allocated

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail1.hpp, строка 125 · prototype

```
bool boost::spirit::detail::fast_string::is_heap_allocated() const
```

[Разбор связанной реализации](symbols-1753.md#sym-1752520)

<a id="sym-1752503"></a>

## boost::spirit::detail::fast_string::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail1.hpp, строка 127 · prototype

```
std::size_t boost::spirit::detail::fast_string::size() const
```

[Разбор связанной реализации](symbols-1753.md#sym-1752521)

<a id="sym-1752504"></a>

## boost::spirit::detail::fast_string::str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail1.hpp, строка 128 · prototype

```
char const * boost::spirit::detail::fast_string::str() const
```

[Разбор связанной реализации](symbols-1753.md#sym-1752522)

<a id="sym-1752505"></a>

## boost::spirit::detail::fast_string::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail1.hpp, строка 131 · prototype

```
void boost::spirit::detail::fast_string::construct(Iterator f,Iterator l)
```

[Разбор связанной реализации](symbols-1753.md#sym-1752523)

<a id="sym-1752506"></a>

## boost::spirit::detail::fast_string::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail1.hpp, строка 133 · prototype

```
void boost::spirit::detail::fast_string::swap(fast_string & other)
```

[Разбор связанной реализации](symbols-1753.md#sym-1752524)

<a id="sym-1752507"></a>

## boost::spirit::detail::fast_string::free

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail1.hpp, строка 134 · prototype

```
void boost::spirit::detail::fast_string::free()
```

[Разбор связанной реализации](symbols-1753.md#sym-1752525)

<a id="sym-1752508"></a>

## boost::spirit::detail::fast_string::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail1.hpp, строка 135 · prototype

```
void boost::spirit::detail::fast_string::copy(fast_string const & other)
```

[Разбор связанной реализации](symbols-1753.md#sym-1752526)

<a id="sym-1752509"></a>

## boost::spirit::detail::fast_string::initialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail1.hpp, строка 136 · prototype

```
void boost::spirit::detail::fast_string::initialize()
```

[Разбор связанной реализации](symbols-1753.md#sym-1752527)

<a id="sym-1752510"></a>

## boost::spirit::detail::fast_string::info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail1.hpp, строка 138 · prototype

```
char & boost::spirit::detail::fast_string::info()
```

[Разбор связанной реализации](symbols-1753.md#sym-1752514)

<a id="sym-1752511"></a>

## boost::spirit::detail::fast_string::info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail1.hpp, строка 139 · prototype

```
char boost::spirit::detail::fast_string::info() const
```

[Разбор связанной реализации](symbols-1753.md#sym-1752515)

<a id="sym-1752512"></a>

## boost::spirit::detail::fast_string::tag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail1.hpp, строка 141 · prototype

```
short boost::spirit::detail::fast_string::tag() const
```

[Разбор связанной реализации](symbols-1753.md#sym-1752518)

<a id="sym-1752513"></a>

## boost::spirit::detail::fast_string::tag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail1.hpp, строка 142 · prototype

```
void boost::spirit::detail::fast_string::tag(short tag)
```

[Разбор связанной реализации](symbols-1753.md#sym-1752519)

<a id="sym-1752514"></a>

## boost::spirit::detail::fast_string::info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 29 · function

```
char & boost::spirit::detail::fast_string::info()
```

Возвращает результат индексирования buff значением small_string_size. Проверка допустимости индекса внутри оператора [] зависит от типа buff.

Границы Ctags · строки 29–32

```
31 Возвращает buff[small_string_size]
```

<a id="sym-1752515"></a>

## boost::spirit::detail::fast_string::info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 34 · function

```
char boost::spirit::detail::fast_string::info() const
```

Возвращает результат индексирования buff значением small_string_size. Проверка допустимости индекса внутри оператора [] зависит от типа buff.

AST · строки 34–37

```
36 Возвращает buff[small_string_size]
```

<a id="sym-1752516"></a>

## boost::spirit::detail::fast_string::get_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 39 · function

```
int boost::spirit::detail::fast_string::get_type() const
```

AST · строки 39–42

```
41 Возвращает info() >> 1
```

<a id="sym-1752517"></a>

## boost::spirit::detail::fast_string::set_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 44 · function

```
void boost::spirit::detail::fast_string::set_type(int t)
```

AST · строки 44–47

```
46 Записывает в info() значение (t << 1) | (info() & 1)
```

<a id="sym-1752518"></a>

## boost::spirit::detail::fast_string::tag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 49 · function

```
short boost::spirit::detail::fast_string::tag() const
```

AST · строки 49–54

```
51 Объявляет — boost::int16_t tmp;
52 Вызывает std::memcpy(&tmp, &buff[small_string_size-2], sizeof(tmp))
53 Возвращает tmp
```

<a id="sym-1752519"></a>

## boost::spirit::detail::fast_string::tag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 56 · function

```
void boost::spirit::detail::fast_string::tag(short tag)
```

AST · строки 56–60

```
58 Объявляет — boost::int16_t tmp = tag;
59 Вызывает std::memcpy(&buff[small_string_size-2], &tmp, sizeof(tmp))
```

<a id="sym-1752520"></a>

## boost::spirit::detail::fast_string::is_heap_allocated

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 62 · function

```
bool boost::spirit::detail::fast_string::is_heap_allocated() const
```

AST · строки 62–65

```
64 Возвращает info() & 1
```

<a id="sym-1752521"></a>

## boost::spirit::detail::fast_string::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 67 · function

```
std::size_t boost::spirit::detail::fast_string::size() const
```

AST · строки 67–73

```
69 Если (is_heap_allocated())
70   Возвращает heap.size
71 Иначе
72   Возвращает max_string_len - buff[max_string_len]
```

<a id="sym-1752522"></a>

## boost::spirit::detail::fast_string::str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 75 · function

```
char const * boost::spirit::detail::fast_string::str() const
```

AST · строки 75–81

```
77 Если (is_heap_allocated())
78   Возвращает heap.str
79 Иначе
80   Возвращает buff
```

<a id="sym-1752523"></a>

## boost::spirit::detail::fast_string::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 84 · function

```
void boost::spirit::detail::fast_string::construct(Iterator f,Iterator l)
```

AST · строки 84–109

```
86 Объявляет — std::size_t const size = static_cast<std::size_t>(l-f);
87 Объявляет — char* str;
88 Если (size < max_string_len)
92   Записывает в str значение buff
93   Записывает в buff[max_string_len] значение static_cast<char>(max_string_len - size)
94   Обновляет info() операцией &= с ~0x1
96 Иначе
99   Записывает в str значение new char[size + 1]
100   Записывает в heap.str значение str
101   Записывает в heap.size значение size
102   Обновляет info() операцией |= с 0x1
104 Цикл — for (std::size_t i = 0; i != size; ++i)
106   Записывает в *str++ значение *f++
108 Записывает в *str значение '\0'
```

<a id="sym-1752524"></a>

## boost::spirit::detail::fast_string::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 111 · function

```
void boost::spirit::detail::fast_string::swap(fast_string & other)
```

Передаёт управление std::swap с аргументами *this, other. Сам вызов записан как отдельная инструкция.

AST · строки 111–114

```
113 Вызывает std::swap(*this, other)
```

<a id="sym-1752525"></a>

## boost::spirit::detail::fast_string::free

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 116 · function

```
void boost::spirit::detail::fast_string::free()
```

AST · строки 116–122

```
118 Если (is_heap_allocated())
120   Операция — delete [] heap.str
```

<a id="sym-1752526"></a>

## boost::spirit::detail::fast_string::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 124 · function

```
void boost::spirit::detail::fast_string::copy(fast_string const & other)
```

AST · строки 124–127

```
126 Вызывает construct(other.str(), other.str() + other.size())
```

<a id="sym-1752527"></a>

## boost::spirit::detail::fast_string::initialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 129 · function

```
void boost::spirit::detail::fast_string::initialize()
```

AST · строки 129–133

```
131 Цикл — for (std::size_t i = 0; i != buff_size / (sizeof(long)/sizeof(char)); ++i)
132   Записывает в lbuff[i] значение 0
```

<a id="sym-1752528"></a>

## boost::spirit::detail::list::node::node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 138 · function

```
boost::spirit::detail::list::node::node(T const & val,node * next,node * prev)
```

AST · строки 138–139

```
139 Инициализирует — : val(val), next(next), prev(prev)
139 Пустое тело функции.
```

<a id="sym-1752529"></a>

## boost::spirit::detail::list::node::unlink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 141 · function

```
void boost::spirit::detail::list::node::unlink()
```

AST · строки 141–145

```
143 Записывает в prev->next значение next
144 Записывает в next->prev значение prev
```

<a id="sym-1752530"></a>

## boost::spirit::detail::list::node_iterator::node_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 161 · function

```
boost::spirit::detail::list::node_iterator::node_iterator()
```

AST · строки 161–162

```
162 Инициализирует — : node(0), prev(0)
162 Пустое тело функции.
```

<a id="sym-1752531"></a>

## boost::spirit::detail::list::node_iterator::node_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 164 · function

```
boost::spirit::detail::list::node_iterator::node_iterator(list::node * node,list::node * prev)
```

AST · строки 164–165

```
165 Инициализирует — : node(node), prev(prev)
165 Пустое тело функции.
```

<a id="sym-1752532"></a>

## boost::spirit::detail::list::node_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 173 · function

```
void boost::spirit::detail::list::node_iterator::increment()
```

AST · строки 173–180

```
175 Если (node != 0)
177   Записывает в prev значение node
178   Записывает в node значение node->next
```

<a id="sym-1752533"></a>

## boost::spirit::detail::list::node_iterator::decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 182 · function

```
void boost::spirit::detail::list::node_iterator::decrement()
```

AST · строки 182–189

```
184 Если (prev != 0)
186   Записывает в node значение prev
187   Записывает в prev значение prev->prev
```

<a id="sym-1752534"></a>

## boost::spirit::detail::list::node_iterator::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 191 · function

```
bool boost::spirit::detail::list::node_iterator::equal(node_iterator const & other) const
```

Результат определяет оператор == для левого операнда node и правого операнда other.node.

AST · строки 191–194

```
193 Возвращает node == other.node
```

<a id="sym-1752535"></a>

## boost::spirit::detail::list::node_iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 196 · function

```
node_iterator::reference boost::spirit::detail::list::node_iterator::dereference() const
```

AST · строки 196–199

```
198 Возвращает node->val
```

<a id="sym-1752536"></a>

## boost::spirit::detail::list::node_iterator::node_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 214 · function

```
boost::spirit::detail::list::node_iterator::node_iterator()
```

AST · строки 214–215

```
215 Инициализирует — : node(0), prev(0), curr(nil_node)
215 Пустое тело функции.
```

<a id="sym-1752537"></a>

## boost::spirit::detail::list::node_iterator::node_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 217 · function

```
boost::spirit::detail::list::node_iterator::node_iterator(list::node * node,list::node * prev)
```

AST · строки 217–218

```
218 Инициализирует — : node(node), prev(prev), curr(node ? node->val : nil_node)
218 Пустое тело функции.
```

<a id="sym-1752538"></a>

## boost::spirit::detail::list::node_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 226 · function

```
void boost::spirit::detail::list::node_iterator::increment()
```

AST · строки 226–234

```
228 Если (node != 0)
230   Записывает в prev значение node
231   Записывает в node значение node->next
232   Записывает в curr значение boost::ref(node ? node->val : nil_node)
```

<a id="sym-1752539"></a>

## boost::spirit::detail::list::node_iterator::decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 236 · function

```
void boost::spirit::detail::list::node_iterator::decrement()
```

AST · строки 236–244

```
238 Если (prev != 0)
240   Записывает в node значение prev
241   Записывает в prev значение prev->prev
242   Записывает в curr значение boost::ref(node ? node->val : nil_node)
```

<a id="sym-1752540"></a>

## boost::spirit::detail::list::node_iterator::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 246 · function

```
bool boost::spirit::detail::list::node_iterator::equal(node_iterator const & other) const
```

Результат определяет оператор == для левого операнда node и правого операнда other.node.

AST · строки 246–249

```
248 Возвращает node == other.node
```

<a id="sym-1752541"></a>

## boost::spirit::detail::list::node_iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 251 · function

```
node_iterator::reference boost::spirit::detail::list::node_iterator::dereference() const
```

AST · строки 251–254

```
253 Возвращает curr
```

<a id="sym-1752542"></a>

## boost::spirit::detail::list::free

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 266 · function

```
void boost::spirit::detail::list::free()
```

AST · строки 266–275

```
268 Объявляет — node* p = first;
269 Цикл с условием — while (p != 0)
271   Объявляет — node* next = p->next;
272   Операция — delete p
273   Записывает в p значение next
```

<a id="sym-1752543"></a>

## boost::spirit::detail::list::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 277 · function

```
void boost::spirit::detail::list::copy(list const & other)
```

AST · строки 277–285

```
279 Объявляет — node* p = other.first;
280 Цикл с условием — while (p != 0)
282   Вызывает push_back(p->val)
283   Записывает в p значение p->next
```

<a id="sym-1752544"></a>

## boost::spirit::detail::list::default_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 287 · function

```
void boost::spirit::detail::list::default_construct()
```

AST · строки 287–291

```
289 Записывает в first значение last = 0
290 Записывает в size значение 0
```

<a id="sym-1752545"></a>

## boost::spirit::detail::list::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 294 · function

```
void boost::spirit::detail::list::insert(T const & val,Iterator pos)
```

AST · строки 294–312

```
296 Если (!pos.node)
298   Вызывает push_back(val)
299   Завершает вызов без значения
302 Объявляет — detail::list::node* new_node = new detail::list::node(val, pos.node, pos.node->prev);
305 Если (pos.node->prev)
306   Записывает в pos.node->prev->next значение new_node
307 Иначе
308   Записывает в first значение new_node
310 Записывает в pos.node->prev значение new_node
311 Операция — ++size
```

<a id="sym-1752546"></a>

## boost::spirit::detail::list::push_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 315 · function

```
void boost::spirit::detail::list::push_front(T const & val)
```

AST · строки 315–331

```
317 Объявляет — detail::list::node* new_node;
318 Если (first == 0)
320   Записывает в new_node значение new detail::list::node(val, 0, 0)
321   Записывает в first значение last = new_node
322   Операция — ++size
324 Иначе
326   Записывает в new_node значение new detail::list::node(val, first, first->prev)
327   Записывает в first->prev значение new_node
328   Записывает в first значение new_node
329   Операция — ++size
```

<a id="sym-1752547"></a>

## boost::spirit::detail::list::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 334 · function

```
void boost::spirit::detail::list::push_back(T const & val)
```

AST · строки 334–345

```
336 Если (last == 0)
337   Вызывает push_front(val)
338 Иначе
339   Объявляет — detail::list::node* new_node = new detail::list::node(val, last->next, last);
341   Записывает в last->next значение new_node
342   Записывает в last значение new_node
343   Операция — ++size
```

<a id="sym-1752548"></a>

## boost::spirit::detail::list::pop_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 347 · function

```
void boost::spirit::detail::list::pop_front()
```

AST · строки 347–364

```
349 Вызывает BOOST_ASSERT(size != 0)
350 Если (first == last)
352   Операция — delete first
353   Записывает в size значение 0
354   Записывает в first значение last = 0
356 Иначе
358   Объявляет — node* np = first;
359   Записывает в first значение first->next
360   Записывает в first->prev значение 0
361   Операция — delete np
362   Операция — --size
```

<a id="sym-1752549"></a>

## boost::spirit::detail::list::pop_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 366 · function

```
void boost::spirit::detail::list::pop_back()
```

AST · строки 366–383

```
368 Вызывает BOOST_ASSERT(size != 0)
369 Если (first == last)
371   Операция — delete first
372   Записывает в size значение 0
373   Записывает в first значение last = 0
375 Иначе
377   Объявляет — node* np = last;
378   Записывает в last значение last->prev
379   Записывает в last->next значение 0
380   Операция — delete np
381   Операция — --size
```

<a id="sym-1752550"></a>

## boost::spirit::detail::list::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 385 · function

```
list::node * boost::spirit::detail::list::erase(node * pos)
```

AST · строки 385–406

```
387 Вызывает BOOST_ASSERT(pos != 0)
388 Если (pos == first)
390   Вызывает pop_front()
391   Возвращает first
393 Иначе
393   Если (pos == last)
395     Вызывает pop_back()
396     Возвращает 0
398   Иначе
400     Операция — node* next(pos->next)
401     Вызывает pos->unlink()
402     Операция — delete pos
403     Операция — --size
404     Возвращает next
```

<a id="sym-1752551"></a>

## boost::spirit::detail::bind_impl::bind_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 416 · function

```
boost::spirit::detail::bind_impl::bind_impl(F f,X & x)
```

AST · строки 416–416

```
416 Инициализирует — : x(x), f(f)
416 Пустое тело функции.
```

<a id="sym-1752552"></a>

## boost::spirit::detail::bind_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 419 · function

```
F::result_type boost::spirit::detail::bind_impl::operator ()(Y & y) const
```

Возвращает результат f с аргументами x, y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 419–422

```
421 Возвращает f(x, y)
```

<a id="sym-1752553"></a>

## boost::spirit::detail::bind_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 425 · function

```
F::result_type boost::spirit::detail::bind_impl::operator ()(Y const & y) const
```

Возвращает результат f с аргументами x, y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 425–428

```
427 Возвращает f(x, y)
```

<a id="sym-1752554"></a>

## boost::spirit::detail::bind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 432 · function

```
bind_impl<F,X const> boost::spirit::detail::bind(F f,X const & x)
```

AST · строки 432–435

```
434 Возвращает bind_impl<F, X const>(f, x)
```

<a id="sym-1752555"></a>

## boost::spirit::detail::bind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 438 · function

```
bind_impl<F,X> boost::spirit::detail::bind(F f,X & x)
```

AST · строки 438–441

```
440 Возвращает bind_impl<F, X>(f, x)
```

<a id="sym-1752556"></a>

## boost::spirit::detail::visit_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 448 · function

```
F::result_type boost::spirit::detail::visit_impl::apply(UTreeX & x,F f)
```

AST · строки 448–508

```
450 Операция — typedef typename boost::mpl::if_<boost::is_const<UTreeX>, typename UTreeX::const_iterator, typename UTreeX::iterator>::type iterator;
456 Операция — typedef boost::iterator_range<iterator> list_range;
457 Операция — typedef utree_type type;
459 Выбор ветви — switch (x.get_type())
461   Ветка default
462     Вызывает BOOST_THROW_EXCEPTION( bad_type_exception("corrupt utree type", x.get_type()))
464     Выходит из ближайшего цикла или switch — break;
466   Ветка type::invalid_type
467     Возвращает f(invalid)
469   Ветка type::nil_type
470     Возвращает f(nil)
472   Ветка type::bool_type
473     Возвращает f(x.b)
475   Ветка type::int_type
476     Возвращает f(x.i)
478   Ветка type::double_type
479     Возвращает f(x.d)
481   Ветка type::list_type
482     Возвращает f(list_range(iterator(x.l.first, 0), iterator(0, x.l.last)))
484   Ветка type::range_type
485     Возвращает f(list_range(iterator(x.r.first, 0), iterator(0, x.r.last)))
487   Ветка type::string_type
488     Возвращает f(utf8_string_range_type(x.s.str(), x.s.size()))
490   Ветка type::string_range_type
491     Возвращает f(utf8_string_range_type(x.sr.first, x.sr.last))
493   Ветка type::symbol_type
494     Возвращает f(utf8_symbol_range_type(x.s.str(), x.s.size()))
496   Ветка type::binary_type
497     Возвращает f(binary_range_type(x.s.str(), x.s.size()))
499   Ветка type::reference_type
500     Возвращает apply(*x.p, f)
502   Ветка type::any_type
503     Возвращает f(any_ptr(x.v.p, x.v.i))
505   Ветка type::function_type
506     Возвращает f(*x.pf)
```

<a id="sym-1752557"></a>

## boost::spirit::detail::visit_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 512 · function

```
F::result_type boost::spirit::detail::visit_impl::apply(UTreeX & x,UTreeY & y,F f)
```

AST · строки 512–581

```
514 Операция — typedef typename boost::mpl::if_<boost::is_const<UTreeX>, typename UTreeX::const_iterator, typename UTreeX::iterator>::type iterator;
520 Операция — typedef boost::iterator_range<iterator> list_range;
521 Операция — typedef utree_type type;
523 Выбор ветви — switch (x.get_type())
525   Ветка default
526     Вызывает BOOST_THROW_EXCEPTION( bad_type_exception("corrupt utree type", x.get_type()))
528     Выходит из ближайшего цикла или switch — break;
530   Ветка type::invalid_type
531     Возвращает visit_impl::apply(y, detail::bind(f, invalid))
533   Ветка type::nil_type
534     Возвращает visit_impl::apply(y, detail::bind(f, nil))
536   Ветка type::bool_type
537     Возвращает visit_impl::apply(y, detail::bind(f, x.b))
539   Ветка type::int_type
540     Возвращает visit_impl::apply(y, detail::bind(f, x.i))
542   Ветка type::double_type
543     Возвращает visit_impl::apply(y, detail::bind(f, x.d))
545   Ветка type::list_type
546     Возвращает visit_impl::apply( y, detail::bind<F, list_range>(f, list_range(iterator(x.l.first, 0), iterator(0, x.l.last))))
550   Ветка type::range_type
551     Возвращает visit_impl::apply( y, detail::bind<F, list_range>(f, list_range(iterator(x.r.first, 0), iterator(0, x.r.last))))
555   Ветка type::string_type
556     Возвращает visit_impl::apply(y, detail::bind( f, utf8_string_range_type(x.s.str(), x.s.size())))
559   Ветка type::string_range_type
560     Возвращает visit_impl::apply(y, detail::bind( f, utf8_string_range_type(x.sr.first, x.sr.last)))
563   Ветка type::symbol_type
564     Возвращает visit_impl::apply(y, detail::bind( f, utf8_symbol_range_type(x.s.str(), x.s.size())))
567   Ветка type::binary_type
568     Возвращает visit_impl::apply(y, detail::bind( f, binary_range_type(x.s.str(), x.s.size())))
571   Ветка type::reference_type
572     Возвращает apply(*x.p, y, f)
574   Ветка type::any_type
575     Возвращает visit_impl::apply( y, detail::bind(f, any_ptr(x.v.p, x.v.i)))
578   Ветка type::function_type
579     Возвращает visit_impl::apply(y, detail::bind(f, *x.pf))
```

<a id="sym-1752558"></a>

## boost::spirit::detail::index_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 586 · function

```
utree & boost::spirit::detail::index_impl::apply(utree & ut,std::size_t i)
```

Границы Ctags · строки 586–602

```
588 Выбор ветви — switch (ut.get_type())
590   Ветка utree_type::reference_type
591     Возвращает apply(ut.deref(), i)
592   Ветка utree_type::range_type
593     Возвращает apply(ut.r.first, i)
594   Ветка utree_type::list_type
595     Возвращает apply(ut.l.first, i)
596   Ветка default
597     Вызывает BOOST_THROW_EXCEPTION( bad_type_exception ("index operation performed on non-list utree type", ut.get_type()))
```

<a id="sym-1752559"></a>

## boost::spirit::detail::index_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 604 · function

```
utree const & boost::spirit::detail::index_impl::apply(utree const & ut,std::size_t i)
```

Границы Ctags · строки 604–620

```
606 Выбор ветви — switch (ut.get_type())
608   Ветка utree_type::reference_type
609     Возвращает apply(ut.deref(), i)
610   Ветка utree_type::range_type
611     Возвращает apply(ut.r.first, i)
612   Ветка utree_type::list_type
613     Возвращает apply(ut.l.first, i)
614   Ветка default
615     Вызывает BOOST_THROW_EXCEPTION( bad_type_exception ("index operation performed on non-list utree type", ut.get_type()))
```

<a id="sym-1752560"></a>

## boost::spirit::detail::index_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 622 · function

```
utree & boost::spirit::detail::index_impl::apply(list::node * node,std::size_t i)
```

Границы Ctags · строки 622–627

```
624 Цикл — for (; i > 0; --i)
625   Записывает в node значение node->next
626 Возвращает node->val
```

<a id="sym-1752561"></a>

## boost::spirit::detail::index_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 629 · function

```
utree const & boost::spirit::detail::index_impl::apply(list::node const * node,std::size_t i)
```

Границы Ctags · строки 629–634

```
631 Цикл — for (; i > 0; --i)
632   Записывает в node значение node->next
633 Возвращает node->val
```

<a id="sym-1752562"></a>

## boost::spirit::stored_function::stored_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 641 · function

```
boost::spirit::stored_function::stored_function(F f)
```

AST · строки 641–644

```
642 Инициализирует — : f(f)
643 Пустое тело функции.
```

<a id="sym-1752563"></a>

## boost::spirit::stored_function::~stored_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 647 · function

```
boost::spirit::stored_function::~stored_function()
```

AST · строки 647–649

```
648 Пустое тело функции.
```

<a id="sym-1752564"></a>

## boost::spirit::stored_function::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 652 · function

```
utree boost::spirit::stored_function::operator ()(utree const & env) const
```

Возвращает результат f с аргументами env. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 652–655

```
654 Возвращает f(env)
```

<a id="sym-1752565"></a>

## boost::spirit::stored_function::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 658 · function

```
utree boost::spirit::stored_function::operator ()(utree & env) const
```

Возвращает результат f с аргументами env. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 658–661

```
660 Возвращает f(env)
```

<a id="sym-1752566"></a>

## boost::spirit::stored_function::clone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 665 · function

```
function_base * boost::spirit::stored_function::clone() const
```

AST · строки 665–668

```
667 Возвращает new stored_function<F>(f)
```

<a id="sym-1752567"></a>

## boost::spirit::referenced_function::referenced_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 671 · function

```
boost::spirit::referenced_function::referenced_function(F & f)
```

AST · строки 671–674

```
672 Инициализирует — : f(f)
673 Пустое тело функции.
```

<a id="sym-1752568"></a>

## boost::spirit::referenced_function::~referenced_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 677 · function

```
boost::spirit::referenced_function::~referenced_function()
```

AST · строки 677–679

```
678 Пустое тело функции.
```

<a id="sym-1752569"></a>

## boost::spirit::referenced_function::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 682 · function

```
utree boost::spirit::referenced_function::operator ()(utree const & env) const
```

Возвращает результат f с аргументами env. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 682–685

```
684 Возвращает f(env)
```

<a id="sym-1752570"></a>

## boost::spirit::referenced_function::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 688 · function

```
utree boost::spirit::referenced_function::operator ()(utree & env) const
```

Возвращает результат f с аргументами env. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 688–691

```
690 Возвращает f(env)
```

<a id="sym-1752571"></a>

## boost::spirit::referenced_function::clone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 695 · function

```
function_base * boost::spirit::referenced_function::clone() const
```

AST · строки 695–698

```
697 Возвращает new referenced_function<F>(f)
```

<a id="sym-1752572"></a>

## boost::spirit::utree::utree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 700 · function

```
boost::spirit::utree::utree(utree::invalid_type)
```

AST · строки 700–704

```
702 Вызывает s.initialize()
703 Вызывает set_type(type::invalid_type)
```

<a id="sym-1752573"></a>

## boost::spirit::utree::utree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 706 · function

```
boost::spirit::utree::utree(utree::nil_type)
```

AST · строки 706–710

```
708 Вызывает s.initialize()
709 Вызывает set_type(type::nil_type)
```

<a id="sym-1752574"></a>

## boost::spirit::utree::utree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 712 · function

```
boost::spirit::utree::utree(bool b_)
```

AST · строки 712–717

```
714 Вызывает s.initialize()
715 Записывает в b значение b_
716 Вызывает set_type(type::bool_type)
```

<a id="sym-1752575"></a>

## boost::spirit::utree::utree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 719 · function

```
boost::spirit::utree::utree(char c)
```

AST · строки 719–725

```
721 Вызывает s.initialize()
723 Вызывает s.construct(&c, &c+1)
724 Вызывает set_type(type::string_type)
```

<a id="sym-1752576"></a>

## boost::spirit::utree::utree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 727 · function

```
boost::spirit::utree::utree(unsigned int i_)
```

AST · строки 727–732

```
729 Вызывает s.initialize()
730 Записывает в i значение i_
731 Вызывает set_type(type::int_type)
```

<a id="sym-1752577"></a>

## boost::spirit::utree::utree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 734 · function

```
boost::spirit::utree::utree(int i_)
```

AST · строки 734–739

```
736 Вызывает s.initialize()
737 Записывает в i значение i_
738 Вызывает set_type(type::int_type)
```

<a id="sym-1752578"></a>

## boost::spirit::utree::utree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 741 · function

```
boost::spirit::utree::utree(double d_)
```

AST · строки 741–746

```
743 Вызывает s.initialize()
744 Записывает в d значение d_
745 Вызывает set_type(type::double_type)
```

<a id="sym-1752579"></a>

## boost::spirit::utree::utree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 748 · function

```
boost::spirit::utree::utree(char const * str)
```

AST · строки 748–753

```
750 Вызывает s.initialize()
751 Вызывает s.construct(str, str + strlen(str))
752 Вызывает set_type(type::string_type)
```

<a id="sym-1752580"></a>

## boost::spirit::utree::utree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 755 · function

```
boost::spirit::utree::utree(char const * str,std::size_t len)
```

AST · строки 755–760

```
757 Вызывает s.initialize()
758 Вызывает s.construct(str, str + len)
759 Вызывает set_type(type::string_type)
```

<a id="sym-1752581"></a>

## boost::spirit::utree::utree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 762 · function

```
boost::spirit::utree::utree(std::string const & str)
```

AST · строки 762–767

```
764 Вызывает s.initialize()
765 Вызывает s.construct(str.begin(), str.end())
766 Вызывает set_type(type::string_type)
```

<a id="sym-1752582"></a>

## boost::spirit::utree::utree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 770 · function

```
boost::spirit::utree::utree(basic_string<Base,type_> const & bin)
```

AST · строки 770–775

```
772 Вызывает s.initialize()
773 Вызывает s.construct(bin.begin(), bin.end())
774 Вызывает set_type(type_)
```

<a id="sym-1752583"></a>

## boost::spirit::utree::utree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 777 · function

```
boost::spirit::utree::utree(boost::reference_wrapper<utree> ref)
```

AST · строки 777–782

```
779 Вызывает s.initialize()
780 Записывает в p значение ref.get_pointer()
781 Вызывает set_type(type::reference_type)
```

<a id="sym-1752584"></a>

## boost::spirit::utree::utree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 784 · function

```
boost::spirit::utree::utree(any_ptr const & p)
```

AST · строки 784–790

```
786 Вызывает s.initialize()
787 Записывает в v.p значение p.p
788 Записывает в v.i значение p.i
789 Вызывает set_type(type::any_type)
```

<a id="sym-1752585"></a>

## boost::spirit::utree::utree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 792 · function

```
boost::spirit::utree::utree(function_base const & pf_)
```

AST · строки 792–797

```
794 Вызывает s.initialize()
795 Записывает в pf значение pf_.clone()
796 Вызывает set_type(type::function_type)
```

<a id="sym-1752586"></a>

## boost::spirit::utree::utree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 799 · function

```
boost::spirit::utree::utree(function_base * pf_)
```

AST · строки 799–804

```
801 Вызывает s.initialize()
802 Записывает в pf значение pf_
803 Вызывает set_type(type::function_type)
```

<a id="sym-1752587"></a>

## boost::spirit::utree::utree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 807 · function

```
boost::spirit::utree::utree(boost::iterator_range<Iter> r)
```

AST · строки 807–812

```
809 Вызывает s.initialize()
811 Вызывает assign(r.begin(), r.end())
```

<a id="sym-1752588"></a>

## boost::spirit::utree::utree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 814 · function

```
boost::spirit::utree::utree(range r,shallow_tag)
```

AST · строки 814–820

```
816 Вызывает s.initialize()
817 Записывает в this->r.first значение r.begin().node
818 Записывает в this->r.last значение r.end().prev
819 Вызывает set_type(type::range_type)
```

<a id="sym-1752589"></a>

## boost::spirit::utree::utree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 822 · function

```
boost::spirit::utree::utree(const_range r,shallow_tag)
```

AST · строки 822–828

```
824 Вызывает s.initialize()
825 Записывает в this->r.first значение r.begin().node
826 Записывает в this->r.last значение r.end().prev
827 Вызывает set_type(type::range_type)
```

<a id="sym-1752590"></a>

## boost::spirit::utree::utree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 830 · function

```
boost::spirit::utree::utree(utf8_string_range_type const & str,shallow_tag)
```

AST · строки 830–836

```
832 Вызывает s.initialize()
833 Записывает в this->sr.first значение str.begin()
834 Записывает в this->sr.last значение str.end()
835 Вызывает set_type(type::string_range_type)
```

<a id="sym-1752591"></a>

## boost::spirit::utree::utree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 838 · function

```
boost::spirit::utree::utree(utree const & other)
```

AST · строки 838–842

```
840 Вызывает s.initialize()
841 Вызывает copy(other)
```

<a id="sym-1752592"></a>

## boost::spirit::utree::~utree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 844 · function

```
boost::spirit::utree::~utree()
```

Передаёт управление free без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 844–847

```
846 Вызывает free()
```

<a id="sym-1752593"></a>

## boost::spirit::utree::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 849 · function

```
utree & boost::spirit::utree::operator =(utree const & other)
```

Границы Ctags · строки 849–857

```
851 Если (this != &other)
853   Вызывает free()
854   Вызывает copy(other)
856 Возвращает *this
```

<a id="sym-1752594"></a>

## boost::spirit::utree::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 859 · function

```
utree & boost::spirit::utree::operator =(nil_type)
```

Границы Ctags · строки 859–864

```
861 Вызывает free()
862 Вызывает set_type(type::nil_type)
863 Возвращает *this
```

<a id="sym-1752595"></a>

## boost::spirit::utree::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 866 · function

```
utree & boost::spirit::utree::operator =(bool b_)
```

Границы Ctags · строки 866–872

```
868 Вызывает free()
869 Записывает в b значение b_
870 Вызывает set_type(type::bool_type)
871 Возвращает *this
```

<a id="sym-1752596"></a>

## boost::spirit::utree::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 874 · function

```
utree & boost::spirit::utree::operator =(char c)
```

Границы Ctags · строки 874–881

```
877 Вызывает free()
878 Вызывает s.construct(&c, &c+1)
879 Вызывает set_type(type::string_type)
880 Возвращает *this
```

<a id="sym-1752597"></a>

## boost::spirit::utree::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 883 · function

```
utree & boost::spirit::utree::operator =(unsigned int i_)
```

Границы Ctags · строки 883–889

```
885 Вызывает free()
886 Записывает в i значение i_
887 Вызывает set_type(type::int_type)
888 Возвращает *this
```

<a id="sym-1752598"></a>

## boost::spirit::utree::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 891 · function

```
utree & boost::spirit::utree::operator =(int i_)
```

Границы Ctags · строки 891–897

```
893 Вызывает free()
894 Записывает в i значение i_
895 Вызывает set_type(type::int_type)
896 Возвращает *this
```

<a id="sym-1752599"></a>

## boost::spirit::utree::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 899 · function

```
utree & boost::spirit::utree::operator =(double d_)
```

Границы Ctags · строки 899–905

```
901 Вызывает free()
902 Записывает в d значение d_
903 Вызывает set_type(type::double_type)
904 Возвращает *this
```

<a id="sym-1752600"></a>

## boost::spirit::utree::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 907 · function

```
utree & boost::spirit::utree::operator =(char const * s_)
```

Границы Ctags · строки 907–913

```
909 Вызывает free()
910 Вызывает s.construct(s_, s_ + strlen(s_))
911 Вызывает set_type(type::string_type)
912 Возвращает *this
```

<a id="sym-1752601"></a>

## boost::spirit::utree::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 915 · function

```
utree & boost::spirit::utree::operator =(std::string const & s_)
```

Границы Ctags · строки 915–921

```
917 Вызывает free()
918 Вызывает s.construct(s_.begin(), s_.end())
919 Вызывает set_type(type::string_type)
920 Возвращает *this
```

<a id="sym-1752602"></a>

## boost::spirit::utree::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 924 · function

```
utree & boost::spirit::utree::operator =(basic_string<Base,type_> const & bin)
```

Границы Ctags · строки 924–930

```
926 Вызывает free()
927 Вызывает s.construct(bin.begin(), bin.end())
928 Вызывает set_type(type_)
929 Возвращает *this
```

<a id="sym-1752603"></a>

## boost::spirit::utree::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 932 · function

```
utree & boost::spirit::utree::operator =(boost::reference_wrapper<utree> ref)
```

Границы Ctags · строки 932–938

```
934 Вызывает free()
935 Записывает в p значение ref.get_pointer()
936 Вызывает set_type(type::reference_type)
937 Возвращает *this
```

<a id="sym-1752604"></a>

## boost::spirit::utree::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 940 · function

```
utree & boost::spirit::utree::operator =(any_ptr const & p_)
```

Границы Ctags · строки 940–947

```
942 Вызывает free()
943 Записывает в v.p значение p_.p
944 Записывает в v.i значение p_.i
945 Вызывает set_type(type::any_type)
946 Возвращает *this
```

<a id="sym-1752605"></a>

## boost::spirit::utree::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 949 · function

```
utree & boost::spirit::utree::operator =(function_base const & pf_)
```

Границы Ctags · строки 949–955

```
951 Вызывает free()
952 Записывает в pf значение pf_.clone()
953 Вызывает set_type(type::function_type)
954 Возвращает *this
```

<a id="sym-1752606"></a>

## boost::spirit::utree::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 957 · function

```
utree & boost::spirit::utree::operator =(function_base * pf_)
```

Границы Ctags · строки 957–963

```
959 Вызывает free()
960 Записывает в pf значение pf_
961 Вызывает set_type(type::function_type)
962 Возвращает *this
```

<a id="sym-1752607"></a>

## boost::spirit::utree::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 966 · function

```
utree & boost::spirit::utree::operator =(boost::iterator_range<Iter> r)
```

Границы Ctags · строки 966–971

```
968 Вызывает free()
969 Вызывает assign(r.begin(), r.end())
970 Возвращает *this
```

<a id="sym-1752608"></a>

## boost::spirit::utree::visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 975 · function

```
boost::result_of<F (utree const &)>::type boost::spirit::utree::visit(utree const & x,F f)
```

AST · строки 975–978

```
977 Возвращает detail::visit_impl<utree const>::apply(x, f)
```

<a id="sym-1752609"></a>

## boost::spirit::utree::visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 982 · function

```
boost::result_of<F (utree &)>::type boost::spirit::utree::visit(utree & x,F f)
```

AST · строки 982–985

```
984 Возвращает detail::visit_impl<utree>::apply(x, f)
```

<a id="sym-1752610"></a>

## boost::spirit::utree::visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 989 · function

```
boost::result_of<F (utree const &,utree const &)>::type boost::spirit::utree::visit(utree const & x,utree const & y,F f)
```

AST · строки 989–992

```
991 Возвращает detail::visit_impl<utree const, utree const>::apply(x, y, f)
```

<a id="sym-1752611"></a>

## boost::spirit::utree::visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 996 · function

```
boost::result_of<F (utree const &,utree &)>::type boost::spirit::utree::visit(utree const & x,utree & y,F f)
```

AST · строки 996–999

```
998 Возвращает detail::visit_impl<utree const, utree>::apply(x, y, f)
```

<a id="sym-1752612"></a>

## boost::spirit::utree::visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 1003 · function

```
boost::result_of<F (utree &,utree const &)>::type boost::spirit::utree::visit(utree & x,utree const & y,F f)
```

AST · строки 1003–1006

```
1005 Возвращает detail::visit_impl<utree, utree const>::apply(x, y, f)
```

<a id="sym-1752613"></a>

## boost::spirit::utree::visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 1010 · function

```
boost::result_of<F (utree &,utree &)>::type boost::spirit::utree::visit(utree & x,utree & y,F f)
```

AST · строки 1010–1013

```
1012 Возвращает detail::visit_impl<utree, utree>::apply(x, y, f)
```

<a id="sym-1752614"></a>

## boost::spirit::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 1015 · function

```
utree::reference boost::spirit::get(utree::reference ut,utree::size_type i)
```

Возвращает результат detail::index_impl::apply с аргументами ut, i. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1015–1016

```
1016 Возвращает detail::index_impl::apply(ut, i)
```

<a id="sym-1752615"></a>

## boost::spirit::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 1019 · function

```
utree::const_reference boost::spirit::get(utree::const_reference ut,utree::size_type i)
```

Возвращает результат detail::index_impl::apply с аргументами ut, i. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1019–1020

```
1020 Возвращает detail::index_impl::apply(ut, i)
```

<a id="sym-1752616"></a>

## boost::spirit::utree::push_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 1023 · function

```
void boost::spirit::utree::push_front(T const & val)
```

AST · строки 1023–1030

```
1025 Если (get_type() == type::reference_type)
1026   Возвращает p->push_front(val)
1028 Вызывает ensure_list_type("push_front()")
1029 Вызывает l.push_front(val)
```

<a id="sym-1752617"></a>

## boost::spirit::utree::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 1033 · function

```
void boost::spirit::utree::push_back(T const & val)
```

AST · строки 1033–1040

```
1035 Если (get_type() == type::reference_type)
1036   Возвращает p->push_back(val)
1038 Вызывает ensure_list_type("push_back()")
1039 Вызывает l.push_back(val)
```

<a id="sym-1752618"></a>

## boost::spirit::utree::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 1043 · function

```
utree::iterator boost::spirit::utree::insert(iterator pos,T const & val)
```

AST · строки 1043–1056

```
1045 Если (get_type() == type::reference_type)
1046   Возвращает p->insert(pos, val)
1048 Вызывает ensure_list_type("insert()")
1049 Если (!pos.node)
1051   Вызывает l.push_back(val)
1052   Возвращает utree::iterator(l.last, l.last->prev)
1054 Вызывает l.insert(val, pos)
1055 Возвращает utree::iterator(pos.node->prev, pos.node->prev->prev)
```

<a id="sym-1752619"></a>

## boost::spirit::utree::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 1059 · function

```
void boost::spirit::utree::insert(iterator pos,std::size_t n,T const & val)
```

AST · строки 1059–1067

```
1061 Если (get_type() == type::reference_type)
1062   Возвращает p->insert(pos, n, val)
1064 Вызывает ensure_list_type("insert()")
1065 Цикл — for (std::size_t i = 0; i != n; ++i)
1066   Вызывает insert(pos, val)
```

<a id="sym-1752620"></a>

## boost::spirit::utree::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 1070 · function

```
void boost::spirit::utree::insert(iterator pos,Iterator first,Iterator last)
```

AST · строки 1070–1078

```
1072 Если (get_type() == type::reference_type)
1073   Возвращает p->insert(pos, first, last)
1075 Вызывает ensure_list_type("insert()")
1076 Цикл с условием — while (first != last)
1077   Вызывает insert(pos, *first++)
```

<a id="sym-1752621"></a>

## boost::spirit::utree::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 1081 · function

```
void boost::spirit::utree::assign(Iterator first,Iterator last)
```

AST · строки 1081–1094

```
1083 Если (get_type() == type::reference_type)
1084   Возвращает p->assign(first, last)
1086 Вызывает clear()
1087 Вызывает set_type(type::list_type)
1089 Цикл с условием — while (first != last)
1091   Вызывает push_back(*first)
1092   Операция — ++first
```

<a id="sym-1752622"></a>

## boost::spirit::utree::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 1096 · function

```
void boost::spirit::utree::clear()
```

AST · строки 1096–1104

```
1098 Если (get_type() == type::reference_type)
1099   Возвращает p->clear()
1102 Вызывает free()
1103 Вызывает set_type(type::invalid_type)
```

<a id="sym-1752623"></a>

## boost::spirit::utree::pop_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 1106 · function

```
void boost::spirit::utree::pop_front()
```

AST · строки 1106–1117

```
1108 Если (get_type() == type::reference_type)
1109   Возвращает p->pop_front()
1110 Если (get_type() != type::list_type)
1111   Вызывает BOOST_THROW_EXCEPTION( bad_type_exception ("pop_front() called on non-list utree type", get_type()))
1116 Вызывает l.pop_front()
```

<a id="sym-1752624"></a>

## boost::spirit::utree::pop_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 1119 · function

```
void boost::spirit::utree::pop_back()
```

AST · строки 1119–1130

```
1121 Если (get_type() == type::reference_type)
1122   Возвращает p->pop_back()
1123 Если (get_type() != type::list_type)
1124   Вызывает BOOST_THROW_EXCEPTION( bad_type_exception ("pop_back() called on non-list utree type", get_type()))
1129 Вызывает l.pop_back()
```

<a id="sym-1752625"></a>

## boost::spirit::utree::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 1132 · function

```
utree::iterator boost::spirit::utree::erase(iterator pos)
```

AST · строки 1132–1144

```
1134 Если (get_type() == type::reference_type)
1135   Возвращает p->erase(pos)
1136 Если (get_type() != type::list_type)
1137   Вызывает BOOST_THROW_EXCEPTION( bad_type_exception ("erase() called on non-list utree type", get_type()))
1142 Объявляет — detail::list::node* np = l.erase(pos.node);
1143 Возвращает iterator(np, np?np->prev:l.last)
```

<a id="sym-1752626"></a>

## boost::spirit::utree::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 1146 · function

```
utree::iterator boost::spirit::utree::erase(iterator first,iterator last)
```

AST · строки 1146–1159

```
1148 Если (get_type() == type::reference_type)
1149   Возвращает p->erase(first, last)
1151 Если (get_type() != type::list_type)
1152   Вызывает BOOST_THROW_EXCEPTION( bad_type_exception ("erase() called on non-list utree type", get_type()))
1156 Цикл с условием — while (first != last)
1157   Вызывает erase(first++)
1158 Возвращает last
```

<a id="sym-1752627"></a>

## boost::spirit::utree::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 1161 · function

```
utree::iterator boost::spirit::utree::begin()
```

AST · строки 1161–1171

```
1163 Если (get_type() == type::reference_type)
1164   Возвращает p->begin()
1165 Иначе
1165   Если (get_type() == type::range_type)
1166     Возвращает iterator(r.first, 0)
1169 Вызывает ensure_list_type("begin()")
1170 Возвращает iterator(l.first, 0)
```

<a id="sym-1752628"></a>

## boost::spirit::utree::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 1173 · function

```
utree::iterator boost::spirit::utree::end()
```

AST · строки 1173–1183

```
1175 Если (get_type() == type::reference_type)
1176   Возвращает p->end()
1177 Иначе
1177   Если (get_type() == type::range_type)
1178     Возвращает iterator(0, r.first)
1181 Вызывает ensure_list_type("end()")
1182 Возвращает iterator(0, l.last)
```

<a id="sym-1752629"></a>

## boost::spirit::utree::ref_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 1185 · function

```
utree::ref_iterator boost::spirit::utree::ref_begin()
```

AST · строки 1185–1195

```
1187 Если (get_type() == type::reference_type)
1188   Возвращает p->ref_begin()
1189 Иначе
1189   Если (get_type() == type::range_type)
1190     Возвращает ref_iterator(r.first, 0)
1193 Вызывает ensure_list_type("ref_begin()")
1194 Возвращает ref_iterator(l.first, 0)
```

<a id="sym-1752630"></a>

## boost::spirit::utree::ref_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 1197 · function

```
utree::ref_iterator boost::spirit::utree::ref_end()
```

AST · строки 1197–1207

```
1199 Если (get_type() == type::reference_type)
1200   Возвращает p->ref_end()
1201 Иначе
1201   Если (get_type() == type::range_type)
1202     Возвращает ref_iterator(0, r.first)
1205 Вызывает ensure_list_type("ref_end()")
1206 Возвращает ref_iterator(0, l.last)
```

<a id="sym-1752631"></a>

## boost::spirit::utree::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 1209 · function

```
utree::const_iterator boost::spirit::utree::begin() const
```

AST · строки 1209–1224

```
1211 Если (get_type() == type::reference_type)
1212   Возвращает ((utree const*)p)->begin()
1213 Если (get_type() == type::range_type)
1214   Возвращает const_iterator(r.first, 0)
1217 Если (get_type() != type::list_type)
1218   Вызывает BOOST_THROW_EXCEPTION( bad_type_exception ("begin() called on non-list utree type", get_type()))
1223 Возвращает const_iterator(l.first, 0)
```

<a id="sym-1752632"></a>

## boost::spirit::utree::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 1226 · function

```
utree::const_iterator boost::spirit::utree::end() const
```

AST · строки 1226–1241

```
1228 Если (get_type() == type::reference_type)
1229   Возвращает ((utree const*)p)->end()
1230 Если (get_type() == type::range_type)
1231   Возвращает const_iterator(0, r.first)
1234 Если (get_type() != type::list_type)
1235   Вызывает BOOST_THROW_EXCEPTION( bad_type_exception ("end() called on non-list utree type", get_type()))
1240 Возвращает const_iterator(0, l.last)
```

<a id="sym-1752633"></a>

## boost::spirit::utree::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 1243 · function

```
bool boost::spirit::utree::empty() const
```

AST · строки 1243–1255

```
1245 Объявляет — type::info t = get_type();
1246 Если (t == type::reference_type)
1247   Возвращает ((utree const*)p)->empty()
1249 Если (t == type::range_type)
1250   Возвращает r.first == 0
1251 Если (t == type::list_type)
1252   Возвращает l.size == 0
1254 Возвращает t == type::nil_type || t == type::invalid_type
```

<a id="sym-1752634"></a>

## boost::spirit::utree::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 1257 · function

```
std::size_t boost::spirit::utree::size() const
```

AST · строки 1257–1298

```
1259 Объявляет — type::info t = get_type();
1260 Если (t == type::reference_type)
1261   Возвращает ((utree const*)p)->size()
1263 Если (t == type::range_type)
1267   Объявляет — std::size_t size = 0;
1268   Объявляет — detail::list::node* n = r.first;
1269   Цикл с условием — while (n)
1271     Записывает в n значение n->next
1272     Операция — ++size
1274   Возвращает size
1276 Если (t == type::list_type)
1277   Возвращает l.size
1279 Если (t == type::string_type)
1280   Возвращает s.size()
1282 Если (t == type::symbol_type)
1283   Возвращает s.size()
1285 Если (t == type::binary_type)
1286   Возвращает s.size()
1288 Если (t == type::string_range_type)
1289   Возвращает sr.last - sr.first
1291 Если (t != type::nil_type)
1292   Вызывает BOOST_THROW_EXCEPTION( bad_type_exception ("size() called on non-list and non-string utree type", get_type()))
1297 Возвращает 0
```

<a id="sym-1752635"></a>

## boost::spirit::utree::which

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 1300 · function

```
utree_type::info boost::spirit::utree::which() const
```

Возвращает результат get_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1300–1303

```
1302 Возвращает get_type()
```

<a id="sym-1752636"></a>

## boost::spirit::utree::front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 1305 · function

```
utree & boost::spirit::utree::front()
```

Границы Ctags · строки 1305–1327

```
1307 Если (get_type() == type::reference_type)
1308   Возвращает p->front()
1309 Если (get_type() == type::range_type)
1311   Если (!r.first)
1312     Вызывает BOOST_THROW_EXCEPTION( empty_exception("front() called on empty utree range"))
1314   Возвращает r.first->val
1318 Если (get_type() != type::list_type)
1319   Вызывает BOOST_THROW_EXCEPTION( bad_type_exception ("front() called on non-list utree type", get_type()))
1322 Иначе
1322   Если (!l.first)
1323     Вызывает BOOST_THROW_EXCEPTION( empty_exception("front() called on empty utree list"))
1326 Возвращает l.first->val
```

<a id="sym-1752637"></a>

## boost::spirit::utree::back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 1329 · function

```
utree & boost::spirit::utree::back()
```

Границы Ctags · строки 1329–1351

```
1331 Если (get_type() == type::reference_type)
1332   Возвращает p->back()
1333 Если (get_type() == type::range_type)
1335   Если (!r.last)
1336     Вызывает BOOST_THROW_EXCEPTION( empty_exception("back() called on empty utree range"))
1338   Возвращает r.last->val
1342 Если (get_type() != type::list_type)
1343   Вызывает BOOST_THROW_EXCEPTION( bad_type_exception ("back() called on non-list utree type", get_type()))
1346 Иначе
1346   Если (!l.last)
1347     Вызывает BOOST_THROW_EXCEPTION( empty_exception("back() called on empty utree list"))
1350 Возвращает l.last->val
```

<a id="sym-1752638"></a>

## boost::spirit::utree::front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 1353 · function

```
utree const & boost::spirit::utree::front() const
```

Границы Ctags · строки 1353–1375

```
1355 Если (get_type() == type::reference_type)
1356   Возвращает ((utree const*)p)->front()
1357 Если (get_type() == type::range_type)
1359   Если (!r.first)
1360     Вызывает BOOST_THROW_EXCEPTION( empty_exception("front() called on empty utree range"))
1362   Возвращает r.first->val
1366 Если (get_type() != type::list_type)
1367   Вызывает BOOST_THROW_EXCEPTION( bad_type_exception ("front() called on non-list utree type", get_type()))
1370 Иначе
1370   Если (!l.first)
1371     Вызывает BOOST_THROW_EXCEPTION( empty_exception("front() called on empty utree list"))
1374 Возвращает l.first->val
```

<a id="sym-1752639"></a>

## boost::spirit::utree::back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 1377 · function

```
utree const & boost::spirit::utree::back() const
```

Границы Ctags · строки 1377–1399

```
1379 Если (get_type() == type::reference_type)
1380   Возвращает ((utree const*)p)->back()
1381 Если (get_type() == type::range_type)
1383   Если (!r.last)
1384     Вызывает BOOST_THROW_EXCEPTION( empty_exception("back() called on empty utree range"))
1386   Возвращает r.last->val
1390 Если (get_type() != type::list_type)
1391   Вызывает BOOST_THROW_EXCEPTION( bad_type_exception ("back() called on non-list utree type", get_type()))
1394 Иначе
1394   Если (!l.last)
1395     Вызывает BOOST_THROW_EXCEPTION( empty_exception("back() called on empty utree list"))
1398 Возвращает l.last->val
```

<a id="sym-1752640"></a>

## boost::spirit::utree::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 1401 · function

```
void boost::spirit::utree::swap(utree & other)
```

Передаёт управление s.swap с аргументами other.s. Сам вызов записан как отдельная инструкция.

AST · строки 1401–1404

```
1403 Вызывает s.swap(other.s)
```

<a id="sym-1752641"></a>

## boost::spirit::utree::get_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 1406 · function

```
utree::type::info boost::spirit::utree::get_type() const
```

AST · строки 1406–1410

```
1409 Возвращает static_cast<utree::type::info>(s.get_type())
```

<a id="sym-1752642"></a>

## boost::spirit::utree::set_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 1412 · function

```
void boost::spirit::utree::set_type(type::info t)
```

Передаёт управление s.set_type с аргументами t. Сам вызов записан как отдельная инструкция.

AST · строки 1412–1416

```
1415 Вызывает s.set_type(t)
```

<a id="sym-1752643"></a>

## boost::spirit::utree::ensure_list_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 1418 · function

```
void boost::spirit::utree::ensure_list_type(char const * failed_in)
```

AST · строки 1418–1432

```
1420 Объявляет — type::info t = get_type();
1421 Если (t == type::invalid_type)
1423   Вызывает set_type(type::list_type)
1424   Вызывает l.default_construct()
1426 Иначе
1426   Если (get_type() != type::list_type)
1428     Объявляет — std::string msg = failed_in;
1429     Обновляет msg операцией += с "called on non-list and non-invalid utree type"
1430     Вызывает BOOST_THROW_EXCEPTION(bad_type_exception(msg.c_str(), get_type()))
```

<a id="sym-1752644"></a>

## boost::spirit::utree::free

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 1434 · function

```
void boost::spirit::utree::free()
```

AST · строки 1434–1453

```
1436 Выбор ветви — switch (get_type())
1438   Ветка type::binary_type
1439   Ветка type::symbol_type
1440   Ветка type::string_type
1441     Вызывает s.free()
1442     Выходит из ближайшего цикла или switch — break;
1443   Ветка type::list_type
1444     Вызывает l.free()
1445     Выходит из ближайшего цикла или switch — break;
1446   Ветка type::function_type
1447     Операция — delete pf
1448     Выходит из ближайшего цикла или switch — break;
1449   Ветка default
1450     Выходит из ближайшего цикла или switch — break;
1451 Операция — ;
1452 Вызывает s.initialize()
```

<a id="sym-1752645"></a>

## boost::spirit::utree::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 1455 · function

```
void boost::spirit::utree::copy(utree const & other)
```

AST · строки 1455–1511

```
1457 Вызывает set_type(other.get_type())
1458 Выбор ветви — switch (other.get_type())
1460   Ветка default
1461     Вызывает BOOST_THROW_EXCEPTION( bad_type_exception("corrupt utree type", other.get_type()))
1463     Выходит из ближайшего цикла или switch — break;
1464   Ветка type::invalid_type
1465   Ветка type::nil_type
1466     Вызывает s.tag(other.s.tag())
1467     Выходит из ближайшего цикла или switch — break;
1468   Ветка type::bool_type
1469     Записывает в b значение other.b
1470     Вызывает s.tag(other.s.tag())
1471     Выходит из ближайшего цикла или switch — break;
1472   Ветка type::int_type
1473     Записывает в i значение other.i
1474     Вызывает s.tag(other.s.tag())
1475     Выходит из ближайшего цикла или switch — break;
1476   Ветка type::double_type
1477     Записывает в d значение other.d
1478     Вызывает s.tag(other.s.tag())
1479     Выходит из ближайшего цикла или switch — break;
1480   Ветка type::reference_type
1481     Записывает в p значение other.p
1482     Вызывает s.tag(other.s.tag())
1483     Выходит из ближайшего цикла или switch — break;
1484   Ветка type::any_type
1485     Записывает в v значение other.v
1486     Вызывает s.tag(other.s.tag())
1487     Выходит из ближайшего цикла или switch — break;
1488   Ветка type::range_type
1489     Записывает в r значение other.r
1490     Вызывает s.tag(other.s.tag())
1491     Выходит из ближайшего цикла или switch — break;
1492   Ветка type::string_range_type
1493     Записывает в sr значение other.sr
1494     Вызывает s.tag(other.s.tag())
1495     Выходит из ближайшего цикла или switch — break;
1496   Ветка type::function_type
1497     Записывает в pf значение other.pf->clone()
1498     Вызывает s.tag(other.s.tag())
1499     Выходит из ближайшего цикла или switch — break;
1500   Ветка type::string_type
1501   Ветка type::symbol_type
1502   Ветка type::binary_type
1503     Вызывает s.copy(other.s)
1504     Вызывает s.tag(other.s.tag())
1505     Выходит из ближайшего цикла или switch — break;
1506   Ветка type::list_type
1507     Вызывает l.copy(other.l)
1508     Вызывает s.tag(other.s.tag())
1509     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1752646"></a>

## boost::spirit::utree_cast::dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 1529 · function

```
To boost::spirit::utree_cast::dispatch(From const & val,boost::mpl::true_) const
```

Возвращает результат To с аргументами val. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1529–1532

```
1531 Возвращает To(val)
```

<a id="sym-1752647"></a>

## boost::spirit::utree_cast::dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 1535 · function

```
BOOST_NORETURN To boost::spirit::utree_cast::dispatch(From const &,boost::mpl::false_) const
```

AST с фрагментами · строки 1535–1540

```
1538 Выбрасывает исключение — throw std::bad_cast();
1539 Объявляет — BOOST_UNREACHABLE_RETURN(To())
```

<a id="sym-1752648"></a>

## boost::spirit::utree_cast::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 1543 · function

```
To boost::spirit::utree_cast::operator ()(From const & val) const
```

AST · строки 1543–1552

```
1547 Операция — typedef typename boost::mpl::eval_if< is_iterator_range<To> , boost::is_same<From, To>, boost::is_convertible<From, To> >::type is_convertible;
1551 Возвращает dispatch(val, is_convertible())
```

<a id="sym-1752649"></a>

## boost::spirit::utree_cast::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 1561 · function

```
BOOST_NORETURN T * boost::spirit::utree_cast::operator ()(From const &) const
```

AST с фрагментами · строки 1561–1566

```
1564 Выбрасывает исключение — throw std::bad_cast();
1565 Вызывает BOOST_UNREACHABLE_RETURN(NULL)
```

<a id="sym-1752650"></a>

## boost::spirit::utree_cast::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 1568 · function

```
T * boost::spirit::utree_cast::operator ()(any_ptr const & p) const
```

AST · строки 1568–1571

```
1570 Возвращает p.get<T*>()
```

<a id="sym-1752651"></a>

## boost::spirit::utree::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 1575 · function

```
T boost::spirit::utree::get() const
```

AST · строки 1575–1578

```
1577 Возвращает utree::visit(*this, utree_cast<T>())
```

<a id="sym-1752652"></a>

## boost::spirit::utree::deref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 1580 · function

```
utree & boost::spirit::utree::deref()
```

Границы Ctags · строки 1580–1583

```
1582 Возвращает (get_type() == type::reference_type) ? *p : *this
```

<a id="sym-1752653"></a>

## boost::spirit::utree::deref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 1585 · function

```
utree const & boost::spirit::utree::deref() const
```

Границы Ctags · строки 1585–1588

```
1587 Возвращает (get_type() == type::reference_type) ? *p : *this
```

<a id="sym-1752654"></a>

## boost::spirit::utree::tag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 1590 · function

```
short boost::spirit::utree::tag() const
```

Возвращает результат s.tag без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1590–1593

```
1592 Возвращает s.tag()
```

<a id="sym-1752655"></a>

## boost::spirit::utree::tag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 1595 · function

```
void boost::spirit::utree::tag(short tag)
```

Передаёт управление s.tag с аргументами tag. Сам вызов записан как отдельная инструкция.

AST · строки 1595–1598

```
1597 Вызывает s.tag(tag)
```

<a id="sym-1752656"></a>

## boost::spirit::utree::eval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 1600 · function

```
utree boost::spirit::utree::eval(utree const & env) const
```

AST · строки 1600–1610

```
1602 Если (get_type() == type::reference_type)
1603   Возвращает deref().eval(env)
1605 Если (get_type() != type::function_type)
1606   Вызывает BOOST_THROW_EXCEPTION( bad_type_exception( "eval() called on non-function utree type", get_type()))
1609 Возвращает (*pf)(env)
```

<a id="sym-1752657"></a>

## boost::spirit::utree::eval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 1612 · function

```
utree boost::spirit::utree::eval(utree & env) const
```

AST · строки 1612–1622

```
1614 Если (get_type() == type::reference_type)
1615   Возвращает deref().eval(env)
1617 Если (get_type() != type::function_type)
1618   Вызывает BOOST_THROW_EXCEPTION( bad_type_exception( "eval() called on non-function utree type", get_type()))
1621 Возвращает (*pf)(env)
```

<a id="sym-1752658"></a>

## boost::spirit::utree::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 1624 · function

```
utree boost::spirit::utree::operator () (utree const & env) const
```

Возвращает результат eval с аргументами env. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1624–1627

```
1626 Возвращает eval(env)
```

<a id="sym-1752659"></a>

## boost::spirit::utree::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/detail/utree_detail2.hpp, строка 1629 · function

```
utree boost::spirit::utree::operator () (utree & env) const
```

Возвращает результат eval с аргументами env. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1629–1632

```
1631 Возвращает eval(env)
```

<a id="sym-1752660"></a>

## boost::spirit::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/operators.hpp, строка 32 · prototype

```
bool boost::spirit::operator ==(utree const & a,utree const & b)
```

[Разбор связанной реализации](symbols-1753.md#sym-1752732)

Комментарий исходника

```
Relational operators
```

<a id="sym-1752661"></a>

## boost::spirit::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/operators.hpp, строка 33 · prototype

```
bool boost::spirit::operator <(utree const & a,utree const & b)
```

[Разбор связанной реализации](symbols-1753.md#sym-1752733)

<a id="sym-1752662"></a>

## boost::spirit::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/operators.hpp, строка 34 · prototype

```
bool boost::spirit::operator !=(utree const & a,utree const & b)
```

[Разбор связанной реализации](symbols-1753.md#sym-1752734)

<a id="sym-1752663"></a>

## boost::spirit::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/operators.hpp, строка 35 · prototype

```
bool boost::spirit::operator >(utree const & a,utree const & b)
```

[Разбор связанной реализации](symbols-1753.md#sym-1752735)

<a id="sym-1752664"></a>

## boost::spirit::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/operators.hpp, строка 36 · prototype

```
bool boost::spirit::operator <=(utree const & a,utree const & b)
```

[Разбор связанной реализации](symbols-1753.md#sym-1752736)

<a id="sym-1752665"></a>

## boost::spirit::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/operators.hpp, строка 37 · prototype

```
bool boost::spirit::operator >=(utree const & a,utree const & b)
```

[Разбор связанной реализации](symbols-1753.md#sym-1752737)

<a id="sym-1752666"></a>

## boost::spirit::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/operators.hpp, строка 41 · prototype

```
std::ostream & boost::spirit::operator <<(std::ostream & out,utree const & x)
```

[Разбор связанной реализации](symbols-1753.md#sym-1752738)

Комментарий исходника

```
output
```

<a id="sym-1752667"></a>

## boost::spirit::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/operators.hpp, строка 42 · prototype

```
std::ostream & boost::spirit::operator <<(std::ostream & out,utree::invalid_type const & x)
```

[Разбор связанной реализации](symbols-1753.md#sym-1752739)

<a id="sym-1752668"></a>

## boost::spirit::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/operators.hpp, строка 43 · prototype

```
std::ostream & boost::spirit::operator <<(std::ostream & out,utree::nil_type const & x)
```

[Разбор связанной реализации](symbols-1753.md#sym-1752740)

<a id="sym-1752669"></a>

## boost::spirit::operator &&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/operators.hpp, строка 47 · prototype

```
utree boost::spirit::operator &&(utree const & a,utree const & b)
```

[Разбор связанной реализации](symbols-1753.md#sym-1752742)

Комментарий исходника

```
Logical operators
```

<a id="sym-1752670"></a>

## boost::spirit::operator ||

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/operators.hpp, строка 48 · prototype

```
utree boost::spirit::operator ||(utree const & a,utree const & b)
```

[Разбор связанной реализации](symbols-1753.md#sym-1752743)

<a id="sym-1752671"></a>

## boost::spirit::operator !

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/operators.hpp, строка 49 · prototype

```
utree boost::spirit::operator !(utree const & a)
```

[Разбор связанной реализации](symbols-1753.md#sym-1752744)

<a id="sym-1752672"></a>

## boost::spirit::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/operators.hpp, строка 52 · prototype

```
utree boost::spirit::operator +(utree const & a,utree const & b)
```

[Разбор связанной реализации](symbols-1753.md#sym-1752745)

Комментарий исходника

```
Arithmetic operators
```

<a id="sym-1752673"></a>

## boost::spirit::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/operators.hpp, строка 53 · prototype

```
utree boost::spirit::operator -(utree const & a,utree const & b)
```

[Разбор связанной реализации](symbols-1753.md#sym-1752746)

<a id="sym-1752674"></a>

## boost::spirit::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/operators.hpp, строка 54 · prototype

```
utree boost::spirit::operator *(utree const & a,utree const & b)
```

[Разбор связанной реализации](symbols-1753.md#sym-1752747)

<a id="sym-1752675"></a>

## boost::spirit::operator /

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/operators.hpp, строка 55 · prototype

```
utree boost::spirit::operator /(utree const & a,utree const & b)
```

[Разбор связанной реализации](symbols-1753.md#sym-1752748)

<a id="sym-1752676"></a>

## boost::spirit::operator %

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/operators.hpp, строка 56 · prototype

```
utree boost::spirit::operator %(utree const & a,utree const & b)
```

[Разбор связанной реализации](symbols-1753.md#sym-1752749)

<a id="sym-1752677"></a>

## boost::spirit::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/operators.hpp, строка 57 · prototype

```
utree boost::spirit::operator -(utree const & a)
```

[Разбор связанной реализации](symbols-1753.md#sym-1752750)

<a id="sym-1752678"></a>

## boost::spirit::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/operators.hpp, строка 60 · prototype

```
utree boost::spirit::operator &(utree const & a,utree const & b)
```

[Разбор связанной реализации](symbols-1753.md#sym-1752751)

Комментарий исходника

```
Bitwise operators
```

<a id="sym-1752679"></a>

## boost::spirit::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/operators.hpp, строка 61 · prototype

```
utree boost::spirit::operator |(utree const & a,utree const & b)
```

[Разбор связанной реализации](symbols-1753.md#sym-1752752)

<a id="sym-1752680"></a>

## boost::spirit::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/operators.hpp, строка 62 · prototype

```
utree boost::spirit::operator ^(utree const & a,utree const & b)
```

[Разбор связанной реализации](symbols-1753.md#sym-1752753)

<a id="sym-1752681"></a>

## boost::spirit::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/operators.hpp, строка 63 · prototype

```
utree boost::spirit::operator <<(utree const & a,utree const & b)
```

[Разбор связанной реализации](symbols-1753.md#sym-1752754)

<a id="sym-1752682"></a>

## boost::spirit::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/operators.hpp, строка 64 · prototype

```
utree boost::spirit::operator >>(utree const & a,utree const & b)
```

[Разбор связанной реализации](symbols-1753.md#sym-1752755)

<a id="sym-1752683"></a>

## boost::spirit::operator ~

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/operators.hpp, строка 65 · prototype

```
utree boost::spirit::operator ~(utree const & a)
```

[Разбор связанной реализации](symbols-1753.md#sym-1752756)

<a id="sym-1752684"></a>

## boost::spirit::utree_is_equal::dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/operators.hpp, строка 73 · function

```
bool boost::spirit::utree_is_equal::dispatch(const A &,const B &,boost::mpl::false_) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 73–76

```
75 Возвращает false
```

<a id="sym-1752685"></a>

## boost::spirit::utree_is_equal::dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/operators.hpp, строка 79 · function

```
bool boost::spirit::utree_is_equal::dispatch(const A & a,const B & b,boost::mpl::true_) const
```

Результат определяет оператор == для левого операнда a и правого операнда b.

AST · строки 79–82

```
81 Возвращает a == b
```

<a id="sym-1752686"></a>

## boost::spirit::utree_is_equal::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/operators.hpp, строка 85 · function

```
bool boost::spirit::utree_is_equal::operator ()(const A & a,const B & b) const
```

AST · строки 85–91

```
87 Возвращает dispatch(a, b, boost::mpl::and_< boost::is_arithmetic<A>, boost::is_arithmetic<B> >())
```

<a id="sym-1752687"></a>

## boost::spirit::utree_is_equal::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/operators.hpp, строка 94 · function

```
bool boost::spirit::utree_is_equal::operator ()(const T & a,const T & b) const
```

Результат определяет оператор == для левого операнда a и правого операнда b.

AST · строки 94–98

```
97 Возвращает a == b
```

<a id="sym-1752688"></a>

## boost::spirit::utree_is_equal::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/operators.hpp, строка 101 · function

```
bool boost::spirit::utree_is_equal::operator ()(basic_string<Base,type_> const & a,basic_string<Base,type_> const & b) const
```

AST · строки 101–106

```
105 Возвращает static_cast<Base const&>(a) == static_cast<Base const&>(b)
```

<a id="sym-1752689"></a>

## boost::spirit::utree_is_equal::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/operators.hpp, строка 108 · function

```
bool boost::spirit::utree_is_equal::operator ()(utree::invalid_type,utree::invalid_type) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 108–111

```
110 Возвращает true
```

<a id="sym-1752690"></a>

## boost::spirit::utree_is_equal::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/operators.hpp, строка 113 · function

```
bool boost::spirit::utree_is_equal::operator ()(utree::nil_type,utree::nil_type) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 113–116

```
115 Возвращает true
```

<a id="sym-1752691"></a>

## boost::spirit::utree_is_equal::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/operators.hpp, строка 118 · function

```
bool boost::spirit::utree_is_equal::operator ()(function_base const &,function_base const &) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 118–121

```
120 Возвращает false
```

<a id="sym-1752692"></a>

## boost::spirit::utree_is_less_than::dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/operators.hpp, строка 129 · function

```
bool boost::spirit::utree_is_less_than::dispatch(const A &,const B &,boost::mpl::false_) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 129–132

```
131 Возвращает false
```

<a id="sym-1752693"></a>

## boost::spirit::utree_is_less_than::dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/operators.hpp, строка 135 · function

```
bool boost::spirit::utree_is_less_than::dispatch(const A & a,const B & b,boost::mpl::true_) const
```

Результат определяет оператор < для левого операнда a и правого операнда b.

AST · строки 135–138

```
137 Возвращает a < b
```

<a id="sym-1752694"></a>

## boost::spirit::utree_is_less_than::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/operators.hpp, строка 141 · function

```
bool boost::spirit::utree_is_less_than::operator ()(const A & a,const B & b) const
```

AST · строки 141–147

```
143 Возвращает dispatch(a, b, boost::mpl::and_< boost::is_arithmetic<A>, boost::is_arithmetic<B> >())
```

<a id="sym-1752695"></a>

## boost::spirit::utree_is_less_than::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/operators.hpp, строка 150 · function

```
bool boost::spirit::utree_is_less_than::operator ()(const T & a,const T & b) const
```

Результат определяет оператор < для левого операнда a и правого операнда b.

AST · строки 150–154

```
153 Возвращает a < b
```

<a id="sym-1752696"></a>

## boost::spirit::utree_is_less_than::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/operators.hpp, строка 157 · function

```
bool boost::spirit::utree_is_less_than::operator ()(basic_string<Base,type_> const & a,basic_string<Base,type_> const & b) const
```

AST · строки 157–162

```
161 Возвращает static_cast<Base const&>(a) < static_cast<Base const&>(b)
```

<a id="sym-1752697"></a>

## boost::spirit::utree_is_less_than::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/operators.hpp, строка 164 · function

```
bool boost::spirit::utree_is_less_than::operator ()(utree::invalid_type,utree::invalid_type) const
```

AST с фрагментами · строки 164–170

```
166 Вызывает BOOST_THROW_EXCEPTION(bad_type_exception ("no less-than comparison for this utree type", utree_type::invalid_type))
169 Вызывает BOOST_UNREACHABLE_RETURN(false)
```

<a id="sym-1752698"></a>

## boost::spirit::utree_is_less_than::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/operators.hpp, строка 172 · function

```
bool boost::spirit::utree_is_less_than::operator ()(utree::nil_type,utree::nil_type) const
```

AST с фрагментами · строки 172–178

```
174 Вызывает BOOST_THROW_EXCEPTION(bad_type_exception ("no less-than comparison for this utree type", utree_type::nil_type))
177 Вызывает BOOST_UNREACHABLE_RETURN(false)
```

<a id="sym-1752699"></a>

## boost::spirit::utree_is_less_than::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/operators.hpp, строка 180 · function

```
bool boost::spirit::utree_is_less_than::operator ()(any_ptr const &,any_ptr const &) const
```

AST с фрагментами · строки 180–186

```
182 Вызывает BOOST_THROW_EXCEPTION(bad_type_exception ("no less-than comparison for this utree type", utree_type::any_type))
185 Вызывает BOOST_UNREACHABLE_RETURN(false)
```

<a id="sym-1752700"></a>

## boost::spirit::utree_is_less_than::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/operators.hpp, строка 188 · function

```
bool boost::spirit::utree_is_less_than::operator ()(function_base const &,function_base const &) const
```

AST с фрагментами · строки 188–194

```
190 Вызывает BOOST_THROW_EXCEPTION(bad_type_exception ("no less-than comparison for this utree type", utree_type::function_type))
193 Вызывает BOOST_UNREACHABLE_RETURN(false)
```

<a id="sym-1752701"></a>

## boost::spirit::utree_print::utree_print

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/operators.hpp, строка 203 · function

```
boost::spirit::utree_print::utree_print(std::ostream & out)
```

AST · строки 203–203

```
203 Инициализирует — : out(out)
203 Пустое тело функции.
```

<a id="sym-1752702"></a>

## boost::spirit::utree_print::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/operators.hpp, строка 205 · function

```
void boost::spirit::utree_print::operator ()(utree::invalid_type) const
```

AST · строки 205–208

```
207 Операция — out << "<invalid> "
```

<a id="sym-1752703"></a>

## boost::spirit::utree_print::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/operators.hpp, строка 210 · function

```
void boost::spirit::utree_print::operator ()(utree::nil_type) const
```

AST · строки 210–213

```
212 Операция — out << "<nil> "
```

<a id="sym-1752704"></a>

## boost::spirit::utree_print::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/operators.hpp, строка 216 · function

```
void boost::spirit::utree_print::operator ()(T val) const
```

AST · строки 216–219

```
218 Операция — out << val << ' '
```

<a id="sym-1752705"></a>

## boost::spirit::utree_print::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/operators.hpp, строка 221 · function

```
void boost::spirit::utree_print::operator ()(bool b) const
```

AST · строки 221–224

```
223 Операция — out << (b ? "true" : "false") << ' '
```

<a id="sym-1752706"></a>

## boost::spirit::utree_print::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/operators.hpp, строка 226 · function

```
void boost::spirit::utree_print::operator ()(binary_range_type const & b) const
```

AST · строки 226–237

```
228 Объявляет — boost::io::ios_all_saver saver(out);
229 Операция — out << "#"
230 Вызывает out.width(2)
231 Вызывает out.fill('0')
233 Операция — typedef binary_range_type::const_iterator iterator;
234 Цикл — for (iterator i = b.begin(); i != b.end(); ++i)
235   Операция — out << std::hex << int((unsigned char)*i)
236 Операция — out << "# "
```

<a id="sym-1752707"></a>

## boost::spirit::utree_print::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/operators.hpp, строка 239 · function

```
void boost::spirit::utree_print::operator ()(utf8_string_range_type const & str) const
```

AST · строки 239–247

```
241 Операция — typedef utf8_string_range_type::const_iterator iterator;
242 Объявляет — iterator i = str.begin();
243 Операция — out << '"'
244 Цикл — for (; i != str.end(); ++i)
245   Операция — out << *i
246 Операция — out << "\" "
```

<a id="sym-1752708"></a>

## boost::spirit::utree_print::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/operators.hpp, строка 249 · function

```
void boost::spirit::utree_print::operator ()(utf8_symbol_range_type const & str) const
```

AST · строки 249–256

```
251 Операция — typedef utf8_symbol_range_type::const_iterator iterator;
252 Объявляет — iterator i = str.begin();
253 Цикл — for (; i != str.end(); ++i)
254   Операция — out << *i
255 Операция — out << ' '
```

<a id="sym-1752709"></a>

## boost::spirit::utree_print::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/operators.hpp, строка 259 · function

```
void boost::spirit::utree_print::operator ()(boost::iterator_range<Iterator> const & range) const
```

AST · строки 259–268

```
261 Операция — typedef typename boost::iterator_range<Iterator>::const_iterator iterator;
262 Вызывает (*this)('(')
263 Цикл — for (iterator i = range.begin(); i != range.end(); ++i)
265   Вызывает boost::spirit::utree::visit(*i, *this)
267 Вызывает (*this)(')')
```

<a id="sym-1752710"></a>

## boost::spirit::utree_print::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/operators.hpp, строка 270 · function

```
void boost::spirit::utree_print::operator ()(any_ptr const &) const
```

AST · строки 270–273

```
272 Возвращает (*this)("<pointer>")
```

<a id="sym-1752711"></a>

## boost::spirit::utree_print::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/operators.hpp, строка 275 · function

```
void boost::spirit::utree_print::operator ()(function_base const &) const
```

AST · строки 275–278

```
277 Возвращает (*this)("<function>")
```

<a id="sym-1752712"></a>

## boost::spirit::logical_function::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/operators.hpp, строка 291 · function

```
utree boost::spirit::logical_function::operator ()(A const & a,B const & b) const
```

AST · строки 291–296

```
293 Возвращает dispatch(a, b , boost::is_arithmetic<A>() , boost::is_arithmetic<B>())
```

<a id="sym-1752713"></a>

## boost::spirit::logical_function::dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/operators.hpp, строка 300 · function

```
utree boost::spirit::logical_function::dispatch(A const & a,B const & b,mpl::true_,mpl::true_) const
```

Возвращает результат Base::eval с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 300–303

```
302 Возвращает Base::eval(a, b)
```

<a id="sym-1752714"></a>

## boost::spirit::logical_function::dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/operators.hpp, строка 307 · function

```
utree boost::spirit::logical_function::dispatch(A const &,B const & b,mpl::false_,mpl::true_) const
```

Возвращает результат Base::eval с аргументами true, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 307–310

```
309 Возвращает Base::eval(true, b)
```

<a id="sym-1752715"></a>

## boost::spirit::logical_function::dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/operators.hpp, строка 314 · function

```
utree boost::spirit::logical_function::dispatch(A const & a,B const &,mpl::true_,mpl::false_) const
```

Возвращает результат Base::eval с аргументами a, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 314–317

```
316 Возвращает Base::eval(a, true)
```

<a id="sym-1752716"></a>

## boost::spirit::logical_function::dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/operators.hpp, строка 321 · function

```
utree boost::spirit::logical_function::dispatch(A const &,B const &,mpl::false_,mpl::false_) const
```

Возвращает результат Base::eval с аргументами true, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 321–324

```
323 Возвращает Base::eval(true, true)
```

<a id="sym-1752717"></a>

## boost::spirit::logical_function::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/operators.hpp, строка 328 · function

```
utree boost::spirit::logical_function::operator ()(A const & a) const
```

AST · строки 328–331

```
330 Возвращает dispatch(a, boost::is_arithmetic<A>())
```

<a id="sym-1752718"></a>

## boost::spirit::logical_function::dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/operators.hpp, строка 335 · function

```
utree boost::spirit::logical_function::dispatch(A const & a,mpl::true_) const
```

Возвращает результат Base::eval с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 335–338

```
337 Возвращает Base::eval(a)
```

<a id="sym-1752719"></a>

## boost::spirit::logical_function::dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/operators.hpp, строка 342 · function

```
utree boost::spirit::logical_function::dispatch(A const &,mpl::false_) const
```

Возвращает результат Base::eval с аргументами true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 342–345

```
344 Возвращает Base::eval(true)
```

<a id="sym-1752720"></a>

## boost::spirit::arithmetic_function::dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/operators.hpp, строка 354 · function

```
utree boost::spirit::arithmetic_function::dispatch(A const &,B const &,boost::mpl::false_) const
```

Возвращает результат utree без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 354–357

```
356 Возвращает utree()
```

<a id="sym-1752721"></a>

## boost::spirit::arithmetic_function::dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/operators.hpp, строка 360 · function

```
utree boost::spirit::arithmetic_function::dispatch(A const & a,B const & b,boost::mpl::true_) const
```

Возвращает результат Base::eval с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 360–363

```
362 Возвращает Base::eval(a, b)
```

<a id="sym-1752722"></a>

## boost::spirit::arithmetic_function::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/operators.hpp, строка 367 · function

```
utree boost::spirit::arithmetic_function::operator ()(A const & a,B const & b) const
```

AST · строки 367–373

```
369 Возвращает dispatch(a, b, boost::mpl::and_< boost::is_arithmetic<A>, boost::is_arithmetic<B> >())
```

<a id="sym-1752723"></a>

## boost::spirit::arithmetic_function::dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/operators.hpp, строка 376 · function

```
utree boost::spirit::arithmetic_function::dispatch(A const &,boost::mpl::false_) const
```

Возвращает результат utree без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 376–379

```
378 Возвращает utree()
```

<a id="sym-1752724"></a>

## boost::spirit::arithmetic_function::dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/operators.hpp, строка 382 · function

```
utree boost::spirit::arithmetic_function::dispatch(A const & a,boost::mpl::true_) const
```

Возвращает результат Base::eval с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 382–385

```
384 Возвращает Base::eval(a)
```

<a id="sym-1752725"></a>

## boost::spirit::arithmetic_function::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/operators.hpp, строка 389 · function

```
utree boost::spirit::arithmetic_function::operator ()(A const & a) const
```

AST · строки 389–392

```
391 Возвращает dispatch(a, boost::is_arithmetic<A>())
```

<a id="sym-1752726"></a>

## boost::spirit::integral_function::dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/operators.hpp, строка 401 · function

```
utree boost::spirit::integral_function::dispatch(A const &,B const &,boost::mpl::false_) const
```

Возвращает результат utree без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 401–404

```
403 Возвращает utree()
```

<a id="sym-1752727"></a>

## boost::spirit::integral_function::dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/operators.hpp, строка 407 · function

```
utree boost::spirit::integral_function::dispatch(A const & a,B const & b,boost::mpl::true_) const
```

Возвращает результат Base::eval с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 407–410

```
409 Возвращает Base::eval(a, b)
```

<a id="sym-1752728"></a>

## boost::spirit::integral_function::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/operators.hpp, строка 414 · function

```
utree boost::spirit::integral_function::operator ()(A const & a,B const & b) const
```

AST · строки 414–420

```
416 Возвращает dispatch(a, b, boost::mpl::and_< boost::is_integral<A>, boost::is_integral<B> >())
```

<a id="sym-1752729"></a>

## boost::spirit::integral_function::dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/operators.hpp, строка 423 · function

```
utree boost::spirit::integral_function::dispatch(A const &,boost::mpl::false_) const
```

Возвращает результат utree без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 423–426

```
425 Возвращает utree()
```

<a id="sym-1752730"></a>

## boost::spirit::integral_function::dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/operators.hpp, строка 429 · function

```
utree boost::spirit::integral_function::dispatch(A const & a,boost::mpl::true_) const
```

Возвращает результат Base::eval с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 429–432

```
431 Возвращает Base::eval(a)
```

<a id="sym-1752731"></a>

## boost::spirit::integral_function::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/operators.hpp, строка 436 · function

```
utree boost::spirit::integral_function::operator ()(A const & a) const
```

AST · строки 436–439

```
438 Возвращает dispatch(a, boost::is_integral<A>())
```

<a id="sym-1752732"></a>

## boost::spirit::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/operators.hpp, строка 476 · function

```
bool boost::spirit::operator ==(utree const & a,utree const & b)
```

AST · строки 476–479

```
478 Возвращает utree::visit(a, b, utree_is_equal())
```

<a id="sym-1752733"></a>

## boost::spirit::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/operators.hpp, строка 481 · function

```
bool boost::spirit::operator <(utree const & a,utree const & b)
```

AST · строки 481–484

```
483 Возвращает utree::visit(a, b, utree_is_less_than())
```

<a id="sym-1752734"></a>

## boost::spirit::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/operators.hpp, строка 486 · function

```
bool boost::spirit::operator !=(utree const & a,utree const & b)
```

AST · строки 486–489

```
488 Возвращает !(a == b)
```

<a id="sym-1752735"></a>

## boost::spirit::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/operators.hpp, строка 491 · function

```
bool boost::spirit::operator >(utree const & a,utree const & b)
```

Результат определяет оператор < для левого операнда b и правого операнда a.

AST · строки 491–494

```
493 Возвращает b < a
```

<a id="sym-1752736"></a>

## boost::spirit::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/operators.hpp, строка 496 · function

```
bool boost::spirit::operator <=(utree const & a,utree const & b)
```

AST · строки 496–499

```
498 Возвращает !(b < a)
```

<a id="sym-1752737"></a>

## boost::spirit::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/operators.hpp, строка 501 · function

```
bool boost::spirit::operator >=(utree const & a,utree const & b)
```

AST · строки 501–504

```
503 Возвращает !(a < b)
```

<a id="sym-1752738"></a>

## boost::spirit::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/operators.hpp, строка 507 · function

```
std::ostream & boost::spirit::operator <<(std::ostream & out,utree const & x)
```

Границы Ctags · строки 507–511

```
509 Вызывает utree::visit(x, utree_print(out))
510 Возвращает out
```

<a id="sym-1752739"></a>

## boost::spirit::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/operators.hpp, строка 513 · function

```
std::ostream & boost::spirit::operator <<(std::ostream & out,utree::invalid_type const &)
```

Границы Ctags · строки 513–516

```
515 Возвращает out
```

<a id="sym-1752740"></a>

## boost::spirit::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/operators.hpp, строка 518 · function

```
std::ostream & boost::spirit::operator <<(std::ostream & out,utree::nil_type const &)
```

Границы Ctags · строки 518–521

```
520 Возвращает out
```

<a id="sym-1752741"></a>

## boost::spirit::BOOST_SPIRIT_UTREE_CREATE_LOGICAL_FUNCTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/operators.hpp, строка 524 · function

```
boost::spirit::BOOST_SPIRIT_UTREE_CREATE_LOGICAL_FUNCTION(BINARY,and_,a && b)
```

Возвращает результат utree с аргументами !a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 524–546

```
545 Возвращает utree(!a)
```

<a id="sym-1752742"></a>

## boost::spirit::operator &&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/operators.hpp, строка 555 · function

```
utree boost::spirit::operator &&(utree const & a,utree const & b)
```

Возвращает результат utree::visit с аргументами a, b, logical_function_and_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 555–558

```
557 Возвращает utree::visit(a, b, logical_function_and_)
```

<a id="sym-1752743"></a>

## boost::spirit::operator ||

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/operators.hpp, строка 560 · function

```
utree boost::spirit::operator ||(utree const & a,utree const & b)
```

Возвращает результат utree::visit с аргументами a, b, logical_function_or_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 560–563

```
562 Возвращает utree::visit(a, b, logical_function_or_)
```

<a id="sym-1752744"></a>

## boost::spirit::operator !

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/operators.hpp, строка 565 · function

```
utree boost::spirit::operator !(utree const & a)
```

Возвращает результат utree::visit с аргументами a, logical_function_not_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 565–568

```
567 Возвращает utree::visit(a, logical_function_not_)
```

<a id="sym-1752745"></a>

## boost::spirit::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/operators.hpp, строка 570 · function

```
utree boost::spirit::operator +(utree const & a,utree const & b)
```

AST · строки 570–580

```
572 Объявляет — utree r = utree::visit(a, b, arithmetic_function_plus);
573 Если (r.which() == utree_type::invalid_type)
575   Вызывает BOOST_THROW_EXCEPTION(bad_type_exception ("addition performed on non-arithmetic utree types", a.which(), b.which()))
579 Возвращает r
```

<a id="sym-1752746"></a>

## boost::spirit::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/operators.hpp, строка 582 · function

```
utree boost::spirit::operator -(utree const & a,utree const & b)
```

AST · строки 582–592

```
584 Объявляет — utree r = utree::visit(a, b, arithmetic_function_minus);
585 Если (r.which() == utree_type::invalid_type)
587   Вызывает BOOST_THROW_EXCEPTION(bad_type_exception ("subtraction performed on non-arithmetic utree types", a.which(), b.which()))
591 Возвращает r
```

<a id="sym-1752747"></a>

## boost::spirit::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/operators.hpp, строка 594 · function

```
utree boost::spirit::operator *(utree const & a,utree const & b)
```

AST · строки 594–604

```
596 Объявляет — utree r = utree::visit(a, b, arithmetic_function_times);
597 Если (r.which() == utree_type::invalid_type)
599   Вызывает BOOST_THROW_EXCEPTION(bad_type_exception ("multiplication performed on non-arithmetic utree types", a.which(), b.which()))
603 Возвращает r
```

<a id="sym-1752748"></a>

## boost::spirit::operator /

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/operators.hpp, строка 606 · function

```
utree boost::spirit::operator /(utree const & a,utree const & b)
```

AST · строки 606–616

```
608 Объявляет — utree r = utree::visit(a, b, arithmetic_function_divides);
609 Если (r.which() == utree_type::invalid_type)
611   Вызывает BOOST_THROW_EXCEPTION(bad_type_exception ("division performed on non-arithmetic utree types", a.which(), b.which()))
615 Возвращает r
```

<a id="sym-1752749"></a>

## boost::spirit::operator %

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/operators.hpp, строка 618 · function

```
utree boost::spirit::operator %(utree const & a,utree const & b)
```

AST · строки 618–628

```
620 Объявляет — utree r = utree::visit(a, b, integral_function_modulus);
621 Если (r.which() == utree_type::invalid_type)
623   Вызывает BOOST_THROW_EXCEPTION(bad_type_exception ("modulos performed on non-integral utree types", a.which(), b.which()))
627 Возвращает r
```

<a id="sym-1752750"></a>

## boost::spirit::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/operators.hpp, строка 630 · function

```
utree boost::spirit::operator -(utree const & a)
```

AST · строки 630–640

```
632 Объявляет — utree r = utree::visit(a, arithmetic_function_negate);
633 Если (r.which() == utree_type::invalid_type)
635   Вызывает BOOST_THROW_EXCEPTION(bad_type_exception ("negation performed on non-arithmetic utree type", a.which()))
639 Возвращает r
```

<a id="sym-1752751"></a>

## boost::spirit::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/operators.hpp, строка 642 · function

```
utree boost::spirit::operator &(utree const & a,utree const & b)
```

AST · строки 642–652

```
644 Объявляет — utree r = utree::visit(a, b, integral_function_bitand_);
645 Если (r.which() == utree_type::invalid_type)
647   Вызывает BOOST_THROW_EXCEPTION(bad_type_exception ("bitwise and performed on non-integral utree types", a.which(), b.which()))
651 Возвращает r
```

<a id="sym-1752752"></a>

## boost::spirit::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/operators.hpp, строка 654 · function

```
utree boost::spirit::operator |(utree const & a,utree const & b)
```

AST · строки 654–664

```
656 Объявляет — utree r = utree::visit(a, b, integral_function_bitor_);
657 Если (r.which() == utree_type::invalid_type)
659   Вызывает BOOST_THROW_EXCEPTION(bad_type_exception ("bitwise or performed on non-integral utree types", a.which(), b.which()))
663 Возвращает r
```

<a id="sym-1752753"></a>

## boost::spirit::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/operators.hpp, строка 666 · function

```
utree boost::spirit::operator ^(utree const & a,utree const & b)
```

AST · строки 666–676

```
668 Объявляет — utree r = utree::visit(a, b, integral_function_bitxor_);
669 Если (r.which() == utree_type::invalid_type)
671   Вызывает BOOST_THROW_EXCEPTION(bad_type_exception ("bitwise xor performed on non-integral utree types", a.which(), b.which()))
675 Возвращает r
```

<a id="sym-1752754"></a>

## boost::spirit::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/operators.hpp, строка 678 · function

```
utree boost::spirit::operator <<(utree const & a,utree const & b)
```

AST · строки 678–688

```
680 Объявляет — utree r = utree::visit(a, b, integral_function_shift_left);
681 Если (r.which() == utree_type::invalid_type)
683   Вызывает BOOST_THROW_EXCEPTION(bad_type_exception ("left shift performed on non-integral utree types", a.which(), b.which()))
687 Возвращает r
```

<a id="sym-1752755"></a>

## boost::spirit::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/operators.hpp, строка 690 · function

```
utree boost::spirit::operator >>(utree const & a,utree const & b)
```

AST · строки 690–700

```
692 Объявляет — utree r = utree::visit(a, b, integral_function_shift_right);
693 Если (r.which() == utree_type::invalid_type)
695   Вызывает BOOST_THROW_EXCEPTION(bad_type_exception ("right shift performed on non-integral utree types", a.which(), b.which()))
699 Возвращает r
```

<a id="sym-1752756"></a>

## boost::spirit::operator ~

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/operators.hpp, строка 702 · function

```
utree boost::spirit::operator ~(utree const & a)
```

AST · строки 702–712

```
704 Объявляет — utree r = utree::visit(a, integral_function_invert);
705 Если (r.which() == utree_type::invalid_type)
707   Вызывает BOOST_THROW_EXCEPTION(bad_type_exception ("inversion performed on non-integral utree type", a.which()))
711 Возвращает r
```

<a id="sym-1752757"></a>

## boost::spirit::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 98 · function

```
std::ostream & boost::spirit::operator <<(std::ostream & out,utree_type::info t)
```

Границы Ctags · строки 98–121

```
100 Объявляет — boost::io::ios_all_saver saver(out);
101 Выбор ветви — switch (t)
102   Ветка utree_type::invalid_type
102     Операция — out << "invalid"
102     Выходит из ближайшего цикла или switch — break;
103   Ветка utree_type::nil_type
103     Операция — out << "nil"
103     Выходит из ближайшего цикла или switch — break;
104   Ветка utree_type::list_type
104     Операция — out << "list"
104     Выходит из ближайшего цикла или switch — break;
105   Ветка utree_type::range_type
105     Операция — out << "range"
105     Выходит из ближайшего цикла или switch — break;
106   Ветка utree_type::reference_type
106     Операция — out << "reference"
106     Выходит из ближайшего цикла или switch — break;
107   Ветка utree_type::any_type
107     Операция — out << "any"
107     Выходит из ближайшего цикла или switch — break;
108   Ветка utree_type::function_type
108     Операция — out << "function"
108     Выходит из ближайшего цикла или switch — break;
109   Ветка utree_type::bool_type
109     Операция — out << "bool"
109     Выходит из ближайшего цикла или switch — break;
110   Ветка utree_type::int_type
110     Операция — out << "int"
110     Выходит из ближайшего цикла или switch — break;
111   Ветка utree_type::double_type
111     Операция — out << "double"
111     Выходит из ближайшего цикла или switch — break;
112   Ветка utree_type::string_type
112     Операция — out << "string"
112     Выходит из ближайшего цикла или switch — break;
113   Ветка utree_type::string_range_type
113     Операция — out << "string_range"
113     Выходит из ближайшего цикла или switch — break;
114   Ветка utree_type::symbol_type
114     Операция — out << "symbol"
114     Выходит из ближайшего цикла или switch — break;
115   Ветка utree_type::binary_type
115     Операция — out << "binary"
115     Выходит из ближайшего цикла или switch — break;
116   Ветка default
116     Операция — out << "unknown"
116     Выходит из ближайшего цикла или switch — break;
118 Операция — out << std::hex << "[0x" << static_cast<utree_type::fast_integral_type>(t) << "]"
120 Возвращает out
```

<a id="sym-1752758"></a>

## boost::spirit::bad_type_exception::bad_type_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 127 · function

```
boost::spirit::bad_type_exception::bad_type_exception(char const * error,utree_type::info got)
```

AST · строки 127–134

```
128 Инициализирует — : msg()
130 Объявляет — std::ostringstream oss;
131 Операция — oss << "utree: " << error << " (got utree type '" << got << "')"
133 Записывает в msg значение oss.str()
```

<a id="sym-1752759"></a>

## boost::spirit::bad_type_exception::bad_type_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 136 · function

```
boost::spirit::bad_type_exception::bad_type_exception(char const * error,utree_type::info got1,utree_type::info got2)
```

AST · строки 136–144

```
138 Инициализирует — : msg()
140 Объявляет — std::ostringstream oss;
141 Операция — oss << "utree: " << error << " (got utree types '" << got1 << "' and '" << got2 << "')"
143 Записывает в msg значение oss.str()
```

<a id="sym-1752760"></a>

## boost::spirit::bad_type_exception::~bad_type_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 146 · function

```
boost::spirit::bad_type_exception::~bad_type_exception()
```

AST · строки 146–146

```
146 Пустое тело функции.
```

<a id="sym-1752761"></a>

## boost::spirit::bad_type_exception::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 148 · function

```
char const * boost::spirit::bad_type_exception::what() const
```

Возвращает результат msg.c_str без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 148–149

```
149 Возвращает msg.c_str()
```

<a id="sym-1752762"></a>

## boost::spirit::empty_exception::empty_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 156 · function

```
boost::spirit::empty_exception::empty_exception(char const * error)
```

AST · строки 156–156

```
156 Инициализирует — : msg(error)
156 Пустое тело функции.
```

<a id="sym-1752763"></a>

## boost::spirit::empty_exception::~empty_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 158 · function

```
boost::spirit::empty_exception::~empty_exception()
```

AST · строки 158–158

```
158 Пустое тело функции.
```

<a id="sym-1752764"></a>

## boost::spirit::empty_exception::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 160 · function

```
char const * boost::spirit::empty_exception::what() const
```

Границы Ctags · строки 160–161

```
161 Возвращает msg
```

<a id="sym-1752765"></a>

## boost::spirit::basic_string::basic_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 173 · function

```
boost::spirit::basic_string::basic_string()
```

AST · строки 173–174

```
174 Инициализирует — : Base()
174 Пустое тело функции.
```

<a id="sym-1752766"></a>

## boost::spirit::basic_string::basic_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 176 · function

```
boost::spirit::basic_string::basic_string(Base const & base)
```

AST · строки 176–177

```
177 Инициализирует — : Base(base)
177 Пустое тело функции.
```

<a id="sym-1752767"></a>

## boost::spirit::basic_string::basic_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 180 · function

```
boost::spirit::basic_string::basic_string(Iterator bits,std::size_t len)
```

AST · строки 180–181

```
181 Инициализирует — : Base(bits, bits + len)
181 Пустое тело функции.
```

<a id="sym-1752768"></a>

## boost::spirit::basic_string::basic_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 184 · function

```
boost::spirit::basic_string::basic_string(Iterator first,Iterator last)
```

AST · строки 184–185

```
185 Инициализирует — : Base(first, last)
185 Пустое тело функции.
```

<a id="sym-1752769"></a>

## boost::spirit::basic_string::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 187 · function

```
basic_string & boost::spirit::basic_string::operator =(Base const & other)
```

Границы Ctags · строки 187–191

```
189 Вызывает Base::operator=(other)
190 Возвращает *this
```

<a id="sym-1752770"></a>

## boost::spirit::function_base::~function_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 243 · function

```
boost::spirit::function_base::~function_base()
```

AST · строки 243–243

```
243 Пустое тело функции.
```

<a id="sym-1752771"></a>

## boost::spirit::function_base::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 244 · prototype

```
utree boost::spirit::function_base::operator ()(utree const & env) const
```

Явное объявление · строки 244–244

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-1752772"></a>

## boost::spirit::function_base::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 245 · prototype

```
utree boost::spirit::function_base::operator ()(utree & env) const
```

Явное объявление · строки 245–245

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-1752773"></a>

## boost::spirit::function_base::clone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 249 · prototype

```
function_base * boost::spirit::function_base::clone() const
```

Явное объявление · строки 249–249

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1752774"></a>

## boost::spirit::stored_function::stored_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 256 · prototype

```
boost::spirit::stored_function::stored_function(F f=F ())
```

[Разбор связанной реализации](symbols-1753.md#sym-1752562)

<a id="sym-1752775"></a>

## boost::spirit::stored_function::~stored_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 257 · prototype

```
boost::spirit::stored_function::~stored_function()
```

[Разбор связанной реализации](symbols-1753.md#sym-1752563)

<a id="sym-1752776"></a>

## boost::spirit::stored_function::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 258 · prototype

```
utree boost::spirit::stored_function::operator ()(utree const & env) const
```

[Разбор связанной реализации](symbols-1753.md#sym-1752564)

<a id="sym-1752777"></a>

## boost::spirit::stored_function::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 259 · prototype

```
utree boost::spirit::stored_function::operator ()(utree & env) const
```

[Разбор связанной реализации](symbols-1753.md#sym-1752565)

<a id="sym-1752778"></a>

## boost::spirit::stored_function::clone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 260 · prototype

```
function_base * boost::spirit::stored_function::clone() const
```

[Разбор связанной реализации](symbols-1753.md#sym-1752566)

<a id="sym-1752779"></a>

## boost::spirit::referenced_function::referenced_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 267 · prototype

```
boost::spirit::referenced_function::referenced_function(F & f)
```

[Разбор связанной реализации](symbols-1753.md#sym-1752567)

<a id="sym-1752780"></a>

## boost::spirit::referenced_function::~referenced_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 268 · prototype

```
boost::spirit::referenced_function::~referenced_function()
```

[Разбор связанной реализации](symbols-1753.md#sym-1752568)

<a id="sym-1752781"></a>

## boost::spirit::referenced_function::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 269 · prototype

```
utree boost::spirit::referenced_function::operator ()(utree const & env) const
```

[Разбор связанной реализации](symbols-1753.md#sym-1752569)

<a id="sym-1752782"></a>

## boost::spirit::referenced_function::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 270 · prototype

```
utree boost::spirit::referenced_function::operator ()(utree & env) const
```

[Разбор связанной реализации](symbols-1753.md#sym-1752570)

<a id="sym-1752783"></a>

## boost::spirit::referenced_function::clone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 271 · prototype

```
function_base * boost::spirit::referenced_function::clone() const
```

[Разбор связанной реализации](symbols-1753.md#sym-1752571)

<a id="sym-1752784"></a>

## boost::spirit::any_ptr::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 293 · function

```
boost::disable_if<boost::is_polymorphic<typename boost::remove_pointer<Ptr>::type>,Ptr>::type boost::spirit::any_ptr::get() const
```

AST · строки 293–300

```
295 Если (*i == typeid(Ptr))
297   Возвращает static_cast<Ptr>(p)
299 Вызывает boost::throw_exception(std::bad_cast())
```

<a id="sym-1752785"></a>

## boost::spirit::any_ptr::any_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 303 · function

```
boost::spirit::any_ptr::any_ptr(T * p)
```

AST · строки 303–305

```
304 Инициализирует — : p(p), i(&typeid(T*))
305 Пустое тело функции.
```

<a id="sym-1752786"></a>

## boost::spirit::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 307 · function

```
bool boost::spirit::operator ==(any_ptr const & a,any_ptr const & b)
```

AST · строки 307–310

```
309 Возвращает (a.p == b.p) && (*a.i == *b.i)
```

<a id="sym-1752787"></a>

## boost::spirit::any_ptr::any_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 314 · function

```
boost::spirit::any_ptr::any_ptr(void * p,std::type_info const * i)
```

AST · строки 314–315

```
315 Инициализирует — : p(p), i(i)
315 Пустое тело функции.
```

<a id="sym-1752788"></a>

## boost::spirit::utree::~utree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 360 · prototype

```
boost::spirit::utree::~utree()
```

[Разбор связанной реализации](symbols-1753.md#sym-1752592)

Комментарий исходника

```
dtor
```

<a id="sym-1752789"></a>

## boost::spirit::utree::utree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 375 · prototype

```
boost::spirit::utree::utree(invalid_type=invalid_type ())
```

Комментарий исходника

```
This constructs an `invalid_type` node. When used in places
where a boost::optional is expected (i.e. as an attribute for the
optional component), this represents the 'empty' state.
```

<a id="sym-1752790"></a>

## boost::spirit::utree::utree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 379 · prototype

```
boost::spirit::utree::utree(nil_type)
```

Комментарий исходника

```
This initializes a `nil_type` node, which represents a valid,
'initialized empty' utree (different from invalid_type!).
```

<a id="sym-1752791"></a>

## boost::spirit::utree::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 380 · prototype

```
reference boost::spirit::utree::operator =(nil_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1752792"></a>

## boost::spirit::utree::utree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 384 · prototype

```
boost::spirit::utree::utree(bool)
```

[Разбор связанной реализации](symbols-1753.md#sym-1752574)

Комментарий исходника

```
This initializes a `boolean_type` node, which can hold 'true' or
'false' only.
```

<a id="sym-1752793"></a>

## boost::spirit::utree::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 385 · prototype

```
reference boost::spirit::utree::operator =(bool)
```

Реализация для этой записи пока не установлена.

<a id="sym-1752794"></a>

## boost::spirit::utree::utree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 390 · prototype

```
boost::spirit::utree::utree(unsigned int)
```

[Разбор связанной реализации](symbols-1753.md#sym-1752576)

Комментарий исходника

```
This initializes an `integer_type` node, which can hold arbitrary
integers. For convenience these functions are overloaded for signed
and unsigned integer types.
```

<a id="sym-1752795"></a>

## boost::spirit::utree::utree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 391 · prototype

```
boost::spirit::utree::utree(int)
```

[Разбор связанной реализации](symbols-1753.md#sym-1752577)

<a id="sym-1752796"></a>

## boost::spirit::utree::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 392 · prototype

```
reference boost::spirit::utree::operator =(unsigned int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1752797"></a>

## boost::spirit::utree::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 393 · prototype

```
reference boost::spirit::utree::operator =(int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1752798"></a>

## boost::spirit::utree::utree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 397 · prototype

```
boost::spirit::utree::utree(double)
```

[Разбор связанной реализации](symbols-1753.md#sym-1752578)

Комментарий исходника

```
This initializes a `double_type` node, which can hold arbitrary
floating point (double) values.
```

<a id="sym-1752799"></a>

## boost::spirit::utree::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 398 · prototype

```
reference boost::spirit::utree::operator =(double)
```

Реализация для этой записи пока не установлена.

<a id="sym-1752800"></a>

## boost::spirit::utree::utree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 402 · prototype

```
boost::spirit::utree::utree(char)
```

[Разбор связанной реализации](symbols-1753.md#sym-1752575)

Комментарий исходника

```
This initializes a `string_type` node, which can hold a narrow
character sequence (usually an UTF-8 string).
```

<a id="sym-1752801"></a>

## boost::spirit::utree::utree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 403 · prototype

```
boost::spirit::utree::utree(char const *)
```

[Разбор связанной реализации](symbols-1753.md#sym-1752579)

<a id="sym-1752802"></a>

## boost::spirit::utree::utree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 404 · prototype

```
boost::spirit::utree::utree(char const *,std::size_t)
```

[Разбор связанной реализации](symbols-1753.md#sym-1752580)

<a id="sym-1752803"></a>

## boost::spirit::utree::utree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 405 · prototype

```
boost::spirit::utree::utree(std::string const &)
```

[Разбор связанной реализации](symbols-1753.md#sym-1752581)

<a id="sym-1752804"></a>

## boost::spirit::utree::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 406 · prototype

```
reference boost::spirit::utree::operator =(char)
```

Реализация для этой записи пока не установлена.

<a id="sym-1752805"></a>

## boost::spirit::utree::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 407 · prototype

```
reference boost::spirit::utree::operator =(char const *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1752806"></a>

## boost::spirit::utree::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 408 · prototype

```
reference boost::spirit::utree::operator =(std::string const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1752807"></a>

## boost::spirit::utree::utree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 413 · prototype

```
boost::spirit::utree::utree(utf8_string_range_type const &,shallow_tag)
```

[Разбор связанной реализации](symbols-1753.md#sym-1752590)

Комментарий исходника

```
This constructs a `string_range_type` node, which does not copy the
data but stores the iterator range to the character sequence the
range has been initialized from.
```

<a id="sym-1752808"></a>

## boost::spirit::utree::utree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 418 · prototype

```
boost::spirit::utree::utree(boost::reference_wrapper<utree>)
```

[Разбор связанной реализации](symbols-1753.md#sym-1752583)

Комментарий исходника

```
This initializes a `reference_type` node, which holds a reference to
another utree node. All operations on such a node are automatically
forwarded to the referenced utree instance.
```

<a id="sym-1752809"></a>

## boost::spirit::utree::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 419 · prototype

```
reference boost::spirit::utree::operator =(boost::reference_wrapper<utree>)
```

Реализация для этой записи пока не установлена.

<a id="sym-1752810"></a>

## boost::spirit::utree::utree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 425 · prototype

```
boost::spirit::utree::utree(any_ptr const &)
```

[Разбор связанной реализации](symbols-1753.md#sym-1752584)

Комментарий исходника

```
This initializes an `any_type` node, which can hold a pointer to an
instance of any type together with the typeid of that type. When
accessing that pointer the typeid will be checked, causing a
std::bad_cast to be thrown if the typeids do not match.
```

<a id="sym-1752811"></a>

## boost::spirit::utree::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 426 · prototype

```
reference boost::spirit::utree::operator =(any_ptr const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1752812"></a>

## boost::spirit::utree::utree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 432 · prototype

```
boost::spirit::utree::utree(boost::iterator_range<Iterator>)
```

Комментарий исходника

```
This initializes a `range_type` node, which holds an utree list node
the elements of which are copy constructed (assigned) from the
elements referenced by the given range of iterators.
```

<a id="sym-1752813"></a>

## boost::spirit::utree::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 434 · prototype

```
reference boost::spirit::utree::operator =(boost::iterator_range<Iterator>)
```

Реализация для этой записи пока не установлена.

<a id="sym-1752814"></a>

## boost::spirit::utree::utree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 438 · prototype

```
boost::spirit::utree::utree(function_base const &)
```

[Разбор связанной реализации](symbols-1753.md#sym-1752585)

Комментарий исходника

```
This initializes a `function_type` node from a polymorphic function
object pointer (takes ownership) or reference.
```

<a id="sym-1752815"></a>

## boost::spirit::utree::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 439 · prototype

```
reference boost::spirit::utree::operator =(function_base const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1752816"></a>

## boost::spirit::utree::utree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 440 · prototype

```
boost::spirit::utree::utree(function_base *)
```

[Разбор связанной реализации](symbols-1753.md#sym-1752586)

<a id="sym-1752817"></a>

## boost::spirit::utree::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 441 · prototype

```
reference boost::spirit::utree::operator =(function_base *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1752818"></a>

## boost::spirit::utree::utree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 448 · prototype

```
boost::spirit::utree::utree(basic_string<Base,type_> const &)
```

[Разбор связанной реализации](symbols-1753.md#sym-1752582)

Комментарий исходника

```
This initializes either a `string_type`, a `symbol_type`, or a
`binary_type` node (depending on the template parameter `type_`),
which will hold the corresponding narrow character sequence (usually
an UTF-8 string).
```

<a id="sym-1752819"></a>

## boost::spirit::utree::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 450 · prototype

```
reference boost::spirit::utree::operator =(basic_string<Base,type_> const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1752820"></a>

## boost::spirit::utree::utree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 454 · prototype

```
boost::spirit::utree::utree(const_reference)
```

Комментарий исходника

```
copy
```

<a id="sym-1752821"></a>

## boost::spirit::utree::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 455 · prototype

```
reference boost::spirit::utree::operator =(const_reference)
```

Реализация для этой записи пока не установлена.

<a id="sym-1752822"></a>

## boost::spirit::utree::utree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 458 · prototype

```
boost::spirit::utree::utree(range,shallow_tag)
```

[Разбор связанной реализации](symbols-1753.md#sym-1752588)

Комментарий исходника

```
range
```

<a id="sym-1752823"></a>

## boost::spirit::utree::utree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 459 · prototype

```
boost::spirit::utree::utree(const_range,shallow_tag)
```

[Разбор связанной реализации](symbols-1753.md#sym-1752589)

<a id="sym-1752824"></a>

## boost::spirit::utree::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 463 · prototype

```
void boost::spirit::utree::assign(Iterator,Iterator)
```

[Разбор связанной реализации](symbols-1753.md#sym-1752621)

Комментарий исходника

```
assign dispatch
```

<a id="sym-1752825"></a>

## boost::spirit::utree::visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 473 · prototype

```
boost::result_of<F (utree const &)>::type boost::spirit::utree::visit(utree const &,F)
```

[Разбор связанной реализации](symbols-1753.md#sym-1752608)

<a id="sym-1752826"></a>

## boost::spirit::utree::visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 477 · prototype

```
boost::result_of<F (utree &)>::type boost::spirit::utree::visit(utree &,F)
```

[Разбор связанной реализации](symbols-1753.md#sym-1752609)

<a id="sym-1752827"></a>

## boost::spirit::utree::visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 482 · prototype

```
boost::result_of<F (utree const &,utree const &)>::type boost::spirit::utree::visit(utree const &,utree const &,F)
```

[Разбор связанной реализации](symbols-1753.md#sym-1752610)

<a id="sym-1752828"></a>

## boost::spirit::utree::visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 486 · prototype

```
boost::result_of<F (utree &,utree const &)>::type boost::spirit::utree::visit(utree &,utree const &,F)
```

[Разбор связанной реализации](symbols-1753.md#sym-1752612)

<a id="sym-1752829"></a>

## boost::spirit::utree::visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 490 · prototype

```
boost::result_of<F (utree const &,utree &)>::type boost::spirit::utree::visit(utree const &,utree &,F)
```

[Разбор связанной реализации](symbols-1753.md#sym-1752611)

<a id="sym-1752830"></a>

## boost::spirit::utree::visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 494 · prototype

```
boost::result_of<F (utree &,utree &)>::type boost::spirit::utree::visit(utree &,utree &,F)
```

[Разбор связанной реализации](symbols-1753.md#sym-1752613)

<a id="sym-1752831"></a>

## boost::spirit::utree::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 504 · prototype

```
void boost::spirit::utree::push_back(T const &)
```

[Разбор связанной реализации](symbols-1753.md#sym-1752617)

Комментарий исходника

```
insertion
```

<a id="sym-1752832"></a>

## boost::spirit::utree::push_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 506 · prototype

```
void boost::spirit::utree::push_front(T const &)
```

[Разбор связанной реализации](symbols-1753.md#sym-1752616)

<a id="sym-1752833"></a>

## boost::spirit::utree::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 508 · prototype

```
iterator boost::spirit::utree::insert(iterator,T const &)
```

[Разбор связанной реализации](symbols-1753.md#sym-1752618)

<a id="sym-1752834"></a>

## boost::spirit::utree::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 510 · prototype

```
void boost::spirit::utree::insert(iterator,std::size_t,T const &)
```

[Разбор связанной реализации](symbols-1753.md#sym-1752619)

<a id="sym-1752835"></a>

## boost::spirit::utree::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 512 · prototype

```
void boost::spirit::utree::insert(iterator,Iterator,Iterator)
```

[Разбор связанной реализации](symbols-1753.md#sym-1752620)

<a id="sym-1752836"></a>

## boost::spirit::utree::pop_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 515 · prototype

```
void boost::spirit::utree::pop_front()
```

[Разбор связанной реализации](symbols-1753.md#sym-1752623)

Комментарий исходника

```
erasure
```

<a id="sym-1752837"></a>

## boost::spirit::utree::pop_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 516 · prototype

```
void boost::spirit::utree::pop_back()
```

[Разбор связанной реализации](symbols-1753.md#sym-1752624)

<a id="sym-1752838"></a>

## boost::spirit::utree::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 517 · prototype

```
iterator boost::spirit::utree::erase(iterator)
```

[Разбор связанной реализации](symbols-1753.md#sym-1752625)

<a id="sym-1752839"></a>

## boost::spirit::utree::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 518 · prototype

```
iterator boost::spirit::utree::erase(iterator,iterator)
```

[Разбор связанной реализации](symbols-1753.md#sym-1752626)

<a id="sym-1752840"></a>

## boost::spirit::utree::front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 521 · prototype

```
reference boost::spirit::utree::front()
```

Комментарий исходника

```
front access
```

<a id="sym-1752841"></a>

## boost::spirit::utree::front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 522 · prototype

```
const_reference boost::spirit::utree::front() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1752842"></a>

## boost::spirit::utree::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 523 · prototype

```
iterator boost::spirit::utree::begin()
```

[Разбор связанной реализации](symbols-1753.md#sym-1752627)

<a id="sym-1752843"></a>

## boost::spirit::utree::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 524 · prototype

```
const_iterator boost::spirit::utree::begin() const
```

[Разбор связанной реализации](symbols-1753.md#sym-1752631)

<a id="sym-1752844"></a>

## boost::spirit::utree::ref_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 525 · prototype

```
ref_iterator boost::spirit::utree::ref_begin()
```

[Разбор связанной реализации](symbols-1753.md#sym-1752629)

<a id="sym-1752845"></a>

## boost::spirit::utree::back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 528 · prototype

```
reference boost::spirit::utree::back()
```

Комментарий исходника

```
back access
```

<a id="sym-1752846"></a>

## boost::spirit::utree::back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 529 · prototype

```
const_reference boost::spirit::utree::back() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1752847"></a>

## boost::spirit::utree::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 530 · prototype

```
iterator boost::spirit::utree::end()
```

[Разбор связанной реализации](symbols-1753.md#sym-1752628)

<a id="sym-1752848"></a>

## boost::spirit::utree::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 531 · prototype

```
const_iterator boost::spirit::utree::end() const
```

[Разбор связанной реализации](symbols-1753.md#sym-1752632)

<a id="sym-1752849"></a>

## boost::spirit::utree::ref_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 532 · prototype

```
ref_iterator boost::spirit::utree::ref_end()
```

[Разбор связанной реализации](symbols-1753.md#sym-1752630)

<a id="sym-1752850"></a>

## boost::spirit::utree::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 536 · prototype

```
void boost::spirit::utree::clear()
```

[Разбор связанной реализации](symbols-1753.md#sym-1752622)

Комментарий исходника

```
This clears the utree instance and resets its type to `invalid_type`
```

<a id="sym-1752851"></a>

## boost::spirit::utree::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 538 · prototype

```
void boost::spirit::utree::swap(utree &)
```

[Разбор связанной реализации](symbols-1753.md#sym-1752640)

<a id="sym-1752852"></a>

## boost::spirit::utree::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 540 · prototype

```
bool boost::spirit::utree::empty() const
```

[Разбор связанной реализации](symbols-1753.md#sym-1752633)

<a id="sym-1752853"></a>

## boost::spirit::utree::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 542 · prototype

```
size_type boost::spirit::utree::size() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1752854"></a>

## boost::spirit::utree::which

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 551 · prototype

```
utree_type::info boost::spirit::utree::which() const
```

[Разбор связанной реализации](symbols-1753.md#sym-1752635)

Комментарий исходника

```
[utree_variant_functions
return the data type (`utree_type::info`) of the currently stored
data item
```

<a id="sym-1752855"></a>

## boost::spirit::utree::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 557 · prototype

```
T boost::spirit::utree::get() const
```

[Разбор связанной реализации](symbols-1753.md#sym-1752651)

Комментарий исходника

```
access the currently stored data in a type safe manner, this will
throw a `std::bad_cast()` if the currently stored data item is not
default convertible to `T`.
```

<a id="sym-1752856"></a>

## boost::spirit::utree::deref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 560 · prototype

```
reference boost::spirit::utree::deref()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1603](symbols-1753.md#sym-1752656) · [строка 1615](symbols-1753.md#sym-1752657)

<a id="sym-1752857"></a>

## boost::spirit::utree::deref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 561 · prototype

```
const_reference boost::spirit::utree::deref() const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1603](symbols-1753.md#sym-1752656) · [строка 1615](symbols-1753.md#sym-1752657)

<a id="sym-1752858"></a>

## boost::spirit::utree::tag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 563 · prototype

```
short boost::spirit::utree::tag() const
```

[Разбор связанной реализации](symbols-1753.md#sym-1752654)

<a id="sym-1752859"></a>

## boost::spirit::utree::tag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 564 · prototype

```
void boost::spirit::utree::tag(short)
```

Реализация для этой записи пока не установлена.

<a id="sym-1752860"></a>

## boost::spirit::utree::eval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 566 · prototype

```
utree boost::spirit::utree::eval(utree const &) const
```

[Разбор связанной реализации](symbols-1753.md#sym-1752656)

<a id="sym-1752861"></a>

## boost::spirit::utree::eval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 567 · prototype

```
utree boost::spirit::utree::eval(utree &) const
```

[Разбор связанной реализации](symbols-1753.md#sym-1752657)

<a id="sym-1752862"></a>

## boost::spirit::utree::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 569 · prototype

```
utree boost::spirit::utree::operator () (utree const &) const
```

[Разбор связанной реализации](symbols-1753.md#sym-1752658)

<a id="sym-1752863"></a>

## boost::spirit::utree::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 570 · prototype

```
utree boost::spirit::utree::operator () (utree &) const
```

[Разбор связанной реализации](symbols-1753.md#sym-1752659)

<a id="sym-1752864"></a>

## boost::spirit::utree::ensure_list_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 573 · prototype

```
void boost::spirit::utree::ensure_list_type(char const * failed_in="ensure_list_type()")
```

[Разбор связанной реализации](symbols-1753.md#sym-1752643)

<a id="sym-1752865"></a>

## boost::spirit::utree::get_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 582 · prototype

```
type::info boost::spirit::utree::get_type() const
```

[Разбор связанной реализации](symbols-1753.md#sym-1752641)

<a id="sym-1752866"></a>

## boost::spirit::utree::set_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 583 · prototype

```
void boost::spirit::utree::set_type(type::info)
```

[Разбор связанной реализации](symbols-1753.md#sym-1752642)

<a id="sym-1752867"></a>

## boost::spirit::utree::free

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 584 · prototype

```
void boost::spirit::utree::free()
```

[Разбор связанной реализации](symbols-1753.md#sym-1752644)

<a id="sym-1752868"></a>

## boost::spirit::utree::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 585 · prototype

```
void boost::spirit::utree::copy(const_reference)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 841](symbols-1753.md#sym-1752591) · [строка 854](symbols-1753.md#sym-1752593)

<a id="sym-1752869"></a>

## boost::spirit::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 605 · prototype

```
utree::reference boost::spirit::get(utree::reference,utree::size_type)
```

[Разбор связанной реализации](symbols-1753.md#sym-1752614)

Комментарий исходника

```
<-*/inline/*->
```

<a id="sym-1752870"></a>

## boost::spirit::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 607 · prototype

```
utree::const_reference boost::spirit::get(utree::const_reference,utree::size_type)
```

[Разбор связанной реализации](symbols-1753.md#sym-1752615)

Комментарий исходника

```
<-*/inline/*->
```

<a id="sym-1752871"></a>

## boost::spirit::utree::list_type::list_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 615 · function

```
boost::spirit::utree::list_type::list_type()
```

AST · строки 615–615

```
615 Инициализирует — : utree()
615 Вызывает ensure_list_type("list_type()")
```

<a id="sym-1752872"></a>

## boost::spirit::utree::list_type::list_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 618 · function

```
boost::spirit::utree::list_type::list_type(T0 t0)
```

AST · строки 618–618

```
618 Инициализирует — : utree(t0)
618 Пустое тело функции.
```

<a id="sym-1752873"></a>

## boost::spirit::utree::list_type::list_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree.hpp, строка 621 · function

```
boost::spirit::utree::list_type::list_type(T0 t0,T1 t1)
```

AST · строки 621–621

```
621 Инициализирует — : utree(t0, t1)
621 Пустое тело функции.
```

<a id="sym-1752874"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree_traits.hpp, строка 35 · function

```
T boost::get(boost::spirit::utree const & x)
```

AST · строки 35–38

```
37 Возвращает x.get<T>()
```

<a id="sym-1752875"></a>

## boost::spirit::traits::detail::is_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree_traits.hpp, строка 46 · function

```
bool boost::spirit::traits::detail::is_list(utree const & ut)
```

AST · строки 46–61

```
48 Выбор ветви — switch (traits::which(ut))
50   Ветка utree_type::reference_type
51     Возвращает is_list(ut.deref())
53   Ветка utree_type::list_type
54   Ветка utree_type::range_type
55     Возвращает true
57   Ветка default
58     Выходит из ближайшего цикла или switch — break;
60 Возвращает false
```

<a id="sym-1752876"></a>

## boost::spirit::traits::detail::is_uninitialized

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree_traits.hpp, строка 63 · function

```
bool boost::spirit::traits::detail::is_uninitialized(utree const & ut)
```

AST · строки 63–66

```
65 Возвращает traits::which(ut) == utree_type::invalid_type
```

<a id="sym-1752877"></a>

## boost::spirit::traits::variant_which::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree_traits.hpp, строка 74 · function

```
int boost::spirit::traits::variant_which::call(utree const & u)
```

Возвращает результат u.which без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–74

```
74 Возвращает u.which()
```

<a id="sym-1752878"></a>

## boost::spirit::traits::variant_which::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree_traits.hpp, строка 80 · function

```
int boost::spirit::traits::variant_which::call(utree::list_type const & u)
```

Возвращает результат u.which без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–80

```
80 Возвращает u.which()
```

<a id="sym-1752879"></a>

## boost::spirit::traits::extract_c_string::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree_traits.hpp, строка 132 · function

```
T const * boost::spirit::traits::extract_c_string::call(string & s)
```

Возвращает результат s.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–135

```
134 Возвращает s.begin()
```

<a id="sym-1752880"></a>

## boost::spirit::traits::extract_c_string::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree_traits.hpp, строка 137 · function

```
T const * boost::spirit::traits::extract_c_string::call(string const & s)
```

Возвращает результат s.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–140

```
139 Возвращает s.begin()
```

<a id="sym-1752881"></a>

## boost::spirit::traits::extract_c_string::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree_traits.hpp, строка 150 · function

```
char const * boost::spirit::traits::extract_c_string::call(string & s)
```

Возвращает результат s.c_str без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 150–153

```
152 Возвращает s.c_str()
```

<a id="sym-1752882"></a>

## boost::spirit::traits::extract_c_string::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree_traits.hpp, строка 155 · function

```
char const * boost::spirit::traits::extract_c_string::call(string const & s)
```

Возвращает результат s.c_str без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 155–158

```
157 Возвращает s.c_str()
```

<a id="sym-1752883"></a>

## boost::spirit::traits::detail::assign_to_utree_visitor::assign_to_utree_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree_traits.hpp, строка 190 · function

```
boost::spirit::traits::detail::assign_to_utree_visitor::assign_to_utree_visitor(utree & ut)
```

AST · строки 190–190

```
190 Инициализирует — : ut_(ut)
190 Пустое тело функции.
```

<a id="sym-1752884"></a>

## boost::spirit::traits::detail::assign_to_utree_visitor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree_traits.hpp, строка 193 · function

```
void boost::spirit::traits::detail::assign_to_utree_visitor::operator ()(T & val) const
```

Выполняет присваивание ut_ из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 193–196

```
195 Записывает в ut_ значение val
```

<a id="sym-1752885"></a>

## boost::spirit::traits::assign_to_container_from_value::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree_traits.hpp, строка 207 · function

```
void boost::spirit::traits::assign_to_container_from_value::call(variant<BOOST_VARIANT_ENUM_PARAMS (T)> const & val,utree & attr)
```

AST · строки 207–210

```
209 Вызывает apply_visitor(detail::assign_to_utree_visitor(attr), val)
```

<a id="sym-1752886"></a>

## boost::spirit::traits::assign_to_container_from_value::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree_traits.hpp, строка 220 · function

```
void boost::spirit::traits::assign_to_container_from_value::call(Attribute const & val,utree & attr,mpl::false_)
```

AST · строки 220–226

```
222 Если (attr.empty())
223   Записывает в attr значение val
224 Иначе
225   Вызывает push_back(attr, val)
```

<a id="sym-1752887"></a>

## boost::spirit::traits::assign_to_container_from_value::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree_traits.hpp, строка 229 · function

```
void boost::spirit::traits::assign_to_container_from_value::call(Attribute const & val,utree & attr,mpl::true_)
```

AST · строки 229–241

```
231 Операция — typedef typename traits::container_iterator<Attribute const>::type iterator_type;
235 Если (attr.empty())
236   Записывает в attr значение empty_list
238 Объявляет — iterator_type end = traits::end(val);
239 Цикл — for (iterator_type i = traits::begin(val); i != end; traits::next(i))
240   Вызывает push_back(attr, traits::deref(i))
```

<a id="sym-1752888"></a>

## boost::spirit::traits::assign_to_container_from_value::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree_traits.hpp, строка 243 · function

```
void boost::spirit::traits::assign_to_container_from_value::call(Attribute const & val,utree & attr)
```

AST · строки 243–246

```
245 Вызывает call(val, attr, is_container<Attribute>())
```

<a id="sym-1752889"></a>

## boost::spirit::traits::assign_to_container_from_value::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree_traits.hpp, строка 255 · function

```
void boost::spirit::traits::assign_to_container_from_value::call(utree const & val,utree & attr)
```

AST · строки 255–270

```
257 Если (attr.empty())
258   Записывает в attr значение val
260 Иначе
260   Если (detail::is_list(val))
261     Операция — typedef utree::const_iterator iterator_type;
263     Объявляет — iterator_type end = traits::end(val);
264     Цикл — for (iterator_type i = traits::begin(val); i != end; traits::next(i))
265       Вызывает push_back(attr, traits::deref(i))
267   Иначе
268     Вызывает push_back(attr, val)
```

<a id="sym-1752890"></a>

## boost::spirit::traits::assign_to_container_from_value::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree_traits.hpp, строка 283 · function

```
void boost::spirit::traits::assign_to_container_from_value::call(utree const & val,utree & attr)
```

Передаёт управление push_back с аргументами attr, val. Сам вызов записан как отдельная инструкция.

AST · строки 283–286

```
285 Вызывает push_back(attr, val)
```

<a id="sym-1752891"></a>

## boost::spirit::traits::assign_to_container_from_value::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree_traits.hpp, строка 304 · function

```
void boost::spirit::traits::assign_to_container_from_value::call(utf8_string_type const & val,utree & attr)
```

AST · строки 304–310

```
306 Если (attr.empty())
307   Записывает в attr значение val
308 Иначе
309   Вызывает push_back(attr, val)
```

<a id="sym-1752892"></a>

## boost::spirit::traits::assign_to_container_from_value::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree_traits.hpp, строка 317 · function

```
void boost::spirit::traits::assign_to_container_from_value::call(utf8_symbol_type const & val,utree & attr)
```

AST · строки 317–323

```
319 Если (attr.empty())
320   Записывает в attr значение val
321 Иначе
322   Вызывает push_back(attr, val)
```

<a id="sym-1752893"></a>

## boost::spirit::traits::assign_to_container_from_value::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree_traits.hpp, строка 329 · function

```
void boost::spirit::traits::assign_to_container_from_value::call(binary_string_type const & val,utree & attr)
```

AST · строки 329–335

```
331 Если (attr.empty())
332   Записывает в attr значение val
333 Иначе
334   Вызывает push_back(attr, val)
```

<a id="sym-1752894"></a>

## boost::spirit::traits::assign_to_container_from_value::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree_traits.hpp, строка 341 · function

```
void boost::spirit::traits::assign_to_container_from_value::call(utf8_symbol_range_type const & val,utree & attr)
```

AST · строки 341–347

```
343 Если (attr.empty())
344   Записывает в attr значение val
345 Иначе
346   Вызывает push_back(attr, val)
```

<a id="sym-1752895"></a>

## boost::spirit::traits::assign_to_container_from_value::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree_traits.hpp, строка 353 · function

```
void boost::spirit::traits::assign_to_container_from_value::call(binary_range_type const & val,utree & attr)
```

AST · строки 353–359

```
355 Если (attr.empty())
356   Записывает в attr значение val
357 Иначе
358   Вызывает push_back(attr, val)
```

<a id="sym-1752896"></a>

## boost::spirit::traits::assign_to_container_from_value::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree_traits.hpp, строка 365 · function

```
void boost::spirit::traits::assign_to_container_from_value::call(std::string const & val,utree & attr)
```

AST · строки 365–371

```
367 Если (attr.empty())
368   Записывает в attr значение val
369 Иначе
370   Вызывает push_back(attr, val)
```

<a id="sym-1752897"></a>

## boost::spirit::traits::assign_to_attribute_from_iterators::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree_traits.hpp, строка 381 · function

```
void boost::spirit::traits::assign_to_attribute_from_iterators::call(Iterator const & first,Iterator const & last,utree & attr)
```

AST · строки 381–389

```
383 Если (attr.empty())
384   Вызывает attr.assign(first, last)
385 Иначе
386   Цикл — for (Iterator i = first; i != last; ++i)
387     Вызывает push_back(attr, traits::deref(i))
```

<a id="sym-1752898"></a>

## boost::spirit::traits::detail::attribute_as_string_type::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree_traits.hpp, строка 400 · function

```
type boost::spirit::traits::detail::attribute_as_string_type::call(utree const & attr)
```

AST · строки 400–403

```
402 Возвращает boost::get<utf8_string_range_type>(attr)
```

<a id="sym-1752899"></a>

## boost::spirit::traits::detail::attribute_as_string_type::is_valid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree_traits.hpp, строка 405 · function

```
bool boost::spirit::traits::detail::attribute_as_string_type::is_valid(utree const & attr)
```

AST · строки 405–419

```
407 Выбор ветви — switch (traits::which(attr))
409   Ветка utree_type::reference_type
410     Возвращает is_valid(attr.deref())
412   Ветка utree_type::string_range_type
413   Ветка utree_type::string_type
414     Возвращает true
416   Ветка default
417     Возвращает false
```

<a id="sym-1752900"></a>

## boost::spirit::traits::detail::attribute_as_symbol_type::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree_traits.hpp, строка 445 · function

```
type boost::spirit::traits::detail::attribute_as_symbol_type::call(utree const & attr)
```

AST · строки 445–448

```
447 Возвращает boost::get<utf8_symbol_range_type>(attr)
```

<a id="sym-1752901"></a>

## boost::spirit::traits::detail::attribute_as_symbol_type::is_valid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree_traits.hpp, строка 450 · function

```
bool boost::spirit::traits::detail::attribute_as_symbol_type::is_valid(utree const & attr)
```

AST · строки 450–463

```
452 Выбор ветви — switch (traits::which(attr))
454   Ветка utree_type::reference_type
455     Возвращает is_valid(attr.deref())
457   Ветка utree_type::symbol_type
458     Возвращает true
460   Ветка default
461     Возвращает false
```

<a id="sym-1752902"></a>

## boost::spirit::traits::detail::attribute_as_binary_string_type::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree_traits.hpp, строка 489 · function

```
type boost::spirit::traits::detail::attribute_as_binary_string_type::call(utree const & attr)
```

AST · строки 489–492

```
491 Возвращает boost::get<binary_range_type>(attr)
```

<a id="sym-1752903"></a>

## boost::spirit::traits::detail::attribute_as_binary_string_type::is_valid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree_traits.hpp, строка 494 · function

```
bool boost::spirit::traits::detail::attribute_as_binary_string_type::is_valid(utree const & attr)
```

AST · строки 494–507

```
496 Выбор ветви — switch (traits::which(attr))
498   Ветка utree_type::reference_type
499     Возвращает is_valid(attr.deref())
501   Ветка utree_type::binary_type
502     Возвращает true
504   Ветка default
505     Возвращает false
```

<a id="sym-1752904"></a>

## boost::spirit::traits::push_back_container::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree_traits.hpp, строка 526 · function

```
bool boost::spirit::traits::push_back_container::call(utree & c,T const & val)
```

AST · строки 526–546

```
528 Выбор ветви — switch (traits::which(c))
530   Ветка utree_type::invalid_type
531   Ветка utree_type::nil_type
532   Ветка utree_type::list_type
533     Вызывает c.push_back(val)
534     Выходит из ближайшего цикла или switch — break;
536   Ветка default
538     Объявляет — utree ut;
539     Вызывает ut.push_back(c)
540     Вызывает ut.push_back(val)
541     Вызывает c.swap(ut)
543     Выходит из ближайшего цикла или switch — break;
545 Возвращает true
```

<a id="sym-1752905"></a>

## boost::spirit::traits::make_container_attribute::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree_traits.hpp, строка 559 · function

```
void boost::spirit::traits::make_container_attribute::call(utree & ut)
```

AST · строки 559–570

```
561 Если (!detail::is_list(ut))
562   Если (detail::is_uninitialized(ut))
563     Записывает в ut значение empty_list
564   Иначе
565     Объявляет — utree retval (empty_list);
566     Вызывает retval.push_back(ut)
567     Вызывает ut.swap(retval)
```

<a id="sym-1752906"></a>

## boost::spirit::traits::print_attribute_debug::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree_traits.hpp, строка 597 · function

```
void boost::spirit::traits::print_attribute_debug::call(Out & out,utree const & val)
```

AST · строки 597–600

```
599 Операция — out << val
```

<a id="sym-1752907"></a>

## boost::spirit::traits::optional_attribute::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree_traits.hpp, строка 769 · function

```
type boost::spirit::traits::optional_attribute::call(utree const & val)
```

AST · строки 769–772

```
771 Возвращает val
```

<a id="sym-1752908"></a>

## boost::spirit::traits::optional_attribute::is_valid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree_traits.hpp, строка 775 · function

```
bool boost::spirit::traits::optional_attribute::is_valid(utree const & val)
```

AST · строки 775–778

```
777 Возвращает !detail::is_uninitialized(val)
```

<a id="sym-1752909"></a>

## boost::spirit::traits::compute_compatible_component_variant::is_compatible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree_traits.hpp, строка 836 · function

```
bool boost::spirit::traits::compute_compatible_component_variant::is_compatible(int d)
```

Результат определяет оператор == для левого операнда d и правого операнда utree_type::list_type.

AST · строки 836–839

```
838 Возвращает d == utree_type::list_type
```

<a id="sym-1752910"></a>

## boost::spirit::traits::compute_compatible_component_variant::is_compatible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree_traits.hpp, строка 849 · function

```
bool boost::spirit::traits::compute_compatible_component_variant::is_compatible(int d)
```

Результат определяет оператор == для левого операнда d и правого операнда utree_type::list_type.

AST · строки 849–852

```
851 Возвращает d == utree_type::list_type
```

<a id="sym-1752911"></a>

## boost::spirit::traits::compute_compatible_component_variant::is_compatible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree_traits.hpp, строка 861 · function

```
bool boost::spirit::traits::compute_compatible_component_variant::is_compatible(int d)
```

Результат определяет оператор == для левого операнда d и правого операнда utree_type::invalid_type.

AST · строки 861–864

```
863 Возвращает d == utree_type::invalid_type
```

<a id="sym-1752912"></a>

## boost::spirit::traits::compute_compatible_component_variant::is_compatible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree_traits.hpp, строка 873 · function

```
bool boost::spirit::traits::compute_compatible_component_variant::is_compatible(int d)
```

Результат определяет оператор == для левого операнда d и правого операнда utree_type::nil_type.

AST · строки 873–876

```
875 Возвращает d == utree_type::nil_type
```

<a id="sym-1752913"></a>

## boost::spirit::traits::compute_compatible_component_variant::is_compatible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree_traits.hpp, строка 885 · function

```
bool boost::spirit::traits::compute_compatible_component_variant::is_compatible(int d)
```

Результат определяет оператор == для левого операнда d и правого операнда utree_type::bool_type.

AST · строки 885–888

```
887 Возвращает d == utree_type::bool_type
```

<a id="sym-1752914"></a>

## boost::spirit::traits::compute_compatible_component_variant::is_compatible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree_traits.hpp, строка 897 · function

```
bool boost::spirit::traits::compute_compatible_component_variant::is_compatible(int d)
```

Результат определяет оператор == для левого операнда d и правого операнда utree_type::int_type.

AST · строки 897–900

```
899 Возвращает d == utree_type::int_type
```

<a id="sym-1752915"></a>

## boost::spirit::traits::compute_compatible_component_variant::is_compatible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree_traits.hpp, строка 909 · function

```
bool boost::spirit::traits::compute_compatible_component_variant::is_compatible(int d)
```

Результат определяет оператор == для левого операнда d и правого операнда utree_type::double_type.

AST · строки 909–912

```
911 Возвращает d == utree_type::double_type
```

<a id="sym-1752916"></a>

## boost::spirit::traits::compute_compatible_component_variant::is_compatible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree_traits.hpp, строка 922 · function

```
bool boost::spirit::traits::compute_compatible_component_variant::is_compatible(int d)
```

Результат определяет оператор == для левого операнда d и правого операнда utree_type::string_type.

AST · строки 922–925

```
924 Возвращает d == utree_type::string_type
```

<a id="sym-1752917"></a>

## boost::spirit::traits::compute_compatible_component_variant::is_compatible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree_traits.hpp, строка 935 · function

```
bool boost::spirit::traits::compute_compatible_component_variant::is_compatible(int d)
```

Результат определяет оператор == для левого операнда d и правого операнда utree_type::string_type.

AST · строки 935–938

```
937 Возвращает d == utree_type::string_type
```

<a id="sym-1752918"></a>

## boost::spirit::traits::compute_compatible_component_variant::is_compatible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree_traits.hpp, строка 948 · function

```
bool boost::spirit::traits::compute_compatible_component_variant::is_compatible(int d)
```

Результат определяет оператор == для левого операнда d и правого операнда utree_type::symbol_type.

AST · строки 948–951

```
950 Возвращает d == utree_type::symbol_type
```

<a id="sym-1752919"></a>

## boost::spirit::traits::compute_compatible_component_variant::is_compatible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree_traits.hpp, строка 961 · function

```
bool boost::spirit::traits::compute_compatible_component_variant::is_compatible(int d)
```

Результат определяет оператор == для левого операнда d и правого операнда utree_type::symbol_type.

AST · строки 961–964

```
963 Возвращает d == utree_type::symbol_type
```

<a id="sym-1752920"></a>

## boost::spirit::traits::compute_compatible_component_variant::is_compatible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree_traits.hpp, строка 974 · function

```
bool boost::spirit::traits::compute_compatible_component_variant::is_compatible(int d)
```

Результат определяет оператор == для левого операнда d и правого операнда utree_type::binary_type.

AST · строки 974–977

```
976 Возвращает d == utree_type::binary_type
```

<a id="sym-1752921"></a>

## boost::spirit::traits::compute_compatible_component_variant::is_compatible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree_traits.hpp, строка 987 · function

```
bool boost::spirit::traits::compute_compatible_component_variant::is_compatible(int d)
```

Результат определяет оператор == для левого операнда d и правого операнда utree_type::binary_type.

AST · строки 987–990

```
989 Возвращает d == utree_type::binary_type
```

<a id="sym-1752922"></a>

## boost::spirit::traits::compute_compatible_component_variant::is_compatible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree_traits.hpp, строка 999 · function

```
bool boost::spirit::traits::compute_compatible_component_variant::is_compatible(int d)
```

AST · строки 999–1003

```
1001 Возвращает d >= utree_type::invalid_type && d <= utree_type::reference_type
```

<a id="sym-1752923"></a>

## boost::spirit::traits::compute_compatible_component_variant::is_compatible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree_traits.hpp, строка 1013 · function

```
bool boost::spirit::traits::compute_compatible_component_variant::is_compatible(int d)
```

AST · строки 1013–1017

```
1015 Возвращает d >= utree_type::invalid_type && d <= utree_type::reference_type
```

<a id="sym-1752924"></a>

## boost::spirit::traits::compute_compatible_component_variant::is_compatible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree_traits.hpp, строка 1028 · function

```
bool boost::spirit::traits::compute_compatible_component_variant::is_compatible(int d)
```

Результат определяет оператор == для левого операнда d и правого операнда utree_type::list_type.

AST · строки 1028–1031

```
1030 Возвращает d == utree_type::list_type
```

<a id="sym-1752925"></a>

## boost::spirit::traits::symbols_lookup::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree_traits.hpp, строка 1045 · function

```
type boost::spirit::traits::symbols_lookup::call(utree const & t)
```

AST · строки 1045–1049

```
1047 Объявляет — utf8_symbol_range_type r = boost::get<utf8_symbol_range_type>(t);
1048 Возвращает std::string(traits::begin(r), traits::end(r))
```

<a id="sym-1752926"></a>

## boost::spirit::traits::symbols_lookup::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree_traits.hpp, строка 1057 · function

```
type boost::spirit::traits::symbols_lookup::call(utf8_symbol_type const & t)
```

AST · строки 1057–1060

```
1059 Возвращает t
```

<a id="sym-1752927"></a>

## boost::spirit::traits::detail::get_or_deref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree_traits.hpp, строка 1067 · function

```
T boost::spirit::traits::detail::get_or_deref(utree const & t)
```

AST · строки 1067–1072

```
1069 Если (detail::is_list(t))
1070   Возвращает boost::get<T>(t.front())
1071 Возвращает boost::get<T>(t)
```

<a id="sym-1752928"></a>

## boost::spirit::traits::extract_from_container::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree_traits.hpp, строка 1081 · function

```
type boost::spirit::traits::extract_from_container::call(utree const &,Context &)
```

AST · строки 1081–1084

```
1083 Возвращает nil
```

<a id="sym-1752929"></a>

## boost::spirit::traits::extract_from_container::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree_traits.hpp, строка 1093 · function

```
type boost::spirit::traits::extract_from_container::call(utree const & t,Context &)
```

AST · строки 1093–1097

```
1095 Объявляет — utf8_symbol_range_type r = detail::get_or_deref<utf8_symbol_range_type>(t);
1096 Возвращает r.front()
```

<a id="sym-1752930"></a>

## boost::spirit::traits::extract_from_container::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree_traits.hpp, строка 1106 · function

```
type boost::spirit::traits::extract_from_container::call(utree const & t,Context &)
```

AST · строки 1106–1109

```
1108 Возвращает detail::get_or_deref<bool>(t)
```

<a id="sym-1752931"></a>

## boost::spirit::traits::extract_from_container::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree_traits.hpp, строка 1118 · function

```
type boost::spirit::traits::extract_from_container::call(utree const & t,Context &)
```

AST · строки 1118–1121

```
1120 Возвращает detail::get_or_deref<int>(t)
```

<a id="sym-1752932"></a>

## boost::spirit::traits::extract_from_container::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree_traits.hpp, строка 1130 · function

```
type boost::spirit::traits::extract_from_container::call(utree const & t,Context &)
```

AST · строки 1130–1133

```
1132 Возвращает detail::get_or_deref<double>(t)
```

<a id="sym-1752933"></a>

## boost::spirit::traits::extract_from_container::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree_traits.hpp, строка 1142 · function

```
type boost::spirit::traits::extract_from_container::call(utree const & t,Context &)
```

AST · строки 1142–1146

```
1144 Объявляет — utf8_string_range_type r = detail::get_or_deref<utf8_string_range_type>(t);
1145 Возвращает type(traits::begin(r), traits::end(r))
```

<a id="sym-1752934"></a>

## boost::spirit::traits::extract_from_container::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree_traits.hpp, строка 1155 · function

```
type boost::spirit::traits::extract_from_container::call(utree const & t,Context &)
```

AST · строки 1155–1159

```
1157 Объявляет — utf8_symbol_range_type r = detail::get_or_deref<utf8_symbol_range_type>(t);
1158 Возвращает type(traits::begin(r), traits::end(r))
```

<a id="sym-1752935"></a>

## boost::spirit::traits::extract_from_container::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree_traits.hpp, строка 1168 · function

```
type boost::spirit::traits::extract_from_container::call(utree const & t,Context &)
```

AST · строки 1168–1172

```
1170 Объявляет — utf8_string_range_type r = detail::get_or_deref<utf8_string_range_type>(t);
1171 Возвращает type(traits::begin(r), traits::end(r))
```

<a id="sym-1752936"></a>

## boost::spirit::traits::transform_attribute::pre

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree_traits.hpp, строка 1181 · function

```
type boost::spirit::traits::transform_attribute::pre(utree const &)
```

AST · строки 1181–1184

```
1183 Возвращает nil
```

<a id="sym-1752937"></a>

## boost::spirit::traits::transform_attribute::pre

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree_traits.hpp, строка 1192 · function

```
type boost::spirit::traits::transform_attribute::pre(utree const & t)
```

AST · строки 1192–1196

```
1194 Объявляет — utf8_string_range_type r = detail::get_or_deref<utf8_string_range_type>(t);
1195 Возвращает r.front()
```

<a id="sym-1752938"></a>

## boost::spirit::traits::transform_attribute::pre

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree_traits.hpp, строка 1204 · function

```
type boost::spirit::traits::transform_attribute::pre(utree const & t)
```

AST · строки 1204–1207

```
1206 Возвращает detail::get_or_deref<bool>(t)
```

<a id="sym-1752939"></a>

## boost::spirit::traits::transform_attribute::pre

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree_traits.hpp, строка 1215 · function

```
type boost::spirit::traits::transform_attribute::pre(utree const & t)
```

AST · строки 1215–1218

```
1217 Возвращает detail::get_or_deref<int>(t)
```

<a id="sym-1752940"></a>

## boost::spirit::traits::transform_attribute::pre

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree_traits.hpp, строка 1226 · function

```
type boost::spirit::traits::transform_attribute::pre(utree const & t)
```

AST · строки 1226–1229

```
1228 Возвращает detail::get_or_deref<double>(t)
```

<a id="sym-1752941"></a>

## boost::spirit::traits::transform_attribute::pre

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree_traits.hpp, строка 1238 · function

```
type boost::spirit::traits::transform_attribute::pre(utree const & t)
```

AST · строки 1238–1242

```
1240 Объявляет — utf8_string_range_type r = detail::get_or_deref<utf8_string_range_type>(t);
1241 Возвращает type(traits::begin(r), traits::end(r))
```

<a id="sym-1752942"></a>

## boost::spirit::traits::karma::domain::pre

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree_traits.hpp, строка 1253 · function

```
type boost::spirit::traits::karma::domain::pre(iterator_range<Iterator> const & t)
```

AST · строки 1253–1260

```
1256 Объявляет — Iterator it = t.begin();
1257 Объявляет — utree result(boost::ref(*it));
1258 Операция — ++it
1259 Возвращает result
```

<a id="sym-1752943"></a>

## boost::spirit::traits::transform_attribute::pre

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree_traits.hpp, строка 1269 · function

```
type boost::spirit::traits::transform_attribute::pre(utree const & t)
```

AST · строки 1269–1273

```
1271 Объявляет — utf8_string_range_type r = detail::get_or_deref<utf8_string_range_type>(t);
1272 Возвращает type(traits::begin(r), traits::end(r))
```

<a id="sym-1752944"></a>

## boost::spirit::traits::transform_attribute::pre

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree_traits.hpp, строка 1281 · function

```
type boost::spirit::traits::transform_attribute::pre(utree const & t)
```

AST · строки 1281–1285

```
1283 Объявляет — utf8_symbol_range_type r = detail::get_or_deref<utf8_symbol_range_type>(t);
1284 Возвращает type(traits::begin(r), traits::end(r))
```

<a id="sym-1752945"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/utree/utree_traits_fwd.hpp, строка 21 · prototype

```
T boost::get(boost::spirit::utree const & x)
```

[Разбор связанной реализации](symbols-1753.md#sym-1752874)

<a id="sym-1752946"></a>

## boost::spirit::x3::any_parser::any_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/auxiliary/any_parser.hpp, строка 38 · prototype

```
boost::spirit::x3::any_parser::any_parser()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1752947"></a>

## boost::spirit::x3::any_parser::any_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/auxiliary/any_parser.hpp, строка 42 · function

```
boost::spirit::x3::any_parser::any_parser(Expr const & expr)
```

AST · строки 42–43

```
43 Инициализирует — : _content(new holder<Expr>(expr))
43 Пустое тело функции.
```

<a id="sym-1752948"></a>

## boost::spirit::x3::any_parser::any_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/auxiliary/any_parser.hpp, строка 45 · function

```
boost::spirit::x3::any_parser::any_parser(any_parser const & other)
```

AST · строки 45–46

```
46 Инициализирует — : _content(other._content ? other._content->clone() : nullptr)
46 Пустое тело функции.
```

<a id="sym-1752949"></a>

## boost::spirit::x3::any_parser::any_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/auxiliary/any_parser.hpp, строка 48 · prototype

```
boost::spirit::x3::any_parser::any_parser(any_parser && other)
```

Явное объявление · строки 48–48

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1752950"></a>

## boost::spirit::x3::any_parser::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/auxiliary/any_parser.hpp, строка 50 · function

```
any_parser & boost::spirit::x3::any_parser::operator =(any_parser const & other)
```

Границы Ctags · строки 50–54

```
52 Вызывает _content.reset(other._content ? other._content->clone() : nullptr)
53 Возвращает *this
```

<a id="sym-1752951"></a>

## boost::spirit::x3::any_parser::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/auxiliary/any_parser.hpp, строка 56 · prototype

```
any_parser & boost::spirit::x3::any_parser::operator =(any_parser && other)
```

Явное объявление · строки 56–56

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1752952"></a>

## boost::spirit::x3::any_parser::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/auxiliary/any_parser.hpp, строка 59 · function

```
bool boost::spirit::x3::any_parser::parse(Iterator_ & first,Iterator_ const & last,Context_ const & context,unused_type,Attribute & attr) const
```

AST · строки 59–73

```
62 Вызывает BOOST_STATIC_ASSERT_MSG( (is_same<Iterator, Iterator_>::value) , "Incompatible iterator used" )
67 Вызывает BOOST_ASSERT_MSG( (_content != nullptr) , "Invalid use of uninitialized any_parser" )
72 Возвращает _content->parse(first, last, context, attr)
```

<a id="sym-1752953"></a>

## boost::spirit::x3::any_parser::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/auxiliary/any_parser.hpp, строка 76 · function

```
bool boost::spirit::x3::any_parser::parse(Iterator_ & first,Iterator_ const & last,Context_ const & context,unused_type,Attribute_ & attr_) const
```

AST · строки 76–86

```
79 Объявляет — Attribute attr;
80 Если (parse(first, last, context, unused, attr))
82   Вызывает traits::move_to(attr, attr_)
83   Возвращает true
85 Возвращает false
```

<a id="sym-1752954"></a>

## boost::spirit::x3::any_parser::get_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/auxiliary/any_parser.hpp, строка 88 · function

```
std::string boost::spirit::x3::any_parser::get_info() const
```

AST · строки 88–91

```
90 Возвращает _content ? _content->get_info() : ""
```

<a id="sym-1752955"></a>

## boost::spirit::x3::any_parser::placeholder::clone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/auxiliary/any_parser.hpp, строка 97 · prototype

```
placeholder * boost::spirit::x3::any_parser::placeholder::clone() const
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1752956"></a>

## boost::spirit::x3::any_parser::placeholder::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/auxiliary/any_parser.hpp, строка 99 · prototype

```
bool boost::spirit::x3::any_parser::placeholder::parse(Iterator & first,Iterator const & last,Context const & context,Attribute & attr) const
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1752957"></a>

## boost::spirit::x3::any_parser::placeholder::get_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/auxiliary/any_parser.hpp, строка 102 · prototype

```
std::string boost::spirit::x3::any_parser::placeholder::get_info() const
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1752958"></a>

## boost::spirit::x3::any_parser::placeholder::~placeholder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/auxiliary/any_parser.hpp, строка 104 · function

```
boost::spirit::x3::any_parser::placeholder::~placeholder()
```

AST · строки 104–104

```
104 Пустое тело функции.
```

<a id="sym-1752959"></a>

## boost::spirit::x3::any_parser::holder::holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/auxiliary/any_parser.hpp, строка 112 · function

```
boost::spirit::x3::any_parser::holder::holder(Expr const & p)
```

AST · строки 112–113

```
113 Инициализирует — : _parser(as_parser(p))
113 Пустое тело функции.
```

<a id="sym-1752960"></a>

## boost::spirit::x3::any_parser::holder::clone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/auxiliary/any_parser.hpp, строка 115 · function

```
holder * boost::spirit::x3::any_parser::holder::clone() const
```

AST · строки 115–118

```
117 Возвращает new holder(*this)
```

<a id="sym-1752961"></a>

## boost::spirit::x3::any_parser::holder::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/auxiliary/any_parser.hpp, строка 120 · function

```
bool boost::spirit::x3::any_parser::holder::parse(Iterator & first,Iterator const & last,Context const & context,Attribute & attr) const
```

Возвращает результат _parser.parse с аргументами first, last, context, unused, attr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–124

```
123 Возвращает _parser.parse(first, last, context, unused, attr)
```

<a id="sym-1752962"></a>

## boost::spirit::x3::any_parser::holder::get_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/auxiliary/any_parser.hpp, строка 126 · function

```
std::string boost::spirit::x3::any_parser::holder::get_info() const
```

Возвращает результат x3::what с аргументами _parser. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–129

```
128 Возвращает x3::what(_parser)
```

<a id="sym-1752963"></a>

## boost::spirit::x3::get_info::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/auxiliary/any_parser.hpp, строка 142 · function

```
std::string boost::spirit::x3::get_info::operator ()(any_parser<Iterator,Attribute,Context> const & p) const
```

Возвращает результат p.get_info без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–146

```
145 Возвращает p.get_info()
```

<a id="sym-1752964"></a>

## boost::spirit::x3::detail::array_helper::array_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/auxiliary/attr.hpp, строка 35 · function

```
boost::spirit::x3::detail::array_helper::array_helper(Value const (& value)[N])
```

AST · строки 35–36

```
36 Инициализирует — : value_{ value[Is]... }
36 Пустое тело функции.
```

<a id="sym-1752965"></a>

## boost::spirit::x3::attr_parser::attr_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/auxiliary/attr.hpp, строка 55 · function

```
boost::spirit::x3::attr_parser::attr_parser(Value const & value)
```

AST · строки 55–56

```
56 Инициализирует — : value_(value)
56 Пустое тело функции.
```

<a id="sym-1752966"></a>

## boost::spirit::x3::attr_parser::attr_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/auxiliary/attr.hpp, строка 57 · function

```
boost::spirit::x3::attr_parser::attr_parser(Value && value)
```

AST · строки 57–58

```
58 Инициализирует — : value_(std::move(value))
58 Пустое тело функции.
```

<a id="sym-1752967"></a>

## boost::spirit::x3::attr_parser::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/auxiliary/attr.hpp, строка 62 · function

```
bool boost::spirit::x3::attr_parser::parse(Iterator &,Iterator const &,Context const &,RuleContext &,Attribute & attr_) const
```

AST · строки 62–68

```
66 Вызывает traits::move_to(value_, attr_)
67 Возвращает true
```

<a id="sym-1752968"></a>

## boost::spirit::x3::attr_parser::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/auxiliary/attr.hpp, строка 87 · function

```
bool boost::spirit::x3::attr_parser::parse(Iterator &,Iterator const &,Context const &,RuleContext &,Attribute & attr_) const
```

AST · строки 87–93

```
91 Вызывает traits::move_to(this->value_ + 0, this->value_ + N, attr_)
92 Возвращает true
```

<a id="sym-1752969"></a>

## boost::spirit::x3::get_info::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/auxiliary/attr.hpp, строка 100 · function

```
std::string boost::spirit::x3::get_info::operator ()(attr_parser<Value> const &) const
```

AST · строки 100–103

```
102 Возвращает "attr"
```

<a id="sym-1752970"></a>

## boost::spirit::x3::attr_gen::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/auxiliary/attr.hpp, строка 111 · function

```
attr_parser<typename remove_cv<typename remove_reference<Value>::type>::type> boost::spirit::x3::attr_gen::operator ()(Value && value) const
```

AST · строки 111–114

```
113 Возвращает { std::forward<Value>(value) }
```

<a id="sym-1752971"></a>

## boost::spirit::x3::eoi_parser::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/auxiliary/eoi.hpp, строка 23 · function

```
bool boost::spirit::x3::eoi_parser::parse(Iterator & first,Iterator const & last,Context const & context,unused_type,Attribute &) const
```

AST · строки 23–28

```
26 Вызывает x3::skip_over(first, last, context)
27 Возвращает first == last
```

<a id="sym-1752972"></a>

## boost::spirit::x3::get_info::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/auxiliary/eoi.hpp, строка 35 · function

```
result_type boost::spirit::x3::get_info::operator ()(eoi_parser const &) const
```

AST · строки 35–35

```
35 Возвращает "eoi"
```

<a id="sym-1752973"></a>

## boost::spirit::x3::eol_parser::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/auxiliary/eol.hpp, строка 23 · function

```
bool boost::spirit::x3::eol_parser::parse(Iterator & first,Iterator const & last,Context const & context,unused_type,Attribute &) const
```

AST · строки 23–42

```
26 Вызывает x3::skip_over(first, last, context)
27 Объявляет — Iterator iter = first;
28 Объявляет — bool matched = false;
29 Если (iter != last && *iter == '\r')
31   Записывает в matched значение true
32   Операция — ++iter
34 Если (iter != last && *iter == '\n')
36   Записывает в matched значение true
37   Операция — ++iter
40 Если (matched)
40   Записывает в first значение iter
41 Возвращает matched
```

<a id="sym-1752974"></a>

## boost::spirit::x3::get_info::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/auxiliary/eol.hpp, строка 49 · function

```
result_type boost::spirit::x3::get_info::operator ()(eol_parser const &) const
```

AST · строки 49–49

```
49 Возвращает "eol"
```

<a id="sym-1752975"></a>

## boost::spirit::x3::semantic_predicate::semantic_predicate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/auxiliary/eps.hpp, строка 23 · function

```
boost::spirit::x3::semantic_predicate::semantic_predicate(bool predicate)
```

AST · строки 23–24

```
24 Инициализирует — : predicate(predicate)
24 Пустое тело функции.
```

<a id="sym-1752976"></a>

## boost::spirit::x3::semantic_predicate::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/auxiliary/eps.hpp, строка 27 · function

```
bool boost::spirit::x3::semantic_predicate::parse(Iterator & first,Iterator const & last,Context const & context,unused_type,Attribute &) const
```

AST · строки 27–32

```
30 Вызывает x3::skip_over(first, last, context)
31 Возвращает predicate
```

<a id="sym-1752977"></a>

## boost::spirit::x3::lazy_semantic_predicate::lazy_semantic_predicate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/auxiliary/eps.hpp, строка 43 · function

```
boost::spirit::x3::lazy_semantic_predicate::lazy_semantic_predicate(F f)
```

AST · строки 43–44

```
44 Инициализирует — : f(f)
44 Пустое тело функции.
```

<a id="sym-1752978"></a>

## boost::spirit::x3::lazy_semantic_predicate::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/auxiliary/eps.hpp, строка 47 · function

```
bool boost::spirit::x3::lazy_semantic_predicate::parse(Iterator & first,Iterator const & last,Context const & context,unused_type,Attribute &) const
```

AST · строки 47–52

```
50 Вызывает x3::skip_over(first, last, context)
51 Возвращает f(x3::get<rule_context_tag>(context))
```

<a id="sym-1752979"></a>

## boost::spirit::x3::eps_parser::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/auxiliary/eps.hpp, строка 64 · function

```
bool boost::spirit::x3::eps_parser::parse(Iterator & first,Iterator const & last,Context const & context,RuleContext &,Attribute &) const
```

AST · строки 64–69

```
67 Вызывает x3::skip_over(first, last, context)
68 Возвращает true
```

<a id="sym-1752980"></a>

## boost::spirit::x3::eps_parser::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/auxiliary/eps.hpp, строка 71 · function

```
semantic_predicate boost::spirit::x3::eps_parser::operator ()(bool predicate) const
```

AST · строки 71–74

```
73 Возвращает { predicate }
```

<a id="sym-1752981"></a>

## boost::spirit::x3::eps_parser::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/auxiliary/eps.hpp, строка 77 · function

```
lazy_semantic_predicate<F> boost::spirit::x3::eps_parser::operator ()(F f) const
```

AST · строки 77–80

```
79 Возвращает { f }
```

<a id="sym-1752982"></a>

## boost::spirit::x3::guard::guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/auxiliary/guard.hpp, строка 32 · function

```
boost::spirit::x3::guard::guard(Subject const & subject,Handler handler)
```

AST · строки 32–33

```
33 Инициализирует — : base_type(subject), handler(handler)
33 Пустое тело функции.
```

<a id="sym-1752983"></a>

## boost::spirit::x3::guard::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/auxiliary/guard.hpp, строка 37 · function

```
bool boost::spirit::x3::guard::parse(Iterator & first,Iterator const & last,Context const & context,RuleContext & rcontext,Attribute & attr) const
```

AST с фрагментами · строки 37–84

```
40 Цикл — for (;;)
42   Объявляет — Iterator i = first;
44   Ветка препроцессора — #if BOOST_SPIRIT_X3_THROW_EXPECTATION_FAILURE
45     Фрагмент с неоднозначным синтаксисом — try
48   Если (this->subject.parse(i, last, context, rcontext, attr))
50     Записывает в first значение i
51     Возвращает true
55   Ветка препроцессора — #if BOOST_SPIRIT_X3_THROW_EXPECTATION_FAILURE
56     Вложенное определение — catch (expectation_failure<Iterator> const& x) {
```

<a id="sym-1752984"></a>

## boost::spirit::x3::binary_lit_parser::binary_lit_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/binary/binary.hpp, строка 34 · function

```
boost::spirit::x3::binary_lit_parser::binary_lit_parser(T n_)
```

AST · строки 34–35

```
35 Инициализирует — : n(n_)
35 Пустое тело функции.
```

<a id="sym-1752985"></a>

## boost::spirit::x3::binary_lit_parser::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/binary/binary.hpp, строка 38 · function

```
bool boost::spirit::x3::binary_lit_parser::parse(Iterator & first,Iterator const & last,Context const & context,unused_type,Attribute & attr_param) const
```

AST · строки 38–55

```
41 Вызывает x3::skip_over(first, last, context)
43 Объявляет — unsigned char const* bytes = n.data();
45 Объявляет — Iterator it = first;
46 Цикл — for (unsigned int i = 0; i < sizeof(n); ++i)
48   Если (it == last || *bytes++ != static_cast<unsigned char>(*it++))
49     Возвращает false
52 Записывает в first значение it
53 Вызывает x3::traits::move_to(n, attr_param)
54 Возвращает true
```

<a id="sym-1752986"></a>

## boost::spirit::x3::any_binary_parser::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/binary/binary.hpp, строка 70 · function

```
bool boost::spirit::x3::any_binary_parser::parse(Iterator & first,Iterator const & last,Context const & context,unused_type,Attribute & attr_param) const
```

AST · строки 70–95

```
73 Вызывает x3::skip_over(first, last, context)
76 Объявляет — alignas(T) unsigned char buf[sizeof(T)];
77 Объявляет — unsigned char * bytes = buf;
79 Объявляет — Iterator it = first;
80 Цикл — for (unsigned int i = 0; i < sizeof(T); ++i)
82   Если (it == last)
83     Возвращает false
84   Записывает в *bytes++ значение *it++
87 Записывает в first значение it
89 Операция — static_assert(bits % CHAR_BIT == 0, "Boost.Endian supports only multiples of CHAR_BIT");
91 Вызывает x3::traits::move_to( endian::endian_load<T, bits / CHAR_BIT, endian>(buf), attr_param)
94 Возвращает true
```

<a id="sym-1752987"></a>

## boost::spirit::x3::any_binary_parser::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/binary/binary.hpp, строка 97 · function

```
binary_lit_parser<T,endian,bits> boost::spirit::x3::any_binary_parser::operator ()(T n) const
```

AST · строки 97–100

```
99 Возвращает {n}
```

<a id="sym-1752988"></a>

## boost::spirit::x3::get_info::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/binary/binary.hpp, строка 134 · function

```
std::string boost::spirit::x3::get_info::operator ()(any_binary_parser<T,endian::order::little,bits> const &) const
```

AST · строки 134–137

```
136 Возвращает "little-endian binary"
```

<a id="sym-1752989"></a>

## boost::spirit::x3::get_info::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/binary/binary.hpp, строка 144 · function

```
std::string boost::spirit::x3::get_info::operator ()(any_binary_parser<T,endian::order::big,bits> const &) const
```

AST · строки 144–147

```
146 Возвращает "big-endian binary"
```

<a id="sym-1752990"></a>

## boost::spirit::x3::get_info::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/binary/binary.hpp, строка 154 · function

```
std::string boost::spirit::x3::get_info::operator ()(binary_lit_parser<T,endian::order::little,bits> const &) const
```

AST · строки 154–157

```
156 Возвращает "little-endian binary"
```

<a id="sym-1752991"></a>

## boost::spirit::x3::get_info::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/binary/binary.hpp, строка 164 · function

```
std::string boost::spirit::x3::get_info::operator ()(binary_lit_parser<T,endian::order::big,bits> const &) const
```

AST · строки 164–167

```
166 Возвращает "big-endian binary"
```

<a id="sym-1752992"></a>

## boost::spirit::x3::any_char::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/char/any_char.hpp, строка 25 · function

```
bool boost::spirit::x3::any_char::test(Char ch_,Context const &) const
```

Возвращает результат encoding::ischar с аргументами ch_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает encoding::ischar(ch_)
```

<a id="sym-1752993"></a>

## boost::spirit::x3::any_char::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/char/any_char.hpp, строка 31 · function

```
literal_char<Encoding> boost::spirit::x3::any_char::operator ()(Char ch) const
```

AST · строки 31–34

```
33 Возвращает { ch }
```

<a id="sym-1752994"></a>

## boost::spirit::x3::any_char::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/char/any_char.hpp, строка 37 · function

```
literal_char<Encoding> boost::spirit::x3::any_char::operator ()(const Char (& ch)[2]) const
```

AST · строки 37–40

```
39 Возвращает { ch[0] }
```

<a id="sym-1752995"></a>

## boost::spirit::x3::any_char::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/char/any_char.hpp, строка 43 · function

```
char_set<Encoding> boost::spirit::x3::any_char::operator ()(const Char (& ch)[N]) const
```

AST · строки 43–46

```
45 Возвращает { ch }
```

<a id="sym-1752996"></a>

## boost::spirit::x3::any_char::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/char/any_char.hpp, строка 49 · function

```
char_range<Encoding> boost::spirit::x3::any_char::operator ()(Char from,Char to) const
```

AST · строки 49–52

```
51 Возвращает { from, to }
```

<a id="sym-1752997"></a>

## boost::spirit::x3::any_char::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/char/any_char.hpp, строка 55 · function

```
char_range<Encoding> boost::spirit::x3::any_char::operator ()(Char (& from)[2],Char (& to)[2]) const
```

AST · строки 55–58

```
57 Возвращает { static_cast<char_type>(from[0]), static_cast<char_type>(to[0]) }
```

<a id="sym-1752998"></a>

## boost::spirit::x3::any_char::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/char/any_char.hpp, строка 61 · function

```
char_set<Encoding> boost::spirit::x3::any_char::operator ()(std::basic_string<Char> const & s) const
```

AST · строки 61–64

```
63 Возвращает { s }
```

<a id="sym-1752999"></a>

## boost::spirit::x3::standard::lit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/char/char.hpp, строка 24 · function

```
literal_char<char_encoding::standard,unused_type> boost::spirit::x3::standard::lit(char ch)
```

AST · строки 24–27

```
26 Возвращает { ch }
```

<a id="sym-1753000"></a>

## boost::spirit::x3::standard::lit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/char/char.hpp, строка 30 · function

```
literal_char<char_encoding::standard,unused_type> boost::spirit::x3::standard::lit(wchar_t ch)
```

AST · строки 30–33

```
32 Возвращает { ch }
```

