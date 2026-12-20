# Записи 331001–332000

[По модулям](README.md) · [Предыдущий том](symbols-0331.md) · [Следующий том](symbols-0333.md)

<a id="sym-331001"></a>

## cmu_indic_lex_ord_to_offset

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmu_indic_lex/cmu_indic_lex.c, строка 239 · function

```
int cmu_indic_lex_ord_to_offset(const int indic_ord)
```

AST · строки 239–271

```
240 Объявляет — int output=0;
241 Объявляет — int i;
242 Объявляет — int offset;
244 Записывает в i значение indic_ord
245 Если ((i >= 0x0900) && (i <= 0x097F))
246   Записывает в offset значение 0x0900
247 Если ((i >= 0x0980) && (i <= 0x09FF))
248   Записывает в offset значение 0x0980
249 Если ((i >= 0x0A00) && (i <= 0x0A7F))
250   Записывает в offset значение 0x0A00
251 Если ((i >= 0x0A80) && (i <= 0x0AFF))
252   Записывает в offset значение 0x0A80
253 Если ((i >= 0x0B00) && (i <= 0x0B7F))
254   Записывает в offset значение 0x0B00
255 Если ((i >= 0x0B80) && (i <= 0x0BFF))
256   Записывает в offset значение 0x0B80
257 Если ((i >= 0x0C00) && (i <= 0x0C7F))
258   Записывает в offset значение 0x0C00
259 Если ((i >= 0x0C80) && (i <= 0x0CFF))
260   Записывает в offset значение 0x0C80
261 Если ((i >= 0x0D00) && (i <= 0x0D7F))
262   Записывает в offset значение 0x0D00
264 Если (!offset)
265   Вызывает cst_errmsg("Indic language can not process character 0x%x\n", i)
266 Иначе
267   Записывает в output значение i - offset
270 Возвращает output
```

<a id="sym-331002"></a>

## cmu_indic_get_char_type

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmu_indic_lex/cmu_indic_lex.c, строка 273 · function

```
int cmu_indic_get_char_type(const cst_val * indic_char)
```

AST · строки 273–284

```
275 Объявляет — int c;
277 Если (!indic_char)
277   Возвращает IND_IGNORE
279 Записывает в c значение val_int(indic_char)
280 Если ((c < 0x0900) || (c > 0x0D7F))
281   Возвращает IND_IGNORE
282 Записывает в c значение cmu_indic_lex_ord_to_offset(c)
283 Возвращает cmu_indic_offset_char[c].type
```

<a id="sym-331003"></a>

## cmu_indic_get_char_phoneme

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmu_indic_lex/cmu_indic_lex.c, строка 286 · function

```
const char * cmu_indic_get_char_phoneme(const cst_val * indic_char)
```

AST · строки 286–327

```
288 Объявляет — int c;
290 Если (!indic_char)
290   Возвращает ""
292 Записывает в c значение val_int(indic_char)
298 Если ((c == 0x0C8F)||(c == 0x0CC7))
298   Возвращает "e:"
299 Если (c == 0x0C92)
299   Возвращает "o"
300 Если ((c == 0x0C93)||(c == 0x0CCB))
300   Возвращает "o:"
302 Если ((c == 0x0D0F)||(c == 0x0D47))
302   Возвращает "e:"
303 Если (c == 0x0D12)
303   Возвращает "o"
304 Если ((c == 0x0D13)||(c == 0x0D4B))
304   Возвращает "o:"
305 Если (c == 0x0D34)
305   Возвращает "zr"
306 Если (c == 0x0D31)
306   Возвращает "rr"
308 Если (c == 0x0A33)
308   Возвращает "l"
310 Если ((c == 0x0B8F)||(c == 0x0BC7))
310   Возвращает "e:"
311 Если (c == 0x0B92)
311   Возвращает "o"
312 Если ((c == 0x0B93)||(c == 0x0BCB))
312   Возвращает "o:"
313 Если (c == 0x0BA9)
313   Возвращает "n"
314 Если (c == 0x0BB1)
314   Возвращает "rr"
315 Если (c == 0x0BB4)
315   Возвращает "zr"
318 Если ((c == 0x0C0F)||(c == 0x0C47))
318   Возвращает "e:"
319 Если (c == 0x0C12)
319   Возвращает "o"
320 Если ((c == 0x0C13)||(c == 0x0C4B))
320   Возвращает "o:"
323 Записывает в c значение cmu_indic_lex_ord_to_offset(c)
326 Возвращает cmu_indic_offset_char[c].phoneme
```

<a id="sym-331004"></a>

## cmu_indic_lex_remove_ignore_chars

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmu_indic_lex/cmu_indic_lex.c, строка 329 · function

```
cst_val * cmu_indic_lex_remove_ignore_chars(const cst_val * indic_ords)
```

AST · строки 329–339

```
330 Объявляет — cst_val *output = 0;
331 Объявляет — const cst_val *v;
333 Цикл — for(v=indic_ords; v; v=val_cdr(v))
334   Если (cmu_indic_get_char_type(val_car(v)) == IND_IGNORE)
335     Переходит к следующей итерации — continue;
336   Записывает в output значение cons_val(val_car(v), output)
338 Возвращает val_reverse(output)
```

<a id="sym-331005"></a>

## cmu_indic_lex_map_nukta_chars

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmu_indic_lex/cmu_indic_lex.c, строка 341 · function

```
cst_val * cmu_indic_lex_map_nukta_chars(const cst_val * indic_ords)
```

AST · строки 341–389

```
342 Объявляет — cst_val *output = 0;
343 Объявляет — const cst_val *v;
344 Объявляет — int i;
345 Объявляет — int mapped_val;
347 Цикл — for(v=indic_ords; v; v=val_cdr(v))
348   Записывает в i значение val_int(val_car(v))
349   Если (val_cdr(v) && cmu_indic_get_char_type(val_car(val_cdr(v))) == IND_NUKTA)
350     Выбор ветви — switch (i)
352       Ветка 2325
352         Записывает в mapped_val значение 2392
352         Выходит из ближайшего цикла или switch — break;
353       Ветка 2326
353         Записывает в mapped_val значение 2393
353         Выходит из ближайшего цикла или switch — break;
354       Ветка 2327
354         Записывает в mapped_val значение 2394
354         Выходит из ближайшего цикла или switch — break;
355       Ветка 2332
355         Записывает в mapped_val значение 2395
355         Выходит из ближайшего цикла или switch — break;
356       Ветка 2337
356         Записывает в mapped_val значение 2396
356         Выходит из ближайшего цикла или switch — break;
357       Ветка 2338
357         Записывает в mapped_val значение 2397
357         Выходит из ближайшего цикла или switch — break;
358       Ветка 2347
358         Записывает в mapped_val значение 2398
358         Выходит из ближайшего цикла или switch — break;
359       Ветка 2351
359         Записывает в mapped_val значение 2399
359         Выходит из ближайшего цикла или switch — break;
362       Ветка 2465
362         Записывает в mapped_val значение 2524
362         Выходит из ближайшего цикла или switch — break;
363       Ветка 2566
363         Записывает в mapped_val значение 2525
363         Выходит из ближайшего цикла или switch — break;
364       Ветка 2479
364         Записывает в mapped_val значение 2527
364         Выходит из ближайшего цикла или switch — break;
367       Ветка 2962
367         Записывает в mapped_val значение 2964
367         Выходит из ближайшего цикла или switch — break;
370       Ветка 2582
370         Записывает в mapped_val значение 2649
370         Выходит из ближайшего цикла или switch — break;
371       Ветка 2583
371         Записывает в mapped_val значение 2650
371         Выходит из ближайшего цикла или switch — break;
372       Ветка 2588
372         Записывает в mapped_val значение 2651
372         Выходит из ближайшего цикла или switch — break;
373       Ветка 2603
373         Записывает в mapped_val значение 2654
373         Выходит из ближайшего цикла или switch — break;
374       Ветка 2610
374         Записывает в mapped_val значение 2610
374         Выходит из ближайшего цикла или switch — break;
375       Ветка 2616
375         Записывает в mapped_val значение 2614
375         Выходит из ближайшего цикла или switch — break;
377       Ветка default
378         Записывает в mapped_val значение i
379     Операция — ;
380     Записывает в output значение cons_val(int_val(mapped_val), output)
381     Записывает в v значение val_cdr(v)
382   Иначе
384     Записывает в output значение cons_val(val_car(v), output)
388 Возвращает val_reverse(output)
```

<a id="sym-331006"></a>

## cmu_indic_lex_ord_to_phones

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmu_indic_lex/cmu_indic_lex.c, строка 391 · function

```
cst_val * cmu_indic_lex_ord_to_phones(const cst_val * ords,int cmu_indic_variant_deletes_word_final_schwa,const cst_features * feats)
```

AST · строки 391–575

```
395 Объявляет — cst_val *in_ords = 0;
396 Объявляет — cst_val *t_ords = 0;
397 Объявляет — cst_val *out_phone_strings = 0;
398 Объявляет — cst_val *out_phones = 0;
400 Объявляет — const cst_val *prev_char = 0;
401 Объявляет — const cst_val *cur_char = 0;
402 Объявляет — const cst_val *next_char = 0;
403 Объявляет — const cst_val *remainder = 0;
404 Объявляет — const char *indic_variant = 0;
406 Объявляет — int cur_char_type = 0;
407 Объявляет — int next_char_type = 0;
408 Объявляет — int prev_char_type = 0;
410 Записывает в indic_variant значение get_param_string(feats, "variant", "none")
413 Записывает в in_ords значение cmu_indic_lex_remove_ignore_chars(ords)
415 Если (!in_ords)
416   Возвращает out_phones
420 Записывает в t_ords значение cmu_indic_lex_map_nukta_chars(in_ords)
421 Вызывает delete_val(in_ords)
422 Записывает в in_ords значение t_ords
424 Записывает в prev_char значение 0
425 Записывает в cur_char значение val_car(in_ords)
426 Если (val_cdr(in_ords))
427   Записывает в next_char значение val_car(val_cdr(in_ords))
428   Записывает в remainder значение val_cdr(val_cdr(in_ords))
430 Иначе
431   Записывает в next_char значение 0
432   Записывает в remainder значение 0
435 Цикл с условием — while (cur_char)
437   Записывает в cur_char_type значение cmu_indic_get_char_type(cur_char)
438   Если (prev_char)
439     Записывает в prev_char_type значение cmu_indic_get_char_type(prev_char)
440   Если (next_char)
441     Записывает в next_char_type значение cmu_indic_get_char_type(next_char)
442   Иначе
443     Записывает в next_char_type значение IND_IGNORE
445   Если (cur_char_type == IND_CONSONANT)
452     Если ((prev_char) && ((prev_char_type == IND_VISARGA) && (((cst_streq("J", cmu_indic_get_char_phoneme(cur_char))) || (cst_streq("p", cmu_indic_get_char_phoneme(cur_char)))) && (cst_streq(indic_variant,"tam")))))
460     Иначе
461       Записывает в out_phone_strings значение cons_val(string_val(cmu_indic_get_char_phoneme(cur_char)), out_phone_strings)
468       Если (!next_char)
469         Если ((!prev_char) || /* Always add schwa for one-char words */ (!cmu_indic_variant_deletes_word_final_schwa))
471           Записывает в out_phone_strings значение cons_val(string_val("A"), out_phone_strings)
472         Иначе
479       Иначе
480         Если ( (next_char_type != IND_VOWEL) && (next_char_type != IND_PUNC) && (next_char_type != IND_HALANT) && (next_char_type != IND_IGNORE))
484           Записывает в out_phone_strings значение cons_val(string_val("A"), out_phone_strings)
488   Иначе
488     Если ((cur_char_type == IND_VOWEL) || (cur_char_type == IND_INDEPENDENT_VOWEL) || (cur_char_type == IND_DIGIT))
492       Записывает в out_phone_strings значение cons_val(string_val(cmu_indic_get_char_phoneme(cur_char)), out_phone_strings)
495     Иначе
495       Если (cur_char_type == IND_HALANT)
497       Иначе
497         Если (cur_char_type == IND_AVAGRAHA)
499           Если (cmu_indic_get_char_type(prev_char) == IND_VOWEL)
500             Записывает в out_phone_strings значение cons_val(string_val(cmu_indic_get_char_phoneme(prev_char)), out_phone_strings)
504         Иначе
504           Если (cur_char_type == IND_ANUSWAAR)
508             Записывает в out_phone_strings значение cons_val(string_val("nX"),out_phone_strings)
510           Иначе
510             Если ((cur_char_type == IND_VISARGA) && (!cst_streq(indic_variant,"tam")))
514               Записывает в out_phone_strings значение cons_val(string_val("h"),out_phone_strings)
516             Иначе
516               Если ((cur_char_type == IND_VISARGA) && (cst_streq(indic_variant,"tam")))
519                 Если (next_char)
521                   Если (cst_streq("p", cmu_indic_get_char_phoneme(next_char)))
522                     Записывает в out_phone_strings значение cons_val(string_val("f"), out_phone_strings)
525                   Иначе
525                     Если (cst_streq("J", cmu_indic_get_char_phoneme(next_char)))
526                       Записывает в out_phone_strings значение cons_val(string_val("z"), out_phone_strings)
529                     Иначе
530                       Записывает в out_phone_strings значение cons_val(string_val("h"), out_phone_strings)
534                 Иначе
535                   Записывает в out_phone_strings значение cons_val(string_val("h"), out_phone_strings)
539               Иначе
539                 Если (cur_char_type == IND_ADDAK)
541                   Записывает в out_phone_strings значение cons_val(string_val(cmu_indic_get_char_phoneme(next_char)), out_phone_strings)
544                 Иначе
549   Записывает в prev_char значение cur_char
550   Записывает в cur_char значение next_char
551   Если (remainder)
552     Записывает в next_char значение val_car(remainder)
553     Записывает в remainder значение val_cdr(remainder)
554   Иначе
555     Записывает в next_char значение 0
562 Объявляет — const cst_val *v, *vx;
563 Объявляет — cst_val *ph;
564 Цикл — for(v=out_phone_strings; v; v=val_cdr(v))
565   Записывает в ph значение val_readlist_string(val_string(val_car(v)))
566   Цикл — for(vx=ph; vx; vx=val_cdr(vx))
567     Записывает в out_phones значение cons_val(val_car(vx), out_phones)
569   Вызывает delete_val(ph)
571 Вызывает delete_val(in_ords)
572 Вызывает delete_val(out_phone_strings)
573 Возвращает val_reverse(out_phones)
```

<a id="sym-331007"></a>

## cmu_indic_lex_kannada_spelling_postfixes

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmu_indic_lex/cmu_indic_lex.c, строка 577 · function

```
cst_val * cmu_indic_lex_kannada_spelling_postfixes(cst_val * in_phones)
```

AST · строки 577–598

```
579 Объявляет — const cst_val *p;
581 Записывает в p значение in_phones
583 Цикл — for ( ; p && val_cdr(p) ; p=val_cdr(p))
586   Если ((cst_streq(val_string(val_car(p)),"e")) && ((cst_streq(val_string(val_car(val_cdr(p))),"u:")) || (cst_streq(val_string(val_car(val_cdr(p))),"aI"))))
590     Если (cst_streq(val_string(val_car(val_cdr(p))),"u:"))
591       Вызывает replace_car(p,string_val("o"))
592     Иначе
593       Вызывает replace_car(p,string_val("aI"))
594     Вызывает set_cdr((cst_val *)p, val_cdr(val_cdr(p)))
597 Возвращает in_phones
```

<a id="sym-331008"></a>

## cmu_indic_lex_nasal_postfixes

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmu_indic_lex/cmu_indic_lex.c, строка 600 · function

```
cst_val * cmu_indic_lex_nasal_postfixes(cst_val * in_phones,const cst_features * feats)
```

AST · строки 600–656

```
606 Объявляет — char *tmpstr;
607 Объявляет — const cst_val *p;
609 Объявляет — const char *indic_variant = 0;
611 Записывает в indic_variant значение get_param_string(feats, "variant", "none")
614 Цикл — for( p=in_phones; p && val_cdr(p); p=val_cdr(p))
617   Если ((cmu_indic_is_vowel(val_string(val_car(p)))) && (cst_streq("nX", val_string(val_car(val_cdr(p))))) && ((!val_cdr(val_cdr(p))) || (!val_car(val_cdr(val_cdr(p))))))
622     Если (cst_streq(indic_variant,"kan") || cst_streq(indic_variant,"tel") || /* Dravidian languages don't nasalize */ cst_streq("A", val_string(val_car(p))))
626       Вызывает replace_car(val_cdr(p),string_val("m"))
627     Иначе
628       Записывает в tmpstr значение cst_strcat(val_string(val_car(p)),"nas")
629       Вызывает replace_car(p,string_val(tmpstr))
630       Вызывает cst_free(tmpstr)
631       Вызывает replace_cdr(p,val_cdr(val_cdr(p)))
633   Иначе
633     Если (cst_streq("nX", val_string(val_car(p))))
635       Объявляет — const char *next_c = val_string(phone_feature(&cmu_indic_phoneset, val_string(val_car(val_cdr(p))), "cplace"));
639       Объявляет — const char *repl_ph;
640       Если (next_c)
641         Выбор ветви — switch (next_c[0])
642           Ветка 'v'
642             Записывает в repl_ph значение "N"
642             Выходит из ближайшего цикла или switch — break;
643           Ветка 'p'
643             Записывает в repl_ph значение "n~"
643             Выходит из ближайшего цикла или switch — break;
644           Ветка 'a'
644             Записывает в repl_ph значение "nr"
644             Выходит из ближайшего цикла или switch — break;
645           Ветка 'd'
645             Записывает в repl_ph значение "nB"
645             Выходит из ближайшего цикла или switch — break;
646           Ветка 'l'
646             Записывает в repl_ph значение "m"
646             Выходит из ближайшего цикла или switch — break;
647           Ветка default
647             Записывает в repl_ph значение "nB"
648         Операция — ;
649         Вызывает replace_car(p,string_val(repl_ph))
655 Возвращает in_phones
```

<a id="sym-331009"></a>

## cmu_indic_lex_jnyan_replacement

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmu_indic_lex/cmu_indic_lex.c, строка 658 · function

```
cst_val * cmu_indic_lex_jnyan_replacement(cst_val * in_phones,const cst_features * feats)
```

AST · строки 658–681

```
662 Объявляет — const cst_val *p;
664 Объявляет — const char *indic_variant = 0;
666 Записывает в indic_variant значение get_param_string(feats, "variant", "none")
668 Цикл — for (p=in_phones; p && val_cdr(p); p=val_cdr(p))
670   Если ((cst_streq(val_string(val_car(p)),"J")) && (cst_streq(val_string(val_car(val_cdr(p))),"n~")))
673     Вызывает replace_car(p,string_val("g"))
674     Если (cst_streq(indic_variant,"hin"))
676       Вызывает replace_car(val_cdr(p),string_val("j"))
677     Записывает в p значение val_cdr(p)
680 Возвращает in_phones
```

<a id="sym-331010"></a>

## cmu_indic_lex_punjabi_vowel_postfixes

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmu_indic_lex/cmu_indic_lex.c, строка 683 · function

```
cst_val * cmu_indic_lex_punjabi_vowel_postfixes(cst_val * in_phones)
```

AST · строки 683–752

```
685 Объявляет — const cst_val *p;
687 Записывает в p значение in_phones
692 Если (p && val_cdr(p) && val_cdr(val_cdr(p)) && (cst_streq(val_string(val_car(val_cdr(p))),"nB")) && (cst_streq(val_string(val_car(val_cdr(val_cdr(p)))),"hv")) && ((cst_streq(val_string(val_car(p)),"i")) || (cst_streq(val_string(val_car(p)),"u"))))
698   Если (cst_streq(val_string(val_car(p)),"i"))
699     Вызывает replace_car(p,string_val("e"))
700   Иначе
700     Если (cst_streq(val_string(val_car(p)),"u"))
701       Вызывает replace_car(p,string_val("o"))
702   Записывает в p значение val_cdr(p)
703   Вызывает replace_car(p,string_val("hv"))
704   Вызывает set_cdr((cst_val *)p,cons_val(string_val("nB"),val_cdr(val_cdr(p))))
705   Возвращает in_phones
708 Цикл — for ( ; p && val_cdr(p); p=val_cdr(p))
711   Если ((cst_streq(val_string(val_car(p)),"A")) && (cst_streq(val_string(val_car(val_cdr(p))),"hv")) && val_cdr(val_cdr(p)) && (val_cdr(val_cdr(val_cdr(p)))) && ((cst_streq(val_string(val_car(val_cdr(val_cdr(p)))),"i")) || (cst_streq(val_string(val_car(val_cdr(val_cdr(p)))),"u"))))
717     Если (cst_streq(val_string(val_car(val_cdr(val_cdr(p)))),"i"))
718       Вызывает replace_car(p,string_val("aI"))
719     Иначе
719       Если (cst_streq(val_string(val_car(val_cdr(val_cdr(p)))),"u"))
720         Вызывает replace_car(p,string_val("aU"))
721     Вызывает set_cdr((cst_val *)p,cons_val(string_val("hv"),val_cdr(val_cdr(val_cdr(p)))))
722     Записывает в p значение val_cdr(val_cdr(p))
726   Иначе
726     Если (((cst_streq(val_string(val_car(p)),"i")) || (cst_streq(val_string(val_car(p)),"u"))) && val_cdr(val_cdr(p)) && (cst_streq(val_string(val_car(val_cdr(p))),"hv")))
731       Если (cst_streq(val_string(val_car(p)),"i"))
732         Вызывает replace_car(p,string_val("e"))
733       Иначе
733         Если (cst_streq(val_string(val_car(p)),"u"))
734           Вызывает replace_car(p,string_val("o"))
735       Записывает в p значение val_cdr(p)
739     Иначе
739       Если ((cst_streq(val_string(val_car(p)),"A:")) && val_cdr(val_cdr(p)) && ((cst_streq(val_string(val_car(val_cdr(p))),"u")) || (cst_streq(val_string(val_car(val_cdr(p))),"A"))) )
745         Если (cst_streq(val_string(val_car(val_cdr(p))),"u"))
746           Вызывает replace_car(p,string_val("aU"))
747         Вызывает set_cdr((cst_val *)p,val_cdr(val_cdr(p)))
748         Записывает в p значение val_cdr(p)
751 Возвращает in_phones
```

<a id="sym-331011"></a>

## cmu_indic_lex_punjabi_glide_postfixes

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmu_indic_lex/cmu_indic_lex.c, строка 755 · function

```
cst_val * cmu_indic_lex_punjabi_glide_postfixes(cst_val * in_phones)
```

AST · строки 755–809

```
757 Объявляет — const cst_val *p;
760 Цикл — for (p=in_phones; p && val_cdr(p); p=val_cdr(p))
762   Если (cmu_indic_is_vowel(val_string(val_car(val_cdr(p)))) && ((cst_streq(val_string(val_car(p)),"i")) || (cst_streq(val_string(val_car(p)),"u")) || (cst_streq(val_string(val_car(p)),"i:")) || (cst_streq(val_string(val_car(p)),"u:"))))
769     Если (cst_streq(val_string(val_car(p)),"i"))
770       Вызывает replace_car(p,string_val("j"))
771     Иначе
771       Если (cst_streq(val_string(val_car(p)),"u"))
772         Вызывает replace_car(p,string_val("v"))
775       Иначе
775         Если (cst_streq(val_string(val_car(p)),"i:"))
777           Вызывает replace_car(p,string_val("i"))
778           Вызывает set_cdr((cst_val *)p,cons_val(string_val("j"),val_cdr(p)))
780         Иначе
780           Если (cst_streq(val_string(val_car(p)),"u:"))
782             Вызывает replace_car(p,string_val("u"))
783             Вызывает set_cdr((cst_val *)p,cons_val(string_val("v"),val_cdr(p)))
785     Записывает в p значение val_cdr(p)
789   Иначе
789     Если (cst_streq(val_string(val_car(val_cdr(p))),"i") && cmu_indic_is_vowel(val_string(val_car(p))))
792       Записывает в p значение val_cdr(p)
793       Вызывает replace_car(p,string_val("j"))
797     Иначе
797       Если (cst_streq(val_string(val_car(val_cdr(p))),"i:") && cmu_indic_is_vowel(val_string(val_car(p))) && (val_cdr(val_cdr(p))) && cmu_indic_is_vowel(val_string(val_car(val_cdr(val_cdr(p))))))
802         Записывает в p значение val_cdr(p)
803         Вызывает replace_car(p,string_val("j"))
804         Вызывает set_cdr((cst_val *)p,cons_val(string_val("j"),val_cdr(p)))
805         Записывает в p значение val_cdr(p)
808 Возвращает in_phones
```

<a id="sym-331012"></a>

## cmu_indic_lex_tamil_tr_replacement

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmu_indic_lex/cmu_indic_lex.c, строка 811 · function

```
cst_val * cmu_indic_lex_tamil_tr_replacement(cst_val * in_phones)
```

AST · строки 811–827

```
814 Объявляет — const cst_val *p;
816 Цикл — for (p=in_phones; p && val_cdr(p); p=val_cdr(p))
818   Если ((cst_streq(val_string(val_car(p)),"rr")) && (cst_streq(val_string(val_car(val_cdr(p))),"rr")))
821     Вызывает replace_car(p,string_val("tr"))
822     Вызывает set_cdr((cst_val *)p,cons_val(string_val("tr"),val_cdr(p)))
823     Записывает в p значение val_cdr(val_cdr(p))
826 Возвращает in_phones
```

<a id="sym-331013"></a>

## cmu_indic_lex_tamil_nr_replacement

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmu_indic_lex/cmu_indic_lex.c, строка 829 · function

```
cst_val * cmu_indic_lex_tamil_nr_replacement(cst_val * in_phones)
```

AST · строки 829–845

```
832 Объявляет — const cst_val *p;
834 Цикл — for (p=in_phones; p && val_cdr(p); p=val_cdr(p))
836   Если ((cst_streq(val_string(val_car(p)),"n")) && (cst_streq(val_string(val_car(val_cdr(p))),"rr")))
839     Вызывает replace_car(p,string_val("nr"))
840     Вызывает set_cdr((cst_val *)p,cons_val(string_val("dr"),val_cdr(p)))
841     Записывает в p значение val_cdr(val_cdr(p))
844 Возвращает in_phones
```

<a id="sym-331014"></a>

## cmu_indic_lex_tamil_final_u

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmu_indic_lex/cmu_indic_lex.c, строка 847 · function

```
cst_val * cmu_indic_lex_tamil_final_u(cst_val * in_phones)
```

AST · строки 847–861

```
850 Объявляет — const cst_val *p;
852 Цикл — for (p=in_phones; p; p=val_cdr(p))
854   Если ((val_cdr(p) == NULL) && (cst_streq(val_string(val_car(p)),"u")))
857     Вызывает replace_car(p,string_val("uy"))
860 Возвращает in_phones
```

<a id="sym-331015"></a>

## cmu_indic_lex_tamil_voicing_postfixes

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmu_indic_lex/cmu_indic_lex.c, строка 864 · function

```
cst_val * cmu_indic_lex_tamil_voicing_postfixes(cst_val * phones)
```

AST · строки 864–941

```
867 Объявляет — const cst_val *p;
868 Объявляет — const char *next_phone, *this_phone;
869 Объявляет — const char *voice_ph, *len_ph;
871 Записывает в p значение phones
873 Если (p && (cst_streq(val_string(val_car(p)),"c")) && val_cdr(p) && !cst_streq(val_string(val_car(val_cdr(p))),"c"))
876   Вызывает replace_car(p,string_val("s"))
877   Записывает в p значение val_cdr(p)
880 Цикл — for( ; p && val_cdr(p); p=val_cdr(p))
882   Записывает в this_phone значение val_string(val_car(p))
883   Записывает в next_phone значение val_string(val_car(val_cdr(p)))
885   Если ((cst_streq(next_phone,"k")) || (cst_streq(next_phone,"c")) || (cst_streq(next_phone,"tr")) || (cst_streq(next_phone,"tB")) || (cst_streq(next_phone,"p")))
891     Если (cst_streq(next_phone,"k"))
891       Записывает в voice_ph значение "g"
891       Записывает в len_ph значение "G"
893     Иначе
893       Если (cst_streq(next_phone,"c"))
893         Записывает в voice_ph значение "J"
893         Записывает в len_ph значение "s"
895       Иначе
895         Если (cst_streq(next_phone,"tr"))
895           Записывает в voice_ph значение "dr"
895           Записывает в len_ph значение "rrh"
897         Иначе
897           Если (cst_streq(next_phone,"tB"))
897             Записывает в voice_ph значение "dB"
897             Записывает в len_ph значение "dh"
899           Иначе
899             Если (cst_streq(next_phone,"p"))
899               Записывает в voice_ph значение "b"
899               Записывает в len_ph значение "B"
901             Иначе
901               Записывает в voice_ph значение next_phone
901               Записывает в len_ph значение next_phone
904     Если ((!cmu_indic_is_vowel(this_phone)) && (cst_streq(val_string(phone_feature(&cmu_indic_phoneset, this_phone,"ctype")),"n")))
910       Вызывает replace_car(val_cdr(p),string_val(voice_ph))
911       Записывает в p значение val_cdr(p)
916     Иначе
916       Если ((cmu_indic_is_vowel(this_phone)) || (cst_streq(val_string(phone_feature(&cmu_indic_phoneset, this_phone,"ctype")),"r")))
922         Если ((val_cdr(val_cdr(p))) && (cmu_indic_is_vowel(val_string(val_car(val_cdr(val_cdr(p)))))))
926           Вызывает replace_car(val_cdr(p),string_val(len_ph))
927           Записывает в p значение val_cdr(p)
932       Иначе
932         Если ((cmu_indic_is_vowel(this_phone)) && (!val_cdr(val_cdr(p))))
935           Переходит к следующей итерации — continue;
940 Возвращает phones
```

<a id="sym-331016"></a>

## map_english_to_indic_phones

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmu_indic_lex/cmu_indic_lex.c, строка 1121 · function

```
cst_val * map_english_to_indic_phones(const char * indic_variant,const cst_val * english_phones)
```

AST · строки 1121–1182

```
1125 Объявляет — cst_val *ip = NULL;
1126 Объявляет — const cst_val *v;
1127 Объявляет — char *english_phone;
1128 Объявляет — int i;
1130 Цикл — for (v=english_phones; v; v=val_cdr(v))
1132   Записывает в english_phone значение cst_strdup(val_string(val_car(v)))
1134   Если (cst_streq(indic_variant, "tam"))
1136     Цикл — for (i=0; eng_to_tam_stress[i][0]; i++)
1138       Если (cst_streq(english_phone,eng_to_tam_stress[i][0]))
1140         Записывает в ip значение cons_val(string_val(eng_to_tam_stress[i][1]),ip)
1141         Если (eng_to_tam_stress[i][2])
1142           Записывает в ip значение cons_val(string_val(eng_to_tam_stress[i][2]),ip)
1147   Иначе
1147     Если (cst_streq(indic_variant, "kan"))
1149       Цикл — for (i=0; eng_to_kan_stress[i][0]; i++)
1151         Если (cst_streq(english_phone,eng_to_kan_stress[i][0]))
1153           Записывает в ip значение cons_val(string_val(eng_to_kan_stress[i][1]),ip)
1154           Если (eng_to_kan_stress[i][2])
1155             Записывает в ip значение cons_val(string_val(eng_to_kan_stress[i][2]),ip)
1160     Иначе
1162       Если ((english_phone[cst_strlen(english_phone)-1] == '0') || (english_phone[cst_strlen(english_phone)-1] == '1'))
1165         Записывает в english_phone[cst_strlen(english_phone)-1] значение '\0'
1166       Цикл — for (i=0; eng_to_indic[i][0]; i++)
1168         Если (cst_streq(english_phone,eng_to_indic[i][0]))
1170           Записывает в ip значение cons_val(string_val(eng_to_indic[i][1]),ip)
1171           Если (eng_to_indic[i][2])
1172             Записывает в ip значение cons_val(string_val(eng_to_indic[i][2]),ip)
1177   Вызывает cst_free(english_phone)
1179 Записывает в ip значение val_reverse(ip)
1181 Возвращает ip
```

<a id="sym-331017"></a>

## delete_medial_schwa

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmu_indic_lex/cmu_indic_lex.c, строка 1184 · function

```
cst_val * delete_medial_schwa(cst_val * rphones)
```

AST · строки 1184–1217

```
1194 Объявляет — const cst_val *p;
1195 Объявляет — cst_val *tbd;
1197 Цикл — for (p=rphones; p && val_cdr(p); p=val_cdr(p))
1199   Если ((val_length(p) > 4) && (cst_streq(val_string(val_car(val_cdr(val_cdr(p)))),"A")))
1202     Если ((cmu_indic_is_vowel(val_string(val_car(p)))) && (!cmu_indic_is_vowel(val_string(val_car(val_cdr(p))))) && (!cmu_indic_is_vowel(val_string(val_car(val_cdr(val_cdr(val_cdr(p))))))) && (cmu_indic_is_vowel(val_string(val_car(val_cdr(val_cdr(val_cdr(val_cdr(p)))))))))
1208       Записывает в tbd значение (cst_val *)val_cdr(val_cdr(p))
1209       Вызывает set_cdr((cst_val *)val_cdr(p),val_cdr(val_cdr(val_cdr(p))))
1210       Вызывает set_cdr(tbd,NULL)
1211       Вызывает delete_val(tbd)
1216 Возвращает rphones
```

<a id="sym-331018"></a>

## cmu_indic_hindi_schwa_fixes

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmu_indic_lex/cmu_indic_lex.c, строка 1221 · function

```
cst_val * cmu_indic_hindi_schwa_fixes(cst_val * phones)
```

AST · строки 1221–1239

```
1223 Объявляет — cst_val *dd;
1225 Если ((val_length(phones) > 3) && (cst_streq("A",val_string(val_car(val_cdr(phones))))) && (cst_streq("hv",val_string(val_car(val_cdr(val_cdr(phones)))))) && ((cst_streq("A",val_string(val_car(val_cdr(val_cdr(val_cdr(phones))))))) || (!cmu_indic_is_vowel(val_string(val_car(val_cdr(val_cdr(val_cdr(phones)))))))))
1231   Записывает в dd значение (cst_val *)(void *)val_cdr(phones)
1232   Вызывает set_cdr(phones,val_cdr(val_cdr(phones)))
1233   Вызывает set_cdr(dd,NULL)
1234   Вызывает delete_val(dd)
1235   Возвращает phones
1237 Иначе
1238   Возвращает phones
```

<a id="sym-331019"></a>

## cmu_indic_lex_lts_function

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmu_indic_lex/cmu_indic_lex.c, строка 1241 · function

```
cst_val * cmu_indic_lex_lts_function(const struct lexicon_struct * l,const char * word,const char * pos,const cst_features * feats)
```

AST · строки 1241–1368

```
1245 Объявляет — cst_val *utflets = 0;
1246 Объявляет — cst_val *ords = 0;
1247 Объявляет — cst_val *english_phones;
1248 Объявляет — cst_val *base_phones = NULL;
1249 Объявляет — const char *indic_variant = 0;
1250 Объявляет — const char *eng_bilingual_flag = 0;
1251 Объявляет — int cmu_indic_variant_deletes_word_final_schwa=0;
1252 Объявляет — const cst_val *v;
1253 Объявляет — cst_val *tmpv;
1255 Записывает в indic_variant значение get_param_string(feats, "variant", "none")
1257 Если (cst_streq(indic_variant, "hin"))
1258   Записывает в cmu_indic_variant_deletes_word_final_schwa значение 1
1259 Иначе
1259   Если (cst_streq(indic_variant, "mar"))
1260     Записывает в cmu_indic_variant_deletes_word_final_schwa значение 1
1261   Иначе
1261     Если (cst_streq(indic_variant, "ben"))
1262       Записывает в cmu_indic_variant_deletes_word_final_schwa значение 1
1263     Иначе
1263       Если (cst_streq(indic_variant, "raj"))
1264         Записывает в cmu_indic_variant_deletes_word_final_schwa значение 1
1265       Иначе
1265         Если (cst_streq(indic_variant, "guj"))
1266           Записывает в cmu_indic_variant_deletes_word_final_schwa значение 1
1267         Иначе
1267           Если (cst_streq(indic_variant, "asm"))
1268             Записывает в cmu_indic_variant_deletes_word_final_schwa значение 1
1269           Иначе
1269             Если (cst_streq(indic_variant, "pan"))
1270               Записывает в cmu_indic_variant_deletes_word_final_schwa значение 1
1271             Иначе
1271               Если (cst_streq(indic_variant, "tel"))
1272                 Записывает в cmu_indic_variant_deletes_word_final_schwa значение 0
1273               Иначе
1273                 Если (cst_streq(indic_variant, "tam"))
1274                   Записывает в cmu_indic_variant_deletes_word_final_schwa значение 0
1275                 Иначе
1275                   Если (cst_streq(indic_variant, "kan"))
1276                     Записывает в cmu_indic_variant_deletes_word_final_schwa значение 0
1277                   Иначе
1278                     Записывает в cmu_indic_variant_deletes_word_final_schwa значение 0
1279                     Вызывает printf("Unknown indic variant: %s!\n", indic_variant)
1282 Если (cst_regex_match(cst_rx_not_indic,word))
1286   Записывает в english_phones значение lex_lookup(&cmu_lex,word,pos,feats)
1288   Записывает в eng_bilingual_flag значение get_param_string(feats, "eng_shared", "none")
1290   Если (cst_streq(eng_bilingual_flag, "1"))
1290     Записывает в base_phones значение english_phones
1291   Иначе
1291     Записывает в base_phones значение map_english_to_indic_phones(indic_variant,english_phones)
1294   Возвращает base_phones
1296 Иначе
1299   Записывает в utflets значение cst_utf8_explode(word)
1301   Цикл — for (v=utflets; v; v=val_cdr(v))
1302     Записывает в tmpv значение cst_utf8_ord(val_car(v))
1303     Записывает в ords значение cons_val(tmpv, ords)
1305   Записывает в ords значение val_reverse(ords)
1308   Записывает в base_phones значение val_reverse(cmu_indic_lex_ord_to_phones(ords, cmu_indic_variant_deletes_word_final_schwa, feats))
1313   Вызывает delete_val(utflets)
1314   Вызывает delete_val(ords)
1317 Если (cst_streq(indic_variant,"tam"))
1318   Вызывает printf("Tamil doesn't have anuswara")
1320 Иначе
1321   Вызывает cmu_indic_lex_nasal_postfixes(base_phones, feats)
1322 Записывает в base_phones значение cmu_indic_lex_jnyan_replacement(base_phones,feats)
1325 Если (cst_streq(indic_variant,"tam"))
1328   Записывает в base_phones значение cmu_indic_lex_tamil_voicing_postfixes(base_phones)
1330   Записывает в base_phones значение cmu_indic_lex_tamil_tr_replacement(base_phones)
1332   Записывает в base_phones значение cmu_indic_lex_tamil_nr_replacement(base_phones)
1334   Записывает в base_phones значение cmu_indic_lex_tamil_final_u(base_phones)
1337 Если (cst_streq(indic_variant,"pan"))
1340   Записывает в base_phones значение cmu_indic_lex_punjabi_vowel_postfixes(base_phones)
1342   Записывает в base_phones значение cmu_indic_lex_punjabi_glide_postfixes(base_phones)
1345 Если (cst_streq(indic_variant,"kan"))
1346   Вызывает cmu_indic_lex_kannada_spelling_postfixes(base_phones)
1352 Если ((cst_streq(indic_variant,"hin")) || (cst_streq(indic_variant,"mar")) || (cst_streq(indic_variant,"guj")) || (cst_streq(indic_variant,"raj")) || (cst_streq(indic_variant,"pan")))
1356   Записывает в base_phones значение val_reverse(delete_medial_schwa(val_reverse(base_phones)))
1357   Записывает в base_phones значение cmu_indic_hindi_schwa_fixes(base_phones)
1361 Ветка препроцессора — #if 0
1362   Вызывает printf("cmu_indic_lex.c: indic word \"%s\" \n",word)
1363   Вызывает val_print(stdout, base_phones)
1364   Вызывает printf("\n")
1367 Возвращает base_phones
```

<a id="sym-331020"></a>

## cmu_indic_contains_vowel

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmu_indic_lex/cmu_indic_lex.c, строка 1370 · function

```
int cmu_indic_contains_vowel(const cst_val * r)
```

AST · строки 1370–1381

```
1372 Объявляет — const cst_val *x;
1374 Цикл — for (x=r; x; x=val_cdr(x))
1376   Если (cmu_indic_is_vowel(val_string(val_car(x))))
1377     Возвращает TRUE
1380 Возвращает FALSE
```

<a id="sym-331021"></a>

## cmu_indic_has_vowel_in_syl

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmu_indic_lex/cmu_indic_lex.c, строка 1383 · function

```
int cmu_indic_has_vowel_in_syl(const cst_item * i)
```

AST · строки 1383–1391

```
1385 Объявляет — const cst_item *n;
1387 Цикл — for (n=i; n; n=item_prev(n))
1388   Если (cmu_indic_is_vowel(ffeature_string(n,"name")))
1389     Возвращает TRUE
1390 Возвращает FALSE
```

<a id="sym-331022"></a>

## cmu_indic_syl_boundary

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmu_indic_lex/cmu_indic_lex.c, строка 1393 · function

```
int cmu_indic_syl_boundary(const cst_item * i,const cst_val * rest)
```

AST · строки 1393–1421

```
1395 Если (!rest)
1396   Возвращает TRUE
1397 Иначе
1397   Если (!cmu_indic_contains_vowel(rest))
1398     Возвращает FALSE
1399   Иначе
1399     Если (!cmu_indic_has_vowel_in_syl(i))
1400       Возвращает FALSE
1401     Иначе
1401       Если (rest && val_cdr(rest) && cst_streq("n",val_string(val_car(rest))) && !cmu_indic_is_vowel(val_string(val_car(rest))))
1404         Возвращает FALSE
1405       Иначе
1405         Если (rest && val_cdr(rest) && cmu_indic_is_vowel(ffeature_string(i,"name")) && !cmu_indic_is_vowel(val_string(val_car(rest))) && !cmu_indic_is_vowel(val_string(val_car(val_cdr(rest)))))
1409           Возвращает FALSE
1410         Иначе
1410           Если (rest && val_cdr(rest) && val_cdr(val_cdr(rest)) && !cmu_indic_is_vowel(val_string(val_car(rest))) && !cmu_indic_is_vowel(val_string(val_car(val_cdr(rest)))) && !cmu_indic_is_vowel(val_string(val_car(val_cdr(val_cdr(rest))))))
1414             Возвращает FALSE
1415           Иначе
1415             Если (rest && val_cdr(rest) && (cst_streq(val_string(val_car(rest)), val_string(val_car(val_cdr(rest))))))
1418               Возвращает FALSE
1419             Иначе
1420               Возвращает TRUE
```

<a id="sym-331023"></a>

## cmu_indic_assign_lex_stress

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmu_indic_lex/cmu_indic_lex.c, строка 1446 · function

```
cst_utterance * cmu_indic_assign_lex_stress(cst_utterance * u)
```

AST · строки 1446–1514

```
1456 Объявляет — const cst_item *syl, *w;
1457 Объявляет — const char *x1, *x2, *x3;
1458 Объявляет — int syl_weight, best_weight, sw;
1459 Объявляет — const cst_item *stress_position;
1461 Цикл — for (w=relation_head(utt_relation(u,"SylStructure")); w; w=item_next(w))
1463   Цикл — for (syl=item_daughter(w); syl; syl=item_next(syl))
1465     Записывает в syl_weight значение 0
1466     Записывает в x1 значение ffeature_string(syl,"R:SylStructure.daughtern.name")
1467     Записывает в x2 значение ffeature_string(syl,"R:SylStructure.daughtern.p.name")
1468     Записывает в x3 значение ffeature_string(syl,"R:SylStructure.daughtern.p.p.name")
1469     Если (cmu_indic_is_vowel(x1))
1471       Если (cst_streq(x1,"A") || cst_streq(x1,"i") || cst_streq(x1,"u"))
1473         Записывает в syl_weight значение 1
1474       Иначе
1475         Записывает в syl_weight значение 2
1477     Иначе
1479       Если (cmu_indic_is_vowel(x2))
1481         Если (cst_streq(x2,"A") || cst_streq(x2,"i") || cst_streq(x2,"u"))
1483           Записывает в syl_weight значение 2
1484         Иначе
1485           Записывает в syl_weight значение 3
1487       Иначе
1487         Если (cmu_indic_is_vowel(x3))
1488           Записывает в syl_weight значение 3
1490     Вызывает item_set_int(syl,"syl_weight",syl_weight)
1494 Цикл — for (w=relation_head(utt_relation(u,"SylStructure")); w; w=item_next(w))
1496   Записывает в best_weight значение 0
1497   Записывает в stress_position значение NULL
1498   Цикл — for (syl=item_daughter(w); syl; syl=item_next(syl))
1500     Записывает в sw значение ffeature_int(syl,"syl_weight")
1501     Если (sw > best_weight)
1503       Записывает в best_weight значение sw
1504       Записывает в stress_position значение syl
1506     Иначе
1506       Если ((sw == best_weight) && item_next(syl))
1507         Записывает в stress_position значение syl
1509   Если (stress_position)
1510     Вызывает item_set_string(stress_position,"stress","1")
1513 Возвращает u
```

<a id="sym-331024"></a>

## cmu_indic_postlex

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmu_indic_lex/cmu_indic_lex.c, строка 1516 · function

```
cst_utterance * cmu_indic_postlex(cst_utterance * u)
```

AST · строки 1516–1558

```
1519 Объявляет — const char *indic_variant;
1521 Записывает в indic_variant значение get_param_string(u->features, "variant", "none")
1523 Если ((cst_streq(indic_variant,"hin")) || (cst_streq(indic_variant,"mar")) || (cst_streq(indic_variant,"pan")) || (cst_streq(indic_variant,"raj")) || (cst_streq(indic_variant,"asm")) || (cst_streq(indic_variant,"ben")))
1529   Вызывает cmu_indic_assign_lex_stress(u)
1531 Ветка препроцессора — #if 0
1533   Объявляет — const cst_item *word, *syl, *seg;
1535   Цикл — for (word=relation_head(utt_relation(u,"Word")); word; word=item_next(word))
1538     Вызывает printf("( \"%s\" nil (",ffeature_string(word,"name"))
1539     Цикл — for (syl=item_daughter(item_as(word,"SylStructure")); syl;syl=item_next(syl))
1542       Вызывает printf("(( ")
1543       Цикл — for (seg=item_daughter(item_as(syl,"SylStructure")); seg; seg=item_next(seg))
1546         Вызывает printf("%s ",ffeature_string(seg,"name"))
1548       Вызывает printf(") %s %d) ", ffeature_string(syl,"stress"), ffeature_int(syl,"syl_weight"))
1553     Вызывает printf("))\n")
1557 Возвращает u
```

<a id="sym-331025"></a>

## cmu_indic_lex_init

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmu_indic_lex/cmu_indic_lex.c, строка 1562 · function

```
cst_lexicon * cmu_indic_lex_init(void)
```

AST · строки 1562–1578

```
1566 Объявляет — cst_lexicon *l;
1568 Если (cmu_indic_lex.lts_function)
1569   Возвращает &cmu_indic_lex
1570 Записывает в l значение &cmu_indic_lex
1571 Записывает в l->name значение "cmu_indic_lex"
1573 Записывает в l->lts_function значение cmu_indic_lex_lts_function
1574 Записывает в l->syl_boundary значение cmu_indic_syl_boundary
1575 Записывает в l->postlex значение cmu_indic_postlex
1576 Возвращает l
```

<a id="sym-331026"></a>

## cmu_indic_lex_init

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmu_indic_lex/cmu_indic_lex.h, строка 44 · prototype

```
cst_lexicon * cmu_indic_lex_init(void)
```

[Разбор связанной реализации](symbols-0332.md#sym-331025)

<a id="sym-331027"></a>

## cmu_syl_boundary

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmu_time_awb/cmu_time_awb.c, строка 47 · prototype

```
int cmu_syl_boundary(const cst_item * i,const cst_val * rest)
```

Реализация для этой записи пока не установлена.

<a id="sym-331028"></a>

## cmu_time_awb_unit_name

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmu_time_awb/cmu_time_awb.c, строка 49 · prototype

```
char * cmu_time_awb_unit_name(cst_item * s)
```

[Разбор связанной реализации](symbols-0332.md#sym-331031)

<a id="sym-331029"></a>

## register_cmu_time_awb

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmu_time_awb/cmu_time_awb.c, строка 65 · function

```
cst_voice * register_cmu_time_awb(const char * voxdir)
```

AST · строки 65–103

```
67 Объявляет — cst_voice *v = new_voice();
69 Записывает в v->name значение "awb_time"
72 Вызывает usenglish_init(v)
75 Вызывает flite_feat_set_string(v->features,"name","cmu_time_awb")
78 Записывает в cmu_time_awb_lex.name значение "cmu_time_awb"
79 Записывает в cmu_time_awb_lex.num_entries значение cmu_time_awb_num_entries
80 Записывает в cmu_time_awb_lex.num_bytes значение cmu_time_awb_num_bytes
81 Записывает в cmu_time_awb_lex.data значение (unsigned char*) cmu_time_awb_lex_data
82 Записывает в cmu_time_awb_lex.phone_table значение (char**) cmu_time_awb_lex_phone_table
83 Записывает в cmu_time_awb_lex.syl_boundary значение cmu_syl_boundary
84 Записывает в cmu_time_awb_lex.lts_rule_set значение NULL
85 Записывает в cmu_time_awb_lex.phone_hufftable значение cmu_time_awb_lex_phones_huff_table
86 Записывает в cmu_time_awb_lex.entry_hufftable значение cmu_time_awb_lex_entries_huff_table
88 Вызывает flite_feat_set(v->features,"lexicon",lexicon_val(&cmu_time_awb_lex))
91 Вызывает flite_feat_set(v->features,"wave_synth_func",uttfunc_val(&clunits_synth))
92 Вызывает flite_feat_set(v->features,"clunit_db",clunit_db_val(&cmu_time_awb_db))
93 Вызывает flite_feat_set_int(v->features,"sample_rate",cmu_time_awb_db.sts->sample_rate)
94 Вызывает flite_feat_set_string(v->features,"join_type","simple_join")
95 Вызывает flite_feat_set_string(v->features,"resynth_type","fixed")
98 Записывает в cmu_time_awb_db.unit_name_func значение cmu_time_awb_unit_name
100 Записывает в cmu_time_awb_ldom значение v
102 Возвращает cmu_time_awb_ldom
```

<a id="sym-331030"></a>

## unregister_cmu_time_awb

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmu_time_awb/cmu_time_awb.c, строка 105 · function

```
void unregister_cmu_time_awb(cst_voice * vox)
```

AST · строки 105–111

```
107 Если (vox != cmu_time_awb_ldom)
108   Завершает вызов без значения
109 Вызывает delete_voice(vox)
110 Записывает в cmu_time_awb_ldom значение NULL
```

<a id="sym-331031"></a>

## cmu_time_awb_unit_name

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmu_time_awb/cmu_time_awb.c, строка 113 · function

```
char * cmu_time_awb_unit_name(cst_item * s)
```

Возвращает результат clunits_ldom_phone_word с аргументами s. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–116

```
115 Возвращает clunits_ldom_phone_word(s)
```

<a id="sym-331032"></a>

## register_cmu_us_awb

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmu_us_awb/cmu_us_awb.c, строка 52 · function

```
cst_voice * register_cmu_us_awb(const char * voxdir)
```

AST · строки 52–87

```
54 Объявляет — cst_voice *vox;
55 Объявляет — cst_lexicon *lex;
57 Если (cmu_us_awb_cg)
58   Возвращает cmu_us_awb_cg
60 Записывает в vox значение new_voice()
61 Записывает в vox->name значение "awb"
64 Вызывает usenglish_init(vox)
67 Вызывает flite_feat_set_string(vox->features,"name","cmu_us_awb")
70 Записывает в lex значение cmu_lex_init()
71 Вызывает flite_feat_set(vox->features,"lexicon",lexicon_val(lex))
72 Вызывает flite_feat_set(vox->features,"postlex_func",uttfunc_val(lex->postlex))
76 Вызывает feat_set_string(vox->features,"no_segment_duration_model","1")
77 Вызывает feat_set_string(vox->features,"no_f0_target_model","1")
80 Вызывает flite_feat_set(vox->features,"wave_synth_func",uttfunc_val(&cg_synth))
81 Вызывает flite_feat_set(vox->features,"cg_db",cg_db_val(&cmu_us_awb_cg_db))
82 Вызывает flite_feat_set_int(vox->features,"sample_rate",cmu_us_awb_cg_db.sample_rate)
84 Записывает в cmu_us_awb_cg значение vox
86 Возвращает cmu_us_awb_cg
```

<a id="sym-331033"></a>

## unregister_cmu_us_awb

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmu_us_awb/cmu_us_awb.c, строка 89 · function

```
void unregister_cmu_us_awb(cst_voice * vox)
```

AST · строки 89–95

```
91 Если (vox != cmu_us_awb_cg)
92   Завершает вызов без значения
93 Вызывает delete_voice(vox)
94 Записывает в cmu_us_awb_cg значение NULL
```

<a id="sym-331034"></a>

## cmu_us_kal_postlex

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmu_us_kal/cmu_us_kal.c, строка 46 · prototype

```
cst_utterance * cmu_us_kal_postlex(cst_utterance * u)
```

[Разбор связанной реализации](symbols-0332.md#sym-331038)

<a id="sym-331035"></a>

## register_cmu_us_kal

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmu_us_kal/cmu_us_kal.c, строка 51 · function

```
cst_voice * register_cmu_us_kal(const char * voxdir)
```

AST · строки 51–89

```
53 Объявляет — cst_voice *v;
54 Объявляет — cst_lexicon *lex;
56 Если (cmu_us_kal_diphone)
57   Возвращает cmu_us_kal_diphone
59 Записывает в v значение new_voice()
60 Записывает в v->name значение "kal"
63 Вызывает usenglish_init(v)
64 Вызывает flite_feat_set_string(v->features,"name","cmu_us_kal_diphone")
67 Записывает в lex значение cmu_lex_init()
68 Вызывает flite_feat_set(v->features,"lexicon",lexicon_val(lex))
71 Вызывает flite_feat_set_float(v->features,"int_f0_target_mean",95.0)
72 Вызывает flite_feat_set_float(v->features,"int_f0_target_stddev",11.0)
74 Вызывает flite_feat_set_float(v->features,"duration_stretch",1.1)
77 Вызывает flite_feat_set(v->features,"postlex_func",uttfunc_val(&cmu_us_kal_postlex))
80 Вызывает flite_feat_set(v->features,"wave_synth_func",uttfunc_val(&diphone_synth))
81 Вызывает flite_feat_set(v->features,"diphone_db",diphone_db_val(&cmu_us_kal_db))
82 Вызывает flite_feat_set_int(v->features,"sample_rate",cmu_us_kal_db.sts->sample_rate)
83 Вызывает flite_feat_set_string(v->features,"resynth_type","fixed")
84 Вызывает flite_feat_set_string(v->features,"join_type","modified_lpc")
86 Записывает в cmu_us_kal_diphone значение v
88 Возвращает cmu_us_kal_diphone
```

<a id="sym-331036"></a>

## unregister_cmu_us_kal

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmu_us_kal/cmu_us_kal.c, строка 91 · function

```
void unregister_cmu_us_kal(cst_voice * v)
```

AST · строки 91–97

```
93 Если (v != cmu_us_kal_diphone)
94   Завершает вызов без значения
95 Вызывает delete_voice(v)
96 Записывает в cmu_us_kal_diphone значение NULL
```

<a id="sym-331037"></a>

## fix_ah

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmu_us_kal/cmu_us_kal.c, строка 99 · function

```
void fix_ah(cst_utterance * u)
```

AST · строки 99–107

```
102 Объявляет — const cst_item *s;
104 Цикл — for (s=relation_head(utt_relation(u,"Segment")); s; s=item_next(s))
105   Если (cst_streq(item_feat_string(s,"name"),"ah"))
106     Вызывает item_set_string(s,"name","aa")
```

<a id="sym-331038"></a>

## cmu_us_kal_postlex

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmu_us_kal/cmu_us_kal.c, строка 109 · function

```
cst_utterance * cmu_us_kal_postlex(cst_utterance * u)
```

AST · строки 109–115

```
111 Вызывает cmu_postlex(u)
112 Вызывает fix_ah(u)
114 Возвращает u
```

<a id="sym-331039"></a>

## register_cmu_us_kal16

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmu_us_kal16/cmu_us_kal16.c, строка 51 · function

```
cst_voice * register_cmu_us_kal16(const char * voxdir)
```

AST · строки 51–88

```
53 Объявляет — cst_voice *v;
54 Объявляет — cst_lexicon *lex;
56 Если (cmu_us_kal16_diphone)
57   Возвращает cmu_us_kal16_diphone
59 Записывает в v значение new_voice()
60 Записывает в v->name значение "kal16"
63 Вызывает usenglish_init(v)
65 Вызывает feat_set_string(v->features,"name","cmu_us_kal16")
67 Вызывает feat_set_float(v->features,"int_f0_target_mean",95.0)
68 Вызывает feat_set_float(v->features,"int_f0_target_stddev",11.0)
70 Вызывает feat_set_float(v->features,"duration_stretch",1.1)
73 Записывает в lex значение cmu_lex_init()
74 Вызывает feat_set(v->features,"lexicon",lexicon_val(lex))
75 Вызывает feat_set(v->features,"postlex_func",uttfunc_val(lex->postlex))
78 Вызывает feat_set(v->features,"wave_synth_func",uttfunc_val(&diphone_synth))
79 Вызывает feat_set(v->features,"diphone_db",diphone_db_val(&cmu_us_kal16_db))
80 Вызывает feat_set_int(v->features,"sample_rate",cmu_us_kal16_db.sts->sample_rate)
82 Вызывает feat_set_string(v->features,"join_type","modified_lpc")
83 Вызывает feat_set_string(v->features,"resynth_type","fixed")
85 Записывает в cmu_us_kal16_diphone значение v
87 Возвращает cmu_us_kal16_diphone
```

<a id="sym-331040"></a>

## unregister_cmu_us_kal16

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmu_us_kal16/cmu_us_kal16.c, строка 90 · function

```
void unregister_cmu_us_kal16(cst_voice * vox)
```

AST · строки 90–96

```
92 Если (vox != cmu_us_kal16_diphone)
93   Завершает вызов без значения
94 Вызывает delete_voice(vox)
95 Записывает в cmu_us_kal16_diphone значение NULL
```

<a id="sym-331041"></a>

## register_cmu_us_rms

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmu_us_rms/cmu_us_rms.c, строка 52 · function

```
cst_voice * register_cmu_us_rms(const char * voxdir)
```

AST · строки 52–87

```
54 Объявляет — cst_voice *vox;
55 Объявляет — cst_lexicon *lex;
57 Если (cmu_us_rms_cg)
58   Возвращает cmu_us_rms_cg
60 Записывает в vox значение new_voice()
61 Записывает в vox->name значение "rms"
64 Вызывает usenglish_init(vox)
67 Вызывает flite_feat_set_string(vox->features,"name","cmu_us_rms")
70 Записывает в lex значение cmu_lex_init()
71 Вызывает flite_feat_set(vox->features,"lexicon",lexicon_val(lex))
72 Вызывает flite_feat_set(vox->features,"postlex_func",uttfunc_val(lex->postlex))
76 Вызывает flite_feat_set_string(vox->features,"no_segment_duration_model","1")
77 Вызывает flite_feat_set_string(vox->features,"no_f0_target_model","1")
80 Вызывает flite_feat_set(vox->features,"wave_synth_func",uttfunc_val(&cg_synth))
81 Вызывает flite_feat_set(vox->features,"cg_db",cg_db_val(&cmu_us_rms_cg_db))
82 Вызывает flite_feat_set_int(vox->features,"sample_rate",cmu_us_rms_cg_db.sample_rate)
84 Записывает в cmu_us_rms_cg значение vox
86 Возвращает cmu_us_rms_cg
```

<a id="sym-331042"></a>

## unregister_cmu_us_rms

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmu_us_rms/cmu_us_rms.c, строка 89 · function

```
void unregister_cmu_us_rms(cst_voice * vox)
```

AST · строки 89–95

```
91 Если (vox != cmu_us_rms_cg)
92   Завершает вызов без значения
93 Вызывает delete_voice(vox)
94 Записывает в cmu_us_rms_cg значение NULL
```

<a id="sym-331043"></a>

## DllMain

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmu_us_rms/cmu_us_rms_voice.cpp, строка 11 · function

```
BOOL APIENTRY DllMain(HMODULE hModule,DWORD ul_reason_for_call,LPVOID lpReserved)
```

AST · строки 11–17

```
16 Возвращает TRUE
```

<a id="sym-331044"></a>

## register_cmu_us_slt

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmu_us_slt/cmu_us_slt.c, строка 52 · function

```
cst_voice * register_cmu_us_slt(const char * voxdir)
```

AST · строки 52–87

```
54 Объявляет — cst_voice *vox;
55 Объявляет — cst_lexicon *lex;
57 Если (cmu_us_slt_cg)
58   Возвращает cmu_us_slt_cg
60 Записывает в vox значение new_voice()
61 Записывает в vox->name значение "slt"
64 Вызывает usenglish_init(vox)
67 Вызывает flite_feat_set_string(vox->features,"name","cmu_us_slt")
70 Записывает в lex значение cmu_lex_init()
71 Вызывает flite_feat_set(vox->features,"lexicon",lexicon_val(lex))
72 Вызывает flite_feat_set(vox->features,"postlex_func",uttfunc_val(lex->postlex))
76 Вызывает flite_feat_set_string(vox->features,"no_segment_duration_model","1")
77 Вызывает flite_feat_set_string(vox->features,"no_f0_target_model","1")
80 Вызывает flite_feat_set(vox->features,"wave_synth_func",uttfunc_val(&cg_synth))
81 Вызывает flite_feat_set(vox->features,"cg_db",cg_db_val(&cmu_us_slt_cg_db))
82 Вызывает flite_feat_set_int(vox->features,"sample_rate",cmu_us_slt_cg_db.sample_rate)
84 Записывает в cmu_us_slt_cg значение vox
86 Возвращает cmu_us_slt_cg
```

<a id="sym-331045"></a>

## unregister_cmu_us_slt

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmu_us_slt/cmu_us_slt.c, строка 89 · function

```
void unregister_cmu_us_slt(cst_voice * vox)
```

AST · строки 89–95

```
91 Если (vox != cmu_us_slt_cg)
92   Завершает вызов без значения
93 Вызывает delete_voice(vox)
94 Записывает в cmu_us_slt_cg значение NULL
```

<a id="sym-331046"></a>

## cmu_is_vowel

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmulex/cmu_lex.c, строка 53 · prototype

```
int cmu_is_vowel(const char * p)
```

[Разбор связанной реализации](symbols-0332.md#sym-331054)

<a id="sym-331047"></a>

## cmu_is_silence

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmulex/cmu_lex.c, строка 54 · prototype

```
int cmu_is_silence(const char * p)
```

[Разбор связанной реализации](symbols-0332.md#sym-331051)

<a id="sym-331048"></a>

## cmu_has_vowel_in_list

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmulex/cmu_lex.c, строка 55 · prototype

```
int cmu_has_vowel_in_list(const cst_val * v)
```

[Разбор связанной реализации](symbols-0332.md#sym-331052)

<a id="sym-331049"></a>

## cmu_has_vowel_in_syl

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmulex/cmu_lex.c, строка 56 · prototype

```
int cmu_has_vowel_in_syl(const cst_item * i)
```

[Разбор связанной реализации](symbols-0332.md#sym-331053)

<a id="sym-331050"></a>

## cmu_sonority

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmulex/cmu_lex.c, строка 57 · prototype

```
int cmu_sonority(const char * p)
```

[Разбор связанной реализации](symbols-0332.md#sym-331055)

<a id="sym-331051"></a>

## cmu_is_silence

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmulex/cmu_lex.c, строка 149 · function

```
int cmu_is_silence(const char * p)
```

AST · строки 149–155

```
151 Если (cst_streq(p,"pau"))
152   Возвращает TRUE
153 Иначе
154   Возвращает FALSE
```

<a id="sym-331052"></a>

## cmu_has_vowel_in_list

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmulex/cmu_lex.c, строка 157 · function

```
int cmu_has_vowel_in_list(const cst_val * v)
```

AST · строки 157–165

```
159 Объявляет — const cst_val *t;
161 Цикл — for (t=v; t; t=val_cdr(t))
162   Если (cmu_is_vowel(val_string(val_car(t))))
163     Возвращает TRUE
164 Возвращает FALSE
```

<a id="sym-331053"></a>

## cmu_has_vowel_in_syl

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmulex/cmu_lex.c, строка 167 · function

```
int cmu_has_vowel_in_syl(const cst_item * i)
```

AST · строки 167–175

```
169 Объявляет — const cst_item *n;
171 Цикл — for (n=i; n; n=item_prev(n))
172   Если (cmu_is_vowel(item_feat_string(n,"name")))
173     Возвращает TRUE
174 Возвращает FALSE
```

<a id="sym-331054"></a>

## cmu_is_vowel

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmulex/cmu_lex.c, строка 177 · function

```
int cmu_is_vowel(const char * p)
```

AST · строки 177–184

```
180 Если (strchr("aeiou",p[0]) == NULL)
181   Возвращает FALSE
182 Иначе
183   Возвращает TRUE
```

<a id="sym-331055"></a>

## cmu_sonority

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmulex/cmu_lex.c, строка 186 · function

```
int cmu_sonority(const char * p)
```

AST · строки 186–199

```
189 Если (cmu_is_vowel(p) || (cmu_is_silence(p)))
190   Возвращает 5
191 Иначе
191   Если (strchr("wylr",p[0]) != NULL)
192     Возвращает 4
193   Иначе
193     Если (strchr("nm",p[0]) != NULL)
194       Возвращает 3
195     Иначе
195       Если (strchr("bdgjlmnnnrvwyz",p[0]) != NULL)
196         Возвращает 2
197       Иначе
198         Возвращает 1
```

<a id="sym-331056"></a>

## cmu_syl_boundary

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmulex/cmu_lex.c, строка 201 · function

```
int cmu_syl_boundary(const cst_item * i,const cst_val * rest)
```

AST · строки 201–230

```
205 Объявляет — int p, n, nn;
207 Если (rest == NULL)
208   Возвращает TRUE
209 Иначе
209   Если (cmu_is_silence(val_string(val_car(rest))))
210     Возвращает TRUE
211   Иначе
211     Если (!cmu_has_vowel_in_list(rest))
212       Возвращает FALSE
213     Иначе
213       Если (!cmu_has_vowel_in_syl(i))
214         Возвращает FALSE
215       Иначе
215         Если (cmu_is_vowel(val_string(val_car(rest))))
216           Возвращает TRUE
217         Иначе
217           Если (val_cdr(rest) == NULL)
218             Возвращает FALSE
219           Иначе
221             Записывает в p значение cmu_sonority(item_feat_string(i,"name"))
222             Записывает в n значение cmu_sonority(val_string(val_car(rest)))
223             Записывает в nn значение cmu_sonority(val_string(val_car(val_cdr(rest))))
225             Если ((p <= n) && (n <= nn))
226               Возвращает TRUE
227             Иначе
228               Возвращает FALSE
```

<a id="sym-331057"></a>

## cmulex_dist_to_vowel

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmulex/cmu_lex.c, строка 232 · function

```
int cmulex_dist_to_vowel(const cst_val * rest)
```

AST · строки 232–240

```
234 Если (rest == 0)
235   Возвращает 0
236 Иначе
236   Если (cmu_is_vowel(val_string(val_car(rest))))
237     Возвращает 0
238   Иначе
239     Возвращает 1+cmulex_dist_to_vowel(val_cdr(rest))
```

<a id="sym-331058"></a>

## cmulex_onset_bigram

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmulex/cmu_lex.c, строка 266 · function

```
int cmulex_onset_bigram(const cst_val * rest)
```

AST · строки 266–277

```
268 Объявляет — char x[10];
269 Объявляет — int i;
271 Вызывает cst_sprintf(x,"%s%s",val_string(val_car(rest)), val_string(val_car(val_cdr(rest))))
273 Цикл — for (i=0; cmulex_onset_bigrams[i]; i++)
274   Если (cst_streq(x,cmulex_onset_bigrams[i]))
275     Возвращает TRUE
276 Возвращает FALSE
```

<a id="sym-331059"></a>

## cmulex_onset_trigram

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmulex/cmu_lex.c, строка 279 · function

```
int cmulex_onset_trigram(const cst_val * rest)
```

AST · строки 279–291

```
281 Объявляет — char x[15];
282 Объявляет — int i;
284 Вызывает cst_sprintf(x,"%s%s%s",val_string(val_car(rest)), val_string(val_car(val_cdr(rest))), val_string(val_car(val_cdr(val_cdr(rest)))))
287 Цикл — for (i=0; cmulex_onset_trigrams[i]; i++)
288   Если (cst_streq(x,cmulex_onset_trigrams[i]))
289     Возвращает TRUE
290 Возвращает FALSE
```

<a id="sym-331060"></a>

## cmu_syl_boundary_mo

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmulex/cmu_lex.c, строка 293 · function

```
int cmu_syl_boundary_mo(const cst_item * i,const cst_val * rest)
```

AST · строки 293–329

```
296 Объявляет — int d2v;
298 Если (rest == NULL)
299   Возвращает TRUE
300 Иначе
300   Если (cmu_is_silence(val_string(val_car(rest))))
301     Возвращает TRUE
302   Иначе
302     Если (!cmu_has_vowel_in_list(rest))
304       Возвращает FALSE
305     Иначе
305       Если (!cmu_has_vowel_in_syl(i))
307         Возвращает FALSE
308       Иначе
308         Если (cmu_is_vowel(val_string(val_car(rest))))
310           Возвращает TRUE
311         Иначе
311           Если (cst_streq("ng",val_string(val_car(rest))))
313             Возвращает FALSE
314           Иначе
317             Записывает в d2v значение cmulex_dist_to_vowel(rest)
318             Если (d2v < 2)
319               Возвращает TRUE
320             Иначе
320               Если (d2v > 3)
321                 Возвращает FALSE
322               Иначе
322                 Если (d2v == 2)
323                   Возвращает cmulex_onset_bigram(rest)
324                 Иначе
325                   Возвращает cmulex_onset_trigram(rest)
326             Возвращает TRUE
```

<a id="sym-331061"></a>

## cmulex_init

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmulex/cmu_lex.c, строка 338 · function

```
cst_lexicon * cmulex_init()
```

Возвращает результат cmu_lex_init без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 338–342

```
341 Возвращает cmu_lex_init()
```

<a id="sym-331062"></a>

## cmu_lex_init

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmulex/cmu_lex.c, строка 344 · function

```
cst_lexicon * cmu_lex_init()
```

AST · строки 344–385

```
349 Если (cmu_lts_rules.name)
350   Возвращает &cmu_lex
352 Записывает в cmu_lts_rules.name значение "cmu"
353 Записывает в cmu_lts_rules.letter_index значение cmu_lts_letter_index
354 Ветка препроцессора — #ifdef CST_NO_STATIC_LTS_MODEL
356   Ветка препроцессора — #else
357     Записывает в cmu_lts_rules.models значение cmu_lts_model
359 Записывает в cmu_lts_rules.phone_table значение cmu_lts_phone_table
360 Записывает в cmu_lts_rules.context_window_size значение 4
361 Записывает в cmu_lts_rules.context_extra_feats значение 1
362 Записывает в cmu_lts_rules.letter_table значение 0
364 Записывает в cmu_lex.name значение "cmu"
365 Записывает в cmu_lex.num_entries значение cmu_lex_num_entries
366 Ветка препроцессора — #ifdef CST_NO_STATIC_LEX
368   Ветка препроцессора — #else
370     Записывает в cmu_lex.data значение (unsigned char *)(void *)cmu_lex_data
372 Записывает в cmu_lex.num_bytes значение cmu_lex_num_bytes
373 Записывает в cmu_lex.phone_table значение (char **) cmu_lex_phone_table
374 Записывает в cmu_lex.syl_boundary значение cmu_syl_boundary_mo
375 Записывает в cmu_lex.addenda значение (char ***) addenda
376 Записывает в cmu_lex.lts_rule_set значение (cst_lts_rules *) &cmu_lts_rules
378 Записывает в cmu_lex.phone_hufftable значение cmu_lex_phones_huff_table
379 Записывает в cmu_lex.entry_hufftable значение cmu_lex_entries_huff_table
381 Записывает в cmu_lex.postlex значение cmu_postlex
383 Возвращает &cmu_lex
```

<a id="sym-331063"></a>

## cmu_lex_init

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmulex/cmu_lex.h, строка 47 · prototype

```
cst_lexicon * cmu_lex_init(void)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 341](symbols-0332.md#sym-331061) · [строка 78](symbols-0333.md#sym-332162) · [строка 60](symbols-0333.md#sym-332165) · [строка 60](symbols-0333.md#sym-332211)

<a id="sym-331064"></a>

## cmu_postlex

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmulex/cmu_lex.h, строка 48 · prototype

```
cst_utterance * cmu_postlex(cst_utterance * u)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 111](symbols-0332.md#sym-331038)

<a id="sym-331065"></a>

## apostrophe_s

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmulex/cmu_postlex.c, строка 41 · function

```
void apostrophe_s(cst_utterance * u)
```

AST · строки 41–82

```
43 Объявляет — cst_item *s;
44 Объявляет — cst_item *schwa;
45 Объявляет — cst_phoneset *ps=0;
46 Объявляет — const char *pname, *word;
48 Записывает в ps значение val_phoneset(feat_val(u->features,"phoneset"))
50 Цикл — for (s=item_next(relation_head(utt_relation(u,"Segment"))); s; s=item_next(s))
53   Записывает в word значение val_string(ffeature(s, "R:SylStructure.parent.parent.name"))
54   Если (cst_streq("'s", word))
56     Записывает в pname значение item_feat_string(item_prev(s),"name")
57     Если ((strchr("fa",*phone_feature_string(ps,pname,"ctype")) != NULL) && (strchr("dbg", *phone_feature_string(ps,pname,"cplace")) == NULL))
62       Записывает в schwa значение item_prepend(s,NULL)
63       Вызывает item_set_string(schwa,"name","ax")
64       Вызывает item_prepend(item_as(s,"SylStructure"),schwa)
66     Иначе
66       Если (cst_streq("-",phone_feature_string(ps,pname,"cvox")))
67         Вызывает item_set_string(s,"name","s")
69   Иначе
69     Если (cst_streq("'ve", word) || cst_streq("'ll", word) || cst_streq("'d", word))
73       Если (cst_streq("-",ffeature_string(s,"p.ph_vc")))
75         Записывает в schwa значение item_prepend(s,NULL)
76         Вызывает item_set_string(schwa,"name","ax")
77         Вызывает item_prepend(item_as(s,"SylStructure"),schwa)
```

<a id="sym-331066"></a>

## the_iy_ax

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmulex/cmu_postlex.c, строка 84 · function

```
void the_iy_ax(cst_utterance * u)
```

AST · строки 84–100

```
86 Объявляет — const cst_item *i;
87 Объявляет — const char *word;
89 Цикл — for (i = relation_head(utt_relation(u, "Segment")); i; i = item_next(i))
91   Если (cst_streq("ax", item_name(i)))
93     Записывает в word значение ffeature_string(i,"R:SylStructure.parent.parent.name")
94     Если (cst_streq("the", word) && cst_streq("+", ffeature_string(i,"n.ph_vc")))
96       Вызывает item_set_string(i, "name", "iy")
```

<a id="sym-331067"></a>

## cmu_postlex

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmulex/cmu_postlex.c, строка 102 · function

```
cst_utterance * cmu_postlex(cst_utterance * u)
```

AST · строки 102–110

```
106 Вызывает apostrophe_s(u)
107 Вызывает the_iy_ax(u)
109 Возвращает u
```

<a id="sym-331068"></a>

## fsm_transition

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/usenglish/us_aswd.c, строка 55 · function

```
int fsm_transition(const cst_fsm * fsm,int state,int symbol)
```

AST · строки 55–68

```
57 Объявляет — int i;
59 Цикл — for (i=state; fsm->transitions[i]; i++)
63   Если ((fsm->transitions[i] % fsm->vocab_size) == symbol)
64     Возвращает fsm->transitions[i] / fsm->vocab_size
67 Возвращает -1
```

<a id="sym-331069"></a>

## is_word_pre

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/usenglish/us_aswd.c, строка 1509 · function

```
int is_word_pre(const char * word)
```

AST · строки 1509–1530

```
1511 Объявляет — int i, state, symbol;
1513 Записывает в state значение fsm_transition(&fsm_aswdP,0,'#')
1515 Цикл — for (i=0; word[i]; i++)
1517   Если ((word[i] == 'n') || ((word[i] == 'm')))
1518     Записывает в symbol значение 'N'
1519   Иначе
1519     Если (strchr("aeiouy",word[i]) != NULL)
1520       Записывает в symbol значение 'V'
1521     Иначе
1522       Записывает в symbol значение word[i]
1523   Записывает в state значение fsm_transition(&fsm_aswdP,state,symbol)
1524   Если (state == -1)
1525     Возвращает 0
1526   Иначе
1526     Если (symbol == 'V')
1527       Возвращает 1
1529 Возвращает 0
```

<a id="sym-331070"></a>

## is_word_suf

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/usenglish/us_aswd.c, строка 1532 · function

```
int is_word_suf(const char * word)
```

AST · строки 1532–1553

```
1534 Объявляет — int i, state, symbol;
1536 Записывает в state значение fsm_transition(&fsm_aswdP,0,'#')
1538 Цикл — for (i=cst_strlen(word)-1; i >= 0 ; i--)
1540   Если ((word[i] == 'n') || ((word[i] == 'm')))
1541     Записывает в symbol значение 'N'
1542   Иначе
1542     Если (strchr("aeiouy",word[i]) != NULL)
1543       Записывает в symbol значение 'V'
1544     Иначе
1545       Записывает в symbol значение word[i]
1546   Записывает в state значение fsm_transition(&fsm_aswdS,state,symbol)
1547   Если (state == -1)
1548     Возвращает 0
1549   Иначе
1549     Если (symbol == 'V')
1550       Возвращает 1
1552 Возвращает 0
```

<a id="sym-331071"></a>

## us_aswd

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/usenglish/us_aswd.c, строка 1555 · function

```
int us_aswd(const char * word)
```

AST · строки 1555–1568

```
1558 Объявляет — char *dc;
1559 Объявляет — int i;
1561 Записывает в dc значение cst_downcase(word)
1563 Записывает в i значение is_word_pre(dc) && is_word_suf(dc)
1565 Вызывает cst_free(dc)
1567 Возвращает i
```

<a id="sym-331072"></a>

## en_exp_number

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/usenglish/us_expand.c, строка 118 · function

```
cst_val * en_exp_number(const char * numstring)
```

AST · строки 118–196

```
121 Объявляет — int num_digits = cst_strlen(numstring);
122 Объявляет — char part[4];
123 Объявляет — cst_val *p;
124 Объявляет — int i;
126 Если (num_digits == 0)
127   Возвращает NULL
128 Иначе
128   Если (num_digits == 1)
129     Возвращает en_exp_digits(numstring)
130   Иначе
130     Если (num_digits == 2)
132       Если (numstring[0] == '0')
134         Если (numstring[1] == '0')
135           Возвращает 0
136         Иначе
137           Возвращает cons_val(string_val(digit2num[numstring[1]-'0']),0)
139       Иначе
139         Если (numstring[1] == '0')
140           Возвращает cons_val(string_val(digit2enty[numstring[0]-'0']),0)
141         Иначе
141           Если (numstring[0] == '1')
142             Возвращает cons_val(string_val(digit2teen[numstring[1]-'0']),0)
143           Иначе
144             Возвращает cons_val(string_val(digit2enty[numstring[0]-'0']), en_exp_digits(numstring+1))
147     Иначе
147       Если (num_digits == 3)
149         Если (numstring[0] == '0')
150           Возвращает en_exp_number(numstring+1)
151         Иначе
152           Возвращает cons_val(string_val(digit2num[numstring[0]-'0']), cons_val(string_val("hundred"), en_exp_number(numstring+1)))
156       Иначе
156         Если (num_digits < 7)
158           Цикл — for (i=0; i < num_digits-3; i++)
159             Записывает в part[i] значение numstring[i]
160           Записывает в part[i] значение '\0'
161           Записывает в p значение en_exp_number(part)
162           Если (p == 0)
163             Возвращает en_exp_number(numstring+i)
164           Иначе
165             Возвращает val_append(p,cons_val(string_val("thousand"), en_exp_number(numstring+i)))
168         Иначе
168           Если (num_digits < 10)
170             Цикл — for (i=0; i < num_digits-6; i++)
171               Записывает в part[i] значение numstring[i]
172             Записывает в part[i] значение '\0'
173             Записывает в p значение en_exp_number(part)
174             Если (p == 0)
175               Возвращает en_exp_number(numstring+i)
176             Иначе
177               Возвращает val_append(p,cons_val(string_val("million"), en_exp_number(numstring+i)))
180           Иначе
180             Если (num_digits < 13)
182               Цикл — for (i=0; i < num_digits-9; i++)
183                 Записывает в part[i] значение numstring[i]
184               Записывает в part[i] значение '\0'
185               Записывает в p значение en_exp_number(part)
186               Если (p == 0)
187                 Возвращает en_exp_number(numstring+i)
188               Иначе
189                 Возвращает val_append(p,cons_val(string_val("billion"), en_exp_number(numstring+i)))
192             Иначе
194               Возвращает en_exp_digits(numstring)
```

<a id="sym-331073"></a>

## en_exp_ordinal

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/usenglish/us_expand.c, строка 198 · function

```
cst_val * en_exp_ordinal(const char * rawnumstring)
```

AST · строки 198–247

```
201 Объявляет — cst_val *card, *o;
202 Объявляет — const cst_val *t;
203 Объявляет — const char *l;
204 Объявляет — const char *ord;
205 Объявляет — char *numstring;
206 Объявляет — int i,j;
208 Записывает в numstring значение cst_strdup(rawnumstring)
209 Цикл — for (j=i=0; i < (signed int)cst_strlen(rawnumstring); i++)
210   Если (rawnumstring[i] != ',')
212     Записывает в numstring[j] значение rawnumstring[i]
213     Операция — j++
215 Записывает в numstring[j] значение '\0'
216 Записывает в card значение val_reverse(en_exp_number(numstring))
217 Если (!card)
218   Записывает в card значение cons_val(string_val("zero"),0)
219 Вызывает cst_free(numstring)
221 Записывает в l значение val_string(val_car(card))
222 Записывает в ord значение 0
223 Цикл — for (i=0; i<10; i++)
224   Если (cst_streq(l,digit2num[i]))
225     Записывает в ord значение ord2num[i]
226 Если (!ord)
227   Цикл — for (i=0; i<10; i++)
228     Если (cst_streq(l,digit2teen[i]))
229       Записывает в ord значение ord2teen[i]
230 Если (!ord)
231   Цикл — for (i=0; i<10; i++)
232     Если (cst_streq(l,digit2enty[i]))
233       Записывает в ord значение ord2enty[i]
234 Если (cst_streq(l,"hundred"))
235   Записывает в ord значение "hundredth"
236 Если (cst_streq(l,"thousand"))
237   Записывает в ord значение "thousandth"
238 Если (cst_streq(l,"billion"))
239   Записывает в ord значение "billtionth"
240 Если (!ord)
241   Возвращает card
242 Записывает в o значение cons_val(string_val(ord),0)
243 Цикл — for (t=val_cdr(card); t; t=val_cdr(t))
244   Записывает в o значение cons_val(val_car(t),o)
245 Вызывает delete_val(card)
246 Возвращает o
```

<a id="sym-331074"></a>

## en_exp_id

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/usenglish/us_expand.c, строка 249 · function

```
cst_val * en_exp_id(const char * numstring)
```

AST · строки 249–300

```
252 Объявляет — char aaa[3];
254 Если ((cst_strlen(numstring) == 4) && (numstring[2] == '0') && (numstring[3] == '0'))
258   Если (numstring[1] == '0')
259     Возвращает en_exp_number(numstring)
260   Иначе
262     Записывает в aaa[0] значение numstring[0]
263     Записывает в aaa[1] значение numstring[1]
264     Записывает в aaa[2] значение '\0'
265     Возвращает val_append(en_exp_number(aaa), cons_val(string_val("hundred"),0))
269 Иначе
269   Если ((cst_strlen(numstring) == 3) && (numstring[0] != '0') && (numstring[1] == '0') && (numstring[2] == '0'))
274     Возвращает cons_val(string_val(digit2num[numstring[0]-'0']), cons_val(string_val("hundred"),0))
277   Иначе
277     Если ((cst_strlen(numstring) == 2) && (numstring[0] == '0') && (numstring[1] == '0'))
279       Возвращает cons_val(string_val("zero"), cons_val(string_val("zero"),NULL))
281     Иначе
281       Если ((cst_strlen(numstring) == 2) && (numstring[0] == '0'))
282         Возвращает cons_val(string_val("oh"), en_exp_digits(&numstring[1]))
284       Иначе
284         Если (((cst_strlen(numstring) == 4) && (numstring[1] == '0') && (numstring[2] == '0')) || (cst_strlen(numstring) < 3))
287           Возвращает en_exp_number(numstring)
288         Иначе
288           Если (cst_strlen(numstring)%2 == 1)
290             Возвращает cons_val(string_val(digit2num[numstring[0]-'0']), en_exp_id(&numstring[1]))
293           Иначе
295             Записывает в aaa[0] значение numstring[0]
296             Записывает в aaa[1] значение numstring[1]
297             Записывает в aaa[2] значение '\0'
298             Возвращает val_append(en_exp_number(aaa),en_exp_id(&numstring[2]))
```

<a id="sym-331075"></a>

## en_exp_real

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/usenglish/us_expand.c, строка 302 · function

```
cst_val * en_exp_real(const char * numstring)
```

AST · строки 302–337

```
304 Объявляет — char *aaa;
305 Объявляет — const char *p;
306 Объявляет — cst_val *r;
308 Если (numstring && (numstring[0] == '-'))
309   Записывает в r значение cons_val(string_val("minus"), en_exp_real(&numstring[1]))
311 Иначе
311   Если (numstring && (numstring[0] == '+'))
312     Записывает в r значение cons_val(string_val("plus"), en_exp_real(&numstring[1]))
314   Иначе
314     Если (((p=strchr(numstring,'e')) != 0) || ((p=strchr(numstring,'E')) != 0))
317       Записывает в aaa значение cst_strdup(numstring)
318       Записывает в aaa[cst_strlen(numstring)-cst_strlen(p)] значение '\0'
319       Записывает в r значение val_append(en_exp_real(aaa), cons_val(string_val("e"), en_exp_real(p+1)))
322       Вызывает cst_free(aaa)
324     Иначе
324       Если ((p=strchr(numstring,'.')) != 0)
326         Записывает в aaa значение cst_strdup(numstring)
327         Записывает в aaa[cst_strlen(numstring)-cst_strlen(p)] значение '\0'
328         Записывает в r значение val_append(en_exp_number(aaa), cons_val(string_val("point"), en_exp_digits(p+1)))
331         Вызывает cst_free(aaa)
333       Иначе
334         Записывает в r значение en_exp_number(numstring)
336 Возвращает r
```

<a id="sym-331076"></a>

## en_exp_digits

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/usenglish/us_expand.c, строка 339 · function

```
cst_val * en_exp_digits(const char * numstring)
```

AST · строки 339–354

```
342 Объявляет — cst_val *d = 0;
343 Объявляет — const char *p;
345 Цикл — for (p=numstring; *p; p++)
347   Если ((*p >= '0') && (*p <= '9'))
348     Записывает в d значение cons_val(string_val(digit2num[*p-'0']),d)
349   Иначе
350     Записывает в d значение cons_val(string_val("umpty"),d)
353 Возвращает val_reverse(d)
```

<a id="sym-331077"></a>

## en_exp_letters

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/usenglish/us_expand.c, строка 356 · function

```
cst_val * en_exp_letters(const char * lets)
```

AST с фрагментами · строки 356–380

```
359 Объявляет — char *aaa;
360 Объявляет — cst_val *r;
361 Объявляет — int i;
363 Записывает в aaa значение cst_alloc(char,2)
364 Записывает в aaa[1] значение '\0'
365 Цикл — for (r=0,i=0; lets[i] != '\0'; i++)
367   Записывает в aaa[0] значение lets[i]
368   Если (isupper((int)aaa[0]))
369     Записывает в aaa[0] значение tolower((int)aaa[0])
370   Если (strchr("0123456789",aaa[0]))
371     Записывает в r значение cons_val(string_val(digit2num[aaa[0]-'0']),r)
372   Иначе
372     Если (cst_streq(aaa,"a"))
373       Записывает в r значение cons_val(string_val("_a"),r)
374     Иначе
375       Записывает в r значение cons_val(string_val(aaa),r)
377 Вызывает cst_free(aaa)
379 Возвращает val_reverse(r)
```

<a id="sym-331078"></a>

## en_exp_roman

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/usenglish/us_expand.c, строка 382 · function

```
int en_exp_roman(const char * roman)
```

AST · строки 382–411

```
384 Объявляет — int val;
385 Объявляет — const char *p;
386 Записывает в val значение 0
388 Цикл — for (p=roman; *p != 0; p++)
390   Если (*p == 'X')
391     Обновляет val операцией += с 10
392   Иначе
392     Если (*p == 'V')
393       Обновляет val операцией += с 5
394     Иначе
394       Если (*p == 'I')
396         Если (p[1] == 'V')
398           Обновляет val операцией += с 4
399           Операция — p++
401         Иначе
401           Если (p[1] == 'X')
403             Обновляет val операцией += с 9
404             Операция — p++
406           Иначе
407             Обновляет val операцией += с 1
410 Возвращает val
```

<a id="sym-331079"></a>

## us_f0_model

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/usenglish/us_f0.h, строка 56 · prototype

```
cst_utterance * us_f0_model(cst_utterance * u)
```

[Разбор связанной реализации](symbols-0332.md#sym-331085)

<a id="sym-331080"></a>

## apply_lr_model

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/usenglish/us_f0_model.c, строка 46 · function

```
void apply_lr_model(cst_item * s,const us_f0_lr_term * f0_lr_terms,float * start,float * mid,float * end)
```

AST · строки 46–80

```
52 Объявляет — int i;
53 Объявляет — const cst_val *v=0;
54 Объявляет — float fv;
57 Записывает в *start значение f0_lr_terms[0].start
58 Записывает в *mid значение f0_lr_terms[0].mid
59 Записывает в *end значение f0_lr_terms[0].end
60 Цикл — for (i=1; f0_lr_terms[i].feature; i++)
62   Если (!cst_streq(f0_lr_terms[i].feature,f0_lr_terms[i-1].feature))
63     Записывает в v значение ffeature(s,f0_lr_terms[i].feature)
64   Если (f0_lr_terms[i].type)
66     Если (cst_streq(val_string(v),f0_lr_terms[i].type))
67       Записывает в fv значение 1.0
68     Иначе
69       Записывает в fv значение 0.0
71   Иначе
72     Записывает в fv значение val_float(v)
73   Обновляет (*start) операцией += с fv*f0_lr_terms[i].start
74   Обновляет (*mid) операцией += с fv*f0_lr_terms[i].mid
75   Обновляет (*end) операцией += с fv*f0_lr_terms[i].end
```

<a id="sym-331081"></a>

## add_target_point

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/usenglish/us_f0_model.c, строка 82 · function

```
void add_target_point(cst_relation * targ,float pos,float f0)
```

AST · строки 82–96

```
84 Объявляет — cst_item *t;
87 Записывает в t значение relation_append(targ,NULL)
88 Вызывает item_set_float(t,"pos",pos)
90 Если (f0 > 500.0)
91   Вызывает item_set_float(t,"f0",500.0)
92 Иначе
92   Если (f0 < 50.0)
93     Вызывает item_set_float(t,"f0",50.0)
94   Иначе
95     Вызывает item_set_float(t,"f0",f0)
```

<a id="sym-331082"></a>

## post_break

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/usenglish/us_f0_model.c, строка 103 · function

```
int post_break(cst_item * syl)
```

AST · строки 103–112

```
105 Если ((item_prev(syl) == 0) || (cst_streq("pau", ffeature_string(syl, "R:SylStructure.daughter.R:Segment.p.name"))))
109   Возвращает TRUE
110 Иначе
111   Возвращает FALSE
```

<a id="sym-331083"></a>

## pre_break

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/usenglish/us_f0_model.c, строка 114 · function

```
int pre_break(cst_item * syl)
```

AST · строки 114–123

```
116 Если ((item_next(syl) == 0) || (cst_streq("pau", ffeature_string(syl, "R:SylStructure.daughtern.R:Segment.n.name"))))
120   Возвращает TRUE
121 Иначе
122   Возвращает FALSE
```

<a id="sym-331084"></a>

## vowel_mid

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/usenglish/us_f0_model.c, строка 125 · function

```
float vowel_mid(cst_item * syl)
```

AST · строки 125–150

```
128 Объявляет — cst_item *s;
129 Объявляет — cst_item *ts;
130 Объявляет — const cst_phoneset *ps = item_phoneset(syl);
132 Записывает в ts значение item_daughter(item_as(syl,"SylStructure"))
133 Цикл — for (s=ts; s; s = item_next(s))
135   Если (cst_streq("+", phone_feature_string(ps,item_feat_string(s,"name"), "vc")))
138     Возвращает (item_feat_float(s,"end")+ ffeature_float(s,"R:Segment.p.end"))/2.0
144 Если (ts == 0)
145   Возвращает 0
148 Возвращает (item_feat_float(ts,"end")+ ffeature_float(ts,"R:Segment.p.end"))/2.0
```

<a id="sym-331085"></a>

## us_f0_model

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/usenglish/us_f0_model.c, строка 152 · function

```
cst_utterance * us_f0_model(cst_utterance * u)
```

AST · строки 152–225

```
155 Объявляет — cst_item *syl, *t, *nt;
156 Объявляет — cst_relation *targ_rel;
157 Объявляет — float mean, stddev, local_mean, local_stddev;
158 Объявляет — float start, mid, end, lend;
159 Объявляет — float seg_end;
161 Если (feat_present(u->features,"no_f0_target_model"))
162   Возвращает u
164 Записывает в targ_rel значение utt_relation_create(u,"Target")
165 Записывает в mean значение get_param_float(u->features,"int_f0_target_mean", 100.0)
166 Обновляет mean операцией *= с get_param_float(u->features,"f0_shift", 1.0)
167 Записывает в stddev значение get_param_float(u->features,"int_f0_target_stddev", 12.0)
169 Записывает в lend значение 0
170 Цикл — for (syl=relation_head(utt_relation(u,"Syllable")); syl; syl = item_next(syl))
179   Если (!item_daughter(item_as(syl,"SylStructure")))
180     Переходит к следующей итерации — continue;
182   Записывает в local_mean значение ffeature_float(syl,"R:SylStructure.parent.R:Token.parent.local_f0_shift")
183   Если (local_mean)
184     Обновляет local_mean операцией *= с mean
185   Иначе
186     Записывает в local_mean значение mean
187   Записывает в local_stddev значение ffeature_float(syl,"R:SylStructure.parent.R:Token.parent.local_f0_range")
188   Если (local_stddev == 0.0)
189     Записывает в local_stddev значение stddev
191   Вызывает apply_lr_model(syl,f0_lr_terms,&start,&mid,&end)
192   Если (post_break(syl))
193     Записывает в lend значение map_f0(start,local_mean,local_stddev)
194   Вызывает add_target_point(targ_rel, ffeature_float(syl, "R:SylStructure.daughter.R:Segment.p.end"), map_f0((start+lend)/2.0,local_mean,local_stddev))
198   Вызывает add_target_point(targ_rel, vowel_mid(syl), map_f0(mid,local_mean,local_stddev))
201   Записывает в lend значение map_f0(end,local_mean,local_stddev)
202   Если (pre_break(syl))
203     Вызывает add_target_point(targ_rel, ffeature_float(syl,"R:SylStructure.daughtern.end"), map_f0(end,local_mean,local_stddev))
209 Записывает в t значение relation_head(targ_rel)
210 Если (t == 0)
211   Вызывает add_target_point(targ_rel,0,mean)
212 Иначе
212   Если (item_feat_float(t,"pos") > 0)
214     Записывает в nt значение item_prepend(t,NULL)
215     Вызывает item_set_float(nt,"pos",0.0)
216     Вызывает item_set_float(nt,"f0",item_feat_float(t,"f0"))
219 Записывает в t значение relation_tail(targ_rel)
220 Записывает в seg_end значение item_feat_float(relation_tail(utt_relation(u,"Segment")),"end")
221 Если (item_feat_float(t,"pos") < seg_end)
222   Вызывает add_target_point(targ_rel,seg_end,item_feat_float(t,"f0"))
224 Возвращает u
```

<a id="sym-331086"></a>

## gpos

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/usenglish/us_ffeatures.c, строка 48 · prototype

```
const cst_val * gpos(const cst_item * word)
```

[Разбор связанной реализации](symbols-0332.md#sym-331087)

<a id="sym-331087"></a>

## gpos

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/usenglish/us_ffeatures.c, строка 61 · function

```
const cst_val * gpos(const cst_item * word)
```

AST · строки 61–77

```
64 Объявляет — const char *w;
65 Объявляет — int s,t;
67 Записывает в w значение item_feat_string(word,"name")
69 Цикл — for (s=0; us_gpos[s]; s++)
71   Цикл — for (t=1; us_gpos[s][t]; t++)
72     Если (cst_streq(w,val_string(us_gpos[s][t])))
73       Возвращает us_gpos[s][0]
76 Возвращает (cst_val *)&val_string_content
```

<a id="sym-331088"></a>

## num_digits

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/usenglish/us_ffeatures.c, строка 79 · function

```
const cst_val * num_digits(const cst_item * token)
```

AST · строки 79–84

```
81 Объявляет — const char *name = item_feat_string(token,"name");
83 Возвращает val_int_n(cst_strlen(name))
```

<a id="sym-331089"></a>

## month_range

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/usenglish/us_ffeatures.c, строка 86 · function

```
const cst_val * month_range(const cst_item * token)
```

AST · строки 86–94

```
88 Объявляет — int v = item_feat_int(token,"name");
90 Если ((v > 0) && ( v < 32))
91   Возвращает VAL_STRING_1
92 Иначе
93   Возвращает VAL_STRING_0
```

<a id="sym-331090"></a>

## token_pos_guess

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/usenglish/us_ffeatures.c, строка 96 · function

```
const cst_val * token_pos_guess(const cst_item * token)
```

AST · строки 96–160

```
98 Объявляет — const char *name = item_feat_string(token,"name");
99 Объявляет — char *dc = cst_downcase(name);
100 Объявляет — const cst_val *r;
102 Если (cst_regex_match(cst_rx_digits,dc))
103   Записывает в r значение &val_string_numeric
104 Иначе
104   Если ((cst_regex_match(cst_rx_double,dc)) || (cst_regex_match(cst_rx_double,dc)))
106     Записывает в r значение &val_string_number
107   Иначе
107     Если (cst_streq(dc,"jan") || cst_streq(dc,"january") || cst_streq(dc,"feb") || cst_streq(dc,"february") || cst_streq(dc,"mar") || cst_streq(dc,"march") || cst_streq(dc,"apr") || cst_streq(dc,"april") || cst_streq(dc,"may") || cst_streq(dc,"jun") || cst_streq(dc,"june") || cst_streq(dc,"jul") || cst_streq(dc,"july") || cst_streq(dc,"aug") || cst_streq(dc,"august") || cst_streq(dc,"sep") || cst_streq(dc,"sept") || cst_streq(dc,"september") || cst_streq(dc,"oct") || cst_streq(dc,"october") || cst_streq(dc,"nov") || cst_streq(dc,"november") || cst_streq(dc,"dec") || cst_streq(dc,"december"))
131       Записывает в r значение &val_string_month
132     Иначе
132       Если (cst_streq(dc,"sun") || cst_streq(dc,"sunday") || cst_streq(dc,"mon") || cst_streq(dc,"monday") || cst_streq(dc,"tue") || cst_streq(dc,"tues") || cst_streq(dc,"tuesday") || cst_streq(dc,"wed") || cst_streq(dc,"wednesday") || cst_streq(dc,"thu") || cst_streq(dc,"thurs") || cst_streq(dc,"thursday") || cst_streq(dc,"fri") || cst_streq(dc,"friday") || cst_streq(dc,"sat") || cst_streq(dc,"saturday"))
148         Записывает в r значение &val_string_day
150       Иначе
150         Если (cst_streq(dc,"a"))
151           Записывает в r значение &val_string_a
152         Иначе
152           Если (cst_streq(dc,"flight"))
153             Записывает в r значение &val_string_flight
154           Иначе
154             Если (cst_streq(dc,"to"))
155               Записывает в r значение &val_string_to
156             Иначе
157               Записывает в r значение &val_string_other
158 Вызывает cst_free(dc)
159 Возвращает r
```

<a id="sym-331091"></a>

## content_words_in

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/usenglish/us_ffeatures.c, строка 162 · function

```
const cst_val * content_words_in(const cst_item * p)
```

AST · строки 162–174

```
164 Объявляет — const cst_item *s;
165 Объявляет — int i=0;
166 Записывает в p значение item_as(p,"Word")
167 Записывает в s значение item_as(path_to_item(p,"R:SylStructure.R:Phrase.parent.daughter1"),"Word")
168 Цикл — for (;s && !item_equal(p,s);s=item_next(s))
170   Если (cst_streq(ffeature_string(s,"gpos"),"content"))
171     Операция — i++
173 Возвращает val_string_n(i)
```

<a id="sym-331092"></a>

## content_words_out

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/usenglish/us_ffeatures.c, строка 176 · function

```
const cst_val * content_words_out(const cst_item * p)
```

AST · строки 176–197

```
178 Объявляет — const cst_item *s;
179 Объявляет — int i=0;
180 Записывает в p значение item_as(p,"Word")
181 Записывает в s значение item_as(path_to_item(p,"R:SylStructure.R:Phrase.parent.daughtern"),"Word")
182 Ветка препроцессора — #if 1 /* fix by uratec */
183   Цикл — for (;s && !item_equal(p,s);s=item_prev(s))
185     Если (cst_streq(ffeature_string(s,"gpos"),"content"))
186       Операция — i++
188   Ветка препроцессора — #else
189     Цикл — for (;s && !item_equal(p,s);p=item_next(p))
191       Если (cst_streq(ffeature_string(p,"gpos"),"content"))
192         Операция — i++
194     Если (cst_streq(ffeature_string(s,"gpos"), "content"))
194       Операция — i++
196 Возвращает val_string_n(i)
```

<a id="sym-331093"></a>

## cg_content_words_in_phrase

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/usenglish/us_ffeatures.c, строка 199 · function

```
const cst_val * cg_content_words_in_phrase(const cst_item * p)
```

AST · строки 199–203

```
201 Возвращает float_val(ffeature_float(p,"R:SylStructure.parent.parent.R:Word.content_words_in") + ffeature_float(p,"R:SylStructure.parent.parent.R:Word.content_words_out"))
```

<a id="sym-331094"></a>

## us_ff_register

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/usenglish/us_ffeatures.c, строка 206 · function

```
void us_ff_register(cst_features * ffunctions)
```

AST · строки 206–220

```
210 Вызывает basic_ff_register(ffunctions)
212 Вызывает ff_register(ffunctions, "gpos",gpos)
213 Вызывает ff_register(ffunctions, "num_digits",num_digits)
214 Вызывает ff_register(ffunctions, "month_range",month_range)
215 Вызывает ff_register(ffunctions, "token_pos_guess",token_pos_guess)
216 Вызывает ff_register(ffunctions, "content_words_in",content_words_in)
217 Вызывает ff_register(ffunctions, "content_words_out",content_words_out)
218 Вызывает ff_register(ffunctions, "lisp_cg_content_words_in_phrase",cg_content_words_in_phrase)
```

<a id="sym-331095"></a>

## us_ff_register

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/usenglish/us_ffeatures.h, строка 45 · prototype

```
void us_ff_register(cst_features * ffunctions)
```

[Разбор связанной реализации](symbols-0332.md#sym-331094)

<a id="sym-331096"></a>

## text_splitable

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/usenglish/us_text.c, строка 47 · prototype

```
int text_splitable(const char * s,int i)
```

[Разбор связанной реализации](symbols-0332.md#sym-331107)

<a id="sym-331097"></a>

## state_name

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/usenglish/us_text.c, строка 48 · prototype

```
cst_val * state_name(const char * name,cst_item * t)
```

[Разбор связанной реализации](symbols-0332.md#sym-331108)

<a id="sym-331098"></a>

## rex_like

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/usenglish/us_text.c, строка 94 · function

```
int rex_like(const cst_item * t)
```

AST · строки 94–149

```
97 Объявляет — char *pn = cst_downcase(ffeature_string(t,"p.name"));
98 Объявляет — char *ppn = cst_downcase(ffeature_string(t,"p.p.name"));
99 Объявляет — int v = 0;
101 Если (cst_streq(pn,"louis") || cst_streq(pn,"henry") || cst_streq(pn,"charles") || cst_streq(pn,"philip") || cst_streq(pn,"george") || cst_streq(pn,"edward") || cst_streq(pn,"pius") || cst_streq(pn,"william") || cst_streq(pn,"richard") || cst_streq(pn,"ptolemy") || cst_streq(pn,"john") || cst_streq(pn,"paul") || cst_streq(pn,"peter") || cst_streq(pn,"nicholas") || cst_streq(pn,"frederick") || cst_streq(pn,"james") || cst_streq(pn,"alfonso") || cst_streq(pn,"ivan") || cst_streq(pn,"napolean") || cst_streq(pn,"leo") || cst_streq(pn,"gregory") || cst_streq(pn,"catherine") || cst_streq(pn,"alexandria") || cst_streq(pn,"pierre") || cst_streq(pn,"elizabeth") || cst_streq(pn,"mary"))
127   Записывает в v значение 1
128 Иначе
128   Если (cst_streq(ppn,"king") || cst_streq(ppn,"queen") || cst_streq(ppn,"pope") || cst_streq(ppn,"duke") || cst_streq(ppn,"tsar") || cst_streq(ppn,"emperor") || cst_streq(ppn,"shah") || cst_streq(ppn,"ceasar") || cst_streq(ppn,"duchess") || cst_streq(ppn,"tsarina") || cst_streq(ppn,"empress") || cst_streq(ppn,"baron") || cst_streq(ppn,"baroness") || cst_streq(ppn,"sultan") || cst_streq(ppn,"count") || cst_streq(ppn,"countess"))
144     Записывает в v значение 1
146 Вызывает cst_free(pn)
147 Вызывает cst_free(ppn)
148 Возвращает v
```

<a id="sym-331099"></a>

## section_like

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/usenglish/us_text.c, строка 151 · function

```
int section_like(const cst_item * t)
```

AST · строки 151–176

```
154 Объявляет — char *pn = cst_downcase(ffeature_string(t,"p.name"));
155 Объявляет — int v = 0;
157 Если (cst_streq(pn,"section") || cst_streq(pn,"chapter") || cst_streq(pn,"part") || cst_streq(pn,"phrase") || cst_streq(pn,"verse") || cst_streq(pn,"scene") || cst_streq(pn,"act") || cst_streq(pn,"book") || cst_streq(pn,"volume") || cst_streq(pn,"chap") || cst_streq(pn,"war") || cst_streq(pn,"apollo") || cst_streq(pn,"trek") || cst_streq(pn,"fortran"))
171   Записывает в v значение 1
173 Вызывает cst_free(pn)
175 Возвращает v
```

<a id="sym-331100"></a>

## us_textanalysis

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/usenglish/us_text.c, строка 178 · function

```
cst_utterance * us_textanalysis(cst_utterance * u)
```

AST · строки 178–184

```
180 Если (!feat_present(u->features, "tokentowords_func"))
181   Вызывает utt_set_feat(u, "tokentowords_func", itemfunc_val(us_tokentowords))
183 Возвращает default_textanalysis(u)
```

<a id="sym-331101"></a>

## us_tokentowords_one

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/usenglish/us_text.c, строка 186 · prototype

```
cst_val * us_tokentowords_one(cst_item * token,const char * name)
```

[Разбор связанной реализации](symbols-0332.md#sym-331106)

<a id="sym-331102"></a>

## us_tokentowords

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/usenglish/us_text.c, строка 187 · function

```
cst_val * us_tokentowords(cst_item * token)
```

AST · строки 187–190

```
189 Возвращает us_tokentowords_one(token, item_feat_string(token, "name"))
```

<a id="sym-331103"></a>

## add_break

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/usenglish/us_text.c, строка 192 · function

```
cst_val * add_break(cst_val * l)
```

AST · строки 192–210

```
195 Объявляет — const cst_val *i;
196 Объявляет — cst_val *t;
197 Объявляет — cst_features *f;
199 Цикл — for (i=l; val_cdr(i); i=val_cdr(i))
199   Операция — ;
201 Если (i)
203   Записывает в f значение new_features()
204   Вызывает feat_set_string(f,"break","1")
205   Записывает в t значение cons_val(val_car(i),features_val(f))
206   Вызывает set_car((cst_val *)i,t)
209 Возвращает l
```

<a id="sym-331104"></a>

## contains_unicode_single_quote

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/usenglish/us_text.c, строка 212 · function

```
int contains_unicode_single_quote(const char * name)
```

AST · строки 212–226

```
214 Объявляет — static const char *unicode_single_quote = "’";
215 Объявляет — int i;
217 Цикл — for (i=0; name[i]; i++)
220   Если ((name[i] == unicode_single_quote[0]) && (name[i+1] == unicode_single_quote[1]) && (name[i+2] == unicode_single_quote[2]))
223     Возвращает TRUE
225 Возвращает FALSE
```

<a id="sym-331105"></a>

## map_unicode_single_quote

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/usenglish/us_text.c, строка 228 · function

```
char * map_unicode_single_quote(const char * name)
```

AST · строки 228–249

```
230 Объявляет — static const char *unicode_single_quote = "’";
231 Объявляет — int i,j;
232 Объявляет — char *aaa = cst_strdup(name);
234 Цикл — for (i=0,j=0; name[i]; i++,j++)
236   Если ((name[i] == unicode_single_quote[0]) && (name[i+1] == unicode_single_quote[1]) && (name[i+2] == unicode_single_quote[2]))
240     Записывает в aaa[j] значение '\''
241     Обновляет i операцией += с 2
243   Иначе
244     Записывает в aaa[j] значение name[i]
246 Записывает в aaa[j] значение '\0'
248 Возвращает aaa
```

<a id="sym-331106"></a>

## us_tokentowords_one

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/usenglish/us_text.c, строка 251 · function

```
cst_val * us_tokentowords_one(cst_item * token,const char * name)
```

AST · строки 251–840

```
254 Объявляет — const char *p;
255 Объявляет — char *aaa, *bbb, *ccc, *ppp;
256 Объявляет — int i,j,k,l;
257 Объявляет — cst_val *r, *s, *ss;
258 Объявляет — const cst_val *rr;
259 Объявляет — const char *nsw = "";
260 Объявляет — const char *ssml_alias = "";
261 Объявляет — const char *token_name = "";
262 Объявляет — cst_lexicon *lex;
263 Объявляет — cst_utterance *utt;
270 Если (item_feat_present(token,"phones"))
271   Возвращает cons_val(string_val(name),NULL)
273 Если (item_feat_present(token,"nsw"))
274   Записывает в nsw значение item_feat_string(token,"nsw")
276 Записывает в token_name значение item_name(token)
278 Если ((item_feat_present(token,"ssml_alias")) && (!cst_streq(token_name,name)))
283   Записывает в ssml_alias значение item_feat_string(token,"ssml_alias")
284   Если (cst_streq(ssml_alias,ffeature_string(token,"p.ssml_alias")))
286     Возвращает NULL
287   Иначе
289     Возвращает cons_val(string_val(ssml_alias),NULL)
293 Записывает в utt значение item_utt(token)
294 Записывает в lex значение val_lexicon(feat_val(utt->features,"lexicon"))
296 Если (cst_streq("1",get_param_string(item_feats(token),"ssml_comment","0")))
297   Записывает в r значение NULL
298 Иначе
298   Если ((cst_streq("a",name) || cst_streq("A",name)) && ((item_next(token) == 0) || (!cst_streq(name,item_name(token))) || (!cst_streq("",ffeature_string(token,"punc")))))
303     Записывает в r значение cons_val(string_val("_a"),0)
305   Иначе
305     Если (cst_strlen(name) == 0)
306       Записывает в r значение NULL
307     Иначе
307       Если (cst_regex_match(dottedabbrevs,name))
309         Записывает в aaa значение cst_strdup(name)
310         Цикл — for (i=j=0; aaa[i]; i++)
311           Если (aaa[i] != '.')
313             Записывает в aaa[j] значение aaa[i]
314             Операция — j++
316         Записывает в aaa[j] значение '\0'
317         Записывает в r значение en_exp_letters(aaa)
318         Вызывает cst_free(aaa)
320       Иначе
320         Если (cst_regex_match(cst_rx_commaint,name))
322           Записывает в aaa значение cst_strdup(name)
323           Цикл — for (j=i=0; i < (signed int)cst_strlen(name); i++)
324             Если (name[i] != ',')
326               Записывает в aaa[j] значение name[i]
327               Операция — j++
329           Записывает в aaa[j] значение '\0'
330           Записывает в r значение en_exp_real(aaa)
331           Вызывает cst_free(aaa)
333         Иначе
333           Если (cst_regex_match(sevenphonenumber,name))
335             Записывает в p значение strchr(name,'-')
336             Записывает в aaa значение cst_strdup(name)
337             Записывает в aaa[cst_strlen(name)-cst_strlen(p)] значение '\0'
338             Записывает в bbb значение cst_strdup(p+1)
339             Записывает в r значение val_append(add_break(en_exp_digits(aaa)), en_exp_digits(bbb))
341             Вызывает cst_free(aaa)
342             Вызывает cst_free(bbb)
344           Иначе
344             Если ((cst_regex_match(threedigits,name) && ((!cst_regex_match(cst_rx_digits,ffeature_string(token,"p.name")) && cst_regex_match(threedigits,ffeature_string(token,"n.name")) && cst_regex_match(fourdigits,ffeature_string(token,"n.n.name"))) || (cst_regex_match(sevenphonenumber,ffeature_string(token,"n.name"))) || (!cst_regex_match(cst_rx_digits,ffeature_string(token,"p.p.name")) && cst_regex_match(threedigits,ffeature_string(token,"p.name")) && cst_regex_match(fourdigits,ffeature_string(token,"n.name"))))) || (cst_regex_match(fourdigits,name) && (!cst_regex_match(cst_rx_digits,ffeature_string(token,"n.name")) && cst_regex_match(threedigits,ffeature_string(token,"p.name")) && cst_regex_match(threedigits,ffeature_string(token,"p.p.name")))))
359               Если (cst_streq("",ffeature_string(token,"punc")))
360                 Вызывает item_set_string(token,"punc",",")
361               Записывает в r значение add_break(en_exp_digits(name))
363             Иначе
363               Если (cst_regex_match(numbertime,name))
365                 Записывает в p значение strchr(name,':')
366                 Записывает в aaa значение cst_strdup(name)
367                 Записывает в aaa[cst_strlen(name)-cst_strlen(p)] значение '\0'
368                 Записывает в bbb значение cst_strdup(p+1)
370                 Записывает в r значение en_exp_number(aaa)
371                 Если (!cst_streq("00",bbb))
372                   Записывает в r значение val_append(r,en_exp_id(bbb))
375                 Вызывает cst_free(aaa)
376                 Вызывает cst_free(bbb)
378               Иначе
378                 Если (cst_regex_match(numbertimexm,name))
380                   Записывает в p значение strchr(name,':')
381                   Если (!p)
381                     Записывает в p значение strchr(name,'.')
382                   Записывает в aaa значение cst_strdup(name)
383                   Записывает в aaa[cst_strlen(name)-cst_strlen(p)] значение '\0'
384                   Записывает в bbb значение cst_strdup(p+1)
385                   Записывает в bbb[2] значение '\0'
386                   Записывает в ccc значение cst_strdup(p+3)
388                   Записывает в r значение en_exp_number(aaa)
389                   Если (!cst_streq("00",bbb))
390                     Записывает в r значение val_append(r,en_exp_id(bbb))
393                   Записывает в r значение val_append(r,en_exp_letters(ccc))
395                   Вызывает cst_free(aaa)
396                   Вызывает cst_free(bbb)
397                   Вызывает cst_free(ccc)
399                 Иначе
399                   Если (cst_regex_match(digits2dash,name))
401                     Записывает в bbb значение cst_strdup(name)
402                     Цикл — for (ss=0,ppp=aaa=bbb; *ppp; ppp++)
404                       Если (*ppp == '-')
407                         Цикл с условием — while ((*ppp != '\0') && (*ppp == '-'))
409                           Записывает в *ppp значение '\0'
410                           Операция — ppp++
412                         Записывает в ss значение cons_val(string_val(aaa),ss)
413                         Записывает в aaa значение ppp
416                     Записывает в ss значение cons_val(string_val(aaa),ss)
417                     Если ((val_length(ss) == 2) && (atoi(val_string(val_car(val_cdr(ss)))) < atoi(val_string(val_car(ss)))) && /* small to large */ (abs(cst_strlen(val_string(val_car(val_cdr(ss)))) - cst_strlen(val_string(val_car(ss)))) < 2))
424                       Записывает в r значение val_append(us_tokentowords_one(token,val_string(val_car(val_cdr(ss)))), cons_val(string_val("to"), us_tokentowords_one(token,val_string(val_car(ss)))))
429                     Иначе
431                       Записывает в r значение 0
432                       Цикл — for (rr=ss; rr; rr=val_cdr(rr))
434                         Записывает в r значение val_append( add_break(en_exp_digits(val_string(val_car(rr)))),r)
439                     Вызывает delete_val(ss)
440                     Вызывает cst_free(bbb)
442                   Иначе
442                     Если (cst_regex_match(leadingzerodigits,name))
444                       Записывает в r значение en_exp_digits(name)
446                     Иначе
446                       Если (cst_regex_match(cst_rx_digits,name))
448                         Если (cst_streq("nide",nsw))
449                           Записывает в r значение en_exp_id(name)
450                         Иначе
451                           Объявляет — const cst_val *tv;
452                           Объявляет — const char *ts;
453                           Объявляет — char *rname;
455                           Записывает в rname значение cst_strdup(item_feat_string(token,"name"))
456                           Если (cst_streq(name,rname))
457                             Записывает в tv значение cart_interpret(token,&us_nums_cart)
458                           Иначе
460                             Вызывает item_set_string(token,"name",name)
461                             Записывает в tv значение cart_interpret(token,&us_nums_cart)
462                             Вызывает item_set_string(token,"name",rname)
464                           Вызывает cst_free(rname)
465                           Записывает в ts значение val_string(tv)
466                           Если (cst_streq(ts,"ordinal"))
467                             Записывает в r значение en_exp_ordinal(name)
468                           Иначе
468                             Если (cst_streq(ts,"digits"))
469                               Записывает в r значение en_exp_digits(name)
470                             Иначе
470                               Если (cst_streq(ts,"year"))
471                                 Записывает в r значение en_exp_id(name)
472                               Иначе
473                                 Записывает в r значение en_exp_number(name)
476                       Иначе
476                         Если (cst_regex_match(romannums,name))
478                           Если (cst_streq("",ffeature_string(token,"p.punc")))
480                             Объявляет — char n[10];
481                             Вызывает cst_sprintf(n,"%d",en_exp_roman(name))
482                             Если (rex_like(token))
483                               Записывает в r значение cons_val(string_val("the"), en_exp_ordinal(n))
485                             Иначе
485                               Если (section_like(token))
486                                 Записывает в r значение en_exp_number(n)
487                               Иначе
488                                 Записывает в r значение en_exp_letters(name)
490                           Иначе
491                             Записывает в r значение en_exp_letters(name)
493                         Иначе
493                           Если (cst_regex_match(drst,name))
495                             Объявляет — const char *street;
496                             Объявляет — const char *saint;
497                             Если ((name[0] == 's') || (name[0] == 'S'))
499                               Записывает в street значение "street"
500                               Записывает в saint значение "saint"
502                             Иначе
504                               Записывает в street значение "drive"
505                               Записывает в saint значение "doctor"
507                             Если ((item_next(token) == 0) || strchr(item_feat_string(token,"punc"),','))
509                               Записывает в r значение cons_val(string_val(street),NULL)
510                             Иначе
510                               Если (strchr(ffeature_string(token,"punc"),','))
511                                 Записывает в r значение cons_val(string_val(saint),NULL)
512                               Иначе
514                                 Объявляет — const char *pname = ffeature_string(token,"p.name");
515                                 Объявляет — const char *nname = ffeature_string(token,"n.name");
516                                 Если ((pname[0] >= 'A') && (pname[0] <= 'Z') && (nname[0] >= 'a') && (nname[0] <= 'z'))
518                                   Записывает в r значение cons_val(string_val(street),NULL)
519                                 Иначе
519                                   Если ((pname[0] >= '0') && (pname[0] <= '9') && (nname[0] >= 'a') && (nname[0] <= 'z'))
521                                     Записывает в r значение cons_val(string_val(street),NULL)
522                                   Иначе
522                                     Если ((pname[0] >= 'a') && (pname[0] <= 'z') && (nname[0] >= 'A') && (nname[0] <= 'Z'))
524                                       Записывает в r значение cons_val(string_val(saint),NULL)
525                                     Иначе
525                                       Если (cst_streq(ffeature_string(token,"n.whitespace")," "))
526                                         Записывает в r значение cons_val(string_val(saint),NULL)
527                                       Иначе
528                                         Записывает в r значение cons_val(string_val(street),NULL)
530                             Если (cst_streq(item_feat_string(token,"punc"),"."))
531                               Вызывает item_set_string(token,"punc","")
533                           Иначе
533                             Если (cst_streq(name,"Mr"))
535                               Вызывает item_set_string(token,"punc","")
536                               Записывает в r значение cons_val(string_val("mister"),NULL)
538                             Иначе
538                               Если (cst_streq(name,"Mrs"))
540                                 Вызывает item_set_string(token,"punc","")
541                                 Записывает в r значение cons_val(string_val("missus"),NULL)
543                               Иначе
543                                 Если ((cst_streq(name,"read")) || (cst_streq(name,"lead")))
547                                   Объявляет — const char *pname = ffeature_string(token,"p.name");
549                                   Цикл — for (i=0; eedwords[i]; i++)
550                                     Если (cst_streq(pname,eedwords[i]))
551                                       Выходит из ближайшего цикла или switch — break;
553                                   Если (eedwords[i])
555                                     Если (name[0] == 'r')
556                                       Записывает в r значение cons_val(string_val("reed"),NULL)
557                                     Иначе
558                                       Записывает в r значение cons_val(string_val("leed"),NULL)
560                                   Иначе
562                                     Если (name[0] == 'r')
563                                       Записывает в r значение cons_val(string_val("red"),NULL)
564                                     Иначе
565                                       Записывает в r значение cons_val(string_val("led"),NULL)
568                                 Иначе
568                                   Если (cst_streq(name,"am") || cst_streq(name,"AM"))
570                                     Если (!cst_streq(name,item_name(token)))
571                                       Записывает в r значение en_exp_letters(name)
572                                     Иначе
572                                       Если (item_prev(token) && (cst_regex_match(numbertime,ffeature_string(token,"p.name")) || cst_regex_match(cst_rx_digits,ffeature_string(token,"p.name"))))
575                                         Записывает в r значение en_exp_letters(name)
576                                       Иначе
577                                         Записывает в r значение cons_val(string_val(name),NULL)
579                                   Иначе
579                                     Если ((cst_strlen(name) == 1) && (name[0] >= 'A') && (name[0] <= 'Z') && (cst_streq(" ",ffeature_string(token,"n.whitespace"))) && (ffeature_string(token,"n.name")[0] >= 'A') && (ffeature_string(token,"n.name")[0] <= 'Z'))
586                                       Вызывает item_set_string(token,"punc","")
587                                       Записывает в aaa значение cst_downcase(name)
588                                       Если (cst_streq(aaa,"a"))
589                                         Записывает в r значение cons_val(string_val("_a"),0)
590                                       Иначе
591                                         Записывает в r значение cons_val(string_val(aaa),0)
592                                       Вызывает cst_free(aaa)
594                                     Иначе
594                                       Если (cst_regex_match(cst_rx_double,name))
596                                         Записывает в r значение en_exp_real(name)
598                                       Иначе
598                                         Если (cst_regex_match(ordinal_number,name))
600                                           Записывает в aaa значение cst_strdup(name)
601                                           Записывает в aaa[cst_strlen(name)-2] значение '\0'
602                                           Записывает в r значение en_exp_ordinal(aaa)
603                                           Вызывает cst_free(aaa)
605                                         Иначе
605                                           Если ((cst_regex_match(illion,name)) && (cst_regex_match(usmoney,ffeature_string(token,"p.name"))))
608                                             Записывает в r значение cons_val(string_val(name), cons_val(string_val("dollars"),NULL))
611                                           Иначе
611                                             Если (cst_regex_match(usmoney,name))
615                                               Записывает в p значение strchr(name,'.')
617                                               Если (cst_regex_match(illion,ffeature_string(token,"n.name")))
619                                                 Записывает в r значение en_exp_real(&name[1])
621                                               Иначе
621                                                 Если (!p)
623                                                   Записывает в aaa значение cst_strdup(&name[1])
624                                                   Если (cst_streq("1",aaa))
625                                                     Записывает в r значение cons_val(string_val("dollar"),NULL)
626                                                   Иначе
627                                                     Записывает в r значение cons_val(string_val("dollars"),NULL)
628                                                   Записывает в r значение val_append(us_tokentowords_one(token,aaa),r)
629                                                   Вызывает cst_free(aaa)
631                                                 Иначе
631                                                   Если ((cst_strlen(p) == 1) || (cst_strlen(p) > 3))
633                                                     Записывает в r значение val_append(en_exp_real(&name[1]), cons_val(string_val("dollars"),NULL))
636                                                   Иначе
638                                                     Записывает в aaa значение cst_strdup(name)
639                                                     Записывает в aaa[cst_strlen(name)-cst_strlen(p)] значение '\0'
640                                                     Цикл — for (i=j=0; aaa[i] != '\0'; i++)
642                                                       Если (aaa[i] != ',')
644                                                         Записывает в aaa[j] значение aaa[i]
645                                                         Операция — j++
648                                                     Записывает в aaa[j] значение '\0'
649                                                     Если (cst_streq("00",p+1))
650                                                       Записывает в r значение 0
651                                                     Иначе
651                                                       Если (cst_streq("01",p+1))
652                                                         Записывает в r значение val_append(en_exp_number(p+1), cons_val(string_val("cent"),NULL))
654                                                       Иначе
655                                                         Записывает в r значение val_append(en_exp_number(p+1), cons_val(string_val("cents"),NULL))
658                                                     Если (cst_streq("1",aaa+1))
659                                                       Записывает в r значение cons_val(string_val("dollar"),r)
660                                                     Иначе
661                                                       Записывает в r значение cons_val(string_val("dollars"),r)
663                                                     Записывает в r значение val_append(en_exp_number(aaa+1),r)
664                                                     Вызывает cst_free(aaa)
667                                             Иначе
667                                               Если (name[cst_strlen(name)-1] == '%')
669                                                 Записывает в aaa значение cst_strdup(name)
670                                                 Записывает в aaa[cst_strlen(aaa)-1] значение '\0'
671                                                 Записывает в r значение val_append(us_tokentowords_one(token,aaa), cons_val(string_val("per"), cons_val(string_val("cent"),NULL)))
674                                                 Вызывает cst_free(aaa)
677                                               Иначе
677                                                 Если (cst_regex_match(numess,name))
679                                                   Записывает в aaa значение cst_strdup(name)
680                                                   Записывает в aaa[cst_strlen(name)-1] значение '\0'
681                                                   Записывает в r значение val_append(us_tokentowords_one(token,aaa), cons_val(string_val("'s"),0))
683                                                   Вызывает cst_free(aaa)
685                                                 Иначе
685                                                   Если (contains_unicode_single_quote(name))
689                                                     Записывает в aaa значение map_unicode_single_quote(name)
690                                                     Записывает в r значение us_tokentowords_one(token, aaa)
691                                                     Вызывает cst_free(aaa)
692                                                     Возвращает r
694                                                   Иначе
694                                                     Если ((p=(cst_strrchr(name,'\''))))
696                                                       Объявляет — static const char * const pc[] = { "'s", "'ll", "'ve", "'d", NULL };
698                                                       Записывает в bbb значение cst_downcase(p)
699                                                       Если (cst_member_string(bbb, pc))
701                                                         Записывает в aaa значение cst_strdup(name)
702                                                         Записывает в aaa[cst_strlen(name)-cst_strlen(p)] значение '\0'
703                                                         Записывает в r значение val_append(us_tokentowords_one(token,aaa), cons_val(string_val(bbb),0))
705                                                         Вызывает cst_free(aaa)
707                                                       Иначе
707                                                         Если (cst_streq(p,"'tve"))
709                                                           Записывает в aaa значение cst_strdup(name)
710                                                           Записывает в aaa[cst_strlen(name)-cst_strlen(p)+2] значение '\0'
711                                                           Записывает в r значение val_append(us_tokentowords_one(token,aaa), cons_val(string_val("'ve"),0))
713                                                           Вызывает cst_free(aaa)
715                                                         Иначе
717                                                           Записывает в aaa значение cst_strdup(name)
718                                                           Вызывает strcpy(&aaa[cst_strlen(name)-cst_strlen(p)],p+1)
719                                                           Записывает в r значение us_tokentowords_one(token,aaa)
720                                                           Вызывает cst_free(aaa)
722                                                       Вызывает cst_free(bbb)
724                                                     Иначе
724                                                       Если ((cst_regex_match(digitsslashdigits,name)) && (cst_streq(name,item_name(token))))
727                                                         Записывает в p значение strchr(name,'/')
728                                                         Записывает в aaa значение cst_strdup(name)
729                                                         Записывает в aaa[cst_strlen(name)-cst_strlen(p)] значение '\0'
730                                                         Записывает в bbb значение cst_strdup(p+1)
731                                                         Если ((cst_streq("1",aaa)) && (cst_streq("2",bbb)))
732                                                           Записывает в r значение cons_val(string_val("a"), cons_val(string_val("half"),0))
734                                                         Иначе
734                                                           Если (atoi(aaa) < (atoi(bbb)))
736                                                             Записывает в r значение val_append(en_exp_number(aaa), en_exp_ordinal(bbb))
738                                                             Если (atoi(aaa) > 1)
739                                                               Записывает в r значение val_append(r,cons_val(string_val("'s"),0))
741                                                           Иначе
742                                                             Записывает в r значение val_append(en_exp_number(aaa), cons_val(string_val("slash"), en_exp_number(bbb)))
746                                                         Если ((cst_regex_match(cst_rx_digits,ffeature_string(token,"p.name"))) && (item_prev(token)))
748                                                           Записывает в r значение cons_val(string_val("and"),r)
749                                                         Вызывает cst_free(aaa)
750                                                         Вызывает cst_free(bbb)
752                                                       Иначе
752                                                         Если ((p=(strchr(name,'-'))))
754                                                           Записывает в aaa значение cst_strdup(name)
755                                                           Записывает в aaa[cst_strlen(name)-cst_strlen(p)] значение '\0'
756                                                           Записывает в bbb значение cst_strdup(p+1)
757                                                           Если (cst_regex_match(cst_rx_digits,aaa) && cst_regex_match(cst_rx_digits,bbb))
760                                                             Записывает в ccc значение cst_strdup(name)
761                                                             Вызывает item_set_string(token,"name",bbb)
762                                                             Записывает в r значение us_tokentowords_one(token,bbb)
763                                                             Вызывает item_set_string(token,"name",aaa)
764                                                             Записывает в r значение val_append(us_tokentowords_one(token,aaa), cons_val(string_val("to"),r))
766                                                             Вызывает item_set_string(token,"name",ccc)
767                                                             Вызывает cst_free(ccc)
769                                                           Иначе
770                                                             Записывает в r значение val_append(us_tokentowords_one(token,aaa), us_tokentowords_one(token,bbb))
772                                                           Вызывает cst_free(aaa)
773                                                           Вызывает cst_free(bbb)
775                                                         Иначе
775                                                           Если (cst_regex_match(wandm,name))
777                                                             Цикл — for (j=cst_strlen(name)-1; j > 0; j--)
778                                                               Если (cst_strchr("0123456789",name[j]))
779                                                                 Выходит из ближайшего цикла или switch — break;
780                                                             Обновляет j операцией += с 1
781                                                             Цикл — for (i=0; wandm_abbrevs[i][0]; i++)
782                                                               Если (cst_streq(name+j,wandm_abbrevs[i][0]))
783                                                                 Выходит из ближайшего цикла или switch — break;
784                                                             Записывает в aaa значение cst_strdup(name)
785                                                             Записывает в aaa[j] значение '\0'
787                                                             Цикл — for (k=0,l=0; aaa[l]; k++,l++)
789                                                               Если (aaa[l] == ',')
789                                                                 Операция — l++
790                                                               Записывает в aaa[k] значение aaa[l]
792                                                             Записывает в aaa[k] значение '\0'
793                                                             Если (!wandm_abbrevs[i][0])
794                                                               Записывает в r значение val_append(en_exp_number(aaa), us_tokentowords_one(token,name+j))
796                                                             Иначе
797                                                               Записывает в r значение val_append(en_exp_number(aaa), cons_val(string_val(wandm_abbrevs[i][1]),NULL))
800                                                             Вызывает cst_free(aaa)
802                                                           Иначе
802                                                             Если ((cst_strlen(name) > 1) && (!cst_regex_match(cst_rx_alpha,name)))
804                                                               Цикл — for (i=0; name[i] != '\0'; i++)
805                                                                 Если (text_splitable(name,i))
806                                                                   Выходит из ближайшего цикла или switch — break;
807                                                               Записывает в aaa значение cst_strdup(name)
808                                                               Записывает в aaa[i+1] значение '\0'
809                                                               Записывает в bbb значение cst_strdup(&name[i+1])
810                                                               Вызывает item_set_string(token,"nsw","nide")
811                                                               Записывает в r значение val_append(us_tokentowords_one(token,aaa), us_tokentowords_one(token,bbb))
813                                                               Вызывает cst_free(aaa)
814                                                               Вызывает cst_free(bbb)
816                                                             Иначе
816                                                               Если ((s = state_name(name,token)))
818                                                                 Записывает в r значение s
820                                                               Иначе
820                                                                 Если ((cst_strlen(name) > 1) && (cst_regex_match(cst_rx_alpha,name)) && /* AUP: Added 4th argument (voice feats) as NULL, needs to be revisited later. */ (!in_lex(lex,name,NULL,NULL)) && (!us_aswd(name)))
829                                                                   Записывает в r значение en_exp_letters(name)
833                                                                 Иначе
835                                                                   Записывает в aaa значение cst_downcase(name)
836                                                                   Записывает в r значение cons_val(string_val(aaa),0)
837                                                                   Вызывает cst_free(aaa)
839 Возвращает r
```

<a id="sym-331107"></a>

## text_splitable

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/usenglish/us_text.c, строка 842 · function

```
int text_splitable(const char * s,int i)
```

AST · строки 842–854

```
846 Если (strchr("abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ",s[i]) && strchr("abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ",s[i+1]))
848   Возвращает FALSE
849 Иначе
849   Если (strchr("0123456789",s[i]) && strchr("0123456789",s[i+1]))
851     Возвращает FALSE
852   Иначе
853     Возвращает TRUE
```

<a id="sym-331108"></a>

## state_name

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/usenglish/us_text.c, строка 959 · function

```
cst_val * state_name(const char * name,cst_item * t)
```

AST · строки 959–999

```
961 Объявляет — int s,j;
962 Объявляет — int do_it = 0;
963 Объявляет — cst_val *r = 0;
965 Цикл — for (s=0; states[s][0]; s++)
967   Если (cst_streq(states[s][0],name))
969     Если (cst_streq(states[s][1],"ambiguous"))
971       Объявляет — const char *pname = ffeature_string(t,"p.name");
972       Объявляет — const char *nname = ffeature_string(t,"n.name");
974       Если (((strchr("ABCDEFGHIJKLMNOPQRSTUVWXYZ",pname[0])) && (cst_strlen(pname) > 2) && (cst_regex_match(cst_rx_alpha,pname))) && ((strchr("abcdefghijklmnopqrstuvwxyz",nname[0])) || (item_next(t) == 0) || (cst_streq(".",item_feat_string(t,"punc"))) || (((cst_strlen(nname) == 5 || (cst_strlen(nname) == 10)) && cst_regex_match(cst_rx_digits,nname)))))
982         Записывает в do_it значение 1
983       Иначе
984         Записывает в do_it значение 0
986     Иначе
987       Записывает в do_it значение 1
989     Если (do_it)
991       Цикл — for (j=2; states[s][j]; j++)
992         Записывает в r значение cons_val(string_val(states[s][j]),r)
993       Возвращает val_reverse(r)
997 Возвращает r
```

<a id="sym-331109"></a>

## en_exp_number

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/usenglish/us_text.h, строка 47 · prototype

```
cst_val * en_exp_number(const char * numstring)
```

[Разбор связанной реализации](symbols-0332.md#sym-331072)

<a id="sym-331110"></a>

## en_exp_digits

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/usenglish/us_text.h, строка 48 · prototype

```
cst_val * en_exp_digits(const char * numstring)
```

[Разбор связанной реализации](symbols-0332.md#sym-331076)

<a id="sym-331111"></a>

## en_exp_id

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/usenglish/us_text.h, строка 49 · prototype

```
cst_val * en_exp_id(const char * numstring)
```

[Разбор связанной реализации](symbols-0332.md#sym-331074)

<a id="sym-331112"></a>

## en_exp_ordinal

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/usenglish/us_text.h, строка 50 · prototype

```
cst_val * en_exp_ordinal(const char * numstring)
```

[Разбор связанной реализации](symbols-0332.md#sym-331073)

<a id="sym-331113"></a>

## en_exp_letters

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/usenglish/us_text.h, строка 51 · prototype

```
cst_val * en_exp_letters(const char * lets)
```

[Разбор связанной реализации](symbols-0332.md#sym-331077)

<a id="sym-331114"></a>

## en_exp_real

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/usenglish/us_text.h, строка 52 · prototype

```
cst_val * en_exp_real(const char * numstring)
```

[Разбор связанной реализации](symbols-0332.md#sym-331075)

<a id="sym-331115"></a>

## en_exp_roman

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/usenglish/us_text.h, строка 53 · prototype

```
int en_exp_roman(const char * roman)
```

[Разбор связанной реализации](symbols-0332.md#sym-331078)

<a id="sym-331116"></a>

## us_textanalysis

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/usenglish/us_text.h, строка 57 · prototype

```
cst_utterance * us_textanalysis(cst_utterance * u)
```

[Разбор связанной реализации](symbols-0332.md#sym-331100)

<a id="sym-331117"></a>

## us_tokentowords

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/usenglish/us_text.h, строка 58 · prototype

```
cst_val * us_tokentowords(cst_item * token)
```

[Разбор связанной реализации](symbols-0332.md#sym-331102)

<a id="sym-331118"></a>

## us_aswd

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/usenglish/us_text.h, строка 60 · prototype

```
int us_aswd(const char * w)
```

[Разбор связанной реализации](symbols-0332.md#sym-331071)

<a id="sym-331119"></a>

## usenglish_init

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/usenglish/usenglish.c, строка 50 · function

```
void usenglish_init(cst_voice * v)
```

AST · строки 50–87

```
53 Вызывает feat_set(v->features,"utt_break",breakfunc_val(&default_utt_break))
56 Вызывает feat_set(v->features,"phoneset",phoneset_val(&us_phoneset))
57 Вызывает feat_set_string(v->features,"silence",us_phoneset.silence)
60 Вызывает feat_set_string(v->features,"text_whitespace",us_english_whitespace)
61 Вызывает feat_set_string(v->features,"text_postpunctuation",us_english_punctuation)
62 Вызывает feat_set_string(v->features,"text_prepunctuation", us_english_prepunctuation)
64 Вызывает feat_set_string(v->features,"text_singlecharsymbols", us_english_singlecharsymbols)
67 Вызывает feat_set(v->features,"tokentowords_func",itemfunc_val(&us_tokentowords))
70 Вызывает feat_set(v->features,"pos_tagger_cart",cart_val(&us_pos_cart))
73 Вызывает feat_set(v->features,"phrasing_cart",cart_val(&us_phrasing_cart))
76 Вызывает feat_set(v->features,"int_cart_accents",cart_val(&us_int_accent_cart))
77 Вызывает feat_set(v->features,"int_cart_tones",cart_val(&us_int_tone_cart))
80 Вызывает feat_set(v->features,"dur_cart",cart_val(&us_durz_cart))
81 Вызывает feat_set(v->features,"dur_stats",dur_stats_val((dur_stats *)us_dur_stats))
84 Вызывает feat_set(v->features,"f0_model_func",uttfunc_val(&us_f0_model))
86 Вызывает us_ff_register(v->ffunctions)
```

<a id="sym-331120"></a>

## usenglish_init

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/usenglish/usenglish.h, строка 54 · prototype

```
void usenglish_init(cst_voice * v)
```

[Разбор связанной реализации](symbols-0332.md#sym-331119)

Комментарий исходника

```
Voices call this to use usenglish.
```

<a id="sym-331121"></a>

## us_f0_model

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/usenglish/usenglish.h, строка 57 · prototype

```
cst_utterance * us_f0_model(cst_utterance * u)
```

Комментарий исходника

```
Default functions and values that you might need.
```

<a id="sym-331122"></a>

## compregex_usage

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/main/compile_regexes.c, строка 51 · function

```
void compregex_usage()
```

AST · строки 51–57

```
53 Вызывает printf("compregex: compile regexes into C structures\n")
54 Вызывает printf("usage: compregex name regex\n" "  Compiles regex into a C structure called name\n")
56 Вызывает exit(0)
```

<a id="sym-331123"></a>

## regex_to_C

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/main/compile_regexes.c, строка 59 · function

```
void regex_to_C(const char * name,const cst_regex * rgx)
```

AST · строки 59–84

```
61 Объявляет — int i;
63 Вызывает printf("static const unsigned char %s_rxprog[] = {\n   ",name)
64 Цикл — for (i=0; i<rgx->regsize; i++)
66   Вызывает printf("%d, ", (unsigned char)rgx->program[i])
67   Если (i%16 == 15)
68     Вызывает printf("\n   ")
70 Вызывает printf("\n};\n")
71 Вызывает printf("static const cst_regex %s_rx = {\n   ",name)
72 Вызывает printf("%d, ",rgx->regstart)
73 Вызывает printf("%d, ",rgx->reganch)
74 Если (rgx->regmust == NULL)
75   Вызывает printf("NULL, ")
76 Иначе
77   Вызывает printf("%s_rxprog + %ld, ", name, (long int)(rgx->regmust - rgx->program))
78 Вызывает printf("%d, ",rgx->regmlen)
79 Вызывает printf("%d,\n   ",rgx->regsize)
80 Вызывает printf("(char *)%s_rxprog\n",name)
81 Вызывает printf("};\n")
83 Вызывает printf("const cst_regex * const %s = &%s_rx;\n\n",name, name)
```

<a id="sym-331124"></a>

## main

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/main/compile_regexes.c, строка 86 · function

```
int main(int argc,char ** argv)
```

AST · строки 86–98

```
88 Объявляет — cst_regex *rgx;
90 Если (argc != 3)
91   Вызывает compregex_usage()
93 Записывает в rgx значение new_cst_regex(argv[2])
94 Вызывает regex_to_C(argv[1],rgx)
95 Вызывает delete_cst_regex(rgx)
97 Возвращает 0
```

<a id="sym-331125"></a>

## usenglish_init

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/main/flite_lang_list.c, строка 5 · prototype

```
void usenglish_init(cst_voice * v)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-0332.md#sym-331029) · [строка 64](symbols-0332.md#sym-331032) · [строка 63](symbols-0332.md#sym-331035) · [строка 63](symbols-0332.md#sym-331039)

<a id="sym-331126"></a>

## cmulex_init

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/main/flite_lang_list.c, строка 6 · prototype

```
cst_lexicon * cmulex_init(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-331127"></a>

## cmu_indic_lang_init

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/main/flite_lang_list.c, строка 8 · prototype

```
void cmu_indic_lang_init(cst_voice * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-331128"></a>

## cmu_indic_lex_init

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/main/flite_lang_list.c, строка 9 · prototype

```
cst_lexicon * cmu_indic_lex_init(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-331129"></a>

## cmu_grapheme_lang_init

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/main/flite_lang_list.c, строка 11 · prototype

```
void cmu_grapheme_lang_init(cst_voice * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-331130"></a>

## cmu_grapheme_lex_init

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/main/flite_lang_list.c, строка 12 · prototype

```
cst_lexicon * cmu_grapheme_lex_init(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-331131"></a>

## flite_set_lang_list

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/main/flite_lang_list.c, строка 15 · function

```
void flite_set_lang_list(void)
```

AST · строки 15–21

```
17 Вызывает flite_add_lang("eng",usenglish_init,cmulex_init)
18 Вызывает flite_add_lang("usenglish",usenglish_init,cmulex_init)
19 Вызывает flite_add_lang("cmu_indic_lang",cmu_indic_lang_init,cmu_indic_lex_init)
20 Вызывает flite_add_lang("cmu_grapheme_lang",cmu_grapheme_lang_init,cmu_grapheme_lex_init)
```

<a id="sym-331132"></a>

## flite_set_voice_list

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/main/flite_main.c, строка 49 · prototype

```
cst_val * flite_set_voice_list(const char * voxdir)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 246](symbols-0332.md#sym-331143) · [строка 60](symbols-0333.md#sym-332182)

<a id="sym-331133"></a>

## flite_set_lang_list

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/main/flite_main.c, строка 52 · prototype

```
void flite_set_lang_list(void)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 228](symbols-0332.md#sym-331143) · [строка 72](symbols-0332.md#sym-331163)

<a id="sym-331134"></a>

## flite_set_lang_list

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/main/flite_main.c, строка 54 · prototype

```
void * flite_set_lang_list(void)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 228](symbols-0332.md#sym-331143) · [строка 72](symbols-0332.md#sym-331163)

<a id="sym-331135"></a>

## cst_alloc_debug_summary

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/main/flite_main.c, строка 57 · prototype

```
void cst_alloc_debug_summary()
```

Реализация для этой записи пока не установлена.

<a id="sym-331136"></a>

## usenglish_init

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/main/flite_main.c, строка 60 · prototype

```
void usenglish_init(cst_voice * v)
```

Употребления имени в той же области · [строка 72](symbols-0332.md#sym-331029) · [строка 64](symbols-0332.md#sym-331032) · [строка 63](symbols-0332.md#sym-331035) · [строка 63](symbols-0332.md#sym-331039)

Комментарий исходника

```
Its not very appropriate that these are declared here
```

<a id="sym-331137"></a>

## cmu_lex_init

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/main/flite_main.c, строка 61 · prototype

```
cst_lexicon * cmu_lex_init(void)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 341](symbols-0332.md#sym-331061) · [строка 78](symbols-0333.md#sym-332162) · [строка 60](symbols-0333.md#sym-332165) · [строка 60](symbols-0333.md#sym-332211)

<a id="sym-331138"></a>

## flite_version

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/main/flite_main.c, строка 63 · function

```
void flite_version()
```

AST · строки 63–71

```
65 Вызывает printf("  Carnegie Mellon University, Copyright (c) 1999-2016, all rights reserved\n")
66 Вызывает printf("  version: %s-%s-%s %s (http://cmuflite.org)\n", FLITE_PROJECT_PREFIX, FLITE_PROJECT_VERSION, FLITE_PROJECT_STATE, FLITE_PROJECT_DATE)
```

<a id="sym-331139"></a>

## flite_usage

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/main/flite_main.c, строка 73 · function

```
void flite_usage()
```

AST · строки 73–110

```
75 Вызывает printf("flite: a small simple speech synthesizer\n")
76 Вызывает flite_version()
77 Вызывает printf("usage: flite TEXT/FILE [WAVEFILE]\n" "  Converts text in TEXTFILE to a waveform in WAVEFILE\n" "  If text contains a space the it is treated as a literal\n" "  textstring and spoken, and not as a file name\n" "  if WAVEFILE is unspecified or \"play\" the result is\n" "  played on the current systems audio device.  If WAVEFILE\n" "  is \"none\" the waveform is discarded (good for benchmarking)\n" "  Other options must appear before these options\n" "  --version   Output flite version number\n" "  --help      Output usage string\n" "  -o WAVEFILE Explicitly set output filename\n" "  -f TEXTFILE Explicitly set input filename\n" "  -t TEXT     Explicitly set input textstring\n" "  -p PHONES   Explicitly set input textstring and synthesize as phones\n" "  --set F=V   Set feature (guesses type)\n" "  -s F=V      Set feature (guesses type)\n" "  --seti F=V  Set int feature\n" "  --setf F=V  Set float feature\n" "  --sets F=V  Set string feature\n" "  -ssml       Read input text/file in ssml mode\n" "  -b          Benchmark mode\n" "  -l          Loop endlessly\n" "  -voice NAME Use voice NAME (NAME can be pathname/url to flitevox file)\n" "  -voicedir NAME Directory containing (clunit) voice data\n" "  -lv         List voices available\n" "  -add_lex FILENAME add lex addenda from FILENAME\n" "  -pw         Print words\n" "  -ps         Print segments\n" "  -psdur      Print segments and their durations (end-time)\n" "  -pr RelName Print relation RelName\n" "  -voicedump FILENAME Dump selected (cg) voice to FILENAME\n" "  -v          Verbose mode\n")
109 Вызывает exit(0)
```

<a id="sym-331140"></a>

## flite_voice_list_print

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/main/flite_main.c, строка 112 · function

```
void flite_voice_list_print(void)
```

AST · строки 112–126

```
114 Объявляет — cst_voice *voice;
115 Объявляет — const cst_val *v;
117 Вызывает printf("Voices available: ")
118 Цикл — for (v=flite_voice_list; v; v=val_cdr(v))
120   Записывает в voice значение val_voice(val_car(v))
121   Вызывает printf("%s ",voice->name)
123 Вызывает printf("\n")
125 Завершает вызов без значения
```

<a id="sym-331141"></a>

## print_info

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/main/flite_main.c, строка 128 · function

```
cst_utterance * print_info(cst_utterance * u)
```

AST · строки 128–165

```
130 Объявляет — cst_item *item;
131 Объявляет — const char *relname;
132 Объявляет — int printEndTime = 0;
133 Объявляет — int printStress = 0;
135 Записывает в relname значение utt_feat_string(u,"print_info_relation")
136 Если (cst_streq(relname, "SegmentEndTime"))
138   Записывает в relname значение "Segment"
139   Записывает в printEndTime значение 1
141 Если (cst_streq(relname, "SegmentStress"))
143   Записывает в relname значение "Segment"
144   Записывает в printStress значение 1
147 Цикл — for (item=relation_head(utt_relation(u,relname)); item; item=item_next(item))
151   Если (!printEndTime)
152     Вызывает printf("%s",item_feat_string(item,"name"))
153   Иначе
154     Вызывает printf("%s:%1.3f",item_feat_string(item,"name"), item_feat_float(item,"end"))
155   Если (printStress == 1)
157     Если (cst_streq("+",ffeature_string(item,"ph_vc")))
158       Вызывает printf("%s",ffeature_string(item,"R:SylStructure.parent.stress"))
160   Вызывает printf(" ")
162 Вызывает printf("\n")
164 Возвращает u
```

<a id="sym-331142"></a>

## ef_set

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/main/flite_main.c, строка 167 · function

```
void ef_set(cst_features * f,const char * fv,const char * type)
```

AST · строки 167–196

```
170 Объявляет — const char *val;
171 Объявляет — char *feat;
172 Объявляет — const char *fname;
174 Если ((val = strchr(fv,'=')) == 0)
176   Вызывает fprintf(stderr, "flite: can't find '=' in featval \"%s\", ignoring it\n", fv)
180 Иначе
182   Записывает в feat значение cst_strdup(fv)
183   Записывает в feat[cst_strlen(fv)-cst_strlen(val)] значение '\0'
184   Записывает в fname значение feat_own_string(f,feat)
185   Записывает в val значение val+1
186   Если ((type && cst_streq("int",type)) || ((type == 0) && (cst_regex_match(cst_rx_int,val))))
188     Вызывает feat_set_int(f,fname,atoi(val))
189   Иначе
189     Если ((type && cst_streq("float",type)) || ((type == 0) && (cst_regex_match(cst_rx_double,val))))
191       Вызывает feat_set_float(f,fname,atof(val))
192     Иначе
193       Вызывает feat_set_string(f,fname,val)
194   Вызывает cst_free(feat)
```

<a id="sym-331143"></a>

## main

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/main/flite_main.c, строка 198 · function

```
int main(int argc,char ** argv)
```

AST · строки 198–439

```
200 Объявляет — struct timeval tv;
201 Объявляет — cst_voice *v;
202 Объявляет — const char *filename;
203 Объявляет — const char *outtype;
204 Объявляет — cst_voice *desired_voice = 0;
205 Объявляет — const char *voicedir = NULL;
206 Объявляет — int i;
207 Объявляет — float durs;
208 Объявляет — double time_start, time_end;
209 Объявляет — int flite_verbose, flite_loop, flite_bench;
210 Объявляет — int explicit_filename, explicit_text, explicit_phones, ssml_mode;
211 Операция — #define ITER_MAX 3
212 Объявляет — int bench_iter = 0;
213 Объявляет — cst_features *extra_feats;
214 Объявляет — const char *lex_addenda_file = NULL;
215 Объявляет — const char *voicedumpfile = NULL;
216 Объявляет — cst_audio_streaming_info *asi;
218 Записывает в filename значение 0
219 Записывает в outtype значение "play"
220 Записывает в flite_verbose значение FALSE
221 Записывает в flite_loop значение FALSE
222 Записывает в flite_bench значение FALSE
223 Записывает в explicit_text значение explicit_filename = explicit_phones = FALSE
224 Записывает в ssml_mode значение FALSE
225 Записывает в extra_feats значение new_features()
227 Вызывает flite_init()
228 Вызывает flite_set_lang_list()
230 Цикл — for (i=1; i<argc; i++)
232   Если (cst_streq(argv[i],"--version"))
234     Вызывает flite_version()
235     Возвращает 1
237   Иначе
237     Если (cst_streq(argv[i],"-h") || cst_streq(argv[i],"--help") || cst_streq(argv[i],"-?"))
240       Вызывает flite_usage()
241     Иначе
241       Если (cst_streq(argv[i],"-v"))
242         Записывает в flite_verbose значение TRUE
243       Иначе
243         Если (cst_streq(argv[i],"-lv"))
245           Если (flite_voice_list == NULL)
246             Вызывает flite_set_voice_list(voicedir)
247           Вызывает flite_voice_list_print()
248           Вызывает exit(0)
250         Иначе
250           Если (cst_streq(argv[i],"-l"))
251             Записывает в flite_loop значение TRUE
252           Иначе
252             Если (cst_streq(argv[i],"-b"))
254               Записывает в flite_bench значение TRUE
255               Выходит из ближайшего цикла или switch — break;
257             Иначе
257               Если ((cst_streq(argv[i],"-o")) && (i+1 < argc))
259                 Записывает в outtype значение argv[i+1]
260                 Операция — i++
262               Иначе
262                 Если ((cst_streq(argv[i],"-voice")) && (i+1 < argc))
264                   Если (flite_voice_list == NULL)
265                     Вызывает flite_set_voice_list(voicedir)
266                   Записывает в desired_voice значение flite_voice_select(argv[i+1])
267                   Операция — i++
269                 Иначе
269                   Если ((cst_streq(argv[i],"-voicedir")) && (i+1 < argc))
271                     Записывает в voicedir значение argv[i+1]
272                     Если (flite_voice_list == NULL)
273                       Вызывает flite_set_voice_list(voicedir)
274                     Операция — i++
276                   Иначе
276                     Если ((cst_streq(argv[i],"-add_lex")) && (i+1 < argc))
278                       Записывает в lex_addenda_file значение argv[i+1]
279                       Операция — i++
281                     Иначе
281                       Если (cst_streq(argv[i],"-f") && (i+1 < argc))
283                         Записывает в filename значение argv[i+1]
284                         Записывает в explicit_filename значение TRUE
285                         Операция — i++
287                       Иначе
287                         Если (cst_streq(argv[i],"-pw"))
289                           Вызывает feat_set_string(extra_feats,"print_info_relation","Word")
290                           Вызывает feat_set(extra_feats,"post_synth_hook_func", uttfunc_val(&print_info))
293                         Иначе
293                           Если (cst_streq(argv[i],"-ps"))
295                             Вызывает feat_set_string(extra_feats,"print_info_relation","Segment")
296                             Вызывает feat_set(extra_feats,"post_synth_hook_func", uttfunc_val(&print_info))
299                           Иначе
299                             Если (cst_streq(argv[i],"-psdur"))
303                               Вызывает feat_set_string(extra_feats,"print_info_relation","SegmentEndTime")
304                               Вызывает feat_set(extra_feats,"post_synth_hook_func", uttfunc_val(&print_info))
307                             Иначе
307                               Если (cst_streq(argv[i],"-psstress"))
309                                 Вызывает feat_set_string(extra_feats,"print_info_relation","SegmentStress")
310                                 Вызывает feat_set(extra_feats,"post_synth_hook_func", uttfunc_val(&print_info))
313                               Иначе
313                                 Если (cst_streq(argv[i],"-ssml"))
315                                   Записывает в ssml_mode значение TRUE
317                                 Иначе
317                                   Если (cst_streq(argv[i],"-pr") && (i+1 < argc))
319                                     Вызывает feat_set_string(extra_feats,"print_info_relation",argv[i+1])
320                                     Вызывает feat_set(extra_feats,"post_synth_hook_func", uttfunc_val(&print_info))
322                                     Операция — i++
324                                   Иначе
324                                     Если (cst_streq(argv[i],"-voicedump") && (i+1 < argc))
326                                       Записывает в voicedumpfile значение argv[i+1]
327                                       Операция — i++
329                                     Иначе
329                                       Если ((cst_streq(argv[i],"-set") || cst_streq(argv[i],"-s")) && (i+1 < argc))
332                                         Вызывает ef_set(extra_feats,argv[i+1],0)
333                                         Операция — i++
335                                       Иначе
335                                         Если (cst_streq(argv[i],"--seti") && (i+1 < argc))
337                                           Вызывает ef_set(extra_feats,argv[i+1],"int")
338                                           Операция — i++
340                                         Иначе
340                                           Если (cst_streq(argv[i],"--setf") && (i+1 < argc))
342                                             Вызывает ef_set(extra_feats,argv[i+1],"float")
343                                             Операция — i++
345                                           Иначе
345                                             Если (cst_streq(argv[i],"--sets") && (i+1 < argc))
347                                               Вызывает ef_set(extra_feats,argv[i+1],"string")
348                                               Операция — i++
350                                             Иначе
350                                               Если (cst_streq(argv[i],"-p") && (i+1 < argc))
352                                                 Записывает в filename значение argv[i+1]
353                                                 Записывает в explicit_phones значение TRUE
354                                                 Операция — i++
356                                               Иначе
356                                                 Если (cst_streq(argv[i],"-t") && (i+1 < argc))
358                                                   Записывает в filename значение argv[i+1]
359                                                   Записывает в explicit_text значение TRUE
360                                                   Операция — i++
362                                                 Иначе
362                                                   Если (filename)
363                                                     Записывает в outtype значение argv[i]
364                                                   Иначе
365                                                     Записывает в filename значение argv[i]
368 Если (filename == NULL)
368   Записывает в filename значение "-"
369 Если (flite_voice_list == NULL)
370   Вызывает flite_set_voice_list(voicedir)
371 Если (desired_voice == 0)
372   Записывает в desired_voice значение flite_voice_select(NULL)
374 Записывает в v значение desired_voice
375 Вызывает feat_copy_into(extra_feats,v->features)
376 Записывает в durs значение 0.0
378 Если (voicedumpfile != NULL)
380   Вызывает flite_voice_dump(v,voicedumpfile)
381   Вызывает exit(0)
384 Если (lex_addenda_file)
385   Вызывает flite_voice_add_lex_addenda(v,lex_addenda_file)
387 Если (cst_streq("stream",outtype))
389   Записывает в asi значение new_audio_streaming_info()
390   Записывает в asi->asc значение audio_stream_chunk
391   Вызывает feat_set(v->features,"streaming_info",audio_streaming_info_val(asi))
394 Если (flite_bench)
396   Записывает в outtype значение "none"
397   Записывает в filename значение "A whole joy was reaping, but they've gone south, you should fetch azure mike."
398   Записывает в explicit_text значение TRUE
401 Операция — loop: gettimeofday(&tv,NULL);
403 Записывает в time_start значение (double)(tv.tv_sec)+(((double)tv.tv_usec)/1000000.0)
405 Если (explicit_phones)
406   Записывает в durs значение flite_phones_to_speech(filename,v,outtype)
407 Иначе
407   Если ((strchr(filename,' ') && !explicit_filename) || explicit_text)
409     Если (ssml_mode)
410       Записывает в durs значение flite_ssml_text_to_speech(filename,v,outtype)
411     Иначе
412       Записывает в durs значение flite_text_to_speech(filename,v,outtype)
414   Иначе
416     Если (ssml_mode)
417       Записывает в durs значение flite_ssml_file_to_speech(filename,v,outtype)
418     Иначе
419       Записывает в durs значение flite_file_to_speech(filename,v,outtype)
422 Вызывает gettimeofday(&tv,NULL)
423 Записывает в time_end значение ((double)(tv.tv_sec))+((double)tv.tv_usec/1000000.0)
425 Если (flite_verbose || (flite_bench && bench_iter == ITER_MAX))
426   Вызывает printf("times faster than real-time: %f\n(%f seconds of speech synthesized in %f)\n", durs/(float)(time_end-time_start), durs, (float)(time_end-time_start))
431 Если (flite_loop || (flite_bench && bench_iter++ < ITER_MAX))
432   Переходит к метке — goto loop;
434 Вызывает delete_features(extra_feats)
435 Вызывает delete_val(flite_voice_list)
435 Записывает в flite_voice_list значение 0
438 Возвращает 0
```

<a id="sym-331144"></a>

## register_cmu_time_awb

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/main/flite_time_main.c, строка 55 · prototype

```
cst_voice * register_cmu_time_awb(const char * voxdir)
```

Реализация для этой записи пока не установлена.

<a id="sym-331145"></a>

## time_approx

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/main/flite_time_main.c, строка 56 · prototype

```
const char * time_approx(int hour,int minute)
```

[Разбор связанной реализации](symbols-0332.md#sym-331150)

<a id="sym-331146"></a>

## time_min

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/main/flite_time_main.c, строка 57 · prototype

```
const char * time_min(int hour,int minute)
```

[Разбор связанной реализации](symbols-0332.md#sym-331151)

<a id="sym-331147"></a>

## time_hour

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/main/flite_time_main.c, строка 58 · prototype

```
const char * time_hour(int hour,int minute)
```

[Разбор связанной реализации](symbols-0332.md#sym-331152)

<a id="sym-331148"></a>

## time_tod

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/main/flite_time_main.c, строка 59 · prototype

```
const char * time_tod(int hour,int minute)
```

[Разбор связанной реализации](symbols-0332.md#sym-331153)

<a id="sym-331149"></a>

## main

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/main/flite_time_main.c, строка 61 · function

```
int main(int argc,char ** argv)
```

AST · строки 61–106

```
63 Объявляет — cst_voice *v;
64 Объявляет — char thetime[1024];
65 Объявляет — char b[3];
66 Объявляет — int hour, min;
67 Объявляет — cst_regex *timex;
68 Объявляет — char *output = "play";
70 Если (argc != 2)
72   Вызывает fprintf(stderr,"usage: flite_time HH:MM\n")
73   Вызывает exit(-1)
75 Записывает в timex значение new_cst_regex("[012][0-9]:[0-5][0-9]")
76 Если (!cst_regex_match(timex,argv[1]))
78   Вызывает fprintf(stderr,"not a valid time\n")
79   Вызывает fprintf(stderr,"usage: flite_time HH:MM\n")
80   Вызывает exit(-1)
82 Вызывает delete_cst_regex(timex)
83 Записывает в b[2] значение '\0'
84 Записывает в b[0] значение argv[1][0]
85 Записывает в b[1] значение argv[1][1]
86 Записывает в hour значение atoi(b)
87 Записывает в b[0] значение argv[1][3]
88 Записывает в b[1] значение argv[1][4]
89 Записывает в min значение atoi(b)
91 Вызывает flite_init()
93 Записывает в v значение register_cmu_time_awb(NULL)
95 Вызывает sprintf(thetime, "The time is now, %s %s %s, %s.", time_approx(hour,min), time_min(hour,min), time_hour(hour,min), time_tod(hour,min))
102 Вызывает printf("%s\n",thetime)
103 Вызывает flite_text_to_speech(thetime,v,output)
105 Возвращает 0
```

<a id="sym-331150"></a>

## time_approx

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/main/flite_time_main.c, строка 108 · function

```
const char * time_approx(int hour,int minute)
```

AST · строки 108–123

```
111 Объявляет — int mm;
113 Записывает в mm значение minute % 5
115 Если ((mm == 0) || (mm == 4))
116   Возвращает "exactly"
117 Иначе
117   Если (mm == 1)
118     Возвращает "just after"
119   Иначе
119     Если (mm == 2)
120       Возвращает "a little after"
121     Иначе
122       Возвращает "almost"
```

<a id="sym-331151"></a>

## time_min

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/main/flite_time_main.c, строка 125 · function

```
const char * time_min(int hour,int minute)
```

AST · строки 125–162

```
127 Объявляет — int mm;
129 Записывает в mm значение minute / 5
130 Если ((minute % 5) > 2)
131   Обновляет mm операцией += с 1
132 Записывает в mm значение mm * 5
133 Если (mm > 55)
134   Записывает в mm значение 0
136 Если (mm == 0)
137   Возвращает ""
138 Иначе
138   Если (mm == 5)
139     Возвращает "five past"
140   Иначе
140     Если (mm == 10)
141       Возвращает "ten past"
142     Иначе
142       Если (mm == 15)
143         Возвращает "quarter past"
144       Иначе
144         Если (mm == 20)
145           Возвращает "twenty past"
146         Иначе
146           Если (mm == 25)
147             Возвращает "twenty-five past"
148           Иначе
148             Если (mm == 30)
149               Возвращает "half past"
150             Иначе
150               Если (mm == 35)
151                 Возвращает "twenty-five to"
152               Иначе
152                 Если (mm == 40)
153                   Возвращает "twenty to"
154                 Иначе
154                   Если (mm == 45)
155                     Возвращает "quarter to"
156                   Иначе
156                     Если (mm == 50)
157                       Возвращает "ten to"
158                     Иначе
158                       Если (mm == 55)
159                         Возвращает "five to"
160                       Иначе
161                         Возвращает "five to"
```

<a id="sym-331152"></a>

## time_hour

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/main/flite_time_main.c, строка 164 · function

```
const char * time_hour(int hour,int minute)
```

AST · строки 164–204

```
166 Объявляет — int hh;
168 Записывает в hh значение hour
169 Если (minute > 32)
170   Обновляет hh операцией += с 1
171 Если (hh == 24)
172   Записывает в hh значение 0
173 Если (hh > 12)
174   Обновляет hh операцией -= с 12
176 Если (hh == 0)
177   Возвращает "midnight"
178 Иначе
178   Если (hh == 1)
179     Возвращает "one"
180   Иначе
180     Если (hh == 2)
181       Возвращает "two"
182     Иначе
182       Если (hh == 3)
183         Возвращает "three"
184       Иначе
184         Если (hh == 4)
185           Возвращает "four"
186         Иначе
186           Если (hh == 5)
187             Возвращает "five"
188           Иначе
188             Если (hh == 6)
189               Возвращает "six"
190             Иначе
190               Если (hh == 7)
191                 Возвращает "seven"
192               Иначе
192                 Если (hh == 8)
193                   Возвращает "eight"
194                 Иначе
194                   Если (hh == 9)
195                     Возвращает "nine"
196                   Иначе
196                     Если (hh == 10)
197                       Возвращает "ten"
198                     Иначе
198                       Если (hh == 11)
199                         Возвращает "eleven"
200                       Иначе
200                         Если (hh == 12)
201                           Возвращает "twelve"
202                         Иначе
203                           Возвращает "twelve"
```

<a id="sym-331153"></a>

## time_tod

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/main/flite_time_main.c, строка 206 · function

```
const char * time_tod(int hour,int minute)
```

AST · строки 206–223

```
208 Объявляет — int hh = hour;
210 Если (minute > 58)
211   Операция — hh++
213 Если (hh == 24)
214   Возвращает ""
215 Иначе
215   Если (hh > 17)
216     Возвращает "in the evening"
217   Иначе
217     Если (hh > 11)
218       Возвращает "in the afternoon"
219     Иначе
219       Если ((hh == 0) && (minute < 33))
220         Возвращает ""
221       Иначе
222         Возвращает "in the morning"
```

<a id="sym-331154"></a>

## register_cmu_us_kal

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/main/flite_voice_list.c, строка 5 · prototype

```
cst_voice * register_cmu_us_kal(const char * voxdir)
```

Реализация для этой записи пока не установлена.

<a id="sym-331155"></a>

## register_cmu_time_awb

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/main/flite_voice_list.c, строка 6 · prototype

```
cst_voice * register_cmu_time_awb(const char * voxdir)
```

Реализация для этой записи пока не установлена.

<a id="sym-331156"></a>

## register_cmu_us_kal16

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/main/flite_voice_list.c, строка 7 · prototype

```
cst_voice * register_cmu_us_kal16(const char * voxdir)
```

Реализация для этой записи пока не установлена.

<a id="sym-331157"></a>

## register_cmu_us_awb

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/main/flite_voice_list.c, строка 8 · prototype

```
cst_voice * register_cmu_us_awb(const char * voxdir)
```

Реализация для этой записи пока не установлена.

<a id="sym-331158"></a>

## register_cmu_us_rms

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/main/flite_voice_list.c, строка 9 · prototype

```
cst_voice * register_cmu_us_rms(const char * voxdir)
```

Реализация для этой записи пока не установлена.

<a id="sym-331159"></a>

## register_cmu_us_slt

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/main/flite_voice_list.c, строка 10 · prototype

```
cst_voice * register_cmu_us_slt(const char * voxdir)
```

Реализация для этой записи пока не установлена.

<a id="sym-331160"></a>

## flite_set_voice_list

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/main/flite_voice_list.c, строка 12 · function

```
cst_val * flite_set_voice_list(const char * voxdir)
```

AST · строки 12–22

```
14 Записывает в flite_voice_list значение cons_val(voice_val(register_cmu_us_kal(voxdir)),flite_voice_list)
15 Записывает в flite_voice_list значение cons_val(voice_val(register_cmu_time_awb(voxdir)),flite_voice_list)
16 Записывает в flite_voice_list значение cons_val(voice_val(register_cmu_us_kal16(voxdir)),flite_voice_list)
17 Записывает в flite_voice_list значение cons_val(voice_val(register_cmu_us_awb(voxdir)),flite_voice_list)
18 Записывает в flite_voice_list значение cons_val(voice_val(register_cmu_us_rms(voxdir)),flite_voice_list)
19 Записывает в flite_voice_list значение cons_val(voice_val(register_cmu_us_slt(voxdir)),flite_voice_list)
20 Записывает в flite_voice_list значение val_reverse(flite_voice_list)
21 Возвращает flite_voice_list
```

<a id="sym-331161"></a>

## flite_set_lang_list

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/main/flitevox_info_main.c, строка 50 · prototype

```
void flite_set_lang_list(void)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 228](symbols-0332.md#sym-331143) · [строка 72](symbols-0332.md#sym-331163)

<a id="sym-331162"></a>

## flite_set_lang_list

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/main/flitevox_info_main.c, строка 52 · prototype

```
void * flite_set_lang_list(void)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 228](symbols-0332.md#sym-331143) · [строка 72](symbols-0332.md#sym-331163)

<a id="sym-331163"></a>

## main

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/main/flitevox_info_main.c, строка 55 · function

```
int main(int argc,char ** argv)
```

AST · строки 55–117

```
57 Объявляет — cst_features *args=new_features();
58 Объявляет — cst_voice *v;
59 Объявляет — const char *voice_name, *feat;
61 Операция — (void)cst_args(argv,argc, "usage: flitevox_info [OPTIONS]\n" "-voice <string> Pathname to flitevox file\n" "-set <string>  Set given feature name\n" "-get <string>  Get given feature name\n" "-val <string>  Value to set\n" "-info          Output general info on voice\n" "set/get features in a flitevox voice.", args)
71 Вызывает flite_init()
72 Вызывает flite_set_lang_list()
74 Если (!feat_present(args,"-voice"))
76   Вызывает fprintf(stderr,"no voice specified\n")
77   Вызывает exit(-1)
79 Записывает в voice_name значение feat_string(args,"-voice")
80 Записывает в v значение flite_voice_load(voice_name)
81 Если (v == NULL)
83   Вызывает fprintf(stderr,"can't load voice %s\n",voice_name)
84   Вызывает exit(-1)
87 Если (feat_present(args,"-info"))
89   Вызывает cst_feat_print(stdout,v->features)
90 Иначе
90   Если (feat_present(args,"-set"))
92     Записывает в feat значение get_param_string(args,"-set","feat")
93     Если (!feat_present(args,"-val"))
95       Вызывает fprintf(stderr,"no feat val given for %s\n",feat)
96       Вызывает exit(-1)
99     Вызывает feat_set_string(v->features,feat,feat_string(args,"-val"))
104     Вызывает flite_voice_dump(v,voice_name)
106   Иначе
106     Если (feat_present(args,"-get"))
108       Записывает в feat значение get_param_string(args,"-get","feat")
109       Вызывает printf("%s \"%s\"\n",feat,feat_string(v->features,feat))
112 Вызывает delete_voice(v)
113 Вызывает delete_features(args)
115 Возвращает 0
```

<a id="sym-331164"></a>

## no_wave_synth

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/main/t2p_main.c, строка 54 · function

```
cst_utterance * no_wave_synth(cst_utterance * u)
```

AST · строки 54–57

```
56 Возвращает u
```

<a id="sym-331165"></a>

## register_cmu_us_no_wave

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/main/t2p_main.c, строка 59 · function

```
cst_voice * register_cmu_us_no_wave(const char * voxdir)
```

AST · строки 59–89

```
61 Объявляет — cst_voice *v = new_voice();
62 Объявляет — cst_lexicon *lex;
64 Записывает в v->name значение "no_wave_voice"
67 Вызывает usenglish_init(v)
68 Вызывает feat_set_string(v->features,"name","cmu_us_no_wave")
71 Записывает в lex значение cmu_lex_init()
72 Вызывает feat_set(v->features,"lexicon",lexicon_val(lex))
75 Вызывает feat_set_float(v->features,"int_f0_target_mean",95.0)
76 Вызывает feat_set_float(v->features,"int_f0_target_stddev",11.0)
78 Вызывает feat_set_float(v->features,"duration_stretch",1.1)
81 Вызывает feat_set(v->features,"postlex_func",uttfunc_val(lex->postlex))
84 Вызывает feat_set(v->features,"wave_synth_func",uttfunc_val(&no_wave_synth))
86 Записывает в cmu_us_no_wave значение v
88 Возвращает cmu_us_no_wave
```

<a id="sym-331166"></a>

## main

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/main/t2p_main.c, строка 91 · function

```
int main(int argc,char ** argv)
```

AST · строки 91–139

```
93 Объявляет — cst_val *files;
94 Объявляет — cst_features *args=new_features();
95 Объявляет — cst_voice *v;
96 Объявляет — cst_utterance *u;
97 Объявляет — cst_item *s;
98 Объявляет — const char *text, *name;
100 Записывает в files значение cst_args(argv,argc, "usage: t2p \"word word word\"\n" "Convert text to US English phonemes.", args)
106 Если (files)
107   Записывает в text значение val_string(val_car(files))
108 Иначе
110   Вызывает fprintf(stderr,"no text specified\n")
111   Вызывает exit(-1)
114 Вызывает flite_init()
115 Записывает в v значение register_cmu_us_no_wave(NULL)
117 Записывает в u значение flite_synth_text(text,v)
119 Цикл — for (s=relation_head(utt_relation(u,"Segment")); s; s = item_next(s))
123   Записывает в name значение item_feat_string(s,"name")
124   Вызывает printf("%s",name)
126   Если ((cst_streq("+",ffeature_string(s,"ph_vc"))) && (cst_streq("1",ffeature_string(s,"R:SylStructure.parent.stress"))))
128     Вызывает printf("1")
129   Вызывает printf(" ")
132 Вызывает printf("\n")
134 Вызывает delete_utterance(u)
135 Вызывает delete_features(args)
136 Вызывает delete_val(files)
138 Возвращает 0
```

<a id="sym-331167"></a>

## no_wave_synth

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/main/word_times_main.c, строка 54 · function

```
cst_utterance * no_wave_synth(cst_utterance * u)
```

AST · строки 54–57

```
56 Возвращает u
```

<a id="sym-331168"></a>

## register_cmu_us_no_wave

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/main/word_times_main.c, строка 59 · function

```
cst_voice * register_cmu_us_no_wave(const char * voxdir)
```

AST · строки 59–89

```
61 Объявляет — cst_voice *v = new_voice();
62 Объявляет — cst_lexicon *lex;
64 Записывает в v->name значение "no_wave_voice"
67 Вызывает usenglish_init(v)
68 Вызывает feat_set_string(v->features,"name","cmu_us_no_wave")
71 Записывает в lex значение cmu_lex_init()
72 Вызывает feat_set(v->features,"lexicon",lexicon_val(lex))
75 Вызывает feat_set_float(v->features,"int_f0_target_mean",95.0)
76 Вызывает feat_set_float(v->features,"int_f0_target_stddev",11.0)
78 Вызывает feat_set_float(v->features,"duration_stretch",1.1)
81 Вызывает feat_set(v->features,"postlex_func",uttfunc_val(lex->postlex))
84 Вызывает feat_set(v->features,"wave_synth_func",uttfunc_val(&no_wave_synth))
86 Записывает в cmu_us_no_wave значение v
88 Возвращает cmu_us_no_wave
```

<a id="sym-331169"></a>

## main

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/main/word_times_main.c, строка 91 · function

```
int main(int argc,char ** argv)
```

AST · строки 91–134

```
93 Объявляет — cst_val *files;
94 Объявляет — cst_features *args=new_features();
95 Объявляет — cst_voice *v;
96 Объявляет — cst_utterance *u;
97 Объявляет — cst_item *s;
98 Объявляет — const char *text, *name;
100 Записывает в files значение cst_args(argv,argc, "usage: t2p \"word word word\"\n" "Convert text to US English phonemes.", args)
106 Если (files)
107   Записывает в text значение val_string(val_car(files))
108 Иначе
110   Вызывает fprintf(stderr,"no text specified\n")
111   Вызывает exit(-1)
114 Вызывает flite_init()
115 Записывает в v значение register_cmu_us_no_wave(NULL)
117 Записывает в u значение flite_synth_text(text,v)
119 Цикл — for (s=relation_head(utt_relation(u,"Token")); s; s = item_next(s))
123   Записывает в name значение item_feat_string(s,"name")
125   Вызывает printf("%s %f",name,ffeature_float(s,"R:Token.daughtern.R:SylStructure.daughtern.daughtern.end"))
126   Вызывает printf("\n")
129 Вызывает delete_utterance(u)
130 Вызывает delete_features(args)
131 Вызывает delete_val(files)
133 Возвращает 0
```

<a id="sym-331170"></a>

## OBJECT_ENTRY

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/sapi/FliteCMUGenericCG/FliteCMUGenericCG.cpp, строка 51 · function

```
ObjectMap OBJECT_ENTRY(CLSID_FliteCMUGenericCGObj,CFliteCMUGenericCGObj)
```

Границы Ctags · строки 51–83

```
60 Если (dwReason == DLL_PROCESS_ATTACH)
62   Вызывает _Module.Init(ObjectMap, hInstance, &LIBID_FliteCMUGenericCGLib)
63   Вызывает DisableThreadLibraryCalls(hInstance)
74   Вызывает flite_add_lang("eng", usenglish_init, cmulex_init)
76   Вызывает flite_add_lang("cmu_indic_lang", cmu_indic_lang_init, cmu_indic_lex_init)
77   Вызывает flite_add_lang("cmu_grapheme_lang", cmu_grapheme_lang_init, cmu_grapheme_lex_init)
80 Иначе
80   Если (dwReason == DLL_PROCESS_DETACH)
81     Вызывает _Module.Term()
82 Возвращает TRUE
```

<a id="sym-331171"></a>

## DllCanUnloadNow

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/sapi/FliteCMUGenericCG/FliteCMUGenericCG.cpp, строка 88 · function

```
STDAPI DllCanUnloadNow(void)
```

AST · строки 88–91

```
90 Возвращает (_Module.GetLockCount() == 0) ? S_OK : S_FALSE
```

<a id="sym-331172"></a>

## DllGetClassObject

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/sapi/FliteCMUGenericCG/FliteCMUGenericCG.cpp, строка 96 · function

```
STDAPI DllGetClassObject(REFCLSID rclsid,REFIID riid,LPVOID * ppv)
```

Возвращает результат _Module.GetClassObject с аргументами rclsid, riid, ppv. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–99

```
98 Возвращает _Module.GetClassObject(rclsid, riid, ppv)
```

<a id="sym-331173"></a>

## DllRegisterServer

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/sapi/FliteCMUGenericCG/FliteCMUGenericCG.cpp, строка 104 · function

```
STDAPI DllRegisterServer(void)
```

Возвращает результат _Module.RegisterServer с аргументами TRUE. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–108

```
107 Возвращает _Module.RegisterServer(TRUE)
```

<a id="sym-331174"></a>

## DllUnregisterServer

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/sapi/FliteCMUGenericCG/FliteCMUGenericCG.cpp, строка 113 · function

```
STDAPI DllUnregisterServer(void)
```

Возвращает результат _Module.UnregisterServer с аргументами TRUE. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–116

```
115 Возвращает _Module.UnregisterServer(TRUE)
```

<a id="sym-331175"></a>

## DllInstall

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/sapi/FliteCMUGenericCG/FliteCMUGenericCG.cpp, строка 119 · function

```
STDAPI DllInstall(BOOL bInstall,_In_opt_ LPCWSTR pszCmdLine)
```

AST · строки 119–146

```
121 Объявляет — HRESULT hr = E_FAIL;
122 Объявляет — static const wchar_t szUserSwitch[] = L"user";
124 Если (pszCmdLine != NULL)
126   Если (_wcsnicmp(pszCmdLine, szUserSwitch, _countof(szUserSwitch)) == 0)
128     Вызывает ATL::AtlSetPerUserRegistration(true)
132 Если (bInstall)
134   Записывает в hr значение DllRegisterServer()
135   Если (FAILED(hr))
137     Вызывает DllUnregisterServer()
140 Иначе
142   Записывает в hr значение DllUnregisterServer()
145 Возвращает hr
```

<a id="sym-331176"></a>

## REGISTER_VOX

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/sapi/FliteCMUGenericCG/FliteCMUGenericCGObj.cpp, строка 43 · function

```
cst_voice * REGISTER_VOX(const char * voxdir)
```

AST · строки 43–51

```
45 Объявляет — cst_voice *v;
46 Если (voxdir == NULL)
47   Возвращает NULL
48 Записывает в v значение flite_voice_load(voxdir)
49 Возвращает v
```

<a id="sym-331177"></a>

## UNREGISTER_VOX

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/sapi/FliteCMUGenericCG/FliteCMUGenericCGObj.cpp, строка 52 · function

```
void UNREGISTER_VOX(cst_voice * vox)
```

Передаёт управление delete_voice с аргументами vox. Сам вызов записан как отдельная инструкция.

AST · строки 52–55

```
54 Вызывает delete_voice(vox)
```

<a id="sym-331178"></a>

## REGISTER_VOX

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/sapi/FliteCMUGenericCG/FliteCMUGenericCGObj.h, строка 56 · prototype

```
cst_voice * REGISTER_VOX(const char * voxdir)
```

[Разбор связанной реализации](symbols-0332.md#sym-331176)

<a id="sym-331179"></a>

## UNREGISTER_VOX

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/sapi/FliteCMUGenericCG/FliteCMUGenericCGObj.h, строка 57 · prototype

```
void UNREGISTER_VOX(cst_voice * vox)
```

[Разбор связанной реализации](symbols-0332.md#sym-331177)

<a id="sym-331180"></a>

## usenglish_init

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/sapi/FliteCMUGenericCG/FliteCMUGenericCGObj.h, строка 59 · prototype

```
void usenglish_init(cst_voice * v)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-0332.md#sym-331029) · [строка 64](symbols-0332.md#sym-331032) · [строка 63](symbols-0332.md#sym-331035) · [строка 63](symbols-0332.md#sym-331039)

<a id="sym-331181"></a>

## cmulex_init

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/sapi/FliteCMUGenericCG/FliteCMUGenericCGObj.h, строка 60 · prototype

```
cst_lexicon * cmulex_init(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-331182"></a>

## cmu_indic_lang_init

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/sapi/FliteCMUGenericCG/FliteCMUGenericCGObj.h, строка 64 · prototype

```
void cmu_indic_lang_init(cst_voice * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-331183"></a>

## cmu_indic_lex_init

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/sapi/FliteCMUGenericCG/FliteCMUGenericCGObj.h, строка 65 · prototype

```
cst_lexicon * cmu_indic_lex_init(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-331184"></a>

## cmu_grapheme_lang_init

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/sapi/FliteCMUGenericCG/FliteCMUGenericCGObj.h, строка 67 · prototype

```
void cmu_grapheme_lang_init(cst_voice * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-331185"></a>

## cmu_grapheme_lex_init

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/sapi/FliteCMUGenericCG/FliteCMUGenericCGObj.h, строка 68 · prototype

```
cst_lexicon * cmu_grapheme_lex_init(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-331186"></a>

## CFliteCMUGenericCGObj::CFliteCMUGenericCGObj

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/sapi/FliteCMUGenericCG/FliteCMUGenericCGObj.h, строка 86 · function

```
CFliteCMUGenericCGObj::CFliteCMUGenericCGObj()
```

AST · строки 86–93

```
87 Записывает в regfunc значение REGISTER_VOX
88 Записывает в unregfunc значение UNREGISTER_VOX
89 Записывает в phonemefunc значение flite_sapi_usenglish_phoneme
90 Записывает в visemefunc значение flite_sapi_usenglish_viseme
91 Записывает в featurefunc значение flite_sapi_usenglish_feature
92 Записывает в pronouncefunc значение flite_sapi_usenglish_pronounce
```

<a id="sym-331187"></a>

## CFliteCMUGenericCGObj::~CFliteCMUGenericCGObj

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/sapi/FliteCMUGenericCG/FliteCMUGenericCGObj.h, строка 94 · function

```
CFliteCMUGenericCGObj::~CFliteCMUGenericCGObj()
```

AST · строки 94–94

```
94 Пустое тело функции.
```

<a id="sym-331188"></a>

## OBJECT_ENTRY

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/sapi/FliteCMUKalDiphone/FliteCMUKalDiphone.cpp, строка 54 · function

```
ObjectMap OBJECT_ENTRY(CLSID_FliteCMUKalDiphoneObj,CFliteCMUKalDiphoneObj)
```

Границы Ctags · строки 54–71

```
63 Если (dwReason == DLL_PROCESS_ATTACH)
65   Вызывает _Module.Init(ObjectMap, hInstance, &LIBID_FLITECMUKALDIPHONELib)
66   Вызывает DisableThreadLibraryCalls(hInstance)
68 Иначе
68   Если (dwReason == DLL_PROCESS_DETACH)
69     Вызывает _Module.Term()
70 Возвращает TRUE
```

<a id="sym-331189"></a>

## DllCanUnloadNow

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/sapi/FliteCMUKalDiphone/FliteCMUKalDiphone.cpp, строка 76 · function

```
STDAPI DllCanUnloadNow(void)
```

AST · строки 76–79

```
78 Возвращает (_Module.GetLockCount()==0) ? S_OK : S_FALSE
```

<a id="sym-331190"></a>

## DllGetClassObject

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/sapi/FliteCMUKalDiphone/FliteCMUKalDiphone.cpp, строка 84 · function

```
STDAPI DllGetClassObject(REFCLSID rclsid,REFIID riid,LPVOID * ppv)
```

Возвращает результат _Module.GetClassObject с аргументами rclsid, riid, ppv. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–87

```
86 Возвращает _Module.GetClassObject(rclsid, riid, ppv)
```

<a id="sym-331191"></a>

## DllRegisterServer

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/sapi/FliteCMUKalDiphone/FliteCMUKalDiphone.cpp, строка 92 · function

```
STDAPI DllRegisterServer(void)
```

Возвращает результат _Module.RegisterServer с аргументами TRUE. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–96

```
95 Возвращает _Module.RegisterServer(TRUE)
```

<a id="sym-331192"></a>

## DllUnregisterServer

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/sapi/FliteCMUKalDiphone/FliteCMUKalDiphone.cpp, строка 101 · function

```
STDAPI DllUnregisterServer(void)
```

Возвращает результат _Module.UnregisterServer с аргументами TRUE. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–104

```
103 Возвращает _Module.UnregisterServer(TRUE)
```

<a id="sym-331193"></a>

## REGISTER_VOX

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/sapi/FliteCMUKalDiphone/FliteCMUKalDiphoneObj.h, строка 48 · prototype

```
cst_voice * REGISTER_VOX(const char * voxdir)
```

Реализация для этой записи пока не установлена.

<a id="sym-331194"></a>

## UNREGISTER_VOX

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/sapi/FliteCMUKalDiphone/FliteCMUKalDiphoneObj.h, строка 49 · prototype

```
void UNREGISTER_VOX(cst_voice * vox)
```

Реализация для этой записи пока не установлена.

<a id="sym-331195"></a>

## CFliteCMUKalDiphoneObj::CFliteCMUKalDiphoneObj

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/sapi/FliteCMUKalDiphone/FliteCMUKalDiphoneObj.h, строка 65 · function

```
CFliteCMUKalDiphoneObj::CFliteCMUKalDiphoneObj()
```

AST · строки 65–72

```
66 Записывает в regfunc значение REGISTER_VOX
67 Записывает в unregfunc значение UNREGISTER_VOX
68 Записывает в phonemefunc значение flite_sapi_usenglish_phoneme
69 Записывает в visemefunc значение flite_sapi_usenglish_viseme
70 Записывает в featurefunc значение flite_sapi_usenglish_feature
71 Записывает в pronouncefunc значение flite_sapi_usenglish_pronounce
```

<a id="sym-331196"></a>

## CFliteCMUKalDiphoneObj::~CFliteCMUKalDiphoneObj

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/sapi/FliteCMUKalDiphone/FliteCMUKalDiphoneObj.h, строка 73 · function

```
CFliteCMUKalDiphoneObj::~CFliteCMUKalDiphoneObj()
```

AST · строки 73–73

```
73 Пустое тело функции.
```

<a id="sym-331197"></a>

## wmain

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/sapi/FliteCMUKalDiphone/register_vox/register-vox.cpp, строка 42 · function

```
int wmain(int argc,WCHAR * argv[])
```

AST · строки 42–104

```
44 Операция — USES_CONVERSION
45 Объявляет — HRESULT hr;
47 Вызывает ::CoInitialize(NULL)
49 Объявляет — ISpObjectToken *cpToken;
50 Объявляет — ISpDataKey *cpDataKeyAttribs;
52 Записывает в hr значение SpCreateNewTokenEx( SPCAT_VOICES, /* CHANGEME: Change the following five arguments for your voice. */ L"CMUKal", /* A unique name for your voice. */ &CLSID_FliteCMUKalDiphoneObj, /* The CLSID for your voice object. */ L"CMU Kal Diphone Voice", /* Language-independent full name. */ 0x409, /* Language ID (US English is 0x409) */ L"CMU Kal Diphone Voice", /* Language-dependent full name. */ &cpToken, &cpDataKeyAttribs)
67 Если (SUCCEEDED(hr))
70   Записывает в hr значение cpDataKeyAttribs->SetStringValue(L"Gender", L"Male")
74   Если (SUCCEEDED(hr))
75     Записывает в hr значение cpDataKeyAttribs->SetStringValue(L"Name", L"CMU Kal Diphone")
79   Если (SUCCEEDED(hr))
80     Записывает в hr значение cpDataKeyAttribs->SetStringValue(L"Language", /* US English; English */ L"409;9")
86   Если (SUCCEEDED(hr))
87     Записывает в hr значение cpDataKeyAttribs->SetStringValue(L"Age", L"Adult")
91   Если (SUCCEEDED(hr))
92     Записывает в hr значение cpDataKeyAttribs->SetStringValue(L"Vendor", L"CMU")
95 Вызывает ::CoUninitialize()
97 Если (FAILED(hr))
98   Вызывает fprintf(stderr, "SpCreateNewTokenEx failed, code %x\n", FAILED(hr))
100   Возвращает FAILED(hr)
103 Возвращает 0
```

<a id="sym-331198"></a>

## sapi_tokentowords

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/sapi/FliteTTSEngineObj/FliteTTSEngineObj.cpp, строка 49 · prototype

```
cst_val * sapi_tokentowords(cst_item * i)
```

[Разбор связанной реализации](symbols-0332.md#sym-331209)

<a id="sym-331199"></a>

## CFliteTTSEngineObj::SetObjectToken

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/sapi/FliteTTSEngineObj/FliteTTSEngineObj.cpp, строка 52 · function

```
STDMETHODIMP CFliteTTSEngineObj::SetObjectToken(ISpObjectToken * pToken)
```

AST · строки 52–79

```
54 Операция — USES_CONVERSION
55 Объявляет — CSpDynamicString voxdir;
56 Объявляет — char *avoxdir;
57 Объявляет — HRESULT hr;
58 Объявляет — const cst_val *ttwv;
60 Если (!SUCCEEDED(hr = SpGenericSetObjectToken(pToken, vox_token)))
61   Возвращает hr
62 Если (!SUCCEEDED(vox_token->GetStringValue(L"voxdir", &voxdir)))
63   Записывает в avoxdir значение NULL
64 Иначе
65   Записывает в avoxdir значение W2A(voxdir)
67 Если (curr_vox)
68   Вызывает (*unregfunc)(curr_vox)
69 Если ((curr_vox = (*regfunc)(avoxdir)) == NULL)
70   Возвращает E_INVALIDARG
72 Если ((ttwv = feat_val(curr_vox->features, "tokentowords_func")))
73   Вызывает feat_set(curr_vox->features, "old_tokentowords_func", ttwv)
74   Вызывает feat_set(curr_vox->features, "tokentowords_func", itemfunc_val(sapi_tokentowords))
78 Возвращает hr
```

<a id="sym-331200"></a>

## CFliteTTSEngineObj::GetOutputFormat

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/sapi/FliteTTSEngineObj/FliteTTSEngineObj.cpp, строка 82 · function

```
STDMETHODIMP CFliteTTSEngineObj::GetOutputFormat(const GUID * pTargetFormatId,const WAVEFORMATEX * pTargetWaveFormatEx,GUID * pDesiredFormatId,WAVEFORMATEX ** ppCoMemDesiredWaveFormatEx)
```

AST · строки 82–111

```
87 Объявляет — WAVEFORMATEX *wfx;
89 Если (curr_vox == NULL)
90   Возвращает SpConvertStreamFormatEnum(SPSF_16kHz16BitMono, pDesiredFormatId, ppCoMemDesiredWaveFormatEx)
97 Если ((wfx = (WAVEFORMATEX *)CoTaskMemAlloc(sizeof(*wfx))) == NULL)
98   Возвращает E_OUTOFMEMORY
99 Вызывает memset(wfx, 0, sizeof(*wfx))
100 Записывает в wfx->nChannels значение 1
101 Записывает в wfx->nSamplesPerSec значение get_param_int(curr_vox->features, "sample_rate", 16000)
102 Записывает в wfx->wFormatTag значение WAVE_FORMAT_PCM
103 Записывает в wfx->wBitsPerSample значение 16
104 Записывает в wfx->nBlockAlign значение wfx->nChannels*wfx->wBitsPerSample/8
105 Записывает в wfx->nAvgBytesPerSec значение wfx->nSamplesPerSec*wfx->nBlockAlign
107 Записывает в *pDesiredFormatId значение SPDFID_WaveFormatEx
108 Записывает в *ppCoMemDesiredWaveFormatEx значение wfx
110 Возвращает S_OK
```

<a id="sym-331201"></a>

## CFliteTTSEngineObj::phoneme_len

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/sapi/FliteTTSEngineObj/FliteTTSEngineObj.cpp, строка 114 · function

```
int CFliteTTSEngineObj::phoneme_len(cst_item * s)
```

AST · строки 114–118

```
116 Возвращает (short) ((item_feat_float(s, "end") - ffeature_float(s, "p.end")) * 1000)
```

<a id="sym-331202"></a>

## CFliteTTSEngineObj::viseme_len

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/sapi/FliteTTSEngineObj/FliteTTSEngineObj.cpp, строка 121 · function

```
int CFliteTTSEngineObj::viseme_len(cst_item * s)
```

AST · строки 121–138

```
123 Объявляет — int len, vis, v;
125 Если (!visemefunc)
126   Возвращает 0
128 Записывает в vis значение (*visemefunc)(s)
129 Записывает в len значение phoneme_len(s)
130 Цикл — for (s = item_next(s); s; s = item_next(s))
131   Записывает в v значение (*visemefunc)(s)
132   Если (v != vis)
133     Выходит из ближайшего цикла или switch — break;
134   Обновляет len операцией += с phoneme_len(s)
137 Возвращает len
```

<a id="sym-331203"></a>

## CFliteTTSEngineObj::next_viseme

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/sapi/FliteTTSEngineObj/FliteTTSEngineObj.cpp, строка 141 · function

```
int CFliteTTSEngineObj::next_viseme(cst_item * s)
```

AST · строки 141–156

```
143 Объявляет — int vis, v = 0;
145 Если (!visemefunc)
146   Возвращает 0
148 Записывает в vis значение (*visemefunc)(s)
149 Цикл — for (s = item_next(s); s; s = item_next(s))
150   Записывает в v значение (*visemefunc)(s)
151   Если (v != vis)
152     Выходит из ближайшего цикла или switch — break;
155 Возвращает v
```

<a id="sym-331204"></a>

## CFliteTTSEngineObj::send_item_events

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/sapi/FliteTTSEngineObj/FliteTTSEngineObj.cpp, строка 159 · function

```
void CFliteTTSEngineObj::send_item_events()
```

AST · строки 159–257

```
161 Операция — USES_CONVERSION
162 Объявляет — cst_item *i;
163 Объявляет — int sps;
165 Записывает в sps значение get_param_int(curr_vox->features, "sample_rate", 16000)
166 Цикл — for (i = relation_head(utt_relation(curr_utt, "Segment")); i; i = item_next(i))
169   Объявляет — int offset;
170   Объявляет — SPEVENT evt;
171   Объявляет — cst_item *token;
172   Объявляет — const cst_val *bmark;
174   Записывает в offset значение (int) (ffeature_float(i, "p.end") * sps * sizeof(short))
175   Записывает в token значение path_to_item(i, "R:SylStructure.parent.parent.R:Token.parent")
178   Если (token && item_parent(item_as(i, "SylStructure")) && item_prev(item_as(i, "SylStructure")) == NULL && item_prev(item_parent(item_as(i, "SylStructure"))) == NULL && (token != path_to_item(i, "R:SylStructure.parent.parent.p." "R:Token.parent")))
186     Объявляет — cst_item *prev;
188     Если ((prev = item_prev(token)) && (bmark = item_feat(prev, "bookmark")))
191       Объявляет — SPEVENT fooevt;
192       Записывает в fooevt.eEventId значение SPEI_TTS_BOOKMARK
193       Записывает в fooevt.elParamType значение SPET_LPARAM_IS_STRING
194       Записывает в fooevt.ullAudioStreamOffset значение bcount + offset
195       Записывает в fooevt.wParam значение atol(val_string(bmark))
196       Записывает в fooevt.lParam значение (LPARAM) A2W(val_string(bmark))
197       Вызывает site->AddEvents(&fooevt, 1)
199     Вызывает SpClearEvent(&evt)
200     Записывает в evt.eEventId значение SPEI_WORD_BOUNDARY
201     Записывает в evt.elParamType значение SPET_LPARAM_IS_UNDEFINED
202     Записывает в evt.ullAudioStreamOffset значение bcount + offset
203     Записывает в evt.wParam значение item_feat_int(token, "token_length")
204     Записывает в evt.lParam значение item_feat_int(token, "token_pos")
205     Вызывает site->AddEvents(&evt, 1)
209   Если (visemefunc && ((*visemefunc)(i) != (*visemefunc)(item_prev(i))))
212     Вызывает SpClearEvent(&evt)
213     Записывает в evt.eEventId значение SPEI_VISEME
214     Записывает в evt.elParamType значение SPET_LPARAM_IS_UNDEFINED
215     Записывает в evt.ullAudioStreamOffset значение bcount + offset
216     Записывает в evt.wParam значение MAKEWPARAM(next_viseme(i), viseme_len(i))
217     Записывает в evt.lParam значение MAKELPARAM((*visemefunc)(i), (*featurefunc)(i))
218     Вызывает site->AddEvents(&evt, 1)
231   Если (item_next(i) == NULL && (bmark = item_feat(relation_tail(utt_relation(curr_utt, "Token")), "bookmark")))
235     Объявляет — SPEVENT fooevt;
236     Записывает в fooevt.eEventId значение SPEI_TTS_BOOKMARK
237     Записывает в fooevt.elParamType значение SPET_LPARAM_IS_STRING
238     Записывает в fooevt.ullAudioStreamOffset значение bcount + offset
239     Записывает в fooevt.wParam значение atol(val_string(bmark))
240     Записывает в fooevt.lParam значение (LPARAM) A2W(val_string(bmark))
241     Вызывает site->AddEvents(&fooevt, 1)
245   Если (phonemefunc)
246     Вызывает SpClearEvent(&evt)
247     Записывает в evt.eEventId значение SPEI_PHONEME
248     Записывает в evt.elParamType значение SPET_LPARAM_IS_UNDEFINED
249     Записывает в evt.ullAudioStreamOffset значение bcount + offset
250     Записывает в evt.wParam значение MAKEWPARAM((*phonemefunc)(item_next(i)), phoneme_len(i))
252     Записывает в evt.lParam значение MAKELPARAM((*phonemefunc)(i), (*featurefunc)(i))
254     Вызывает site->AddEvents(&evt, 1)
```

<a id="sym-331205"></a>

## CFliteTTSEngineObj::send_sentence_event

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/sapi/FliteTTSEngineObj/FliteTTSEngineObj.cpp, строка 260 · function

```
void CFliteTTSEngineObj::send_sentence_event(int fpos)
```

AST · строки 260–273

```
262 Объявляет — SPEVENT evt;
264 Вызывает SpClearEvent(&evt)
265 Записывает в evt.eEventId значение SPEI_SENTENCE_BOUNDARY
266 Записывает в evt.elParamType значение SPET_LPARAM_IS_UNDEFINED
267 Записывает в evt.ullAudioStreamOffset значение bcount
268 Записывает в evt.lParam значение sentence_start
269 Записывает в evt.wParam значение fpos - sentence_start
270 Вызывает site->AddEvents(&evt, 1)
272 Записывает в sentence_start значение fpos
```

<a id="sym-331206"></a>

## CFliteTTSEngineObj::synth_one_utt

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/sapi/FliteTTSEngineObj/FliteTTSEngineObj.cpp, строка 276 · function

```
void CFliteTTSEngineObj::synth_one_utt()
```

AST · строки 276–303

```
278 Объявляет — cst_wave *wav;
279 Объявляет — ULONG b;
281 Если (!(curr_utt && tok_rel && relation_head(tok_rel)))
282   Завершает вызов без значения
286 Вызывает feat_link_into(curr_vox->features, curr_utt->features)
287 Вызывает feat_link_into(curr_vox->ffunctions, curr_utt->ffunctions)
289 Если (curr_vox->utt_init)
290   Вызывает curr_vox->utt_init(curr_utt, curr_vox)
291 Вызывает utt_synth_tokens(curr_utt)
292 Записывает в wav значение utt_wave(curr_utt)
293 Вызывает send_item_events()
294 Если (volume != 100)
295   Вызывает cst_wave_rescale(wav, volume * 65536 / 100)
296 Вызывает site->Write(wav->samples, wav->num_samples * sizeof(*wav->samples), &b)
299 Обновляет bcount операцией += с wav->num_samples * sizeof(*wav->samples)
300 Вызывает delete_utterance(curr_utt)
301 Записывает в curr_utt значение NULL
302 Записывает в tok_rel значение NULL
```

<a id="sym-331207"></a>

## CFliteTTSEngineObj::start_new_utt

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/sapi/FliteTTSEngineObj/FliteTTSEngineObj.cpp, строка 306 · function

```
void CFliteTTSEngineObj::start_new_utt()
```

AST · строки 306–310

```
308 Записывает в curr_utt значение new_utterance()
309 Записывает в tok_rel значение utt_relation_create(curr_utt, "Token")
```

<a id="sym-331208"></a>

## utt_break

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/sapi/FliteTTSEngineObj/FliteTTSEngineObj.cpp, строка 314 · function

```
int utt_break(cst_tokenstream * ts,const char * token,cst_relation * tokens)
```

AST · строки 314–346

```
318 Объявляет — const char *postpunct;
319 Объявляет — const char *ltoken;
320 Объявляет — cst_item *tail = relation_tail(tokens);
322 Если (!item_feat_present(tail, "punc"))
323   Возвращает FALSE
325 Записывает в ltoken значение item_name(tail)
326 Записывает в postpunct значение item_feat_string(tail, "punc")
328 Если (strchr(ts->whitespace,'\n') != cst_strrchr(ts->whitespace,'\n'))
330   Возвращает TRUE
331 Иначе
331   Если (strchr(postpunct,':') || strchr(postpunct,'?') || strchr(postpunct,'!'))
334     Возвращает TRUE
335   Иначе
335     Если (strchr(postpunct,'.') && (strlen(ts->whitespace) > 1) && strchr("ABCDEFGHIJKLMNOPQRSTUVWXYZ",token[0]))
338       Возвращает TRUE
339     Иначе
339       Если (strchr(postpunct,'.') && /* next word starts with a capital */ strchr("ABCDEFGHIJKLMNOPQRSTUVWXYZ",token[0]) && !strchr("ABCDEFGHIJKLMNOPQRSTUVWXYZ",ltoken[strlen(ltoken)-1]))
343         Возвращает TRUE
344       Иначе
345         Возвращает FALSE
```

<a id="sym-331209"></a>

## sapi_tokentowords

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/sapi/FliteTTSEngineObj/FliteTTSEngineObj.cpp, строка 349 · function

```
cst_val * sapi_tokentowords(cst_item * i)
```

AST · строки 349–363

```
351 Объявляет — const cst_val *ttwv;
353 Если (item_feat_present(i, "phones"))
354   Возвращает default_tokentowords(i)
355 Если (item_feat_present(i, "bookmark"))
356   Возвращает NULL
358 Записывает в ttwv значение utt_feat_val(item_utt(i), "old_tokentowords_func")
359 Если (ttwv)
360   Возвращает (*val_itemfunc(ttwv))(i)
361 Иначе
362   Возвращает default_tokentowords(i)
```

<a id="sym-331210"></a>

## my_ts_open_string

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/sapi/FliteTTSEngineObj/FliteTTSEngineObj.cpp, строка 366 · function

```
cst_tokenstream * my_ts_open_string(cst_utterance * utt,const char * text)
```

AST · строки 366–379

```
368 Объявляет — cst_tokenstream *ts;
370 Записывает в ts значение ts_open_string(text, get_param_string(utt->features,"text_whitespace", cst_ts_default_whitespacesymbols), get_param_string(utt->features, "text_singlecharsymbols",cst_ts_default_singlecharsymbols), get_param_string(utt->features, "text_prepunctuation",cst_ts_default_prepunctuationsymbols), get_param_string(utt->features, "text_postpunctuation", cst_ts_default_postpunctuationsymbols) )
378 Возвращает ts
```

<a id="sym-331211"></a>

## append_new_token

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/sapi/FliteTTSEngineObj/FliteTTSEngineObj.cpp, строка 382 · function

```
cst_item * append_new_token(cst_tokenstream * ts,const char * token,cst_relation * rel)
```

AST · строки 382–394

```
384 Объявляет — cst_item *t;
386 Записывает в t значение relation_append(rel, NULL)
387 Вызывает item_set_string(t, "name", token)
388 Если (ts)
389   Вызывает item_set_string(t, "whitespace", ts->whitespace)
390   Вызывает item_set_string(t, "prepunctuation", ts->prepunctuation)
391   Вызывает item_set_string(t, "punc", ts->postpunctuation)
393 Возвращает t
```

<a id="sym-331212"></a>

## convert_sapi_rate

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/sapi/FliteTTSEngineObj/FliteTTSEngineObj.cpp, строка 449 · function

```
double convert_sapi_rate(int r)
```

AST · строки 449–456

```
451 Если (r < -10)
452   Записывает в r значение -10
453 Иначе
453   Если (r > 10)
454     Записывает в r значение 10
455 Возвращает sapi_ratetab[r]
```

<a id="sym-331213"></a>

## convert_sapi_pitch

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/sapi/FliteTTSEngineObj/FliteTTSEngineObj.cpp, строка 459 · function

```
double convert_sapi_pitch(int p)
```

AST · строки 459–472

```
461 Если (p == -24)
462   Возвращает 0.5
463 Иначе
463   Если (p == 24)
464     Возвращает 2.0
465   Иначе
466     Если (p < -10)
467       Записывает в p значение -10
468     Иначе
468       Если (p > 10)
469         Записывает в p значение 10
470     Возвращает sapi_pitchtab[p]
```

<a id="sym-331214"></a>

## set_local_prosody

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/sapi/FliteTTSEngineObj/FliteTTSEngineObj.cpp, строка 475 · function

```
void set_local_prosody(cst_item * t,const SPVSTATE * st)
```

AST · строки 475–490

```
477 Объявляет — int r, p;
479 Если (st->EmphAdj)
480   Вызывает item_set_int(t, "EMPH", st->EmphAdj)
481 Если ((r = st->RateAdj))
482   Вызывает item_set_float(t, "local_duration_stretch", convert_sapi_rate(r))
484 Если ((p = st->PitchAdj.MiddleAdj))
485   Вызывает item_set_float(t, "local_f0_shift", convert_sapi_pitch(p))
```

<a id="sym-331215"></a>

## CFliteTTSEngineObj::speak_frag

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/sapi/FliteTTSEngineObj/FliteTTSEngineObj.cpp, строка 493 · function

```
void CFliteTTSEngineObj::speak_frag()
```

AST с фрагментами · строки 493–544

```
495 Объявляет — cst_tokenstream *ts;
496 Объявляет — const char *token;
497 Объявляет — cst_item *t;
498 Объявляет — char *text;
499 Объявляет — size_t len;
507 Записывает в len значение WideCharToMultiByte(CP_UTF8, 0, curr_frag->pTextStart, curr_frag->ulTextLen, NULL, 0, NULL, NULL)
508 Записывает в text значение cst_alloc(char, len + 1)
510 Записывает в text[len] значение 0x00
514 Записывает в ts значение my_ts_open_string(curr_utt, text)
515 Вызывает cst_free(text)
517 Цикл с условием — while (!ts_eof(ts))
519   Записывает в token значение ts_get(ts)
520   Если (relation_head(tok_rel) && utt_break(ts, token, tok_rel))
521     Вызывает get_actions_and_do_them()
522     Если (aborted)
523       Переходит к метке — goto pod_bay_doors;
524     Если (sentence_skip == 0)
525       Вызывает send_sentence_event(ts->token_pos + curr_frag->ulTextSrcOffset)
527       Вызывает synth_one_utt()
528       Вызывает start_new_utt()
529     Иначе
530       Операция — --sentence_skip
531       Вызывает site->CompleteSkip(1)
532       Вызывает start_new_utt()
536   Записывает в t значение append_new_token(ts, token, tok_rel)
537   Вызывает item_set_int(t, "token_pos", ts->token_pos + curr_frag->ulTextSrcOffset)
539   Вызывает item_set_int(t, "token_length", strlen(token))
540   Вызывает set_local_prosody(t, &curr_frag->State)
542 Операция — pod_bay_doors: /* Open the POD bay doors, KAL... */ ts_close(ts);
```

<a id="sym-331216"></a>

## CFliteTTSEngineObj::spell_frag

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/sapi/FliteTTSEngineObj/FliteTTSEngineObj.cpp, строка 547 · function

```
void CFliteTTSEngineObj::spell_frag()
```

AST с фрагментами · строки 547–568

```
549 Объявляет — int i;
551 Цикл — for (i = 0; i < curr_frag->ulTextLen; ++i)
552   Объявляет — cst_item *t;
553   Объявляет — char *c;
554   Объявляет — int len;
556   Если (!iswspace(curr_frag->pTextStart[i]))
557     Записывает в len значение wcstombs(NULL, curr_frag->pTextStart + i, 1)
558     Записывает в c значение cst_alloc(char, len + 1)
559     Вызывает wcstombs(c, curr_frag->pTextStart + i, 1)
561     Записывает в t значение append_new_token(NULL, c, tok_rel)
562     Вызывает item_set_int(t, "token_pos", curr_frag->ulTextSrcOffset + i)
563     Вызывает item_set_int(t, "token_length", 1)
564     Вызывает set_local_prosody(t, &curr_frag->State)
565     Вызывает cst_free(c)
```

<a id="sym-331217"></a>

## CFliteTTSEngineObj::pronounce_frag

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/sapi/FliteTTSEngineObj/FliteTTSEngineObj.cpp, строка 571 · function

```
void CFliteTTSEngineObj::pronounce_frag()
```

AST · строки 571–585

```
573 Объявляет — cst_val *phones;
574 Объявляет — cst_item *t;
576 Если (!pronouncefunc || (phones = (*pronouncefunc)(curr_frag->State.pPhoneIds)) == NULL)
578   Завершает вызов без значения
580 Записывает в t значение append_new_token(NULL, "", tok_rel)
581 Вызывает item_set_int(t, "token_pos", curr_frag->ulTextSrcOffset)
582 Вызывает item_set_int(t, "token_length", curr_frag->ulTextLen)
583 Вызывает set_local_prosody(t, &curr_frag->State)
584 Вызывает item_set(t, "phones", phones)
```

<a id="sym-331218"></a>

## CFliteTTSEngineObj::silence_frag

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/sapi/FliteTTSEngineObj/FliteTTSEngineObj.cpp, строка 588 · function

```
void CFliteTTSEngineObj::silence_frag()
```

AST · строки 588–607

```
590 Объявляет — int sps, silence;
591 Объявляет — short *buf;
592 Объявляет — ULONG b;
595 Вызывает synth_one_utt()
596 Вызывает start_new_utt()
598 Записывает в sps значение get_param_int(curr_vox->features, "sample_rate", 16000)
599 Записывает в silence значение sps * curr_frag->State.SilenceMSecs / 1000
600 Записывает в buf значение cst_alloc(short, 512)
601 Цикл с условием — while (silence > 0)
602   Записывает в b значение ((silence < 512) ? silence : 512) * sizeof(*buf)
603   Вызывает site->Write(buf, b, &b)
604   Обновляет bcount операцией += с b
605   Обновляет silence операцией -= с (b / sizeof(*buf))
```

<a id="sym-331219"></a>

## CFliteTTSEngineObj::set_bookmark

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/sapi/FliteTTSEngineObj/FliteTTSEngineObj.cpp, строка 610 · function

```
void CFliteTTSEngineObj::set_bookmark()
```

AST с фрагментами · строки 610–626

```
612 Объявляет — size_t len;
613 Объявляет — char *bookmark;
614 Объявляет — cst_item *t;
616 Записывает в len значение wcstombs(NULL, curr_frag->pTextStart, curr_frag->ulTextLen)
617 Записывает в bookmark значение cst_alloc(char, len+1)
618 Вызывает wcstombs(bookmark, curr_frag->pTextStart, curr_frag->ulTextLen)
620 Записывает в t значение relation_append(tok_rel, NULL)
621 Вызывает item_set_string(t, "name", "")
622 Вызывает item_set_string(t, "bookmark", bookmark)
623 Вызывает item_set_int(t, "token_pos", curr_frag->ulTextSrcOffset)
624 Вызывает item_set_int(t, "token_length", curr_frag->ulTextLen)
625 Вызывает cst_free(bookmark)
```

<a id="sym-331220"></a>

## CFliteTTSEngineObj::get_actions_and_do_them

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/sapi/FliteTTSEngineObj/FliteTTSEngineObj.cpp, строка 629 · function

```
void CFliteTTSEngineObj::get_actions_and_do_them()
```

AST · строки 629–662

```
631 Объявляет — DWORD actions;
633 Записывает в actions значение site->GetActions()
634 Если (actions & SPVES_ABORT)
635   Записывает в aborted значение 1
636   Завершает вызов без значения
638 Если (actions & SPVES_SKIP)
639   Объявляет — SPVSKIPTYPE stype;
640   Объявляет — long count;
642   Вызывает site->GetSkipInfo(&stype, &count)
643   Если (stype == SPVST_SENTENCE)
644     Обновляет sentence_skip операцией += с count
647 Если (actions & SPVES_RATE)
648   Объявляет — long adj;
650   Вызывает site->GetRate(&adj)
651   Вызывает utt_set_feat_float(curr_utt, "duration_stretch", convert_sapi_rate(adj))
653   Вызывает feat_set_float(curr_vox->features, "duration_stretch", convert_sapi_rate(adj))
656 Если (actions & SPVES_VOLUME)
657   Объявляет — USHORT adj;
659   Вызывает site->GetVolume(&adj)
660   Записывает в volume значение adj
```

<a id="sym-331221"></a>

## CFliteTTSEngineObj::Speak

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/sapi/FliteTTSEngineObj/FliteTTSEngineObj.cpp, строка 665 · function

```
STDMETHODIMP CFliteTTSEngineObj::Speak(DWORD dwSpeakFlags,REFGUID rguidFormatId,const WAVEFORMATEX * pWaveFormatEx,const SPVTEXTFRAG * pTextFragList,ISpTTSEngineSite * pOutputSite)
```

AST · строки 665–719

```
671 Если (curr_vox == NULL)
672   Возвращает E_POINTER
674 Вызывает start_new_utt()
675 Записывает в bcount значение 0
676 Записывает в sentence_start значение 0
677 Записывает в sentence_skip значение 0
678 Записывает в aborted значение 0
679 Записывает в volume значение 100
680 Записывает в site значение pOutputSite
682 Цикл — for (curr_frag = pTextFragList; curr_frag && !aborted; curr_frag = curr_frag->pNext)
684   Вызывает get_actions_and_do_them()
686   Выбор ветви — switch (curr_frag->State.eAction)
687     Ветка SPVA_Speak
688       Вызывает speak_frag()
689       Выходит из ближайшего цикла или switch — break;
690     Ветка SPVA_SpellOut
691       Вызывает spell_frag()
692       Выходит из ближайшего цикла или switch — break;
693     Ветка SPVA_Pronounce
694       Вызывает pronounce_frag()
695       Выходит из ближайшего цикла или switch — break;
696     Ветка SPVA_Silence
697       Вызывает silence_frag()
698       Выходит из ближайшего цикла или switch — break;
699     Ветка SPVA_Bookmark
700       Вызывает set_bookmark()
701       Выходит из ближайшего цикла или switch — break;
702     Ветка default
703       Выходит из ближайшего цикла или switch — break;
707 Если (tok_rel && relation_tail(tok_rel))
708   Вызывает send_sentence_event(item_feat_int(relation_tail(tok_rel), "token_pos") + item_feat_int(relation_tail(tok_rel), "token_length"))
711 Вызывает synth_one_utt()
713 Вызывает delete_utterance(curr_utt)
714 Записывает в curr_utt значение NULL
715 Записывает в tok_rel значение NULL
716 Записывает в site значение NULL
718 Возвращает S_OK
```

<a id="sym-331222"></a>

## CFliteTTSEngineObj::CFliteTTSEngineObj

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/sapi/FliteTTSEngineObj/FliteTTSEngineObj.h, строка 55 · function

```
CFliteTTSEngineObj::CFliteTTSEngineObj()
```

AST · строки 55–59

```
56 Вызывает flite_init()
57 Записывает в curr_utt значение NULL
58 Записывает в curr_vox значение NULL
```

<a id="sym-331223"></a>

## CFliteTTSEngineObj::~CFliteTTSEngineObj

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/sapi/FliteTTSEngineObj/FliteTTSEngineObj.h, строка 60 · function

```
CFliteTTSEngineObj::~CFliteTTSEngineObj()
```

AST · строки 60–63

```
61 Если (curr_utt)
61   Вызывает delete_utterance(curr_utt)
62 Если (unregfunc && curr_vox)
62   Вызывает (*unregfunc)(curr_vox)
```

<a id="sym-331224"></a>

## CFliteTTSEngineObj::SetObjectToken

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/sapi/FliteTTSEngineObj/FliteTTSEngineObj.h, строка 67 · prototype

```
STDMETHODIMP CFliteTTSEngineObj::SetObjectToken(ISpObjectToken * pToken)
```

[Разбор связанной реализации](symbols-0332.md#sym-331199)

<a id="sym-331225"></a>

## CFliteTTSEngineObj::GetObjectToken

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/sapi/FliteTTSEngineObj/FliteTTSEngineObj.h, строка 68 · function

```
STDMETHODIMP CFliteTTSEngineObj::GetObjectToken(ISpObjectToken ** ppToken)
```

Возвращает результат SpGenericGetObjectToken с аргументами ppToken, vox_token. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–69

```
69 Возвращает SpGenericGetObjectToken(ppToken, vox_token)
```

<a id="sym-331226"></a>

## CFliteTTSEngineObj::STDMETHOD

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/sapi/FliteTTSEngineObj/FliteTTSEngineObj.h, строка 73 · prototype

```
CFliteTTSEngineObj::STDMETHOD(Speak)
```

[Одноимённые определения макроса](macros.md#macro-1837)

<a id="sym-331227"></a>

## CFliteTTSEngineObj::STDMETHOD

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/sapi/FliteTTSEngineObj/FliteTTSEngineObj.h, строка 76 · prototype

```
CFliteTTSEngineObj::STDMETHOD(GetOutputFormat)
```

[Одноимённые определения макроса](macros.md#macro-1837)

<a id="sym-331228"></a>

## CFliteTTSEngineObj::start_new_utt

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/sapi/FliteTTSEngineObj/FliteTTSEngineObj.h, строка 110 · prototype

```
void CFliteTTSEngineObj::start_new_utt()
```

[Разбор связанной реализации](symbols-0332.md#sym-331207)

Комментарий исходника

```
These have no earthly business being in a header file, but
they need access to the instance data.
```

<a id="sym-331229"></a>

## CFliteTTSEngineObj::synth_one_utt

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/sapi/FliteTTSEngineObj/FliteTTSEngineObj.h, строка 111 · prototype

```
void CFliteTTSEngineObj::synth_one_utt()
```

[Разбор связанной реализации](symbols-0332.md#sym-331206)

<a id="sym-331230"></a>

## CFliteTTSEngineObj::send_item_events

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/sapi/FliteTTSEngineObj/FliteTTSEngineObj.h, строка 112 · prototype

```
void CFliteTTSEngineObj::send_item_events()
```

[Разбор связанной реализации](symbols-0332.md#sym-331204)

<a id="sym-331231"></a>

## CFliteTTSEngineObj::send_sentence_event

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/sapi/FliteTTSEngineObj/FliteTTSEngineObj.h, строка 113 · prototype

```
void CFliteTTSEngineObj::send_sentence_event(int fpos)
```

[Разбор связанной реализации](symbols-0332.md#sym-331205)

<a id="sym-331232"></a>

## CFliteTTSEngineObj::get_actions_and_do_them

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/sapi/FliteTTSEngineObj/FliteTTSEngineObj.h, строка 114 · prototype

```
void CFliteTTSEngineObj::get_actions_and_do_them()
```

[Разбор связанной реализации](symbols-0332.md#sym-331220)

<a id="sym-331233"></a>

## CFliteTTSEngineObj::next_viseme

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/sapi/FliteTTSEngineObj/FliteTTSEngineObj.h, строка 116 · prototype

```
int CFliteTTSEngineObj::next_viseme(cst_item * s)
```

[Разбор связанной реализации](symbols-0332.md#sym-331203)

<a id="sym-331234"></a>

## CFliteTTSEngineObj::viseme_len

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/sapi/FliteTTSEngineObj/FliteTTSEngineObj.h, строка 117 · prototype

```
int CFliteTTSEngineObj::viseme_len(cst_item * s)
```

[Разбор связанной реализации](symbols-0332.md#sym-331202)

<a id="sym-331235"></a>

## CFliteTTSEngineObj::phoneme_len

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/sapi/FliteTTSEngineObj/FliteTTSEngineObj.h, строка 118 · prototype

```
int CFliteTTSEngineObj::phoneme_len(cst_item * s)
```

[Разбор связанной реализации](symbols-0332.md#sym-331201)

<a id="sym-331236"></a>

## CFliteTTSEngineObj::speak_frag

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/sapi/FliteTTSEngineObj/FliteTTSEngineObj.h, строка 120 · prototype

```
void CFliteTTSEngineObj::speak_frag()
```

[Разбор связанной реализации](symbols-0332.md#sym-331215)

<a id="sym-331237"></a>

## CFliteTTSEngineObj::spell_frag

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/sapi/FliteTTSEngineObj/FliteTTSEngineObj.h, строка 121 · prototype

```
void CFliteTTSEngineObj::spell_frag()
```

[Разбор связанной реализации](symbols-0332.md#sym-331216)

<a id="sym-331238"></a>

## CFliteTTSEngineObj::pronounce_frag

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/sapi/FliteTTSEngineObj/FliteTTSEngineObj.h, строка 122 · prototype

```
void CFliteTTSEngineObj::pronounce_frag()
```

[Разбор связанной реализации](symbols-0332.md#sym-331217)

<a id="sym-331239"></a>

## CFliteTTSEngineObj::silence_frag

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/sapi/FliteTTSEngineObj/FliteTTSEngineObj.h, строка 123 · prototype

```
void CFliteTTSEngineObj::silence_frag()
```

[Разбор связанной реализации](symbols-0332.md#sym-331218)

<a id="sym-331240"></a>

## CFliteTTSEngineObj::set_bookmark

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/sapi/FliteTTSEngineObj/FliteTTSEngineObj.h, строка 124 · prototype

```
void CFliteTTSEngineObj::set_bookmark()
```

[Разбор связанной реализации](symbols-0332.md#sym-331219)

<a id="sym-331241"></a>

## flite_sapi_usenglish_phoneme

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/sapi/FliteTTSEngineObj/flite_sapi_usenglish.c, строка 106 · function

```
int flite_sapi_usenglish_phoneme(cst_item * s)
```

AST · строки 106–122

```
108 Объявляет — const char *name;
109 Объявляет — int i;
111 Если (s == NULL)
112   Возвращает 0
114 Записывает в name значение item_name(s)
115 Цикл — for (i = 0; i < sapi_usenglish_nphones; ++i)
116   Если (sapi_usenglish_phones[i] && cst_streq(sapi_usenglish_phones[i], name))
118     Выходит из ближайшего цикла или switch — break;
119 Если (i == sapi_usenglish_nphones)
120   Возвращает 0
121 Возвращает i
```

<a id="sym-331242"></a>

## flite_sapi_usenglish_viseme

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/sapi/FliteTTSEngineObj/flite_sapi_usenglish.c, строка 125 · function

```
int flite_sapi_usenglish_viseme(cst_item * s)
```

AST · строки 125–139

```
127 Объявляет — const char *name;
128 Объявляет — int i;
131 Если (s == NULL)
132   Возвращает -1
134 Записывает в name значение item_name(s)
135 Цикл — for (i = 0; sapi_usenglish_visemes[i].phones; ++i)
136   Если (cst_member_string(name, sapi_usenglish_visemes[i].phones))
137     Выходит из ближайшего цикла или switch — break;
138 Возвращает sapi_usenglish_visemes[i].vis
```

<a id="sym-331243"></a>

## flite_sapi_usenglish_feature

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/sapi/FliteTTSEngineObj/flite_sapi_usenglish.c, строка 142 · function

```
int flite_sapi_usenglish_feature(cst_item * s)
```

AST · строки 142–155

```
144 Объявляет — int feat = 0;
146 Если (s == NULL)
147   Возвращает 0
149 Если (ffeature_int(s, "R:SylStructure.parent.stress"))
150   Обновляет feat операцией |= с SPVFEATURE_STRESSED
151 Если (ffeature_int(s, "R:SylStructure.parent.accented"))
152   Обновляет feat операцией |= с SPVFEATURE_EMPHASIS
154 Возвращает feat
```

<a id="sym-331244"></a>

## flite_sapi_usenglish_pronounce

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/sapi/FliteTTSEngineObj/flite_sapi_usenglish.c, строка 158 · function

```
cst_val * flite_sapi_usenglish_pronounce(SPPHONEID * pids)
```

AST с фрагментами · строки 158–191

```
160 Объявляет — SPPHONEID *p;
161 Объявляет — cst_val *phones = NULL;
163 Цикл — for (p = pids; *p; ++p)
164   Объявляет — const char *pname;
166   Если (*p >= sapi_usenglish_nphones)
167     Переходит к следующей итерации — continue;
168   Записывает в pname значение sapi_usenglish_phones[*p]
169   Если (pname == NULL)
170     Переходит к следующей итерации — continue;
171   Если (isdigit(pname[0]))
173     Если (phones)
174       Объявляет — char *psname;
175       Объявляет — cst_val *car, *cdr;
177       Записывает в car значение (cst_val *) val_car(phones)
178       Записывает в cdr значение (cst_val *) val_cdr(phones)
179       Записывает в psname значение cst_alloc(char, strlen(val_string(car)) + strlen(pname) + 1)
182       Вызывает sprintf(psname, "%s%s", val_string(car), pname)
183       Записывает в phones значение cons_val(string_val(psname), cdr)
184       Вызывает cst_free(psname)
185       Вызывает delete_val(car)
187   Иначе
188     Записывает в phones значение cons_val(string_val(pname), phones)
190 Возвращает val_reverse(phones)
```

<a id="sym-331245"></a>

## flite_sapi_usenglish_phoneme

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/sapi/FliteTTSEngineObj/flite_sapi_usenglish.h, строка 49 · prototype

```
int flite_sapi_usenglish_phoneme(cst_item * s)
```

[Разбор связанной реализации](symbols-0332.md#sym-331241)

<a id="sym-331246"></a>

## flite_sapi_usenglish_viseme

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/sapi/FliteTTSEngineObj/flite_sapi_usenglish.h, строка 50 · prototype

```
int flite_sapi_usenglish_viseme(cst_item * s)
```

[Разбор связанной реализации](symbols-0332.md#sym-331242)

<a id="sym-331247"></a>

## flite_sapi_usenglish_feature

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/sapi/FliteTTSEngineObj/flite_sapi_usenglish.h, строка 51 · prototype

```
int flite_sapi_usenglish_feature(cst_item * s)
```

[Разбор связанной реализации](symbols-0332.md#sym-331243)

<a id="sym-331248"></a>

## flite_sapi_usenglish_pronounce

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/sapi/FliteTTSEngineObj/flite_sapi_usenglish.h, строка 52 · prototype

```
cst_val * flite_sapi_usenglish_pronounce(SPPHONEID * pids)
```

[Разбор связанной реализации](symbols-0332.md#sym-331244)

<a id="sym-331249"></a>

## print_pcm_state

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/audio/au_alsa.c, строка 59 · function

```
void print_pcm_state(snd_pcm_t * handle,char * msg)
```

AST · строки 59–63

```
61 Вызывает fprintf(stderr, "PCM state at %s = %s\n", msg, snd_pcm_state_name(snd_pcm_state(handle)))
```

<a id="sym-331250"></a>

## audio_open_alsa

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/audio/au_alsa.c, строка 65 · function

```
cst_audiodev * audio_open_alsa(unsigned int sps,int channels,cst_audiofmt fmt)
```

AST · строки 65–202

```
67 Объявляет — cst_audiodev *ad;
68 Объявляет — unsigned int real_rate;
69 Объявляет — int err;
72 Объявляет — snd_pcm_t *pcm_handle;
73 Объявляет — snd_pcm_stream_t stream = SND_PCM_STREAM_PLAYBACK;
74 Объявляет — snd_pcm_hw_params_t *hwparams;
75 Объявляет — snd_pcm_format_t format;
76 Объявляет — snd_pcm_access_t access = SND_PCM_ACCESS_RW_INTERLEAVED;
79 Вызывает snd_pcm_hw_params_alloca(&hwparams)
82 Записывает в err значение snd_pcm_open(&pcm_handle, pcm_dev_name, stream, 0)
83 Если (err < 0)
85   Вызывает cst_errmsg("audio_open_alsa: failed to open audio device %s. %s\n", pcm_dev_name, snd_strerror(err))
87   Возвращает NULL
91 Записывает в err значение snd_pcm_hw_params_any(pcm_handle, hwparams)
92 Если (err < 0)
94   Вызывает snd_pcm_close(pcm_handle)
95   Вызывает snd_config_update_free_global()
96   Вызывает cst_errmsg("audio_open_alsa: failed to get hardware parameters from audio device. %s\n", snd_strerror(err))
97   Возвращает NULL
101 Записывает в err значение snd_pcm_hw_params_set_access(pcm_handle, hwparams, access)
102 Если (err < 0)
104   Вызывает snd_pcm_close(pcm_handle)
105   Вызывает snd_config_update_free_global()
106   Вызывает cst_errmsg("audio_open_alsa: failed to set access mode. %s.\n", snd_strerror(err))
107   Возвращает NULL
113 Выбор ветви — switch (fmt)
115   Ветка CST_AUDIO_LINEAR16
116     Если (CST_LITTLE_ENDIAN)
117       Записывает в format значение SND_PCM_FORMAT_S16_LE
118     Иначе
119       Записывает в format значение SND_PCM_FORMAT_S16_BE
120     Выходит из ближайшего цикла или switch — break;
121   Ветка CST_AUDIO_LINEAR8
122     Записывает в format значение SND_PCM_FORMAT_U8
123     Выходит из ближайшего цикла или switch — break;
124   Ветка CST_AUDIO_MULAW
125     Записывает в format значение SND_PCM_FORMAT_MU_LAW
126     Выходит из ближайшего цикла или switch — break;
127   Ветка default
128     Вызывает snd_pcm_close(pcm_handle)
129     Вызывает snd_config_update_free_global()
130     Вызывает cst_errmsg("audio_open_alsa: failed to find suitable format.\n")
131     Возвращает NULL
132     Выходит из ближайшего цикла или switch — break;
136 Записывает в err значение snd_pcm_hw_params_set_format(pcm_handle, hwparams, format)
137 Если (err <0)
139   Вызывает snd_pcm_close(pcm_handle)
140   Вызывает snd_config_update_free_global()
141   Вызывает cst_errmsg("audio_open_alsa: failed to set format. %s.\n", snd_strerror(err))
142   Возвращает NULL
146 Записывает в real_rate значение sps
147 Записывает в err значение snd_pcm_hw_params_set_rate(pcm_handle, hwparams, real_rate, 0)
148 Если (err < 0)
150   Вызывает snd_pcm_close(pcm_handle)
151   Вызывает snd_config_update_free_global()
152   Вызывает cst_errmsg("audio_open_alsa: failed to set sample rate near %d. %s.\n", sps, snd_strerror(err))
153   Возвращает NULL
156 Вызывает assert(sps == real_rate)
159 Вызывает assert(channels >0)
160 Записывает в err значение snd_pcm_hw_params_set_channels(pcm_handle, hwparams, channels)
161 Если (err < 0)
163   Вызывает snd_pcm_close(pcm_handle)
164   Вызывает snd_config_update_free_global()
165   Вызывает cst_errmsg("audio_open_alsa: failed to set number of channels to %d. %s.\n", channels, snd_strerror(err))
166   Возвращает NULL
170 Записывает в err значение snd_pcm_hw_params(pcm_handle, hwparams)
171 Если (err < 0)
173   Вызывает snd_pcm_close(pcm_handle)
174   Вызывает snd_config_update_free_global()
175   Вызывает cst_errmsg("audio_open_alsa: failed to set hw parameters. %s.\n", snd_strerror(err))
176   Возвращает NULL
180 Вызывает assert(snd_pcm_state(pcm_handle) == SND_PCM_STATE_PREPARED)
185 Вызывает snd_pcm_set_params(pcm_handle, format, SND_PCM_ACCESS_RW_INTERLEAVED, 1, real_rate, 1, 50000)
194 Записывает в ad значение cst_alloc(cst_audiodev, 1)
195 Вызывает assert(ad != NULL)
196 Записывает в ad->real_sps значение ad->sps = sps
197 Записывает в ad->real_channels значение ad->channels = channels
198 Записывает в ad->real_fmt значение ad->fmt = fmt
199 Записывает в ad->platform_data значение (void *) pcm_handle
201 Возвращает ad
```

<a id="sym-331251"></a>

## audio_close_alsa

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/audio/au_alsa.c, строка 204 · function

```
int audio_close_alsa(cst_audiodev * ad)
```

AST · строки 204–224

```
206 Объявляет — int result;
207 Объявляет — snd_pcm_t *pcm_handle;
209 Если (ad == NULL)
210   Возвращает 0
212 Записывает в pcm_handle значение (snd_pcm_t *) ad->platform_data
214 Вызывает snd_pcm_drain(pcm_handle)
216 Записывает в result значение snd_pcm_close(pcm_handle)
217 Вызывает snd_config_update_free_global()
218 Если (result < 0)
220   Вызывает cst_errmsg("audio_close_alsa: Error: %s.\n", snd_strerror(result))
222 Вызывает cst_free(ad)
223 Возвращает result
```

<a id="sym-331252"></a>

## recover_from_error

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/audio/au_alsa.c, строка 227 · function

```
int recover_from_error(snd_pcm_t * pcm_handle,ssize_t res)
```

AST · строки 227–263

```
229 Если (res == -EPIPE)
231   Записывает в res значение snd_pcm_prepare(pcm_handle)
232   Если (res < 0)
235     Вызывает cst_errmsg("recover_from_write_error: failed to recover from xrun. %s\n.", snd_strerror(res))
236     Возвращает res
239 Иначе
239   Если (res == -ESTRPIPE)
241     Цикл с условием — while ((res = snd_pcm_resume(pcm_handle)) == -EAGAIN)
243       Вызывает snd_pcm_wait(pcm_handle, 1000)
245     Если (res < 0)
247       Записывает в res значение snd_pcm_prepare(pcm_handle)
248       Если (res <0)
251         Вызывает cst_errmsg("audio_recover_from_write_error: failed to resume after suspend. %s\n.", snd_strerror(res))
252         Возвращает res
256   Иначе
256     Если (res < 0)
259       Вызывает cst_errmsg("audio_recover_from_write_error: %s.\n", snd_strerror(res))
260       Возвращает res
262 Возвращает 0
```

<a id="sym-331253"></a>

## audio_write_alsa

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/audio/au_alsa.c, строка 265 · function

```
int audio_write_alsa(cst_audiodev * ad,void * samples,int num_bytes)
```

AST · строки 265–303

```
267 Объявляет — size_t frame_size;
268 Объявляет — ssize_t num_frames, res;
269 Объявляет — snd_pcm_t *pcm_handle;
270 Объявляет — char *buf = (char *) samples;
273 Записывает в frame_size значение audio_bps(ad->real_fmt) * ad->real_channels
275 Вызывает assert((num_bytes % frame_size) == 0)
276 Записывает в num_frames значение num_bytes / frame_size
277 Записывает в pcm_handle значение (snd_pcm_t *) ad->platform_data
279 Цикл с условием — while (num_frames > 0)
281   Записывает в res значение snd_pcm_writei(pcm_handle, buf, num_frames)
283   Если (res != num_frames)
285     Если (res == -EAGAIN || (res > 0 && res < num_frames))
287       Вызывает snd_pcm_wait(pcm_handle, 100)
289     Иначе
289       Если (recover_from_error(pcm_handle, res) < 0)
291         Возвращает -1
295   Если (res >0)
297     Обновляет num_frames операцией -= с res
298     Обновляет buf операцией += с res * frame_size
302 Возвращает num_bytes
```

<a id="sym-331254"></a>

## audio_flush_alsa

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/audio/au_alsa.c, строка 305 · function

```
int audio_flush_alsa(cst_audiodev * ad)
```

AST · строки 305–320

```
307 Объявляет — int result;
308 Записывает в result значение snd_pcm_drain((snd_pcm_t *) ad->platform_data)
309 Если (result < 0)
311   Вызывает cst_errmsg("audio_flush_alsa: Error: %s.\n", snd_strerror(result))
314 Записывает в result значение snd_pcm_prepare((snd_pcm_t *) ad->platform_data)
315 Если (result < 0)
317   Вызывает cst_errmsg("audio_flush_alsa: Error: %s.\n", snd_strerror(result))
319 Возвращает result
```

<a id="sym-331255"></a>

## audio_drain_alsa

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/audio/au_alsa.c, строка 322 · function

```
int audio_drain_alsa(cst_audiodev * ad)
```

AST · строки 322–337

```
324 Объявляет — int result;
325 Записывает в result значение snd_pcm_drop((snd_pcm_t *) ad->platform_data)
326 Если (result < 0)
328   Вызывает cst_errmsg("audio_drain_alsa: Error: %s.\n", snd_strerror(result))
331 Записывает в result значение snd_pcm_prepare((snd_pcm_t *) ad->platform_data)
332 Если (result < 0)
334   Вызывает cst_errmsg("audio_drain_alsa: Error: %s.\n", snd_strerror(result))
336 Возвращает result
```

<a id="sym-331256"></a>

## audio_open_command

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/audio/au_command.c, строка 42 · function

```
cst_audiodev * audio_open_command(int sps,int channels,int fmt)
```

AST · строки 42–51

```
44 Объявляет — cst_audiodev *ad;
46 Записывает в ad значение cst_alloc(cst_audiodev,1)
47 Записывает в ad->sps значение sps
48 Записывает в ad->channels значение channels
49 Записывает в ad->fmt значение fmt
50 Возвращает NULL
```

<a id="sym-331257"></a>

## audio_close_command

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/audio/au_command.c, строка 53 · function

```
int audio_close_command(cst_audiodev * ad)
```

AST · строки 53–58

```
55 Если (ad)
56   Вызывает cst_free(ad)
57 Возвращает 0
```

<a id="sym-331258"></a>

## audio_write_command

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/audio/au_command.c, строка 60 · function

```
int audio_write_command(cst_audiodev * ad,void * samples,int num_bytes)
```

AST · строки 60–65

```
62 Операция — (void)ad
63 Операция — (void)samples
64 Возвращает num_bytes
```

<a id="sym-331259"></a>

## audio_drain_command

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/audio/au_command.c, строка 67 · function

```
int audio_drain_command(cst_audiodev * ad)
```

AST · строки 67–71

```
69 Операция — (void)ad
70 Возвращает 0
```

<a id="sym-331260"></a>

## audio_flush_command

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/audio/au_command.c, строка 73 · function

```
int audio_flush_command(cst_audiodev * ad)
```

AST · строки 73–77

```
75 Операция — (void)ad
76 Возвращает 0
```

<a id="sym-331261"></a>

## audio_open_none

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/audio/au_none.c, строка 45 · function

```
cst_audiodev * audio_open_none(int sps,int channels,int fmt)
```

AST · строки 45–54

```
47 Объявляет — cst_audiodev *ad;
49 Записывает в ad значение cst_alloc(cst_audiodev,1)
50 Записывает в ad->sps значение ad->real_sps = sps
51 Записывает в ad->channels значение ad->real_channels = channels
52 Записывает в ad->fmt значение ad->real_fmt = fmt
53 Возвращает ad
```

<a id="sym-331262"></a>

## audio_close_none

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/audio/au_none.c, строка 56 · function

```
int audio_close_none(cst_audiodev * ad)
```

AST · строки 56–61

```
58 Если (ad)
59   Вызывает cst_free(ad)
60 Возвращает 0
```

<a id="sym-331263"></a>

## audio_write_none

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/audio/au_none.c, строка 63 · function

```
int audio_write_none(cst_audiodev * ad,void * samples,int num_bytes)
```

AST · строки 63–68

```
65 Операция — (void)ad
66 Операция — (void)samples
67 Возвращает num_bytes
```

<a id="sym-331264"></a>

## audio_drain_none

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/audio/au_none.c, строка 70 · function

```
int audio_drain_none(cst_audiodev * ad)
```

AST · строки 70–74

```
72 Операция — (void)ad
73 Возвращает 0
```

<a id="sym-331265"></a>

## audio_flush_none

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/audio/au_none.c, строка 76 · function

```
int audio_flush_none(cst_audiodev * ad)
```

AST · строки 76–80

```
78 Операция — (void)ad
79 Возвращает 0
```

<a id="sym-331266"></a>

## audio_open_oss

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/audio/au_oss.c, строка 66 · function

```
cst_audiodev * audio_open_oss(int sps,int channels,cst_audiofmt fmt)
```

AST · строки 66–172

```
68 Объявляет — cst_audiodev *ad;
69 Объявляет — int afmt;
70 Объявляет — int sfmts;
71 Объявляет — int afd;
72 Объявляет — int frag;
74 Записывает в afd значение open(oss_audio_device,O_WRONLY)
75 Если (afd == -1)
77   Вызывает cst_errmsg("oss_audio: failed to open audio device %s\n", oss_audio_device)
79   Возвращает NULL
82 Записывает в ad значение cst_alloc(cst_audiodev, 1)
83 Записывает в ad->sps значение sps
84 Записывает в ad->channels значение channels
85 Записывает в ad->fmt значение fmt
86 Записывает в ad->platform_data значение (void *)afd
88 Если (ad->channels == 0)
89   Записывает в ad->channels значение 1
91 Вызывает ioctl(afd,SNDCTL_DSP_RESET,0)
93 Записывает в ad->real_sps значение ad->sps
95 Записывает в ad->real_channels значение ad->channels
96 Вызывает ioctl(afd,SNDCTL_DSP_CHANNELS,&ad->real_channels)
97 Если (ad->real_channels != ad->channels)
100   Обновляет ad->real_sps операцией /= с 2
103 Вызывает ioctl(afd,SNDCTL_DSP_SPEED,&ad->real_sps)
105 Записывает в frag значение (4 << 16) | 10
106 Вызывает ioctl(afd,SNDCTL_DSP_SETFRAGMENT,&frag)
108 Вызывает ioctl(afd,SNDCTL_DSP_GETFMTS,&sfmts)
109 Если (fmt == CST_AUDIO_LINEAR8 && (sfmts & AFMT_U8))
111   Записывает в ad->real_fmt значение CST_AUDIO_LINEAR8
112   Записывает в afmt значение AFMT_U8
114 Иначе
114   Если (fmt == CST_AUDIO_MULAW && (sfmts & AFMT_MU_LAW))
116     Записывает в ad->real_fmt значение CST_AUDIO_MULAW
117     Записывает в afmt значение AFMT_MU_LAW
119   Иначе
119     Если (CST_LITTLE_ENDIAN)
121       Если (sfmts & AFMT_S16_LE)
123         Записывает в ad->real_fmt значение CST_AUDIO_LINEAR16
124         Записывает в afmt значение AFMT_S16_LE
126       Иначе
126         Если (sfmts & AFMT_S16_BE)
128           Записывает в ad->byteswap значение 1
129           Записывает в ad->real_fmt значение CST_AUDIO_LINEAR16
130           Записывает в afmt значение AFMT_S16_BE
132         Иначе
132           Если (sfmts & AFMT_U8)
134             Записывает в afmt значение AFMT_U8
135             Записывает в ad->real_fmt значение CST_AUDIO_LINEAR8
137           Иначе
139             Вызывает cst_free(ad)
140             Вызывает close(afd)
141             Возвращает NULL
144     Иначе
146       Если (sfmts & AFMT_S16_BE)
148         Записывает в ad->real_fmt значение CST_AUDIO_LINEAR16
149         Записывает в afmt значение AFMT_S16_BE
151       Иначе
151         Если (sfmts & AFMT_S16_LE)
153           Записывает в ad->real_fmt значение CST_AUDIO_LINEAR16
154           Записывает в ad->byteswap значение 1
155           Записывает в afmt значение AFMT_S16_LE
157         Иначе
157           Если (sfmts & AFMT_U8)
159             Записывает в ad->real_fmt значение CST_AUDIO_LINEAR8
160             Записывает в afmt значение AFMT_U8
162           Иначе
164             Вызывает cst_free(ad)
165             Вызывает close(afd)
166             Возвращает NULL
169 Вызывает ioctl(afd, SNDCTL_DSP_SETFMT, &afmt)
171 Возвращает ad
```

<a id="sym-331267"></a>

## audio_close_oss

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/audio/au_oss.c, строка 174 · function

```
int audio_close_oss(cst_audiodev * ad)
```

AST · строки 174–185

```
176 Объявляет — int rv;
178 Если (ad == NULL)
179   Возвращает 0
181 Вызывает ioctl((int)ad->platform_data, SNDCTL_DSP_SYNC, NULL)
182 Записывает в rv значение close((int)ad->platform_data)
183 Вызывает cst_free(ad)
184 Возвращает rv
```

<a id="sym-331268"></a>

## audio_write_oss

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/audio/au_oss.c, строка 187 · function

```
int audio_write_oss(cst_audiodev * ad,void * samples,int num_bytes)
```

AST · строки 187–190

```
189 Возвращает write((int)ad->platform_data,samples,num_bytes)
```

<a id="sym-331269"></a>

## audio_flush_oss

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/audio/au_oss.c, строка 192 · function

```
int audio_flush_oss(cst_audiodev * ad)
```

AST · строки 192–195

```
194 Возвращает ioctl((int)ad->platform_data, SNDCTL_DSP_SYNC, NULL)
```

<a id="sym-331270"></a>

## audio_drain_oss

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/audio/au_oss.c, строка 197 · function

```
int audio_drain_oss(cst_audiodev * ad)
```

AST · строки 197–200

```
199 Возвращает ioctl((int)ad->platform_data, SNDCTL_DSP_RESET, NULL)
```

<a id="sym-331271"></a>

## audio_open_palmos

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/audio/au_palmos.c, строка 50 · function

```
cst_audiodev * audio_open_palmos(int sps,int channels,cst_audiofmt fmt)
```

AST · строки 50–135

```
52 Объявляет — cst_audiodev *ad;
53 Объявляет — int afmt;
54 Объявляет — int sfmts;
55 Объявляет — int afd;
56 Объявляет — int frag;
58 Записывает в ad значение cst_alloc(cst_audiodev, 1)
59 Записывает в ad->sps значение sps
60 Записывает в ad->channels значение channels
61 Записывает в ad->fmt значение fmt
62 Записывает в ad->platform_data значение NULL
64 Если (ad->channels == 0)
65   Записывает в ad->channels значение 1
67 Записывает в ad->real_sps значение ad->sps
69 Записывает в ad->real_channels значение ad->channels
71 Ветка препроцессора — #if 0
72   Если (fmt == CST_AUDIO_LINEAR8 && (sfmts & AFMT_U8))
74     Записывает в ad->real_fmt значение CST_AUDIO_LINEAR8
75     Записывает в afmt значение AFMT_U8
77   Иначе
77     Если (fmt == CST_AUDIO_MULAW && (sfmts & AFMT_MU_LAW))
79       Записывает в ad->real_fmt значение CST_AUDIO_MULAW
80       Записывает в afmt значение AFMT_MU_LAW
82     Иначе
82       Если (CST_LITTLE_ENDIAN)
84         Если (sfmts & AFMT_S16_LE)
86           Записывает в ad->real_fmt значение CST_AUDIO_LINEAR16
87           Записывает в afmt значение AFMT_S16_LE
89         Иначе
89           Если (sfmts & AFMT_S16_BE)
91             Записывает в ad->byteswap значение 1
92             Записывает в ad->real_fmt значение CST_AUDIO_LINEAR16
93             Записывает в afmt значение AFMT_S16_BE
95           Иначе
95             Если (sfmts & AFMT_U8)
97               Записывает в afmt значение AFMT_U8
98               Записывает в ad->real_fmt значение CST_AUDIO_LINEAR8
100             Иначе
102               Вызывает cst_free(ad)
103               Вызывает close(afd)
104               Возвращает NULL
107       Иначе
109         Если (sfmts & AFMT_S16_BE)
111           Записывает в ad->real_fmt значение CST_AUDIO_LINEAR16
112           Записывает в afmt значение AFMT_S16_BE
114         Иначе
114           Если (sfmts & AFMT_S16_LE)
116             Записывает в ad->real_fmt значение CST_AUDIO_LINEAR16
117             Записывает в ad->byteswap значение 1
118             Записывает в afmt значение AFMT_S16_LE
120           Иначе
120             Если (sfmts & AFMT_U8)
122               Записывает в ad->real_fmt значение CST_AUDIO_LINEAR8
123               Записывает в afmt значение AFMT_U8
125             Иначе
127               Вызывает cst_free(ad)
128               Вызывает close(afd)
129               Возвращает NULL
134 Возвращает ad
```

<a id="sym-331272"></a>

## audio_close_palmos

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/audio/au_palmos.c, строка 137 · function

```
int audio_close_palmos(cst_audiodev * ad)
```

AST · строки 137–146

```
139 Объявляет — int rv=0;
141 Если (ad == NULL)
142   Возвращает 0
144 Вызывает cst_free(ad)
145 Возвращает rv
```

<a id="sym-331273"></a>

## audio_write_palmos

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/audio/au_palmos.c, строка 148 · function

```
int audio_write_palmos(cst_audiodev * ad,void * samples,int num_bytes)
```

AST · строки 148–152

```
151 Возвращает 0
```

<a id="sym-331274"></a>

## audio_flush_palmos

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/audio/au_palmos.c, строка 154 · function

```
int audio_flush_palmos(cst_audiodev * ad)
```

AST · строки 154–158

```
157 Возвращает 0
```

<a id="sym-331275"></a>

## audio_drain_palmos

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/audio/au_palmos.c, строка 160 · function

```
int audio_drain_palmos(cst_audiodev * ad)
```

AST · строки 160–164

```
163 Возвращает 0
```

<a id="sym-331276"></a>

## audio_open_pulseaudio

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/audio/au_pulseaudio.c, строка 50 · function

```
cst_audiodev * audio_open_pulseaudio(unsigned int sps,int channels,cst_audiofmt fmt)
```

AST · строки 50–102

```
52 Объявляет — cst_audiodev *ad;
53 Объявляет — int err=0;
56 Объявляет — pa_sample_spec *ss;
57 Объявляет — pa_simple *s;
59 Записывает в ss значение cst_alloc(pa_sample_spec,1)
60 Записывает в ss->rate значение sps
61 Записывает в ss->channels значение channels
62 Выбор ветви — switch (fmt)
64   Ветка CST_AUDIO_LINEAR16
65     Если (CST_LITTLE_ENDIAN)
66       Записывает в ss->format значение PA_SAMPLE_S16LE
67     Иначе
68       Записывает в ss->format значение PA_SAMPLE_S16BE
69     Выходит из ближайшего цикла или switch — break;
70   Ветка CST_AUDIO_LINEAR8
71     Записывает в ss->format значение PA_SAMPLE_U8
72     Выходит из ближайшего цикла или switch — break;
73   Ветка CST_AUDIO_MULAW
74     Записывает в ss->format значение PA_SAMPLE_ULAW
75     Выходит из ближайшего цикла или switch — break;
76   Ветка default
77     Возвращает NULL
78     Выходит из ближайшего цикла или switch — break;
81 Записывает в s значение pa_simple_new( NULL, /* use default server */ "flite", PA_STREAM_PLAYBACK, NULL, /* use default device */ "Speech", ss, NULL, /* default channel map */ NULL, /* default buffering attributes */ &err)
91 Если (err < 0)
92   Возвращает NULL
95 Записывает в ad значение cst_alloc(cst_audiodev, 1)
96 Записывает в ad->real_sps значение ad->sps = sps
97 Записывает в ad->real_channels значение ad->channels = channels
98 Записывает в ad->real_fmt значение ad->fmt = fmt
99 Записывает в ad->platform_data значение (void *) s
101 Возвращает ad
```

<a id="sym-331277"></a>

## audio_close_pulseaudio

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/audio/au_pulseaudio.c, строка 104 · function

```
int audio_close_pulseaudio(cst_audiodev * ad)
```

AST · строки 104–119

```
106 Объявляет — int result;
107 Объявляет — pa_simple *s;
109 Если (ad == NULL)
110   Возвращает 0
112 Записывает в s значение (pa_simple *) ad->platform_data
114 Вызывает pa_simple_drain(s,&result)
116 Вызывает pa_simple_free(s)
117 Вызывает cst_free(ad)
118 Возвращает result
```

<a id="sym-331278"></a>

## audio_write_pulseaudio

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/audio/au_pulseaudio.c, строка 121 · function

```
int audio_write_pulseaudio(cst_audiodev * ad,void * samples,int num_bytes)
```

AST · строки 121–130

```
123 Объявляет — pa_simple *s;
124 Объявляет — int err;
126 Записывает в s значение (pa_simple *)ad->platform_data
127 Вызывает pa_simple_write(s,samples,(size_t)num_bytes,&err)
129 Возвращает num_bytes
```

<a id="sym-331279"></a>

## audio_flush_pulseaudio

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/audio/au_pulseaudio.c, строка 132 · function

```
int audio_flush_pulseaudio(cst_audiodev * ad)
```

AST · строки 132–141

```
134 Объявляет — pa_simple *s;
135 Объявляет — int err;
137 Записывает в s значение (pa_simple *)ad->platform_data
138 Вызывает pa_simple_drain(s,&err)
140 Возвращает err
```

<a id="sym-331280"></a>

## audio_drain_pulseaudio

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/audio/au_pulseaudio.c, строка 143 · function

```
int audio_drain_pulseaudio(cst_audiodev * ad)
```

AST · строки 143–152

```
145 Объявляет — pa_simple *s;
146 Объявляет — int err;
148 Записывает в s значение (pa_simple *)ad->platform_data
149 Вызывает pa_simple_drain(s,&err)
151 Возвращает err
```

<a id="sym-331281"></a>

## CST_VAL_REGISTER_TYPE

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/audio/au_streaming.c, строка 48 · function

```
CST_VAL_REGISTER_TYPE(audio_streaming_info,cst_audio_streaming_info)
```

Границы Ctags с фрагментами · строки 48–60

```
52 Объявляет — cst_audio_streaming_info *asi = cst_alloc(struct cst_audio_streaming_info_struct,1);
55 Записывает в asi->min_buffsize значение 256
56 Записывает в asi->asc значение NULL
57 Записывает в asi->userdata значение NULL
59 Возвращает asi
```

<a id="sym-331282"></a>

## delete_audio_streaming_info

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/audio/au_streaming.c, строка 62 · function

```
void delete_audio_streaming_info(cst_audio_streaming_info * asi)
```

AST · строки 62–67

```
64 Если (asi)
65   Вызывает cst_free(asi)
66 Завершает вызов без значения
```

<a id="sym-331283"></a>

## audio_stream_chunk

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/audio/au_streaming.c, строка 69 · function

```
int audio_stream_chunk(const cst_wave * w,int start,int size,int last,cst_audio_streaming_info * asi)
```

AST · строки 69–93

```
78 Объявляет — static cst_audiodev *ad = 0;
80 Если (start == 0)
81   Записывает в ad значение audio_open(w->sample_rate,w->num_channels,CST_AUDIO_LINEAR16)
83 Вызывает audio_write(ad,&w->samples[start],size*sizeof(short))
85 Если (last == 1)
87   Вызывает audio_close(ad)
88   Записывает в ad значение NULL
92 Возвращает CST_AUDIO_STREAM_CONT
```

<a id="sym-331284"></a>

## audio_open_sun

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/audio/au_sun.c, строка 56 · function

```
cst_audiodev * audio_open_sun(int sps,int channels,cst_audiofmt fmt)
```

AST · строки 56–145

```
58 Объявляет — audio_info_t ainfo;
59 Объявляет — int fd;
60 Объявляет — cst_audiodev *ad;
61 Объявляет — char *audio_device;
63 Если ((fd = open(sun_audio_device,O_WRONLY)) < 0)
66   Записывает в audio_device значение getenv("AUDIODEV")
68   Если (audio_device != NULL)
69     Если ((fd = open(audio_device,O_WRONLY)) < 0)
70       Вызывает cst_errmsg("sun_audio: failed to open audio device %s: %s\n", audio_device, strerror(errno))
73   Иначе
74     Вызывает cst_errmsg("sun_audio: failed to open audio device %s: %s\n", sun_audio_device, strerror(errno))
76     Вызывает cst_error()
79 Вызывает ioctl(fd,AUDIO_GETINFO,&ainfo)
81 Выбор ветви — switch (fmt)
83   Ветка CST_AUDIO_LINEAR16
84     Записывает в ainfo.play.encoding значение AUDIO_ENCODING_LINEAR
85     Записывает в ainfo.play.precision значение 16
86     Выходит из ближайшего цикла или switch — break;
87   Ветка CST_AUDIO_LINEAR8
88     Записывает в ainfo.play.encoding значение AUDIO_ENCODING_LINEAR
89     Записывает в ainfo.play.precision значение 8
90     Выходит из ближайшего цикла или switch — break;
91   Ветка CST_AUDIO_MULAW
92     Записывает в ainfo.play.encoding значение AUDIO_ENCODING_ULAW
93     Записывает в ainfo.play.precision значение 8
94     Выходит из ближайшего цикла или switch — break;
97 Записывает в ainfo.play.channels значение 1
98 Записывает в ainfo.play.sample_rate значение sps
100 Если (ioctl(fd,AUDIO_SETINFO,&ainfo) == -1)
102   Вызывает cst_errmsg("sun_audio: failed to set audio params: %s\n", strerror(errno))
104   Вызывает close(fd)
105   Вызывает cst_error()
108 Записывает в ad значение cst_alloc(cst_audiodev, 1)
110 Записывает в ad->sps значение sps
111 Записывает в ad->real_sps значение ainfo.play.sample_rate
113 Записывает в ad->channels значение channels
114 Записывает в ad->real_channels значение ainfo.play.channels
116 Записывает в ad->fmt значение fmt
117 Если (ainfo.play.encoding == AUDIO_ENCODING_LINEAR)
119   Если (ainfo.play.precision == 16)
120     Записывает в ad->real_fmt значение CST_AUDIO_LINEAR16
121   Иначе
121     Если (ainfo.play.precision == 8)
122       Записывает в ad->real_fmt значение CST_AUDIO_LINEAR8
123     Иначе
125       Вызывает cst_errmsg("sun_audio: linear %d bit audio unsupported\n", ainfo.play.precision)
127       Вызывает close(fd)
128       Вызывает cst_free(ad)
129       Вызывает cst_error()
132 Иначе
132   Если (ainfo.play.encoding == AUDIO_ENCODING_ULAW)
133     Записывает в ad->real_fmt значение CST_AUDIO_MULAW
134   Иначе
136     Вызывает cst_errmsg("sun_audio: unsupported audio format (%d bit/encoding #%d)\n", ainfo.play.precision, ainfo.play.encoding)
138     Вызывает close(fd)
139     Вызывает cst_free(ad)
140     Вызывает cst_error()
142 Записывает в ad->platform_data значение (void *)fd
144 Возвращает ad
```

<a id="sym-331285"></a>

## audio_close_sun

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/audio/au_sun.c, строка 147 · function

```
int audio_close_sun(cst_audiodev * ad)
```

AST · строки 147–157

```
149 Объявляет — int rv;
151 Если (ad == NULL)
152   Возвращает 0
154 Записывает в rv значение close((int)ad->platform_data)
155 Вызывает cst_free(ad)
156 Возвращает rv
```

<a id="sym-331286"></a>

## audio_write_sun

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/audio/au_sun.c, строка 159 · function

```
int audio_write_sun(cst_audiodev * ad,void * samples,int num_bytes)
```

AST · строки 159–162

```
161 Возвращает write((int)ad->platform_data,samples,num_bytes)
```

<a id="sym-331287"></a>

## audio_flush_sun

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/audio/au_sun.c, строка 164 · function

```
int audio_flush_sun(cst_audiodev * ad)
```

AST · строки 164–167

```
166 Возвращает ioctl((int)ad->platform_data, AUDIO_DRAIN, 0)
```

<a id="sym-331288"></a>

## audio_drain_sun

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/audio/au_sun.c, строка 170 · function

```
int audio_drain_sun(cst_audiodev * ad)
```

AST · строки 170–173

```
172 Возвращает ioctl((int)ad->platform_data, AUDIO_DRAIN, 0)
```

<a id="sym-331289"></a>

## add_to_free_queue

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/audio/au_win.c, строка 61 · function

```
void add_to_free_queue(cst_audiodev * ad,void * datum)
```

AST · строки 61–76

```
63 Объявляет — au_win_pdata *pd = ad->platform_data;
65 Если (pd->fqlen == pd->fqmaxlen && !(pd->fqmaxlen % 32))
67   Обновляет pd->fqmaxlen операцией += с 32
68   Записывает в pd->fq значение (void **)realloc(pd->fq, pd->fqmaxlen * sizeof(void *))
69   Если (!pd->fq)
71     Вызывает cst_errmsg("Out of memory\n")
72     Вызывает cst_error()
75 Записывает в pd->fq[pd->fqlen++] значение datum
```

<a id="sym-331290"></a>

## finish_header

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/audio/au_win.c, строка 78 · function

```
void finish_header(HWAVEOUT drvr,WAVEHDR * hdr)
```

AST · строки 78–88

```
80 Если (waveOutUnprepareHeader(drvr,hdr,sizeof(*hdr)) != MMSYSERR_NOERROR)
83   Вызывает cst_errmsg("Failed to unprepare header %p\n", hdr)
84   Вызывает cst_error()
86 Вызывает cst_free(hdr->lpData)
87 Вызывает cst_free(hdr)
```

<a id="sym-331291"></a>

## sndbuf_done

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/audio/au_win.c, строка 90 · function

```
void CALLBACK sndbuf_done(HWAVEOUT drvr,UINT msg,DWORD_PTR udata,DWORD_PTR param1,DWORD_PTR param2)
```

AST · строки 90–107

```
93 Объявляет — WAVEHDR *hdr = (WAVEHDR *)param1;
94 Объявляет — cst_audiodev *ad = (cst_audiodev *)udata;
95 Объявляет — au_win_pdata *pd = ad->platform_data;
97 Если (msg == MM_WOM_DONE && hdr && (hdr->dwFlags & WHDR_DONE))
98   Объявляет — LONG c;
100   Записывает в c значение InterlockedDecrement(&pd->bcnt)
101   Если (c == 0)
102     Вызывает SetEvent(pd->bevt)
103   Если (c == 7)
104     Вызывает SetEvent(pd->wevt)
105   Если (pd->in_reset)
105     Вызывает add_to_free_queue(ad, hdr)
```

<a id="sym-331292"></a>

## audio_open_win

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/audio/au_win.c, строка 109 · function

```
cst_audiodev * audio_open_win(int sps,int channels,int fmt)
```

AST · строки 109–160

```
111 Объявляет — cst_audiodev *ad;
112 Объявляет — au_win_pdata *pd;
113 Объявляет — HWAVEOUT wo;
114 Объявляет — WAVEFORMATEX wfx;
115 Объявляет — MMRESULT err;
117 Записывает в ad значение cst_alloc(cst_audiodev,1)
118 Записывает в ad->sps значение ad->real_sps = sps
119 Записывает в ad->channels значение ad->real_channels = channels
120 Записывает в ad->fmt значение ad->real_fmt = fmt
122 Вызывает memset(&wfx,0,sizeof(wfx))
123 Записывает в wfx.nChannels значение channels
124 Записывает в wfx.nSamplesPerSec значение sps
126 Выбор ветви — switch (fmt)
128   Ветка CST_AUDIO_LINEAR16
129     Записывает в wfx.wFormatTag значение WAVE_FORMAT_PCM
130     Записывает в wfx.wBitsPerSample значение 16
131     Выходит из ближайшего цикла или switch — break;
132   Ветка CST_AUDIO_LINEAR8
133     Записывает в wfx.wFormatTag значение WAVE_FORMAT_PCM
134     Записывает в wfx.wBitsPerSample значение 8
135     Выходит из ближайшего цикла или switch — break;
136   Ветка default
137     Вызывает cst_errmsg("audio_open_win: unsupported format %d\n", fmt)
138     Вызывает cst_free(ad)
139     Вызывает cst_error()
141 Записывает в wfx.nBlockAlign значение wfx.nChannels*wfx.wBitsPerSample/8
142 Записывает в wfx.nAvgBytesPerSec значение wfx.nSamplesPerSec*wfx.nBlockAlign
143 Записывает в err значение waveOutOpen(&wo,WAVE_MAPPER,&wfx, (DWORD_PTR)sndbuf_done,(DWORD_PTR)ad, CALLBACK_FUNCTION)
146 Если (err != MMSYSERR_NOERROR)
148   Вызывает cst_errmsg("Failed to open output device: %x\n", err)
149   Вызывает cst_free(ad)
150   Вызывает cst_error()
153 Записывает в pd значение cst_alloc(au_win_pdata,1)
154 Записывает в pd->wo значение wo
155 Записывает в pd->bevt значение CreateEvent(NULL,FALSE,FALSE,NULL)
156 Записывает в pd->wevt значение CreateEvent(NULL,FALSE,FALSE,NULL)
157 Записывает в pd->bcnt значение 0
158 Записывает в ad->platform_data значение pd
159 Возвращает ad
```

<a id="sym-331293"></a>

## free_queue_empty

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/audio/au_win.c, строка 162 · function

```
void free_queue_empty(cst_audiodev * ad)
```

AST · строки 162–170

```
164 Объявляет — au_win_pdata *pd = ad->platform_data;
166 Цикл с условием — while (pd->fqlen)
168   Вызывает finish_header(pd->wo, pd->fq[--pd->fqlen])
```

<a id="sym-331294"></a>

## audio_close_win

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/audio/au_win.c, строка 172 · function

```
int audio_close_win(cst_audiodev * ad)
```

AST · строки 172–206

```
174 Объявляет — au_win_pdata *pd = ad->platform_data;
175 Объявляет — MMRESULT err;
177 Если (ad)
185   Если (pd->bcnt > 0)
186     Вызывает WaitForSingleObject(pd->bevt, INFINITE)
187   Записывает в pd->in_reset значение 1
188   Записывает в err значение waveOutReset(pd->wo)
189   Если (err != MMSYSERR_NOERROR)
191     Вызывает cst_errmsg("Failed to reset output device: %x\n", err)
192     Вызывает cst_error()
194   Записывает в pd->in_reset значение 0
195   Вызывает free_queue_empty(ad)
196   Записывает в err значение waveOutClose(pd->wo)
197   Если (err != MMSYSERR_NOERROR)
199     Вызывает cst_errmsg("Failed to close output device: %x\n", err)
200     Вызывает cst_error()
202   Вызывает cst_free(pd)
203   Вызывает cst_free(ad)
205 Возвращает 0
```

<a id="sym-331295"></a>

## audio_write_win

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/audio/au_win.c, строка 208 · function

```
int audio_write_win(cst_audiodev * ad,void * samples,int num_bytes)
```

AST с фрагментами · строки 208–238

```
210 Объявляет — au_win_pdata *pd = ad->platform_data;
211 Объявляет — WAVEHDR *hdr;
212 Объявляет — MMRESULT err;
214 Если (num_bytes == 0)
215   Возвращает 0
217 Записывает в hdr значение cst_alloc(WAVEHDR,1)
218 Записывает в hdr->lpData значение cst_alloc(char,num_bytes)
219 Вызывает memcpy(hdr->lpData,samples,num_bytes)
220 Записывает в hdr->dwBufferLength значение num_bytes
222 Записывает в err значение waveOutPrepareHeader(pd->wo, hdr, sizeof(*hdr))
223 Если (err != MMSYSERR_NOERROR)
225   Вызывает cst_errmsg("Failed to prepare header %p: %x\n", hdr, err)
226   Вызывает cst_error()
229 Если (InterlockedIncrement(&pd->bcnt) == 8)
230   Вызывает WaitForSingleObject(pd->wevt, INFINITE)
231 Записывает в err значение waveOutWrite(pd->wo, hdr, sizeof(*hdr))
232 Если (err != MMSYSERR_NOERROR)
234   Вызывает cst_errmsg("Failed to write header %p: %x\n", hdr, err)
235   Вызывает cst_error()
237 Возвращает num_bytes
```

<a id="sym-331296"></a>

## audio_flush_win

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/audio/au_win.c, строка 240 · function

```
int audio_flush_win(cst_audiodev * ad)
```

AST · строки 240–247

```
242 Объявляет — au_win_pdata *pd = ad->platform_data;
244 Если (pd->bcnt > 0)
245   Вызывает WaitForSingleObject(pd->bevt, INFINITE)
246 Возвращает 0
```

<a id="sym-331297"></a>

## audio_drain_win

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/audio/au_win.c, строка 249 · function

```
int audio_drain_win(cst_audiodev * ad)
```

AST · строки 249–260

```
251 Объявляет — au_win_pdata *pd = ad->platform_data;
253 Записывает в pd->in_reset значение 1
254 Вызывает waveOutReset(pd->wo)
255 Записывает в pd->in_reset значение 0
256 Вызывает free_queue_empty(ad)
257 Если (pd->bcnt > 0)
258   Вызывает WaitForSingleObject(pd->bevt, INFINITE)
259 Возвращает 0
```

<a id="sym-331298"></a>

## add_to_free_queue

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/audio/au_wince.c, строка 61 · function

```
void add_to_free_queue(cst_audiodev * ad,void * datum)
```

AST · строки 61–76

```
63 Объявляет — au_wince_pdata *pd = ad->platform_data;
65 Если (pd->fqlen == pd->fqmaxlen && !(pd->fqmaxlen % 32))
67   Обновляет pd->fqmaxlen операцией += с 32
68   Записывает в pd->fq значение (void **)realloc(pd->fq, pd->fqmaxlen * sizeof(void *))
69   Если (!pd->fq)
71     Вызывает cst_errmsg("Out of memory\n")
72     Вызывает cst_error()
75 Записывает в pd->fq[pd->fqlen++] значение datum
```

<a id="sym-331299"></a>

## finish_header

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/audio/au_wince.c, строка 78 · function

```
void finish_header(HWAVEOUT drvr,WAVEHDR * hdr)
```

AST · строки 78–88

```
80 Если (waveOutUnprepareHeader(drvr,hdr,sizeof(*hdr)) != MMSYSERR_NOERROR)
83   Вызывает cst_errmsg("Failed to unprepare header %p\n", hdr)
84   Вызывает cst_error()
86 Вызывает cst_free(hdr->lpData)
87 Вызывает cst_free(hdr)
```

<a id="sym-331300"></a>

## sndbuf_done

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/audio/au_wince.c, строка 90 · function

```
void CALLBACK sndbuf_done(HWAVEOUT drvr,UINT msg,DWORD_PTR udata,DWORD_PTR param1,DWORD_PTR param2)
```

AST · строки 90–107

```
93 Объявляет — WAVEHDR *hdr = (WAVEHDR *)param1;
94 Объявляет — cst_audiodev *ad = (cst_audiodev *)udata;
95 Объявляет — au_wince_pdata *pd = ad->platform_data;
97 Если (msg == MM_WOM_DONE && hdr && (hdr->dwFlags & WHDR_DONE))
98   Объявляет — LONG c;
100   Записывает в c значение InterlockedDecrement(&pd->bcnt)
101   Если (c == 0)
102     Вызывает SetEvent(pd->bevt)
103   Если (c == 7)
104     Вызывает SetEvent(pd->wevt)
105   Если (pd->in_reset)
105     Вызывает add_to_free_queue(ad, hdr)
```

<a id="sym-331301"></a>

## audio_open_wince

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/audio/au_wince.c, строка 109 · function

```
cst_audiodev * audio_open_wince(int sps,int channels,int fmt)
```

AST · строки 109–160

```
111 Объявляет — cst_audiodev *ad;
112 Объявляет — au_wince_pdata *pd;
113 Объявляет — HWAVEOUT wo;
114 Объявляет — WAVEFORMATEX wfx;
115 Объявляет — MMRESULT err;
117 Записывает в ad значение cst_alloc(cst_audiodev,1)
118 Записывает в ad->sps значение ad->real_sps = sps
119 Записывает в ad->channels значение ad->real_channels = channels
120 Записывает в ad->fmt значение ad->real_fmt = fmt
122 Вызывает memset(&wfx,0,sizeof(wfx))
123 Записывает в wfx.nChannels значение channels
124 Записывает в wfx.nSamplesPerSec значение sps
126 Выбор ветви — switch (fmt)
128   Ветка CST_AUDIO_LINEAR16
129     Записывает в wfx.wFormatTag значение WAVE_FORMAT_PCM
130     Записывает в wfx.wBitsPerSample значение 16
131     Выходит из ближайшего цикла или switch — break;
132   Ветка CST_AUDIO_LINEAR8
133     Записывает в wfx.wFormatTag значение WAVE_FORMAT_PCM
134     Записывает в wfx.wBitsPerSample значение 8
135     Выходит из ближайшего цикла или switch — break;
136   Ветка default
137     Вызывает cst_errmsg("audio_open_wince: unsupported format %d\n", fmt)
138     Вызывает cst_free(ad)
139     Вызывает cst_error()
141 Записывает в wfx.nBlockAlign значение wfx.nChannels*wfx.wBitsPerSample/8
142 Записывает в wfx.nAvgBytesPerSec значение wfx.nSamplesPerSec*wfx.nBlockAlign
143 Записывает в err значение waveOutOpen(&wo,WAVE_MAPPER,&wfx, (DWORD_PTR)sndbuf_done,(DWORD_PTR)ad, CALLBACK_FUNCTION)
146 Если (err != MMSYSERR_NOERROR)
148   Вызывает cst_errmsg("Failed to open output device: %x\n", err)
149   Вызывает cst_free(ad)
150   Вызывает cst_error()
153 Записывает в pd значение cst_alloc(au_wince_pdata,1)
154 Записывает в pd->wo значение wo
155 Записывает в pd->bevt значение CreateEvent(NULL,FALSE,FALSE,NULL)
156 Записывает в pd->wevt значение CreateEvent(NULL,FALSE,FALSE,NULL)
157 Записывает в pd->bcnt значение 0
158 Записывает в ad->platform_data значение pd
159 Возвращает ad
```

<a id="sym-331302"></a>

## free_queue_empty

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/audio/au_wince.c, строка 162 · function

```
void free_queue_empty(cst_audiodev * ad)
```

AST · строки 162–170

```
164 Объявляет — au_wince_pdata *pd = ad->platform_data;
166 Цикл с условием — while (pd->fqlen)
168   Вызывает finish_header(pd->wo, pd->fq[--pd->fqlen])
```

<a id="sym-331303"></a>

## audio_close_wince

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/audio/au_wince.c, строка 172 · function

```
int audio_close_wince(cst_audiodev * ad)
```

AST · строки 172–206

```
174 Объявляет — au_wince_pdata *pd = ad->platform_data;
175 Объявляет — MMRESULT err;
177 Если (ad)
185   Если (pd->bcnt > 0)
186     Вызывает WaitForSingleObject(pd->bevt, INFINITE)
187   Записывает в pd->in_reset значение 1
188   Записывает в err значение waveOutReset(pd->wo)
189   Если (err != MMSYSERR_NOERROR)
191     Вызывает cst_errmsg("Failed to reset output device: %x\n", err)
192     Вызывает cst_error()
194   Записывает в pd->in_reset значение 0
195   Вызывает free_queue_empty(ad)
196   Записывает в err значение waveOutClose(pd->wo)
197   Если (err != MMSYSERR_NOERROR)
199     Вызывает cst_errmsg("Failed to close output device: %x\n", err)
200     Вызывает cst_error()
202   Вызывает cst_free(pd)
203   Вызывает cst_free(ad)
205 Возвращает 0
```

<a id="sym-331304"></a>

## audio_write_wince

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/audio/au_wince.c, строка 208 · function

```
int audio_write_wince(cst_audiodev * ad,void * samples,int num_bytes)
```

AST с фрагментами · строки 208–238

```
210 Объявляет — au_wince_pdata *pd = ad->platform_data;
211 Объявляет — WAVEHDR *hdr;
212 Объявляет — MMRESULT err;
214 Если (num_bytes == 0)
215   Возвращает 0
217 Записывает в hdr значение cst_alloc(WAVEHDR,1)
218 Записывает в hdr->lpData значение cst_alloc(char,num_bytes)
219 Вызывает memcpy(hdr->lpData,samples,num_bytes)
220 Записывает в hdr->dwBufferLength значение num_bytes
222 Записывает в err значение waveOutPrepareHeader(pd->wo, hdr, sizeof(*hdr))
223 Если (err != MMSYSERR_NOERROR)
225   Вызывает cst_errmsg("Failed to prepare header %p: %x\n", hdr, err)
226   Вызывает cst_error()
229 Если (InterlockedIncrement(&pd->bcnt) == 8)
230   Вызывает WaitForSingleObject(pd->wevt, INFINITE)
231 Записывает в err значение waveOutWrite(pd->wo, hdr, sizeof(*hdr))
232 Если (err != MMSYSERR_NOERROR)
234   Вызывает cst_errmsg("Failed to write header %p: %x\n", hdr, err)
235   Вызывает cst_error()
237 Возвращает num_bytes
```

<a id="sym-331305"></a>

## audio_flush_wince

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/audio/au_wince.c, строка 240 · function

```
int audio_flush_wince(cst_audiodev * ad)
```

AST · строки 240–247

```
242 Объявляет — au_wince_pdata *pd = ad->platform_data;
244 Если (pd->bcnt > 0)
245   Вызывает WaitForSingleObject(pd->bevt, INFINITE)
246 Возвращает 0
```

<a id="sym-331306"></a>

## audio_drain_wince

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/audio/au_wince.c, строка 249 · function

```
int audio_drain_wince(cst_audiodev * ad)
```

AST · строки 249–260

```
251 Объявляет — au_wince_pdata *pd = ad->platform_data;
253 Записывает в pd->in_reset значение 1
254 Вызывает waveOutReset(pd->wo)
255 Записывает в pd->in_reset значение 0
256 Вызывает free_queue_empty(ad)
257 Если (pd->bcnt > 0)
258   Вызывает WaitForSingleObject(pd->bevt, INFINITE)
259 Возвращает 0
```

<a id="sym-331307"></a>

## play_wave_client

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/audio/auclient.c, строка 56 · function

```
int play_wave_client(cst_wave * w,const char * servername,int port,const char * encoding)
```

AST · строки 56–136

```
59 Объявляет — int audiofd,q,i,n,r;
60 Объявляет — int sample_width;
61 Объявляет — unsigned char bytes[CST_AUDIOBUFFSIZE];
62 Объявляет — short shorts[CST_AUDIOBUFFSIZE];
63 Объявляет — snd_header header;
65 Если (!w)
66   Возвращает CST_ERROR_FORMAT
68 Если ((audiofd = cst_socket_open(servername,port)) == 0)
69   Возвращает CST_ERROR_FORMAT
71 Записывает в header.magic значение (unsigned int)0x2e736e64
72 Записывает в header.hdr_size значение sizeof(header)
73 Если (cst_streq(encoding,"ulaw"))
75   Записывает в sample_width значение 1
76   Записывает в header.encoding значение 1
78 Иначе
78   Если (cst_streq(encoding,"uchar"))
80     Записывает в sample_width значение 1
81     Записывает в header.encoding значение 2
83   Иначе
85     Записывает в sample_width значение 2
86     Записывает в header.encoding значение 3
88 Записывает в header.data_size значение sample_width * w->num_samples * w->num_channels
89 Записывает в header.sample_rate значение w->sample_rate
90 Записывает в header.channels значение w->num_channels
91 Если (CST_LITTLE_ENDIAN)
93   Записывает в header.magic значение SWAPINT(header.magic)
94   Записывает в header.hdr_size значение SWAPINT(header.hdr_size)
95   Записывает в header.data_size значение SWAPINT(header.data_size)
96   Записывает в header.encoding значение SWAPINT(header.encoding)
97   Записывает в header.sample_rate значение SWAPINT(header.sample_rate)
98   Записывает в header.channels значение SWAPINT(header.channels)
101 Если (write(audiofd, &header, sizeof(header)) != sizeof(header))
103   Вызывает cst_errmsg("auclinet: failed to write header to server\n")
104   Возвращает CST_ERROR_FORMAT
107 Цикл — for (i=0; i < w->num_samples; i += r)
109   Если (w->num_samples > i+CST_AUDIOBUFFSIZE)
110     Записывает в n значение CST_AUDIOBUFFSIZE
111   Иначе
112     Записывает в n значение w->num_samples-i
113   Если (cst_streq(encoding,"ulaw"))
115     Цикл — for (q=0; q<n; q++)
116       Записывает в bytes[q] значение cst_short_to_ulaw(w->samples[i+q])
117     Записывает в r значение write(audiofd,bytes,n)
119   Иначе
121     Цикл — for (q=0; q<n; q++)
122       Если (CST_LITTLE_ENDIAN)
123         Записывает в shorts[q] значение SWAPSHORT(w->samples[i+q])
124       Иначе
125         Записывает в shorts[q] значение w->samples[i+q]
126     Записывает в r значение write(audiofd,shorts,n*2)
127     Обновляет r операцией /= с 2
129   Если (r <= 0)
130     Вызывает cst_errmsg("failed to write %d samples\n",n)
133 Вызывает cst_socket_close(audiofd)
135 Возвращает CST_OK_FORMAT
```

<a id="sym-331308"></a>

## audio_bps

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/audio/audio.c, строка 45 · function

```
int audio_bps(cst_audiofmt fmt)
```

AST · строки 45–56

```
47 Выбор ветви — switch (fmt)
49   Ветка CST_AUDIO_LINEAR16
50     Возвращает 2
51   Ветка CST_AUDIO_LINEAR8
52   Ветка CST_AUDIO_MULAW
53     Возвращает 1
55 Возвращает 0
```

<a id="sym-331309"></a>

## audio_open

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/audio/audio.c, строка 58 · function

```
cst_audiodev * audio_open(int sps,int channels,cst_audiofmt fmt)
```

AST · строки 58–74

```
60 Объявляет — cst_audiodev *ad;
61 Объявляет — int up, down;
63 Записывает в ad значение AUDIO_OPEN_NATIVE(sps, channels, fmt)
64 Если (ad == NULL)
65   Возвращает NULL
67 Записывает в down значение sps / 1000
68 Записывает в up значение ad->real_sps / 1000
70 Если (up != down)
71   Записывает в ad->rateconv значение new_rateconv(up, down, channels)
73 Возвращает ad
```

<a id="sym-331310"></a>

## audio_close

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/audio/audio.c, строка 76 · function

```
int audio_close(cst_audiodev * ad)
```

AST · строки 76–82

```
78 Если (ad->rateconv)
79   Вызывает delete_rateconv(ad->rateconv)
81 Возвращает AUDIO_CLOSE_NATIVE(ad)
```

<a id="sym-331311"></a>

## audio_write

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/audio/audio.c, строка 84 · function

```
int audio_write(cst_audiodev * ad,void * buff,int num_bytes)
```

AST с фрагментами · строки 84–209

```
86 Объявляет — void *abuf = buff, *nbuf = NULL;
87 Объявляет — int rv, i, real_num_bytes = num_bytes;
89 Если (ad->rateconv)
91   Объявляет — short *in, *out;
92   Объявляет — int insize, outsize, n;
94   Записывает в insize значение real_num_bytes / 2
95   Записывает в in значение (short *)buff
97   Записывает в outsize значение ad->rateconv->outsize
98   Записывает в nbuf значение out = cst_alloc(short, outsize)
99   Записывает в real_num_bytes значение outsize * 2
101   Цикл с условием — while ((n = cst_rateconv_in(ad->rateconv, in, insize)) > 0)
103     Обновляет in операцией += с n
104     Обновляет insize операцией -= с n
105     Цикл с условием — while ((n = cst_rateconv_out(ad->rateconv, out, outsize)) > 0)
107       Обновляет out операцией += с n
108       Обновляет outsize операцией -= с n
111   Обновляет real_num_bytes операцией -= с outsize * 2
112   Если (abuf != buff)
113     Вызывает cst_free(abuf)
114   Записывает в abuf значение nbuf
116 Если (ad->real_channels != ad->channels)
119   Если (ad->real_channels != 2 || ad->channels != 1)
121     Вызывает cst_errmsg("audio_write: unsupported channel mapping requested (%d => %d).\n", ad->channels, ad->real_channels)
124   Записывает в nbuf значение cst_alloc(char, real_num_bytes * ad->real_channels / ad->channels)
126   Если (audio_bps(ad->fmt) == 2)
128     Цикл — for (i = 0; i < real_num_bytes / 2; ++i)
130       Записывает в ((short *)nbuf)[i*2] значение ((short *)abuf)[i]
131       Записывает в ((short *)nbuf)[i*2+1] значение ((short *)abuf)[i]
134   Иначе
134     Если (audio_bps(ad->fmt) == 1)
136       Цикл — for (i = 0; i < real_num_bytes / 2; ++i)
138         Записывает в ((unsigned char *)nbuf)[i*2] значение ((unsigned char *)abuf)[i]
139         Записывает в ((unsigned char *)nbuf)[i*2+1] значение ((unsigned char *)abuf)[i]
142     Иначе
144       Вызывает cst_errmsg("audio_write: unknown format %d\n", ad->fmt)
145       Вызывает cst_free(nbuf)
146       Если (abuf != buff)
147         Вызывает cst_free(abuf)
148       Вызывает cst_error()
151   Если (abuf != buff)
152     Вызывает cst_free(abuf)
153   Записывает в abuf значение nbuf
154   Записывает в real_num_bytes значение real_num_bytes * ad->real_channels / ad->channels
156 Если (ad->real_fmt != ad->fmt)
158   Если (ad->real_fmt == CST_AUDIO_LINEAR16 && ad->fmt == CST_AUDIO_MULAW)
161     Записывает в nbuf значение cst_alloc(char, real_num_bytes * 2)
162     Цикл — for (i = 0; i < real_num_bytes; ++i)
163       Записывает в ((short *)nbuf)[i] значение cst_ulaw_to_short(((unsigned char *)abuf)[i])
164     Обновляет real_num_bytes операцией *= с 2
166   Иначе
166     Если (ad->real_fmt == CST_AUDIO_MULAW && ad->fmt == CST_AUDIO_LINEAR16)
169       Записывает в nbuf значение cst_alloc(char, real_num_bytes / 2)
170       Цикл — for (i = 0; i < real_num_bytes / 2; ++i)
171         Записывает в ((unsigned char *)nbuf)[i] значение cst_short_to_ulaw(((short *)abuf)[i])
172       Обновляет real_num_bytes операцией /= с 2
174     Иначе
174       Если (ad->real_fmt == CST_AUDIO_LINEAR8 && ad->fmt == CST_AUDIO_LINEAR16)
177         Записывает в nbuf значение cst_alloc(char, real_num_bytes / 2)
178         Цикл — for (i = 0; i < real_num_bytes / 2; ++i)
179           Записывает в ((unsigned char *)nbuf)[i] значение (((short *)abuf)[i] >> 8) + 128
180         Обновляет real_num_bytes операцией /= с 2
182       Иначе
184         Вызывает cst_errmsg("audio_write: unknown format conversion (%d => %d) requested.\n", ad->fmt, ad->real_fmt)
186         Вызывает cst_free(nbuf)
187         Если (abuf != buff)
188           Вызывает cst_free(abuf)
189         Вызывает cst_error()
191   Если (abuf != buff)
192     Вызывает cst_free(abuf)
193   Записывает в abuf значение nbuf
195 Если (ad->byteswap && audio_bps(ad->real_fmt) == 2)
196   Вызывает swap_bytes_short((short *)abuf, real_num_bytes/2)
198 Если (real_num_bytes)
199   Записывает в rv значение AUDIO_WRITE_NATIVE(ad,abuf,real_num_bytes)
200 Иначе
201   Записывает в rv значение 0
203 Если (abuf != buff)
204   Вызывает cst_free(abuf)
208 Возвращает (rv == real_num_bytes) ? num_bytes : 0
```

<a id="sym-331312"></a>

## audio_drain

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/audio/audio.c, строка 211 · function

```
int audio_drain(cst_audiodev * ad)
```

Возвращает результат AUDIO_DRAIN_NATIVE с аргументами ad. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 211–214

```
213 Возвращает AUDIO_DRAIN_NATIVE(ad)
```

<a id="sym-331313"></a>

## audio_flush

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/audio/audio.c, строка 216 · function

```
int audio_flush(cst_audiodev * ad)
```

Возвращает результат AUDIO_FLUSH_NATIVE с аргументами ad. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 216–219

```
218 Возвращает AUDIO_FLUSH_NATIVE(ad)
```

<a id="sym-331314"></a>

## play_wave

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/audio/audio.c, строка 221 · function

```
int play_wave(cst_wave * w)
```

AST · строки 221–254

```
223 Объявляет — cst_audiodev *ad;
224 Объявляет — int i,n,r;
225 Объявляет — int num_shorts;
227 Если (!w)
228   Возвращает CST_ERROR_FORMAT
230 Если ((ad = audio_open(w->sample_rate, w->num_channels, /* FIXME: should be able to determine this somehow */ CST_AUDIO_LINEAR16)) == NULL)
233   Возвращает CST_ERROR_FORMAT
235 Записывает в num_shorts значение w->num_samples*w->num_channels
236 Цикл — for (i=0; i < num_shorts; i += r/2)
238   Если (num_shorts > i+CST_AUDIOBUFFSIZE)
239     Записывает в n значение CST_AUDIOBUFFSIZE
240   Иначе
241     Записывает в n значение num_shorts-i
242   Записывает в r значение audio_write(ad,&w->samples[i],n*2)
243   Если (r <= 0)
245     Вызывает cst_errmsg("failed to write %d samples\n",n)
246     Выходит из ближайшего цикла или switch — break;
250 Вызывает audio_flush(ad)
251 Вызывает audio_close(ad)
253 Возвращает CST_OK_FORMAT
```

<a id="sym-331315"></a>

## play_wave_sync

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/audio/audio.c, строка 256 · function

```
int play_wave_sync(cst_wave * w,cst_relation * rel,int (* call_back)(cst_item *))
```

AST · строки 256–301

```
259 Объявляет — int q,i,n,r;
260 Объявляет — cst_audiodev *ad;
261 Объявляет — float r_pos;
262 Объявляет — cst_item *item;
264 Если (!w)
265   Возвращает CST_ERROR_FORMAT
267 Если ((ad = audio_open(w->sample_rate,w->num_channels, CST_AUDIO_LINEAR16)) == NULL)
269   Возвращает CST_ERROR_FORMAT
271 Записывает в q значение 0
272 Записывает в item значение relation_head(rel)
273 Записывает в r_pos значение w->sample_rate * 0
274 Цикл — for (i=0; i < w->num_samples; i += r/2)
276   Если (i >= r_pos)
278     Вызывает audio_flush(ad)
280     Если ((*call_back)(item) != CST_OK_FORMAT)
281       Выходит из ближайшего цикла или switch — break;
282     Записывает в item значение item_next(item)
283     Если (item)
284       Записывает в r_pos значение w->sample_rate * val_float(ffeature(item,"p.end"))
285     Иначе
286       Записывает в r_pos значение w->num_samples
288   Если (w->num_samples > i+CST_AUDIOBUFFSIZE)
289     Записывает в n значение CST_AUDIOBUFFSIZE
290   Иначе
291     Записывает в n значение w->num_samples-i
292   Записывает в r значение audio_write(ad,&w->samples[i],n*2)
293   Обновляет q операцией += с r
294   Если (r <= 0)
295     Вызывает cst_errmsg("failed to write %d samples\n",n)
298 Вызывает audio_close(ad)
300 Возвращает CST_OK_FORMAT
```

<a id="sym-331316"></a>

## play_wave_from_socket

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/audio/auserver.c, строка 60 · function

```
int play_wave_from_socket(snd_header * header,int audiostream)
```

AST · строки 60–138

```
64 Объявляет — int num_samples;
65 Объявляет — int sample_width;
66 Объявляет — cst_audiodev *audio_device;
67 Объявляет — int q,i,n,r;
68 Объявляет — unsigned char bytes[CST_AUDIOBUFFSIZE];
69 Объявляет — short shorts[CST_AUDIOBUFFSIZE];
70 Ветка препроцессора — #ifdef DEBUG
71   Объявляет — cst_file fff;
73   Записывает в fff значение cst_fopen("/tmp/awb.wav",CST_OPEN_WRITE|CST_OPEN_BINARY)
76 Если ((audio_device = audio_open(header->sample_rate,1, (header->encoding == CST_SND_SHORT) ? CST_AUDIO_LINEAR16 : CST_AUDIO_LINEAR8)) == NULL)
80   Вызывает cst_errmsg("play_wave_from_socket: can't open audio device\n")
81   Возвращает -1
84 Если (header->encoding == CST_SND_SHORT)
85   Записывает в sample_width значение 2
86 Иначе
87   Записывает в sample_width значение 1
89 Записывает в num_samples значение header->data_size / sample_width
91 Цикл — for (i=0; i < num_samples; i += r/2)
93   Если (num_samples > i+CST_AUDIOBUFFSIZE)
94     Записывает в n значение CST_AUDIOBUFFSIZE
95   Иначе
96     Записывает в n значение num_samples-i
97   Если (header->encoding == CST_SND_ULAW)
99     Записывает в r значение read(audiostream,bytes,n)
100     Цикл — for (q=0; q<r; q++)
101       Записывает в shorts[q] значение cst_ulaw_to_short(bytes[q])
102     Обновляет r операцией *= с 2
104   Иначе
106     Записывает в r значение read(audiostream,shorts,n*2)
107     Если (CST_LITTLE_ENDIAN)
108       Цикл — for (q=0; q<r/2; q++)
109         Записывает в shorts[q] значение SWAPSHORT(shorts[q])
112   Если (r <= 0)
114     Вызывает audio_close(audio_device)
115     Возвращает CST_ERROR_FORMAT
118   Цикл — for (q=r; q > 0; q-=n)
120     Записывает в n значение audio_write(audio_device,shorts,q)
121     Ветка препроцессора — #ifdef DEBUG
122       Вызывает cst_fwrite(fff,shorts,2,q)
124     Если (n <= 0)
126       Вызывает audio_close(audio_device)
127       Возвращает CST_ERROR_FORMAT
131 Вызывает audio_close(audio_device)
132 Ветка препроцессора — #ifdef DEBUG
133   Вызывает cst_fclose(fff)
136 Возвращает CST_OK_FORMAT
```

<a id="sym-331317"></a>

## auserver_process_client

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/audio/auserver.c, строка 140 · function

```
int auserver_process_client(int client_name,int fd)
```

AST · строки 140–180

```
143 Объявляет — snd_header header;
144 Объявляет — int r;
146 Вызывает printf("client %d connected, ",client_name)
147 Вызывает fflush(stdout)
149 Записывает в r значение read(fd,&header,sizeof(header))
150 Если (r != sizeof(header))
152   Вызывает cst_errmsg("socket: connection didn't give a header\n")
153   Возвращает -1
155 Если (CST_LITTLE_ENDIAN)
157   Записывает в header.magic значение SWAPINT(header.magic)
158   Записывает в header.hdr_size значение SWAPINT(header.hdr_size)
159   Записывает в header.data_size значение SWAPINT(header.data_size)
160   Записывает в header.encoding значение SWAPINT(header.encoding)
161   Записывает в header.sample_rate значение SWAPINT(header.sample_rate)
162   Записывает в header.channels значение SWAPINT(header.channels)
165 Если (header.magic != CST_SND_MAGIC)
167   Вызывает cst_errmsg("socket: client something other than snd waveform\n")
168   Возвращает -1
171 Вызывает printf("%d bytes at %d rate, ", header.data_size, header.sample_rate)
172 Вызывает fflush(stdout)
174 Если (play_wave_from_socket(&header,fd) == CST_OK_FORMAT)
175   Вызывает printf("successful\n")
176 Иначе
177   Вызывает printf("unsuccessful\n")
179 Возвращает 0
```

<a id="sym-331318"></a>

## auserver

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/audio/auserver.c, строка 182 · function

```
int auserver(int port)
```

Возвращает результат cst_socket_server с аргументами "audio",port,auserver_process_client. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 182–185

```
184 Возвращает cst_socket_server("audio",port,auserver_process_client)
```

<a id="sym-331319"></a>

## AUDIO_OPEN_NATIVE

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/audio/native_audio.h, строка 165 · prototype

```
cst_audiodev * AUDIO_OPEN_NATIVE(int sps,int channels,cst_audiofmt fmt)
```

Реализация для этой записи пока не установлена.

<a id="sym-331320"></a>

## AUDIO_CLOSE_NATIVE

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/audio/native_audio.h, строка 166 · prototype

```
int AUDIO_CLOSE_NATIVE(cst_audiodev * ad)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 81](symbols-0332.md#sym-331310)

<a id="sym-331321"></a>

## AUDIO_WRITE_NATIVE

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/audio/native_audio.h, строка 167 · prototype

```
int AUDIO_WRITE_NATIVE(cst_audiodev * ad,void * buff,int num_bytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-331322"></a>

## AUDIO_DRAIN_NATIVE

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/audio/native_audio.h, строка 168 · prototype

```
int AUDIO_DRAIN_NATIVE(cst_audiodev * ad)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 213](symbols-0332.md#sym-331312)

<a id="sym-331323"></a>

## AUDIO_FLUSH_NATIVE

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/audio/native_audio.h, строка 169 · prototype

```
int AUDIO_FLUSH_NATIVE(cst_audiodev * ad)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 218](symbols-0332.md#sym-331313)

<a id="sym-331324"></a>

## CST_VAL_REGISTER_TYPE

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_cg.c, строка 58 · prototype

```
CST_VAL_REGISTER_TYPE(cg_db,cst_cg_db)
```

[Одноимённые определения макроса](macros.md#macro-194)

<a id="sym-331325"></a>

## cg_make_params

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_cg.c, строка 61 · prototype

```
cst_utterance * cg_make_params(cst_utterance * utt)
```

[Разбор связанной реализации](symbols-0332.md#sym-331332)

<a id="sym-331326"></a>

## cg_predict_params

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_cg.c, строка 62 · prototype

```
cst_utterance * cg_predict_params(cst_utterance * utt)
```

[Разбор связанной реализации](symbols-0332.md#sym-331339)

<a id="sym-331327"></a>

## cg_resynth

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_cg.c, строка 63 · prototype

```
cst_utterance * cg_resynth(cst_utterance * utt)
```

[Разбор связанной реализации](symbols-0332.md#sym-331340)

<a id="sym-331328"></a>

## delete_cg_db

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_cg.c, строка 65 · function

```
void delete_cg_db(cst_cg_db * db)
```

AST · строки 65–159

```
67 Объявляет — int i,j;
69 Если (db->freeable == 0)
70   Завершает вызов без значения
74 Вызывает cst_free((void *)db->name)
76 Цикл — for (i=0; db->types && db->types[i]; i++)
77   Вызывает cst_free((void *)db->types[i])
78 Вызывает cst_free((void *)db->types)
80 Цикл — for (j=0; j<db->num_f0_models; j++)
82   Цикл — for (i=0; db->f0_trees[j] && db->f0_trees[j][i]; i++)
83     Вызывает delete_cart((cst_cart *)(void *)db->f0_trees[j][i])
84   Вызывает cst_free((void *)db->f0_trees[j])
86 Вызывает cst_free((void *)db->f0_trees)
88 Цикл — for (j=0; j<db->num_param_models; j++)
90   Цикл — for (i=0; db->param_trees[j] && db->param_trees[j][i]; i++)
91     Вызывает delete_cart((cst_cart *)(void *)db->param_trees[j][i])
92   Вызывает cst_free((void *)db->param_trees[j])
94 Вызывает cst_free((void *)db->param_trees)
96 Если (db->spamf0)
98   Вызывает delete_cart((cst_cart *)(void *)db->spamf0_accent_tree)
99   Вызывает delete_cart((cst_cart *)(void *)db->spamf0_phrase_tree)
100   Цикл — for (i=0; i< db->num_frames_spamf0_accent; i++)
101     Вызывает cst_free((void *)db->spamf0_accent_vectors[i])
102   Вызывает cst_free((void *)db->spamf0_accent_vectors)
105 Цикл — for (j=0; j<db->num_param_models; j++)
107   Цикл — for (i=0; i<db->num_frames[j]; i++)
108     Вызывает cst_free((void *)db->model_vectors[j][i])
109   Вызывает cst_free((void *)db->model_vectors[j])
112 Вызывает cst_free((void *)db->model_min)
113 Вызывает cst_free((void *)db->model_range)
115 Если (db->model_shape != CST_CG_MODEL_SHAPE_BASE_MINRANGE)
117   Цикл — for (j = 0; j<db->num_param_models; j++)
119     Цикл — for (i=0; i<db->num_channels[j]; i++)
120       Вызывает cst_free((void *)db->qtable[j][i])
121     Вызывает cst_free((void *)db->qtable[j])
124 Вызывает cst_free((void *)db->qtable)
127 Вызывает cst_free(db->num_channels)
128 Вызывает cst_free(db->num_frames)
129 Вызывает cst_free((void *)db->model_vectors)
131 Цикл — for (j = 0; j<db->num_dur_models; j++)
133   Цикл — for (i=0; db->dur_stats[j] && db->dur_stats[j][i]; i++)
135     Вызывает cst_free((void *)db->dur_stats[j][i]->phone)
136     Вызывает cst_free((void *)db->dur_stats[j][i])
138   Вызывает cst_free((void *)db->dur_stats[j])
139   Вызывает delete_cart((cst_cart *)(void *)db->dur_cart[j])
141 Вызывает cst_free((void *)db->dur_stats)
142 Вызывает cst_free((void *)db->dur_cart)
144 Цикл — for (i=0; db->phone_states && db->phone_states[i]; i++)
146   Цикл — for (j=0; db->phone_states[i][j]; j++)
147     Вызывает cst_free((void *)db->phone_states[i][j])
148   Вызывает cst_free((void *)db->phone_states[i])
150 Вызывает cst_free((void *)db->phone_states)
152 Вызывает cst_free((void *)db->dynwin)
154 Цикл — for (i=0; i<db->ME_num; i++)
155   Вызывает cst_free((void *)db->me_h[i])
156 Вызывает cst_free((void *)db->me_h)
158 Вызывает cst_free((void *)db)
```

<a id="sym-331329"></a>

## cg_synth

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_cg.c, строка 162 · function

```
cst_utterance * cg_synth(cst_utterance * utt)
```

AST · строки 162–177

```
164 Объявляет — cst_cg_db *cg_db;
165 Записывает в cg_db значение val_cg_db(utt_feat_val(utt,"cg_db"))
167 Вызывает cg_make_hmmstates(utt)
168 Вызывает cg_make_params(utt)
169 Вызывает cg_predict_params(utt)
170 Если (cg_db->spamf0)
172   Вызывает cst_spamf0(utt)
174 Вызывает cg_resynth(utt)
176 Возвращает utt
```

<a id="sym-331330"></a>

## cg_state_duration

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_cg.c, строка 179 · function

```
float cg_state_duration(cst_item * s,cst_cg_db * cg_db)
```

AST · строки 179–209

```
181 Объявляет — float zdur, dur;
182 Объявляет — const char *n;
183 Объявляет — int i, x, dm;
185 Цикл — for (dm=0,zdur=0.0; dm < cg_db->num_dur_models; dm++)
186   Обновляет zdur операцией += с val_float(cart_interpret(s,cg_db->dur_cart[dm]))
187 Обновляет zdur операцией /= с dm
188 Записывает в n значение item_feat_string(s,"name")
193 Цикл — for (x=i=0; cg_db->dur_stats[0][i]; i++)
195   Если (cst_streq(cg_db->dur_stats[0][i]->phone,n))
197     Записывает в x значение i
198     Выходит из ближайшего цикла или switch — break;
201 Если (!cg_db->dur_stats[0][i])
202   Записывает в x значение 0
204 Записывает в dur значение (zdur*cg_db->dur_stats[0][x]->stddev)+cg_db->dur_stats[0][x]->mean
208 Возвращает dur
```

<a id="sym-331331"></a>

## cg_make_hmmstates

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_cg.c, строка 211 · function

```
cst_utterance * cg_make_hmmstates(cst_utterance * utt)
```

AST · строки 211–243

```
214 Объявляет — cst_cg_db *cg_db;
215 Объявляет — cst_relation *hmmstate, *segstate;
216 Объявляет — cst_item *seg, *s, *ss;
217 Объявляет — const char *segname;
218 Объявляет — int sp,p;
220 Записывает в cg_db значение val_cg_db(utt_feat_val(utt,"cg_db"))
221 Записывает в hmmstate значение utt_relation_create(utt,"HMMstate")
222 Записывает в segstate значение utt_relation_create(utt,"segstate")
224 Цикл — for (seg = utt_rel_head(utt,"Segment"); seg; seg=item_next(seg))
226   Записывает в ss значение relation_append(segstate,seg)
227   Записывает в segname значение item_feat_string(seg,"name")
228   Цикл — for (p=0; cg_db->phone_states[p]; p++)
229     Если (cst_streq(segname,cg_db->phone_states[p][0]))
230       Выходит из ближайшего цикла или switch — break;
231   Если (cg_db->phone_states[p] == NULL)
232     Записывает в p значение 0
233   Цикл — for (sp=1; cg_db->phone_states[p][sp]; sp++)
235     Записывает в s значение relation_append(hmmstate,NULL)
236     Вызывает item_add_daughter(ss,s)
237     Вызывает item_set_string(s,"name",cg_db->phone_states[p][sp])
238     Вызывает item_set_int(s,"statepos",sp)
242 Возвращает utt
```

<a id="sym-331332"></a>

## cg_make_params

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_cg.c, строка 245 · function

```
cst_utterance * cg_make_params(cst_utterance * utt)
```

AST · строки 245–293

```
249 Объявляет — cst_cg_db *cg_db;
250 Объявляет — cst_relation *mcep, *mcep_link;
251 Объявляет — cst_item *s, *mcep_parent, *mcep_frame;
252 Объявляет — int num_frames;
253 Объявляет — float start, end;
254 Объявляет — float dur_stretch, tok_stretch, rdur;
256 Записывает в cg_db значение val_cg_db(utt_feat_val(utt,"cg_db"))
257 Записывает в mcep значение utt_relation_create(utt,"mcep")
258 Записывает в mcep_link значение utt_relation_create(utt,"mcep_link")
259 Записывает в end значение 0.0
260 Записывает в num_frames значение 0
261 Записывает в dur_stretch значение get_param_float(utt->features,"duration_stretch", 1.0)
263 Цикл — for (s = utt_rel_head(utt,"HMMstate"); s; s=item_next(s))
265   Записывает в start значение end
266   Записывает в tok_stretch значение ffeature_float(s,"R:segstate.parent.R:SylStructure.parent.parent.R:Token.parent.local_duration_stretch")
267   Если (tok_stretch == 0)
268     Записывает в tok_stretch значение 1.0
269   Записывает в rdur значение tok_stretch*dur_stretch*cg_state_duration(s,cg_db)
271   Если (rdur < cg_db->frame_advance)
272     Записывает в end значение start + cg_db->frame_advance
273   Иначе
274     Записывает в end значение start + rdur
275   Вызывает item_set_float(s,"end",end)
276   Записывает в mcep_parent значение relation_append(mcep_link, s)
277   Цикл — for ( ; (num_frames * cg_db->frame_advance) <= end; num_frames++ )
279     Записывает в mcep_frame значение relation_append(mcep,NULL)
280     Вызывает item_add_daughter(mcep_parent,mcep_frame)
281     Вызывает item_set_int(mcep_frame,"frame_number",num_frames)
282     Вызывает item_set(mcep_frame,"name",item_feat(mcep_parent,"name"))
287 Цикл — for (s = utt_rel_head(utt,"Segment"); s; s=item_next(s))
288   Вызывает item_set(s,"end",ffeature(s,"R:segstate.daughtern.end"))
290 Вызывает utt_set_feat_int(utt,"param_track_num_frames",num_frames)
292 Возвращает utt
```

<a id="sym-331333"></a>

## voiced_frame

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_cg.c, строка 296 · function

```
int voiced_frame(cst_item * m)
```

AST · строки 296–309

```
298 Объявляет — const char *ph_vc;
299 Объявляет — const char *ph_cvox;
301 Записывает в ph_vc значение ffeature_string(m,"R:mcep_link.parent.R:segstate.parent.ph_vc")
302 Записывает в ph_cvox значение ffeature_string(m,"R:mcep_link.parent.R:segstate.parent.ph_cvox")
304 Если (cst_streq("-",ph_vc) && cst_streq("-",ph_cvox))
306   Возвращает 0
307 Иначе
308   Возвращает 1
```

<a id="sym-331334"></a>

## voiced_frame

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_cg.c, строка 312 · function

```
int voiced_frame(cst_item * m)
```

AST · строки 312–329

```
314 Объявляет — const char *ph_vc;
315 Объявляет — const char *ph_name;
317 Записывает в ph_vc значение ffeature_string(m,"R:mcep_link.parent.R:segstate.parent.ph_vc")
318 Записывает в ph_name значение ffeature_string(m,"R:mcep_link.parent.R:segstate.parent.name")
320 Если (cst_streq(ph_name,"pau"))
321   Возвращает 0
322 Иначе
322   Если (cst_streq("+",ph_vc))
323     Возвращает 1
324   Иначе
324     Если (item_feat_float(m,"voicing") > 0.5)
326       Возвращает 1
327     Иначе
328       Возвращает 0
```

<a id="sym-331335"></a>

## catmull_rom_spline

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_cg.c, строка 331 · function

```
float catmull_rom_spline(float p,float p0,float p1,float p2,float p3)
```

AST · строки 331–350

```
334 Объявляет — float q;
336 Записывает в q значение ( 0.5 * ( ( 2.0 * p1 ) + ( p * (-p0 + p2) ) + ( (p*p) * (((2.0 * p0) - (5.0 * p1)) + ((4.0 * p2) - p3))) + ( (p*p*p) * (-p0 + ((3.0 * p1) - (3.0 * p2)) + p3))))
349 Возвращает q
```

<a id="sym-331336"></a>

## cg_F0_interpolate_spline

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_cg.c, строка 352 · function

```
void cg_F0_interpolate_spline(cst_utterance * utt,cst_track * param_track)
```

AST · строки 352–409

```
355 Объявляет — float start_f0, mid_f0, end_f0;
356 Объявляет — int start_index, end_index, mid_index;
357 Объявляет — int nsi, nei, nmi;
358 Объявляет — float nmid_f0, pmid_f0;
359 Объявляет — cst_item *syl;
360 Объявляет — int i;
361 Объявляет — float m;
363 Записывает в start_f0 значение mid_f0 = end_f0 = -1.0
365 Цикл — for (syl=utt_rel_head(utt,"Syllable"); syl; syl=item_next(syl))
367   Записывает в start_index значение ffeature_int(syl,"R:SylStructure.daughter1.R:segstate.daughter1.R:mcep_link.daughter1.frame_number")
368   Записывает в end_index значение ffeature_int(syl,"R:SylStructure.daughtern.R:segstate.daughtern.R:mcep_link.daughtern.frame_number")
369   Записывает в mid_index значение (int)((start_index + end_index)/2.0)
370   Если (end_index <= start_index)
371     Переходит к следующей итерации — continue;
373   Записывает в start_f0 значение param_track->frames[start_index][0]
374   Если (end_f0 > 0.0)
375     Записывает в start_f0 значение end_f0
376   Если (mid_f0 < 0.0)
377     Записывает в pmid_f0 значение start_f0
378   Иначе
379     Записывает в pmid_f0 значение mid_f0
380   Записывает в mid_f0 значение param_track->frames[mid_index][0]
381   Если (item_next(syl))
382     Записывает в end_f0 значение (param_track->frames[end_index-1][0]+ param_track->frames[end_index][0])/2.0
384   Иначе
385     Записывает в end_f0 значение param_track->frames[end_index-1][0]
386   Записывает в nmid_f0 значение end_f0
388   Если (item_next(syl))
390     Записывает в nsi значение ffeature_int(syl,"n.R:SylStructure.daughter1.R:segstate.daughter1.R:mcep_link.daughter1.frame_number")
391     Записывает в nei значение ffeature_int(syl,"n.R:SylStructure.daughtern.R:segstate.daughtern.R:mcep_link.daughtern.frame_number")
392     Записывает в nmi значение (int)((nsi + nei)/2.0)
393     Записывает в nmid_f0 значение param_track->frames[nmi][0]
396   Записывает в m значение 1.0 / (mid_index - start_index)
397   Цикл — for (i=0; ((start_index+i)<mid_index); i++)
398     Записывает в param_track->frames[start_index+i][0] значение catmull_rom_spline(i*m,pmid_f0,start_f0,mid_f0,end_f0)
402   Записывает в m значение 1.0 / (end_index - mid_index)
403   Цикл — for (i=0; ((mid_index+i)<end_index); i++)
404     Записывает в param_track->frames[mid_index+i][0] значение catmull_rom_spline(i*m,start_f0,mid_f0,end_f0,nmid_f0)
408 Завершает вызов без значения
```

<a id="sym-331337"></a>

## cg_smooth_F0

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_cg.c, строка 441 · function

```
void cg_smooth_F0(cst_utterance * utt,cst_cg_db * cg_db,cst_track * param_track)
```

AST · строки 441–506

```
446 Объявляет — cst_item *mcep;
447 Объявляет — int i;
448 Объявляет — float base_mean, base_stddev;
452 Вызывает cg_F0_interpolate_spline(utt,param_track)
454 Записывает в base_mean значение get_param_float(utt->features,"int_f0_target_mean", cg_db->f0_mean)
455 Обновляет base_mean операцией *= с get_param_float(utt->features,"f0_shift", 1.0)
456 Записывает в base_stddev значение get_param_float(utt->features,"int_f0_target_stddev", cg_db->f0_stddev)
458 Ветка препроцессора — #if 0
459   Объявляет — FILE *ftt;
459   Объявляет — int ii;
460   Записывает в ftt значение cst_fopen("awb.f0",CST_OPEN_WRITE)
461   Вызывает printf("awb_debug saving F0\n")
462   Цикл — for (ii=0; ii<param_track->num_frames; ii++)
463     Вызывает cst_fprintf(ftt,"%f %f\n",param_track->frames[ii][0], param_track->frames[ii][param_track->num_channels-2])
465   Вызывает cst_fclose(ftt)
468 Цикл — for (i=0,mcep=utt_rel_head(utt,"mcep"); mcep; i++,mcep=item_next(mcep))
470   Если (voiced_frame(mcep))
472     Объявляет — float mean = base_mean;
473     Объявляет — float stddev = base_stddev;
474     Объявляет — float local_f0_mean = ffeature_float(mcep, "R:mcep_link.parent.R:segstate.parent.R:SylStructure.parent.parent.R:Token.parent.local_f0_mean" );
478     Если (local_f0_mean != 0.0)
480       Записывает в mean значение local_f0_mean
482     Объявляет — float local_f0_range = ffeature_float(mcep, "R:mcep_link.parent.R:segstate.parent.R:SylStructure.parent.parent.R:Token.parent.local_f0_range" );
486     Если (local_f0_range > 0.0)
489       Записывает в stddev значение local_f0_range - 1.0
492     Записывает в param_track->frames[i][0] значение (((param_track->frames[i][0]-cg_db->f0_mean)/cg_db->f0_stddev) *stddev)+mean
496     Если (param_track->frames[i][0] < 50)
497       Записывает в param_track->frames[i][0] значение 50
498     Если (param_track->frames[i][0] > 700)
499       Записывает в param_track->frames[i][0] значение 700
501   Иначе
502     Записывает в param_track->frames[i][0] значение 0.0
505 Завершает вызов без значения
```

<a id="sym-331338"></a>

## unpack_model_vector

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_cg.c, строка 508 · function

```
int unpack_model_vector(cst_cg_db * cg_db,int pm,int f,float * v)
```

AST · строки 508–582

```
511 Объявляет — int i,j;
513 Если (cg_db->model_shape == CST_CG_MODEL_SHAPE_QUANTIZED_PARAMS)
515   Цикл — for (i=0; i<cg_db->num_channels[pm]/2; i++)
517     Записывает в v[i*2] значение cg_db->qtable[pm][i*2][cg_db->model_vectors[pm][f][i]/256]
518     Записывает в v[(i*2)+1] значение cg_db->qtable[pm][(i*2)+1][cg_db->model_vectors[pm][f][i]%256]
521   Ветка препроцессора — #if 0
522     Вызывает printf("awb_debug %d\n",f)
523     Цикл — for (i=0; i<cg_db->num_channels[pm]; i++)
524       Вызывает printf("%f ",v[i])
525     Вызывает printf("\n")
526     Цикл — for (i=0; i<cg_db->num_channels[pm]/2; i++)
527       Вызывает printf("%d %d ",cg_db->model_vectors[pm][f][i]/256, cg_db->model_vectors[pm][f][i]%256)
529     Вызывает printf("\n")
531   Возвращает 0
533 Если (cg_db->model_shape == CST_CG_MODEL_SHAPE_QUANTIZED_PARAMS_41)
535   Записывает в j значение 1
536   Цикл — for (i=0; i<25; i++,j++) /* mcep static mean/stddev */
538     Записывает в v[j*2] значение cg_db->qtable[pm][j*2][cg_db->model_vectors[pm][f][i]/256]
539     Записывает в v[(j*2)+1] значение cg_db->qtable[pm][(j*2)+1][cg_db->model_vectors[pm][f][i]%256]
542   Цикл — for (i=25; i<25+12; i+=1,j+=2) /* mcep deltas no mean/stddev */
544     Записывает в v[(j*2)+1] значение cg_db->qtable[pm][(j*2)+1][cg_db->model_vectors[pm][f][i]/256]
545     Записывает в v[(j*2)+3] значение cg_db->qtable[pm][(j*2)+3][cg_db->model_vectors[pm][f][i]%256]
549   Записывает в v[(j*2)+1] значение cg_db->qtable[pm][(j*2)+1][cg_db->model_vectors[pm][f][i]/256]
550   Записывает в v[(j*2)+2] значение cg_db->qtable[pm][(j*2)+2][cg_db->model_vectors[pm][f][i]%256]
551   Операция — i++
551   Обновляет j операцией += с 2
553   Записывает в v[(j*2)] значение cg_db->qtable[pm][j*2][cg_db->model_vectors[pm][f][i]/256]
554   Записывает в v[(j*2)+2] значение cg_db->qtable[pm][(j*2)+2][cg_db->model_vectors[pm][f][i]%256]
555   Операция — i++
555   Обновляет j операцией += с 2
557   Записывает в v[(j*2)] значение cg_db->qtable[pm][j*2][cg_db->model_vectors[pm][f][i]/256]
558   Записывает в v[(j*2)+2] значение cg_db->qtable[pm][(j*2)+2][cg_db->model_vectors[pm][f][i]%256]
559   Операция — i++
559   Обновляет j операцией += с 2
561   Записывает в v[(j*2)] значение cg_db->qtable[pm][j*2][cg_db->model_vectors[pm][f][i]/256]
562   Записывает в v[(j*2)+1] значение cg_db->qtable[pm][(j*2)+1][cg_db->model_vectors[pm][f][i]%256]
563   Ветка препроцессора — #if 0
564     Вызывает printf("awb_debug pm %d frame %d\n",pm,f)
565     Цикл — for (i=0; i<cg_db->num_channels[pm]; i++)
566       Вызывает printf("%f ",v[i])
567     Вызывает printf("\n")
569   Возвращает 0
572 Иначе
574   Цикл — for (i=0; i<cg_db->num_channels[pm]; i++)
576     Записывает в v[i] значение cg_db->model_min[i]+ ((float)((cg_db->model_vectors[pm][f][i])/ 65535.0)*cg_db->model_range[i])
580   Возвращает 0
```

<a id="sym-331339"></a>

## cg_predict_params

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_cg.c, строка 584 · function

```
cst_utterance * cg_predict_params(cst_utterance * utt)
```

AST с фрагментами · строки 584–701

```
586 Объявляет — cst_cg_db *cg_db;
587 Объявляет — cst_track *param_track;
588 Объявляет — cst_track *str_track = NULL;
589 Объявляет — cst_item *mcep;
590 Объявляет — const cst_cart *mcep_tree, *f0_tree;
591 Объявляет — int i,j,f,p,o,pm;
592 Объявляет — const char *mname;
593 Объявляет — float *unpacked_vector;
594 Объявляет — float f0_val, f0_bit;
595 Объявляет — float local_gain, voicing;
596 Объявляет — int fff;
597 Объявляет — int extra_feats = 0;
599 Записывает в cg_db значение val_cg_db(utt_feat_val(utt,"cg_db"))
600 Записывает в param_track значение new_track()
601 Если (cg_db->do_mlpg)
602   Записывает в fff значение 1
603 Иначе
604   Записывает в fff значение 2
606 Записывает в extra_feats значение 1
607 Если (cg_db->mixed_excitation)
609   Обновляет extra_feats операцией += с 5
610   Записывает в str_track значение new_track()
611   Вызывает cst_track_resize(str_track, utt_feat_int(utt,"param_track_num_frames"), 5)
616 Вызывает cst_track_resize(param_track, utt_feat_int(utt,"param_track_num_frames"), (cg_db->num_channels[0]/fff)- (2 * extra_feats))
620 Записывает в unpacked_vector значение cst_alloc(float,cg_db->num_channels[0])
621 Записывает в f значение 0
622 Цикл — for (i=0,mcep=utt_rel_head(utt,"mcep"); mcep; i++,mcep=item_next(mcep))
624   Записывает в mname значение item_feat_string(mcep,"name")
625   Записывает в local_gain значение ffeature_float(mcep,"R:mcep_link.parent.R:segstate.parent.R:SylStructure.parent.parent.R:Token.parent.local_gain")
626   Если (local_gain == 0.0)
626     Записывает в local_gain значение 1.0
627   Цикл — for (p=0; cg_db->types[p]; p++)
628     Если (cst_streq(mname,cg_db->types[p]))
629       Выходит из ближайшего цикла или switch — break;
630   Если (cg_db->types[p] == NULL)
631     Записывает в p значение 0
634   Цикл — for (f0_val=pm=0; pm<cg_db->num_f0_models; pm++)
636     Записывает в f0_tree значение cg_db->f0_trees[pm][p]
637     Записывает в f0_bit значение val_float(cart_interpret(mcep,f0_tree))
638     Обновляет f0_val операцией += с f0_bit
640   Записывает в param_track->frames[i][0] значение f0_val/cg_db->num_f0_models
641   Если (param_track->frames[i][0] < 50.0)
642     Записывает в param_track->frames[i][0] значение 0.0
647   Записывает в voicing значение 0.0
648   Цикл — for (pm=0; pm<cg_db->num_param_models; pm++)
650     Записывает в mcep_tree значение cg_db->param_trees[pm][p]
651     Записывает в f значение val_int(cart_interpret(mcep,mcep_tree))
654     Вызывает item_set_int(mcep,"clustergen_param_frame",f)
657     Вызывает unpack_model_vector(cg_db,pm,f,unpacked_vector)
661     Цикл — for (j=2; j<param_track->num_channels; j++)
663       Если (pm == 0)
663         Записывает в param_track->frames[i][j] значение 0.0
664       Обновляет param_track->frames[i][j] операцией += с unpacked_vector[j*fff]/ (float)cg_db->num_param_models
669     Если (cg_db->mixed_excitation)
671       Записывает в o значение j
672       Цикл — for (j=0; j<5; j++)
674         Если (pm == 0)
674           Записывает в str_track->frames[i][j] значение 0.0
675         Обновляет str_track->frames[i][j] операцией += с unpacked_vector[(o+(2*j))*fff] / (float)cg_db->num_param_models
682     Обновляет voicing операцией /= с (float)(pm+1)
683     Обновляет voicing операцией += с unpacked_vector[cg_db->num_channels[pm]-2] / (float)(pm+1)
686   Вызывает item_set_float(mcep,"voicing",voicing)
688   Обновляет param_track->frames[i][2] операцией *= с local_gain
690   Записывает в param_track->times[i] значение i * cg_db->frame_advance
693 Вызывает cst_free(unpacked_vector)
694 Вызывает cg_smooth_F0(utt,cg_db,param_track)
696 Вызывает utt_set_feat(utt,"param_track",track_val(param_track))
697 Если (cg_db->mixed_excitation)
698   Вызывает utt_set_feat(utt,"str_track",track_val(str_track))
700 Возвращает utt
```

<a id="sym-331340"></a>

## cg_resynth

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_cg.c, строка 703 · function

```
cst_utterance * cg_resynth(cst_utterance * utt)
```

AST с фрагментами · строки 703–762

```
705 Объявляет — cst_cg_db *cg_db;
706 Объявляет — cst_wave *w;
707 Объявляет — cst_track *param_track;
708 Объявляет — cst_track *str_track = NULL;
709 Объявляет — cst_track *smoothed_track;
710 Объявляет — const cst_val *streaming_info_val;
711 Объявляет — cst_audio_streaming_info *asi = NULL;
712 Объявляет — int mlsa_speed_param = 0;
714 Записывает в streaming_info_val значение get_param_val(utt->features,"streaming_info",NULL)
715 Если (streaming_info_val)
717   Записывает в asi значение val_audio_streaming_info(streaming_info_val)
718   Записывает в asi->utt значение utt
724 Записывает в mlsa_speed_param значение get_param_int(utt->features,"mlsa_speed_param",0)
726 Записывает в cg_db значение val_cg_db(utt_feat_val(utt,"cg_db"))
727 Записывает в param_track значение val_track(utt_feat_val(utt,"param_track"))
728 Если (cg_db->mixed_excitation)
729   Записывает в str_track значение val_track(utt_feat_val(utt,"str_track"))
731 Если (cg_db->do_mlpg)
733   Записывает в smoothed_track значение mlpg(param_track, cg_db)
734   Записывает в w значение mlsa_resynthesis(smoothed_track,str_track,cg_db, asi,mlsa_speed_param)
736   Вызывает delete_track(smoothed_track)
738 Иначе
739   Записывает в w значение mlsa_resynthesis(param_track,str_track,cg_db, asi,mlsa_speed_param)
742 Если (w == NULL)
745   Вызывает utt_set_feat_int(utt,"Interrupted",1)
746   Записывает в w значение new_wave()
749 Ветка препроцессора — #if 0
751   Цикл — for (i=0,tok=utt_rel_head(utt,"Token"); tok; i++,tok=item_next(tok))
753     Если (item_feat_present(tok,"local_gain"))
754       Записывает в local_gain значение item_feat_float(tokget_param_fffeature_float(tok,"R:mcep_link.parent.R:segstate.parent.R:SylStructure.parent.parent.R:Token.parent.local_gain")
759 Вызывает utt_set_wave(utt,w)
761 Возвращает utt
```

<a id="sym-331341"></a>

## cst_cg_write_header

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_cg_dump_voice.c, строка 48 · function

```
void cst_cg_write_header(cst_file fd)
```

AST · строки 48–55

```
50 Объявляет — const char *header = cg_voice_header_string;
52 Вызывает cst_fwrite(fd,header,1,cst_strlen(header)+1)
53 Вызывает cst_fwrite(fd,&cst_endian_loc,sizeof(int),1)
```

<a id="sym-331342"></a>

## cst_cg_write_padded

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_cg_dump_voice.c, строка 57 · function

```
void cst_cg_write_padded(cst_file fd,const void * data,int numbytes)
```

AST · строки 57–62

```
60 Вызывает cst_fwrite(fd, &numbytes, sizeof(int), 1)
61 Вызывает cst_fwrite(fd, data, 1, numbytes)
```

<a id="sym-331343"></a>

## cst_cg_write_db_types

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_cg_dump_voice.c, строка 65 · function

```
void cst_cg_write_db_types(cst_file fd,const cst_cg_db * db)
```

AST · строки 65–77

```
67 Объявляет — int i,n;
69 Записывает в n значение 0
70 Цикл с условием — while(db->types[n])
71   Операция — n++
73 Вызывает cst_fwrite(fd, &n,sizeof(int),1)
75 Цикл — for (i=0; i<n; i++)
76   Вызывает cst_cg_write_padded(fd, (void*)(db->types[i]), strlen(db->types[i])+1)
```

<a id="sym-331344"></a>

## cst_cg_write_tree_nodes

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_cg_dump_voice.c, строка 80 · function

```
void cst_cg_write_tree_nodes(cst_file fd,const cst_cart_node * nodes)
```

AST · строки 80–117

```
82 Объявляет — int num_nodes, i;
83 Объявляет — int an_int;
84 Объявляет — float a_float;
86 Записывает в num_nodes значение 0
87 Цикл с условием — while(nodes[num_nodes].val != 0)
88   Операция — num_nodes++
90 Вызывает cst_fwrite(fd, &num_nodes,sizeof(int),1)
91 Цикл — for (i=0; i<num_nodes; i++)
93   Вызывает cst_fwrite(fd, &nodes[i].feat,sizeof(char),1)
94   Вызывает cst_fwrite(fd, &nodes[i].op,sizeof(char),1)
95   Вызывает cst_fwrite(fd, &nodes[i].no_node,sizeof(short),1)
96   Вызывает cst_fwrite(fd, &nodes[i].val->c.a.type,sizeof(short),1)
97   Если (nodes[i].val->c.a.type == CST_VAL_TYPE_STRING)
99     Вызывает cst_cg_write_padded(fd, nodes[i].val->c.a.v.vval, cst_strlen(nodes[i].val->c.a.v.vval)+1)
102   Иначе
102     Если (nodes[i].val->c.a.type == CST_VAL_TYPE_INT)
104       Записывает в an_int значение nodes[i].val->c.a.v.ival
105       Вызывает cst_fwrite(fd, &an_int,sizeof(int),1)
107     Иначе
107       Если (nodes[i].val->c.a.type == CST_VAL_TYPE_FLOAT)
109         Записывает в a_float значение nodes[i].val->c.a.v.fval
110         Вызывает cst_fwrite(fd, &a_float,sizeof(float),1)
112       Иначе
114         Вызывает cst_fwrite(fd, &nodes[i].val->c.a.v.ival,sizeof(int),1)
```

<a id="sym-331345"></a>

## cst_cg_write_tree_feats

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_cg_dump_voice.c, строка 120 · function

```
void cst_cg_write_tree_feats(cst_file fd,const char * const * feats)
```

AST · строки 120–130

```
122 Объявляет — int i;
124 Записывает в i значение 0
125 Цикл с условием — while(feats[i])
125   Операция — i++
126 Вызывает cst_fwrite(fd, &i,sizeof(int),1)
128 Цикл — for (i=0; feats[i]; i++)
129   Вызывает cst_cg_write_padded(fd, (void*)(feats[i]), strlen(feats[i])+1)
```

<a id="sym-331346"></a>

## cst_cg_write_tree

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_cg_dump_voice.c, строка 133 · function

```
void cst_cg_write_tree(cst_file fd,const cst_cart * tree)
```

AST · строки 133–137

```
135 Вызывает cst_cg_write_tree_nodes(fd, tree->rule_table)
136 Вызывает cst_cg_write_tree_feats(fd, tree->feat_table)
```

<a id="sym-331347"></a>

## cst_cg_write_tree_array

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_cg_dump_voice.c, строка 140 · function

```
void cst_cg_write_tree_array(cst_file fd,const cst_cart * const * trees)
```

AST · строки 140–149

```
142 Объявляет — int i=0;
144 Цикл с условием — while(trees && trees[i])
144   Операция — i++
145 Вызывает cst_fwrite(fd, &i,sizeof(int),1)
147 Цикл — for (i=0; trees && trees[i]; i++)
148   Вызывает cst_cg_write_tree(fd, trees[i])
```

<a id="sym-331348"></a>

## cst_cg_write_array

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_cg_dump_voice.c, строка 152 · function

```
void cst_cg_write_array(cst_file fd,const void * data,int bytesize)
```

Передаёт управление cst_cg_write_padded с аргументами fd, data, bytesize. Сам вызов записан как отдельная инструкция.

AST · строки 152–155

```
154 Вызывает cst_cg_write_padded(fd, data, bytesize)
```

<a id="sym-331349"></a>

## cst_cg_write_2d_array_short

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_cg_dump_voice.c, строка 159 · function

```
void cst_cg_write_2d_array_short(cst_file fd,const unsigned short ** data,int rows,int cols)
```

AST · строки 159–170

```
163 Объявляет — int i;
164 Объявляет — int columnsize = cols*sizeof(unsigned short);
166 Вызывает cst_fwrite(fd, &rows, sizeof(int),1)
168 Цикл — for(i=0;i<rows;i++)
169   Вызывает cst_cg_write_array(fd, data[i], columnsize)
```

<a id="sym-331350"></a>

## cst_cg_write_2d_array_float

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_cg_dump_voice.c, строка 172 · function

```
void cst_cg_write_2d_array_float(cst_file fd,const float * const * data,int rows,int cols)
```

AST · строки 172–183

```
176 Объявляет — int i;
177 Объявляет — int columnsize = cols*sizeof(float);
179 Вызывает cst_fwrite(fd, &rows, sizeof(int),1)
181 Цикл — for(i=0;i<rows;i++)
182   Вызывает cst_cg_write_array(fd, data[i], columnsize)
```

<a id="sym-331351"></a>

## cst_cg_write_2d_array_double

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_cg_dump_voice.c, строка 185 · function

```
void cst_cg_write_2d_array_double(cst_file fd,const double * const * data,int rows,int cols)
```

AST · строки 185–196

```
189 Объявляет — int i;
190 Объявляет — int columnsize = cols*sizeof(double);
192 Вызывает cst_fwrite(fd, &rows, sizeof(int),1)
194 Цикл — for(i=0;i<rows;i++)
195   Вызывает cst_cg_write_array(fd, data[i], columnsize)
```

<a id="sym-331352"></a>

## cst_cg_write_dur_stats

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_cg_dump_voice.c, строка 199 · function

```
void cst_cg_write_dur_stats(cst_file fd,const dur_stat * const * ds)
```

AST · строки 199–218

```
201 Объявляет — int i;
202 Объявляет — int numstats;
203 Объявляет — const char* s;
204 Записывает в numstats значение 0
205 Цикл с условием — while(ds[numstats])
206   Операция — numstats++
208 Вызывает cst_fwrite(fd, &numstats, sizeof(int), 1)
211 Цикл — for(i=0;i<numstats;i++)
213   Вызывает cst_fwrite(fd, &ds[i]->mean, sizeof(float), 1)
214   Вызывает cst_fwrite(fd, &ds[i]->stddev, sizeof(float), 1)
215   Записывает в s значение ds[i]->phone
216   Вызывает cst_cg_write_padded(fd, s, strlen(s)+1)
```

<a id="sym-331353"></a>

## cst_cg_write_phone_states

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_cg_dump_voice.c, строка 221 · function

```
void cst_cg_write_phone_states(cst_file fd,const char * const * const * ps)
```

AST · строки 221–240

```
223 Объявляет — int i,j;
224 Объявляет — int count;
225 Объявляет — int count2;
227 Записывает в count значение 0
228 Цикл с условием — while(ps[count])
228   Операция — count++
229 Вызывает cst_fwrite(fd, &count, sizeof(int),1)
231 Цикл — for(i=0;i<count;i++)
233   Записывает в count2 значение 0
234   Цикл с условием — while(ps[i][count2])
234     Операция — count2++
235   Вызывает cst_fwrite(fd, &count2, sizeof(int),1)
237   Цикл — for(j=0;j<count2;j++)
238     Вызывает cst_cg_write_padded(fd, ps[i][j],strlen(ps[i][j])+1)
```

<a id="sym-331354"></a>

## cst_cg_write_voice_feature

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_cg_dump_voice.c, строка 243 · function

```
void cst_cg_write_voice_feature(cst_file fd,const char * fname,const char * fval)
```

AST · строки 243–248

```
246 Вызывает cst_cg_write_padded(fd, fname, cst_strlen(fname)+1)
247 Вызывает cst_cg_write_padded(fd, fval, cst_strlen(fval)+1)
```

<a id="sym-331355"></a>

## cst_actual_num_channels

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_cg_dump_voice.c, строка 250 · function

```
int cst_actual_num_channels(const cst_cg_db * db,int pm)
```

AST · строки 250–260

```
254 Если (db->model_shape == CST_CG_MODEL_SHAPE_QUANTIZED_PARAMS)
255   Возвращает db->num_channels[pm]/2
256 Иначе
256   Если (db->model_shape == CST_CG_MODEL_SHAPE_QUANTIZED_PARAMS_41)
257     Возвращает 41
258   Иначе
259     Возвращает db->num_channels[pm]
```

<a id="sym-331356"></a>

## cst_cg_dump_voice

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_cg_dump_voice.c, строка 262 · function

```
int cst_cg_dump_voice(const cst_voice * v,const cst_string * filename)
```

AST · строки 262–417

```
264 Объявляет — cst_file fd;
265 Объявляет — const cst_cg_db* db;
266 Объявляет — int dm, pm;
268 Если ((fd = cst_fopen(filename,CST_OPEN_WRITE|CST_OPEN_BINARY)) == NULL)
269   Возвращает 0
271 Если (!feat_present(v->features,"cg_db"))
272   Возвращает 0
274 Записывает в db значение val_cg_db(feat_val(v->features,"cg_db"))
276 Вызывает cst_cg_write_header(fd)
278 Вызывает cst_cg_write_voice_feature(fd, "language", get_param_string(v->features,"language","eng"))
280 Если (get_param_string(v->features,"secondary_languages",NULL))
281   Вызывает cst_cg_write_voice_feature(fd, "secondary_languages", get_param_string(v->features,"secondary_languages",""))
283 Вызывает cst_cg_write_voice_feature(fd, "country", get_param_string(v->features,"country","USA"))
285 Вызывает cst_cg_write_voice_feature(fd, "variant", get_param_string(v->features,"variant","none"))
287 Вызывает cst_cg_write_voice_feature(fd, "age", get_param_string(v->features,"age","30"))
289 Вызывает cst_cg_write_voice_feature(fd, "gender", get_param_string(v->features,"gender","unknown"))
291 Вызывает cst_cg_write_voice_feature(fd, "build_date", get_param_string(v->features,"build_date","unknown"))
293 Вызывает cst_cg_write_voice_feature(fd, "description", get_param_string(v->features,"description","unknown"))
295 Если (get_param_string(v->features,"prompt_dur",NULL))
296   Вызывает cst_cg_write_voice_feature(fd, "prompt_dur", get_param_string(v->features,"prompt_dur","unknown"))
298 Если (get_param_string(v->features,"english_data",NULL))
299   Вызывает cst_cg_write_voice_feature(fd, "english_data", get_param_string(v->features,"english_data","unknown"))
303 Если (get_param_string(v->features,"eng_shared",NULL))
304   Вызывает cst_cg_write_voice_feature(fd, "eng_shared", get_param_string(v->features,"eng_shared","0"))
309 Если (get_param_string(v->features,"int_f0_target_mean",NULL))
310   Вызывает cst_cg_write_voice_feature(fd, "int_f0_target_mean", get_param_string(v->features,"int_f0_target_mean",NULL))
312 Если (get_param_string(v->features,"int_f0_target_stddev",NULL))
313   Вызывает cst_cg_write_voice_feature(fd, "int_f0_target_stddev", get_param_string(v->features,"int_f0_target_stddev",NULL))
315 Если (get_param_string(v->features,"duration_stretch",NULL))
316   Вызывает cst_cg_write_voice_feature(fd, "duration_stretch", get_param_string(v->features,"duration_stretch",NULL))
319 Вызывает cst_cg_write_voice_feature(fd, "copyright", get_param_string(v->features,"copyright","unknown"))
323 Вызывает cst_cg_write_voice_feature(fd,"num_dur_models", val_string(val_string_n(db->num_dur_models)))
325 Вызывает cst_cg_write_voice_feature(fd,"num_param_models", val_string(val_string_n(db->num_param_models)))
327 Вызывает cst_cg_write_voice_feature(fd,"model_shape", val_string(val_string_n(db->model_shape)))
329 Вызывает cst_cg_write_voice_feature(fd,"num_f0_models", val_string(val_string_n(db->num_f0_models)))
332 Вызывает cst_cg_write_voice_feature(fd, "end_of_features","end_of_features")
335 Вызывает cst_cg_write_padded(fd, (void*)db->name, cst_strlen(db->name)+1)
336 Вызывает cst_cg_write_db_types(fd, db)
338 Вызывает cst_fwrite(fd,&db->num_types,sizeof(int),1)
339 Вызывает cst_fwrite(fd,&db->sample_rate,sizeof(int),1)
340 Вызывает cst_fwrite(fd,&db->f0_mean,sizeof(float),1)
341 Вызывает cst_fwrite(fd,&db->f0_stddev,sizeof(float),1)
343 Цикл — for (pm=0; pm<db->num_f0_models; pm++)
344   Вызывает cst_cg_write_tree_array(fd,db->f0_trees[pm])
346 Цикл — for (pm=0; pm<db->num_param_models; pm++)
347   Вызывает cst_cg_write_tree_array(fd,db->param_trees[pm])
349 Вызывает cst_fwrite(fd,&db->spamf0,sizeof(int),1)
350 Если (db->spamf0)
352   Вызывает cst_cg_write_tree(fd,db->spamf0_accent_tree)
353   Вызывает cst_cg_write_tree(fd,db->spamf0_phrase_tree)
356 Цикл — for (pm=0; pm<db->num_param_models; pm++)
358   Вызывает cst_fwrite(fd,&db->num_channels[pm],sizeof(int),1)
359   Вызывает cst_fwrite(fd,&db->num_frames[pm],sizeof(int),1)
360   Вызывает cst_cg_write_2d_array_short(fd, db->model_vectors[pm], db->num_frames[pm], cst_actual_num_channels(db,pm))
365 Если (db->spamf0)
367   Вызывает cst_fwrite(fd,&db->num_channels_spamf0_accent,sizeof(int),1)
368   Вызывает cst_fwrite(fd,&db->num_frames_spamf0_accent,sizeof(int),1)
369   Вызывает cst_cg_write_2d_array_float(fd, db->spamf0_accent_vectors, db->num_frames_spamf0_accent, db->num_channels_spamf0_accent)
374 Вызывает cst_cg_write_array(fd, db->model_min, sizeof(float)*db->num_channels[0])
375 Вызывает cst_cg_write_array(fd, db->model_range, sizeof(float)*db->num_channels[0])
377 Если (db->model_shape > CST_CG_MODEL_SHAPE_BASE_MINRANGE)
379   Цикл — for (pm=0; pm<db->num_param_models; pm++)
381     Вызывает cst_cg_write_2d_array_float(fd, db->qtable[pm], db->num_channels[pm], /* "frames" */ 256)
387 Вызывает cst_fwrite(fd,&db->frame_advance,sizeof(float),1)
389 Цикл — for (dm=0; dm<db->num_dur_models; dm++)
391   Вызывает cst_cg_write_dur_stats(fd, db->dur_stats[dm])
392   Вызывает cst_cg_write_tree(fd, db->dur_cart[dm])
395 Вызывает cst_cg_write_phone_states(fd, db->phone_states)
397 Вызывает cst_fwrite(fd,&db->do_mlpg,sizeof(int),1)
398 Вызывает cst_cg_write_array(fd, db->dynwin, db->dynwinsize*sizeof(float))
399 Вызывает cst_fwrite(fd,&db->dynwinsize,sizeof(int),1)
401 Вызывает cst_fwrite(fd,&db->mlsa_alpha,sizeof(float),1)
402 Вызывает cst_fwrite(fd,&db->mlsa_beta,sizeof(float),1)
404 Вызывает cst_fwrite(fd,&db->multimodel,sizeof(int),1)
405 Вызывает cst_fwrite(fd,&db->mixed_excitation,sizeof(int),1)
407 Вызывает cst_fwrite(fd,&db->ME_num,sizeof(int),1)
408 Вызывает cst_fwrite(fd,&db->ME_order,sizeof(int),1)
409 Вызывает cst_cg_write_2d_array_double(fd, db->me_h, db->ME_num, db->ME_order)
412 Вызывает cst_fwrite(fd,&db->spamf0,sizeof(int),1)
413 Вызывает cst_fwrite(fd,&db->gain,sizeof(float),1)
415 Вызывает cst_fclose(fd)
416 Возвращает 1
```

<a id="sym-331357"></a>

## cg_init_lang_lex

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_cg_load_voice.c, строка 45 · function

```
cst_lexicon * cg_init_lang_lex(cst_voice * vox,const cst_lang * lang_table,const char * language)
```

AST · строки 45–65

```
49 Объявляет — cst_lexicon *lex = NULL;
50 Объявляет — int i;
53 Цикл — for (i=0; lang_table[i].lang; i++)
55   Если (cst_streq(language,lang_table[i].lang))
57     Вызывает (lang_table[i].lang_init)(vox)
58     Записывает в lex значение (lang_table[i].lex_init)()
59     Выходит из ближайшего цикла или switch — break;
64 Возвращает lex
```

<a id="sym-331358"></a>

## cst_cg_load_voice

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_cg_load_voice.c, строка 67 · function

```
cst_voice * cst_cg_load_voice(const char * filename,const cst_lang * lang_table)
```

AST · строки 67–178

```
70 Объявляет — cst_voice *vox;
71 Объявляет — cst_lexicon *lex = NULL;
72 Объявляет — int end_of_features;
73 Объявляет — const char *language;
74 Объявляет — const char *xname;
75 Объявляет — cst_val *secondary_langs;
76 Объявляет — const cst_val *sc;
77 Объявляет — cst_cg_db *cg_db;
78 Объявляет — char* fname;
79 Объявляет — char* fval;
80 Объявляет — cst_file vd;
81 Объявляет — int byteswapped = 0;
82 Объявляет — int r;
84 Записывает в vd значение cst_fopen(filename,CST_OPEN_READ)
85 Если (vd == NULL)
87   Вызывает cst_errmsg("Error load voice: can't open file %s\n",filename)
88   Возвращает NULL
91 Записывает в r значение cst_cg_read_header(vd)
92 Если (r == CST_CG_BYTESWAPPED_VOICE)
93   Записывает в byteswapped значение 1
94 Иначе
94   Если (r != 0)
96     Вызывает cst_errmsg("Error load voice: %s does not have expected header\n",filename)
97     Вызывает cst_fclose(vd)
98     Возвращает NULL
101 Записывает в vox значение new_voice()
105 Записывает в fname значение NULL
106 Записывает в end_of_features значение 0
107 Цикл с условием — while (end_of_features == 0)
109   Вызывает cst_read_voice_feature(vd,&fname, &fval,byteswapped)
110   Если (cst_streq(fname,"end_of_features"))
111     Записывает в end_of_features значение 1
112   Иначе
114     Записывает в xname значение feat_own_string(vox->features,fname)
115     Вызывает flite_feat_set_string(vox->features,xname, fval)
117   Вызывает cst_free(fname)
118   Вызывает cst_free(fval)
122 Записывает в cg_db значение cst_cg_load_db(vox,vd,byteswapped)
124 Если (cg_db == NULL)
126   Вызывает cst_fclose(vd)
127   Возвращает NULL
131 Записывает в language значение flite_get_param_string(vox->features, "language", "")
137 Записывает в secondary_langs значение val_readlist_string(flite_get_param_string(vox->features, "secondary_languages",""))
140 Цикл — for (sc = secondary_langs; sc; sc=val_cdr(sc))
142   Вызывает cg_init_lang_lex(vox,lang_table,val_string(val_car(sc)))
144 Вызывает delete_val(secondary_langs)
147 Записывает в lex значение cg_init_lang_lex(vox,lang_table,language)
149 Если (lex == NULL)
152   Вызывает cst_cg_free_db(vd,cg_db)
153   Вызывает cst_fclose(vd)
154   Вызывает cst_errmsg("Error load voice: lang/lex %s not supported in this binary\n",language)
155   Возвращает NULL
159 Записывает в vox->name значение cg_db->name
160 Вызывает flite_feat_set_string(vox->features,"name",cg_db->name)
161 Вызывает flite_feat_set_string(vox->features,"pathname",filename)
163 Вызывает flite_feat_set(vox->features,"lexicon",lexicon_val(lex))
164 Вызывает flite_feat_set(vox->features,"postlex_func",uttfunc_val(lex->postlex))
168 Вызывает flite_feat_set_string(vox->features,"no_segment_duration_model","1")
169 Вызывает flite_feat_set_string(vox->features,"no_f0_target_model","1")
172 Вызывает flite_feat_set(vox->features,"wave_synth_func",uttfunc_val(&cg_synth))
173 Вызывает flite_feat_set(vox->features,"cg_db",cg_db_val(cg_db))
174 Вызывает flite_feat_set_int(vox->features,"sample_rate",cg_db->sample_rate)
176 Вызывает cst_fclose(vd)
177 Возвращает vox
```

<a id="sym-331359"></a>

## cst_cg_unload_voice

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_cg_load_voice.c, строка 180 · function

```
void cst_cg_unload_voice(cst_voice * vox,cst_val * voice_list)
```

Передаёт управление delete_voice с аргументами vox. Сам вызов записан как отдельная инструкция.

AST · строки 180–183

```
182 Вызывает delete_voice(vox)
```

<a id="sym-331360"></a>

## cst_cg_read_header

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_cg_map.c, строка 45 · function

```
int cst_cg_read_header(cst_file fd)
```

AST · строки 45–64

```
47 Объявляет — char header[200];
48 Объявляет — unsigned int n;
49 Объявляет — int endianness;
51 Записывает в n значение cst_fread(fd,header,sizeof(char),cst_strlen(cg_voice_header_string)+1)
53 Если (n < cst_strlen(cg_voice_header_string)+1)
54   Возвращает -1
56 Если (!cst_streq(header,cg_voice_header_string))
57   Возвращает -1
59 Вызывает cst_fread(fd,&endianness,sizeof(int),1)
60 Если (endianness != cst_endian_loc)
61   Возвращает CST_CG_BYTESWAPPED_VOICE
63 Возвращает 0
```

<a id="sym-331361"></a>

## cst_read_string

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_cg_map.c, строка 66 · function

```
char * cst_read_string(cst_file fd,int bs)
```

AST · строки 66–71

```
68 Объявляет — int numbytes;
70 Возвращает (char *)cst_read_padded(fd,&numbytes,bs)
```

<a id="sym-331362"></a>

## cst_cg_load_db

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_cg_map.c, строка 73 · function

```
cst_cg_db * cst_cg_load_db(cst_voice * vox,cst_file fd,int bs)
```

AST с фрагментами · строки 73–183

```
75 Объявляет — cst_cg_db* db = cst_alloc(cst_cg_db,1);
76 Объявляет — int i;
78 Записывает в db->freeable значение 1
80 Записывает в db->name значение cst_read_string(fd,bs)
81 Записывает в db->types значение (const char**)cst_read_db_types(fd,bs)
83 Записывает в db->num_types значение cst_read_int(fd,bs)
84 Записывает в db->sample_rate значение cst_read_int(fd,bs)
85 Записывает в db->f0_mean значение cst_read_float(fd,bs)
86 Записывает в db->f0_stddev значение cst_read_float(fd,bs)
88 Записывает в db->num_f0_models значение get_param_int(vox->features,"num_f0_models",1)
89 Записывает в db->f0_trees значение cst_alloc(const cst_cart **,db->num_f0_models)
90 Цикл — for (i=0; i<db->num_f0_models; i++)
91   Записывает в db->f0_trees[i] значение (const cst_cart**) cst_read_tree_array(fd,bs)
93 Записывает в db->model_shape значение get_param_int(vox->features,"model_shape", CST_CG_MODEL_SHAPE_BASE_MINRANGE)
95 Записывает в db->num_param_models значение get_param_int(vox->features,"num_param_models",1)
96 Записывает в db->param_trees значение cst_alloc(const cst_cart **,db->num_param_models)
97 Цикл — for (i=0; i<db->num_param_models; i++)
98   Записывает в db->param_trees[i] значение (const cst_cart **) cst_read_tree_array(fd,bs)
100 Записывает в db->spamf0 значение cst_read_int(fd,bs)
101 Если (db->spamf0)
103   Записывает в db->spamf0_accent_tree значение cst_read_tree(fd,bs)
104   Записывает в db->spamf0_phrase_tree значение cst_read_tree(fd,bs)
107 Записывает в db->num_channels значение cst_alloc(int,db->num_param_models)
108 Записывает в db->num_frames значение cst_alloc(int,db->num_param_models)
109 Записывает в db->model_vectors значение cst_alloc(const unsigned short **,db->num_param_models)
110 Цикл — for (i=0; i<db->num_param_models; i++)
112   Записывает в db->num_channels[i] значение cst_read_int(fd,bs)
113   Записывает в db->num_frames[i] значение cst_read_int(fd,bs)
114   Записывает в db->model_vectors[i] значение (const unsigned short **)cst_read_2d_ushort_array(fd,bs)
121 Цикл — for (i=0; i<db->num_param_models; i++)
123   Если (db->model_vectors[i] == NULL)
124     Выходит из ближайшего цикла или switch — break;
126 Записывает в db->num_param_models значение i
128 Если (db->spamf0)
130   Записывает в db->num_channels_spamf0_accent значение cst_read_int(fd,bs)
131   Записывает в db->num_frames_spamf0_accent значение cst_read_int(fd,bs)
132   Записывает в db->spamf0_accent_vectors значение (const float * const *)cst_read_2d_float_array(fd,bs)
136 Записывает в db->model_min значение (const float *)cst_read_float_array(fd,bs)
137 Записывает в db->model_range значение (const float *)cst_read_float_array(fd,bs)
139 Если (db->model_shape > CST_CG_MODEL_SHAPE_BASE_MINRANGE)
141   Записывает в db->qtable значение cst_alloc(const float **,db->num_param_models)
142   Цикл — for (i=0; i<db->num_param_models; i++)
143     Записывает в db->qtable[i] значение (const float **)cst_read_2d_float_array(fd,bs)
147 Записывает в db->frame_advance значение cst_read_float(fd,bs)
149 Записывает в db->num_dur_models значение get_param_int(vox->features,"num_dur_models",1)
150 Записывает в db->dur_stats значение cst_alloc(const dur_stat **,db->num_dur_models)
151 Записывает в db->dur_cart значение cst_alloc(const cst_cart *,db->num_dur_models)
153 Цикл — for (i=0; i<db->num_dur_models; i++)
155   Записывает в db->dur_stats[i] значение (const dur_stat **)cst_read_dur_stats(fd,bs)
156   Записывает в db->dur_cart[i] значение (const cst_cart *)cst_read_tree(fd,bs)
159 Записывает в db->phone_states значение (const char * const * const *)cst_read_phone_states(fd,bs)
162 Записывает в db->do_mlpg значение cst_read_int(fd,bs)
163 Записывает в db->dynwin значение cst_read_float_array(fd,bs)
164 Записывает в db->dynwinsize значение cst_read_int(fd,bs)
166 Записывает в db->mlsa_alpha значение cst_read_float(fd,bs)
167 Записывает в db->mlsa_beta значение cst_read_float(fd,bs)
169 Записывает в db->multimodel значение cst_read_int(fd,bs)
170 Записывает в db->mixed_excitation значение cst_read_int(fd,bs)
172 Записывает в db->ME_num значение cst_read_int(fd,bs)
173 Записывает в db->ME_order значение cst_read_int(fd,bs)
174 Записывает в db->me_h значение (const double * const *)cst_read_2d_double_array(fd,bs)
176 Записывает в db->spamf0 значение cst_read_int(fd,bs)
177 Записывает в db->gain значение cst_read_float(fd,bs)
181 Возвращает db
```

<a id="sym-331363"></a>

## cst_cg_free_db

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_cg_map.c, строка 185 · function

```
void cst_cg_free_db(cst_file fd,cst_cg_db * db)
```

Передаёт управление cst_free с аргументами db. Сам вызов записан как отдельная инструкция.

AST · строки 185–189

```
188 Вызывает cst_free(db)
```

<a id="sym-331364"></a>

## cst_read_padded

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_cg_map.c, строка 191 · function

```
void * cst_read_padded(cst_file fd,int * numbytes,int bs)
```

AST с фрагментами · строки 191–205

```
193 Объявляет — void* ret;
194 Объявляет — int n;
196 Записывает в *numbytes значение cst_read_int(fd,bs)
197 Записывает в ret значение (void *)cst_alloc(char,*numbytes)
198 Записывает в n значение cst_fread(fd,ret,sizeof(char),*numbytes)
199 Если (n != (*numbytes))
201   Вызывает cst_free(ret)
202   Возвращает NULL
204 Возвращает ret
```

<a id="sym-331365"></a>

## cst_read_db_types

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_cg_map.c, строка 207 · function

```
char ** cst_read_db_types(cst_file fd,int bs)
```

AST с фрагментами · строки 207–223

```
209 Объявляет — char** types;
210 Объявляет — int numtypes;
211 Объявляет — int i;
213 Записывает в numtypes значение cst_read_int(fd,bs)
214 Записывает в types значение cst_alloc(char*,numtypes+1)
216 Цикл — for(i=0;i<numtypes;i++)
218   Записывает в types[i] значение cst_read_string(fd,bs)
220 Записывает в types[i] значение 0
222 Возвращает types
```

<a id="sym-331366"></a>

## cst_read_tree_nodes

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_cg_map.c, строка 225 · function

```
cst_cart_node * cst_read_tree_nodes(cst_file fd,int bs)
```

AST · строки 225–259

```
227 Объявляет — cst_cart_node* nodes;
228 Объявляет — int i, num_nodes;
229 Объявляет — short vtype;
230 Объявляет — char *str;
232 Записывает в num_nodes значение cst_read_int(fd,bs)
233 Записывает в nodes значение cst_alloc(cst_cart_node,num_nodes+1)
235 Цикл — for (i=0; i<num_nodes; i++)
237   Вызывает cst_fread(fd,&nodes[i].feat,sizeof(char),1)
238   Вызывает cst_fread(fd,&nodes[i].op,sizeof(char),1)
239   Вызывает cst_fread(fd,&nodes[i].no_node,sizeof(short),1)
240   Если (bs)
240     Записывает в nodes[i].no_node значение SWAPSHORT(nodes[i].no_node)
241   Вызывает cst_fread(fd,&vtype,sizeof(short),1)
242   Если (bs)
242     Записывает в vtype значение SWAPSHORT(vtype)
243   Если (vtype == CST_VAL_TYPE_STRING)
245     Записывает в str значение cst_read_string(fd,bs)
246     Записывает в nodes[i].val значение string_val(str)
247     Вызывает cst_free(str)
249   Иначе
249     Если (vtype == CST_VAL_TYPE_INT)
250       Записывает в nodes[i].val значение int_val(cst_read_int(fd,bs))
251     Иначе
251       Если (vtype == CST_VAL_TYPE_FLOAT)
252         Записывает в nodes[i].val значение float_val(cst_read_float(fd,bs))
253       Иначе
254         Записывает в nodes[i].val значение int_val(cst_read_int(fd,bs))
256 Записывает в nodes[i].val значение NULL
258 Возвращает nodes
```

<a id="sym-331367"></a>

## cst_read_tree_feats

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_cg_map.c, строка 261 · function

```
char ** cst_read_tree_feats(cst_file fd,int bs)
```

AST с фрагментами · строки 261–275

```
263 Объявляет — char** feats;
264 Объявляет — int numfeats;
265 Объявляет — int i;
267 Записывает в numfeats значение cst_read_int(fd,bs)
268 Записывает в feats значение cst_alloc(char *,numfeats+1)
270 Цикл — for(i=0;i<numfeats;i++)
271   Записывает в feats[i] значение cst_read_string(fd,bs)
272 Записывает в feats[i] значение 0
274 Возвращает feats
```

<a id="sym-331368"></a>

## cst_read_tree

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_cg_map.c, строка 277 · function

```
cst_cart * cst_read_tree(cst_file fd,int bs)
```

AST · строки 277–286

```
279 Объявляет — cst_cart* tree;
281 Записывает в tree значение cst_alloc(cst_cart,1)
282 Записывает в tree->rule_table значение cst_read_tree_nodes(fd,bs)
283 Записывает в tree->feat_table значение (const char * const *)cst_read_tree_feats(fd,bs)
285 Возвращает tree
```

<a id="sym-331369"></a>

## cst_read_tree_array

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_cg_map.c, строка 288 · function

```
cst_cart ** cst_read_tree_array(cst_file fd,int bs)
```

AST с фрагментами · строки 288–305

```
290 Объявляет — cst_cart** trees = NULL;
291 Объявляет — int numtrees;
292 Объявляет — int i;
294 Записывает в numtrees значение cst_read_int(fd,bs)
295 Если (numtrees > 0)
297   Записывает в trees значение cst_alloc(cst_cart *,numtrees+1)
299   Цикл — for(i=0;i<numtrees;i++)
300     Записывает в trees[i] значение cst_read_tree(fd,bs)
301   Записывает в trees[i] значение 0
304 Возвращает trees
```

<a id="sym-331370"></a>

## cst_read_float_array

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_cg_map.c, строка 317 · function

```
float * cst_read_float_array(cst_file fd,int bs)
```

AST · строки 317–328

```
319 Объявляет — unsigned int i;
320 Объявляет — int bytecount;
321 Объявляет — float* ret;
323 Записывает в ret значение (float *)cst_read_padded(fd,&bytecount,bs)
324 Если (bs)
325   Цикл — for (i=0; i<bytecount/sizeof(float); i++)
326     Вызывает swapfloat(&ret[i])
327 Возвращает ret
```

<a id="sym-331371"></a>

## cst_read_ushort_array

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_cg_map.c, строка 330 · function

```
unsigned short * cst_read_ushort_array(cst_file fd,int bs)
```

AST · строки 330–341

```
332 Объявляет — unsigned int i;
333 Объявляет — int bytecount;
334 Объявляет — unsigned short* ret;
336 Записывает в ret значение (unsigned short *)cst_read_padded(fd,&bytecount,bs)
337 Если (bs)
338   Цикл — for (i=0; i<bytecount/sizeof(unsigned short); i++)
339     Записывает в ret[i] значение SWAPSHORT(ret[i])
340 Возвращает ret
```

<a id="sym-331372"></a>

## cst_read_double_array

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_cg_map.c, строка 343 · function

```
double * cst_read_double_array(cst_file fd,int bs)
```

AST · строки 343–354

```
345 Объявляет — unsigned int i;
346 Объявляет — int bytecount;
347 Объявляет — double* ret;
349 Записывает в ret значение (double *)cst_read_padded(fd,&bytecount,bs)
350 Если (bs)
351   Цикл — for (i=0; i<bytecount/sizeof(double); i++)
352     Вызывает swapdouble(&ret[i])
353 Возвращает ret
```

<a id="sym-331373"></a>

## cst_read_2d_float_array

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_cg_map.c, строка 356 · function

```
float ** cst_read_2d_float_array(cst_file fd,int bs)
```

AST с фрагментами · строки 356–371

```
358 Объявляет — int numrows;
359 Объявляет — int i;
360 Объявляет — float** arrayrows = NULL;
362 Записывает в numrows значение cst_read_int(fd,bs)
363 Если (numrows > 0)
365   Записывает в arrayrows значение cst_alloc(float *,numrows)
366   Цикл — for(i=0;i<numrows;i++)
367     Записывает в arrayrows[i] значение cst_read_float_array(fd,bs)
370 Возвращает arrayrows
```

<a id="sym-331374"></a>

## cst_read_2d_ushort_array

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_cg_map.c, строка 373 · function

```
unsigned short ** cst_read_2d_ushort_array(cst_file fd,int bs)
```

AST с фрагментами · строки 373–388

```
375 Объявляет — int numrows;
376 Объявляет — int i;
377 Объявляет — unsigned short** arrayrows = NULL;
379 Записывает в numrows значение cst_read_int(fd,bs)
380 Если (numrows > 0)
382   Записывает в arrayrows значение cst_alloc(unsigned short *,numrows)
383   Цикл — for(i=0;i<numrows;i++)
384     Записывает в arrayrows[i] значение cst_read_ushort_array(fd,bs)
387 Возвращает arrayrows
```

<a id="sym-331375"></a>

## cst_read_2d_double_array

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_cg_map.c, строка 390 · function

```
double ** cst_read_2d_double_array(cst_file fd,int bs)
```

AST с фрагментами · строки 390–405

```
392 Объявляет — int numrows;
393 Объявляет — int i;
394 Объявляет — double** arrayrows = NULL;
396 Записывает в numrows значение cst_read_int(fd,bs)
397 Если (numrows > 0)
399   Записывает в arrayrows значение cst_alloc(double *,numrows)
400   Цикл — for(i=0;i<numrows;i++)
401     Записывает в arrayrows[i] значение cst_read_double_array(fd,bs)
404 Возвращает arrayrows
```

<a id="sym-331376"></a>

## cst_read_dur_stats

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_cg_map.c, строка 407 · function

```
dur_stat ** cst_read_dur_stats(cst_file fd,int bs)
```

AST с фрагментами · строки 407–427

```
409 Объявляет — int numstats;
410 Объявляет — int i;
411 Объявляет — dur_stat** ds;
413 Записывает в numstats значение cst_read_int(fd,bs)
414 Записывает в ds значение cst_alloc(dur_stat *,(1+numstats))
417 Цикл — for(i=0;i<numstats;i++)
419   Записывает в ds[i] значение cst_alloc(dur_stat,1)
420   Записывает в ds[i]->mean значение cst_read_float(fd,bs)
421   Записывает в ds[i]->stddev значение cst_read_float(fd,bs)
422   Записывает в ds[i]->phone значение cst_read_string(fd,bs)
424 Записывает в ds[i] значение NULL
426 Возвращает ds
```

<a id="sym-331377"></a>

## cst_read_phone_states

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_cg_map.c, строка 429 · function

```
char *** cst_read_phone_states(cst_file fd,int bs)
```

AST с фрагментами · строки 429–449

```
431 Объявляет — int i,j,count1,count2;
432 Объявляет — char*** ps;
434 Записывает в count1 значение cst_read_int(fd,bs)
435 Записывает в ps значение cst_alloc(char **,count1+1)
436 Цикл — for(i=0;i<count1;i++)
438   Записывает в count2 значение cst_read_int(fd,bs)
439   Записывает в ps[i] значение cst_alloc(char *,count2+1)
440   Цикл — for(j=0;j<count2;j++)
442     Записывает в ps[i][j] значение cst_read_string(fd,bs)
444   Записывает в ps[i][j] значение 0
446 Записывает в ps[i] значение 0
448 Возвращает ps
```

<a id="sym-331378"></a>

## cst_read_voice_feature

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_cg_map.c, строка 451 · function

```
void cst_read_voice_feature(cst_file fd,char ** fname,char ** fval,int bs)
```

AST · строки 451–455

```
453 Записывает в *fname значение cst_read_string(fd,bs)
454 Записывает в *fval значение cst_read_string(fd,bs)
```

<a id="sym-331379"></a>

## cst_read_int

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_cg_map.c, строка 457 · function

```
int cst_read_int(cst_file fd,int byteswapped)
```

AST · строки 457–466

```
459 Объявляет — int val;
460 Объявляет — int n;
462 Записывает в n значение cst_fread(fd,&val,sizeof(int),1)
463 Если (n != 1)
463   Возвращает 0
464 Если (byteswapped)
464   Записывает в val значение SWAPINT(val)
465 Возвращает val
```

<a id="sym-331380"></a>

## cst_read_float

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_cg_map.c, строка 468 · function

```
float cst_read_float(cst_file fd,int byteswapped)
```

AST · строки 468–478

```
470 Объявляет — float val;
471 Объявляет — int n;
473 Записывает в n значение cst_fread(fd,&val,sizeof(float),1)
474 Если (n != 1)
475   Возвращает 0
476 Если (byteswapped)
476   Вызывает swapfloat(&val)
477 Возвращает val
```

<a id="sym-331381"></a>

## cst_cg_read_header

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_cg_map.h, строка 52 · prototype

```
int cst_cg_read_header(cst_file fd)
```

[Разбор связанной реализации](symbols-0332.md#sym-331360)

<a id="sym-331382"></a>

## cst_cg_load_db

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_cg_map.h, строка 54 · prototype

```
cst_cg_db * cst_cg_load_db(cst_voice * vox,cst_file fd,int bs)
```

[Разбор связанной реализации](symbols-0332.md#sym-331362)

<a id="sym-331383"></a>

## cst_cg_free_db

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_cg_map.h, строка 55 · prototype

```
void cst_cg_free_db(cst_file fd,cst_cg_db *)
```

[Разбор связанной реализации](symbols-0332.md#sym-331363)

<a id="sym-331384"></a>

## cst_read_string

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_cg_map.h, строка 57 · prototype

```
char * cst_read_string(cst_file fd,int bs)
```

[Разбор связанной реализации](symbols-0332.md#sym-331361)

<a id="sym-331385"></a>

## cst_read_padded

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_cg_map.h, строка 58 · prototype

```
void * cst_read_padded(cst_file fd,int * nb,int bs)
```

[Разбор связанной реализации](symbols-0332.md#sym-331364)

<a id="sym-331386"></a>

## cst_read_db_types

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_cg_map.h, строка 59 · prototype

```
char ** cst_read_db_types(cst_file fd,int bs)
```

[Разбор связанной реализации](symbols-0332.md#sym-331365)

<a id="sym-331387"></a>

## cst_read_tree_nodes

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_cg_map.h, строка 61 · prototype

```
cst_cart_node * cst_read_tree_nodes(cst_file fd,int bs)
```

[Разбор связанной реализации](symbols-0332.md#sym-331366)

<a id="sym-331388"></a>

## cst_read_tree_feats

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_cg_map.h, строка 62 · prototype

```
char ** cst_read_tree_feats(cst_file fd,int bs)
```

[Разбор связанной реализации](symbols-0332.md#sym-331367)

<a id="sym-331389"></a>

## cst_read_tree

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_cg_map.h, строка 63 · prototype

```
cst_cart * cst_read_tree(cst_file fd,int bs)
```

[Разбор связанной реализации](symbols-0332.md#sym-331368)

<a id="sym-331390"></a>

## cst_read_tree_array

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_cg_map.h, строка 64 · prototype

```
cst_cart ** cst_read_tree_array(cst_file fd,int bs)
```

[Разбор связанной реализации](symbols-0332.md#sym-331369)

<a id="sym-331391"></a>

## cst_read_float_array

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_cg_map.h, строка 66 · prototype

```
float * cst_read_float_array(cst_file fd,int bs)
```

[Разбор связанной реализации](symbols-0332.md#sym-331370)

<a id="sym-331392"></a>

## cst_read_double_array

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_cg_map.h, строка 67 · prototype

```
double * cst_read_double_array(cst_file fd,int bs)
```

[Разбор связанной реализации](symbols-0332.md#sym-331372)

<a id="sym-331393"></a>

## cst_read_ushort_array

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_cg_map.h, строка 68 · prototype

```
unsigned short * cst_read_ushort_array(cst_file fd,int bs)
```

[Разбор связанной реализации](symbols-0332.md#sym-331371)

<a id="sym-331394"></a>

## cst_read_2d_float_array

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_cg_map.h, строка 69 · prototype

```
float ** cst_read_2d_float_array(cst_file fd,int bs)
```

[Разбор связанной реализации](symbols-0332.md#sym-331373)

<a id="sym-331395"></a>

## cst_read_2d_double_array

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_cg_map.h, строка 70 · prototype

```
double ** cst_read_2d_double_array(cst_file fd,int bs)
```

[Разбор связанной реализации](symbols-0332.md#sym-331375)

<a id="sym-331396"></a>

## cst_read_2d_ushort_array

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_cg_map.h, строка 71 · prototype

```
unsigned short ** cst_read_2d_ushort_array(cst_file fd,int bs)
```

[Разбор связанной реализации](symbols-0332.md#sym-331374)

<a id="sym-331397"></a>

## cst_read_dur_stats

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_cg_map.h, строка 73 · prototype

```
dur_stat ** cst_read_dur_stats(cst_file fd,int bs)
```

[Разбор связанной реализации](symbols-0332.md#sym-331376)

<a id="sym-331398"></a>

## cst_read_phone_states

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_cg_map.h, строка 75 · prototype

```
char *** cst_read_phone_states(cst_file fd,int bs)
```

[Разбор связанной реализации](symbols-0332.md#sym-331377)

<a id="sym-331399"></a>

## cst_read_voice_feature

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_cg_map.h, строка 77 · prototype

```
void cst_read_voice_feature(cst_file fd,char ** fname,char ** fval,int bs)
```

[Разбор связанной реализации](symbols-0332.md#sym-331378)

<a id="sym-331400"></a>

## cst_read_int

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_cg_map.h, строка 78 · prototype

```
int cst_read_int(cst_file fd,int bs)
```

[Разбор связанной реализации](symbols-0332.md#sym-331379)

<a id="sym-331401"></a>

## cst_read_float

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_cg_map.h, строка 79 · prototype

```
float cst_read_float(cst_file fd,int bs)
```

[Разбор связанной реализации](symbols-0332.md#sym-331380)

<a id="sym-331402"></a>

## xmlpgpara_init

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_mlpg.c, строка 97 · function

```
MLPGPARA xmlpgpara_init(int dim,int dim2,int dnum,int clsnum)
```

AST с фрагментами · строки 97–126

```
100 Объявляет — MLPGPARA param;
103 Записывает в param значение mlpg_alloc(1,struct MLPGPARA_STRUCT)
104 Записывает в param->ov значение xdvalloc(dim)
105 Записывает в param->iuv значение NODATA
106 Записывает в param->iumv значение NODATA
107 Записывает в param->flkv значение xdvalloc(dnum)
108 Записывает в param->stm значение NODATA
109 Записывает в param->dltm значение xdmalloc(dnum, dim2)
110 Записывает в param->pdf значение NODATA
111 Записывает в param->detvec значение NODATA
112 Записывает в param->wght значение xdmalloc(clsnum, 1)
113 Записывает в param->mean значение xdmalloc(clsnum, dim)
114 Записывает в param->cov значение NODATA
115 Записывает в param->clsidxv значение NODATA
117 Записывает в param->clsdetv значение xdvalloc(1)
118 Записывает в param->clscov значение xdmalloc(1, dim)
120 Записывает в param->vdet значение 1.0
121 Записывает в param->vm значение NODATA
122 Записывает в param->vv значение NODATA
123 Записывает в param->var значение NODATA
125 Возвращает param
```

<a id="sym-331403"></a>

## xmlpgparafree

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_mlpg.c, строка 128 · function

```
void xmlpgparafree(MLPGPARA param)
```

AST · строки 128–152

```
130 Если (param != NODATA)
131   Если (param->ov != NODATA)
131     Вызывает xdvfree(param->ov)
132   Если (param->iuv != NODATA)
132     Вызывает xdvfree(param->iuv)
133   Если (param->iumv != NODATA)
133     Вызывает xdvfree(param->iumv)
134   Если (param->flkv != NODATA)
134     Вызывает xdvfree(param->flkv)
135   Если (param->stm != NODATA)
135     Вызывает xdmfree(param->stm)
136   Если (param->dltm != NODATA)
136     Вызывает xdmfree(param->dltm)
137   Если (param->pdf != NODATA)
137     Вызывает xdmfree(param->pdf)
138   Если (param->detvec != NODATA)
138     Вызывает xdvfree(param->detvec)
139   Если (param->wght != NODATA)
139     Вызывает xdmfree(param->wght)
140   Если (param->mean != NODATA)
140     Вызывает xdmfree(param->mean)
141   Если (param->cov != NODATA)
141     Вызывает xdmfree(param->cov)
142   Если (param->clsidxv != NODATA)
142     Вызывает xlvfree(param->clsidxv)
143   Если (param->clsdetv != NODATA)
143     Вызывает xdvfree(param->clsdetv)
144   Если (param->clscov != NODATA)
144     Вызывает xdmfree(param->clscov)
145   Если (param->vm != NODATA)
145     Вызывает xdvfree(param->vm)
146   Если (param->vv != NODATA)
146     Вызывает xdvfree(param->vv)
147   Если (param->var != NODATA)
147     Вызывает xdvfree(param->var)
148   Вызывает mlpg_free(param)
151 Завершает вызов без значения
```

<a id="sym-331404"></a>

## get_like_pdfseq_vit

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_mlpg.c, строка 154 · function

```
double get_like_pdfseq_vit(int dim,int dim2,int dnum,int clsnum,MLPGPARA param,float ** model,XBOOL dia_flag)
```

AST · строки 154–222

```
159 Объявляет — long d, c, k, l, j;
160 Объявляет — double sumgauss;
161 Объявляет — double like = 0.0;
163 Цикл — for (d = 0, like = 0.0; d < dnum; d++)
165   Записывает в param->wght->data[0][0] значение 0.9
166   Цикл — for (j=0; j<dim; j++)
167     Записывает в param->mean->data[0][j] значение model[d][(j+1)*2]
170   Цикл — for (k = 0; k < dim2; k++)
171     Записывает в param->ov->data[k] значение param->stm->data[d][k]
172     Записывает в param->ov->data[k + dim2] значение param->dltm->data[d][k]
176   Записывает в c значение d
177   Записывает в param->clsdetv->data[0] значение param->detvec->data[c]
180   Если (dia_flag == XTRUE)
181     Цикл — for (k = 0; k < param->clscov->col; k++)
182       Записывает в param->clscov->data[0][k] значение param->cov->data[c][k]
183     Записывает в sumgauss значение get_gauss_dia(0, param->ov, param->clsdetv, param->wght, param->mean, param->clscov)
185   Иначе
186     Цикл — for (k = 0; k < param->clscov->row; k++)
187       Цикл — for (l = 0; l < param->clscov->col; l++)
188         Записывает в param->clscov->data[k][l] значение param->cov->data[k + param->clscov->row * c][l]
190     Записывает в sumgauss значение get_gauss_full(0, param->ov, param->clsdetv, param->wght, param->mean, param->clscov)
193   Если (sumgauss <= 0.0)
193     Записывает в param->flkv->data[d] значение -1.0 * INFTY2
194   Иначе
194     Записывает в param->flkv->data[d] значение log(sumgauss)
195   Обновляет like операцией += с param->flkv->data[d]
198   Если (dia_flag == XTRUE)
200     Цикл — for (k = 0; k < dim; k++)
201       Записывает в param->pdf->data[d][k] значение param->clscov->data[0][k] * param->mean->data[0][k]
203       Записывает в param->pdf->data[d][k + dim] значение param->clscov->data[0][k]
205   Иначе
207     Цикл — for (k = 0; k < dim; k++)
208       Записывает в param->pdf->data[d][k] значение 0.0
209       Цикл — for (l = 0; l < dim; l++)
210         Записывает в param->pdf->data[d][k * dim + dim + l] значение param->clscov->data[k][l]
212         Обновляет param->pdf->data[d][k] операцией += с param->clscov->data[k][l] * param->mean->data[0][l]
219 Обновляет like операцией /= с (double)dnum
221 Возвращает like
```

<a id="sym-331405"></a>

## get_dltmat

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_mlpg.c, строка 278 · function

```
void get_dltmat(DMATRIX mat,DWin * dw,int dno,DMATRIX dmat)
```

AST · строки 278–307

```
280 Объявляет — int i, j, k, tmpnum;
282 Записывает в tmpnum значение (int)mat->row - dw->width[dno][WRIGHT]
283 Цикл — for (k = dw->width[dno][WRIGHT]; k < tmpnum; k++) /* time index */
284   Цикл — for (i = 0; i < (int)mat->col; i++) /* dimension index */
285     Цикл — for (j = dw->width[dno][WLEFT], dmat->data[k][i] = 0.0; j <= dw->width[dno][WRIGHT]; j++)
287       Обновляет dmat->data[k][i] операцией += с mat->data[k + j][i] * dw->coef[dno][j]
289 Цикл — for (i = 0; i < (int)mat->col; i++)
290   Цикл — for (k = 0; k < dw->width[dno][WRIGHT]; k++) /* time index */
291     Цикл — for (j = dw->width[dno][WLEFT], dmat->data[k][i] = 0.0; j <= dw->width[dno][WRIGHT]; j++)
293       Если (k + j >= 0)
294         Обновляет dmat->data[k][i] операцией += с mat->data[k + j][i] * dw->coef[dno][j]
295       Иначе
296         Обновляет dmat->data[k][i] операцией += с (2.0 * mat->data[0][i] - mat->data[-k - j][i]) * dw->coef[dno][j]
297   Цикл — for (k = tmpnum; k < (int)mat->row; k++) /* time index */
298     Цикл — for (j = dw->width[dno][WLEFT], dmat->data[k][i] = 0.0; j <= dw->width[dno][WRIGHT]; j++)
300       Если (k + j < (int)mat->row)
301         Обновляет dmat->data[k][i] операцией += с mat->data[k + j][i] * dw->coef[dno][j]
302       Иначе
303         Обновляет dmat->data[k][i] операцией += с (2.0 * mat->data[mat->row - 1][i] - mat->data[mat->row - k - j + mat->row - 2][i]) * dw->coef[dno][j]
306 Завершает вызов без значения
```

<a id="sym-331406"></a>

## dcalloc

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_mlpg.c, строка 310 · function

```
double * dcalloc(int x,int xoff)
```

AST с фрагментами · строки 310–317

```
312 Объявляет — double *ptr;
314 Записывает в ptr значение mlpg_alloc(x,double)
316 Возвращает (ptr)
```

<a id="sym-331407"></a>

## ddcalloc

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_mlpg.c, строка 319 · function

```
double ** ddcalloc(int x,int y,int xoff,int yoff)
```

AST с фрагментами · строки 319–328

```
321 Объявляет — double **ptr;
322 Объявляет — register int i;
324 Записывает в ptr значение mlpg_alloc(x,double *)
325 Цикл — for (i = 0; i < x; i++)
325   Записывает в ptr[i] значение dcalloc(y, yoff)
327 Возвращает (ptr)
```

<a id="sym-331408"></a>

## InitDWin

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_mlpg.c, строка 333 · function

```
void InitDWin(PStreamChol * pst,const float * dynwin,int fsize)
```

AST с фрагментами · строки 333–378

```
335 Объявляет — int i,j;
336 Объявляет — int leng;
338 Записывает в pst->dw.num значение 1
339 Если (dynwin)
340   Записывает в pst->dw.num значение 2
343 Записывает в pst->dw.width значение mlpg_alloc(pst->dw.num,int *)
344 Цикл — for (i = 0; i < pst->dw.num; i++)
345   Записывает в pst->dw.width[i] значение mlpg_alloc(2,int)
347 Записывает в pst->dw.coef значение mlpg_alloc(pst->dw.num, double *)
348 Записывает в pst->dw.coef_ptrs значение mlpg_alloc(pst->dw.num, double *)
350 Записывает в pst->dw.width[0][WLEFT] значение pst->dw.width[0][WRIGHT] = 0
351 Записывает в pst->dw.coef_ptrs[0] значение mlpg_alloc(1,double)
352 Записывает в pst->dw.coef[0] значение pst->dw.coef_ptrs[0]
353 Записывает в pst->dw.coef[0][0] значение 1.0
356 Цикл — for (i = 1; i < pst->dw.num; i++)
357   Записывает в pst->dw.coef_ptrs[i] значение mlpg_alloc(fsize, double)
358   Записывает в pst->dw.coef[i] значение pst->dw.coef_ptrs[i]
359   Цикл — for (j=0; j<fsize; j++) /* FIXME make dynwin doubles for memmove */
360     Записывает в pst->dw.coef[i][j] значение (double)dynwin[j]
362   Записывает в leng значение fsize / 2
363   Обновляет pst->dw.coef[i] операцией += с leng
364   Записывает в pst->dw.width[i][WLEFT] значение -leng
365   Записывает в pst->dw.width[i][WRIGHT] значение leng
366   Если (fsize % 2 == 0)
366     Операция — pst->dw.width[i][WRIGHT]--
369 Записывает в pst->dw.maxw[WLEFT] значение pst->dw.maxw[WRIGHT] = 0
370 Цикл — for (i = 0; i < pst->dw.num; i++)
371   Если (pst->dw.maxw[WLEFT] > pst->dw.width[i][WLEFT])
372     Записывает в pst->dw.maxw[WLEFT] значение pst->dw.width[i][WLEFT]
373   Если (pst->dw.maxw[WRIGHT] < pst->dw.width[i][WRIGHT])
374     Записывает в pst->dw.maxw[WRIGHT] значение pst->dw.width[i][WRIGHT]
377 Завершает вызов без значения
```

<a id="sym-331409"></a>

## InitPStreamChol

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_mlpg.c, строка 380 · function

```
void InitPStreamChol(PStreamChol * pst,const float * dynwin,int fsize,int order,int T)
```

AST · строки 380–403

```
384 Записывает в pst->order значение order
387 Вызывает InitDWin(pst, dynwin, fsize)
390 Записывает в pst->vSize значение (pst->order + 1) * pst->dw.num
393 Записывает в pst->T значение T
394 Записывает в pst->width значение pst->dw.maxw[WRIGHT] * 2 + 1
395 Записывает в pst->mseq значение ddcalloc(T, pst->vSize, 0, 0)
396 Записывает в pst->ivseq значение ddcalloc(T, pst->vSize, 0, 0)
397 Записывает в pst->R значение ddcalloc(T, pst->width, 0, 0)
398 Записывает в pst->r значение dcalloc(T, 0)
399 Записывает в pst->g значение dcalloc(T, 0)
400 Записывает в pst->c значение ddcalloc(T, pst->order + 1, 0, 0)
402 Завершает вызов без значения
```

<a id="sym-331410"></a>

## mlgparaChol

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_mlpg.c, строка 405 · function

```
void mlgparaChol(DMATRIX pdf,PStreamChol * pst,DMATRIX mlgp)
```

AST · строки 405–432

```
407 Объявляет — int t, d;
410 Если (pst->vSize * 2 != pdf->col || pst->order + 1 != mlgp->col)
411   Вызывает cst_errmsg("Error mlgparaChol: Different dimension\n")
412   Вызывает cst_error()
416 Цикл — for (t = 0; t < pst->T; t++)
417   Цикл — for (d = 0; d < pst->vSize; d++)
418     Записывает в pst->mseq[t][d] значение pdf->data[t][d]
419     Записывает в pst->ivseq[t][d] значение pdf->data[t][pst->vSize + d]
424 Вызывает mlpgChol(pst)
427 Цикл — for (t = 0; t < pst->T; t++)
428   Цикл — for (d = 0; d <= pst->order; d++)
429     Записывает в mlgp->data[t][d] значение pst->c[t][d]
431 Завершает вызов без значения
```

<a id="sym-331411"></a>

## mlpgChol

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_mlpg.c, строка 435 · function

```
void mlpgChol(PStreamChol * pst)
```

AST · строки 435–448

```
437 Объявляет — register int m;
440 Цикл — for (m = 0; m <= pst->order; m++)
441   Вызывает calc_R_and_r(pst, m)
442   Вызывает Choleski(pst)
443   Вызывает Choleski_forward(pst)
444   Вызывает Choleski_backward(pst, m)
447 Завершает вызов без значения
```

<a id="sym-331412"></a>

## calc_R_and_r

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_mlpg.c, строка 452 · function

```
void calc_R_and_r(PStreamChol * pst,const int m)
```

AST · строки 452–483

```
454 Объявляет — register int i, j, k, l, n;
455 Объявляет — double wu;
457 Цикл — for (i = 0; i < pst->T; i++)
458   Записывает в pst->r[i] значение pst->mseq[i][m]
459   Записывает в pst->R[i][0] значение pst->ivseq[i][m]
461   Цикл — for (j = 1; j < pst->width; j++)
461     Записывает в pst->R[i][j] значение 0.0
463   Цикл — for (j = 1; j < pst->dw.num; j++)
464     Цикл — for (k = pst->dw.width[j][0]; k <= pst->dw.width[j][1]; k++)
465       Записывает в n значение i + k
466       Если (n >= 0 && n < pst->T && pst->dw.coef[j][-k] != 0.0)
467         Записывает в l значение j * (pst->order + 1) + m
468         Обновляет pst->r[i] операцией += с pst->dw.coef[j][-k] * pst->mseq[n][l]
469         Записывает в wu значение pst->dw.coef[j][-k] * pst->ivseq[n][l]
471         Цикл — for (l = 0; l < pst->width; l++)
472           Записывает в n значение l-k
473           Если (n <= pst->dw.width[j][1] && i + l < pst->T && pst->dw.coef[j][n] != 0.0)
475             Обновляет pst->R[i][l] операцией += с wu * pst->dw.coef[j][n]
482 Завершает вызов без значения
```

<a id="sym-331413"></a>

## Choleski

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_mlpg.c, строка 486 · function

```
void Choleski(PStreamChol * pst)
```

AST · строки 486–512

```
488 Объявляет — register int t, j, k;
490 Записывает в pst->R[0][0] значение sqrt(pst->R[0][0])
492 Цикл — for (j = 1; j < pst->width; j++)
492   Обновляет pst->R[0][j] операцией /= с pst->R[0][0]
494 Цикл — for (t = 1; t < pst->T; t++)
495   Цикл — for (j = 1; j < pst->width; j++)
496     Если (t - j >= 0)
497       Обновляет pst->R[t][0] операцией -= с pst->R[t - j][j] * pst->R[t - j][j]
499   Записывает в pst->R[t][0] значение sqrt(pst->R[t][0])
501   Цикл — for (j = 1; j < pst->width; j++)
502     Цикл — for (k = 0; k < pst->dw.maxw[WRIGHT]; k++)
503       Если (j != pst->width - 1)
504         Обновляет pst->R[t][j] операцией -= с pst->R[t - k - 1][j - k] * pst->R[t - k - 1][j + 1]
507     Обновляет pst->R[t][j] операцией /= с pst->R[t][0]
511 Завершает вызов без значения
```

<a id="sym-331414"></a>

## Choleski_forward

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_mlpg.c, строка 515 · function

```
void Choleski_forward(PStreamChol * pst)
```

AST · строки 515–531

```
517 Объявляет — register int t, j;
518 Объявляет — double hold;
520 Записывает в pst->g[0] значение pst->r[0] / pst->R[0][0]
522 Цикл — for (t=1; t < pst->T; t++)
523   Записывает в hold значение 0.0
524   Цикл — for (j = 1; j < pst->width; j++)
525     Если (t - j >= 0 && pst->R[t - j][j] != 0.0)
526       Обновляет hold операцией += с pst->R[t - j][j] * pst->g[t - j]
527   Записывает в pst->g[t] значение (pst->r[t] - hold) / pst->R[t][0]
530 Завершает вызов без значения
```

<a id="sym-331415"></a>

## Choleski_backward

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_mlpg.c, строка 534 · function

```
void Choleski_backward(PStreamChol * pst,const int m)
```

AST · строки 534–550

```
536 Объявляет — register int t, j;
537 Объявляет — double hold;
539 Записывает в pst->c[pst->T - 1][m] значение pst->g[pst->T - 1] / pst->R[pst->T - 1][0]
541 Цикл — for (t = pst->T - 2; t >= 0; t--)
542   Записывает в hold значение 0.0
543   Цикл — for (j = 1; j < pst->width; j++)
544     Если (t + j < pst->T && pst->R[t][j] != 0.0)
545       Обновляет hold операцией += с pst->R[t][j] * pst->c[t + j][m]
546   Записывает в pst->c[t][m] значение (pst->g[t] - hold) / pst->R[t][0]
549 Завершает вызов без значения
```

<a id="sym-331416"></a>

## xget_detvec_diamat2inv

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_mlpg.c, строка 701 · function

```
DVECTOR xget_detvec_diamat2inv(DMATRIX covmat)
```

AST · строки 701–734

```
703 Объявляет — long dim, clsnum;
704 Объявляет — long i, j;
705 Объявляет — double det;
706 Объявляет — DVECTOR detvec = NODATA;
713 Объявляет — double magic_covariance = 0.0962;
715 Записывает в clsnum значение covmat->row
716 Записывает в dim значение covmat->col
718 Записывает в detvec значение xdvalloc(clsnum)
719 Цикл — for (i = 0; i < clsnum; i++)
720   Цикл — for (j = 0, det = 1.0; j < dim; j++)
721     Обновляет det операцией *= с covmat->data[i][j]
722     Если (det > 0.0)
723       Записывает в covmat->data[i][j] значение 1.0 / covmat->data[i][j]
724     Иначе
725       Записывает в covmat->data[i][j] значение 1.0 / magic_covariance
726       Записывает в det значение pow(magic_covariance, j+1)
730   Записывает в detvec->data[i] значение det
733 Возвращает detvec
```

<a id="sym-331417"></a>

## get_gauss_full

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_mlpg.c, строка 736 · function

```
double get_gauss_full(long clsidx,DVECTOR vec,DVECTOR detvec,DMATRIX weightmat,DMATRIX meanvec,DMATRIX invcovmat)
```

AST · строки 736–755

```
743 Объявляет — double gauss;
745 Если (detvec->data[clsidx] <= 0.0)
746   Вызывает cst_errmsg("#error: det <= 0.0\n")
747   Вызывает cst_error()
750 Записывает в gauss значение weightmat->data[clsidx][0] / sqrt(pow(2.0 * PI, (double)vec->length) * detvec->data[clsidx]) * exp(-1.0 * cal_xmcxmc(clsidx, vec, meanvec, invcovmat) / 2.0)
754 Возвращает gauss
```

<a id="sym-331418"></a>

## cal_xmcxmc

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_mlpg.c, строка 757 · function

```
double cal_xmcxmc(long clsidx,DVECTOR x,DMATRIX mm,DMATRIX cm)
```

AST с фрагментами · строки 757–785

```
762 Объявляет — long clsnum, k, l, b, dim;
763 Объявляет — double *vec = NULL;
764 Объявляет — double td, d;
766 Записывает в dim значение x->length
767 Записывает в clsnum значение mm->row
768 Записывает в b значение clsidx * dim
769 Если (mm->col != dim || cm->col != dim || clsnum * dim != cm->row)
770   Вызывает cst_errmsg("Error cal_xmcxmc: different dimension\n")
771   Вызывает cst_error()
775 Записывает в vec значение mlpg_alloc((int)dim, double)
776 Цикл — for (k = 0; k < dim; k++)
776   Записывает в vec[k] значение x->data[k] - mm->data[clsidx][k]
777 Цикл — for (k = 0, d = 0.0; k < dim; k++)
778   Цикл — for (l = 0, td = 0.0; l < dim; l++)
778     Обновляет td операцией += с vec[l] * cm->data[l + b][k]
779   Обновляет d операцией += с td * vec[k]
782 Вызывает mlpg_free(vec)
782 Записывает в vec значение NULL
784 Возвращает d
```

<a id="sym-331419"></a>

## get_gauss_dia

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_mlpg.c, строка 815 · function

```
double get_gauss_dia(long clsidx,DVECTOR vec,DVECTOR detvec,DMATRIX weightmat,DMATRIX meanmat,DMATRIX invcovmat)
```

AST · строки 815–840

```
822 Объявляет — double gauss, sb;
823 Объявляет — long k;
825 Если (detvec->data[clsidx] <= 0.0)
826   Вызывает cst_errmsg("#error: det <= 0.0\n")
827   Вызывает cst_error()
830 Цикл — for (k = 0, gauss = 0.0; k < vec->length; k++)
831   Записывает в sb значение vec->data[k] - meanmat->data[clsidx][k]
832   Обновляет gauss операцией += с sb * invcovmat->data[clsidx][k] * sb
835 Записывает в gauss значение weightmat->data[clsidx][0] / sqrt(pow(2.0 * PI, (double)vec->length) * detvec->data[clsidx]) * exp(-gauss / 2.0)
839 Возвращает gauss
```

<a id="sym-331420"></a>

## pst_free

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_mlpg.c, строка 842 · function

```
void pst_free(PStreamChol * pst)
```

AST · строки 842–870

```
844 Объявляет — int i;
846 Цикл — for (i=0; i<pst->dw.num; i++)
847   Вызывает mlpg_free(pst->dw.width[i])
848 Вызывает mlpg_free(pst->dw.width)
848 Записывает в pst->dw.width значение NULL
849 Цикл — for (i=0; i<pst->dw.num; i++)
850   Вызывает mlpg_free(pst->dw.coef_ptrs[i])
851 Вызывает mlpg_free(pst->dw.coef)
851 Записывает в pst->dw.coef значение NULL
852 Вызывает mlpg_free(pst->dw.coef_ptrs)
852 Записывает в pst->dw.coef_ptrs значение NULL
854 Цикл — for (i=0; i<pst->T; i++)
855   Вызывает mlpg_free(pst->mseq[i])
856 Вызывает mlpg_free(pst->mseq)
857 Цикл — for (i=0; i<pst->T; i++)
858   Вызывает mlpg_free(pst->ivseq[i])
859 Вызывает mlpg_free(pst->ivseq)
860 Цикл — for (i=0; i<pst->T; i++)
861   Вызывает mlpg_free(pst->R[i])
862 Вызывает mlpg_free(pst->R)
863 Вызывает mlpg_free(pst->r)
864 Вызывает mlpg_free(pst->g)
865 Цикл — for (i=0; i<pst->T; i++)
866   Вызывает mlpg_free(pst->c[i])
867 Вызывает mlpg_free(pst->c)
869 Завершает вызов без значения
```

<a id="sym-331421"></a>

## mlpg

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_mlpg.c, строка 872 · function

```
cst_track * mlpg(const cst_track * param_track,cst_cg_db * cg_db)
```

AST · строки 872–946

```
875 Объявляет — MLPGPARA param = NODATA;
876 Объявляет — cst_track *out;
877 Объявляет — int dim, dim_st;
879 Объявляет — int i,j;
880 Объявляет — int nframes;
881 Объявляет — PStreamChol pst;
883 Записывает в nframes значение param_track->num_frames
884 Записывает в dim значение (param_track->num_channels/2)-1
885 Записывает в dim_st значение dim/2
886 Записывает в out значение new_track()
887 Вызывает cst_track_resize(out,nframes,dim_st+1)
889 Записывает в param значение xmlpgpara_init(dim,dim_st,nframes,nframes)
892 Записывает в param->clsidxv значение xlvalloc(nframes)
893 Цикл — for (i=0; i<nframes; i++)
894   Записывает в param->clsidxv->data[i] значение i
897 Записывает в param->stm значение xdmalloc(nframes,dim_st)
898 Цикл — for (i=0; i<nframes; i++)
900   Цикл — for (j=0; j<dim_st; j++)
901     Записывает в param->stm->data[i][j] значение param_track->frames[i][(j+1)*2]
905 Цикл — for (i=0; i<nframes; i++)
906   Цикл — for (j=0; j<dim_st; j++)
907     Записывает в param->mean->data[i][j] значение param_track->frames[i][(j+1)*2]
910 Вызывает InitPStreamChol(&pst, cg_db->dynwin, cg_db->dynwinsize, dim_st-1, nframes)
911 Записывает в param->pdf значение xdmalloc(nframes,dim*2)
912 Записывает в param->cov значение xdmalloc(nframes,dim)
913 Цикл — for (i=0; i<nframes; i++)
914   Цикл — for (j=0; j<dim; j++)
915     Записывает в param->cov->data[i][j] значение param_track->frames[i][(j+1)*2+1] * param_track->frames[i][(j+1)*2+1]
918 Записывает в param->detvec значение xget_detvec_diamat2inv(param->cov)
923 Вызывает get_dltmat(param->stm, &pst.dw, 1, param->dltm)
925 Вызывает get_like_pdfseq_vit(dim, dim_st, nframes, nframes, param, param_track->frames, XTRUE)
930 Вызывает mlgparaChol(param->pdf, &pst, param->stm)
933 Цикл — for (i=0; i<nframes; i++)
935   Записывает в out->times[i] значение param_track->times[i]
936   Записывает в out->frames[i][0] значение param_track->frames[i][0]
937   Цикл — for (j=0; j<dim_st; j++)
938     Записывает в out->frames[i][j+1] значение param->stm->data[i][j]
942 Вызывает xmlpgparafree(param)
943 Вызывает pst_free(&pst)
945 Возвращает out
```

<a id="sym-331422"></a>

## xmlpgpara_init

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_mlpg.h, строка 159 · prototype

```
MLPGPARA xmlpgpara_init(int dim,int dim2,int dnum,int clsnum)
```

[Разбор связанной реализации](symbols-0332.md#sym-331402)

<a id="sym-331423"></a>

## xmlpgparafree

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_mlpg.h, строка 160 · prototype

```
void xmlpgparafree(MLPGPARA param)
```

[Разбор связанной реализации](symbols-0332.md#sym-331403)

<a id="sym-331424"></a>

## get_like_pdfseq_vit

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_mlpg.h, строка 161 · prototype

```
double get_like_pdfseq_vit(int dim,int dim2,int dnum,int clsnum,MLPGPARA param,float ** model,XBOOL dia_flag)
```

[Разбор связанной реализации](symbols-0332.md#sym-331404)

<a id="sym-331425"></a>

## get_dltmat

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_mlpg.h, строка 169 · prototype

```
void get_dltmat(DMATRIX mat,DWin * dw,int dno,DMATRIX dmat)
```

[Разбор связанной реализации](symbols-0332.md#sym-331405)

<a id="sym-331426"></a>

## dcalloc

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_mlpg.h, строка 172 · prototype

```
double * dcalloc(int x,int xoff)
```

[Разбор связанной реализации](symbols-0332.md#sym-331406)

<a id="sym-331427"></a>

## ddcalloc

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_mlpg.h, строка 173 · prototype

```
double ** ddcalloc(int x,int y,int xoff,int yoff)
```

[Разбор связанной реализации](symbols-0332.md#sym-331407)

<a id="sym-331428"></a>

## InitDWin

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_mlpg.h, строка 179 · prototype

```
void InitDWin(PStreamChol * pst,const float * dynwin,int fsize)
```

[Разбор связанной реализации](symbols-0332.md#sym-331408)

Комментарий исходника

```
Diagonal Covariance Version
```

<a id="sym-331429"></a>

## InitPStreamChol

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_mlpg.h, строка 180 · prototype

```
void InitPStreamChol(PStreamChol * pst,const float * dynwin,int fsize,int order,int T)
```

[Разбор связанной реализации](symbols-0332.md#sym-331409)

<a id="sym-331430"></a>

## mlgparaChol

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_mlpg.h, строка 182 · prototype

```
void mlgparaChol(DMATRIX pdf,PStreamChol * pst,DMATRIX mlgp)
```

[Разбор связанной реализации](symbols-0332.md#sym-331410)

<a id="sym-331431"></a>

## mlpgChol

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_mlpg.h, строка 183 · prototype

```
void mlpgChol(PStreamChol * pst)
```

[Разбор связанной реализации](symbols-0332.md#sym-331411)

<a id="sym-331432"></a>

## calc_R_and_r

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_mlpg.h, строка 184 · prototype

```
void calc_R_and_r(PStreamChol * pst,const int m)
```

[Разбор связанной реализации](symbols-0332.md#sym-331412)

<a id="sym-331433"></a>

## Choleski

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_mlpg.h, строка 185 · prototype

```
void Choleski(PStreamChol * pst)
```

[Разбор связанной реализации](symbols-0332.md#sym-331413)

<a id="sym-331434"></a>

## Choleski_forward

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_mlpg.h, строка 186 · prototype

```
void Choleski_forward(PStreamChol * pst)
```

[Разбор связанной реализации](symbols-0332.md#sym-331414)

<a id="sym-331435"></a>

## Choleski_backward

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_mlpg.h, строка 187 · prototype

```
void Choleski_backward(PStreamChol * pst,const int m)
```

[Разбор связанной реализации](symbols-0332.md#sym-331415)

<a id="sym-331436"></a>

## get_gauss_full

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_mlpg.h, строка 223 · prototype

```
double get_gauss_full(long clsidx,DVECTOR vec,DVECTOR detvec,DMATRIX weightmat,DMATRIX meanvec,DMATRIX invcovmat)
```

[Разбор связанной реализации](symbols-0332.md#sym-331417)

<a id="sym-331437"></a>

## get_gauss_dia

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_mlpg.h, строка 229 · prototype

```
double get_gauss_dia(long clsidx,DVECTOR vec,DVECTOR detvec,DMATRIX weightmat,DMATRIX meanmat,DMATRIX invcovmat)
```

[Разбор связанной реализации](symbols-0332.md#sym-331419)

<a id="sym-331438"></a>

## cal_xmcxmc

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_mlpg.h, строка 235 · prototype

```
double cal_xmcxmc(long clsidx,DVECTOR x,DMATRIX mm,DMATRIX cm)
```

[Разбор связанной реализации](symbols-0332.md#sym-331418)

<a id="sym-331439"></a>

## mlpg

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_mlpg.h, строка 246 · prototype

```
cst_track * mlpg(const cst_track * param_track,cst_cg_db * cg_db)
```

[Разбор связанной реализации](symbols-0332.md#sym-331421)

Комментарий исходника

```
User level function
```

<a id="sym-331440"></a>

## synthesis_body

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_mlsa.c, строка 81 · prototype

```
cst_wave * synthesis_body(const cst_track * params,const cst_track * str,double fs,double framem,cst_cg_db * cg_db,cst_audio_streaming_info * asi,int mlsa_speed_param)
```

[Разбор связанной реализации](symbols-0332.md#sym-331442)

<a id="sym-331441"></a>

## mlsa_resynthesis

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_mlsa.c, строка 88 · function

```
cst_wave * mlsa_resynthesis(const cst_track * params,const cst_track * str,cst_cg_db * cg_db,cst_audio_streaming_info * asi,int mlsa_speed_param)
```

AST · строки 88–107

```
95 Объявляет — cst_wave *wave = 0;
96 Объявляет — int sr = cg_db->sample_rate;
97 Объявляет — double shift;
99 Если (params->num_frames > 1)
100   Записывает в shift значение 1000.0*(params->times[1]-params->times[0])
101 Иначе
102   Записывает в shift значение 5.0
104 Записывает в wave значение synthesis_body(params,str,sr,shift,cg_db,asi,mlsa_speed_param)
106 Возвращает wave
```

<a id="sym-331442"></a>

## synthesis_body

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_mlsa.c, строка 109 · function

```
cst_wave * synthesis_body(const cst_track * params,const cst_track * str,double fs,double framem,cst_cg_db * cg_db,cst_audio_streaming_info * asi,int mlsa_speed_param)
```

AST с фрагментами · строки 109–185

```
117 Объявляет — long t, pos;
118 Объявляет — int framel, i;
119 Объявляет — double f0;
120 Объявляет — VocoderSetup vs;
121 Объявляет — cst_wave *wave = 0;
122 Объявляет — double *mcep;
123 Объявляет — int stream_mark;
124 Объявляет — int rc = CST_AUDIO_STREAM_CONT;
125 Объявляет — int num_mcep;
126 Объявляет — double ffs = fs;
128 Записывает в num_mcep значение params->num_channels-1
129 Если ((num_mcep > mlsa_speed_param) && ((num_mcep - mlsa_speed_param) > 4))
133   Обновляет num_mcep операцией -= с mlsa_speed_param
134 Записывает в framel значение (int)(0.5 + (framem * ffs / 1000.0))
135 Вызывает init_vocoder(ffs, framel, num_mcep, &vs, cg_db)
137 Если (str != NULL)
138   Записывает в vs.gauss значение MFALSE
141 Записывает в wave значение new_wave()
142 Вызывает cst_wave_resize(wave,params->num_frames * framel,1)
143 Записывает в wave->sample_rate значение fs
145 Записывает в mcep значение cst_alloc(double,num_mcep+1)
147 Цикл — for (t = 0, stream_mark = pos = 0; (rc == CST_AUDIO_STREAM_CONT) && (t < params->num_frames); t++)
151   Записывает в f0 значение (double)params->frames[t][0]
152   Цикл — for (i=1; i<num_mcep+1; i++)
153     Записывает в mcep[i-1] значение params->frames[t][i]
154   Записывает в mcep[i-1] значение 0
156   Если (str)
157     Вызывает vocoder(f0, mcep, str->frames[t], num_mcep, cg_db, &vs, wave, &pos)
158   Иначе
159     Вызывает vocoder(f0, mcep, NULL, num_mcep, cg_db, &vs, wave, &pos)
161   Если (asi && (pos-stream_mark > asi->min_buffsize))
163     Записывает в rc значение (*asi->asc)(wave,stream_mark,pos-stream_mark,0,asi)
164     Записывает в stream_mark значение pos
167 Записывает в wave->num_samples значение pos
169 Если (asi && (rc == CST_AUDIO_STREAM_CONT))
171   Вызывает (*asi->asc)(wave,stream_mark,pos-stream_mark,1,asi)
175 Вызывает cst_free(mcep)
176 Вызывает free_vocoder(&vs)
178 Если (rc == CST_AUDIO_STREAM_STOP)
180   Вызывает delete_wave(wave)
181   Возвращает NULL
183 Иначе
184   Возвращает wave
```

<a id="sym-331443"></a>

## init_vocoder

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_mlsa.c, строка 187 · function

```
void init_vocoder(double fs,int framel,int m,VocoderSetup * vs,cst_cg_db * cg_db)
```

AST с фрагментами · строки 187–236

```
191 Записывает в vs->fprd значение framel
192 Записывает в vs->iprd значение 1
193 Записывает в vs->seed значение 1
194 Ветка препроцессора — #ifdef SPEED_HACK
196   Записывает в vs->pd значение 4
197   Ветка препроцессора — #else
198     Записывает в vs->pd значение 5
201 Записывает в vs->next значение 1
202 Записывает в vs->gauss значение MTRUE
205 Записывает в vs->pade[ 0] значение 1.0
206 Записывает в vs->pade[ 1] значение 1.0
206 Записывает в vs->pade[ 2] значение 0.0
207 Записывает в vs->pade[ 3] значение 1.0
207 Записывает в vs->pade[ 4] значение 0.0
207 Записывает в vs->pade[ 5] значение 0.0
208 Записывает в vs->pade[ 6] значение 1.0
208 Записывает в vs->pade[ 7] значение 0.0
208 Записывает в vs->pade[ 8] значение 0.0
208 Записывает в vs->pade[ 9] значение 0.0
209 Записывает в vs->pade[10] значение 1.0
209 Записывает в vs->pade[11] значение 0.4999273
209 Записывает в vs->pade[12] значение 0.1067005
209 Записывает в vs->pade[13] значение 0.01170221
209 Записывает в vs->pade[14] значение 0.0005656279
210 Записывает в vs->pade[15] значение 1.0
210 Записывает в vs->pade[16] значение 0.4999391
210 Записывает в vs->pade[17] значение 0.1107098
210 Записывает в vs->pade[18] значение 0.01369984
210 Записывает в vs->pade[19] значение 0.0009564853
211 Записывает в vs->pade[20] значение 0.00003041721
213 Записывает в vs->rate значение fs
214 Записывает в vs->c значение cst_alloc(double,3 * (m + 1) + 3 * (vs->pd + 1) + vs->pd * (m + 2))
216 Записывает в vs->p1 значение -1
217 Записывает в vs->sw значение 0
218 Записывает в vs->x значение 0x55555555
221 Записывает в vs->mc значение NULL
222 Записывает в vs->o значение 0
223 Записывает в vs->d значение NULL
224 Записывает в vs->irleng значение 64
227 Записывает в vs->ME_order значение cg_db->ME_order
228 Записывает в vs->ME_num значение cg_db->ME_num
229 Записывает в vs->hpulse значение cst_alloc(double,vs->ME_order)
230 Записывает в vs->hnoise значение cst_alloc(double,vs->ME_order)
231 Записывает в vs->xpulsesig значение cst_alloc(double,vs->ME_order)
232 Записывает в vs->xnoisesig значение cst_alloc(double,vs->ME_order)
233 Записывает в vs->h значение cg_db->me_h
235 Завершает вызов без значения
```

<a id="sym-331444"></a>

## plus_or_minus_one

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_mlsa.c, строка 238 · function

```
double plus_or_minus_one()
```

AST · строки 238–246

```
242 Если (rand() > RAND_MAX/2.0)
243   Возвращает 1.0
244 Иначе
245   Возвращает -1.0
```

<a id="sym-331445"></a>

## vocoder

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_mlsa.c, строка 248 · function

```
void vocoder(double p,double * mc,const float * str,int m,cst_cg_db * cg_db,VocoderSetup * vs,cst_wave * wav,long * pos)
```

AST · строки 248–394

```
253 Объявляет — double inc, x, e1, e2;
254 Объявляет — int i, j, k;
255 Объявляет — double xpulse, xnoise;
256 Объявляет — double fxpulse, fxnoise;
257 Объявляет — float gain=1.0;
259 Если (cg_db->gain != 0.0)
260   Записывает в gain значение cg_db->gain
262 Если (str != NULL)
265   Цикл — for (i=0; i<vs->ME_order; i++)
267     Записывает в vs->hpulse[i] значение vs->hnoise[i] = 0.0
268     Цикл — for (j=0; j<vs->ME_num; j++)
270       Обновляет vs->hpulse[i] операцией += с str[j] * vs->h[j][i]
271       Обновляет vs->hnoise[i] операцией += с (1 - str[j]) * vs->h[j][i]
276 Если (p != 0.0)
277   Записывает в p значение vs->rate / p
279 Если (vs->p1 < 0)
280   Если (vs->gauss & (vs->seed != 1))
281     Записывает в vs->next значение srnd((unsigned)vs->seed)
283   Записывает в vs->p1 значение p
284   Записывает в vs->pc значение vs->p1
285   Записывает в vs->cc значение vs->c + m + 1
286   Записывает в vs->cinc значение vs->cc + m + 1
287   Записывает в vs->d1 значение vs->cinc + m + 1
289   Вызывает mc2b(mc, vs->c, m, cg_db->mlsa_alpha)
291   Если (cg_db->mlsa_beta > 0.0 && m > 1)
292     Записывает в e1 значение b2en(vs->c, m, cg_db->mlsa_alpha, vs)
293     Обновляет vs->c[1] операцией -= с cg_db->mlsa_beta * cg_db->mlsa_alpha * mc[2]
294     Цикл — for (k=2;k<=m;k++)
295       Обновляет vs->c[k] операцией *= с (1.0 + cg_db->mlsa_beta)
296     Записывает в e2 значение b2en(vs->c, m, cg_db->mlsa_alpha, vs)
297     Обновляет vs->c[0] операцией += с log(e1/e2)/2
300   Завершает вызов без значения
303 Вызывает mc2b(mc, vs->cc, m, cg_db->mlsa_alpha)
305 Если (cg_db->mlsa_beta>0.0 && m > 1)
306   Записывает в e1 значение b2en(vs->cc, m, cg_db->mlsa_alpha, vs)
307   Обновляет vs->cc[1] операцией -= с cg_db->mlsa_beta * cg_db->mlsa_alpha * mc[2]
308   Цикл — for (k = 2; k <= m; k++)
309     Обновляет vs->cc[k] операцией *= с (1.0 + cg_db->mlsa_beta)
310   Записывает в e2 значение b2en(vs->cc, m, cg_db->mlsa_alpha, vs)
311   Обновляет vs->cc[0] операцией += с log(e1 / e2) / 2.0
314 Цикл — for (k=0; k<=m; k++)
315   Записывает в vs->cinc[k] значение (vs->cc[k] - vs->c[k]) * (double)vs->iprd / (double)vs->fprd
318 Если (vs->p1!=0.0 && p!=0.0)
319   Записывает в inc значение (p - vs->p1) * (double)vs->iprd / (double)vs->fprd
320 Иначе
321   Записывает в inc значение 0.0
322   Записывает в vs->pc значение p
323   Записывает в vs->p1 значение 0.0
326 Цикл — for (j = vs->fprd, i = (vs->iprd + 1) / 2; j--;)
327   Если (vs->p1 == 0.0)
328     Если (vs->gauss)
329       Записывает в x значение (double) nrandom(vs)
330     Иначе
331       Записывает в x значение plus_or_minus_one()
332     Если (str != NULL)
334       Записывает в xnoise значение x
335       Записывает в xpulse значение 0.0
337   Иначе
338     Если ((vs->pc += 1.0) >= vs->p1)
339       Записывает в x значение sqrt (vs->p1)
340       Записывает в vs->pc значение vs->pc - vs->p1
341     Иначе
342       Записывает в x значение 0.0
344     Если (str != NULL)
346       Записывает в xpulse значение x
347       Записывает в xnoise значение plus_or_minus_one()
353   Если (str != NULL)
355     Записывает в fxpulse значение fxnoise = 0.0
356     Цикл — for (k=vs->ME_order-1; k>0; k--)
358       Обновляет fxpulse операцией += с vs->hpulse[k] * vs->xpulsesig[k]
359       Обновляет fxnoise операцией += с vs->hnoise[k] * vs->xnoisesig[k]
361       Записывает в vs->xpulsesig[k] значение vs->xpulsesig[k-1]
362       Записывает в vs->xnoisesig[k] значение vs->xnoisesig[k-1]
364     Обновляет fxpulse операцией += с vs->hpulse[0] * xpulse
365     Обновляет fxnoise операцией += с vs->hnoise[0] * xnoise
366     Записывает в vs->xpulsesig[0] значение xpulse
367     Записывает в vs->xnoisesig[0] значение xnoise
369     Записывает в x значение fxpulse + fxnoise
372   Если (cg_db->sample_rate == 8000)
374     Обновляет x операцией *= с exp(vs->c[0])*2.0
375   Иначе
376     Обновляет x операцией *= с exp(vs->c[0])*gain
378   Записывает в x значение mlsadf(x, vs->c, m, cg_db->mlsa_alpha, vs->pd, vs->d1, vs)
380   Записывает в wav->samples[*pos] значение (short)x
381   Обновляет *pos операцией += с 1
383   Если (!--i)
384     Обновляет vs->p1 операцией += с inc
385     Цикл — for (k = 0; k <= m; k++)
385       Обновляет vs->c[k] операцией += с vs->cinc[k]
386     Записывает в i значение vs->iprd
390 Записывает в vs->p1 значение p
391 Вызывает memmove(vs->c,vs->cc,sizeof(double)*(m+1))
393 Завершает вызов без значения
```

<a id="sym-331446"></a>

## mlsadf

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_mlsa.c, строка 396 · function

```
double mlsadf(double x,double * b,int m,double a,int pd,double * d,VocoderSetup * vs)
```

AST · строки 396–405

```
399 Записывает в vs->ppade значение &(vs->pade[pd*(pd+1)/2])
401 Записывает в x значение mlsadf1 (x, b, m, a, pd, d, vs)
402 Записывает в x значение mlsadf2 (x, b, m, a, pd, &d[2*(pd+1)], vs)
404 Возвращает (x)
```

<a id="sym-331447"></a>

## mlsadf1

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_mlsa.c, строка 407 · function

```
double mlsadf1(double x,double * b,int m,double a,int pd,double * d,VocoderSetup * vs)
```

AST · строки 407–427

```
409 Объявляет — double v, out = 0.0, *pt, aa;
410 Объявляет — register int i;
412 Записывает в aa значение 1 - a*a
413 Записывает в pt значение &d[pd+1]
415 Цикл — for (i=pd; i>=1; i--)
416   Записывает в d[i] значение aa*pt[i-1] + a*d[i]
417   Записывает в pt[i] значение d[i] * b[1]
418   Записывает в v значение pt[i] * vs->ppade[i]
419   Обновляет x операцией += с (1 & i) ? v : -v
420   Обновляет out операцией += с v
423 Записывает в pt[0] значение x
424 Обновляет out операцией += с x
426 Возвращает (out)
```

<a id="sym-331448"></a>

## mlsadf2

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_mlsa.c, строка 429 · function

```
double mlsadf2(double x,double * b,int m,double a,int pd,double * d,VocoderSetup * vs)
```

AST · строки 429–449

```
431 Объявляет — double v, out = 0.0, *pt;
432 Объявляет — register int i;
434 Записывает в pt значение &d[pd * (m+2)]
436 Цикл — for (i=pd; i>=1; i--)
437   Записывает в pt[i] значение mlsafir (pt[i-1], b, m, a, &d[(i-1)*(m+2)])
439   Записывает в v значение pt[i] * vs->ppade[i]
441   Обновляет x операцией += с (1&i) ? v : -v
442   Обновляет out операцией += с v
445 Записывает в pt[0] значение x
446 Обновляет out операцией += с x
448 Возвращает (out)
```

<a id="sym-331449"></a>

## mlsafir

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_mlsa.c, строка 451 · function

```
double mlsafir(double x,double * b,int m,double a,double * d)
```

AST · строки 451–470

```
453 Объявляет — double y = 0.0;
454 Объявляет — double aa;
455 Объявляет — register int i;
457 Записывает в aa значение 1 - a*a
459 Записывает в d[0] значение x
460 Записывает в d[1] значение aa*d[0] + a*d[1]
461 Цикл — for (i=2; i<= m; i++)
462   Записывает в d[i] значение d[i] + a*(d[i+1]-d[i-1])
463   Обновляет y операцией += с d[i]*b[i]
466 Цикл — for (i=m+1; i>1; i--)
467   Записывает в d[i] значение d[i-1]
469 Возвращает (y)
```

<a id="sym-331450"></a>

## nrandom

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_mlsa.c, строка 472 · function

```
double nrandom(VocoderSetup * vs)
```

AST · строки 472–491

```
474 Если (vs->sw == 0)
475   Записывает в vs->sw значение 1
476   Тело цикла — do
477     Записывает в vs->r1 значение 2.0 * rnd(&vs->next) - 1.0
478     Записывает в vs->r2 значение 2.0 * rnd(&vs->next) - 1.0
479     Записывает в vs->s значение vs->r1 * vs->r1 + vs->r2 * vs->r2
476   Условие продолжения — (vs->s > 1 || vs->s == 0)
482   Записывает в vs->s значение sqrt (-2 * log(vs->s) / vs->s)
484   Возвращает (vs->r1*vs->s)
486 Иначе
487   Записывает в vs->sw значение 0
489   Возвращает (vs->r2*vs->s)
```

<a id="sym-331451"></a>

## rnd

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_mlsa.c, строка 493 · function

```
double rnd(unsigned long * next)
```

AST · строки 493–501

```
495 Объявляет — double r;
497 Записывает в *next значение *next * 1103515245L + 12345
498 Записывает в r значение (*next / 65536L) % 32768L
500 Возвращает (r/RANDMAX)
```

<a id="sym-331452"></a>

## srnd

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_mlsa.c, строка 503 · function

```
unsigned long srnd(unsigned long seed)
```

AST · строки 503–506

```
505 Возвращает (seed)
```

<a id="sym-331453"></a>

## mc2b

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_mlsa.c, строка 509 · function

```
void mc2b(double * mc,double * b,int m,double a)
```

AST · строки 509–517

```
511 Записывает в b[m] значение mc[m]
513 Цикл — for (m--; m>=0; m--)
514   Записывает в b[m] значение mc[m] - a * b[m+1]
516 Завершает вызов без значения
```

<a id="sym-331454"></a>

## b2en

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_mlsa.c, строка 520 · function

```
double b2en(double * b,int m,double a,VocoderSetup * vs)
```

AST с фрагментами · строки 520–543

```
522 Объявляет — double en;
523 Объявляет — int k;
525 Если (vs->o<m)
526   Если (vs->mc != NULL)
527     Вызывает cst_free(vs->mc)
529   Операция — vs->mc = cst_alloc(double,(m + 1) + 2 * vs->irleng
530   Записывает в vs->cep значение vs->mc + m+1
531   Записывает в vs->ir значение vs->cep + vs->irleng
534 Вызывает b2mc(b, vs->mc, m, a)
535 Вызывает freqt(vs->mc, m, vs->cep, vs->irleng-1, -a, vs)
536 Вызывает c2ir(vs->cep, vs->irleng, vs->ir, vs->irleng)
537 Записывает в en значение 0.0
539 Цикл — for (k=0;k<vs->irleng;k++)
540   Обновляет en операцией += с vs->ir[k] * vs->ir[k]
542 Возвращает (en)
```

<a id="sym-331455"></a>

## b2mc

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_mlsa.c, строка 547 · function

```
void b2mc(double * b,double * mc,int m,double a)
```

AST · строки 547–559

```
549 Объявляет — double d, o;
551 Записывает в d значение mc[m] = b[m]
552 Цикл — for (m--; m>=0; m--)
553   Записывает в o значение b[m] + a * d
554   Записывает в d значение b[m]
555   Записывает в mc[m] значение o
558 Завершает вызов без значения
```

<a id="sym-331456"></a>

## freqt

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_mlsa.c, строка 562 · function

```
void freqt(double * c1,int m1,double * c2,int m2,double a,VocoderSetup * vs)
```

AST с фрагментами · строки 562–596

```
564 Объявляет — register int i, j;
565 Объявляет — double b;
567 Если (vs->d==NULL)
568   Записывает в vs->size значение m2
569   Записывает в vs->d значение cst_alloc(double,vs->size + vs->size + 2)
570   Записывает в vs->g значение vs->d+vs->size+1
573 Если (m2>vs->size)
574   Вызывает cst_free(vs->d)
575   Записывает в vs->size значение m2
576   Записывает в vs->d значение cst_alloc(double,vs->size + vs->size + 2)
577   Записывает в vs->g значение vs->d+vs->size+1
580 Записывает в b значение 1-a*a
581 Цикл — for (i=0; i<m2+1; i++)
582   Записывает в vs->g[i] значение 0.0
584 Цикл — for (i=-m1; i<=0; i++)
585   Если (0 <= m2)
586     Записывает в vs->g[0] значение c1[-i]+a*(vs->d[0]=vs->g[0])
587   Если (1 <= m2)
588     Записывает в vs->g[1] значение b*vs->d[0]+a*(vs->d[1]=vs->g[1])
589   Цикл — for (j=2; j<=m2; j++)
590     Записывает в vs->g[j] значение vs->d[j-1]+a*((vs->d[j]=vs->g[j])-vs->g[j-1])
593 Вызывает memmove(c2,vs->g,sizeof(double)*(m2+1))
595 Завершает вызов без значения
```

<a id="sym-331457"></a>

## c2ir

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_mlsa.c, строка 599 · function

```
void c2ir(double * c,int nc,double * h,int leng)
```

AST · строки 599–614

```
601 Объявляет — register int n, k, upl;
602 Объявляет — double d;
604 Записывает в h[0] значение exp(c[0])
605 Цикл — for (n=1; n<leng; n++)
606   Записывает в d значение 0
607   Записывает в upl значение (n>=nc) ? nc-1 : n
608   Цикл — for (k=1; k<=upl; k++)
609     Обновляет d операцией += с k*c[k]*h[n-k]
610   Записывает в h[n] значение d/n
613 Завершает вызов без значения
```

<a id="sym-331458"></a>

## free_vocoder

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_mlsa.c, строка 616 · function

```
void free_vocoder(VocoderSetup * vs)
```

AST · строки 616–641

```
619 Вызывает cst_free(vs->c)
620 Вызывает cst_free(vs->mc)
621 Вызывает cst_free(vs->d)
623 Записывает в vs->c значение NULL
624 Записывает в vs->mc значение NULL
625 Записывает в vs->d значение NULL
626 Записывает в vs->ppade значение NULL
627 Записывает в vs->cc значение NULL
628 Записывает в vs->cinc значение NULL
629 Записывает в vs->d1 значение NULL
630 Записывает в vs->g значение NULL
631 Записывает в vs->cep значение NULL
632 Записывает в vs->ir значение NULL
634 Вызывает cst_free(vs->hpulse)
635 Вызывает cst_free(vs->hnoise)
636 Вызывает cst_free(vs->xpulsesig)
637 Вызывает cst_free(vs->xnoisesig)
640 Завершает вызов без значения
```

<a id="sym-331459"></a>

## init_vocoder

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_mlsa.h, строка 108 · prototype

```
void init_vocoder(double fs,int framel,int m,VocoderSetup * vs,cst_cg_db * cg_db)
```

[Разбор связанной реализации](symbols-0332.md#sym-331443)

<a id="sym-331460"></a>

## vocoder

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_mlsa.h, строка 110 · prototype

```
void vocoder(double p,double * mc,const float * str,int m,cst_cg_db * cg_db,VocoderSetup * vs,cst_wave * wav,long * pos)
```

[Разбор связанной реализации](symbols-0332.md#sym-331445)

<a id="sym-331461"></a>

## mlsadf

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_mlsa.h, строка 114 · prototype

```
double mlsadf(double x,double * b,int m,double a,int pd,double * d,VocoderSetup * vs)
```

[Разбор связанной реализации](symbols-0332.md#sym-331446)

<a id="sym-331462"></a>

## mlsadf1

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_mlsa.h, строка 116 · prototype

```
double mlsadf1(double x,double * b,int m,double a,int pd,double * d,VocoderSetup * vs)
```

[Разбор связанной реализации](symbols-0332.md#sym-331447)

<a id="sym-331463"></a>

## mlsadf2

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_mlsa.h, строка 118 · prototype

```
double mlsadf2(double x,double * b,int m,double a,int pd,double * d,VocoderSetup * vs)
```

[Разбор связанной реализации](symbols-0332.md#sym-331448)

<a id="sym-331464"></a>

## mlsafir

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_mlsa.h, строка 120 · prototype

```
double mlsafir(double x,double * b,int m,double a,double * d)
```

[Разбор связанной реализации](symbols-0332.md#sym-331449)

<a id="sym-331465"></a>

## nrandom

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_mlsa.h, строка 121 · prototype

```
double nrandom(VocoderSetup * vs)
```

[Разбор связанной реализации](symbols-0332.md#sym-331450)

<a id="sym-331466"></a>

## rnd

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_mlsa.h, строка 122 · prototype

```
double rnd(unsigned long * next)
```

[Разбор связанной реализации](symbols-0332.md#sym-331451)

<a id="sym-331467"></a>

## srnd

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_mlsa.h, строка 123 · prototype

```
unsigned long srnd(unsigned long seed)
```

[Разбор связанной реализации](symbols-0332.md#sym-331452)

<a id="sym-331468"></a>

## mc2b

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_mlsa.h, строка 124 · prototype

```
void mc2b(double * mc,double * b,int m,double a)
```

[Разбор связанной реализации](symbols-0332.md#sym-331453)

<a id="sym-331469"></a>

## b2en

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_mlsa.h, строка 125 · prototype

```
double b2en(double * b,int m,double a,VocoderSetup * vs)
```

[Разбор связанной реализации](symbols-0332.md#sym-331454)

<a id="sym-331470"></a>

## b2mc

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_mlsa.h, строка 126 · prototype

```
void b2mc(double * b,double * mc,int m,double a)
```

[Разбор связанной реализации](symbols-0332.md#sym-331455)

<a id="sym-331471"></a>

## freqt

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_mlsa.h, строка 127 · prototype

```
void freqt(double * c1,int m1,double * c2,int m2,double a,VocoderSetup * vs)
```

[Разбор связанной реализации](symbols-0332.md#sym-331456)

<a id="sym-331472"></a>

## c2ir

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_mlsa.h, строка 129 · prototype

```
void c2ir(double * c,int nc,double * h,int leng)
```

[Разбор связанной реализации](symbols-0332.md#sym-331457)

<a id="sym-331473"></a>

## free_vocoder

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_mlsa.h, строка 131 · prototype

```
void free_vocoder(VocoderSetup * vs)
```

[Разбор связанной реализации](symbols-0332.md#sym-331458)

<a id="sym-331474"></a>

## cst_synthtilt

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_spamf0.c, строка 43 · prototype

```
void cst_synthtilt(const cst_cg_db * cg_db,const float start,const float peak,const float tiltamp,const float tiltdur,const float tilttilt,cst_track * ftrack)
```

[Разбор связанной реализации](symbols-0332.md#sym-331476)

<a id="sym-331475"></a>

## cst_spamf0

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_spamf0.c, строка 48 · function

```
cst_utterance * cst_spamf0(cst_utterance * utt)
```

AST · строки 48–105

```
50 Объявляет — cst_track *spamf0_track=NULL;
51 Объявляет — cst_track *param_track=NULL;
52 Объявляет — cst_item *s;
53 Объявляет — cst_cg_db *cg_db;
54 Объявляет — const cst_cart *acc_tree, *phrase_tree;
55 Объявляет — float end,f0val, syldur;
56 Объявляет — int num_frames,f,i;
57 Записывает в cg_db значение val_cg_db(utt_feat_val(utt,"cg_db"))
59 Записывает в spamf0_track значение new_track()
60 Вызывает cst_track_resize(spamf0_track, (utt_feat_int(utt,"param_track_num_frames")), 1)
63 Записывает в acc_tree значение cg_db->spamf0_accent_tree
64 Записывает в phrase_tree значение cg_db->spamf0_phrase_tree
65 Записывает в end значение 0.0
66 Записывает в num_frames значение 0
67 Цикл — for (s = utt_rel_head(utt,"Segment"); s; s=item_next(s))
69   Записывает в end значение ffeature_float(s,"end")
70   Если (cst_streq("pau",ffeature_string(s,"name")))
72     Записывает в f0val значение 0
74   Иначе
76     Записывает в f0val значение val_float(cart_interpret(s,phrase_tree))
79   Цикл — for ( ; ((num_frames * cg_db->frame_advance) <= end) && (num_frames < utt_feat_int(utt,"param_track_num_frames")); num_frames++)
81     Записывает в spamf0_track->frames[num_frames][0] значение f0val
85 Цикл — for (s=utt_rel_head(utt,"Syllable"); s; s=item_next(s))
87   Записывает в f значение val_int(cart_interpret(s,acc_tree))
88   Записывает в syldur значение ffeature_float(s,"R:SylStructure.daughtern.R:Segment.end") - ffeature_float(s,"R:SylStructure.daughter1.R:Segment.p.end")
90   Вызывает cst_synthtilt(cg_db, ffeature_float(s,"R:SylStructure.daughter1.R:Segment.p.end"), cg_db->spamf0_accent_vectors[f][0], cg_db->spamf0_accent_vectors[f][2], syldur, cg_db->spamf0_accent_vectors[f][6], spamf0_track)
98 Записывает в param_track значение val_track(utt_feat_val(utt,"param_track"))
99 Цикл — for (i=0;i<utt_feat_int(utt,"param_track_num_frames");i++)
101   Записывает в param_track->frames[i][0] значение spamf0_track->frames[i][0]
103 Вызывает delete_track(spamf0_track)
104 Возвращает utt
```

<a id="sym-331476"></a>

## cst_synthtilt

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_spamf0.c, строка 107 · function

```
void cst_synthtilt(const cst_cg_db * cg_db,const float start,const float peak,const float tiltamp,const float tiltdur,const float tilttilt,cst_track * ftrack)
```

AST · строки 107–142

```
112 Объявляет — float arise,afall,drise,dfall,i;
113 Объявляет — int num_frames;
114 Записывает в arise значение tiltamp*(1+tilttilt)/2
115 Записывает в afall значение tiltamp*(1-tilttilt)/2
116 Записывает в drise значение tiltdur*(1+tilttilt)/2
117 Записывает в dfall значение tiltdur*(1-tilttilt)/2
118 Записывает в num_frames значение (int)ceil((double)(start/cg_db->frame_advance))
120 Цикл — for (i=cg_db->frame_advance;((num_frames * cg_db->frame_advance)<(start+(drise/2))) ; num_frames++,i+=cg_db->frame_advance)
122   Обновляет ftrack->frames[num_frames][0] операцией += с peak - arise + (2 * arise * (i/drise) * (i/drise))
123   Записывает в ftrack->frames[num_frames][0] значение exp(ftrack->frames[num_frames][0])
125 Цикл — for (;((num_frames * cg_db->frame_advance)<(start+drise)) ; num_frames++,i+=cg_db->frame_advance)
127   Обновляет ftrack->frames[num_frames][0] операцией += с peak - 2 * arise * (1- (i/drise)) * (1- (i/drise))
128   Записывает в ftrack->frames[num_frames][0] значение exp(ftrack->frames[num_frames][0])
131 Цикл — for (i=cg_db->frame_advance;((num_frames * cg_db->frame_advance)<(start+drise+(dfall/2))) ; num_frames++,i+=cg_db->frame_advance)
133   Обновляет ftrack->frames[num_frames][0] операцией += с peak + afall - (2 * afall * (i/dfall) * (i/dfall)) - afall
134   Записывает в ftrack->frames[num_frames][0] значение exp(ftrack->frames[num_frames][0])
136 Цикл — for (;((num_frames * cg_db->frame_advance)<(start+drise+dfall)) ; num_frames++,i+=cg_db->frame_advance)
138   Обновляет ftrack->frames[num_frames][0] операцией += с peak + (2 * afall * (1- (i/dfall)) * (1- (i/dfall))) - afall
139   Записывает в ftrack->frames[num_frames][0] значение exp(ftrack->frames[num_frames][0])
141 Завершает вызов без значения
```

<a id="sym-331477"></a>

## cst_spamf0

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_spamf0.h, строка 40 · prototype

```
cst_utterance * cst_spamf0(cst_utterance * utt)
```

[Разбор связанной реализации](symbols-0332.md#sym-331475)

<a id="sym-331478"></a>

## xlvalloc

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_vc.c, строка 57 · function

```
LVECTOR xlvalloc(long length)
```

AST с фрагментами · строки 57–68

```
59 Объявляет — LVECTOR x;
61 Записывает в length значение MAX(length, 0)
62 Записывает в x значение cst_alloc(struct LVECTOR_STRUCT,1)
63 Записывает в x->data значение cst_alloc(long,MAX(length, 1))
64 Записывает в x->imag значение NULL
65 Записывает в x->length значение length
67 Возвращает x
```

<a id="sym-331479"></a>

## xlvfree

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_vc.c, строка 70 · function

```
void xlvfree(LVECTOR x)
```

AST · строки 70–83

```
72 Если (x != NULL)
73   Если (x->data != NULL)
74     Вызывает cst_free(x->data)
76   Если (x->imag != NULL)
77     Вызывает cst_free(x->imag)
79   Вызывает cst_free(x)
82 Завершает вызов без значения
```

<a id="sym-331480"></a>

## xdvalloc

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_vc.c, строка 85 · function

```
DVECTOR xdvalloc(long length)
```

AST с фрагментами · строки 85–96

```
87 Объявляет — DVECTOR x;
89 Записывает в length значение MAX(length, 0)
90 Записывает в x значение cst_alloc(struct DVECTOR_STRUCT,1)
91 Записывает в x->data значение cst_alloc(double,MAX(length, 1))
92 Записывает в x->imag значение NULL
93 Записывает в x->length значение length
95 Возвращает x
```

<a id="sym-331481"></a>

## xdvfree

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_vc.c, строка 98 · function

```
void xdvfree(DVECTOR x)
```

AST · строки 98–111

```
100 Если (x != NULL)
101   Если (x->data != NULL)
102     Вызывает cst_free(x->data)
104   Если (x->imag != NULL)
105     Вызывает cst_free(x->imag)
107   Вызывает cst_free(x)
110 Завершает вызов без значения
```

<a id="sym-331482"></a>

## dvialloc

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_vc.c, строка 113 · function

```
void dvialloc(DVECTOR x)
```

AST с фрагментами · строки 113–121

```
115 Если (x->imag != NULL)
116   Вызывает cst_free(x->imag)
118 Записывает в x->imag значение cst_alloc(double,x->length)
120 Завершает вызов без значения
```

<a id="sym-331483"></a>

## xdvcut

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_vc.c, строка 123 · function

```
DVECTOR xdvcut(DVECTOR x,long offset,long length)
```

AST · строки 123–150

```
125 Объявляет — long k;
126 Объявляет — long pos;
127 Объявляет — DVECTOR y;
129 Записывает в y значение xdvalloc(length)
130 Если (x->imag != NULL)
131   Вызывает dvialloc(y)
134 Цикл — for (k = 0; k < y->length; k++)
135   Записывает в pos значение k + offset
136   Если (pos >= 0 && pos < x->length)
137     Записывает в y->data[k] значение x->data[pos]
138     Если (y->imag != NULL)
139       Записывает в y->imag[k] значение x->imag[pos]
141   Иначе
142     Записывает в y->data[k] значение 0.0
143     Если (y->imag != NULL)
144       Записывает в y->imag[k] значение 0.0
149 Возвращает y
```

<a id="sym-331484"></a>

## xdmalloc

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_vc.c, строка 152 · function

```
DMATRIX xdmalloc(long row,long col)
```

AST с фрагментами · строки 152–166

```
154 Объявляет — DMATRIX matrix;
155 Объявляет — int i;
157 Записывает в matrix значение cst_alloc(struct DMATRIX_STRUCT,1)
158 Записывает в matrix->data значение cst_alloc(double *,row)
159 Цикл — for (i=0; i<row; i++)
160   Записывает в matrix->data[i] значение cst_alloc(double,col)
161 Записывает в matrix->imag значение NULL
162 Записывает в matrix->row значение row
163 Записывает в matrix->col значение col
165 Возвращает matrix
```

<a id="sym-331485"></a>

## xdmfree

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_vc.c, строка 168 · function

```
void xdmfree(DMATRIX matrix)
```

AST · строки 168–187

```
170 Объявляет — int i;
172 Если (matrix != NULL)
173   Если (matrix->data != NULL)
174     Цикл — for (i=0; i<matrix->row; i++)
175       Вызывает cst_free(matrix->data[i])
176     Вызывает cst_free(matrix->data)
178   Если (matrix->imag != NULL)
179     Цикл — for (i=0; i<matrix->row; i++)
180       Вызывает cst_free(matrix->imag[i])
181     Вызывает cst_free(matrix->imag)
183   Вызывает cst_free(matrix)
186 Завершает вызов без значения
```

<a id="sym-331486"></a>

## xdvinit

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_vc.c, строка 189 · function

```
DVECTOR xdvinit(double j,double incr,double n)
```

AST · строки 189–218

```
191 Объявляет — long k;
192 Объявляет — long num;
193 Объявляет — DVECTOR x;
195 Если ((incr > 0.0 && j > n) || (incr < 0.0 && j < n))
196   Записывает в x значение xdvnull()
197   Возвращает x
199 Если (incr == 0.0)
200   Записывает в num значение (long)n
201   Если (num <= 0)
202     Записывает в x значение xdvnull()
203     Возвращает x
205 Иначе
206   Записывает в num значение LABS((long)((n - j) / incr)) + 1
210 Записывает в x значение xdvalloc(num)
213 Цикл — for (k = 0; k < x->length; k++)
214   Записывает в x->data[k] значение j + (k * incr)
217 Возвращает x
```

<a id="sym-331487"></a>

## dvmax

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_vc.c, строка 221 · function

```
double dvmax(DVECTOR x,long * index)
```

AST · строки 221–241

```
223 Объявляет — long k;
224 Объявляет — long ind;
225 Объявляет — double max;
227 Записывает в ind значение 0
228 Записывает в max значение x->data[ind]
229 Цикл — for (k = 1; k < x->length; k++)
230   Если (max < x->data[k])
231     Записывает в ind значение k
232     Записывает в max значение x->data[k]
236 Если (index != NULL)
237   Записывает в *index значение ind
240 Возвращает max
```

<a id="sym-331488"></a>

## dvmin

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_vc.c, строка 243 · function

```
double dvmin(DVECTOR x,long * index)
```

AST · строки 243–263

```
245 Объявляет — long k;
246 Объявляет — long ind;
247 Объявляет — double min;
249 Записывает в ind значение 0
250 Записывает в min значение x->data[ind]
251 Цикл — for (k = 1; k < x->length; k++)
252   Если (min > x->data[k])
253     Записывает в ind значение k
254     Записывает в min значение x->data[k]
258 Если (index != NULL)
259   Записывает в *index значение ind
262 Возвращает min
```

<a id="sym-331489"></a>

## dvsum

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_vc.c, строка 265 · function

```
double dvsum(DVECTOR x)
```

AST · строки 265–275

```
267 Объявляет — long k;
268 Объявляет — double sum;
270 Цикл — for (k = 0, sum = 0.0; k < x->length; k++)
271   Обновляет sum операцией += с x->data[k]
274 Возвращает sum
```

<a id="sym-331490"></a>

## xlvalloc

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_vc.h, строка 79 · prototype

```
LVECTOR xlvalloc(long length)
```

[Разбор связанной реализации](symbols-0332.md#sym-331478)

<a id="sym-331491"></a>

## xlvfree

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_vc.h, строка 80 · prototype

```
void xlvfree(LVECTOR x)
```

[Разбор связанной реализации](symbols-0332.md#sym-331479)

<a id="sym-331492"></a>

## xdvalloc

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_vc.h, строка 81 · prototype

```
DVECTOR xdvalloc(long length)
```

[Разбор связанной реализации](symbols-0332.md#sym-331480)

<a id="sym-331493"></a>

## xdvcut

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_vc.h, строка 82 · prototype

```
DVECTOR xdvcut(DVECTOR x,long offset,long length)
```

[Разбор связанной реализации](symbols-0332.md#sym-331483)

<a id="sym-331494"></a>

## xdvfree

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_vc.h, строка 83 · prototype

```
void xdvfree(DVECTOR vector)
```

[Разбор связанной реализации](symbols-0332.md#sym-331481)

<a id="sym-331495"></a>

## dvmax

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_vc.h, строка 84 · prototype

```
double dvmax(DVECTOR x,long * index)
```

[Разбор связанной реализации](symbols-0332.md#sym-331487)

<a id="sym-331496"></a>

## dvmin

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_vc.h, строка 85 · prototype

```
double dvmin(DVECTOR x,long * index)
```

[Разбор связанной реализации](symbols-0332.md#sym-331488)

<a id="sym-331497"></a>

## xdmalloc

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_vc.h, строка 86 · prototype

```
DMATRIX xdmalloc(long row,long col)
```

[Разбор связанной реализации](symbols-0332.md#sym-331484)

<a id="sym-331498"></a>

## xdmfree

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_vc.h, строка 87 · prototype

```
void xdmfree(DMATRIX matrix)
```

[Разбор связанной реализации](symbols-0332.md#sym-331485)

<a id="sym-331499"></a>

## xdvinit

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_vc.h, строка 88 · prototype

```
DVECTOR xdvinit(double j,double incr,double n)
```

[Разбор связанной реализации](symbols-0332.md#sym-331486)

<a id="sym-331500"></a>

## dvsum

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/cg/cst_vc.h, строка 90 · prototype

```
double dvsum(DVECTOR x)
```

[Разбор связанной реализации](symbols-0332.md#sym-331489)

<a id="sym-331501"></a>

## CST_VAL_REGISTER_FUNCPTR

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/hrg/cst_ffeature.c, строка 46 · prototype

```
CST_VAL_REGISTER_FUNCPTR(ffunc,cst_ffunction)
```

[Одноимённые определения макроса](macros.md#macro-193)

<a id="sym-331502"></a>

## internal_ff

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/hrg/cst_ffeature.c, строка 50 · prototype

```
const void * internal_ff(const cst_item * item,const char * featpath,int type)
```

[Разбор связанной реализации](symbols-0332.md#sym-331508)

<a id="sym-331503"></a>

## ffeature_string

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/hrg/cst_ffeature.c, строка 53 · function

```
const char * ffeature_string(const cst_item * item,const char * featpath)
```

AST · строки 53–56

```
55 Возвращает val_string(ffeature(item,featpath))
```

<a id="sym-331504"></a>

## ffeature_int

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/hrg/cst_ffeature.c, строка 57 · function

```
int ffeature_int(const cst_item * item,const char * featpath)
```

AST · строки 57–60

```
59 Возвращает val_int(ffeature(item,featpath))
```

<a id="sym-331505"></a>

## ffeature_float

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/hrg/cst_ffeature.c, строка 61 · function

```
float ffeature_float(const cst_item * item,const char * featpath)
```

AST · строки 61–64

```
63 Возвращает val_float(ffeature(item,featpath))
```

<a id="sym-331506"></a>

## path_to_item

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/hrg/cst_ffeature.c, строка 66 · function

```
cst_item * path_to_item(const cst_item * item,const char * featpath)
```

AST · строки 66–69

```
68 Возвращает (cst_item *)internal_ff(item,featpath,1)
```

<a id="sym-331507"></a>

## ffeature

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/hrg/cst_ffeature.c, строка 71 · function

```
const cst_val * ffeature(const cst_item * item,const char * featpath)
```

AST · строки 71–74

```
73 Возвращает (cst_val *)internal_ff(item,featpath,0)
```

<a id="sym-331508"></a>

## internal_ff

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/hrg/cst_ffeature.c, строка 76 · function

```
const void * internal_ff(const cst_item * item,const char * featpath,int type)
```

AST · строки 76–188

```
79 Объявляет — const char *tk, *relation;
80 Объявляет — cst_utterance *utt;
81 Объявляет — const cst_item *pitem;
82 Объявляет — void *void_v;
83 Объявляет — const cst_val *ff;
84 Объявляет — cst_ffunction ffunc;
85 Объявляет — char tokenstring[200];
86 Объявляет — char *tokens[100];
87 Объявляет — int i,j;
90 Цикл — for (i=0; i<199 && featpath[i]; i++)
91   Записывает в tokenstring[i] значение featpath[i]
92 Записывает в tokenstring[i] значение '\0'
93 Записывает в tokens[0] значение tokenstring
94 Цикл — for (i=0,j=1; tokenstring[i]; i++)
96   Если (strchr(":.",tokenstring[i]))
98     Записывает в tokenstring[i] значение '\0'
99     Записывает в tokens[j] значение &tokenstring[i+1]
100     Операция — j++
103 Записывает в tokens[j] значение NULL
104 Записывает в j значение 0
105 Цикл — for (tk = tokens[j], pitem=item; pitem && (((type == 0) && tokens[j+1]) || ((type == 1) && tk)); j++, tk = tokens[j])
111   Если (cst_streq(tk,"n"))
112     Записывает в pitem значение item_next(pitem)
113   Иначе
113     Если (cst_streq(tk,"p"))
114       Записывает в pitem значение item_prev(pitem)
115     Иначе
115       Если (cst_streq(tk,"pp"))
117         Если (item_prev(pitem))
118           Записывает в pitem значение item_prev(item_prev(pitem))
119         Иначе
120           Записывает в pitem значение NULL
122       Иначе
122         Если (cst_streq(tk,"nn"))
124           Если (item_next(pitem))
125             Записывает в pitem значение item_next(item_next(pitem))
126           Иначе
127             Записывает в pitem значение NULL
129         Иначе
129           Если (cst_streq(tk,"parent"))
130             Записывает в pitem значение item_parent(pitem)
131           Иначе
131             Если ((cst_streq(tk,"daughter")) || (cst_streq(tk,"daughter1")))
133               Записывает в pitem значение item_daughter(pitem)
134             Иначе
134               Если (cst_streq(tk,"daughtern"))
135                 Записывает в pitem значение item_last_daughter(pitem)
136               Иначе
136                 Если (cst_streq(tk,"first"))
137                   Записывает в pitem значение item_first(pitem)
138                 Иначе
138                   Если (cst_streq(tk,"last"))
139                     Записывает в pitem значение item_last(pitem)
140                   Иначе
140                     Если (cst_streq(tk,"R"))
143                       Операция — j++
144                       Записывает в relation значение tokens[j]
145                       Записывает в pitem значение item_as(pitem,relation)
147                     Иначе
149                       Вызывает cst_errmsg("ffeature: unknown directive \"%s\" ignored\n",tk)
150                       Возвращает NULL
154 Если (type == 0)
156   Если (pitem && (utt = item_utt(pitem)))
157     Записывает в ff значение feat_val(utt->ffunctions,tk)
158   Иначе
159     Записывает в ff значение NULL
160   Записывает в void_v значение NULL
161   Если (!ff)
162     Записывает в void_v значение (void *)item_feat(pitem,tk)
163   Иначе
163     Если (pitem)
165       Записывает в ffunc значение val_ffunc(ff)
166       Записывает в void_v значение (void *)(*ffunc)(pitem)
168   Если (void_v == NULL)
170     Ветка препроцессора — #if 0
171       Если (pitem)
172         Вызывает printf("awb_debug didn't find %s in %s\n",tk, get_param_string(pitem->contents->features,"name","noname"))
174       Иначе
176         Если (cst_streq("gpos",tk))
177           Вызывает printf("awb_debug2\n")
178         Вызывает printf("awb_debug didn't find %s %s\n",tk,featpath)
181     Записывает в void_v значение (void *)&ffeature_default_val
184 Иначе
185   Записывает в void_v значение (void *)pitem
187 Возвращает void_v
```

<a id="sym-331509"></a>

## ff_register

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/hrg/cst_ffeature.c, строка 190 · function

```
void ff_register(cst_features * ffunctions,const char * name,cst_ffunction f)
```

AST · строки 190–199

```
194 Ветка препроцессора — #if 0
195   Если (feat_present(ffunctions, name))
196     Вызывает cst_errmsg("warning: ffunction %s redefined\n", name)
198 Вызывает feat_set(ffunctions, name, ffunc_val(f))
```

<a id="sym-331510"></a>

## ff_unregister

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/hrg/cst_ffeature.c, строка 201 · function

```
void ff_unregister(cst_features * ffunctions,const char * name)
```

Передаёт управление feat_remove с аргументами ffunctions, name. Сам вызов записан как отдельная инструкция.

AST · строки 201–204

```
203 Вызывает feat_remove(ffunctions, name)
```

<a id="sym-331511"></a>

## CST_VAL_REGISTER_TYPE_NODEL

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/hrg/cst_item.c, строка 46 · function

```
CST_VAL_REGISTER_TYPE_NODEL(relation,cst_relation)
```

Границы Ctags · строки 46–61

```
53 Объявляет — cst_item *ni;
55 Записывает в ni значение cst_utt_alloc(r->utterance, cst_item, 1)
56 Записывает в ni->contents значение 0
57 Записывает в ni->n значение ni->p = ni->u = ni->d = 0
58 Записывает в ni->relation значение r
59 Вызывает item_contents_set(ni,i)
60 Возвращает ni
```

<a id="sym-331512"></a>

## item_contents_set

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/hrg/cst_item.c, строка 63 · function

```
void item_contents_set(cst_item * current,cst_item * i)
```

AST · строки 63–91

```
65 Объявляет — cst_item_contents *c = 0;
66 Объявляет — cst_item *nn_item;
67 Если (i == 0)
68   Записывает в c значение new_item_contents(current)
69 Иначе
70   Записывает в c значение i->contents
71 Если (c != current->contents)
73   Вызывает item_unref_contents(current)
74   Записывает в current->contents значение c
77   Если (feat_present(current->contents->relations,current->relation->name))
79     Записывает в nn_item значение val_item(feat_val(current->contents->relations, current->relation->name))
81     Вызывает feat_set(nn_item->contents->relations, current->relation->name, item_val(nn_item))
87   Вызывает feat_set(current->contents->relations, current->relation->name, item_val(current))
```

<a id="sym-331513"></a>

## delete_item

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/hrg/cst_item.c, строка 93 · function

```
void delete_item(cst_item * item)
```

AST · строки 93–122

```
95 Объявляет — cst_item *ds, *nds;
97 Если (item->n != NULL)
99   Записывает в item->n->p значение item->p
100   Записывает в item->n->u значение item->u
102 Если (item->p != NULL)
102   Записывает в item->p->n значение item->n
103 Если (item->u != NULL)
103   Записывает в item->u->d значение item->n
105 Если (item->relation)
107   Если (item->relation->head == item)
108     Записывает в item->relation->head значение item->n
109   Если (item->relation->tail == item)
110     Записывает в item->relation->tail значение item->p
114 Цикл — for (ds = item->d; ds; ds=nds)
116   Записывает в nds значение ds->n
117   Вызывает delete_item(ds)
120 Вызывает item_unref_contents(item)
121 Вызывает cst_utt_free(item->relation->utterance, item)
```

<a id="sym-331514"></a>

## item_unref_contents

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/hrg/cst_item.c, строка 124 · function

```
void item_unref_contents(cst_item * item)
```

AST · строки 124–140

```
129 Если (item && item->contents)
131   Вызывает feat_remove(item->contents->relations,item->relation->name)
132   Если (feat_length(item->contents->relations) == 0)
134     Вызывает delete_features(item->contents->relations)
135     Вызывает delete_features(item->contents->features)
136     Вызывает cst_utt_free(item->relation->utterance,item->contents)
138   Записывает в item->contents значение NULL
```

<a id="sym-331515"></a>

## new_item_contents

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/hrg/cst_item.c, строка 142 · function

```
cst_item_contents * new_item_contents(cst_item * i)
```

AST · строки 142–151

```
144 Объявляет — cst_item_contents *ic;
146 Записывает в ic значение cst_utt_alloc(i->relation->utterance,cst_item_contents,1)
147 Записывает в ic->features значение new_features_local(i->relation->utterance->ctx)
148 Записывает в ic->relations значение new_features_local(i->relation->utterance->ctx)
150 Возвращает ic
```

<a id="sym-331516"></a>

## item_as

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/hrg/cst_item.c, строка 153 · function

```
cst_item * item_as(const cst_item * i,const char * rname)
```

AST · строки 153–168

```
156 Объявляет — const cst_val *v;
158 Если (i == NULL)
159   Возвращает NULL
160 Иначе
162   Записывает в v значение feat_val(i->contents->relations,rname)
163   Если (v != NULL)
164     Возвращает val_item(v)
165   Иначе
166     Возвращает NULL
```

<a id="sym-331517"></a>

## item_next

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/hrg/cst_item.c, строка 174 · function

```
cst_item * item_next(const cst_item * i)
```

AST · строки 174–180

```
176 Если (i == NULL)
177   Возвращает NULL
178 Иначе
179   Возвращает i->n
```

<a id="sym-331518"></a>

## item_prev

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/hrg/cst_item.c, строка 182 · function

```
cst_item * item_prev(const cst_item * i)
```

AST · строки 182–188

```
184 Если (i == NULL)
185   Возвращает NULL
186 Иначе
187   Возвращает i->p
```

<a id="sym-331519"></a>

## item_append

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/hrg/cst_item.c, строка 190 · function

```
cst_item * item_append(cst_item * current,cst_item * ni)
```

AST · строки 190–211

```
192 Объявляет — cst_item *rni = 0;
194 Если (ni && (ni->relation == current->relation))
198 Иначе
199   Записывает в rni значение new_item_relation(current->relation,ni)
201 Записывает в rni->n значение current->n
202 Если (current->n != NULL)
203   Записывает в current->n->p значение rni
204 Записывает в rni->p значение current
205 Записывает в current->n значение rni
207 Если (current->relation->tail == current)
208   Записывает в current->relation->tail значение rni
210 Возвращает rni
```

<a id="sym-331520"></a>

## item_prepend

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/hrg/cst_item.c, строка 213 · function

```
cst_item * item_prepend(cst_item * current,cst_item * ni)
```

AST · строки 213–241

```
215 Объявляет — cst_item *rni = 0;
217 Если (ni && (ni->relation == current->relation))
221 Иначе
222   Записывает в rni значение new_item_relation(current->relation,ni)
224 Записывает в rni->p значение current->p
225 Если (current->p != NULL)
226   Записывает в current->p->n значение rni
227 Записывает в rni->n значение current
228 Записывает в current->p значение rni
230 Если (current->u)
232   Записывает в current->u->d значение rni
233   Записывает в rni->u значение current->u
234   Записывает в current->u значение NULL
237 Если (current->relation->head == current)
238   Записывает в current->relation->head значение rni
240 Возвращает rni
```

<a id="sym-331521"></a>

## item_parent

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/hrg/cst_item.c, строка 246 · function

```
cst_item * item_parent(const cst_item * i)
```

AST · строки 246–255

```
248 Объявляет — const cst_item *n;
250 Цикл — for (n=i; item_prev(n); n=item_prev(n))
250   Операция — ;
251 Если (n == NULL)
252   Возвращает NULL
253 Иначе
254   Возвращает n->u
```

<a id="sym-331522"></a>

## item_daughter

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/hrg/cst_item.c, строка 257 · function

```
cst_item * item_daughter(const cst_item * i)
```

AST · строки 257–263

```
259 Если (i == NULL)
260   Возвращает NULL
261 Иначе
262   Возвращает i->d
```

<a id="sym-331523"></a>

## item_nth_daughter

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/hrg/cst_item.c, строка 265 · function

```
cst_item * item_nth_daughter(const cst_item * i,int n)
```

AST · строки 265–272

```
267 Объявляет — int d;
268 Объявляет — cst_item *p;
270 Цикл — for (d=0,p=item_daughter(i); p && (d < n); p=item_next(p),d++)
270   Операция — ;
271 Возвращает p
```

<a id="sym-331524"></a>

## item_last_daughter

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/hrg/cst_item.c, строка 274 · function

```
cst_item * item_last_daughter(const cst_item * i)
```

AST · строки 274–280

```
276 Объявляет — cst_item *p;
278 Цикл — for (p=item_daughter(i); item_next(p); p=item_next(p))
278   Операция — ;
279 Возвращает p
```

<a id="sym-331525"></a>

## item_first

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/hrg/cst_item.c, строка 282 · function

```
cst_item * item_first(const cst_item * i)
```

AST · строки 282–288

```
284 Объявляет — cst_item *p;
286 Цикл — for (p=(cst_item *)(void *)i; item_prev(p); p=item_prev(p))
286   Операция — ;
287 Возвращает p
```

<a id="sym-331526"></a>

## item_last

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/hrg/cst_item.c, строка 290 · function

```
cst_item * item_last(const cst_item * i)
```

AST · строки 290–296

```
292 Объявляет — cst_item *p;
294 Цикл — for (p=(cst_item *)(void *)i; item_next(p); p=item_next(p))
294   Операция — ;
295 Возвращает p
```

<a id="sym-331527"></a>

## item_add_daughter

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/hrg/cst_item.c, строка 298 · function

```
cst_item * item_add_daughter(cst_item * i,cst_item * nd)
```

AST · строки 298–322

```
300 Объявляет — cst_item *p,*rnd;
302 Записывает в p значение item_last_daughter(i)
304 Если (p)
305   Записывает в rnd значение item_append(p,nd)
306 Иначе
308   Если (nd && (nd->relation == i->relation))
311     Вызывает cst_errmsg("item_add_daughter: already in relation\n")
312     Возвращает 0
314   Иначе
315     Записывает в rnd значение new_item_relation(i->relation,nd)
317   Записывает в rnd->u значение i
318   Записывает в i->d значение rnd
321 Возвращает rnd
```

<a id="sym-331528"></a>

## item_feat_present

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/hrg/cst_item.c, строка 328 · function

```
int item_feat_present(const cst_item * i,const char * name)
```

AST · строки 328–331

```
330 Возвращает feat_present(item_feats(i),name)
```

<a id="sym-331529"></a>

## item_feat_remove

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/hrg/cst_item.c, строка 333 · function

```
int item_feat_remove(const cst_item * i,const char * name)
```

AST · строки 333–336

```
335 Возвращает feat_remove(item_feats(i),name)
```

<a id="sym-331530"></a>

## item_feats

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/hrg/cst_item.c, строка 338 · function

```
cst_features * item_feats(const cst_item * i)
```

AST · строки 338–341

```
340 Возвращает (i ? i->contents->features : NULL)
```

<a id="sym-331531"></a>

## item_feat

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/hrg/cst_item.c, строка 343 · function

```
const cst_val * item_feat(const cst_item * i,const char * name)
```

AST · строки 343–346

```
345 Возвращает feat_val(item_feats(i),name)
```

<a id="sym-331532"></a>

## item_feat_int

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/hrg/cst_item.c, строка 348 · function

```
int item_feat_int(const cst_item * i,const char * name)
```

AST · строки 348–351

```
350 Возвращает feat_int(item_feats(i),name)
```

<a id="sym-331533"></a>

## item_feat_float

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/hrg/cst_item.c, строка 353 · function

```
float item_feat_float(const cst_item * i,const char * name)
```

AST · строки 353–356

```
355 Возвращает feat_float(item_feats(i),name)
```

<a id="sym-331534"></a>

## item_feat_string

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/hrg/cst_item.c, строка 358 · function

```
const char * item_feat_string(const cst_item * i,const char * name)
```

AST · строки 358–361

```
360 Возвращает feat_string(item_feats(i),name)
```

<a id="sym-331535"></a>

## item_set

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/hrg/cst_item.c, строка 363 · function

```
void item_set(const cst_item * i,const char * name,const cst_val * val)
```

AST · строки 363–366

```
365 Вызывает feat_set(item_feats(i),name,val)
```

<a id="sym-331536"></a>

## item_set_int

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/hrg/cst_item.c, строка 368 · function

```
void item_set_int(const cst_item * i,const char * name,int val)
```

AST · строки 368–371

```
370 Вызывает feat_set_int(item_feats(i),name,val)
```

<a id="sym-331537"></a>

## item_set_float

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/hrg/cst_item.c, строка 373 · function

```
void item_set_float(const cst_item * i,const char * name,float val)
```

AST · строки 373–376

```
375 Вызывает feat_set_float(item_feats(i),name,val)
```

<a id="sym-331538"></a>

## item_set_string

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/hrg/cst_item.c, строка 378 · function

```
void item_set_string(const cst_item * i,const char * name,const char * val)
```

AST · строки 378–381

```
380 Вызывает feat_set_string(item_feats(i),name,val)
```

<a id="sym-331539"></a>

## item_utt

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/hrg/cst_item.c, строка 383 · function

```
cst_utterance * item_utt(const cst_item * i)
```

AST · строки 383–389

```
385 Если (i && i->relation)
386   Возвращает i->relation->utterance
387 Иначе
388   Возвращает NULL
```

<a id="sym-331540"></a>

## item_equal

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/hrg/cst_item.c, строка 391 · function

```
int item_equal(const cst_item * a,const cst_item * b)
```

AST · строки 391–398

```
393 Если ((a == b) || (a && b && (a->contents == b->contents)))
395   Возвращает TRUE
396 Иначе
397   Возвращает FALSE
```

<a id="sym-331541"></a>

## relation_load

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/hrg/cst_rel_io.c, строка 46 · function

```
int relation_load(cst_relation * r,const char * filename)
```

AST · строки 46–87

```
48 Объявляет — cst_tokenstream *fd;
49 Объявляет — cst_item *item;
50 Объявляет — const char *token=0;
52 Если ((fd = ts_open(filename,NULL,";","","")) == 0)
54   Вызывает cst_errmsg("relation_load: can't open file \"%s\" for reading\n", filename)
56   Возвращает CST_ERROR_FORMAT
59 Цикл — for ( ; !ts_eof(fd); )
61   Записывает в token значение ts_get(fd)
62   Если (cst_streq("#",token))
63     Выходит из ближайшего цикла или switch — break;
65 Если (!cst_streq("#",token))
67   Вызывает cst_errmsg("relation_load: no end of header marker in \"%s\"\n", filename)
69   Вызывает ts_close(fd)
70   Возвращает CST_ERROR_FORMAT
73 Цикл с условием — while (!ts_eof(fd))
75   Записывает в token значение ts_get(fd)
76   Если (cst_streq(token,""))
77     Переходит к следующей итерации — continue;
78   Записывает в item значение relation_append(r,NULL)
79   Вызывает item_set_float(item,"end",(float)cst_atof(token))
80   Записывает в token значение ts_get(fd)
81   Записывает в token значение ts_get(fd)
82   Вызывает item_set_string(item,"name",token)
85 Вызывает ts_close(fd)
86 Возвращает CST_OK_FORMAT
```

<a id="sym-331542"></a>

## relation_save

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/hrg/cst_rel_io.c, строка 89 · function

```
int relation_save(cst_relation * r,const char * filename)
```

AST с фрагментами · строки 89–124

```
91 Объявляет — cst_file fd;
92 Объявляет — cst_item *item;
94 Ветка препроцессора — #ifndef UNDER_CE
95   Если (cst_streq(filename,"-"))
96     Записывает в fd значение stdout
97   Фрагмент с неоднозначным синтаксисом — else
99 Если ((fd = cst_fopen(filename,CST_OPEN_WRITE)) == 0)
101   Вызывает cst_errmsg("relation_save: can't open file \"%s\" for writing\n", filename)
103   Возвращает CST_ERROR_FORMAT
106 Цикл — for (item=relation_head(r); item; item=item_next(item))
108   Если (item_feat_present(item,"end"))
109     Вызывает cst_fprintf(fd,"%f ",item_feat_float(item,"end"))
110   Иначе
111     Вызывает cst_fprintf(fd,"%f ",0.00)
112   Если (item_feat_present(item,"name"))
113     Вызывает cst_fprintf(fd,"%s ",item_feat_string(item,"name"))
114   Иначе
115     Вызывает cst_fprintf(fd,"%s ","_")
116   Вызывает cst_fprintf(fd,"\n")
118 Ветка препроцессора — #ifndef UNDER_CE
119   Если (fd != stdout)
120     Вызывает cst_fclose(fd)
123 Возвращает CST_OK_FORMAT
```

<a id="sym-331543"></a>

## new_relation

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/hrg/cst_relation.c, строка 46 · function

```
cst_relation * new_relation(const char * name,cst_utterance * u)
```

AST · строки 46–56

```
48 Объявляет — cst_relation *r = cst_utt_alloc(u,cst_relation,1);
50 Записывает в r->name значение cst_strdup(name)
51 Записывает в r->features значение new_features_local(u->ctx)
52 Записывает в r->head значение NULL
53 Записывает в r->utterance значение u
55 Возвращает r
```

<a id="sym-331544"></a>

## delete_relation

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/hrg/cst_relation.c, строка 58 · function

```
void delete_relation(cst_relation * r)
```

AST · строки 58–74

```
60 Объявляет — cst_item *p, *np;
62 Если (r != NULL)
65   Цикл — for(p=r->head; p; p=np)
67     Записывает в np значение item_next(p)
68     Вызывает delete_item(p)
70   Вызывает delete_features(r->features)
71   Вызывает cst_free(r->name)
72   Вызывает cst_utt_free(r->utterance,r)
```

<a id="sym-331545"></a>

## relation_head

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/hrg/cst_relation.c, строка 76 · function

```
cst_item * relation_head(cst_relation * r)
```

AST · строки 76–79

```
78 Возвращает ( r == NULL ? NULL : r->head)
```

<a id="sym-331546"></a>

## relation_tail

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/hrg/cst_relation.c, строка 81 · function

```
cst_item * relation_tail(cst_relation * r)
```

AST · строки 81–84

```
83 Возвращает (r == NULL ? NULL : r->tail)
```

<a id="sym-331547"></a>

## relation_name

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/hrg/cst_relation.c, строка 86 · function

```
const char * relation_name(cst_relation * r)
```

AST · строки 86–89

```
88 Возвращает (r == NULL ? cst_relation_noname : r->name)
```

<a id="sym-331548"></a>

## relation_append

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/hrg/cst_relation.c, строка 91 · function

```
cst_item * relation_append(cst_relation * r,cst_item * i)
```

AST · строки 91–103

```
93 Объявляет — cst_item *ni = new_item_relation(r,i);
95 Если (r->head == NULL)
96   Записывает в r->head значение ni
98 Записывает в ni->p значение r->tail
99 Если (r->tail)
100   Записывает в r->tail->n значение ni
101 Записывает в r->tail значение ni
102 Возвращает ni
```

<a id="sym-331549"></a>

## relation_prepend

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/hrg/cst_relation.c, строка 105 · function

```
cst_item * relation_prepend(cst_relation * r,cst_item * i)
```

AST · строки 105–117

```
107 Объявляет — cst_item *ni = new_item_relation(r,i);
109 Если (r->tail == NULL)
110   Записывает в r->tail значение ni
112 Записывает в ni->n значение r->head
113 Если (r->head)
114   Записывает в r->head->p значение ni
115 Записывает в r->head значение ni
116 Возвращает ni
```

<a id="sym-331550"></a>

## CST_VAL_REGISTER_FUNCPTR

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/hrg/cst_utterance.c, строка 44 · function

```
CST_VAL_REGISTER_FUNCPTR(uttfunc,cst_uttfunc)
```

Границы Ctags с фрагментами · строки 44–58

```
48 Объявляет — cst_utterance *u;
50 Записывает в u значение cst_alloc(struct cst_utterance_struct,1)
51 Записывает в u->ctx значение new_alloc_context(128*1024)
53 Записывает в u->features значение new_features_local(u->ctx)
54 Записывает в u->ffunctions значение new_features_local(u->ctx)
55 Записывает в u->relations значение new_features_local(u->ctx)
57 Возвращает u
```

<a id="sym-331551"></a>

## delete_utterance

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/hrg/cst_utterance.c, строка 60 · function

```
void delete_utterance(cst_utterance * u)
```

AST · строки 60–74

```
62 Объявляет — cst_featvalpair *fp;
63 Если (u)
65   Вызывает delete_features(u->features)
66   Вызывает delete_features(u->ffunctions)
68   Цикл — for (fp=u->relations->head; fp; fp=fp->next)
69     Вызывает delete_relation(val_relation(fp->val))
70   Вызывает delete_features(u->relations)
71   Вызывает delete_alloc_context(u->ctx)
72   Вызывает cst_free(u)
```

<a id="sym-331552"></a>

## utt_relation_create

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/hrg/cst_utterance.c, строка 76 · function

```
cst_relation * utt_relation_create(cst_utterance * u,const char * name)
```

AST · строки 76–84

```
78 Объявляет — cst_relation *r;
80 Вызывает utt_relation_delete(u,name)
81 Записывает в r значение new_relation(name,u)
82 Вызывает feat_set(u->relations,name,relation_val(r))
83 Возвращает r
```

<a id="sym-331553"></a>

## utt_relation_delete

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/hrg/cst_utterance.c, строка 86 · function

```
int utt_relation_delete(cst_utterance * u,const char * name)
```

AST · строки 86–92

```
89 Если (feat_present(u->relations, name))
90   Вызывает delete_relation(val_relation(feat_val(u->relations,name)))
91 Возвращает feat_remove(u->relations,name)
```

<a id="sym-331554"></a>

## utt_relation_present

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/hrg/cst_utterance.c, строка 94 · function

```
int utt_relation_present(cst_utterance * u,const char * name)
```

Возвращает результат feat_present с аргументами u->relations,name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–97

```
96 Возвращает feat_present(u->relations,name)
```

<a id="sym-331555"></a>

## utt_relation

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/hrg/cst_utterance.c, строка 99 · function

```
cst_relation * utt_relation(const cst_utterance * u,const char * name)
```

AST · строки 99–111

```
101 Объявляет — const cst_val *v = feat_val(u->relations,name);
102 Если (v != NULL)
103   Возвращает val_relation(v)
104 Иначе
106   Вызывает cst_errmsg("Relation: %s not present in utterance\n", name)
108   Вызывает cst_error()
110 Возвращает NULL
```

<a id="sym-331556"></a>

## CST_VAL_REGISTER_TYPE_NODEL

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/lexicon/cst_lexicon.c, строка 45 · prototype

```
CST_VAL_REGISTER_TYPE_NODEL(lexicon,cst_lexicon)
```

[Одноимённые определения макроса](macros.md#macro-195)

<a id="sym-331557"></a>

## lex_lookup_addenda

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/lexicon/cst_lexicon.c, строка 50 · prototype

```
cst_val * lex_lookup_addenda(const char * wp,const cst_lexicon * l,int * found)
```

[Разбор связанной реализации](symbols-0332.md#sym-331568)

<a id="sym-331558"></a>

## lex_match_entry

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/lexicon/cst_lexicon.c, строка 53 · prototype

```
int lex_match_entry(const char * a,const char * b)
```

[Разбор связанной реализации](symbols-0332.md#sym-331575)

<a id="sym-331559"></a>

## lex_lookup_bsearch

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/lexicon/cst_lexicon.c, строка 54 · prototype

```
int lex_lookup_bsearch(const cst_lexicon * l,const char * word)
```

[Разбор связанной реализации](symbols-0332.md#sym-331573)

<a id="sym-331560"></a>

## find_full_match

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/lexicon/cst_lexicon.c, строка 55 · prototype

```
int find_full_match(const cst_lexicon * l,int i,const char * word)
```

[Разбор связанной реализации](symbols-0332.md#sym-331574)

<a id="sym-331561"></a>

## new_lexicon

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/lexicon/cst_lexicon.c, строка 58 · function

```
cst_lexicon * new_lexicon()
```

AST · строки 58–63

```
60 Объявляет — cst_lexicon *l = cst_alloc(cst_lexicon,1);
61 Записывает в l->syl_boundary значение no_syl_boundaries
62 Возвращает l
```

<a id="sym-331562"></a>

## delete_lexicon

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/lexicon/cst_lexicon.c, строка 65 · function

```
void delete_lexicon(cst_lexicon * lex)
```

AST · строки 65–73

```
68 Если (lex)
70   Вызывает cst_free(lex->data)
71   Вызывает cst_free(lex)
```

<a id="sym-331563"></a>

## cst_lex_load_addenda

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/lexicon/cst_lexicon.c, строка 75 · function

```
cst_val * cst_lex_load_addenda(const cst_lexicon * lex,const char * lexfile)
```

AST · строки 75–112

```
77 Объявляет — cst_tokenstream *lf;
78 Объявляет — const cst_string *line;
79 Объявляет — cst_val *e = NULL;
80 Объявляет — cst_val *na = NULL;
81 Объявляет — int i;
83 Записывает в lf значение ts_open(lexfile,"\n","","","")
84 Если (lf == NULL)
86   Вызывает cst_errmsg("lex_add_addenda: cannot open lexicon file\n")
87   Возвращает NULL
87   Операция — ;
90 Цикл с условием — while (!ts_eof(lf))
92   Записывает в line значение ts_get(lf)
93   Если (line[0] == '#')
94     Переходит к следующей итерации — continue;
95   Цикл — for (i=0; line[i]; i++)
97     Если (line[i] != ' ')
98       Выходит из ближайшего цикла или switch — break;
100   Если (line[i])
102     Записывает в e значение cst_lex_make_entry(lex,line)
103     Если (e)
104       Записывает в na значение cons_val(e,na)
106   Иначе
107     Переходит к следующей итерации — continue;
110 Вызывает ts_close(lf)
111 Возвращает val_reverse(na)
```

<a id="sym-331564"></a>

## cst_lex_make_entry

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/lexicon/cst_lexicon.c, строка 114 · function

```
cst_val * cst_lex_make_entry(const cst_lexicon * lex,const cst_string * entry)
```

AST · строки 114–192

```
117 Объявляет — cst_tokenstream *e;
118 Объявляет — cst_val *phones = NULL;
119 Объявляет — cst_val *ventry;
120 Объявляет — const cst_string *w, *p;
121 Объявляет — cst_string *word;
122 Объявляет — cst_string *pos;
123 Объявляет — int i;
125 Записывает в e значение ts_open_string(entry, cst_ts_default_whitespacesymbols, "","","")
129 Записывает в w значение ts_get(e)
130 Если (w[0] == '"')
132   Вызывает ts_close(e)
133   Записывает в e значение ts_open_string(entry, cst_ts_default_whitespacesymbols, "","","")
136   Записывает в w значение ts_get_quoted_token(e,'"','\\')
139 Записывает в word значение cst_strdup(w)
140 Записывает в p значение ts_get(e)
141 Если (!cst_streq(":",p))
143   Записывает в pos значение cst_strdup(p)
144   Записывает в p значение ts_get(e)
145   Если (!cst_streq(":",p))
147     Вызывает cst_fprintf(stdout,"add_addenda: lex %s: expected \":\" in %s\n", lex->name, word)
150     Вызывает cst_free(word)
150     Вызывает cst_free(pos)
150     Вызывает ts_close(e)
151     Возвращает NULL
154 Иначе
155   Записывает в pos значение cst_strdup("nil")
157 Цикл с условием — while (!ts_eof(e))
159   Записывает в p значение ts_get(e)
161   Цикл — for (i=0; lex->phone_table[i]; i++)
163     Если (cst_streq(p,lex->phone_table[i]))
164       Выходит из ближайшего цикла или switch — break;
166   Если (cst_streq("#",p))
167     Выходит из ближайшего цикла или switch — break;
168   Иначе
168     Если (cst_streq("",p))
169       Выходит из ближайшего цикла или switch — break;
170     Иначе
170       Если (lex->phone_table[i])
172         Записывает в phones значение cons_val(string_val(p),phones)
173       Иначе
175         Вызывает cst_fprintf(stdout,"add_addenda: lex: %s word %s phone %s not in lexicon phoneset\n", lex->name, word, p)
182 Записывает в ventry значение cons_val(string_val(word),cons_val(string_val(pos), val_reverse(phones)))
184 Вызывает cst_free(word)
184 Вызывает cst_free(pos)
184 Вызывает ts_close(e)
185 Ветка препроцессора — #if 0
186   Вызывает printf("entry: ")
187   Вызывает val_print(stdout,ventry)
188   Вызывает printf("\n")
191 Возвращает ventry
```

<a id="sym-331565"></a>

## no_syl_boundaries

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/lexicon/cst_lexicon.c, строка 221 · function

```
int no_syl_boundaries(const cst_item * i,const cst_val * p)
```

AST · строки 221–228

```
225 Операция — (void)i
226 Операция — (void)p
227 Возвращает FALSE
```

<a id="sym-331566"></a>

## in_lex

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/lexicon/cst_lexicon.c, строка 230 · function

```
int in_lex(const cst_lexicon * l,const char * word,const char * pos,const cst_features * feats)
```

AST с фрагментами · строки 230–255

```
234 Объявляет — int r = FALSE, i;
235 Объявляет — char *wp;
237 Записывает в wp значение cst_alloc(char,cst_strlen(word)+2)
238 Вызывает cst_sprintf(wp,"%c%s",(pos ? pos[0] : '0'),word)
240 Цикл — for (i=0; l->addenda && l->addenda[i]; i++)
242   Если (((wp[0] == '0') || (wp[0] == l->addenda[i][0][0])) && (cst_streq(wp+1,l->addenda[i][0]+1)))
245     Записывает в r значение TRUE
246     Выходит из ближайшего цикла или switch — break;
250 Если (!r && (lex_lookup_bsearch(l,wp) >= 0))
251   Записывает в r значение TRUE
253 Вызывает cst_free(wp)
254 Возвращает r
```

<a id="sym-331567"></a>

## lex_lookup

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/lexicon/cst_lexicon.c, строка 257 · function

```
cst_val * lex_lookup(const cst_lexicon * l,const char * word,const char * pos,const cst_features * feats)
```

AST с фрагментами · строки 257–309

```
260 Объявляет — int index;
261 Объявляет — int p;
262 Объявляет — const char *q;
263 Объявляет — char *wp;
264 Объявляет — cst_val *phones = 0;
265 Объявляет — int found = FALSE;
267 Записывает в wp значение cst_alloc(char,cst_strlen(word)+2)
268 Вызывает cst_sprintf(wp,"%c%s",(pos ? pos[0] : '0'),word)
270 Если (l->addenda)
271   Записывает в phones значение lex_lookup_addenda(wp,l,&found)
273 Если (!found)
275   Записывает в index значение lex_lookup_bsearch(l,wp)
277   Если (index >= 0)
279     Если (l->phone_hufftable)
281       Цикл — for (p=index-2; l->data[p]; p--)
282         Цикл — for (q=l->phone_hufftable[l->data[p]]; *q; q++)
283           Записывает в phones значение cons_val(string_val(l->phone_table[(unsigned char)*q]), phones)
286     Иначе
288       Цикл — for (p=index-2; l->data[p]; p--)
289         Записывает в phones значение cons_val(string_val(l->phone_table[l->data[p]]), phones)
292     Записывает в phones значение val_reverse(phones)
294   Иначе
294     Если (l->lts_function)
296       Записывает в phones значение (l->lts_function)(l,word,"",feats)
298     Иначе
298       Если (l->lts_rule_set)
300         Записывает в phones значение lts_apply(word, "", /* more features if we had them */ l->lts_rule_set)
306 Вызывает cst_free(wp)
308 Возвращает phones
```

<a id="sym-331568"></a>

## lex_lookup_addenda

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/lexicon/cst_lexicon.c, строка 311 · function

```
cst_val * lex_lookup_addenda(const char * wp,const cst_lexicon * l,int * found)
```

AST · строки 311–335

```
315 Объявляет — int i,j;
316 Объявляет — cst_val *phones;
318 Записывает в phones значение NULL
320 Цикл — for (i=0; l->addenda[i]; i++)
322   Если (((wp[0] == '0') || (wp[0] == l->addenda[i][0][0]) || (l->addenda[i][0][0] == '0')) && (cst_streq(wp+1,l->addenda[i][0]+1)))
327     Цикл — for (j=1; l->addenda[i][j]; j++)
328       Записывает в phones значение cons_val(string_val(l->addenda[i][j]),phones)
329     Записывает в *found значение TRUE
330     Возвращает val_reverse(phones)
334 Возвращает NULL
```

<a id="sym-331569"></a>

## lex_uncompress_word

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/lexicon/cst_lexicon.c, строка 337 · function

```
int lex_uncompress_word(char * ucword,int max_size,int p,const cst_lexicon * l)
```

AST · строки 337–364

```
340 Объявляет — int i,j=0,length;
341 Объявляет — unsigned char *cword;
343 Если (l->entry_hufftable == 0)
345   Вызывает cst_sprintf(ucword,"%s",&l->data[p])
346 Иначе
348   Записывает в cword значение &l->data[p]
349   Цикл — for (i=0,j=0; cword[i]; i++)
351     Записывает в length значение cst_strlen(l->entry_hufftable[cword[i]])
352     Если (j+length+1<max_size)
354       Вызывает memmove(ucword+j,l->entry_hufftable[cword[i]],length)
355       Обновляет j операцией += с length
357     Иначе
358       Выходит из ближайшего цикла или switch — break;
360   Записывает в ucword[j] значение '\0'
363 Возвращает j
```

<a id="sym-331570"></a>

## lex_data_next_entry

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/lexicon/cst_lexicon.c, строка 365 · function

```
int lex_data_next_entry(const cst_lexicon * l,int p,int end)
```

AST · строки 365–371

```
367 Цикл — for (p++; p < end; p++)
368   Если (l->data[p-1] == 255)
369     Возвращает p
370 Возвращает end
```

<a id="sym-331571"></a>

## lex_data_prev_entry

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/lexicon/cst_lexicon.c, строка 372 · function

```
int lex_data_prev_entry(const cst_lexicon * l,int p,int start)
```

AST · строки 372–378

```
374 Цикл — for (p--; p > start; p--)
375   Если (l->data[p-1] == 255)
376     Возвращает p
377 Возвращает start
```

<a id="sym-331572"></a>

## lex_data_closest_entry

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/lexicon/cst_lexicon.c, строка 379 · function

```
int lex_data_closest_entry(const cst_lexicon * l,int p,int start,int end)
```

AST · строки 379–398

```
381 Объявляет — int d;
383 Записывает в d значение 0
384 Цикл с условием — while ((p-d > start) && (p+d < end))
387   Если (l->data[(p+d)-1] == 255)
389     Возвращает p+d
391   Иначе
391     Если (l->data[(p-d)-1] == 255)
393       Возвращает p-d
395   Операция — d++
397 Возвращает p-d
```

<a id="sym-331573"></a>

## lex_lookup_bsearch

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/lexicon/cst_lexicon.c, строка 400 · function

```
int lex_lookup_bsearch(const cst_lexicon * l,const char * word)
```

AST · строки 400–455

```
402 Объявляет — int start,mid,end,c;
404 Объявляет — char word_pos[WP_SIZE];
406 Записывает в start значение 0
407 Записывает в end значение l->num_bytes
408 Цикл с условием — while (start < end)
409   Записывает в mid значение (start + end)/2
412   Записывает в mid значение lex_data_closest_entry(l,mid,start,end)
413   Вызывает lex_uncompress_word(word_pos,WP_SIZE,mid,l)
415   Записывает в c значение lex_match_entry(word_pos,word)
417   Если (c == 0)
419     Возвращает find_full_match(l,mid,word)
421   Иначе
421     Если (c > 0)
422       Записывает в end значение mid
423     Иначе
425       Записывает в start значение lex_data_next_entry(l,mid + 1,end)
428   Ветка препроцессора — #if 0
429     Если (l->data[start-1] == 255)
431       Вызывает lex_uncompress_word(word_pos,WP_SIZE,start,l)
432       Вызывает printf("start %s %d ",word_pos,start)
434     Иначе
435       Вызывает printf("start NULL %d ",start)
436     Если (l->data[mid-1] == 255)
438       Вызывает lex_uncompress_word(word_pos,WP_SIZE,mid,l)
439       Вызывает printf("mid %s %d ",word_pos,mid)
441     Иначе
442       Вызывает printf("mid NULL %d ",mid)
443     Если (l->data[end-1] == 255)
445       Вызывает lex_uncompress_word(word_pos,WP_SIZE,end,l)
446       Вызывает printf("end %s %d ",word_pos,end)
448     Иначе
449       Вызывает printf("end NULL %d ",end)
450     Вызывает printf("\n")
454 Возвращает -1
```

<a id="sym-331574"></a>

## find_full_match

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/lexicon/cst_lexicon.c, строка 457 · function

```
int find_full_match(const cst_lexicon * l,int i,const char * word)
```

AST · строки 457–490

```
462 Объявляет — int w, match=i;
464 Объявляет — char word_pos[WP_SIZE];
466 Цикл — for (w=i; w > 0; )
468   Вызывает lex_uncompress_word(word_pos,WP_SIZE,w,l)
469   Если (!cst_streq(word+1,word_pos+1))
470     Выходит из ближайшего цикла или switch — break;
471   Иначе
471     Если (cst_streq(word,word_pos))
472       Возвращает w
473   Записывает в match значение w
475   Записывает в w значение lex_data_prev_entry(l,w,0)
478 Цикл — for (w=i; w < l->num_bytes;)
480   Вызывает lex_uncompress_word(word_pos,WP_SIZE,w,l)
481   Если (!cst_streq(word+1,word_pos+1))
482     Выходит из ближайшего цикла или switch — break;
483   Иначе
483     Если (cst_streq(word,word_pos))
484       Возвращает w
486   Записывает в w значение lex_data_next_entry(l,w,l->num_bytes)
489 Возвращает match
```

<a id="sym-331575"></a>

## lex_match_entry

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/lexicon/cst_lexicon.c, строка 492 · function

```
int lex_match_entry(const char * a,const char * b)
```

AST · строки 492–499

```
494 Объявляет — int c;
496 Записывает в c значение strcmp(a+1,b+1)
498 Возвращает c
```

<a id="sym-331576"></a>

## apply_model

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/lexicon/cst_lts.c, строка 45 · prototype

```
cst_lts_phone apply_model(cst_lts_letter * vals,cst_lts_addr start,const cst_lts_model * model)
```

[Разбор связанной реализации](symbols-0332.md#sym-331581)

<a id="sym-331577"></a>

## new_lts_rules

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/lexicon/cst_lts.c, строка 49 · function

```
cst_lts_rules * new_lts_rules()
```

AST · строки 49–60

```
51 Объявляет — cst_lts_rules *lt = cst_alloc(cst_lts_rules,1);
52 Записывает в lt->name значение 0
53 Записывает в lt->letter_index значение 0
54 Записывает в lt->models значение 0
55 Записывает в lt->phone_table значение 0
56 Записывает в lt->context_window_size значение 0
57 Записывает в lt->context_extra_feats значение 0
58 Записывает в lt->letter_table значение 0
59 Возвращает lt
```

<a id="sym-331578"></a>

## lts_apply_val

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/lexicon/cst_lts.c, строка 62 · function

```
cst_val * lts_apply_val(const cst_val * wlist,const char * feats,const cst_lts_rules * r)
```

AST с фрагментами · строки 62–93

```
65 Объявляет — const cst_val *v;
66 Объявляет — cst_val *p;
67 Объявляет — char *word;
68 Объявляет — int i,j;
70 Записывает в word значение cst_alloc(char,val_length(wlist)+1)
72 Цикл — for (v=wlist,i=0; v; v=val_cdr(v),i++)
74   Цикл — for (j=0; r->letter_table[j]; j++)
75     Если (cst_streq(val_string(val_car(v)),r->letter_table[j]))
77       Записывает в word[i] значение j
78       Выходит из ближайшего цикла или switch — break;
80   Если (!r->letter_table[j])
82     Ветка препроцессора — #if 0
83       Вызывает printf("awb_debug unknown letter >%s<\n",val_string(val_car(v)))
85     Операция — i--
89 Записывает в p значение lts_apply(word,feats,r)
90 Вызывает cst_free(word)
92 Возвращает p
```

<a id="sym-331579"></a>

## lts_apply

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/lexicon/cst_lts.c, строка 95 · function

```
cst_val * lts_apply(const char * word,const char * feats,const cst_lts_rules * r)
```

AST · строки 95–196

```
97 Объявляет — int pos, index, i;
98 Объявляет — cst_val *phones=0;
99 Объявляет — cst_lts_letter *fval_buff;
100 Объявляет — cst_lts_letter *full_buff;
101 Объявляет — cst_lts_phone phone;
102 Объявляет — char *left, *right;
103 Объявляет — const char *p;
104 Объявляет — char hash;
105 Объявляет — char zeros[8];
108 Записывает в fval_buff значение cst_alloc(cst_lts_letter, (r->context_window_size*2)+ r->context_extra_feats)
112 Записывает в full_buff значение cst_alloc(cst_lts_letter, (r->context_window_size*2)+ cst_strlen(word)+1)
115 Если (r->letter_table)
117   Цикл — for (i=0; i<8; i++)
117     Записывает в zeros[i] значение 2
118   Вызывает cst_sprintf((char *)full_buff, "%.*s%c%s%c%.*s", r->context_window_size-1, zeros, 1, word, 1, r->context_window_size-1, zeros)
125   Записывает в hash значение 1
127 Иначе
130   Вызывает cst_sprintf((char *)full_buff, "%.*s#%s#%.*s", r->context_window_size-1, "00000000", word, r->context_window_size-1, "00000000")
135   Записывает в hash значение '#'
139 Цикл — for (pos = r->context_window_size + cst_strlen(word) - 1; full_buff[pos] != hash; pos--)
144   Вызывает cst_sprintf((char *)fval_buff, "%.*s%.*s%s", r->context_window_size, full_buff+pos-r->context_window_size, r->context_window_size, full_buff+pos+1, feats)
151   Если ((!r->letter_table && ((full_buff[pos] < 'a') || (full_buff[pos] > 'z'))))
154     Ветка препроцессора — #ifdef EXCESSIVELY_CHATTY
155       Вызывает cst_errmsg("lts:skipping unknown char \"%c\"\n", full_buff[pos])
158     Переходит к следующей итерации — continue;
160   Если (r->letter_table)
161     Записывает в index значение full_buff[pos] - 3
162   Иначе
163     Записывает в index значение (full_buff[pos]-'a')%26
164   Записывает в phone значение apply_model(fval_buff, r->letter_index[index], r->models)
167   Ветка препроцессора — #if 0
169     Вызывает printf("letter-phone(s) alignment: %c %s\n", full_buff[pos], (const char *)r->phone_table[phone])
174   Если (cst_streq("epsilon",r->phone_table[phone]))
175     Переходит к следующей итерации — continue;
176   Иначе
176     Если ((p=strchr(r->phone_table[phone],'-')) != NULL)
178       Записывает в left значение cst_substr(r->phone_table[phone],0, cst_strlen(r->phone_table[phone])-cst_strlen(p))
180       Записывает в right значение cst_substr(r->phone_table[phone], (cst_strlen(r->phone_table[phone])-cst_strlen(p))+1, (cst_strlen(p)-1))
183       Записывает в phones значение cons_val(string_val(left), cons_val(string_val(right),phones))
185       Вызывает cst_free(left)
186       Вызывает cst_free(right)
188     Иначе
189       Записывает в phones значение cons_val(string_val(r->phone_table[phone]),phones)
192 Вызывает cst_free(full_buff)
193 Вызывает cst_free(fval_buff)
195 Возвращает phones
```

<a id="sym-331580"></a>

## cst_lts_get_state

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/lexicon/cst_lts.c, строка 198 · function

```
void cst_lts_get_state(cst_lts_rule * state,const cst_lts_model * model,unsigned short n,int rule_size)
```

Передаёт управление memmove с аргументами state,&model[n*rule_size],rule_size. Сам вызов записан как отдельная инструкция.

AST · строки 198–204

```
203 Вызывает memmove(state,&model[n*rule_size],rule_size)
```

<a id="sym-331581"></a>

## apply_model

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/lexicon/cst_lts.c, строка 206 · function

```
cst_lts_phone apply_model(cst_lts_letter * vals,cst_lts_addr start,const cst_lts_model * model)
```

AST · строки 206–237

```
214 Объявляет — cst_lts_rule state;
215 Объявляет — unsigned short nstate;
216 Объявляет — static const int sizeof_cst_lts_rule = 6;
218 Вызывает cst_lts_get_state(&state,model,start,sizeof_cst_lts_rule)
219 Цикл — for ( ; state.feat != CST_LTS_EOR; )
225   Если (vals[state.feat] == state.val)
226     Записывает в nstate значение state.qtrue
227   Иначе
228     Записывает в nstate значение state.qfalse
230   Если (CST_BIG_ENDIAN)
231     Записывает в nstate значение SWAPSHORT(nstate)
233   Вызывает cst_lts_get_state(&state,model,nstate,sizeof_cst_lts_rule)
236 Возвращает (cst_lts_phone)state.val
```

<a id="sym-331582"></a>

## item_match

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/lexicon/cst_lts_rewrites.c, строка 48 · function

```
int item_match(const cst_val * PATT,const cst_val * THING,const cst_val * sets)
```

AST · строки 48–71

```
51 Объявляет — const cst_val *sss;
53 Если (cst_streq(val_string(PATT),val_string(THING)))
54   Возвращает TRUE
56 Цикл — for (sss=sets; sss; sss=val_cdr(sss))
58   Если (cst_streq(val_string(val_car(val_car(sss))),val_string(PATT)))
60     Если (val_member_string(val_string(THING),val_cdr(val_car(sss))))
62       Возвращает TRUE
64     Иначе
66       Возвращает FALSE
70 Возвращает FALSE
```

<a id="sym-331583"></a>

## context_match

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/lexicon/cst_lts_rewrites.c, строка 73 · function

```
int context_match(const cst_val * PATTERN,const cst_val * STRING,const cst_val * sets)
```

AST с фрагментами · строки 73–106

```
76 Объявляет — int r,s,t;
79 Если (!PATTERN)
80   Записывает в r значение TRUE
81 Иначе
81   Если (!STRING)
82     Записывает в r значение FALSE
83   Иначе
83     Если (val_cdr(PATTERN) && (cst_streq("*",val_string(val_car(PATTERN)))))
86       Записывает в r значение context_match(val_cdr(val_cdr(PATTERN)),STRING,sets)
87       Записывает в s значение context_match(val_cdr(PATTERN),STRING,sets)
88       Записывает в t значение item_match(val_car(val_cdr(PATTERN)),val_car(STRING),sets) && context_match(PATTERN, val_cdr(STRING),sets)
90       Записывает в r значение r || s || t
92 Ветка препроцессора — #if 0
93   Объявляет — else if (val_cdr(PATTERN) && (cst_streq("+",val_string(val_car(PATTERN)))))
95   Возвращает context_match(val_cdr(PATTERN),STRING,sets) || /* last match */ (item_match(val_car(val_cdr(PATTERN)),val_car(STRING),sets) && context_match(val_cdr(val_cdr(PATTERN)), /* loop match */ val_cdr(STRING),sets))
100 Объявляет — else if (item_match(val_car(PATTERN),val_car(STRING),sets))
101 Записывает в r значение context_match(val_cdr(PATTERN),val_cdr(STRING),sets)
102 Объявляет — else r = FALSE;
105 Возвращает r
```

<a id="sym-331584"></a>

## rule_matches

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/lexicon/cst_lts_rewrites.c, строка 108 · function

```
int rule_matches(const cst_val * LC,const cst_val * RC,const cst_val * RLC,const cst_val * RA,const cst_val * RRC,const cst_val * sets)
```

AST · строки 108–129

```
113 Объявляет — const cst_val *rc, *ra;
116 Цикл — for (rc=RC,ra=RA; ra; ra=val_cdr(ra),rc=val_cdr(rc))
118   Если (!rc)
118     Возвращает FALSE
119   Если (!cst_streq(val_string(val_car(ra)), val_string(val_car(rc))))
121     Возвращает FALSE
125 Если (context_match(RLC,LC,sets) && context_match(RRC,rc,sets))
126   Возвращает TRUE
127 Иначе
128   Возвращает FALSE
```

<a id="sym-331585"></a>

## find_rewrite_rule

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/lexicon/cst_lts_rewrites.c, строка 131 · function

```
const cst_val * find_rewrite_rule(const cst_val * LC,const cst_val * RC,const cst_lts_rewrites * r)
```

AST · строки 131–159

```
136 Объявляет — const cst_val *i, *RLC, *RA, *RRC;
138 Цикл — for (i=r->rules; i; i=val_cdr(i))
141   Записывает в RLC значение val_car(val_car(i))
142   Записывает в RA значение val_car(val_cdr(val_car(i)))
143   Записывает в RRC значение val_car(val_cdr(val_cdr(val_car(i))))
144   Если (rule_matches(LC,RC,RLC,RA,RRC,r->sets))
145     Возвращает val_car(i)
148 Ветка препроцессора — #if 0
149   Вызывает fprintf(stderr,"LTS_REWRITES: unable to find a matching rules for:\n")
150   Вызывает fprintf(stderr,"CL: ")
151   Вызывает val_print(stderr,LC)
152   Вызывает fprintf(stderr,"\n")
153   Вызывает fprintf(stderr,"RC: ")
154   Вызывает val_print(stderr,RC)
155   Вызывает fprintf(stderr,"\n")
158 Возвращает NULL
```

<a id="sym-331586"></a>

## lts_rewrites_word

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/lexicon/cst_lts_rewrites.c, строка 161 · function

```
cst_val * lts_rewrites_word(const char * word,const cst_lts_rewrites * r)
```

AST · строки 161–183

```
163 Объявляет — cst_val *w, *p;
164 Объявляет — char x[2];
165 Объявляет — int i;
167 Записывает в x[1] значение '\0'
168 Записывает в w значение cons_val(string_val("#"),NULL)
169 Цикл — for (i=0; word[i]; i++)
171   Записывает в x[0] значение word[i]
172   Записывает в w значение cons_val(string_val(x),w)
174 Записывает в w значение cons_val(string_val("#"),w)
176 Записывает в w значение val_reverse(w)
178 Записывает в p значение lts_rewrites(w,r)
180 Вызывает delete_val(w)
182 Возвращает p
```

<a id="sym-331587"></a>

## lts_rewrites

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/lexicon/cst_lts_rewrites.c, строка 185 · function

```
cst_val * lts_rewrites(const cst_val * itape,const cst_lts_rewrites * r)
```

AST · строки 185–221

```
188 Объявляет — cst_val *LC;
189 Объявляет — const cst_val *RC, *i;
190 Объявляет — const cst_val *rule;
191 Объявляет — cst_val *otape;
193 Записывает в LC значение cons_val(val_car(itape),NULL)
194 Записывает в RC значение val_cdr(itape)
195 Записывает в otape значение NULL
197 Цикл с условием — while (val_cdr(RC))
199   Записывает в rule значение find_rewrite_rule(LC,RC,r)
201   Если (!rule)
202     Выходит из ближайшего цикла или switch — break;
207   Цикл — for (i=val_car(val_cdr(rule)); i; i=val_cdr(i))
209     Записывает в LC значение cons_val(val_car(RC),LC)
210     Записывает в RC значение val_cdr(RC)
214   Цикл — for (i=val_car(val_cdr(val_cdr(val_cdr(rule)))); i; i=val_cdr(i))
215     Записывает в otape значение cons_val(val_car(i),otape)
218 Вызывает delete_val(LC)
220 Возвращает val_reverse(otape)
```

<a id="sym-331588"></a>

## regularize

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/regex/cst_regex.c, строка 51 · prototype

```
char * regularize(const char * unregex,int match)
```

[Разбор связанной реализации](symbols-0332.md#sym-331594)

<a id="sym-331589"></a>

## cst_regex_init

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/regex/cst_regex.c, строка 53 · function

```
void cst_regex_init()
```

AST · строки 53–58

```
57 Завершает вызов без значения
```

<a id="sym-331590"></a>

## cst_regex_match

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/regex/cst_regex.c, строка 60 · function

```
int cst_regex_match(const cst_regex * r,const char * str)
```

AST · строки 60–71

```
62 Объявляет — cst_regstate *s;
64 Если (r == NULL)
64   Возвращает 0
65 Записывает в s значение hs_regexec(r, str)
66 Если (s)
67   Вызывает cst_free(s)
68   Возвращает 1
69 Иначе
70   Возвращает 0
```

<a id="sym-331591"></a>

## cst_regex_match_return

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/regex/cst_regex.c, строка 73 · function

```
cst_regstate * cst_regex_match_return(const cst_regex * r,const char * str)
```

AST · строки 73–79

```
75 Если (r == NULL)
76   Возвращает 0
78 Возвращает hs_regexec(r, str)
```

<a id="sym-331592"></a>

## new_cst_regex

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/regex/cst_regex.c, строка 81 · function

```
cst_regex * new_cst_regex(const char * str)
```

AST · строки 81–90

```
83 Объявляет — cst_regex *r;
84 Объявляет — char *reg_str = regularize(str,1);
86 Записывает в r значение hs_regcomp(reg_str)
87 Вызывает cst_free(reg_str)
89 Возвращает r
```

<a id="sym-331593"></a>

## delete_cst_regex

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/regex/cst_regex.c, строка 92 · function

```
void delete_cst_regex(cst_regex * r)
```

AST · строки 92–98

```
94 Если (r)
95   Вызывает hs_regdelete(r)
97 Завершает вызов без значения
```

<a id="sym-331594"></a>

## regularize

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/regex/cst_regex.c, строка 110 · function

```
char * regularize(const char * unregex,int match)
```

AST с фрагментами · строки 110–167

```
112 Объявляет — char *reg = cst_alloc(char, cst_strlen(unregex)*2+3);
113 Объявляет — char *r=reg;
114 Объявляет — const char *e;
115 Объявляет — int magic=0,last_was_bs=0;
116 Объявляет — const char * in_brackets=NULL;
117 Объявляет — const char *ex = (unregex?unregex:"");
119 Если (match && *ex != '^')
120   Записывает в *(r++) значение '^'
122 Цикл — for(e=ex; *e ; e++)
124   Если (*e == '\\' && !last_was_bs)
126     Записывает в last_was_bs значение 1
127     Переходит к следующей итерации — continue;
130   Записывает в magic значение strchr((last_was_bs?fsf_magic_backslashed:fsf_magic), *e)!=NULL
132   Если (in_brackets)
134     Записывает в *(r++) значение *e
135     Если (*e == ']' && (e-in_brackets)>1)
136       Записывает в in_brackets значение 0
138   Иначе
138     Если (magic)
140       Если (strchr(spencer_magic_backslashed, *e))
141         Записывает в *(r++) значение '\\'
143       Записывает в *(r++) значение *e
144       Если (*e == '[')
145         Записывает в in_brackets значение e
147     Иначе
149       Если (strchr(spencer_magic, *e))
150         Записывает в *(r++) значение '\\'
152       Записывает в *(r++) значение *e
154   Записывает в last_was_bs значение 0
157 Если (match && (e==ex || *(e-1) != '$'))
159   Если (last_was_bs)
160     Записывает в *(r++) значение '\\'
161   Записывает в *(r++) значение '$'
164 Записывает в *r значение '\0'
166 Возвращает reg
```

<a id="sym-331595"></a>

## reg

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/regex/regexp.c, строка 179 · prototype

```
STATIC char * reg(int paren,int * flagp)
```

Реализация для этой записи пока не установлена.

<a id="sym-331596"></a>

## regbranch

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/regex/regexp.c, строка 180 · prototype

```
STATIC char * regbranch(int * flagp)
```

Реализация для этой записи пока не установлена.

<a id="sym-331597"></a>

## regpiece

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/regex/regexp.c, строка 181 · prototype

```
STATIC char * regpiece(int * flagp)
```

Реализация для этой записи пока не установлена.

<a id="sym-331598"></a>

## regatom

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/regex/regexp.c, строка 182 · prototype

```
STATIC char * regatom(int * flagp)
```

Реализация для этой записи пока не установлена.

<a id="sym-331599"></a>

## regnode

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/regex/regexp.c, строка 183 · prototype

```
STATIC char * regnode(char op)
```

Реализация для этой записи пока не установлена.

<a id="sym-331600"></a>

## regnext

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/regex/regexp.c, строка 184 · prototype

```
STATIC char * regnext(register char * p)
```

Реализация для этой записи пока не установлена.

<a id="sym-331601"></a>

## regc

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/regex/regexp.c, строка 185 · prototype

```
STATIC void regc(char b)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 227](symbols-0332.md#sym-331606) · [строка 511](symbols-0332.md#sym-331611)

<a id="sym-331602"></a>

## reginsert

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/regex/regexp.c, строка 186 · prototype

```
STATIC void reginsert(char op,char * opnd)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 441](symbols-0332.md#sym-331610)

<a id="sym-331603"></a>

## regtail

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/regex/regexp.c, строка 187 · prototype

```
STATIC void regtail(char * p,char * val)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 335](symbols-0332.md#sym-331608) · [строка 400](symbols-0332.md#sym-331609) · [строка 447](symbols-0332.md#sym-331610) · [строка 759](symbols-0332.md#sym-331616)

<a id="sym-331604"></a>

## regoptail

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/regex/regexp.c, строка 188 · prototype

```
STATIC void regoptail(char * p,char * val)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 358](symbols-0332.md#sym-331608) · [строка 445](symbols-0332.md#sym-331610)

<a id="sym-331605"></a>

## strcspn

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/regex/regexp.c, строка 190 · prototype

```
STATIC int strcspn()
```

Реализация для этой записи пока не установлена.

<a id="sym-331606"></a>

## hs_regcomp

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/regex/regexp.c, строка 209 · function

```
cst_regex * hs_regcomp(const char * exp)
```

AST с фрагментами · строки 209–289

```
211 Объявляет — cst_regex *r;
212 Объявляет — char *scan;
213 Объявляет — char *longest;
214 Объявляет — unsigned int len;
215 Объявляет — int flags;
216 Если (exp == NULL)
217   Вызывает FAIL("NULL argument")
220 Ветка препроцессора — #ifdef notdef
221   Если (exp[0] == '.' && exp[1] == '*')
221     Обновляет exp операцией += с 2
223 Записывает в regparse значение exp
224 Записывает в regnpar значение 1
225 Записывает в regsize значение 0L
226 Записывает в regcode значение &regdummy
227 Вызывает regc(CST_REGMAGIC)
228 Если (reg(0, &flags) == NULL)
229   Возвращает (NULL)
232 Если (regsize >= 32767L)
233   Вызывает FAIL("regexp too big")
236 Записывает в r значение cst_alloc(cst_regex,1)
237 Записывает в r->regsize значение regsize
238 Записывает в r->program значение cst_alloc(char,regsize)
239 Если (r == NULL)
240   Вызывает FAIL("out of space")
243 Записывает в regparse значение exp
244 Записывает в regnpar значение 1
245 Записывает в regcode значение r->program
246 Вызывает regc(CST_REGMAGIC)
247 Если (reg(0, &flags) == NULL)
248   Возвращает (NULL)
251 Записывает в r->regstart значение '\0'
252 Записывает в r->reganch значение 0
253 Записывает в r->regmust значение NULL
254 Записывает в r->regmlen значение 0
255 Записывает в scan значение r->program+1
257 Если (OP(regnext(scan)) == END)
258   Записывает в scan значение OPERAND(scan)
261   Если (OP(scan) == EXACTLY)
262     Записывает в r->regstart значение *OPERAND(scan)
263   Иначе
263     Если (OP(scan) == BOL)
264       Операция — r->reganch++
274   Если (flags&SPSTART)
275     Записывает в longest значение NULL
276     Записывает в len значение 0
277     Цикл — for (; scan != NULL; scan = regnext(scan))
278       Если ((OP(scan) == EXACTLY) && (cst_strlen(OPERAND(scan)) >= len))
280         Записывает в longest значение OPERAND(scan)
281         Записывает в len значение cst_strlen(OPERAND(scan))
283     Записывает в r->regmust значение longest
284     Записывает в r->regmlen значение len
287 Возвращает (r)
```

<a id="sym-331607"></a>

## hs_regdelete

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/regex/regexp.c, строка 292 · function

```
void hs_regdelete(cst_regex * r)
```

AST · строки 292–296

```
294 Вызывает cst_free(r->program)
295 Вызывает cst_free(r)
```

<a id="sym-331608"></a>

## reg

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/regex/regexp.c, строка 308 · function

```
char * reg(int paren,int * flagp)
```

AST · строки 308–372

```
312 Объявляет — char *ret;
313 Объявляет — char *br;
314 Объявляет — char *ender;
315 Объявляет — int parno=0;
316 Объявляет — int flags;
318 Записывает в *flagp значение HASWIDTH
321 Если (paren)
322   Если (regnpar >= CST_NSUBEXP)
323     Вызывает FAIL("too many ()")
324   Записывает в parno значение regnpar
325   Операция — regnpar++
326   Записывает в ret значение regnode(OPEN+parno)
327 Иначе
328   Записывает в ret значение NULL
331 Записывает в br значение regbranch(&flags)
332 Если (br == NULL)
333   Возвращает (NULL)
334 Если (ret != NULL)
335   Вызывает regtail(ret, br)
336 Иначе
337   Записывает в ret значение br
338 Если (!(flags&HASWIDTH))
339   Обновляет *flagp операцией &= с ~HASWIDTH
340 Обновляет *flagp операцией |= с flags&SPSTART
341 Цикл с условием — while (*regparse == '|' || *regparse == '\n')
342   Операция — regparse++
343   Записывает в br значение regbranch(&flags)
344   Если (br == NULL)
345     Возвращает (NULL)
346   Вызывает regtail(ret, br)
347   Если (!(flags&HASWIDTH))
348     Обновляет *flagp операцией &= с ~HASWIDTH
349   Обновляет *flagp операцией |= с flags&SPSTART
353 Записывает в ender значение regnode((paren) ? CLOSE+parno : END)
354 Вызывает regtail(ret, ender)
357 Цикл — for (br = ret; br != NULL; br = regnext(br))
358   Вызывает regoptail(br, ender)
361 Если (paren && *regparse++ != ')')
362   Вызывает FAIL("unmatched ()")
363 Иначе
363   Если (!paren && *regparse != '\0')
364     Если (*regparse == ')')
365       Вызывает FAIL("unmatched ()")
366     Иначе
367       Вызывает FAIL("junk on end")
371 Возвращает (ret)
```

<a id="sym-331609"></a>

## regbranch

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/regex/regexp.c, строка 380 · function

```
char * regbranch(int * flagp)
```

AST · строки 380–407

```
382 Объявляет — char *ret;
383 Объявляет — char *chain;
384 Объявляет — char *latest;
385 Объявляет — int flags;
387 Записывает в *flagp значение WORST
389 Записывает в ret значение regnode(BRANCH)
390 Записывает в chain значение NULL
391 Цикл с условием — while (*regparse != '\0' && *regparse != ')' && *regparse != '\n' && *regparse != '|')
393   Записывает в latest значение regpiece(&flags)
394   Если (latest == NULL)
395     Возвращает (NULL)
396   Обновляет *flagp операцией |= с flags&HASWIDTH
397   Если (chain == NULL)
398     Обновляет *flagp операцией |= с flags&SPSTART
399   Иначе
400     Вызывает regtail(chain, latest)
401   Записывает в chain значение latest
403 Если (chain == NULL)
404   Операция — (void) regnode(NOTHING)
406 Возвращает (ret)
```

<a id="sym-331610"></a>

## regpiece

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/regex/regexp.c, строка 419 · function

```
char * regpiece(int * flagp)
```

AST · строки 419–471

```
421 Объявляет — char *ret;
422 Объявляет — char op;
423 Объявляет — char *next;
424 Объявляет — int flags;
426 Записывает в ret значение regatom(&flags)
427 Если (ret == NULL)
428   Возвращает (NULL)
430 Записывает в op значение *regparse
431 Если (!ISMULT(op))
432   Записывает в *flagp значение flags
433   Возвращает (ret)
436 Если (!(flags&HASWIDTH) && op != '?')
437   Вызывает FAIL("*+ operand could be empty")
438 Записывает в *flagp значение (op != '+') ? (WORST|SPSTART) : (WORST|HASWIDTH)
440 Если (op == '*' && (flags&SIMPLE))
441   Вызывает reginsert(STAR, ret)
442 Иначе
442   Если (op == '*')
444     Вызывает reginsert(BRANCH, ret)
445     Вызывает regoptail(ret, regnode(BACK))
446     Вызывает regoptail(ret, ret)
447     Вызывает regtail(ret, regnode(BRANCH))
448     Вызывает regtail(ret, regnode(NOTHING))
449   Иначе
449     Если (op == '+' && (flags&SIMPLE))
450       Вызывает reginsert(PLUS, ret)
451     Иначе
451       Если (op == '+')
453         Записывает в next значение regnode(BRANCH)
454         Вызывает regtail(ret, next)
455         Вызывает regtail(regnode(BACK), ret)
456         Вызывает regtail(next, regnode(BRANCH))
457         Вызывает regtail(ret, regnode(NOTHING))
458       Иначе
458         Если (op == '?')
460           Вызывает reginsert(BRANCH, ret)
461           Вызывает regtail(ret, regnode(BRANCH))
462           Записывает в next значение regnode(NOTHING)
463           Вызывает regtail(ret, next)
464           Вызывает regoptail(ret, next)
466 Операция — regparse++
467 Если (ISMULT(*regparse))
468   Вызывает FAIL("nested *?+")
470 Возвращает (ret)
```

<a id="sym-331611"></a>

## regatom

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/regex/regexp.c, строка 482 · function

```
char * regatom(int * flagp)
```

AST · строки 482–653

```
484 Объявляет — char *ret = NULL;
485 Объявляет — int flags;
487 Записывает в *flagp значение WORST
489 Выбор ветви — switch (*regparse++)
491   Ветка '^'
492     Записывает в ret значение regnode(BOL)
493     Выходит из ближайшего цикла или switch — break;
494   Ветка '$'
495     Записывает в ret значение regnode(EOL)
496     Выходит из ближайшего цикла или switch — break;
497   Ветка '.'
498     Записывает в ret значение regnode(ANY)
499     Обновляет *flagp операцией |= с HASWIDTH|SIMPLE
500     Выходит из ближайшего цикла или switch — break;
501   Ветка '['
502     Объявляет — int class1;
503     Объявляет — int classend;
505     Если (*regparse == '^')
506       Записывает в ret значение regnode(ANYBUT)
507       Операция — regparse++
508     Иначе
509       Записывает в ret значение regnode(ANYOF)
510     Если (*regparse == ']' || *regparse == '-')
511       Вызывает regc(*regparse++)
512     Цикл с условием — while (*regparse != '\0' && *regparse != ']')
513       Если (*regparse == '-')
514         Операция — regparse++
515         Если (*regparse == ']' || *regparse == '\0')
516           Вызывает regc('-')
517         Иначе
518           Записывает в class1 значение UCHARAT(regparse-2)+1
519           Записывает в classend значение UCHARAT(regparse)
520           Если (class1 > classend+1)
521             Вызывает FAIL("invalid [] range")
522           Цикл — for (; class1 <= classend; class1++)
523             Вызывает regc(class1)
524           Операция — regparse++
526       Иначе
527         Вызывает regc(*regparse++)
529     Вызывает regc('\0')
530     Если (*regparse != ']')
531       Вызывает FAIL("unmatched []")
532     Операция — regparse++
533     Обновляет *flagp операцией |= с HASWIDTH|SIMPLE
535     Выходит из ближайшего цикла или switch — break;
536   Ветка '('
537     Записывает в ret значение reg(1, &flags)
538     Если (ret == NULL)
539       Возвращает (NULL)
540     Обновляет *flagp операцией |= с flags&(HASWIDTH|SPSTART)
541     Выходит из ближайшего цикла или switch — break;
542   Ветка '\0'
543   Ветка '|'
544   Ветка '\n'
545   Ветка ')'
546     Вызывает FAIL("internal urp")
547     Выходит из ближайшего цикла или switch — break;
548   Ветка '?'
549   Ветка '+'
550   Ветка '*'
551     Вызывает FAIL("?+* follows nothing")
552     Выходит из ближайшего цикла или switch — break;
553   Ветка '\\'
554     Выбор ветви — switch (*regparse++)
555       Ветка '\0'
556         Вызывает FAIL("trailing \\")
557         Выходит из ближайшего цикла или switch — break;
558       Ветка '<'
559         Записывает в ret значение regnode(WORDA)
560         Выходит из ближайшего цикла или switch — break;
561       Ветка '>'
562         Записывает в ret значение regnode(WORDZ)
563         Выходит из ближайшего цикла или switch — break;
565       Ветка default
567         Переходит к метке — goto de_fault;
569     Выходит из ближайшего цикла или switch — break;
570     Операция — de_fault: default: /* * Encode a string of characters to be matched exactly. * * This is a bit tricky due to quoted chars and due to * '*', '+', and '?' taking the SINGLE char previous * as their operand. * * On entry, the char at regparse[-1] is going to go * into the string, no matter what it is. (It could be * following a \ if we are entered from the '\' case.)
		 *
		 * Basic idea is to pick up a good char in  ch  and
		 * examine the next char.  If it's *+? then we twiddle. * If it's \ then we frozzle.  If it's other magic char * we push ch and terminate the string. If none of the * above, we push ch on the string and go around again. * * regprev is used to remember where "the current char" * starts in the string, if due to a *+? we need to back * up and put the current char in a separate, 1-char, string. * When regprev is NULL, ch is the only char in the * string; this is used in *+? handling, and in setting * flags |= SIMPLE at the end. */ { const char *regprev; char ch = 0; regparse--; /* Look at cur char */ ret = regnode(EXACTLY); for ( regprev = 0 ; ; ) { ch = *regparse++; /* Get current char */ switch (*regparse) { /* look at next one */ default: regc(ch); /* Add cur to string */ break; case '.': case '[': case '(': case ')': case '|': case '\n': case '$': case '^': case '\0': /* FIXME, $ and ^ should not always be magic */ magic: regc(ch); /* dump cur char */ goto done; /* and we are done */ case '?': case '+': case '*': if (!regprev) /* If just ch in str, */ goto magic; /* use it */ /* End mult-char string one early */ regparse = regprev; /* Back up parse */ goto done; case '\\': regc(ch); /* Cur char OK */ switch (regparse[1]){ /* Look after \ */ case '\0': case '<': case '>': /* FIXME: Someday handle \1, \2, ... */ goto done; /* Not quoted */ default: /* Backup point is \, scan * point is after it. */ regprev = regparse; regparse++; continue; /* NOT break; */ } } regprev = regparse; /* Set backup point */ } done: regc('\0'); *flagp |= HASWIDTH; if (!regprev) /* One char? */ *flagp |= SIMPLE; } break;
652 Возвращает (ret)
```

<a id="sym-331612"></a>

## regnode

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/regex/regexp.c, строка 659 · function

```
char * regnode(char op)
```

AST · строки 659–677

```
661 Объявляет — char *ret;
662 Объявляет — char *ptr;
664 Записывает в ret значение regcode
665 Если (ret == &regdummy)
666   Обновляет regsize операцией += с 3
667   Возвращает (ret)
670 Записывает в ptr значение ret
671 Записывает в *ptr++ значение op
672 Записывает в *ptr++ значение '\0'
673 Записывает в *ptr++ значение '\0'
674 Записывает в regcode значение ptr
676 Возвращает (ret)
```

<a id="sym-331613"></a>

## regc

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/regex/regexp.c, строка 683 · function

```
void regc(char b)
```

AST · строки 683–689

```
685 Если (regcode != &regdummy)
686   Записывает в *regcode++ значение b
687 Иначе
688   Операция — regsize++
```

<a id="sym-331614"></a>

## reginsert

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/regex/regexp.c, строка 697 · function

```
void reginsert(char op,char * opnd)
```

AST · строки 697–718

```
699 Объявляет — char *src;
700 Объявляет — char *dst;
701 Объявляет — char *place;
703 Если (regcode == &regdummy)
704   Обновляет regsize операцией += с 3
705   Завершает вызов без значения
708 Записывает в src значение regcode
709 Обновляет regcode операцией += с 3
710 Записывает в dst значение regcode
711 Цикл с условием — while (src > opnd)
712   Записывает в *--dst значение *--src
714 Записывает в place значение opnd
715 Записывает в *place++ значение op
716 Записывает в *place++ значение '\0'
717 Записывает в *place++ значение '\0'
```

<a id="sym-331615"></a>

## regtail

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/regex/regexp.c, строка 724 · function

```
void regtail(char * p,char * val)
```

AST · строки 724–748

```
726 Объявляет — char *scan;
727 Объявляет — char *temp;
728 Объявляет — int offset;
730 Если (p == &regdummy)
731   Завершает вызов без значения
734 Записывает в scan значение p
735 Цикл — for (;;)
736   Записывает в temp значение regnext(scan)
737   Если (temp == NULL)
738     Выходит из ближайшего цикла или switch — break;
739   Записывает в scan значение temp
742 Если (OP(scan) == BACK)
743   Записывает в offset значение scan - val
744 Иначе
745   Записывает в offset значение val - scan
746 Записывает в *(scan+1) значение (offset>>8)&0377
747 Записывает в *(scan+2) значение offset&0377
```

<a id="sym-331616"></a>

## regoptail

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/regex/regexp.c, строка 754 · function

```
void regoptail(char * p,char * val)
```

AST · строки 754–760

```
757 Если (p == NULL || p == &regdummy || OP(p) != BRANCH)
758   Завершает вызов без значения
759 Вызывает regtail(OPERAND(p), val)
```

<a id="sym-331617"></a>

## regtry

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/regex/regexp.c, строка 772 · prototype

```
STATIC int regtry(cst_regstate * state,const char * string,char * prog)
```

Комментарий исходника

```
Forwards.
```

<a id="sym-331618"></a>

## regmatch

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/regex/regexp.c, строка 773 · prototype

```
STATIC int regmatch(cst_regstate * state,char * scan)
```

Реализация для этой записи пока не установлена.

<a id="sym-331619"></a>

## regrepeat

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/regex/regexp.c, строка 774 · prototype

```
STATIC int regrepeat(cst_regstate * state,char * p)
```

Реализация для этой записи пока не установлена.

<a id="sym-331620"></a>

## regdump

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/regex/regexp.c, строка 782 · prototype

```
void regdump()
```

Реализация для этой записи пока не установлена.

<a id="sym-331621"></a>

## regprop

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/regex/regexp.c, строка 783 · prototype

```
STATIC char * regprop(char * scan)
```

Реализация для этой записи пока не установлена.

<a id="sym-331622"></a>

## hs_regexec

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/regex/regexp.c, строка 790 · function

```
cst_regstate * hs_regexec(const cst_regex * prog,const char * string)
```

AST · строки 790–851

```
792 Объявляет — cst_regstate *state;
793 Объявляет — char *s;
796 Если (prog == NULL || string == NULL)
797   Вызывает FAIL("NULL parameter")
798   Возвращает (0)
802 Если (UCHARAT(prog->program) != CST_REGMAGIC)
803   Вызывает FAIL("corrupted program")
804   Возвращает (0)
808 Если (prog->regmust != NULL)
809   Записывает в s значение (char *)string
810   Цикл с условием — while ((s = strchr(s, prog->regmust[0])) != NULL)
811     Если (strncmp(s, prog->regmust, prog->regmlen) == 0)
812       Выходит из ближайшего цикла или switch — break;
813     Операция — s++
815   Если (s == NULL)
816     Возвращает (0)
819 Записывает в state значение cst_alloc(cst_regstate, 1)
821 Записывает в state->bol значение string
824 Если (prog->reganch)
825   Если (regtry(state, string, prog->program+1))
826     Возвращает state
827   Иначе
828     Вызывает cst_free(state)
829     Возвращает NULL
834 Записывает в s значение (char *)string
835 Если (prog->regstart != '\0')
837   Цикл с условием — while ((s = strchr(s, prog->regstart)) != NULL)
838     Если (regtry(state, s, prog->program+1))
839       Возвращает state
840     Операция — s++
842 Иначе
844   Тело цикла — do
845     Если (regtry(state, s, prog->program+1))
846       Возвращает state
844   Условие продолжения — (*s++ != '\0')
849 Вызывает cst_free(state)
850 Возвращает NULL
```

<a id="sym-331623"></a>

## regtry

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/regex/regexp.c, строка 857 · function

```
int regtry(cst_regstate * state,const char * string,char * prog)
```

AST · строки 857–877

```
859 Объявляет — int i;
860 Объявляет — const char **sp;
861 Объявляет — const char **ep;
863 Записывает в state->input значение string
865 Записывает в sp значение state->startp
866 Записывает в ep значение state->endp
867 Цикл — for (i = CST_NSUBEXP; i > 0; i--)
868   Записывает в *sp++ значение NULL
869   Записывает в *ep++ значение NULL
871 Если (regmatch(state, prog))
872   Записывает в state->startp[0] значение (char *)string
873   Записывает в state->endp[0] значение (char *)state->input
874   Возвращает (1)
875 Иначе
876   Возвращает (0)
```

<a id="sym-331624"></a>

## regmatch

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/regex/regexp.c, строка 890 · function

```
int regmatch(cst_regstate * state,char * scan)
```

AST · строки 890–1086

```
892 Объявляет — char *next;
894 Ветка препроцессора — #ifdef DEBUG
895   Если (scan != NULL && regnarrate)
896     Вызывает fprintf(regnarrate, "%s(\n", regprop(scan))
898 Цикл с условием — while (scan != NULL)
899   Ветка препроцессора — #ifdef DEBUG
900     Если (regnarrate)
901       Вызывает fprintf(regnarrate, "%s...\n", regprop(scan))
903   Записывает в next значение regnext(scan)
905   Выбор ветви — switch (OP(scan))
906     Ветка BOL
907       Если (state->input != state->bol)
908         Возвращает (0)
909       Выходит из ближайшего цикла или switch — break;
910     Ветка EOL
911       Если (*state->input != '\0')
912         Возвращает (0)
913       Выходит из ближайшего цикла или switch — break;
914     Ветка WORDA
916       Если ((!isalnum((int)*state->input)) && *state->input != '_')
917         Возвращает (0)
919       Если (state->input > state->bol && (isalnum((int)state->input[-1]) || state->input[-1] == '_'))
921         Возвращает (0)
922       Выходит из ближайшего цикла или switch — break;
923     Ветка WORDZ
925       Если (isalnum((int)*state->input) || *state->input == '_')
926         Возвращает (0)
928       Выходит из ближайшего цикла или switch — break;
929     Ветка ANY
930       Если (*state->input == '\0')
931         Возвращает (0)
932       Операция — state->input++
933       Выходит из ближайшего цикла или switch — break;
934     Ветка EXACTLY
935       Объявляет — int len;
936       Объявляет — char *opnd;
938       Записывает в opnd значение OPERAND(scan)
940       Если (*opnd != *state->input)
941         Возвращает (0)
942       Записывает в len значение cst_strlen(opnd)
943       Если (len > 1 && strncmp(opnd, state->input, len) != 0)
944         Возвращает (0)
945       Обновляет state->input операцией += с len
947       Выходит из ближайшего цикла или switch — break;
948     Ветка ANYOF
949       Если (*state->input == '\0' || strchr(OPERAND(scan), *state->input) == NULL)
950         Возвращает (0)
951       Операция — state->input++
952       Выходит из ближайшего цикла или switch — break;
953     Ветка ANYBUT
954       Если (*state->input == '\0' || strchr(OPERAND(scan), *state->input) != NULL)
955         Возвращает (0)
956       Операция — state->input++
957       Выходит из ближайшего цикла или switch — break;
958     Ветка NOTHING
959       Выходит из ближайшего цикла или switch — break;
960     Ветка BACK
961       Выходит из ближайшего цикла или switch — break;
962     Ветка OPEN+1
963     Ветка OPEN+2
964     Ветка OPEN+3
965     Ветка OPEN+4
966     Ветка OPEN+5
967     Ветка OPEN+6
968     Ветка OPEN+7
969     Ветка OPEN+8
970     Ветка OPEN+9
971       Объявляет — int no;
972       Объявляет — const char *save;
974       Записывает в no значение OP(scan) - OPEN
975       Записывает в save значение state->input
977       Если (regmatch(state, next))
983         Если (state->startp[no] == NULL)
984           Записывает в state->startp[no] значение save
985         Возвращает (1)
986       Иначе
987         Возвращает (0)
989       Выходит из ближайшего цикла или switch — break;
990     Ветка CLOSE+1
991     Ветка CLOSE+2
992     Ветка CLOSE+3
993     Ветка CLOSE+4
994     Ветка CLOSE+5
995     Ветка CLOSE+6
996     Ветка CLOSE+7
997     Ветка CLOSE+8
998     Ветка CLOSE+9
999       Объявляет — int no;
1000       Объявляет — const char *save;
1002       Записывает в no значение OP(scan) - CLOSE
1003       Записывает в save значение state->input
1005       Если (regmatch(state, next))
1011         Если (state->endp[no] == NULL)
1012           Записывает в state->endp[no] значение save
1013         Возвращает (1)
1014       Иначе
1015         Возвращает (0)
1017       Выходит из ближайшего цикла или switch — break;
1018     Ветка BRANCH
1019       Объявляет — const char *save;
1021       Если (OP(next) != BRANCH)
1022         Записывает в next значение OPERAND(scan)
1023       Иначе
1024         Тело цикла — do
1025           Записывает в save значение state->input
1026           Если (regmatch(state, OPERAND(scan)))
1027             Возвращает (1)
1028           Записывает в state->input значение save
1029           Записывает в scan значение regnext(scan)
1024         Условие продолжения — (scan != NULL && OP(scan) == BRANCH)
1031         Возвращает (0)
1035       Выходит из ближайшего цикла или switch — break;
1036     Ветка STAR
1037     Ветка PLUS
1038       Объявляет — char nextch;
1039       Объявляет — int no;
1040       Объявляет — const char *save;
1041       Объявляет — int min;
1047       Записывает в nextch значение '\0'
1048       Если (OP(next) == EXACTLY)
1049         Записывает в nextch значение *OPERAND(next)
1050       Записывает в min значение (OP(scan) == STAR) ? 0 : 1
1051       Записывает в save значение state->input
1053       Записывает в no значение regrepeat(state, OPERAND(scan))
1054       Цикл с условием — while (no >= min)
1056         Если (nextch == '\0' || *state->input == nextch)
1058           Если (regmatch(state, next))
1059             Возвращает (1)
1062         Операция — no--
1063         Записывает в state->input значение save + no
1065       Возвращает (0)
1067       Выходит из ближайшего цикла или switch — break;
1068     Ветка END
1069       Возвращает (1)
1070       Выходит из ближайшего цикла или switch — break;
1071     Ветка default
1072       Вызывает FAIL("memory corruption")
1073       Возвращает (0)
1074       Выходит из ближайшего цикла или switch — break;
1077   Записывает в scan значение next
1084 Вызывает FAIL("corrupted pointers")
1085 Возвращает (0)
```

<a id="sym-331625"></a>

## regrepeat

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/regex/regexp.c, строка 1092 · function

```
int regrepeat(cst_regstate * state,char * p)
```

AST · строки 1092–1131

```
1094 Объявляет — int count = 0;
1095 Объявляет — const char *scan;
1096 Объявляет — char *opnd;
1098 Записывает в scan значение state->input
1099 Записывает в opnd значение OPERAND(p)
1100 Выбор ветви — switch (OP(p))
1101   Ветка ANY
1102     Записывает в count значение cst_strlen(scan)
1103     Обновляет scan операцией += с count
1104     Выходит из ближайшего цикла или switch — break;
1105   Ветка EXACTLY
1106     Цикл с условием — while (*opnd == *scan)
1107       Операция — count++
1108       Операция — scan++
1110     Выходит из ближайшего цикла или switch — break;
1111   Ветка ANYOF
1112     Цикл с условием — while (*scan != '\0' && strchr(opnd, *scan) != NULL)
1113       Операция — count++
1114       Операция — scan++
1116     Выходит из ближайшего цикла или switch — break;
1117   Ветка ANYBUT
1118     Цикл с условием — while (*scan != '\0' && strchr(opnd, *scan) == NULL)
1119       Операция — count++
1120       Операция — scan++
1122     Выходит из ближайшего цикла или switch — break;
1123   Ветка default
1124     Вызывает FAIL("internal foulup")
1125     Записывает в count значение 0
1126     Выходит из ближайшего цикла или switch — break;
1128 Записывает в state->input значение scan
1130 Возвращает (count)
```

<a id="sym-331626"></a>

## regnext

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/regex/regexp.c, строка 1137 · function

```
char * regnext(char * p)
```

AST · строки 1137–1152

```
1139 Объявляет — int offset;
1141 Если (p == &regdummy)
1142   Возвращает (NULL)
1144 Записывает в offset значение NEXT(p)
1145 Если (offset == 0)
1146   Возвращает (NULL)
1148 Если (OP(p) == BACK)
1149   Возвращает (p-offset)
1150 Иначе
1151   Возвращает (p+offset)
```

<a id="sym-331627"></a>

## regprop

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/regex/regexp.c, строка 1156 · prototype

```
STATIC char * regprop(char * scan)
```

Реализация для этой записи пока не установлена.

<a id="sym-331628"></a>

## regdump

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/regex/regexp.c, строка 1162 · function

```
void regdump(cst_regex * r)
```

AST · строки 1162–1198

```
1164 Объявляет — char *s;
1165 Объявляет — char op = EXACTLY;
1166 Объявляет — char *next;
1169 Записывает в s значение r->program + 1
1170 Цикл с условием — while (op != END)
1171   Записывает в op значение OP(s)
1172   Вызывает printf("%2d%s", s-r->program, regprop(s))
1173   Записывает в next значение regnext(s)
1174   Если (next == NULL)
1175     Вызывает printf("(0)")
1176   Иначе
1177     Вызывает printf("(%d)", (s-r->program)+(next-s))
1178   Обновляет s операцией += с 3
1179   Если (op == ANYOF || op == ANYBUT || op == EXACTLY)
1181     Цикл с условием — while (*s != '\0')
1182       Вызывает putchar(*s)
1183       Операция — s++
1185     Операция — s++
1187   Вызывает putchar('\n')
1191 Если (r->regstart != '\0')
1192   Вызывает printf("start `%c' ", r->regstart)
1193 Если (r->reganch)
1194   Вызывает printf("anchored ")
1195 Если (r->regmust != NULL)
1196   Вызывает printf("must have \"%s\"", r->regmust)
1197 Вызывает printf("\n")
```

<a id="sym-331629"></a>

## regprop

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/regex/regexp.c, строка 1204 · function

```
char * regprop(char * op)
```

AST · строки 1204–1285

```
1206 Объявляет — char *p=NULL;
1207 Объявляет — static char buf[50];
1209 Операция — (void) strcpy(buf, ":")
1211 Выбор ветви — switch (OP(op))
1212   Ветка BOL
1213     Записывает в p значение "BOL"
1214     Выходит из ближайшего цикла или switch — break;
1215   Ветка EOL
1216     Записывает в p значение "EOL"
1217     Выходит из ближайшего цикла или switch — break;
1218   Ветка ANY
1219     Записывает в p значение "ANY"
1220     Выходит из ближайшего цикла или switch — break;
1221   Ветка ANYOF
1222     Записывает в p значение "ANYOF"
1223     Выходит из ближайшего цикла или switch — break;
1224   Ветка ANYBUT
1225     Записывает в p значение "ANYBUT"
1226     Выходит из ближайшего цикла или switch — break;
1227   Ветка BRANCH
1228     Записывает в p значение "BRANCH"
1229     Выходит из ближайшего цикла или switch — break;
1230   Ветка EXACTLY
1231     Записывает в p значение "EXACTLY"
1232     Выходит из ближайшего цикла или switch — break;
1233   Ветка NOTHING
1234     Записывает в p значение "NOTHING"
1235     Выходит из ближайшего цикла или switch — break;
1236   Ветка BACK
1237     Записывает в p значение "BACK"
1238     Выходит из ближайшего цикла или switch — break;
1239   Ветка END
1240     Записывает в p значение "END"
1241     Выходит из ближайшего цикла или switch — break;
1242   Ветка OPEN+1
1243   Ветка OPEN+2
1244   Ветка OPEN+3
1245   Ветка OPEN+4
1246   Ветка OPEN+5
1247   Ветка OPEN+6
1248   Ветка OPEN+7
1249   Ветка OPEN+8
1250   Ветка OPEN+9
1251     Вызывает cst_sprintf(buf+cst_strlen(buf), "OPEN%d", OP(op)-OPEN)
1252     Записывает в p значение NULL
1253     Выходит из ближайшего цикла или switch — break;
1254   Ветка CLOSE+1
1255   Ветка CLOSE+2
1256   Ветка CLOSE+3
1257   Ветка CLOSE+4
1258   Ветка CLOSE+5
1259   Ветка CLOSE+6
1260   Ветка CLOSE+7
1261   Ветка CLOSE+8
1262   Ветка CLOSE+9
1263     Вызывает cst_sprintf(buf+cst_strlen(buf), "CLOSE%d", OP(op)-CLOSE)
1264     Записывает в p значение NULL
1265     Выходит из ближайшего цикла или switch — break;
1266   Ветка STAR
1267     Записывает в p значение "STAR"
1268     Выходит из ближайшего цикла или switch — break;
1269   Ветка PLUS
1270     Записывает в p значение "PLUS"
1271     Выходит из ближайшего цикла или switch — break;
1272   Ветка WORDA
1273     Записывает в p значение "WORDA"
1274     Выходит из ближайшего цикла или switch — break;
1275   Ветка WORDZ
1276     Записывает в p значение "WORDZ"
1277     Выходит из ближайшего цикла или switch — break;
1278   Ветка default
1279     Вызывает FAIL("corrupted opcode")
1280     Выходит из ближайшего цикла или switch — break;
1282 Если (p != NULL)
1283   Операция — (void) strcat(buf, p)
1284 Возвращает (buf)
```

<a id="sym-331630"></a>

## strcspn

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/regex/regexp.c, строка 1301 · prototype

```
int strcspn(s1,s2)
```

Реализация для этой записи пока не установлена.

<a id="sym-331631"></a>

## cst_regsub

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/regex/regsub.c, строка 28 · function

```
size_t cst_regsub(const cst_regstate * state,const char * in,char * out,size_t max)
```

AST · строки 28–79

```
30 Объявляет — const char *src;
31 Объявляет — char *dst;
32 Объявляет — int c, no, len;
33 Объявляет — size_t count;
35 Если (state == NULL || in == NULL)
36   Вызывает cst_errmsg("NULL parm to regsub\n")
37   Вызывает cst_error()
40 Записывает в src значение in
41 Записывает в dst значение out
42 Записывает в count значение 0
43 Цикл с условием — while ((c = *src++) != '\0')
44   Если (out && dst + 1 > out + max - 1)
45     Выходит из ближайшего цикла или switch — break;
46   Если (c == '&')
47     Записывает в no значение 0
48   Иначе
48     Если (c == '\\' && '0' <= *src && *src <= '9')
49       Записывает в no значение *src++ - '0'
50     Иначе
51       Записывает в no значение -1
53   Если (no < 0)
54     Если (c == '\\' && (*src == '\\' || *src == '&'))
55       Записывает в c значение *src++
56     Если (out)
57       Записывает в *dst++ значение c
58     Операция — count++
59   Иначе
59     Если (state->startp[no] != NULL && state->endp[no] != NULL)
60       Записывает в len значение state->endp[no] - state->startp[no]
61       Если (out)
62         Если (dst + len > out + max - 1)
63           Записывает в len значение (out + max - 1) - dst
64         Вызывает strncpy(dst, state->startp[no], len)
65         Обновляет dst операцией += с len
67         Если (len != 0 && *(dst-1) == '\0')
68           Вызывает cst_errmsg("damaged match string")
69           Вызывает cst_error()
72       Обновляет count операцией += с len
75 Если (out && dst - out + 1 < (int)max)
76   Записывает в *dst++ значение '\0'
78 Возвращает count
```

<a id="sym-331632"></a>

## CST_VAL_REGISTER_TYPE

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/speech/cst_lpcres.c, строка 44 · function

```
CST_VAL_REGISTER_TYPE(lpcres,cst_lpcres)
```

Границы Ctags с фрагментами · строки 44–50

```
48 Объявляет — cst_lpcres *l = cst_alloc(struct cst_lpcres_struct,1);
49 Возвращает l
```

<a id="sym-331633"></a>

## delete_lpcres

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/speech/cst_lpcres.c, строка 52 · function

```
void delete_lpcres(cst_lpcres * l)
```

AST · строки 52–65

```
54 Если (l)
56   Вызывает cst_free(l->times)
57   Вызывает cst_free((unsigned short **)l->frames)
58   Вызывает cst_free(l->residual)
59   Вызывает cst_free(l->sizes)
60   Если (l->delayed_decoding)
61     Вызывает cst_free(l->packed_residuals)
62   Вызывает cst_free(l)
64 Завершает вызов без значения
```

<a id="sym-331634"></a>

## lpcres_frame_shift

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/speech/cst_lpcres.c, строка 67 · function

```
float lpcres_frame_shift(cst_lpcres * t,int frame)
```

AST · строки 67–73

```
69 Если (frame == 0)
70   Возвращает (float) t->times[frame]
71 Иначе
72   Возвращает (float) t->times[frame]-t->times[frame-1]
```

<a id="sym-331635"></a>

## lpcres_resize_frames

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/speech/cst_lpcres.c, строка 75 · function

```
void lpcres_resize_frames(cst_lpcres * l,int num_frames)
```

AST с фрагментами · строки 75–81

```
77 Записывает в l->times значение cst_alloc(int,num_frames)
78 Записывает в l->frames значение cst_alloc(const unsigned short*,num_frames)
79 Записывает в l->sizes значение cst_alloc(int,num_frames)
80 Записывает в l->num_frames значение num_frames
```

<a id="sym-331636"></a>

## lpcres_resize_samples

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/speech/cst_lpcres.c, строка 83 · function

```
void lpcres_resize_samples(cst_lpcres * l,int num_samples)
```

AST с фрагментами · строки 83–90

```
85 Записывает в l->residual значение cst_alloc(unsigned char,num_samples)
87 Вызывает memset(l->residual,255,num_samples)
88 Записывает в l->num_samples значение num_samples
```

<a id="sym-331637"></a>

## CST_VAL_REGISTER_TYPE

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/speech/cst_track.c, строка 44 · function

```
CST_VAL_REGISTER_TYPE(track,cst_track)
```

Границы Ctags с фрагментами · строки 44–50

```
48 Объявляет — cst_track *w = cst_alloc(struct cst_track_struct,1);
49 Возвращает w
```

<a id="sym-331638"></a>

## delete_track

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/speech/cst_track.c, строка 52 · function

```
void delete_track(cst_track * w)
```

AST · строки 52–65

```
54 Объявляет — int i;
56 Если (w)
58   Вызывает cst_free(w->times)
59   Цикл — for (i=0; i < w->num_frames; i++)
60     Вызывает cst_free(w->frames[i])
61   Вызывает cst_free(w->frames)
62   Вызывает cst_free(w)
64 Завершает вызов без значения
```

<a id="sym-331639"></a>

## track_frame_shift

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/speech/cst_track.c, строка 67 · function

```
float track_frame_shift(cst_track * t,int frame)
```

AST · строки 67–73

```
69 Если (frame == 0)
70   Возвращает t->times[frame]
71 Иначе
72   Возвращает t->times[frame]-t->times[frame-1]
```

<a id="sym-331640"></a>

## cst_track_resize

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/speech/cst_track.c, строка 75 · function

```
void cst_track_resize(cst_track * t,int num_frames,int num_channels)
```

AST с фрагментами · строки 75–106

```
77 Объявляет — float *n_times;
78 Объявляет — float **n_frames;
79 Объявляет — int i;
81 Записывает в n_times значение cst_alloc(float,num_frames)
82 Вызывает memmove(n_times,t->times, (sizeof(float)*((num_frames < t->num_frames) ? num_frames : t->num_frames)))
85 Записывает в n_frames значение cst_alloc(float*,num_frames)
86 Цикл — for (i=0; i<num_frames; i++)
88   Записывает в n_frames[i] значение cst_alloc(float,num_channels)
89   Если (i<t->num_frames)
91     Вызывает memmove(n_frames[i], t->frames[i], sizeof(float)*((num_channels < t->num_channels) ? num_channels : t->num_channels))
95     Вызывает cst_free(t->frames[i])
98 Цикл — for ( ; i<t->num_frames; i++)
99   Вызывает cst_free(t->frames[i])
100 Вызывает cst_free(t->frames)
101 Записывает в t->frames значение n_frames
102 Вызывает cst_free(t->times)
103 Записывает в t->times значение n_times
104 Записывает в t->num_frames значение num_frames
105 Записывает в t->num_channels значение num_channels
```

<a id="sym-331641"></a>

## cst_track_copy

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/speech/cst_track.c, строка 108 · function

```
cst_track * cst_track_copy(const cst_track * t)
```

AST с фрагментами · строки 108–126

```
110 Объявляет — cst_track *t2;
111 Объявляет — int i;
113 Записывает в t2 значение new_track()
114 Записывает в t2->times значение cst_alloc(float,t->num_frames)
115 Вызывает memmove(t2->times,t->times, (sizeof(float)*t->num_frames))
116 Записывает в t2->num_frames значение t->num_frames
117 Записывает в t2->num_channels значение t->num_channels
118 Записывает в t2->frames значение cst_alloc(float *,t->num_frames)
119 Цикл — for (i=0; i<t2->num_frames; i++)
121   Записывает в t2->frames[i] значение cst_alloc(float,t2->num_channels)
122   Вызывает memmove(t2->frames[i],t->frames[i], sizeof(float)*t2->num_channels)
125 Возвращает t2
```

<a id="sym-331642"></a>

## cst_track_save_est

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/speech/cst_track_io.c, строка 45 · function

```
int cst_track_save_est(cst_track * t,const char * filename)
```

AST · строки 45–75

```
47 Объявляет — cst_file fd;
48 Объявляет — int i,j;
50 Если ((fd = cst_fopen(filename,CST_OPEN_WRITE|CST_OPEN_BINARY)) == NULL)
52   Вызывает cst_errmsg("cst_track_save_est: can't open file \"%s\"\n", filename)
54   Возвращает -1
57 Вызывает cst_fprintf(fd,"EST_File Track\n")
58 Вызывает cst_fprintf(fd,"DataType ascii\n")
59 Вызывает cst_fprintf(fd,"NumFrames %d\n",t->num_frames)
60 Вызывает cst_fprintf(fd,"NumChannels %d\n",t->num_channels)
61 Вызывает cst_fprintf(fd,"BreaksPresent true\n")
62 Вызывает cst_fprintf(fd,"EST_Header_End\n")
64 Цикл — for (i=0; i < t->num_frames; i++)
66   Вызывает cst_fprintf(fd,"%f\t1 \t",t->times[i])
67   Цикл — for (j=0; j < t->num_channels; j++)
68     Вызывает cst_fprintf(fd,"%f ",t->frames[i][j])
69   Вызывает cst_fprintf(fd,"\n")
72 Вызывает cst_fclose(fd)
74 Возвращает 0
```

<a id="sym-331643"></a>

## cst_track_save_est_binary

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/speech/cst_track_io.c, строка 77 · function

```
int cst_track_save_est_binary(cst_track * t,const char * filename)
```

AST · строки 77–111

```
79 Объявляет — cst_file fd;
80 Объявляет — float foo;
81 Объявляет — int i,j;
83 Если ((fd = cst_fopen(filename,CST_OPEN_WRITE|CST_OPEN_BINARY)) == NULL)
85   Вызывает cst_errmsg("cst_track_save_est_binary: can't open file \"%s\"\n", filename)
87   Возвращает -1
90 Вызывает cst_fprintf(fd,"EST_File Track\n")
91 Вызывает cst_fprintf(fd,"DataType binary\n")
92 Вызывает cst_fprintf(fd,"ByteOrder %s\n", CST_LITTLE_ENDIAN ? BYTE_ORDER_LITTLE : BYTE_ORDER_BIG)
94 Вызывает cst_fprintf(fd,"NumFrames %d\n",t->num_frames)
95 Вызывает cst_fprintf(fd,"NumChannels %d\n",t->num_channels)
96 Вызывает cst_fprintf(fd,"BreaksPresent true\n")
97 Вызывает cst_fprintf(fd,"EST_Header_End\n")
99 Записывает в foo значение 1.0
100 Цикл — for (i=0; i < t->num_frames; i++)
102   Вызывает cst_fwrite(fd, t->times + i, sizeof(float), 1)
103   Вызывает cst_fwrite(fd, &foo, sizeof(float), 1)
104   Цикл — for (j=0; j < t->num_channels; j++)
105     Вызывает cst_fwrite(fd, &(t->frames[i][j]), sizeof(float), 1)
108 Вызывает cst_fclose(fd)
110 Возвращает 0
```

<a id="sym-331644"></a>

## load_frame_ascii

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/speech/cst_track_io.c, строка 113 · function

```
int load_frame_ascii(cst_track * t,int i,cst_tokenstream * ts)
```

AST · строки 113–126

```
115 Объявляет — int j;
117 Записывает в t->times[i] значение cst_atof(ts_get(ts))
118 Вызывает ts_get(ts)
119 Цикл — for (j=0; j < t->num_channels; j++)
120   Записывает в t->frames[i][j] значение cst_atof(ts_get(ts))
121 Если ((i+1 < t->num_frames) && (ts_eof(ts)))
123   Возвращает -1
125 Возвращает 0
```

<a id="sym-331645"></a>

## load_frame_binary

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/speech/cst_track_io.c, строка 128 · function

```
int load_frame_binary(cst_track * t,int i,cst_tokenstream * ts,int swap)
```

AST · строки 128–153

```
130 Объявляет — float val;
131 Объявляет — int j;
133 Если (cst_fread(ts->fd, &val, sizeof(float), 1) != 1)
134   Возвращает -1
135 Если (swap)
136   Вызывает swapfloat(&val)
137 Записывает в t->times[i] значение val
140 Если (cst_fread(ts->fd, &val, sizeof(float), 1) != 1)
141   Возвращает -1
143 Цикл — for (j=0; j < t->num_channels; j++)
145   Если (cst_fread(ts->fd, &val, sizeof(float), 1) != 1)
146     Возвращает -1
147   Если (swap)
148     Вызывает swapfloat(&val)
149   Записывает в t->frames[i][j] значение val
152 Возвращает 0
```

<a id="sym-331646"></a>

## cst_track_load_est

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/speech/cst_track_io.c, строка 155 · function

```
int cst_track_load_est(cst_track * t,const char * filename)
```

AST · строки 155–254

```
157 Объявляет — cst_tokenstream *ts;
158 Объявляет — const char *tok;
159 Объявляет — int num_frames,num_channels;
160 Объявляет — int i,ascii = 1,swap = 0,rv;
162 Записывает в num_frames значение 0
163 Записывает в num_channels значение 0
164 Записывает в ts значение ts_open(filename,NULL,NULL,NULL,NULL)
165 Если (ts == NULL)
167   Вызывает cst_errmsg("cst_track_load: can't open file \"%s\"\n", filename)
169   Возвращает -1
172 Если (!cst_streq(ts_get(ts),"EST_File"))
174   Вызывает cst_errmsg("cst_track_load: not an EST file \"%s\"\n", filename)
176   Вызывает ts_close(ts)
176   Возвращает -1
178 Если (!cst_streq(ts_get(ts),"Track"))
180   Вызывает cst_errmsg("cst_track_load: not an track file \"%s\"\n", filename)
182   Вызывает ts_close(ts)
182   Возвращает -1
185 Цикл с условием — while (!cst_streq("EST_Header_End",(tok=ts_get(ts))))
187   Если (cst_streq("DataType",tok))
189     Записывает в tok значение ts_get(ts)
190     Если (cst_streq("ascii",tok))
192       Записывает в ascii значение 1
194     Иначе
194       Если (cst_streq("binary",tok))
196         Записывает в ascii значение 0
198       Иначе
200         Вызывает cst_errmsg("cst_track_load: don't know how to deal " "with type \"%s\"\n", tok)
202         Вызывает ts_close(ts)
203         Возвращает -1
206   Иначе
206     Если (cst_streq("ByteOrder",tok))
208       Записывает в tok значение ts_get(ts)
209       Записывает в swap значение (cst_streq(tok, BYTE_ORDER_BIG) && CST_LITTLE_ENDIAN) || (cst_streq(tok, BYTE_ORDER_LITTLE) && CST_BIG_ENDIAN)
212     Иначе
212       Если (cst_streq("NumFrames",tok))
213         Записывает в num_frames значение atoi(ts_get(ts))
214       Иначе
214         Если (cst_streq("NumChannels",tok))
215           Записывает в num_channels значение atoi(ts_get(ts))
216         Иначе
217           Вызывает ts_get(ts)
218   Если (ts_eof(ts))
220     Вызывает cst_errmsg("cst_track_load: EOF in header \"%s\"\n", filename)
222     Вызывает ts_close(ts)
222     Возвращает -1
226 Вызывает cst_track_resize(t,num_frames,num_channels)
228 Цикл — for (i=0; i < t->num_frames; i++)
230   Если (ascii)
231     Записывает в rv значение load_frame_ascii(t, i, ts)
232   Иначе
233     Записывает в rv значение load_frame_binary(t, i, ts, swap)
234   Если (rv < 0)
236     Вызывает ts_close(ts)
237     Вызывает cst_errmsg("cst_track_load: EOF in data \"%s\"\n", filename)
239     Возвращает rv
243 Вызывает ts_get(ts)
244 Если (!ts_eof(ts))
246   Вызывает cst_errmsg("cst_track_load: not EOF when expected \"%s\"\n", filename)
248   Вызывает ts_close(ts)
248   Возвращает -1
251 Вызывает ts_close(ts)
253 Возвращает 0
```

<a id="sym-331647"></a>

## CST_VAL_REGISTER_TYPE

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/speech/cst_wave.c, строка 44 · function

```
CST_VAL_REGISTER_TYPE(wave,cst_wave)
```

Границы Ctags с фрагментами · строки 44–53

```
48 Объявляет — cst_wave *w = cst_alloc(struct cst_wave_struct,1);
49 Записывает в w->type значение NULL
50 Записывает в w->num_samples значение 0
51 Записывает в w->samples значение NULL
52 Возвращает w
```

<a id="sym-331648"></a>

## delete_wave

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/speech/cst_wave.c, строка 55 · function

```
void delete_wave(cst_wave * w)
```

AST · строки 55–63

```
57 Если (w)
59   Вызывает cst_free(w->samples)
60   Вызывает cst_free(w)
62 Завершает вызов без значения
```

<a id="sym-331649"></a>

## cst_wave_resize

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/speech/cst_wave.c, строка 65 · function

```
void cst_wave_resize(cst_wave * w,int samples,int num_channels)
```

AST · строки 65–85

```
67 Объявляет — short *ns;
69 Если (!w)
71   Вызывает cst_errmsg("cst_wave_resize: null wave given to resize\n")
72   Вызывает cst_error()
74 Записывает в ns значение cst_alloc(short,samples*num_channels)
75 Если (num_channels == w->num_channels)
76   Вызывает memmove(ns,w->samples, sizeof(short) * num_channels * (samples < w->num_samples ? samples : w->num_samples))
80 Вызывает cst_free(w->samples)
81 Записывает в w->samples значение ns
82 Записывает в w->num_samples значение samples
83 Записывает в w->num_channels значение num_channels
```

<a id="sym-331650"></a>

## cst_wave_rescale

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/speech/cst_wave.c, строка 87 · function

```
void cst_wave_rescale(cst_wave * w,int factor)
```

AST · строки 87–93

```
89 Объявляет — int i;
91 Цикл — for (i = 0; i < w->num_samples; ++i)
92   Записывает в w->samples[i] значение ((int)w->samples[i] * factor) / 65536
```

<a id="sym-331651"></a>

## copy_wave

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/speech/cst_wave.c, строка 95 · function

```
cst_wave * copy_wave(const cst_wave * w)
```

AST · строки 95–105

```
97 Объявляет — cst_wave *n = new_wave();
99 Вызывает cst_wave_resize(n,w->num_samples,w->num_channels)
100 Записывает в n->sample_rate значение w->sample_rate
101 Записывает в n->num_channels значение w->num_channels
102 Записывает в n->type значение w->type
103 Вызывает memcpy(n->samples,w->samples,sizeof(short)*w->num_samples*w->num_channels)
104 Возвращает n
```

<a id="sym-331652"></a>

## concat_wave

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/speech/cst_wave.c, строка 107 · function

```
cst_wave * concat_wave(cst_wave * dest,const cst_wave * src)
```

AST · строки 107–131

```
109 Объявляет — int orig_nsamps;
111 Если (dest->num_channels != src->num_channels)
113   Вызывает cst_errmsg("concat_wave: channel count mismatch (%d != %d)\n", dest->num_channels, src->num_channels)
115   Вызывает cst_error()
117 Если (dest->sample_rate != src->sample_rate)
119   Вызывает cst_errmsg("concat_wave: sample rate mismatch (%d != %d)\n", dest->sample_rate, src->sample_rate)
121   Вызывает cst_error()
124 Записывает в orig_nsamps значение dest->num_samples * dest->num_channels
125 Вызывает cst_wave_resize(dest, dest->num_samples + src->num_samples, dest->num_channels)
127 Вызывает memcpy(dest->samples + orig_nsamps, src->samples, src->num_samples * src->num_channels * sizeof(short))
130 Возвращает dest
```

<a id="sym-331653"></a>

## cst_wave_resample

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/speech/cst_wave_io.c, строка 44 · function

```
void cst_wave_resample(cst_wave * w,int sample_rate)
```

AST · строки 44–97

```
49 Объявляет — cst_rateconv *filt;
50 Объявляет — int up, down;
51 Объявляет — short *in;
52 Объявляет — const short *inptr;
53 Объявляет — short *outptr;
54 Объявляет — int n, insize, outsize;
58 Записывает в down значение w->sample_rate / 1000
59 Записывает в up значение sample_rate / 1000
61 Если (up < 1 || down < 1)
62   Вызывает cst_errmsg("cst_wave_resample: invalid input/output sample rates (%d, %d)\n", up * 1000, down * 1000)
64   Вызывает cst_error()
67 Записывает в filt значение new_rateconv(up, down, w->num_channels)
69 Записывает в inptr значение in = w->samples
70 Записывает в insize значение w->num_samples
72 Записывает в w->num_samples значение w->num_samples * up / down + 2048
73 Записывает в w->samples значение cst_alloc(short, w->num_samples * w->num_channels)
74 Записывает в w->sample_rate значение sample_rate
76 Записывает в outptr значение w->samples
77 Записывает в outsize значение w->num_samples
79 Цикл с условием — while ((n = cst_rateconv_in(filt, inptr, insize)) > 0)
80   Обновляет inptr операцией += с n
81   Обновляет insize операцией -= с n
83   Цикл с условием — while ((n = cst_rateconv_out(filt, outptr, outsize)) > 0)
84     Обновляет outptr операцией += с n
85     Обновляет outsize операцией -= с n
88 Вызывает cst_rateconv_leadout(filt)
89 Цикл с условием — while ((n = cst_rateconv_out(filt, outptr, outsize)) > 0)
90   Обновляет outptr операцией += с n
91   Обновляет outsize операцией -= с n
94 Вызывает cst_free(in)
95 Вызывает delete_rateconv(filt)
```

<a id="sym-331654"></a>

## cst_wave_save

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/speech/cst_wave_io.c, строка 99 · function

```
int cst_wave_save(cst_wave * w,const char * filename,const char * type)
```

AST · строки 99–115

```
101 Если (cst_streq(type,"riff"))
102   Возвращает cst_wave_save_riff(w,filename)
107 Иначе
107   Если (cst_streq(type,"raw"))
108     Возвращает cst_wave_save_raw(w,filename)
109   Иначе
111     Вызывает cst_errmsg("cst_wave_save: unsupported wavetype \"%s\"\n", type)
113     Возвращает -1
```

<a id="sym-331655"></a>

## cst_wave_save_raw

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/speech/cst_wave_io.c, строка 117 · function

```
int cst_wave_save_raw(cst_wave * w,const char * filename)
```

AST · строки 117–133

```
119 Объявляет — cst_file fd;
120 Объявляет — int rv;
122 Если ((fd = cst_fopen(filename,CST_OPEN_WRITE|CST_OPEN_BINARY)) == NULL)
124   Вызывает cst_errmsg("cst_wave_save: can't open file \"%s\"\n", filename)
126   Возвращает -1
129 Записывает в rv значение cst_wave_save_raw_fd(w, fd)
130 Вызывает cst_fclose(fd)
132 Возвращает rv
```

<a id="sym-331656"></a>

## cst_wave_save_raw_fd

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/speech/cst_wave_io.c, строка 135 · function

```
int cst_wave_save_raw_fd(cst_wave * w,cst_file fd)
```

AST · строки 135–142

```
137 Если (cst_fwrite(fd, cst_wave_samples(w), sizeof(short), cst_wave_num_samples(w)) == cst_wave_num_samples(w))
139   Возвращает 0
140 Иначе
141   Возвращает -1
```

<a id="sym-331657"></a>

## cst_wave_append_riff

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/speech/cst_wave_io.c, строка 145 · function

```
int cst_wave_append_riff(cst_wave * w,const char * filename)
```

AST · строки 145–215

```
148 Объявляет — cst_file fd;
149 Объявляет — cst_wave_header hdr;
150 Объявляет — char info[4];
151 Объявляет — int d_int;
152 Объявляет — int rv, num_bytes, n, sample_rate;
154 Если ((fd = cst_fopen(filename,CST_OPEN_WRITE|CST_OPEN_READ|CST_OPEN_BINARY)) == NULL)
156   Вызывает cst_errmsg("cst_wave_append: can't open file \"%s\"\n", filename)
158   Возвращает -1
161 Записывает в rv значение cst_wave_load_riff_header(&hdr,fd)
162 Если (rv != CST_OK_FORMAT)
164   Вызывает cst_fclose(fd)
165   Возвращает rv
168 Вызывает cst_fread(fd,info,1,4)
169 Вызывает cst_fread(fd,&d_int,4,1)
170 Если (CST_BIG_ENDIAN)
170   Записывает в d_int значение SWAPINT(d_int)
171 Записывает в hdr.num_samples значение d_int/sizeof(short)
173 Вызывает cst_fseek(fd, cst_ftell(fd)+(hdr.hsize-16)+ (hdr.num_samples*hdr.num_channels*sizeof(short)), CST_SEEK_ABSOLUTE)
178 Если (CST_BIG_ENDIAN)
180   Объявляет — short *xdata = cst_alloc(short,cst_wave_num_channels(w)* cst_wave_num_samples(w));
182   Вызывает memmove(xdata,cst_wave_samples(w), sizeof(short)*cst_wave_num_channels(w)* cst_wave_num_samples(w))
185   Вызывает swap_bytes_short(xdata, cst_wave_num_channels(w)* cst_wave_num_samples(w))
188   Записывает в n значение cst_fwrite(fd,xdata,sizeof(short), cst_wave_num_channels(w)*cst_wave_num_samples(w))
190   Вызывает cst_free(xdata)
192 Иначе
194   Записывает в n значение cst_fwrite(fd,cst_wave_samples(w),sizeof(short), cst_wave_num_channels(w)*cst_wave_num_samples(w))
198 Вызывает cst_fseek(fd,4,CST_SEEK_ABSOLUTE)
199 Записывает в num_bytes значение hdr.num_bytes + (n*sizeof(short))
200 Если (CST_BIG_ENDIAN)
200   Записывает в num_bytes значение SWAPINT(num_bytes)
201 Вызывает cst_fwrite(fd,&num_bytes,4,1)
202 Вызывает cst_fseek(fd,4+4+4+4 +4+2+2 ,CST_SEEK_ABSOLUTE)
203 Записывает в sample_rate значение w->sample_rate
204 Если (CST_BIG_ENDIAN)
204   Записывает в sample_rate значение SWAPINT(sample_rate)
205 Вызывает cst_fwrite(fd,&sample_rate,4,1)
206 Вызывает cst_fseek(fd,4+4+4+4+4+2+2+4+4+2+2+4,CST_SEEK_ABSOLUTE)
207 Записывает в num_bytes значение (sizeof(short) * cst_wave_num_channels(w) * cst_wave_num_samples(w)) + (sizeof(short) * hdr.num_channels * hdr.num_samples)
210 Если (CST_BIG_ENDIAN)
210   Записывает в num_bytes значение SWAPINT(num_bytes)
211 Вызывает cst_fwrite(fd,&num_bytes,4,1)
212 Вызывает cst_fclose(fd)
214 Возвращает rv
```

<a id="sym-331658"></a>

## cst_wave_save_riff

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/speech/cst_wave_io.c, строка 217 · function

```
int cst_wave_save_riff(cst_wave * w,const char * filename)
```

AST · строки 217–233

```
219 Объявляет — cst_file fd;
220 Объявляет — int rv;
222 Если ((fd = cst_fopen(filename,CST_OPEN_WRITE|CST_OPEN_BINARY)) == NULL)
224   Вызывает cst_errmsg("cst_wave_save: can't open file \"%s\"\n", filename)
226   Возвращает -1
229 Записывает в rv значение cst_wave_save_riff_fd(w, fd)
230 Вызывает cst_fclose(fd)
232 Возвращает rv
```

<a id="sym-331659"></a>

## cst_wave_save_riff_fd

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/speech/cst_wave_io.c, строка 235 · function

```
int cst_wave_save_riff_fd(cst_wave * w,cst_file fd)
```

AST · строки 235–310

```
237 Объявляет — const char *info;
238 Объявляет — short d_short;
239 Объявляет — int d_int, n;
240 Объявляет — int num_bytes;
242 Записывает в info значение "RIFF"
243 Вызывает cst_fwrite(fd,info,4,1)
244 Записывает в num_bytes значение (cst_wave_num_samples(w) * cst_wave_num_channels(w) * sizeof(short)) + 8 + 16 + 12
247 Если (CST_BIG_ENDIAN)
247   Записывает в num_bytes значение SWAPINT(num_bytes)
248 Вызывает cst_fwrite(fd,&num_bytes,4,1)
249 Записывает в info значение "WAVE"
250 Вызывает cst_fwrite(fd,info,1,4)
251 Записывает в info значение "fmt "
252 Вызывает cst_fwrite(fd,info,1,4)
253 Записывает в num_bytes значение 16
254 Если (CST_BIG_ENDIAN)
254   Записывает в num_bytes значение SWAPINT(num_bytes)
255 Вызывает cst_fwrite(fd,&num_bytes,4,1)
256 Записывает в d_short значение RIFF_FORMAT_PCM
257 Если (CST_BIG_ENDIAN)
257   Записывает в d_short значение SWAPSHORT(d_short)
258 Вызывает cst_fwrite(fd,&d_short,2,1)
259 Записывает в d_short значение cst_wave_num_channels(w)
260 Если (CST_BIG_ENDIAN)
260   Записывает в d_short значение SWAPSHORT(d_short)
261 Вызывает cst_fwrite(fd,&d_short,2,1)
262 Записывает в d_int значение cst_wave_sample_rate(w)
263 Если (CST_BIG_ENDIAN)
263   Записывает в d_int значение SWAPINT(d_int)
264 Вызывает cst_fwrite(fd,&d_int,4,1)
265 Записывает в d_int значение (cst_wave_sample_rate(w) * cst_wave_num_channels(w) * sizeof(short))
268 Если (CST_BIG_ENDIAN)
268   Записывает в d_int значение SWAPINT(d_int)
269 Вызывает cst_fwrite(fd,&d_int,4,1)
270 Записывает в d_short значение (cst_wave_num_channels(w) * sizeof(short))
272 Если (CST_BIG_ENDIAN)
272   Записывает в d_short значение SWAPSHORT(d_short)
273 Вызывает cst_fwrite(fd,&d_short,2,1)
274 Записывает в d_short значение 2 * 8
275 Если (CST_BIG_ENDIAN)
275   Записывает в d_short значение SWAPSHORT(d_short)
276 Вызывает cst_fwrite(fd,&d_short,2,1)
277 Записывает в info значение "data"
278 Вызывает cst_fwrite(fd,info,1,4)
279 Записывает в d_int значение (cst_wave_num_channels(w) * cst_wave_num_samples(w) * sizeof(short))
282 Если (CST_BIG_ENDIAN)
282   Записывает в d_int значение SWAPINT(d_int)
283 Вызывает cst_fwrite(fd,&d_int,4,1)
285 Если (CST_BIG_ENDIAN)
287   Объявляет — short *xdata = cst_alloc(short,cst_wave_num_channels(w)* cst_wave_num_samples(w));
289   Вызывает memmove(xdata,cst_wave_samples(w), sizeof(short)*cst_wave_num_channels(w)* cst_wave_num_samples(w))
292   Вызывает swap_bytes_short(xdata, cst_wave_num_channels(w)* cst_wave_num_samples(w))
295   Записывает в n значение cst_fwrite(fd,xdata,sizeof(short), cst_wave_num_channels(w)*cst_wave_num_samples(w))
297   Вызывает cst_free(xdata)
299 Иначе
301   Записывает в n значение cst_fwrite(fd,cst_wave_samples(w),sizeof(short), cst_wave_num_channels(w)*cst_wave_num_samples(w))
305 Если (n != cst_wave_num_channels(w)*cst_wave_num_samples(w))
306   Возвращает -1
307 Иначе
308   Возвращает 0
```

<a id="sym-331660"></a>

## cst_wave_load_raw

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/speech/cst_wave_io.c, строка 312 · function

```
int cst_wave_load_raw(cst_wave * w,const char * filename,const char * bo,int sample_rate)
```

AST · строки 312–330

```
315 Объявляет — cst_file fd;
316 Объявляет — int r;
318 Если ((fd = cst_fopen(filename,CST_OPEN_READ|CST_OPEN_BINARY)) == NULL)
320   Вызывает cst_errmsg("cst_wave_load: can't open file \"%s\"\n", filename)
322   Возвращает -1
325 Записывает в r значение cst_wave_load_raw_fd(w, fd, bo, sample_rate)
327 Вызывает cst_fclose(fd)
329 Возвращает r
```

<a id="sym-331661"></a>

## cst_wave_load_raw_fd

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/speech/cst_wave_io.c, строка 332 · function

```
int cst_wave_load_raw_fd(cst_wave * w,cst_file fd,const char * bo,int sample_rate)
```

AST · строки 332–350

```
335 Объявляет — long size;
338 Записывает в size значение cst_filesize(fd) / sizeof(short)
339 Вызывает cst_wave_resize(w, size, 1)
340 Если (cst_fread(fd, w->samples, sizeof(short), size) != size)
341   Возвращает -1
343 Записывает в w->sample_rate значение sample_rate
344 Если (bo)
345   Если ((CST_LITTLE_ENDIAN && cst_streq(bo, BYTE_ORDER_BIG)) || (CST_BIG_ENDIAN && cst_streq(bo, BYTE_ORDER_LITTLE)))
347     Вызывает swap_bytes_short(w->samples,w->num_samples)
349 Возвращает 0
```

<a id="sym-331662"></a>

## cst_wave_load_riff

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/speech/cst_wave_io.c, строка 352 · function

```
int cst_wave_load_riff(cst_wave * w,const char * filename)
```

AST · строки 352–369

```
354 Объявляет — cst_file fd;
355 Объявляет — int r;
357 Если ((fd = cst_fopen(filename,CST_OPEN_READ|CST_OPEN_BINARY)) == NULL)
359   Вызывает cst_errmsg("cst_wave_load: can't open file \"%s\"\n", filename)
361   Возвращает -1
364 Записывает в r значение cst_wave_load_riff_fd(w,fd)
366 Вызывает cst_fclose(fd)
368 Возвращает r
```

<a id="sym-331663"></a>

## cst_wave_load_riff_header

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/speech/cst_wave_io.c, строка 371 · function

```
int cst_wave_load_riff_header(cst_wave_header * header,cst_file fd)
```

AST · строки 371–418

```
373 Объявляет — char info[4];
374 Объявляет — short d_short;
375 Объявляет — int d_int;
377 Если (cst_fread(fd,info,1,4) != 4)
378   Возвращает CST_WRONG_FORMAT
379 Иначе
379   Если (strncmp(info,"RIFF",4) != 0)
380     Возвращает CST_WRONG_FORMAT
382 Вызывает cst_fread(fd,&d_int,4,1)
383 Если (CST_BIG_ENDIAN)
383   Записывает в d_int значение SWAPINT(d_int)
384 Записывает в header->num_bytes значение d_int
386 Если ((cst_fread(fd,info,1,4) != 4) || (strncmp(info,"WAVE",4) != 0))
388   Возвращает CST_ERROR_FORMAT
390 Если ((cst_fread(fd,info,1,4) != 4) || (strncmp(info,"fmt ",4) != 0))
392   Возвращает CST_ERROR_FORMAT
394 Вызывает cst_fread(fd,&d_int,4,1)
395 Если (CST_BIG_ENDIAN)
395   Записывает в d_int значение SWAPINT(d_int)
396 Записывает в header->hsize значение d_int
397 Вызывает cst_fread(fd,&d_short,2,1)
398 Если (CST_BIG_ENDIAN)
398   Записывает в d_short значение SWAPSHORT(d_short)
400 Если (d_short != RIFF_FORMAT_PCM)
402   Вызывает cst_errmsg("cst_load_wave_riff: unsupported sample format\n")
403   Возвращает CST_ERROR_FORMAT
405 Вызывает cst_fread(fd,&d_short,2,1)
406 Если (CST_BIG_ENDIAN)
406   Записывает в d_short значение SWAPSHORT(d_short)
408 Записывает в header->num_channels значение d_short
410 Вызывает cst_fread(fd,&d_int,4,1)
411 Если (CST_BIG_ENDIAN)
411   Записывает в d_int значение SWAPINT(d_int)
412 Записывает в header->sample_rate значение d_int
413 Вызывает cst_fread(fd,&d_int,4,1)
414 Вызывает cst_fread(fd,&d_short,2,1)
415 Вызывает cst_fread(fd,&d_short,2,1)
417 Возвращает CST_OK_FORMAT
```

<a id="sym-331664"></a>

## cst_wave_load_riff_fd

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/speech/cst_wave_io.c, строка 420 · function

```
int cst_wave_load_riff_fd(cst_wave * w,cst_file fd)
```

AST · строки 420–483

```
422 Объявляет — cst_wave_header hdr;
423 Объявляет — int rv;
424 Объявляет — char info[4];
425 Объявляет — int d_int, d;
426 Объявляет — int data_length;
427 Объявляет — int samples;
429 Записывает в rv значение cst_wave_load_riff_header(&hdr,fd)
430 Если (rv != CST_OK_FORMAT)
431   Возвращает rv
433 Вызывает cst_fseek(fd,cst_ftell(fd)+(hdr.hsize-16),CST_SEEK_ABSOLUTE)
436 Цикл с условием — while (1)
438   Если (cst_fread(fd,info,1,4) != 4)
439     Возвращает CST_ERROR_FORMAT
440   Если (strncmp(info,"data",4) == 0)
442     Вызывает cst_fread(fd,&d_int,4,1)
443     Если (CST_BIG_ENDIAN)
443       Записывает в d_int значение SWAPINT(d_int)
444     Записывает в samples значение d_int/sizeof(short)
445     Выходит из ближайшего цикла или switch — break;
447   Иначе
447     Если (strncmp(info,"fact",4) == 0)
449       Вызывает cst_fread(fd,&d_int,4,1)
450       Если (CST_BIG_ENDIAN)
450         Записывает в d_int значение SWAPINT(d_int)
451       Вызывает cst_fseek(fd,cst_ftell(fd)+d_int,CST_SEEK_ABSOLUTE)
453     Иначе
453       Если (strncmp(info,"clm ",4) == 0)
455         Вызывает cst_fread(fd,&d_int,4,1)
456         Если (CST_BIG_ENDIAN)
456           Записывает в d_int значение SWAPINT(d_int)
457         Вызывает cst_fseek(fd,cst_ftell(fd)+d_int,CST_SEEK_ABSOLUTE)
459       Иначе
461         Вызывает cst_errmsg("cst_wave_load_riff: unsupported chunk type \"%*s\"\n", 4,info)
463         Возвращает CST_ERROR_FORMAT
468 Вызывает cst_wave_set_sample_rate(w,hdr.sample_rate)
469 Записывает в data_length значение samples
470 Вызывает cst_wave_resize(w,samples/hdr.num_channels,hdr.num_channels)
472 Если ((d = cst_fread(fd,w->samples,sizeof(short),data_length)) != data_length)
474   Вызывает cst_errmsg("cst_wave_load_riff: %d missing samples, resized accordingly\n", data_length-d)
476   Записывает в w->num_samples значение d
479 Если (CST_BIG_ENDIAN)
480   Вызывает swap_bytes_short(w->samples,w->num_samples)
482 Возвращает CST_OK_FORMAT
```

<a id="sym-331665"></a>

## cst_short_to_ulaw

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/speech/cst_wave_utils.c, строка 72 · function

```
unsigned char cst_short_to_ulaw(short sample)
```

AST · строки 72–108

```
74 Объявляет — static const int exp_lut[256] = {0,0,1,1,2,2,2,2,3,3,3,3,3,3,3,3, 4,4,4,4,4,4,4,4,4,4,4,4,4,4,4,4, 5,5,5,5,5,5,5,5,5,5,5,5,5,5,5,5, 5,5,5,5,5,5,5,5,5,5,5,5,5,5,5,5, 6,6,6,6,6,6,6,6,6,6,6,6,6,6,6,6, 6,6,6,6,6,6,6,6,6,6,6,6,6,6,6,6, 6,6,6,6,6,6,6,6,6,6,6,6,6,6,6,6, 6,6,6,6,6,6,6,6,6,6,6,6,6,6,6,6, 7,7,7,7,7,7,7,7,7,7,7,7,7,7,7,7, 7,7,7,7,7,7,7,7,7,7,7,7,7,7,7,7, 7,7,7,7,7,7,7,7,7,7,7,7,7,7,7,7, 7,7,7,7,7,7,7,7,7,7,7,7,7,7,7,7, 7,7,7,7,7,7,7,7,7,7,7,7,7,7,7,7, 7,7,7,7,7,7,7,7,7,7,7,7,7,7,7,7, 7,7,7,7,7,7,7,7,7,7,7,7,7,7,7,7, 7,7,7,7,7,7,7,7,7,7,7,7,7,7,7,7};
90 Объявляет — int sign, exponent, mantissa;
91 Объявляет — unsigned char ulawbyte;
94 Записывает в sign значение (sample >> 8) & 0x80
95 Если ( sign != 0 )
95   Записывает в sample значение -sample
96 Если ( sample > CLIP )
96   Записывает в sample значение CLIP
99 Записывает в sample значение sample + BIAS
100 Записывает в exponent значение exp_lut[( sample >> 7 ) & 0xFF]
101 Записывает в mantissa значение ( sample >> ( exponent + 3 ) ) & 0x0F
102 Записывает в ulawbyte значение ~ ( sign | ( exponent << 4 ) | mantissa )
103 Ветка препроцессора — #ifdef ZEROTRAP
104   Если ( ulawbyte == 0 )
104     Записывает в ulawbyte значение 0x02
107 Возвращает ulawbyte
```

<a id="sym-331666"></a>

## cst_ulaw_to_short

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/speech/cst_wave_utils.c, строка 126 · function

```
short cst_ulaw_to_short(unsigned char ulawbyte)
```

AST · строки 126–140

```
128 Объявляет — static const int exp_lut[8] = { 0, 132, 396, 924, 1980, 4092, 8316, 16764 };
129 Объявляет — int sign, exponent, mantissa;
130 Объявляет — short sample;
132 Записывает в ulawbyte значение ~ ulawbyte
133 Записывает в sign значение ( ulawbyte & 0x80 )
134 Записывает в exponent значение ( ulawbyte >> 4 ) & 0x07
135 Записывает в mantissa значение ulawbyte & 0x0F
136 Записывает в sample значение exp_lut[exponent] + ( mantissa << ( exponent + 3 ) )
137 Если ( sign != 0 )
137   Записывает в sample значение -sample
139 Возвращает sample
```

<a id="sym-331667"></a>

## cst_g721_decode

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/speech/cst_wave_utils.c, строка 143 · function

```
unsigned char * cst_g721_decode(int * actual_size,int size,const unsigned char * packed_residual)
```

AST с фрагментами · строки 143–171

```
147 Объявляет — struct g72x_state state;
148 Объявляет — short sample_short;
149 Объявляет — unsigned char *unpacked_residual;
150 Объявляет — unsigned char code, xcode;
151 Объявляет — int ur=0;
152 Объявляет — int dec_bits;
154 Записывает в *actual_size значение size*2
155 Записывает в unpacked_residual значение cst_alloc(unsigned char, *actual_size)
156 Вызывает g72x_init_state(&state)
157 Записывает в dec_bits значение 4
159 Цикл — for (ur=0; ur <*actual_size; ur++)
161   Записывает в xcode значение packed_residual[ur/2]
162   Если (ur % 2 == 0)
163     Записывает в code значение (xcode & 0xF0) >> dec_bits
164   Иначе
165     Записывает в code значение (xcode & 0x0F)
166   Записывает в sample_short значение g721_decoder(code,AUDIO_ENCODING_LINEAR,&state)
167   Записывает в unpacked_residual[ur] значение cst_short_to_ulaw(sample_short)
170 Возвращает unpacked_residual
```

<a id="sym-331668"></a>

## cst_g721_encode

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/speech/cst_wave_utils.c, строка 173 · function

```
unsigned char * cst_g721_encode(int * packed_size,int actual_size,const unsigned char * unpacked_residual)
```

AST с фрагментами · строки 173–207

```
177 Объявляет — struct g72x_state state;
178 Объявляет — unsigned char *packed_residual;
179 Объявляет — unsigned char code, xcode=0;
180 Объявляет — int ur=0;
181 Объявляет — int dec_bits;
183 Записывает в *packed_size значение (actual_size+1)/2
184 Записывает в packed_residual значение cst_alloc(unsigned char, *packed_size)
186 Вызывает g72x_init_state(&state)
187 Записывает в dec_bits значение 4
189 Цикл — for (ur=0; ur < actual_size; ur++)
191   Записывает в code значение g721_encoder((int)cst_ulaw_to_short(unpacked_residual[ur]), AUDIO_ENCODING_LINEAR,&state)
193   Если (ur % 2 == 0)
195     Записывает в xcode значение 0
196     Записывает в xcode значение code << dec_bits
198   Иначе
200     Обновляет xcode операцией += с code
201     Записывает в packed_residual[ur/2] значение xcode
205 Возвращает packed_residual
```

<a id="sym-331669"></a>

## g721_encoder

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/speech/g721.c, строка 118 · function

```
int g721_encoder(int sl,int in_coding,struct g72x_state * state_ptr)
```

AST · строки 118–157

```
123 Объявляет — short sezi, se, sez;
124 Объявляет — short d;
125 Объявляет — short sr;
126 Объявляет — short y;
127 Объявляет — short dqsez;
128 Объявляет — short dq, i;
130 Выбор ветви — switch (in_coding)
131   Ветка AUDIO_ENCODING_LINEAR
132     Обновляет sl операцией >>= с 2
133     Выходит из ближайшего цикла или switch — break;
134   Ветка default
135     Возвращает (-1)
138 Записывает в sezi значение g72x_predictor_zero(state_ptr)
139 Записывает в sez значение sezi >> 1
140 Записывает в se значение (sezi + g72x_predictor_pole(state_ptr)) >> 1
142 Записывает в d значение sl - se
145 Записывает в y значение g72x_step_size(state_ptr)
146 Записывает в i значение g72x_quantize(d, y, qtab_721, 7)
148 Записывает в dq значение g72x_reconstruct(i & 8, _dqlntab[i], y)
150 Записывает в sr значение (dq < 0) ? se - (dq & 0x3FFF) : se + dq
152 Записывает в dqsez значение sr + sez - se
154 Вызывает g72x_update(4, y, _witab[i] << 5, _fitab[i], dq, sr, dqsez, state_ptr)
156 Возвращает (i)
```

<a id="sym-331670"></a>

## g721_decoder

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/speech/g721.c, строка 169 · function

```
int g721_decoder(int i,int out_coding,struct g72x_state * state_ptr)
```

AST · строки 169–202

```
174 Объявляет — short sezi, sei, sez, se;
175 Объявляет — short y;
176 Объявляет — short sr;
177 Объявляет — short dq;
178 Объявляет — short dqsez;
180 Обновляет i операцией &= с 0x0f
181 Записывает в sezi значение g72x_predictor_zero(state_ptr)
182 Записывает в sez значение sezi >> 1
183 Записывает в sei значение sezi + g72x_predictor_pole(state_ptr)
184 Записывает в se значение sei >> 1
186 Записывает в y значение g72x_step_size(state_ptr)
188 Записывает в dq значение g72x_reconstruct(i & 0x08, _dqlntab[i], y)
190 Записывает в sr значение (dq < 0) ? (se - (dq & 0x3FFF)) : se + dq
192 Записывает в dqsez значение sr - se + sez
194 Вызывает g72x_update(4, y, _witab[i] << 5, _fitab[i], dq, sr, dqsez, state_ptr)
196 Выбор ветви — switch (out_coding)
197   Ветка AUDIO_ENCODING_LINEAR
198     Возвращает (sr << 2)
199   Ветка default
200     Возвращает (-1)
```

<a id="sym-331671"></a>

## g723_24_encoder

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/speech/g723_24.c, строка 106 · function

```
int g723_24_encoder(int sl,int in_coding,struct g72x_state * state_ptr)
```

AST · строки 106–145

```
111 Объявляет — short sei, sezi, se, sez;
112 Объявляет — short d;
113 Объявляет — short y;
114 Объявляет — short sr;
115 Объявляет — short dqsez;
116 Объявляет — short dq, i;
118 Выбор ветви — switch (in_coding)
119   Ветка AUDIO_ENCODING_LINEAR
120     Обновляет sl операцией >>= с 2
121     Выходит из ближайшего цикла или switch — break;
122   Ветка default
123     Возвращает (-1)
126 Записывает в sezi значение g72x_predictor_zero(state_ptr)
127 Записывает в sez значение sezi >> 1
128 Записывает в sei значение sezi + g72x_predictor_pole(state_ptr)
129 Записывает в se значение sei >> 1
131 Записывает в d значение sl - se
134 Записывает в y значение g72x_step_size(state_ptr)
135 Записывает в i значение g72x_quantize(d, y, qtab_723_24, 3)
136 Записывает в dq значение g72x_reconstruct(i & 4, _dqlntab[i], y)
138 Записывает в sr значение (dq < 0) ? se - (dq & 0x3FFF) : se + dq
140 Записывает в dqsez значение sr + sez - se
142 Вызывает g72x_update(3, y, _witab[i], _fitab[i], dq, sr, dqsez, state_ptr)
144 Возвращает (i)
```

<a id="sym-331672"></a>

## g723_24_decoder

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/speech/g723_24.c, строка 155 · function

```
int g723_24_decoder(int i,int out_coding,struct g72x_state * state_ptr)
```

AST · строки 155–187

```
160 Объявляет — short sezi, sei, sez, se;
161 Объявляет — short y;
162 Объявляет — short sr;
163 Объявляет — short dq;
164 Объявляет — short dqsez;
166 Обновляет i операцией &= с 0x07
167 Записывает в sezi значение g72x_predictor_zero(state_ptr)
168 Записывает в sez значение sezi >> 1
169 Записывает в sei значение sezi + g72x_predictor_pole(state_ptr)
170 Записывает в se значение sei >> 1
172 Записывает в y значение g72x_step_size(state_ptr)
173 Записывает в dq значение g72x_reconstruct(i & 0x04, _dqlntab[i], y)
175 Записывает в sr значение (dq < 0) ? (se - (dq & 0x3FFF)) : (se + dq)
177 Записывает в dqsez значение sr - se + sez
179 Вызывает g72x_update(3, y, _witab[i], _fitab[i], dq, sr, dqsez, state_ptr)
181 Выбор ветви — switch (out_coding)
182   Ветка AUDIO_ENCODING_LINEAR
183     Возвращает (sr << 2)
184   Ветка default
185     Возвращает (-1)
```

<a id="sym-331673"></a>

## g723_40_encoder

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/speech/g723_40.c, строка 125 · function

```
int g723_40_encoder(int sl,int in_coding,struct g72x_state * state_ptr)
```

AST · строки 125–165

```
130 Объявляет — short sei, sezi, se, sez;
131 Объявляет — short d;
132 Объявляет — short y;
133 Объявляет — short sr;
134 Объявляет — short dqsez;
135 Объявляет — short dq, i;
137 Выбор ветви — switch (in_coding)
138   Ветка AUDIO_ENCODING_LINEAR
139     Обновляет sl операцией >>= с 2
140     Выходит из ближайшего цикла или switch — break;
141   Ветка default
142     Возвращает (-1)
145 Записывает в sezi значение g72x_predictor_zero(state_ptr)
146 Записывает в sez значение sezi >> 1
147 Записывает в sei значение sezi + g72x_predictor_pole(state_ptr)
148 Записывает в se значение sei >> 1
150 Записывает в d значение sl - se
153 Записывает в y значение g72x_step_size(state_ptr)
154 Записывает в i значение g72x_quantize(d, y, qtab_723_40, 15)
156 Записывает в dq значение g72x_reconstruct(i & 0x10, _dqlntab[i], y)
158 Записывает в sr значение (dq < 0) ? se - (dq & 0x7FFF) : se + dq
160 Записывает в dqsez значение sr + sez - se
162 Вызывает g72x_update(5, y, _witab[i], _fitab[i], dq, sr, dqsez, state_ptr)
164 Возвращает (i)
```

<a id="sym-331674"></a>

## g723_40_decoder

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/speech/g723_40.c, строка 175 · function

```
int g723_40_decoder(int i,int out_coding,struct g72x_state * state_ptr)
```

AST · строки 175–207

```
180 Объявляет — short sezi, sei, sez, se;
181 Объявляет — short y;
182 Объявляет — short sr;
183 Объявляет — short dq;
184 Объявляет — short dqsez;
186 Обновляет i операцией &= с 0x1f
187 Записывает в sezi значение g72x_predictor_zero(state_ptr)
188 Записывает в sez значение sezi >> 1
189 Записывает в sei значение sezi + g72x_predictor_pole(state_ptr)
190 Записывает в se значение sei >> 1
192 Записывает в y значение g72x_step_size(state_ptr)
193 Записывает в dq значение g72x_reconstruct(i & 0x10, _dqlntab[i], y)
195 Записывает в sr значение (dq < 0) ? (se - (dq & 0x7FFF)) : (se + dq)
197 Записывает в dqsez значение sr - se + sez
199 Вызывает g72x_update(5, y, _witab[i], _fitab[i], dq, sr, dqsez, state_ptr)
201 Выбор ветви — switch (out_coding)
202   Ветка AUDIO_ENCODING_LINEAR
203     Возвращает (sr << 2)
204   Ветка default
205     Возвращает (-1)
```

<a id="sym-331675"></a>

## quan

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/speech/g72x.c, строка 47 · function

```
int quan(int val,short * table,int size)
```

AST · строки 47–58

```
52 Объявляет — int i;
54 Цикл — for (i = 0; i < size; i++)
55   Если (val < *table++)
56     Выходит из ближайшего цикла или switch — break;
57 Возвращает (i)
```

<a id="sym-331676"></a>

## fmult

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/speech/g72x.c, строка 67 · function

```
int fmult(int an,int srn)
```

AST · строки 67–86

```
71 Объявляет — short anmag, anexp, anmant;
72 Объявляет — short wanexp, wanmant;
73 Объявляет — short retval;
75 Записывает в anmag значение (an > 0) ? an : ((-an) & 0x1FFF)
76 Записывает в anexp значение quan(anmag, power2, 15) - 6
77 Записывает в anmant значение (anmag == 0) ? 32 : (anexp >= 0) ? anmag >> anexp : anmag << -anexp
79 Записывает в wanexp значение anexp + ((srn >> 6) & 0xF) - 13
81 Записывает в wanmant значение (anmant * (srn & 077) + 0x30) >> 4
82 Записывает в retval значение (wanexp >= 0) ? ((wanmant << wanexp) & 0x7FFF) : (wanmant >> -wanexp)
85 Возвращает (((an ^ srn) < 0) ? -retval : retval)
```

<a id="sym-331677"></a>

## g72x_init_state

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/speech/g72x.c, строка 96 · function

```
void g72x_init_state(struct g72x_state * state_ptr)
```

AST · строки 96–116

```
99 Объявляет — int cnta;
101 Записывает в state_ptr->yl значение 34816
102 Записывает в state_ptr->yu значение 544
103 Записывает в state_ptr->dms значение 0
104 Записывает в state_ptr->dml значение 0
105 Записывает в state_ptr->ap значение 0
106 Цикл — for (cnta = 0; cnta < 2; cnta++)
107   Записывает в state_ptr->a[cnta] значение 0
108   Записывает в state_ptr->pk[cnta] значение 0
109   Записывает в state_ptr->sr[cnta] значение 32
111 Цикл — for (cnta = 0; cnta < 6; cnta++)
112   Записывает в state_ptr->b[cnta] значение 0
113   Записывает в state_ptr->dq[cnta] значение 32
115 Записывает в state_ptr->td значение 0
```

<a id="sym-331678"></a>

## g72x_predictor_zero

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/speech/g72x.c, строка 125 · function

```
int g72x_predictor_zero(struct g72x_state * state_ptr)
```

AST · строки 125–138

```
128 Объявляет — int i;
129 Объявляет — int sezi;
131 Записывает в sezi значение fmult(state_ptr->b[0] >> 2, state_ptr->dq[0])
133 Цикл — for (i = 1; i < 6; i++) /* ACCUM */
135   Обновляет sezi операцией += с fmult(state_ptr->b[i] >> 2, state_ptr->dq[i])
137 Возвращает (sezi)
```

<a id="sym-331679"></a>

## g72x_predictor_pole

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/speech/g72x.c, строка 146 · function

```
int g72x_predictor_pole(struct g72x_state * state_ptr)
```

AST · строки 146–151

```
149 Возвращает (fmult(state_ptr->a[1] >> 2, state_ptr->sr[1]) + fmult(state_ptr->a[0] >> 2, state_ptr->sr[0]))
```

<a id="sym-331680"></a>

## g72x_step_size

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/speech/g72x.c, строка 159 · function

```
int g72x_step_size(struct g72x_state * state_ptr)
```

AST · строки 159–178

```
162 Объявляет — int y;
163 Объявляет — int dif;
164 Объявляет — int al;
166 Если (state_ptr->ap >= 256)
167   Возвращает (state_ptr->yu)
168 Иначе
169   Записывает в y значение state_ptr->yl >> 6
170   Записывает в dif значение state_ptr->yu - y
171   Записывает в al значение state_ptr->ap >> 2
172   Если (dif > 0)
173     Обновляет y операцией += с (dif * al) >> 6
174   Иначе
174     Если (dif < 0)
175       Обновляет y операцией += с (dif * al + 0x3F) >> 6
176   Возвращает (y)
```

<a id="sym-331681"></a>

## g72x_quantize

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/speech/g72x.c, строка 190 · function

```
int g72x_quantize(int d,int y,short * table,int size)
```

AST · строки 190–232

```
196 Объявляет — short dqm;
197 Объявляет — short exp;
198 Объявляет — short mant;
199 Объявляет — short dl;
200 Объявляет — short dln;
201 Объявляет — int i;
208 Записывает в dqm значение abs(d)
209 Записывает в exp значение quan(dqm >> 1, power2, 15)
210 Записывает в mant значение ((dqm << 7) >> exp) & 0x7F
211 Записывает в dl значение (exp << 7) + mant
218 Записывает в dln значение dl - (y >> 2)
225 Записывает в i значение quan(dln, table, size)
226 Если (d < 0)
227   Возвращает ((size << 1) + 1 - i)
228 Иначе
228   Если (i == 0)
229     Возвращает ((size << 1) + 1)
230   Иначе
231     Возвращает (i)
```

<a id="sym-331682"></a>

## g72x_reconstruct

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/speech/g72x.c, строка 241 · function

```
int g72x_reconstruct(int sign,int dqln,int y)
```

AST · строки 241–261

```
246 Объявляет — short dql;
247 Объявляет — short dex;
248 Объявляет — short dqt;
249 Объявляет — short dq;
251 Записывает в dql значение dqln + (y >> 2)
253 Если (dql < 0)
254   Возвращает ((sign) ? -0x8000 : 0)
255 Иначе
256   Записывает в dex значение (dql >> 7) & 15
257   Записывает в dqt значение 128 + (dql & 127)
258   Записывает в dq значение (dqt << 7) >> (14 - dex)
259   Возвращает ((sign) ? (dq - 0x8000) : dq)
```

<a id="sym-331683"></a>

## g72x_update

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/speech/g72x.c, строка 270 · function

```
void g72x_update(int code_size,int y,int wi,int fi,int dq,int sr,int dqsez,struct g72x_state * state_ptr)
```

AST · строки 270–458

```
280 Объявляет — int cnt;
281 Объявляет — short mag, exp;
282 Объявляет — short a2p=0;
283 Объявляет — short a1ul;
284 Объявляет — short pks1;
285 Объявляет — short fa1;
286 Объявляет — char tr;
287 Объявляет — short ylint, thr2, dqthr;
288 Объявляет — short ylfrac, thr1;
289 Объявляет — short pk0;
291 Записывает в pk0 значение (dqsez < 0) ? 1 : 0
293 Записывает в mag значение dq & 0x7FFF
295 Записывает в ylint значение state_ptr->yl >> 15
296 Записывает в ylfrac значение (state_ptr->yl >> 10) & 0x1F
297 Записывает в thr1 значение (32 + ylfrac) << ylint
298 Записывает в thr2 значение (ylint > 9) ? 31 << 10 : thr1
299 Записывает в dqthr значение (thr2 + (thr2 >> 1)) >> 1
300 Если (state_ptr->td == 0)
301   Записывает в tr значение 0
302 Иначе
302   Если (mag <= dqthr)
303     Записывает в tr значение 0
304   Иначе
305     Записывает в tr значение 1
313 Записывает в state_ptr->yu значение y + ((wi - y) >> 5)
316 Если (state_ptr->yu < 544)
317   Записывает в state_ptr->yu значение 544
318 Иначе
318   Если (state_ptr->yu > 5120)
319     Записывает в state_ptr->yu значение 5120
323 Обновляет state_ptr->yl операцией += с state_ptr->yu + ((-state_ptr->yl) >> 6)
328 Если (tr == 1)
329   Записывает в state_ptr->a[0] значение 0
330   Записывает в state_ptr->a[1] значение 0
331   Записывает в state_ptr->b[0] значение 0
332   Записывает в state_ptr->b[1] значение 0
333   Записывает в state_ptr->b[2] значение 0
334   Записывает в state_ptr->b[3] значение 0
335   Записывает в state_ptr->b[4] значение 0
336   Записывает в state_ptr->b[5] значение 0
337 Иначе
338   Записывает в pks1 значение pk0 ^ state_ptr->pk[0]
341   Записывает в a2p значение state_ptr->a[1] - (state_ptr->a[1] >> 7)
342   Если (dqsez != 0)
343     Записывает в fa1 значение (pks1) ? state_ptr->a[0] : -state_ptr->a[0]
344     Если (fa1 < -8191)
345       Обновляет a2p операцией -= с 0x100
346     Иначе
346       Если (fa1 > 8191)
347         Обновляет a2p операцией += с 0xFF
348       Иначе
349         Обновляет a2p операцией += с fa1 >> 5
351     Если (pk0 ^ state_ptr->pk[1])
353       Если (a2p <= -12160)
354         Записывает в a2p значение -12288
355       Иначе
355         Если (a2p >= 12416)
356           Записывает в a2p значение 12288
357         Иначе
358           Обновляет a2p операцией -= с 0x80
359     Иначе
359       Если (a2p <= -12416)
360         Записывает в a2p значение -12288
361       Иначе
361         Если (a2p >= 12160)
362           Записывает в a2p значение 12288
363         Иначе
364           Обновляет a2p операцией += с 0x80
368   Записывает в state_ptr->a[1] значение a2p
372   Обновляет state_ptr->a[0] операцией -= с state_ptr->a[0] >> 8
373   Если (dqsez != 0)
375     Если (pks1 == 0)
376       Обновляет state_ptr->a[0] операцией += с 192
377     Иначе
378       Обновляет state_ptr->a[0] операцией -= с 192
382   Записывает в a1ul значение 15360 - a2p
383   Если (state_ptr->a[0] < -a1ul)
384     Записывает в state_ptr->a[0] значение -a1ul
385   Иначе
385     Если (state_ptr->a[0] > a1ul)
386       Записывает в state_ptr->a[0] значение a1ul
389   Цикл — for (cnt = 0; cnt < 6; cnt++)
390     Если (code_size == 5)
391       Обновляет state_ptr->b[cnt] операцией -= с state_ptr->b[cnt] >> 9
392     Иначе
393       Обновляет state_ptr->b[cnt] операцией -= с state_ptr->b[cnt] >> 8
394     Если (dq & 0x7FFF)
395       Если ((dq ^ state_ptr->dq[cnt]) >= 0)
396         Обновляет state_ptr->b[cnt] операцией += с 128
397       Иначе
398         Обновляет state_ptr->b[cnt] операцией -= с 128
403 Цикл — for (cnt = 5; cnt > 0; cnt--)
404   Записывает в state_ptr->dq[cnt] значение state_ptr->dq[cnt-1]
406 Если (mag == 0)
407   Записывает в state_ptr->dq[0] значение (dq >= 0) ? 0x20 : 0xFC20
408 Иначе
409   Записывает в exp значение quan(mag, power2, 15)
410   Записывает в state_ptr->dq[0] значение (dq >= 0) ? (exp << 6) + ((mag << 6) >> exp) : (exp << 6) + ((mag << 6) >> exp) - 0x400
415 Записывает в state_ptr->sr[1] значение state_ptr->sr[0]
417 Если (sr == 0)
418   Записывает в state_ptr->sr[0] значение 0x20
419 Иначе
419   Если (sr > 0)
420     Записывает в exp значение quan(sr, power2, 15)
421     Записывает в state_ptr->sr[0] значение (exp << 6) + ((sr << 6) >> exp)
422   Иначе
422     Если (sr > -32768)
423       Записывает в mag значение -sr
424       Записывает в exp значение quan(mag, power2, 15)
425       Записывает в state_ptr->sr[0] значение (exp << 6) + ((mag << 6) >> exp) - 0x400
426     Иначе
427       Записывает в state_ptr->sr[0] значение 0xFC20
430 Записывает в state_ptr->pk[1] значение state_ptr->pk[0]
431 Записывает в state_ptr->pk[0] значение pk0
434 Если (tr == 1)
435   Записывает в state_ptr->td значение 0
436 Иначе
436   Если (a2p < -11776)
437     Записывает в state_ptr->td значение 1
438   Иначе
439     Записывает в state_ptr->td значение 0
444 Обновляет state_ptr->dms операцией += с (fi - state_ptr->dms) >> 5
445 Обновляет state_ptr->dml операцией += с (((fi << 2) - state_ptr->dml) >> 7)
447 Если (tr == 1)
448   Записывает в state_ptr->ap значение 256
449 Иначе
449   Если (y < 1536)
450     Обновляет state_ptr->ap операцией += с (0x200 - state_ptr->ap) >> 4
451   Иначе
451     Если (state_ptr->td == 1)
452       Обновляет state_ptr->ap операцией += с (0x200 - state_ptr->ap) >> 4
453     Иначе
453       Если (abs((state_ptr->dms << 2) - state_ptr->dml) >= (state_ptr->dml >> 3))
455         Обновляет state_ptr->ap операцией += с (0x200 - state_ptr->ap) >> 4
456       Иначе
457         Обновляет state_ptr->ap операцией += с (-state_ptr->ap) >> 4
```

<a id="sym-331684"></a>

## g72x_init_state

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/speech/g72x.h, строка 120 · prototype

```
void g72x_init_state(struct g72x_state *)
```

[Разбор связанной реализации](symbols-0332.md#sym-331677)

<a id="sym-331685"></a>

## g721_encoder

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/speech/g72x.h, строка 121 · prototype

```
int g721_encoder(int sample,int in_coding,struct g72x_state * state_ptr)
```

[Разбор связанной реализации](symbols-0332.md#sym-331669)

<a id="sym-331686"></a>

## g721_decoder

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/speech/g72x.h, строка 125 · prototype

```
int g721_decoder(int code,int out_coding,struct g72x_state * state_ptr)
```

[Разбор связанной реализации](symbols-0332.md#sym-331670)

<a id="sym-331687"></a>

## g723_24_encoder

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/speech/g72x.h, строка 129 · prototype

```
int g723_24_encoder(int sample,int in_coding,struct g72x_state * state_ptr)
```

[Разбор связанной реализации](symbols-0332.md#sym-331671)

<a id="sym-331688"></a>

## g723_24_decoder

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/speech/g72x.h, строка 133 · prototype

```
int g723_24_decoder(int code,int out_coding,struct g72x_state * state_ptr)
```

[Разбор связанной реализации](symbols-0332.md#sym-331672)

<a id="sym-331689"></a>

## g723_40_encoder

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/speech/g72x.h, строка 137 · prototype

```
int g723_40_encoder(int sample,int in_coding,struct g72x_state * state_ptr)
```

[Разбор связанной реализации](symbols-0332.md#sym-331673)

<a id="sym-331690"></a>

## g723_40_decoder

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/speech/g72x.h, строка 141 · prototype

```
int g723_40_decoder(int code,int out_coding,struct g72x_state * state_ptr)
```

[Разбор связанной реализации](symbols-0332.md#sym-331674)

<a id="sym-331691"></a>

## g72x_predictor_zero

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/speech/g72x.h, строка 147 · prototype

```
int g72x_predictor_zero(struct g72x_state * state_ptr)
```

[Разбор связанной реализации](symbols-0332.md#sym-331678)

Комментарий исходника

```
Internal functions
```

<a id="sym-331692"></a>

## g72x_predictor_pole

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/speech/g72x.h, строка 148 · prototype

```
int g72x_predictor_pole(struct g72x_state * state_ptr)
```

[Разбор связанной реализации](symbols-0332.md#sym-331679)

<a id="sym-331693"></a>

## g72x_step_size

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/speech/g72x.h, строка 149 · prototype

```
int g72x_step_size(struct g72x_state * state_ptr)
```

[Разбор связанной реализации](symbols-0332.md#sym-331680)

<a id="sym-331694"></a>

## g72x_quantize

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/speech/g72x.h, строка 151 · prototype

```
int g72x_quantize(int d,int y,short * table,int size)
```

[Разбор связанной реализации](symbols-0332.md#sym-331681)

<a id="sym-331695"></a>

## g72x_reconstruct

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/speech/g72x.h, строка 157 · prototype

```
int g72x_reconstruct(int sign,int dqln,int y)
```

[Разбор связанной реализации](symbols-0332.md#sym-331682)

<a id="sym-331696"></a>

## g72x_update

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/speech/g72x.h, строка 162 · prototype

```
void g72x_update(int code_size,int y,int wi,int fi,int dq,int sr,int dqsez,struct g72x_state * state_ptr)
```

[Разбор связанной реализации](symbols-0332.md#sym-331683)

<a id="sym-331697"></a>

## fir_mono

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/speech/rateconv.c, строка 178 · function

```
void fir_mono(int * inp,int * coep,int firlen,int * outp)
```

AST · строки 178–200

```
180 Объявляет — register int akku = 0, *endp;
181 Объявляет — int n1 = (firlen / 8) * 8, n0 = firlen % 8;
183 Записывает в endp значение coep + n1
184 Цикл с условием — while (coep != endp)
185   Обновляет akku операцией += с *inp++ * *coep++
186   Обновляет akku операцией += с *inp++ * *coep++
187   Обновляет akku операцией += с *inp++ * *coep++
188   Обновляет akku операцией += с *inp++ * *coep++
189   Обновляет akku операцией += с *inp++ * *coep++
190   Обновляет akku операцией += с *inp++ * *coep++
191   Обновляет akku операцией += с *inp++ * *coep++
192   Обновляет akku операцией += с *inp++ * *coep++
195 Записывает в endp значение coep + n0
196 Цикл с условием — while (coep != endp)
197   Обновляет akku операцией += с *inp++ * *coep++
199 Записывает в *outp значение akku
```

<a id="sym-331698"></a>

## fir_stereo

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/speech/rateconv.c, строка 203 · function

```
void fir_stereo(int * inp,int * coep,int firlen,int * out1p,int * out2p)
```

AST · строки 203–236

```
206 Объявляет — register int akku1 = 0, akku2 = 0, *endp;
207 Объявляет — int n1 = (firlen / 8) * 8, n0 = firlen % 8;
209 Записывает в endp значение coep + n1
210 Цикл с условием — while (coep != endp)
211   Обновляет akku1 операцией += с *inp++ * *coep
212   Обновляет akku2 операцией += с *inp++ * *coep++
213   Обновляет akku1 операцией += с *inp++ * *coep
214   Обновляет akku2 операцией += с *inp++ * *coep++
215   Обновляет akku1 операцией += с *inp++ * *coep
216   Обновляет akku2 операцией += с *inp++ * *coep++
217   Обновляет akku1 операцией += с *inp++ * *coep
218   Обновляет akku2 операцией += с *inp++ * *coep++
219   Обновляет akku1 операцией += с *inp++ * *coep
220   Обновляет akku2 операцией += с *inp++ * *coep++
221   Обновляет akku1 операцией += с *inp++ * *coep
222   Обновляет akku2 операцией += с *inp++ * *coep++
223   Обновляет akku1 операцией += с *inp++ * *coep
224   Обновляет akku2 операцией += с *inp++ * *coep++
225   Обновляет akku1 операцией += с *inp++ * *coep
226   Обновляет akku2 операцией += с *inp++ * *coep++
229 Записывает в endp значение coep + n0
230 Цикл с условием — while (coep != endp)
231   Обновляет akku1 операцией += с *inp++ * *coep
232   Обновляет akku2 операцией += с *inp++ * *coep++
234 Записывает в *out1p значение akku1
235 Записывает в *out2p значение akku2
```

<a id="sym-331699"></a>

## filtering_on_buffers

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/speech/rateconv.c, строка 250 · function

```
int filtering_on_buffers(cst_rateconv * filt)
```

AST · строки 250–312

```
252 Объявляет — int insize;
254 Вызывает DPRINTF(0, ("filtering_on_buffers(%d)\n", filt->incount))
255 Записывает в insize значение filt->incount + filt->lag
256 Если (filt->channels == 1)
257   Цикл с условием — while (1)
258     Записывает в filt->inoffset значение (filt->cycctr * filt->down)/filt->up
259     Если ((filt->inbaseidx + filt->inoffset + filt->len) > insize)
260       Обновляет filt->inbaseidx операцией -= с insize - filt->len + 1
261       Вызывает memcpy(filt->sin, filt->sin + insize - filt->lag, filt->lag * sizeof(int))
264       Записывает в filt->incount значение 0
265       Возвращает 0
267     Вызывает fir_mono(filt->sin + filt->inoffset + filt->inbaseidx, filt->coep + filt->cycctr * filt->len, filt->len, filt->sout + filt->outidx)
270     Вызывает DPRINTF(1, ("in(%d + %d) = %d cycctr %d out(%d) = %d\n", filt->inoffset, filt->inbaseidx, filt->sin[filt->inoffset + filt->inbaseidx], filt->cycctr, filt->outidx, filt->sout[filt->outidx] >> FIXSHIFT))
275     Операция — ++filt->outidx
276     Операция — ++filt->cycctr
277     Если (!(filt->cycctr %= filt->up))
278       Обновляет filt->inbaseidx операцией += с filt->down
279     Если (!(filt->outidx %= filt->outsize))
280       Возвращает filt->outsize
282 Иначе
282   Если (filt->channels == 2)
289     Цикл с условием — while (1)
290       Записывает в filt->inoffset значение 2*((filt->cycctr * filt->down)/filt->up)
291       Если ((filt->inbaseidx + filt->inoffset + 2*filt->len) > insize)
292         Обновляет filt->inbaseidx операцией -= с insize - 2*filt->len + 2
293         Возвращает filt->outidx
295       Вызывает fir_stereo(filt->sin + filt->inoffset + filt->inbaseidx, filt->coep + filt->cycctr * filt->len, filt->len, filt->sout + filt->outidx, filt->sout + filt->outidx + 1)
300       Обновляет filt->outidx операцией += с 2
301       Операция — ++filt->cycctr
302       Если (!(filt->cycctr %= filt->up))
303         Обновляет filt->inbaseidx операцией += с 2*filt->down
304       Если (!(filt->outidx %= filt->outsize))
305         Возвращает filt->outsize
307   Иначе
308     Вызывает cst_errmsg("filtering_on_buffers: only 1 or 2 channels supported!\n")
309     Вызывает cst_error()
311 Возвращает 0
```

<a id="sym-331700"></a>

## sample_to_int

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/speech/rateconv.c, строка 318 · function

```
void sample_to_int(short * buff,int n)
```

AST · строки 318–331

```
320 Объявляет — short *s, *e;
321 Объявляет — int *d;
323 Если (n < 1)
324   Завершает вызов без значения
325 Записывает в s значение buff + n
326 Записывает в d значение (int*)buff + n
327 Записывает в e значение buff
328 Цикл с условием — while (s != e)
329   Записывает в *--d значение (int)(*--s)
```

<a id="sym-331701"></a>

## int_to_sample

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/speech/rateconv.c, строка 337 · function

```
void int_to_sample(short * buff,int n)
```

AST · строки 337–349

```
339 Объявляет — int *s;
340 Объявляет — short *e, *d;
342 Если (n < 1)
343   Завершает вызов без значения
344 Записывает в s значение (int *)buff
345 Записывает в d значение buff
346 Записывает в e значение buff + n
347 Цикл с условием — while (d != e)
348   Записывает в *d++ значение (*s++ >> FIXSHIFT)
```

<a id="sym-331702"></a>

## cst_rateconv_in

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/speech/rateconv.c, строка 355 · function

```
int cst_rateconv_in(cst_rateconv * filt,const short * inptr,int max)
```

AST · строки 355–365

```
357 Если (max > filt->insize - filt->lag)
358   Записывает в max значение filt->insize - filt->lag
359 Если (max > 0)
360   Вызывает memcpy(filt->sin + filt->lag, inptr, max * sizeof(short))
361   Вызывает sample_to_int((short *)(filt->sin + filt->lag), max)
363 Записывает в filt->incount значение max
364 Возвращает max
```

<a id="sym-331703"></a>

## cst_rateconv_out

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/speech/rateconv.c, строка 371 · function

```
int cst_rateconv_out(cst_rateconv * filt,short * outptr,int max)
```

AST · строки 371–382

```
373 Объявляет — int outsize;
375 Если ((outsize = filtering_on_buffers(filt)) == 0)
376   Возвращает 0
377 Если (max > outsize)
378   Записывает в max значение outsize
379 Вызывает int_to_sample((short *)filt->sout, max)
380 Вызывает memcpy(outptr, filt->sout, max * sizeof(short))
381 Возвращает max
```

<a id="sym-331704"></a>

## cst_rateconv_leadout

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/speech/rateconv.c, строка 385 · function

```
int cst_rateconv_leadout(cst_rateconv * filt)
```

AST · строки 385–390

```
387 Вызывает memset(filt->sin + filt->lag, 0, filt->lag * sizeof(int))
388 Записывает в filt->incount значение filt->lag
389 Возвращает filt->lag
```

<a id="sym-331705"></a>

## sinc

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/speech/rateconv.c, строка 396 · function

```
double sinc(double x)
```

AST · строки 396–399

```
398 Возвращает (fabs(x) < 1E-50 ? 1.0 : sin(fmod(x,2*M_PI))/x)
```

<a id="sym-331706"></a>

## interpol_func

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/speech/rateconv.c, строка 406 · function

```
double interpol_func(double t,double fgk,double fgg)
```

AST · строки 406–409

```
408 Возвращает (2*fgk*sinc(M_PI*2*fgk*t)*exp(-M_PI*sqr(2*fgg*t)))
```

<a id="sym-331707"></a>

## coefficient

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/speech/rateconv.c, строка 416 · function

```
int coefficient(int i,int q,cst_rateconv * filt)
```

AST · строки 416–422

```
418 Возвращает (int)(FIXMUL * filt->gain * interpol_func((fmod(q* filt->down/(double)filt->up,1.0) + (filt->len-1)/2.0 - i) / filt->fsin, filt->fgk, filt->fgg) / filt->fsin)
```

<a id="sym-331708"></a>

## make_coe

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/speech/rateconv.c, строка 428 · function

```
void make_coe(cst_rateconv * filt)
```

AST с фрагментами · строки 428–439

```
430 Объявляет — int i, q;
432 Записывает в filt->coep значение cst_alloc(int, filt->len * filt->up)
433 Цикл — for (i = 0; i < filt->len; i++)
434   Цикл — for (q = 0; q < filt->up; q++)
435     Записывает в filt->coep[q * filt->len + i] значение coefficient(i, q, filt)
```

<a id="sym-331709"></a>

## new_rateconv

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/speech/rateconv.c, строка 442 · function

```
cst_rateconv * new_rateconv(int up,int down,int channels)
```

AST с фрагментами · строки 442–475

```
444 Объявляет — cst_rateconv *filt;
446 Если (!(channels == 1 || channels == 2))
447   Вызывает cst_errmsg("new_rateconv: channels must be 1 or 2\n")
448   Вызывает cst_error()
451 Записывает в filt значение cst_alloc(cst_rateconv, 1)
452 Записывает в filt->fsin значение 1.0
453 Записывает в filt->gain значение 0.8
454 Записывает в filt->fgg значение 0.0116
455 Записывает в filt->fgk значение 0.461
456 Записывает в filt->len значение 162
457 Записывает в filt->down значение down
458 Записывает в filt->up значение up
459 Записывает в filt->channels значение channels
461 Если (down > up)
462   Обновляет filt->fgg операцией *= с (double) up / down
463   Обновляет filt->fgk операцией *= с (double) up / down
464   Записывает в filt->len значение filt->len * down / up
467 Вызывает make_coe(filt)
468 Записывает в filt->lag значение (filt->len - 1) * channels
469 Записывает в filt->insize значение channels*filt->len + filt->lag
470 Записывает в filt->outsize значение channels*filt->len
471 Записывает в filt->sin значение cst_alloc(int, filt->insize)
472 Записывает в filt->sout значение cst_alloc(int, filt->outsize)
474 Возвращает filt
```

<a id="sym-331710"></a>

## delete_rateconv

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/speech/rateconv.c, строка 478 · function

```
void delete_rateconv(cst_rateconv * filt)
```

AST · строки 478–484

```
480 Вызывает cst_free(filt->coep)
481 Вызывает cst_free(filt->sin)
482 Вызывает cst_free(filt->sout)
483 Вызывает cst_free(filt)
```

<a id="sym-331711"></a>

## CST_VAL_REGISTER_TYPE_NODEL

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/stats/cst_cart.c, строка 44 · function

```
CST_VAL_REGISTER_TYPE_NODEL(cart,cst_cart)
```

Границы Ctags · строки 44–72

```
56 Объявляет — int i;
58 Если (cart == NULL)
59   Завершает вызов без значения
61 Цикл — for (i=0; cart->rule_table[i].val; i++)
62   Вызывает delete_val((cst_val *)(void *)cart->rule_table[i].val)
63 Вызывает cst_free((void *)cart->rule_table)
65 Цикл — for (i=0; cart->feat_table[i]; i++)
66   Вызывает cst_free((void *)cart->feat_table[i])
67 Вызывает cst_free((void *)cart->feat_table)
69 Вызывает cst_free(cart)
71 Завершает вызов без значения
```

<a id="sym-331712"></a>

## cart_print_node

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/stats/cst_cart.c, строка 81 · function

```
void cart_print_node(int n,const cst_cart * tree)
```

AST · строки 81–98

```
83 Вызывает printf("%s ",cst_cart_node_feat(n,tree))
84 Если (cst_cart_node_op(n,tree) == CST_CART_OP_IS)
85   Вызывает printf("IS ")
86 Иначе
86   Если (cst_cart_node_op(n,tree) == CST_CART_OP_LESS)
87     Вызывает printf("< ")
88   Иначе
88     Если (cst_cart_node_op(n,tree) == CST_CART_OP_GREATER)
89       Вызывает printf("> ")
90     Иначе
90       Если (cst_cart_node_op(n,tree) == CST_CART_OP_IN)
91         Вызывает printf("IN ")
92       Иначе
92         Если (cst_cart_node_op(n,tree) == CST_CART_OP_MATCHES)
93           Вызывает printf("MATCHES ")
94         Иначе
95           Вызывает printf("*%d* ",cst_cart_node_op(n,tree))
96 Вызывает val_print(stdout,cst_cart_node_val(n,tree))
97 Вызывает printf("\n")
```

<a id="sym-331713"></a>

## cart_interpret

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/stats/cst_cart.c, строка 101 · function

```
const cst_val * cart_interpret(cst_item * item,const cst_cart * tree)
```

AST · строки 101–172

```
104 Объявляет — const cst_val *v=0;
105 Объявляет — const cst_val *tree_val;
106 Объявляет — const char *tree_feat = "";
107 Объявляет — cst_features *fcache;
108 Объявляет — int r=0;
109 Объявляет — int node=0;
111 Записывает в fcache значение new_features_local(item_utt(item)->ctx)
113 Цикл с условием — while (cst_cart_node_op(node,tree) != CST_CART_OP_LEAF)
115   Ветка препроцессора — #if CART_DEBUG
116     Вызывает cart_print_node(node,tree)
118   Записывает в tree_feat значение cst_cart_node_feat(node,tree)
120   Записывает в v значение get_param_val(fcache,tree_feat,0)
121   Если (v == 0)
123     Записывает в v значение ffeature(item,tree_feat)
124     Вызывает feat_set(fcache,tree_feat,v)
127   Ветка препроцессора — #if CART_DEBUG
128     Вызывает val_print(stdout,v)
128     Вызывает printf("\n")
130   Записывает в tree_val значение cst_cart_node_val(node,tree)
131   Если (cst_cart_node_op(node,tree) == CST_CART_OP_IS)
134     Записывает в r значение val_equal(v,tree_val)
136   Иначе
136     Если (cst_cart_node_op(node,tree) == CST_CART_OP_LESS)
137       Записывает в r значение val_less(v,tree_val)
138     Иначе
138       Если (cst_cart_node_op(node,tree) == CST_CART_OP_GREATER)
139         Записывает в r значение val_greater(v,tree_val)
140       Иначе
140         Если (cst_cart_node_op(node,tree) == CST_CART_OP_IN)
141           Записывает в r значение val_member(v,tree_val)
142         Иначе
142           Если (cst_cart_node_op(node,tree) == CST_CART_OP_MATCHES)
143             Записывает в r значение cst_regex_match(cst_regex_table[val_int(tree_val)], val_string(v))
145           Иначе
147             Вызывает cst_errmsg("cart_interpret_question: unknown op type %d\n", cst_cart_node_op(node,tree))
149             Вызывает cst_error()
152   Если (r)
154     Ветка препроцессора — #if CART_DEBUG
155       Вызывает printf("   YES\n")
157     Записывает в node значение cst_cart_node_yes(node,tree)
159   Иначе
161     Ветка препроцессора — #if CART_DEBUG
162       Вызывает printf("   NO\n")
164     Записывает в node значение cst_cart_node_no(node,tree)
168 Вызывает delete_features(fcache)
170 Возвращает cst_cart_node_val(node,tree)
```

<a id="sym-331714"></a>

## new_ss

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/stats/cst_ss.c, строка 45 · function

```
cst_ss * new_ss()
```

AST · строки 45–49

```
47 Объявляет — cst_ss *ss = cst_alloc(cst_ss,1);
48 Возвращает ss
```

<a id="sym-331715"></a>

## delete_ss

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/stats/cst_ss.c, строка 51 · function

```
void delete_ss(cst_ss * ss)
```

Передаёт управление cst_free с аргументами ss. Сам вызов записан как отдельная инструкция.

AST · строки 51–54

```
53 Вызывает cst_free(ss)
```

<a id="sym-331716"></a>

## ss_reset

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/stats/cst_ss.c, строка 56 · function

```
void ss_reset(cst_ss * ss)
```

AST · строки 56–61

```
58 Записывает в ss->num_samples значение 0
59 Записывает в ss->sum значение 0
60 Записывает в ss->sumx значение 0
```

<a id="sym-331717"></a>

## ss_mean

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/stats/cst_ss.c, строка 63 · function

```
double ss_mean(cst_ss * ss)
```

AST · строки 63–69

```
65 Если (ss->num_samples > 0)
66   Возвращает ss->sum/ss->num_samples
67 Иначе
68   Возвращает 0
```

<a id="sym-331718"></a>

## ss_variance

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/stats/cst_ss.c, строка 71 · function

```
double ss_variance(cst_ss * ss)
```

AST · строки 71–78

```
73 Если (ss->num_samples > 1)
74   Возвращает ((ss->num_samples*ss->sumx)-(ss->sum*ss->sum))/ (ss->num_samples*(ss->num_samples-1))
76 Иначе
77   Возвращает 0
```

<a id="sym-331719"></a>

## ss_stddev

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/stats/cst_ss.c, строка 80 · function

```
double ss_stddev(cst_ss * ss)
```

AST · строки 80–83

```
82 Возвращает sqrt(ss_variance(ss))
```

<a id="sym-331720"></a>

## ss_cummulate

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/stats/cst_ss.c, строка 85 · function

```
void ss_cummulate(cst_ss * ss,double a)
```

AST · строки 85–90

```
87 Обновляет ss->sum операцией += с a
88 Обновляет ss->sumx операцией += с a*a
89 Операция — ss->num_samples++
```

<a id="sym-331721"></a>

## ss_cummulate_n

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/stats/cst_ss.c, строка 92 · function

```
void ss_cummulate_n(cst_ss * ss,double a,double count)
```

AST · строки 92–97

```
94 Обновляет ss->sum операцией += с a*count
95 Обновляет ss->sumx операцией += с (a*a)*count
96 Обновляет ss->num_samples операцией += с count
```

<a id="sym-331722"></a>

## vit_point_init_path_array

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/stats/cst_viterbi.c, строка 44 · prototype

```
void vit_point_init_path_array(cst_vit_point * n,int num_states)
```

[Разбор связанной реализации](symbols-0332.md#sym-331739)

<a id="sym-331723"></a>

## vit_point_init_dynamic_path_array

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/stats/cst_viterbi.c, строка 45 · prototype

```
void vit_point_init_dynamic_path_array(cst_vit_point * n,cst_vit_cand * c)
```

[Разбор связанной реализации](symbols-0332.md#sym-331740)

<a id="sym-331724"></a>

## vit_add_paths

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/stats/cst_viterbi.c, строка 47 · prototype

```
void vit_add_paths(cst_viterbi * vd,cst_vit_point * point,cst_vit_path * path)
```

[Разбор связанной реализации](symbols-0332.md#sym-331742)

<a id="sym-331725"></a>

## vit_add_path

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/stats/cst_viterbi.c, строка 50 · prototype

```
void vit_add_path(cst_viterbi * vd,cst_vit_point * p,cst_vit_path * np)
```

[Разбор связанной реализации](symbols-0332.md#sym-331743)

<a id="sym-331726"></a>

## find_best_path

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/stats/cst_viterbi.c, строка 51 · prototype

```
cst_vit_path * find_best_path(cst_viterbi * vd)
```

[Разбор связанной реализации](symbols-0332.md#sym-331746)

<a id="sym-331727"></a>

## betterthan

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/stats/cst_viterbi.c, строка 52 · prototype

```
int betterthan(cst_viterbi * v,int a,int b)
```

[Разбор связанной реализации](symbols-0332.md#sym-331747)

<a id="sym-331728"></a>

## new_vit_cand

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/stats/cst_viterbi.c, строка 54 · function

```
cst_vit_cand * new_vit_cand()
```

AST с фрагментами · строки 54–59

```
56 Объявляет — cst_vit_cand *c = cst_alloc(struct cst_vit_cand_struct,1);
58 Возвращает c
```

<a id="sym-331729"></a>

## vit_cand_set

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/stats/cst_viterbi.c, строка 61 · function

```
void vit_cand_set(cst_vit_cand * vc,cst_val * val)
```

AST · строки 61–67

```
63 Если (vc->val)
64   Вызывает delete_val(vc->val)
65 Записывает в vc->val значение val
66 Вызывает val_inc_refcount(vc->val)
```

<a id="sym-331730"></a>

## vit_cand_set_int

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/stats/cst_viterbi.c, строка 69 · function

```
void vit_cand_set_int(cst_vit_cand * vc,int ival)
```

AST · строки 69–73

```
71 Записывает в vc->ival значение ival
72 Вызывает vit_cand_set(vc, int_val(ival))
```

<a id="sym-331731"></a>

## delete_vit_cand

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/stats/cst_viterbi.c, строка 75 · function

```
void delete_vit_cand(cst_vit_cand * vc)
```

AST · строки 75–83

```
77 Если (vc)
79   Вызывает delete_val(vc->val)
80   Вызывает delete_vit_cand(vc->next)
81   Вызывает cst_free(vc)
```

<a id="sym-331732"></a>

## new_vit_path

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/stats/cst_viterbi.c, строка 85 · function

```
cst_vit_path * new_vit_path()
```

AST с фрагментами · строки 85–90

```
87 Объявляет — cst_vit_path *p = cst_alloc(struct cst_vit_path_struct,1);
89 Возвращает p
```

<a id="sym-331733"></a>

## delete_vit_path

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/stats/cst_viterbi.c, строка 92 · function

```
void delete_vit_path(cst_vit_path * vp)
```

AST · строки 92–101

```
94 Если (vp)
96   Если (vp->f)
97     Вызывает delete_features(vp->f)
98   Вызывает delete_vit_path(vp->next)
99   Вызывает cst_free(vp)
```

<a id="sym-331734"></a>

## new_vit_point

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/stats/cst_viterbi.c, строка 103 · function

```
cst_vit_point * new_vit_point()
```

AST с фрагментами · строки 103–108

```
105 Объявляет — cst_vit_point *p = cst_alloc(struct cst_vit_point_struct,1);
107 Возвращает p
```

<a id="sym-331735"></a>

## delete_vit_point

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/stats/cst_viterbi.c, строка 110 · function

```
void delete_vit_point(cst_vit_point * vp)
```

AST · строки 110–129

```
112 Объявляет — int i;
114 Если (vp)
116   Если (vp->paths)
117     Вызывает delete_vit_path(vp->paths)
118   Если (vp->num_states != 0)
120     Цикл — for (i=0; i<vp->num_states; i++)
121       Если (vp->state_paths[i])
122         Вызывает delete_vit_path(vp->state_paths[i])
123     Вызывает cst_free(vp->state_paths)
125   Вызывает delete_vit_cand(vp->cands)
126   Вызывает delete_vit_point(vp->next)
127   Вызывает cst_free(vp)
```

<a id="sym-331736"></a>

## new_viterbi

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/stats/cst_viterbi.c, строка 131 · function

```
cst_viterbi * new_viterbi(cst_vit_cand_f_t * cand_func,cst_vit_path_f_t * path_func)
```

AST с фрагментами · строки 131–140

```
134 Объявляет — cst_viterbi *v = cst_alloc(struct cst_viterbi_struct,1);
136 Записывает в v->cand_func значение cand_func
137 Записывает в v->path_func значение path_func
138 Записывает в v->f значение new_features()
139 Возвращает v
```

<a id="sym-331737"></a>

## delete_viterbi

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/stats/cst_viterbi.c, строка 142 · function

```
void delete_viterbi(cst_viterbi * vd)
```

AST · строки 142–152

```
144 Если (vd)
146   Вызывает delete_vit_point(vd->timeline)
147   Вызывает delete_features(vd->f)
148   Вызывает cst_free(vd)
151 Завершает вызов без значения
```

<a id="sym-331738"></a>

## viterbi_initialise

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/stats/cst_viterbi.c, строка 154 · function

```
void viterbi_initialise(cst_viterbi * vd,cst_relation * r)
```

AST · строки 154–187

```
156 Объявляет — cst_item *i;
157 Объявляет — cst_vit_point *last = 0;
158 Объявляет — cst_vit_point *n = 0;
162 Цикл — for (i=relation_head(r); TRUE ; i=item_next(i))
164   Записывает в n значение new_vit_point()
165   Записывает в n->item значение i
166   Если (vd->num_states > 0)
167     Вызывает vit_point_init_path_array(n,vd->num_states)
168   Если (last)
169     Записывает в last->next значение n
170   Иначе
171     Записывает в vd->timeline значение n
172   Записывает в last значение n
175   Если (i == 0)
177     Записывает в vd->last_point значение n
178     Выходит из ближайшего цикла или switch — break;
182 Если (vd->num_states == 0)
183   Записывает в vd->timeline->paths значение new_vit_path()
184 Если (vd->num_states == -1)
185   Вызывает vit_point_init_path_array(vd->timeline,1)
```

<a id="sym-331739"></a>

## vit_point_init_path_array

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/stats/cst_viterbi.c, строка 189 · function

```
void vit_point_init_path_array(cst_vit_point * n,int num_states)
```

AST с фрагментами · строки 189–193

```
191 Записывает в n->num_states значение num_states
192 Записывает в n->state_paths значение cst_alloc(cst_vit_path*,num_states)
```

<a id="sym-331740"></a>

## vit_point_init_dynamic_path_array

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/stats/cst_viterbi.c, строка 195 · function

```
void vit_point_init_dynamic_path_array(cst_vit_point * n,cst_vit_cand * c)
```

AST · строки 195–205

```
198 Объявляет — int i;
199 Объявляет — cst_vit_cand *cc;
201 Цикл — for (cc=c,i=0; cc; i++,cc=cc->next)
202   Записывает в cc->pos значение i
204 Вызывает vit_point_init_path_array(n,i)
```

<a id="sym-331741"></a>

## viterbi_decode

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/stats/cst_viterbi.c, строка 207 · function

```
void viterbi_decode(cst_viterbi * vd)
```

AST · строки 207–251

```
209 Объявляет — cst_vit_point *p;
210 Объявляет — cst_vit_path *np;
211 Объявляет — cst_vit_cand *c;
212 Объявляет — int i;
215 Цикл — for (p=vd->timeline; p->next != NULL; p=p->next)
218   Записывает в p->cands значение (*vd->cand_func)(p->item,vd)
219   Если (vd->num_states != 0)
221     Если (vd->num_states == -1)
222       Вызывает vit_point_init_dynamic_path_array(p->next,p->cands)
223     Цикл — for (i=0; i<p->num_states; i++)
226       Если (((p == vd->timeline) && i==0) || (p->state_paths[i] != 0))
228         Цикл — for (c=p->cands; c; c=c->next)
230           Записывает в np значение (*vd->path_func)(p->state_paths[i],c,vd)
231           Вызывает vit_add_paths(vd,p->next,np)
236   Иначе
238     Вызывает cst_errmsg("viterbi, general beam search not implemented\n")
```

<a id="sym-331742"></a>

## vit_add_paths

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/stats/cst_viterbi.c, строка 253 · function

```
void vit_add_paths(cst_viterbi * vd,cst_vit_point * point,cst_vit_path * path)
```

AST · строки 253–265

```
258 Объявляет — cst_vit_path *p, *next_p;
260 Цикл — for (p=path; p; p=next_p)
262   Записывает в next_p значение p->next
263   Вызывает vit_add_path(vd,point,p)
```

<a id="sym-331743"></a>

## vit_add_path

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/stats/cst_viterbi.c, строка 267 · function

```
void vit_add_path(cst_viterbi * vd,cst_vit_point * p,cst_vit_path * np)
```

AST · строки 267–280

```
269 Если (p->state_paths[np->state] == 0)
271   Записывает в p->state_paths[np->state] значение np
273 Иначе
273   Если (betterthan(vd,np->score,p->state_paths[np->state]->score))
275     Вызывает delete_vit_path(p->state_paths[np->state])
276     Записывает в p->state_paths[np->state] значение np
278   Иначе
279     Вызывает delete_vit_path(np)
```

<a id="sym-331744"></a>

## viterbi_result

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/stats/cst_viterbi.c, строка 282 · function

```
int viterbi_result(cst_viterbi * vd,const char * n)
```

AST · строки 282–304

```
286 Объявляет — cst_vit_path *p;
288 Если ((vd->timeline == 0) || (vd->timeline->next == 0))
289   Возвращает TRUE
290 Записывает в p значение find_best_path(vd)
291 Если (p == NULL)
292   Возвращает FALSE
294 Цикл — for (; p; p=p->from)
295   Если (p->cand)
297     Ветка препроцессора — #if 1
298       Вызывает item_set_int(p->cand->item,"cl_total_score",p->score)
299       Вызывает item_set_int(p->cand->item,"cl_cand_score",p->cand->score)
301     Вызывает item_set(p->cand->item,n,p->cand->val)
303 Возвращает TRUE
```

<a id="sym-331745"></a>

## viterbi_copy_feature

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/stats/cst_viterbi.c, строка 306 · function

```
void viterbi_copy_feature(cst_viterbi * vd,const char * featname)
```

AST · строки 306–319

```
309 Объявляет — cst_vit_path *p;
311 Записывает в p значение find_best_path(vd)
312 Если (p == NULL)
313   Завершает вызов без значения
315 Цикл — for (; p; p=p->from)
316   Если (p->cand && feat_present(p->f, featname))
317     Вызывает item_set(p->cand->item,featname,feat_val(p->f,featname))
318 Завершает вызов без значения
```

<a id="sym-331746"></a>

## find_best_path

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/stats/cst_viterbi.c, строка 321 · function

```
cst_vit_path * find_best_path(cst_viterbi * vd)
```

AST · строки 321–350

```
323 Объявляет — cst_vit_point *t;
324 Объявляет — int best,worst;
325 Объявляет — cst_vit_path *best_p=NULL;
326 Объявляет — int i;
328 Если (vd->big_is_good)
329   Записывает в worst значение -INT_MAX
330 Иначе
331   Записывает в worst значение INT_MAX
332 Записывает в best значение worst
334 Записывает в t значение vd->last_point
336 Если (vd->num_states != 0)
338   Цикл — for (i=0; i<t->num_states; i++)
340     Если ((t->state_paths[i] != NULL) && (betterthan(vd,t->state_paths[i]->score, best)))
343       Записывает в best значение t->state_paths[i]->score
344       Записывает в best_p значение t->state_paths[i]
349 Возвращает best_p
```

<a id="sym-331747"></a>

## betterthan

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/stats/cst_viterbi.c, строка 352 · function

```
int betterthan(cst_viterbi * v,int a,int b)
```

AST · строки 352–361

```
357 Если (v->big_is_good)
358   Возвращает (a > b)
359 Иначе
360   Возвращает (a < b)
```

<a id="sym-331748"></a>

## word_break

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_ffeatures.c, строка 44 · prototype

```
const cst_val * word_break(const cst_item * word)
```

[Разбор связанной реализации](symbols-0332.md#sym-331807)

<a id="sym-331749"></a>

## word_punc

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_ffeatures.c, строка 45 · prototype

```
const cst_val * word_punc(const cst_item * word)
```

[Разбор связанной реализации](symbols-0332.md#sym-331806)

<a id="sym-331750"></a>

## word_numsyls

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_ffeatures.c, строка 46 · prototype

```
const cst_val * word_numsyls(const cst_item * word)
```

[Разбор связанной реализации](symbols-0332.md#sym-331808)

<a id="sym-331751"></a>

## ssyl_in

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_ffeatures.c, строка 47 · prototype

```
const cst_val * ssyl_in(const cst_item * syl)
```

[Разбор связанной реализации](symbols-0332.md#sym-331809)

<a id="sym-331752"></a>

## syl_in

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_ffeatures.c, строка 48 · prototype

```
const cst_val * syl_in(const cst_item * syl)
```

[Разбор связанной реализации](symbols-0332.md#sym-331811)

<a id="sym-331753"></a>

## syl_out

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_ffeatures.c, строка 49 · prototype

```
const cst_val * syl_out(const cst_item * syl)
```

[Разбор связанной реализации](symbols-0332.md#sym-331812)

<a id="sym-331754"></a>

## syl_break

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_ffeatures.c, строка 50 · prototype

```
const cst_val * syl_break(const cst_item * syl)
```

[Разбор связанной реализации](symbols-0332.md#sym-331813)

<a id="sym-331755"></a>

## syl_codasize

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_ffeatures.c, строка 51 · prototype

```
const cst_val * syl_codasize(const cst_item * syl)
```

[Разбор связанной реализации](symbols-0332.md#sym-331815)

<a id="sym-331756"></a>

## syl_onsetsize

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_ffeatures.c, строка 52 · prototype

```
const cst_val * syl_onsetsize(const cst_item * syl)
```

[Разбор связанной реализации](symbols-0332.md#sym-331816)

<a id="sym-331757"></a>

## accented

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_ffeatures.c, строка 53 · prototype

```
const cst_val * accented(const cst_item * p)
```

[Разбор связанной реализации](symbols-0332.md#sym-331787)

<a id="sym-331758"></a>

## ph_vc

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_ffeatures.c, строка 63 · function

```
const cst_val * ph_vc(const cst_item * p)
```

AST · строки 63–66

```
65 Возвращает phone_feature(item_phoneset(p),item_name(p),"vc")
```

<a id="sym-331759"></a>

## ph_vlng

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_ffeatures.c, строка 67 · function

```
const cst_val * ph_vlng(const cst_item * p)
```

AST · строки 67–70

```
69 Возвращает phone_feature(item_phoneset(p),item_name(p),"vlng")
```

<a id="sym-331760"></a>

## ph_vheight

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_ffeatures.c, строка 71 · function

```
const cst_val * ph_vheight(const cst_item * p)
```

AST · строки 71–74

```
73 Возвращает phone_feature(item_phoneset(p),item_name(p),"vheight")
```

<a id="sym-331761"></a>

## ph_vrnd

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_ffeatures.c, строка 75 · function

```
const cst_val * ph_vrnd(const cst_item * p)
```

AST · строки 75–78

```
77 Возвращает phone_feature(item_phoneset(p),item_name(p),"vrnd")
```

<a id="sym-331762"></a>

## ph_vfront

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_ffeatures.c, строка 79 · function

```
const cst_val * ph_vfront(const cst_item * p)
```

AST · строки 79–82

```
81 Возвращает phone_feature(item_phoneset(p),item_name(p),"vfront")
```

<a id="sym-331763"></a>

## ph_ctype

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_ffeatures.c, строка 83 · function

```
const cst_val * ph_ctype(const cst_item * p)
```

AST · строки 83–86

```
85 Возвращает phone_feature(item_phoneset(p),item_name(p),"ctype")
```

<a id="sym-331764"></a>

## ph_cplace

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_ffeatures.c, строка 87 · function

```
const cst_val * ph_cplace(const cst_item * p)
```

AST · строки 87–90

```
89 Возвращает phone_feature(item_phoneset(p),item_name(p),"cplace")
```

<a id="sym-331765"></a>

## ph_cvox

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_ffeatures.c, строка 91 · function

```
const cst_val * ph_cvox(const cst_item * p)
```

AST · строки 91–94

```
93 Возвращает phone_feature(item_phoneset(p),item_name(p),"cvox")
```

<a id="sym-331766"></a>

## cg_duration

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_ffeatures.c, строка 96 · function

```
const cst_val * cg_duration(const cst_item * p)
```

AST · строки 96–107

```
100 Если (!p)
101   Возвращает float_val(0.0)
102 Иначе
102   Если (!item_prev(p))
103     Возвращает item_feat(p,"end")
104   Иначе
105     Возвращает float_val(item_feat_float(p,"end") - item_feat_float(item_prev(p),"end"))
```

<a id="sym-331767"></a>

## cg_state_pos

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_ffeatures.c, строка 113 · function

```
const cst_val * cg_state_pos(const cst_item * p)
```

AST · строки 113–123

```
115 Объявляет — const char *name;
116 Записывает в name значение item_feat_string(p,"name")
117 Если (!cst_streq(name,ffeature_string(p,"p.name")))
118   Возвращает (cst_val *)&val_string_pos_b
119 Если (cst_streq(name,ffeature_string(p,"n.name")))
120   Возвращает (cst_val *)&val_string_pos_m
121 Иначе
122   Возвращает (cst_val *)&val_string_pos_e
```

<a id="sym-331768"></a>

## cg_state_place

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_ffeatures.c, строка 125 · function

```
const cst_val * cg_state_place(const cst_item * p)
```

AST · строки 125–136

```
127 Объявляет — float start, end;
128 Объявляет — int thisone;
129 Записывает в start значение (float)ffeature_int(p,"R:mcep_link.parent.daughter1.frame_number")
130 Записывает в end значение (float)ffeature_int(p,"R:mcep_link.parent.daughtern.frame_number")
131 Записывает в thisone значение item_feat_int(p,"frame_number")
132 Если ((end-start) == 0.0)
133   Возвращает float_val(0.0)
134 Иначе
135   Возвращает float_val((thisone-start)/(end-start))
```

<a id="sym-331769"></a>

## cg_state_index

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_ffeatures.c, строка 138 · function

```
const cst_val * cg_state_index(const cst_item * p)
```

AST · строки 138–145

```
140 Объявляет — float start;
141 Объявляет — int thisone;
142 Записывает в start значение (float)ffeature_int(p,"R:mcep_link.parent.daughter1.frame_number")
143 Записывает в thisone значение item_feat_int(p,"frame_number")
144 Возвращает float_val(thisone-start)
```

<a id="sym-331770"></a>

## cg_state_rindex

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_ffeatures.c, строка 147 · function

```
const cst_val * cg_state_rindex(const cst_item * p)
```

AST · строки 147–154

```
149 Объявляет — float end;
150 Объявляет — int thisone;
151 Записывает в end значение (float)ffeature_int(p,"R:mcep_link.parent.daughtern.frame_number")
152 Записывает в thisone значение item_feat_int(p,"frame_number")
153 Возвращает float_val(end-thisone)
```

<a id="sym-331771"></a>

## cg_phone_place

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_ffeatures.c, строка 156 · function

```
const cst_val * cg_phone_place(const cst_item * p)
```

AST · строки 156–167

```
158 Объявляет — float start, end;
159 Объявляет — int thisone;
160 Записывает в start значение (float)ffeature_int(p,"R:mcep_link.parent.R:segstate.parent.daughter1.R:mcep_link.daughter1.frame_number")
161 Записывает в end значение (float)ffeature_int(p,"R:mcep_link.parent.R:segstate.parent.daughtern.R:mcep_link.daughtern.frame_number")
162 Записывает в thisone значение item_feat_int(p,"frame_number")
163 Если ((end-start) == 0.0)
164   Возвращает float_val(0.0)
165 Иначе
166   Возвращает float_val((thisone-start)/(end-start))
```

<a id="sym-331772"></a>

## cg_phone_index

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_ffeatures.c, строка 169 · function

```
const cst_val * cg_phone_index(const cst_item * p)
```

AST · строки 169–176

```
171 Объявляет — float start;
172 Объявляет — int thisone;
173 Записывает в start значение (float)ffeature_int(p,"R:mcep_link.parent.R:segstate.parent.daughter1.R:mcep_link.daughter1.frame_number")
174 Записывает в thisone значение item_feat_int(p,"frame_number")
175 Возвращает float_val(thisone-start)
```

<a id="sym-331773"></a>

## cg_phone_rindex

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_ffeatures.c, строка 178 · function

```
const cst_val * cg_phone_rindex(const cst_item * p)
```

AST · строки 178–185

```
180 Объявляет — float end;
181 Объявляет — int thisone;
182 Записывает в end значение (float)ffeature_int(p,"R:mcep_link.parent.R:segstate.parent.daughtern.R:mcep_link.daughtern.frame_number")
183 Записывает в thisone значение item_feat_int(p,"frame_number")
184 Возвращает float_val(end-thisone)
```

<a id="sym-331774"></a>

## cg_is_pau

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_ffeatures.c, строка 187 · function

```
const cst_val * cg_is_pau(const cst_item * p)
```

AST · строки 187–193

```
189 Если (p && cst_streq("pau",item_feat_string(p,"name")))
190   Возвращает &val_int_1
191 Иначе
192   Возвращает &val_int_0
```

<a id="sym-331775"></a>

## cg_find_phrase_number

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_ffeatures.c, строка 195 · function

```
const cst_val * cg_find_phrase_number(const cst_item * p)
```

AST · строки 195–204

```
197 Объявляет — const cst_item *v;
198 Объявляет — int x = 0;
200 Цикл — for (v=item_prev(p); v; v=item_prev(v))
201   Операция — x++
203 Возвращает val_int_n(x)
```

<a id="sym-331776"></a>

## cg_position_in_phrasep

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_ffeatures.c, строка 206 · function

```
const cst_val * cg_position_in_phrasep(const cst_item * p)
```

AST · строки 206–224

```
208 Объявляет — float pstart, pend, phrasenumber;
209 Объявляет — float x;
210 Операция — #define CG_FRAME_SHIFT 0.005
212 Записывает в pstart значение ffeature_float(p,"R:mcep_link.parent.R:segstate.parent.R:SylStructure.parent.parent.R:Phrase.parent.daughter1.R:SylStructure.daughter1.daughter1.R:Segment.p.end")
213 Записывает в pend значение ffeature_float(p,"R:mcep_link.parent.R:segstate.parent.R:SylStructure.parent.parent.R:Phrase.parent.daughtern.R:SylStructure.daughtern.daughtern.R:Segment.end")
214 Записывает в phrasenumber значение ffeature_float(p,"R:mcep_link.parent.R:segstate.parent.R:SylStructure.parent.parent.R:Phrase.parent.lisp_cg_find_phrase_number")
215 Если ((pend - pstart) == 0.0)
216   Возвращает float_val(-1.0)
217 Иначе
219   Записывает в x значение phrasenumber + ((CG_FRAME_SHIFT*item_feat_float(p,"frame_number"))-pstart) / (pend - pstart)
222   Возвращает float_val(x)
```

<a id="sym-331777"></a>

## cg_position_in_phrase

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_ffeatures.c, строка 226 · function

```
const cst_val * cg_position_in_phrase(const cst_item * p)
```

AST · строки 226–243

```
228 Объявляет — float pstart, pend;
229 Объявляет — float x;
230 Операция — #define CG_FRAME_SHIFT 0.005
232 Записывает в pstart значение ffeature_float(p,"R:mcep_link.parent.R:segstate.parent.R:SylStructure.parent.parent.R:Phrase.parent.daughter1.R:SylStructure.daughter1.daughter1.R:Segment.p.end")
233 Записывает в pend значение ffeature_float(p,"R:mcep_link.parent.R:segstate.parent.R:SylStructure.parent.parent.R:Phrase.parent.daughtern.R:SylStructure.daughtern.daughtern.R:Segment.end")
234 Если ((pend - pstart) == 0.0)
235   Возвращает float_val(-1.0)
236 Иначе
238   Записывает в x значение 0 + ((CG_FRAME_SHIFT*item_feat_float(p,"frame_number"))-pstart) / (pend - pstart)
241   Возвращает float_val(x)
```

<a id="sym-331778"></a>

## cg_position_in_sentence

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_ffeatures.c, строка 245 · function

```
const cst_val * cg_position_in_sentence(const cst_item * p)
```

AST · строки 245–261

```
247 Объявляет — float sstart, send;
248 Объявляет — float x;
249 Операция — #define CG_FRAME_SHIFT 0.005
251 Записывает в sstart значение ffeature_float(p,"R:mcep_link.parent.R:segstate.parent.R:SylStructure.parent.parent.R:Word.first.R:SylStructure.daughter1.daughter1.R:Segment.p.end")
252 Записывает в send значение ffeature_float(p,"R:mcep_link.parent.R:segstate.parent.R:SylStructure.parent.parent.R:Word.last.R:SylStructure.daughtern.daughtern.R:Segment.end")
253 Если ((send - sstart) == 0.0)
254   Возвращает float_val(-1.0)
255 Иначе
257   Записывает в x значение ((CG_FRAME_SHIFT*item_feat_float(p,"frame_number"))-sstart) / (send - sstart)
259   Возвращает float_val(x)
```

<a id="sym-331779"></a>

## pos_in_word

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_ffeatures.c, строка 264 · function

```
const cst_val * pos_in_word(const cst_item * p)
```

AST · строки 264–272

```
266 Объявляет — const cst_item *s;
267 Объявляет — int i=0;
268 Записывает в p значение item_as(p,"Syllable")
269 Записывает в s значение item_as(path_to_item(p,"R:SylStructure.parent.daughter1"),"Syllable")
270 Цикл — for (;s && !item_equal(p,s);s=item_next(s),i++)
271 Возвращает val_string_n(i)
```

<a id="sym-331780"></a>

## syllable_duration

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_ffeatures.c, строка 274 · function

```
const cst_val * syllable_duration(const cst_item * p)
```

AST · строки 274–277

```
276 Возвращает float_val(ffeature_float(p,"R:SylStructure.daughtern.R:Segment.end") - ffeature_float(p,"R:SylStructure.daughter1.R:Segment.p.end"))
```

<a id="sym-331781"></a>

## syl_vowel

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_ffeatures.c, строка 279 · function

```
const cst_val * syl_vowel(const cst_item * p)
```

AST · строки 279–296

```
281 Объявляет — const cst_item *s,*ls;
282 Записывает в s значение item_as(path_to_item(p,"R:SylStructure.daughter1"),"Segment")
283 Записывает в ls значение item_as(path_to_item(p,"R:SylStructure.daughtern"),"Segment")
284 Цикл — for(;s && !item_equal(s,ls);s=item_next(s))
286   Если (cst_streq("+",val_string(ph_vc(s))))
288     Возвращает string_val(item_name(s))
291 Если (cst_streq("+",val_string(ph_vc(s))))
293   Возвращает string_val(item_name(s))
295 Возвращает (cst_val *) NULL
```

<a id="sym-331782"></a>

## syl_numphones

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_ffeatures.c, строка 298 · function

```
const cst_val * syl_numphones(const cst_item * p)
```

AST · строки 298–306

```
300 Объявляет — int i;
301 Объявляет — const cst_item *s,*ls;
302 Записывает в s значение item_as(path_to_item(p,"R:SylStructure.daughter1"),"Segment")
303 Записывает в ls значение item_as(path_to_item(p,"R:SylStructure.daughtern"),"Segment")
304 Цикл — for(i=1;s && !item_equal(s,ls);s=item_next(s))
304   Операция — i++
305 Возвращает val_string_n(i)
```

<a id="sym-331783"></a>

## pos_in_phrase

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_ffeatures.c, строка 309 · function

```
const cst_val * pos_in_phrase(const cst_item * p)
```

AST · строки 309–317

```
311 Объявляет — const cst_item *s;
312 Объявляет — int i=0;
313 Записывает в p значение item_as(p,"Word")
314 Записывает в s значение item_as(path_to_item(p,"R:SylStructure.R:Phrase.parent.daughter1"),"Word")
315 Цикл — for (;s && !item_equal(p,s);s=item_next(s),i++)
316 Возвращает val_string_n(i)
```

<a id="sym-331784"></a>

## cg_syl_ratio

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_ffeatures.c, строка 319 · function

```
const cst_val * cg_syl_ratio(const cst_item * p)
```

AST · строки 319–322

```
321 Возвращает float_val (( 1 + ffeature_float(p,"syl_in"))/(1 + ffeature_float(p,"syl_in") + ffeature_float(p,"syl_out")))
```

<a id="sym-331785"></a>

## cg_phrase_ratio

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_ffeatures.c, строка 325 · function

```
const cst_val * cg_phrase_ratio(const cst_item * p)
```

AST · строки 325–330

```
327 Объявляет — const cst_item *lp=p;
328 Цикл с условием — while(item_next(lp))
328   Записывает в lp значение item_next(lp)
329 Возвращает float_val ((1 + ffeature_float(p,"lisp_cg_find_phrase_number"))/(1 + ffeature_float(lp,"lisp_cg_find_phrase_number")))
```

<a id="sym-331786"></a>

## cg_syls_in_phrase

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_ffeatures.c, строка 332 · function

```
const cst_val * cg_syls_in_phrase(const cst_item * p)
```

AST · строки 332–336

```
334 Объявляет — cst_item *s=item_as(item_daughter(p),"Word");
335 Возвращает float_val(1 + ffeature_float(s,"R:SylStructure.daughter1.R:Syllable.syl_out"))
```

<a id="sym-331787"></a>

## accented

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_ffeatures.c, строка 339 · function

```
const cst_val * accented(const cst_item * syl)
```

AST · строки 339–346

```
341 Если ((item_feat_present(syl,"accent")) || (item_feat_present(syl,"endtone")))
343   Возвращает VAL_STRING_1
344 Иначе
345   Возвращает VAL_STRING_0
```

<a id="sym-331788"></a>

## seg_coda_ctype

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_ffeatures.c, строка 348 · function

```
const cst_val * seg_coda_ctype(const cst_item * seg,const char * ctype)
```

AST · строки 348–366

```
350 Объявляет — const cst_item *s;
351 Объявляет — const cst_phoneset *ps = item_phoneset(seg);
353 Цикл — for (s=item_last_daughter(item_parent(item_as(seg,"SylStructure"))); s; s=item_prev(s))
357   Если (cst_streq("+",phone_feature_string(ps,item_feat_string(s,"name"), "vc")))
359     Возвращает VAL_STRING_0
360   Если (cst_streq(ctype,phone_feature_string(ps,item_feat_string(s,"name"), "ctype")))
362     Возвращает VAL_STRING_1
365 Возвращает VAL_STRING_0
```

<a id="sym-331789"></a>

## seg_onset_ctype

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_ffeatures.c, строка 368 · function

```
const cst_val * seg_onset_ctype(const cst_item * seg,const char * ctype)
```

AST · строки 368–386

```
370 Объявляет — const cst_item *s;
371 Объявляет — const cst_phoneset *ps = item_phoneset(seg);
373 Цикл — for (s=item_daughter(item_parent(item_as(seg,"SylStructure"))); s; s=item_next(s))
377   Если (cst_streq("+",phone_feature_string(ps,item_feat_string(s,"name"), "vc")))
379     Возвращает VAL_STRING_0
380   Если (cst_streq(ctype,phone_feature_string(ps,item_feat_string(s,"name"), "ctype")))
382     Возвращает VAL_STRING_1
385 Возвращает VAL_STRING_0
```

<a id="sym-331790"></a>

## seg_coda_fric

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_ffeatures.c, строка 388 · function

```
const cst_val * seg_coda_fric(const cst_item * seg)
```

Возвращает результат seg_coda_ctype с аргументами seg,"f". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 388–391

```
390 Возвращает seg_coda_ctype(seg,"f")
```

<a id="sym-331791"></a>

## seg_onset_fric

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_ffeatures.c, строка 393 · function

```
const cst_val * seg_onset_fric(const cst_item * seg)
```

Возвращает результат seg_onset_ctype с аргументами seg,"f". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 393–396

```
395 Возвращает seg_onset_ctype(seg,"f")
```

<a id="sym-331792"></a>

## seg_coda_stop

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_ffeatures.c, строка 398 · function

```
const cst_val * seg_coda_stop(const cst_item * seg)
```

Возвращает результат seg_coda_ctype с аргументами seg,"s". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 398–401

```
400 Возвращает seg_coda_ctype(seg,"s")
```

<a id="sym-331793"></a>

## seg_onset_stop

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_ffeatures.c, строка 403 · function

```
const cst_val * seg_onset_stop(const cst_item * seg)
```

Возвращает результат seg_onset_ctype с аргументами seg,"s". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 403–406

```
405 Возвращает seg_onset_ctype(seg,"s")
```

<a id="sym-331794"></a>

## seg_coda_nasal

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_ffeatures.c, строка 408 · function

```
const cst_val * seg_coda_nasal(const cst_item * seg)
```

Возвращает результат seg_coda_ctype с аргументами seg,"n". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 408–411

```
410 Возвращает seg_coda_ctype(seg,"n")
```

<a id="sym-331795"></a>

## seg_onset_nasal

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_ffeatures.c, строка 413 · function

```
const cst_val * seg_onset_nasal(const cst_item * seg)
```

Возвращает результат seg_onset_ctype с аргументами seg,"n". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 413–416

```
415 Возвращает seg_onset_ctype(seg,"n")
```

<a id="sym-331796"></a>

## seg_coda_glide

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_ffeatures.c, строка 418 · function

```
const cst_val * seg_coda_glide(const cst_item * seg)
```

AST · строки 418–423

```
420 Если (seg_coda_ctype(seg,"r") == VAL_STRING_0)
421   Возвращает seg_coda_ctype(seg,"l")
422 Возвращает VAL_STRING_1
```

<a id="sym-331797"></a>

## seg_onset_glide

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_ffeatures.c, строка 425 · function

```
const cst_val * seg_onset_glide(const cst_item * seg)
```

AST · строки 425–430

```
427 Если (seg_onset_ctype(seg,"r") == VAL_STRING_0)
428   Возвращает seg_onset_ctype(seg,"l")
429 Возвращает VAL_STRING_1
```

<a id="sym-331798"></a>

## seg_onsetcoda

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_ffeatures.c, строка 432 · function

```
const cst_val * seg_onsetcoda(const cst_item * seg)
```

AST · строки 432–447

```
434 Объявляет — const cst_item *s;
435 Объявляет — const cst_phoneset *ps = item_phoneset(seg);
437 Если (!seg)
437   Возвращает VAL_STRING_0
438 Цикл — for (s=item_next(item_as(seg,"SylStructure")); s; s=item_next(s))
442   Если (cst_streq("+",phone_feature_string(ps,item_feat_string(s,"name"), "vc")))
444     Возвращает (cst_val *)&val_string_onset
446 Возвращает (cst_val *)&val_string_coda
```

<a id="sym-331799"></a>

## pos_in_syl

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_ffeatures.c, строка 449 · function

```
const cst_val * pos_in_syl(const cst_item * seg)
```

AST · строки 449–459

```
451 Объявляет — const cst_item *s;
452 Объявляет — int c;
454 Цикл — for (c=-1,s=item_as(seg,"SylStructure"); s; s=item_prev(s),c++)
456   Операция — ;
458 Возвращает val_string_n(c)
```

<a id="sym-331800"></a>

## position_type

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_ffeatures.c, строка 461 · function

```
const cst_val * position_type(const cst_item * syl)
```

AST · строки 461–478

```
463 Объявляет — const cst_item *s = item_as(syl,"SylStructure");
465 Если (s == 0)
466   Возвращает (cst_val *)&val_string_single
467 Иначе
467   Если (item_next(s) == 0)
469     Если (item_prev(s) == 0)
470       Возвращает (cst_val *)&val_string_single
471     Иначе
472       Возвращает (cst_val *)&val_string_final
474   Иначе
474     Если (item_prev(s) == 0)
475       Возвращает (cst_val *)&val_string_initial
476     Иначе
477       Возвращает (cst_val *)&val_string_mid
```

<a id="sym-331801"></a>

## sub_phrases

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_ffeatures.c, строка 480 · function

```
const cst_val * sub_phrases(const cst_item * syl)
```

AST · строки 480–490

```
482 Объявляет — const cst_item *s;
483 Объявляет — int c;
485 Цикл — for (c=0,s=path_to_item(syl,"R:SylStructure.parent.R:Phrase.parent.p"); s && (c < CST_CONST_INT_MAX); s=item_prev(s),c++)
487   Операция — ;
489 Возвращает val_string_n(c)
```

<a id="sym-331802"></a>

## last_accent

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_ffeatures.c, строка 492 · function

```
const cst_val * last_accent(const cst_item * syl)
```

AST · строки 492–506

```
494 Объявляет — const cst_item *s;
495 Объявляет — int c;
497 Цикл — for (c=0,s=item_as(syl,"Syllable"); s && (c < CST_CONST_INT_MAX); s=item_prev(s),c++)
501   Если (val_int(accented(s)))
502     Возвращает val_string_n(c)
505 Возвращает val_string_n(c)
```

<a id="sym-331803"></a>

## next_accent

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_ffeatures.c, строка 508 · function

```
const cst_val * next_accent(const cst_item * syl)
```

AST · строки 508–527

```
510 Объявляет — const cst_item *s;
511 Объявляет — int c;
513 Записывает в s значение item_as(syl,"Syllable")
514 Если (s)
515   Записывает в s значение item_next(s)
516 Иначе
517   Возвращает val_string_n(0)
518 Цикл — for (c=0; s && (c < CST_CONST_INT_MAX); s=item_next(s),c++)
522   Если (val_int(accented(s)))
523     Возвращает val_string_n(c)
526 Возвращает val_string_n(c)
```

<a id="sym-331804"></a>

## syl_final

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_ffeatures.c, строка 529 · function

```
const cst_val * syl_final(const cst_item * seg)
```

AST · строки 529–537

```
531 Объявляет — const cst_item *s = item_as(seg,"SylStructure");
533 Если (!s || (item_next(s) == NULL))
534   Возвращает VAL_STRING_1
535 Иначе
536   Возвращает VAL_STRING_0
```

<a id="sym-331805"></a>

## syl_initial

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_ffeatures.c, строка 539 · function

```
const cst_val * syl_initial(const cst_item * seg)
```

AST · строки 539–547

```
541 Объявляет — const cst_item *s = item_as(seg,"SylStructure");
543 Если (!s || (item_prev(s) == NULL))
544   Возвращает VAL_STRING_1
545 Иначе
546   Возвращает VAL_STRING_0
```

<a id="sym-331806"></a>

## word_punc

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_ffeatures.c, строка 549 · function

```
const cst_val * word_punc(const cst_item * word)
```

AST · строки 549–567

```
551 Объявляет — cst_item *ww;
552 Объявляет — const cst_val *v;
554 Записывает в ww значение item_as(word,"Token")
556 Если ((ww != NULL) && (item_next(ww) != 0))
557   Записывает в v значение &val_string_empty
558 Иначе
559   Записывает в v значение ffeature(item_parent(ww),"punc")
565 Возвращает v
```

<a id="sym-331807"></a>

## word_break

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_ffeatures.c, строка 569 · function

```
const cst_val * word_break(const cst_item * word)
```

AST · строки 569–589

```
571 Объявляет — cst_item *ww,*pp;
572 Объявляет — const char *pname;
574 Записывает в ww значение item_as(word,"Phrase")
576 Если ((ww == NULL) || (item_next(ww) != 0))
577   Возвращает VAL_STRING_1
578 Иначе
580   Записывает в pp значение item_parent(ww)
581   Записывает в pname значение val_string(item_feat(pp,"name"))
582   Если (cst_streq("BB",pname))
583     Возвращает VAL_STRING_4
584   Иначе
584     Если (cst_streq("B",pname))
585       Возвращает VAL_STRING_3
586     Иначе
587       Возвращает VAL_STRING_1
```

<a id="sym-331808"></a>

## word_numsyls

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_ffeatures.c, строка 591 · function

```
const cst_val * word_numsyls(const cst_item * word)
```

AST · строки 591–601

```
593 Объявляет — cst_item *d;
594 Объявляет — int c;
596 Цикл — for (c=0,d=item_daughter(item_as(word,"SylStructure")); d; d=item_next(d),c++)
598   Операция — ;
600 Возвращает val_int_n(c)
```

<a id="sym-331809"></a>

## ssyl_in

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_ffeatures.c, строка 603 · function

```
const cst_val * ssyl_in(const cst_item * syl)
```

AST · строки 603–629

```
606 Объявляет — const cst_item *ss,*p,*fs;
607 Объявляет — int c;
609 Записывает в ss значение item_as(syl,"Syllable")
611 Записывает в fs значение path_to_item(syl,"R:SylStructure.parent.R:Phrase.parent.daughter.R:SylStructure.daughter")
613 Ветка препроцессора — #if 1 /* fix by uratec */
614   Если (item_equal(ss,fs))
615     Возвращает val_string_n(0)
616   Ветка препроцессора — #else
620 Цикл — for (c=0, p=item_prev(ss); p && (!item_equal(p,fs)) && (c < CST_CONST_INT_MAX); p=item_prev(p))
624   Если (cst_streq("1",ffeature_string(p,"stress")))
625     Операция — c++
628 Возвращает val_string_n(c)
```

<a id="sym-331810"></a>

## ssyl_out

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_ffeatures.c, строка 631 · function

```
const cst_val * ssyl_out(const cst_item * syl)
```

AST · строки 631–656

```
634 Объявляет — const cst_item *ss,*p,*fs;
635 Объявляет — int c;
637 Записывает в ss значение item_as(syl,"Syllable")
639 Записывает в fs значение path_to_item(syl,"R:SylStructure.parent.R:Phrase.parent.daughtern.R:SylStructure.daughtern")
641 Ветка препроцессора — #if 1 /* fix by uratec */
642   Если (item_equal(ss,fs))
643     Возвращает val_string_n(0)
645 Цикл — for (c=0, p=item_next(ss); p && (c < CST_CONST_INT_MAX); p=item_next(p))
649   Если (cst_streq("1",ffeature_string(p,"stress")))
650     Операция — c++
651   Если (item_equal(p,fs))
652     Выходит из ближайшего цикла или switch — break;
655 Возвращает val_string_n(c)
```

<a id="sym-331811"></a>

## syl_in

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_ffeatures.c, строка 658 · function

```
const cst_val * syl_in(const cst_item * syl)
```

AST · строки 658–674

```
661 Объявляет — const cst_item *ss,*p,*fs;
662 Объявляет — int c;
664 Записывает в ss значение item_as(syl,"Syllable")
666 Записывает в fs значение path_to_item(syl,"R:SylStructure.parent.R:Phrase.parent.daughter.R:SylStructure.daughter")
668 Цикл — for (c=0, p=ss; p && (c < CST_CONST_INT_MAX); p=item_prev(p),c++)
671   Если (item_equal(p,fs))
672     Выходит из ближайшего цикла или switch — break;
673 Возвращает val_string_n(c)
```

<a id="sym-331812"></a>

## syl_out

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_ffeatures.c, строка 676 · function

```
const cst_val * syl_out(const cst_item * syl)
```

AST · строки 676–693

```
679 Объявляет — cst_item *ss,*p;
680 Объявляет — const cst_item *fs;
681 Объявляет — int c;
683 Записывает в ss значение item_as(syl,"Syllable")
685 Записывает в fs значение path_to_item(syl,"R:SylStructure.parent.R:Phrase.parent.daughtern.R:SylStructure.daughtern")
687 Цикл — for (c=0, p=ss; p && (c < CST_CONST_INT_MAX); p=item_next(p),c++)
690   Если (item_equal(p,fs))
691     Выходит из ближайшего цикла или switch — break;
692 Возвращает val_string_n(c)
```

<a id="sym-331813"></a>

## syl_break

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_ffeatures.c, строка 695 · function

```
const cst_val * syl_break(const cst_item * syl)
```

AST · строки 695–710

```
698 Объявляет — cst_item *ss;
700 Записывает в ss значение item_as(syl,"SylStructure")
702 Если (ss == NULL)
703   Возвращает VAL_STRING_1
704 Иначе
704   Если (item_next(ss) != NULL)
705     Возвращает VAL_STRING_0
706   Иначе
706     Если (item_parent(ss) == NULL)
707       Возвращает VAL_STRING_1
708     Иначе
709       Возвращает word_break(item_parent(ss))
```

<a id="sym-331814"></a>

## cg_break

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_ffeatures.c, строка 712 · function

```
const cst_val * cg_break(const cst_item * syl)
```

AST · строки 712–730

```
716 Объявляет — cst_item *ss;
718 Записывает в ss значение item_as(syl,"SylStructure")
720 Если (ss == NULL)
721   Возвращает VAL_STRING_0
722 Иначе
722   Если (item_next(ss) != NULL)
723     Возвращает VAL_STRING_0
724   Иначе
724     Если (path_to_item(ss,"R:SylStructure.parent.R:Word.n") == NULL)
725       Возвращает VAL_STRING_4
726     Иначе
726       Если (path_to_item(ss,"R:SylStructure.parent.R:Phrase.n") == NULL)
727         Возвращает VAL_STRING_3
728       Иначе
729         Возвращает VAL_STRING_1
```

<a id="sym-331815"></a>

## syl_codasize

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_ffeatures.c, строка 732 · function

```
const cst_val * syl_codasize(const cst_item * syl)
```

AST · строки 732–746

```
734 Объявляет — cst_item *d;
735 Объявляет — int c;
737 Цикл — for (c=1,d=item_last_daughter(item_as(syl,"SylStructure")); d; d=item_prev(d),c++)
741   Если (cst_streq("+",val_string(ph_vc(d))))
742     Выходит из ближайшего цикла или switch — break;
745 Возвращает val_string_n(c)
```

<a id="sym-331816"></a>

## syl_onsetsize

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_ffeatures.c, строка 748 · function

```
const cst_val * syl_onsetsize(const cst_item * syl)
```

AST · строки 748–762

```
750 Объявляет — cst_item *d;
751 Объявляет — int c;
753 Цикл — for (c=0,d=item_daughter(item_as(syl,"SylStructure")); d; d=item_next(d),c++)
757   Если (cst_streq("+",val_string(ph_vc(d))))
758     Выходит из ближайшего цикла или switch — break;
761 Возвращает val_string_n(c)
```

<a id="sym-331817"></a>

## asyl_in

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_ffeatures.c, строка 764 · function

```
const cst_val * asyl_in(const cst_item * syl)
```

AST с фрагментами · строки 764–791

```
767 Объявляет — const cst_item *ss,*p,*fs;
768 Объявляет — int c;
770 Записывает в ss значение item_as(syl,"Syllable")
772 Записывает в fs значение path_to_item(syl,"R:SylStructure.parent.R:Phrase.parent.daughter.R:SylStructure.daughter")
774 Ветка препроцессора — #if 1 /* fix by uratec */
775   Если (item_equal(ss,fs))
776     Возвращает val_string_n(0)
777   Фрагмент с неоднозначным синтаксисом — for (c=0, p=item_prev(ss);
778   Ветка препроцессора — #else
779     Цикл — for (c=0, p=ss; #endif p && (c < CST_CONST_INT_MAX); p=item_prev(p))
784       Если (val_int(accented(p)) == 1)
785         Операция — c++
786       Если (item_equal(p,fs))
787         Выходит из ближайшего цикла или switch — break;
790     Возвращает val_string_n(c)
```

<a id="sym-331818"></a>

## asyl_out

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_ffeatures.c, строка 793 · function

```
const cst_val * asyl_out(const cst_item * syl)
```

AST с фрагментами · строки 793–820

```
796 Объявляет — cst_item *ss,*p;
797 Объявляет — const cst_item *fs;
798 Объявляет — int c;
800 Записывает в ss значение item_as(syl,"Syllable")
802 Записывает в fs значение path_to_item(syl,"R:SylStructure.parent.R:Phrase.parent.daughtern.R:SylStructure.daughtern")
804 Ветка препроцессора — #if 1 /* fix by uratec */
805   Если (item_equal(ss,fs))
806     Возвращает val_string_n(0)
807   Фрагмент с неоднозначным синтаксисом — for (c=0, p=item_next(ss);
808   Ветка препроцессора — #else
809     Цикл — for (c=0, p=ss; #endif p && (c < CST_CONST_INT_MAX); p=item_next(p))
814       Если (val_int(accented(p)) == 1)
815         Операция — c++
816       Если (item_equal(p,fs))
817         Выходит из ближайшего цикла или switch — break;
819     Возвращает val_string_n(c)
```

<a id="sym-331819"></a>

## segment_duration

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_ffeatures.c, строка 822 · function

```
const cst_val * segment_duration(const cst_item * seg)
```

AST · строки 822–838

```
824 Объявляет — const cst_item *s = item_as(seg,"Segment");
826 Если (!s)
827   Возвращает VAL_STRING_0
828 Иначе
828   Если (item_prev(s) == NULL)
829     Возвращает item_feat(s,"end")
830   Иначе
835     Возвращает float_val(item_feat_float(s,"end") - item_feat_float(item_prev(s),"end"))
```

<a id="sym-331820"></a>

## basic_ff_register

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_ffeatures.c, строка 841 · function

```
void basic_ff_register(cst_features * ffunctions)
```

AST · строки 841–907

```
843 Вызывает ff_register(ffunctions, "ph_vc",ph_vc)
844 Вызывает ff_register(ffunctions, "ph_vlng",ph_vlng)
845 Вызывает ff_register(ffunctions, "ph_vheight",ph_vheight)
846 Вызывает ff_register(ffunctions, "ph_vfront",ph_vfront)
847 Вызывает ff_register(ffunctions, "ph_vrnd",ph_vrnd)
848 Вызывает ff_register(ffunctions, "ph_ctype",ph_ctype)
849 Вызывает ff_register(ffunctions, "ph_cplace",ph_cplace)
850 Вызывает ff_register(ffunctions, "ph_cvox",ph_cvox)
852 Вызывает ff_register(ffunctions, "lisp_cg_duration", cg_duration)
853 Вызывает ff_register(ffunctions, "lisp_cg_state_pos", cg_state_pos)
854 Вызывает ff_register(ffunctions, "lisp_cg_state_place", cg_state_place)
855 Вызывает ff_register(ffunctions, "lisp_cg_state_index", cg_state_index)
856 Вызывает ff_register(ffunctions, "lisp_cg_state_rindex", cg_state_rindex)
857 Вызывает ff_register(ffunctions, "lisp_cg_phone_place", cg_phone_place)
858 Вызывает ff_register(ffunctions, "lisp_cg_phone_index", cg_phone_index)
859 Вызывает ff_register(ffunctions, "lisp_cg_phone_rindex", cg_phone_rindex)
861 Вызывает ff_register(ffunctions, "lisp_cg_position_in_phrasep", cg_position_in_phrasep)
862 Вызывает ff_register(ffunctions, "lisp_cg_position_in_phrase", cg_position_in_phrase)
863 Вызывает ff_register(ffunctions, "lisp_cg_position_in_sentence", cg_position_in_sentence)
864 Вызывает ff_register(ffunctions, "lisp_cg_find_phrase_number", cg_find_phrase_number)
865 Вызывает ff_register(ffunctions, "lisp_is_pau", cg_is_pau)
867 Вызывает ff_register(ffunctions, "word_numsyls",word_numsyls)
868 Вызывает ff_register(ffunctions, "word_break",word_break)
869 Вызывает ff_register(ffunctions, "word_punc",word_punc)
870 Вызывает ff_register(ffunctions, "ssyl_in",ssyl_in)
871 Вызывает ff_register(ffunctions, "ssyl_out",ssyl_out)
872 Вызывает ff_register(ffunctions, "syl_in",syl_in)
873 Вызывает ff_register(ffunctions, "syl_out",syl_out)
874 Вызывает ff_register(ffunctions, "syl_break",syl_break)
875 Вызывает ff_register(ffunctions, "lisp_cg_break",cg_break)
876 Вызывает ff_register(ffunctions, "old_syl_break",syl_break)
877 Вызывает ff_register(ffunctions, "syl_onsetsize",syl_onsetsize)
878 Вызывает ff_register(ffunctions, "syl_codasize",syl_codasize)
879 Вызывает ff_register(ffunctions, "accented",accented)
880 Вызывает ff_register(ffunctions, "asyl_in",asyl_in)
881 Вызывает ff_register(ffunctions, "asyl_out",asyl_out)
882 Вызывает ff_register(ffunctions, "lisp_coda_fric",seg_coda_fric)
883 Вызывает ff_register(ffunctions, "lisp_onset_fric",seg_onset_fric)
884 Вызывает ff_register(ffunctions, "lisp_coda_stop",seg_coda_stop)
885 Вызывает ff_register(ffunctions, "lisp_onset_stop",seg_onset_stop)
886 Вызывает ff_register(ffunctions, "lisp_coda_nasal",seg_coda_nasal)
887 Вызывает ff_register(ffunctions, "lisp_onset_nasal",seg_onset_nasal)
888 Вызывает ff_register(ffunctions, "lisp_coda_glide",seg_coda_glide)
889 Вызывает ff_register(ffunctions, "lisp_onset_glide",seg_onset_glide)
890 Вызывает ff_register(ffunctions, "seg_onsetcoda",seg_onsetcoda)
891 Вызывает ff_register(ffunctions, "pos_in_syl",pos_in_syl)
892 Вызывает ff_register(ffunctions, "position_type",position_type)
893 Вызывает ff_register(ffunctions, "sub_phrases",sub_phrases)
894 Вызывает ff_register(ffunctions, "last_accent",last_accent)
895 Вызывает ff_register(ffunctions, "next_accent",next_accent)
896 Вызывает ff_register(ffunctions, "syl_final",syl_final)
897 Вызывает ff_register(ffunctions, "syl_initial",syl_initial)
898 Вызывает ff_register(ffunctions, "segment_duration",segment_duration)
899 Вызывает ff_register(ffunctions, "lisp_cg_syl_ratio",cg_syl_ratio)
900 Вызывает ff_register(ffunctions, "lisp_cg_phrase_ratio",cg_phrase_ratio)
901 Вызывает ff_register(ffunctions, "lisp_cg_syls_in_phrase",cg_syls_in_phrase)
902 Вызывает ff_register(ffunctions, "pos_in_phrase",pos_in_phrase)
903 Вызывает ff_register(ffunctions, "pos_in_word",pos_in_word)
904 Вызывает ff_register(ffunctions, "syllable_duration",syllable_duration)
905 Вызывает ff_register(ffunctions, "syl_vowel",syl_vowel)
906 Вызывает ff_register(ffunctions, "syl_numphones",syl_numphones)
```

<a id="sym-331821"></a>

## CST_VAL_REGISTER_TYPE_NODEL

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_phoneset.c, строка 45 · function

```
CST_VAL_REGISTER_TYPE_NODEL(phoneset,cst_phoneset)
```

Границы Ctags с фрагментами · строки 45–54

```
50 Объявляет — cst_phoneset *v = cst_alloc(struct cst_phoneset_struct,1);
52 Записывает в v->freeable значение 1
53 Возвращает v
```

<a id="sym-331822"></a>

## delete_phoneset

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_phoneset.c, строка 56 · function

```
void delete_phoneset(const cst_phoneset * v)
```

AST · строки 56–77

```
58 Объявляет — int i;
60 Если (v && v->freeable)
62   Цикл — for (i=0; v->featnames[i]; i++)
63     Вызывает cst_free((void *)v->featnames[i])
64   Вызывает cst_free((void *)v->featnames)
65   Цикл — for (i=0; v->featvals[i]; i++)
66     Вызывает delete_val((cst_val *)(void *)v->featvals[i])
67   Вызывает cst_free((void *)v->featvals)
68   Цикл — for (i=0; v->phonenames[i]; i++)
69     Вызывает cst_free((void *)v->phonenames[i])
70   Вызывает cst_free((void *)v->phonenames)
71   Вызывает cst_free((void *)v->silence)
72   Цикл — for (i=0; v->fvtable[i]; i++)
73     Вызывает cst_free((void *)v->fvtable[i])
74   Вызывает cst_free((void *)v->fvtable)
75   Вызывает cst_free((void *)v)
```

<a id="sym-331823"></a>

## phone_id

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_phoneset.c, строка 79 · function

```
int phone_id(const cst_phoneset * ps,const char * phonename)
```

AST · строки 79–90

```
81 Объявляет — int i;
83 Цикл — for (i=0; i< ps->num_phones; i++)
84   Если (cst_streq(ps->phonenames[i],phonename))
85     Возвращает i
89 Возвращает 0
```

<a id="sym-331824"></a>

## phone_feat_id

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_phoneset.c, строка 92 · function

```
int phone_feat_id(const cst_phoneset * ps,const char * featname)
```

AST · строки 92–102

```
94 Объявляет — int i;
96 Цикл — for (i=0; ps->featnames[i]; i++)
97   Если (cst_streq(ps->featnames[i],featname))
98     Возвращает i
101 Возвращает 0
```

<a id="sym-331825"></a>

## phone_feature

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_phoneset.c, строка 104 · function

```
const cst_val * phone_feature(const cst_phoneset * ps,const char * phonename,const char * featname)
```

AST · строки 104–110

```
108 Возвращает ps->featvals[ps->fvtable[phone_id(ps,phonename)] [phone_feat_id(ps,featname)]]
```

<a id="sym-331826"></a>

## phone_feature_string

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_phoneset.c, строка 112 · function

```
const char * phone_feature_string(const cst_phoneset * ps,const char * phonename,const char * featname)
```

AST · строки 112–117

```
116 Возвращает val_string(phone_feature(ps,phonename,featname))
```

<a id="sym-331827"></a>

## item_phoneset

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_phoneset.c, строка 120 · function

```
const cst_phoneset * item_phoneset(const cst_item * p)
```

AST · строки 120–123

```
122 Возвращает val_phoneset(feat_val(item_utt(p)->features,"phoneset"))
```

<a id="sym-331828"></a>

## ts_get_quoted_remainder

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_ssml.c, строка 70 · function

```
const char * ts_get_quoted_remainder(cst_tokenstream * ts)
```

AST · строки 70–77

```
72 Объявляет — const char *q;
74 Записывает в q значение ts_get_quoted_token(ts,'"','\\')
76 Возвращает q
```

<a id="sym-331829"></a>

## ssml_get_attributes

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_ssml.c, строка 79 · function

```
cst_features * ssml_get_attributes(cst_tokenstream * ts)
```

AST · строки 79–141

```
81 Объявляет — cst_features *a = new_features();
82 Объявляет — const char* name, *val;
83 Объявляет — const char *fnn,*vnn;
84 Объявляет — int i=0;
86 Вызывает set_charclasses(ts, ts->p_whitespacesymbols, ssml_singlecharsymbols_inattr, ts->p_prepunctuationsymbols, ts->p_postpunctuationsymbols)
92 Записывает в name значение ts_get(ts)
93 Цикл с условием — while (!cst_streq(">",name))
96   Записывает в fnn значение "_name0"
97   Записывает в vnn значение "_val0"
100   Если (cst_streq("volume", name))
102     Записывает в fnn значение "_name1"
102     Записывает в vnn значение "_val1"
104   Иначе
104     Если (cst_streq("pitch", name))
106       Записывает в fnn значение "_name2"
106       Записывает в vnn значение "_val2"
108     Иначе
108       Если (cst_streq("range", name))
110         Записывает в fnn значение "_name3"
110         Записывает в vnn значение "_val3"
112   Если (cst_streq(name,"/"))
113     Вызывает feat_set_string(a,"_type","startend")
114   Иначе
116     Вызывает feat_set_string(a,"_type","start")
117     Вызывает feat_set_string(a,fnn,name)
118     Если (cst_streq("=",ts_get(ts)))
120       Записывает в val значение ts_get_quoted_remainder(ts)
121       Вызывает feat_set_string(a,vnn,val)
124   Если (ts_eof(ts))
126     Вызывает fprintf(stderr,"ssml: unexpected EOF\n")
127     Вызывает delete_features(a)
128     Возвращает 0
130   Записывает в name значение ts_get(ts)
131   Операция — i++
134 Вызывает set_charclasses(ts, ts->p_whitespacesymbols, ssml_singlecharsymbols_general, ts->p_prepunctuationsymbols, ts->p_postpunctuationsymbols)
140 Возвращает a
```

<a id="sym-331830"></a>

## ssml_apply_tag

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_ssml.c, строка 143 · function

```
cst_utterance * ssml_apply_tag(const char * tag,cst_features * attributes,cst_utterance * u,cst_features * word_feats,cst_features * feats)
```

AST · строки 143–301

```
149 Объявляет — const char *wavefilename;
150 Объявляет — const char *vname;
151 Объявляет — cst_voice *nvoice;
152 Объявляет — cst_wave *wave;
153 Объявляет — cst_item *t;
154 Объявляет — cst_relation *r;
155 Объявляет — float break_size;
157 Ветка препроцессора — #if SSML_DEBUG
158   Вызывает printf("SSML TAG %s\n",tag)
159   Вызывает cst_feat_print(stdout,attributes)
160   Вызывает printf("...\n")
163 Если (cst_streq("AUDIO",tag))
165   Если ((cst_streq("start",feat_string(attributes,"_type"))) || (cst_streq("startend",feat_string(attributes,"_type"))))
168     Записывает в wavefilename значение feat_string(attributes,"_val0")
169     Записывает в wave значение new_wave()
170     Если (cst_wave_load_riff(wave,wavefilename) == CST_OK_FORMAT)
172       Если (cst_streq("start",feat_string(attributes,"_type")))
174         Вызывает feat_set_string(word_feats,"ssml_comment","1")
176       Вызывает feat_set(word_feats,"ssml_play_audio",wave_val(wave))
178     Иначе
179       Вызывает delete_wave(wave)
180     Возвращает NULL
182   Иначе
182     Если (cst_streq("end",feat_string(attributes,"_type")))
184       Вызывает feat_remove(word_feats,"ssml_comment")
185       Возвращает NULL
188 Иначе
188   Если (cst_streq("BREAK",tag))
190     Если (u && ((r = utt_relation(u,"Token")) != NULL) && ((t = relation_tail(r)) != NULL))
194       Вызывает item_set_string(t,"break","1")
196       Если (cst_streq("size",get_param_string(attributes,"_name0","")))
198         Записывает в break_size значение feat_float(attributes,"_val0")
199         Вызывает item_set_float(t,"break_size",break_size)
203   Иначе
203     Если (cst_streq("PROSODY",tag))
205       Если (cst_streq("start",feat_string(attributes,"_type")))
208         Если (cst_streq("rate",get_param_string(attributes,"_name0","")))
209           Вызывает feat_set_float(word_feats,"local_duration_stretch", 1.0/feat_float(attributes,"_val0"))
212         Если (cst_streq("volume",get_param_string(attributes,"_name1","")))
213           Вызывает feat_set_float(word_feats,"local_gain", feat_float(attributes,"_val1")/100.0)
216         Если (cst_streq("pitch", get_param_string(attributes, "_name2", "")))
218           Вызывает feat_set_float(word_feats, "local_f0_mean", feat_float(attributes, "_val2"))
221         Если (cst_streq("range", get_param_string(attributes, "_name3", "")))
223           Вызывает feat_set_float(word_feats, "local_f0_range", // shift by + 1.0 to allow 0.0 to be passed. feat_float(attributes, "_val3") + 1.0)
228       Иначе
228         Если (cst_streq("end",feat_string(attributes,"_type")))
230           Вызывает feat_remove(word_feats,"local_duration_stretch")
231           Вызывает feat_remove(word_feats,"local_gain")
232           Вызывает feat_remove(word_feats, "local_f0_mean")
233           Вызывает feat_remove(word_feats, "local_f0_range")
237     Иначе
237       Если (cst_streq("PHONEME",tag))
239         Если (cst_streq("start",feat_string(attributes,"_type")))
241           Если (cst_streq("ph",get_param_string(attributes,"_name0","")))
243             Объявляет — const char *ph;
244             Записывает в ph значение feat_string(attributes,"_val0")
245             Вызывает feat_set_string(word_feats,"phones",ph)
248         Иначе
248           Если (cst_streq("end",feat_string(attributes,"_type")))
250             Вызывает feat_remove(word_feats,"phones")
254       Иначе
254         Если (cst_streq("SUB",tag))
256           Если (cst_streq("start",feat_string(attributes,"_type")))
258             Если (cst_streq("alias",get_param_string(attributes,"_name0","")))
260               Объявляет — const char *alias;
261               Записывает в alias значение feat_string(attributes,"_val0")
262               Вызывает feat_set_string(word_feats,"ssml_alias",alias)
265           Иначе
265             Если (cst_streq("end",feat_string(attributes,"_type")))
267               Вызывает feat_remove(word_feats,"ssml_alias")
271         Иначе
271           Если (cst_streq("VOICE",tag))
273             Если (cst_streq("start",feat_string(attributes,"_type")))
275               Записывает в vname значение get_param_string(attributes,"_val0","")
276               Записывает в nvoice значение flite_voice_select(vname)
277               Вызывает feat_set(feats,"current_voice",userdata_val(nvoice))
278               Возвращает NULL
280             Иначе
280               Если (cst_streq("end",feat_string(attributes,"_type")))
283                 Записывает в nvoice значение (cst_voice *)val_userdata(feat_val(feats,"default_voice"))
285                 Вызывает feat_set(feats,"current_voice",userdata_val(nvoice))
286                 Возвращает NULL
300 Возвращает u
```

<a id="sym-331831"></a>

## flite_ssml_to_speech_ts

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_ssml.c, строка 303 · function

```
float flite_ssml_to_speech_ts(cst_tokenstream * ts,cst_voice * voice,const char * outtype)
```

AST · строки 303–471

```
312 Объявляет — cst_features *ssml_feats, *ssml_word_feats;
313 Объявляет — cst_features *attributes;
314 Объявляет — const char *token = "";
315 Объявляет — char *tag=NULL;
316 Объявляет — cst_utterance *utt;
317 Объявляет — cst_relation *tokrel;
318 Объявляет — int num_tokens;
319 Объявляет — cst_breakfunc breakfunc = default_utt_break;
320 Объявляет — cst_uttfunc utt_user_callback = 0;
321 Объявляет — float durs = 0.0;
322 Объявляет — cst_item *t;
323 Объявляет — cst_voice *current_voice;
324 Объявляет — int ssml_eou = 0;
325 Объявляет — const cst_wave *wave;
326 Объявляет — cst_wave *w;
328 Записывает в ssml_feats значение new_features()
329 Вызывает feat_set(ssml_feats,"current_voice",userdata_val(voice))
330 Вызывает feat_set(ssml_feats,"default_voice",userdata_val(voice))
331 Записывает в ssml_word_feats значение new_features()
332 Вызывает set_charclasses(ts, " \t\n\r", ssml_singlecharsymbols_general, get_param_string(voice->features,"text_prepunctuation",""), get_param_string(voice->features,"text_postpunctuation","") )
339 Если (feat_present(voice->features,"utt_break"))
340   Записывает в breakfunc значение val_breakfunc(feat_val(voice->features,"utt_break"))
342 Если (feat_present(voice->features,"utt_user_callback"))
343   Записывает в utt_user_callback значение val_uttfunc(feat_val(voice->features,"utt_user_callback"))
347 Если (!cst_streq(outtype,"play") && !cst_streq(outtype,"none") && !cst_streq(outtype,"stream"))
351   Записывает в w значение new_wave()
352   Вызывает cst_wave_resize(w,0,1)
353   Вызывает cst_wave_set_sample_rate(w,16000)
354   Вызывает cst_wave_save_riff(w,outtype)
355   Вызывает delete_wave(w)
358 Записывает в num_tokens значение 0
359 Записывает в utt значение new_utterance()
361 Записывает в tokrel значение utt_relation_create(utt, "Token")
362 Цикл с условием — while (!ts_eof(ts) || num_tokens > 0)
364   Записывает в current_voice значение (cst_voice *)val_userdata(feat_val(ssml_feats,"current_voice"))
367   Если (ssml_eou == 0)
368     Записывает в token значение ts_get(ts)
369   Иначе
371     Если (!cst_streq("<",token))
372       Записывает в token значение ts_get(ts)
373     Записывает в ssml_eou значение 0
375   Цикл с условием — while ((cst_streq("<",token)) && (ssml_eou == 0))
377     Записывает в tag значение cst_upcase(ts_get(ts))
379     Если (cst_streq("/",tag))
381       Вызывает cst_free(tag)
381       Записывает в tag значение NULL
382       Записывает в tag значение cst_upcase(ts_get(ts))
383       Записывает в attributes значение ssml_get_attributes(ts)
384       Вызывает feat_set_string(attributes,"_type","end")
386     Иначе
387       Записывает в attributes значение ssml_get_attributes(ts)
388     Записывает в token значение ts_get(ts)
389     Если (ssml_apply_tag(tag,attributes,utt,ssml_word_feats,ssml_feats))
390       Записывает в ssml_eou значение 0
391     Иначе
392       Записывает в ssml_eou значение 1
394     Вызывает delete_features(attributes)
395     Вызывает cst_free(tag)
395     Записывает в tag значение NULL
398   Если ((cst_strlen(token) == 0) || (num_tokens > 500) || /* need an upper bound */ (ssml_eou == 1) || /* ssml tag was utterance break */ (relation_head(tokrel) && breakfunc(ts,token,tokrel)))
405     Если (utt_user_callback)
406       Записывает в utt значение (utt_user_callback)(utt)
408     Если (utt)
410       Записывает в utt значение flite_do_synth(utt,current_voice,utt_synth_tokens)
411       Если (feat_present(utt->features,"Interrupted"))
413         Вызывает delete_utterance(utt)
413         Записывает в utt значение NULL
414         Выходит из ближайшего цикла или switch — break;
416       Обновляет durs операцией += с flite_process_output(utt,outtype,TRUE)
417       Вызывает delete_utterance(utt)
417       Записывает в utt значение NULL
419     Иначе
420       Выходит из ближайшего цикла или switch — break;
422     Если (ts_eof(ts))
422       Выходит из ближайшего цикла или switch — break;
424     Записывает в utt значение new_utterance()
425     Записывает в tokrel значение utt_relation_create(utt, "Token")
426     Записывает в num_tokens значение 0
429   Если (feat_present(ssml_word_feats,"ssml_play_audio"))
431     Записывает в wave значение val_wave(feat_val(ssml_word_feats,"ssml_play_audio"))
434     Если (utt)
434       Вызывает delete_utterance(utt)
435     Записывает в utt значение utt_synth_wave(copy_wave(wave),current_voice)
436     Если (utt_user_callback)
437       Записывает в utt значение (utt_user_callback)(utt)
438     Обновляет durs операцией += с flite_process_output(utt,outtype,TRUE)
439     Вызывает delete_utterance(utt)
439     Записывает в utt значение NULL
441     Записывает в utt значение new_utterance()
442     Записывает в tokrel значение utt_relation_create(utt, "Token")
443     Записывает в num_tokens значение 0
445     Вызывает feat_remove(ssml_word_feats,"ssml_play_audio")
447   Иначе
447     Если (!cst_streq("<",token))
449       Операция — num_tokens++
451       Записывает в t значение relation_append(tokrel, NULL)
452       Вызывает item_set_string(t,"name",token)
453       Вызывает item_set_string(t,"whitespace",ts->whitespace)
454       Вызывает item_set_string(t,"prepunctuation",ts->prepunctuation)
455       Вызывает item_set_string(t,"punc",ts->postpunctuation)
457       Вызывает item_set_int(t,"file_pos", ts->file_pos-(1+ /* as we are already on the next char */ cst_strlen(token)+ cst_strlen(ts->prepunctuation)+ cst_strlen(ts->postpunctuation)))
462       Вызывает item_set_int(t,"line_number",ts->line_number)
463       Вызывает feat_copy_into(ssml_word_feats,item_feats(t))
467 Вызывает delete_utterance(utt)
468 Вызывает delete_features(ssml_feats)
469 Вызывает delete_features(ssml_word_feats)
470 Возвращает durs
```

<a id="sym-331832"></a>

## flite_ssml_file_to_speech

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_ssml.c, строка 473 · function

```
float flite_ssml_file_to_speech(const char * filename,cst_voice * voice,const char * outtype)
```

AST · строки 473–516

```
477 Объявляет — cst_tokenstream *ts;
478 Объявляет — int fp;
479 Объявляет — cst_wave *w;
480 Объявляет — float d;
482 Если ((ts = ts_open(filename, get_param_string(voice->features,"text_whitespace",NULL), get_param_string(voice->features,"text_singlecharsymbols",NULL), get_param_string(voice->features,"text_prepunctuation",NULL), get_param_string(voice->features,"text_postpunctuation",NULL))) == NULL)
489   Вызывает cst_errmsg("failed to open file \"%s\" for ssml reading\n", filename)
491   Возвращает 1
493 Записывает в fp значение get_param_int(voice->features,"file_start_position",0)
494 Если (fp > 0)
495   Вызывает ts_set_stream_pos(ts,fp)
499 Если (!cst_streq(outtype,"play") && !cst_streq(outtype,"none") && !cst_streq(outtype,"stream"))
503   Записывает в w значение new_wave()
504   Вызывает cst_wave_resize(w,0,1)
505   Вызывает cst_wave_set_sample_rate(w,16000)
506   Вызывает cst_wave_save_riff(w,outtype)
507   Вызывает delete_wave(w)
510 Записывает в d значение flite_ssml_to_speech_ts(ts,voice,outtype)
512 Вызывает ts_close(ts)
514 Возвращает d
```

<a id="sym-331833"></a>

## flite_ssml_text_to_speech

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_ssml.c, строка 518 · function

```
float flite_ssml_text_to_speech(const char * text,cst_voice * voice,const char * outtype)
```

AST · строки 518–559

```
522 Объявляет — cst_tokenstream *ts;
523 Объявляет — int fp;
524 Объявляет — cst_wave *w;
525 Объявляет — float d;
527 Если ((ts = ts_open_string(text, get_param_string(voice->features,"text_whitespace",NULL), get_param_string(voice->features,"text_singlecharsymbols",NULL), get_param_string(voice->features,"text_prepunctuation",NULL), get_param_string(voice->features,"text_postpunctuation",NULL))) == NULL)
534   Возвращает 1
536 Записывает в fp значение get_param_int(voice->features,"file_start_position",0)
537 Если (fp > 0)
538   Вызывает ts_set_stream_pos(ts,fp)
542 Если (!cst_streq(outtype,"play") && !cst_streq(outtype,"none") && !cst_streq(outtype,"stream"))
546   Записывает в w значение new_wave()
547   Вызывает cst_wave_resize(w,0,1)
548   Вызывает cst_wave_set_sample_rate(w,16000)
549   Вызывает cst_wave_save_riff(w,outtype)
550   Вызывает delete_wave(w)
553 Записывает в d значение flite_ssml_to_speech_ts(ts,voice,outtype)
555 Вызывает ts_close(ts)
557 Возвращает d
```

<a id="sym-331834"></a>

## CST_VAL_REGISTER_FUNCPTR

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_synth.c, строка 50 · prototype

```
CST_VAL_REGISTER_FUNCPTR(breakfunc,cst_breakfunc)
```

[Одноимённые определения макроса](macros.md#macro-193)

<a id="sym-331835"></a>

## utt_synth_wave

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_synth.c, строка 117 · function

```
cst_utterance * utt_synth_wave(cst_wave * w,cst_voice * v)
```

AST · строки 117–142

```
121 Объявляет — cst_utterance *u;
122 Объявляет — const cst_val *streaming_info_val;
123 Объявляет — cst_audio_streaming_info *asi = NULL;
125 Записывает в u значение new_utterance()
126 Вызывает utt_init(u,v)
127 Вызывает utt_set_wave(u,w)
129 Записывает в streaming_info_val значение get_param_val(u->features,"streaming_info",NULL)
130 Если (streaming_info_val)
132   Записывает в asi значение val_audio_streaming_info(streaming_info_val)
133   Записывает в asi->utt значение u
136 Если (!asi)
136   Возвращает u
139 Вызывает (*asi->asc)(w,0,w->num_samples,1,asi)
141 Возвращает u
```

<a id="sym-331836"></a>

## apply_synth_module

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_synth.c, строка 144 · function

```
cst_utterance * apply_synth_module(cst_utterance * u,const cst_synth_module * mod)
```

AST · строки 144–155

```
147 Объявляет — const cst_val *v;
149 Записывает в v значение feat_val(u->features, mod->hookname)
150 Если (v)
151   Возвращает (*val_uttfunc(v))(u)
152 Если (mod->defhook)
153   Возвращает (*mod->defhook)(u)
154 Возвращает u
```

<a id="sym-331837"></a>

## apply_synth_method

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_synth.c, строка 157 · function

```
cst_utterance * apply_synth_method(cst_utterance * u,const cst_synth_module meth[])
```

AST · строки 157–168

```
160 Цикл с условием — while (meth->hookname)
162   Если ((u = apply_synth_module(u, meth)) == NULL)
163     Возвращает NULL
164   Операция — ++meth
167 Возвращает u
```

<a id="sym-331838"></a>

## utt_init

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_synth.c, строка 170 · function

```
cst_utterance * utt_init(cst_utterance * u,cst_voice * vox)
```

AST · строки 170–182

```
174 Вызывает feat_link_into(vox->features,u->features)
175 Вызывает feat_link_into(vox->ffunctions,u->ffunctions)
178 Если (vox->utt_init)
179   Вызывает vox->utt_init(u, vox)
181 Возвращает u
```

<a id="sym-331839"></a>

## utt_synth

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_synth.c, строка 184 · function

```
cst_utterance * utt_synth(cst_utterance * u)
```

Возвращает результат apply_synth_method с аргументами u, synth_method_text. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 184–187

```
186 Возвращает apply_synth_method(u, synth_method_text)
```

<a id="sym-331840"></a>

## utt_synth_tokens

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_synth.c, строка 189 · function

```
cst_utterance * utt_synth_tokens(cst_utterance * u)
```

Возвращает результат apply_synth_method с аргументами u, synth_method_tokens. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 189–192

```
191 Возвращает apply_synth_method(u, synth_method_tokens)
```

<a id="sym-331841"></a>

## utt_synth_text2segs

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_synth.c, строка 194 · function

```
cst_utterance * utt_synth_text2segs(cst_utterance * u)
```

Возвращает результат apply_synth_method с аргументами u, synth_method_text2segs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 194–197

```
196 Возвращает apply_synth_method(u, synth_method_text2segs)
```

<a id="sym-331842"></a>

## utt_synth_phones

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_synth.c, строка 199 · function

```
cst_utterance * utt_synth_phones(cst_utterance * u)
```

Возвращает результат apply_synth_method с аргументами u, synth_method_phones. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 199–202

```
201 Возвращает apply_synth_method(u, synth_method_phones)
```

<a id="sym-331843"></a>

## default_tokenization

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_synth.c, строка 204 · function

```
cst_utterance * default_tokenization(cst_utterance * u)
```

AST · строки 204–237

```
206 Объявляет — const char *text,*token;
207 Объявляет — cst_tokenstream *fd;
208 Объявляет — cst_item *t;
209 Объявляет — cst_relation *r;
211 Записывает в text значение utt_input_text(u)
212 Записывает в r значение utt_relation_create(u,"Token")
213 Записывает в fd значение ts_open_string(text, get_param_string(u->features,"text_whitespace",NULL), get_param_string(u->features,"text_singlecharsymbols",NULL), get_param_string(u->features,"text_prepunctuation",NULL), get_param_string(u->features,"text_postpunctuation",NULL))
219 Цикл с условием — while(!ts_eof(fd))
221   Записывает в token значение ts_get(fd)
222   Если (cst_strlen(token) > 0)
224     Записывает в t значение relation_append(r,NULL)
225     Вызывает item_set_string(t,"name",token)
226     Вызывает item_set_string(t,"whitespace",fd->whitespace)
227     Вызывает item_set_string(t,"prepunctuation",fd->prepunctuation)
228     Вызывает item_set_string(t,"punc",fd->postpunctuation)
229     Вызывает item_set_int(t,"file_pos",fd->file_pos)
230     Вызывает item_set_int(t,"line_number",fd->line_number)
234 Вызывает ts_close(fd)
236 Возвращает u
```

<a id="sym-331844"></a>

## default_tokentowords

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_synth.c, строка 239 · function

```
cst_val * default_tokentowords(cst_item * i)
```

AST · строки 239–242

```
241 Возвращает cons_val(string_val(item_feat_string(i,"name")), NULL)
```

<a id="sym-331845"></a>

## default_textanalysis

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_synth.c, строка 244 · function

```
cst_utterance * default_textanalysis(cst_utterance * u)
```

AST · строки 244–279

```
246 Объявляет — cst_item *t,*word;
247 Объявляет — cst_relation *word_rel;
248 Объявляет — cst_val *words;
249 Объявляет — const cst_val *w;
250 Объявляет — const cst_val *ttwv;
252 Записывает в word_rel значение utt_relation_create(u,"Word")
253 Записывает в ttwv значение feat_val(u->features, "tokentowords_func")
255 Цикл — for (t=relation_head(utt_relation(u,"Token")); t; t=item_next(t))
257   Если (ttwv)
258     Записывает в words значение (cst_val *)(*val_itemfunc(ttwv))(t)
259   Иначе
260     Записывает в words значение default_tokentowords(t)
262   Цикл — for (w=words; w; w=val_cdr(w))
264     Записывает в word значение item_add_daughter(t,NULL)
265     Если (cst_val_consp(val_car(w)))
267       Вызывает item_set_string(word,"name",val_string(val_car(val_car(w))))
268       Вызывает feat_copy_into(val_features(val_cdr(val_car(w))), item_feats(word))
271     Иначе
272       Вызывает item_set_string(word,"name",val_string(val_car(w)))
273     Вызывает relation_append(word_rel,word)
275   Вызывает delete_val(words)
278 Возвращает u
```

<a id="sym-331846"></a>

## default_phrasing

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_synth.c, строка 281 · function

```
cst_utterance * default_phrasing(cst_utterance * u)
```

AST · строки 281–315

```
283 Объявляет — cst_relation *r;
284 Объявляет — cst_item *w, *p, *lp=NULL;
285 Объявляет — const cst_val *v;
286 Объявляет — cst_cart *phrasing_cart;
288 Записывает в r значение utt_relation_create(u,"Phrase")
289 Если (feat_present(u->features,"phrasing_cart"))
290   Записывает в phrasing_cart значение val_cart(feat_val(u->features,"phrasing_cart"))
291 Иначе
292   Записывает в phrasing_cart значение NULL
294 Цикл — for (p=NULL,w=relation_head(utt_relation(u,"Word")); w; w=item_next(w))
296   Если (p == NULL)
298     Записывает в p значение relation_append(r,NULL)
299     Записывает в lp значение p
300     Вызывает item_set_string(p,"name","B")
302   Вызывает item_add_daughter(p,w)
303   Если (phrasing_cart)
305     Записывает в v значение cart_interpret(w,phrasing_cart)
306     Если (cst_streq(val_string(v),"BB"))
307       Записывает в p значение NULL
311 Если (lp && item_prev(lp))
312   Вызывает item_set_string(lp,"name","BB")
314 Возвращает u
```

<a id="sym-331847"></a>

## default_pause_insertion

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_synth.c, строка 317 · function

```
cst_utterance * default_pause_insertion(cst_utterance * u)
```

AST · строки 317–349

```
320 Объявляет — const char *silence;
321 Объявляет — const cst_item *w;
322 Объявляет — cst_item *p, *s;
324 Записывает в silence значение val_string(feat_val(u->features,"silence"))
327 Записывает в s значение relation_head(utt_relation(u,"Segment"))
328 Если (s == NULL)
329   Записывает в s значение relation_append(utt_relation(u,"Segment"),NULL)
330 Иначе
331   Записывает в s значение item_prepend(s,NULL)
332 Вызывает item_set_string(s,"name",silence)
334 Цикл — for (p=relation_head(utt_relation(u,"Phrase")); p; p=item_next(p))
336   Цикл — for (w = item_last_daughter(p); w; w=item_prev(w))
338     Записывает в s значение path_to_item(w,"R:SylStructure.daughtern.daughtern.R:Segment")
339     Если (s)
341       Записывает в s значение item_append(s,NULL)
342       Вызывает item_set_string(s,"name",silence)
343       Выходит из ближайшего цикла или switch — break;
348 Возвращает u
```

<a id="sym-331848"></a>

## cart_intonation

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_synth.c, строка 351 · function

```
cst_utterance * cart_intonation(cst_utterance * u)
```

AST · строки 351–382

```
353 Объявляет — cst_cart *accents, *tones;
354 Объявляет — cst_item *s;
355 Объявляет — const cst_val *v;
357 Если (feat_present(u->features,"no_intonation_accent_model"))
358   Возвращает u
360 Записывает в accents значение val_cart(feat_val(u->features,"int_cart_accents"))
361 Записывает в tones значение val_cart(feat_val(u->features,"int_cart_tones"))
363 Цикл — for (s=relation_head(utt_relation(u,"Syllable")); s; s=item_next(s))
365   Записывает в v значение cart_interpret(s,accents)
366   Если (!cst_streq("NONE",val_string(v)))
367     Вызывает item_set_string(s,"accent",val_string(v))
368   Записывает в v значение cart_interpret(s,tones)
369   Если (!cst_streq("NONE",val_string(v)))
370     Вызывает item_set_string(s,"endtone",val_string(v))
371   Вызывает DPRINTF(0,("word %s gpos %s stress %s ssyl_in %s ssyl_out %s accent %s endtone %s\n", ffeature_string(s,"R:SylStructure.parent.name"), ffeature_string(s,"R:SylStructure.parent.gpos"), ffeature_string(s,"stress"), ffeature_string(s,"ssyl_in"), ffeature_string(s,"ssyl_out"), ffeature_string(s,"accent"), ffeature_string(s,"endtone")))
381 Возвращает u
```

<a id="sym-331849"></a>

## CST_VAL_REGISTER_TYPE_NODEL

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_synth.c, строка 384 · function

```
CST_VAL_REGISTER_TYPE_NODEL(dur_stats,dur_stats) const
```

Границы Ctags · строки 384–394

```
388 Объявляет — int i;
389 Цикл — for (i=0; ds[i]; i++)
390   Если (cst_streq(ph,ds[i]->phone))
391     Возвращает ds[i]
393 Возвращает ds[0]
```

<a id="sym-331850"></a>

## cart_duration

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_synth.c, строка 396 · function

```
cst_utterance * cart_duration(cst_utterance * u)
```

AST · строки 396–437

```
398 Объявляет — cst_cart *dur_tree;
399 Объявляет — cst_item *s;
400 Объявляет — float zdur, dur_stretch, local_dur_stretch, dur;
401 Объявляет — float end;
402 Объявляет — dur_stats *ds;
403 Объявляет — const dur_stat *dur_stat;
405 Записывает в end значение 0
407 Если (feat_present(u->features,"no_segment_duration_model"))
408   Возвращает u
410 Записывает в dur_tree значение val_cart(feat_val(u->features,"dur_cart"))
411 Записывает в dur_stretch значение get_param_float(u->features,"duration_stretch", 1.0)
412 Записывает в ds значение val_dur_stats(feat_val(u->features,"dur_stats"))
414 Цикл — for (s=relation_head(utt_relation(u,"Segment")); s; s=item_next(s))
416   Записывает в zdur значение val_float(cart_interpret(s,dur_tree))
417   Записывает в dur_stat значение phone_dur_stat(ds,item_name(s))
419   Записывает в local_dur_stretch значение ffeature_float(s, "R:SylStructure.parent.parent." "R:Token.parent.local_duration_stretch")
421   Если (local_dur_stretch)
422     Обновляет local_dur_stretch операцией *= с dur_stretch
423   Иначе
424     Записывает в local_dur_stretch значение dur_stretch
426   Записывает в dur значение local_dur_stretch * ((zdur*dur_stat->stddev)+dur_stat->mean)
427   Вызывает DPRINTF(0,("phone %s accent %s stress %s pdur %f stretch %f mean %f std %f dur %f\n", item_name(s), ffeature_string(s,"R:SylStructure.parent.accented"), ffeature_string(s,"R:SylStructure.parent.stress"), zdur, local_dur_stretch, dur_stat->mean, dur_stat->stddev, dur))
433   Обновляет end операцией += с dur
434   Вызывает item_set_float(s,"end",end)
436 Возвращает u
```

<a id="sym-331851"></a>

## default_pos_tagger

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_synth.c, строка 439 · function

```
cst_utterance * default_pos_tagger(cst_utterance * u)
```

AST · строки 439–458

```
441 Объявляет — cst_item *word;
442 Объявляет — const cst_val *p;
443 Объявляет — const cst_cart *tagger;
445 Записывает в p значение get_param_val(u->features,"pos_tagger_cart",NULL)
446 Если (p == NULL)
447   Возвращает u
448 Записывает в tagger значение val_cart(p)
450 Цикл — for (word=relation_head(utt_relation(u,"Word")); word; word=item_next(word))
453   Записывает в p значение cart_interpret(word,tagger)
454   Вызывает item_set_string(word,"pos",val_string(p))
457 Возвращает u
```

<a id="sym-331852"></a>

## default_lexical_insertion

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_synth.c, строка 460 · function

```
cst_utterance * default_lexical_insertion(cst_utterance * u)
```

AST · строки 460–576

```
462 Объявляет — cst_item *word;
463 Объявляет — cst_relation *sylstructure,*seg,*syl;
464 Объявляет — cst_lexicon *lex;
465 Объявляет — const cst_val *lex_addenda = NULL;
466 Объявляет — const cst_val *p, *wp = NULL;
467 Объявляет — char *phone_name;
468 Объявляет — const char *stress = "0";
469 Объявляет — const char *pos;
470 Объявляет — cst_val *phones;
471 Объявляет — cst_item *ssword, *sssyl, *segitem, *sylitem, *seg_in_syl;
472 Объявляет — const cst_val *vpn;
473 Объявляет — int dp = 0;
475 Записывает в lex значение val_lexicon(feat_val(u->features,"lexicon"))
476 Если (lex->lex_addenda)
477   Записывает в lex_addenda значение lex->lex_addenda
479 Записывает в syl значение utt_relation_create(u,"Syllable")
480 Записывает в sylstructure значение utt_relation_create(u,"SylStructure")
481 Записывает в seg значение utt_relation_create(u,"Segment")
483 Цикл — for (word=relation_head(utt_relation(u,"Word")); word; word=item_next(word))
486   Записывает в ssword значение relation_append(sylstructure,word)
487   Записывает в pos значение ffeature_string(word,"pos")
488   Записывает в phones значение NULL
489   Записывает в wp значение NULL
490   Записывает в dp значение 0
500   Если (item_feat_present(item_parent(item_as(word, "Token")), "phones"))
502     Записывает в vpn значение item_feat(item_parent(item_as(word, "Token")), "phones")
503     Если (cst_val_consp(vpn))
507       Записывает в phones значение (cst_val *) vpn
509     Иначе
511       Записывает в dp значение 1
512       Если (cst_streq(val_string(vpn), ffeature_string(word,"p.R:Token.parent.phones")))
514         Записывает в phones значение NULL
515       Иначе
516         Записывает в phones значение val_readlist_string(val_string(vpn))
519   Иначе
521     Записывает в wp значение val_assoc_string(item_feat_string(word, "name"),lex_addenda)
522     Если (wp)
523       Записывает в phones значение (cst_val *)val_cdr(val_cdr(wp))
524     Иначе
526       Записывает в dp значение 1
527       Записывает в phones значение lex_lookup(lex,item_feat_string(word,"name"),pos, u->features)
532   Цикл — for (sssyl=NULL,sylitem=NULL,p=phones; p; p=val_cdr(p))
534     Если (sylitem == NULL)
536       Записывает в sylitem значение relation_append(syl,NULL)
537       Записывает в sssyl значение item_add_daughter(ssword,sylitem)
538       Записывает в stress значение "0"
540     Записывает в segitem значение relation_append(seg,NULL)
541     Записывает в phone_name значение cst_strdup(val_string(val_car(p)))
542     Если (phone_name[cst_strlen(phone_name)-1] == '1')
544       Записывает в stress значение "1"
545       Записывает в phone_name[cst_strlen(phone_name)-1] значение '\0'
547     Иначе
547       Если (phone_name[cst_strlen(phone_name)-1] == '0')
549         Записывает в stress значение "0"
550         Записывает в phone_name[cst_strlen(phone_name)-1] значение '\0'
552     Вызывает item_set_string(segitem,"name",phone_name)
553     Записывает в seg_in_syl значение item_add_daughter(sssyl,segitem)
554     Ветка препроцессора — #if 0
555       Вызывает printf("awb_debug ph %s\n",phone_name)
557     Если ((lex->syl_boundary)(seg_in_syl,val_cdr(p)))
559       Ветка препроцессора — #if 0
560         Вызывает printf("awb_debug SYL\n")
562       Записывает в sylitem значение NULL
563       Если (sssyl)
564         Вызывает item_set_string(sssyl,"stress",stress)
566     Вызывает cst_free(phone_name)
568   Если (dp)
570     Вызывает delete_val(phones)
571     Записывает в phones значение NULL
575 Возвращает u
```

<a id="sym-331853"></a>

## flat_prosody

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_synth.c, строка 579 · function

```
cst_utterance * flat_prosody(cst_utterance * u)
```

AST · строки 579–603

```
582 Объявляет — cst_item *s,*t;
583 Объявляет — cst_relation *targ_rel;
584 Объявляет — float mean, stddev;
586 Записывает в targ_rel значение utt_relation_create(u,"Target")
587 Записывает в mean значение get_param_float(u->features,"target_f0_mean", 100.0)
588 Обновляет mean операцией *= с get_param_float(u->features,"f0_shift", 1.0)
589 Записывает в stddev значение get_param_float(u->features,"target_f0_stddev", 12.0)
591 Записывает в s значение relation_head(utt_relation(u,"Segment"))
592 Записывает в t значение relation_append(targ_rel,NULL)
593 Вызывает item_set_float(t,"pos",0.0)
594 Вызывает item_set_float(t,"f0",mean+stddev)
596 Записывает в s значение relation_tail(utt_relation(u,"Segment"))
597 Записывает в t значение relation_append(targ_rel,NULL)
599 Вызывает item_set_float(t,"pos",item_feat_float(s,"end"))
600 Вызывает item_set_float(t,"f0",mean-stddev)
602 Возвращает u
```

<a id="sym-331854"></a>

## tokentosegs

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_synth.c, строка 605 · function

```
cst_utterance * tokentosegs(cst_utterance * u)
```

AST · строки 605–667

```
607 Объявляет — cst_item *t;
608 Объявляет — cst_relation *seg, *syl, *sylstructure, *word;
609 Объявляет — cst_item *sylitem, *sylstructureitem, *worditem, *sssyl;
610 Объявляет — cst_phoneset *ps;
612 Записывает в ps значение val_phoneset(utt_feat_val(u, "phoneset"))
614 Записывает в seg значение utt_relation_create(u, "Segment")
615 Записывает в syl значение utt_relation_create(u, "Syllable")
616 Записывает в word значение utt_relation_create(u, "Word")
617 Записывает в sylstructure значение utt_relation_create(u, "SylStructure")
618 Записывает в sssyl значение sylitem = worditem = sylstructureitem = 0
619 Цикл — for (t = relation_head(utt_relation(u, "Token")); t; t = item_next(t))
621   Объявляет — cst_item *segitem = relation_append(seg, NULL);
622   Объявляет — char const *pname = item_feat_string(t, "name");
623   Объявляет — char *name = cst_strdup(pname);
625   Если (worditem == 0)
627     Записывает в worditem значение relation_append(word,NULL)
628     Вызывает item_set_string(worditem, "name", "phonestring")
629     Записывает в sylstructureitem значение relation_append(sylstructure,worditem)
631   Если (sylitem == 0)
633     Записывает в sylitem значение relation_append(syl,NULL)
634     Записывает в sssyl значение item_add_daughter(sylstructureitem,sylitem)
637   Если (name[cst_strlen(name)-1] == '1')
639     Вызывает item_set_string(sssyl,"stress","1")
640     Записывает в name[cst_strlen(name)-1] значение '\0'
642   Иначе
642     Если (name[cst_strlen(name)-1] == '0')
644       Вызывает item_set_string(sssyl,"stress","0")
645       Записывает в name[cst_strlen(name)-1] значение '\0'
648   Если (cst_streq(name,"-"))
650     Записывает в sylitem значение 0
652   Иначе
652     Если (phone_id(ps, name) == -1)
654       Вызывает cst_errmsg("Phone `%s' not in phoneset\n", pname)
655       Вызывает cst_error()
657     Иначе
659       Вызывает item_add_daughter(sssyl,segitem)
660       Вызывает item_set_string(segitem, "name", name)
663   Вызывает cst_free(name)
666 Возвращает u
```

<a id="sym-331855"></a>

## default_utt_break

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_synth.c, строка 669 · function

```
int default_utt_break(cst_tokenstream * ts,const char * token,cst_relation * tokens)
```

AST · строки 669–706

```
675 Объявляет — const char *postpunct = item_feat_string(relation_tail(tokens), "punc");
676 Объявляет — const char *ltoken = item_name(relation_tail(tokens));
678 Если (cst_strchr(ts->whitespace,'\n') != cst_strrchr(ts->whitespace,'\n'))
680   Возвращает TRUE
682 Иначе
682   Если (((cst_streq(ltoken,"Yahoo")) || (cst_streq(ltoken,"YAHOO")) || (cst_streq(ltoken,"yahoo"))) && strchr(postpunct,'!') && strchr("abcdefghijklmnopqrstuvwxyz",token[0]))
687     Возвращает FALSE
688   Иначе
688     Если (strchr(postpunct,':') || strchr(postpunct,'?') || strchr(postpunct,'!'))
691       Возвращает TRUE
692     Иначе
692       Если (strchr(postpunct,'.') && (cst_strlen(ts->whitespace) > 1) && strchr("ABCDEFGHIJKLMNOPQRSTUVWXYZ",token[0]))
695         Возвращает TRUE
696       Иначе
696         Если (strchr(postpunct,'.') && /* next word starts with a capital */ strchr("ABCDEFGHIJKLMNOPQRSTUVWXYZ",token[0]) && /* last word isn't an abbreviation */ !(strchr("ABCDEFGHIJKLMNOPQRSTUVWXYZ",ltoken[cst_strlen(ltoken)-1])|| ((cst_strlen(ltoken) < 4) && strchr("ABCDEFGHIJKLMNOPQRSTUVWXYZ",ltoken[0]))))
703           Возвращает TRUE
704         Иначе
705           Возвращает FALSE
```

<a id="sym-331856"></a>

## utt_wave

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_utt_utils.c, строка 44 · function

```
cst_wave * utt_wave(cst_utterance * u)
```

AST · строки 44–50

```
46 Если (u)
47   Возвращает val_wave(feat_val(u->features,"wave"))
48 Иначе
49   Возвращает 0
```

<a id="sym-331857"></a>

## utt_set_wave

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_utt_utils.c, строка 52 · function

```
int utt_set_wave(cst_utterance * u,cst_wave * w)
```

AST · строки 52–56

```
54 Вызывает feat_set(u->features,"wave",wave_val(w))
55 Возвращает 0
```

<a id="sym-331858"></a>

## utt_input_text

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_utt_utils.c, строка 58 · function

```
const char * utt_input_text(cst_utterance * u)
```

AST · строки 58–61

```
60 Возвращает val_string(feat_val(u->features,"input_text"))
```

<a id="sym-331859"></a>

## utt_set_input_text

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_utt_utils.c, строка 63 · function

```
int utt_set_input_text(cst_utterance * u,const char * text)
```

AST · строки 63–67

```
65 Вызывает feat_set_string(u->features,"input_text",text)
66 Возвращает 0
```

<a id="sym-331860"></a>

## CST_VAL_REGISTER_TYPE

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_voice.c, строка 44 · function

```
CST_VAL_REGISTER_TYPE(voice,cst_voice)
```

Границы Ctags с фрагментами · строки 44–54

```
48 Объявляет — cst_voice *v = cst_alloc(struct cst_voice_struct,1);
50 Записывает в v->features значение new_features()
51 Записывает в v->ffunctions значение new_features()
53 Возвращает v
```

<a id="sym-331861"></a>

## delete_voice

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/cst_voice.c, строка 56 · function

```
void delete_voice(cst_voice * v)
```

AST · строки 56–70

```
58 Если (v)
60   Если (feat_present(v->features,"voxdata"))
62     Если (feat_present(v->features,"clunit_db"))
63       Вызывает flite_munmap_clunit_voxdata(v)
66   Вызывает delete_features(v->features)
67   Вызывает delete_features(v->ffunctions)
68   Вызывает cst_free(v)
```

<a id="sym-331862"></a>

## flite_init

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/flite.c, строка 71 · function

```
int flite_init()
```

AST · строки 71–76

```
73 Вызывает cst_regex_init()
75 Возвращает 0
```

<a id="sym-331863"></a>

## flite_voice_dump

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/flite.c, строка 78 · function

```
int flite_voice_dump(cst_voice * voice,const char * filename)
```

Возвращает результат cst_cg_dump_voice с аргументами voice,filename. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–81

```
80 Возвращает cst_cg_dump_voice(voice,filename)
```

<a id="sym-331864"></a>

## flite_voice_load

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/flite.c, строка 83 · function

```
cst_voice * flite_voice_load(const char * filename)
```

AST · строки 83–92

```
87 Объявляет — cst_voice *v = NULL;
89 Записывает в v значение cst_cg_load_voice(filename,flite_lang_list)
91 Возвращает v
```

<a id="sym-331865"></a>

## flite_add_voice

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/flite.c, строка 94 · function

```
int flite_add_voice(cst_voice * voice)
```

AST · строки 94–117

```
96 Объявляет — const cst_val *x;
97 Если (voice)
101   Если (flite_voice_list)
103     Записывает в x значение cons_val(voice_val(voice), val_cdr(flite_voice_list))
105     Вызывает set_cdr((cst_val *)(void *)flite_voice_list,x)
107   Иначе
109     Записывает в flite_voice_list значение cons_val(voice_val(voice),flite_voice_list)
112   Возвращает TRUE
114 Иначе
115   Возвращает FALSE
```

<a id="sym-331866"></a>

## flite_add_lang

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/flite.c, строка 119 · function

```
int flite_add_lang(const char * langname,void (* lang_init)(cst_voice * vox),cst_lexicon * (* lex_init)())
```

AST · строки 119–133

```
123 Если (flite_lang_list_length < (FLITE_MAX_LANGS-1))
125   Записывает в flite_lang_list[flite_lang_list_length].lang значение langname
126   Записывает в flite_lang_list[flite_lang_list_length].lang_init значение lang_init
127   Записывает в flite_lang_list[flite_lang_list_length].lex_init значение lex_init
128   Операция — flite_lang_list_length++
129   Записывает в flite_lang_list[flite_lang_list_length].lang значение NULL
132 Возвращает TRUE
```

<a id="sym-331867"></a>

## flite_voice_select

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/flite.c, строка 136 · function

```
cst_voice * flite_voice_select(const char * name)
```

AST · строки 136–176

```
138 Объявляет — const cst_val *v;
139 Объявляет — cst_voice *voice;
141 Если (name == NULL)
143   Если (flite_voice_list == NULL)
144     Возвращает NULL
145   Возвращает val_voice(val_car(flite_voice_list))
148 Цикл — for (v=flite_voice_list; v; v=val_cdr(v))
150   Записывает в voice значение val_voice(val_car(v))
151   Если (cst_streq(name,voice->name))
152     Возвращает voice
153   Если (cst_streq(name,get_param_string(voice->features,"name","")))
155     Возвращает voice
156   Если (cst_streq(name,get_param_string(voice->features,"pathname","")))
158     Возвращает voice
161 Если (cst_urlp(name) || /* naive check if its a url */ cst_strchr(name,'/') || cst_strchr(name,'\\') || cst_strstr(name,".flitevox"))
166   Записывает в voice значение flite_voice_load(name)
167   Если (!voice)
168     Вызывает cst_errmsg("Error load voice: failed to load voice from %s\n",name)
169   Иначе
170     Вызывает flite_add_voice(voice)
171   Возвращает voice
174 Возвращает flite_voice_select(NULL)
```

<a id="sym-331868"></a>

## flite_voice_add_lex_addenda

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/flite.c, строка 178 · function

```
int flite_voice_add_lex_addenda(cst_voice * v,const cst_string * lexfile)
```

AST · строки 178–202

```
181 Объявляет — cst_lexicon *lex;
182 Объявляет — const cst_val *lex_addenda = NULL;
183 Объявляет — cst_val *new_addenda;
185 Записывает в lex значение val_lexicon(feat_val(v->features,"lexicon"))
186 Если (feat_present(v->features, "lex_addenda"))
187   Записывает в lex_addenda значение feat_val(v->features, "lex_addenda")
189 Записывает в new_addenda значение cst_lex_load_addenda(lex,lexfile)
190 Ветка препроцессора — #if 0
191   Вызывает printf("\naddenda: ")
192   Вызывает val_print(stdout,new_addenda)
193   Вызывает printf("\n")
196 Записывает в new_addenda значение val_append(new_addenda,(cst_val *)lex_addenda)
197 Если (lex->lex_addenda)
198   Вызывает delete_val(lex->lex_addenda)
199 Записывает в lex->lex_addenda значение new_addenda
201 Возвращает 0
```

<a id="sym-331869"></a>

## flite_do_synth

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/flite.c, строка 204 · function

```
cst_utterance * flite_do_synth(cst_utterance * u,cst_voice * voice,cst_uttfunc synth)
```

AST · строки 204–216

```
208 Вызывает utt_init(u, voice)
209 Если ((*synth)(u) == NULL)
211   Вызывает delete_utterance(u)
212   Возвращает NULL
214 Иначе
215   Возвращает u
```

<a id="sym-331870"></a>

## flite_synth_text

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/flite.c, строка 218 · function

```
cst_utterance * flite_synth_text(const char * text,cst_voice * voice)
```

AST · строки 218–225

```
220 Объявляет — cst_utterance *u;
222 Записывает в u значение new_utterance()
223 Вызывает utt_set_input_text(u,text)
224 Возвращает flite_do_synth(u, voice, utt_synth)
```

<a id="sym-331871"></a>

## flite_synth_phones

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/flite.c, строка 227 · function

```
cst_utterance * flite_synth_phones(const char * text,cst_voice * voice)
```

AST · строки 227–234

```
229 Объявляет — cst_utterance *u;
231 Записывает в u значение new_utterance()
232 Вызывает utt_set_input_text(u,text)
233 Возвращает flite_do_synth(u, voice, utt_synth_phones)
```

<a id="sym-331872"></a>

## flite_text_to_wave

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/flite.c, строка 236 · function

```
cst_wave * flite_text_to_wave(const char * text,cst_voice * voice)
```

AST · строки 236–247

```
238 Объявляет — cst_utterance *u;
239 Объявляет — cst_wave *w;
241 Если ((u = flite_synth_text(text,voice)) == NULL)
242   Возвращает NULL
244 Записывает в w значение copy_wave(utt_wave(u))
245 Вызывает delete_utterance(u)
246 Возвращает w
```

<a id="sym-331873"></a>

## flite_file_to_speech

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/flite.c, строка 249 · function

```
float flite_file_to_speech(const char * filename,cst_voice * voice,const char * outtype)
```

AST · строки 249–267

```
253 Объявляет — cst_tokenstream *ts;
255 Если ((ts = ts_open(filename, get_param_string(voice->features,"text_whitespace",NULL), get_param_string(voice->features,"text_singlecharsymbols",NULL), get_param_string(voice->features,"text_prepunctuation",NULL), get_param_string(voice->features,"text_postpunctuation",NULL))) == NULL)
262   Вызывает cst_errmsg("failed to open file \"%s\" for reading\n", filename)
264   Возвращает 1
266 Возвращает flite_ts_to_speech(ts,voice,outtype)
```

<a id="sym-331874"></a>

## flite_ts_to_speech

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/flite.c, строка 270 · function

```
float flite_ts_to_speech(cst_tokenstream * ts,cst_voice * voice,const char * outtype)
```

AST · строки 270–360

```
274 Объявляет — cst_utterance *utt;
275 Объявляет — const char *token;
276 Объявляет — cst_item *t;
277 Объявляет — cst_relation *tokrel;
278 Объявляет — float durs = 0;
279 Объявляет — int num_tokens;
280 Объявляет — cst_wave *w;
281 Объявляет — cst_breakfunc breakfunc = default_utt_break;
282 Объявляет — cst_uttfunc utt_user_callback = 0;
283 Объявляет — int fp;
285 Записывает в fp значение get_param_int(voice->features,"file_start_position",0)
286 Если (fp > 0)
287   Вызывает ts_set_stream_pos(ts,fp)
288 Если (feat_present(voice->features,"utt_break"))
289   Записывает в breakfunc значение val_breakfunc(feat_val(voice->features,"utt_break"))
291 Если (feat_present(voice->features,"utt_user_callback"))
292   Записывает в utt_user_callback значение val_uttfunc(feat_val(voice->features,"utt_user_callback"))
296 Если (!cst_streq(outtype,"play") && !cst_streq(outtype,"none") && !cst_streq(outtype,"stream"))
300   Записывает в w значение new_wave()
301   Вызывает cst_wave_resize(w,0,1)
302   Вызывает cst_wave_set_sample_rate(w,16000)
303   Вызывает cst_wave_save_riff(w,outtype)
304   Вызывает delete_wave(w)
307 Записывает в num_tokens значение 0
308 Записывает в utt значение new_utterance()
309 Записывает в tokrel значение utt_relation_create(utt, "Token")
310 Цикл с условием — while (!ts_eof(ts) || num_tokens > 0)
312   Записывает в token значение ts_get(ts)
313   Если ((cst_strlen(token) == 0) || (num_tokens > 500) || /* need an upper bound */ (relation_head(tokrel) && breakfunc(ts,token,tokrel)))
319     Если (utt_user_callback)
320       Записывает в utt значение (utt_user_callback)(utt)
322     Если (utt)
324       Записывает в utt значение flite_do_synth(utt,voice,utt_synth_tokens)
325       Если (feat_present(utt->features,"Interrupted"))
327         Вызывает delete_utterance(utt)
327         Записывает в utt значение NULL
328         Выходит из ближайшего цикла или switch — break;
330       Обновляет durs операцией += с flite_process_output(utt,outtype,TRUE)
331       Вызывает delete_utterance(utt)
331       Записывает в utt значение NULL
333     Иначе
334       Выходит из ближайшего цикла или switch — break;
336     Если (ts_eof(ts))
336       Выходит из ближайшего цикла или switch — break;
338     Записывает в utt значение new_utterance()
339     Записывает в tokrel значение utt_relation_create(utt, "Token")
340     Записывает в num_tokens значение 0
342   Операция — num_tokens++
344   Записывает в t значение relation_append(tokrel, NULL)
345   Вызывает item_set_string(t,"name",token)
346   Вызывает item_set_string(t,"whitespace",ts->whitespace)
347   Вызывает item_set_string(t,"prepunctuation",ts->prepunctuation)
348   Вызывает item_set_string(t,"punc",ts->postpunctuation)
350   Вызывает item_set_int(t,"file_pos", ts->file_pos-(1+ /* as we are already on the next char */ cst_strlen(token)+ cst_strlen(ts->prepunctuation)+ cst_strlen(ts->postpunctuation)))
355   Вызывает item_set_int(t,"line_number",ts->line_number)
357 Если (utt)
357   Вызывает delete_utterance(utt)
358 Вызывает ts_close(ts)
359 Возвращает durs
```

<a id="sym-331875"></a>

## flite_text_to_speech

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/flite.c, строка 362 · function

```
float flite_text_to_speech(const char * text,cst_voice * voice,const char * outtype)
```

AST · строки 362–374

```
366 Объявляет — cst_utterance *u;
367 Объявляет — float dur;
369 Записывает в u значение flite_synth_text(text,voice)
370 Записывает в dur значение flite_process_output(u,outtype,FALSE)
371 Вызывает delete_utterance(u)
373 Возвращает dur
```

<a id="sym-331876"></a>

## flite_phones_to_speech

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/flite.c, строка 376 · function

```
float flite_phones_to_speech(const char * text,cst_voice * voice,const char * outtype)
```

AST · строки 376–388

```
380 Объявляет — cst_utterance *u;
381 Объявляет — float dur;
383 Записывает в u значение flite_synth_phones(text,voice)
384 Записывает в dur значение flite_process_output(u,outtype,FALSE)
385 Вызывает delete_utterance(u)
387 Возвращает dur
```

<a id="sym-331877"></a>

## flite_process_output

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/flite.c, строка 390 · function

```
float flite_process_output(cst_utterance * u,const char * outtype,int append)
```

AST · строки 390–419

```
394 Объявляет — cst_wave *w;
395 Объявляет — float dur;
397 Если (!u)
397   Возвращает 0.0
399 Записывает в w значение utt_wave(u)
401 Записывает в dur значение (float)w->num_samples/(float)w->sample_rate
403 Если (cst_streq(outtype,"play"))
404   Вызывает play_wave(w)
405 Иначе
405   Если (cst_streq(outtype,"stream"))
410   Иначе
410     Если (!cst_streq(outtype,"none"))
412       Если (append)
413         Вызывает cst_wave_append_riff(w,outtype)
414       Иначе
415         Вызывает cst_wave_save_riff(w,outtype)
418 Возвращает dur
```

<a id="sym-331878"></a>

## flite_get_param_int

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/flite.c, строка 421 · function

```
int flite_get_param_int(const cst_features * f,const char * name,int def)
```

Возвращает результат get_param_int с аргументами f,name,def. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 421–424

```
423 Возвращает get_param_int(f,name,def)
```

<a id="sym-331879"></a>

## flite_get_param_float

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/flite.c, строка 425 · function

```
float flite_get_param_float(const cst_features * f,const char * name,float def)
```

Возвращает результат get_param_float с аргументами f,name,def. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 425–428

```
427 Возвращает get_param_float(f,name,def)
```

<a id="sym-331880"></a>

## flite_get_param_string

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/flite.c, строка 429 · function

```
const char * flite_get_param_string(const cst_features * f,const char * name,const char * def)
```

Возвращает результат get_param_string с аргументами f,name,def. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 429–432

```
431 Возвращает get_param_string(f,name,def)
```

<a id="sym-331881"></a>

## flite_get_param_val

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/flite.c, строка 433 · function

```
const cst_val * flite_get_param_val(const cst_features * f,const char * name,cst_val * def)
```

Возвращает результат get_param_val с аргументами f,name,def. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 433–436

```
435 Возвращает get_param_val(f,name,def)
```

<a id="sym-331882"></a>

## flite_feat_set_int

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/flite.c, строка 438 · function

```
void flite_feat_set_int(cst_features * f,const char * name,int v)
```

Передаёт управление feat_set_int с аргументами f,name,v. Сам вызов записан как отдельная инструкция.

AST · строки 438–441

```
440 Вызывает feat_set_int(f,name,v)
```

<a id="sym-331883"></a>

## flite_feat_set_float

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/flite.c, строка 442 · function

```
void flite_feat_set_float(cst_features * f,const char * name,float v)
```

Передаёт управление feat_set_float с аргументами f,name,v. Сам вызов записан как отдельная инструкция.

AST · строки 442–445

```
444 Вызывает feat_set_float(f,name,v)
```

<a id="sym-331884"></a>

## flite_feat_set_string

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/flite.c, строка 446 · function

```
void flite_feat_set_string(cst_features * f,const char * name,const char * v)
```

Передаёт управление feat_set_string с аргументами f,name,v. Сам вызов записан как отдельная инструкция.

AST · строки 446–449

```
448 Вызывает feat_set_string(f,name,v)
```

<a id="sym-331885"></a>

## flite_feat_set

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/flite.c, строка 450 · function

```
void flite_feat_set(cst_features * f,const char * name,const cst_val * v)
```

Передаёт управление feat_set с аргументами f,name,v. Сам вызов записан как отдельная инструкция.

AST · строки 450–453

```
452 Вызывает feat_set(f,name,v)
```

<a id="sym-331886"></a>

## flite_feat_remove

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/flite.c, строка 454 · function

```
int flite_feat_remove(cst_features * f,const char * name)
```

Возвращает результат feat_remove с аргументами f,name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 454–457

```
456 Возвращает feat_remove(f,name)
```

<a id="sym-331887"></a>

## flite_ffeature_string

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/flite.c, строка 459 · function

```
const char * flite_ffeature_string(const cst_item * item,const char * featpath)
```

Возвращает результат ffeature_string с аргументами item,featpath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 459–462

```
461 Возвращает ffeature_string(item,featpath)
```

<a id="sym-331888"></a>

## flite_ffeature_int

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/flite.c, строка 463 · function

```
int flite_ffeature_int(const cst_item * item,const char * featpath)
```

Возвращает результат ffeature_int с аргументами item,featpath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 463–466

```
465 Возвращает ffeature_int(item,featpath)
```

<a id="sym-331889"></a>

## flite_ffeature_float

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/flite.c, строка 467 · function

```
float flite_ffeature_float(const cst_item * item,const char * featpath)
```

Возвращает результат ffeature_float с аргументами item,featpath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 467–470

```
469 Возвращает ffeature_float(item,featpath)
```

<a id="sym-331890"></a>

## flite_ffeature

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/flite.c, строка 471 · function

```
const cst_val * flite_ffeature(const cst_item * item,const char * featpath)
```

Возвращает результат ffeature с аргументами item,featpath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 471–474

```
473 Возвращает ffeature(item,featpath)
```

<a id="sym-331891"></a>

## flite_path_to_item

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/flite.c, строка 476 · function

```
cst_item * flite_path_to_item(const cst_item * item,const char * featpath)
```

Возвращает результат path_to_item с аргументами item,featpath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 476–479

```
478 Возвращает path_to_item(item,featpath)
```

<a id="sym-331892"></a>

## flite_mmap_clunit_voxdata

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/flite.c, строка 481 · function

```
int flite_mmap_clunit_voxdata(const char * voxdir,cst_voice * voice)
```

AST с фрагментами · строки 481–539

```
484 Объявляет — char *path;
485 Объявляет — const char *name;
486 Объявляет — const char *x;
487 Объявляет — int *indexes;
488 Объявляет — cst_filemap *vd;
489 Объявляет — cst_clunit_db *clunit_db;
490 Объявляет — int i;
492 Записывает в name значение get_param_string(voice->features,"name","voice")
493 Записывает в path значение cst_alloc(char,cst_strlen(voxdir)+1+cst_strlen(name)+1+cst_strlen("voxdata")+1)
494 Вызывает cst_sprintf(path,"%s/%s.voxdata",voxdir,name)
496 Записывает в vd значение cst_mmap_file(path)
498 Вызывает flite_feat_set_string(voice->features,"voxdir",path)
499 Вызывает cst_free(path)
501 Если (vd == NULL)
502   Возвращает -1
504 Записывает в x значение (const char *)vd->mem
505 Если (!cst_streq("CMUFLITE",x))
507   Вызывает cst_munmap_file(vd)
508   Возвращает -1
511 Цикл — for (i=9; x[i] &&i<64; i++)
512   Если (x[i] != ' ')
513     Выходит из ближайшего цикла или switch — break;
515 Если (!cst_streq(name,&x[i]))
517   Вызывает cst_munmap_file(vd)
518   Возвращает -1
522 Вызывает flite_feat_set(voice->features,"voxdata",userdata_val(vd))
523 Записывает в indexes значение (int *)&x[64]
525 Записывает в clunit_db значение val_clunit_db(feat_val(voice->features,"clunit_db"))
527 Записывает в clunit_db->sts->resoffs значение (const unsigned int *)&x[64+20]
529 Записывает в clunit_db->sts->frames значение (const unsigned short *)&x[64+20+indexes[0]]
531 Записывает в clunit_db->mcep->frames значение (const unsigned short *)&x[64+20+indexes[0]+indexes[1]]
533 Записывает в clunit_db->sts->residuals значение (const unsigned char *)&x[64+20+indexes[0]+indexes[1]+indexes[2]]
535 Записывает в clunit_db->sts->ressizes значение (const unsigned char *)&x[64+20+indexes[0]+indexes[1]+indexes[2]+indexes[3]]
538 Возвращает 0
```

<a id="sym-331893"></a>

## flite_munmap_clunit_voxdata

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/synth/flite.c, строка 541 · function

```
int flite_munmap_clunit_voxdata(cst_voice * voice)
```

AST · строки 541–565

```
544 Объявляет — cst_filemap *vd;
545 Объявляет — const cst_val *val_vd;
546 Объявляет — const cst_val *val_clunit_database;
547 Объявляет — cst_clunit_db *clunit_db;
549 Записывает в val_vd значение flite_get_param_val(voice->features,"voxdata",NULL)
550 Записывает в val_clunit_database значение flite_get_param_val(voice->features,"clunit_db",NULL)
552 Если (val_vd && val_clunit_database)
554   Записывает в clunit_db значение val_clunit_db(val_clunit_database)
555   Записывает в clunit_db->sts->resoffs значение NULL
556   Записывает в clunit_db->sts->frames значение NULL
557   Записывает в clunit_db->mcep->frames значение NULL
558   Записывает в clunit_db->sts->residuals значение NULL
559   Записывает в clunit_db->sts->ressizes значение NULL
560   Записывает в vd значение (cst_filemap *)val_userdata(val_vd)
561   Вызывает cst_munmap_file(vd)
564 Возвращает 0
```

<a id="sym-331894"></a>

## cst_safe_alloc

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_alloc.c, строка 69 · function

```
void * cst_safe_alloc(int size)
```

AST · строки 69–119

```
72 Объявляет — void *p = NULL;
73 Если (size < 0)
75   Вызывает cst_errmsg("alloc: asked for negative size %d\n", size)
76   Вызывает cst_error()
78 Иначе
78   Если (size == 0)
79     Операция — size++
81 Ветка препроцессора — #ifdef CST_DEBUG_MALLOC
82   Если (size > cst_alloc_imax)
84     Записывает в cst_alloc_imax значение size
86   Обновляет cst_allocated операцией += с size
87   Обновляет cst_alloc_out операцией += с size
88   Обновляет size операцией += с 2 * sizeof(int)
91 Ветка препроцессора — #ifdef UNDER_CE
92   Записывает в p значение (void *)LocalAlloc(LPTR, size)
93   Ветка препроцессора — #else
94     Записывает в p значение (void *)calloc(size,1)
97 Ветка препроцессора — #ifdef CST_DEBUG_MALLOC
98   Ветка препроцессора — #ifdef CST_DEBUG_MALLOC_TRACE
99     Если (cst_alloc_num_calls == cst_alloc_ckpt)
100       Вызывает cst_dbgmsg("cst_malloc: %d\n", cst_alloc_ckpt)
101     Записывает в cst_alloc_cunks[cst_alloc_num_calls] значение p
103   Операция — cst_alloc_num_calls++
104   Записывает в *(int *)p значение 1314
105   Записывает в p значение (int *)p + 1
106   Записывает в *(int *)p значение size - (2 * sizeof(int))
107   Если ((cst_allocated - cst_freed) > cst_alloc_max)
108     Записывает в cst_alloc_max значение cst_allocated - cst_freed
109   Записывает в p значение (int *)p + 1
112 Если (p == NULL)
114   Вызывает cst_errmsg("alloc: can't alloc %d bytes\n", size)
115   Вызывает cst_error()
118 Возвращает p
```

<a id="sym-331895"></a>

## cst_safe_calloc

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_alloc.c, строка 121 · function

```
void * cst_safe_calloc(int size)
```

Возвращает результат cst_safe_alloc с аргументами size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–124

```
123 Возвращает cst_safe_alloc(size)
```

<a id="sym-331896"></a>

## cst_safe_realloc

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_alloc.c, строка 126 · function

```
void * cst_safe_realloc(void * p,int size)
```

AST с фрагментами · строки 126–154

```
128 Объявляет — void *np=0;
130 Ветка препроцессора — #ifdef CST_DEBUG_MALLOC
131   Вызывает cst_free(p)
132   Возвращает cst_safe_alloc(size)
135 Если (size == 0)
136   Операция — size++
138 Если (p == NULL)
139   Записывает в np значение cst_safe_alloc(size)
140 Фрагмент с неоднозначным синтаксисом — else
141 Ветка препроцессора — #ifdef UNDER_CE
142   Записывает в np значение LocalReAlloc((HLOCAL)p, size, LMEM_MOVEABLE|LMEM_ZEROINIT)
143   Ветка препроцессора — #else
144     Записывает в np значение realloc(p,size)
147 Если (np == NULL)
149   Вызывает cst_errmsg("CST_REALLOC failed for %d bytes\n",size)
150   Вызывает cst_error()
153 Возвращает np
```

<a id="sym-331897"></a>

## cst_free

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_alloc.c, строка 156 · function

```
void cst_free(void * p)
```

AST · строки 156–189

```
158 Если (p != NULL)
160   Ветка препроцессора — #ifdef CST_DEBUG_MALLOC
161     Если (*((int *)p - 2) != 1314)
163       Вызывает cst_dbgmsg("CST_MALLOC_DEBUG freeing non-malloc memory\n")
164       Завершает вызов без значения
166     Если (*((int *)p - 1) <= 0)
168       Вызывает cst_dbgmsg("CST_MALLOC_DEBUG re-freeing memory\n")
169       Завершает вызов без значения
171     Обновляет cst_freed операцией += с *((int *)p - 1)
172     Обновляет cst_alloc_out операцией -= с *((int *)p - 1)
173     Записывает в *((int *)p - 1) значение 0
174     Записывает в p значение (int *)p - 2
176   Ветка препроцессора — #ifndef CST_DEBUG_MALLOC_TRACE
177     Ветка препроцессора — #ifdef UNDER_CE
178       Если (LocalFree(p) != NULL)
180         Вызывает cst_errmsg("LocalFree(%p) failed with code %x\n", p, GetLastError())
182         Вызывает cst_error()
184       Ветка препроцессора — #else
185         Вызывает free(p)
```

<a id="sym-331898"></a>

## cst_find_unfreed

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_alloc.c, строка 195 · function

```
void cst_find_unfreed()
```

AST · строки 195–213

```
197 Объявляет — int i, t;
200 Цикл — for (i = 0, t = 0; i < NUM_CHUNKS && i < cst_alloc_num_calls && cst_alloc_cunks[i]; i++)
206   Если (((int *)cst_alloc_cunks[i])[1] != 0)
208     Вызывает cst_dbgmsg("unfreed at %d\n", i)
209     Операция — t++
212 Вызывает cst_dbgmsg("total unfreed %d\n", t)
```

<a id="sym-331899"></a>

## cst_alloc_debug_summary

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_alloc.c, строка 215 · function

```
void cst_alloc_debug_summary()
```

AST · строки 215–221

```
217 Вызывает cst_find_unfreed()
218 Вызывает printf("allocated %d freed %d max %d imax %d calls %d out %d\n", cst_allocated, cst_freed, cst_alloc_max, cst_alloc_imax, cst_alloc_num_calls, cst_alloc_out)
```

<a id="sym-331900"></a>

## new_alloc_context

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_alloc.c, строка 225 · function

```
cst_alloc_context new_alloc_context(int size)
```

AST · строки 225–231

```
227 Объявляет — HANDLE h;
229 Записывает в h значение HeapCreate(0, size, 0)
230 Возвращает (cst_alloc_context) h
```

<a id="sym-331901"></a>

## delete_alloc_context

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_alloc.c, строка 233 · function

```
void delete_alloc_context(cst_alloc_context ctx)
```

AST · строки 233–239

```
235 Объявляет — HANDLE h;
237 Записывает в h значение (HANDLE)ctx
238 Вызывает HeapDestroy(h)
```

<a id="sym-331902"></a>

## cst_local_alloc

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_alloc.c, строка 241 · function

```
void * cst_local_alloc(cst_alloc_context ctx,int size)
```

AST · строки 241–250

```
243 Объявляет — HANDLE h;
245 Записывает в h значение (HANDLE)ctx
246 Если (h)
247   Возвращает HeapAlloc(h, HEAP_ZERO_MEMORY, size)
248 Иначе
249   Возвращает LocalAlloc(LPTR, size)
```

<a id="sym-331903"></a>

## cst_local_free

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_alloc.c, строка 252 · function

```
void cst_local_free(cst_alloc_context ctx,void * p)
```

AST · строки 252–261

```
254 Объявляет — HANDLE h;
256 Записывает в h значение (HANDLE)ctx
257 Если (h)
258   Вызывает HeapFree(h, 0, p)
259 Иначе
260   Вызывает LocalFree(p)
```

<a id="sym-331904"></a>

## parse_description

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_args.c, строка 43 · prototype

```
void parse_description(const char * description,cst_features * f)
```

[Разбор связанной реализации](symbols-0332.md#sym-331908)

<a id="sym-331905"></a>

## parse_usage

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_args.c, строка 44 · prototype

```
void parse_usage(const char * progname,const char * s1,const char * s2,const char * description)
```

[Разбор связанной реализации](symbols-0332.md#sym-331907)

<a id="sym-331906"></a>

## cst_args

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_args.c, строка 48 · function

```
cst_val * cst_args(char ** argv,int argc,const char * description,cst_features * args)
```

AST · строки 48–101

```
53 Объявляет — cst_features *op_types = new_features();
54 Объявляет — cst_val *files = NULL;
55 Объявляет — int i;
56 Объявляет — const char *type;
58 Вызывает parse_description(description,op_types)
60 Цикл — for (i=1; i<argc; i++)
62   Если (argv[i][0] == '-')
64     Если ((!feat_present(op_types,argv[i])) || (cst_streq("-h",argv[i])) || (cst_streq("-?",argv[i])) || (cst_streq("--help",argv[i])) || (cst_streq("-help",argv[i])))
69       Вызывает parse_usage(argv[0],"","",description)
70     Иначе
72       Записывает в type значение feat_string(op_types,argv[i])
73       Если (cst_streq("<binary>",type))
74         Вызывает feat_set_string(args,argv[i],"true")
75       Иначе
77         Если (i+1 == argc)
78           Вызывает parse_usage(argv[0], "missing argument for ",argv[i], description)
81         Если (cst_streq("<int>",type))
82           Вызывает feat_set_int(args,argv[i],atoi(argv[i+1]))
83         Иначе
83           Если (cst_streq("<float>",type))
84             Вызывает feat_set_float(args,argv[i],atof(argv[i+1]))
85           Иначе
85             Если (cst_streq("<string>",type))
86               Вызывает feat_set_string(args,argv[i],argv[i+1])
87             Иначе
88               Вызывает parse_usage(argv[0], "unknown arg type ",type, description)
91         Операция — i++
95   Иначе
96     Записывает в files значение cons_val(string_val(argv[i]),files)
98 Вызывает delete_features(op_types)
100 Возвращает val_reverse(files)
```

<a id="sym-331907"></a>

## parse_usage

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_args.c, строка 103 · function

```
void parse_usage(const char * progname,const char * s1,const char * s2,const char * description)
```

AST · строки 103–110

```
107 Вызывает cst_errmsg("%s: %s %s\n", progname,s1,s2)
108 Вызывает cst_errmsg("%s\n",description)
109 Вызывает exit(0)
```

<a id="sym-331908"></a>

## parse_description

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_args.c, строка 112 · function

```
void parse_description(const char * description,cst_features * f)
```

AST · строки 112–142

```
115 Объявляет — cst_tokenstream *ts;
116 Объявляет — const char *arg;
117 Объявляет — char *op;
118 Объявляет — const char *xop;
120 Записывает в ts значение ts_open_string(description, " \t\r\n", /* whitespace */ "{}[]|", /* singlecharsymbols */ "", /* prepunctuation */ "")
125 Цикл с условием — while (!ts_eof(ts))
127   Записывает в op значение cst_strdup(ts_get(ts))
128   Если ((op[0] == '-') && (cst_strchr(ts->whitespace,'\n') != 0))
130     Записывает в xop значение feat_own_string(f,op)
131     Записывает в arg значение ts_get(ts)
132     Если (arg[0] == '<')
133       Вызывает feat_set_string(f,xop,arg)
134     Иначе
135       Вызывает feat_set_string(f,xop,"<binary>")
137   Вызывает cst_free(op)
140 Вызывает ts_close(ts)
```

<a id="sym-331909"></a>

## swap_bytes_short

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_endian.c, строка 46 · function

```
void swap_bytes_short(short * b,int n)
```

AST · строки 46–52

```
48 Объявляет — int i;
50 Цикл — for (i=0; i<n; i++)
51   Записывает в b[i] значение SWAPSHORT(b[i])
```

<a id="sym-331910"></a>

## swapdouble

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_endian.c, строка 54 · function

```
void swapdouble(double * dbl)
```

AST · строки 54–62

```
57 Объявляет — int t;
58 Объявляет — int *dd = (int *)dbl;
59 Записывает в t значение SWAPINT(dd[0])
60 Записывает в dd[0] значение SWAPINT(dd[1])
61 Записывает в dd[1] значение t
```

<a id="sym-331911"></a>

## swapfloat

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_endian.c, строка 64 · function

```
void swapfloat(float * flt)
```

AST · строки 64–69

```
67 Объявляет — int *ff = (int *)flt;
68 Записывает в ff[0] значение SWAPINT(ff[0])
```

<a id="sym-331912"></a>

## cst_errmsg

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_error.c, строка 51 · function

```
int cst_errmsg(const char * fmt,...)
```

AST · строки 51–72

```
53 Ветка препроцессора — #ifdef DEBUG
54   Объявляет — wchar_t wmsg[256];
55   Объявляет — wchar_t *wfmt;
56   Объявляет — size_t len;
57   Объявляет — va_list args;
59   Записывает в len значение mbstowcs(NULL,fmt,0) + 1
60   Записывает в wfmt значение cst_alloc(wchar_t,len)
61   Вызывает mbstowcs(wfmt,fmt,len)
63   Вызывает va_start(args,fmt)
64   Вызывает _vsnwprintf(wmsg,256,wfmt,args)
65   Вызывает va_end(args)
67   Записывает в wmsg[255] значение L'\0'
68   Вызывает cst_free(wfmt)
69   Вызывает MessageBoxW(0,wmsg,L"Error",0)
71 Возвращает 0
```

<a id="sym-331913"></a>

## cst_errmsg

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_error.c, строка 82 · function

```
int cst_errmsg(const char * fmt,...)
```

AST · строки 82–91

```
84 Объявляет — va_list args;
85 Объявляет — int count;
87 Вызывает va_start(args,fmt)
88 Записывает в count значение cst_vsprintf(cst_error_msg,fmt,args)
89 Вызывает va_end(args)
90 Возвращает 0
```

<a id="sym-331914"></a>

## cst_errmsg

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_error.c, строка 98 · function

```
int cst_errmsg(const char * fmt,...)
```

AST · строки 98–108

```
100 Объявляет — va_list args;
101 Объявляет — int rv;
103 Вызывает va_start(args, fmt)
104 Записывает в rv значение vfprintf(stderr, fmt, args)
105 Вызывает va_end(args)
107 Возвращает rv
```

<a id="sym-331915"></a>

## CST_VAL_REGISTER_TYPE

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_features.c, строка 44 · function

```
CST_VAL_REGISTER_TYPE(features,cst_features)
```

Границы Ctags · строки 44–60

```
49 Объявляет — cst_featvalpair *n;
51 Если (f == NULL)
52   Возвращает NULL
53 Иначе
55   Цикл — for (n=f->head; n; n=n->next)
56     Если (cst_streq(name,n->name))
57       Возвращает n
58   Возвращает NULL
```

<a id="sym-331916"></a>

## new_features

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_features.c, строка 62 · function

```
cst_features * new_features(void)
```

AST · строки 62–70

```
64 Объявляет — cst_features *f;
66 Записывает в f значение cst_alloc(cst_features,1)
67 Записывает в f->head значение NULL
68 Записывает в f->ctx значение NULL
69 Возвращает f
```

<a id="sym-331917"></a>

## new_features_local

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_features.c, строка 72 · function

```
cst_features * new_features_local(cst_alloc_context ctx)
```

AST · строки 72–80

```
74 Объявляет — cst_features *f;
76 Записывает в f значение (cst_features *)cst_local_alloc(ctx, sizeof(*f))
77 Записывает в f->head значение NULL
78 Записывает в f->ctx значение ctx
79 Возвращает f
```

<a id="sym-331918"></a>

## delete_features

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_features.c, строка 82 · function

```
void delete_features(cst_features * f)
```

AST · строки 82–97

```
84 Объявляет — cst_featvalpair *n, *np;
86 Если (f)
88   Цикл — for (n=f->head; n; n=np)
90     Записывает в np значение n->next
91     Вызывает delete_val(n->val)
92     Вызывает cst_local_free(f->ctx,n)
94   Вызывает delete_val(f->owned_strings)
95   Вызывает cst_local_free(f->ctx,f)
```

<a id="sym-331919"></a>

## feat_present

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_features.c, строка 99 · function

```
int feat_present(const cst_features * f,const char * name)
```

AST · строки 99–107

```
101 Если (feat_find_featpair(f,name) != NULL)
102   Возвращает 1
103 Иначе
103   Если (f && f->linked)
104     Возвращает feat_present(f->linked,name)
105   Иначе
106     Возвращает 0
```

<a id="sym-331920"></a>

## feat_length

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_features.c, строка 109 · function

```
int feat_length(const cst_features * f)
```

AST · строки 109–117

```
111 Объявляет — int i=0;
112 Объявляет — cst_featvalpair *p;
113 Если (f)
114   Цикл — for (i=0,p=f->head; p; p=p->next)
115     Операция — i++
116 Возвращает i
```

<a id="sym-331921"></a>

## feat_remove

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_features.c, строка 119 · function

```
int feat_remove(cst_features * f,const char * name)
```

AST · строки 119–143

```
121 Объявляет — cst_featvalpair *n,*p,*np;
123 Если (f == NULL)
124   Возвращает FALSE
125 Иначе
127   Цикл — for (p=NULL,n=f->head; n; p=n,n=np)
129     Записывает в np значение n->next
130     Если (cst_streq(name,n->name))
132       Если (p == 0)
133         Записывает в f->head значение np
134       Иначе
135         Записывает в p->next значение np
136       Вызывает delete_val(n->val)
137       Вызывает cst_local_free(f->ctx,n)
138       Возвращает TRUE
141   Возвращает FALSE
```

<a id="sym-331922"></a>

## feat_int

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_features.c, строка 145 · function

```
int feat_int(const cst_features * f,const char * name)
```

AST · строки 145–148

```
147 Возвращает val_int(feat_val(f,name))
```

<a id="sym-331923"></a>

## feat_float

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_features.c, строка 150 · function

```
float feat_float(const cst_features * f,const char * name)
```

AST · строки 150–153

```
152 Возвращает val_float(feat_val(f,name))
```

<a id="sym-331924"></a>

## feat_string

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_features.c, строка 155 · function

```
const char * feat_string(const cst_features * f,const char * name)
```

AST · строки 155–158

```
157 Возвращает val_string(feat_val(f,name))
```

<a id="sym-331925"></a>

## feat_val

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_features.c, строка 160 · function

```
const cst_val * feat_val(const cst_features * f,const char * name)
```

AST · строки 160–177

```
162 Объявляет — cst_featvalpair *n;
163 Записывает в n значение feat_find_featpair(f,name)
165 Если (n == NULL)
167   Если (f && f->linked)
170     Возвращает feat_val(f->linked,name)
172   Иначе
173     Возвращает NULL
175 Иначе
176   Возвращает n->val
```

<a id="sym-331926"></a>

## get_param_int

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_features.c, строка 179 · function

```
int get_param_int(const cst_features * f,const char * name,int def)
```

AST · строки 179–188

```
181 Объявляет — const cst_val *v;
183 Записывает в v значение feat_val(f,name)
184 Если (v != NULL)
185   Возвращает val_int(v)
186 Иначе
187   Возвращает def
```

<a id="sym-331927"></a>

## get_param_float

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_features.c, строка 190 · function

```
float get_param_float(const cst_features * f,const char * name,float def)
```

AST · строки 190–199

```
192 Объявляет — const cst_val *v;
194 Записывает в v значение feat_val(f,name)
195 Если (v != NULL)
196   Возвращает val_float(v)
197 Иначе
198   Возвращает def
```

<a id="sym-331928"></a>

## get_param_string

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_features.c, строка 200 · function

```
const char * get_param_string(const cst_features * f,const char * name,const char * def)
```

AST · строки 200–209

```
202 Объявляет — const cst_val *v;
204 Записывает в v значение feat_val(f,name)
205 Если (v != NULL)
206   Возвращает val_string(v)
207 Иначе
208   Возвращает def
```

<a id="sym-331929"></a>

## get_param_val

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_features.c, строка 211 · function

```
const cst_val * get_param_val(const cst_features * f,const char * name,cst_val * def)
```

AST · строки 211–220

```
213 Объявляет — const cst_val *v;
215 Записывает в v значение feat_val(f,name)
216 Если (v != NULL)
217   Возвращает v
218 Иначе
219   Возвращает def
```

<a id="sym-331930"></a>

## feat_set_int

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_features.c, строка 222 · function

```
void feat_set_int(cst_features * f,const char * name,int v)
```

AST · строки 222–225

```
224 Вызывает feat_set(f,name,int_val(v))
```

<a id="sym-331931"></a>

## feat_set_float

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_features.c, строка 227 · function

```
void feat_set_float(cst_features * f,const char * name,float v)
```

AST · строки 227–230

```
229 Вызывает feat_set(f,name,float_val(v))
```

<a id="sym-331932"></a>

## feat_set_string

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_features.c, строка 232 · function

```
void feat_set_string(cst_features * f,const char * name,const char * v)
```

AST · строки 232–235

```
234 Вызывает feat_set(f,name,string_val(v))
```

<a id="sym-331933"></a>

## feat_set

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_features.c, строка 237 · function

```
void feat_set(cst_features * f,const char * name,const cst_val * val)
```

AST · строки 237–261

```
239 Объявляет — cst_featvalpair *n;
240 Записывает в n значение feat_find_featpair(f,name)
242 Если (val == NULL)
244   Вызывает cst_errmsg("cst_features: trying to set a NULL val for feature \"%s\"\n", name)
247 Иначе
247   Если (n == NULL)
249     Объявляет — cst_featvalpair *p;
250     Записывает в p значение (cst_featvalpair *)cst_local_alloc(f->ctx, sizeof(*p))
251     Записывает в p->next значение f->head
252     Записывает в p->name значение name
253     Записывает в p->val значение val_inc_refcount(val)
254     Записывает в f->head значение p
256   Иначе
258     Вызывает delete_val(n->val)
259     Записывает в n->val значение val_inc_refcount(val)
```

<a id="sym-331934"></a>

## feat_copy_into

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_features.c, строка 263 · function

```
int feat_copy_into(const cst_features * from,cst_features * to)
```

AST · строки 263–273

```
266 Объявляет — cst_featvalpair *p;
267 Объявляет — int i;
269 Цикл — for (i=0,p=from->head; p; p=p->next,i++)
270   Вызывает feat_set(to,p->name,p->val)
272 Возвращает i
```

<a id="sym-331935"></a>

## feat_link_into

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_features.c, строка 275 · function

```
int feat_link_into(const cst_features * from,cst_features * to)
```

AST · строки 275–281

```
279 Записывает в to->linked значение from
280 Возвращает 1
```

<a id="sym-331936"></a>

## feat_own_string

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_features.c, строка 283 · function

```
const char * feat_own_string(cst_features * f,const char * n)
```

AST · строки 283–287

```
285 Записывает в f->owned_strings значение cons_val(string_val(n),f->owned_strings)
286 Возвращает val_string(val_car(f->owned_strings))
```

<a id="sym-331937"></a>

## cst_feat_print

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_features.c, строка 289 · function

```
int cst_feat_print(cst_file fd,const cst_features * f)
```

AST · строки 289–301

```
291 Объявляет — cst_featvalpair *p;
293 Цикл — for (p=f->head; p; p=p->next)
295   Вызывает cst_fprintf(fd, "%s ",p->name)
296   Вызывает val_print(fd,p->val)
297   Вызывает cst_fprintf(fd,"\n")
300 Возвращает 0
```

<a id="sym-331938"></a>

## cst_fopen

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_file_palmos.c, строка 55 · function

```
cst_file cst_fopen(const char * path,int mode)
```

AST · строки 55–71

```
58 Если ((mode & CST_OPEN_WRITE) && (mode & CST_OPEN_READ))
59   Возвращает FileOpen(0, path, 0, 0, fileModeReadWrite, NULL)
60 Иначе
60   Если ((mode & CST_OPEN_APPEND) && (mode & CST_OPEN_READ))
61     Возвращает FileOpen(0, path, 0, 0, fileModeAppend | fileModeReadWrite, NULL)
63   Иначе
63     Если (mode & CST_OPEN_WRITE)
64       Возвращает FileOpen(0, path, 0, 0, fileModeReadWrite, NULL)
65     Иначе
65       Если (mode & CST_OPEN_APPEND)
66         Возвращает FileOpen(0, path, 0, 0, fileModeAppend, NULL)
67       Иначе
67         Если (mode & CST_OPEN_READ)
68           Возвращает FileOpen(0, path, 0, 0, fileModeReadOnly, NULL)
69         Иначе
70           Возвращает FileOpen(0, path, 0, 0, fileModeReadOnly, NULL)
```

<a id="sym-331939"></a>

## cst_fwrite

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_file_palmos.c, строка 73 · function

```
long cst_fwrite(cst_file fh,const void * buf,long size,long count)
```

Возвращает результат FileWrite с аргументами fh, buf, size, count, NULL. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–76

```
75 Возвращает FileWrite(fh, buf, size, count, NULL)
```

<a id="sym-331940"></a>

## cst_fread

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_file_palmos.c, строка 78 · function

```
long cst_fread(cst_file fh,void * buf,long size,long count)
```

Возвращает результат FileRead с аргументами fh,buf,size,count,NULL. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–81

```
80 Возвращает FileRead(fh,buf,size,count,NULL)
```

<a id="sym-331941"></a>

## cst_filesize

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_file_palmos.c, строка 83 · function

```
long cst_filesize(cst_file fh)
```

AST · строки 83–90

```
85 Объявляет — long epos=0;
87 Вызывает FileTell(fh,&epos,NULL)
89 Возвращает epos
```

<a id="sym-331942"></a>

## cst_fgetc

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_file_palmos.c, строка 92 · function

```
int cst_fgetc(cst_file fh)
```

Возвращает результат fgetc с аргументами fh. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–95

```
94 Возвращает fgetc(fh)
```

<a id="sym-331943"></a>

## cst_ftell

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_file_palmos.c, строка 97 · function

```
long cst_ftell(cst_file fh)
```

Возвращает результат FileTell с аргументами fh,NULL,NULL. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–100

```
99 Возвращает FileTell(fh,NULL,NULL)
```

<a id="sym-331944"></a>

## cst_fseek

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_file_palmos.c, строка 102 · function

```
long cst_fseek(cst_file fh,long pos,int whence)
```

AST · строки 102–114

```
104 Объявляет — FileOriginEnum w = fileOriginBeginning;
106 Если (whence == CST_SEEK_ABSOLUTE)
107   Записывает в w значение fileOriginBeginning
108 Иначе
108   Если (whence == CST_SEEK_RELATIVE)
109     Записывает в w значение fileOriginCurrent
110   Иначе
110     Если (whence == CST_SEEK_ENDREL)
111       Записывает в w значение fileOriginEnd
113 Возвращает FileSeek(fh, pos, w)
```

<a id="sym-331945"></a>

## cst_fclose

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_file_palmos.c, строка 116 · function

```
int cst_fclose(cst_file fh)
```

Возвращает результат FileClose с аргументами fh. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–119

```
118 Возвращает FileClose(fh)
```

<a id="sym-331946"></a>

## po_itoa

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_file_palmos.c, строка 121 · function

```
int po_itoa(char * s,int i,const char * modifier)
```

AST · строки 121–149

```
123 Объявляет — char n[20];
124 Объявляет — int ni, si;
125 Объявляет — int q;
130 Если (i == 0)
132   Записывает в n[0] значение '0'
133   Записывает в ni значение 1
135 Иначе
136   Цикл — for (ni=0,q=(i < 0 ? -i : i); q > 0; q/=10,ni++)
137     Записывает в n[ni] значение q%10 + '0'
138 Если (i < 0)
140   Записывает в n[ni] значение '-'
141   Операция — ni++
145 Цикл — for (si=0; ni>0; si++,ni--)
146   Записывает в s[si] значение n[ni-1]
148 Возвращает si
```

<a id="sym-331947"></a>

## po_ftoa

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_file_palmos.c, строка 151 · function

```
int po_ftoa(char * s,float f,const char * modifier)
```

AST · строки 151–208

```
153 Объявляет — char n[20];
154 Объявляет — char p[20];
155 Объявляет — int ni, si, pi;
156 Объявляет — int q,i,d;
157 Объявляет — float pp;
162 Если (f == 0.0)
164   Записывает в n[0] значение '0'
165   Записывает в n[1] значение '.'
166   Записывает в n[2] значение '0'
167   Записывает в ni значение 3
168   Записывает в p[0] значение '\0'
170 Иначе
173   Записывает в i значение (f < 0 ? (int)-f : (int)f)
174   Цикл — for (ni=0,q=i; q > 0; q/=10,ni++)
175     Записывает в n[ni] значение q%10 + '0'
177   Записывает в p[0] значение '.'
179   Записывает в pp значение (f < 0 ? -f : f) - (float)i
180   Если (pp == 0)
182     Записывает в p[1] значение '0'
182     Записывает в pi значение 2
184   Иначе
185     Цикл — for (pi=1,pp*=10.0; (pp > 0) && (pi < 4); pp*=10.0,pi++)
187       Записывает в d значение (int)pp
188       Записывает в p[pi] значение d + '0'
189       Обновляет pp операцией -= с d
191   Записывает в p[pi] значение '\0'
195 Если (f < 0)
197   Записывает в n[ni] значение '-'
198   Операция — ni++
202 Цикл — for (si=0; ni>0; si++,ni--)
203   Записывает в s[si] значение n[ni-1]
204 Цикл — for (pi=0; p[pi]; si++,pi++)
205   Записывает в s[si] значение p[pi]
207 Возвращает si
```

<a id="sym-331948"></a>

## cst_vsprintf

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_file_palmos.c, строка 210 · function

```
int cst_vsprintf(char * s,const char * fmt,va_list args)
```

AST с фрагментами · строки 210–283

```
213 Объявляет — int sp=0,fp=0;
214 Объявляет — char *sa;
215 Объявляет — char ca;
216 Объявляет — int ia;
217 Объявляет — float fa;
219 Цикл — for (sp=0,fp=0; fmt[fp]; fp++)
221   Если (fmt[fp] == '%')
223     Если (fmt[fp+1] == '%')
225       Записывает в s[sp] значение '%'
226       Операция — sp++
226       Операция — fp++
228     Иначе
228       Если (fmt[fp+1] == 's')
230         Записывает в sa значение va_arg(args, char *)
231         Вызывает memmove(s+sp,sa,cst_strlen(sa))
232         Обновляет sp операцией += с cst_strlen(sa)
232         Операция — fp++
234       Иначе
234         Если (fmt[fp+1] == '.')
236           Если (fmt[fp+2] == '*')
238             Записывает в ia значение va_arg(args, int)
239             Записывает в sa значение va_arg(args, char *)
240             Вызывает memmove(s+sp,sa,ia)
241             Обновляет sp операцией += с ia
241             Обновляет fp операцией += с 3
243           Иначе
245             Обновляет fp операцией += с 2
246             Цикл с условием — while ((strchr("0123456789",fmt[fp]) != 0) && fmt[fp])
248               Операция — fp++
249             Записывает в sa значение va_arg(args, char *)
250             Вызывает memmove(s+sp,sa,cst_strlen(sa))
251             Обновляет sp операцией += с cst_strlen(sa)
254         Иначе
254           Если (fmt[fp+1] == 'c')
256             Записывает в ca значение (unsigned char)va_arg(args, unsigned int)
257             Записывает в s[sp] значение ca
258             Операция — sp++
258             Операция — fp++
260           Иначе
260             Если (fmt[fp+1] == 'd')
262               Записывает в ia значение va_arg(args, int)
263               Обновляет sp операцией += с po_itoa(s+sp,ia,"")
264               Операция — fp++
266             Иначе
266               Если (fmt[fp+1] == 'f')
268                 Записывает в fa значение (float)va_arg(args, double)
269                 Обновляет sp операцией += с po_ftoa(s+sp,fa,"")
270                 Операция — fp++
273   Иначе
275     Записывает в s[sp] значение fmt[fp]
276     Операция — sp++
279 Вызывает va_end(args)
280 Записывает в s[sp] значение '\0'
282 Возвращает sp
```

<a id="sym-331949"></a>

## cst_fprintf

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_file_palmos.c, строка 285 · function

```
int cst_fprintf(cst_file fh,char * fmt,...)
```

AST · строки 285–295

```
287 Объявляет — va_list args;
288 Объявляет — char outbuf[512];
289 Объявляет — int count;
291 Вызывает va_start(args,fmt)
292 Записывает в count значение cst_vsprintf(outbuf,fmt,args)
293 Вызывает va_end(args)
294 Возвращает cst_fwrite(fh,outbuf,1,count)
```

<a id="sym-331950"></a>

## cst_sprintf

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_file_palmos.c, строка 297 · function

```
int cst_sprintf(char * s,const char * fmt,...)
```

AST · строки 297–307

```
299 Объявляет — va_list args;
300 Объявляет — int count;
302 Вызывает va_start(args,fmt)
303 Записывает в count значение cst_vsprintf(s,fmt,args)
304 Вызывает va_end(args)
306 Возвращает count
```

<a id="sym-331951"></a>

## cst_fopen

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_file_stdio.c, строка 48 · function

```
cst_file cst_fopen(const char * path,int mode)
```

AST · строки 48–72

```
50 Объявляет — char cmode[4];
52 Если (cst_urlp(path))
53   Возвращает cst_url_open(path)
54 Иначе
54   Если ((mode & CST_OPEN_WRITE) && (mode & CST_OPEN_READ))
55     Вызывает strcpy(cmode, "r+")
56   Иначе
56     Если ((mode & CST_OPEN_APPEND) && (mode & CST_OPEN_READ))
57       Вызывает strcpy(cmode, "a+")
58     Иначе
58       Если (mode & CST_OPEN_WRITE)
59         Вызывает strcpy(cmode, "w")
60       Иначе
60         Если (mode & CST_OPEN_APPEND)
61           Вызывает strcpy(cmode, "a")
62         Иначе
62           Если (mode & CST_OPEN_READ)
63             Вызывает strcpy(cmode, "r")
69 Вызывает strcat(cmode, "b")
71 Возвращает fopen(path, cmode)
```

<a id="sym-331952"></a>

## cst_fwrite

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_file_stdio.c, строка 74 · function

```
long cst_fwrite(cst_file fh,const void * buf,long size,long count)
```

Возвращает результат fwrite с аргументами buf, size, count, fh. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–77

```
76 Возвращает fwrite(buf, size, count, fh)
```

<a id="sym-331953"></a>

## cst_fread

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_file_stdio.c, строка 79 · function

```
long cst_fread(cst_file fh,void * buf,long size,long count)
```

Возвращает результат fread с аргументами buf, size, count, fh. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–82

```
81 Возвращает fread(buf, size, count, fh)
```

<a id="sym-331954"></a>

## cst_filesize

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_file_stdio.c, строка 84 · function

```
long cst_filesize(cst_file fh)
```

AST · строки 84–95

```
87 Объявляет — long pos, epos;
89 Записывает в pos значение ftell(fh)
90 Вызывает fseek(fh, 0, SEEK_END)
91 Записывает в epos значение ftell(fh)
92 Вызывает fseek(fh, pos, SEEK_SET)
94 Возвращает epos
```

<a id="sym-331955"></a>

## cst_fgetc

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_file_stdio.c, строка 97 · function

```
int cst_fgetc(cst_file fh)
```

Возвращает результат fgetc с аргументами fh. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–100

```
99 Возвращает fgetc(fh)
```

<a id="sym-331956"></a>

## cst_ftell

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_file_stdio.c, строка 102 · function

```
long cst_ftell(cst_file fh)
```

Возвращает результат ftell с аргументами fh. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–105

```
104 Возвращает ftell(fh)
```

<a id="sym-331957"></a>

## cst_fseek

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_file_stdio.c, строка 107 · function

```
long cst_fseek(cst_file fh,long pos,int whence)
```

AST · строки 107–121

```
109 Объявляет — int w = 0;
111 Если (whence == CST_SEEK_ABSOLUTE)
112   Записывает в w значение SEEK_SET
113 Иначе
113   Если (whence == CST_SEEK_RELATIVE)
114     Записывает в w значение SEEK_CUR
115   Иначе
115     Если (whence == CST_SEEK_ENDREL)
116       Записывает в w значение SEEK_END
118 Вызывает fseek(fh, pos, w)
120 Возвращает ftell(fh)
```

<a id="sym-331958"></a>

## cst_fprintf

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_file_stdio.c, строка 123 · function

```
int cst_fprintf(cst_file fh,const char * fmt,...)
```

AST · строки 123–133

```
125 Объявляет — va_list args;
126 Объявляет — int rv;
128 Вызывает va_start(args, fmt)
129 Записывает в rv значение vfprintf(fh, fmt, args)
130 Вызывает va_end(args)
132 Возвращает rv
```

<a id="sym-331959"></a>

## cst_sprintf

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_file_stdio.c, строка 135 · function

```
int cst_sprintf(char * s,const char * fmt,...)
```

AST · строки 135–145

```
137 Объявляет — va_list args;
138 Объявляет — int rv;
140 Вызывает va_start(args, fmt)
141 Записывает в rv значение vsprintf(s, fmt, args)
142 Вызывает va_end(args)
144 Возвращает rv
```

<a id="sym-331960"></a>

## cst_fclose

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_file_stdio.c, строка 147 · function

```
int cst_fclose(cst_file fh)
```

Возвращает результат fclose с аргументами fh. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 147–150

```
149 Возвращает fclose(fh)
```

<a id="sym-331961"></a>

## cst_fopen

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_file_wince.c, строка 52 · function

```
cst_file cst_fopen(const char * path,int mode)
```

AST · строки 52–99

```
54 Объявляет — size_t count = mbstowcs(NULL,path,0)+1;
55 Объявляет — wchar_t *wpath = cst_alloc(wchar_t,count);
56 Объявляет — cst_file fh;
57 Объявляет — long access = GENERIC_READ|GENERIC_WRITE;
58 Объявляет — long creation = OPEN_ALWAYS;
60 Если (((mode & CST_OPEN_READ) && (mode & CST_OPEN_WRITE)) || ((mode & CST_OPEN_READ) && (mode & CST_OPEN_APPEND)))
63   Записывает в access значение GENERIC_READ|GENERIC_WRITE
64   Записывает в creation значение OPEN_ALWAYS
66 Иначе
66   Если (mode & CST_OPEN_READ)
68     Записывает в access значение GENERIC_READ
69     Записывает в creation значение OPEN_EXISTING
71   Иначе
71     Если (mode & CST_OPEN_WRITE)
73       Записывает в access значение GENERIC_WRITE
74       Записывает в creation значение CREATE_ALWAYS
76     Иначе
76       Если (mode & CST_OPEN_APPEND)
78         Записывает в access значение GENERIC_WRITE
79         Записывает в creation значение OPEN_ALWAYS
85 Вызывает mbstowcs(wpath,path,count)
86 Записывает в fh значение CreateFile(wpath,access,FILE_SHARE_READ|FILE_SHARE_WRITE,NULL, creation,FILE_ATTRIBUTE_NORMAL,NULL)
88 Вызывает cst_free(wpath)
89 Если (fh == INVALID_HANDLE_VALUE)
90   Объявляет — long foo = GetLastError();
91   Операция — (void)foo
92   Возвращает NULL
95 Если (mode & CST_OPEN_APPEND)
96   Вызывает SetFilePointer(fh,0,NULL,FILE_END)
98 Возвращает fh
```

<a id="sym-331962"></a>

## cst_fwrite

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_file_wince.c, строка 101 · function

```
long cst_fwrite(cst_file fh,const void * buf,long size,long count)
```

AST · строки 101–109

```
103 Объявляет — unsigned long rv;
105 Если (!WriteFile(fh,buf,size*count,&rv,NULL))
106   Возвращает -1
108 Возвращает rv/size
```

<a id="sym-331963"></a>

## cst_fread

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_file_wince.c, строка 111 · function

```
long cst_fread(cst_file fh,void * buf,long size,long count)
```

AST · строки 111–118

```
113 Объявляет — unsigned long rv;
115 Если (!ReadFile(fh,buf,size*count,&rv,NULL))
116   Возвращает -1
117 Возвращает rv/size
```

<a id="sym-331964"></a>

## cst_fgetc

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_file_wince.c, строка 120 · function

```
int cst_fgetc(cst_file fh)
```

AST · строки 120–126

```
122 Объявляет — char c;
123 Если (cst_fread(fh, &c, 1, 1) == 0)
124   Возвращает EOF
125 Возвращает c
```

<a id="sym-331965"></a>

## cst_filesize

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_file_wince.c, строка 128 · function

```
long cst_filesize(cst_file fh)
```

Возвращает результат GetFileSize с аргументами fh, NULL. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–131

```
130 Возвращает GetFileSize(fh, NULL)
```

<a id="sym-331966"></a>

## cst_ftell

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_file_wince.c, строка 133 · function

```
long cst_ftell(cst_file fh)
```

Возвращает результат SetFilePointer с аргументами fh,0,NULL,FILE_CURRENT. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–136

```
135 Возвращает SetFilePointer(fh,0,NULL,FILE_CURRENT)
```

<a id="sym-331967"></a>

## cst_fseek

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_file_wince.c, строка 138 · function

```
long cst_fseek(cst_file fh,long pos,int whence)
```

AST · строки 138–150

```
140 Объявляет — int w = 0;
142 Если (whence == CST_SEEK_ABSOLUTE)
143   Записывает в w значение FILE_BEGIN
144 Иначе
144   Если (whence == CST_SEEK_RELATIVE)
145     Записывает в w значение FILE_CURRENT
146   Иначе
146     Если (whence == CST_SEEK_ENDREL)
147       Записывает в w значение FILE_END
149 Возвращает SetFilePointer(fh,pos,NULL,w)
```

<a id="sym-331968"></a>

## cst_fprintf

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_file_wince.c, строка 152 · function

```
int cst_fprintf(cst_file fh,char * fmt,...)
```

AST · строки 152–162

```
154 Объявляет — va_list args;
155 Объявляет — char outbuf[512];
156 Объявляет — int count;
158 Вызывает va_start(args,fmt)
159 Записывает в count значение vsprintf(outbuf,fmt,args)
160 Вызывает va_end(args)
161 Возвращает cst_fwrite(fh,outbuf,1,count)
```

<a id="sym-331969"></a>

## cst_sprintf

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_file_wince.c, строка 164 · function

```
int cst_sprintf(char * outbuf,const char * fmt,...)
```

AST · строки 164–173

```
166 Объявляет — va_list args;
167 Объявляет — int count;
169 Вызывает va_start(args,fmt)
170 Записывает в count значение vsprintf(outbuf,fmt,args)
171 Вызывает va_end(args)
172 Возвращает count
```

<a id="sym-331970"></a>

## cst_fclose

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_file_wince.c, строка 175 · function

```
int cst_fclose(cst_file fh)
```

Возвращает результат CloseHandle с аргументами fh. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 175–178

```
177 Возвращает CloseHandle(fh)
```

<a id="sym-331971"></a>

## cst_mmap_file

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_file_wince.c, строка 180 · function

```
cst_filemap * cst_mmap_file(const char * path)
```

AST · строки 180–206

```
182 Объявляет — HANDLE ffm;
183 Объявляет — cst_filemap *fmap = NULL;
184 Объявляет — size_t count = mbstowcs(NULL,path,0) + 1;
185 Объявляет — wchar_t *wpath = cst_alloc(wchar_t,count);
187 Вызывает mbstowcs(wpath,path,count)
189 Записывает в ffm значение CreateFileForMapping(wpath,GENERIC_READ,FILE_SHARE_READ,NULL, OPEN_EXISTING,FILE_ATTRIBUTE_NORMAL,NULL)
191 Вызывает cst_free(wpath)
192 Если (ffm == INVALID_HANDLE_VALUE)
193   Возвращает NULL
194 Иначе
195   Записывает в fmap значение cst_alloc(cst_filemap,1)
196   Записывает в fmap->fh значение CreateFileMapping(ffm,NULL,PAGE_READONLY,0,0,NULL)
197   Записывает в fmap->mapsize значение GetFileSize(fmap->fh, NULL)
198   Записывает в fmap->mem значение MapViewOfFile(fmap->fh,FILE_MAP_READ,0,0,0)
199   Если (fmap->fh == NULL || fmap->mem == NULL)
200     Вызывает cst_free(fmap)
201     Возвращает NULL
205 Возвращает fmap
```

<a id="sym-331972"></a>

## cst_munmap_file

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_file_wince.c, строка 208 · function

```
int cst_munmap_file(cst_filemap * fmap)
```

AST · строки 208–214

```
210 Вызывает UnmapViewOfFile(fmap->mem)
211 Вызывает CloseHandle(fmap->fh)
212 Вызывает cst_free(fmap)
213 Возвращает 0
```

<a id="sym-331973"></a>

## cst_read_whole_file

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_file_wince.c, строка 216 · function

```
cst_filemap * cst_read_whole_file(const char * path)
```

AST · строки 216–234

```
218 Объявляет — cst_filemap *fmap;
219 Объявляет — cst_file fh;
221 Если ((fh = cst_fopen(path, CST_OPEN_READ)) == NULL)
222   Вызывает cst_errmsg("cst_read_whole_file: Failed to open file\n")
223   Возвращает NULL
226 Записывает в fmap значение cst_alloc(cst_filemap, 1)
227 Записывает в fmap->fh значение fh
228 Записывает в fmap->mapsize значение GetFileSize(fmap->fh, NULL)
229 Записывает в fmap->mem значение VirtualAlloc(NULL, fmap->mapsize, MEM_COMMIT|MEM_TOP_DOWN, PAGE_READWRITE)
231 Вызывает cst_fread(fmap->fh, fmap->mem, 1, fmap->mapsize)
233 Возвращает fmap
```

<a id="sym-331974"></a>

## cst_free_whole_file

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_file_wince.c, строка 236 · function

```
int cst_free_whole_file(cst_filemap * fmap)
```

AST · строки 236–245

```
238 Если (cst_fclose(fmap->fh) < 0)
239   Вызывает cst_errmsg("cst_read_whole_file: cst_fclose() failed\n")
240   Возвращает -1
242 Вызывает VirtualFree(fmap->mem, fmap->mapsize, MEM_DECOMMIT)
243 Вызывает cst_free(fmap)
244 Возвращает 0
```

<a id="sym-331975"></a>

## cst_read_part_file

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_file_wince.c, строка 247 · function

```
cst_filemap * cst_read_part_file(const char * path)
```

AST · строки 247–261

```
249 Объявляет — cst_filemap *fmap;
250 Объявляет — cst_file fh;
252 Если ((fh = cst_fopen(path, CST_OPEN_READ)) == NULL)
253   Вызывает cst_errmsg("cst_read_part_file: Failed to open file\n")
254   Возвращает NULL
257 Записывает в fmap значение cst_alloc(cst_filemap, 1)
258 Записывает в fmap->fh значение fh
260 Возвращает fmap
```

<a id="sym-331976"></a>

## cst_free_part_file

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_file_wince.c, строка 263 · function

```
int cst_free_part_file(cst_filemap * fmap)
```

AST · строки 263–271

```
265 Если (cst_fclose(fmap->fh) < 0)
266   Вызывает cst_errmsg("cst_read_part_file: cst_fclose() failed\n")
267   Возвращает -1
269 Вызывает cst_free(fmap)
270 Возвращает 0
```

<a id="sym-331977"></a>

## cst_mmap_file

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_mmap_none.c, строка 43 · function

```
cst_filemap * cst_mmap_file(const char * path)
```

AST · строки 43–49

```
45 Вызывает cst_dbgmsg("cst_mmap_file: unsupported on this platform")
46 Вызывает cst_error()
48 Возвращает NULL
```

<a id="sym-331978"></a>

## cst_munmap_file

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_mmap_none.c, строка 51 · function

```
int cst_munmap_file(cst_filemap * fmap)
```

AST · строки 51–57

```
53 Вызывает cst_dbgmsg("cst_munmap_file: unsupported on this platform")
54 Вызывает cst_error()
56 Возвращает -1
```

<a id="sym-331979"></a>

## cst_read_whole_file

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_mmap_none.c, строка 59 · function

```
cst_filemap * cst_read_whole_file(const char * path)
```

AST с фрагментами · строки 59–83

```
61 Объявляет — cst_filemap *fmap;
62 Объявляет — cst_file fh;
64 Если ((fh = cst_fopen(path, CST_OPEN_READ)) < 0)
65   Вызывает cst_errmsg("cst_read_whole_file: Failed to open file\n")
66   Возвращает NULL
69 Записывает в fmap значение cst_alloc(cst_filemap, 1)
70 Записывает в fmap->fh значение fh
71 Записывает в fmap->mapsize значение cst_filesize(fmap->fh)
72 Записывает в fmap->mem значение cst_alloc(char, fmap->mapsize)
73 Если (cst_fread(fmap->fh, fmap->mem, 1, fmap->mapsize) < fmap->mapsize)
75   Вызывает cst_errmsg("cst_read_whole_file: read() failed\n")
76   Вызывает cst_fclose(fmap->fh)
77   Вызывает cst_free(fmap->mem)
78   Вызывает cst_free(fmap)
79   Возвращает NULL
82 Возвращает fmap
```

<a id="sym-331980"></a>

## cst_free_whole_file

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_mmap_none.c, строка 85 · function

```
int cst_free_whole_file(cst_filemap * fmap)
```

AST · строки 85–94

```
87 Если (cst_fclose(fmap->fh) < 0)
88   Вызывает cst_errmsg("cst_free_whole_file: close() failed\n")
89   Возвращает -1
91 Вызывает cst_free(fmap->mem)
92 Вызывает cst_free(fmap)
93 Возвращает 0
```

<a id="sym-331981"></a>

## cst_read_part_file

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_mmap_none.c, строка 96 · function

```
cst_filemap * cst_read_part_file(const char * path)
```

AST · строки 96–111

```
98 Объявляет — cst_filemap *fmap;
99 Объявляет — cst_file fh;
101 Если ((fh = cst_fopen(path, CST_OPEN_READ)) == NULL)
102   Вызывает cst_errmsg("cst_read_part_file: Failed to open file\n")
103   Возвращает NULL
106 Записывает в fmap значение cst_alloc(cst_filemap, 1)
107 Записывает в fmap->fh значение fh
108 Записывает в fmap->mapsize значение cst_filesize(fmap->fh)
110 Возвращает fmap
```

<a id="sym-331982"></a>

## cst_free_part_file

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_mmap_none.c, строка 113 · function

```
int cst_free_part_file(cst_filemap * fmap)
```

AST · строки 113–121

```
115 Если (cst_fclose(fmap->fh) < 0)
116   Вызывает cst_errmsg("cst_munmap_file: cst_fclose() failed\n")
117   Возвращает -1
119 Вызывает cst_free(fmap)
120 Возвращает 0
```

<a id="sym-331983"></a>

## cst_mmap_file

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_mmap_posix.c, строка 60 · function

```
cst_filemap * cst_mmap_file(const char * path)
```

AST · строки 60–91

```
62 Объявляет — cst_filemap *fmap = NULL;
63 Объявляет — size_t pgsize;
64 Объявляет — struct stat buf;
65 Объявляет — int fd;
69 Записывает в pgsize значение getpagesize()
72 Если ((fd = open(path, O_RDONLY)) < 0)
73   Вызывает perror("cst_mmap_file: Failed to open file")
74   Возвращает NULL
76 Если ((fstat(fd, &buf)) < 0)
77   Вызывает perror("cst_mmap_file: fstat() failed")
78   Возвращает NULL
80 Записывает в fmap значение cst_alloc(cst_filemap, 1)
81 Записывает в fmap->fd значение fd
82 Записывает в fmap->mapsize значение (buf.st_size + pgsize - 1) / pgsize * pgsize
83 Если ((fmap->mem = mmap(0, fmap->mapsize, PROT_READ, MAP_SHARED | MAP_NOSYNCFILE, fd, 0)) == (caddr_t)-1)
85   Вызывает perror("cst_mmap_file: mmap() failed")
86   Вызывает cst_free(fmap)
87   Возвращает NULL
90 Возвращает fmap
```

<a id="sym-331984"></a>

## cst_munmap_file

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_mmap_posix.c, строка 93 · function

```
int cst_munmap_file(cst_filemap * fmap)
```

AST · строки 93–105

```
95 Если (munmap(fmap->mem, fmap->mapsize) < 0)
96   Вызывает perror("cst_munmap_file: munmap() failed")
97   Возвращает -1
99 Если (close(fmap->fd) < 0)
100   Вызывает perror("cst_munmap_file: close() failed")
101   Возвращает -1
103 Вызывает cst_free(fmap)
104 Возвращает 0
```

<a id="sym-331985"></a>

## cst_read_whole_file

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_mmap_posix.c, строка 107 · function

```
cst_filemap * cst_read_whole_file(const char * path)
```

AST с фрагментами · строки 107–136

```
109 Объявляет — cst_filemap *fmap;
110 Объявляет — struct stat buf;
111 Объявляет — int fd;
113 Если ((fd = open(path, O_RDONLY)) < 0)
114   Вызывает perror("cst_read_whole_file: Failed to open file")
115   Возвращает NULL
117 Если ((fstat(fd, &buf)) < 0)
118   Вызывает perror("cst_read_whole_file: fstat() failed")
119   Возвращает NULL
122 Записывает в fmap значение cst_alloc(cst_filemap, 1)
123 Записывает в fmap->fd значение fd
124 Записывает в fmap->mapsize значение buf.st_size
125 Записывает в fmap->mem значение cst_alloc(char, fmap->mapsize)
126 Если ((int)read(fmap->fd, fmap->mem, fmap->mapsize) < (int)fmap->mapsize)
128   Вызывает perror("cst_read_whole_file: read() failed")
129   Вызывает close(fmap->fd)
130   Вызывает cst_free(fmap->mem)
131   Вызывает cst_free(fmap)
132   Возвращает NULL
135 Возвращает fmap
```

<a id="sym-331986"></a>

## cst_free_whole_file

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_mmap_posix.c, строка 138 · function

```
int cst_free_whole_file(cst_filemap * fmap)
```

AST · строки 138–147

```
140 Если (close(fmap->fd) < 0)
141   Вызывает perror("cst_free_whole_file: close() failed")
142   Возвращает -1
144 Вызывает cst_free(fmap->mem)
145 Вызывает cst_free(fmap)
146 Возвращает 0
```

<a id="sym-331987"></a>

## cst_read_part_file

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_mmap_posix.c, строка 149 · function

```
cst_filemap * cst_read_part_file(const char * path)
```

AST · строки 149–169

```
151 Объявляет — cst_filemap *fmap;
152 Объявляет — struct stat buf;
153 Объявляет — cst_file fh;
155 Если ((fh = cst_fopen(path, CST_OPEN_READ)) == NULL)
156   Вызывает perror("cst_read_part_file: Failed to open file")
157   Возвращает NULL
159 Если ((fstat(fileno(fh), &buf)) < 0)
160   Вызывает perror("cst_read_part_file: fstat() failed")
161   Возвращает NULL
164 Записывает в fmap значение cst_alloc(cst_filemap, 1)
165 Записывает в fmap->fh значение fh
166 Записывает в fmap->mapsize значение buf.st_size
168 Возвращает fmap
```

<a id="sym-331988"></a>

## cst_free_part_file

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_mmap_posix.c, строка 171 · function

```
int cst_free_part_file(cst_filemap * fmap)
```

AST · строки 171–179

```
173 Если (cst_fclose(fmap->fh) < 0)
174   Вызывает perror("cst_munmap_file: cst_fclose() failed")
175   Возвращает -1
177 Вызывает cst_free(fmap)
178 Возвращает 0
```

<a id="sym-331989"></a>

## cst_mmap_file

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_mmap_win32.c, строка 49 · function

```
cst_filemap * cst_mmap_file(const char * path)
```

AST · строки 49–79

```
51 Объявляет — HANDLE ffm;
52 Объявляет — cst_filemap *fmap = NULL;
62 Записывает в ffm значение CreateFileA(path,GENERIC_READ,FILE_SHARE_READ,NULL, OPEN_EXISTING,FILE_ATTRIBUTE_NORMAL,NULL)
64 Если (ffm == INVALID_HANDLE_VALUE)
65   Возвращает NULL
66 Иначе
67   Записывает в fmap значение cst_alloc(cst_filemap,1)
68   Записывает в fmap->h значение CreateFileMapping(ffm,NULL,PAGE_READONLY,0,0,NULL)
69   Записывает в fmap->mapsize значение GetFileSize(fmap->h, NULL)
70   Записывает в fmap->mem значение MapViewOfFile(fmap->h,FILE_MAP_READ,0,0,0)
71   Если (fmap->h == NULL || fmap->mem == NULL)
72     Вызывает CloseHandle(ffm)
73     Вызывает cst_free(fmap)
74     Возвращает NULL
78 Возвращает fmap
```

<a id="sym-331990"></a>

## cst_munmap_file

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_mmap_win32.c, строка 81 · function

```
int cst_munmap_file(cst_filemap * fmap)
```

AST · строки 81–87

```
83 Вызывает UnmapViewOfFile(fmap->mem)
84 Вызывает CloseHandle(fmap->h)
85 Вызывает cst_free(fmap)
86 Возвращает 0
```

<a id="sym-331991"></a>

## cst_read_whole_file

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_mmap_win32.c, строка 89 · function

```
cst_filemap * cst_read_whole_file(const char * path)
```

AST · строки 89–109

```
91 Объявляет — cst_filemap *fmap;
92 Объявляет — cst_file fh;
94 Если ((fh = cst_fopen(path, CST_OPEN_READ)) == NULL)
95   Вызывает cst_errmsg("cst_read_whole_file: Failed to open file\n")
96   Возвращает NULL
99 Записывает в fmap значение cst_alloc(cst_filemap, 1)
100 Записывает в fmap->fh значение fh
101 Вызывает cst_fseek(fmap->fh, 0, CST_SEEK_ENDREL)
102 Записывает в fmap->mapsize значение cst_ftell(fmap->fh)
103 Записывает в fmap->mem значение VirtualAlloc(NULL, fmap->mapsize, MEM_COMMIT|MEM_TOP_DOWN, PAGE_READWRITE)
105 Вызывает cst_fseek(fmap->fh, 0, CST_SEEK_ABSOLUTE)
106 Вызывает cst_fread(fmap->fh, fmap->mem, 1, fmap->mapsize)
108 Возвращает fmap
```

<a id="sym-331992"></a>

## cst_free_whole_file

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_mmap_win32.c, строка 111 · function

```
int cst_free_whole_file(cst_filemap * fmap)
```

AST · строки 111–120

```
113 Если (cst_fclose(fmap->fh) < 0)
114   Вызывает cst_errmsg("cst_read_whole_file: cst_fclose() failed\n")
115   Возвращает -1
117 Вызывает VirtualFree(fmap->mem, fmap->mapsize, MEM_DECOMMIT)
118 Вызывает cst_free(fmap)
119 Возвращает 0
```

<a id="sym-331993"></a>

## cst_read_part_file

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_mmap_win32.c, строка 122 · function

```
cst_filemap * cst_read_part_file(const char * path)
```

AST · строки 122–136

```
124 Объявляет — cst_filemap *fmap;
125 Объявляет — cst_file fh;
127 Если ((fh = cst_fopen(path, CST_OPEN_READ)) == NULL)
128   Вызывает cst_errmsg("cst_read_part_file: Failed to open file\n")
129   Возвращает NULL
132 Записывает в fmap значение cst_alloc(cst_filemap, 1)
133 Записывает в fmap->fh значение fh
135 Возвращает fmap
```

<a id="sym-331994"></a>

## cst_free_part_file

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_mmap_win32.c, строка 138 · function

```
int cst_free_part_file(cst_filemap * fmap)
```

AST · строки 138–146

```
140 Если (cst_fclose(fmap->fh) < 0)
141   Вызывает cst_errmsg("cst_read_part_file: cst_fclose() failed\n")
142   Возвращает -1
144 Вызывает cst_free(fmap)
145 Возвращает 0
```

<a id="sym-331995"></a>

## cst_socket_open

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_socket.c, строка 42 · function

```
int cst_socket_open(const char * host,int port)
```

AST · строки 42–47

```
44 Операция — (void)host
45 Операция — (void)port
46 Возвращает -1
```

<a id="sym-331996"></a>

## cst_socket_server

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_socket.c, строка 49 · function

```
int cst_socket_server(const char * name,int port,int (process_client)(int name,int fd))
```

AST · строки 49–56

```
52 Операция — (void)name
53 Операция — (void)port
54 Операция — (void)process_client
55 Возвращает -1
```

<a id="sym-331997"></a>

## cst_socket_close

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_socket.c, строка 58 · function

```
int cst_socket_close(int socket)
```

AST · строки 58–61

```
60 Возвращает -1
```

<a id="sym-331998"></a>

## cst_socket_open

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_socket.c, строка 83 · function

```
int cst_socket_open(const char * host,int port)
```

AST · строки 83–119

```
86 Объявляет — struct sockaddr_in serv_addr;
87 Объявляет — struct hostent *serverhost;
88 Объявляет — int fd;
90 Записывает в fd значение socket(AF_INET, SOCK_STREAM, IPPROTO_TCP)
92 Если (fd < 0)
94   Вызывает cst_errmsg("cst_socket: can't get socket\n")
95   Возвращает -1
97 Вызывает memset(&serv_addr, 0, sizeof(serv_addr))
98 Если ((serv_addr.sin_addr.s_addr = inet_addr(host)) == INADDR_NONE)
101   Записывает в serverhost значение gethostbyname(host)
102   Если (serverhost == (struct hostent *)0)
104     Вызывает cst_errmsg("cst_socket: gethostbyname failed\n")
105     Возвращает -1
107   Вызывает memmove(&serv_addr.sin_addr,serverhost->h_addr, serverhost->h_length)
109 Записывает в serv_addr.sin_family значение AF_INET
110 Записывает в serv_addr.sin_port значение htons(port)
112 Если (connect(fd, (struct sockaddr *)&serv_addr, sizeof(serv_addr)) != 0)
114   Вызывает cst_errmsg("cst_socket: connect to server failed\n")
115   Возвращает -1
118 Возвращает fd
```

<a id="sym-331999"></a>

## cst_socket_close

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_socket.c, строка 121 · function

```
int cst_socket_close(int socket)
```

Возвращает результат close с аргументами socket. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–124

```
123 Возвращает close(socket)
```

<a id="sym-332000"></a>

## cst_socket_server

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_socket.c, строка 126 · function

```
int cst_socket_server(const char * name,int port,int (process_client)(int name,int fd))
```

AST · строки 126–184

```
129 Объявляет — struct sockaddr_in serv_addr;
130 Объявляет — int fd, fd1;
131 Объявляет — int client_name = 0;
132 Объявляет — int one = 1;
134 Записывает в fd значение socket(AF_INET, SOCK_STREAM, IPPROTO_TCP)
136 Если (fd < 0)
138   Вызывает cst_errmsg("can't open socket %d\n",port)
139   Возвращает -1
142 Если (setsockopt(fd, SOL_SOCKET,SO_REUSEADDR,(char *)&one,sizeof(int)) < 0)
144   Вызывает cst_errmsg("socket SO_REUSERADDR failed\n")
145   Возвращает -1
148 Вызывает memset(&serv_addr, 0, sizeof(serv_addr))
149 Записывает в serv_addr.sin_family значение AF_INET
150 Записывает в serv_addr.sin_port значение htons(port)
151 Записывает в serv_addr.sin_addr.s_addr значение htonl(INADDR_ANY)
153 Если (bind(fd, (struct sockaddr *)&serv_addr, sizeof(serv_addr)) != 0)
155   Вызывает cst_errmsg("socket: bind failed\n")
156   Возвращает -1
159 Если (listen(fd, 5) != 0)
161   Вызывает cst_errmsg("socket: listen failed\n")
162   Возвращает -1
165 Если (name)
166   Вызывает printf("server (%s) started on port %d\n",name, port)
168 Цикл с условием — while(1) /* never exits except by signals */
170   Если ((fd1 = accept(fd, 0, 0)) < 0)
172     Вызывает cst_errmsg("socket: accept failed\n")
173     Возвращает -1
176   Операция — client_name++
178   Вызывает (process_client)(client_name,fd1)
180   Вызывает close(fd1)
183 Возвращает 0
```

