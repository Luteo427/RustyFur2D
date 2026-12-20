# Записи 1608001–1609000

[По модулям](README.md) · [Предыдущий том](symbols-1608.md) · [Следующий том](symbols-1610.md)

<a id="sym-1608001"></a>

## _UCD_find_proc_info

Source/ThirdParty/Android/libunwind/libunwind/src/coredump/_UCD_find_proc_info.c, строка 108 · function

```
int _UCD_find_proc_info(unw_addr_space_t as,unw_word_t ip,unw_proc_info_t * pi,int need_unwind_info,void * arg)
```

AST · строки 108–167

```
111 Объявляет — struct UCD_info *ui = arg;
113 Вызывает Debug(1, "entering\n")
115 Объявляет — int ret = -UNW_ENOINFO;
117 Если (get_unwind_info(ui, as, ip) < 0)
118   Вызывает Debug(1, "returns error: get_unwind_info failed\n")
119   Возвращает -UNW_ENOINFO
122 Ветка препроцессора — #if UNW_TARGET_IA64
123   Если (ui->edi.ktab.format != -1)
131     Записывает в ret значение tdep_search_unwind_table (unw_local_addr_space, ip, &ui->edi.ktab, pi, need_unwind_info, arg)
133     Если (ret >= 0)
135       Если (!need_unwind_info)
136         Записывает в pi->unwind_info значение NULL
137       Иначе
139         Объявляет — void *mem = malloc (pi->unwind_info_size);
141         Если (!mem)
142           Возвращает -UNW_ENOMEM
143         Вызывает memcpy (mem, pi->unwind_info, pi->unwind_info_size)
144         Записывает в pi->unwind_info значение mem
150 Если (ret == -UNW_ENOINFO && ui->edi.di_cache.format != -1)
151   Записывает в ret значение tdep_search_unwind_table (as, ip, &ui->edi.di_cache, pi, need_unwind_info, arg)
154 Ветка препроцессора — #if UNW_TARGET_ARM
155   Если (ret == -UNW_ENOINFO && ui->edi.di_arm.format != -1)
156     Записывает в ret значение tdep_search_unwind_table (as, ip, &ui->edi.di_arm, pi, need_unwind_info, arg)
160 Если (ret == -UNW_ENOINFO && ui->edi.di_debug.format != -1)
161   Записывает в ret значение tdep_search_unwind_table (as, ip, &ui->edi.di_debug, pi, need_unwind_info, arg)
164 Вызывает Debug(1, "returns %d\n", ret)
166 Возвращает ret
```

<a id="sym-1608002"></a>

## _UCD_get_mapinfo

Source/ThirdParty/Android/libunwind/libunwind/src/coredump/_UCD_get_mapinfo_generic.c, строка 29 · function

```
int _UCD_get_mapinfo(struct UCD_info * ui,coredump_phdr_t * phdrs,unsigned phdr_size)
```

AST · строки 29–34

```
31 Объявляет — int ret = UNW_ESUCCESS;
33 Возвращает ret
```

<a id="sym-1608003"></a>

## _handle_file_note

Source/ThirdParty/Android/libunwind/libunwind/src/coredump/_UCD_get_mapinfo_linux.c, строка 67 · function

```
int _handle_file_note(uint32_t n_namesz,uint32_t n_descsz,uint32_t n_type,char * name,uint8_t * desc,void * arg)
```

AST · строки 67–102

```
69 Объявляет — struct UCD_info *ui = (struct UCD_info *)arg;
70 Ветка препроцессора — #ifdef NT_FILE
71   Если (n_type == NT_FILE)
73     Вызывает Debug(0, "found a PT_FILE note\n")
74     Объявляет — static const char * deleted = "(deleted)";
75     Объявляет — size_t deleted_len = strlen(deleted);
76     Объявляет — static const size_t mapinfo_offset = sizeof(linux_mapinfo_hdr_t);
78     Объявляет — linux_mapinfo_hdr_t *mapinfo = (linux_mapinfo_hdr_t *)desc;
79     Объявляет — linux_mapinfo_t *maps = (linux_mapinfo_t *)(desc + mapinfo_offset);
80     Объявляет — char *strings = (char *)(desc + mapinfo_offset + sizeof(linux_mapinfo_t)*mapinfo->count);
81     Цикл — for (unsigned long i = 0; i < mapinfo->count; ++i)
83       Объявляет — size_t len = strlen(strings);
84       Цикл — for (unsigned p = 0; p < ui->phdrs_count; ++p)
86         Если (ui->phdrs[p].p_type == PT_LOAD && maps[i].start >= ui->phdrs[p].p_vaddr && maps[i].end <= ui->phdrs[p].p_vaddr + ui->phdrs[p].p_filesz)
90           Если (len > deleted_len && memcmp(strings + len - deleted_len, deleted, deleted_len))
92             Вызывает _UCD_add_backing_file_at_segment(ui, p, strings)
94           Выходит из ближайшего цикла или switch — break;
97       Обновляет strings операцией += с (len + 1)
101 Возвращает UNW_ESUCCESS
```

<a id="sym-1608004"></a>

## _UCD_get_mapinfo

Source/ThirdParty/Android/libunwind/libunwind/src/coredump/_UCD_get_mapinfo_linux.c, строка 114 · function

```
int _UCD_get_mapinfo(struct UCD_info * ui,coredump_phdr_t * phdrs,unsigned phdr_size)
```

AST · строки 114–134

```
116 Объявляет — int ret = UNW_ESUCCESS;
118 Цикл — for (unsigned i = 0; i < phdr_size; ++i)
120   Если (phdrs[i].p_type == PT_NOTE)
122     Объявляет — uint8_t *segment;
123     Объявляет — size_t segment_size;
124     Записывает в ret значение _UCD_elf_read_segment(ui, &phdrs[i], &segment, &segment_size)
125     Если (ret == UNW_ESUCCESS)
127       Вызывает _UCD_elf_visit_notes(segment, segment_size, _handle_file_note, ui)
128       Вызывает free(segment)
133 Возвращает ret
```

<a id="sym-1608005"></a>

## elf_w

Source/ThirdParty/Android/libunwind/libunwind/src/coredump/_UCD_get_proc_name.c, строка 33 · function

```
int elf_w(CD_get_proc_name)
```

AST · строки 33–59

```
36 Объявляет — unsigned long segbase, mapoff;
37 Объявляет — int ret;
41 Вызывает invalidate_edi(&ui->edi)
44 Объявляет — coredump_phdr_t *cphdr = _UCD_get_elf_image(ui, ip);
45 Если (!cphdr)
47   Вызывает Debug(1, "returns error: _UCD_get_elf_image failed\n")
48   Возвращает -UNW_ENOINFO
52 Записывает в segbase значение cphdr->p_vaddr
54 Записывает в mapoff значение 0
56 Записывает в ret значение elf_w (get_proc_name_in_image) (as, &ui->edi.ei, segbase, mapoff, ip, buf, buf_len, offp)
58 Возвращает ret
```

<a id="sym-1608006"></a>

## _UCD_get_proc_name

Source/ThirdParty/Android/libunwind/libunwind/src/coredump/_UCD_get_proc_name.c, строка 62 · function

```
int _UCD_get_proc_name(unw_addr_space_t as,unw_word_t ip,char * buf,size_t buf_len,unw_word_t * offp,void * arg)
```

AST · строки 62–74

```
65 Объявляет — struct UCD_info *ui = arg;
67 Ветка препроцессора — #if UNW_ELF_CLASS == UNW_ELFCLASS64
68   Возвращает _Uelf64_CD_get_proc_name (ui, as, ip, buf, buf_len, offp)
69   Ветка препроцессора — #elif UNW_ELF_CLASS == UNW_ELFCLASS32
70     Возвращает _Uelf32_CD_get_proc_name (ui, as, ip, buf, buf_len, offp)
71     Ветка препроцессора — #else
72       Возвращает -UNW_ENOINFO
```

<a id="sym-1608007"></a>

## _count_thread_notes

Source/ThirdParty/Android/libunwind/libunwind/src/coredump/_UCD_get_threadinfo_prstatus.c, строка 41 · function

```
int _count_thread_notes(uint32_t n_namesz,uint32_t n_descsz,uint32_t n_type,char * name,uint8_t * desc,void * arg)
```

AST · строки 41–49

```
43 Объявляет — size_t *thread_count = (size_t *)arg;
44 Если (n_type == NT_PRSTATUS)
46   Операция — ++*thread_count
48 Возвращает UNW_ESUCCESS
```

<a id="sym-1608008"></a>

## _save_thread_notes

Source/ThirdParty/Android/libunwind/libunwind/src/coredump/_UCD_get_threadinfo_prstatus.c, строка 60 · function

```
int _save_thread_notes(uint32_t n_namesz,uint32_t n_descsz,uint32_t n_type,char * name,uint8_t * desc,void * arg)
```

AST · строки 60–69

```
62 Объявляет — struct UCD_info *ui = (struct UCD_info *)arg;
63 Если (n_type == NT_PRSTATUS)
65   Вызывает memcpy(&ui->threads[ui->n_threads], desc, sizeof(struct PRSTATUS_STRUCT))
66   Операция — ++ui->n_threads
68 Возвращает UNW_ESUCCESS
```

<a id="sym-1608009"></a>

## _UCD_get_threadinfo

Source/ThirdParty/Android/libunwind/libunwind/src/coredump/_UCD_get_threadinfo_prstatus.c, строка 87 · function

```
int _UCD_get_threadinfo(struct UCD_info * ui,coredump_phdr_t * phdrs,unsigned phdr_size)
```

AST · строки 87–121

```
89 Объявляет — int ret = -UNW_ENOINFO;
91 Цикл — for (unsigned i = 0; i < phdr_size; ++i)
93   Вызывает Debug(8, "phdr[%03d]: type:%d", i, phdrs[i].p_type)
94   Если (phdrs[i].p_type == PT_NOTE)
96     Объявляет — size_t thread_count = 0;
97     Объявляет — uint8_t *segment;
98     Объявляет — size_t segment_size;
99     Записывает в ret значение _UCD_elf_read_segment(ui, &phdrs[i], &segment, &segment_size)
100     Если (ret == UNW_ESUCCESS)
102       Вызывает _UCD_elf_visit_notes(segment, segment_size, _count_thread_notes, &thread_count)
103       Вызывает Debug(2, "found %zu threads\n", thread_count)
105       Объявляет — size_t new_size = sizeof(struct PRSTATUS_STRUCT) * (ui->n_threads + thread_count);
106       Записывает в ui->threads значение realloc(ui->threads, new_size)
107       Если (ui->threads == NULL)
109         Вызывает Debug(0, "error allocating %zu bytes of memory \n", new_size)
110         Вызывает free(segment)
111         Возвращает -UNW_EUNSPEC
113       Вызывает _UCD_elf_visit_notes(segment, segment_size, _save_thread_notes, ui)
115       Вызывает free(segment)
120 Возвращает ret
```

<a id="sym-1608010"></a>

## _UCD_access_fpreg

Source/ThirdParty/Android/libunwind/libunwind/src/coredump/_UPT_access_fpreg.c, строка 28 · function

```
int _UCD_access_fpreg(unw_addr_space_t as,unw_regnum_t reg,unw_fpreg_t * val,int write,void * arg)
```

AST · строки 28–34

```
31 Вызывает print_error (__func__)
32 Вызывает print_error (" not implemented\n")
33 Возвращает -UNW_EINVAL
```

<a id="sym-1608011"></a>

## get_list_addr

Source/ThirdParty/Android/libunwind/libunwind/src/coredump/_UPT_get_dyn_info_list_addr.c, строка 35 · function

```
int get_list_addr(unw_addr_space_t as,unw_word_t * dil_addr,void * arg,int * countp)
```

AST · строки 35–72

```
38 Объявляет — unsigned long lo, hi, off;
39 Объявляет — struct UPT_info *ui = arg;
40 Объявляет — struct map_iterator mi;
41 Объявляет — char path[PATH_MAX];
42 Объявляет — unw_word_t res;
43 Объявляет — int count = 0;
45 Вызывает maps_init (&mi, ui->pid)
46 Цикл с условием — while (maps_next (&mi, &lo, &hi, &off, NULL))
48   Если (off)
49     Переходит к следующей итерации — continue;
51   Вызывает invalidate_edi(&ui->edi)
53   Если (elf_map_image (&ui->edi.ei, path) < 0)
55     Переходит к следующей итерации — continue;
57   Вызывает Debug (16, "checking object %s\n", path)
59   Если (tdep_find_unwind_table (&ui->edi, as, path, lo, off, 0) > 0)
61     Записывает в res значение _Uia64_find_dyn_list (as, &ui->edi.di_cache, arg)
62     Если (res && count++ == 0)
64       Вызывает Debug (12, "dyn_info_list_addr = 0x%lx\n", (long) res)
65       Записывает в *dil_addr значение res
69 Вызывает maps_close (&mi)
70 Записывает в *countp значение count
71 Возвращает 0
```

<a id="sym-1608012"></a>

## get_list_addr

Source/ThirdParty/Android/libunwind/libunwind/src/coredump/_UPT_get_dyn_info_list_addr.c, строка 82 · function

```
int get_list_addr(unw_addr_space_t as,unw_word_t * dil_addr,void * arg,int * countp)
```

AST · строки 82–88

```
85 Операция — # warning Implement get_list_addr(), please.
86 Записывает в *countp значение 0
87 Возвращает 0
```

<a id="sym-1608013"></a>

## _UCD_get_dyn_info_list_addr

Source/ThirdParty/Android/libunwind/libunwind/src/coredump/_UPT_get_dyn_info_list_addr.c, строка 93 · function

```
int _UCD_get_dyn_info_list_addr(unw_addr_space_t as,unw_word_t * dil_addr,void * arg)
```

AST · строки 93–112

```
96 Объявляет — int count, ret;
98 Вызывает Debug (12, "looking for dyn_info list\n")
100 Если ((ret = get_list_addr (as, dil_addr, arg, &count)) < 0)
101   Возвращает ret
109 Вызывает assert (count <= 1)
111 Возвращает (count > 0) ? 0 : -UNW_ENOINFO
```

<a id="sym-1608014"></a>

## _UCD_put_unwind_info

Source/ThirdParty/Android/libunwind/libunwind/src/coredump/_UPT_put_unwind_info.c, строка 30 · function

```
void _UCD_put_unwind_info(unw_addr_space_t as,unw_proc_info_t * pi,void * arg)
```

AST · строки 30–36

```
32 Если (!pi->unwind_info)
33   Завершает вызов без значения
34 Вызывает free (pi->unwind_info)
35 Записывает в pi->unwind_info значение NULL
```

<a id="sym-1608015"></a>

## _UCD_resume

Source/ThirdParty/Android/libunwind/libunwind/src/coredump/_UPT_resume.c, строка 30 · function

```
int _UCD_resume(unw_addr_space_t as,unw_cursor_t * c,void * arg)
```

AST · строки 30–35

```
32 Вызывает print_error (__func__)
33 Вызывает print_error (" not implemented\n")
34 Возвращает -UNW_EINVAL
```

<a id="sym-1608016"></a>

## dl_iterate_phdr

Source/ThirdParty/Android/libunwind/libunwind/src/dl-iterate-phdr.c, строка 48 · function

```
HIDDEN int dl_iterate_phdr(int (* callback)(struct dl_phdr_info * info,size_t size,void * data),void * data)
```

AST с фрагментами · строки 48–93

```
51 Объявляет — static int initialized = 0;
52 Объявляет — static unw_iterate_phdr_impl libc_impl;
53 Объявляет — int rc = 0;
54 Объявляет — struct map_iterator mi;
55 Объявляет — unsigned long start, end, offset, flags;
57 Если (!initialized)
59   Записывает в libc_impl значение dlsym (RTLD_NEXT, "dl_iterate_phdr")
60   Записывает в initialized значение 1
63 Если (libc_impl != NULL)
64   Возвращает libc_impl (callback, data)
66 Если (maps_init (&mi, getpid()) < 0)
67   Возвращает -1
69 Цикл с условием — while (maps_next (&mi, &start, &end, &offset, &flags))
71   Операция — Elf_W(Ehdr) *ehdr = (Elf_W(Ehdr) *) start
72   Объявляет — Dl_info canonical_info;
74   Если (mi.path[0] != '\0' && (flags & PROT_READ) != 0 && IS_ELF (*ehdr) && dladdr (ehdr, &canonical_info) != 0 && ehdr == canonical_info.dli_fbase)
78     Объявляет — struct dl_phdr_info info;
79     Операция — Elf_W(Phdr) *phdr = (Elf_W(Phdr) *) (start + ehdr->e_phoff)
81     Записывает в info.dlpi_addr значение start
82     Записывает в info.dlpi_name значение canonical_info.dli_fname
83     Записывает в info.dlpi_phdr значение phdr
84     Записывает в info.dlpi_phnum значение ehdr->e_phnum
86     Записывает в rc значение callback (&info, sizeof (info), data)
90 Вызывает maps_close (&mi)
92 Возвращает rc
```

<a id="sym-1608017"></a>

## sword

Source/ThirdParty/Android/libunwind/libunwind/src/dwarf/Gexpr.c, строка 113 · function

```
unw_sword_t sword(unw_addr_space_t as,unw_word_t val)
```

AST · строки 113–123

```
115 Выбор ветви — switch (dwarf_addr_size (as))
117   Ветка 1
117     Возвращает (int8_t) val
118   Ветка 2
118     Возвращает (int16_t) val
119   Ветка 4
119     Возвращает (int32_t) val
120   Ветка 8
120     Возвращает (int64_t) val
121   Ветка default
121     Вызывает abort ()
```

<a id="sym-1608018"></a>

## read_operand

Source/ThirdParty/Android/libunwind/libunwind/src/dwarf/Gexpr.c, строка 126 · function

```
unw_word_t read_operand(unw_addr_space_t as,unw_accessors_t * a,unw_word_t * addr,int operand_type,unw_word_t * val,void * arg)
```

AST · строки 126–189

```
129 Объявляет — uint8_t u8;
130 Объявляет — uint16_t u16;
131 Объявляет — uint32_t u32;
132 Объявляет — uint64_t u64;
133 Объявляет — int ret;
135 Если (operand_type == ADDR)
136   Выбор ветви — switch (dwarf_addr_size (as))
138     Ветка 1
138       Записывает в operand_type значение VAL8
138       Выходит из ближайшего цикла или switch — break;
139     Ветка 2
139       Записывает в operand_type значение VAL16
139       Выходит из ближайшего цикла или switch — break;
140     Ветка 4
140       Записывает в operand_type значение VAL32
140       Выходит из ближайшего цикла или switch — break;
141     Ветка 8
141       Записывает в operand_type значение VAL64
141       Выходит из ближайшего цикла или switch — break;
142     Ветка default
142       Вызывает abort ()
145 Выбор ветви — switch (operand_type)
147   Ветка VAL8
148     Записывает в ret значение dwarf_readu8 (as, a, addr, &u8, arg)
149     Если (ret < 0)
150       Возвращает ret
151     Записывает в *val значение u8
152     Выходит из ближайшего цикла или switch — break;
154   Ветка VAL16
155     Записывает в ret значение dwarf_readu16 (as, a, addr, &u16, arg)
156     Если (ret < 0)
157       Возвращает ret
158     Записывает в *val значение u16
159     Выходит из ближайшего цикла или switch — break;
161   Ветка VAL32
162     Записывает в ret значение dwarf_readu32 (as, a, addr, &u32, arg)
163     Если (ret < 0)
164       Возвращает ret
165     Записывает в *val значение u32
166     Выходит из ближайшего цикла или switch — break;
168   Ветка VAL64
169     Записывает в ret значение dwarf_readu64 (as, a, addr, &u64, arg)
170     Если (ret < 0)
171       Возвращает ret
172     Записывает в *val значение u64
173     Выходит из ближайшего цикла или switch — break;
175   Ветка ULEB128
176     Записывает в ret значение dwarf_read_uleb128 (as, a, addr, val, arg)
177     Выходит из ближайшего цикла или switch — break;
179   Ветка SLEB128
180     Записывает в ret значение dwarf_read_sleb128 (as, a, addr, val, arg)
181     Выходит из ближайшего цикла или switch — break;
183   Ветка OFFSET
184   Ветка default
185     Вызывает Debug (1, "Unexpected operand type %d\n", operand_type)
186     Записывает в ret значение -UNW_EINVAL
188 Возвращает ret
```

<a id="sym-1608019"></a>

## dwarf_stack_aligned

Source/ThirdParty/Android/libunwind/libunwind/src/dwarf/Gexpr.c, строка 192 · function

```
HIDDEN int dwarf_stack_aligned(struct dwarf_cursor * c,unw_word_t cfa_addr,unw_word_t rbp_addr,unw_word_t * cfa_offset)
```

AST · строки 192–237

```
194 Объявляет — unw_accessors_t *a;
195 Объявляет — int ret;
196 Объявляет — void *arg;
197 Объявляет — unw_word_t len;
198 Объявляет — uint8_t opcode;
199 Объявляет — unw_word_t operand1;
201 Записывает в a значение unw_get_accessors_int (c->as)
202 Записывает в arg значение c->as_arg
204 Записывает в ret значение dwarf_read_uleb128(c->as, a, &rbp_addr, &len, arg)
205 Если (len != 2 || ret < 0)
206   Возвращает 0
208 Записывает в ret значение dwarf_readu8(c->as, a, &rbp_addr, &opcode, arg)
209 Если (ret < 0 || opcode != DW_OP_breg6)
210   Возвращает 0
212 Записывает в ret значение read_operand(c->as, a, &rbp_addr, OPND1_TYPE(operands[opcode]), &operand1, arg)
215 Если (ret < 0 || operand1 != 0)
216   Возвращает 0
218 Записывает в ret значение dwarf_read_uleb128(c->as, a, &cfa_addr, &len, arg)
219 Если (ret < 0 || len != 3)
220   Возвращает 0
222 Записывает в ret значение dwarf_readu8(c->as, a, &cfa_addr, &opcode, arg)
223 Если (ret < 0 || opcode != DW_OP_breg6)
224   Возвращает 0
226 Записывает в ret значение read_operand(c->as, a, &cfa_addr, OPND1_TYPE(operands[opcode]), &operand1, arg)
228 Если (ret < 0)
229   Возвращает 0
231 Записывает в ret значение dwarf_readu8(c->as, a, &cfa_addr, &opcode, arg)
232 Если (ret < 0 || opcode != DW_OP_deref)
233   Возвращает 0
235 Записывает в *cfa_offset значение operand1
236 Возвращает 1
```

<a id="sym-1608020"></a>

## dwarf_eval_expr

Source/ThirdParty/Android/libunwind/libunwind/src/dwarf/Gexpr.c, строка 240 · function

```
HIDDEN int dwarf_eval_expr(struct dwarf_cursor * c,unw_word_t stack_val,unw_word_t * addr,unw_word_t len,unw_word_t * valp,int * is_register)
```

AST · строки 240–711

```
243 Объявляет — unw_word_t operand1 = 0, operand2 = 0, tmp1, tmp2 = 0, tmp3, end_addr;
244 Объявляет — uint8_t opcode, operands_signature, u8;
245 Объявляет — unw_addr_space_t as;
246 Объявляет — unw_accessors_t *a;
247 Объявляет — void *arg;
248 Объявляет — unw_word_t stack[MAX_EXPR_STACK_SIZE];
249 Объявляет — unsigned int tos = 0;
250 Объявляет — uint16_t u16;
251 Объявляет — uint32_t u32;
252 Объявляет — uint64_t u64;
253 Объявляет — int ret;
254 Объявляет — unw_word_t stackerror = 0;
259 Операция — # define pop() \ (((tos - 1) >= MAX_EXPR_STACK_SIZE) ? \ stackerror++ : stack[--tos]); \ if (stackerror) \ { \ Debug (1, "Stack underflow\n"); \ return -UNW_EINVAL; \ }
271 Операция — # define push(x) \ do { \ unw_word_t _x = x; \ if (tos >= MAX_EXPR_STACK_SIZE) \ { \ Debug (1, "Stack overflow\n"); \ return -UNW_EINVAL; \ } \ stack[tos++] = _x; \ } while (0)
284 Операция — # define pick(n) \ (((tos - 1 - (n)) >= MAX_EXPR_STACK_SIZE) ? \ stackerror++ : stack[tos - 1 - (n)]); \ if (stackerror) \ { \ Debug (1, "Out-of-stack pick\n"); \ return -UNW_EINVAL; \ }
293 Записывает в as значение c->as
294 Записывает в arg значение c->as_arg
295 Записывает в a значение unw_get_accessors_int (as)
296 Записывает в end_addr значение *addr + len
297 Записывает в *is_register значение 0
299 Вызывает Debug (14, "len=%lu, pushing initial value=0x%lx\n", (unsigned long) len, (unsigned long) stack_val)
306 Вызывает push (stack_val)
308 Цикл с условием — while (*addr < end_addr)
310   Если ((ret = dwarf_readu8 (as, a, addr, &opcode, arg)) < 0)
311     Возвращает ret
313   Записывает в operands_signature значение operands[opcode]
315   Если (unlikely (NUM_OPERANDS (operands_signature) > 0))
317     Если ((ret = read_operand (as, a, addr, OPND1_TYPE (operands_signature), &operand1, arg)) < 0)
320       Возвращает ret
321     Если (NUM_OPERANDS (operands_signature) > 1)
322       Если ((ret = read_operand (as, a, addr, OPND2_TYPE (operands_signature), &operand2, arg)) < 0)
325         Возвращает ret
328   Выбор ветви — switch ((dwarf_expr_op_t) opcode)
330     Ветка DW_OP_lit0
330     Ветка DW_OP_lit1
330     Ветка DW_OP_lit2
331     Ветка DW_OP_lit3
331     Ветка DW_OP_lit4
331     Ветка DW_OP_lit5
332     Ветка DW_OP_lit6
332     Ветка DW_OP_lit7
332     Ветка DW_OP_lit8
333     Ветка DW_OP_lit9
333     Ветка DW_OP_lit10
333     Ветка DW_OP_lit11
334     Ветка DW_OP_lit12
334     Ветка DW_OP_lit13
334     Ветка DW_OP_lit14
335     Ветка DW_OP_lit15
335     Ветка DW_OP_lit16
335     Ветка DW_OP_lit17
336     Ветка DW_OP_lit18
336     Ветка DW_OP_lit19
336     Ветка DW_OP_lit20
337     Ветка DW_OP_lit21
337     Ветка DW_OP_lit22
337     Ветка DW_OP_lit23
338     Ветка DW_OP_lit24
338     Ветка DW_OP_lit25
338     Ветка DW_OP_lit26
339     Ветка DW_OP_lit27
339     Ветка DW_OP_lit28
339     Ветка DW_OP_lit29
340     Ветка DW_OP_lit30
340     Ветка DW_OP_lit31
341       Вызывает Debug (15, "OP_lit(%d)\n", (int) opcode - DW_OP_lit0)
342       Вызывает push (opcode - DW_OP_lit0)
343       Выходит из ближайшего цикла или switch — break;
345     Ветка DW_OP_breg0
345     Ветка DW_OP_breg1
345     Ветка DW_OP_breg2
346     Ветка DW_OP_breg3
346     Ветка DW_OP_breg4
346     Ветка DW_OP_breg5
347     Ветка DW_OP_breg6
347     Ветка DW_OP_breg7
347     Ветка DW_OP_breg8
348     Ветка DW_OP_breg9
348     Ветка DW_OP_breg10
348     Ветка DW_OP_breg11
349     Ветка DW_OP_breg12
349     Ветка DW_OP_breg13
349     Ветка DW_OP_breg14
350     Ветка DW_OP_breg15
350     Ветка DW_OP_breg16
350     Ветка DW_OP_breg17
351     Ветка DW_OP_breg18
351     Ветка DW_OP_breg19
351     Ветка DW_OP_breg20
352     Ветка DW_OP_breg21
352     Ветка DW_OP_breg22
352     Ветка DW_OP_breg23
353     Ветка DW_OP_breg24
353     Ветка DW_OP_breg25
353     Ветка DW_OP_breg26
354     Ветка DW_OP_breg27
354     Ветка DW_OP_breg28
354     Ветка DW_OP_breg29
355     Ветка DW_OP_breg30
355     Ветка DW_OP_breg31
356       Вызывает Debug (15, "OP_breg(r%d,0x%lx)\n", (int) opcode - DW_OP_breg0, (unsigned long) operand1)
358       Если ((ret = unw_get_reg (dwarf_to_cursor (c), dwarf_to_unw_regnum (opcode - DW_OP_breg0), &tmp1)) < 0)
361         Возвращает ret
362       Вызывает push (tmp1 + operand1)
363       Выходит из ближайшего цикла или switch — break;
365     Ветка DW_OP_bregx
366       Вызывает Debug (15, "OP_bregx(r%d,0x%lx)\n", (int) operand1, (unsigned long) operand2)
368       Если ((ret = unw_get_reg (dwarf_to_cursor (c), dwarf_to_unw_regnum (operand1), &tmp1)) < 0)
370         Возвращает ret
371       Вызывает push (tmp1 + operand2)
372       Выходит из ближайшего цикла или switch — break;
374     Ветка DW_OP_reg0
374     Ветка DW_OP_reg1
374     Ветка DW_OP_reg2
375     Ветка DW_OP_reg3
375     Ветка DW_OP_reg4
375     Ветка DW_OP_reg5
376     Ветка DW_OP_reg6
376     Ветка DW_OP_reg7
376     Ветка DW_OP_reg8
377     Ветка DW_OP_reg9
377     Ветка DW_OP_reg10
377     Ветка DW_OP_reg11
378     Ветка DW_OP_reg12
378     Ветка DW_OP_reg13
378     Ветка DW_OP_reg14
379     Ветка DW_OP_reg15
379     Ветка DW_OP_reg16
379     Ветка DW_OP_reg17
380     Ветка DW_OP_reg18
380     Ветка DW_OP_reg19
380     Ветка DW_OP_reg20
381     Ветка DW_OP_reg21
381     Ветка DW_OP_reg22
381     Ветка DW_OP_reg23
382     Ветка DW_OP_reg24
382     Ветка DW_OP_reg25
382     Ветка DW_OP_reg26
383     Ветка DW_OP_reg27
383     Ветка DW_OP_reg28
383     Ветка DW_OP_reg29
384     Ветка DW_OP_reg30
384     Ветка DW_OP_reg31
385       Вызывает Debug (15, "OP_reg(r%d)\n", (int) opcode - DW_OP_reg0)
386       Записывает в *valp значение dwarf_to_unw_regnum (opcode - DW_OP_reg0)
387       Записывает в *is_register значение 1
388       Возвращает 0
390     Ветка DW_OP_regx
391       Вызывает Debug (15, "OP_regx(r%d)\n", (int) operand1)
392       Записывает в *valp значение dwarf_to_unw_regnum (operand1)
393       Записывает в *is_register значение 1
394       Возвращает 0
396     Ветка DW_OP_addr
397     Ветка DW_OP_const1u
398     Ветка DW_OP_const2u
399     Ветка DW_OP_const4u
400     Ветка DW_OP_const8u
401     Ветка DW_OP_constu
402     Ветка DW_OP_const8s
403     Ветка DW_OP_consts
404       Вызывает Debug (15, "OP_const(0x%lx)\n", (unsigned long) operand1)
405       Вызывает push (operand1)
406       Выходит из ближайшего цикла или switch — break;
408     Ветка DW_OP_const1s
409       Если (operand1 & 0x80)
410         Обновляет operand1 операцией |= с ((unw_word_t) -1) << 8
411       Вызывает Debug (15, "OP_const1s(%ld)\n", (long) operand1)
412       Вызывает push (operand1)
413       Выходит из ближайшего цикла или switch — break;
415     Ветка DW_OP_const2s
416       Если (operand1 & 0x8000)
417         Обновляет operand1 операцией |= с ((unw_word_t) -1) << 16
418       Вызывает Debug (15, "OP_const2s(%ld)\n", (long) operand1)
419       Вызывает push (operand1)
420       Выходит из ближайшего цикла или switch — break;
422     Ветка DW_OP_const4s
423       Если (operand1 & 0x80000000)
424         Обновляет operand1 операцией |= с (((unw_word_t) -1) << 16) << 16
425       Вызывает Debug (15, "OP_const4s(%ld)\n", (long) operand1)
426       Вызывает push (operand1)
427       Выходит из ближайшего цикла или switch — break;
429     Ветка DW_OP_deref
430       Вызывает Debug (15, "OP_deref\n")
431       Записывает в tmp1 значение pop ()
432       Если ((ret = dwarf_readw (as, a, &tmp1, &tmp2, arg)) < 0)
433         Возвращает ret
434       Вызывает push (tmp2)
435       Выходит из ближайшего цикла или switch — break;
437     Ветка DW_OP_deref_size
438       Вызывает Debug (15, "OP_deref_size(%d)\n", (int) operand1)
439       Записывает в tmp1 значение pop ()
440       Выбор ветви — switch (operand1)
442         Ветка default
443           Вызывает Debug (1, "Unexpected DW_OP_deref_size size %d\n", (int) operand1)
445           Возвращает -UNW_EINVAL
447         Ветка 1
448           Если ((ret = dwarf_readu8 (as, a, &tmp1, &u8, arg)) < 0)
449             Возвращает ret
450           Записывает в tmp2 значение u8
451           Выходит из ближайшего цикла или switch — break;
453         Ветка 2
454           Если ((ret = dwarf_readu16 (as, a, &tmp1, &u16, arg)) < 0)
455             Возвращает ret
456           Записывает в tmp2 значение u16
457           Выходит из ближайшего цикла или switch — break;
459         Ветка 3
460         Ветка 4
461           Если ((ret = dwarf_readu32 (as, a, &tmp1, &u32, arg)) < 0)
462             Возвращает ret
463           Записывает в tmp2 значение u32
464           Если (operand1 == 3)
466             Если (dwarf_is_big_endian (as))
467               Обновляет tmp2 операцией >>= с 8
468             Иначе
469               Обновляет tmp2 операцией &= с 0xffffff
471           Выходит из ближайшего цикла или switch — break;
472         Ветка 5
473         Ветка 6
474         Ветка 7
475         Ветка 8
476           Если ((ret = dwarf_readu64 (as, a, &tmp1, &u64, arg)) < 0)
477             Возвращает ret
478           Записывает в tmp2 значение u64
479           Если (operand1 != 8)
481             Если (dwarf_is_big_endian (as))
482               Обновляет tmp2 операцией >>= с 64 - 8 * operand1
483             Иначе
484               Обновляет tmp2 операцией &= с (~ (unw_word_t) 0) << (8 * operand1)
486           Выходит из ближайшего цикла или switch — break;
488       Вызывает push (tmp2)
489       Выходит из ближайшего цикла или switch — break;
491     Ветка DW_OP_dup
492       Вызывает Debug (15, "OP_dup\n")
493       Вызывает push (pick (0))
494       Выходит из ближайшего цикла или switch — break;
496     Ветка DW_OP_drop
497       Вызывает Debug (15, "OP_drop\n")
498       Операция — (void) pop ()
499       Выходит из ближайшего цикла или switch — break;
501     Ветка DW_OP_pick
502       Вызывает Debug (15, "OP_pick(%d)\n", (int) operand1)
503       Вызывает push (pick (operand1))
504       Выходит из ближайшего цикла или switch — break;
506     Ветка DW_OP_over
507       Вызывает Debug (15, "OP_over\n")
508       Вызывает push (pick (1))
509       Выходит из ближайшего цикла или switch — break;
511     Ветка DW_OP_swap
512       Вызывает Debug (15, "OP_swap\n")
513       Записывает в tmp1 значение pop ()
514       Записывает в tmp2 значение pop ()
515       Вызывает push (tmp1)
516       Вызывает push (tmp2)
517       Выходит из ближайшего цикла или switch — break;
519     Ветка DW_OP_rot
520       Вызывает Debug (15, "OP_rot\n")
521       Записывает в tmp1 значение pop ()
522       Записывает в tmp2 значение pop ()
523       Записывает в tmp3 значение pop ()
524       Вызывает push (tmp1)
525       Вызывает push (tmp3)
526       Вызывает push (tmp2)
527       Выходит из ближайшего цикла или switch — break;
529     Ветка DW_OP_abs
530       Вызывает Debug (15, "OP_abs\n")
531       Записывает в tmp1 значение pop ()
532       Если (tmp1 & ((unw_word_t) 1 << (8 * dwarf_addr_size (as) - 1)))
533         Записывает в tmp1 значение (~tmp1 + 1)
534       Вызывает push (tmp1)
535       Выходит из ближайшего цикла или switch — break;
537     Ветка DW_OP_and
538       Вызывает Debug (15, "OP_and\n")
539       Записывает в tmp1 значение pop ()
540       Записывает в tmp2 значение pop ()
541       Вызывает push (tmp1 & tmp2)
542       Выходит из ближайшего цикла или switch — break;
544     Ветка DW_OP_div
545       Вызывает Debug (15, "OP_div\n")
546       Записывает в tmp1 значение pop ()
547       Записывает в tmp2 значение pop ()
548       Если (tmp1)
549         Записывает в tmp1 значение sword (as, tmp2) / sword (as, tmp1)
550       Вызывает push (tmp1)
551       Выходит из ближайшего цикла или switch — break;
553     Ветка DW_OP_minus
554       Вызывает Debug (15, "OP_minus\n")
555       Записывает в tmp1 значение pop ()
556       Записывает в tmp2 значение pop ()
557       Записывает в tmp1 значение tmp2 - tmp1
558       Вызывает push (tmp1)
559       Выходит из ближайшего цикла или switch — break;
561     Ветка DW_OP_mod
562       Вызывает Debug (15, "OP_mod\n")
563       Записывает в tmp1 значение pop ()
564       Записывает в tmp2 значение pop ()
565       Если (tmp1)
566         Записывает в tmp1 значение tmp2 % tmp1
567       Вызывает push (tmp1)
568       Выходит из ближайшего цикла или switch — break;
570     Ветка DW_OP_mul
571       Вызывает Debug (15, "OP_mul\n")
572       Записывает в tmp1 значение pop ()
573       Записывает в tmp2 значение pop ()
574       Если (tmp1)
575         Записывает в tmp1 значение tmp2 * tmp1
576       Вызывает push (tmp1)
577       Выходит из ближайшего цикла или switch — break;
579     Ветка DW_OP_neg
580       Вызывает Debug (15, "OP_neg\n")
581       Вызывает push (~pop () + 1)
582       Выходит из ближайшего цикла или switch — break;
584     Ветка DW_OP_not
585       Вызывает Debug (15, "OP_not\n")
586       Вызывает push (~pop ())
587       Выходит из ближайшего цикла или switch — break;
589     Ветка DW_OP_or
590       Вызывает Debug (15, "OP_or\n")
591       Записывает в tmp1 значение pop ()
592       Записывает в tmp2 значение pop ()
593       Вызывает push (tmp1 | tmp2)
594       Выходит из ближайшего цикла или switch — break;
596     Ветка DW_OP_plus
597       Вызывает Debug (15, "OP_plus\n")
598       Записывает в tmp1 значение pop ()
599       Записывает в tmp2 значение pop ()
600       Вызывает push (tmp1 + tmp2)
601       Выходит из ближайшего цикла или switch — break;
603     Ветка DW_OP_plus_uconst
604       Вызывает Debug (15, "OP_plus_uconst(%lu)\n", (unsigned long) operand1)
605       Записывает в tmp1 значение pop ()
606       Вызывает push (tmp1 + operand1)
607       Выходит из ближайшего цикла или switch — break;
609     Ветка DW_OP_shl
610       Вызывает Debug (15, "OP_shl\n")
611       Записывает в tmp1 значение pop ()
612       Записывает в tmp2 значение pop ()
613       Вызывает push (tmp2 << tmp1)
614       Выходит из ближайшего цикла или switch — break;
616     Ветка DW_OP_shr
617       Вызывает Debug (15, "OP_shr\n")
618       Записывает в tmp1 значение pop ()
619       Записывает в tmp2 значение pop ()
620       Вызывает push (tmp2 >> tmp1)
621       Выходит из ближайшего цикла или switch — break;
623     Ветка DW_OP_shra
624       Вызывает Debug (15, "OP_shra\n")
625       Записывает в tmp1 значение pop ()
626       Записывает в tmp2 значение pop ()
627       Вызывает push (sword (as, tmp2) >> tmp1)
628       Выходит из ближайшего цикла или switch — break;
630     Ветка DW_OP_xor
631       Вызывает Debug (15, "OP_xor\n")
632       Записывает в tmp1 значение pop ()
633       Записывает в tmp2 значение pop ()
634       Вызывает push (tmp1 ^ tmp2)
635       Выходит из ближайшего цикла или switch — break;
637     Ветка DW_OP_le
638       Вызывает Debug (15, "OP_le\n")
639       Записывает в tmp1 значение pop ()
640       Записывает в tmp2 значение pop ()
641       Вызывает push (sword (as, tmp2) <= sword (as, tmp1))
642       Выходит из ближайшего цикла или switch — break;
644     Ветка DW_OP_ge
645       Вызывает Debug (15, "OP_ge\n")
646       Записывает в tmp1 значение pop ()
647       Записывает в tmp2 значение pop ()
648       Вызывает push (sword (as, tmp2) >= sword (as, tmp1))
649       Выходит из ближайшего цикла или switch — break;
651     Ветка DW_OP_eq
652       Вызывает Debug (15, "OP_eq\n")
653       Записывает в tmp1 значение pop ()
654       Записывает в tmp2 значение pop ()
655       Вызывает push (sword (as, tmp2) == sword (as, tmp1))
656       Выходит из ближайшего цикла или switch — break;
658     Ветка DW_OP_lt
659       Вызывает Debug (15, "OP_lt\n")
660       Записывает в tmp1 значение pop ()
661       Записывает в tmp2 значение pop ()
662       Вызывает push (sword (as, tmp2) < sword (as, tmp1))
663       Выходит из ближайшего цикла или switch — break;
665     Ветка DW_OP_gt
666       Вызывает Debug (15, "OP_gt\n")
667       Записывает в tmp1 значение pop ()
668       Записывает в tmp2 значение pop ()
669       Вызывает push (sword (as, tmp2) > sword (as, tmp1))
670       Выходит из ближайшего цикла или switch — break;
672     Ветка DW_OP_ne
673       Вызывает Debug (15, "OP_ne\n")
674       Записывает в tmp1 значение pop ()
675       Записывает в tmp2 значение pop ()
676       Вызывает push (sword (as, tmp2) != sword (as, tmp1))
677       Выходит из ближайшего цикла или switch — break;
679     Ветка DW_OP_skip
680       Вызывает Debug (15, "OP_skip(%d)\n", (int16_t) operand1)
681       Обновляет *addr операцией += с (int16_t) operand1
682       Выходит из ближайшего цикла или switch — break;
684     Ветка DW_OP_bra
685       Вызывает Debug (15, "OP_skip(%d)\n", (int16_t) operand1)
686       Записывает в tmp1 значение pop ()
687       Если (tmp1)
688         Обновляет *addr операцией += с (int16_t) operand1
689       Выходит из ближайшего цикла или switch — break;
691     Ветка DW_OP_nop
692       Вызывает Debug (15, "OP_nop\n")
693       Выходит из ближайшего цикла или switch — break;
695     Ветка DW_OP_call2
696     Ветка DW_OP_call4
697     Ветка DW_OP_call_ref
698     Ветка DW_OP_fbreg
699     Ветка DW_OP_piece
700     Ветка DW_OP_push_object_address
701     Ветка DW_OP_xderef
702     Ветка DW_OP_xderef_size
703     Ветка default
704       Вызывает Debug (1, "Unexpected opcode 0x%x\n", opcode)
705       Возвращает -UNW_EINVAL
708 Записывает в *valp значение pop ()
709 Вызывает Debug (14, "final value = 0x%lx\n", (unsigned long) *valp)
710 Возвращает 0
```

<a id="sym-1608021"></a>

## is_cie_id

Source/ThirdParty/Android/libunwind/libunwind/src/dwarf/Gfde.c, строка 29 · function

```
int is_cie_id(unw_word_t val,int is_debug_frame)
```

AST · строки 29–38

```
34 Если (is_debug_frame)
35   Возвращает (val == (uint32_t)(-1) || val == (uint64_t)(-1))
36 Иначе
37   Возвращает (val == 0)
```

<a id="sym-1608022"></a>

## parse_cie

Source/ThirdParty/Android/libunwind/libunwind/src/dwarf/Gfde.c, строка 46 · function

```
int parse_cie(unw_addr_space_t as,unw_accessors_t * a,unw_word_t addr,const unw_proc_info_t * pi,struct dwarf_cie_info * dci,int is_debug_frame,void * arg)
```

AST с фрагментами · строки 46–224

```
50 Объявляет — uint8_t version, ch, augstr[5], fde_encoding, handler_encoding;
51 Объявляет — uint8_t address_size, segment_size;
52 Объявляет — unw_word_t len, cie_end_addr, aug_size;
53 Объявляет — uint32_t u32val;
54 Объявляет — uint64_t u64val;
55 Объявляет — size_t i;
56 Объявляет — int ret;
57 Операция — # define STR2(x) #x
58 Операция — # define STR(x) STR2(x)
65 Выбор ветви — switch (dwarf_addr_size (as))
67   Ветка 4
67     Записывает в fde_encoding значение DW_EH_PE_udata4
67     Выходит из ближайшего цикла или switch — break;
68   Ветка 8
68     Записывает в fde_encoding значение DW_EH_PE_udata8
68     Выходит из ближайшего цикла или switch — break;
69   Ветка default
69     Записывает в fde_encoding значение DW_EH_PE_omit
69     Выходит из ближайшего цикла или switch — break;
72 Записывает в dci->lsda_encoding значение DW_EH_PE_omit
73 Записывает в dci->handler значение 0
75 Если ((ret = dwarf_readu32 (as, a, &addr, &u32val, arg)) < 0)
76   Возвращает ret
78 Если (u32val != 0xffffffff)
81   Объявляет — uint32_t cie_id;
83   Объявляет — const uint32_t expected_id = (is_debug_frame) ? 0xffffffff : 0;
85   Записывает в len значение u32val
86   Записывает в cie_end_addr значение addr + len
87   Если ((ret = dwarf_readu32 (as, a, &addr, &cie_id, arg)) < 0)
88     Возвращает ret
89   Если (cie_id != expected_id)
91     Вызывает Debug (1, "Unexpected CIE id %x\n", cie_id)
92     Возвращает -UNW_EINVAL
95 Иначе
98   Объявляет — uint64_t cie_id;
101   Объявляет — const uint64_t expected_id = (is_debug_frame) ? 0xffffffffffffffffull : 0;
103   Если ((ret = dwarf_readu64 (as, a, &addr, &u64val, arg)) < 0)
104     Возвращает ret
105   Записывает в len значение u64val
106   Записывает в cie_end_addr значение addr + len
107   Если ((ret = dwarf_readu64 (as, a, &addr, &cie_id, arg)) < 0)
108     Возвращает ret
109   Если (cie_id != expected_id)
111     Вызывает Debug (1, "Unexpected CIE id %llx\n", (long long) cie_id)
112     Возвращает -UNW_EINVAL
115 Записывает в dci->cie_instr_end значение cie_end_addr
117 Если ((ret = dwarf_readu8 (as, a, &addr, &version, arg)) < 0)
118   Возвращает ret
121 Если (version != 1 && (version < DWARF_CIE_VERSION || version > DWARF_CIE_VERSION_MAX))
123   Вызывает Debug (1, "Got CIE version %u, expected version 1 or between " STR (DWARF_CIE_VERSION) " and " STR (DWARF_CIE_VERSION_MAX) "\n", version); return -UNW_EBADVERSION
129 Вызывает memset (augstr, 0, sizeof (augstr))
130 Цикл — for (i = 0;;)
132   Если ((ret = dwarf_readu8 (as, a, &addr, &ch, arg)) < 0)
133     Возвращает ret
135   Если (!ch)
136     Выходит из ближайшего цикла или switch — break;
138   Если (i < sizeof (augstr) - 1)
139     Записывает в augstr[i++] значение ch
142 Если (version > 3)
144   Если ((ret = dwarf_readu8(as, a, &addr, &address_size, arg)) < 0)
145     Возвращает ret
147   Если ((ret = dwarf_readu8(as, a, &addr, &segment_size, arg)) < 0)
148     Возвращает ret
151 Если ((ret = dwarf_read_uleb128 (as, a, &addr, &dci->code_align, arg)) < 0 || (ret = dwarf_read_sleb128 (as, a, &addr, &dci->data_align, arg)) < 0)
153   Возвращает ret
156 Если (version == 1)
158   Если ((ret = dwarf_readu8 (as, a, &addr, &ch, arg)) < 0)
159     Возвращает ret
160   Записывает в dci->ret_addr_column значение ch
162 Иначе
162   Если ((ret = dwarf_read_uleb128 (as, a, &addr, &dci->ret_addr_column, arg)) < 0)
164     Возвращает ret
166 Записывает в i значение 0
167 Если (augstr[0] == 'z')
169   Записывает в dci->sized_augmentation значение 1
170   Если ((ret = dwarf_read_uleb128 (as, a, &addr, &aug_size, arg)) < 0)
171     Возвращает ret
172   Операция — i++
175 Цикл — for (; i < sizeof (augstr) && augstr[i]; ++i)
176   Выбор ветви — switch (augstr[i])
178     Ветка 'L'
180       Если ((ret = dwarf_readu8 (as, a, &addr, &ch, arg)) < 0)
181         Возвращает ret
182       Записывает в dci->lsda_encoding значение ch
183       Выходит из ближайшего цикла или switch — break;
185     Ветка 'R'
187       Если ((ret = dwarf_readu8 (as, a, &addr, &fde_encoding, arg)) < 0)
188         Возвращает ret
189       Выходит из ближайшего цикла или switch — break;
191     Ветка 'P'
193       Если ((ret = dwarf_readu8 (as, a, &addr, &handler_encoding, arg)) < 0)
194         Возвращает ret
195       Если ((ret = dwarf_read_encoded_pointer (as, a, &addr, handler_encoding, pi, &dci->handler, arg)) < 0)
197         Возвращает ret
198       Выходит из ближайшего цикла или switch — break;
200     Ветка 'S'
202       Записывает в dci->signal_frame значение 1
206       Записывает в dci->have_abi_marker значение 1
207       Выходит из ближайшего цикла или switch — break;
209     Ветка default
210       Вызывает Debug (1, "Unexpected augmentation string `%s'\n", augstr)
211       Если (dci->sized_augmentation)
214         Переходит к метке — goto done;
215       Иначе
216         Возвращает -UNW_EINVAL
218 Операция — done: dci->fde_encoding = fde_encoding;
220 Записывает в dci->cie_instr_start значение addr
221 Вызывает Debug (15, "CIE parsed OK, augmentation = \"%s\", handler=0x%lx\n", augstr, (long) dci->handler)
223 Возвращает 0
```

<a id="sym-1608023"></a>

## dwarf_extract_proc_info_from_fde

Source/ThirdParty/Android/libunwind/libunwind/src/dwarf/Gfde.c, строка 232 · function

```
HIDDEN int dwarf_extract_proc_info_from_fde(unw_addr_space_t as,unw_accessors_t * a,unw_word_t * addrp,unw_proc_info_t * pi,unw_word_t base,int need_unwind_info,int is_debug_frame,void * arg)
```

AST · строки 232–369

```
238 Объявляет — unw_word_t fde_end_addr, cie_addr, cie_offset_addr, aug_end_addr = 0;
239 Объявляет — unw_word_t start_ip, ip_range, aug_size, addr = *addrp;
240 Объявляет — int ret, ip_range_encoding;
241 Объявляет — struct dwarf_cie_info dci;
242 Объявляет — uint64_t u64val;
243 Объявляет — uint32_t u32val;
245 Вызывает Debug (12, "FDE @ 0x%lx\n", (long) addr)
247 Вызывает memset (&dci, 0, sizeof (dci))
249 Если ((ret = dwarf_readu32 (as, a, &addr, &u32val, arg)) < 0)
250   Возвращает ret
252 Если (u32val != 0xffffffff)
254   Объявляет — int32_t cie_offset = 0;
258   Если (u32val == 0)
259     Возвращает -UNW_ENOINFO
263   Записывает в *addrp значение fde_end_addr = addr + u32val
264   Записывает в cie_offset_addr значение addr
266   Если ((ret = dwarf_reads32 (as, a, &addr, &cie_offset, arg)) < 0)
267     Возвращает ret
269   Если (is_cie_id (cie_offset, is_debug_frame))
271     Возвращает 0
273   Если (is_debug_frame)
274     Записывает в cie_addr значение base + cie_offset
275   Иначе
280     Записывает в cie_addr значение cie_offset_addr - cie_offset
282 Иначе
284   Объявляет — int64_t cie_offset = 0;
288   Если ((ret = dwarf_readu64 (as, a, &addr, &u64val, arg)) < 0)
289     Возвращает ret
291   Записывает в *addrp значение fde_end_addr = addr + u64val
292   Записывает в cie_offset_addr значение addr
294   Если ((ret = dwarf_reads64 (as, a, &addr, &cie_offset, arg)) < 0)
295     Возвращает ret
297   Если (is_cie_id (cie_offset, is_debug_frame))
299     Возвращает 0
301   Если (is_debug_frame)
302     Записывает в cie_addr значение base + cie_offset
303   Иначе
308     Записывает в cie_addr значение (unw_word_t) ((uint64_t) cie_offset_addr - cie_offset)
311 Вызывает Debug (15, "looking for CIE at address %lx\n", (long) cie_addr)
313 Если ((ret = parse_cie (as, a, cie_addr, pi, &dci, is_debug_frame, arg)) < 0)
314   Возвращает ret
318 Записывает в ip_range_encoding значение dci.fde_encoding & DW_EH_PE_FORMAT_MASK
320 Если ((ret = dwarf_read_encoded_pointer (as, a, &addr, dci.fde_encoding, pi, &start_ip, arg)) < 0 || (ret = dwarf_read_encoded_pointer (as, a, &addr, ip_range_encoding, pi, &ip_range, arg)) < 0)
324   Возвращает ret
325 Записывает в pi->start_ip значение start_ip
326 Записывает в pi->end_ip значение start_ip + ip_range
327 Записывает в pi->handler значение dci.handler
329 Если (dci.sized_augmentation)
331   Если ((ret = dwarf_read_uleb128 (as, a, &addr, &aug_size, arg)) < 0)
332     Возвращает ret
333   Записывает в aug_end_addr значение addr + aug_size
336 Если ((ret = dwarf_read_encoded_pointer (as, a, &addr, dci.lsda_encoding, pi, &pi->lsda, arg)) < 0)
338   Возвращает ret
340 Вызывает Debug (15, "FDE covers IP 0x%lx-0x%lx, LSDA=0x%lx\n", (long) pi->start_ip, (long) pi->end_ip, (long) pi->lsda)
343 Если (need_unwind_info)
345   Записывает в pi->format значение UNW_INFO_FORMAT_TABLE
346   Записывает в pi->unwind_info_size значение sizeof (dci)
347   Записывает в pi->unwind_info значение mempool_alloc (&dwarf_cie_info_pool)
348   Если (!pi->unwind_info)
349     Возвращает -UNW_ENOMEM
351   Если (dci.have_abi_marker)
353     Если ((ret = dwarf_readu16 (as, a, &addr, &dci.abi, arg)) < 0 || (ret = dwarf_readu16 (as, a, &addr, &dci.tag, arg)) < 0)
355       Возвращает ret
356     Вызывает Debug (13, "Found ABI marker = (abi=%u, tag=%u)\n", dci.abi, dci.tag)
360   Если (dci.sized_augmentation)
361     Записывает в dci.fde_instr_start значение aug_end_addr
362   Иначе
363     Записывает в dci.fde_instr_start значение addr
364   Записывает в dci.fde_instr_end значение fde_end_addr
366   Вызывает memcpy (pi->unwind_info, &dci, sizeof (dci))
368 Возвращает 0
```

<a id="sym-1608024"></a>

## ALIAS

Source/ThirdParty/Android/libunwind/libunwind/src/dwarf/Gfind_proc_info-lsb.c, строка 54 · prototype

```
ALIAS(dwarf_search_unwind_table)
```

Реализация для этой записи пока не установлена.

<a id="sym-1608025"></a>

## linear_search

Source/ThirdParty/Android/libunwind/libunwind/src/dwarf/Gfind_proc_info-lsb.c, строка 65 · function

```
int linear_search(unw_addr_space_t as,unw_word_t ip,unw_word_t eh_frame_start,unw_word_t eh_frame_end,unw_word_t fde_count,unw_proc_info_t * pi,int need_unwind_info,void * arg)
```

AST · строки 65–97

```
70 Объявляет — unw_accessors_t *a = unw_get_accessors_int (unw_local_addr_space);
71 Объявляет — unw_word_t i = 0, fde_addr, addr = eh_frame_start;
72 Объявляет — int ret;
74 Цикл с условием — while (i++ < fde_count && addr < eh_frame_end)
76   Записывает в fde_addr значение addr
77   Если ((ret = dwarf_extract_proc_info_from_fde (as, a, &addr, pi, eh_frame_start, 0, 0, arg)) < 0)
80     Возвращает ret
82   Если (ip >= pi->start_ip && ip < pi->end_ip)
84     Если (!need_unwind_info)
85       Возвращает 1
86     Записывает в addr значение fde_addr
87     Если ((ret = dwarf_extract_proc_info_from_fde (as, a, &addr, pi, eh_frame_start, need_unwind_info, 0, arg)) < 0)
92       Возвращает ret
93     Возвращает 1
96 Возвращает -UNW_ENOINFO
```

<a id="sym-1608026"></a>

## load_debug_frame

Source/ThirdParty/Android/libunwind/libunwind/src/dwarf/Gfind_proc_info-lsb.c, строка 110 · function

```
int load_debug_frame(const char * file,char ** buf,size_t * bufsize,int is_local,unw_word_t segbase,unw_word_t * load_offset)
```

Текст тела в диапазоне Ctags · строки 110–212

```
113 Строка реализации — struct elf_image ei;
114 Строка реализации — Elf_W (Ehdr) *ehdr;
115 Строка реализации — Elf_W (Phdr) *phdr;
116 Строка реализации — Elf_W (Shdr) *shdr;
117 Строка реализации — int i;
118 Строка реализации — int ret;
120 Строка реализации — ei.image = NULL;
121 Строка реализации — *load_offset = 0;
123 Строка реализации — ret = elf_w (load_debuglink) (file, &ei, is_local);
124 Условие в исходнике — if (ret != 0)
125 Возвращает — return ret;
127 Строка реализации — shdr = elf_w (find_section) (&ei, ".debug_frame");
128 Условие в исходнике — if (!shdr ||
129 Строка реализации — (shdr->sh_offset + shdr->sh_size > ei.size))
131 Строка реализации — munmap(ei.image, ei.size);
132 Возвращает — return 1;
135 Директива препроцессора — #if defined(SHF_COMPRESSED)
136 Условие в исходнике — if (shdr->sh_flags & SHF_COMPRESSED)
138 Строка реализации — unsigned long destSize;
139 Строка реализации — Elf_W (Chdr) *chdr = (shdr->sh_offset + ei.image);
140 Директива препроцессора — #ifdef HAVE_ZLIB
141 Условие в исходнике — if (chdr->ch_type == ELFCOMPRESS_ZLIB)
143 Строка реализации — *bufsize = destSize = chdr->ch_size;
145 Строка реализации — GET_MEMORY (*buf, *bufsize);
146 Условие в исходнике — if (!*buf)
148 Строка реализации — Debug (2, "failed to allocate zlib .debug_frame buffer, skipping\n");
149 Строка реализации — munmap(ei.image, ei.size);
150 Возвращает — return 1;
153 Строка реализации — ret = uncompress((unsigned char *)*buf, &destSize,
154 Строка реализации — shdr->sh_offset + ei.image + sizeof(*chdr),
155 Строка реализации — shdr->sh_size - sizeof(*chdr));
156 Условие в исходнике — if (ret != Z_OK)
158 Строка реализации — Debug (2, "failed to decompress zlib .debug_frame, skipping\n");
159 Строка реализации — munmap(*buf, *bufsize);
160 Строка реализации — munmap(ei.image, ei.size);
161 Возвращает — return 1;
164 Строка реализации — Debug (4, "read %zd->%zd bytes of .debug_frame from offset %zd\n",
165 Строка реализации — shdr->sh_size, *bufsize, shdr->sh_offset);
167 Альтернативная ветвь — else
168 Директива препроцессора — #endif /* HAVE_ZLIB */
170 Строка реализации — Debug (2, "unknown compression type %d, skipping\n",
171 Строка реализации — chdr->ch_type);
172 Строка реализации — munmap(ei.image, ei.size);
173 Возвращает — return 1;
176 Альтернативная ветвь — else
178 Директива препроцессора — #endif
179 Строка реализации — *bufsize = shdr->sh_size;
181 Строка реализации — GET_MEMORY (*buf, *bufsize);
182 Условие в исходнике — if (!*buf)
184 Строка реализации — Debug (2, "failed to allocate .debug_frame buffer, skipping\n");
185 Строка реализации — munmap(ei.image, ei.size);
186 Возвращает — return 1;
189 Строка реализации — memcpy(*buf, shdr->sh_offset + ei.image, *bufsize);
191 Строка реализации — Debug (4, "read %zd bytes of .debug_frame from offset %zd\n",
192 Строка реализации — *bufsize, shdr->sh_offset);
193 Директива препроцессора — #if defined(SHF_COMPRESSED)
195 Директива препроцессора — #endif
197 Строка реализации — ehdr = ei.image;
198 Строка реализации — phdr = (Elf_W (Phdr) *) ((char *) ei.image + ehdr->e_phoff);
200 Цикл — for (i = 0; i < ehdr->e_phnum; ++i)
201 Условие в исходнике — if (phdr[i].p_type == PT_LOAD)
203 Строка реализации — *load_offset = segbase - phdr[i].p_vaddr;
205 Строка реализации — Debug (4, "%s load offset is 0x%zx\n", file, *load_offset);
207 Строка реализации — break;
210 Строка реализации — munmap(ei.image, ei.size);
211 Возвращает — return 0;
```

<a id="sym-1608027"></a>

## find_binary_for_address

Source/ThirdParty/Android/libunwind/libunwind/src/dwarf/Gfind_proc_info-lsb.c, строка 219 · function

```
int find_binary_for_address(unw_word_t ip,char * name,size_t name_size)
```

AST · строки 219–247

```
221 Ветка препроцессора — #if defined(__linux__) && (!UNW_REMOTE_ONLY)
222   Объявляет — struct map_iterator mi;
223   Объявляет — int found = 0;
224   Объявляет — int pid = getpid ();
225   Объявляет — unsigned long segbase, mapoff, hi;
227   Если (maps_init (&mi, pid) != 0)
228     Возвращает 1
230   Цикл с условием — while (maps_next (&mi, &segbase, &hi, &mapoff, NULL))
231     Если (ip >= segbase && ip < hi)
233       Объявляет — size_t len = strlen (mi.path);
235       Если (len + 1 <= name_size)
237         Вызывает memcpy (name, mi.path, len + 1)
238         Записывает в found значение 1
240       Выходит из ближайшего цикла или switch — break;
242   Вызывает maps_close (&mi)
243   Возвращает !found
246 Возвращает 1
```

<a id="sym-1608028"></a>

## locate_debug_info

Source/ThirdParty/Android/libunwind/libunwind/src/dwarf/Gfind_proc_info-lsb.c, строка 253 · function

```
struct:unw_debug_frame_list * locate_debug_info(unw_addr_space_t as,unw_word_t addr,unw_word_t segbase,const char * dlname,unw_word_t start,unw_word_t end)
```

AST с фрагментами · строки 253–313

```
256 Объявляет — struct unw_debug_frame_list *w, *fdesc = 0;
257 Объявляет — char path[PATH_MAX];
258 Объявляет — char *name = path;
259 Объявляет — int err;
260 Объявляет — char *buf;
261 Объявляет — size_t bufsize;
262 Объявляет — unw_word_t load_offset;
266 Цикл — for (w = as->debug_frames; w; w = w->next)
268   Вызывает Debug (4, "checking %p: %lx-%lx\n", w, (long)w->start, (long)w->end)
269   Если (addr >= w->start && addr < w->end)
270     Возвращает w
276 Если (strcmp (dlname, "") == 0)
278   Записывает в err значение find_binary_for_address (addr, name, sizeof(path))
279   Если (err)
281     Вызывает Debug (15, "tried to locate binary for 0x%" PRIx64 ", but no luck\n", (uint64_t) addr)
283     Возвращает 0
286 Иначе
287   Записывает в name значение (char*) dlname
289 Записывает в err значение load_debug_frame (name, &buf, &bufsize, as == unw_local_addr_space, segbase, &load_offset)
292 Если (!err)
294   Вызывает GET_MEMORY (fdesc, sizeof (struct unw_debug_frame_list))
295   Если (!fdesc)
297     Вызывает Debug (2, "failed to allocate frame list entry\n")
298     Возвращает 0
301   Записывает в fdesc->start значение start
302   Записывает в fdesc->end значение end
303   Записывает в fdesc->load_offset значение load_offset
304   Записывает в fdesc->debug_frame значение buf
305   Записывает в fdesc->debug_frame_size значение bufsize
306   Записывает в fdesc->index значение NULL
307   Записывает в fdesc->next значение as->debug_frames
309   Записывает в as->debug_frames значение fdesc
312 Возвращает fdesc
```

<a id="sym-1608029"></a>

## debug_frame_index_make

Source/ThirdParty/Android/libunwind/libunwind/src/dwarf/Gfind_proc_info-lsb.c, строка 316 · function

```
size_t debug_frame_index_make(struct unw_debug_frame_list * fdesc)
```

AST · строки 316–400

```
318 Объявляет — unw_accessors_t *a = unw_get_accessors_int (unw_local_addr_space);
319 Объявляет — char *buf = fdesc->debug_frame;
320 Объявляет — size_t bufsize = fdesc->debug_frame_size;
321 Объявляет — unw_word_t addr = (unw_word_t) (uintptr_t) buf;
322 Объявляет — size_t count = 0;
324 Цикл с условием — while (addr < (unw_word_t) (uintptr_t) (buf + bufsize))
326   Объявляет — unw_word_t item_start = addr, item_end = 0;
327   Объявляет — uint32_t u32val = 0;
328   Объявляет — uint64_t cie_id = 0;
329   Объявляет — uint64_t id_for_cie;
331   Вызывает dwarf_readu32 (unw_local_addr_space, a, &addr, &u32val, NULL)
333   Если (u32val == 0)
334     Выходит из ближайшего цикла или switch — break;
336   Если (u32val != 0xffffffff)
338     Объявляет — uint32_t cie_id32 = 0;
340     Записывает в item_end значение addr + u32val
341     Вызывает dwarf_readu32 (unw_local_addr_space, a, &addr, &cie_id32, NULL)
342     Записывает в cie_id значение cie_id32
343     Записывает в id_for_cie значение 0xffffffff
345   Иначе
347     Объявляет — uint64_t u64val = 0;
350     Вызывает dwarf_readu64 (unw_local_addr_space, a, &addr, &u64val, NULL)
351     Записывает в item_end значение addr + u64val
353     Вызывает dwarf_readu64 (unw_local_addr_space, a, &addr, &cie_id, NULL)
354     Записывает в id_for_cie значение 0xffffffffffffffffull
359   Если (cie_id == id_for_cie)
361     Операция — ;
364   Иначе
366     Объявляет — unw_word_t fde_addr = item_start;
367     Объявляет — unw_proc_info_t this_pi;
368     Объявляет — int err;
372     Записывает в err значение dwarf_extract_proc_info_from_fde (unw_local_addr_space, a, &fde_addr, &this_pi, (uintptr_t) buf, 0, 1, NULL)
378     Если (!err)
380       Вызывает Debug (15, "start_ip = %lx, end_ip = %lx\n", (long) this_pi.start_ip, (long) this_pi.end_ip)
383       Если (fdesc->index)
385         Объявляет — struct table_entry *e = &fdesc->index[count];
387         Записывает в e->fde_offset значение item_start - (unw_word_t) (uintptr_t) buf
388         Записывает в e->start_ip_offset значение this_pi.start_ip
391       Операция — count++
397   Записывает в addr значение item_end
399 Возвращает count
```

<a id="sym-1608030"></a>

## debug_frame_index_sort

Source/ThirdParty/Android/libunwind/libunwind/src/dwarf/Gfind_proc_info-lsb.c, строка 403 · function

```
void debug_frame_index_sort(struct unw_debug_frame_list * fdesc)
```

AST · строки 403–429

```
405 Объявляет — size_t i, j, k, n = fdesc->index_size / sizeof (*fdesc->index);
406 Объявляет — struct table_entry *a = fdesc->index;
407 Объявляет — struct table_entry t;
412 Цикл — for (k = n / 2; k > 0; k /= 2)
414   Цикл — for (i = k; i < n; i++)
416     Записывает в t значение a[i]
418     Цикл — for (j = i; j >= k; j -= k)
420       Если (t.start_ip_offset >= a[j - k].start_ip_offset)
421         Выходит из ближайшего цикла или switch — break;
423       Записывает в a[j] значение a[j - k]
426     Записывает в a[j] значение t
```

<a id="sym-1608031"></a>

## dwarf_find_debug_frame

Source/ThirdParty/Android/libunwind/libunwind/src/dwarf/Gfind_proc_info-lsb.c, строка 432 · function

```
int dwarf_find_debug_frame(int found,unw_dyn_info_t * di_debug,unw_word_t ip,unw_word_t segbase,const char * obj_name,unw_word_t start,unw_word_t end)
```

AST · строки 432–514

```
436 Объявляет — unw_dyn_info_t *di = di_debug;
437 Объявляет — struct unw_debug_frame_list *fdesc;
439 Вызывает Debug (15, "Trying to find .debug_frame for %s\n", obj_name)
441 Записывает в fdesc значение locate_debug_info (unw_local_addr_space, ip, segbase, obj_name, start, end)
444 Если (!fdesc)
446   Вызывает Debug (15, "couldn't load .debug_frame\n")
447   Возвращает found
450 Вызывает Debug (15, "loaded .debug_frame\n")
452 Если (fdesc->debug_frame_size == 0)
454   Вызывает Debug (15, "zero-length .debug_frame\n")
455   Возвращает found
460 Если (!fdesc->index)
465   Объявляет — size_t count = debug_frame_index_make (fdesc);
467   Если (!count)
469     Вызывает Debug (15, "no CIE/FDE found in .debug_frame\n")
470     Возвращает found
473   Записывает в fdesc->index_size значение count * sizeof (*fdesc->index)
474   Вызывает GET_MEMORY (fdesc->index, fdesc->index_size)
476   Если (!fdesc->index)
478     Вызывает Debug (15, "couldn't allocate a frame index table\n")
479     Записывает в fdesc->index_size значение 0
480     Возвращает found
485   Вызывает debug_frame_index_make (fdesc)
486   Вызывает debug_frame_index_sort (fdesc)
497 Записывает в di->format значение UNW_INFO_FORMAT_TABLE
498 Записывает в di->start_ip значение fdesc->start
499 Записывает в di->end_ip значение fdesc->end
500 Записывает в di->load_offset значение fdesc->load_offset
501 Записывает в di->u.ti.name_ptr значение (unw_word_t) (uintptr_t) obj_name
502 Записывает в di->u.ti.table_data значение (unw_word_t *) fdesc
503 Записывает в di->u.ti.table_len значение sizeof (*fdesc) / sizeof (unw_word_t)
504 Записывает в di->u.ti.segbase значение segbase
506 Записывает в found значение 1
507 Вызывает Debug (15, "found debug_frame table `%s': segbase=0x%lx, len=%lu, " "gp=0x%lx, table_data=0x%lx\n", (char *) (uintptr_t) di->u.ti.name_ptr, (long) di->u.ti.segbase, (long) di->u.ti.table_len, (long) di->gp, (long) di->u.ti.table_data)
513 Возвращает found
```

<a id="sym-1608032"></a>

## dwarf_find_eh_frame_section

Source/ThirdParty/Android/libunwind/libunwind/src/dwarf/Gfind_proc_info-lsb.c, строка 521 · function

```
Addr dwarf_find_eh_frame_section(struct dl_phdr_info * info)
```

AST с фрагментами · строки 521–555

```
523 Объявляет — int rc;
524 Объявляет — struct elf_image ei;
525 Обновляет Elf_W (Addr) операцией eh_frame = с 0
526 Операция — Elf_W (Shdr)* shdr
527 Объявляет — const char *file = info->dlpi_name;
528 Объявляет — char exepath[PATH_MAX];
530 Если (strlen(file) == 0)
532   Вызывает tdep_get_exe_image_path(exepath)
533   Записывает в file значение exepath
536 Вызывает Debug (1, "looking for .eh_frame section in %s\n", file)
539 Записывает в rc значение elf_map_image (&ei, file)
540 Если (rc != 0)
541   Возвращает 0
543 Записывает в shdr значение elf_w (find_section) (&ei, ".eh_frame")
544 Если (!shdr)
545   Переходит к метке — goto out;
547 Записывает в eh_frame значение shdr->sh_addr + info->dlpi_addr
548 Вызывает Debug (4, "found .eh_frame at address %lx\n", eh_frame)
551 Операция — out: munmap (ei.image, ei.size);
554 Возвращает eh_frame
```

<a id="sym-1608033"></a>

## dwarf_callback

Source/ThirdParty/Android/libunwind/libunwind/src/dwarf/Gfind_proc_info-lsb.c, строка 573 · function

```
HIDDEN int dwarf_callback(struct dl_phdr_info * info,size_t size,void * ptr)
```

AST с фрагментами · строки 573–787

```
575 Объявляет — struct dwarf_callback_data *cb_data = ptr;
576 Объявляет — unw_dyn_info_t *di = &cb_data->di;
577 Объявляет — const Elf_W(Phdr) *phdr, *p_eh_hdr, *p_dynamic, *p_text;
578 Объявляет — unw_word_t addr, eh_frame_start, eh_frame_end, fde_count, ip;
579 Вызывает Elf_W(Addr)
579 Операция — load_base, max_load_addr = 0
580 Объявляет — int ret, need_unwind_info = cb_data->need_unwind_info;
581 Объявляет — unw_proc_info_t *pi = cb_data->pi;
582 Объявляет — struct dwarf_eh_frame_hdr *hdr = NULL;
583 Объявляет — unw_accessors_t *a;
584 Объявляет — long n;
585 Объявляет — int found = 0;
586 Объявляет — struct dwarf_eh_frame_hdr synth_eh_frame_hdr;
587 Ветка препроцессора — #ifdef CONFIG_DEBUG_FRAME
588   Объявляет — unw_word_t start, end;
591 Записывает в ip значение cb_data->ip
594 Если (size < offsetof (struct dl_phdr_info, dlpi_phnum) + sizeof (info->dlpi_phnum))
596   Возвращает -1
598 Вызывает Debug (15, "checking %s, base=0x%lx)\n", info->dlpi_name, (long) info->dlpi_addr)
601 Записывает в phdr значение info->dlpi_phdr
602 Записывает в load_base значение info->dlpi_addr
603 Записывает в p_text значение NULL
604 Записывает в p_eh_hdr значение NULL
605 Записывает в p_dynamic значение NULL
609 Цикл — for (n = info->dlpi_phnum; --n >= 0; phdr++)
611   Если (phdr->p_type == PT_LOAD)
613     Обновляет Elf_W(Addr) операцией vaddr = с phdr->p_vaddr + load_base
615     Если (ip >= vaddr && ip < vaddr + phdr->p_memsz)
616       Записывает в p_text значение phdr
618     Если (vaddr + phdr->p_filesz > max_load_addr)
619       Записывает в max_load_addr значение vaddr + phdr->p_filesz
621   Иначе
621     Если (phdr->p_type == PT_GNU_EH_FRAME)
622       Записывает в p_eh_hdr значение phdr
623   Ветка препроцессора — #if defined __sun
624     Объявляет — else if (phdr->p_type == PT_SUNW_UNWIND)
625     Записывает в p_eh_hdr значение phdr
627   Объявляет — else if (phdr->p_type == PT_DYNAMIC)
628   Записывает в p_dynamic значение phdr
631 Если (!p_text)
632   Возвращает 0
634 Если (p_eh_hdr)
636   Записывает в hdr значение (struct dwarf_eh_frame_hdr *) (p_eh_hdr->p_vaddr + load_base)
638 Иначе
640   Вызывает Elf_W (Addr)
640   Операция — eh_frame
641   Вызывает Debug (1, "no .eh_frame_hdr section found\n")
642   Записывает в eh_frame значение dwarf_find_eh_frame_section (info)
643   Если (eh_frame)
645     Вызывает Debug (1, "using synthetic .eh_frame_hdr section for %s\n", info->dlpi_name)
647     Записывает в synth_eh_frame_hdr.version значение DW_EH_VERSION
648     Записывает в synth_eh_frame_hdr.eh_frame_ptr_enc значение DW_EH_PE_absptr | ((sizeof(Elf_W (Addr)) == 4) ? DW_EH_PE_udata4 : DW_EH_PE_udata8)
650     Записывает в synth_eh_frame_hdr.fde_count_enc значение DW_EH_PE_omit
651     Записывает в synth_eh_frame_hdr.table_enc значение DW_EH_PE_omit
652     Записывает в synth_eh_frame_hdr.eh_frame значение eh_frame
653     Записывает в hdr значение &synth_eh_frame_hdr
657 Если (hdr)
659   Если (p_dynamic)
664     Операция — Elf_W(Dyn) *dyn = (Elf_W(Dyn) *)(p_dynamic->p_vaddr + load_base)
665     Цикл — for (; dyn->d_tag != DT_NULL; ++dyn)
666       Если (dyn->d_tag == DT_PLTGOT)
670         Записывает в di->gp значение dyn->d_un.d_ptr
671         Выходит из ближайшего цикла или switch — break;
674   Иначе
678     Записывает в di->gp значение 0
679   Записывает в pi->gp значение di->gp
681   Если (hdr->version != DW_EH_VERSION)
683     Вызывает Debug (1, "table `%s' has unexpected version %d\n", info->dlpi_name, hdr->version)
685     Возвращает 0
688   Записывает в a значение unw_get_accessors_int (unw_local_addr_space)
689   Записывает в addr значение (unw_word_t) (uintptr_t) (&hdr->eh_frame)
692   Если ((ret = dwarf_read_encoded_pointer (unw_local_addr_space, a, &addr, hdr->eh_frame_ptr_enc, pi, &eh_frame_start, NULL)) < 0)
695     Возвращает ret
698   Если ((ret = dwarf_read_encoded_pointer (unw_local_addr_space, a, &addr, hdr->fde_count_enc, pi, &fde_count, NULL)) < 0)
701     Возвращает ret
703   Если (hdr->table_enc != (DW_EH_PE_datarel | DW_EH_PE_sdata4))
707     Если (hdr->table_enc == DW_EH_PE_omit)
709       Вызывает Debug (4, "table `%s' lacks search table; doing linear search\n", info->dlpi_name)
712     Иначе
714       Вызывает Debug (4, "table `%s' has encoding 0x%x; doing linear search\n", info->dlpi_name, hdr->table_enc)
718     Записывает в eh_frame_end значение max_load_addr
720     Если (hdr->fde_count_enc == DW_EH_PE_omit)
721       Записывает в fde_count значение ~0UL
722     Если (hdr->eh_frame_ptr_enc == DW_EH_PE_omit)
723       Вызывает abort ()
725     Вызывает Debug (1, "eh_frame_start = %lx eh_frame_end = %lx\n", eh_frame_start, eh_frame_end)
730     Записывает в found значение linear_search (unw_local_addr_space, ip, eh_frame_start, eh_frame_end, fde_count, pi, need_unwind_info, NULL)
733     Если (found != 1)
734       Записывает в found значение 0
735     Иначе
736       Записывает в cb_data->single_fde значение 1
738   Иначе
740     Записывает в di->format значение UNW_INFO_FORMAT_REMOTE_TABLE
741     Записывает в di->start_ip значение p_text->p_vaddr + load_base
742     Записывает в di->end_ip значение p_text->p_vaddr + load_base + p_text->p_memsz
743     Записывает в di->u.rti.name_ptr значение (unw_word_t) (uintptr_t) info->dlpi_name
744     Записывает в di->u.rti.table_data значение addr
745     Вызывает assert (sizeof (struct table_entry) % sizeof (unw_word_t) == 0)
746     Записывает в di->u.rti.table_len значение (fde_count * sizeof (struct table_entry) / sizeof (unw_word_t))
750     Записывает в di->u.rti.segbase значение (unw_word_t) (uintptr_t) hdr
752     Записывает в found значение 1
753     Вызывает Debug (15, "found table `%s': segbase=0x%lx, len=%lu, gp=0x%lx, " "table_data=0x%lx\n", (char *) (uintptr_t) di->u.rti.name_ptr, (long) di->u.rti.segbase, (long) di->u.rti.table_len, (long) di->gp, (long) di->u.rti.table_data)
760 Ветка препроцессора — #ifdef CONFIG_DEBUG_FRAME
763   Записывает в start значение (unw_word_t) -1
764   Записывает в end значение 0
766   Цикл — for (n = 0; n < info->dlpi_phnum; n++)
768     Если (info->dlpi_phdr[n].p_type == PT_LOAD)
770       Объявляет — unw_word_t seg_start = info->dlpi_addr + info->dlpi_phdr[n].p_vaddr;
771       Объявляет — unw_word_t seg_end = seg_start + info->dlpi_phdr[n].p_memsz;
773       Если (seg_start < start)
774         Записывает в start значение seg_start
776       Если (seg_end > end)
777         Записывает в end значение seg_end
781   Записывает в found значение dwarf_find_debug_frame (found, &cb_data->di_debug, ip, info->dlpi_addr, info->dlpi_name, start, end)
786 Возвращает found
```

<a id="sym-1608034"></a>

## dwarf_find_proc_info

Source/ThirdParty/Android/libunwind/libunwind/src/dwarf/Gfind_proc_info-lsb.c, строка 790 · function

```
HIDDEN int dwarf_find_proc_info(unw_addr_space_t as,unw_word_t ip,unw_proc_info_t * pi,int need_unwind_info,void * arg)
```

AST · строки 790–831

```
793 Объявляет — struct dwarf_callback_data cb_data;
794 Объявляет — intrmask_t saved_mask;
795 Объявляет — int ret;
797 Вызывает Debug (14, "looking for IP=0x%lx\n", (long) ip)
799 Вызывает memset (&cb_data, 0, sizeof (cb_data))
800 Записывает в cb_data.ip значение ip
801 Записывает в cb_data.pi значение pi
802 Записывает в cb_data.need_unwind_info значение need_unwind_info
803 Записывает в cb_data.di.format значение -1
804 Записывает в cb_data.di_debug.format значение -1
806 Вызывает SIGPROCMASK (SIG_SETMASK, &unwi_full_mask, &saved_mask)
807 Записывает в ret значение dl_iterate_phdr (dwarf_callback, &cb_data)
808 Вызывает SIGPROCMASK (SIG_SETMASK, &saved_mask, NULL)
810 Если (ret > 0)
812   Если (cb_data.single_fde)
814     Возвращает 0
817   Если (cb_data.di.format != -1)
818     Записывает в ret значение dwarf_search_unwind_table_int (as, ip, &cb_data.di, pi, need_unwind_info, arg)
820   Иначе
821     Записывает в ret значение -UNW_ENOINFO
823   Если (ret == -UNW_ENOINFO && cb_data.di_debug.format != -1)
824     Записывает в ret значение dwarf_search_unwind_table_int (as, ip, &cb_data.di_debug, pi, need_unwind_info, arg)
827 Иначе
828   Записывает в ret значение -UNW_ENOINFO
830 Возвращает ret
```

<a id="sym-1608035"></a>

## lookup

Source/ThirdParty/Android/libunwind/libunwind/src/dwarf/Gfind_proc_info-lsb.c, строка 834 · function

```
const struct table_entry * lookup(const struct table_entry * table,size_t table_size,int32_t rel_ip)
```

AST · строки 834–855

```
836 Объявляет — unsigned long table_len = table_size / sizeof (struct table_entry);
837 Объявляет — const struct table_entry *e = NULL;
838 Объявляет — unsigned long lo, hi, mid;
841 Цикл — for (lo = 0, hi = table_len; lo < hi;)
843   Записывает в mid значение (lo + hi) / 2
844   Записывает в e значение table + mid
845   Вызывает Debug (15, "e->start_ip_offset = %lx\n", (long) e->start_ip_offset)
846   Если (rel_ip < e->start_ip_offset)
847     Записывает в hi значение mid
848   Иначе
849     Записывает в lo значение mid + 1
851 Если (hi <= 0)
852   Возвращает NULL
853 Записывает в e значение table + hi - 1
854 Возвращает e
```

<a id="sym-1608036"></a>

## remote_lookup

Source/ThirdParty/Android/libunwind/libunwind/src/dwarf/Gfind_proc_info-lsb.c, строка 865 · function

```
int remote_lookup(unw_addr_space_t as,unw_word_t table,size_t table_size,int32_t rel_ip,struct table_entry * e,int32_t * last_ip_offset,void * arg)
```

AST · строки 865–898

```
869 Объявляет — size_t table_len = table_size / sizeof (struct table_entry);
870 Объявляет — unw_accessors_t *a = unw_get_accessors_int (as);
871 Объявляет — size_t lo, hi, mid;
872 Объявляет — unw_word_t e_addr = 0;
873 Объявляет — int32_t start = 0;
874 Объявляет — int ret;
877 Цикл — for (lo = 0, hi = table_len; lo < hi;)
879   Записывает в mid значение (lo + hi) / 2
880   Записывает в e_addr значение table + mid * sizeof (struct table_entry)
881   Если ((ret = dwarf_reads32 (as, a, &e_addr, &start, arg)) < 0)
882     Возвращает ret
884   Если (rel_ip < start)
885     Записывает в hi значение mid
886   Иначе
887     Записывает в lo значение mid + 1
889 Если (hi <= 0)
890   Возвращает 0
891 Записывает в e_addr значение table + (hi - 1) * sizeof (struct table_entry)
892 Если ((ret = dwarf_reads32 (as, a, &e_addr, &e->start_ip_offset, arg)) < 0 || (ret = dwarf_reads32 (as, a, &e_addr, &e->fde_offset, arg)) < 0 || (hi < table_len && (ret = dwarf_reads32 (as, a, &e_addr, last_ip_offset, arg)) < 0))
896   Возвращает ret
897 Возвращает 1
```

<a id="sym-1608037"></a>

## is_remote_table

Source/ThirdParty/Android/libunwind/libunwind/src/dwarf/Gfind_proc_info-lsb.c, строка 902 · function

```
int is_remote_table(int format)
```

AST · строки 902–906

```
904 Возвращает (format == UNW_INFO_FORMAT_REMOTE_TABLE || format == UNW_INFO_FORMAT_IP_OFFSET)
```

<a id="sym-1608038"></a>

## dwarf_search_unwind_table

Source/ThirdParty/Android/libunwind/libunwind/src/dwarf/Gfind_proc_info-lsb.c, строка 909 · function

```
int dwarf_search_unwind_table(unw_addr_space_t as,unw_word_t ip,unw_dyn_info_t * di,unw_proc_info_t * pi,int need_unwind_info,void * arg)
```

AST с фрагментами · строки 909–1037

```
913 Объявляет — const struct table_entry *e = NULL, *table = NULL;
914 Объявляет — unw_word_t ip_base = 0, segbase = 0, last_ip, fde_addr;
915 Объявляет — unw_accessors_t *a;
916 Ветка препроцессора — #ifndef UNW_LOCAL_ONLY
917   Объявляет — struct table_entry ent;
919 Объявляет — int ret;
920 Объявляет — unw_word_t debug_frame_base = 0;
921 Объявляет — size_t table_len = 0;
923 Ветка препроцессора — #ifdef UNW_REMOTE_ONLY
924   Вызывает assert (is_remote_table(di->format))
925   Ветка препроцессора — #else
926     Вызывает assert (is_remote_table(di->format) || di->format == UNW_INFO_FORMAT_TABLE)
929 Вызывает assert (ip >= di->start_ip && ip < di->end_ip)
931 Если (is_remote_table(di->format))
933   Записывает в table значение (const struct table_entry *) (uintptr_t) di->u.rti.table_data
934   Записывает в table_len значение di->u.rti.table_len * sizeof (unw_word_t)
935   Записывает в debug_frame_base значение 0
937 Иначе
939   Вызывает assert(di->format == UNW_INFO_FORMAT_TABLE)
940   Ветка препроцессора — #ifndef UNW_REMOTE_ONLY
941     Объявляет — struct unw_debug_frame_list *fdesc = (void *) di->u.ti.table_data;
947     Записывает в as значение unw_local_addr_space
948     Записывает в table значение fdesc->index
949     Записывает в table_len значение fdesc->index_size
950     Записывает в debug_frame_base значение (uintptr_t) fdesc->debug_frame
954 Записывает в a значение unw_get_accessors_int (as)
956 Записывает в segbase значение di->u.rti.segbase
957 Если (di->format == UNW_INFO_FORMAT_IP_OFFSET)
958   Записывает в ip_base значение di->start_ip
959 Иначе
960   Записывает в ip_base значение segbase
963 Вызывает Debug (6, "lookup IP 0x%lx\n", (long) (ip - ip_base - di->load_offset))
965 Ветка препроцессора — #ifndef UNW_REMOTE_ONLY
966   Если (as == unw_local_addr_space)
968     Записывает в e значение lookup (table, table_len, ip - ip_base - di->load_offset)
969     Если (e && &e[1] < &table[table_len / sizeof (unw_word_t)])
970       Записывает в last_ip значение e[1].start_ip_offset + ip_base + di->load_offset
971     Иначе
972       Записывает в last_ip значение di->end_ip
974   Фрагмент с неоднозначным синтаксисом — else
977 Ветка препроцессора — #ifndef UNW_LOCAL_ONLY
978   Объявляет — int32_t last_ip_offset = di->end_ip - ip_base - di->load_offset;
979   Записывает в segbase значение di->u.rti.segbase
980   Если ((ret = remote_lookup (as, (uintptr_t) table, table_len, ip - ip_base, &ent, &last_ip_offset, arg)) < 0)
982     Возвращает ret
983   Если (ret)
985     Записывает в e значение &ent
986     Записывает в last_ip значение last_ip_offset + ip_base + di->load_offset
988   Иначе
989     Записывает в e значение NULL
992 Если (!e)
994   Вызывает Debug (1, "IP %lx inside range %lx-%lx, but no explicit unwind info found\n", (long) ip, (long) di->start_ip, (long) di->end_ip)
998   Возвращает -UNW_ENOINFO
1000 Вызывает Debug (15, "ip=0x%lx, load_offset=0x%lx, start_ip=0x%lx\n", (long) ip, (long) di->load_offset, (long) (e->start_ip_offset))
1002 Если (debug_frame_base)
1003   Записывает в fde_addr значение e->fde_offset + debug_frame_base
1004 Иначе
1005   Записывает в fde_addr значение e->fde_offset + segbase
1006 Вызывает Debug (1, "e->fde_offset = %lx, segbase = %lx, debug_frame_base = %lx, " "fde_addr = %lx\n", (long) e->fde_offset, (long) segbase, (long) debug_frame_base, (long) fde_addr)
1009 Если ((ret = dwarf_extract_proc_info_from_fde (as, a, &fde_addr, pi, debug_frame_base ? debug_frame_base : segbase, need_unwind_info, debug_frame_base != 0, arg)) < 0)
1014   Возвращает ret
1018 Если (di->format == UNW_INFO_FORMAT_TABLE)
1020   Обновляет pi->start_ip операцией += с segbase
1021   Обновляет pi->end_ip операцией += с segbase
1022   Записывает в pi->flags значение UNW_PI_FLAG_DEBUG_FRAME
1025 Обновляет pi->start_ip операцией += с di->load_offset
1026 Обновляет pi->end_ip операцией += с di->load_offset
1028 Ветка препроцессора — #if defined(NEED_LAST_IP)
1029   Записывает в pi->last_ip значение last_ip
1030   Ветка препроцессора — #else
1031     Операция — (void)last_ip
1033 Если (ip < pi->start_ip || ip >= pi->end_ip)
1034   Возвращает -UNW_ENOINFO
1036 Возвращает 0
```

<a id="sym-1608039"></a>

## dwarf_put_unwind_info

Source/ThirdParty/Android/libunwind/libunwind/src/dwarf/Gfind_proc_info-lsb.c, строка 1040 · function

```
HIDDEN void dwarf_put_unwind_info(unw_addr_space_t as,unw_proc_info_t * pi,void * arg)
```

AST · строки 1040–1043

```
1042 Завершает вызов без значения
```

<a id="sym-1608040"></a>

## dwarf_find_unwind_table

Source/ThirdParty/Android/libunwind/libunwind/src/dwarf/Gfind_unwind_table.c, строка 39 · function

```
int dwarf_find_unwind_table(struct elf_dyn_info * edi,unw_addr_space_t as,char * path,unw_word_t segbase,unw_word_t mapoff,unw_word_t ip)
```

AST с фрагментами · строки 39–234

```
43 Операция — Elf_W(Phdr) *phdr, *ptxt = NULL, *peh_hdr = NULL, *pdyn = NULL
44 Объявляет — unw_word_t addr, eh_frame_start, fde_count, load_base;
45 Объявляет — unw_word_t max_load_addr = 0;
46 Объявляет — unw_word_t start_ip = to_unw_word (-1);
47 Объявляет — unw_word_t end_ip = 0;
48 Объявляет — struct dwarf_eh_frame_hdr *hdr;
49 Объявляет — unw_proc_info_t pi;
50 Объявляет — unw_accessors_t *a;
51 Операция — Elf_W(Ehdr) *ehdr
52 Ветка препроцессора — #if UNW_TARGET_ARM
53   Объявляет — const Elf_W(Phdr) *parm_exidx = NULL;
55 Объявляет — int i, ret, found = 0;
59 Если (!elf_w(valid_object) (&edi->ei))
60   Возвращает -UNW_ENOINFO
62 Записывает в ehdr значение edi->ei.image
63 Записывает в phdr значение (Elf_W(Phdr) *) ((char *) edi->ei.image + ehdr->e_phoff)
65 Цикл — for (i = 0; i < ehdr->e_phnum; ++i)
67   Выбор ветви — switch (phdr[i].p_type)
69     Ветка PT_LOAD
70       Если (phdr[i].p_vaddr < start_ip)
71         Записывает в start_ip значение phdr[i].p_vaddr
73       Если (phdr[i].p_vaddr + phdr[i].p_memsz > end_ip)
74         Записывает в end_ip значение phdr[i].p_vaddr + phdr[i].p_memsz
76       Если (phdr[i].p_offset == mapoff)
77         Записывает в ptxt значение phdr + i
78       Если ((uintptr_t) edi->ei.image + phdr->p_filesz > max_load_addr)
79         Записывает в max_load_addr значение (uintptr_t) edi->ei.image + phdr->p_filesz
80       Выходит из ближайшего цикла или switch — break;
82     Ветка PT_GNU_EH_FRAME
83     Ветка препроцессора — #if defined __sun
84       Ветка PT_SUNW_UNWIND
86     Записывает в peh_hdr значение phdr + i
87     Выходит из ближайшего цикла или switch — break;
89     Ветка PT_DYNAMIC
90       Записывает в pdyn значение phdr + i
91       Выходит из ближайшего цикла или switch — break;
93     Ветка препроцессора — #if UNW_TARGET_ARM
94       Ветка PT_ARM_EXIDX
95         Записывает в parm_exidx значение phdr + i
96         Выходит из ближайшего цикла или switch — break;
99     Ветка default
100       Выходит из ближайшего цикла или switch — break;
104 Если (!ptxt)
105   Возвращает 0
107 Записывает в load_base значение segbase - ptxt->p_vaddr
108 Обновляет start_ip операцией += с load_base
109 Обновляет end_ip операцией += с load_base
111 Если (peh_hdr)
113   Если (pdyn)
118     Операция — Elf_W(Dyn) *dyn = (Elf_W(Dyn) *)(pdyn->p_offset + (char *) edi->ei.image)
120     Цикл — for (; dyn->d_tag != DT_NULL; ++dyn)
121       Если (dyn->d_tag == DT_PLTGOT)
125         Записывает в edi->di_cache.gp значение dyn->d_un.d_ptr
126         Выходит из ближайшего цикла или switch — break;
129   Иначе
133     Записывает в edi->di_cache.gp значение 0
135   Записывает в hdr значение (struct dwarf_eh_frame_hdr *) (peh_hdr->p_offset + (char *) edi->ei.image)
137   Если (hdr->version != DW_EH_VERSION)
139     Вызывает Debug (1, "table `%s' has unexpected version %d\n", path, hdr->version)
141     Возвращает -UNW_ENOINFO
144   Записывает в a значение unw_get_accessors_int (unw_local_addr_space)
145   Записывает в addr значение to_unw_word (&hdr->eh_frame)
151   Вызывает memset (&pi, 0, sizeof (pi))
152   Записывает в pi.gp значение edi->di_cache.gp
155   Если ((ret = dwarf_read_encoded_pointer (unw_local_addr_space, a, &addr, hdr->eh_frame_ptr_enc, &pi, &eh_frame_start, NULL)) < 0)
158     Возвращает -UNW_ENOINFO
161   Если ((ret = dwarf_read_encoded_pointer (unw_local_addr_space, a, &addr, hdr->fde_count_enc, &pi, &fde_count, NULL)) < 0)
164     Возвращает -UNW_ENOINFO
166   Если (hdr->table_enc != (DW_EH_PE_datarel | DW_EH_PE_sdata4))
168     Ветка препроцессора — #if 1
169       Вызывает abort ()
170       Ветка препроцессора — #else
171         Объявляет — unw_word_t eh_frame_end;
175         Если (hdr->table_enc == DW_EH_PE_omit)
176           Вызывает Debug (4, "EH lacks search table; doing linear search\n")
177         Иначе
178           Вызывает Debug (4, "EH table has encoding 0x%x; doing linear search\n", hdr->table_enc)
181         Записывает в eh_frame_end значение max_load_addr
183         Если (hdr->fde_count_enc == DW_EH_PE_omit)
184           Записывает в fde_count значение ~0UL
185         Если (hdr->eh_frame_ptr_enc == DW_EH_PE_omit)
186           Вызывает abort ()
188         Возвращает linear_search (unw_local_addr_space, ip, eh_frame_start, eh_frame_end, fde_count, pi, need_unwind_info, NULL)
194   Записывает в edi->di_cache.start_ip значение start_ip
195   Записывает в edi->di_cache.end_ip значение end_ip
196   Записывает в edi->di_cache.load_offset значение 0
197   Записывает в edi->di_cache.format значение UNW_INFO_FORMAT_REMOTE_TABLE
198   Записывает в edi->di_cache.u.rti.name_ptr значение 0
200   Записывает в edi->di_cache.u.rti.table_len значение (fde_count * 8) / sizeof (unw_word_t)
201   Записывает в edi->di_cache.u.rti.table_data значение ((load_base + peh_hdr->p_vaddr) + (addr - to_unw_word (edi->ei.image) - peh_hdr->p_offset))
207   Записывает в edi->di_cache.u.rti.segbase значение ((load_base + peh_hdr->p_vaddr) + (to_unw_word (hdr) - to_unw_word (edi->ei.image) - peh_hdr->p_offset))
211   Записывает в found значение 1
214 Ветка препроцессора — #if UNW_TARGET_ARM
215   Если (parm_exidx)
217     Записывает в edi->di_arm.format значение UNW_INFO_FORMAT_ARM_EXIDX
218     Записывает в edi->di_arm.start_ip значение start_ip
219     Записывает в edi->di_arm.end_ip значение end_ip
220     Записывает в edi->di_arm.u.rti.name_ptr значение to_unw_word (path)
221     Записывает в edi->di_arm.u.rti.table_data значение load_base + parm_exidx->p_vaddr
222     Записывает в edi->di_arm.u.rti.table_len значение parm_exidx->p_memsz
223     Записывает в found значение 1
227 Ветка препроцессора — #ifdef CONFIG_DEBUG_FRAME
229   Записывает в found значение dwarf_find_debug_frame (found, &edi->di_debug, ip, load_base, path, start_ip, end_ip)
233 Возвращает found
```

<a id="sym-1608041"></a>

## read_regnum

Source/ThirdParty/Android/libunwind/libunwind/src/dwarf/Gparser.c, строка 38 · function

```
int read_regnum(unw_addr_space_t as,unw_accessors_t * a,unw_word_t * addr,unw_word_t * valp,void * arg)
```

AST · строки 38–52

```
41 Объявляет — int ret;
43 Если ((ret = dwarf_read_uleb128 (as, a, addr, valp, arg)) < 0)
44   Возвращает ret
46 Если (*valp >= DWARF_NUM_PRESERVED_REGS)
48   Вызывает Debug (1, "Invalid register number %u\n", (unsigned int) *valp)
49   Возвращает -UNW_EBADREG
51 Возвращает 0
```

<a id="sym-1608042"></a>

## set_reg

Source/ThirdParty/Android/libunwind/libunwind/src/dwarf/Gparser.c, строка 55 · function

```
void set_reg(dwarf_state_record_t * sr,unw_word_t regnum,dwarf_where_t where,unw_word_t val)
```

AST · строки 55–60

```
58 Записывает в sr->rs_current.reg.where[regnum] значение where
59 Записывает в sr->rs_current.reg.val[regnum] значение val
```

<a id="sym-1608043"></a>

## push_rstate_stack

Source/ThirdParty/Android/libunwind/libunwind/src/dwarf/Gparser.c, строка 63 · function

```
int push_rstate_stack(dwarf_stackable_reg_state_t ** rs_stack)
```

AST · строки 63–73

```
65 Объявляет — dwarf_stackable_reg_state_t *old_rs = *rs_stack;
66 Если (NULL == (*rs_stack = alloc_reg_state ()))
68   Записывает в *rs_stack значение old_rs
69   Возвращает -1
71 Записывает в (*rs_stack)->next значение old_rs
72 Возвращает 0
```

<a id="sym-1608044"></a>

## pop_rstate_stack

Source/ThirdParty/Android/libunwind/libunwind/src/dwarf/Gparser.c, строка 76 · function

```
void pop_rstate_stack(dwarf_stackable_reg_state_t ** rs_stack)
```

AST · строки 76–81

```
78 Объявляет — dwarf_stackable_reg_state_t *old_rs = *rs_stack;
79 Записывает в *rs_stack значение old_rs->next
80 Вызывает free_reg_state (old_rs)
```

<a id="sym-1608045"></a>

## empty_rstate_stack

Source/ThirdParty/Android/libunwind/libunwind/src/dwarf/Gparser.c, строка 84 · function

```
void empty_rstate_stack(dwarf_stackable_reg_state_t ** rs_stack)
```

AST · строки 84–88

```
86 Цикл с условием — while (*rs_stack)
87   Вызывает pop_rstate_stack(rs_stack)
```

<a id="sym-1608046"></a>

## aarch64_negate_ra_sign_state

Source/ThirdParty/Android/libunwind/libunwind/src/dwarf/Gparser.c, строка 93 · prototype

```
void aarch64_negate_ra_sign_state(dwarf_state_record_t * sr)
```

[Разбор связанной реализации](symbols-1609.md#sym-1608062)

<a id="sym-1608047"></a>

## run_cfi_program

Source/ThirdParty/Android/libunwind/libunwind/src/dwarf/Gparser.c, строка 99 · function

```
int run_cfi_program(struct dwarf_cursor * c,dwarf_state_record_t * sr,unw_word_t * ip,unw_word_t end_ip,unw_word_t * addr,unw_word_t end_addr,dwarf_stackable_reg_state_t ** rs_stack,struct dwarf_cie_info * dci)
```

AST · строки 99–433

```
105 Объявляет — unw_addr_space_t as;
106 Объявляет — void *arg;
108 Если (c->pi.flags & UNW_PI_FLAG_DEBUG_FRAME)
111   Записывает в as значение unw_local_addr_space
112   Записывает в arg значение NULL
114 Иначе
116   Записывает в as значение c->as
117   Записывает в arg значение c->as_arg
119 Объявляет — unw_accessors_t *a = unw_get_accessors_int (as);
120 Объявляет — int ret = 0;
122 Цикл с условием — while (*ip <= end_ip && *addr < end_addr && ret >= 0)
124   Объявляет — unw_word_t operand = 0, regnum, val, len;
125   Объявляет — uint8_t u8, op;
126   Объявляет — uint16_t u16;
127   Объявляет — uint32_t u32;
129   Если ((ret = dwarf_readu8 (as, a, addr, &op, arg)) < 0)
130     Выходит из ближайшего цикла или switch — break;
132   Если (op & DWARF_CFA_OPCODE_MASK)
134     Записывает в operand значение op & DWARF_CFA_OPERAND_MASK
135     Обновляет op операцией &= с ~DWARF_CFA_OPERAND_MASK
137   Выбор ветви — switch ((dwarf_cfa_t) op)
139     Ветка DW_CFA_advance_loc
140       Обновляет *ip операцией += с operand * dci->code_align
141       Вызывает Debug (15, "CFA_advance_loc to 0x%lx\n", (long) *ip)
142       Выходит из ближайшего цикла или switch — break;
144     Ветка DW_CFA_advance_loc1
145       Если ((ret = dwarf_readu8 (as, a, addr, &u8, arg)) < 0)
146         Выходит из ближайшего цикла или switch — break;
147       Обновляет *ip операцией += с u8 * dci->code_align
148       Вызывает Debug (15, "CFA_advance_loc1 to 0x%lx\n", (long) *ip)
149       Выходит из ближайшего цикла или switch — break;
151     Ветка DW_CFA_advance_loc2
152       Если ((ret = dwarf_readu16 (as, a, addr, &u16, arg)) < 0)
153         Выходит из ближайшего цикла или switch — break;
154       Обновляет *ip операцией += с u16 * dci->code_align
155       Вызывает Debug (15, "CFA_advance_loc2 to 0x%lx\n", (long) *ip)
156       Выходит из ближайшего цикла или switch — break;
158     Ветка DW_CFA_advance_loc4
159       Если ((ret = dwarf_readu32 (as, a, addr, &u32, arg)) < 0)
160         Выходит из ближайшего цикла или switch — break;
161       Обновляет *ip операцией += с u32 * dci->code_align
162       Вызывает Debug (15, "CFA_advance_loc4 to 0x%lx\n", (long) *ip)
163       Выходит из ближайшего цикла или switch — break;
165     Ветка DW_CFA_MIPS_advance_loc8
166     Ветка препроцессора — #ifdef UNW_TARGET_MIPS
168       Объявляет — uint64_t u64 = 0;
170       Если ((ret = dwarf_readu64 (as, a, addr, &u64, arg)) < 0)
171         Выходит из ближайшего цикла или switch — break;
172       Обновляет *ip операцией += с u64 * dci->code_align
173       Вызывает Debug (15, "CFA_MIPS_advance_loc8\n")
174       Выходит из ближайшего цикла или switch — break;
176       Ветка препроцессора — #else
177         Вызывает Debug (1, "DW_CFA_MIPS_advance_loc8 on non-MIPS target\n")
178         Записывает в ret значение -UNW_EINVAL
179         Выходит из ближайшего цикла или switch — break;
182     Ветка DW_CFA_offset
183       Записывает в regnum значение operand
184       Если (regnum >= DWARF_NUM_PRESERVED_REGS)
186         Вызывает Debug (1, "Invalid register number %u in DW_cfa_OFFSET\n", (unsigned int) regnum)
188         Записывает в ret значение -UNW_EBADREG
189         Выходит из ближайшего цикла или switch — break;
191       Если ((ret = dwarf_read_uleb128 (as, a, addr, &val, arg)) < 0)
192         Выходит из ближайшего цикла или switch — break;
193       Вызывает set_reg (sr, regnum, DWARF_WHERE_CFAREL, val * dci->data_align)
194       Вызывает Debug (15, "CFA_offset r%lu at cfa+0x%lx\n", (long) regnum, (long) (val * dci->data_align))
196       Выходит из ближайшего цикла или switch — break;
198     Ветка DW_CFA_offset_extended
199       Если (((ret = read_regnum (as, a, addr, &regnum, arg)) < 0) || ((ret = dwarf_read_uleb128 (as, a, addr, &val, arg)) < 0))
201         Выходит из ближайшего цикла или switch — break;
202       Вызывает set_reg (sr, regnum, DWARF_WHERE_CFAREL, val * dci->data_align)
203       Вызывает Debug (15, "CFA_offset_extended r%lu at cf+0x%lx\n", (long) regnum, (long) (val * dci->data_align))
205       Выходит из ближайшего цикла или switch — break;
207     Ветка DW_CFA_offset_extended_sf
208       Если (((ret = read_regnum (as, a, addr, &regnum, arg)) < 0) || ((ret = dwarf_read_sleb128 (as, a, addr, &val, arg)) < 0))
210         Выходит из ближайшего цикла или switch — break;
211       Вызывает set_reg (sr, regnum, DWARF_WHERE_CFAREL, val * dci->data_align)
212       Вызывает Debug (15, "CFA_offset_extended_sf r%lu at cf+0x%lx\n", (long) regnum, (long) (val * dci->data_align))
214       Выходит из ближайшего цикла или switch — break;
216     Ветка DW_CFA_restore
217       Записывает в regnum значение operand
218       Если (regnum >= DWARF_NUM_PRESERVED_REGS)
220         Вызывает Debug (1, "Invalid register number %u in DW_CFA_restore\n", (unsigned int) regnum)
222         Записывает в ret значение -UNW_EINVAL
223         Выходит из ближайшего цикла или switch — break;
225       Записывает в sr->rs_current.reg.where[regnum] значение sr->rs_initial.reg.where[regnum]
226       Записывает в sr->rs_current.reg.val[regnum] значение sr->rs_initial.reg.val[regnum]
227       Вызывает Debug (15, "CFA_restore r%lu\n", (long) regnum)
228       Выходит из ближайшего цикла или switch — break;
230     Ветка DW_CFA_restore_extended
231       Если ((ret = dwarf_read_uleb128 (as, a, addr, &regnum, arg)) < 0)
232         Выходит из ближайшего цикла или switch — break;
233       Если (regnum >= DWARF_NUM_PRESERVED_REGS)
235         Вызывает Debug (1, "Invalid register number %u in " "DW_CFA_restore_extended\n", (unsigned int) regnum)
237         Записывает в ret значение -UNW_EINVAL
238         Выходит из ближайшего цикла или switch — break;
240       Записывает в sr->rs_current.reg.where[regnum] значение sr->rs_initial.reg.where[regnum]
241       Записывает в sr->rs_current.reg.val[regnum] значение sr->rs_initial.reg.val[regnum]
242       Вызывает Debug (15, "CFA_restore_extended r%lu\n", (long) regnum)
243       Выходит из ближайшего цикла или switch — break;
245     Ветка DW_CFA_nop
246       Выходит из ближайшего цикла или switch — break;
248     Ветка DW_CFA_set_loc
249       Если ((ret = dwarf_read_encoded_pointer (as, a, addr, dci->fde_encoding, &c->pi, ip, arg)) < 0)
252         Выходит из ближайшего цикла или switch — break;
253       Вызывает Debug (15, "CFA_set_loc to 0x%lx\n", (long) *ip)
254       Выходит из ближайшего цикла или switch — break;
256     Ветка DW_CFA_undefined
257       Если ((ret = read_regnum (as, a, addr, &regnum, arg)) < 0)
258         Выходит из ближайшего цикла или switch — break;
259       Вызывает set_reg (sr, regnum, DWARF_WHERE_UNDEF, 0)
260       Вызывает Debug (15, "CFA_undefined r%lu\n", (long) regnum)
261       Выходит из ближайшего цикла или switch — break;
263     Ветка DW_CFA_same_value
264       Если ((ret = read_regnum (as, a, addr, &regnum, arg)) < 0)
265         Выходит из ближайшего цикла или switch — break;
266       Вызывает set_reg (sr, regnum, DWARF_WHERE_SAME, 0)
267       Вызывает Debug (15, "CFA_same_value r%lu\n", (long) regnum)
268       Выходит из ближайшего цикла или switch — break;
270     Ветка DW_CFA_register
271       Если (((ret = read_regnum (as, a, addr, &regnum, arg)) < 0) || ((ret = dwarf_read_uleb128 (as, a, addr, &val, arg)) < 0))
273         Выходит из ближайшего цикла или switch — break;
274       Вызывает set_reg (sr, regnum, DWARF_WHERE_REG, val)
275       Вызывает Debug (15, "CFA_register r%lu to r%lu\n", (long) regnum, (long) val)
276       Выходит из ближайшего цикла или switch — break;
278     Ветка DW_CFA_remember_state
279       Если (push_rstate_stack(rs_stack) < 0)
281         Вызывает Debug (1, "Out of memory in DW_CFA_remember_state\n")
282         Записывает в ret значение -UNW_ENOMEM
283         Выходит из ближайшего цикла или switch — break;
285       Записывает в (*rs_stack)->state значение sr->rs_current
286       Вызывает Debug (15, "CFA_remember_state\n")
287       Выходит из ближайшего цикла или switch — break;
289     Ветка DW_CFA_restore_state
290       Если (!*rs_stack)
292         Вызывает Debug (1, "register-state stack underflow\n")
293         Записывает в ret значение -UNW_EINVAL
294         Выходит из ближайшего цикла или switch — break;
296       Записывает в sr->rs_current значение (*rs_stack)->state
297       Вызывает pop_rstate_stack(rs_stack)
298       Вызывает Debug (15, "CFA_restore_state\n")
299       Выходит из ближайшего цикла или switch — break;
301     Ветка DW_CFA_def_cfa
302       Если (((ret = read_regnum (as, a, addr, &regnum, arg)) < 0) || ((ret = dwarf_read_uleb128 (as, a, addr, &val, arg)) < 0))
304         Выходит из ближайшего цикла или switch — break;
305       Вызывает set_reg (sr, DWARF_CFA_REG_COLUMN, DWARF_WHERE_REG, regnum)
306       Вызывает set_reg (sr, DWARF_CFA_OFF_COLUMN, 0, val)
307       Вызывает Debug (15, "CFA_def_cfa r%lu+0x%lx\n", (long) regnum, (long) val)
308       Выходит из ближайшего цикла или switch — break;
310     Ветка DW_CFA_def_cfa_sf
311       Если (((ret = read_regnum (as, a, addr, &regnum, arg)) < 0) || ((ret = dwarf_read_sleb128 (as, a, addr, &val, arg)) < 0))
313         Выходит из ближайшего цикла или switch — break;
314       Вызывает set_reg (sr, DWARF_CFA_REG_COLUMN, DWARF_WHERE_REG, regnum)
315       Вызывает set_reg (sr, DWARF_CFA_OFF_COLUMN, 0, val * dci->data_align)
317       Вызывает Debug (15, "CFA_def_cfa_sf r%lu+0x%lx\n", (long) regnum, (long) (val * dci->data_align))
319       Выходит из ближайшего цикла или switch — break;
321     Ветка DW_CFA_def_cfa_register
322       Если ((ret = read_regnum (as, a, addr, &regnum, arg)) < 0)
323         Выходит из ближайшего цикла или switch — break;
324       Вызывает set_reg (sr, DWARF_CFA_REG_COLUMN, DWARF_WHERE_REG, regnum)
325       Вызывает Debug (15, "CFA_def_cfa_register r%lu\n", (long) regnum)
326       Выходит из ближайшего цикла или switch — break;
328     Ветка DW_CFA_def_cfa_offset
329       Если ((ret = dwarf_read_uleb128 (as, a, addr, &val, arg)) < 0)
330         Выходит из ближайшего цикла или switch — break;
331       Вызывает set_reg (sr, DWARF_CFA_OFF_COLUMN, 0, val)
332       Вызывает Debug (15, "CFA_def_cfa_offset 0x%lx\n", (long) val)
333       Выходит из ближайшего цикла или switch — break;
335     Ветка DW_CFA_def_cfa_offset_sf
336       Если ((ret = dwarf_read_sleb128 (as, a, addr, &val, arg)) < 0)
337         Выходит из ближайшего цикла или switch — break;
338       Вызывает set_reg (sr, DWARF_CFA_OFF_COLUMN, 0, val * dci->data_align)
340       Вызывает Debug (15, "CFA_def_cfa_offset_sf 0x%lx\n", (long) (val * dci->data_align))
342       Выходит из ближайшего цикла или switch — break;
344     Ветка DW_CFA_def_cfa_expression
346       Вызывает set_reg (sr, DWARF_CFA_REG_COLUMN, DWARF_WHERE_EXPR, *addr)
348       Если ((ret = dwarf_read_uleb128 (as, a, addr, &len, arg)) < 0)
349         Выходит из ближайшего цикла или switch — break;
351       Вызывает Debug (15, "CFA_def_cfa_expr @ 0x%lx [%lu bytes]\n", (long) *addr, (long) len)
353       Обновляет *addr операцией += с len
354       Выходит из ближайшего цикла или switch — break;
356     Ветка DW_CFA_expression
357       Если ((ret = read_regnum (as, a, addr, &regnum, arg)) < 0)
358         Выходит из ближайшего цикла или switch — break;
361       Вызывает set_reg (sr, regnum, DWARF_WHERE_EXPR, *addr)
363       Если ((ret = dwarf_read_uleb128 (as, a, addr, &len, arg)) < 0)
364         Выходит из ближайшего цикла или switch — break;
366       Вызывает Debug (15, "CFA_expression r%lu @ 0x%lx [%lu bytes]\n", (long) regnum, (long) addr, (long) len)
368       Обновляет *addr операцией += с len
369       Выходит из ближайшего цикла или switch — break;
371     Ветка DW_CFA_val_expression
372       Если ((ret = read_regnum (as, a, addr, &regnum, arg)) < 0)
373         Выходит из ближайшего цикла или switch — break;
376       Вызывает set_reg (sr, regnum, DWARF_WHERE_VAL_EXPR, *addr)
378       Если ((ret = dwarf_read_uleb128 (as, a, addr, &len, arg)) < 0)
379         Выходит из ближайшего цикла или switch — break;
381       Вызывает Debug (15, "CFA_val_expression r%lu @ 0x%lx [%lu bytes]\n", (long) regnum, (long) addr, (long) len)
383       Обновляет *addr операцией += с len
384       Выходит из ближайшего цикла или switch — break;
386     Ветка DW_CFA_GNU_args_size
387       Если ((ret = dwarf_read_uleb128 (as, a, addr, &val, arg)) < 0)
388         Выходит из ближайшего цикла или switch — break;
389       Записывает в sr->args_size значение val
390       Вызывает Debug (15, "CFA_GNU_args_size %lu\n", (long) val)
391       Выходит из ближайшего цикла или switch — break;
393     Ветка DW_CFA_GNU_negative_offset_extended
397       Если (((ret = read_regnum (as, a, addr, &regnum, arg)) < 0) || ((ret = dwarf_read_uleb128 (as, a, addr, &val, arg)) < 0))
399         Выходит из ближайшего цикла или switch — break;
400       Вызывает set_reg (sr, regnum, DWARF_WHERE_CFAREL, ~(val * dci->data_align) + 1)
401       Вызывает Debug (15, "CFA_GNU_negative_offset_extended cfa+0x%lx\n", (long) (~(val * dci->data_align) + 1))
403       Выходит из ближайшего цикла или switch — break;
405     Ветка DW_CFA_GNU_window_save
406     Ветка препроцессора — #ifdef UNW_TARGET_SPARC
409       Цикл — for (regnum = 16; regnum < 32; ++regnum)
410         Вызывает set_reg (sr, regnum, DWARF_WHERE_CFAREL, (regnum - 16) * sizeof (unw_word_t))
412       Вызывает Debug (15, "CFA_GNU_window_save\n")
413       Выходит из ближайшего цикла или switch — break;
414       Ветка препроцессора — #elif UNW_TARGET_AARCH64
416         Вызывает Debug (15, "DW_CFA_AARCH64_negate_ra_state\n")
417         Вызывает aarch64_negate_ra_sign_state(sr)
418         Выходит из ближайшего цикла или switch — break;
419         Ветка препроцессора — #else
422     Ветка DW_CFA_lo_user
423     Ветка DW_CFA_hi_user
424       Вызывает Debug (1, "Unexpected CFA opcode 0x%x\n", op)
425       Записывает в ret значение -UNW_EINVAL
426       Выходит из ближайшего цикла или switch — break;
430 Если (ret > 0)
431   Записывает в ret значение 0
432 Возвращает ret
```

<a id="sym-1608048"></a>

## fetch_proc_info

Source/ThirdParty/Android/libunwind/libunwind/src/dwarf/Gparser.c, строка 436 · function

```
int fetch_proc_info(struct dwarf_cursor * c,unw_word_t ip)
```

AST · строки 436–490

```
438 Объявляет — int ret, dynamic = 1;
456 Если (c->use_prev_instr)
458   Ветка препроцессора — #if defined(__arm__)
460     Обновляет ip операцией &= с ~(unw_word_t)0x1
462   Операция — --ip
465 Вызывает memset (&c->pi, 0, sizeof (c->pi))
468 Записывает в ret значение unwi_find_dynamic_proc_info (c->as, ip, &c->pi, 1, c->as_arg)
470 Если (ret == -UNW_ENOINFO)
472   Записывает в dynamic значение 0
473   Если ((ret = tdep_find_proc_info (c, ip, 1)) < 0)
474     Возвращает ret
477 Если (c->pi.format != UNW_INFO_FORMAT_DYNAMIC && c->pi.format != UNW_INFO_FORMAT_TABLE && c->pi.format != UNW_INFO_FORMAT_REMOTE_TABLE)
480   Возвращает -UNW_ENOINFO
482 Записывает в c->pi_valid значение 1
483 Записывает в c->pi_is_dynamic значение dynamic
486 Если (ret >= 0)
487   Вызывает tdep_fetch_frame (c, ip, 1)
489 Возвращает ret
```

<a id="sym-1608049"></a>

## parse_dynamic

Source/ThirdParty/Android/libunwind/libunwind/src/dwarf/Gparser.c, строка 493 · function

```
int parse_dynamic(struct dwarf_cursor * c,unw_word_t ip,dwarf_state_record_t * sr)
```

AST · строки 493–497

```
495 Вызывает Debug (1, "Not yet implemented\n")
496 Возвращает -UNW_ENOINFO
```

<a id="sym-1608050"></a>

## put_unwind_info

Source/ThirdParty/Android/libunwind/libunwind/src/dwarf/Gparser.c, строка 500 · function

```
void put_unwind_info(struct dwarf_cursor * c,unw_proc_info_t * pi)
```

AST · строки 500–510

```
502 Если (c->pi_is_dynamic)
503   Вызывает unwi_put_dynamic_unwind_info (c->as, pi, c->as_arg)
504 Иначе
504   Если (pi->unwind_info && pi->format == UNW_INFO_FORMAT_TABLE)
506     Вызывает mempool_free (&dwarf_cie_info_pool, pi->unwind_info)
507     Записывает в pi->unwind_info значение NULL
509 Записывает в c->pi_valid значение 0
```

<a id="sym-1608051"></a>

## setup_fde

Source/ThirdParty/Android/libunwind/libunwind/src/dwarf/Gparser.c, строка 513 · function

```
int setup_fde(struct dwarf_cursor * c,dwarf_state_record_t * sr)
```

AST · строки 513–540

```
515 Объявляет — int i, ret;
517 Вызывает assert (c->pi_valid)
519 Вызывает memset (sr, 0, sizeof (*sr))
520 Цикл — for (i = 0; i < DWARF_NUM_PRESERVED_REGS + 2; ++i)
521   Вызывает set_reg (sr, i, DWARF_WHERE_SAME, 0)
524 Вызывает set_reg (sr, TDEP_DWARF_SP, DWARF_WHERE_CFA, 0)
526 Объявляет — struct dwarf_cie_info *dci = c->pi.unwind_info;
527 Записывает в sr->rs_current.ret_addr_column значение dci->ret_addr_column
528 Объявляет — unw_word_t addr = dci->cie_instr_start;
529 Объявляет — unw_word_t curr_ip = 0;
530 Объявляет — dwarf_stackable_reg_state_t *rs_stack = NULL;
531 Записывает в ret значение run_cfi_program (c, sr, &curr_ip, ~(unw_word_t) 0, &addr, dci->cie_instr_end, &rs_stack, dci)
534 Вызывает empty_rstate_stack(&rs_stack)
535 Если (ret < 0)
536   Возвращает ret
538 Вызывает memcpy (&sr->rs_initial, &sr->rs_current, sizeof (sr->rs_initial))
539 Возвращает 0
```

<a id="sym-1608052"></a>

## parse_fde

Source/ThirdParty/Android/libunwind/libunwind/src/dwarf/Gparser.c, строка 543 · function

```
int parse_fde(struct dwarf_cursor * c,unw_word_t ip,dwarf_state_record_t * sr)
```

AST · строки 543–559

```
545 Объявляет — int ret;
546 Объявляет — struct dwarf_cie_info *dci = c->pi.unwind_info;
547 Объявляет — unw_word_t addr = dci->fde_instr_start;
548 Объявляет — unw_word_t curr_ip = c->pi.start_ip;
549 Объявляет — dwarf_stackable_reg_state_t *rs_stack = NULL;
552 Записывает в ret значение run_cfi_program (c, sr, &curr_ip, ip - c->use_prev_instr, &addr, dci->fde_instr_end, &rs_stack, dci)
554 Вызывает empty_rstate_stack(&rs_stack)
555 Если (ret < 0)
556   Возвращает ret
558 Возвращает 0
```

<a id="sym-1608053"></a>

## dwarf_flush_rs_cache

Source/ThirdParty/Android/libunwind/libunwind/src/dwarf/Gparser.c, строка 562 · function

```
HIDDEN int dwarf_flush_rs_cache(struct dwarf_rs_cache * cache)
```

AST · строки 562–608

```
564 Объявляет — int i;
566 Если (cache->log_size == DWARF_DEFAULT_LOG_UNW_CACHE_SIZE || !cache->hash)
568   Записывает в cache->hash значение cache->default_hash
569   Записывает в cache->buckets значение cache->default_buckets
570   Записывает в cache->links значение cache->default_links
571   Записывает в cache->log_size значение DWARF_DEFAULT_LOG_UNW_CACHE_SIZE
572 Иначе
573   Если (cache->hash && cache->hash != cache->default_hash)
574     Вызывает munmap(cache->hash, DWARF_UNW_HASH_SIZE(cache->prev_log_size) * sizeof (cache->hash[0]))
576   Если (cache->buckets && cache->buckets != cache->default_buckets)
577     Вызывает munmap(cache->buckets, DWARF_UNW_CACHE_SIZE(cache->prev_log_size) * sizeof (cache->buckets[0]))
579   Если (cache->links && cache->links != cache->default_links)
580     Вызывает munmap(cache->links, DWARF_UNW_CACHE_SIZE(cache->prev_log_size) * sizeof (cache->links[0]))
582   Вызывает GET_MEMORY(cache->hash, DWARF_UNW_HASH_SIZE(cache->log_size) * sizeof (cache->hash[0]))
584   Вызывает GET_MEMORY(cache->buckets, DWARF_UNW_CACHE_SIZE(cache->log_size) * sizeof (cache->buckets[0]))
586   Вызывает GET_MEMORY(cache->links, DWARF_UNW_CACHE_SIZE(cache->log_size) * sizeof (cache->links[0]))
588   Если (!cache->hash || !cache->buckets || !cache->links)
590     Вызывает Debug (1, "Unable to allocate cache memory")
591     Возвращает -UNW_ENOMEM
593   Записывает в cache->prev_log_size значение cache->log_size
596 Записывает в cache->rr_head значение 0
598 Цикл — for (i = 0; i < DWARF_UNW_CACHE_SIZE(cache->log_size); ++i)
600   Записывает в cache->links[i].coll_chain значение -1
601   Записывает в cache->links[i].ip значение 0
602   Записывает в cache->links[i].valid значение 0
604 Цикл — for (i = 0; i< DWARF_UNW_HASH_SIZE(cache->log_size); ++i)
605   Записывает в cache->hash[i] значение -1
607 Возвращает 0
```

<a id="sym-1608054"></a>

## get_rs_cache

Source/ThirdParty/Android/libunwind/libunwind/src/dwarf/Gparser.c, строка 611 · function

```
struct:dwarf_rs_cache * get_rs_cache(unw_addr_space_t as,intrmask_t * saved_maskp)
```

AST с фрагментами · строки 611–646

```
613 Объявляет — struct dwarf_rs_cache *cache = &as->global_cache;
614 Объявляет — unw_caching_policy_t caching = as->caching_policy;
616 Если (caching == UNW_CACHE_NONE)
617   Возвращает NULL
619 Ветка препроцессора — #if defined(HAVE___CACHE_PER_THREAD) && HAVE___CACHE_PER_THREAD
620   Если (likely (caching == UNW_CACHE_PER_THREAD))
622     Объявляет — static _Thread_local struct dwarf_rs_cache tls_cache
622     Фрагмент с неоднозначным синтаксисом — __attribute__((tls_model("initial-exec")))
622     Операция — ;
623     Вызывает Debug (16, "using TLS cache\n")
624     Записывает в cache значение &tls_cache
626   Фрагмент с неоднозначным синтаксисом — else
627   Ветка препроцессора — #else
628     Если (likely (caching == UNW_CACHE_GLOBAL))
628       Операция — 
631 Вызывает Debug (16, "acquiring lock\n")
632 Вызывает lock_acquire (&cache->lock, *saved_maskp)
635 Если ((atomic_load (&as->cache_generation) != atomic_load (&cache->generation)) || !cache->hash)
639   Записывает в cache->log_size значение as->global_cache.log_size
640   Если (dwarf_flush_rs_cache (cache) < 0)
641     Возвращает NULL
642   Вызывает atomic_store (&cache->generation, atomic_load (&as->cache_generation))
645 Возвращает cache
```

<a id="sym-1608055"></a>

## put_rs_cache

Source/ThirdParty/Android/libunwind/libunwind/src/dwarf/Gparser.c, строка 649 · function

```
void put_rs_cache(unw_addr_space_t as,struct dwarf_rs_cache * cache,intrmask_t * saved_maskp)
```

AST · строки 649–657

```
652 Вызывает assert (as->caching_policy != UNW_CACHE_NONE)
654 Вызывает Debug (16, "unmasking signals/interrupts and releasing lock\n")
655 Если (likely (as->caching_policy == UNW_CACHE_GLOBAL))
656   Вызывает lock_release (&cache->lock, *saved_maskp)
```

<a id="sym-1608056"></a>

## hash

Source/ThirdParty/Android/libunwind/libunwind/src/dwarf/Gparser.c, строка 660 · function

```
unw_hash_index_t CONST_ATTR hash(unw_word_t ip,unsigned short log_size)
```

AST · строки 660–666

```
663 Операция — # define magic ((unw_word_t) 0x9e3779b97f4a7c16ULL)
665 Возвращает ip * magic >> ((sizeof(unw_word_t) * 8) - (log_size + 1))
```

<a id="sym-1608057"></a>

## cache_match

Source/ThirdParty/Android/libunwind/libunwind/src/dwarf/Gparser.c, строка 669 · function

```
long cache_match(struct dwarf_rs_cache * cache,unsigned short index,unw_word_t ip)
```

AST · строки 669–672

```
671 Возвращает (cache->links[index].valid && (ip == cache->links[index].ip))
```

<a id="sym-1608058"></a>

## rs_lookup

Source/ThirdParty/Android/libunwind/libunwind/src/dwarf/Gparser.c, строка 675 · function

```
dwarf_reg_state_t * rs_lookup(struct dwarf_rs_cache * cache,struct dwarf_cursor * c)
```

AST · строки 675–695

```
677 Объявляет — unsigned short index;
678 Объявляет — unw_word_t ip = c->ip;
680 Если (c->hint > 0)
682   Записывает в index значение c->hint - 1
683   Если (cache_match (cache, index, ip))
684     Возвращает &cache->buckets[index]
687 Цикл — for (index = cache->hash[hash (ip, cache->log_size)]; index < DWARF_UNW_CACHE_SIZE(cache->log_size); index = cache->links[index].coll_chain)
691   Если (cache_match (cache, index, ip))
692     Возвращает &cache->buckets[index]
694 Возвращает NULL
```

<a id="sym-1608059"></a>

## rs_new

Source/ThirdParty/Android/libunwind/libunwind/src/dwarf/Gparser.c, строка 698 · function

```
dwarf_reg_state_t * rs_new(struct dwarf_rs_cache * cache,struct dwarf_cursor * c)
```

AST · строки 698–731

```
700 Объявляет — unw_hash_index_t index;
701 Объявляет — unsigned short head;
703 Записывает в head значение cache->rr_head
704 Записывает в cache->rr_head значение (head + 1) & (DWARF_UNW_CACHE_SIZE(cache->log_size) - 1)
707 Если (cache->links[head].ip)
709   Объявляет — unsigned short *pindex;
710   Цикл — for (pindex = &cache->hash[hash (cache->links[head].ip, cache->log_size)]; *pindex < DWARF_UNW_CACHE_SIZE(cache->log_size); pindex = &cache->links[*pindex].coll_chain)
714     Если (*pindex == head)
716       Записывает в *pindex значение cache->links[*pindex].coll_chain
717       Выходит из ближайшего цикла или switch — break;
723 Записывает в index значение hash (c->ip, cache->log_size)
724 Записывает в cache->links[head].coll_chain значение cache->hash[index]
725 Записывает в cache->hash[index] значение head
727 Записывает в cache->links[head].ip значение c->ip
728 Записывает в cache->links[head].valid значение 1
729 Записывает в cache->links[head].signal_frame значение tdep_cache_frame(c)
730 Возвращает cache->buckets + head
```

<a id="sym-1608060"></a>

## create_state_record_for

Source/ThirdParty/Android/libunwind/libunwind/src/dwarf/Gparser.c, строка 734 · function

```
int create_state_record_for(struct dwarf_cursor * c,dwarf_state_record_t * sr,unw_word_t ip)
```

AST · строки 734–756

```
737 Объявляет — int ret;
738 Выбор ветви — switch (c->pi.format)
740   Ветка UNW_INFO_FORMAT_TABLE
741   Ветка UNW_INFO_FORMAT_REMOTE_TABLE
742     Если ((ret = setup_fde(c, sr)) < 0)
743       Возвращает ret
744     Записывает в ret значение parse_fde (c, ip, sr)
745     Выходит из ближайшего цикла или switch — break;
747   Ветка UNW_INFO_FORMAT_DYNAMIC
748     Записывает в ret значение parse_dynamic (c, ip, sr)
749     Выходит из ближайшего цикла или switch — break;
751   Ветка default
752     Вызывает Debug (1, "Unexpected unwind-info format %d\n", c->pi.format)
753     Записывает в ret значение -UNW_EINVAL
755 Возвращает ret
```

<a id="sym-1608061"></a>

## eval_location_expr

Source/ThirdParty/Android/libunwind/libunwind/src/dwarf/Gparser.c, строка 759 · function

```
int eval_location_expr(struct dwarf_cursor * c,unw_word_t stack_val,unw_addr_space_t as,unw_accessors_t * a,unw_word_t addr,dwarf_loc_t * locp,void * arg)
```

AST · строки 759–780

```
763 Объявляет — int ret, is_register;
764 Объявляет — unw_word_t len, val;
767 Если ((ret = dwarf_read_uleb128 (as, a, &addr, &len, arg)) < 0)
768   Возвращает ret
771 Если ((ret = dwarf_eval_expr (c, stack_val, &addr, len, &val, &is_register)) < 0)
772   Возвращает ret
774 Если (is_register)
775   Записывает в *locp значение DWARF_REG_LOC (c, dwarf_to_unw_regnum (val))
776 Иначе
777   Записывает в *locp значение DWARF_MEM_LOC (c, val)
779 Возвращает 0
```

<a id="sym-1608062"></a>

## aarch64_negate_ra_sign_state

Source/ThirdParty/Android/libunwind/libunwind/src/dwarf/Gparser.c, строка 787 · function

```
void aarch64_negate_ra_sign_state(dwarf_state_record_t * sr)
```

AST · строки 787–792

```
789 Объявляет — unw_word_t ra_sign_state = sr->rs_current.reg.val[UNW_AARCH64_RA_SIGN_STATE];
790 Обновляет ra_sign_state операцией ^= с 0x1
791 Вызывает set_reg(sr, UNW_AARCH64_RA_SIGN_STATE, DWARF_WHERE_SAME, ra_sign_state)
```

<a id="sym-1608063"></a>

## aarch64_strip_pac_remote

Source/ThirdParty/Android/libunwind/libunwind/src/dwarf/Gparser.c, строка 795 · function

```
unw_word_t aarch64_strip_pac_remote(unw_accessors_t * a,unw_addr_space_t as,void * arg,unw_word_t old_ip)
```

AST · строки 795–812

```
797 Если (a->ptrauth_insn_mask)
799   Объявляет — unw_word_t ip, insn_mask;
801   Записывает в insn_mask значение a->ptrauth_insn_mask(as, arg)
802   Записывает в ip значение old_ip & (~insn_mask)
804   Вызывает Debug(15, "stripping pac from address, before: %lx, after: %lx\n", old_ip, ip)
805   Возвращает ip
807 Иначе
809   Вызывает Debug(15, "return address %lx might be signed, but no means to obtain mask\n", old_ip)
810   Возвращает old_ip
```

<a id="sym-1608064"></a>

## aarch64_strip_pac_local

Source/ThirdParty/Android/libunwind/libunwind/src/dwarf/Gparser.c, строка 815 · function

```
unw_word_t aarch64_strip_pac_local(unw_word_t in_addr)
```

AST с фрагментами · строки 815–827

```
817 Объявляет — unw_word_t out_addr = in_addr;
819 Ветка препроцессора — #ifdef __aarch64__
821   Объявляет — register unsigned long long x30 __asm__("x30") = in_addr;
822   Операция — __asm__("hint 0x7" : "+r" (x30))
823   Записывает в out_addr значение x30
826 Возвращает out_addr
```

<a id="sym-1608065"></a>

## aarch64_get_ra_sign_state

Source/ThirdParty/Android/libunwind/libunwind/src/dwarf/Gparser.c, строка 830 · function

```
unw_word_t aarch64_get_ra_sign_state(struct dwarf_reg_state * rs)
```

Возвращает результат индексирования rs->reg.val значением UNW_AARCH64_RA_SIGN_STATE. Проверка допустимости индекса внутри оператора [] зависит от типа rs->reg.val.

AST · строки 830–833

```
832 Возвращает rs->reg.val[UNW_AARCH64_RA_SIGN_STATE]
```

<a id="sym-1608066"></a>

## apply_reg_state

Source/ThirdParty/Android/libunwind/libunwind/src/dwarf/Gparser.c, строка 838 · function

```
int apply_reg_state(struct dwarf_cursor * c,struct dwarf_reg_state * rs)
```

AST · строки 838–1000

```
840 Объявляет — unw_word_t regnum, addr, cfa, ip;
841 Объявляет — unw_word_t prev_ip, prev_cfa;
842 Объявляет — unw_addr_space_t as;
843 Объявляет — dwarf_loc_t cfa_loc;
844 Объявляет — unw_accessors_t *a;
845 Объявляет — int i, ret;
846 Объявляет — void *arg;
851 Если (rs->ret_addr_column >= DWARF_NUM_PRESERVED_REGS)
852   Вызывает Dprintf ("%s: return address entry %zu is outside of range of CIE", __FUNCTION__, rs->ret_addr_column)
854   Возвращает -UNW_EBADFRAME
857 Записывает в prev_ip значение c->ip
858 Записывает в prev_cfa значение c->cfa
860 Записывает в as значение c->as
861 Записывает в arg значение c->as_arg
862 Записывает в a значение unw_get_accessors_int (as)
867 Если (rs->reg.where[DWARF_CFA_REG_COLUMN] == DWARF_WHERE_REG)
874   Если ((rs->reg.val[DWARF_CFA_REG_COLUMN] == TDEP_DWARF_SP) && (TDEP_DWARF_SP < ARRAY_SIZE(rs->reg.val)) && (DWARF_IS_NULL_LOC(c->loc[TDEP_DWARF_SP])))
877     Записывает в cfa значение c->cfa
878   Иначе
880     Записывает в regnum значение dwarf_to_unw_regnum (rs->reg.val[DWARF_CFA_REG_COLUMN])
881     Если ((ret = unw_get_reg (dwarf_to_cursor(c), regnum, &cfa)) < 0)
882       Возвращает ret
884   Обновляет cfa операцией += с rs->reg.val[DWARF_CFA_OFF_COLUMN]
886 Иначе
890   Вызывает assert (rs->reg.where[DWARF_CFA_REG_COLUMN] == DWARF_WHERE_EXPR)
892   Записывает в addr значение rs->reg.val[DWARF_CFA_REG_COLUMN]
896   Если ((ret = eval_location_expr (c, 0, as, a, addr, &cfa_loc, arg)) < 0)
897     Возвращает ret
899   Если (DWARF_IS_REG_LOC (cfa_loc))
900     Возвращает -UNW_EBADFRAME
901   Записывает в cfa значение DWARF_GET_LOC (cfa_loc)
904 Объявляет — dwarf_loc_t new_loc[DWARF_NUM_PRESERVED_REGS];
905 Вызывает memcpy(new_loc, c->loc, sizeof(new_loc))
907 Цикл — for (i = 0; i < DWARF_NUM_PRESERVED_REGS; ++i)
909   Выбор ветви — switch ((dwarf_where_t) rs->reg.where[i])
911     Ветка DWARF_WHERE_UNDEF
912       Записывает в new_loc[i] значение DWARF_NULL_LOC
913       Выходит из ближайшего цикла или switch — break;
915     Ветка DWARF_WHERE_SAME
916       Выходит из ближайшего цикла или switch — break;
918     Ветка DWARF_WHERE_CFA
919       Записывает в new_loc[i] значение DWARF_VAL_LOC (c, cfa)
920       Выходит из ближайшего цикла или switch — break;
922     Ветка DWARF_WHERE_CFAREL
923       Записывает в new_loc[i] значение DWARF_MEM_LOC (c, cfa + rs->reg.val[i])
924       Выходит из ближайшего цикла или switch — break;
926     Ветка DWARF_WHERE_REG
927     Ветка препроцессора — #ifdef __s390x__
929       Если (unw_is_fpreg (dwarf_to_unw_regnum (rs->reg.val[i])))
931         Записывает в new_loc[i] значение DWARF_FPREG_LOC (c, dwarf_to_unw_regnum (rs->reg.val[i]))
932         Выходит из ближайшего цикла или switch — break;
935     Записывает в new_loc[i] значение new_loc[rs->reg.val[i]]
936     Выходит из ближайшего цикла или switch — break;
938     Ветка DWARF_WHERE_EXPR
939       Записывает в addr значение rs->reg.val[i]
942       Если ((ret = eval_location_expr (c, cfa, as, a, addr, new_loc + i, arg)) < 0)
943         Возвращает ret
944       Выходит из ближайшего цикла или switch — break;
946     Ветка DWARF_WHERE_VAL_EXPR
947       Записывает в addr значение rs->reg.val[i]
950       Если ((ret = eval_location_expr (c, cfa, as, a, addr, new_loc + i, arg)) < 0)
951         Возвращает ret
952       Записывает в new_loc[i] значение DWARF_VAL_LOC (c, DWARF_GET_LOC (new_loc[i]))
953       Выходит из ближайшего цикла или switch — break;
957 Вызывает memcpy(c->loc, new_loc, sizeof(new_loc))
959 Записывает в c->cfa значение cfa
961 Если (DWARF_IS_NULL_LOC (c->loc[rs->ret_addr_column]))
963   Записывает в c->ip значение 0
964   Записывает в ret значение 0
966 Иначе
968   Записывает в ret значение dwarf_get (c, c->loc[rs->ret_addr_column], &ip)
969   Если (ret < 0)
970     Возвращает ret
971   Ветка препроцессора — #ifdef UNW_TARGET_AARCH64
972     Если (aarch64_get_ra_sign_state(rs))
974       Если (c->as != unw_local_addr_space)
976         Записывает в ip значение aarch64_strip_pac_remote(a, as, arg, ip)
978       Иначе
980         Записывает в ip значение aarch64_strip_pac_local(ip)
984   Записывает в c->ip значение ip
985   Записывает в ret значение 1
989 Если (c->ip == prev_ip && c->cfa == prev_cfa)
991   Вызывает Dprintf ("%s: ip and cfa unchanged; stopping here (ip=0x%lx)\n", __FUNCTION__, (long) c->ip)
993   Возвращает -UNW_EBADFRAME
996 Если (c->stash_frames)
997   Вызывает tdep_stash_frame (c, rs)
999 Возвращает ret
```

<a id="sym-1608067"></a>

## find_reg_state

Source/ThirdParty/Android/libunwind/libunwind/src/dwarf/Gparser.c, строка 1004 · function

```
int find_reg_state(struct dwarf_cursor * c,dwarf_state_record_t * sr)
```

AST · строки 1004–1057

```
1006 Объявляет — dwarf_reg_state_t *rs = NULL;
1007 Объявляет — struct dwarf_rs_cache *cache;
1008 Объявляет — int ret = 0;
1009 Объявляет — intrmask_t saved_mask;
1011 Если ((cache = get_rs_cache(c->as, &saved_mask)) && (rs = rs_lookup(cache, c)))
1015   Объявляет — unsigned short index = rs - cache->buckets;
1016   Записывает в c->use_prev_instr значение ! cache->links[index].signal_frame
1017   Вызывает memcpy (&sr->rs_current, rs, sizeof (*rs))
1019 Иначе
1021   Записывает в ret значение fetch_proc_info (c, c->ip)
1022   Объявляет — int next_use_prev_instr = c->use_prev_instr;
1023   Если (ret >= 0)
1026     Вызывает assert(c->pi.unwind_info)
1027     Объявляет — struct dwarf_cie_info *dci = c->pi.unwind_info;
1028     Записывает в next_use_prev_instr значение ! dci->signal_frame
1029     Записывает в ret значение create_state_record_for (c, sr, c->ip)
1031   Вызывает put_unwind_info (c, &c->pi)
1032   Записывает в c->use_prev_instr значение next_use_prev_instr
1034   Если (cache && ret >= 0)
1036     Записывает в rs значение rs_new (cache, c)
1037     Записывает в cache->links[rs - cache->buckets].hint значение 0
1038     Вызывает memcpy(rs, &sr->rs_current, sizeof(*rs))
1042 Объявляет — unsigned short index = -1;
1043 Если (cache)
1045   Если (rs)
1047     Записывает в index значение rs - cache->buckets
1048     Записывает в c->hint значение cache->links[index].hint
1049     Записывает в cache->links[c->prev_rs].hint значение index + 1
1050     Записывает в c->prev_rs значение index
1052   Если (ret >= 0)
1053     Вызывает tdep_reuse_frame (c, cache->links[index].signal_frame)
1054   Вызывает put_rs_cache (c->as, cache, &saved_mask)
1056 Возвращает ret
```

<a id="sym-1608068"></a>

## dwarf_step

Source/ThirdParty/Android/libunwind/libunwind/src/dwarf/Gparser.c, строка 1062 · function

```
HIDDEN int dwarf_step(struct dwarf_cursor * c)
```

AST · строки 1062–1069

```
1064 Объявляет — int ret;
1065 Объявляет — dwarf_state_record_t sr;
1066 Если ((ret = find_reg_state (c, &sr)) < 0)
1067   Возвращает ret
1068 Возвращает apply_reg_state (c, &sr.rs_current)
```

<a id="sym-1608069"></a>

## dwarf_make_proc_info

Source/ThirdParty/Android/libunwind/libunwind/src/dwarf/Gparser.c, строка 1072 · function

```
HIDDEN int dwarf_make_proc_info(struct dwarf_cursor * c)
```

AST с фрагментами · строки 1072–1095

```
1074 Ветка препроцессора — #if 0
1075   Если (c->as->caching_policy == UNW_CACHE_NONE || get_cached_proc_info (c) < 0)
1076     Операция — 
1081 Объявляет — dwarf_state_record_t sr;
1082 Записывает в sr.args_size значение 0
1083 Объявляет — int ret;
1086 Записывает в ret значение fetch_proc_info (c, c->ip)
1087 Если (ret >= 0)
1088   Записывает в ret значение create_state_record_for (c, &sr, c->ip)
1089 Вызывает put_unwind_info (c, &c->pi)
1090 Если (ret < 0)
1091   Возвращает ret
1092 Записывает в c->args_size значение sr.args_size
1094 Возвращает 0
```

<a id="sym-1608070"></a>

## dwarf_reg_states_dynamic_iterate

Source/ThirdParty/Android/libunwind/libunwind/src/dwarf/Gparser.c, строка 1098 · function

```
int dwarf_reg_states_dynamic_iterate(struct dwarf_cursor * c,unw_reg_states_callback cb,void * token)
```

AST · строки 1098–1104

```
1102 Вызывает Debug (1, "Not yet implemented\n")
1103 Возвращает -UNW_ENOINFO
```

<a id="sym-1608071"></a>

## dwarf_reg_states_table_iterate

Source/ThirdParty/Android/libunwind/libunwind/src/dwarf/Gparser.c, строка 1107 · function

```
int dwarf_reg_states_table_iterate(struct dwarf_cursor * c,unw_reg_states_callback cb,void * token)
```

AST · строки 1107–1136

```
1111 Объявляет — dwarf_state_record_t sr;
1112 Объявляет — int ret = setup_fde(c, &sr);
1113 Объявляет — struct dwarf_cie_info *dci = c->pi.unwind_info;
1114 Объявляет — unw_word_t addr = dci->fde_instr_start;
1115 Объявляет — unw_word_t curr_ip = c->pi.start_ip;
1116 Объявляет — dwarf_stackable_reg_state_t *rs_stack = NULL;
1117 Цикл с условием — while (ret >= 0 && curr_ip < c->pi.end_ip && addr < dci->fde_instr_end)
1119   Объявляет — unw_word_t prev_ip = curr_ip;
1120   Записывает в ret значение run_cfi_program (c, &sr, &curr_ip, prev_ip, &addr, dci->fde_instr_end, &rs_stack, dci)
1122   Если (ret >= 0 && prev_ip < curr_ip)
1123     Записывает в ret значение cb(token, &sr.rs_current, sizeof(sr.rs_current), prev_ip, curr_ip)
1125 Вызывает empty_rstate_stack(&rs_stack)
1126 Ветка препроцессора — #if defined(NEED_LAST_IP)
1127   Если (ret >= 0 && curr_ip < c->pi.last_ip)
1129     Записывает в ret значение cb(token, &sr.rs_current, sizeof(sr.rs_current), curr_ip, c->pi.last_ip)
1130   Ветка препроцессора — #else
1131     Если (ret >= 0 && curr_ip < c->pi.end_ip)
1133       Записывает в ret значение cb(token, &sr.rs_current, sizeof(sr.rs_current), curr_ip, c->pi.end_ip)
1135 Возвращает ret
```

<a id="sym-1608072"></a>

## dwarf_reg_states_iterate

Source/ThirdParty/Android/libunwind/libunwind/src/dwarf/Gparser.c, строка 1139 · function

```
HIDDEN int dwarf_reg_states_iterate(struct dwarf_cursor * c,unw_reg_states_callback cb,void * token)
```

AST · строки 1139–1170

```
1143 Объявляет — int ret = fetch_proc_info (c, c->ip);
1144 Объявляет — int next_use_prev_instr = c->use_prev_instr;
1145 Если (ret >= 0)
1148   Вызывает assert(c->pi.unwind_info)
1149   Объявляет — struct dwarf_cie_info *dci = c->pi.unwind_info;
1150   Записывает в next_use_prev_instr значение ! dci->signal_frame
1151   Выбор ветви — switch (c->pi.format)
1153     Ветка UNW_INFO_FORMAT_TABLE
1154     Ветка UNW_INFO_FORMAT_REMOTE_TABLE
1155       Записывает в ret значение dwarf_reg_states_table_iterate(c, cb, token)
1156       Выходит из ближайшего цикла или switch — break;
1158     Ветка UNW_INFO_FORMAT_DYNAMIC
1159       Записывает в ret значение dwarf_reg_states_dynamic_iterate (c, cb, token)
1160       Выходит из ближайшего цикла или switch — break;
1162     Ветка default
1163       Вызывает Debug (1, "Unexpected unwind-info format %d\n", c->pi.format)
1164       Записывает в ret значение -UNW_EINVAL
1167 Вызывает put_unwind_info (c, &c->pi)
1168 Записывает в c->use_prev_instr значение next_use_prev_instr
1169 Возвращает ret
```

<a id="sym-1608073"></a>

## dwarf_apply_reg_state

Source/ThirdParty/Android/libunwind/libunwind/src/dwarf/Gparser.c, строка 1173 · function

```
HIDDEN int dwarf_apply_reg_state(struct dwarf_cursor * c,struct dwarf_reg_state * rs)
```

Возвращает результат apply_reg_state с аргументами c, rs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1173–1176

```
1175 Возвращает apply_reg_state(c, rs)
```

<a id="sym-1608074"></a>

## dwarf_read_encoded_pointer

Source/ThirdParty/Android/libunwind/libunwind/src/dwarf/Gpe.c, строка 32 · function

```
HIDDEN int dwarf_read_encoded_pointer(unw_addr_space_t as,unw_accessors_t * a,unw_word_t * addr,unsigned char encoding,const unw_proc_info_t * pi,unw_word_t * valp,void * arg)
```

AST · строки 32–39

```
37 Возвращает dwarf_read_encoded_pointer_inlined (as, a, addr, encoding, pi, valp, arg)
```

<a id="sym-1608075"></a>

## dwarf_init

Source/ThirdParty/Android/libunwind/libunwind/src/dwarf/global.c, строка 32 · function

```
HIDDEN int dwarf_init(void)
```

AST · строки 32–37

```
34 Вызывает mempool_init (&dwarf_reg_state_pool, sizeof (dwarf_stackable_reg_state_t), 0)
35 Вызывает mempool_init (&dwarf_cie_info_pool, sizeof (struct dwarf_cie_info), 0)
36 Возвращает 0
```

<a id="sym-1608076"></a>

## Elf_W

Source/ThirdParty/Android/libunwind/libunwind/src/elfxx.c, строка 37 · function

```
Elf_W(Shdr)
```

Границы Ctags с фрагментами · строки 37–53

```
40 Операция — Elf_W (Ehdr) *ehdr = ei->image
41 Вызывает Elf_W (Off)
43 Записывает в soff значение ehdr->e_shoff
44 Если (soff + ehdr->e_shnum * ehdr->e_shentsize > ei->size)
46   Вызывает Debug (1, "section table outside of image? (%lu > %lu)\n", (unsigned long) (soff + ehdr->e_shnum * ehdr->e_shentsize), (unsigned long) ei->size)
49   Возвращает NULL
52 Возвращает (Elf_W (Shdr) *) ((char *) ei->image + soff)
```

<a id="sym-1608077"></a>

## elf_w

Source/ThirdParty/Android/libunwind/libunwind/src/elfxx.c, строка 56 · function

```
char * elf_w(string_table)
```

AST с фрагментами · строки 56–85

```
58 Операция — Elf_W (Ehdr) *ehdr = ei->image
59 Операция — Elf_W (Off) soff, str_soff
60 Операция — Elf_W (Shdr) *str_shdr
63 Записывает в soff значение ehdr->e_shoff
65 Записывает в str_soff значение soff + (section * ehdr->e_shentsize)
66 Если (str_soff + ehdr->e_shentsize > ei->size)
68   Вызывает Debug (1, "string shdr table outside of image? (%lu > %lu)\n", (unsigned long) (str_soff + ehdr->e_shentsize), (unsigned long) ei->size)
71   Возвращает NULL
73 Записывает в str_shdr значение (Elf_W (Shdr) *) ((char *) ei->image + str_soff)
75 Если (str_shdr->sh_offset + str_shdr->sh_size > ei->size)
77   Вызывает Debug (1, "string table outside of image? (%lu > %lu)\n", (unsigned long) (str_shdr->sh_offset + str_shdr->sh_size), (unsigned long) ei->size)
80   Возвращает NULL
83 Вызывает Debug (16, "strtab=0x%lx\n", (long) str_shdr->sh_offset)
84 Возвращает ei->image + str_shdr->sh_offset
```

<a id="sym-1608078"></a>

## elf_w

Source/ThirdParty/Android/libunwind/libunwind/src/elfxx.c, строка 88 · function

```
int elf_w(lookup_symbol)
```

AST с фрагментами · строки 88–158

```
93 Объявляет — size_t syment_size;
94 Операция — Elf_W (Ehdr) *ehdr = ei->image
95 Операция — Elf_W (Sym) *sym, *symtab, *symtab_end
96 Операция — Elf_W (Shdr) *shdr
97 Вызывает Elf_W (Addr)
98 Объявляет — int i, ret = -UNW_ENOINFO;
99 Объявляет — char *strtab;
101 Если (!elf_w (valid_object) (ei))
102   Возвращает -UNW_ENOINFO
104 Записывает в shdr значение elf_w (section_table) (ei)
105 Если (!shdr)
106   Возвращает -UNW_ENOINFO
108 Цикл — for (i = 0; i < ehdr->e_shnum; ++i)
110   Выбор ветви — switch (shdr->sh_type)
112     Ветка SHT_SYMTAB
113     Ветка SHT_DYNSYM
114       Записывает в symtab значение (Elf_W (Sym) *) ((char *) ei->image + shdr->sh_offset)
115       Записывает в symtab_end значение (Elf_W (Sym) *) ((char *) symtab + shdr->sh_size)
116       Записывает в syment_size значение shdr->sh_entsize
118       Записывает в strtab значение elf_w (string_table) (ei, shdr->sh_link)
119       Если (!strtab)
120         Выходит из ближайшего цикла или switch — break;
122       Вызывает Debug (16, "symtab=0x%lx[%d]\n", (long) shdr->sh_offset, shdr->sh_type)
125       Цикл — for (sym = symtab; sym < symtab_end; sym = (Elf_W (Sym) *) ((char *) sym + syment_size))
129         Если (ELF_W (ST_TYPE) (sym->st_info) == STT_FUNC && sym->st_shndx != SHN_UNDEF)
132           Записывает в val значение sym->st_value
133           Если (sym->st_shndx != SHN_ABS)
134             Обновляет val операцией += с load_offset
135           Если (tdep_get_func_addr (as, val, &val) < 0)
136             Переходит к следующей итерации — continue;
137           Вызывает Debug (16, "0x%016lx info=0x%02x %s\n", (long) val, sym->st_info, strtab + sym->st_name)
140           Если ((Elf_W (Addr)) (ip - val) < *min_dist)
142             Записывает в *min_dist значение (Elf_W (Addr)) (ip - val)
143             Вызывает strncpy (buf, strtab + sym->st_name, buf_len)
144             Записывает в buf[buf_len - 1] значение '\0'
145             Записывает в ret значение (strlen (strtab + sym->st_name) >= buf_len ? -UNW_ENOMEM : 0)
150       Выходит из ближайшего цикла или switch — break;
152     Ветка default
153       Выходит из ближайшего цикла или switch — break;
155   Записывает в shdr значение (Elf_W (Shdr) *) (((char *) shdr) + ehdr->e_shentsize)
157 Возвращает ret
```

<a id="sym-1608079"></a>

## elf_w

Source/ThirdParty/Android/libunwind/libunwind/src/elfxx.c, строка 161 · function

```
Addr elf_w(get_load_offset)
```

AST с фрагментами · строки 161–185

```
164 Обновляет Elf_W (Addr) операцией offset = с 0
165 Операция — Elf_W (Ehdr) *ehdr
166 Операция — Elf_W (Phdr) *phdr
167 Объявляет — int i;
172 Объявляет — unsigned long pagesize_alignment_mask = ~(((unsigned long)getpagesize()) - 1UL);
174 Записывает в ehdr значение ei->image
175 Записывает в phdr значение (Elf_W (Phdr) *) ((char *) ei->image + ehdr->e_phoff)
177 Цикл — for (i = 0; i < ehdr->e_phnum; ++i)
178   Если (phdr[i].p_type == PT_LOAD && (phdr[i].p_offset & pagesize_alignment_mask) == mapoff)
180     Записывает в offset значение segbase - phdr[i].p_vaddr + (phdr[i].p_offset & (~pagesize_alignment_mask))
181     Выходит из ближайшего цикла или switch — break;
184 Возвращает offset
```

<a id="sym-1608080"></a>

## xz_uncompressed_size

Source/ThirdParty/Android/libunwind/libunwind/src/elfxx.c, строка 189 · function

```
size_t xz_uncompressed_size(uint8_t * compressed,size_t length)
```

AST · строки 189–218

```
191 Объявляет — uint64_t memlimit = UINT64_MAX;
192 Объявляет — size_t ret = 0, pos = 0;
193 Объявляет — lzma_stream_flags options;
194 Объявляет — lzma_index *index;
196 Если (length < LZMA_STREAM_HEADER_SIZE)
197   Возвращает 0
199 Объявляет — uint8_t *footer = compressed + length - LZMA_STREAM_HEADER_SIZE;
200 Если (lzma_stream_footer_decode (&options, footer) != LZMA_OK)
201   Возвращает 0
203 Если (length < LZMA_STREAM_HEADER_SIZE + options.backward_size)
204   Возвращает 0
206 Объявляет — uint8_t *indexdata = footer - options.backward_size;
207 Если (lzma_index_buffer_decode (&index, &memlimit, NULL, indexdata, &pos, options.backward_size) != LZMA_OK)
209   Возвращает 0
211 Если (lzma_index_size (index) == options.backward_size)
213   Записывает в ret значение lzma_index_uncompressed_size (index)
216 Вызывает lzma_index_end (index, NULL)
217 Возвращает ret
```

<a id="sym-1608081"></a>

## elf_w

Source/ThirdParty/Android/libunwind/libunwind/src/elfxx.c, строка 221 · function

```
int elf_w(extract_minidebuginfo)
```

AST · строки 221–262

```
223 Операция — Elf_W (Shdr) *shdr
224 Объявляет — uint8_t *compressed = NULL;
225 Объявляет — uint64_t memlimit = UINT64_MAX;
226 Объявляет — size_t compressed_len, uncompressed_len;
228 Записывает в shdr значение elf_w (find_section) (ei, ".gnu_debugdata")
229 Если (!shdr)
230   Возвращает 0
232 Записывает в compressed значение ((uint8_t *) ei->image) + shdr->sh_offset
233 Записывает в compressed_len значение shdr->sh_size
235 Записывает в uncompressed_len значение xz_uncompressed_size (compressed, compressed_len)
236 Если (uncompressed_len == 0)
238   Вызывает Debug (1, "invalid .gnu_debugdata contents\n")
239   Возвращает 0
242 Записывает в mdi->size значение uncompressed_len
243 Записывает в mdi->image значение mmap (NULL, uncompressed_len, PROT_READ|PROT_WRITE, MAP_PRIVATE|MAP_ANONYMOUS, -1, 0)
246 Если (mdi->image == MAP_FAILED)
247   Возвращает 0
249 Объявляет — size_t in_pos = 0, out_pos = 0;
250 Объявляет — lzma_ret lret;
251 Записывает в lret значение lzma_stream_buffer_decode (&memlimit, 0, NULL, compressed, &in_pos, compressed_len, mdi->image, &out_pos, mdi->size)
254 Если (lret != LZMA_OK)
256   Вызывает Debug (1, "LZMA decompression failed: %d\n", lret)
257   Вызывает munmap (mdi->image, mdi->size)
258   Возвращает 0
261 Возвращает 1
```

<a id="sym-1608082"></a>

## elf_w

Source/ThirdParty/Android/libunwind/libunwind/src/elfxx.c, строка 265 · function

```
int elf_w(extract_minidebuginfo)
```

AST · строки 265–268

```
267 Возвращает 0
```

<a id="sym-1608083"></a>

## elf_w

Source/ThirdParty/Android/libunwind/libunwind/src/elfxx.c, строка 277 · function

```
HIDDEN int elf_w(get_proc_name_in_image)
```

AST с фрагментами · строки 277–312

```
283 Вызывает Elf_W (Addr)
283 Операция — load_offset
284 Вызывает Elf_W (Addr)
284 Записывает в min_dist значение ~(Elf_W (Addr))0
285 Объявляет — int ret;
287 Записывает в load_offset значение elf_w (get_load_offset) (ei, segbase, mapoff)
288 Записывает в ret значение elf_w (lookup_symbol) (as, ip, ei, load_offset, buf, buf_len, &min_dist)
292 Объявляет — struct elf_image mdi;
293 Если (elf_w (extract_minidebuginfo) (ei, &mdi))
295   Объявляет — int ret_mdi = elf_w (lookup_symbol) (as, ip, &mdi, load_offset, buf, buf_len, &min_dist);
299   Если (ret_mdi == 0 || ret_mdi == -UNW_ENOMEM)
301     Записывает в ret значение ret_mdi
304   Вызывает munmap (mdi.image, mdi.size)
307 Если (min_dist >= ei->size)
308   Возвращает -UNW_ENOINFO
309 Если (offp)
310   Записывает в *offp значение min_dist
311 Возвращает ret
```

<a id="sym-1608084"></a>

## elf_w

Source/ThirdParty/Android/libunwind/libunwind/src/elfxx.c, строка 315 · function

```
HIDDEN int elf_w(get_proc_name)
```

AST · строки 315–337

```
318 Объявляет — unsigned long segbase, mapoff;
319 Объявляет — struct elf_image ei;
320 Объявляет — int ret;
321 Объявляет — char file[PATH_MAX];
323 Записывает в ret значение tdep_get_elf_image (&ei, pid, ip, &segbase, &mapoff, file, PATH_MAX)
324 Если (ret < 0)
325   Возвращает ret
327 Записывает в ret значение elf_w (load_debuglink) (file, &ei, 1)
328 Если (ret < 0)
329   Возвращает ret
331 Записывает в ret значение elf_w (get_proc_name_in_image) (as, &ei, segbase, mapoff, ip, buf, buf_len, offp)
333 Вызывает munmap (ei.image, ei.size)
334 Записывает в ei.image значение NULL
336 Возвращает ret
```

<a id="sym-1608085"></a>

## Elf_W

Source/ThirdParty/Android/libunwind/libunwind/src/elfxx.c, строка 339 · function

```
HIDDEN Elf_W(Shdr)
```

Границы Ctags с фрагментами · строки 339–381

```
342 Операция — Elf_W (Ehdr) *ehdr = ei->image
343 Операция — Elf_W (Shdr) *shdr
344 Объявляет — char *strtab;
345 Объявляет — int i;
347 Если (!elf_w (valid_object) (ei))
348   Возвращает 0
350 Записывает в shdr значение elf_w (section_table) (ei)
351 Если (!shdr)
352   Возвращает 0
354 Записывает в strtab значение elf_w (string_table) (ei, ehdr->e_shstrndx)
355 Если (!strtab)
356   Возвращает 0
358 Цикл — for (i = 0; i < ehdr->e_shnum; ++i)
360   Если (strcmp (strtab + shdr->sh_name, secname) == 0)
362     Если (shdr->sh_offset + shdr->sh_size > ei->size)
364       Вызывает Debug (1, "section \"%s\" outside image? (0x%lu > 0x%lu)\n", secname, (unsigned long) shdr->sh_offset + shdr->sh_size, (unsigned long) ei->size)
368       Возвращает 0
371     Вызывает Debug (16, "found section \"%s\" at 0x%lx\n", secname, (unsigned long) shdr->sh_offset)
373     Возвращает shdr
376   Записывает в shdr значение (Elf_W (Shdr) *) (((char *) shdr) + ehdr->e_shentsize)
380 Возвращает 0
```

<a id="sym-1608086"></a>

## elf_w

Source/ThirdParty/Android/libunwind/libunwind/src/elfxx.c, строка 391 · function

```
HIDDEN int elf_w(load_debuglink)
```

AST · строки 391–487

```
393 Объявляет — int ret;
394 Операция — Elf_W (Shdr) *shdr
395 Операция — Elf_W (Ehdr) *prev_image
396 Объявляет — off_t prev_size;
398 Если (!ei->image)
400   Записывает в ret значение elf_map_image(ei, file)
401   Если (ret)
402     Возвращает ret
405 Записывает в prev_image значение ei->image
406 Записывает в prev_size значение ei->size
409 Если (is_local == -1)
410   Возвращает 0
413 Записывает в shdr значение elf_w (find_section) (ei, ".gnu_debuglink")
414 Если (shdr)
415   Если (shdr->sh_size >= PATH_MAX || (shdr->sh_offset + shdr->sh_size > ei->size))
418     Возвращает 0
422   Объявляет — char linkbuf[shdr->sh_size];
423   Объявляет — char *link = ((char *) ei->image) + shdr->sh_offset;
424   Объявляет — char *p;
425   Объявляет — static const char *debugdir = "/usr/lib/debug";
426   Объявляет — char basedir[strlen(file) + 1];
427   Объявляет — char newname[shdr->sh_size + strlen (debugdir) + strlen (file) + 9];
429   Вызывает memcpy(linkbuf, link, shdr->sh_size)
431   Если (memchr (linkbuf, 0, shdr->sh_size) == NULL)
432     Возвращает 0
434   Записывает в ei->image значение NULL
436   Вызывает Debug(1, "Found debuglink section, following %s\n", linkbuf)
438   Записывает в p значение strrchr (file, '/')
439   Если (p != NULL)
441     Вызывает memcpy (basedir, file, p - file)
442     Записывает в basedir[p - file] значение '\0'
444   Иначе
445     Записывает в basedir[0] значение 0
447   Вызывает strcpy (newname, basedir)
448   Вызывает strcat (newname, "/")
449   Вызывает strcat (newname, linkbuf)
450   Записывает в ret значение elf_w (load_debuglink) (newname, ei, -1)
452   Если (ret == -1)
454     Вызывает strcpy (newname, basedir)
455     Вызывает strcat (newname, "/.debug/")
456     Вызывает strcat (newname, linkbuf)
457     Записывает в ret значение elf_w (load_debuglink) (newname, ei, -1)
460   Если (ret == -1 && is_local == 1)
462     Вызывает strcpy (newname, debugdir)
463     Вызывает strcat (newname, basedir)
464     Вызывает strcat (newname, "/")
465     Вызывает strcat (newname, linkbuf)
466     Записывает в ret значение elf_w (load_debuglink) (newname, ei, -1)
469   Если (ret == -1)
472     Записывает в ei->image значение prev_image
473     Записывает в ei->size значение prev_size
475     Возвращает 0
477   Иначе
479     Вызывает munmap (prev_image, prev_size)
482   Возвращает ret
486 Возвращает 0
```

<a id="sym-1608087"></a>

## unw_apply_reg_state

Source/ThirdParty/Android/libunwind/libunwind/src/hppa/Gapply_reg_state.c, строка 31 · function

```
int unw_apply_reg_state(unw_cursor_t * cursor,void * reg_states_data)
```

AST · строки 31–37

```
34 Объявляет — struct cursor *c = (struct cursor *) cursor;
36 Возвращает dwarf_apply_reg_state (&c->dwarf, (dwarf_reg_state_t *)reg_states_data)
```

<a id="sym-1608088"></a>

## unw_create_addr_space

Source/ThirdParty/Android/libunwind/libunwind/src/hppa/Gcreate_addr_space.c, строка 31 · function

```
unw_addr_space_t unw_create_addr_space(unw_accessors_t * a,int byte_order)
```

AST · строки 31–54

```
33 Ветка препроцессора — #ifdef UNW_LOCAL_ONLY
34   Возвращает NULL
35   Ветка препроцессора — #else
36     Объявляет — unw_addr_space_t as;
41     Если (byte_order != 0 && byte_order != UNW_BIG_ENDIAN)
42       Возвращает NULL
44     Записывает в as значение malloc (sizeof (*as))
45     Если (!as)
46       Возвращает NULL
48     Вызывает memset (as, 0, sizeof (*as))
50     Записывает в as->acc значение *a
52     Возвращает as
```

<a id="sym-1608089"></a>

## unw_get_proc_info

Source/ThirdParty/Android/libunwind/libunwind/src/hppa/Gget_proc_info.c, строка 29 · function

```
int unw_get_proc_info(unw_cursor_t * cursor,unw_proc_info_t * pi)
```

AST · строки 29–46

```
31 Объявляет — struct cursor *c = (struct cursor *) cursor;
33 Если (dwarf_make_proc_info (&c->dwarf) < 0)
39   Вызывает memset (pi, 0, sizeof (*pi))
40   Записывает в pi->start_ip значение c->dwarf.ip
41   Записывает в pi->end_ip значение c->dwarf.ip + 4
42   Возвращает 0
44 Записывает в *pi значение c->dwarf.pi
45 Возвращает 0
```

<a id="sym-1608090"></a>

## unw_get_save_loc

Source/ThirdParty/Android/libunwind/libunwind/src/hppa/Gget_save_loc.c, строка 29 · function

```
int unw_get_save_loc(unw_cursor_t * cursor,int reg,unw_save_loc_t * sloc)
```

AST с фрагментами · строки 29–59

```
32 Объявляет — dwarf_loc_t loc;
34 Записывает в loc значение DWARF_NULL_LOC
36 Операция — #warning FIX ME!
38 Вызывает memset (sloc, 0, sizeof (*sloc))
40 Если (DWARF_IS_NULL_LOC (loc))
42   Записывает в sloc->type значение UNW_SLT_NONE
43   Возвращает 0
46 Ветка препроцессора — #if !defined(UNW_LOCAL_ONLY)
47   Если (DWARF_IS_REG_LOC (loc))
49     Записывает в sloc->type значение UNW_SLT_REG
50     Записывает в sloc->u.regnum значение DWARF_GET_LOC (loc)
52   Фрагмент с неоднозначным синтаксисом — else
55 Записывает в sloc->type значение UNW_SLT_MEMORY
56 Записывает в sloc->u.addr значение DWARF_GET_LOC (loc)
58 Возвращает 0
```

<a id="sym-1608091"></a>

## define_lock

Source/ThirdParty/Android/libunwind/libunwind/src/hppa/Gglobal.c, строка 28 · prototype

```
HIDDEN define_lock(hppa_lock)
```

Реализация для этой записи пока не установлена.

<a id="sym-1608092"></a>

## tdep_init

Source/ThirdParty/Android/libunwind/libunwind/src/hppa/Gglobal.c, строка 32 · function

```
HIDDEN void tdep_init(void)
```

AST · строки 32–55

```
34 Объявляет — intrmask_t saved_mask;
36 Вызывает sigfillset (&unwi_full_mask)
38 Вызывает lock_acquire (&hppa_lock, saved_mask)
40 Если (atomic_load(&tdep_init_done))
42   Переходит к метке — goto out;
44 Вызывает mi_init ()
46 Вызывает dwarf_init ()
48 Ветка препроцессора — #ifndef UNW_REMOTE_ONLY
49   Вызывает hppa_local_addr_space_init ()
51 Вызывает atomic_store(&tdep_init_done, 1)
53 Операция — out: lock_release (&hppa_lock, saved_mask);
```

<a id="sym-1608093"></a>

## uc_addr

Source/ThirdParty/Android/libunwind/libunwind/src/hppa/Ginit.c, строка 44 · function

```
void * uc_addr(ucontext_t * uc,int reg)
```

AST · строки 44–55

```
46 Объявляет — void *addr;
48 Если ((unsigned) (reg - UNW_HPPA_GR) < 32)
49   Записывает в addr значение &uc->uc_mcontext.sc_gr[reg - UNW_HPPA_GR]
50 Иначе
50   Если ((unsigned) (reg - UNW_HPPA_FR) < 32)
51     Записывает в addr значение &uc->uc_mcontext.sc_fr[reg - UNW_HPPA_FR]
52   Иначе
53     Записывает в addr значение NULL
54 Возвращает addr
```

<a id="sym-1608094"></a>

## _Uhppa_uc_addr

Source/ThirdParty/Android/libunwind/libunwind/src/hppa/Ginit.c, строка 60 · function

```
void * _Uhppa_uc_addr(ucontext_t * uc,int reg)
```

AST · строки 60–63

```
62 Возвращает uc_addr (uc, reg)
```

<a id="sym-1608095"></a>

## put_unwind_info

Source/ThirdParty/Android/libunwind/libunwind/src/hppa/Ginit.c, строка 68 · function

```
void put_unwind_info(unw_addr_space_t as,unw_proc_info_t * proc_info,void * arg)
```

AST · строки 68–71

```
69 Пустое тело функции.
```

<a id="sym-1608096"></a>

## get_dyn_info_list_addr

Source/ThirdParty/Android/libunwind/libunwind/src/hppa/Ginit.c, строка 74 · function

```
int get_dyn_info_list_addr(unw_addr_space_t as,unw_word_t * dyn_info_list_addr,void * arg)
```

AST · строки 74–85

```
77 Ветка препроцессора — #ifndef UNW_LOCAL_ONLY
78   Операция — # pragma weak _U_dyn_info_list_addr
79   Если (!_U_dyn_info_list_addr)
80     Возвращает -UNW_ENOINFO
83 Записывает в *dyn_info_list_addr значение _U_dyn_info_list_addr ()
84 Возвращает 0
```

<a id="sym-1608097"></a>

## access_mem

Source/ThirdParty/Android/libunwind/libunwind/src/hppa/Ginit.c, строка 88 · function

```
int access_mem(unw_addr_space_t as,unw_word_t addr,unw_word_t * val,int write,void * arg)
```

AST · строки 88–102

```
91 Если (write)
93   Вызывает Debug (12, "mem[%x] <- %x\n", addr, *val)
94   Записывает в *(unw_word_t *) addr значение *val
96 Иначе
98   Записывает в *val значение *(unw_word_t *) addr
99   Вызывает Debug (12, "mem[%x] -> %x\n", addr, *val)
101 Возвращает 0
```

<a id="sym-1608098"></a>

## access_reg

Source/ThirdParty/Android/libunwind/libunwind/src/hppa/Ginit.c, строка 105 · function

```
int access_reg(unw_addr_space_t as,unw_regnum_t reg,unw_word_t * val,int write,void * arg)
```

AST · строки 105–133

```
108 Объявляет — unw_word_t *addr;
109 Объявляет — ucontext_t *uc = arg;
111 Если ((unsigned int) (reg - UNW_HPPA_FR) < 32)
112   Переходит к метке — goto badreg;
114 Записывает в addr значение uc_addr (uc, reg)
115 Если (!addr)
116   Переходит к метке — goto badreg;
118 Если (write)
120   Записывает в *(unw_word_t *) addr значение *val
121   Вызывает Debug (12, "%s <- %x\n", unw_regname (reg), *val)
123 Иначе
125   Записывает в *val значение *(unw_word_t *) addr
126   Вызывает Debug (12, "%s -> %x\n", unw_regname (reg), *val)
128 Возвращает 0
130 Операция — badreg: Debug (1, "bad register number %u\n", reg);
132 Возвращает -UNW_EBADREG
```

<a id="sym-1608099"></a>

## access_fpreg

Source/ThirdParty/Android/libunwind/libunwind/src/hppa/Ginit.c, строка 136 · function

```
int access_fpreg(unw_addr_space_t as,unw_regnum_t reg,unw_fpreg_t * val,int write,void * arg)
```

AST · строки 136–167

```
139 Объявляет — ucontext_t *uc = arg;
140 Объявляет — unw_fpreg_t *addr;
142 Если ((unsigned) (reg - UNW_HPPA_FR) > 32)
143   Переходит к метке — goto badreg;
145 Записывает в addr значение uc_addr (uc, reg)
146 Если (!addr)
147   Переходит к метке — goto badreg;
149 Если (write)
151   Вызывает Debug (12, "%s <- %08x.%08x\n", unw_regname (reg), val->raw.bits[1], val->raw.bits[0])
153   Записывает в *(unw_fpreg_t *) addr значение *val
155 Иначе
157   Записывает в *val значение *(unw_fpreg_t *) addr
158   Вызывает Debug (12, "%s -> %08x.%08x\n", unw_regname (reg), val->raw.bits[1], val->raw.bits[0])
161 Возвращает 0
163 Операция — badreg: Debug (1, "bad register number %u\n", reg);
166 Возвращает -UNW_EBADREG
```

<a id="sym-1608100"></a>

## get_static_proc_name

Source/ThirdParty/Android/libunwind/libunwind/src/hppa/Ginit.c, строка 170 · function

```
int get_static_proc_name(unw_addr_space_t as,unw_word_t ip,char * buf,size_t buf_len,unw_word_t * offp,void * arg)
```

AST · строки 170–175

```
174 Возвращает _Uelf32_get_proc_name (as, getpid (), ip, buf, buf_len, offp)
```

<a id="sym-1608101"></a>

## hppa_local_addr_space_init

Source/ThirdParty/Android/libunwind/libunwind/src/hppa/Ginit.c, строка 178 · function

```
HIDDEN void hppa_local_addr_space_init(void)
```

AST · строки 178–191

```
180 Вызывает memset (&local_addr_space, 0, sizeof (local_addr_space))
181 Записывает в local_addr_space.caching_policy значение UNWI_DEFAULT_CACHING_POLICY
182 Записывает в local_addr_space.acc.find_proc_info значение dwarf_find_proc_info
183 Записывает в local_addr_space.acc.put_unwind_info значение put_unwind_info
184 Записывает в local_addr_space.acc.get_dyn_info_list_addr значение get_dyn_info_list_addr
185 Записывает в local_addr_space.acc.access_mem значение access_mem
186 Записывает в local_addr_space.acc.access_reg значение access_reg
187 Записывает в local_addr_space.acc.access_fpreg значение access_fpreg
188 Записывает в local_addr_space.acc.resume значение hppa_local_resume
189 Записывает в local_addr_space.acc.get_proc_name значение get_static_proc_name
190 Вызывает unw_flush_cache (&local_addr_space, 0, 0)
```

<a id="sym-1608102"></a>

## unw_init_local

Source/ThirdParty/Android/libunwind/libunwind/src/hppa/Ginit_local.c, строка 32 · function

```
int unw_init_local(unw_cursor_t * cursor,ucontext_t * uc)
```

AST · строки 32–35

```
34 Возвращает -UNW_EINVAL
```

<a id="sym-1608103"></a>

## unw_init_local_common

Source/ThirdParty/Android/libunwind/libunwind/src/hppa/Ginit_local.c, строка 40 · function

```
int unw_init_local_common(unw_cursor_t * cursor,ucontext_t * uc,unsigned use_prev_instr)
```

AST · строки 40–52

```
42 Объявляет — struct cursor *c = (struct cursor *) cursor;
44 Если (!atomic_load(&tdep_init_done))
45   Вызывает tdep_init ()
47 Вызывает Debug (1, "(cursor=%p)\n", c)
49 Записывает в c->dwarf.as значение unw_local_addr_space
50 Записывает в c->dwarf.as_arg значение uc
51 Возвращает common_init (c, use_prev_instr)
```

<a id="sym-1608104"></a>

## unw_init_local

Source/ThirdParty/Android/libunwind/libunwind/src/hppa/Ginit_local.c, строка 55 · function

```
int unw_init_local(unw_cursor_t * cursor,ucontext_t * uc)
```

Возвращает результат unw_init_local_common с аргументами cursor, uc, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает unw_init_local_common(cursor, uc, 1)
```

<a id="sym-1608105"></a>

## unw_init_local2

Source/ThirdParty/Android/libunwind/libunwind/src/hppa/Ginit_local.c, строка 61 · function

```
int unw_init_local2(unw_cursor_t * cursor,ucontext_t * uc,int flag)
```

AST · строки 61–75

```
63 Если (!flag)
65   Возвращает unw_init_local_common(cursor, uc, 1)
67 Иначе
67   Если (flag == UNW_INIT_SIGNAL_FRAME)
69     Возвращает unw_init_local_common(cursor, uc, 0)
71   Иначе
73     Возвращает -UNW_EINVAL
```

<a id="sym-1608106"></a>

## unw_init_remote

Source/ThirdParty/Android/libunwind/libunwind/src/hppa/Ginit_remote.c, строка 30 · function

```
int unw_init_remote(unw_cursor_t * cursor,unw_addr_space_t as,void * as_arg)
```

AST · строки 30–46

```
32 Ветка препроцессора — #ifdef UNW_LOCAL_ONLY
33   Возвращает -UNW_EINVAL
34   Ветка препроцессора — #else /* !UNW_LOCAL_ONLY */
35     Объявляет — struct cursor *c = (struct cursor *) cursor;
37     Если (!atomic_load(&tdep_init_done))
38       Вызывает tdep_init ()
40     Вызывает Debug (1, "(cursor=%p)\n", c)
42     Записывает в c->dwarf.as значение as
43     Записывает в c->dwarf.as_arg значение as_arg
44     Возвращает common_init (c, 0)
```

<a id="sym-1608107"></a>

## unw_is_signal_frame

Source/ThirdParty/Android/libunwind/libunwind/src/hppa/Gis_signal_frame.c, строка 29 · function

```
int unw_is_signal_frame(unw_cursor_t * cursor)
```

AST · строки 29–74

```
31 Ветка препроцессора — #ifdef __linux__
32   Объявляет — struct cursor *c = (struct cursor *) cursor;
33   Объявляет — unw_word_t w0, w1, w2, w3, ip;
34   Объявляет — unw_addr_space_t as;
35   Объявляет — unw_accessors_t *a;
36   Объявляет — void *arg;
37   Объявляет — int ret;
39   Записывает в as значение c->dwarf.as
40   Записывает в a значение unw_get_accessors_int (as)
41   Записывает в arg значение c->dwarf.as_arg
55   Записывает в ip значение c->dwarf.ip
56   Если (!ip)
57     Возвращает 0
58   Если ((ret = (*a->access_mem) (as, ip, &w0, 0, arg)) < 0 || (ret = (*a->access_mem) (as, ip + 4, &w1, 0, arg)) < 0 || (ret = (*a->access_mem) (as, ip + 8, &w2, 0, arg)) < 0 || (ret = (*a->access_mem) (as, ip + 12, &w3, 0, arg)) < 0)
63     Вызывает Debug (1, "failed to read sigreturn code (ret=%d)\n", ret)
64     Возвращает ret
66   Записывает в ret значение ((w0 == 0x34190000 || w0 == 0x34190002) && w1 == 0x3414015a && w2 == 0xe4008200 && w3 == 0x08000240)
68   Вызывает Debug (1, "(cursor=%p, ip=0x%08lx) -> %d\n", c, (unsigned) ip, ret)
69   Возвращает ret
70   Ветка препроцессора — #else
71     Вызывает printf ("%s: implement me\n", __FUNCTION__)
73 Возвращает -UNW_ENOINFO
```

<a id="sym-1608108"></a>

## unw_reg_states_iterate

Source/ThirdParty/Android/libunwind/libunwind/src/hppa/Greg_states_iterate.c, строка 31 · function

```
int unw_reg_states_iterate(unw_cursor_t * cursor,unw_reg_states_callback cb,void * token)
```

AST · строки 31–37

```
34 Объявляет — struct cursor *c = (struct cursor *) cursor;
36 Возвращает dwarf_reg_states_iterate (&c->dwarf, cb, token)
```

<a id="sym-1608109"></a>

## tdep_access_reg

Source/ThirdParty/Android/libunwind/libunwind/src/hppa/Gregs.c, строка 29 · function

```
HIDDEN int tdep_access_reg(struct cursor * c,unw_regnum_t reg,unw_word_t * valp,int write)
```

AST · строки 29–70

```
32 Объявляет — struct dwarf_loc loc;
34 Выбор ветви — switch (reg)
36   Ветка UNW_HPPA_IP
37     Если (write)
38       Записывает в c->dwarf.ip значение *valp
39     Если (c->dwarf.pi_valid && (*valp < c->dwarf.pi.start_ip || *valp >= c->dwarf.pi.end_ip))
41       Записывает в c->dwarf.pi_valid значение 0
42     Выходит из ближайшего цикла или switch — break;
44   Ветка UNW_HPPA_CFA
45   Ветка UNW_HPPA_SP
46     Если (write)
47       Возвращает -UNW_EREADONLYREG
48     Записывает в *valp значение c->dwarf.cfa
49     Возвращает 0
52   Ветка UNW_HPPA_EH0
52     Записывает в reg значение UNW_HPPA_GR + 20
52     Выходит из ближайшего цикла или switch — break;
53   Ветка UNW_HPPA_EH1
53     Записывает в reg значение UNW_HPPA_GR + 21
53     Выходит из ближайшего цикла или switch — break;
54   Ветка UNW_HPPA_EH2
54     Записывает в reg значение UNW_HPPA_GR + 22
54     Выходит из ближайшего цикла или switch — break;
55   Ветка UNW_HPPA_EH3
55     Записывает в reg значение UNW_HPPA_GR + 31
55     Выходит из ближайшего цикла или switch — break;
57   Ветка default
58     Выходит из ближайшего цикла или switch — break;
61 Если ((unsigned) (reg - UNW_HPPA_GR) >= 32)
62   Возвращает -UNW_EBADREG
64 Записывает в loc значение c->dwarf.loc[reg]
66 Если (write)
67   Возвращает dwarf_put (&c->dwarf, loc, *valp)
68 Иначе
69   Возвращает dwarf_get (&c->dwarf, loc, valp)
```

<a id="sym-1608110"></a>

## tdep_access_fpreg

Source/ThirdParty/Android/libunwind/libunwind/src/hppa/Gregs.c, строка 73 · function

```
HIDDEN int tdep_access_fpreg(struct cursor * c,unw_regnum_t reg,unw_fpreg_t * valp,int write)
```

AST · строки 73–87

```
76 Объявляет — struct dwarf_loc loc;
78 Если ((unsigned) (reg - UNW_HPPA_FR) >= 32)
79   Возвращает -UNW_EBADREG
81 Записывает в loc значение c->dwarf.loc[reg]
83 Если (write)
84   Возвращает dwarf_putfp (&c->dwarf, loc, *valp)
85 Иначе
86   Возвращает dwarf_getfp (&c->dwarf, loc, valp)
```

<a id="sym-1608111"></a>

## my_rt_sigreturn

Source/ThirdParty/Android/libunwind/libunwind/src/hppa/Gresume.c, строка 37 · function

```
NORETURN long my_rt_sigreturn(void * new_sp,int in_syscall)
```

AST с фрагментами · строки 37–49

```
39 Объявляет — register unsigned long r25 __asm__ ("r25") = (in_syscall != 0);
40 Объявляет — register unsigned long r20 __asm__ ("r20") = SYS_rt_sigreturn;
42 Операция — __asm__ __volatile__ ("copy %0, %%sp\n" "be,l 0x100(%%sr2,%%r0),%%sr0,%%r31\n" "nop" : : "r"(new_sp), "r"(r20), "r"(r25) : "memory")
48 Вызывает abort ()
```

<a id="sym-1608112"></a>

## hppa_local_resume

Source/ThirdParty/Android/libunwind/libunwind/src/hppa/Gresume.c, строка 54 · function

```
HIDDEN int hppa_local_resume(unw_addr_space_t as,unw_cursor_t * cursor,void * arg)
```

AST · строки 54–82

```
56 Ветка препроцессора — #if defined(__linux__)
57   Объявляет — struct cursor *c = (struct cursor *) cursor;
58   Объявляет — ucontext_t *uc = c->dwarf.as_arg;
64   Вызывает dwarf_make_proc_info (&c->dwarf)
66   Если (unlikely (c->sigcontext_format != HPPA_SCF_NONE))
68     Объявляет — struct sigcontext *sc = (struct sigcontext *) c->sigcontext_addr;
70     Вызывает Debug (8, "resuming at ip=%x via sigreturn(%p)\n", c->dwarf.ip, sc)
71     Вызывает my_rt_sigreturn (sc, (sc->sc_flags & PARISC_SC_FLAG_IN_SYSCALL) != 0)
73   Иначе
75     Вызывает Debug (8, "resuming at ip=%x via setcontext()\n", c->dwarf.ip)
76     Вызывает setcontext (uc)
78   Ветка препроцессора — #else
79     Операция — # warning Implement me!
81 Возвращает -UNW_EINVAL
```

<a id="sym-1608113"></a>

## establish_machine_state

Source/ThirdParty/Android/libunwind/libunwind/src/hppa/Gresume.c, строка 90 · function

```
int establish_machine_state(struct cursor * c)
```

AST · строки 90–122

```
92 Объявляет — int (*access_reg) (unw_addr_space_t, unw_regnum_t, unw_word_t *, int write, void *);
94 Объявляет — int (*access_fpreg) (unw_addr_space_t, unw_regnum_t, unw_fpreg_t *, int write, void *);
96 Объявляет — unw_addr_space_t as = c->dwarf.as;
97 Объявляет — void *arg = c->dwarf.as_arg;
98 Объявляет — unw_fpreg_t fpval;
99 Объявляет — unw_word_t val;
100 Объявляет — int reg;
102 Записывает в access_reg значение as->acc.access_reg
103 Записывает в access_fpreg значение as->acc.access_fpreg
105 Вызывает Debug (8, "copying out cursor state\n")
107 Цикл — for (reg = 0; reg <= UNW_REG_LAST; ++reg)
109   Вызывает Debug (16, "copying %s %d\n", unw_regname (reg), reg)
110   Если (unw_is_fpreg (reg))
112     Если (tdep_access_fpreg (c, reg, &fpval, 0) >= 0)
113       Вызывает (*access_fpreg) (as, reg, &fpval, 1, arg)
115   Иначе
117     Если (tdep_access_reg (c, reg, &val, 0) >= 0)
118       Вызывает (*access_reg) (as, reg, &val, 1, arg)
121 Возвращает 0
```

<a id="sym-1608114"></a>

## unw_resume

Source/ThirdParty/Android/libunwind/libunwind/src/hppa/Gresume.c, строка 125 · function

```
int unw_resume(unw_cursor_t * cursor)
```

AST · строки 125–145

```
127 Объявляет — struct cursor *c = (struct cursor *) cursor;
128 Объявляет — int ret;
130 Вызывает Debug (1, "(cursor=%p)\n", c)
132 Если (!c->dwarf.ip)
136   Вызывает Debug (1, "refusing to resume execution at address 0\n")
137   Возвращает -UNW_EINVAL
140 Если ((ret = establish_machine_state (c)) < 0)
141   Возвращает ret
143 Возвращает (*c->dwarf.as->acc.resume) (c->dwarf.as, (unw_cursor_t *) c, c->dwarf.as_arg)
```

<a id="sym-1608115"></a>

## unw_step

Source/ThirdParty/Android/libunwind/libunwind/src/hppa/Gstep.c, строка 30 · function

```
int unw_step(unw_cursor_t * cursor)
```

AST · строки 30–95

```
32 Объявляет — struct cursor *c = (struct cursor *) cursor;
33 Объявляет — int ret, i;
35 Вызывает Debug (1, "(cursor=%p, ip=0x%08x)\n", c, (unsigned) c->dwarf.ip)
38 Записывает в ret значение dwarf_step (&c->dwarf)
40 Если (ret < 0 && ret != -UNW_ENOINFO)
42   Вызывает Debug (2, "returning %d\n", ret)
43   Возвращает ret
46 Если (unlikely (ret < 0))
51   Вызывает Debug (13, "dwarf_step() failed (ret=%d), trying fallback\n", ret)
53   Если (unw_is_signal_frame (cursor))
55     Ветка препроцессора — #ifdef __linux__
58       Объявляет — unw_word_t ip, sc_addr = c->dwarf.ip + LINUX_RT_SIGFRAME_UC_OFF;
59       Объявляет — dwarf_loc_t iaoq_loc = DWARF_LOC (sc_addr + LINUX_SC_IAOQ_OFF, 0);
61       Записывает в c->sigcontext_format значение HPPA_SCF_LINUX_RT_SIGFRAME
62       Записывает в c->sigcontext_addr значение sc_addr
64       Если ((ret = dwarf_get (&c->dwarf, iaoq_loc, &ip)) < 0)
66         Вызывает Debug (2, "failed to read IAOQ[1] (ret=%d)\n", ret)
67         Возвращает ret
69       Записывает в c->dwarf.ip значение ip & ~0x3
71       Цикл — for (i = 0; i < 32; ++i)
73         Записывает в c->dwarf.loc[UNW_HPPA_GR + i] значение DWARF_LOC (sc_addr + LINUX_SC_GR_OFF + 4*i, 0)
75         Записывает в c->dwarf.loc[UNW_HPPA_FR + i] значение DWARF_LOC (sc_addr + LINUX_SC_FR_OFF + 4*i, 0)
79       Если ((ret = dwarf_get (&c->dwarf, c->dwarf.loc[UNW_HPPA_SP], &c->dwarf.cfa)) < 0)
82         Вызывает Debug (2, "failed to read SP (ret=%d)\n", ret)
83         Возвращает ret
85       Ветка препроцессора — #else
86         Операция — # error Implement me!
89   Иначе
90     Записывает в c->dwarf.ip значение 0
92 Записывает в ret значение (c->dwarf.ip == 0) ? 0 : 1
93 Вызывает Debug (2, "returning %d\n", ret)
94 Возвращает ret
```

<a id="sym-1608116"></a>

## ALIAS

Source/ThirdParty/Android/libunwind/libunwind/src/hppa/get_accessors.c, строка 28 · prototype

```
HIDDEN ALIAS(unw_get_accessors)
```

Реализация для этой записи пока не установлена.

<a id="sym-1608117"></a>

## unw_get_accessors

Source/ThirdParty/Android/libunwind/libunwind/src/hppa/get_accessors.c, строка 32 · function

```
unw_accessors_t * unw_get_accessors(unw_addr_space_t as)
```

AST · строки 32–38

```
34 Если (!atomic_load(&tdep_init_done))
35   Вызывает tdep_init ()
37 Возвращает &as->acc
```

<a id="sym-1608118"></a>

## unw_regname

Source/ThirdParty/Android/libunwind/libunwind/src/hppa/regname.c, строка 44 · function

```
const char * unw_regname(unw_regnum_t reg)
```

AST · строки 44–50

```
46 Если (reg < (unw_regnum_t) ARRAY_SIZE (regname))
47   Возвращает regname[reg]
48 Иначе
49   Возвращает "???"
```

<a id="sym-1608119"></a>

## is_local_addr_space

Source/ThirdParty/Android/libunwind/libunwind/src/hppa/tables.c, строка 4 · function

```
int is_local_addr_space(unw_addr_space_t as)
```

AST с фрагментами · строки 4–13

```
6 Объявляет — extern unw_addr_space_t _ULhppa_local_addr_space;
8 Возвращает (as == _Uhppa_local_addr_space #ifndef UNW_REMOTE_ONLY || as == _ULhppa_local_addr_space #endif )
```

<a id="sym-1608120"></a>

## tdep_find_proc_info

Source/ThirdParty/Android/libunwind/libunwind/src/hppa/tables.c, строка 16 · function

```
HIDDEN int tdep_find_proc_info(unw_addr_space_t as,unw_word_t ip,unw_proc_info_t * pi,int need_unwind_info,void * arg)
```

AST · строки 16–21

```
19 Вызывает printf ("%s: begging to get implemented...\n", __FUNCTION__)
20 Возвращает 0
```

<a id="sym-1608121"></a>

## tdep_search_unwind_table

Source/ThirdParty/Android/libunwind/libunwind/src/hppa/tables.c, строка 24 · function

```
HIDDEN int tdep_search_unwind_table(unw_addr_space_t as,unw_word_t ip,unw_dyn_info_t * di,unw_proc_info_t * pi,int need_unwind_info,void * arg)
```

AST · строки 24–30

```
28 Вызывает printf ("%s: the biggest beggar of them all...\n", __FUNCTION__)
29 Возвращает 0
```

<a id="sym-1608122"></a>

## tdep_put_unwind_info

Source/ThirdParty/Android/libunwind/libunwind/src/hppa/tables.c, строка 33 · function

```
HIDDEN void tdep_put_unwind_info(unw_addr_space_t as,unw_proc_info_t * pi,void * arg)
```

AST · строки 33–43

```
35 Если (!pi->unwind_info)
36   Завершает вызов без значения
38 Если (!is_local_addr_space (as))
40   Вызывает free (pi->unwind_info)
41   Записывает в pi->unwind_info значение NULL
```

<a id="sym-1608123"></a>

## unw_apply_reg_state

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gapply_reg_state.c, строка 31 · function

```
int unw_apply_reg_state(unw_cursor_t * cursor,void * reg_states_data)
```

AST · строки 31–39

```
34 Объявляет — struct cursor *c = (struct cursor *) cursor;
38 Возвращает -UNW_EINVAL
```

<a id="sym-1608124"></a>

## unw_create_addr_space

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gcreate_addr_space.c, строка 31 · function

```
unw_addr_space_t unw_create_addr_space(unw_accessors_t * a,int byte_order)
```

AST · строки 31–61

```
33 Ветка препроцессора — #ifdef UNW_LOCAL_ONLY
34   Возвращает NULL
35   Ветка препроцессора — #else
36     Объявляет — unw_addr_space_t as;
42     Если (byte_order != 0 && byte_order_is_valid(byte_order) == 0)
43       Возвращает NULL
45     Записывает в as значение malloc (sizeof (*as))
47     Если (!as)
48       Возвращает NULL
50     Вызывает memset (as, 0, sizeof (*as))
52     Записывает в as->acc значение *a
54     Если (byte_order == 0)
56       Записывает в as->big_endian значение target_is_big_endian()
57     Иначе
58       Записывает в as->big_endian значение byte_order_is_big_endian(byte_order)
59     Возвращает as
```

<a id="sym-1608125"></a>

## find_gp

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gfind_unwind_table.c, строка 36 · function

```
unw_word_t find_gp(struct elf_dyn_info * edi,Elf64_Phdr * pdyn,Elf64_Addr load_base)
```

AST · строки 36–92

```
38 Объявляет — Elf64_Off soff, str_soff;
39 Объявляет — Elf64_Ehdr *ehdr = edi->ei.image;
40 Объявляет — Elf64_Shdr *shdr;
41 Объявляет — Elf64_Shdr *str_shdr;
42 Объявляет — Elf64_Addr gp = 0;
43 Объявляет — char *strtab;
44 Объявляет — int i;
46 Если (pdyn)
50   Объявляет — Elf64_Dyn *dyn = (Elf64_Dyn *) (pdyn->p_offset + (char *) edi->ei.image);
51   Цикл — for (; dyn->d_tag != DT_NULL; ++dyn)
52     Если (dyn->d_tag == DT_PLTGOT)
54       Записывает в gp значение (Elf64_Addr) dyn->d_un.d_ptr + load_base
55       Переходит к метке — goto done;
64 Записывает в soff значение ehdr->e_shoff
65 Записывает в str_soff значение soff + (ehdr->e_shstrndx * ehdr->e_shentsize)
67 Если (soff + ehdr->e_shnum * ehdr->e_shentsize > edi->ei.size)
69   Вызывает Debug (1, "section table outside of image? (%lu > %lu)", soff + ehdr->e_shnum * ehdr->e_shentsize, edi->ei.size)
72   Переходит к метке — goto done;
75 Записывает в shdr значение (Elf64_Shdr *) ((char *) edi->ei.image + soff)
76 Записывает в str_shdr значение (Elf64_Shdr *) ((char *) edi->ei.image + str_soff)
77 Записывает в strtab значение (char *) edi->ei.image + str_shdr->sh_offset
78 Цикл — for (i = 0; i < ehdr->e_shnum; ++i)
80   Если (strcmp (strtab + shdr->sh_name, ".opd") == 0 && shdr->sh_size >= 16)
83     Записывает в gp значение ((Elf64_Addr *) ((char *) edi->ei.image + shdr->sh_offset))[1]
84     Переходит к метке — goto done;
86   Записывает в shdr значение (Elf64_Shdr *) (((char *) shdr) + ehdr->e_shentsize)
89 Операция — done: Debug (16, "image at %p, gp = %lx\n", edi->ei.image, gp);
91 Возвращает gp
```

<a id="sym-1608126"></a>

## ia64_find_unwind_table

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gfind_unwind_table.c, строка 95 · function

```
int ia64_find_unwind_table(struct elf_dyn_info * edi,unw_addr_space_t as,char * path,unw_word_t segbase,unw_word_t mapoff,unw_word_t ip)
```

AST · строки 95–143

```
99 Объявляет — Elf64_Phdr *phdr, *ptxt = NULL, *punw = NULL, *pdyn = NULL;
100 Объявляет — Elf64_Ehdr *ehdr;
101 Объявляет — int i;
103 Если (!_Uelf64_valid_object (&edi->ei))
104   Возвращает -UNW_ENOINFO
106 Записывает в ehdr значение edi->ei.image
107 Записывает в phdr значение (Elf64_Phdr *) ((char *) edi->ei.image + ehdr->e_phoff)
109 Цикл — for (i = 0; i < ehdr->e_phnum; ++i)
111   Выбор ветви — switch (phdr[i].p_type)
113     Ветка PT_LOAD
114       Если (phdr[i].p_offset == mapoff)
115         Записывает в ptxt значение phdr + i
116       Выходит из ближайшего цикла или switch — break;
118     Ветка PT_IA_64_UNWIND
119       Записывает в punw значение phdr + i
120       Выходит из ближайшего цикла или switch — break;
122     Ветка PT_DYNAMIC
123       Записывает в pdyn значение phdr + i
124       Выходит из ближайшего цикла или switch — break;
126     Ветка default
127       Выходит из ближайшего цикла или switch — break;
130 Если (!ptxt || !punw)
131   Возвращает 0
133 Записывает в edi->di_cache.start_ip значение segbase
134 Записывает в edi->di_cache.end_ip значение edi->di_cache.start_ip + ptxt->p_memsz
135 Записывает в edi->di_cache.gp значение find_gp (edi, pdyn, segbase - ptxt->p_vaddr)
136 Записывает в edi->di_cache.format значение UNW_INFO_FORMAT_TABLE
137 Записывает в edi->di_cache.u.ti.name_ptr значение 0
138 Записывает в edi->di_cache.u.ti.segbase значение segbase
139 Записывает в edi->di_cache.u.ti.table_len значение punw->p_memsz / sizeof (unw_word_t)
140 Записывает в edi->di_cache.u.ti.table_data значение (unw_word_t *) ((char *) edi->ei.image + (punw->p_vaddr - ptxt->p_vaddr))
142 Возвращает 1
```

<a id="sym-1608127"></a>

## unw_get_proc_info

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gget_proc_info.c, строка 29 · function

```
int unw_get_proc_info(unw_cursor_t * cursor,unw_proc_info_t * pi)
```

AST · строки 29–38

```
31 Объявляет — struct cursor *c = (struct cursor *) cursor;
32 Объявляет — int ret;
34 Если ((ret = ia64_make_proc_info (c)) < 0)
35   Возвращает ret
36 Записывает в *pi значение c->pi
37 Возвращает 0
```

<a id="sym-1608128"></a>

## unw_get_save_loc

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gget_save_loc.c, строка 34 · function

```
int unw_get_save_loc(unw_cursor_t * cursor,int reg,unw_save_loc_t * sloc)
```

AST с фрагментами · строки 34–168

```
36 Объявляет — struct cursor *c = (struct cursor *) cursor;
37 Объявляет — ia64_loc_t loc, reg_loc;
38 Объявляет — uint8_t nat_bitnr;
39 Объявляет — int ret;
41 Записывает в loc значение IA64_NULL_LOC
43 Выбор ветви — switch (reg)
46   Ветка UNW_IA64_BSP
47   Ветка UNW_REG_SP
48   Ветка default
49     Выходит из ближайшего цикла или switch — break;
51   Ветка UNW_REG_IP
52     Записывает в loc значение c->loc[IA64_REG_IP]
53     Выходит из ближайшего цикла или switch — break;
56   Ветка UNW_IA64_GR + 4 ... UNW_IA64_GR + 7
57     Записывает в loc значение c->loc[IA64_REG_R4 + (reg - (UNW_IA64_GR + 4))]
58     Выходит из ближайшего цикла или switch — break;
60   Ветка UNW_IA64_NAT + 4 ... UNW_IA64_NAT + 7
61     Записывает в loc значение c->loc[IA64_REG_NAT4 + (reg - (UNW_IA64_NAT + 4))]
62     Записывает в reg_loc значение c->loc[IA64_REG_R4 + (reg - (UNW_IA64_NAT + 4))]
63     Записывает в nat_bitnr значение c->nat_bitnr[reg - (UNW_IA64_NAT + 4)]
64     Если (IA64_IS_FP_LOC (reg_loc))
66       Записывает в loc значение reg_loc
67     Выходит из ближайшего цикла или switch — break;
69   Ветка UNW_IA64_FR + 2
69     Записывает в loc значение c->loc[IA64_REG_F2]
69     Выходит из ближайшего цикла или switch — break;
70   Ветка UNW_IA64_FR + 3
70     Записывает в loc значение c->loc[IA64_REG_F3]
70     Выходит из ближайшего цикла или switch — break;
71   Ветка UNW_IA64_FR + 4
71     Записывает в loc значение c->loc[IA64_REG_F4]
71     Выходит из ближайшего цикла или switch — break;
72   Ветка UNW_IA64_FR + 5
72     Записывает в loc значение c->loc[IA64_REG_F5]
72     Выходит из ближайшего цикла или switch — break;
73   Ветка UNW_IA64_FR + 16 ... UNW_IA64_FR + 31
74     Записывает в loc значение c->loc[IA64_REG_F16 + (reg - (UNW_IA64_FR + 16))]
75     Выходит из ближайшего цикла или switch — break;
77   Ветка UNW_IA64_AR_BSP
77     Записывает в loc значение c->loc[IA64_REG_BSP]
77     Выходит из ближайшего цикла или switch — break;
78   Ветка UNW_IA64_AR_BSPSTORE
78     Записывает в loc значение c->loc[IA64_REG_BSPSTORE]
78     Выходит из ближайшего цикла или switch — break;
79   Ветка UNW_IA64_AR_PFS
79     Записывает в loc значение c->loc[IA64_REG_PFS]
79     Выходит из ближайшего цикла или switch — break;
80   Ветка UNW_IA64_AR_RNAT
80     Записывает в loc значение c->loc[IA64_REG_RNAT]
80     Выходит из ближайшего цикла или switch — break;
81   Ветка UNW_IA64_AR_UNAT
81     Записывает в loc значение c->loc[IA64_REG_UNAT]
81     Выходит из ближайшего цикла или switch — break;
82   Ветка UNW_IA64_AR_LC
82     Записывает в loc значение c->loc[IA64_REG_LC]
82     Выходит из ближайшего цикла или switch — break;
83   Ветка UNW_IA64_AR_FPSR
83     Записывает в loc значение c->loc[IA64_REG_FPSR]
83     Выходит из ближайшего цикла или switch — break;
84   Ветка UNW_IA64_BR + 1
84     Записывает в loc значение c->loc[IA64_REG_B1]
84     Выходит из ближайшего цикла или switch — break;
85   Ветка UNW_IA64_BR + 2
85     Записывает в loc значение c->loc[IA64_REG_B2]
85     Выходит из ближайшего цикла или switch — break;
86   Ветка UNW_IA64_BR + 3
86     Записывает в loc значение c->loc[IA64_REG_B3]
86     Выходит из ближайшего цикла или switch — break;
87   Ветка UNW_IA64_BR + 4
87     Записывает в loc значение c->loc[IA64_REG_B4]
87     Выходит из ближайшего цикла или switch — break;
88   Ветка UNW_IA64_BR + 5
88     Записывает в loc значение c->loc[IA64_REG_B5]
88     Выходит из ближайшего цикла или switch — break;
89   Ветка UNW_IA64_CFM
89     Записывает в loc значение c->cfm_loc
89     Выходит из ближайшего цикла или switch — break;
90   Ветка UNW_IA64_PR
90     Записывает в loc значение c->loc[IA64_REG_PR]
90     Выходит из ближайшего цикла или switch — break;
92   Ветка UNW_IA64_GR + 32 ... UNW_IA64_GR + 127
93     Записывает в reg значение rotate_gr (c, reg - UNW_IA64_GR)
94     Записывает в ret значение ia64_get_stacked (c, reg, &loc, NULL)
95     Если (ret < 0)
96       Возвращает ret
97     Выходит из ближайшего цикла или switch — break;
99   Ветка UNW_IA64_NAT + 32 ... UNW_IA64_NAT + 127
100     Записывает в reg значение rotate_gr (c, reg - UNW_IA64_NAT)
101     Записывает в ret значение ia64_get_stacked (c, reg, NULL, &loc)
102     Выходит из ближайшего цикла или switch — break;
104   Ветка UNW_IA64_AR_EC
105     Записывает в loc значение c->cfm_loc
106     Выходит из ближайшего цикла или switch — break;
110   Ветка UNW_IA64_GR + 0
111   Ветка UNW_IA64_GR + 1
112   Ветка UNW_IA64_NAT + 0
113   Ветка UNW_IA64_NAT + 1
114   Ветка UNW_IA64_FR + 0
115   Ветка UNW_IA64_FR + 1
116     Выходит из ближайшего цикла или switch — break;
118   Ветка UNW_IA64_NAT + 2 ... UNW_IA64_NAT + 3
119   Ветка UNW_IA64_NAT + 8 ... UNW_IA64_NAT + 31
120     Записывает в loc значение ia64_scratch_loc (c, reg, &nat_bitnr)
121     Выходит из ближайшего цикла или switch — break;
123   Ветка UNW_IA64_GR + 2 ... UNW_IA64_GR + 3
124   Ветка UNW_IA64_GR + 8 ... UNW_IA64_GR + 31
125   Ветка UNW_IA64_BR + 0
126   Ветка UNW_IA64_BR + 6
127   Ветка UNW_IA64_BR + 7
128   Ветка UNW_IA64_AR_RSC
129   Ветка UNW_IA64_AR_CSD
130   Ветка UNW_IA64_AR_SSD
131   Ветка UNW_IA64_AR_CCV
132     Записывает в loc значение ia64_scratch_loc (c, reg, NULL)
133     Выходит из ближайшего цикла или switch — break;
135   Ветка UNW_IA64_FR + 6 ... UNW_IA64_FR + 15
136     Записывает в loc значение ia64_scratch_loc (c, reg, NULL)
137     Выходит из ближайшего цикла или switch — break;
139   Ветка UNW_IA64_FR + 32 ... UNW_IA64_FR + 127
140     Записывает в reg значение rotate_fr (c, reg - UNW_IA64_FR) + UNW_IA64_FR
141     Записывает в loc значение ia64_scratch_loc (c, reg, NULL)
142     Выходит из ближайшего цикла или switch — break;
145 Вызывает memset (sloc, 0, sizeof (*sloc))
147 Если (IA64_IS_NULL_LOC (loc))
149   Записывает в sloc->type значение UNW_SLT_NONE
150   Возвращает 0
153 Ветка препроцессора — #if !defined(UNW_LOCAL_ONLY)
154   Если (IA64_IS_REG_LOC (loc))
156     Записывает в sloc->type значение UNW_SLT_REG
157     Записывает в sloc->u.regnum значение IA64_GET_REG (loc)
158     Записывает в sloc->extra.nat_bitnr значение nat_bitnr
160   Фрагмент с неоднозначным синтаксисом — else
163 Записывает в sloc->type значение UNW_SLT_MEMORY
164 Записывает в sloc->u.addr значение IA64_GET_ADDR (loc)
165 Записывает в sloc->extra.nat_bitnr значение nat_bitnr
167 Возвращает 0
```

<a id="sym-1608129"></a>

## tdep_init

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gglobal.c, строка 53 · function

```
HIDDEN void tdep_init(void)
```

AST · строки 53–122

```
55 Объявляет — const uint8_t f1_bytes[16] = { 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0x80, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00 };
59 Объявляет — const uint8_t nat_val_bytes[16] = { 0x00, 0x00, 0x00, 0x00, 0x00, 0x01, 0xff, 0xfe, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00 };
63 Объявляет — const uint8_t int_val_bytes[16] = { 0x00, 0x00, 0x00, 0x00, 0x00, 0x01, 0x00, 0x3e, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00 };
67 Объявляет — intrmask_t saved_mask;
68 Объявляет — uint8_t *lep, *bep;
69 Объявляет — long i;
71 Вызывает sigfillset (&unwi_full_mask)
73 Вызывает lock_acquire (&unw.lock, saved_mask)
75 Если (atomic_load(&tdep_init_done))
77   Переходит к метке — goto out;
79 Вызывает mi_init ()
81 Вызывает mempool_init (&unw.reg_state_pool, sizeof (struct ia64_reg_state), 0)
82 Вызывает mempool_init (&unw.labeled_state_pool, sizeof (struct ia64_labeled_state), 0)
85 Записывает в unw.read_only.r0 значение 0
86 Записывает в unw.read_only.f0.raw.bits[0] значение 0
87 Записывает в unw.read_only.f0.raw.bits[1] значение 0
89 Записывает в lep значение (uint8_t *) &unw.read_only.f1_le + 16
90 Записывает в bep значение (uint8_t *) &unw.read_only.f1_be
91 Цикл — for (i = 0; i < 16; ++i)
93   Записывает в *--lep значение f1_bytes[i]
94   Записывает в *bep++ значение f1_bytes[i]
97 Записывает в lep значение (uint8_t *) &unw.nat_val_le + 16
98 Записывает в bep значение (uint8_t *) &unw.nat_val_be
99 Цикл — for (i = 0; i < 16; ++i)
101   Записывает в *--lep значение nat_val_bytes[i]
102   Записывает в *bep++ значение nat_val_bytes[i]
105 Записывает в lep значение (uint8_t *) &unw.int_val_le + 16
106 Записывает в bep значение (uint8_t *) &unw.int_val_be
107 Цикл — for (i = 0; i < 16; ++i)
109   Записывает в *--lep значение int_val_bytes[i]
110   Записывает в *bep++ значение int_val_bytes[i]
113 Вызывает assert (8*sizeof(unw_hash_index_t) >= IA64_LOG_UNW_HASH_SIZE)
115 Ветка препроцессора — #ifndef UNW_REMOTE_ONLY
116   Вызывает ia64_local_addr_space_init ()
118 Вызывает atomic_store(&tdep_init_done, 1)
120 Операция — out: lock_release (&unw.lock, saved_mask);
```

<a id="sym-1608130"></a>

## tdep_uc_addr

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Ginit.c, строка 49 · function

```
HIDDEN void * tdep_uc_addr(ucontext_t * uc,int reg,uint8_t * nat_bitnr)
```

AST · строки 49–52

```
51 Возвращает inlined_uc_addr (uc, reg, nat_bitnr)
```

<a id="sym-1608131"></a>

## put_unwind_info

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Ginit.c, строка 57 · function

```
void put_unwind_info(unw_addr_space_t as,unw_proc_info_t * proc_info,void * arg)
```

AST · строки 57–60

```
58 Пустое тело функции.
```

<a id="sym-1608132"></a>

## get_dyn_info_list_addr

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Ginit.c, строка 63 · function

```
int get_dyn_info_list_addr(unw_addr_space_t as,unw_word_t * dyn_info_list_addr,void * arg)
```

AST · строки 63–74

```
66 Ветка препроцессора — #ifndef UNW_LOCAL_ONLY
67   Операция — # pragma weak _U_dyn_info_list_addr
68   Если (!_U_dyn_info_list_addr)
69     Возвращает -UNW_ENOINFO
72 Записывает в *dyn_info_list_addr значение _U_dyn_info_list_addr ()
73 Возвращает 0
```

<a id="sym-1608133"></a>

## access_mem

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Ginit.c, строка 77 · function

```
int access_mem(unw_addr_space_t as,unw_word_t addr,unw_word_t * val,int write,void * arg)
```

AST · строки 77–91

```
80 Если (write)
82   Вызывает Debug (12, "mem[%lx] <- %lx\n", addr, *val)
83   Записывает в *(unw_word_t *) addr значение *val
85 Иначе
87   Записывает в *val значение *(unw_word_t *) addr
88   Вызывает Debug (12, "mem[%lx] -> %lx\n", addr, *val)
90 Возвращает 0
```

<a id="sym-1608134"></a>

## access_reg

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Ginit.c, строка 99 · function

```
int access_reg(unw_addr_space_t as,unw_regnum_t reg,unw_word_t * val,int write,void * arg)
```

AST с фрагментами · строки 99–216

```
102 Объявляет — ucontext_t *uc = arg;
103 Объявляет — unsigned int nat, mask;
104 Объявляет — uint64_t value;
105 Объявляет — uint16_t reason;
106 Объявляет — int ret;
108 Вызывает __uc_get_reason (uc, &reason)
110 Выбор ветви — switch (reg)
112   Ветка UNW_IA64_GR ... UNW_IA64_GR + 31
113     Если ((ret = __uc_get_grs (uc, (reg - UNW_IA64_GR), 1, &value, &nat)))
114       Выходит из ближайшего цикла или switch — break;
116     Если (write)
117       Записывает в ret значение __uc_set_grs (uc, (reg - UNW_IA64_GR), 1, val, nat)
118     Иначе
119       Записывает в *val значение value
120     Выходит из ближайшего цикла или switch — break;
122   Ветка UNW_IA64_NAT ... UNW_IA64_NAT + 31
123     Если ((ret = __uc_get_grs (uc, (reg - UNW_IA64_GR), 1, &value, &nat)))
124       Выходит из ближайшего цикла или switch — break;
126     Записывает в mask значение 1 << (reg - UNW_IA64_GR)
128     Если (write)
130       Если (*val)
131         Обновляет nat операцией |= с mask
132       Иначе
133         Обновляет nat операцией &= с ~mask
134       Записывает в ret значение __uc_set_grs (uc, (reg - UNW_IA64_GR), 1, &value, nat)
136     Иначе
137       Записывает в *val значение (nat & mask) != 0
138     Выходит из ближайшего цикла или switch — break;
140   Ветка UNW_IA64_AR ... UNW_IA64_AR + 127
141     Если (reg == UNW_IA64_AR_BSP)
143       Если (write)
144         Записывает в ret значение __uc_set_ar (uc, (reg - UNW_IA64_AR), *val)
145       Иначе
146         Записывает в ret значение __uc_get_ar (uc, (reg - UNW_IA64_AR), val)
148     Иначе
148       Если (reg == UNW_IA64_AR_PFS && reason == REASON_SYSCALL)
156         Если (write)
157           Записывает в ret значение __uc_set_grs (uc, SYSCALL_CFM_SAVE_REG, 1, val, 0)
158         Иначе
159           Записывает в ret значение __uc_get_grs (uc, SYSCALL_CFM_SAVE_REG, 1, val, &nat)
161       Иначе
163         Если (write)
164           Записывает в ret значение __uc_set_ar (uc, (reg - UNW_IA64_AR), *val)
165         Иначе
166           Записывает в ret значение __uc_get_ar (uc, (reg - UNW_IA64_AR), val)
168     Выходит из ближайшего цикла или switch — break;
170   Ветка UNW_IA64_BR ... UNW_IA64_BR + 7
171     Если (write)
172       Записывает в ret значение __uc_set_brs (uc, (reg - UNW_IA64_BR), 1, val)
173     Иначе
174       Записывает в ret значение __uc_get_brs (uc, (reg - UNW_IA64_BR), 1, val)
175     Выходит из ближайшего цикла или switch — break;
177   Ветка UNW_IA64_PR
178     Если (write)
179       Записывает в ret значение __uc_set_prs (uc, *val)
180     Иначе
181       Записывает в ret значение __uc_get_prs (uc, val)
182     Выходит из ближайшего цикла или switch — break;
184   Ветка UNW_IA64_IP
185     Если (write)
186       Записывает в ret значение __uc_set_ip (uc, *val)
187     Иначе
188       Записывает в ret значение __uc_get_ip (uc, val)
189     Выходит из ближайшего цикла или switch — break;
191   Ветка UNW_IA64_CFM
192     Если (write)
193       Записывает в ret значение __uc_set_cfm (uc, *val)
194     Иначе
195       Записывает в ret значение __uc_get_cfm (uc, val)
196     Выходит из ближайшего цикла или switch — break;
198   Ветка UNW_IA64_FR ... UNW_IA64_FR + 127
199   Ветка default
200     Записывает в ret значение EINVAL
201     Выходит из ближайшего цикла или switch — break;
204 Если (ret != 0)
206   Вызывает Debug (1, "failed to %s %s (ret = %d)\n", write ? "write" : "read", unw_regname (reg), ret)
208   Возвращает -UNW_EBADREG
211 Если (write)
212   Вызывает Debug (12, "%s <- %lx\n", unw_regname (reg), *val)
213 Иначе
214   Вызывает Debug (12, "%s -> %lx\n", unw_regname (reg), *val)
215 Возвращает 0
```

<a id="sym-1608135"></a>

## access_fpreg

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Ginit.c, строка 219 · function

```
int access_fpreg(unw_addr_space_t as,unw_regnum_t reg,unw_fpreg_t * val,int write,void * arg)
```

AST с фрагментами · строки 219–249

```
222 Объявляет — ucontext_t *uc = arg;
223 Объявляет — fp_regval_t fp_regval;
224 Объявляет — int ret;
226 Выбор ветви — switch (reg)
228   Ветка UNW_IA64_FR ... UNW_IA64_FR + 127
229     Если (write)
231       Вызывает memcpy (&fp_regval, val, sizeof (fp_regval))
232       Записывает в ret значение __uc_set_frs (uc, (reg - UNW_IA64_FR), 1, &fp_regval)
234     Иначе
236       Записывает в ret значение __uc_get_frs (uc, (reg - UNW_IA64_FR), 1, &fp_regval)
237       Вызывает memcpy (val, &fp_regval, sizeof (*val))
239     Выходит из ближайшего цикла или switch — break;
241   Ветка default
242     Записывает в ret значение EINVAL
243     Выходит из ближайшего цикла или switch — break;
245 Если (ret != 0)
246   Возвращает -UNW_EBADREG
248 Возвращает 0
```

<a id="sym-1608136"></a>

## access_reg

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Ginit.c, строка 254 · function

```
int access_reg(unw_addr_space_t as,unw_regnum_t reg,unw_word_t * val,int write,void * arg)
```

AST · строки 254–304

```
257 Объявляет — unw_word_t *addr, mask;
258 Объявляет — ucontext_t *uc = arg;
260 Если (reg >= UNW_IA64_NAT + 4 && reg <= UNW_IA64_NAT + 7)
262   Записывает в mask значение ((unw_word_t) 1) << (reg - UNW_IA64_NAT)
263   Если (write)
265     Если (*val)
266       Обновляет uc->uc_mcontext.sc_nat операцией |= с mask
267     Иначе
268       Обновляет uc->uc_mcontext.sc_nat операцией &= с ~mask
270   Иначе
271     Записывает в *val значение (uc->uc_mcontext.sc_nat & mask) != 0
273   Если (write)
274     Вызывает Debug (12, "%s <- %lx\n", unw_regname (reg), *val)
275   Иначе
276     Вызывает Debug (12, "%s -> %lx\n", unw_regname (reg), *val)
277   Возвращает 0
280 Записывает в addr значение tdep_uc_addr (uc, reg, NULL)
281 Если (!addr)
282   Переходит к метке — goto badreg;
284 Если (write)
286   Если (ia64_read_only_reg (addr))
288     Вызывает Debug (16, "attempt to write read-only register\n")
289     Возвращает -UNW_EREADONLYREG
291   Записывает в *addr значение *val
292   Вызывает Debug (12, "%s <- %lx\n", unw_regname (reg), *val)
294 Иначе
296   Записывает в *val значение *(unw_word_t *) addr
297   Вызывает Debug (12, "%s -> %lx\n", unw_regname (reg), *val)
299 Возвращает 0
301 Операция — badreg: Debug (1, "bad register number %u\n", reg);
303 Возвращает -UNW_EBADREG
```

<a id="sym-1608137"></a>

## access_fpreg

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Ginit.c, строка 307 · function

```
int access_fpreg(unw_addr_space_t as,unw_regnum_t reg,unw_fpreg_t * val,int write,void * arg)
```

AST · строки 307–343

```
310 Объявляет — ucontext_t *uc = arg;
311 Объявляет — unw_fpreg_t *addr;
313 Если (reg < UNW_IA64_FR || reg >= UNW_IA64_FR + 128)
314   Переходит к метке — goto badreg;
316 Записывает в addr значение tdep_uc_addr (uc, reg, NULL)
317 Если (!addr)
318   Переходит к метке — goto badreg;
320 Если (write)
322   Если (ia64_read_only_reg (addr))
324     Вызывает Debug (16, "attempt to write read-only register\n")
325     Возвращает -UNW_EREADONLYREG
327   Записывает в *addr значение *val
328   Вызывает Debug (12, "%s <- %016lx.%016lx\n", unw_regname (reg), val->raw.bits[1], val->raw.bits[0])
331 Иначе
333   Записывает в *val значение *(unw_fpreg_t *) addr
334   Вызывает Debug (12, "%s -> %016lx.%016lx\n", unw_regname (reg), val->raw.bits[1], val->raw.bits[0])
337 Возвращает 0
339 Операция — badreg: Debug (1, "bad register number %u\n", reg);
342 Возвращает -UNW_EBADREG
```

<a id="sym-1608138"></a>

## get_static_proc_name

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Ginit.c, строка 348 · function

```
int get_static_proc_name(unw_addr_space_t as,unw_word_t ip,char * buf,size_t buf_len,unw_word_t * offp,void * arg)
```

AST · строки 348–353

```
352 Возвращает _Uelf64_get_proc_name (as, getpid (), ip, buf, buf_len, offp)
```

<a id="sym-1608139"></a>

## ia64_local_addr_space_init

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Ginit.c, строка 356 · function

```
HIDDEN void ia64_local_addr_space_init(void)
```

AST · строки 356–375

```
358 Вызывает memset (&local_addr_space, 0, sizeof (local_addr_space))
359 Записывает в local_addr_space.big_endian значение target_is_big_endian()
360 Ветка препроцессора — #if defined(__linux__)
361   Записывает в local_addr_space.abi значение ABI_LINUX
362   Ветка препроцессора — #elif defined(__hpux)
363     Записывает в local_addr_space.abi значение ABI_HPUX
365 Записывает в local_addr_space.caching_policy значение UNWI_DEFAULT_CACHING_POLICY
366 Записывает в local_addr_space.acc.find_proc_info значение tdep_find_proc_info
367 Записывает в local_addr_space.acc.put_unwind_info значение put_unwind_info
368 Записывает в local_addr_space.acc.get_dyn_info_list_addr значение get_dyn_info_list_addr
369 Записывает в local_addr_space.acc.access_mem значение access_mem
370 Записывает в local_addr_space.acc.access_reg значение access_reg
371 Записывает в local_addr_space.acc.access_fpreg значение access_fpreg
372 Записывает в local_addr_space.acc.resume значение ia64_local_resume
373 Записывает в local_addr_space.acc.get_proc_name значение get_static_proc_name
374 Вызывает unw_flush_cache (&local_addr_space, 0, 0)
```

<a id="sym-1608140"></a>

## ia64_uc_access_reg

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Ginit.c, строка 382 · function

```
HIDDEN int ia64_uc_access_reg(struct cursor * c,ia64_loc_t loc,unw_word_t * valp,int write)
```

AST · строки 382–450

```
385 Ветка препроцессора — #ifdef HAVE_SYS_UC_ACCESS_H
386   Объявляет — unw_word_t uc_addr = IA64_GET_AUX_ADDR (loc);
387   Объявляет — ucontext_t *ucp;
388   Объявляет — int ret;
390   Вызывает Debug (16, "%s location %s\n", write ? "writing" : "reading", ia64_strloc (loc))
393   Если (c->as == unw_local_addr_space)
394     Записывает в ucp значение (ucontext_t *) uc_addr
395   Иначе
397     Объявляет — unw_word_t *dst, src;
400     Записывает в ucp значение alloca (sizeof (ucontext_t))
401     Если (!ucp)
402       Возвращает -UNW_ENOMEM
410     Вызывает assert (c->as->big_endian == target_is_big_endian())
412     Записывает в dst значение (unw_word_t *) ucp
413     Цикл — for (src = uc_addr; src < uc_addr + sizeof (ucontext_t); src += 8)
414       Если ((ret = (*c->as->acc.access_mem) (c->as, src, dst++, 0, c->as_arg)) < 0)
416         Возвращает ret
419   Если (IA64_IS_REG_LOC (loc))
420     Записывает в ret значение access_reg (unw_local_addr_space, IA64_GET_REG (loc), valp, write, ucp)
422   Иначе
425     Объявляет — unw_word_t addr = IA64_GET_ADDR (loc);
427     Если (write)
428       Записывает в ret значение __uc_set_rsebs (ucp, (uint64_t *) addr, 1, valp)
429     Иначе
430       Записывает в ret значение __uc_get_rsebs (ucp, (uint64_t *) addr, 1, valp)
431     Если (ret != 0)
432       Записывает в ret значение -UNW_EBADREG
434   Если (ret < 0)
435     Возвращает ret
437   Если (write && c->as != unw_local_addr_space)
440     Объявляет — unw_word_t dst, *src = (unw_word_t *) ucp;
441     Цикл — for (dst = uc_addr; dst < uc_addr + sizeof (ucontext_t); dst += 8)
442       Если ((ret = (*c->as->acc.access_mem) (c->as, dst, src++, 1, c->as_arg)) < 0)
444         Возвращает ret
446   Возвращает 0
447   Ветка препроцессора — #else /* !HAVE_SYS_UC_ACCESS_H */
448     Возвращает -UNW_EINVAL
```

<a id="sym-1608141"></a>

## ia64_uc_access_fpreg

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Ginit.c, строка 453 · function

```
HIDDEN int ia64_uc_access_fpreg(struct cursor * c,ia64_loc_t loc,unw_fpreg_t * valp,int write)
```

AST · строки 453–504

```
456 Ветка препроцессора — #ifdef HAVE_SYS_UC_ACCESS_H
457   Объявляет — unw_word_t uc_addr = IA64_GET_AUX_ADDR (loc);
458   Объявляет — ucontext_t *ucp;
459   Объявляет — int ret;
461   Если (c->as == unw_local_addr_space)
462     Записывает в ucp значение (ucontext_t *) uc_addr
463   Иначе
465     Объявляет — unw_word_t *dst, src;
468     Записывает в ucp значение alloca (sizeof (ucontext_t))
469     Если (!ucp)
470       Возвращает -UNW_ENOMEM
478     Вызывает assert (c->as->big_endian == target_is_big_endian())
480     Записывает в dst значение (unw_word_t *) ucp
481     Цикл — for (src = uc_addr; src < uc_addr + sizeof (ucontext_t); src += 8)
482       Если ((ret = (*c->as->acc.access_mem) (c->as, src, dst++, 0, c->as_arg)) < 0)
484         Возвращает ret
487   Если ((ret = access_fpreg (unw_local_addr_space, IA64_GET_REG (loc), valp, write, ucp)) < 0)
489     Возвращает ret
491   Если (write && c->as != unw_local_addr_space)
494     Объявляет — unw_word_t dst, *src = (unw_word_t *) ucp;
495     Цикл — for (dst = uc_addr; dst < uc_addr + sizeof (ucontext_t); dst += 8)
496       Если ((ret = (*c->as->acc.access_mem) (c->as, dst, src++, 1, c->as_arg)) < 0)
498         Возвращает ret
500   Возвращает 0
501   Ветка препроцессора — #else /* !HAVE_SYS_UC_ACCESS_H */
502     Возвращает -UNW_EINVAL
```

<a id="sym-1608142"></a>

## unw_init_local

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Ginit_local.c, строка 32 · function

```
int unw_init_local(unw_cursor_t * cursor,unw_context_t * uc)
```

AST · строки 32–35

```
34 Возвращает -UNW_EINVAL
```

<a id="sym-1608143"></a>

## set_as_arg

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Ginit_local.c, строка 40 · function

```
void set_as_arg(struct cursor * c,unw_context_t * uc)
```

AST · строки 40–48

```
42 Ветка препроцессора — #if defined(__linux__) && defined(__KERNEL__)
43   Записывает в c->task значение current
44   Записывает в c->as_arg значение &uc->sw
45   Ветка препроцессора — #else
46     Записывает в c->as_arg значение uc
```

<a id="sym-1608144"></a>

## get_initial_stack_pointers

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Ginit_local.c, строка 51 · function

```
int get_initial_stack_pointers(struct cursor * c,unw_context_t * uc,unw_word_t * sp,unw_word_t * bsp)
```

AST · строки 51–77

```
54 Ветка препроцессора — #if defined(__linux__)
55   Объявляет — unw_word_t sol, bspstore;
57   Ветка препроцессора — #ifdef __KERNEL__
58     Записывает в sol значение (uc->sw.ar_pfs >> 7) & 0x7f
59     Записывает в bspstore значение uc->sw.ar_bspstore
60     Записывает в *sp значение uc->ksp
61     Ветка препроцессора — # else
62       Записывает в sol значение (uc->uc_mcontext.sc_ar_pfs >> 7) & 0x7f
63       Записывает в bspstore значение uc->uc_mcontext.sc_ar_bsp
64       Записывает в *sp значение uc->uc_mcontext.sc_gr[12]
66   Записывает в *bsp значение rse_skip_regs (bspstore, -sol)
67   Ветка препроцессора — #elif defined(__hpux)
68     Объявляет — int ret;
70     Если ((ret = ia64_get (c, IA64_REG_LOC (c, UNW_IA64_GR + 12), sp)) < 0 || (ret = ia64_get (c, IA64_REG_LOC (c, UNW_IA64_AR_BSP), bsp)) < 0)
72       Возвращает ret
73     Ветка препроцессора — #else
74       Операция — # error Fix me.
76 Возвращает 0
```

<a id="sym-1608145"></a>

## unw_init_local

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Ginit_local.c, строка 80 · function

```
int unw_init_local(unw_cursor_t * cursor,unw_context_t * uc)
```

AST · строки 80–108

```
82 Объявляет — struct cursor *c = (struct cursor *) cursor;
83 Объявляет — unw_word_t sp, bsp;
84 Объявляет — int ret;
86 Если (!atomic_load(&tdep_init_done))
87   Вызывает tdep_init ()
89 Вызывает Debug (1, "(cursor=%p)\n", c)
91 Записывает в c->as значение unw_local_addr_space
92 Вызывает set_as_arg (c, uc)
94 Если ((ret = get_initial_stack_pointers (c, uc, &sp, &bsp)) < 0)
95   Возвращает ret
97 Вызывает Debug (4, "initial bsp=%lx, sp=%lx\n", bsp, sp)
99 Если ((ret = common_init (c, sp, bsp)) < 0)
100   Возвращает ret
102 Ветка препроцессора — #ifdef __hpux
105   Записывает в ret значение unw_step (cursor)
107 Возвращает ret
```

<a id="sym-1608146"></a>

## unw_init_remote

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Ginit_remote.c, строка 30 · function

```
int unw_init_remote(unw_cursor_t * cursor,unw_addr_space_t as,void * as_arg)
```

AST · строки 30–61

```
32 Ветка препроцессора — #ifdef UNW_LOCAL_ONLY
33   Возвращает -UNW_EINVAL
34   Ветка препроцессора — #else /* !UNW_LOCAL_ONLY */
35     Объявляет — struct cursor *c = (struct cursor *) cursor;
36     Объявляет — unw_word_t sp, bsp;
37     Объявляет — int ret;
39     Если (!atomic_load(&tdep_init_done))
40       Вызывает tdep_init ()
42     Вызывает Debug (1, "(cursor=%p)\n", c)
44     Если (as == unw_local_addr_space)
50       Возвращает unw_init_local (cursor, as_arg)
52     Записывает в c->as значение as
53     Записывает в c->as_arg значение as_arg
55     Если ((ret = ia64_get (c, IA64_REG_LOC (c, UNW_IA64_GR + 12), &sp)) < 0 || (ret = ia64_get (c, IA64_REG_LOC (c, UNW_IA64_AR_BSP), &bsp)) < 0)
57       Возвращает ret
59     Возвращает common_init (c, sp, bsp)
```

<a id="sym-1608147"></a>

## unw_is_signal_frame

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gis_signal_frame.c, строка 29 · function

```
int unw_is_signal_frame(unw_cursor_t * cursor)
```

AST · строки 29–54

```
31 Объявляет — struct cursor *c = (struct cursor *) cursor;
32 Объявляет — struct ia64_state_record sr;
33 Объявляет — int ret;
38 Записывает в ret значение ia64_fetch_proc_info (c, c->ip, 1)
39 Если (ret < 0)
40   Возвращает ret
42 Записывает в ret значение ia64_create_state_record (c, &sr)
43 Если (ret < 0)
44   Возвращает ret
48 Записывает в ret значение (sr.abi_marker != 0)
50 Вызывает ia64_free_state_record (&sr)
52 Вызывает Debug (1, "(cursor=%p, ip=0x%016lx) -> %d\n", c, c->ip, ret)
53 Возвращает ret
```

<a id="sym-1608148"></a>

## create_state_record_for

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gparser.c, строка 29 · prototype

```
int create_state_record_for(struct cursor * c,struct ia64_state_record * sr,unw_word_t ip)
```

[Разбор связанной реализации](symbols-1609.md#sym-1608188)

Комментарий исходника

```
forward declaration:
```

<a id="sym-1608149"></a>

## push

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gparser.c, строка 43 · function

```
void push(struct ia64_state_record * sr)
```

AST · строки 43–55

```
45 Объявляет — struct ia64_reg_state *rs;
47 Записывает в rs значение alloc_reg_state ()
48 Если (!rs)
50   Вызывает print_error ("libunwind: cannot stack reg state!\n")
51   Завершает вызов без значения
53 Вызывает memcpy (rs, &sr->curr, sizeof (*rs))
54 Записывает в sr->curr.next значение rs
```

<a id="sym-1608150"></a>

## pop

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gparser.c, строка 58 · function

```
void pop(struct ia64_state_record * sr)
```

AST · строки 58–69

```
60 Объявляет — struct ia64_reg_state *rs = sr->curr.next;
62 Если (!rs)
64   Вызывает print_error ("libunwind: stack underflow!\n")
65   Завершает вызов без значения
67 Вызывает memcpy (&sr->curr, rs, sizeof (*rs))
68 Вызывает free_reg_state (rs)
```

<a id="sym-1608151"></a>

## dup_state_stack

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gparser.c, строка 73 · function

```
struct:ia64_reg_state * dup_state_stack(struct ia64_reg_state * rs)
```

AST · строки 73–94

```
75 Объявляет — struct ia64_reg_state *copy, *prev = NULL, *first = NULL;
77 Цикл с условием — while (rs)
79   Записывает в copy значение alloc_reg_state ()
80   Если (!copy)
82     Вызывает print_error ("unwind.dup_state_stack: out of memory\n")
83     Возвращает NULL
85   Вызывает memcpy (copy, rs, sizeof (*copy))
86   Если (first)
87     Записывает в prev->next значение copy
88   Иначе
89     Записывает в first значение copy
90   Записывает в rs значение rs->next
91   Записывает в prev значение copy
93 Возвращает first
```

<a id="sym-1608152"></a>

## free_state_stack

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gparser.c, строка 98 · function

```
void free_state_stack(struct ia64_reg_state * rs)
```

AST · строки 98–108

```
100 Объявляет — struct ia64_reg_state *p, *next;
102 Цикл — for (p = rs->next; p != NULL; p = next)
104   Записывает в next значение p->next
105   Вызывает free_reg_state (p)
107 Записывает в rs->next значение NULL
```

<a id="sym-1608153"></a>

## decode_abreg

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gparser.c, строка 113 · function

```
enum:ia64_pregnum CONST_ATTR decode_abreg(unsigned char abreg,int memory)
```

AST с фрагментами · строки 113–152

```
115 Выбор ветви — switch (abreg)
117   Ветка 0x04 ...
117     Фрагмент с неоднозначным синтаксисом — 0x07
118     Возвращает IA64_REG_R4 + (abreg - 0x04)
119   Ветка 0x22 ...
119     Фрагмент с неоднозначным синтаксисом — 0x25
120     Возвращает IA64_REG_F2 + (abreg - 0x22)
121   Ветка 0x30 ...
121     Фрагмент с неоднозначным синтаксисом — 0x3f
122     Возвращает IA64_REG_F16 + (abreg - 0x30)
123   Ветка 0x41 ...
123     Фрагмент с неоднозначным синтаксисом — 0x45
124     Возвращает IA64_REG_B1 + (abreg - 0x41)
125   Ветка 0x60
126     Возвращает IA64_REG_PR
127   Ветка 0x61
128     Возвращает IA64_REG_PSP
129   Ветка 0x62
130     Возвращает memory ? IA64_REG_PRI_UNAT_MEM : IA64_REG_PRI_UNAT_GR
131   Ветка 0x63
132     Возвращает IA64_REG_IP
133   Ветка 0x64
134     Возвращает IA64_REG_BSP
135   Ветка 0x65
136     Возвращает IA64_REG_BSPSTORE
137   Ветка 0x66
138     Возвращает IA64_REG_RNAT
139   Ветка 0x67
140     Возвращает IA64_REG_UNAT
141   Ветка 0x68
142     Возвращает IA64_REG_FPSR
143   Ветка 0x69
144     Возвращает IA64_REG_PFS
145   Ветка 0x6a
146     Возвращает IA64_REG_LC
147   Ветка default
148     Выходит из ближайшего цикла или switch — break;
150 Вызывает Dprintf ("libunwind: bad abreg=0x%x\n", abreg)
151 Возвращает IA64_REG_LC
```

<a id="sym-1608154"></a>

## set_reg

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gparser.c, строка 155 · function

```
void set_reg(struct ia64_reg_info * reg,enum ia64_where where,int when,unsigned long val)
```

AST · строки 155–162

```
158 Записывает в reg->val значение val
159 Записывает в reg->where значение where
160 Если (reg->when == IA64_WHEN_NEVER)
161   Записывает в reg->when значение when
```

<a id="sym-1608155"></a>

## alloc_spill_area

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gparser.c, строка 165 · function

```
void alloc_spill_area(unsigned long * offp,unsigned long regsize,struct ia64_reg_info * lo,struct ia64_reg_info * hi)
```

AST · строки 165–179

```
168 Объявляет — struct ia64_reg_info *reg;
170 Цикл — for (reg = hi; reg >= lo; --reg)
172   Если (reg->where == IA64_WHERE_SPILL_HOME)
174     Записывает в reg->where значение IA64_WHERE_PSPREL
175     Обновляет *offp операцией -= с regsize
176     Записывает в reg->val значение *offp
```

<a id="sym-1608156"></a>

## spill_next_when

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gparser.c, строка 182 · function

```
void spill_next_when(struct ia64_reg_info ** regp,struct ia64_reg_info * lim,unw_word t)
```

AST · строки 182–197

```
185 Объявляет — struct ia64_reg_info *reg;
187 Цикл — for (reg = *regp; reg <= lim; ++reg)
189   Если (reg->where == IA64_WHERE_SPILL_HOME)
191     Записывает в reg->when значение t
192     Записывает в *regp значение reg + 1
193     Завершает вызов без значения
196 Вызывает Dprintf ("libunwind: excess spill!\n")
```

<a id="sym-1608157"></a>

## finish_prologue

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gparser.c, строка 200 · function

```
void finish_prologue(struct ia64_state_record * sr)
```

AST · строки 200–259

```
202 Объявляет — struct ia64_reg_info *reg;
203 Объявляет — unsigned long off;
204 Объявляет — int i;
208 Цикл — for (i = 0; i < (int) ARRAY_SIZE (unw.save_order); ++i)
210   Записывает в reg значение sr->curr.reg + unw.save_order[i]
211   Если (reg->where == IA64_WHERE_GR_SAVE)
213     Записывает в reg->where значение IA64_WHERE_GR
214     Записывает в reg->val значение sr->gr_save_loc++
222 Если (sr->imask)
224   Объявляет — unsigned char kind, mask = 0, *cp = sr->imask;
225   Объявляет — unsigned long t;
226   Объявляет — static const unsigned char limit[3] = { IA64_REG_F31, IA64_REG_R7, IA64_REG_B5 };
230   Объявляет — struct ia64_reg_info *(regs[3]);
232   Записывает в regs[0] значение sr->curr.reg + IA64_REG_F2
233   Записывает в regs[1] значение sr->curr.reg + IA64_REG_R4
234   Записывает в regs[2] значение sr->curr.reg + IA64_REG_B1
236   Цикл — for (t = 0; (int) t < sr->region_len; ++t)
238     Если ((t & 3) == 0)
239       Записывает в mask значение *cp++
240     Записывает в kind значение (mask >> 2 * (3 - (t & 3))) & 3
241     Если (kind > 0)
242       Вызывает spill_next_when (&regs[kind - 1], sr->curr.reg + limit[kind - 1], sr->region_start + t)
249 Если (sr->any_spills)
251   Записывает в off значение sr->spill_offset
252   Вызывает alloc_spill_area (&off, 16, sr->curr.reg + IA64_REG_F2, sr->curr.reg + IA64_REG_F31)
254   Вызывает alloc_spill_area (&off, 8, sr->curr.reg + IA64_REG_B1, sr->curr.reg + IA64_REG_B5)
256   Вызывает alloc_spill_area (&off, 8, sr->curr.reg + IA64_REG_R4, sr->curr.reg + IA64_REG_R7)
```

<a id="sym-1608158"></a>

## desc_prologue

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gparser.c, строка 264 · function

```
void desc_prologue(int body,unw_word rlen,unsigned char mask,unsigned char grsave,struct ia64_state_record * sr)
```

AST · строки 264–308

```
267 Объявляет — int i, region_start;
269 Если (!(sr->in_body || sr->first_region))
270   Вызывает finish_prologue (sr)
271 Записывает в sr->first_region значение 0
274 Если (sr->when_target < sr->region_start + sr->region_len)
276   Записывает в sr->done значение 1
277   Завершает вызов без значения
280 Записывает в region_start значение sr->region_start + sr->region_len
282 Цикл — for (i = 0; i < sr->epilogue_count; ++i)
283   Вызывает pop (sr)
284 Записывает в sr->epilogue_count значение 0
285 Записывает в sr->when_sp_restored значение IA64_WHEN_NEVER
287 Записывает в sr->region_start значение region_start
288 Записывает в sr->region_len значение rlen
289 Записывает в sr->in_body значение body
291 Если (!body)
293   Вызывает push (sr)
295   Если (mask)
296     Цикл — for (i = 0; i < 4; ++i)
298       Если (mask & 0x8)
299         Вызывает set_reg (sr->curr.reg + unw.save_order[i], IA64_WHERE_GR, sr->region_start + sr->region_len - 1, grsave++)
301       Обновляет mask операцией <<= с 1
303   Записывает в sr->gr_save_loc значение grsave
304   Записывает в sr->any_spills значение 0
305   Записывает в sr->imask значение 0
306   Записывает в sr->spill_offset значение 0x10
```

<a id="sym-1608159"></a>

## desc_abi

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gparser.c, строка 313 · function

```
void desc_abi(unsigned char abi,unsigned char context,struct ia64_state_record * sr)
```

AST · строки 313–317

```
316 Записывает в sr->abi_marker значение (abi << 8) | context
```

<a id="sym-1608160"></a>

## desc_br_gr

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gparser.c, строка 320 · function

```
void desc_br_gr(unsigned char brmask,unsigned char gr,struct ia64_state_record * sr)
```

AST · строки 320–332

```
323 Объявляет — int i;
325 Цикл — for (i = 0; i < 5; ++i)
327   Если (brmask & 1)
328     Вызывает set_reg (sr->curr.reg + IA64_REG_B1 + i, IA64_WHERE_GR, sr->region_start + sr->region_len - 1, gr++)
330   Обновляет brmask операцией >>= с 1
```

<a id="sym-1608161"></a>

## desc_br_mem

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gparser.c, строка 335 · function

```
void desc_br_mem(unsigned char brmask,struct ia64_state_record * sr)
```

AST · строки 335–349

```
337 Объявляет — int i;
339 Цикл — for (i = 0; i < 5; ++i)
341   Если (brmask & 1)
343     Вызывает set_reg (sr->curr.reg + IA64_REG_B1 + i, IA64_WHERE_SPILL_HOME, sr->region_start + sr->region_len - 1, 0)
345     Записывает в sr->any_spills значение 1
347   Обновляет brmask операцией >>= с 1
```

<a id="sym-1608162"></a>

## desc_frgr_mem

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gparser.c, строка 352 · function

```
void desc_frgr_mem(unsigned char grmask,unw_word frmask,struct ia64_state_record * sr)
```

AST · строки 352–378

```
355 Объявляет — int i;
357 Цикл — for (i = 0; i < 4; ++i)
359   Если ((grmask & 1) != 0)
361     Вызывает set_reg (sr->curr.reg + IA64_REG_R4 + i, IA64_WHERE_SPILL_HOME, sr->region_start + sr->region_len - 1, 0)
363     Записывает в sr->any_spills значение 1
365   Обновляет grmask операцией >>= с 1
367 Цикл — for (i = 0; i < 20; ++i)
369   Если ((frmask & 1) != 0)
371     Объявляет — int base = (i < 4) ? IA64_REG_F2 : IA64_REG_F16 - 4;
372     Вызывает set_reg (sr->curr.reg + base + i, IA64_WHERE_SPILL_HOME, sr->region_start + sr->region_len - 1, 0)
374     Записывает в sr->any_spills значение 1
376   Обновляет frmask операцией >>= с 1
```

<a id="sym-1608163"></a>

## desc_fr_mem

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gparser.c, строка 381 · function

```
void desc_fr_mem(unsigned char frmask,struct ia64_state_record * sr)
```

AST · строки 381–395

```
383 Объявляет — int i;
385 Цикл — for (i = 0; i < 4; ++i)
387   Если ((frmask & 1) != 0)
389     Вызывает set_reg (sr->curr.reg + IA64_REG_F2 + i, IA64_WHERE_SPILL_HOME, sr->region_start + sr->region_len - 1, 0)
391     Записывает в sr->any_spills значение 1
393   Обновляет frmask операцией >>= с 1
```

<a id="sym-1608164"></a>

## desc_gr_gr

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gparser.c, строка 398 · function

```
void desc_gr_gr(unsigned char grmask,unsigned char gr,struct ia64_state_record * sr)
```

AST · строки 398–410

```
401 Объявляет — int i;
403 Цикл — for (i = 0; i < 4; ++i)
405   Если ((grmask & 1) != 0)
406     Вызывает set_reg (sr->curr.reg + IA64_REG_R4 + i, IA64_WHERE_GR, sr->region_start + sr->region_len - 1, gr++)
408   Обновляет grmask операцией >>= с 1
```

<a id="sym-1608165"></a>

## desc_gr_mem

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gparser.c, строка 413 · function

```
void desc_gr_mem(unsigned char grmask,struct ia64_state_record * sr)
```

AST · строки 413–427

```
415 Объявляет — int i;
417 Цикл — for (i = 0; i < 4; ++i)
419   Если ((grmask & 1) != 0)
421     Вызывает set_reg (sr->curr.reg + IA64_REG_R4 + i, IA64_WHERE_SPILL_HOME, sr->region_start + sr->region_len - 1, 0)
423     Записывает в sr->any_spills значение 1
425   Обновляет grmask операцией >>= с 1
```

<a id="sym-1608166"></a>

## desc_mem_stack_f

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gparser.c, строка 430 · function

```
void desc_mem_stack_f(unw_word t,unw_word size,struct ia64_state_record * sr)
```

AST · строки 430–434

```
432 Вызывает set_reg (sr->curr.reg + IA64_REG_PSP, IA64_WHERE_NONE, sr->region_start + MIN ((int) t, sr->region_len - 1), 16 * size)
```

<a id="sym-1608167"></a>

## desc_mem_stack_v

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gparser.c, строка 437 · function

```
void desc_mem_stack_v(unw_word t,struct ia64_state_record * sr)
```

AST · строки 437–441

```
439 Записывает в sr->curr.reg[IA64_REG_PSP].when значение sr->region_start + MIN ((int) t, sr->region_len - 1)
```

<a id="sym-1608168"></a>

## desc_reg_gr

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gparser.c, строка 444 · function

```
void desc_reg_gr(unsigned char reg,unsigned char dst,struct ia64_state_record * sr)
```

AST · строки 444–449

```
447 Вызывает set_reg (sr->curr.reg + reg, IA64_WHERE_GR, sr->region_start + sr->region_len - 1, dst)
```

<a id="sym-1608169"></a>

## desc_reg_psprel

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gparser.c, строка 452 · function

```
void desc_reg_psprel(unsigned char reg,unw_word pspoff,struct ia64_state_record * sr)
```

AST · строки 452–457

```
455 Вызывает set_reg (sr->curr.reg + reg, IA64_WHERE_PSPREL, sr->region_start + sr->region_len - 1, 0x10 - 4 * pspoff)
```

<a id="sym-1608170"></a>

## desc_reg_sprel

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gparser.c, строка 460 · function

```
void desc_reg_sprel(unsigned char reg,unw_word spoff,struct ia64_state_record * sr)
```

AST · строки 460–465

```
463 Вызывает set_reg (sr->curr.reg + reg, IA64_WHERE_SPREL, sr->region_start + sr->region_len - 1, 4 * spoff)
```

<a id="sym-1608171"></a>

## desc_rp_br

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gparser.c, строка 468 · function

```
void desc_rp_br(unsigned char dst,struct ia64_state_record * sr)
```

Выполняет присваивание sr->return_link_reg из dst. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 468–471

```
470 Записывает в sr->return_link_reg значение dst
```

<a id="sym-1608172"></a>

## desc_reg_when

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gparser.c, строка 474 · function

```
void desc_reg_when(unsigned char regnum,unw_word t,struct ia64_state_record * sr)
```

AST · строки 474–481

```
476 Объявляет — struct ia64_reg_info *reg = sr->curr.reg + regnum;
478 Если (reg->where == IA64_WHERE_NONE)
479   Записывает в reg->where значение IA64_WHERE_GR_SAVE
480 Записывает в reg->when значение sr->region_start + MIN ((int) t, sr->region_len - 1)
```

<a id="sym-1608173"></a>

## desc_spill_base

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gparser.c, строка 484 · function

```
void desc_spill_base(unw_word pspoff,struct ia64_state_record * sr)
```

AST · строки 484–487

```
486 Записывает в sr->spill_offset значение 0x10 - 4 * pspoff
```

<a id="sym-1608174"></a>

## desc_spill_mask

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gparser.c, строка 490 · function

```
unsigned char * desc_spill_mask(unsigned char * imaskp,struct ia64_state_record * sr)
```

AST · строки 490–494

```
492 Записывает в sr->imask значение imaskp
493 Возвращает imaskp + (2 * sr->region_len + 7) / 8
```

<a id="sym-1608175"></a>

## desc_epilogue

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gparser.c, строка 499 · function

```
void desc_epilogue(unw_word t,unw_word ecount,struct ia64_state_record * sr)
```

AST · строки 499–503

```
501 Записывает в sr->when_sp_restored значение sr->region_start + sr->region_len - 1 - t
502 Записывает в sr->epilogue_count значение ecount + 1
```

<a id="sym-1608176"></a>

## desc_copy_state

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gparser.c, строка 506 · function

```
void desc_copy_state(unw_word label,struct ia64_state_record * sr)
```

AST · строки 506–521

```
508 Объявляет — struct ia64_labeled_state *ls;
510 Цикл — for (ls = sr->labeled_states; ls; ls = ls->next)
512   Если (ls->label == label)
514     Вызывает free_state_stack (&sr->curr)
515     Вызывает memcpy (&sr->curr, &ls->saved_state, sizeof (sr->curr))
516     Записывает в sr->curr.next значение dup_state_stack (ls->saved_state.next)
517     Завершает вызов без значения
520 Вызывает print_error ("libunwind: failed to find labeled state\n")
```

<a id="sym-1608177"></a>

## desc_label_state

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gparser.c, строка 524 · function

```
void desc_label_state(unw_word label,struct ia64_state_record * sr)
```

AST · строки 524–541

```
526 Объявляет — struct ia64_labeled_state *ls;
528 Записывает в ls значение alloc_labeled_state ()
529 Если (!ls)
531   Вызывает print_error ("unwind.desc_label_state(): out of memory\n")
532   Завершает вызов без значения
534 Записывает в ls->label значение label
535 Вызывает memcpy (&ls->saved_state, &sr->curr, sizeof (ls->saved_state))
536 Записывает в ls->saved_state.next значение dup_state_stack (sr->curr.next)
539 Записывает в ls->next значение sr->labeled_states
540 Записывает в sr->labeled_states значение ls
```

<a id="sym-1608178"></a>

## desc_is_active

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gparser.c, строка 546 · function

```
int desc_is_active(unsigned char qp,unw_word t,struct ia64_state_record * sr)
```

AST · строки 546–557

```
548 Если (sr->when_target <= sr->region_start + MIN ((int) t, sr->region_len - 1))
549   Возвращает 0
550 Если (qp > 0)
552   Если ((sr->pr_val & ((unw_word_t) 1 << qp)) == 0)
553     Возвращает 0
554   Обновляет sr->pr_mask операцией |= с ((unw_word_t) 1 << qp)
556 Возвращает 1
```

<a id="sym-1608179"></a>

## desc_restore_p

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gparser.c, строка 560 · function

```
void desc_restore_p(unsigned char qp,unw_word t,unsigned char abreg,struct ia64_state_record * sr)
```

AST · строки 560–572

```
563 Объявляет — struct ia64_reg_info *r;
565 Если (!desc_is_active (qp, t, sr))
566   Завершает вызов без значения
568 Записывает в r значение sr->curr.reg + decode_abreg (abreg, 0)
569 Записывает в r->where значение IA64_WHERE_NONE
570 Записывает в r->when значение IA64_WHEN_NEVER
571 Записывает в r->val значение 0
```

<a id="sym-1608180"></a>

## desc_spill_reg_p

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gparser.c, строка 575 · function

```
void desc_spill_reg_p(unsigned char qp,unw_word t,unsigned char abreg,unsigned char x,unsigned char ytreg,struct ia64_state_record * sr)
```

AST · строки 575–594

```
579 Объявляет — enum ia64_where where = IA64_WHERE_GR;
580 Объявляет — struct ia64_reg_info *r;
582 Если (!desc_is_active (qp, t, sr))
583   Завершает вызов без значения
585 Если (x)
586   Записывает в where значение IA64_WHERE_BR
587 Иначе
587   Если (ytreg & 0x80)
588     Записывает в where значение IA64_WHERE_FR
590 Записывает в r значение sr->curr.reg + decode_abreg (abreg, 0)
591 Записывает в r->where значение where
592 Записывает в r->when значение sr->region_start + MIN ((int) t, sr->region_len - 1)
593 Записывает в r->val значение (ytreg & 0x7f)
```

<a id="sym-1608181"></a>

## desc_spill_psprel_p

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gparser.c, строка 597 · function

```
void desc_spill_psprel_p(unsigned char qp,unw_word t,unsigned char abreg,unw_word pspoff,struct ia64_state_record * sr)
```

AST · строки 597–609

```
600 Объявляет — struct ia64_reg_info *r;
602 Если (!desc_is_active (qp, t, sr))
603   Завершает вызов без значения
605 Записывает в r значение sr->curr.reg + decode_abreg (abreg, 1)
606 Записывает в r->where значение IA64_WHERE_PSPREL
607 Записывает в r->when значение sr->region_start + MIN ((int) t, sr->region_len - 1)
608 Записывает в r->val значение 0x10 - 4 * pspoff
```

<a id="sym-1608182"></a>

## desc_spill_sprel_p

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gparser.c, строка 612 · function

```
void desc_spill_sprel_p(unsigned char qp,unw_word t,unsigned char abreg,unw_word spoff,struct ia64_state_record * sr)
```

AST · строки 612–624

```
615 Объявляет — struct ia64_reg_info *r;
617 Если (!desc_is_active (qp, t, sr))
618   Завершает вызов без значения
620 Записывает в r значение sr->curr.reg + decode_abreg (abreg, 1)
621 Записывает в r->where значение IA64_WHERE_SPREL
622 Записывает в r->when значение sr->region_start + MIN ((int) t, sr->region_len - 1)
623 Записывает в r->val значение 4 * spoff
```

<a id="sym-1608183"></a>

## lookup_preg

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gparser.c, строка 697 · function

```
struct:ia64_reg_info * lookup_preg(int regnum,int memory,struct ia64_state_record * sr)
```

AST с фрагментами · строки 697–742

```
699 Объявляет — int preg;
701 Выбор ветви — switch (regnum)
703   Ветка UNW_IA64_AR_BSP
703     Записывает в preg значение IA64_REG_BSP
703     Выходит из ближайшего цикла или switch — break;
704   Ветка UNW_IA64_AR_BSPSTORE
704     Записывает в preg значение IA64_REG_BSPSTORE
704     Выходит из ближайшего цикла или switch — break;
705   Ветка UNW_IA64_AR_FPSR
705     Записывает в preg значение IA64_REG_FPSR
705     Выходит из ближайшего цикла или switch — break;
706   Ветка UNW_IA64_AR_LC
706     Записывает в preg значение IA64_REG_LC
706     Выходит из ближайшего цикла или switch — break;
707   Ветка UNW_IA64_AR_PFS
707     Записывает в preg значение IA64_REG_PFS
707     Выходит из ближайшего цикла или switch — break;
708   Ветка UNW_IA64_AR_RNAT
708     Записывает в preg значение IA64_REG_RNAT
708     Выходит из ближайшего цикла или switch — break;
709   Ветка UNW_IA64_AR_UNAT
709     Записывает в preg значение IA64_REG_UNAT
709     Выходит из ближайшего цикла или switch — break;
710   Ветка UNW_IA64_BR + 0
710     Записывает в preg значение IA64_REG_IP
710     Выходит из ближайшего цикла или switch — break;
711   Ветка UNW_IA64_PR
711     Записывает в preg значение IA64_REG_PR
711     Выходит из ближайшего цикла или switch — break;
712   Ветка UNW_IA64_SP
712     Записывает в preg значение IA64_REG_PSP
712     Выходит из ближайшего цикла или switch — break;
714   Ветка UNW_IA64_NAT
715     Если (memory)
716       Записывает в preg значение IA64_REG_PRI_UNAT_MEM
717     Иначе
718       Записывает в preg значение IA64_REG_PRI_UNAT_GR
719     Выходит из ближайшего цикла или switch — break;
721   Ветка UNW_IA64_GR + 4 ... UNW_IA64_GR + 7
722     Записывает в preg значение IA64_REG_R4 + (regnum - (UNW_IA64_GR + 4))
723     Выходит из ближайшего цикла или switch — break;
725   Ветка UNW_IA64_BR + 1 ... UNW_IA64_BR + 5
726     Записывает в preg значение IA64_REG_B1 + (regnum - UNW_IA64_BR)
727     Выходит из ближайшего цикла или switch — break;
729   Ветка UNW_IA64_FR + 2 ... UNW_IA64_FR + 5
730     Записывает в preg значение IA64_REG_F2 + (regnum - (UNW_IA64_FR + 2))
731     Выходит из ближайшего цикла или switch — break;
733   Ветка UNW_IA64_FR + 16 ... UNW_IA64_FR + 31
734     Записывает в preg значение IA64_REG_F16 + (regnum - (UNW_IA64_FR + 16))
735     Выходит из ближайшего цикла или switch — break;
737   Ветка default
738     Вызывает Dprintf ("%s: invalid register number %d\n", __FUNCTION__, regnum)
739     Возвращает NULL
741 Возвращает sr->curr.reg + preg
```

<a id="sym-1608184"></a>

## desc_alias

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gparser.c, строка 751 · function

```
int desc_alias(unw_dyn_op_t * op,struct cursor * c,struct ia64_state_record * sr)
```

AST · строки 751–785

```
753 Объявляет — struct ia64_state_record orig_sr = *sr;
754 Объявляет — int i, ret, when, rlen = sr->region_len;
755 Объявляет — unw_word_t new_ip;
757 Записывает в when значение MIN (sr->when_target, rlen)
758 Записывает в new_ip значение op->val + ((when / 3) * 16 + (when % 3))
760 Если ((ret = ia64_fetch_proc_info (c, new_ip, 1)) < 0)
761   Возвращает ret
763 Если ((ret = create_state_record_for (c, sr, new_ip)) < 0)
764   Возвращает ret
766 Записывает в sr->first_region значение orig_sr.first_region
767 Записывает в sr->done значение 0
768 Обновляет sr->any_spills операцией |= с orig_sr.any_spills
769 Записывает в sr->in_body значение orig_sr.in_body
770 Записывает в sr->region_start значение orig_sr.region_start
771 Записывает в sr->region_len значение orig_sr.region_len
772 Если (sr->when_sp_restored != IA64_WHEN_NEVER)
773   Записывает в sr->when_sp_restored значение op->when + MIN (orig_sr.when_sp_restored, rlen)
774 Записывает в sr->epilogue_count значение orig_sr.epilogue_count
775 Записывает в sr->when_target значение orig_sr.when_target
777 Цикл — for (i = 0; i < IA64_NUM_PREGS; ++i)
778   Если (sr->curr.reg[i].when != IA64_WHEN_NEVER)
779     Записывает в sr->curr.reg[i].when значение op->when + MIN (sr->curr.reg[i].when, rlen)
781 Вызывает ia64_free_state_record (sr)
782 Записывает в sr->labeled_states значение orig_sr.labeled_states
783 Записывает в sr->curr.next значение orig_sr.curr.next
784 Возвращает 0
```

<a id="sym-1608185"></a>

## parse_dynamic

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gparser.c, строка 788 · function

```
int parse_dynamic(struct cursor * c,struct ia64_state_record * sr)
```

AST · строки 788–915

```
790 Объявляет — unw_dyn_info_t *di = c->pi.unwind_info;
791 Объявляет — unw_dyn_proc_info_t *proc = &di->u.pi;
792 Объявляет — unw_dyn_region_info_t *r;
793 Объявляет — struct ia64_reg_info *ri;
794 Объявляет — enum ia64_where where;
795 Объявляет — int32_t when, len;
796 Объявляет — unw_dyn_op_t *op;
797 Объявляет — unw_word_t val;
798 Объявляет — int memory, ret;
799 Объявляет — int8_t qp;
801 Цикл — for (r = proc->regions; r; r = r->next)
803   Записывает в len значение r->insn_count
804   Если (len < 0)
806     Если (r->next)
808       Вызывает Debug (1, "negative region length allowed in last region only!")
809       Возвращает -UNW_EINVAL
811     Записывает в len значение -len
813     Записывает в sr->region_start значение (di->end_ip - di->start_ip) / 0x10 * 3 - len
814     Записывает в sr->region_len значение 0
817   Вызывает desc_prologue (0, len, 0, 0, sr)
819   Если (sr->done)
820     Возвращает 0
822   Цикл — for (op = r->op; op < r->op + r->op_count; ++op)
824     Записывает в when значение op->when
825     Записывает в val значение op->val
826     Записывает в qp значение op->qp
828     Если (!desc_is_active (qp, when, sr))
829       Переходит к следующей итерации — continue;
831     Записывает в when значение sr->region_start + MIN ((int) when, sr->region_len - 1)
833     Выбор ветви — switch (op->tag)
835       Ветка UNW_DYN_SAVE_REG
836         Записывает в memory значение 0
837         Если ((unsigned) (val - UNW_IA64_GR) < 128)
838           Записывает в where значение IA64_WHERE_GR
839         Иначе
839           Если ((unsigned) (val - UNW_IA64_FR) < 128)
840             Записывает в where значение IA64_WHERE_FR
841           Иначе
841             Если ((unsigned) (val - UNW_IA64_BR) < 8)
842               Записывает в where значение IA64_WHERE_BR
843             Иначе
845               Вызывает Dprintf ("%s: can't save to register number %d\n", __FUNCTION__, (int) op->reg)
847               Возвращает -UNW_EBADREG
850         Операция — update_reg_info: ri = lookup_preg (op->reg, memory, sr);
852         Если (!ri)
853           Возвращает -UNW_EBADREG
854         Записывает в ri->where значение where
855         Записывает в ri->when значение when
856         Записывает в ri->val значение val
857         Выходит из ближайшего цикла или switch — break;
859       Ветка UNW_DYN_SPILL_FP_REL
860         Записывает в memory значение 1
861         Записывает в where значение IA64_WHERE_PSPREL
862         Записывает в val значение 0x10 - val
863         Переходит к метке — goto update_reg_info;
865       Ветка UNW_DYN_SPILL_SP_REL
866         Записывает в memory значение 1
867         Записывает в where значение IA64_WHERE_SPREL
868         Переходит к метке — goto update_reg_info;
870       Ветка UNW_DYN_ADD
871         Если (op->reg == UNW_IA64_SP)
873           Если (val & 0xf)
875             Вызывает Dprintf ("%s: frame-size %ld not an integer " "multiple of 16\n", __FUNCTION__, (long) op->val)
878             Возвращает -UNW_EINVAL
880           Вызывает desc_mem_stack_f (when, -((int64_t) val / 16), sr)
882         Иначе
884           Вызывает Dprintf ("%s: can only ADD to stack-pointer\n", __FUNCTION__)
886           Возвращает -UNW_EBADREG
888         Выходит из ближайшего цикла или switch — break;
890       Ветка UNW_DYN_POP_FRAMES
891         Записывает в sr->when_sp_restored значение when
892         Записывает в sr->epilogue_count значение op->val
893         Выходит из ближайшего цикла или switch — break;
895       Ветка UNW_DYN_LABEL_STATE
896         Вызывает desc_label_state (op->val, sr)
897         Выходит из ближайшего цикла или switch — break;
899       Ветка UNW_DYN_COPY_STATE
900         Вызывает desc_copy_state (op->val, sr)
901         Выходит из ближайшего цикла или switch — break;
903       Ветка UNW_DYN_ALIAS
904         Если ((ret = desc_alias (op, c, sr)) < 0)
905           Возвращает ret
907       Ветка UNW_DYN_STOP
908         Переходит к метке — goto end_of_ops;
911   Операция — end_of_ops: ;
914 Возвращает 0
```

<a id="sym-1608186"></a>

## ia64_fetch_proc_info

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gparser.c, строка 922 · function

```
HIDDEN int ia64_fetch_proc_info(struct cursor * c,unw_word_t ip,int need_unwind_info)
```

AST · строки 922–941

```
924 Объявляет — int ret, dynamic = 1;
926 Если (c->pi_valid && !need_unwind_info)
927   Возвращает 0
930 Записывает в ret значение unwi_find_dynamic_proc_info (c->as, ip, &c->pi, need_unwind_info, c->as_arg)
932 Если (ret == -UNW_ENOINFO)
934   Записывает в dynamic значение 0
935   Записывает в ret значение ia64_find_proc_info (c, ip, need_unwind_info)
938 Записывает в c->pi_valid значение 1
939 Записывает в c->pi_is_dynamic значение dynamic
940 Возвращает ret
```

<a id="sym-1608187"></a>

## put_unwind_info

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gparser.c, строка 944 · function

```
void put_unwind_info(struct cursor * c,unw_proc_info_t * pi)
```

AST · строки 944–953

```
946 Если (!c->pi_valid)
947   Завершает вызов без значения
949 Если (c->pi_is_dynamic)
950   Вызывает unwi_put_dynamic_unwind_info (c->as, pi, c->as_arg)
951 Иначе
952   Вызывает ia64_put_unwind_info (c, pi)
```

<a id="sym-1608188"></a>

## create_state_record_for

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gparser.c, строка 956 · function

```
int create_state_record_for(struct cursor * c,struct ia64_state_record * sr,unw_word_t ip)
```

AST с фрагментами · строки 956–1089

```
959 Объявляет — unw_word_t predicates = c->pr;
960 Объявляет — struct ia64_reg_info *r;
961 Объявляет — uint8_t *dp, *desc_end;
962 Объявляет — int ret;
964 Вызывает assert (c->pi_valid)
967 Вызывает memset (sr, 0, sizeof (*sr))
968 Цикл — for (r = sr->curr.reg; r < sr->curr.reg + IA64_NUM_PREGS; ++r)
969   Записывает в r->when значение IA64_WHEN_NEVER
970 Записывает в sr->pr_val значение predicates
971 Записывает в sr->first_region значение 1
973 Если (!c->pi.unwind_info)
977   Вызывает Debug (1, "no unwind info for ip=0x%lx (gp=%lx)\n", (long) ip, (long) c->pi.gp)
979   Записывает в sr->curr.reg[IA64_REG_IP].where значение IA64_WHERE_BR
980   Записывает в sr->curr.reg[IA64_REG_IP].when значение -1
981   Записывает в sr->curr.reg[IA64_REG_IP].val значение 0
982   Переходит к метке — goto out;
985 Записывает в sr->when_target значение (3 * ((ip & ~(unw_word_t) 0xf) - c->pi.start_ip) / 16 + (ip & 0xf))
988 Выбор ветви — switch (c->pi.format)
990   Ветка UNW_INFO_FORMAT_TABLE
991   Ветка UNW_INFO_FORMAT_REMOTE_TABLE
992     Записывает в dp значение c->pi.unwind_info
993     Записывает в desc_end значение dp + c->pi.unwind_info_size
994     Цикл с условием — while (!sr->done && dp < desc_end)
995       Записывает в dp значение unw_decode (dp, sr->in_body, sr)
996     Записывает в ret значение 0
997     Выходит из ближайшего цикла или switch — break;
999   Ветка UNW_INFO_FORMAT_DYNAMIC
1000     Записывает в ret значение parse_dynamic (c, sr)
1001     Выходит из ближайшего цикла или switch — break;
1003   Ветка default
1004     Записывает в ret значение -UNW_EINVAL
1007 Вызывает put_unwind_info (c, &c->pi)
1009 Если (ret < 0)
1010   Возвращает ret
1012 Если (sr->when_target > sr->when_sp_restored)
1016   Записывает в sr->curr.reg[IA64_REG_PSP].val значение 0
1017   Записывает в sr->curr.reg[IA64_REG_PSP].where значение IA64_WHERE_NONE
1018   Записывает в sr->curr.reg[IA64_REG_PSP].when значение IA64_WHEN_NEVER
1019   Цикл — for (r = sr->curr.reg; r < sr->curr.reg + IA64_NUM_PREGS; ++r)
1020     Если ((r->where == IA64_WHERE_PSPREL && r->val <= 0x10) || r->where == IA64_WHERE_SPREL)
1023       Записывает в r->val значение 0
1024       Записывает в r->where значение IA64_WHERE_NONE
1025       Записывает в r->when значение IA64_WHEN_NEVER
1031 Если (sr->curr.reg[IA64_REG_IP].when >= sr->when_target)
1033   Записывает в sr->curr.reg[IA64_REG_IP].where значение IA64_WHERE_BR
1034   Записывает в sr->curr.reg[IA64_REG_IP].when значение -1
1035   Записывает в sr->curr.reg[IA64_REG_IP].val значение sr->return_link_reg
1038 Если (sr->when_target > sr->curr.reg[IA64_REG_BSP].when && sr->when_target > sr->curr.reg[IA64_REG_BSPSTORE].when && sr->when_target > sr->curr.reg[IA64_REG_RNAT].when)
1042   Вызывает Debug (8, "func 0x%lx may switch the register-backing-store\n", c->pi.start_ip)
1044   Обновляет c->pi.flags операцией |= с UNW_PI_FLAG_IA64_RBS_SWITCH
1046 Операция — out:
1047 Ветка препроцессора — #if UNW_DEBUG
1048   Если (unwi_debug_level > 2)
1050     Вызывает Dprintf ("%s: state record for func 0x%lx, t=%u (flags=0x%lx):\n", __FUNCTION__, (long) c->pi.start_ip, sr->when_target, (long) c->pi.flags)
1053     Цикл — for (r = sr->curr.reg; r < sr->curr.reg + IA64_NUM_PREGS; ++r)
1055       Если (r->where != IA64_WHERE_NONE || r->when != IA64_WHEN_NEVER)
1057         Вызывает Dprintf ("  %s <- ", unw.preg_name[r - sr->curr.reg])
1058         Выбор ветви — switch (r->where)
1060           Ветка IA64_WHERE_GR
1061             Вызывает Dprintf ("r%lu", (long) r->val)
1062             Выходит из ближайшего цикла или switch — break;
1063           Ветка IA64_WHERE_FR
1064             Вызывает Dprintf ("f%lu", (long) r->val)
1065             Выходит из ближайшего цикла или switch — break;
1066           Ветка IA64_WHERE_BR
1067             Вызывает Dprintf ("b%lu", (long) r->val)
1068             Выходит из ближайшего цикла или switch — break;
1069           Ветка IA64_WHERE_SPREL
1070             Вызывает Dprintf ("[sp+0x%lx]", (long) r->val)
1071             Выходит из ближайшего цикла или switch — break;
1072           Ветка IA64_WHERE_PSPREL
1073             Вызывает Dprintf ("[psp+0x%lx]", (long) r->val)
1074             Выходит из ближайшего цикла или switch — break;
1075           Ветка IA64_WHERE_NONE
1076             Вызывает Dprintf ("%s+0x%lx", unw.preg_name[r - sr->curr.reg], (long) r->val)
1078             Выходит из ближайшего цикла или switch — break;
1079           Ветка default
1080             Вызывает Dprintf ("BADWHERE(%d)", r->where)
1081             Выходит из ближайшего цикла или switch — break;
1083         Вызывает Dprintf ("\t\t%d\n", r->when)
1088 Возвращает 0
```

<a id="sym-1608189"></a>

## ia64_create_state_record

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gparser.c, строка 1094 · function

```
HIDDEN int ia64_create_state_record(struct cursor * c,struct ia64_state_record * sr)
```

AST · строки 1094–1097

```
1096 Возвращает create_state_record_for (c, sr, c->ip)
```

<a id="sym-1608190"></a>

## ia64_free_state_record

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gparser.c, строка 1100 · function

```
HIDDEN int ia64_free_state_record(struct ia64_state_record * sr)
```

AST · строки 1100–1115

```
1102 Объявляет — struct ia64_labeled_state *ls, *next;
1106 Цикл — for (ls = sr->labeled_states; ls; ls = next)
1108   Записывает в next значение ls->next
1109   Вызывает free_state_stack (&ls->saved_state)
1110   Вызывает free_labeled_state (ls)
1112 Вызывает free_state_stack (&sr->curr)
1114 Возвращает 0
```

<a id="sym-1608191"></a>

## ia64_make_proc_info

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gparser.c, строка 1118 · function

```
HIDDEN int ia64_make_proc_info(struct cursor * c)
```

AST · строки 1118–1131

```
1120 Объявляет — int ret, caching = c->as->caching_policy != UNW_CACHE_NONE;
1122 Если (!caching || ia64_get_cached_proc_info (c) < 0)
1125   Если ((ret = ia64_fetch_proc_info (c, c->ip, 0)) < 0)
1126     Возвращает ret
1127   Если (caching)
1128     Вызывает ia64_cache_proc_info (c)
1130 Возвращает 0
```

<a id="sym-1608192"></a>

## ia64_strloc

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Grbs.c, строка 45 · function

```
HIDDEN const char * ia64_strloc(ia64_loc_t loc)
```

AST · строки 45–75

```
47 Объявляет — static char buf[128];
49 Если (IA64_IS_NULL_LOC (loc))
50   Возвращает "<null>"
52 Записывает в buf[0] значение '\0'
54 Если (IA64_IS_MEMSTK_NAT (loc))
55   Вызывает strcat (buf, "memstk_nat(")
56 Если (IA64_IS_UC_LOC (loc))
57   Вызывает strcat (buf, "uc(")
58 Если (IA64_IS_FP_LOC (loc))
59   Вызывает strcat (buf, "fp(")
61 Если (IA64_IS_REG_LOC (loc))
62   Вызывает sprintf (buf + strlen (buf), "%s", unw_regname (IA64_GET_REG (loc)))
63 Иначе
64   Вызывает sprintf (buf + strlen (buf), "0x%llx", (unsigned long long) IA64_GET_ADDR (loc))
67 Если (IA64_IS_FP_LOC (loc))
68   Вызывает strcat (buf, ")")
69 Если (IA64_IS_UC_LOC (loc))
70   Вызывает strcat (buf, ")")
71 Если (IA64_IS_MEMSTK_NAT (loc))
72   Вызывает strcat (buf, ")")
74 Возвращает buf
```

<a id="sym-1608193"></a>

## rbs_switch

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Grbs.c, строка 80 · function

```
HIDDEN int rbs_switch(struct cursor * c,unw_word_t saved_bsp,unw_word_t saved_bspstore,ia64_loc_t saved_rnat_loc)
```

AST · строки 80–122

```
84 Объявляет — struct rbs_area *rbs = &c->rbs_area[c->rbs_curr];
85 Объявляет — unw_word_t lo, ndirty, rbs_base;
86 Объявляет — int ret;
88 Вызывает Debug (10, "(left=%u, curr=%u)\n", c->rbs_left_edge, c->rbs_curr)
91 Записывает в ndirty значение rse_num_regs (saved_bspstore, saved_bsp)
92 Записывает в lo значение rse_skip_regs (c->bsp, -ndirty)
94 Записывает в rbs->size значение (rbs->end - lo)
98 Если (rbs->size)
100   Вызывает Debug (10, "inner=[0x%lx-0x%lx)\n", (long) (rbs->end - rbs->size), (long) rbs->end)
103   Записывает в c->rbs_curr значение (c->rbs_curr + 1) % ARRAY_SIZE (c->rbs_area)
104   Записывает в rbs значение c->rbs_area + c->rbs_curr
106   Если (c->rbs_curr == c->rbs_left_edge)
107     Записывает в c->rbs_left_edge значение (c->rbs_left_edge + 1) % ARRAY_SIZE (c->rbs_area)
110 Если ((ret = rbs_get_base (c, saved_bspstore, &rbs_base)) < 0)
111   Возвращает ret
113 Записывает в rbs->end значение saved_bspstore
114 Записывает в rbs->size значение saved_bspstore - rbs_base
115 Записывает в rbs->rnat_loc значение saved_rnat_loc
117 Записывает в c->bsp значение saved_bsp
119 Вызывает Debug (10, "outer=[0x%llx-0x%llx), rnat@%s\n", (long long) rbs_base, (long long) rbs->end, ia64_strloc (rbs->rnat_loc))
121 Возвращает 0
```

<a id="sym-1608194"></a>

## rbs_find_stacked

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Grbs.c, строка 125 · function

```
HIDDEN int rbs_find_stacked(struct cursor * c,unw_word_t regs_to_skip,ia64_loc_t * locp,ia64_loc_t * rnat_locp)
```

AST · строки 125–175

```
128 Объявляет — unw_word_t nregs, bsp = c->bsp, curr = c->rbs_curr, n;
129 Объявляет — unw_word_t left_edge = c->rbs_left_edge;
130 Ветка препроцессора — #if UNW_DEBUG
131   Объявляет — int reg = 32 + regs_to_skip;
134 Цикл с условием — while (!rbs_contains (&c->rbs_area[curr], bsp))
136   Если (curr == left_edge)
138     Вызывает Debug (1, "could not find register r%d!\n", reg)
139     Возвращает -UNW_EBADREG
142   Записывает в n значение rse_num_regs (c->rbs_area[curr].end, bsp)
143   Записывает в curr значение (curr + ARRAY_SIZE (c->rbs_area) - 1) % ARRAY_SIZE (c->rbs_area)
144   Записывает в bsp значение rse_skip_regs (c->rbs_area[curr].end - c->rbs_area[curr].size, n)
147 Цикл с условием — while (1)
149   Записывает в nregs значение rse_num_regs (bsp, c->rbs_area[curr].end)
151   Если (regs_to_skip < nregs)
154     Объявляет — unw_word_t addr;
156     Записывает в addr значение rse_skip_regs (bsp, regs_to_skip)
157     Если (locp)
158       Записывает в *locp значение rbs_loc (c->rbs_area + curr, addr)
159     Если (rnat_locp)
160       Записывает в *rnat_locp значение rbs_get_rnat_loc (c->rbs_area + curr, addr)
161     Возвращает 0
164   Если (curr == left_edge)
166     Вызывает Debug (1, "could not find register r%d!\n", reg)
167     Возвращает -UNW_EBADREG
170   Обновляет regs_to_skip операцией -= с nregs
172   Записывает в curr значение (curr + ARRAY_SIZE (c->rbs_area) - 1) % ARRAY_SIZE (c->rbs_area)
173   Записывает в bsp значение c->rbs_area[curr].end - c->rbs_area[curr].size
```

<a id="sym-1608195"></a>

## get_rnat

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Grbs.c, строка 180 · function

```
int get_rnat(struct cursor * c,struct rbs_area * rbs,unw_word_t bsp,unw_word_t * __restrict rnatp)
```

AST · строки 180–186

```
183 Объявляет — ia64_loc_t rnat_locp = rbs_get_rnat_loc (rbs, bsp);
185 Возвращает ia64_get (c, rnat_locp, rnatp)
```

<a id="sym-1608196"></a>

## rbs_cover_and_flush

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Grbs.c, строка 199 · function

```
HIDDEN int rbs_cover_and_flush(struct cursor * c,unw_word_t nregs,unw_word_t * dirty_partition,unw_word_t * dirty_rnat,unw_word_t * bspstore)
```

AST · строки 199–317

```
203 Объявляет — unw_word_t n, src_mask, dst_mask, bsp, *dst, src_rnat, dst_rnat = 0;
204 Объявляет — unw_word_t curr = c->rbs_curr, left_edge = c->rbs_left_edge;
205 Объявляет — struct rbs_area *rbs = c->rbs_area + curr;
206 Объявляет — int ret;
208 Записывает в bsp значение c->bsp
209 Записывает в c->bsp значение rse_skip_regs (bsp, nregs)
211 Если (likely (rbs_contains (rbs, bsp)))
214   Записывает в n значение rse_num_regs (bsp, rbs->end)
215   Если (likely (n >= nregs))
219     Объявляет — ia64_loc_t rnat_loc = rbs_get_rnat_loc (rbs, c->bsp);
221     Записывает в *bspstore значение c->bsp
223     Если (IA64_IS_REG_LOC (rnat_loc))
225       Объявляет — unw_word_t rnat_addr = (unw_word_t) tdep_uc_addr (c->as_arg, UNW_IA64_AR_RNAT, NULL);
227       Записывает в rnat_loc значение IA64_LOC_ADDR (rnat_addr, 0)
229     Записывает в c->loc[IA64_REG_RNAT] значение rnat_loc
230     Возвращает 0
232   Обновляет nregs операцией -= с n
234   Вызывает assert (rse_skip_regs (c->bsp, -nregs) == rse_skip_regs (rbs->end, 0))
236 Иначе
239   Обновляет nregs операцией += с rse_num_regs (rbs->end, bsp)
243 Записывает в *bspstore значение bsp = rbs->end
244 Записывает в c->loc[IA64_REG_RNAT] значение rbs->rnat_loc
245 Вызывает assert (!IA64_IS_REG_LOC (rbs->rnat_loc))
247 Записывает в dst значение dirty_partition
249 Цикл с условием — while (nregs > 0)
251   Если (unlikely (!rbs_contains (rbs, bsp)))
254     Тело цикла — do
256       Если (curr == left_edge)
258         Вызывает Debug (0, "rbs-underflow while flushing %lu regs, " "bsp=0x%lx, dst=0x%p\n", (unsigned long) nregs, (unsigned long) bsp, dst)
261         Возвращает -UNW_EBADREG
264       Вызывает assert (rse_num_regs (rbs->end, bsp) == 0)
266       Записывает в curr значение (curr + ARRAY_SIZE (c->rbs_area) - 1) % ARRAY_SIZE (c->rbs_area)
268       Записывает в rbs значение c->rbs_area + curr
269       Записывает в bsp значение rbs->end - rbs->size
254     Условие продолжения — (rbs->size == 0)
273     Если ((ret = get_rnat (c, rbs, bsp, &src_rnat)) < 0)
274       Возвращает ret
277   Если (unlikely (rse_is_rnat_slot (bsp)))
279     Обновляет bsp операцией += с 8
280     Если ((ret = get_rnat (c, rbs, bsp, &src_rnat)) < 0)
281       Возвращает ret
283   Если (unlikely (rse_is_rnat_slot ((unw_word_t) dst)))
285     Записывает в *dst++ значение dst_rnat
286     Записывает в dst_rnat значение 0
289   Записывает в src_mask значение ((unw_word_t) 1) << rse_slot_num (bsp)
290   Записывает в dst_mask значение ((unw_word_t) 1) << rse_slot_num ((unw_word_t) dst)
292   Если (src_rnat & src_mask)
293     Обновляет dst_rnat операцией |= с dst_mask
294   Иначе
295     Обновляет dst_rnat операцией &= с ~dst_mask
298   Если ((ret = ia64_get (c, rbs_loc (rbs, bsp), dst)) < 0)
299     Возвращает ret
302   Операция — --nregs
303   Обновляет bsp операцией += с 8
304   Операция — ++dst
306 Если (unlikely (rse_is_rnat_slot ((unw_word_t) dst)))
312   Записывает в *dst++ значение dst_rnat
313   Записывает в dst_rnat значение 0
315 Записывает в *dirty_rnat значение dst_rnat
316 Возвращает (char *) dst - (char *) dirty_partition
```

<a id="sym-1608197"></a>

## unw_reg_states_iterate

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Greg_states_iterate.c, строка 31 · function

```
int unw_reg_states_iterate(unw_cursor_t * cursor,unw_reg_states_callback cb,void * token)
```

AST · строки 31–39

```
34 Объявляет — struct cursor *c = (struct cursor *) cursor;
38 Возвращает -UNW_EINVAL
```

<a id="sym-1608198"></a>

## linux_scratch_loc

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gregs.c, строка 31 · function

```
ia64_loc_t linux_scratch_loc(struct cursor * c,unw_regnum_t reg,uint8_t * nat_bitnr)
```

AST с фрагментами · строки 31–220

```
33 Ветка препроцессора — #if !defined(UNW_LOCAL_ONLY) || defined(__linux__)
34   Объявляет — unw_word_t addr = c->sigcontext_addr, flags, tmp_addr;
35   Объявляет — int i;
37   Если (ia64_get_abi_marker (c) == ABI_MARKER_LINUX_SIGTRAMP || ia64_get_abi_marker (c) == ABI_MARKER_OLD_LINUX_SIGTRAMP)
40     Выбор ветви — switch (reg)
42       Ветка UNW_IA64_NAT + 2 ... UNW_IA64_NAT + 3
43       Ветка UNW_IA64_NAT + 8 ... UNW_IA64_NAT + 31
46         Записывает в *nat_bitnr значение (reg - UNW_IA64_NAT)
47         Обновляет addr операцией += с LINUX_SC_NAT_OFF
48         Выходит из ближайшего цикла или switch — break;
50       Ветка UNW_IA64_GR + 2 ... UNW_IA64_GR + 3
51       Ветка UNW_IA64_GR + 8 ... UNW_IA64_GR + 31
52         Обновляет addr операцией += с LINUX_SC_GR_OFF + 8 * (reg - UNW_IA64_GR)
53         Выходит из ближайшего цикла или switch — break;
55       Ветка UNW_IA64_FR + 6 ... UNW_IA64_FR + 15
56         Обновляет addr операцией += с LINUX_SC_FR_OFF + 16 * (reg - UNW_IA64_FR)
57         Возвращает IA64_LOC_ADDR (addr, IA64_LOC_TYPE_FP)
59       Ветка UNW_IA64_FR + 32 ... UNW_IA64_FR + 127
60         Если (ia64_get (c, IA64_LOC_ADDR (addr + LINUX_SC_FLAGS_OFF, 0), &flags) < 0)
62           Возвращает IA64_NULL_LOC
64         Если (!(flags & IA64_SC_FLAG_FPH_VALID))
67           Записывает в tmp_addr значение addr + LINUX_SC_FR_OFF + 32*16
68           Цикл — for (i = 32; i < 128; ++i, tmp_addr += 16)
69             Если (ia64_putfp (c, IA64_LOC_ADDR (tmp_addr, 0), unw.read_only.f0) < 0)
71               Возвращает IA64_NULL_LOC
73           Если (ia64_put (c, IA64_LOC_ADDR (addr + LINUX_SC_FLAGS_OFF, 0), flags | IA64_SC_FLAG_FPH_VALID) < 0)
75             Возвращает IA64_NULL_LOC
78         Обновляет addr операцией += с LINUX_SC_FR_OFF + 16 * (reg - UNW_IA64_FR)
79         Возвращает IA64_LOC_ADDR (addr, IA64_LOC_TYPE_FP)
81       Ветка UNW_IA64_BR + 0
81         Обновляет addr операцией += с LINUX_SC_BR_OFF + 0
81         Выходит из ближайшего цикла или switch — break;
82       Ветка UNW_IA64_BR + 6
82         Обновляет addr операцией += с LINUX_SC_BR_OFF + 6*8
82         Выходит из ближайшего цикла или switch — break;
83       Ветка UNW_IA64_BR + 7
83         Обновляет addr операцией += с LINUX_SC_BR_OFF + 7*8
83         Выходит из ближайшего цикла или switch — break;
84       Ветка UNW_IA64_AR_RSC
84         Обновляет addr операцией += с LINUX_SC_AR_RSC_OFF
84         Выходит из ближайшего цикла или switch — break;
85       Ветка UNW_IA64_AR_CSD
85         Обновляет addr операцией += с LINUX_SC_AR_CSD_OFF
85         Выходит из ближайшего цикла или switch — break;
86       Ветка UNW_IA64_AR_SSD
86         Обновляет addr операцией += с LINUX_SC_AR_SSD_OFF
86         Выходит из ближайшего цикла или switch — break;
87       Ветка UNW_IA64_AR_CCV
87         Обновляет addr операцией += с LINUX_SC_AR_CCV
87         Выходит из ближайшего цикла или switch — break;
89       Ветка default
90         Если (unw_is_fpreg (reg))
91           Возвращает IA64_FPREG_LOC (c, reg)
92         Иначе
93           Возвращает IA64_REG_LOC (c, reg)
95     Возвращает IA64_LOC_ADDR (addr, 0)
97   Иначе
99     Объявляет — int is_nat = 0;
101     Если ((unsigned) (reg - UNW_IA64_NAT) < 128)
103       Записывает в is_nat значение 1
104       Обновляет reg операцией -= с (UNW_IA64_NAT - UNW_IA64_GR)
106     Если (ia64_get_abi_marker (c) == ABI_MARKER_LINUX_INTERRUPT)
108       Выбор ветви — switch (reg)
110         Ветка UNW_IA64_BR + 6 ... UNW_IA64_BR + 7
111           Обновляет addr операцией += с LINUX_PT_B6_OFF + 8 * (reg - (UNW_IA64_BR + 6))
112           Выходит из ближайшего цикла или switch — break;
114         Ветка UNW_IA64_AR_CSD
114           Обновляет addr операцией += с LINUX_PT_CSD_OFF
114           Выходит из ближайшего цикла или switch — break;
115         Ветка UNW_IA64_AR_SSD
115           Обновляет addr операцией += с LINUX_PT_SSD_OFF
115           Выходит из ближайшего цикла или switch — break;
117         Ветка UNW_IA64_GR + 8 ... UNW_IA64_GR + 11
118           Обновляет addr операцией += с LINUX_PT_R8_OFF + 8 * (reg - (UNW_IA64_GR + 8))
119           Выходит из ближайшего цикла или switch — break;
121         Ветка UNW_IA64_IP
121           Обновляет addr операцией += с LINUX_PT_IIP_OFF
121           Выходит из ближайшего цикла или switch — break;
122         Ветка UNW_IA64_CFM
122           Обновляет addr операцией += с LINUX_PT_IFS_OFF
122           Выходит из ближайшего цикла или switch — break;
123         Ветка UNW_IA64_AR_UNAT
123           Обновляет addr операцией += с LINUX_PT_UNAT_OFF
123           Выходит из ближайшего цикла или switch — break;
124         Ветка UNW_IA64_AR_PFS
124           Обновляет addr операцией += с LINUX_PT_PFS_OFF
124           Выходит из ближайшего цикла или switch — break;
125         Ветка UNW_IA64_AR_RSC
125           Обновляет addr операцией += с LINUX_PT_RSC_OFF
125           Выходит из ближайшего цикла или switch — break;
126         Ветка UNW_IA64_AR_RNAT
126           Обновляет addr операцией += с LINUX_PT_RNAT_OFF
126           Выходит из ближайшего цикла или switch — break;
127         Ветка UNW_IA64_AR_BSPSTORE
127           Обновляет addr операцией += с LINUX_PT_BSPSTORE_OFF
127           Выходит из ближайшего цикла или switch — break;
128         Ветка UNW_IA64_PR
128           Обновляет addr операцией += с LINUX_PT_PR_OFF
128           Выходит из ближайшего цикла или switch — break;
129         Ветка UNW_IA64_BR + 0
129           Обновляет addr операцией += с LINUX_PT_B0_OFF
129           Выходит из ближайшего цикла или switch — break;
131         Ветка UNW_IA64_GR + 1
135           Если (c->sigcontext_addr != c->sp + 0x10)
136             Возвращает IA64_NULL_LOC
137           Обновляет addr операцией += с LINUX_PT_R1_OFF
138           Выходит из ближайшего цикла или switch — break;
140         Ветка UNW_IA64_GR + 12
140           Обновляет addr операцией += с LINUX_PT_R12_OFF
140           Выходит из ближайшего цикла или switch — break;
141         Ветка UNW_IA64_GR + 13
141           Обновляет addr операцией += с LINUX_PT_R13_OFF
141           Выходит из ближайшего цикла или switch — break;
142         Ветка UNW_IA64_AR_FPSR
142           Обновляет addr операцией += с LINUX_PT_FPSR_OFF
142           Выходит из ближайшего цикла или switch — break;
143         Ветка UNW_IA64_GR + 15
143           Обновляет addr операцией += с LINUX_PT_R15_OFF
143           Выходит из ближайшего цикла или switch — break;
144         Ветка UNW_IA64_GR + 14
144           Обновляет addr операцией += с LINUX_PT_R14_OFF
144           Выходит из ближайшего цикла или switch — break;
145         Ветка UNW_IA64_GR + 2
145           Обновляет addr операцией += с LINUX_PT_R2_OFF
145           Выходит из ближайшего цикла или switch — break;
146         Ветка UNW_IA64_GR + 3
146           Обновляет addr операцией += с LINUX_PT_R3_OFF
146           Выходит из ближайшего цикла или switch — break;
148         Ветка UNW_IA64_GR + 16 ... UNW_IA64_GR + 31
149           Обновляет addr операцией += с LINUX_PT_R16_OFF + 8 * (reg - (UNW_IA64_GR + 16))
150           Выходит из ближайшего цикла или switch — break;
152         Ветка UNW_IA64_AR_CCV
152           Обновляет addr операцией += с LINUX_PT_CCV_OFF
152           Выходит из ближайшего цикла или switch — break;
154         Ветка UNW_IA64_FR + 6 ... UNW_IA64_FR + 11
155           Обновляет addr операцией += с LINUX_PT_F6_OFF + 16 * (reg - (UNW_IA64_FR + 6))
156           Возвращает IA64_LOC_ADDR (addr, IA64_LOC_TYPE_FP)
158         Ветка default
159           Если (unw_is_fpreg (reg))
160             Возвращает IA64_FPREG_LOC (c, reg)
161           Иначе
162             Возвращает IA64_REG_LOC (c, reg)
165     Иначе
165       Если (ia64_get_abi_marker (c) == ABI_MARKER_OLD_LINUX_INTERRUPT)
167         Выбор ветви — switch (reg)
169           Ветка UNW_IA64_GR + 1
173             Если (c->sigcontext_addr != c->sp + 0x10)
174               Возвращает IA64_NULL_LOC
175             Обновляет addr операцией += с LINUX_OLD_PT_R1_OFF
176             Выходит из ближайшего цикла или switch — break;
178           Ветка UNW_IA64_GR + 2 ... UNW_IA64_GR + 3
179             Обновляет addr операцией += с LINUX_OLD_PT_R2_OFF + 8 * (reg - (UNW_IA64_GR + 2))
180             Выходит из ближайшего цикла или switch — break;
182           Ветка UNW_IA64_GR + 8 ... UNW_IA64_GR + 11
183             Обновляет addr операцией += с LINUX_OLD_PT_R8_OFF + 8 * (reg - (UNW_IA64_GR + 8))
184             Выходит из ближайшего цикла или switch — break;
186           Ветка UNW_IA64_GR + 16 ... UNW_IA64_GR + 31
187             Обновляет addr операцией += с LINUX_OLD_PT_R16_OFF + 8 * (reg - (UNW_IA64_GR + 16))
188             Выходит из ближайшего цикла или switch — break;
190           Ветка UNW_IA64_FR + 6 ... UNW_IA64_FR + 9
191             Обновляет addr операцией += с LINUX_OLD_PT_F6_OFF + 16 * (reg - (UNW_IA64_FR + 6))
192             Возвращает IA64_LOC_ADDR (addr, IA64_LOC_TYPE_FP)
194           Ветка UNW_IA64_BR + 0
194             Обновляет addr операцией += с LINUX_OLD_PT_B0_OFF
194             Выходит из ближайшего цикла или switch — break;
195           Ветка UNW_IA64_BR + 6
195             Обновляет addr операцией += с LINUX_OLD_PT_B6_OFF
195             Выходит из ближайшего цикла или switch — break;
196           Ветка UNW_IA64_BR + 7
196             Обновляет addr операцией += с LINUX_OLD_PT_B7_OFF
196             Выходит из ближайшего цикла или switch — break;
198           Ветка UNW_IA64_AR_RSC
198             Обновляет addr операцией += с LINUX_OLD_PT_RSC_OFF
198             Выходит из ближайшего цикла или switch — break;
199           Ветка UNW_IA64_AR_CCV
199             Обновляет addr операцией += с LINUX_OLD_PT_CCV_OFF
199             Выходит из ближайшего цикла или switch — break;
201           Ветка default
202             Если (unw_is_fpreg (reg))
203               Возвращает IA64_FPREG_LOC (c, reg)
204             Иначе
205               Возвращает IA64_REG_LOC (c, reg)
208     Если (is_nat)
213       Записывает в *nat_bitnr значение ia64_unat_slot_num (addr)
214       Возвращает c->loc[IA64_REG_PRI_UNAT_MEM]
216     Возвращает IA64_LOC_ADDR (addr, 0)
219 Возвращает IA64_NULL_LOC
```

<a id="sym-1608199"></a>

## hpux_scratch_loc

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gregs.c, строка 223 · function

```
ia64_loc_t hpux_scratch_loc(struct cursor * c,unw_regnum_t reg,uint8_t * nat_bitnr)
```

AST · строки 223–230

```
225 Ветка препроцессора — #if !defined(UNW_LOCAL_ONLY) || defined(__hpux)
226   Возвращает IA64_LOC_UC_REG (reg, c->sigcontext_addr)
227   Ветка препроцессора — #else
228     Возвращает IA64_NULL_LOC
```

<a id="sym-1608200"></a>

## ia64_scratch_loc

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gregs.c, строка 233 · function

```
HIDDEN ia64_loc_t ia64_scratch_loc(struct cursor * c,unw_regnum_t reg,uint8_t * nat_bitnr)
```

AST · строки 233–246

```
235 Если (c->sigcontext_addr)
237   Если (ia64_get_abi (c) == ABI_LINUX)
238     Возвращает linux_scratch_loc (c, reg, nat_bitnr)
239   Иначе
239     Если (ia64_get_abi (c) == ABI_HPUX)
240       Возвращает hpux_scratch_loc (c, reg, nat_bitnr)
241     Иначе
242       Возвращает IA64_NULL_LOC
244 Иначе
245   Возвращает IA64_REG_LOC (c, reg)
```

<a id="sym-1608201"></a>

## update_nat

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gregs.c, строка 249 · function

```
int update_nat(struct cursor * c,ia64_loc_t nat_loc,unw_word_t mask,unw_word_t * valp,int write)
```

AST · строки 249–270

```
252 Объявляет — unw_word_t nat_word;
253 Объявляет — int ret;
255 Записывает в ret значение ia64_get (c, nat_loc, &nat_word)
256 Если (ret < 0)
257   Возвращает ret
259 Если (write)
261   Если (*valp)
262     Обновляет nat_word операцией |= с mask
263   Иначе
264     Обновляет nat_word операцией &= с ~mask
265   Записывает в ret значение ia64_put (c, nat_loc, nat_word)
267 Иначе
268   Записывает в *valp значение (nat_word & mask) != 0
269 Возвращает ret
```

<a id="sym-1608202"></a>

## access_nat

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gregs.c, строка 273 · function

```
int access_nat(struct cursor * c,ia64_loc_t nat_loc,ia64_loc_t reg_loc,uint8_t nat_bitnr,unw_word_t * valp,int write)
```

AST · строки 273–357

```
277 Объявляет — unw_word_t mask = 0;
278 Объявляет — unw_fpreg_t tmp;
279 Объявляет — int ret;
281 Если (IA64_IS_FP_LOC (reg_loc))
285   Если (write)
287     Если (*valp)
289       Если (ia64_is_big_endian (c))
290         Записывает в ret значение ia64_putfp (c, reg_loc, unw.nat_val_be)
291       Иначе
292         Записывает в ret значение ia64_putfp (c, reg_loc, unw.nat_val_le)
294     Иначе
296       Объявляет — unw_word_t *src, *dst;
297       Объявляет — unw_fpreg_t tmp;
299       Записывает в ret значение ia64_getfp (c, reg_loc, &tmp)
300       Если (ret < 0)
301         Возвращает ret
305       Записывает в src значение (unw_word_t *) &unw.int_val_be
306       Записывает в dst значение (unw_word_t *) &tmp
307       Если (!ia64_is_big_endian (c))
308         Операция — ++src, ++dst
309       Записывает в *dst значение *src
311       Записывает в ret значение ia64_putfp (c, reg_loc, tmp)
314   Иначе
316     Записывает в ret значение ia64_getfp (c, reg_loc, &tmp)
317     Если (ret < 0)
318       Возвращает ret
320     Если (ia64_is_big_endian (c))
321       Записывает в *valp значение (memcmp (&tmp, &unw.nat_val_be, sizeof (tmp)) == 0)
322     Иначе
323       Записывает в *valp значение (memcmp (&tmp, &unw.nat_val_le, sizeof (tmp)) == 0)
325   Возвращает ret
328 Если ((IA64_IS_REG_LOC (nat_loc) && (unsigned) (IA64_GET_REG (nat_loc) - UNW_IA64_NAT) < 128) || IA64_IS_UC_LOC (reg_loc))
332   Если (write)
333     Возвращает ia64_put (c, nat_loc, *valp)
334   Иначе
335     Возвращает ia64_get (c, nat_loc, valp)
338 Если (IA64_IS_NULL_LOC (nat_loc))
345   Если (write)
347     Если (*valp)
348       Возвращает -UNW_EBADREG
350   Иначе
351     Записывает в *valp значение 0
352   Возвращает 0
355 Записывает в mask значение (unw_word_t) 1 << nat_bitnr
356 Возвращает update_nat (c, nat_loc, mask, valp, write)
```

<a id="sym-1608203"></a>

## tdep_access_reg

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gregs.c, строка 360 · function

```
HIDDEN int tdep_access_reg(struct cursor * c,unw_regnum_t reg,unw_word_t * valp,int write)
```

AST с фрагментами · строки 360–559

```
363 Объявляет — ia64_loc_t loc, reg_loc, nat_loc;
364 Объявляет — unw_word_t mask, val;
365 Объявляет — uint8_t nat_bitnr;
366 Объявляет — int ret;
368 Выбор ветви — switch (reg)
372   Ветка UNW_IA64_BSP
373     Если (write)
374       Записывает в c->bsp значение *valp
375     Иначе
376       Записывает в *valp значение c->bsp
377     Возвращает 0
379   Ветка UNW_REG_SP
380     Если (write)
381       Записывает в c->sp значение *valp
382     Иначе
383       Записывает в *valp значение c->sp
384     Возвращает 0
386   Ветка UNW_REG_IP
387     Если (write)
389       Записывает в c->ip значение *valp
390       Если (c->pi_valid && (*valp < c->pi.start_ip || *valp >= c->pi.end_ip))
391         Записывает в c->pi_valid значение 0
393     Записывает в loc значение c->loc[IA64_REG_IP]
394     Выходит из ближайшего цикла или switch — break;
398   Ветка UNW_IA64_GR + 4 ... UNW_IA64_GR + 7
399     Записывает в loc значение c->loc[IA64_REG_R4 + (reg - (UNW_IA64_GR + 4))]
400     Выходит из ближайшего цикла или switch — break;
402   Ветка UNW_IA64_NAT + 4 ... UNW_IA64_NAT + 7
403     Записывает в loc значение c->loc[IA64_REG_NAT4 + (reg - (UNW_IA64_NAT + 4))]
404     Записывает в reg_loc значение c->loc[IA64_REG_R4 + (reg - (UNW_IA64_NAT + 4))]
405     Записывает в nat_bitnr значение c->nat_bitnr[reg - (UNW_IA64_NAT + 4)]
406     Возвращает access_nat (c, loc, reg_loc, nat_bitnr, valp, write)
408   Ветка UNW_IA64_AR_BSP
408     Записывает в loc значение c->loc[IA64_REG_BSP]
408     Выходит из ближайшего цикла или switch — break;
409   Ветка UNW_IA64_AR_BSPSTORE
409     Записывает в loc значение c->loc[IA64_REG_BSPSTORE]
409     Выходит из ближайшего цикла или switch — break;
410   Ветка UNW_IA64_AR_PFS
410     Записывает в loc значение c->loc[IA64_REG_PFS]
410     Выходит из ближайшего цикла или switch — break;
411   Ветка UNW_IA64_AR_RNAT
411     Записывает в loc значение c->loc[IA64_REG_RNAT]
411     Выходит из ближайшего цикла или switch — break;
412   Ветка UNW_IA64_AR_UNAT
412     Записывает в loc значение c->loc[IA64_REG_UNAT]
412     Выходит из ближайшего цикла или switch — break;
413   Ветка UNW_IA64_AR_LC
413     Записывает в loc значение c->loc[IA64_REG_LC]
413     Выходит из ближайшего цикла или switch — break;
414   Ветка UNW_IA64_AR_FPSR
414     Записывает в loc значение c->loc[IA64_REG_FPSR]
414     Выходит из ближайшего цикла или switch — break;
415   Ветка UNW_IA64_BR + 1
415     Записывает в loc значение c->loc[IA64_REG_B1]
415     Выходит из ближайшего цикла или switch — break;
416   Ветка UNW_IA64_BR + 2
416     Записывает в loc значение c->loc[IA64_REG_B2]
416     Выходит из ближайшего цикла или switch — break;
417   Ветка UNW_IA64_BR + 3
417     Записывает в loc значение c->loc[IA64_REG_B3]
417     Выходит из ближайшего цикла или switch — break;
418   Ветка UNW_IA64_BR + 4
418     Записывает в loc значение c->loc[IA64_REG_B4]
418     Выходит из ближайшего цикла или switch — break;
419   Ветка UNW_IA64_BR + 5
419     Записывает в loc значение c->loc[IA64_REG_B5]
419     Выходит из ближайшего цикла или switch — break;
421   Ветка UNW_IA64_CFM
422     Если (write)
423       Записывает в c->cfm значение *valp
424     Записывает в loc значение c->cfm_loc
425     Выходит из ближайшего цикла или switch — break;
427   Ветка UNW_IA64_PR
432     Если (write)
434       Записывает в c->pr значение *valp
435       Возвращает ia64_put (c, c->loc[IA64_REG_PR], *valp)
437     Иначе
438       Возвращает ia64_get (c, c->loc[IA64_REG_PR], valp)
440   Ветка UNW_IA64_GR + 32 ... UNW_IA64_GR + 127
441     Записывает в reg значение rotate_gr (c, reg - UNW_IA64_GR)
442     Если (reg < 0)
443       Возвращает -UNW_EBADREG
444     Записывает в ret значение ia64_get_stacked (c, reg, &loc, NULL)
445     Если (ret < 0)
446       Возвращает ret
447     Выходит из ближайшего цикла или switch — break;
449   Ветка UNW_IA64_NAT + 32 ... UNW_IA64_NAT + 127
450     Записывает в reg значение rotate_gr (c, reg - UNW_IA64_NAT)
451     Если (reg < 0)
452       Возвращает -UNW_EBADREG
453     Записывает в ret значение ia64_get_stacked (c, reg, &loc, &nat_loc)
454     Если (ret < 0)
455       Возвращает ret
456     Вызывает assert (!IA64_IS_REG_LOC (loc))
457     Записывает в mask значение (unw_word_t) 1 << rse_slot_num (IA64_GET_ADDR (loc))
458     Возвращает update_nat (c, nat_loc, mask, valp, write)
460   Ветка UNW_IA64_AR_EC
461     Если ((ret = ia64_get (c, c->ec_loc, &val)) < 0)
462       Возвращает ret
464     Если (write)
466       Записывает в val значение ((val & ~((unw_word_t) 0x3f << 52)) | ((*valp & 0x3f) << 52))
467       Возвращает ia64_put (c, c->ec_loc, val)
469     Иначе
471       Записывает в *valp значение (val >> 52) & 0x3f
472       Возвращает 0
477   Ветка UNW_IA64_GR + 0
478     Если (write)
479       Возвращает -UNW_EREADONLYREG
480     Записывает в *valp значение 0
481     Возвращает 0
483   Ветка UNW_IA64_NAT + 0
484     Если (write)
485       Возвращает -UNW_EREADONLYREG
486     Записывает в *valp значение 0
487     Возвращает 0
489   Ветка UNW_IA64_NAT + 1
490   Ветка UNW_IA64_NAT + 2 ... UNW_IA64_NAT + 3
491   Ветка UNW_IA64_NAT + 8 ... UNW_IA64_NAT + 31
492     Записывает в loc значение ia64_scratch_loc (c, reg, &nat_bitnr)
493     Если (IA64_IS_NULL_LOC (loc) && reg == UNW_IA64_NAT + 1)
496       Если (write)
497         Возвращает -UNW_EREADONLYREG
498       Записывает в *valp значение 0
499       Возвращает 0
501     Если (!(IA64_IS_REG_LOC (loc) || IA64_IS_UC_LOC (loc) || IA64_IS_FP_LOC (loc)))
504       Возвращает update_nat(c, loc, (unw_word_t) 1 << nat_bitnr, valp, write)
505     Выходит из ближайшего цикла или switch — break;
507   Ветка UNW_IA64_GR + 15 ... UNW_IA64_GR + 18
508     Записывает в mask значение 1 << (reg - (UNW_IA64_GR + 15))
509     Если (write)
511       Записывает в c->eh_args[reg - (UNW_IA64_GR + 15)] значение *valp
512       Обновляет c->eh_valid_mask операцией |= с mask
513       Возвращает 0
515     Иначе
515       Если ((c->eh_valid_mask & mask) != 0)
517         Записывает в *valp значение c->eh_args[reg - (UNW_IA64_GR + 15)]
518         Возвращает 0
520       Иначе
521         Записывает в loc значение ia64_scratch_loc (c, reg, NULL)
522     Выходит из ближайшего цикла или switch — break;
524   Ветка UNW_IA64_GR + 1
525   Ветка UNW_IA64_GR + 2 ... UNW_IA64_GR + 3
526   Ветка UNW_IA64_GR + 8 ... UNW_IA64_GR + 14
527   Ветка UNW_IA64_GR + 19 ... UNW_IA64_GR + 31
528   Ветка UNW_IA64_BR + 0
529   Ветка UNW_IA64_BR + 6
530   Ветка UNW_IA64_BR + 7
531   Ветка UNW_IA64_AR_RSC
532   Ветка UNW_IA64_AR_CSD
533   Ветка UNW_IA64_AR_SSD
534   Ветка UNW_IA64_AR_CCV
535     Записывает в loc значение ia64_scratch_loc (c, reg, NULL)
536     Если (IA64_IS_NULL_LOC (loc) && reg == UNW_IA64_GR + 1)
539       Если (write)
540         Возвращает -UNW_EREADONLYREG
543       Если ((ret = ia64_make_proc_info (c)) < 0)
544         Возвращает ret
545       Записывает в *valp значение c->pi.gp
546       Возвращает 0
548     Выходит из ближайшего цикла или switch — break;
550   Ветка default
551     Вызывает Debug (1, "bad register number %d\n", reg)
552     Возвращает -UNW_EBADREG
555 Если (write)
556   Возвращает ia64_put (c, loc, *valp)
557 Иначе
558   Возвращает ia64_get (c, loc, valp)
```

<a id="sym-1608204"></a>

## tdep_access_fpreg

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gregs.c, строка 562 · function

```
HIDDEN int tdep_access_fpreg(struct cursor * c,int reg,unw_fpreg_t * valp,int write)
```

AST с фрагментами · строки 562–612

```
565 Объявляет — ia64_loc_t loc;
567 Выбор ветви — switch (reg)
569   Ветка UNW_IA64_FR + 0
570     Если (write)
571       Возвращает -UNW_EREADONLYREG
572     Записывает в *valp значение unw.read_only.f0
573     Возвращает 0
575   Ветка UNW_IA64_FR + 1
576     Если (write)
577       Возвращает -UNW_EREADONLYREG
579     Если (ia64_is_big_endian (c))
580       Записывает в *valp значение unw.read_only.f1_be
581     Иначе
582       Записывает в *valp значение unw.read_only.f1_le
583     Возвращает 0
585   Ветка UNW_IA64_FR + 2
585     Записывает в loc значение c->loc[IA64_REG_F2]
585     Выходит из ближайшего цикла или switch — break;
586   Ветка UNW_IA64_FR + 3
586     Записывает в loc значение c->loc[IA64_REG_F3]
586     Выходит из ближайшего цикла или switch — break;
587   Ветка UNW_IA64_FR + 4
587     Записывает в loc значение c->loc[IA64_REG_F4]
587     Выходит из ближайшего цикла или switch — break;
588   Ветка UNW_IA64_FR + 5
588     Записывает в loc значение c->loc[IA64_REG_F5]
588     Выходит из ближайшего цикла или switch — break;
590   Ветка UNW_IA64_FR + 16 ... UNW_IA64_FR + 31
591     Записывает в loc значение c->loc[IA64_REG_F16 + (reg - (UNW_IA64_FR + 16))]
592     Выходит из ближайшего цикла или switch — break;
594   Ветка UNW_IA64_FR + 6 ... UNW_IA64_FR + 15
595     Записывает в loc значение ia64_scratch_loc (c, reg, NULL)
596     Выходит из ближайшего цикла или switch — break;
598   Ветка UNW_IA64_FR + 32 ... UNW_IA64_FR + 127
599     Записывает в reg значение rotate_fr (c, reg - UNW_IA64_FR) + UNW_IA64_FR
600     Записывает в loc значение ia64_scratch_loc (c, reg, NULL)
601     Выходит из ближайшего цикла или switch — break;
603   Ветка default
604     Вызывает Debug (1, "bad register number %d\n", reg)
605     Возвращает -UNW_EBADREG
608 Если (write)
609   Возвращает ia64_putfp (c, loc, *valp)
610 Иначе
611   Возвращает ia64_getfp (c, loc, valp)
```

<a id="sym-1608205"></a>

## local_resume

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gresume.c, строка 34 · function

```
int local_resume(unw_addr_space_t as,unw_cursor_t * cursor,void * arg)
```

AST · строки 34–164

```
36 Ветка препроцессора — #if defined(__linux__)
37   Объявляет — unw_word_t dirty_partition[2048];
38   Объявляет — unw_word_t val, sol, sof, pri_unat, n, pfs, bspstore, dirty_rnat;
39   Объявляет — struct cursor *c = (struct cursor *) cursor;
40   Объявляет — struct { unw_word_t r1; unw_word_t r4; unw_word_t r5; unw_word_t r6; unw_word_t r7; unw_word_t r15; unw_word_t r16; unw_word_t r17; unw_word_t r18; } extra;
53   Объявляет — int ret, dirty_size;
54   Операция — # define GET_NAT(n) \ do \ { \ ret = tdep_access_reg (c, UNW_IA64_NAT + (n), &val, 0); \ if (ret < 0) \ return ret; \ if (val) \ pri_unat |= (unw_word_t) 1 << n; \ } \ while (0)
66   Если ((ret = ia64_make_proc_info (c)) < 0)
67     Возвращает ret
71   Если ((ret = ia64_get (c, c->loc[IA64_REG_R4], &extra.r4)) < 0 || (ret = ia64_get (c, c->loc[IA64_REG_R5], &extra.r5)) < 0 || (ret = ia64_get (c, c->loc[IA64_REG_R6], &extra.r6)) < 0 || (ret = ia64_get (c, c->loc[IA64_REG_R7], &extra.r7)) < 0)
75     Возвращает ret
78   Записывает в pri_unat значение 0
79   Вызывает GET_NAT (4)
79   Вызывает GET_NAT(5)
80   Вызывает GET_NAT (6)
80   Вызывает GET_NAT(7)
81   Записывает в n значение (((uintptr_t) &extra.r4) / 8 - 4) % 64
82   Записывает в pri_unat значение (pri_unat << n) | (pri_unat >> (64 - n))
84   Если (unlikely (c->sigcontext_addr))
86     Объявляет — struct sigcontext *sc = (struct sigcontext *) c->sigcontext_addr;
87     Операция — # define PR_SCRATCH 0xffc0 /* p6-p15 are scratch */
88     Операция — # define PR_PRESERVED (~(PR_SCRATCH | 1))
105     Записывает в sc->sc_gr[12] значение c->psp
106     Записывает в c->psp значение c->sigcontext_addr - c->sigcontext_off
108     Записывает в sof значение (c->cfm & 0x7f)
109     Если ((dirty_size = rbs_cover_and_flush (c, sof, dirty_partition, &dirty_rnat, &bspstore)) < 0)
111       Возвращает dirty_size
116     Обновляет sc->sc_flags операцией &= с ~IA64_SC_FLAG_IN_SYSCALL
117     Записывает в sc->sc_ip значение c->ip
118     Записывает в sc->sc_cfm значение c->cfm & (((unw_word_t) 1 << 38) - 1)
119     Записывает в sc->sc_pr значение (c->pr & ~PR_SCRATCH) | (sc->sc_pr & ~PR_PRESERVED)
120     Если ((ret = ia64_get (c, c->loc[IA64_REG_PFS], &sc->sc_ar_pfs)) < 0 || (ret = ia64_get (c, c->loc[IA64_REG_FPSR], &sc->sc_ar_fpsr)) < 0 || (ret = ia64_get (c, c->loc[IA64_REG_UNAT], &sc->sc_ar_unat)) < 0)
123       Возвращает ret
125     Записывает в sc->sc_gr[1] значение c->pi.gp
126     Если (c->eh_valid_mask & 0x1)
126       Записывает в sc->sc_gr[15] значение c->eh_args[0]
127     Если (c->eh_valid_mask & 0x2)
127       Записывает в sc->sc_gr[16] значение c->eh_args[1]
128     Если (c->eh_valid_mask & 0x4)
128       Записывает в sc->sc_gr[17] значение c->eh_args[2]
129     Если (c->eh_valid_mask & 0x8)
129       Записывает в sc->sc_gr[18] значение c->eh_args[3]
130     Вызывает Debug (9, "sc: r15=%lx,r16=%lx,r17=%lx,r18=%lx\n", (long) sc->sc_gr[15], (long) sc->sc_gr[16], (long) sc->sc_gr[17], (long) sc->sc_gr[18])
134   Иначе
138     Если ((ret = ia64_get (c, c->loc[IA64_REG_PFS], &pfs)) < 0)
139       Возвращает ret
140     Записывает в sol значение (pfs >> 7) & 0x7f
141     Если ((dirty_size = rbs_cover_and_flush (c, sol, dirty_partition, &dirty_rnat, &bspstore)) < 0)
143       Возвращает dirty_size
145     Записывает в extra.r1 значение c->pi.gp
146     Записывает в extra.r15 значение c->eh_args[0]
147     Записывает в extra.r16 значение c->eh_args[1]
148     Записывает в extra.r17 значение c->eh_args[2]
149     Записывает в extra.r18 значение c->eh_args[3]
150     Вызывает Debug (9, "extra: r15=%lx,r16=%lx,r17=%lx,r18=%lx\n", (long) extra.r15, (long) extra.r16, (long) extra.r17, (long) extra.r18)
154   Вызывает Debug (8, "resuming at ip=%lx\n", (long) c->ip)
155   Вызывает ia64_install_cursor (c, pri_unat, (unw_word_t *) &extra, bspstore, dirty_size, dirty_partition + dirty_size/8, dirty_rnat)
158   Ветка препроцессора — #elif defined(__hpux)
159     Объявляет — struct cursor *c = (struct cursor *) cursor;
161     Вызывает setcontext (c->as_arg)
163 Возвращает -UNW_EINVAL
```

<a id="sym-1608206"></a>

## ia64_local_resume

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gresume.c, строка 167 · function

```
HIDDEN int ia64_local_resume(unw_addr_space_t as,unw_cursor_t * cursor,void * arg)
```

AST · строки 167–170

```
169 Возвращает local_resume (as, cursor, arg)
```

<a id="sym-1608207"></a>

## remote_install_cursor

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gresume.c, строка 177 · function

```
int remote_install_cursor(struct cursor * c)
```

AST с фрагментами · строки 177–258

```
179 Объявляет — int (*access_reg) (unw_addr_space_t, unw_regnum_t, unw_word_t *, int write, void *);
181 Объявляет — int (*access_fpreg) (unw_addr_space_t, unw_regnum_t, unw_fpreg_t *, int write, void *);
183 Объявляет — unw_fpreg_t fpval;
184 Объявляет — unw_word_t val;
185 Объявляет — int reg;
187 Ветка препроцессора — #if defined(__linux__) && !defined(UNW_REMOTE_ONLY)
188   Если (c->as == unw_local_addr_space)
195     Операция — # define MEMIFY(preg, reg) \ do { \ if (IA64_IS_REG_LOC (c->loc[(preg)])) \ c->loc[(preg)] = IA64_LOC_ADDR ((unw_word_t) \ tdep_uc_addr(c->as_arg, (reg), \ NULL), 0); \ } while (0)
202     Вызывает MEMIFY (IA64_REG_PR, UNW_IA64_PR)
203     Вызывает MEMIFY (IA64_REG_PFS, UNW_IA64_AR_PFS)
204     Вызывает MEMIFY (IA64_REG_RNAT, UNW_IA64_AR_RNAT)
205     Вызывает MEMIFY (IA64_REG_UNAT, UNW_IA64_AR_UNAT)
206     Вызывает MEMIFY (IA64_REG_LC, UNW_IA64_AR_LC)
207     Вызывает MEMIFY (IA64_REG_FPSR, UNW_IA64_AR_FPSR)
208     Вызывает MEMIFY (IA64_REG_IP, UNW_IA64_BR + 0)
209     Вызывает MEMIFY (IA64_REG_B1, UNW_IA64_BR + 1)
210     Вызывает MEMIFY (IA64_REG_B2, UNW_IA64_BR + 2)
211     Вызывает MEMIFY (IA64_REG_B3, UNW_IA64_BR + 3)
212     Вызывает MEMIFY (IA64_REG_B4, UNW_IA64_BR + 4)
213     Вызывает MEMIFY (IA64_REG_B5, UNW_IA64_BR + 5)
214     Вызывает MEMIFY (IA64_REG_F2, UNW_IA64_FR + 2)
215     Вызывает MEMIFY (IA64_REG_F3, UNW_IA64_FR + 3)
216     Вызывает MEMIFY (IA64_REG_F4, UNW_IA64_FR + 4)
217     Вызывает MEMIFY (IA64_REG_F5, UNW_IA64_FR + 5)
218     Вызывает MEMIFY (IA64_REG_F16, UNW_IA64_FR + 16)
219     Вызывает MEMIFY (IA64_REG_F17, UNW_IA64_FR + 17)
220     Вызывает MEMIFY (IA64_REG_F18, UNW_IA64_FR + 18)
221     Вызывает MEMIFY (IA64_REG_F19, UNW_IA64_FR + 19)
222     Вызывает MEMIFY (IA64_REG_F20, UNW_IA64_FR + 20)
223     Вызывает MEMIFY (IA64_REG_F21, UNW_IA64_FR + 21)
224     Вызывает MEMIFY (IA64_REG_F22, UNW_IA64_FR + 22)
225     Вызывает MEMIFY (IA64_REG_F23, UNW_IA64_FR + 23)
226     Вызывает MEMIFY (IA64_REG_F24, UNW_IA64_FR + 24)
227     Вызывает MEMIFY (IA64_REG_F25, UNW_IA64_FR + 25)
228     Вызывает MEMIFY (IA64_REG_F26, UNW_IA64_FR + 26)
229     Вызывает MEMIFY (IA64_REG_F27, UNW_IA64_FR + 27)
230     Вызывает MEMIFY (IA64_REG_F28, UNW_IA64_FR + 28)
231     Вызывает MEMIFY (IA64_REG_F29, UNW_IA64_FR + 29)
232     Вызывает MEMIFY (IA64_REG_F30, UNW_IA64_FR + 30)
233     Вызывает MEMIFY (IA64_REG_F31, UNW_IA64_FR + 31)
235   Фрагмент с неоднозначным синтаксисом — else
238 Записывает в access_reg значение c->as->acc.access_reg
239 Записывает в access_fpreg значение c->as->acc.access_fpreg
241 Вызывает Debug (8, "copying out cursor state\n")
243 Цикл — for (reg = 0; reg <= UNW_REG_LAST; ++reg)
245   Если (unw_is_fpreg (reg))
247     Если (tdep_access_fpreg (c, reg, &fpval, 0) >= 0)
248       Вызывает (*access_fpreg) (c->as, reg, &fpval, 1, c->as_arg)
250   Иначе
252     Если (tdep_access_reg (c, reg, &val, 0) >= 0)
253       Вызывает (*access_reg) (c->as, reg, &val, 1, c->as_arg)
257 Возвращает (*c->as->acc.resume) (c->as, (unw_cursor_t *) c, c->as_arg)
```

<a id="sym-1608208"></a>

## unw_resume

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gresume.c, строка 263 · function

```
int unw_resume(unw_cursor_t * cursor)
```

AST · строки 263–274

```
265 Объявляет — struct cursor *c = (struct cursor *) cursor;
267 Вызывает Debug (1, "(cursor=%p, ip=0x%016lx)\n", c, (unsigned long) c->ip)
269 Ветка препроцессора — #ifdef UNW_LOCAL_ONLY
270   Возвращает local_resume (c->as, cursor, c->as_arg)
271   Ветка препроцессора — #else
272     Возвращает remote_install_cursor (c)
```

<a id="sym-1608209"></a>

## hash

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gscript.c, строка 57 · function

```
unw_hash_index_t CONST_ATTR hash(unw_word_t ip)
```

AST · строки 57–63

```
60 Операция — # define magic ((unw_word_t) 0x9e3779b97f4a7c16ULL)
62 Возвращает (ip >> 4) * magic >> (64 - IA64_LOG_UNW_HASH_SIZE)
```

<a id="sym-1608210"></a>

## cache_match

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gscript.c, строка 66 · function

```
long cache_match(struct ia64_script * script,unw_word_t ip,unw_word_t pr)
```

AST · строки 66–71

```
68 Если (ip == script->ip && ((pr ^ script->pr_val) & script->pr_mask) == 0)
69   Возвращает 1
70 Возвращает 0
```

<a id="sym-1608211"></a>

## flush_script_cache

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gscript.c, строка 74 · function

```
void flush_script_cache(struct ia64_script_cache * cache)
```

AST · строки 74–90

```
76 Объявляет — int i;
78 Записывает в cache->lru_head значение IA64_UNW_CACHE_SIZE - 1
79 Записывает в cache->lru_tail значение 0
81 Цикл — for (i = 0; i < IA64_UNW_CACHE_SIZE; ++i)
83   Если (i > 0)
84     Записывает в cache->buckets[i].lru_chain значение (i - 1)
85   Записывает в cache->buckets[i].coll_chain значение -1
86   Записывает в cache->buckets[i].ip значение 0
88 Цикл — for (i = 0; i<IA64_UNW_HASH_SIZE; ++i)
89   Записывает в cache->hash[i] значение -1
```

<a id="sym-1608212"></a>

## get_script_cache

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gscript.c, строка 93 · function

```
struct:ia64_script_cache * get_script_cache(unw_addr_space_t as,intrmask_t * saved_maskp)
```

AST с фрагментами · строки 93–115

```
95 Объявляет — struct ia64_script_cache *cache = &as->global_cache;
96 Объявляет — unw_caching_policy_t caching = as->caching_policy;
98 Если (caching == UNW_CACHE_NONE)
99   Возвращает NULL
101 Ветка препроцессора — # if defined(HAVE___CACHE_PER_THREAD) && HAVE___CACHE_PER_THREAD
102   Если (as->caching_policy == UNW_CACHE_PER_THREAD)
103     Записывает в cache значение &ia64_per_thread_cache
104   Фрагмент с неоднозначным синтаксисом — else
106 Если (atomic_flag_test_and_set(&cache->busy))
107   Возвращает NULL
109 Если (atomic_load (&as->cache_generation) != atomic_load (&cache->generation))
111   Вызывает flush_script_cache (cache)
112   Вызывает atomic_store(&cache->generation, atomic_load (&as->cache_generation))
114 Возвращает cache
```

<a id="sym-1608213"></a>

## put_script_cache

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gscript.c, строка 118 · function

```
void put_script_cache(unw_addr_space_t as,struct ia64_script_cache * cache,intrmask_t * saved_maskp)
```

AST · строки 118–125

```
121 Вызывает assert (as->caching_policy != UNW_CACHE_NONE)
123 Вызывает Debug (16, "unmasking signals/interrupts and releasing lock\n")
124 Вызывает atomic_flag_clear(&cache->busy)
```

<a id="sym-1608214"></a>

## script_lookup

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gscript.c, строка 128 · function

```
struct:ia64_script * script_lookup(struct ia64_script_cache * cache,struct cursor * c)
```

AST · строки 128–158

```
130 Объявляет — struct ia64_script *script = cache->buckets + c->hint;
131 Объявляет — unsigned short index;
132 Объявляет — unw_word_t ip, pr;
134 Записывает в ip значение c->ip
135 Записывает в pr значение c->pr
137 Если (cache_match (script, ip, pr))
138   Возвращает script
140 Записывает в index значение cache->hash[hash (ip)]
141 Если (index >= IA64_UNW_CACHE_SIZE)
142   Возвращает 0
144 Записывает в script значение cache->buckets + index
145 Цикл с условием — while (1)
147   Если (cache_match (script, ip, pr))
150     Записывает в c->hint значение cache->buckets[c->prev_script].hint = (script - cache->buckets)
152     Возвращает script
154   Если (script->coll_chain >= IA64_UNW_HASH_SIZE)
155     Возвращает 0
156   Записывает в script значение cache->buckets + script->coll_chain
```

<a id="sym-1608215"></a>

## script_init

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gscript.c, строка 161 · function

```
void script_init(struct ia64_script * script,unw_word_t ip)
```

AST · строки 161–167

```
163 Записывает в script->ip значение ip
164 Записывает в script->hint значение 0
165 Записывает в script->count значение 0
166 Записывает в script->abi_marker значение 0
```

<a id="sym-1608216"></a>

## script_new

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gscript.c, строка 170 · function

```
struct:ia64_script * script_new(struct ia64_script_cache * cache,unw_word_t ip)
```

AST · строки 170–216

```
172 Объявляет — struct ia64_script *script, *prev, *tmp;
173 Объявляет — unw_hash_index_t index;
174 Объявляет — unsigned short head;
176 Записывает в head значение cache->lru_head
177 Записывает в script значение cache->buckets + head
178 Записывает в cache->lru_head значение script->lru_chain
181 Записывает в cache->buckets[cache->lru_tail].lru_chain значение head
182 Записывает в cache->lru_tail значение head
185 Если (script->ip)
187   Записывает в index значение hash (script->ip)
188   Записывает в tmp значение cache->buckets + cache->hash[index]
189   Записывает в prev значение 0
190   Цикл с условием — while (1)
192     Если (tmp == script)
194       Если (prev)
195         Записывает в prev->coll_chain значение tmp->coll_chain
196       Иначе
197         Записывает в cache->hash[index] значение tmp->coll_chain
198       Выходит из ближайшего цикла или switch — break;
200     Иначе
201       Записывает в prev значение tmp
202     Если (tmp->coll_chain >= IA64_UNW_CACHE_SIZE)
204       Выходит из ближайшего цикла или switch — break;
205     Записывает в tmp значение cache->buckets + tmp->coll_chain
210 Записывает в index значение hash (ip)
211 Записывает в script->coll_chain значение cache->hash[index]
212 Записывает в cache->hash[index] значение script - cache->buckets
214 Вызывает script_init (script, ip)
215 Возвращает script
```

<a id="sym-1608217"></a>

## script_finalize

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gscript.c, строка 219 · function

```
void script_finalize(struct ia64_script * script,struct cursor * c,struct ia64_state_record * sr)
```

AST · строки 219–225

```
222 Записывает в script->pr_mask значение sr->pr_mask
223 Записывает в script->pr_val значение sr->pr_val
224 Записывает в script->pi значение c->pi
```

<a id="sym-1608218"></a>

## script_emit

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gscript.c, строка 228 · function

```
void script_emit(struct ia64_script * script,struct ia64_script_insn insn)
```

AST · строки 228–237

```
230 Если (script->count >= IA64_MAX_SCRIPT_LEN)
232   Вызывает Dprintf ("%s: script exceeds maximum size of %u instructions!\n", __FUNCTION__, IA64_MAX_SCRIPT_LEN)
234   Завершает вызов без значения
236 Записывает в script->insn[script->count++] значение insn
```

<a id="sym-1608219"></a>

## compile_reg

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gscript.c, строка 240 · function

```
void compile_reg(struct ia64_state_record * sr,int i,struct ia64_reg_info * r,struct ia64_script * script)
```

AST · строки 240–361

```
243 Объявляет — enum ia64_script_insn_opcode opc;
244 Объявляет — unsigned long val, rval;
245 Объявляет — struct ia64_script_insn insn;
246 Объявляет — long is_preserved_gr;
248 Если (r->where == IA64_WHERE_NONE || r->when >= sr->when_target)
249   Завершает вызов без значения
251 Записывает в opc значение IA64_INSN_MOVE
252 Записывает в val значение rval = r->val
253 Записывает в is_preserved_gr значение (i >= IA64_REG_R4 && i <= IA64_REG_R7)
255 Если (r->where == IA64_WHERE_GR)
258   Если (rval >= 32)
261     Если (is_preserved_gr)
262       Записывает в opc значение IA64_INSN_MOVE_STACKED_NAT
263     Иначе
264       Записывает в opc значение IA64_INSN_MOVE_STACKED
265     Записывает в val значение rval
267   Иначе
267     Если (rval >= 4 && rval <= 7)
270       Записывает в val значение IA64_REG_R4 + (rval - 4)
271       Если (is_preserved_gr)
272         Записывает в opc значение IA64_INSN_MOVE_NAT
274     Иначе
277       Если (is_preserved_gr)
278         Записывает в opc значение IA64_INSN_MOVE_SCRATCH_NAT
279       Иначе
280         Записывает в opc значение IA64_INSN_MOVE_SCRATCH
281       Записывает в val значение UNW_IA64_GR + rval
284 Иначе
286   Выбор ветви — switch (r->where)
288     Ветка IA64_WHERE_FR
293       Если (rval >= 2 && rval <= 5)
294         Записывает в val значение IA64_REG_F2 + (rval - 2)
295       Иначе
295         Если (rval >= 16 && rval <= 31)
296           Записывает в val значение IA64_REG_F16 + (rval - 16)
297         Иначе
299           Записывает в opc значение IA64_INSN_MOVE_SCRATCH
300           Записывает в val значение UNW_IA64_FR + rval
302       Выходит из ближайшего цикла или switch — break;
304     Ветка IA64_WHERE_BR
305       Если (rval >= 1 && rval <= 5)
307         Записывает в val значение IA64_REG_B1 + (rval - 1)
308         Если (is_preserved_gr)
309           Записывает в opc значение IA64_INSN_MOVE_NO_NAT
311       Иначе
313         Записывает в opc значение IA64_INSN_MOVE_SCRATCH
314         Если (is_preserved_gr)
315           Записывает в opc значение IA64_INSN_MOVE_SCRATCH_NO_NAT
316         Записывает в val значение UNW_IA64_BR + rval
318       Выходит из ближайшего цикла или switch — break;
320     Ветка IA64_WHERE_SPREL
321       Если (is_preserved_gr)
322         Записывает в opc значение IA64_INSN_ADD_SP_NAT
323       Иначе
325         Записывает в opc значение IA64_INSN_ADD_SP
326         Если (i >= IA64_REG_F2 && i <= IA64_REG_F31)
327           Обновляет val операцией |= с IA64_LOC_TYPE_FP
329       Выходит из ближайшего цикла или switch — break;
331     Ветка IA64_WHERE_PSPREL
332       Если (is_preserved_gr)
333         Записывает в opc значение IA64_INSN_ADD_PSP_NAT
334       Иначе
336         Записывает в opc значение IA64_INSN_ADD_PSP
337         Если (i >= IA64_REG_F2 && i <= IA64_REG_F31)
338           Обновляет val операцией |= с IA64_LOC_TYPE_FP
340       Выходит из ближайшего цикла или switch — break;
342     Ветка default
343       Вызывает Dprintf ("%s: register %u has unexpected `where' value of %u\n", __FUNCTION__, i, r->where)
345       Выходит из ближайшего цикла или switch — break;
348 Записывает в insn.opc значение opc
349 Записывает в insn.dst значение i
350 Записывает в insn.val значение val
351 Вызывает script_emit (script, insn)
353 Если (i == IA64_REG_PSP)
358   Записывает в insn.opc значение IA64_INSN_LOAD_PSP
359   Вызывает script_emit (script, insn)
```

<a id="sym-1608220"></a>

## sort_regs

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gscript.c, строка 370 · function

```
int sort_regs(struct ia64_state_record * sr,int regorder[])
```

AST · строки 370–408

```
372 Объявляет — int r, i, j, max, max_reg, max_when, num_regs = 0;
374 Вызывает assert (IA64_REG_BSP == 3)
376 Цикл — for (r = IA64_REG_BSP; r < IA64_NUM_PREGS; ++r)
378   Если (sr->curr.reg[r].where == IA64_WHERE_NONE || sr->curr.reg[r].when >= sr->when_target)
380     Переходит к следующей итерации — continue;
382   Записывает в regorder[num_regs++] значение r
389 Цикл — for (i = max = 0; i < num_regs - 1; ++i)
391   Записывает в max_reg значение regorder[max]
392   Записывает в max_when значение sr->curr.reg[max_reg].when
394   Цикл — for (j = i + 1; j < num_regs; ++j)
395     Если (sr->curr.reg[regorder[j]].when > max_when)
397       Записывает в max значение j
398       Записывает в max_reg значение regorder[j]
399       Записывает в max_when значение sr->curr.reg[max_reg].when
401   Если (i != max)
403     Записывает в regorder[max] значение regorder[i]
404     Записывает в regorder[i] значение max_reg
407 Возвращает num_regs
```

<a id="sym-1608221"></a>

## build_script

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gscript.c, строка 414 · function

```
int build_script(struct cursor * c,struct ia64_script * script)
```

AST · строки 414–476

```
416 Объявляет — int num_regs, i, ret, regorder[IA64_NUM_PREGS - 3];
417 Объявляет — struct ia64_reg_info *pri_unat;
418 Объявляет — struct ia64_state_record sr;
419 Объявляет — struct ia64_script_insn insn;
421 Записывает в ret значение ia64_create_state_record (c, &sr)
422 Если (ret < 0)
423   Возвращает ret
430 Если (sr.when_target > sr.curr.reg[IA64_REG_PSP].when && (sr.curr.reg[IA64_REG_PSP].where == IA64_WHERE_NONE) && sr.curr.reg[IA64_REG_PSP].val != 0)
435   Записывает в insn.opc значение IA64_INSN_INC_PSP
436   Записывает в insn.val значение sr.curr.reg[IA64_REG_PSP].val
437   Вызывает script_emit (script, insn)
439 Иначе
440   Вызывает compile_reg (&sr, IA64_REG_PSP, sr.curr.reg + IA64_REG_PSP, script)
444 Если (sr.when_target >= sr.curr.reg[IA64_REG_PRI_UNAT_GR].when || sr.when_target >= sr.curr.reg[IA64_REG_PRI_UNAT_MEM].when)
447   Если (sr.when_target < sr.curr.reg[IA64_REG_PRI_UNAT_GR].when)
449     Записывает в pri_unat значение sr.curr.reg + IA64_REG_PRI_UNAT_MEM
450   Иначе
450     Если (sr.when_target < sr.curr.reg[IA64_REG_PRI_UNAT_MEM].when)
452       Записывает в pri_unat значение sr.curr.reg + IA64_REG_PRI_UNAT_GR
453     Иначе
453       Если (sr.curr.reg[IA64_REG_PRI_UNAT_MEM].when > sr.curr.reg[IA64_REG_PRI_UNAT_GR].when)
456         Записывает в pri_unat значение sr.curr.reg + IA64_REG_PRI_UNAT_MEM
457       Иначе
459         Записывает в pri_unat значение sr.curr.reg + IA64_REG_PRI_UNAT_GR
462   Вызывает compile_reg (&sr, IA64_REG_PRI_UNAT_MEM, pri_unat, script)
467 Записывает в num_regs значение sort_regs (&sr, regorder)
468 Цикл — for (i = 0; i < num_regs; ++i)
469   Вызывает compile_reg (&sr, regorder[i], sr.curr.reg + regorder[i], script)
471 Записывает в script->abi_marker значение sr.abi_marker
472 Вызывает script_finalize (script, c, &sr)
474 Вызывает ia64_free_state_record (&sr)
475 Возвращает 0
```

<a id="sym-1608222"></a>

## set_nat_info

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gscript.c, строка 479 · function

```
void set_nat_info(struct cursor * c,unsigned long dst,ia64_loc_t nat_loc,uint8_t bitnr)
```

AST · строки 479–486

```
482 Вызывает assert (dst >= IA64_REG_R4 && dst <= IA64_REG_R7)
484 Записывает в c->loc[dst - IA64_REG_R4 + IA64_REG_NAT4] значение nat_loc
485 Записывает в c->nat_bitnr[dst - IA64_REG_R4] значение bitnr
```

<a id="sym-1608223"></a>

## run_script

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gscript.c, строка 493 · function

```
int run_script(struct ia64_script * script,struct cursor * c)
```

AST · строки 493–593

```
495 Объявляет — struct ia64_script_insn *ip, *limit, next_insn;
496 Объявляет — ia64_loc_t loc, nat_loc;
497 Объявляет — unsigned long opc, dst;
498 Объявляет — uint8_t nat_bitnr;
499 Объявляет — unw_word_t val;
500 Объявляет — int ret;
502 Записывает в c->pi значение script->pi
503 Записывает в ip значение script->insn
504 Записывает в limit значение script->insn + script->count
505 Записывает в next_insn значение *ip
506 Записывает в c->abi_marker значение script->abi_marker
508 Цикл с условием — while (ip++ < limit)
510   Записывает в opc значение next_insn.opc
511   Записывает в dst значение next_insn.dst
512   Записывает в val значение next_insn.val
513   Записывает в next_insn значение *ip
516   Если (likely (opc == IA64_INSN_MOVE_STACKED))
518     Если ((ret = ia64_get_stacked (c, val, &loc, NULL)) < 0)
519       Возвращает ret
521   Иначе
522     Выбор ветви — switch (opc)
524       Ветка IA64_INSN_INC_PSP
525         Обновляет c->psp операцией += с val
526         Переходит к следующей итерации — continue;
528       Ветка IA64_INSN_LOAD_PSP
529         Если ((ret = ia64_get (c, c->loc[IA64_REG_PSP], &c->psp)) < 0)
530           Возвращает ret
531         Переходит к следующей итерации — continue;
533       Ветка IA64_INSN_ADD_PSP
534         Записывает в loc значение IA64_LOC_ADDR (c->psp + val, (val & IA64_LOC_TYPE_FP))
535         Выходит из ближайшего цикла или switch — break;
537       Ветка IA64_INSN_ADD_SP
538         Записывает в loc значение IA64_LOC_ADDR (c->sp + val, (val & IA64_LOC_TYPE_FP))
539         Выходит из ближайшего цикла или switch — break;
541       Ветка IA64_INSN_MOVE_NO_NAT
542         Вызывает set_nat_info (c, dst, IA64_NULL_LOC, 0)
543       Ветка IA64_INSN_MOVE
544         Записывает в loc значение c->loc[val]
545         Выходит из ближайшего цикла или switch — break;
547       Ветка IA64_INSN_MOVE_SCRATCH_NO_NAT
548         Вызывает set_nat_info (c, dst, IA64_NULL_LOC, 0)
549       Ветка IA64_INSN_MOVE_SCRATCH
550         Записывает в loc значение ia64_scratch_loc (c, val, NULL)
551         Выходит из ближайшего цикла или switch — break;
553       Ветка IA64_INSN_ADD_PSP_NAT
554         Записывает в loc значение IA64_LOC_ADDR (c->psp + val, 0)
555         Вызывает assert (!IA64_IS_REG_LOC (loc))
556         Вызывает set_nat_info (c, dst, c->loc[IA64_REG_PRI_UNAT_MEM], ia64_unat_slot_num (IA64_GET_ADDR (loc)))
559         Выходит из ближайшего цикла или switch — break;
561       Ветка IA64_INSN_ADD_SP_NAT
562         Записывает в loc значение IA64_LOC_ADDR (c->sp + val, 0)
563         Вызывает assert (!IA64_IS_REG_LOC (loc))
564         Вызывает set_nat_info (c, dst, c->loc[IA64_REG_PRI_UNAT_MEM], ia64_unat_slot_num (IA64_GET_ADDR (loc)))
567         Выходит из ближайшего цикла или switch — break;
569       Ветка IA64_INSN_MOVE_NAT
570         Записывает в loc значение c->loc[val]
571         Вызывает set_nat_info (c, dst, c->loc[val - IA64_REG_R4 + IA64_REG_NAT4], c->nat_bitnr[val - IA64_REG_R4])
574         Выходит из ближайшего цикла или switch — break;
576       Ветка IA64_INSN_MOVE_STACKED_NAT
577         Если ((ret = ia64_get_stacked (c, val, &loc, &nat_loc)) < 0)
578           Возвращает ret
579         Вызывает assert (!IA64_IS_REG_LOC (loc))
580         Вызывает set_nat_info (c, dst, nat_loc, rse_slot_num (IA64_GET_ADDR (loc)))
581         Выходит из ближайшего цикла или switch — break;
583       Ветка IA64_INSN_MOVE_SCRATCH_NAT
584         Записывает в loc значение ia64_scratch_loc (c, val, NULL)
585         Записывает в nat_loc значение ia64_scratch_loc (c, val + (UNW_IA64_NAT - UNW_IA64_GR), &nat_bitnr)
587         Вызывает set_nat_info (c, dst, nat_loc, nat_bitnr)
588         Выходит из ближайшего цикла или switch — break;
590   Записывает в c->loc[dst] значение loc
592 Возвращает 0
```

<a id="sym-1608224"></a>

## uncached_find_save_locs

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gscript.c, строка 596 · function

```
int uncached_find_save_locs(struct cursor * c)
```

AST · строки 596–613

```
598 Объявляет — struct ia64_script script;
599 Объявляет — int ret = 0;
601 Если ((ret = ia64_fetch_proc_info (c, c->ip, 1)) < 0)
602   Возвращает ret
604 Вызывает script_init (&script, c->ip)
605 Если ((ret = build_script (c, &script)) < 0)
607   Если (ret != -UNW_ESTOPUNWIND)
608     Вызывает Dprintf ("%s: failed to build unwind script for ip %lx\n", __FUNCTION__, (long) c->ip)
610   Возвращает ret
612 Возвращает run_script (&script, c)
```

<a id="sym-1608225"></a>

## ia64_find_save_locs

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gscript.c, строка 616 · function

```
HIDDEN int ia64_find_save_locs(struct cursor * c)
```

AST · строки 616–676

```
618 Объявляет — struct ia64_script_cache *cache = NULL;
619 Объявляет — struct ia64_script *script = NULL;
620 Объявляет — intrmask_t saved_mask;
621 Объявляет — int ret = 0;
623 Если (c->as->caching_policy == UNW_CACHE_NONE)
624   Возвращает uncached_find_save_locs (c)
626 Записывает в cache значение get_script_cache (c->as, &saved_mask)
627 Если (!cache)
629   Вызывает Debug (1, "contention on script-cache; doing uncached lookup\n")
630   Возвращает uncached_find_save_locs (c)
633 Записывает в script значение script_lookup (cache, c)
634 Вызывает Debug (8, "ip %lx %s in script cache\n", (long) c->ip, script ? "hit" : "missed")
637 Если (!script || (script->count == 0 && !script->pi.unwind_info))
639   Если ((ret = ia64_fetch_proc_info (c, c->ip, 1)) < 0)
640     Переходит к метке — goto out;
643 Если (!script)
645   Записывает в script значение script_new (cache, c->ip)
646   Если (!script)
648     Вызывает Dprintf ("%s: failed to create unwind script\n", __FUNCTION__)
649     Записывает в ret значение -UNW_EUNSPEC
650     Переходит к метке — goto out;
653 Записывает в cache->buckets[c->prev_script].hint значение script - cache->buckets
655 Если (script->count == 0)
656   Записывает в ret значение build_script (c, script)
658 Вызывает assert (script->count > 0)
660 Записывает в c->hint значение script->hint
661 Записывает в c->prev_script значение script - cache->buckets
663 Если (ret < 0)
665   Если (ret != -UNW_ESTOPUNWIND)
666     Вызывает Dprintf ("%s: failed to locate/build unwind script for ip %lx\n", __FUNCTION__, (long) c->ip)
668   Переходит к метке — goto out;
671 Записывает в ret значение run_script (script, c)
673 Операция — out: put_script_cache (c->as, cache, &saved_mask);
675 Возвращает ret
```

<a id="sym-1608226"></a>

## ia64_validate_cache

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gscript.c, строка 679 · function

```
HIDDEN void ia64_validate_cache(unw_addr_space_t as,void * arg)
```

AST · строки 679–690

```
681 Ветка препроцессора — #ifndef UNW_REMOTE_ONLY
682   Если (as == unw_local_addr_space && ia64_local_validate_cache (as, arg) == 1)
683     Завершает вызов без значения
686 Ветка препроцессора — #ifndef UNW_LOCAL_ONLY
688   Вызывает unwi_dyn_validate_cache (as, arg)
```

<a id="sym-1608227"></a>

## ia64_cache_proc_info

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gscript.c, строка 693 · function

```
HIDDEN int ia64_cache_proc_info(struct cursor * c)
```

AST · строки 693–722

```
695 Объявляет — struct ia64_script_cache *cache;
696 Объявляет — struct ia64_script *script;
697 Объявляет — intrmask_t saved_mask;
698 Объявляет — int ret = 0;
700 Записывает в cache значение get_script_cache (c->as, &saved_mask)
701 Если (!cache)
702   Возвращает ret
705 Записывает в script значение script_lookup (cache, c)
706 Если (script)
707   Переходит к метке — goto out;
709 Записывает в script значение script_new (cache, c->ip)
710 Если (!script)
712   Вызывает Dprintf ("%s: failed to create unwind script\n", __FUNCTION__)
713   Записывает в ret значение -UNW_EUNSPEC
714   Переходит к метке — goto out;
717 Записывает в script->pi значение c->pi
719 Операция — out: put_script_cache (c->as, cache, &saved_mask);
721 Возвращает ret
```

<a id="sym-1608228"></a>

## ia64_get_cached_proc_info

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gscript.c, строка 725 · function

```
HIDDEN int ia64_get_cached_proc_info(struct cursor * c)
```

AST · строки 725–741

```
727 Объявляет — struct ia64_script_cache *cache;
728 Объявляет — struct ia64_script *script;
729 Объявляет — intrmask_t saved_mask;
731 Записывает в cache значение get_script_cache (c->as, &saved_mask)
732 Если (!cache)
733   Возвращает -UNW_ENOINFO
735 Записывает в script значение script_lookup (cache, c)
736 Если (script)
737   Записывает в c->pi значение script->pi
739 Вызывает put_script_cache (c->as, cache, &saved_mask)
740 Возвращает script ? 0 : -UNW_ENOINFO
```

<a id="sym-1608229"></a>

## linux_sigtramp

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gstep.c, строка 30 · function

```
int linux_sigtramp(struct cursor * c,ia64_loc_t prev_cfm_loc,unw_word_t * num_regsp)
```

AST · строки 30–61

```
33 Ветка препроцессора — #if defined(UNW_LOCAL_ONLY) && !defined(__linux__)
34   Возвращает -UNW_EINVAL
35   Ветка препроцессора — #else
36     Объявляет — unw_word_t sc_addr;
37     Объявляет — int ret;
39     Если ((ret = ia64_get (c, IA64_LOC_ADDR (c->sp + 0x10 + LINUX_SIGFRAME_ARG2_OFF, 0), &sc_addr)) < 0)
42       Возвращает ret
44     Записывает в c->sigcontext_addr значение sc_addr
46     Если (!IA64_IS_REG_LOC (c->loc[IA64_REG_IP]) && IA64_GET_ADDR (c->loc[IA64_REG_IP]) == sc_addr + LINUX_SC_BR_OFF + 8)
51       Записывает в c->loc[IA64_REG_IP] значение IA64_LOC_ADDR (sc_addr + LINUX_SC_IP_OFF, 0)
52       Записывает в c->cfm_loc значение IA64_LOC_ADDR (sc_addr + LINUX_SC_CFM_OFF, 0)
56     Записывает в c->loc[IA64_REG_PFS] значение IA64_LOC_ADDR (sc_addr + LINUX_SC_AR_PFS_OFF, 0)
57     Записывает в c->ec_loc значение prev_cfm_loc
58     Записывает в *num_regsp значение c->cfm & 0x7f
59     Возвращает 0
```

<a id="sym-1608230"></a>

## linux_interrupt

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gstep.c, строка 64 · function

```
int linux_interrupt(struct cursor * c,ia64_loc_t prev_cfm_loc,unw_word_t * num_regsp,int marker)
```

AST · строки 64–90

```
67 Ветка препроцессора — #if defined(UNW_LOCAL_ONLY) && !(defined(__linux__) && defined(__KERNEL__))
68   Возвращает -UNW_EINVAL
69   Ветка препроцессора — #else
70     Объявляет — unw_word_t sc_addr, num_regs;
71     Объявляет — ia64_loc_t pfs_loc;
73     Записывает в sc_addr значение c->sigcontext_addr = c->sp + 0x10
75     Если ((c->pr & (1UL << LINUX_PT_P_NONSYS)) != 0)
76       Записывает в num_regs значение c->cfm & 0x7f
77     Иначе
78       Записывает в num_regs значение 0
81     Если (marker == ABI_MARKER_OLD_LINUX_INTERRUPT)
82       Записывает в pfs_loc значение IA64_LOC_ADDR (sc_addr + LINUX_OLD_PT_PFS_OFF, 0)
83     Иначе
84       Записывает в pfs_loc значение IA64_LOC_ADDR (sc_addr + LINUX_PT_PFS_OFF, 0)
85     Записывает в c->loc[IA64_REG_PFS] значение pfs_loc
86     Записывает в c->ec_loc значение prev_cfm_loc
87     Записывает в *num_regsp значение num_regs
88     Возвращает 0
```

<a id="sym-1608231"></a>

## hpux_sigtramp

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gstep.c, строка 93 · function

```
int hpux_sigtramp(struct cursor * c,ia64_loc_t prev_cfm_loc,unw_word_t * num_regsp)
```

AST · строки 93–167

```
96 Ветка препроцессора — #if defined(UNW_LOCAL_ONLY) && !defined(__hpux)
97   Возвращает -UNW_EINVAL
98   Ветка препроцессора — #else
99     Объявляет — unw_word_t sc_addr, bsp, bspstore;
100     Объявляет — ia64_loc_t sc_loc;
101     Объявляет — int ret, i;
104     Если ((ret = ia64_get_stacked (c, 32, &sc_loc, NULL)) < 0)
105       Возвращает ret
106     Если ((ret = ia64_get (c, sc_loc, &sc_addr)) < 0)
107       Возвращает ret
109     Записывает в c->sigcontext_addr значение sc_addr
113     Записывает в c->cfm_loc значение IA64_LOC_UC_REG (UNW_IA64_CFM, sc_addr)
114     Записывает в c->loc[IA64_REG_PRI_UNAT_MEM] значение IA64_NULL_LOC
115     Записывает в c->loc[IA64_REG_PSP] значение IA64_LOC_UC_REG (UNW_IA64_GR + 12, sc_addr)
116     Записывает в c->loc[IA64_REG_BSP] значение IA64_LOC_UC_REG (UNW_IA64_AR_BSP, sc_addr)
117     Записывает в c->loc[IA64_REG_BSPSTORE] значение IA64_LOC_UC_REG (UNW_IA64_AR_BSPSTORE, sc_addr)
118     Записывает в c->loc[IA64_REG_PFS] значение IA64_LOC_UC_REG (UNW_IA64_AR_PFS, sc_addr)
119     Записывает в c->loc[IA64_REG_RNAT] значение IA64_LOC_UC_REG (UNW_IA64_AR_RNAT, sc_addr)
120     Записывает в c->loc[IA64_REG_IP] значение IA64_LOC_UC_REG (UNW_IA64_IP, sc_addr)
121     Записывает в c->loc[IA64_REG_R4] значение IA64_LOC_UC_REG (UNW_IA64_GR + 4, sc_addr)
122     Записывает в c->loc[IA64_REG_R5] значение IA64_LOC_UC_REG (UNW_IA64_GR + 5, sc_addr)
123     Записывает в c->loc[IA64_REG_R6] значение IA64_LOC_UC_REG (UNW_IA64_GR + 6, sc_addr)
124     Записывает в c->loc[IA64_REG_R7] значение IA64_LOC_UC_REG (UNW_IA64_GR + 7, sc_addr)
125     Записывает в c->loc[IA64_REG_NAT4] значение IA64_LOC_UC_REG (UNW_IA64_NAT + 4, sc_addr)
126     Записывает в c->loc[IA64_REG_NAT5] значение IA64_LOC_UC_REG (UNW_IA64_NAT + 5, sc_addr)
127     Записывает в c->loc[IA64_REG_NAT6] значение IA64_LOC_UC_REG (UNW_IA64_NAT + 6, sc_addr)
128     Записывает в c->loc[IA64_REG_NAT7] значение IA64_LOC_UC_REG (UNW_IA64_NAT + 7, sc_addr)
129     Записывает в c->loc[IA64_REG_UNAT] значение IA64_LOC_UC_REG (UNW_IA64_AR_UNAT, sc_addr)
130     Записывает в c->loc[IA64_REG_PR] значение IA64_LOC_UC_REG (UNW_IA64_PR, sc_addr)
131     Записывает в c->loc[IA64_REG_LC] значение IA64_LOC_UC_REG (UNW_IA64_AR_LC, sc_addr)
132     Записывает в c->loc[IA64_REG_FPSR] значение IA64_LOC_UC_REG (UNW_IA64_AR_FPSR, sc_addr)
133     Записывает в c->loc[IA64_REG_B1] значение IA64_LOC_UC_REG (UNW_IA64_BR + 1, sc_addr)
134     Записывает в c->loc[IA64_REG_B2] значение IA64_LOC_UC_REG (UNW_IA64_BR + 2, sc_addr)
135     Записывает в c->loc[IA64_REG_B3] значение IA64_LOC_UC_REG (UNW_IA64_BR + 3, sc_addr)
136     Записывает в c->loc[IA64_REG_B4] значение IA64_LOC_UC_REG (UNW_IA64_BR + 4, sc_addr)
137     Записывает в c->loc[IA64_REG_B5] значение IA64_LOC_UC_REG (UNW_IA64_BR + 5, sc_addr)
138     Записывает в c->loc[IA64_REG_F2] значение IA64_LOC_UC_REG (UNW_IA64_FR + 2, sc_addr)
139     Записывает в c->loc[IA64_REG_F3] значение IA64_LOC_UC_REG (UNW_IA64_FR + 3, sc_addr)
140     Записывает в c->loc[IA64_REG_F4] значение IA64_LOC_UC_REG (UNW_IA64_FR + 4, sc_addr)
141     Записывает в c->loc[IA64_REG_F5] значение IA64_LOC_UC_REG (UNW_IA64_FR + 5, sc_addr)
142     Цикл — for (i = 0; i < 16; ++i)
143       Записывает в c->loc[IA64_REG_F16 + i] значение IA64_LOC_UC_REG (UNW_IA64_FR + 16 + i, sc_addr)
145     Обновляет c->pi.flags операцией |= с UNW_PI_FLAG_IA64_RBS_SWITCH
148     Если ((ret = ia64_get (c, c->cfm_loc, &c->cfm)) < 0)
149       Возвращает ret
151     Если ((ret = ia64_get (c, c->loc[IA64_REG_PSP], &c->psp)) < 0)
152       Возвращает ret
154     Если ((ret = ia64_get (c, c->loc[IA64_REG_BSP], &bsp)) < 0 || (ret = ia64_get (c, c->loc[IA64_REG_BSPSTORE], &bspstore)) < 0)
156       Возвращает ret
157     Если (bspstore < bsp)
160       Вызывает rbs_switch (c, bsp, bspstore, IA64_LOC_UC_ADDR (bsp | 0x1f8, 0))
162     Записывает в c->ec_loc значение prev_cfm_loc
164     Записывает в *num_regsp значение 0
165     Возвращает 0
```

<a id="sym-1608232"></a>

## check_rbs_switch

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gstep.c, строка 171 · function

```
int check_rbs_switch(struct cursor * c)
```

AST · строки 171–219

```
173 Объявляет — unw_word_t saved_bsp, saved_bspstore, loadrs, ndirty;
174 Объявляет — int ret = 0;
176 Записывает в saved_bsp значение c->bsp
177 Если (c->pi.flags & UNW_PI_FLAG_IA64_RBS_SWITCH)
181   Если ((ret = ia64_get (c, c->loc[IA64_REG_BSP], &saved_bsp)) < 0 || (ret = ia64_get (c, c->loc[IA64_REG_BSPSTORE], &saved_bspstore)))
183     Возвращает ret
185 Иначе
185   Если ((c->abi_marker == ABI_MARKER_LINUX_SIGTRAMP || c->abi_marker == ABI_MARKER_OLD_LINUX_SIGTRAMP) && !IA64_IS_REG_LOC (c->loc[IA64_REG_BSP]) && (IA64_GET_ADDR (c->loc[IA64_REG_BSP]) == c->sigcontext_addr + LINUX_SC_AR_BSP_OFF))
203     Если ((ret = ia64_get (c, IA64_LOC_ADDR (c->sigcontext_addr + LINUX_SC_AR_BSP_OFF, 0), &saved_bsp) < 0) || (ret = ia64_get (c, IA64_LOC_ADDR (c->sigcontext_addr + LINUX_SC_LOADRS_OFF, 0), &loadrs) < 0))
209       Возвращает ret
210     Обновляет loadrs операцией >>= с 16
211     Записывает в ndirty значение rse_num_regs (c->bsp - loadrs, c->bsp)
212     Записывает в saved_bspstore значение rse_skip_regs (saved_bsp, -ndirty)
215 Если (saved_bsp == c->bsp)
216   Возвращает 0
218 Возвращает rbs_switch (c, saved_bsp, saved_bspstore, c->loc[IA64_REG_RNAT])
```

<a id="sym-1608233"></a>

## update_frame_state

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gstep.c, строка 222 · function

```
int update_frame_state(struct cursor * c)
```

AST · строки 222–342

```
224 Объявляет — unw_word_t prev_ip, prev_sp, prev_bsp, ip, num_regs;
225 Объявляет — ia64_loc_t prev_cfm_loc;
226 Объявляет — int ret;
228 Записывает в prev_cfm_loc значение c->cfm_loc
229 Записывает в prev_ip значение c->ip
230 Записывает в prev_sp значение c->sp
231 Записывает в prev_bsp значение c->bsp
236 Записывает в ret значение ia64_get (c, c->loc[IA64_REG_IP], &ip)
237 Если (ret < 0)
238   Возвращает ret
239 Записывает в c->ip значение ip
241 Если ((ip & 0xc) != 0)
244   Вызывает Debug (1, "rejecting bad ip=0x%lx\n", (long) c->ip)
245   Возвращает -UNW_EINVALIDIP
248 Записывает в c->cfm_loc значение c->loc[IA64_REG_PFS]
250 Записывает в ret значение ia64_get (c, c->cfm_loc, &c->cfm)
251 Если (ret < 0)
252   Возвращает ret
263 Записывает в c->ec_loc значение c->cfm_loc
265 Записывает в num_regs значение 0
266 Если (unlikely (c->abi_marker))
268   Записывает в c->last_abi_marker значение c->abi_marker
269   Выбор ветви — switch (ia64_get_abi_marker (c))
271     Ветка ABI_MARKER_LINUX_SIGTRAMP
272     Ветка ABI_MARKER_OLD_LINUX_SIGTRAMP
273       Вызывает ia64_set_abi (c, ABI_LINUX)
274       Если ((ret = linux_sigtramp (c, prev_cfm_loc, &num_regs)) < 0)
275         Возвращает ret
276       Выходит из ближайшего цикла или switch — break;
278     Ветка ABI_MARKER_OLD_LINUX_INTERRUPT
279     Ветка ABI_MARKER_LINUX_INTERRUPT
280       Вызывает ia64_set_abi (c, ABI_LINUX)
281       Если ((ret = linux_interrupt (c, prev_cfm_loc, &num_regs, c->abi_marker)) < 0)
283         Возвращает ret
284       Выходит из ближайшего цикла или switch — break;
286     Ветка ABI_MARKER_HP_UX_SIGTRAMP
287       Вызывает ia64_set_abi (c, ABI_HPUX)
288       Если ((ret = hpux_sigtramp (c, prev_cfm_loc, &num_regs)) < 0)
289         Возвращает ret
290       Выходит из ближайшего цикла или switch — break;
292     Ветка default
293       Вызывает Debug (1, "unknown ABI marker: ABI=%u, context=%u\n", c->abi_marker >> 8, c->abi_marker & 0xff)
295       Возвращает -UNW_EINVAL
297   Вызывает Debug (12, "sigcontext_addr=%lx (ret=%d)\n", (unsigned long) c->sigcontext_addr, ret)
300   Записывает в c->sigcontext_off значение c->sigcontext_addr - c->sp
303   Если ((ret = ia64_get (c, c->loc[IA64_REG_IP], &ip)) < 0)
304     Возвращает ret
305   Записывает в c->ip значение ip
306   Если (ip == 0)
308     Возвращает 0
310 Иначе
311   Записывает в num_regs значение (c->cfm >> 7) & 0x7f
313 Если (!IA64_IS_NULL_LOC (c->loc[IA64_REG_BSP]))
315   Записывает в ret значение check_rbs_switch (c)
316   Если (ret < 0)
317     Возвращает ret
320 Записывает в c->bsp значение rse_skip_regs (c->bsp, -num_regs)
322 Записывает в c->sp значение c->psp
323 Записывает в c->abi_marker значение 0
325 Если (c->ip == prev_ip && c->sp == prev_sp && c->bsp == prev_bsp)
327   Вызывает Dprintf ("%s: ip, sp, and bsp unchanged; stopping here (ip=0x%lx)\n", __FUNCTION__, (long) ip)
329   Возвращает -UNW_EBADFRAME
333 Записывает в c->loc[IA64_REG_PRI_UNAT_MEM] значение c->loc[IA64_REG_UNAT]
336 Записывает в ret значение ia64_get (c, c->loc[IA64_REG_PR], &c->pr)
337 Если (ret < 0)
338   Возвращает ret
340 Записывает в c->pi_valid значение 0
341 Возвращает 0
```

<a id="sym-1608234"></a>

## unw_step

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gstep.c, строка 346 · function

```
int unw_step(unw_cursor_t * cursor)
```

AST · строки 346–359

```
348 Объявляет — struct cursor *c = (struct cursor *) cursor;
349 Объявляет — int ret;
351 Вызывает Debug (1, "(cursor=%p, ip=0x%016lx)\n", c, (unsigned long) c->ip)
353 Если ((ret = ia64_find_save_locs (c)) >= 0 && (ret = update_frame_state (c)) >= 0)
355   Записывает в ret значение (c->ip == 0) ? 0 : 1
357 Вызывает Debug (2, "returning %d (ip=0x%016lx)\n", ret, (unsigned long) c->ip)
358 Возвращает ret
```

<a id="sym-1608235"></a>

## is_local_addr_space

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gtables.c, строка 48 · function

```
int is_local_addr_space(unw_addr_space_t as)
```

AST · строки 48–51

```
50 Возвращает 1
```

<a id="sym-1608236"></a>

## read_mem

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gtables.c, строка 54 · function

```
int read_mem(unw_addr_space_t as,unw_word_t addr,unw_word_t * valp,void * arg)
```

AST · строки 54–58

```
56 Записывает в *valp значение *(unw_word_t *) addr
57 Возвращает 0
```

<a id="sym-1608237"></a>

## is_local_addr_space

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gtables.c, строка 63 · function

```
int is_local_addr_space(unw_addr_space_t as)
```

Результат определяет оператор == для левого операнда as и правого операнда unw_local_addr_space.

AST · строки 63–66

```
65 Возвращает as == unw_local_addr_space
```

<a id="sym-1608238"></a>

## read_mem

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gtables.c, строка 69 · function

```
int read_mem(unw_addr_space_t as,unw_word_t addr,unw_word_t * valp,void * arg)
```

AST · строки 69–74

```
71 Объявляет — unw_accessors_t *a = unw_get_accessors_int (as);
73 Возвращает (*a->access_mem) (as, addr, valp, 0, arg)
```

<a id="sym-1608239"></a>

## remote_lookup

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gtables.c, строка 85 · function

```
int remote_lookup(unw_addr_space_t as,unw_word_t table,size_t table_size,unw_word_t rel_ip,struct ia64_table_entry * e,void * arg)
```

AST · строки 85–124

```
89 Объявляет — unw_word_t e_addr = 0, start_offset, end_offset, info_offset;
90 Объявляет — unw_accessors_t *a = unw_get_accessors_int (as);
91 Объявляет — unsigned long lo, hi, mid;
92 Объявляет — int ret;
95 Цикл — for (lo = 0, hi = table_size / sizeof (struct ia64_table_entry); lo < hi;)
97   Записывает в mid значение (lo + hi) / 2
98   Записывает в e_addr значение table + mid * sizeof (struct ia64_table_entry)
99   Если ((ret = remote_read (e_addr, start_offset)) < 0)
100     Возвращает ret
102   Если (rel_ip < start_offset)
103     Записывает в hi значение mid
104   Иначе
106     Если ((ret = remote_read (e_addr, end_offset)) < 0)
107       Возвращает ret
109     Если (rel_ip >= end_offset)
110       Записывает в lo значение mid + 1
111     Иначе
112       Выходит из ближайшего цикла или switch — break;
115 Если (rel_ip < start_offset || rel_ip >= end_offset)
116   Возвращает 0
117 Записывает в e->start_offset значение start_offset
118 Записывает в e->end_offset значение end_offset
120 Если ((ret = remote_read (e_addr, info_offset)) < 0)
121   Возвращает ret
122 Записывает в e->info_offset значение info_offset
123 Возвращает 1
```

<a id="sym-1608240"></a>

## tdep_put_unwind_info

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gtables.c, строка 127 · function

```
HIDDEN void tdep_put_unwind_info(unw_addr_space_t as,unw_proc_info_t * pi,void * arg)
```

AST · строки 127–137

```
129 Если (!pi->unwind_info)
130   Завершает вызов без значения
132 Если (is_local_addr_space (as))
134   Вызывает free (pi->unwind_info)
135   Записывает в pi->unwind_info значение NULL
```

<a id="sym-1608241"></a>

## _Uia64_find_dyn_list

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gtables.c, строка 140 · function

```
unw_word_t _Uia64_find_dyn_list(unw_addr_space_t as,unw_dyn_info_t * di,void * arg)
```

AST · строки 140–223

```
142 Объявляет — unw_word_t hdr_addr, info_addr, hdr, directives, pers, cookie, off;
143 Объявляет — unw_word_t start_offset, end_offset, info_offset, segbase;
144 Объявляет — struct ia64_table_entry *e;
145 Объявляет — size_t table_size;
146 Объявляет — unw_word_t gp = di->gp;
147 Объявляет — int ret;
149 Выбор ветви — switch (di->format)
151   Ветка UNW_INFO_FORMAT_DYNAMIC
152   Ветка default
153     Возвращает 0
155   Ветка UNW_INFO_FORMAT_TABLE
156     Записывает в e значение (struct ia64_table_entry *) di->u.ti.table_data
157     Записывает в table_size значение di->u.ti.table_len * sizeof (di->u.ti.table_data[0])
158     Записывает в segbase значение di->u.ti.segbase
159     Если (table_size < sizeof (struct ia64_table_entry))
160       Возвращает 0
161     Записывает в start_offset значение e[0].start_offset
162     Записывает в end_offset значение e[0].end_offset
163     Записывает в info_offset значение e[0].info_offset
164     Выходит из ближайшего цикла или switch — break;
166   Ветка UNW_INFO_FORMAT_REMOTE_TABLE
168     Объявляет — unw_accessors_t *a = unw_get_accessors_int (as);
169     Объявляет — unw_word_t e_addr = di->u.rti.table_data;
171     Записывает в table_size значение di->u.rti.table_len * sizeof (unw_word_t)
172     Записывает в segbase значение di->u.rti.segbase
173     Если (table_size < sizeof (struct ia64_table_entry))
174       Возвращает 0
176     Если ( (ret = remote_read (e_addr, start_offset) < 0) || (ret = remote_read (e_addr, end_offset) < 0) || (ret = remote_read (e_addr, info_offset) < 0))
179       Возвращает ret
181     Выходит из ближайшего цикла или switch — break;
184 Если (start_offset != end_offset)
191   Возвращает 0
193 Записывает в hdr_addr значение info_offset + segbase
194 Записывает в info_addr значение hdr_addr + 8
197 Если ((ret = read_mem (as, hdr_addr, &hdr, arg)) < 0)
198   Возвращает ret
200 Если (IA64_UNW_VER (hdr) != 1 || IA64_UNW_FLAG_EHANDLER (hdr) || IA64_UNW_FLAG_UHANDLER (hdr))
204   Возвращает 0
206 Если (IA64_UNW_LENGTH (hdr) != 1)
208   Возвращает 0
210 Если ( ((ret = read_mem (as, info_addr, &directives, arg)) < 0) || ((ret = read_mem (as, info_addr + 0x08, &pers, arg)) < 0) || ((ret = read_mem (as, info_addr + 0x10, &cookie, arg)) < 0) || ((ret = read_mem (as, info_addr + 0x18, &off, arg)) < 0))
214   Возвращает 0
216 Если (directives != 0 || pers != 0 || (!as->big_endian && cookie != 0x7473696c2d6e7964ULL) || ( as->big_endian && cookie != 0x64796e2d6c697374ULL))
219   Возвращает 0
222 Возвращает off + gp
```

<a id="sym-1608242"></a>

## lookup

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gtables.c, строка 228 · function

```
const struct ia64_table_entry * lookup(struct ia64_table_entry * table,size_t table_size,unw_word_t rel_ip)
```

AST · строки 228–248

```
230 Объявляет — const struct ia64_table_entry *e = 0;
231 Объявляет — unsigned long lo, hi, mid;
234 Цикл — for (lo = 0, hi = table_size / sizeof (struct ia64_table_entry); lo < hi;)
236   Записывает в mid значение (lo + hi) / 2
237   Записывает в e значение table + mid
238   Если (rel_ip < e->start_offset)
239     Записывает в hi значение mid
240   Иначе
240     Если (rel_ip >= e->end_offset)
241       Записывает в lo значение mid + 1
242     Иначе
243       Выходит из ближайшего цикла или switch — break;
245 Если (rel_ip < e->start_offset || rel_ip >= e->end_offset)
246   Возвращает NULL
247 Возвращает e
```

<a id="sym-1608243"></a>

## unw_search_ia64_unwind_table

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gtables.c, строка 251 · function

```
int unw_search_ia64_unwind_table(unw_addr_space_t as,unw_word_t ip,unw_dyn_info_t * di,unw_proc_info_t * pi,int need_unwind_info,void * arg)
```

AST с фрагментами · строки 251–371

```
255 Объявляет — unw_word_t addr, hdr_addr, info_addr, info_end_addr, hdr, *wp;
256 Объявляет — const struct ia64_table_entry *e = NULL;
257 Объявляет — unw_word_t handler_offset, segbase = 0;
258 Объявляет — int ret, is_local;
259 Ветка препроцессора — #ifndef UNW_LOCAL_ONLY
260   Объявляет — struct ia64_table_entry ent;
263 Вызывает assert ((di->format == UNW_INFO_FORMAT_TABLE || di->format == UNW_INFO_FORMAT_REMOTE_TABLE) && (ip >= di->start_ip && ip < di->end_ip))
267 Записывает в pi->flags значение 0
268 Записывает в pi->unwind_info значение 0
269 Записывает в pi->handler значение 0
271 Если (likely (di->format == UNW_INFO_FORMAT_TABLE))
273   Записывает в segbase значение di->u.ti.segbase
274   Записывает в e значение lookup ((struct ia64_table_entry *) di->u.ti.table_data, di->u.ti.table_len * sizeof (unw_word_t), ip - segbase)
278 Ветка препроцессора — #ifndef UNW_LOCAL_ONLY
279   Операция — else { segbase = di->u.rti.segbase
282   Если ((ret = remote_lookup (as, di->u.rti.table_data, di->u.rti.table_len * sizeof (unw_word_t), ip - segbase, &ent, arg)) < 0)
285     Возвращает ret
286   Если (ret)
287     Записывает в e значение &ent
288   Фрагмент с неоднозначным синтаксисом — }
290 Если (!e)
295   Вызывает memset (pi, 0, sizeof (*pi))
296   Записывает в pi->start_ip значение 0
297   Записывает в pi->end_ip значение 0
298   Записывает в pi->gp значение di->gp
299   Записывает в pi->lsda значение 0
300   Возвращает 0
303 Записывает в pi->start_ip значение e->start_offset + segbase
304 Записывает в pi->end_ip значение e->end_offset + segbase
306 Записывает в hdr_addr значение e->info_offset + segbase
307 Записывает в info_addr значение hdr_addr + 8
313 Если ((ret = read_mem (as, hdr_addr, &hdr, arg)) < 0)
314   Возвращает ret
316 Если (IA64_UNW_VER (hdr) != 1)
318   Вызывает Debug (1, "Unknown header version %ld (hdr word=0x%lx @ 0x%lx)\n", IA64_UNW_VER (hdr), (unsigned long) hdr, (unsigned long) hdr_addr)
321   Возвращает -UNW_EBADVERSION
324 Записывает в info_end_addr значение info_addr + 8 * IA64_UNW_LENGTH (hdr)
326 Записывает в is_local значение is_local_addr_space (as)
331 Если (need_unwind_info || is_local)
333   Записывает в pi->unwind_info_size значение 8 * IA64_UNW_LENGTH (hdr)
335   Если (is_local)
336     Записывает в pi->unwind_info значение (void *) (uintptr_t) info_addr
337   Иначе
342     Записывает в pi->unwind_info значение malloc (8 * IA64_UNW_LENGTH (hdr))
343     Если (!pi->unwind_info)
344       Возвращает -UNW_ENOMEM
346     Записывает в wp значение (unw_word_t *) pi->unwind_info
347     Цикл — for (addr = info_addr; addr < info_end_addr; addr += 8, ++wp)
349       Если ((ret = read_mem (as, addr, wp, arg)) < 0)
351         Вызывает free (pi->unwind_info)
352         Возвращает ret
358 Если (IA64_UNW_FLAG_EHANDLER (hdr) || IA64_UNW_FLAG_UHANDLER (hdr))
361   Если ((ret = read_mem (as, info_end_addr, &handler_offset, arg)) < 0)
362     Возвращает ret
363   Вызывает Debug (4, "handler ptr @ offset=%lx, gp=%lx\n", handler_offset, di->gp)
364   Если ((read_mem (as, handler_offset + di->gp, &pi->handler, arg)) < 0)
365     Возвращает ret
367 Записывает в pi->lsda значение info_end_addr + 8
368 Записывает в pi->gp значение di->gp
369 Записывает в pi->format значение di->format
370 Возвращает 0
```

<a id="sym-1608244"></a>

## getunwind

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gtables.c, строка 385 · prototype

```
unsigned long getunwind(void * buf,size_t len)
```

[Разбор связанной реализации](symbols-1609.md#sym-1608245)

<a id="sym-1608245"></a>

## getunwind

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gtables.c, строка 394 · function

```
unsigned long getunwind(void * buf,size_t len)
```

AST · строки 394–397

```
396 Возвращает syscall (SYS_getunwind, buf, len)
```

<a id="sym-1608246"></a>

## get_kernel_table

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gtables.c, строка 404 · function

```
int get_kernel_table(unw_dyn_info_t * di)
```

AST · строки 404–438

```
406 Объявляет — struct ia64_table_entry *ktab, *etab;
407 Объявляет — size_t size;
409 Вызывает Debug (16, "getting kernel table")
411 Записывает в size значение getunwind (NULL, 0)
412 Записывает в ktab значение sos_alloc (size)
413 Если (!ktab)
415   Вызывает Dprintf (__FILE__".%s: failed to allocate %zu bytes", __FUNCTION__, size)
417   Возвращает -UNW_ENOMEM
419 Вызывает getunwind (ktab, size)
422 Цикл — for (etab = ktab; etab->start_offset; ++etab)
423   Обновляет etab->info_offset операцией += с (uint64_t) ktab
425 Записывает в di->format значение UNW_INFO_FORMAT_TABLE
426 Записывает в di->gp значение 0
427 Записывает в di->start_ip значение ktab[0].start_offset
428 Записывает в di->end_ip значение etab[-1].end_offset
429 Записывает в di->u.ti.name_ptr значение (unw_word_t) "<kernel>"
430 Записывает в di->u.ti.segbase значение 0
431 Записывает в di->u.ti.table_len значение ((char *) etab - (char *) ktab) / sizeof (unw_word_t)
432 Записывает в di->u.ti.table_data значение (unw_word_t *) ktab
434 Вызывает Debug (16, "found table `%s': [%lx-%lx) segbase=%lx len=%lu\n", (char *) di->u.ti.name_ptr, di->start_ip, di->end_ip, di->u.ti.segbase, di->u.ti.table_len)
437 Возвращает 0
```

<a id="sym-1608247"></a>

## _Uia64_get_kernel_table

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gtables.c, строка 444 · function

```
int _Uia64_get_kernel_table(unw_dyn_info_t * di)
```

AST · строки 444–454

```
446 Объявляет — int ret;
448 Если (!kernel_table.u.ti.table_data)
449   Если ((ret = get_kernel_table (&kernel_table)) < 0)
450     Возвращает ret
452 Вызывает memcpy (di, &kernel_table, sizeof (*di))
453 Возвращает 0
```

<a id="sym-1608248"></a>

## current_gp

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gtables.c, строка 459 · function

```
unsigned long current_gp(void)
```

AST · строки 459–469

```
461 Ветка препроцессора — # if defined(__GNUC__) && !defined(__INTEL_COMPILER)
462   Объявляет — register unsigned long gp __asm__("gp");
463   Возвращает gp
464   Ветка препроцессора — # elif HAVE_IA64INTRIN_H
465     Возвращает __getReg (_IA64_REG_GP)
466     Ветка препроцессора — # else
467       Операция — # error Implement me.
```

<a id="sym-1608249"></a>

## callback

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gtables.c, строка 472 · function

```
int callback(struct dl_phdr_info * info,size_t size,void * ptr)
```

AST · строки 472–561

```
474 Объявляет — unw_dyn_info_t *di = ptr;
475 Объявляет — const Elf64_Phdr *phdr, *p_unwind, *p_dynamic, *p_text;
476 Объявляет — long n;
477 Объявляет — Elf64_Addr load_base, segbase = 0;
480 Если (size < offsetof (struct dl_phdr_info, dlpi_phnum) + sizeof (info->dlpi_phnum))
482   Возвращает -1
484 Вызывает Debug (16, "checking `%s' (load_base=%lx)\n", info->dlpi_name, info->dlpi_addr)
487 Записывает в phdr значение info->dlpi_phdr
488 Записывает в load_base значение info->dlpi_addr
489 Записывает в p_text значение NULL
490 Записывает в p_unwind значение NULL
491 Записывает в p_dynamic значение NULL
495 Цикл — for (n = info->dlpi_phnum; --n >= 0; phdr++)
497   Если (phdr->p_type == PT_LOAD)
499     Объявляет — Elf64_Addr vaddr = phdr->p_vaddr + load_base;
500     Если (di->u.ti.segbase >= vaddr && di->u.ti.segbase < vaddr + phdr->p_memsz)
502       Записывает в p_text значение phdr
504   Иначе
504     Если (phdr->p_type == PT_IA_64_UNWIND)
505       Записывает в p_unwind значение phdr
506     Иначе
506       Если (phdr->p_type == PT_DYNAMIC)
507         Записывает в p_dynamic значение phdr
509 Если (!p_text || !p_unwind)
510   Возвращает 0
512 Если (likely (p_unwind->p_vaddr >= p_text->p_vaddr && p_unwind->p_vaddr < p_text->p_vaddr + p_text->p_memsz))
515   Записывает в segbase значение p_text->p_vaddr + load_base
516 Иначе
520   Записывает в phdr значение info->dlpi_phdr
521   Цикл — for (n = info->dlpi_phnum; --n >= 0; phdr++)
523     Если (phdr->p_type == PT_LOAD && p_unwind->p_vaddr >= phdr->p_vaddr && p_unwind->p_vaddr < phdr->p_vaddr + phdr->p_memsz)
526       Записывает в segbase значение phdr->p_vaddr + load_base
527       Выходит из ближайшего цикла или switch — break;
532 Если (p_dynamic)
536   Объявляет — Elf64_Dyn *dyn = (Elf64_Dyn *)(p_dynamic->p_vaddr + load_base);
537   Цикл — for (; dyn->d_tag != DT_NULL; ++dyn)
538     Если (dyn->d_tag == DT_PLTGOT)
541       Записывает в di->gp значение dyn->d_un.d_ptr
542       Выходит из ближайшего цикла или switch — break;
545 Иначе
548   Записывает в di->gp значение current_gp()
549 Записывает в di->format значение UNW_INFO_FORMAT_TABLE
550 Записывает в di->start_ip значение p_text->p_vaddr + load_base
551 Записывает в di->end_ip значение p_text->p_vaddr + load_base + p_text->p_memsz
552 Записывает в di->u.ti.name_ptr значение (unw_word_t) info->dlpi_name
553 Записывает в di->u.ti.table_data значение (void *) (p_unwind->p_vaddr + load_base)
554 Записывает в di->u.ti.table_len значение p_unwind->p_memsz / sizeof (unw_word_t)
555 Записывает в di->u.ti.segbase значение segbase
557 Вызывает Debug (16, "found table `%s': segbase=%lx, len=%lu, gp=%lx, " "table_data=%p\n", (char *) di->u.ti.name_ptr, di->u.ti.segbase, di->u.ti.table_len, di->gp, di->u.ti.table_data)
560 Возвращает 1
```

<a id="sym-1608250"></a>

## validate_cache

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gtables.c, строка 566 · function

```
int validate_cache(unw_addr_space_t as)
```

AST · строки 566–587

```
579 Объявляет — unsigned long long removals = dl_phdr_removals_counter ();
581 Если (removals == as->shared_object_removals)
582   Возвращает 1
584 Записывает в as->shared_object_removals значение removals
585 Вызывает unw_flush_cache (as, 0, 0)
586 Возвращает -1
```

<a id="sym-1608251"></a>

## check_callback

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gtables.c, строка 596 · function

```
int check_callback(struct dl_phdr_info * info,size_t size,void * ptr)
```

AST · строки 596–618

```
598 Ветка препроцессора — # ifdef HAVE_STRUCT_DL_PHDR_INFO_DLPI_SUBS
599   Объявляет — unw_addr_space_t as = ptr;
601   Если (size < offsetof (struct dl_phdr_info, dlpi_subs) + sizeof (info->dlpi_subs))
607     Возвращает 1
609   Если (info->dlpi_subs == as->shared_object_removals)
610     Возвращает 1
612   Записывает в as->shared_object_removals значение info->dlpi_subs
613   Вызывает unw_flush_cache (as, 0, 0)
614   Возвращает -1
615   Ветка препроцессора — # else
616     Возвращает 1
```

<a id="sym-1608252"></a>

## validate_cache

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gtables.c, строка 621 · function

```
int validate_cache(unw_addr_space_t as)
```

AST · строки 621–630

```
623 Объявляет — intrmask_t saved_mask;
624 Объявляет — int ret;
626 Вызывает SIGPROCMASK (SIG_SETMASK, &unwi_full_mask, &saved_mask)
627 Записывает в ret значение dl_iterate_phdr (check_callback, as)
628 Вызывает SIGPROCMASK (SIG_SETMASK, &saved_mask, NULL)
629 Возвращает ret
```

<a id="sym-1608253"></a>

## validate_cache

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gtables.c, строка 639 · function

```
int validate_cache(unw_addr_space_t as)
```

AST · строки 639–642

```
641 Возвращает 1
```

<a id="sym-1608254"></a>

## tdep_find_proc_info

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gtables.c, строка 647 · function

```
HIDDEN int tdep_find_proc_info(unw_addr_space_t as,unw_word_t ip,unw_proc_info_t * pi,int need_unwind_info,void * arg)
```

AST · строки 647–720

```
650 Ветка препроцессора — # if defined(HAVE_DL_ITERATE_PHDR)
651   Объявляет — unw_dyn_info_t di, *dip = &di;
652   Объявляет — intrmask_t saved_mask;
653   Объявляет — int ret;
655   Записывает в di.u.ti.segbase значение ip
657   Вызывает SIGPROCMASK (SIG_SETMASK, &unwi_full_mask, &saved_mask)
658   Записывает в ret значение dl_iterate_phdr (callback, &di)
659   Вызывает SIGPROCMASK (SIG_SETMASK, &saved_mask, NULL)
661   Если (ret <= 0)
663     Если (!kernel_table.u.ti.table_data)
665       Если ((ret = get_kernel_table (&kernel_table)) < 0)
666         Возвращает ret
668     Если (ip < kernel_table.start_ip || ip >= kernel_table.end_ip)
669       Возвращает -UNW_ENOINFO
670     Записывает в dip значение &kernel_table
672   Ветка препроцессора — # elif defined(HAVE_DLMODINFO)
673     Операция — # define UNWIND_TBL_32BIT 0x8000000000000000
674     Объявляет — struct load_module_desc lmd;
675     Объявляет — unw_dyn_info_t di, *dip = &di;
676     Объявляет — struct unwind_header { uint64_t header_version; uint64_t start_offset; uint64_t end_offset; } *uhdr;
684     Если (!dlmodinfo (ip, &lmd, sizeof (lmd), NULL, 0, 0))
685       Возвращает -UNW_ENOINFO
687     Записывает в di.format значение UNW_INFO_FORMAT_TABLE
688     Записывает в di.start_ip значение lmd.text_base
689     Записывает в di.end_ip значение lmd.text_base + lmd.text_size
690     Записывает в di.gp значение lmd.linkage_ptr
691     Записывает в di.u.ti.name_ptr значение 0
692     Записывает в di.u.ti.segbase значение lmd.text_base
694     Записывает в uhdr значение (struct unwind_header *) lmd.unwind_base
696     Если ((uhdr->header_version & ~UNWIND_TBL_32BIT) != 1 && (uhdr->header_version & ~UNWIND_TBL_32BIT) != 2)
699       Вызывает Debug (1, "encountered unknown unwind header version %ld\n", (long) (uhdr->header_version & ~UNWIND_TBL_32BIT))
701       Возвращает -UNW_EBADVERSION
703     Если (uhdr->header_version & UNWIND_TBL_32BIT)
705       Вызывает Debug (1, "32-bit unwind tables are not supported yet\n")
706       Возвращает -UNW_EINVAL
709     Записывает в di.u.ti.table_data значение (unw_word_t *) (di.u.ti.segbase + uhdr->start_offset)
710     Записывает в di.u.ti.table_len значение ((uhdr->end_offset - uhdr->start_offset) / sizeof (unw_word_t))
713     Вызывает Debug (16, "found table `%s': segbase=%lx, len=%lu, gp=%lx, " "table_data=%p\n", (char *) di.u.ti.name_ptr, di.u.ti.segbase, di.u.ti.table_len, di.gp, di.u.ti.table_data)
719 Возвращает tdep_search_unwind_table (as, ip, dip, pi, need_unwind_info, arg)
```

<a id="sym-1608255"></a>

## ia64_local_validate_cache

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/Gtables.c, строка 726 · function

```
HIDDEN int ia64_local_validate_cache(unw_addr_space_t as,void * arg)
```

AST · строки 726–729

```
728 Возвращает validate_cache (as)
```

<a id="sym-1608256"></a>

## main

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/mk_Gcursor_i.c, строка 40 · function

```
int main(void)
```

AST с фрагментами · строки 40–65

```
42 Вызывает OFFSET("IP_OFF", offsetof (struct cursor, ip))
43 Вызывает OFFSET("PR_OFF", offsetof (struct cursor, pr))
44 Вызывает OFFSET("BSP_OFF", offsetof (struct cursor, bsp))
45 Вызывает OFFSET("PSP_OFF", offsetof (struct cursor, psp))
46 Вызывает OFFSET("PFS_LOC_OFF", offsetof (struct cursor, loc[IA64_REG_PFS])
47 Вызывает OFFSET("RNAT_LOC_OFF", offsetof (struct cursor, loc[IA64_REG_RNAT])
48 Вызывает OFFSET("UNAT_LOC_OFF", offsetof (struct cursor, loc[IA64_REG_UNAT])
49 Вызывает OFFSET("LC_LOC_OFF", offsetof (struct cursor, loc[IA64_REG_LC])
50 Вызывает OFFSET("FPSR_LOC_OFF", offsetof (struct cursor, loc[IA64_REG_FPSR])
51 Вызывает OFFSET("B1_LOC_OFF", offsetof (struct cursor, loc[IA64_REG_B1])
52 Вызывает OFFSET("B2_LOC_OFF", offsetof (struct cursor, loc[IA64_REG_B2])
53 Вызывает OFFSET("B3_LOC_OFF", offsetof (struct cursor, loc[IA64_REG_B3])
54 Вызывает OFFSET("B4_LOC_OFF", offsetof (struct cursor, loc[IA64_REG_B4])
55 Вызывает OFFSET("B5_LOC_OFF", offsetof (struct cursor, loc[IA64_REG_B5])
56 Вызывает OFFSET("F2_LOC_OFF", offsetof (struct cursor, loc[IA64_REG_F2])
57 Вызывает OFFSET("F3_LOC_OFF", offsetof (struct cursor, loc[IA64_REG_F3])
58 Вызывает OFFSET("F4_LOC_OFF", offsetof (struct cursor, loc[IA64_REG_F4])
59 Вызывает OFFSET("F5_LOC_OFF", offsetof (struct cursor, loc[IA64_REG_F5])
60 Вызывает OFFSET("FR_LOC_OFF", offsetof (struct cursor, loc[IA64_REG_F16])
61 Вызывает OFFSET("LOC_SIZE", (offsetof (struct cursor, loc[1]) - offsetof (struct cursor, loc[0])
63 Вызывает OFFSET("SIGCONTEXT_ADDR_OFF", offsetof (struct cursor, sigcontext_addr))
64 Возвращает 0
```

<a id="sym-1608257"></a>

## unw_regname

Source/ThirdParty/Android/libunwind/libunwind/src/ia64/regname.c, строка 183 · function

```
const char * unw_regname(unw_regnum_t reg)
```

AST · строки 183–189

```
185 Если (reg < NREGS)
186   Возвращает regname_str + reg * regname_len
187 Иначе
188   Возвращает "???"
```

<a id="sym-1608258"></a>

## unw_apply_reg_state

Source/ThirdParty/Android/libunwind/libunwind/src/loongarch64/Gapply_reg_state.c, строка 31 · function

```
int unw_apply_reg_state(unw_cursor_t * cursor,void * reg_states_data)
```

AST · строки 31–37

```
34 Объявляет — struct cursor *c = (struct cursor *) cursor;
36 Возвращает dwarf_apply_reg_state (&c->dwarf, (dwarf_reg_state_t *)reg_states_data)
```

<a id="sym-1608259"></a>

## unw_create_addr_space

Source/ThirdParty/Android/libunwind/libunwind/src/loongarch64/Gcreate_addr_space.c, строка 31 · function

```
unw_addr_space_t unw_create_addr_space(unw_accessors_t * a,int byte_order)
```

AST · строки 31–52

```
33 Ветка препроцессора — #ifdef UNW_LOCAL_ONLY
34   Возвращает NULL
35   Ветка препроцессора — #else
36     Объявляет — unw_addr_space_t as;
39     Если (byte_order != 0 && byte_order != __LITTLE_ENDIAN)
40       Возвращает NULL
42     Записывает в as значение malloc (sizeof (*as))
43     Если (!as)
44       Возвращает NULL
46     Вызывает memset (as, 0, sizeof (*as))
48     Записывает в as->acc значение *a
50     Возвращает as
```

<a id="sym-1608260"></a>

## unw_get_proc_info

Source/ThirdParty/Android/libunwind/libunwind/src/loongarch64/Gget_proc_info.c, строка 28 · function

```
int unw_get_proc_info(unw_cursor_t * cursor,unw_proc_info_t * pi)
```

AST · строки 28–44

```
30 Объявляет — struct cursor *c = (struct cursor *) cursor;
31 Объявляет — int ret;
33 Записывает в ret значение dwarf_make_proc_info (&c->dwarf)
34 Если (ret < 0)
36   Вызывает memset (pi, 0, sizeof (*pi))
37   Записывает в pi->start_ip значение c->dwarf.ip
38   Записывает в pi->end_ip значение c->dwarf.ip + 4
39   Возвращает 0
42 Записывает в *pi значение c->dwarf.pi
43 Возвращает 0
```

<a id="sym-1608261"></a>

## unw_get_save_loc

Source/ThirdParty/Android/libunwind/libunwind/src/loongarch64/Gget_save_loc.c, строка 31 · function

```
int unw_get_save_loc(unw_cursor_t * cursor,int reg,unw_save_loc_t * sloc)
```

AST с фрагментами · строки 31–101

```
33 Объявляет — struct cursor *c = (struct cursor *) cursor;
34 Объявляет — dwarf_loc_t loc;
36 Записывает в loc значение DWARF_NULL_LOC
38 Выбор ветви — switch (reg)
40   Ветка UNW_LOONGARCH64_R0
41   Ветка UNW_LOONGARCH64_R1
42   Ветка UNW_LOONGARCH64_R2
43   Ветка UNW_LOONGARCH64_R3
44   Ветка UNW_LOONGARCH64_R4
45   Ветка UNW_LOONGARCH64_R5
46   Ветка UNW_LOONGARCH64_R6
47   Ветка UNW_LOONGARCH64_R7
48   Ветка UNW_LOONGARCH64_R8
49   Ветка UNW_LOONGARCH64_R9
50   Ветка UNW_LOONGARCH64_R10
51   Ветка UNW_LOONGARCH64_R11
52   Ветка UNW_LOONGARCH64_R12
53   Ветка UNW_LOONGARCH64_R13
54   Ветка UNW_LOONGARCH64_R14
55   Ветка UNW_LOONGARCH64_R15
56   Ветка UNW_LOONGARCH64_R16
57   Ветка UNW_LOONGARCH64_R17
58   Ветка UNW_LOONGARCH64_R18
59   Ветка UNW_LOONGARCH64_R19
60   Ветка UNW_LOONGARCH64_R20
61   Ветка UNW_LOONGARCH64_R21
62   Ветка UNW_LOONGARCH64_R22
63   Ветка UNW_LOONGARCH64_R23
64   Ветка UNW_LOONGARCH64_R24
65   Ветка UNW_LOONGARCH64_R25
66   Ветка UNW_LOONGARCH64_R26
67   Ветка UNW_LOONGARCH64_R27
68   Ветка UNW_LOONGARCH64_R28
69   Ветка UNW_LOONGARCH64_R29
70   Ветка UNW_LOONGARCH64_R30
71   Ветка UNW_LOONGARCH64_R31
72   Ветка UNW_LOONGARCH64_PC
73     Записывает в loc значение c->dwarf.loc[reg - UNW_LOONGARCH64_R0]
74     Выходит из ближайшего цикла или switch — break;
76   Ветка default
77     Выходит из ближайшего цикла или switch — break;
80 Вызывает memset (sloc, 0, sizeof (*sloc))
82 Если (DWARF_IS_NULL_LOC (loc))
84   Записывает в sloc->type значение UNW_SLT_NONE
85   Возвращает 0
88 Ветка препроцессора — #if !defined(UNW_LOCAL_ONLY)
89   Если (DWARF_IS_REG_LOC (loc))
91     Записывает в sloc->type значение UNW_SLT_REG
92     Записывает в sloc->u.regnum значение DWARF_GET_LOC (loc)
94   Фрагмент с неоднозначным синтаксисом — else
97 Записывает в sloc->type значение UNW_SLT_MEMORY
98 Записывает в sloc->u.addr значение DWARF_GET_LOC (loc)
100 Возвращает 0
```

<a id="sym-1608262"></a>

## define_lock

Source/ThirdParty/Android/libunwind/libunwind/src/loongarch64/Gglobal.c, строка 29 · prototype

```
HIDDEN define_lock(loongarch64_lock)
```

Реализация для этой записи пока не установлена.

<a id="sym-1608263"></a>

## tdep_init

Source/ThirdParty/Android/libunwind/libunwind/src/loongarch64/Gglobal.c, строка 33 · function

```
HIDDEN void tdep_init(void)
```

AST · строки 33–58

```
35 Объявляет — intrmask_t saved_mask;
37 Вызывает sigfillset (&unwi_full_mask)
39 Вызывает lock_acquire (&loongarch64_lock, saved_mask)
41 Если (tdep_init_done)
43   Переходит к метке — goto out;
45 Вызывает mi_init ()
47 Вызывает dwarf_init ()
49 Ветка препроцессора — #ifndef UNW_REMOTE_ONLY
50   Вызывает tdep_init_mem_validate ()
52   Вызывает loongarch64_local_addr_space_init ()
54 Записывает в tdep_init_done значение 1
56 Операция — out: lock_release (&loongarch64_lock, saved_mask);
```

<a id="sym-1608264"></a>

## uc_addr

Source/ThirdParty/Android/libunwind/libunwind/src/loongarch64/Ginit.c, строка 46 · function

```
void * uc_addr(ucontext_t * uc,int reg)
```

AST · строки 46–54

```
48 Если (reg >= UNW_LOONGARCH64_R0 && reg <= UNW_LOONGARCH64_R31)
49   Возвращает &uc->uc_mcontext.__gregs[reg - UNW_LOONGARCH64_R0]
50 Иначе
50   Если (reg == UNW_LOONGARCH64_PC)
51     Возвращает &uc->uc_mcontext.__pc
52   Иначе
53     Возвращает NULL
```

<a id="sym-1608265"></a>

## tdep_uc_addr

Source/ThirdParty/Android/libunwind/libunwind/src/loongarch64/Ginit.c, строка 59 · function

```
HIDDEN void * tdep_uc_addr(ucontext_t * uc,int reg)
```

AST · строки 59–62

```
61 Возвращает uc_addr (uc, reg)
```

<a id="sym-1608266"></a>

## put_unwind_info

Source/ThirdParty/Android/libunwind/libunwind/src/loongarch64/Ginit.c, строка 67 · function

```
void put_unwind_info(unw_addr_space_t as,unw_proc_info_t * proc_info,void * arg)
```

AST · строки 67–70

```
68 Пустое тело функции.
```

<a id="sym-1608267"></a>

## get_dyn_info_list_addr

Source/ThirdParty/Android/libunwind/libunwind/src/loongarch64/Ginit.c, строка 73 · function

```
int get_dyn_info_list_addr(unw_addr_space_t as,unw_word_t * dyn_info_list_addr,void * arg)
```

AST · строки 73–84

```
76 Ветка препроцессора — #ifndef UNW_LOCAL_ONLY
77   Операция — # pragma weak _U_dyn_info_list_addr
78   Если (!_U_dyn_info_list_addr)
79     Возвращает -UNW_ENOINFO
82 Записывает в *dyn_info_list_addr значение _U_dyn_info_list_addr ()
83 Возвращает 0
```

<a id="sym-1608268"></a>

## do_pipe2

Source/ThirdParty/Android/libunwind/libunwind/src/loongarch64/Ginit.c, строка 93 · function

```
void do_pipe2(int pipefd[2])
```

AST · строки 93–96

```
95 Вызывает pipe2 (pipefd, O_CLOEXEC | O_NONBLOCK)
```

<a id="sym-1608269"></a>

## set_pipe_flags

Source/ThirdParty/Android/libunwind/libunwind/src/loongarch64/Ginit.c, строка 99 · function

```
void set_pipe_flags(int fd)
```

AST · строки 99–109

```
101 Объявляет — int fd_flags = fcntl (fd, F_GETFD, 0);
102 Объявляет — int status_flags = fcntl (fd, F_GETFL, 0);
104 Обновляет fd_flags операцией |= с FD_CLOEXEC
105 Вызывает fcntl (fd, F_SETFD, fd_flags)
107 Обновляет status_flags операцией |= с O_NONBLOCK
108 Вызывает fcntl (fd, F_SETFL, status_flags)
```

<a id="sym-1608270"></a>

## do_pipe2

Source/ThirdParty/Android/libunwind/libunwind/src/loongarch64/Ginit.c, строка 112 · function

```
void do_pipe2(int pipefd[2])
```

AST · строки 112–117

```
114 Вызывает pipe (pipefd)
115 Вызывает set_pipe_flags(pipefd[0])
116 Вызывает set_pipe_flags(pipefd[1])
```

<a id="sym-1608271"></a>

## open_pipe

Source/ThirdParty/Android/libunwind/libunwind/src/loongarch64/Ginit.c, строка 121 · function

```
void open_pipe(void)
```

AST · строки 121–129

```
123 Если (mem_validate_pipe[0] != -1)
124   Вызывает close (mem_validate_pipe[0])
125 Если (mem_validate_pipe[1] != -1)
126   Вызывает close (mem_validate_pipe[1])
128 Вызывает do_pipe2 (mem_validate_pipe)
```

<a id="sym-1608272"></a>

## write_validate

Source/ThirdParty/Android/libunwind/libunwind/src/loongarch64/Ginit.c, строка 133 · function

```
ALWAYS_INLINE int write_validate(void * addr)
```

AST · строки 133–159

```
135 Объявляет — int ret = -1;
136 Объявляет — ssize_t bytes = 0;
138 Тело цикла — do
140   Объявляет — char buf;
141   Записывает в bytes значение read (mem_validate_pipe[0], &buf, 1)
138 Условие продолжения — ( errno == EINTR )
145 Объявляет — int valid_read = (bytes > 0 || errno == EAGAIN || errno == EWOULDBLOCK);
146 Если (!valid_read)
149   Вызывает open_pipe ()
152 Тело цикла — do
154   Записывает в ret значение write (mem_validate_pipe[1], addr, 1)
152 Условие продолжения — ( errno == EINTR )
158 Возвращает ret
```

<a id="sym-1608273"></a>

## msync_validate

Source/ThirdParty/Android/libunwind/libunwind/src/loongarch64/Ginit.c, строка 162 · function

```
int msync_validate(void * addr,size_t len)
```

AST · строки 162–170

```
164 Если (msync (addr, len, MS_ASYNC) != 0)
166   Возвращает -1
169 Возвращает write_validate (addr)
```

<a id="sym-1608274"></a>

## mincore_validate

Source/ThirdParty/Android/libunwind/libunwind/src/loongarch64/Ginit.c, строка 173 · function

```
int mincore_validate(void * addr,size_t len)
```

AST · строки 173–185

```
175 Объявляет — unsigned char mvec[2];
179 Если (mincore (addr, len, (unsigned char *)mvec) != 0)
181   Возвращает -1
184 Возвращает write_validate (addr)
```

<a id="sym-1608275"></a>

## tdep_init_mem_validate

Source/ThirdParty/Android/libunwind/libunwind/src/loongarch64/Ginit.c, строка 193 · function

```
HIDDEN void tdep_init_mem_validate(void)
```

AST с фрагментами · строки 193–215

```
195 Вызывает open_pipe ()
197 Ветка препроцессора — #ifdef HAVE_MINCORE
198   Объявляет — unsigned char present = 1;
199   Объявляет — unw_word_t addr = PAGE_START((unw_word_t)&present);
200   Объявляет — unsigned char mvec[1];
201   Объявляет — int ret;
202   Цикл с условием — while ((ret = mincore ((void*)addr, PAGE_SIZE, (unsigned char *)mvec)) == -1 && errno == EAGAIN)
204   Если (ret == 0)
206     Вызывает Debug(1, "using mincore to validate memory\n")
207     Записывает в mem_validate_func значение mincore_validate
209   Фрагмент с неоднозначным синтаксисом — else
212 Вызывает Debug(1, "using msync to validate memory\n")
213 Записывает в mem_validate_func значение msync_validate
```

<a id="sym-1608276"></a>

## is_cached_valid_mem

Source/ThirdParty/Android/libunwind/libunwind/src/loongarch64/Ginit.c, строка 225 · function

```
int is_cached_valid_mem(unw_word_t addr)
```

AST · строки 225–234

```
227 Объявляет — int i;
228 Цикл — for (i = 0; i < NLGA; i++)
230   Если (addr == last_good_addr[i])
231     Возвращает 1
233 Возвращает 0
```

<a id="sym-1608277"></a>

## cache_valid_mem

Source/ThirdParty/Android/libunwind/libunwind/src/loongarch64/Ginit.c, строка 237 · function

```
void cache_valid_mem(unw_word_t addr)
```

AST · строки 237–253

```
239 Объявляет — int i, victim;
240 Записывает в victim значение lga_victim
241 Цикл — for (i = 0; i < NLGA; i++)
242   Если (last_good_addr[victim] == 0)
243     Записывает в last_good_addr[victim] значение addr
244     Завершает вызов без значения
246   Записывает в victim значение (victim + 1) % NLGA
250 Записывает в last_good_addr[victim] значение addr
251 Записывает в victim значение (victim + 1) % NLGA
252 Записывает в lga_victim значение victim
```

<a id="sym-1608278"></a>

## is_cached_valid_mem

Source/ThirdParty/Android/libunwind/libunwind/src/loongarch64/Ginit.c, строка 261 · function

```
int is_cached_valid_mem(unw_word_t addr)
```

AST · строки 261–270

```
263 Объявляет — int i;
264 Цикл — for (i = 0; i < NLGA; i++)
266   Если (addr == atomic_load(&last_good_addr[i]))
267     Возвращает 1
269 Возвращает 0
```

<a id="sym-1608279"></a>

## cache_valid_mem

Source/ThirdParty/Android/libunwind/libunwind/src/loongarch64/Ginit.c, строка 273 · function

```
void cache_valid_mem(unw_word_t addr)
```

AST · строки 273–289

```
275 Объявляет — int i, victim;
276 Записывает в victim значение atomic_load(&lga_victim)
277 Объявляет — unw_word_t zero = 0;
278 Цикл — for (i = 0; i < NLGA; i++)
279   Если (atomic_compare_exchange_strong(&last_good_addr[victim], &zero, addr))
280     Завершает вызов без значения
282   Записывает в victim значение (victim + 1) % NLGA
286 Вызывает atomic_store(&last_good_addr[victim], addr)
287 Записывает в victim значение (victim + 1) % NLGA
288 Вызывает atomic_store(&lga_victim, victim)
```

<a id="sym-1608280"></a>

## validate_mem

Source/ThirdParty/Android/libunwind/libunwind/src/loongarch64/Ginit.c, строка 293 · function

```
int validate_mem(unw_word_t addr)
```

AST · строки 293–316

```
295 Объявляет — size_t len;
297 Если (PAGE_START(addr + sizeof (unw_word_t) - 1) == PAGE_START(addr))
298   Записывает в len значение PAGE_SIZE
299 Иначе
300   Записывает в len значение PAGE_SIZE * 2
302 Записывает в addr значение PAGE_START(addr)
304 Если (addr == 0)
305   Возвращает -1
307 Если (is_cached_valid_mem(addr))
308   Возвращает 0
310 Если (mem_validate_func ((void *) addr, len) == -1)
311   Возвращает -1
313 Вызывает cache_valid_mem(addr)
315 Возвращает 0
```

<a id="sym-1608281"></a>

## access_mem

Source/ThirdParty/Android/libunwind/libunwind/src/loongarch64/Ginit.c, строка 319 · function

```
int access_mem(unw_addr_space_t as,unw_word_t addr,unw_word_t * val,int write,void * arg)
```

AST · строки 319–340

```
322 Если (unlikely (write))
324   Вызывает Debug (16, "mem[%llx] <- %llx\n", (long long) addr, (long long) *val)
325   Записывает в *(unw_word_t *) (intptr_t) addr значение *val
327 Иначе
330   Объявляет — const struct cursor *c = (const struct cursor *)arg;
331   Если (likely (c != NULL) && unlikely (c->validate) && unlikely (validate_mem (addr)))
333     Вызывает Debug (16, "mem[%016lx] -> invalid\n", addr)
334     Возвращает -1
336   Записывает в *val значение *(unw_word_t *) (intptr_t) addr
337   Вызывает Debug (16, "mem[%llx] -> %llx\n", (long long) addr, (long long) *val)
339 Возвращает 0
```

<a id="sym-1608282"></a>

## access_reg

Source/ThirdParty/Android/libunwind/libunwind/src/loongarch64/Ginit.c, строка 343 · function

```
int access_reg(unw_addr_space_t as,unw_regnum_t reg,unw_word_t * val,int write,void * arg)
```

AST · строки 343–371

```
346 Объявляет — unw_word_t *addr;
347 Объявляет — ucontext_t *uc = ((struct cursor *)arg)->uc;
349 Если (unw_is_fpreg (reg))
350   Переходит к метке — goto badreg;
352 Вызывает Debug (16, "reg = %s\n", unw_regname (reg))
353 Если (!(addr = uc_addr (uc, reg)))
354   Переходит к метке — goto badreg;
356 Если (write)
358   Записывает в *(unw_word_t *) (intptr_t) addr значение (unw_word_t) *val
359   Вызывает Debug (12, "%s <- %llx\n", unw_regname (reg), (long long) *val)
361 Иначе
363   Записывает в *val значение (unw_word_t) *(unw_word_t *) (intptr_t) addr
364   Вызывает Debug (12, "%s -> %llx\n", unw_regname (reg), (long long) *val)
366 Возвращает 0
368 Операция — badreg: Debug (1, "bad register number %u\n", reg);
370 Возвращает -UNW_EBADREG
```

<a id="sym-1608283"></a>

## access_fpreg

Source/ThirdParty/Android/libunwind/libunwind/src/loongarch64/Ginit.c, строка 374 · function

```
int access_fpreg(unw_addr_space_t as,unw_regnum_t reg,unw_fpreg_t * val,int write,void * arg)
```

AST · строки 374–378

```
377 Возвращает 0
```

<a id="sym-1608284"></a>

## get_static_proc_name

Source/ThirdParty/Android/libunwind/libunwind/src/loongarch64/Ginit.c, строка 381 · function

```
int get_static_proc_name(unw_addr_space_t as,unw_word_t ip,char * buf,size_t buf_len,unw_word_t * offp,void * arg)
```

AST · строки 381–386

```
385 Возвращает elf_w (get_proc_name) (as, getpid (), ip, buf, buf_len, offp)
```

<a id="sym-1608285"></a>

## loongarch64_local_addr_space_init

Source/ThirdParty/Android/libunwind/libunwind/src/loongarch64/Ginit.c, строка 389 · function

```
HIDDEN void loongarch64_local_addr_space_init(void)
```

AST · строки 389–403

```
391 Вызывает memset (&local_addr_space, 0, sizeof (local_addr_space))
393 Записывает в local_addr_space.caching_policy значение UNW_CACHE_GLOBAL
394 Записывает в local_addr_space.acc.find_proc_info значение dwarf_find_proc_info
395 Записывает в local_addr_space.acc.put_unwind_info значение put_unwind_info
396 Записывает в local_addr_space.acc.get_dyn_info_list_addr значение get_dyn_info_list_addr
397 Записывает в local_addr_space.acc.access_mem значение access_mem
398 Записывает в local_addr_space.acc.access_reg значение access_reg
399 Записывает в local_addr_space.acc.access_fpreg значение access_fpreg
400 Записывает в local_addr_space.acc.resume значение loongarch64_local_resume
401 Записывает в local_addr_space.acc.get_proc_name значение get_static_proc_name
402 Вызывает unw_flush_cache (&local_addr_space, 0, 0)
```

<a id="sym-1608286"></a>

## unw_init_local

Source/ThirdParty/Android/libunwind/libunwind/src/loongarch64/Ginit_local.c, строка 32 · function

```
int unw_init_local(unw_cursor_t * cursor,ucontext_t * uc)
```

AST · строки 32–35

```
34 Возвращает -UNW_EINVAL
```

<a id="sym-1608287"></a>

## unw_init_local_common

Source/ThirdParty/Android/libunwind/libunwind/src/loongarch64/Ginit_local.c, строка 40 · function

```
int unw_init_local_common(unw_cursor_t * cursor,ucontext_t * uc,unsigned use_prev_instr)
```

AST · строки 40–55

```
42 Объявляет — struct cursor *c = (struct cursor *) cursor;
44 Если (!atomic_load(&tdep_init_done))
45   Вызывает tdep_init ()
47 Вызывает Debug (1, "(cursor=%p)\n", c)
49 Записывает в c->dwarf.as значение unw_local_addr_space
50 Записывает в c->dwarf.as_arg значение c
51 Записывает в c->uc значение uc
52 Записывает в c->validate значение 0
54 Возвращает common_init (c, use_prev_instr)
```

<a id="sym-1608288"></a>

## unw_init_local

Source/ThirdParty/Android/libunwind/libunwind/src/loongarch64/Ginit_local.c, строка 58 · function

```
int unw_init_local(unw_cursor_t * cursor,ucontext_t * uc)
```

Возвращает результат unw_init_local_common с аргументами cursor, uc, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает unw_init_local_common(cursor, uc, 1)
```

<a id="sym-1608289"></a>

## unw_init_local2

Source/ThirdParty/Android/libunwind/libunwind/src/loongarch64/Ginit_local.c, строка 64 · function

```
int unw_init_local2(unw_cursor_t * cursor,ucontext_t * uc,int flag)
```

AST · строки 64–78

```
66 Если (!flag)
68   Возвращает unw_init_local_common(cursor, uc, 1)
70 Иначе
70   Если (flag == UNW_INIT_SIGNAL_FRAME)
72     Возвращает unw_init_local_common(cursor, uc, 0)
74   Иначе
76     Возвращает -UNW_EINVAL
```

<a id="sym-1608290"></a>

## unw_init_remote

Source/ThirdParty/Android/libunwind/libunwind/src/loongarch64/Ginit_remote.c, строка 30 · function

```
int unw_init_remote(unw_cursor_t * cursor,unw_addr_space_t as,void * as_arg)
```

AST · строки 30–56

```
32 Ветка препроцессора — #ifdef UNW_LOCAL_ONLY
33   Возвращает -UNW_EINVAL
34   Ветка препроцессора — #else /* !UNW_LOCAL_ONLY */
35     Объявляет — struct cursor *c = (struct cursor *) cursor;
37     Если (!tdep_init_done)
38       Вызывает tdep_init ()
40     Вызывает Debug (1, "(cursor=%p)\n", c)
42     Записывает в c->dwarf.as значение as
43     Если (as == unw_local_addr_space)
45       Записывает в c->dwarf.as_arg значение c
46       Записывает в c->uc значение as_arg
48     Иначе
50       Записывает в c->dwarf.as_arg значение as_arg
51       Записывает в c->uc значение 0
54     Возвращает common_init (c, 0)
```

<a id="sym-1608291"></a>

## unw_is_signal_frame

Source/ThirdParty/Android/libunwind/libunwind/src/loongarch64/Gis_signal_frame.c, строка 41 · function

```
int unw_is_signal_frame(unw_cursor_t * cursor)
```

AST · строки 41–71

```
43 Объявляет — struct cursor *c = (struct cursor *) cursor;
44 Объявляет — unw_word_t w0, w1, ip;
45 Объявляет — unw_addr_space_t as;
46 Объявляет — unw_accessors_t *a;
47 Объявляет — void *arg;
48 Объявляет — int ret;
50 Записывает в as значение c->dwarf.as
51 Записывает в a значение unw_get_accessors (as)
52 Записывает в arg значение c->dwarf.as_arg
54 Записывает в ip значение c->dwarf.ip
57 Если ((ret = (*a->access_mem) (as, ip + 4, &w1, 0, arg)) < 0)
58   Возвращает ret
61 Если ((ret = (*a->access_mem) (as, ip, &w0, 0, arg)) < 0)
62   Возвращает ret
64 Если ((w1 & 0xffffffff) == SIGRETURN_W1 && (w0 & 0xffffffff) == SIGRETURN_W0)
66   Вызывает Debug (8, "cursor at signal frame\n")
67   Возвращает 1
70 Возвращает 0
```

<a id="sym-1608292"></a>

## unw_reg_states_iterate

Source/ThirdParty/Android/libunwind/libunwind/src/loongarch64/Greg_states_iterate.c, строка 31 · function

```
int unw_reg_states_iterate(unw_cursor_t * cursor,unw_reg_states_callback cb,void * token)
```

AST · строки 31–37

```
34 Объявляет — struct cursor *c = (struct cursor *) cursor;
36 Возвращает dwarf_reg_states_iterate (&c->dwarf, cb, token)
```

<a id="sym-1608293"></a>

## tdep_access_reg

Source/ThirdParty/Android/libunwind/libunwind/src/loongarch64/Gregs.c, строка 31 · function

```
HIDDEN int tdep_access_reg(struct cursor * c,unw_regnum_t reg,unw_word_t * valp,int write)
```

AST · строки 31–100

```
34 Объявляет — dwarf_loc_t loc = DWARF_NULL_LOC;
36 Выбор ветви — switch (reg)
38   Ветка UNW_LOONGARCH64_R0
39   Ветка UNW_LOONGARCH64_R1
40   Ветка UNW_LOONGARCH64_R2
42   Ветка UNW_LOONGARCH64_R4
43   Ветка UNW_LOONGARCH64_R5
44   Ветка UNW_LOONGARCH64_R6
45   Ветка UNW_LOONGARCH64_R7
46   Ветка UNW_LOONGARCH64_R8
47   Ветка UNW_LOONGARCH64_R9
48   Ветка UNW_LOONGARCH64_R10
49   Ветка UNW_LOONGARCH64_R11
50   Ветка UNW_LOONGARCH64_R12
51   Ветка UNW_LOONGARCH64_R13
52   Ветка UNW_LOONGARCH64_R14
53   Ветка UNW_LOONGARCH64_R15
54   Ветка UNW_LOONGARCH64_R16
55   Ветка UNW_LOONGARCH64_R17
56   Ветка UNW_LOONGARCH64_R18
57   Ветка UNW_LOONGARCH64_R19
58   Ветка UNW_LOONGARCH64_R20
59   Ветка UNW_LOONGARCH64_R21
60   Ветка UNW_LOONGARCH64_R22
61   Ветка UNW_LOONGARCH64_R23
62   Ветка UNW_LOONGARCH64_R24
63   Ветка UNW_LOONGARCH64_R25
64   Ветка UNW_LOONGARCH64_R26
65   Ветка UNW_LOONGARCH64_R27
66   Ветка UNW_LOONGARCH64_R28
67   Ветка UNW_LOONGARCH64_R29
68   Ветка UNW_LOONGARCH64_R30
69   Ветка UNW_LOONGARCH64_R31
70     Записывает в loc значение c->dwarf.loc[reg - UNW_LOONGARCH64_R0]
71     Выходит из ближайшего цикла или switch — break;
73   Ветка UNW_LOONGARCH64_PC
74     Если (write)
76       Вызывает Debug (16, "pc is now 0x%lx\n", *valp)
77       Записывает в c->dwarf.ip значение *valp
79     Записывает в loc значение c->dwarf.loc[reg]
80     Выходит из ближайшего цикла или switch — break;
81   Ветка UNW_TDEP_SP
82   Ветка UNW_LOONGARCH64_CFA
83     Если (write)
84       Возвращает -UNW_EREADONLYREG
85     Записывает в *valp значение c->dwarf.cfa
86     Возвращает 0
90   Ветка default
91     Вызывает Debug (1, "bad register number %u\n", reg)
92     Возвращает -UNW_EBADREG
95 Если (write)
96   Возвращает dwarf_put (&c->dwarf, loc, *valp)
97 Иначе
98   Возвращает dwarf_get (&c->dwarf, loc, valp)
```

<a id="sym-1608294"></a>

## tdep_access_fpreg

Source/ThirdParty/Android/libunwind/libunwind/src/loongarch64/Gregs.c, строка 105 · function

```
HIDDEN int tdep_access_fpreg(struct cursor * c,unw_regnum_t reg,unw_fpreg_t * valp,int write)
```

AST · строки 105–109

```
108 Возвращает -UNW_EBADREG
```

<a id="sym-1608295"></a>

## loongarch64_local_resume

Source/ThirdParty/Android/libunwind/libunwind/src/loongarch64/Gresume.c, строка 35 · function

```
HIDDEN int loongarch64_local_resume(unw_addr_space_t as,unw_cursor_t * cursor,void * arg)
```

AST · строки 35–91

```
37 Объявляет — struct cursor *c = (struct cursor *) cursor;
38 Объявляет — unw_tdep_context_t *uc = c->uc;
40 Если (c->sigcontext_format == LOONGARCH64_SCF_NONE)
44   Объявляет — unsigned long sp = uc->uc_mcontext.__gregs[3];
45   Объявляет — unsigned long ra = uc->uc_mcontext.__gregs[1];
47   Операция — asm volatile ( "move $t0, %0\n" "move $t1, %1\n" "move $t2, %2\n" "ld.d $fp, $t0, 22*8\n" "ld.d $s0, $t0, 23*8\n" "ld.d $s1, $t0, 24*8\n" "ld.d $s2, $t0, 25*8\n" "ld.d $s3, $t0, 26*8\n" "ld.d $s4, $t0, 27*8\n" "ld.d $s5, $t0, 28*8\n" "ld.d $s6, $t0, 29*8\n" "ld.d $s7, $t0, 30*8\n" "ld.d $s8, $t0, 31*8\n" "move $ra, $t2\n" "move $sp, $t1\n" "jirl $r0, $ra, 0\n" : : "r" (uc->uc_mcontext.__gregs), "r" (sp), "r" (ra) )
70 Иначе
72   Объявляет — int i;
73   Объявляет — struct sigcontext *sc = (struct sigcontext *) c->sigcontext_addr;
75   Записывает в sc->sc_pc значение c->dwarf.ip
76   Цикл — for (i = UNW_LOONGARCH64_R0; i <= UNW_LOONGARCH64_R31; i++)
77     Записывает в sc->sc_regs[i] значение uc->uc_mcontext.__gregs[i]
79   Вызывает Debug (8, "resuming at ip=0x%lx via sigreturn() (trampoline @ 0x%lx, sp @ 0x%lx)\n", c->dwarf.ip, c->sigcontext_pc, c->sigcontext_sp)
82   Операция — asm volatile ( "move $sp, %0\n" "jirl $r0, %1, 0\n" : : "r" (c->sigcontext_sp), "r" (c->sigcontext_pc) )
88 Вызывает unreachable()
90 Возвращает -UNW_EINVAL
```

<a id="sym-1608296"></a>

## establish_machine_state

Source/ThirdParty/Android/libunwind/libunwind/src/loongarch64/Gresume.c, строка 96 · function

```
void establish_machine_state(struct cursor * c)
```

AST · строки 96–111

```
98 Объявляет — unw_addr_space_t as = c->dwarf.as;
99 Объявляет — void *arg = c->dwarf.as_arg;
100 Объявляет — unw_word_t val;
101 Объявляет — int reg;
103 Вызывает Debug (8, "copying out cursor state\n")
105 Цикл — for (reg = UNW_LOONGARCH64_R0; reg <= UNW_LOONGARCH64_R31; reg++)
107   Вызывает Debug (16, "copying %s %d\n", unw_regname (reg), reg)
108   Если (tdep_access_reg (c, reg, &val, 0) >= 0)
109     Вызывает as->acc.access_reg (as, reg, &val, 1, arg)
```

<a id="sym-1608297"></a>

## unw_resume

Source/ThirdParty/Android/libunwind/libunwind/src/loongarch64/Gresume.c, строка 114 · function

```
int unw_resume(unw_cursor_t * cursor)
```

AST · строки 114–132

```
116 Объявляет — struct cursor *c = (struct cursor *) cursor;
118 Вызывает Debug (1, "(cursor=%p)\n", c)
120 Если (!c->dwarf.ip)
124   Вызывает Debug (1, "refusing to resume execution at address 0\n")
125   Возвращает -UNW_EINVAL
128 Вызывает establish_machine_state (c)
130 Возвращает (*c->dwarf.as->acc.resume) (c->dwarf.as, (unw_cursor_t *) c, c->dwarf.as_arg)
```

<a id="sym-1608298"></a>

## loongarch64_handle_signal_frame

Source/ThirdParty/Android/libunwind/libunwind/src/loongarch64/Gstep.c, строка 31 · function

```
int loongarch64_handle_signal_frame(unw_cursor_t * cursor)
```

AST · строки 31–118

```
33 Объявляет — struct cursor *c = (struct cursor *) cursor;
34 Объявляет — unw_word_t sc_addr, sp_addr = c->dwarf.cfa;
35 Объявляет — unw_word_t ra, fp;
36 Объявляет — int i, ret;
38 Если (unw_is_signal_frame (cursor))
39   Записывает в sc_addr значение sp_addr + LINUX_SF_TRAMP_SIZE + sizeof (siginfo_t) + LINUX_UC_MCONTEXT_OFF
41 Иначе
42   Записывает в c->sigcontext_format значение LOONGARCH64_SCF_NONE
43   Возвращает -UNW_EUNSPEC
46 Записывает в c->sigcontext_addr значение sc_addr
50 Записывает в c->sigcontext_sp значение c->dwarf.cfa
51 Записывает в c->sigcontext_pc значение c->dwarf.ip
52 Записывает в c->sigcontext_format значение LOONGARCH64_SCF_LINUX_RT_SIGFRAME
54 Цикл — for (i = 0; i < DWARF_NUM_PRESERVED_REGS; ++i)
55   Записывает в c->dwarf.loc[i] значение DWARF_NULL_LOC
61 Записывает в c->dwarf.loc[UNW_LOONGARCH64_R0] значение DWARF_LOC (sc_addr + LINUX_SC_R0_OFF, 0)
62 Записывает в c->dwarf.loc[UNW_LOONGARCH64_R1] значение DWARF_LOC (sc_addr + LINUX_SC_R1_OFF, 0)
63 Записывает в c->dwarf.loc[UNW_LOONGARCH64_R2] значение DWARF_LOC (sc_addr + LINUX_SC_R2_OFF, 0)
64 Записывает в c->dwarf.loc[UNW_LOONGARCH64_R3] значение DWARF_LOC (sc_addr + LINUX_SC_R3_OFF, 0)
65 Записывает в c->dwarf.loc[UNW_LOONGARCH64_R4] значение DWARF_LOC (sc_addr + LINUX_SC_R4_OFF, 0)
66 Записывает в c->dwarf.loc[UNW_LOONGARCH64_R5] значение DWARF_LOC (sc_addr + LINUX_SC_R5_OFF, 0)
67 Записывает в c->dwarf.loc[UNW_LOONGARCH64_R6] значение DWARF_LOC (sc_addr + LINUX_SC_R6_OFF, 0)
68 Записывает в c->dwarf.loc[UNW_LOONGARCH64_R7] значение DWARF_LOC (sc_addr + LINUX_SC_R7_OFF, 0)
69 Записывает в c->dwarf.loc[UNW_LOONGARCH64_R8] значение DWARF_LOC (sc_addr + LINUX_SC_R8_OFF, 0)
70 Записывает в c->dwarf.loc[UNW_LOONGARCH64_R9] значение DWARF_LOC (sc_addr + LINUX_SC_R9_OFF, 0)
71 Записывает в c->dwarf.loc[UNW_LOONGARCH64_R10] значение DWARF_LOC (sc_addr + LINUX_SC_R10_OFF, 0)
72 Записывает в c->dwarf.loc[UNW_LOONGARCH64_R11] значение DWARF_LOC (sc_addr + LINUX_SC_R11_OFF, 0)
73 Записывает в c->dwarf.loc[UNW_LOONGARCH64_R12] значение DWARF_LOC (sc_addr + LINUX_SC_R12_OFF, 0)
74 Записывает в c->dwarf.loc[UNW_LOONGARCH64_R13] значение DWARF_LOC (sc_addr + LINUX_SC_R13_OFF, 0)
75 Записывает в c->dwarf.loc[UNW_LOONGARCH64_R14] значение DWARF_LOC (sc_addr + LINUX_SC_R14_OFF, 0)
76 Записывает в c->dwarf.loc[UNW_LOONGARCH64_R15] значение DWARF_LOC (sc_addr + LINUX_SC_R15_OFF, 0)
77 Записывает в c->dwarf.loc[UNW_LOONGARCH64_R16] значение DWARF_LOC (sc_addr + LINUX_SC_R16_OFF, 0)
78 Записывает в c->dwarf.loc[UNW_LOONGARCH64_R17] значение DWARF_LOC (sc_addr + LINUX_SC_R17_OFF, 0)
79 Записывает в c->dwarf.loc[UNW_LOONGARCH64_R18] значение DWARF_LOC (sc_addr + LINUX_SC_R18_OFF, 0)
80 Записывает в c->dwarf.loc[UNW_LOONGARCH64_R19] значение DWARF_LOC (sc_addr + LINUX_SC_R19_OFF, 0)
81 Записывает в c->dwarf.loc[UNW_LOONGARCH64_R20] значение DWARF_LOC (sc_addr + LINUX_SC_R20_OFF, 0)
82 Записывает в c->dwarf.loc[UNW_LOONGARCH64_R21] значение DWARF_LOC (sc_addr + LINUX_SC_R21_OFF, 0)
83 Записывает в c->dwarf.loc[UNW_LOONGARCH64_R22] значение DWARF_LOC (sc_addr + LINUX_SC_R22_OFF, 0)
84 Записывает в c->dwarf.loc[UNW_LOONGARCH64_R23] значение DWARF_LOC (sc_addr + LINUX_SC_R23_OFF, 0)
85 Записывает в c->dwarf.loc[UNW_LOONGARCH64_R24] значение DWARF_LOC (sc_addr + LINUX_SC_R24_OFF, 0)
86 Записывает в c->dwarf.loc[UNW_LOONGARCH64_R25] значение DWARF_LOC (sc_addr + LINUX_SC_R25_OFF, 0)
87 Записывает в c->dwarf.loc[UNW_LOONGARCH64_R26] значение DWARF_LOC (sc_addr + LINUX_SC_R26_OFF, 0)
88 Записывает в c->dwarf.loc[UNW_LOONGARCH64_R27] значение DWARF_LOC (sc_addr + LINUX_SC_R27_OFF, 0)
89 Записывает в c->dwarf.loc[UNW_LOONGARCH64_R28] значение DWARF_LOC (sc_addr + LINUX_SC_R28_OFF, 0)
90 Записывает в c->dwarf.loc[UNW_LOONGARCH64_R29] значение DWARF_LOC (sc_addr + LINUX_SC_R29_OFF, 0)
91 Записывает в c->dwarf.loc[UNW_LOONGARCH64_R30] значение DWARF_LOC (sc_addr + LINUX_SC_R30_OFF, 0)
92 Записывает в c->dwarf.loc[UNW_LOONGARCH64_R31] значение DWARF_LOC (sc_addr + LINUX_SC_R31_OFF, 0)
93 Записывает в c->dwarf.loc[UNW_LOONGARCH64_PC] значение DWARF_LOC (sc_addr + LINUX_SC_PC_OFF, 0)
96 Вызывает dwarf_get (&c->dwarf, c->dwarf.loc[UNW_LOONGARCH64_R3], &c->dwarf.cfa)
98 Если ((ret = dwarf_get(&c->dwarf, DWARF_LOC(sc_addr + LINUX_SC_PC_OFF, 0), &c->dwarf.ip)) < 0)
100   Возвращает ret
102 Если ((ret = dwarf_get(&c->dwarf, DWARF_LOC(sc_addr + LINUX_SC_R1_OFF, 0), &ra)) < 0)
104   Возвращает ret
105 Если ((ret = dwarf_get(&c->dwarf, DWARF_LOC(sc_addr + LINUX_SC_R22_OFF, 0), &fp)) < 0)
107   Возвращает ret
109 Вызывает Debug (2, "SH (ip=0x%016llx, ra=0x%016llx, sp=0x%016llx, fp=0x%016llx)\n", (unsigned long long)c->dwarf.ip, (unsigned long long)ra, (unsigned long long)c->dwarf.cfa, (unsigned long long)fp)
113 Записывает в c->dwarf.pi_valid значение 0
114 Записывает в c->dwarf.use_prev_instr значение 0
116 Возвращает 1
```

<a id="sym-1608299"></a>

## unw_step

Source/ThirdParty/Android/libunwind/libunwind/src/loongarch64/Gstep.c, строка 121 · function

```
int unw_step(unw_cursor_t * cursor)
```

AST · строки 121–148

```
123 Объявляет — struct cursor *c = (struct cursor *) cursor;
124 Объявляет — int validate = c->validate;
125 Объявляет — int ret;
127 Вызывает Debug (1, "(cursor=%p, ip=0x%016lx, sp=0x%016lx)\n", c, c->dwarf.ip, c->dwarf.cfa)
130 Записывает в ret значение unw_is_signal_frame (cursor)
131 Если (ret > 0)
132   Возвращает loongarch64_handle_signal_frame (cursor)
135 Записывает в ret значение dwarf_step (&c->dwarf)
138 Записывает в c->validate значение validate
140 Если (unlikely (ret == -UNW_ESTOPUNWIND))
141   Возвращает ret
144 Если (unlikely (ret < 0))
145   Возвращает 0
147 Возвращает (c->dwarf.ip == 0) ? 0 : 1
```

<a id="sym-1608300"></a>

## unw_is_fpreg

Source/ThirdParty/Android/libunwind/libunwind/src/loongarch64/is_fpreg.c, строка 31 · function

```
int unw_is_fpreg(int regnum)
```

AST · строки 31–35

```
34 Возвращает 0
```

<a id="sym-1608301"></a>

## unw_regname

Source/ThirdParty/Android/libunwind/libunwind/src/loongarch64/regname.c, строка 44 · function

```
const char * unw_regname(unw_regnum_t reg)
```

AST · строки 44–50

```
46 Если (reg < (unw_regnum_t) ARRAY_SIZE (regname))
47   Возвращает regname[reg]
48 Иначе
49   Возвращает "???"
```

<a id="sym-1608302"></a>

## unw_destroy_addr_space

Source/ThirdParty/Android/libunwind/libunwind/src/mi/Gdestroy_addr_space.c, строка 29 · function

```
void unw_destroy_addr_space(unw_addr_space_t as)
```

AST · строки 29–37

```
31 Ветка препроцессора — #ifndef UNW_LOCAL_ONLY
32   Ветка препроцессора — # if UNW_DEBUG
33     Вызывает memset (as, 0, sizeof (*as))
35   Вызывает free (as)
```

<a id="sym-1608303"></a>

## unwi_extract_dynamic_proc_info

Source/ThirdParty/Android/libunwind/libunwind/src/mi/Gdyn-extract.c, строка 29 · function

```
HIDDEN int unwi_extract_dynamic_proc_info(unw_addr_space_t as,unw_word_t ip,unw_proc_info_t * pi,unw_dyn_info_t * di,int need_unwind_info,void * arg)
```

AST · строки 29–64

```
33 Записывает в pi->start_ip значение di->start_ip
34 Записывает в pi->end_ip значение di->end_ip
35 Записывает в pi->gp значение di->gp
36 Записывает в pi->format значение di->format
37 Выбор ветви — switch (di->format)
39   Ветка UNW_INFO_FORMAT_DYNAMIC
40     Записывает в pi->handler значение di->u.pi.handler
41     Записывает в pi->lsda значение 0
42     Записывает в pi->flags значение di->u.pi.flags
43     Записывает в pi->unwind_info_size значение 0
44     Если (need_unwind_info)
45       Записывает в pi->unwind_info значение di
46     Иначе
47       Записывает в pi->unwind_info значение NULL
48     Возвращает 0
50   Ветка UNW_INFO_FORMAT_TABLE
51   Ветка UNW_INFO_FORMAT_REMOTE_TABLE
52   Ветка UNW_INFO_FORMAT_ARM_EXIDX
53   Ветка UNW_INFO_FORMAT_IP_OFFSET
54   Ветка препроцессора — #ifdef tdep_search_unwind_table
56     Возвращает tdep_search_unwind_table (as, ip, di, pi, need_unwind_info, arg)
57     Ветка препроцессора — #else
60   Ветка default
61     Выходит из ближайшего цикла или switch — break;
63 Возвращает -UNW_EINVAL
```

<a id="sym-1608304"></a>

## free_regions

Source/ThirdParty/Android/libunwind/libunwind/src/mi/Gdyn-remote.c, строка 32 · function

```
void free_regions(unw_dyn_region_info_t * region)
```

AST · строки 32–37

```
34 Если (region->next)
35   Вызывает free_regions (region->next)
36 Вызывает free (region)
```

<a id="sym-1608305"></a>

## intern_op

Source/ThirdParty/Android/libunwind/libunwind/src/mi/Gdyn-remote.c, строка 40 · function

```
int intern_op(unw_addr_space_t as,unw_accessors_t * a,unw_word_t * addr,unw_dyn_op_t * op,void * arg)
```

AST · строки 40–52

```
43 Объявляет — int ret;
45 Если ((ret = fetch8 (as, a, addr, &op->tag, arg)) < 0 || (ret = fetch8 (as, a, addr, &op->qp, arg)) < 0 || (ret = fetch16 (as, a, addr, &op->reg, arg)) < 0 || (ret = fetch32 (as, a, addr, &op->when, arg)) < 0 || (ret = fetchw (as, a, addr, &op->val, arg)) < 0)
50   Возвращает ret
51 Возвращает 0
```

<a id="sym-1608306"></a>

## intern_regions

Source/ThirdParty/Android/libunwind/libunwind/src/mi/Gdyn-remote.c, строка 55 · function

```
int intern_regions(unw_addr_space_t as,unw_accessors_t * a,unw_word_t * addr,unw_dyn_region_info_t ** regionp,void * arg)
```

AST · строки 55–97

```
58 Объявляет — uint32_t insn_count, op_count, i;
59 Объявляет — unw_dyn_region_info_t *region;
60 Объявляет — unw_word_t next_addr;
61 Объявляет — int ret;
63 Записывает в *regionp значение NULL
65 Если (!*addr)
66   Возвращает 0
68 Если ((ret = fetchw (as, a, addr, &next_addr, arg)) < 0 || (ret = fetch32 (as, a, addr, (int32_t *) &insn_count, arg)) < 0 || (ret = fetch32 (as, a, addr, (int32_t *) &op_count, arg)) < 0)
71   Возвращает ret
73 Записывает в region значение calloc (1, _U_dyn_region_info_size (op_count))
74 Если (!region)
76   Записывает в ret значение -UNW_ENOMEM
77   Переходит к метке — goto out;
80 Записывает в region->insn_count значение insn_count
81 Записывает в region->op_count значение op_count
82 Цикл — for (i = 0; i < op_count; ++i)
83   Если ((ret = intern_op (as, a, addr, region->op + i, arg)) < 0)
84     Переходит к метке — goto out;
86 Если (next_addr)
87   Если ((ret = intern_regions (as, a, &next_addr, &region->next, arg)) < 0)
88     Переходит к метке — goto out;
90 Записывает в *regionp значение region
91 Возвращает 0
93 Операция — out: if (region) free_regions (region);
96 Возвращает ret
```

<a id="sym-1608307"></a>

## intern_array

Source/ThirdParty/Android/libunwind/libunwind/src/mi/Gdyn-remote.c, строка 100 · function

```
int intern_array(unw_addr_space_t as,unw_accessors_t * a,unw_word_t * addr,unw_word_t table_len,unw_word_t ** table_data,void * arg)
```

AST · строки 100–124

```
104 Объявляет — unw_word_t i, *data = calloc (table_len, WSIZE);
105 Объявляет — int ret = 0;
107 Если (!data)
109   Записывает в ret значение -UNW_ENOMEM
110   Переходит к метке — goto out;
113 Цикл — for (i = 0; i < table_len; ++i)
114   Если (fetchw (as, a, addr, data + i, arg) < 0)
115     Переходит к метке — goto out;
117 Записывает в *table_data значение data
118 Возвращает 0
120 Операция — out: if (data) free (data);
123 Возвращает ret
```

<a id="sym-1608308"></a>

## free_dyn_info

Source/ThirdParty/Android/libunwind/libunwind/src/mi/Gdyn-remote.c, строка 127 · function

```
void free_dyn_info(unw_dyn_info_t * di)
```

AST · строки 127–151

```
129 Выбор ветви — switch (di->format)
131   Ветка UNW_INFO_FORMAT_DYNAMIC
132     Если (di->u.pi.regions)
134       Вызывает free_regions (di->u.pi.regions)
135       Записывает в di->u.pi.regions значение NULL
137     Выходит из ближайшего цикла или switch — break;
139   Ветка UNW_INFO_FORMAT_TABLE
140     Если (di->u.ti.table_data)
142       Вызывает free (di->u.ti.table_data)
143       Записывает в di->u.ti.table_data значение NULL
145     Выходит из ближайшего цикла или switch — break;
147   Ветка UNW_INFO_FORMAT_REMOTE_TABLE
148   Ветка default
149     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1608309"></a>

## intern_dyn_info

Source/ThirdParty/Android/libunwind/libunwind/src/mi/Gdyn-remote.c, строка 154 · function

```
int intern_dyn_info(unw_addr_space_t as,unw_accessors_t * a,unw_word_t * addr,unw_dyn_info_t * di,void * arg)
```

AST · строки 154–201

```
157 Объявляет — unw_word_t first_region;
158 Объявляет — int ret;
160 Выбор ветви — switch (di->format)
162   Ветка UNW_INFO_FORMAT_DYNAMIC
163     Если ((ret = fetchw (as, a, addr, &di->u.pi.name_ptr, arg)) < 0 || (ret = fetchw (as, a, addr, &di->u.pi.handler, arg)) < 0 || (ret = fetch32 (as, a, addr, (int32_t *) &di->u.pi.flags, arg)) < 0)
167       Переходит к метке — goto out;
168     Обновляет *addr операцией += с 4
169     Если ((ret = fetchw (as, a, addr, &first_region, arg)) < 0 || (ret = intern_regions (as, a, &first_region, &di->u.pi.regions, arg)) < 0)
172       Переходит к метке — goto out;
173     Выходит из ближайшего цикла или switch — break;
175   Ветка UNW_INFO_FORMAT_TABLE
176     Если ((ret = fetchw (as, a, addr, &di->u.ti.name_ptr, arg)) < 0 || (ret = fetchw (as, a, addr, &di->u.ti.segbase, arg)) < 0 || (ret = fetchw (as, a, addr, &di->u.ti.table_len, arg)) < 0 || (ret = intern_array (as, a, addr, di->u.ti.table_len, &di->u.ti.table_data, arg)) < 0)
181       Переходит к метке — goto out;
182     Выходит из ближайшего цикла или switch — break;
184   Ветка UNW_INFO_FORMAT_REMOTE_TABLE
185     Если ((ret = fetchw (as, a, addr, &di->u.rti.name_ptr, arg)) < 0 || (ret = fetchw (as, a, addr, &di->u.rti.segbase, arg)) < 0 || (ret = fetchw (as, a, addr, &di->u.rti.table_len, arg)) < 0 || (ret = fetchw (as, a, addr, &di->u.rti.table_data, arg)) < 0)
189       Переходит к метке — goto out;
190     Выходит из ближайшего цикла или switch — break;
192   Ветка default
193     Записывает в ret значение -UNW_ENOINFO
194     Переходит к метке — goto out;
196 Возвращает 0
198 Операция — out: free_dyn_info (di);
200 Возвращает ret
```

<a id="sym-1608310"></a>

## unwi_dyn_remote_find_proc_info

Source/ThirdParty/Android/libunwind/libunwind/src/mi/Gdyn-remote.c, строка 204 · function

```
HIDDEN int unwi_dyn_remote_find_proc_info(unw_addr_space_t as,unw_word_t ip,unw_proc_info_t * pi,int need_unwind_info,void * arg)
```

AST · строки 204–286

```
208 Объявляет — unw_accessors_t *a = unw_get_accessors_int (as);
209 Объявляет — unw_word_t dyn_list_addr, addr, next_addr, gen1, gen2, start_ip, end_ip;
210 Объявляет — unw_dyn_info_t *di = NULL;
211 Объявляет — int ret;
213 Если (as->dyn_info_list_addr)
214   Записывает в dyn_list_addr значение as->dyn_info_list_addr
215 Иначе
217   Если ((*a->get_dyn_info_list_addr) (as, &dyn_list_addr, arg) < 0)
218     Возвращает -UNW_ENOINFO
219   Если (as->caching_policy != UNW_CACHE_NONE)
220     Записывает в as->dyn_info_list_addr значение dyn_list_addr
223 Тело цикла — do
225   Записывает в addr значение dyn_list_addr
227   Записывает в ret значение -UNW_ENOINFO
229   Если (fetchw (as, a, &addr, &gen1, arg) < 0 || fetchw (as, a, &addr, &next_addr, arg) < 0)
231     Возвращает ret
233   Цикл — for (addr = next_addr; addr != 0; addr = next_addr)
235     Если (fetchw (as, a, &addr, &next_addr, arg) < 0)
236       Переходит к метке — goto recheck;
238     Обновляет addr операцией += с WSIZE
240     Если (fetchw (as, a, &addr, &start_ip, arg) < 0 || fetchw (as, a, &addr, &end_ip, arg) < 0)
242       Переходит к метке — goto recheck;
244     Если (ip >= start_ip && ip < end_ip)
246       Если (!di)
247         Записывает в di значение calloc (1, sizeof (*di))
249       Записывает в di->start_ip значение start_ip
250       Записывает в di->end_ip значение end_ip
252       Если (fetchw (as, a, &addr, &di->gp, arg) < 0 || fetch32 (as, a, &addr, &di->format, arg) < 0)
254         Переходит к метке — goto recheck;
256       Обновляет addr операцией += с 4
258       Если (need_unwind_info && intern_dyn_info (as, a, &addr, di, arg) < 0)
260         Переходит к метке — goto recheck;
262       Если (unwi_extract_dynamic_proc_info (as, ip, pi, di, need_unwind_info, arg) < 0)
265         Вызывает free_dyn_info (di)
266         Переходит к метке — goto recheck;
268       Записывает в ret значение 0
269       Выходит из ближайшего цикла или switch — break;
275   Операция — recheck: addr = dyn_list_addr;
277   Если (fetchw (as, a, &addr, &gen2, arg) < 0)
278     Возвращает ret
223 Условие продолжения — (gen1 != gen2)
282 Если (ret < 0 && di)
283   Вызывает free (di)
285 Возвращает ret
```

<a id="sym-1608311"></a>

## unwi_dyn_remote_put_unwind_info

Source/ThirdParty/Android/libunwind/libunwind/src/mi/Gdyn-remote.c, строка 289 · function

```
HIDDEN void unwi_dyn_remote_put_unwind_info(unw_addr_space_t as,unw_proc_info_t * pi,void * arg)
```

AST · строки 289–298

```
292 Если (!pi->unwind_info)
293   Завершает вызов без значения
295 Вызывает free_dyn_info (pi->unwind_info)
296 Вызывает free (pi->unwind_info)
297 Записывает в pi->unwind_info значение NULL
```

<a id="sym-1608312"></a>

## unwi_dyn_validate_cache

Source/ThirdParty/Android/libunwind/libunwind/src/mi/Gdyn-remote.c, строка 304 · function

```
HIDDEN int unwi_dyn_validate_cache(unw_addr_space_t as,void * arg)
```

AST · строки 304–326

```
306 Объявляет — unw_word_t addr, gen;
307 Объявляет — unw_accessors_t *a;
309 Если (!as->dyn_info_list_addr)
312   Возвращает 0
314 Записывает в a значение unw_get_accessors_int (as)
315 Записывает в addr значение as->dyn_info_list_addr
317 Если (fetchw (as, a, &addr, &gen, arg) < 0)
318   Возвращает 1
320 Если (gen == as->dyn_generation)
321   Возвращает 1
323 Вызывает unw_flush_cache (as, 0, 0)
324 Записывает в as->dyn_generation значение gen
325 Возвращает -1
```

<a id="sym-1608313"></a>

## local_find_proc_info

Source/ThirdParty/Android/libunwind/libunwind/src/mi/Gfind_dynamic_proc_info.c, строка 31 · function

```
int local_find_proc_info(unw_addr_space_t as,unw_word_t ip,unw_proc_info_t * pi,int need_unwind_info,void * arg)
```

AST · строки 31–35

```
34 Возвращает -UNW_ENOINFO
```

<a id="sym-1608314"></a>

## local_find_proc_info

Source/ThirdParty/Android/libunwind/libunwind/src/mi/Gfind_dynamic_proc_info.c, строка 40 · function

```
int local_find_proc_info(unw_addr_space_t as,unw_word_t ip,unw_proc_info_t * pi,int need_unwind_info,void * arg)
```

AST · строки 40–59

```
43 Объявляет — unw_dyn_info_list_t *list;
44 Объявляет — unw_dyn_info_t *di;
46 Ветка препроцессора — #ifndef UNW_LOCAL_ONLY
47   Операция — # pragma weak _U_dyn_info_list_addr
48   Если (!_U_dyn_info_list_addr)
49     Возвращает -UNW_ENOINFO
53 Записывает в list значение (unw_dyn_info_list_t *) (uintptr_t) _U_dyn_info_list_addr ()
54 Цикл — for (di = list->first; di; di = di->next)
55   Если (ip >= di->start_ip && ip < di->end_ip)
56     Возвращает unwi_extract_dynamic_proc_info (as, ip, pi, di, need_unwind_info, arg)
58 Возвращает -UNW_ENOINFO
```

<a id="sym-1608315"></a>

## remote_find_proc_info

Source/ThirdParty/Android/libunwind/libunwind/src/mi/Gfind_dynamic_proc_info.c, строка 66 · function

```
int remote_find_proc_info(unw_addr_space_t as,unw_word_t ip,unw_proc_info_t * pi,int need_unwind_info,void * arg)
```

AST · строки 66–70

```
69 Возвращает -UNW_ENOINFO
```

<a id="sym-1608316"></a>

## remote_find_proc_info

Source/ThirdParty/Android/libunwind/libunwind/src/mi/Gfind_dynamic_proc_info.c, строка 75 · function

```
int remote_find_proc_info(unw_addr_space_t as,unw_word_t ip,unw_proc_info_t * pi,int need_unwind_info,void * arg)
```

AST · строки 75–79

```
78 Возвращает unwi_dyn_remote_find_proc_info (as, ip, pi, need_unwind_info, arg)
```

<a id="sym-1608317"></a>

## unwi_find_dynamic_proc_info

Source/ThirdParty/Android/libunwind/libunwind/src/mi/Gfind_dynamic_proc_info.c, строка 84 · function

```
HIDDEN int unwi_find_dynamic_proc_info(unw_addr_space_t as,unw_word_t ip,unw_proc_info_t * pi,int need_unwind_info,void * arg)
```

AST · строки 84–92

```
88 Если (as == unw_local_addr_space)
89   Возвращает local_find_proc_info (as, ip, pi, need_unwind_info, arg)
90 Иначе
91   Возвращает remote_find_proc_info (as, ip, pi, need_unwind_info, arg)
```

<a id="sym-1608318"></a>

## ALIAS

Source/ThirdParty/Android/libunwind/libunwind/src/mi/Gget_accessors.c, строка 29 · prototype

```
HIDDEN ALIAS(unw_get_accessors)
```

Реализация для этой записи пока не установлена.

<a id="sym-1608319"></a>

## unw_get_accessors

Source/ThirdParty/Android/libunwind/libunwind/src/mi/Gget_accessors.c, строка 33 · function

```
unw_accessors_t * unw_get_accessors(unw_addr_space_t as)
```

AST · строки 33–38

```
35 Если (!atomic_load(&tdep_init_done))
36   Вызывает tdep_init ()
37 Возвращает &as->acc
```

<a id="sym-1608320"></a>

## unw_get_fpreg

Source/ThirdParty/Android/libunwind/libunwind/src/mi/Gget_fpreg.c, строка 29 · function

```
int unw_get_fpreg(unw_cursor_t * cursor,int regnum,unw_fpreg_t * valp)
```

AST · строки 29–34

```
31 Объявляет — struct cursor *c = (struct cursor *) cursor;
33 Возвращает tdep_access_fpreg (c, regnum, valp, 0)
```

<a id="sym-1608321"></a>

## unw_get_proc_info_by_ip

Source/ThirdParty/Android/libunwind/libunwind/src/mi/Gget_proc_info_by_ip.c, строка 29 · function

```
int unw_get_proc_info_by_ip(unw_addr_space_t as,unw_word_t ip,unw_proc_info_t * pi,void * as_arg)
```

AST · строки 29–39

```
32 Объявляет — unw_accessors_t *a = unw_get_accessors_int (as);
33 Объявляет — int ret;
35 Записывает в ret значение unwi_find_dynamic_proc_info (as, ip, pi, 0, as_arg)
36 Если (ret == -UNW_ENOINFO)
37   Записывает в ret значение (*a->find_proc_info) (as, ip, pi, 0, as_arg)
38 Возвращает ret
```

<a id="sym-1608322"></a>

## intern_string

Source/ThirdParty/Android/libunwind/libunwind/src/mi/Gget_proc_name.c, строка 30 · function

```
int intern_string(unw_addr_space_t as,unw_accessors_t * a,unw_word_t addr,char * buf,size_t buf_len,void * arg)
```

AST · строки 30–46

```
33 Объявляет — size_t i;
34 Объявляет — int ret;
36 Цикл — for (i = 0; i < buf_len; ++i)
38   Если ((ret = fetch8 (as, a, &addr, (int8_t *) buf + i, arg)) < 0)
39     Возвращает ret
41   Если (buf[i] == '\0')
42     Возвращает 0
44 Записывает в buf[buf_len - 1] значение '\0'
45 Возвращает -UNW_ENOMEM
```

<a id="sym-1608323"></a>

## unw_get_proc_name_by_ip

Source/ThirdParty/Android/libunwind/libunwind/src/mi/Gget_proc_name.c, строка 49 · function

```
int unw_get_proc_name_by_ip(unw_addr_space_t as,unw_word_t ip,char * buf,size_t buf_len,unw_word_t * offp,void * arg)
```

AST · строки 49–97

```
53 Объявляет — unw_accessors_t *a = unw_get_accessors_int (as);
54 Объявляет — unw_proc_info_t pi;
55 Объявляет — int ret;
57 Записывает в buf[0] значение '\0'
59 Записывает в ret значение unwi_find_dynamic_proc_info (as, ip, &pi, 1, arg)
60 Если (ret == 0)
62   Объявляет — unw_dyn_info_t *di = pi.unwind_info;
64   Если (offp)
65     Записывает в *offp значение ip - pi.start_ip
67   Выбор ветви — switch (di->format)
69     Ветка UNW_INFO_FORMAT_DYNAMIC
70       Записывает в ret значение intern_string (as, a, di->u.pi.name_ptr, buf, buf_len, arg)
71       Выходит из ближайшего цикла или switch — break;
73     Ветка UNW_INFO_FORMAT_TABLE
74     Ветка UNW_INFO_FORMAT_REMOTE_TABLE
77       Записывает в ret значение -UNW_ENOINFO
78       Выходит из ближайшего цикла или switch — break;
80     Ветка default
81       Записывает в ret значение -UNW_EINVAL
82       Выходит из ближайшего цикла или switch — break;
84   Вызывает unwi_put_dynamic_unwind_info (as, &pi, arg)
85   Возвращает ret
88 Если (ret != -UNW_ENOINFO)
89   Возвращает ret
93 Если (a->get_proc_name)
94   Возвращает (*a->get_proc_name) (as, ip, buf, buf_len, offp, arg)
96 Возвращает -UNW_ENOINFO
```

<a id="sym-1608324"></a>

## unw_get_proc_name

Source/ThirdParty/Android/libunwind/libunwind/src/mi/Gget_proc_name.c, строка 100 · function

```
int unw_get_proc_name(unw_cursor_t * cursor,char * buf,size_t buf_len,unw_word_t * offp)
```

AST · строки 100–127

```
103 Объявляет — struct cursor *c = (struct cursor *) cursor;
104 Объявляет — unw_word_t ip;
105 Объявляет — int error;
107 Записывает в ip значение tdep_get_ip (c)
108 Ветка препроцессора — #if !defined(__ia64__)
109   Если (c->dwarf.use_prev_instr)
111     Ветка препроцессора — #if defined(__arm__)
113       Обновляет ip операцией &= с ~(unw_word_t)0x1
115     Операция — --ip
120 Записывает в error значение unw_get_proc_name_by_ip (tdep_get_as (c), ip, buf, buf_len, offp, tdep_get_as_arg (c))
122 Ветка препроцессора — #if !defined(__ia64__)
123   Если (c->dwarf.use_prev_instr && offp != NULL && error == 0)
124     Обновляет *offp операцией += с 1
126 Возвращает error
```

<a id="sym-1608325"></a>

## unw_get_reg

Source/ThirdParty/Android/libunwind/libunwind/src/mi/Gget_reg.c, строка 29 · function

```
int unw_get_reg(unw_cursor_t * cursor,int regnum,unw_word_t * valp)
```

AST · строки 29–41

```
31 Объявляет — struct cursor *c = (struct cursor *) cursor;
34 Если (regnum == UNW_REG_IP)
36   Записывает в *valp значение tdep_get_ip (c)
37   Возвращает 0
40 Возвращает tdep_access_reg (c, regnum, valp, 0)
```

<a id="sym-1608326"></a>

## unwi_put_dynamic_unwind_info

Source/ThirdParty/Android/libunwind/libunwind/src/mi/Gput_dynamic_unwind_info.c, строка 29 · function

```
HIDDEN void unwi_put_dynamic_unwind_info(unw_addr_space_t as,unw_proc_info_t * pi,void * arg)
```

AST · строки 29–55

```
32 Выбор ветви — switch (pi->format)
34   Ветка UNW_INFO_FORMAT_DYNAMIC
35   Ветка препроцессора — #ifndef UNW_LOCAL_ONLY
36     Ветка препроцессора — # ifdef UNW_REMOTE_ONLY
37       Вызывает unwi_dyn_remote_put_unwind_info (as, pi, arg)
38       Ветка препроцессора — # else
39         Если (as != unw_local_addr_space)
40           Вызывает unwi_dyn_remote_put_unwind_info (as, pi, arg)
43   Выходит из ближайшего цикла или switch — break;
45   Ветка UNW_INFO_FORMAT_TABLE
46   Ветка UNW_INFO_FORMAT_REMOTE_TABLE
47   Ветка препроцессора — #ifdef tdep_put_unwind_info
48     Вызывает tdep_put_unwind_info (as, pi, arg)
49     Выходит из ближайшего цикла или switch — break;
52   Ветка default
53     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1608327"></a>

## unw_set_cache_size

Source/ThirdParty/Android/libunwind/libunwind/src/mi/Gset_cache_size.c, строка 30 · function

```
int unw_set_cache_size(unw_addr_space_t as,size_t size,int flag)
```

AST · строки 30–72

```
32 Объявляет — size_t power = 1;
33 Объявляет — unsigned short log_size = 0;
35 Если (!atomic_load(&tdep_init_done))
36   Вызывает tdep_init ()
38 Если (flag != 0)
39   Возвращает -1
43 Ветка препроцессора — #if defined(HAVE___THREAD) && HAVE___THREAD
44   Возвращает -1
48 Цикл с условием — while(power < size)
50   Обновляет power операцией *= с 2
51   Операция — log_size++
53   Если (log_size >= 15)
54     Выходит из ближайшего цикла или switch — break;
57 Ветка препроцессора — #if !defined(__ia64__)
58   Если (log_size == as->global_cache.log_size)
59     Возвращает 0
61   Записывает в as->global_cache.log_size значение log_size
65 Вызывает unw_flush_cache (as, 0, 0)
66 Ветка препроцессора — #ifdef __ia64__
67   Возвращает 0
68   Ветка препроцессора — #else
70     Возвращает dwarf_flush_rs_cache(&as->global_cache)
```

<a id="sym-1608328"></a>

## unw_set_caching_policy

Source/ThirdParty/Android/libunwind/libunwind/src/mi/Gset_caching_policy.c, строка 29 · function

```
int unw_set_caching_policy(unw_addr_space_t as,unw_caching_policy_t policy)
```

AST · строки 29–46

```
31 Если (!atomic_load(&tdep_init_done))
32   Вызывает tdep_init ()
34 Ветка препроцессора — #if !(defined(HAVE___THREAD) && HAVE___THREAD)
35   Если (policy == UNW_CACHE_PER_THREAD)
36     Записывает в policy значение UNW_CACHE_GLOBAL
39 Если (policy == as->caching_policy)
40   Возвращает 0
42 Записывает в as->caching_policy значение policy
44 Вызывает unw_flush_cache (as, 0, 0)
45 Возвращает 0
```

<a id="sym-1608329"></a>

## unw_set_fpreg

Source/ThirdParty/Android/libunwind/libunwind/src/mi/Gset_fpreg.c, строка 29 · function

```
int unw_set_fpreg(unw_cursor_t * cursor,int regnum,unw_fpreg_t val)
```

AST · строки 29–34

```
31 Объявляет — struct cursor *c = (struct cursor *) cursor;
33 Возвращает tdep_access_fpreg (c, regnum, &val, 1)
```

<a id="sym-1608330"></a>

## unw_set_reg

Source/ThirdParty/Android/libunwind/libunwind/src/mi/Gset_reg.c, строка 29 · function

```
int unw_set_reg(unw_cursor_t * cursor,int regnum,unw_word_t valp)
```

AST · строки 29–34

```
31 Объявляет — struct cursor *c = (struct cursor *) cursor;
33 Возвращает tdep_access_reg (c, regnum, &valp, 1)
```

<a id="sym-1608331"></a>

## _ReadSLEB

Source/ThirdParty/Android/libunwind/libunwind/src/mi/_ReadSLEB.c, строка 4 · function

```
unw_word_t _ReadSLEB(unsigned char ** dpp)
```

AST · строки 4–25

```
6 Объявляет — unsigned shift = 0;
7 Объявляет — unw_word_t byte, result = 0;
8 Объявляет — unsigned char *bp = *dpp;
10 Цикл с условием — while (1)
12   Записывает в byte значение *bp++
13   Обновляет result операцией |= с (byte & 0x7f) << shift
14   Обновляет shift операцией += с 7
15   Если ((byte & 0x80) == 0)
16     Выходит из ближайшего цикла или switch — break;
19 Если (shift < 8 * sizeof (unw_word_t) && (byte & 0x40) != 0)
21   Обновляет result операцией |= с ((unw_word_t) -1) << shift
23 Записывает в *dpp значение bp
24 Возвращает result
```

<a id="sym-1608332"></a>

## _ReadULEB

Source/ThirdParty/Android/libunwind/libunwind/src/mi/_ReadULEB.c, строка 4 · function

```
unw_word_t _ReadULEB(unsigned char ** dpp)
```

AST · строки 4–20

```
6 Объявляет — unsigned shift = 0;
7 Объявляет — unw_word_t byte, result = 0;
8 Объявляет — unsigned char *bp = *dpp;
10 Цикл с условием — while (1)
12   Записывает в byte значение *bp++
13   Обновляет result операцией |= с (byte & 0x7f) << shift
14   Если ((byte & 0x80) == 0)
15     Выходит из ближайшего цикла или switch — break;
16   Обновляет shift операцией += с 7
18 Записывает в *dpp значение bp
19 Возвращает result
```

<a id="sym-1608333"></a>

## slow_backtrace

Source/ThirdParty/Android/libunwind/libunwind/src/mi/backtrace.c, строка 36 · function

```
ALWAYS_INLINE int slow_backtrace(void ** buffer,int size,unw_context_t * uc)
```

AST · строки 36–55

```
38 Объявляет — unw_cursor_t cursor;
39 Объявляет — unw_word_t ip;
40 Объявляет — int n = 0;
42 Если (unlikely (unw_init_local (&cursor, uc) < 0))
43   Возвращает 0
45 Цикл с условием — while (unw_step (&cursor) > 0)
47   Если (n >= size)
48     Возвращает n
50   Если (unw_get_reg (&cursor, UNW_REG_IP, &ip) < 0)
51     Возвращает n
52   Записывает в buffer[n++] значение (void *) (uintptr_t) ip
54 Возвращает n
```

<a id="sym-1608334"></a>

## unw_backtrace

Source/ThirdParty/Android/libunwind/libunwind/src/mi/backtrace.c, строка 58 · function

```
int unw_backtrace(void ** buffer,int size)
```

AST · строки 58–76

```
60 Объявляет — unw_cursor_t cursor;
61 Объявляет — unw_context_t uc;
62 Объявляет — int n = size;
64 Вызывает tdep_getcontext_trace (&uc)
66 Если (unlikely (unw_init_local (&cursor, &uc) < 0))
67   Возвращает 0
69 Если (unlikely (tdep_trace (&cursor, buffer, &n) < 0))
71   Вызывает unw_getcontext (&uc)
72   Возвращает slow_backtrace (buffer, size, &uc)
75 Возвращает n
```

<a id="sym-1608335"></a>

## backtrace

Source/ThirdParty/Android/libunwind/libunwind/src/mi/backtrace.c, строка 79 · prototype

```
int backtrace(void ** buffer,int size)
```

[Одноимённые определения макроса](macros.md#macro-2265)

<a id="sym-1608336"></a>

## _U_dyn_cancel

Source/ThirdParty/Android/libunwind/libunwind/src/mi/dyn-cancel.c, строка 29 · function

```
void _U_dyn_cancel(unw_dyn_info_t * di)
```

AST · строки 29–46

```
31 Вызывает mutex_lock (&_U_dyn_info_list_lock)
33 Операция — ++_U_dyn_info_list.generation
35 Если (di->prev)
36   Записывает в di->prev->next значение di->next
37 Иначе
38   Записывает в _U_dyn_info_list.first значение di->next
40 Если (di->next)
41   Записывает в di->next->prev значение di->prev
43 Вызывает mutex_unlock (&_U_dyn_info_list_lock)
45 Записывает в di->next значение di->prev = NULL
```

<a id="sym-1608337"></a>

## _U_dyn_info_list_addr

Source/ThirdParty/Android/libunwind/libunwind/src/mi/dyn-info-list.c, строка 31 · function

```
unw_word_t _U_dyn_info_list_addr(void)
```

AST · строки 31–34

```
33 Возвращает (unw_word_t) (uintptr_t) &_U_dyn_info_list
```

<a id="sym-1608338"></a>

## define_lock

Source/ThirdParty/Android/libunwind/libunwind/src/mi/dyn-register.c, строка 28 · prototype

```
HIDDEN define_lock(_U_dyn_info_list_lock)
```

Реализация для этой записи пока не установлена.

<a id="sym-1608339"></a>

## _U_dyn_register

Source/ThirdParty/Android/libunwind/libunwind/src/mi/dyn-register.c, строка 31 · function

```
void _U_dyn_register(unw_dyn_info_t * di)
```

AST · строки 31–44

```
33 Вызывает mutex_lock (&_U_dyn_info_list_lock)
35 Операция — ++_U_dyn_info_list.generation
37 Записывает в di->next значение _U_dyn_info_list.first
38 Записывает в di->prev значение NULL
39 Если (di->next)
40   Записывает в di->next->prev значение di
41 Записывает в _U_dyn_info_list.first значение di
43 Вызывает mutex_unlock (&_U_dyn_info_list_lock)
```

<a id="sym-1608340"></a>

## unw_flush_cache

Source/ThirdParty/Android/libunwind/libunwind/src/mi/flush_cache.c, строка 30 · function

```
void unw_flush_cache(unw_addr_space_t as,unw_word_t lo,unw_word_t hi)
```

AST · строки 30–57

```
32 Ветка препроцессора — #if !UNW_TARGET_IA64
33   Объявляет — struct unw_debug_frame_list *w = as->debug_frames;
35   Цикл с условием — while (w)
37     Объявляет — struct unw_debug_frame_list *n = w->next;
39     Если (w->index)
40       Вызывает munmap (w->index, w->index_size)
42     Вызывает munmap (w->debug_frame, w->debug_frame_size)
43     Вызывает munmap (w, sizeof (*w))
44     Записывает в w значение n
46   Записывает в as->debug_frames значение NULL
50 Записывает в as->dyn_info_list_addr значение 0
56 Вызывает atomic_fetch_add (&as->cache_generation, 1)
```

<a id="sym-1608341"></a>

## unw_init_page_size

Source/ThirdParty/Android/libunwind/libunwind/src/mi/init.c, строка 44 · function

```
void unw_init_page_size()
```

AST · строки 44–65

```
46 Записывает в errno значение 0
47 Объявляет — long result = sysconf (_SC_PAGESIZE);
48 Если (result == -1)
50   Если (errno != 0)
52     Вызывает print_error ("Failed to get _SC_PAGESIZE: ")
53     Вызывает print_error (strerror(errno))
54     Вызывает print_error ("\n")
56   Иначе
57     Вызывает print_error ("Failed to get _SC_PAGESIZE, errno was not set.\n")
59   Записывает в unw_page_size значение 4096
61 Иначе
63   Записывает в unw_page_size значение result
```

<a id="sym-1608342"></a>

## mi_init

Source/ThirdParty/Android/libunwind/libunwind/src/mi/init.c, строка 68 · function

```
HIDDEN void mi_init(void)
```

AST · строки 68–84

```
70 Ветка препроцессора — #if UNW_DEBUG
71   Объявляет — const char *str = getenv ("UNW_DEBUG_LEVEL");
73   Если (str)
74     Записывает в unwi_debug_level значение atoi (str)
76   Если (unwi_debug_level > 0)
78     Вызывает setbuf (stdout, NULL)
79     Вызывает setbuf (stderr, NULL)
82 Вызывает unw_init_page_size()
83 Вызывает assert(sizeof(struct cursor) <= sizeof(unw_cursor_t))
```

<a id="sym-1608343"></a>

## sos_alloc

Source/ThirdParty/Android/libunwind/libunwind/src/mi/mempool.c, строка 49 · function

```
HIDDEN void * sos_alloc(size_t size)
```

AST · строки 49–64

```
51 Объявляет — size_t pos;
53 Записывает в size значение UNW_ALIGN(size, MAX_ALIGN)
56 Вызывает assert(((uintptr_t) &sos_memory[0] & (MAX_ALIGN-1)) == 0)
58 Записывает в pos значение atomic_fetch_add (&sos_memory_freepos, size)
60 Вызывает assert (((uintptr_t) &sos_memory[pos] & (MAX_ALIGN-1)) == 0)
61 Вызывает assert ((pos+size) <= SOS_MEMORY_SIZE)
63 Возвращает &sos_memory[pos]
```

<a id="sym-1608344"></a>

## free_object

Source/ThirdParty/Android/libunwind/libunwind/src/mi/mempool.c, строка 69 · function

```
void free_object(struct mempool * pool,void * object)
```

AST · строки 69–76

```
71 Объявляет — struct object *obj = object;
73 Записывает в obj->next значение pool->free_list
74 Записывает в pool->free_list значение obj
75 Операция — ++pool->num_free
```

<a id="sym-1608345"></a>

## add_memory

Source/ThirdParty/Android/libunwind/libunwind/src/mi/mempool.c, строка 79 · function

```
void add_memory(struct mempool * pool,char * mem,size_t size,size_t obj_size)
```

AST · строки 79–85

```
81 Объявляет — char *obj;
83 Цикл — for (obj = mem; obj <= mem + size - obj_size; obj += obj_size)
84   Вызывает free_object (pool, obj)
```

<a id="sym-1608346"></a>

## expand

Source/ThirdParty/Android/libunwind/libunwind/src/mi/mempool.c, строка 88 · function

```
void expand(struct mempool * pool)
```

AST · строки 88–107

```
90 Объявляет — size_t size;
91 Объявляет — char *mem;
93 Записывает в size значение pool->chunk_size
94 Вызывает GET_MEMORY (mem, size)
95 Если (!mem)
97   Записывает в size значение UNW_ALIGN(pool->obj_size, pg_size)
98   Вызывает GET_MEMORY (mem, size)
99   Если (!mem)
102     Записывает в size значение pool->obj_size
103     Записывает в mem значение sos_alloc (size)
106 Вызывает add_memory (pool, mem, size, pool->obj_size)
```

<a id="sym-1608347"></a>

## mempool_init

Source/ThirdParty/Android/libunwind/libunwind/src/mi/mempool.c, строка 110 · function

```
HIDDEN void mempool_init(struct mempool * pool,size_t obj_size,size_t reserve)
```

AST · строки 110–134

```
112 Если (pg_size == 0)
113   Записывает в pg_size значение getpagesize ()
115 Вызывает memset (pool, 0, sizeof (*pool))
117 Вызывает lock_init (&pool->lock)
120 Записывает в obj_size значение UNW_ALIGN(obj_size, MAX_ALIGN)
122 Если (!reserve)
124   Записывает в reserve значение pg_size / obj_size / 4
125   Если (!reserve)
126     Записывает в reserve значение 16
129 Записывает в pool->obj_size значение obj_size
130 Записывает в pool->reserve значение reserve
131 Записывает в pool->chunk_size значение UNW_ALIGN(2*reserve*obj_size, pg_size)
133 Вызывает expand (pool)
```

<a id="sym-1608348"></a>

## mempool_alloc

Source/ThirdParty/Android/libunwind/libunwind/src/mi/mempool.c, строка 137 · function

```
HIDDEN void * mempool_alloc(struct mempool * pool)
```

AST · строки 137–155

```
139 Объявляет — intrmask_t saved_mask;
140 Объявляет — struct object *obj;
142 Вызывает lock_acquire (&pool->lock, saved_mask)
144 Если (pool->num_free <= pool->reserve)
145   Вызывает expand (pool)
147 Вызывает assert (pool->num_free > 0)
149 Операция — --pool->num_free
150 Записывает в obj значение pool->free_list
151 Записывает в pool->free_list значение obj->next
153 Вызывает lock_release (&pool->lock, saved_mask)
154 Возвращает obj
```

<a id="sym-1608349"></a>

## mempool_free

Source/ThirdParty/Android/libunwind/libunwind/src/mi/mempool.c, строка 158 · function

```
HIDDEN void mempool_free(struct mempool * pool,void * object)
```

AST · строки 158–167

```
160 Объявляет — intrmask_t saved_mask;
162 Вызывает lock_acquire (&pool->lock, saved_mask)
164 Вызывает free_object (pool, object)
166 Вызывает lock_release (&pool->lock, saved_mask)
```

<a id="sym-1608350"></a>

## unw_strerror

Source/ThirdParty/Android/libunwind/libunwind/src/mi/strerror.c, строка 31 · function

```
const char * unw_strerror(int err_code)
```

AST · строки 31–51

```
33 Объявляет — const char *cp;
34 Объявляет — unw_error_t error = (unw_error_t)-err_code;
35 Выбор ветви — switch (error)
37   Ветка UNW_ESUCCESS
37     Записывает в cp значение "no error"
37     Выходит из ближайшего цикла или switch — break;
38   Ветка UNW_EUNSPEC
38     Записывает в cp значение "unspecified (general) error"
38     Выходит из ближайшего цикла или switch — break;
39   Ветка UNW_ENOMEM
39     Записывает в cp значение "out of memory"
39     Выходит из ближайшего цикла или switch — break;
40   Ветка UNW_EBADREG
40     Записывает в cp значение "bad register number"
40     Выходит из ближайшего цикла или switch — break;
41   Ветка UNW_EREADONLYREG
41     Записывает в cp значение "attempt to write read-only register"
41     Выходит из ближайшего цикла или switch — break;
42   Ветка UNW_ESTOPUNWIND
42     Записывает в cp значение "stop unwinding"
42     Выходит из ближайшего цикла или switch — break;
43   Ветка UNW_EINVALIDIP
43     Записывает в cp значение "invalid IP"
43     Выходит из ближайшего цикла или switch — break;
44   Ветка UNW_EBADFRAME
44     Записывает в cp значение "bad frame"
44     Выходит из ближайшего цикла или switch — break;
45   Ветка UNW_EINVAL
45     Записывает в cp значение "unsupported operation or bad value"
45     Выходит из ближайшего цикла или switch — break;
46   Ветка UNW_EBADVERSION
46     Записывает в cp значение "unwind info has unsupported version"
46     Выходит из ближайшего цикла или switch — break;
47   Ветка UNW_ENOINFO
47     Записывает в cp значение "no unwind info found"
47     Выходит из ближайшего цикла или switch — break;
48   Ветка default
48     Записывает в cp значение "invalid error code"
50 Возвращает cp
```

<a id="sym-1608351"></a>

## unw_apply_reg_state

Source/ThirdParty/Android/libunwind/libunwind/src/mips/Gapply_reg_state.c, строка 31 · function

```
int unw_apply_reg_state(unw_cursor_t * cursor,void * reg_states_data)
```

AST · строки 31–37

```
34 Объявляет — struct cursor *c = (struct cursor *) cursor;
36 Возвращает dwarf_apply_reg_state (&c->dwarf, (dwarf_reg_state_t *)reg_states_data)
```

<a id="sym-1608352"></a>

## unw_create_addr_space

Source/ThirdParty/Android/libunwind/libunwind/src/mips/Gcreate_addr_space.c, строка 30 · function

```
unw_addr_space_t unw_create_addr_space(unw_accessors_t * a,int byte_order)
```

AST · строки 30–71

```
32 Ветка препроцессора — #ifdef UNW_LOCAL_ONLY
33   Возвращает NULL
34   Ветка препроцессора — #else
35     Объявляет — unw_addr_space_t as;
41     Если (byte_order != 0 && byte_order_is_valid(byte_order) == 0)
42       Возвращает NULL
44     Записывает в as значение malloc (sizeof (*as))
45     Если (!as)
46       Возвращает NULL
48     Вызывает memset (as, 0, sizeof (*as))
50     Записывает в as->acc значение *a
52     Если (byte_order == 0)
54       Записывает в as->big_endian значение target_is_big_endian()
55     Иначе
56       Записывает в as->big_endian значение (byte_order == UNW_BIG_ENDIAN)
59     Ветка препроцессора — #if _MIPS_SIM == _ABIO32
60       Записывает в as->abi значение UNW_MIPS_ABI_O32
61       Ветка препроцессора — #elif _MIPS_SIM == _ABIN32
62         Записывает в as->abi значение UNW_MIPS_ABI_N32
63         Ветка препроцессора — #elif _MIPS_SIM == _ABI64
64           Записывает в as->abi значение UNW_MIPS_ABI_N64
65           Ветка препроцессора — #else
66             Операция — # error Unsupported ABI
69     Возвращает as
```

<a id="sym-1608353"></a>

## unw_get_proc_info

Source/ThirdParty/Android/libunwind/libunwind/src/mips/Gget_proc_info.c, строка 28 · function

```
int unw_get_proc_info(unw_cursor_t * cursor,unw_proc_info_t * pi)
```

AST · строки 28–44

```
30 Объявляет — struct cursor *c = (struct cursor *) cursor;
31 Объявляет — int ret;
33 Записывает в ret значение dwarf_make_proc_info (&c->dwarf)
34 Если (ret < 0)
36   Вызывает memset (pi, 0, sizeof (*pi))
37   Записывает в pi->start_ip значение c->dwarf.ip
38   Записывает в pi->end_ip значение c->dwarf.ip + 4
39   Возвращает 0
42 Записывает в *pi значение c->dwarf.pi
43 Возвращает 0
```

<a id="sym-1608354"></a>

## unw_get_save_loc

Source/ThirdParty/Android/libunwind/libunwind/src/mips/Gget_save_loc.c, строка 30 · function

```
int unw_get_save_loc(unw_cursor_t * cursor,int reg,unw_save_loc_t * sloc)
```

AST с фрагментами · строки 30–100

```
32 Объявляет — struct cursor *c = (struct cursor *) cursor;
33 Объявляет — dwarf_loc_t loc;
35 Записывает в loc значение DWARF_NULL_LOC
37 Выбор ветви — switch (reg)
39   Ветка UNW_MIPS_R0
40   Ветка UNW_MIPS_R1
41   Ветка UNW_MIPS_R2
42   Ветка UNW_MIPS_R3
43   Ветка UNW_MIPS_R4
44   Ветка UNW_MIPS_R5
45   Ветка UNW_MIPS_R6
46   Ветка UNW_MIPS_R7
47   Ветка UNW_MIPS_R8
48   Ветка UNW_MIPS_R9
49   Ветка UNW_MIPS_R10
50   Ветка UNW_MIPS_R11
51   Ветка UNW_MIPS_R12
52   Ветка UNW_MIPS_R13
53   Ветка UNW_MIPS_R14
54   Ветка UNW_MIPS_R15
55   Ветка UNW_MIPS_R16
56   Ветка UNW_MIPS_R17
57   Ветка UNW_MIPS_R18
58   Ветка UNW_MIPS_R19
59   Ветка UNW_MIPS_R20
60   Ветка UNW_MIPS_R21
61   Ветка UNW_MIPS_R22
62   Ветка UNW_MIPS_R23
63   Ветка UNW_MIPS_R24
64   Ветка UNW_MIPS_R25
65   Ветка UNW_MIPS_R26
66   Ветка UNW_MIPS_R27
67   Ветка UNW_MIPS_R28
68   Ветка UNW_MIPS_R29
69   Ветка UNW_MIPS_R30
70   Ветка UNW_MIPS_R31
71   Ветка UNW_MIPS_PC
72     Записывает в loc значение c->dwarf.loc[reg - UNW_MIPS_R0]
73     Выходит из ближайшего цикла или switch — break;
75   Ветка default
76     Выходит из ближайшего цикла или switch — break;
79 Вызывает memset (sloc, 0, sizeof (*sloc))
81 Если (DWARF_IS_NULL_LOC (loc))
83   Записывает в sloc->type значение UNW_SLT_NONE
84   Возвращает 0
87 Ветка препроцессора — #if !defined(UNW_LOCAL_ONLY)
88   Если (DWARF_IS_REG_LOC (loc))
90     Записывает в sloc->type значение UNW_SLT_REG
91     Записывает в sloc->u.regnum значение DWARF_GET_LOC (loc)
93   Фрагмент с неоднозначным синтаксисом — else
96 Записывает в sloc->type значение UNW_SLT_MEMORY
97 Записывает в sloc->u.addr значение DWARF_GET_LOC (loc)
99 Возвращает 0
```

<a id="sym-1608355"></a>

## define_lock

Source/ThirdParty/Android/libunwind/libunwind/src/mips/Gglobal.c, строка 28 · prototype

```
HIDDEN define_lock(mips_lock)
```

Реализация для этой записи пока не установлена.

<a id="sym-1608356"></a>

## tdep_init

Source/ThirdParty/Android/libunwind/libunwind/src/mips/Gglobal.c, строка 32 · function

```
HIDDEN void tdep_init(void)
```

AST · строки 32–55

```
34 Объявляет — intrmask_t saved_mask;
36 Вызывает sigfillset (&unwi_full_mask)
38 Вызывает lock_acquire (&mips_lock, saved_mask)
40 Если (atomic_load(&tdep_init_done))
42   Переходит к метке — goto out;
44 Вызывает mi_init ()
46 Вызывает dwarf_init ()
48 Ветка препроцессора — #ifndef UNW_REMOTE_ONLY
49   Вызывает mips_local_addr_space_init ()
51 Вызывает atomic_store(&tdep_init_done, 1)
53 Операция — out: lock_release (&mips_lock, saved_mask);
```

<a id="sym-1608357"></a>

## uc_addr

Source/ThirdParty/Android/libunwind/libunwind/src/mips/Ginit.c, строка 45 · function

```
void * uc_addr(ucontext_t * uc,int reg)
```

AST · строки 45–53

```
47 Если (reg >= UNW_MIPS_R0 && reg < UNW_MIPS_R0 + 32)
48   Возвращает &uc->uc_mcontext.gregs[reg - UNW_MIPS_R0]
49 Иначе
49   Если (reg == UNW_MIPS_PC)
50     Возвращает &uc->uc_mcontext.pc
51   Иначе
52     Возвращает NULL
```

<a id="sym-1608358"></a>

## tdep_uc_addr

Source/ThirdParty/Android/libunwind/libunwind/src/mips/Ginit.c, строка 58 · function

```
HIDDEN void * tdep_uc_addr(ucontext_t * uc,int reg)
```

AST · строки 58–68

```
60 Объявляет — char *addr = uc_addr (uc, reg);
62 Если (((reg >= UNW_MIPS_R0 && reg <= UNW_MIPS_R31) || reg == UNW_MIPS_PC) && tdep_big_endian (unw_local_addr_space) && unw_local_addr_space->abi == UNW_MIPS_ABI_O32)
65   Обновляет addr операцией += с 4
67 Возвращает addr
```

<a id="sym-1608359"></a>

## put_unwind_info

Source/ThirdParty/Android/libunwind/libunwind/src/mips/Ginit.c, строка 73 · function

```
void put_unwind_info(unw_addr_space_t as,unw_proc_info_t * proc_info,void * arg)
```

AST · строки 73–76

```
74 Пустое тело функции.
```

<a id="sym-1608360"></a>

## get_dyn_info_list_addr

Source/ThirdParty/Android/libunwind/libunwind/src/mips/Ginit.c, строка 79 · function

```
int get_dyn_info_list_addr(unw_addr_space_t as,unw_word_t * dyn_info_list_addr,void * arg)
```

AST · строки 79–90

```
82 Ветка препроцессора — #ifndef UNW_LOCAL_ONLY
83   Операция — # pragma weak _U_dyn_info_list_addr
84   Если (!_U_dyn_info_list_addr)
85     Возвращает -UNW_ENOINFO
88 Записывает в *dyn_info_list_addr значение _U_dyn_info_list_addr ()
89 Возвращает 0
```

<a id="sym-1608361"></a>

## access_mem

Source/ThirdParty/Android/libunwind/libunwind/src/mips/Ginit.c, строка 93 · function

```
int access_mem(unw_addr_space_t as,unw_word_t addr,unw_word_t * val,int write,void * arg)
```

AST · строки 93–107

```
96 Если (write)
98   Вызывает Debug (16, "mem[%llx] <- %llx\n", (long long) addr, (long long) *val)
99   Записывает в *(unw_word_t *) (intptr_t) addr значение *val
101 Иначе
103   Записывает в *val значение *(unw_word_t *) (intptr_t) addr
104   Вызывает Debug (16, "mem[%llx] -> %llx\n", (long long) addr, (long long) *val)
106 Возвращает 0
```

<a id="sym-1608362"></a>

## access_reg

Source/ThirdParty/Android/libunwind/libunwind/src/mips/Ginit.c, строка 110 · function

```
int access_reg(unw_addr_space_t as,unw_regnum_t reg,unw_word_t * val,int write,void * arg)
```

AST · строки 110–138

```
113 Объявляет — unw_word_t *addr;
114 Объявляет — ucontext_t *uc = arg;
116 Если (unw_is_fpreg (reg))
117   Переходит к метке — goto badreg;
119 Вызывает Debug (16, "reg = %s\n", unw_regname (reg))
120 Если (!(addr = uc_addr (uc, reg)))
121   Переходит к метке — goto badreg;
123 Если (write)
125   Записывает в *(unw_word_t *) (intptr_t) addr значение (mips_reg_t) *val
126   Вызывает Debug (12, "%s <- %llx\n", unw_regname (reg), (long long) *val)
128 Иначе
130   Записывает в *val значение (mips_reg_t) *(unw_word_t *) (intptr_t) addr
131   Вызывает Debug (12, "%s -> %llx\n", unw_regname (reg), (long long) *val)
133 Возвращает 0
135 Операция — badreg: Debug (1, "bad register number %u\n", reg);
137 Возвращает -UNW_EBADREG
```

<a id="sym-1608363"></a>

## access_fpreg

Source/ThirdParty/Android/libunwind/libunwind/src/mips/Ginit.c, строка 141 · function

```
int access_fpreg(unw_addr_space_t as,unw_regnum_t reg,unw_fpreg_t * val,int write,void * arg)
```

AST · строки 141–171

```
144 Объявляет — ucontext_t *uc = arg;
145 Объявляет — unw_fpreg_t *addr;
147 Если (!unw_is_fpreg (reg))
148   Переходит к метке — goto badreg;
150 Если (!(addr = uc_addr (uc, reg)))
151   Переходит к метке — goto badreg;
153 Если (write)
155   Вызывает Debug (12, "%s <- %08lx.%08lx.%08lx\n", unw_regname (reg), ((long *)val)[0], ((long *)val)[1], ((long *)val)[2])
157   Записывает в *(unw_fpreg_t *) (intptr_t) addr значение *val
159 Иначе
161   Записывает в *val значение *(unw_fpreg_t *) (intptr_t) addr
162   Вызывает Debug (12, "%s -> %08lx.%08lx.%08lx\n", unw_regname (reg), ((long *)val)[0], ((long *)val)[1], ((long *)val)[2])
165 Возвращает 0
167 Операция — badreg: Debug (1, "bad register number %u\n", reg);
170 Возвращает -UNW_EBADREG
```

<a id="sym-1608364"></a>

## get_static_proc_name

Source/ThirdParty/Android/libunwind/libunwind/src/mips/Ginit.c, строка 174 · function

```
int get_static_proc_name(unw_addr_space_t as,unw_word_t ip,char * buf,size_t buf_len,unw_word_t * offp,void * arg)
```

AST · строки 174–180

```
179 Возвращает elf_w (get_proc_name) (as, getpid (), ip, buf, buf_len, offp)
```

<a id="sym-1608365"></a>

## mips_local_addr_space_init

Source/ThirdParty/Android/libunwind/libunwind/src/mips/Ginit.c, строка 183 · function

```
HIDDEN void mips_local_addr_space_init(void)
```

AST · строки 183–207

```
185 Вызывает memset (&local_addr_space, 0, sizeof (local_addr_space))
186 Записывает в local_addr_space.big_endian значение target_is_big_endian()
187 Ветка препроцессора — #if _MIPS_SIM == _ABIO32
188   Записывает в local_addr_space.abi значение UNW_MIPS_ABI_O32
189   Ветка препроцессора — #elif _MIPS_SIM == _ABIN32
190     Записывает в local_addr_space.abi значение UNW_MIPS_ABI_N32
191     Ветка препроцессора — #elif _MIPS_SIM == _ABI64
192       Записывает в local_addr_space.abi значение UNW_MIPS_ABI_N64
193       Ветка препроцессора — #else
194         Операция — # error Unsupported ABI
196 Записывает в local_addr_space.addr_size значение sizeof (void *)
197 Записывает в local_addr_space.caching_policy значение UNWI_DEFAULT_CACHING_POLICY
198 Записывает в local_addr_space.acc.find_proc_info значение dwarf_find_proc_info
199 Записывает в local_addr_space.acc.put_unwind_info значение put_unwind_info
200 Записывает в local_addr_space.acc.get_dyn_info_list_addr значение get_dyn_info_list_addr
201 Записывает в local_addr_space.acc.access_mem значение access_mem
202 Записывает в local_addr_space.acc.access_reg значение access_reg
203 Записывает в local_addr_space.acc.access_fpreg значение access_fpreg
204 Записывает в local_addr_space.acc.resume значение NULL
205 Записывает в local_addr_space.acc.get_proc_name значение get_static_proc_name
206 Вызывает unw_flush_cache (&local_addr_space, 0, 0)
```

<a id="sym-1608366"></a>

## unw_init_local

Source/ThirdParty/Android/libunwind/libunwind/src/mips/Ginit_local.c, строка 31 · function

```
int unw_init_local(unw_cursor_t * cursor,ucontext_t * uc)
```

AST · строки 31–34

```
33 Возвращает -UNW_EINVAL
```

<a id="sym-1608367"></a>

## unw_init_local_common

Source/ThirdParty/Android/libunwind/libunwind/src/mips/Ginit_local.c, строка 39 · function

```
int unw_init_local_common(unw_cursor_t * cursor,ucontext_t * uc,unsigned use_prev_instr)
```

AST · строки 39–51

```
41 Объявляет — struct cursor *c = (struct cursor *) cursor;
43 Если (!atomic_load(&tdep_init_done))
44   Вызывает tdep_init ()
46 Вызывает Debug (1, "(cursor=%p)\n", c)
48 Записывает в c->dwarf.as значение unw_local_addr_space
49 Записывает в c->dwarf.as_arg значение uc
50 Возвращает common_init (c, use_prev_instr)
```

<a id="sym-1608368"></a>

## unw_init_local

Source/ThirdParty/Android/libunwind/libunwind/src/mips/Ginit_local.c, строка 54 · function

```
int unw_init_local(unw_cursor_t * cursor,ucontext_t * uc)
```

Возвращает результат unw_init_local_common с аргументами cursor, uc, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–57

```
56 Возвращает unw_init_local_common(cursor, uc, 1)
```

<a id="sym-1608369"></a>

## unw_init_local2

Source/ThirdParty/Android/libunwind/libunwind/src/mips/Ginit_local.c, строка 60 · function

```
int unw_init_local2(unw_cursor_t * cursor,ucontext_t * uc,int flag)
```

AST · строки 60–74

```
62 Если (!flag)
64   Возвращает unw_init_local_common(cursor, uc, 1)
66 Иначе
66   Если (flag == UNW_INIT_SIGNAL_FRAME)
68     Возвращает unw_init_local_common(cursor, uc, 0)
70   Иначе
72     Возвращает -UNW_EINVAL
```

<a id="sym-1608370"></a>

## unw_init_remote

Source/ThirdParty/Android/libunwind/libunwind/src/mips/Ginit_remote.c, строка 29 · function

```
int unw_init_remote(unw_cursor_t * cursor,unw_addr_space_t as,void * as_arg)
```

AST · строки 29–45

```
31 Ветка препроцессора — #ifdef UNW_LOCAL_ONLY
32   Возвращает -UNW_EINVAL
33   Ветка препроцессора — #else /* !UNW_LOCAL_ONLY */
34     Объявляет — struct cursor *c = (struct cursor *) cursor;
36     Если (!atomic_load(&tdep_init_done))
37       Вызывает tdep_init ()
39     Вызывает Debug (1, "(cursor=%p)\n", c)
41     Записывает в c->dwarf.as значение as
42     Записывает в c->dwarf.as_arg значение as_arg
43     Возвращает common_init (c, 0)
```

<a id="sym-1608371"></a>

## unw_is_signal_frame

Source/ThirdParty/Android/libunwind/libunwind/src/mips/Gis_signal_frame.c, строка 30 · function

```
int unw_is_signal_frame(unw_cursor_t * cursor)
```

AST · строки 30–78

```
32 Объявляет — struct cursor *c = (struct cursor *) cursor;
33 Объявляет — unw_word_t w0, w1, ip;
34 Объявляет — unw_addr_space_t as;
35 Объявляет — unw_accessors_t *a;
36 Объявляет — void *arg;
37 Объявляет — int ret;
39 Записывает в as значение c->dwarf.as
40 Записывает в a значение unw_get_accessors_int (as)
41 Записывает в arg значение c->dwarf.as_arg
43 Записывает в ip значение c->dwarf.ip
46 Если ((ret = (*a->access_mem) (as, ip + 4, &w1, 0, arg)) < 0)
47   Возвращает 0
48 Если ((w1 & 0xffffffff) != 0x0c)
49   Возвращает 0
52 Если ((ret = (*a->access_mem) (as, ip, &w0, 0, arg)) < 0)
53   Возвращает 0
55 Выбор ветви — switch (c->dwarf.as->abi)
57   Ветка UNW_MIPS_ABI_O32
58     Выбор ветви — switch (w0 & 0xffffffff)
60       Ветка 0x24021061
61         Возвращает 1
62       Ветка 0x24021017
63         Возвращает 2
64       Ветка default
65         Возвращает 0
67   Ветка UNW_MIPS_ABI_N64
68     Выбор ветви — switch (w0 & 0xffffffff)
70       Ветка 0x2402145b
71         Возвращает 1
72       Ветка default
73         Возвращает 0
75   Ветка default
76     Возвращает 0
```

<a id="sym-1608372"></a>

## unw_reg_states_iterate

Source/ThirdParty/Android/libunwind/libunwind/src/mips/Greg_states_iterate.c, строка 31 · function

```
int unw_reg_states_iterate(unw_cursor_t * cursor,unw_reg_states_callback cb,void * token)
```

AST · строки 31–37

```
34 Объявляет — struct cursor *c = (struct cursor *) cursor;
36 Возвращает dwarf_reg_states_iterate (&c->dwarf, cb, token)
```

<a id="sym-1608373"></a>

## tdep_access_reg

Source/ThirdParty/Android/libunwind/libunwind/src/mips/Gregs.c, строка 30 · function

```
HIDDEN int tdep_access_reg(struct cursor * c,unw_regnum_t reg,unw_word_t * valp,int write)
```

AST · строки 30–96

```
33 Объявляет — dwarf_loc_t loc = DWARF_NULL_LOC;
35 Выбор ветви — switch (reg)
37   Ветка UNW_MIPS_R0
38   Ветка UNW_MIPS_R1
39   Ветка UNW_MIPS_R2
40   Ветка UNW_MIPS_R3
41   Ветка UNW_MIPS_R4
42   Ветка UNW_MIPS_R5
43   Ветка UNW_MIPS_R6
44   Ветка UNW_MIPS_R7
45   Ветка UNW_MIPS_R8
46   Ветка UNW_MIPS_R9
47   Ветка UNW_MIPS_R10
48   Ветка UNW_MIPS_R11
49   Ветка UNW_MIPS_R12
50   Ветка UNW_MIPS_R13
51   Ветка UNW_MIPS_R14
52   Ветка UNW_MIPS_R15
53   Ветка UNW_MIPS_R16
54   Ветка UNW_MIPS_R17
55   Ветка UNW_MIPS_R18
56   Ветка UNW_MIPS_R19
57   Ветка UNW_MIPS_R20
58   Ветка UNW_MIPS_R21
59   Ветка UNW_MIPS_R22
60   Ветка UNW_MIPS_R23
61   Ветка UNW_MIPS_R24
62   Ветка UNW_MIPS_R25
63   Ветка UNW_MIPS_R26
64   Ветка UNW_MIPS_R27
65   Ветка UNW_MIPS_R28
67   Ветка UNW_MIPS_R30
68   Ветка UNW_MIPS_R31
69     Записывает в loc значение c->dwarf.loc[reg - UNW_MIPS_R0]
70     Выходит из ближайшего цикла или switch — break;
72   Ветка UNW_MIPS_PC
73     Если (write)
74       Записывает в c->dwarf.ip значение *valp
75     Записывает в loc значение c->dwarf.loc[reg]
76     Выходит из ближайшего цикла или switch — break;
78   Ветка UNW_MIPS_R29
79   Ветка UNW_MIPS_CFA
80     Если (write)
81       Возвращает -UNW_EREADONLYREG
82     Записывает в *valp значение c->dwarf.cfa
83     Возвращает 0
87   Ветка default
88     Вызывает Debug (1, "bad register number %u\n", reg)
89     Возвращает -UNW_EBADREG
92 Если (write)
93   Возвращает dwarf_put (&c->dwarf, loc, *valp)
94 Иначе
95   Возвращает dwarf_get (&c->dwarf, loc, valp)
```

<a id="sym-1608374"></a>

## tdep_access_fpreg

Source/ThirdParty/Android/libunwind/libunwind/src/mips/Gregs.c, строка 101 · function

```
HIDDEN int tdep_access_fpreg(struct cursor * c,unw_regnum_t reg,unw_fpreg_t * valp,int write)
```

AST · строки 101–106

```
104 Вызывает Debug (1, "bad register number %u\n", reg)
105 Возвращает -UNW_EBADREG
```

<a id="sym-1608375"></a>

## mips_local_resume

Source/ThirdParty/Android/libunwind/libunwind/src/mips/Gresume.c, строка 34 · function

```
HIDDEN int mips_local_resume(unw_addr_space_t as,unw_cursor_t * cursor,void * arg)
```

AST · строки 34–37

```
36 Возвращает -UNW_EINVAL
```

<a id="sym-1608376"></a>

## unw_resume

Source/ThirdParty/Android/libunwind/libunwind/src/mips/Gresume.c, строка 42 · function

```
int unw_resume(unw_cursor_t * cursor)
```

AST · строки 42–45

```
44 Возвращает -UNW_EINVAL
```

<a id="sym-1608377"></a>

## mips_handle_signal_frame

Source/ThirdParty/Android/libunwind/libunwind/src/mips/Gstep.c, строка 30 · function

```
int mips_handle_signal_frame(unw_cursor_t * cursor)
```

AST · строки 30–114

```
32 Объявляет — struct cursor *c = (struct cursor *) cursor;
33 Объявляет — unw_word_t sc_addr, sp_addr = c->dwarf.cfa;
34 Объявляет — unw_word_t ra, fp;
35 Объявляет — int i, ret;
37 Выбор ветви — switch (unw_is_signal_frame (cursor))
38   Ветка 1
39     Записывает в sc_addr значение sp_addr + LINUX_SF_TRAMP_SIZE + sizeof (siginfo_t) + LINUX_UC_MCONTEXT_OFF
41     Выходит из ближайшего цикла или switch — break;
42   Ветка 2
43     Записывает в sc_addr значение sp_addr + LINUX_UC_MCONTEXT_OFF
44     Выходит из ближайшего цикла или switch — break;
45   Ветка default
46     Возвращает -UNW_EUNSPEC
49 Если (tdep_big_endian(c->dwarf.as))
50   Обновляет sc_addr операцией += с 4
52 Записывает в c->sigcontext_addr значение sc_addr
54 Цикл — for (i = 0; i < DWARF_NUM_PRESERVED_REGS; ++i)
55   Записывает в c->dwarf.loc[i] значение DWARF_NULL_LOC
58 Записывает в c->dwarf.loc[UNW_MIPS_R0] значение DWARF_LOC (sc_addr + LINUX_SC_R0_OFF, 0)
59 Записывает в c->dwarf.loc[UNW_MIPS_R1] значение DWARF_LOC (sc_addr + LINUX_SC_R1_OFF, 0)
60 Записывает в c->dwarf.loc[UNW_MIPS_R2] значение DWARF_LOC (sc_addr + LINUX_SC_R2_OFF, 0)
61 Записывает в c->dwarf.loc[UNW_MIPS_R3] значение DWARF_LOC (sc_addr + LINUX_SC_R3_OFF, 0)
62 Записывает в c->dwarf.loc[UNW_MIPS_R4] значение DWARF_LOC (sc_addr + LINUX_SC_R4_OFF, 0)
63 Записывает в c->dwarf.loc[UNW_MIPS_R5] значение DWARF_LOC (sc_addr + LINUX_SC_R5_OFF, 0)
64 Записывает в c->dwarf.loc[UNW_MIPS_R6] значение DWARF_LOC (sc_addr + LINUX_SC_R6_OFF, 0)
65 Записывает в c->dwarf.loc[UNW_MIPS_R7] значение DWARF_LOC (sc_addr + LINUX_SC_R7_OFF, 0)
66 Записывает в c->dwarf.loc[UNW_MIPS_R8] значение DWARF_LOC (sc_addr + LINUX_SC_R8_OFF, 0)
67 Записывает в c->dwarf.loc[UNW_MIPS_R9] значение DWARF_LOC (sc_addr + LINUX_SC_R9_OFF, 0)
68 Записывает в c->dwarf.loc[UNW_MIPS_R10] значение DWARF_LOC (sc_addr + LINUX_SC_R10_OFF, 0)
69 Записывает в c->dwarf.loc[UNW_MIPS_R11] значение DWARF_LOC (sc_addr + LINUX_SC_R11_OFF, 0)
70 Записывает в c->dwarf.loc[UNW_MIPS_R12] значение DWARF_LOC (sc_addr + LINUX_SC_R12_OFF, 0)
71 Записывает в c->dwarf.loc[UNW_MIPS_R13] значение DWARF_LOC (sc_addr + LINUX_SC_R13_OFF, 0)
72 Записывает в c->dwarf.loc[UNW_MIPS_R14] значение DWARF_LOC (sc_addr + LINUX_SC_R14_OFF, 0)
73 Записывает в c->dwarf.loc[UNW_MIPS_R15] значение DWARF_LOC (sc_addr + LINUX_SC_R15_OFF, 0)
74 Записывает в c->dwarf.loc[UNW_MIPS_R16] значение DWARF_LOC (sc_addr + LINUX_SC_R16_OFF, 0)
75 Записывает в c->dwarf.loc[UNW_MIPS_R17] значение DWARF_LOC (sc_addr + LINUX_SC_R17_OFF, 0)
76 Записывает в c->dwarf.loc[UNW_MIPS_R18] значение DWARF_LOC (sc_addr + LINUX_SC_R18_OFF, 0)
77 Записывает в c->dwarf.loc[UNW_MIPS_R19] значение DWARF_LOC (sc_addr + LINUX_SC_R19_OFF, 0)
78 Записывает в c->dwarf.loc[UNW_MIPS_R20] значение DWARF_LOC (sc_addr + LINUX_SC_R20_OFF, 0)
79 Записывает в c->dwarf.loc[UNW_MIPS_R21] значение DWARF_LOC (sc_addr + LINUX_SC_R21_OFF, 0)
80 Записывает в c->dwarf.loc[UNW_MIPS_R22] значение DWARF_LOC (sc_addr + LINUX_SC_R22_OFF, 0)
81 Записывает в c->dwarf.loc[UNW_MIPS_R23] значение DWARF_LOC (sc_addr + LINUX_SC_R23_OFF, 0)
82 Записывает в c->dwarf.loc[UNW_MIPS_R24] значение DWARF_LOC (sc_addr + LINUX_SC_R24_OFF, 0)
83 Записывает в c->dwarf.loc[UNW_MIPS_R25] значение DWARF_LOC (sc_addr + LINUX_SC_R25_OFF, 0)
84 Записывает в c->dwarf.loc[UNW_MIPS_R26] значение DWARF_LOC (sc_addr + LINUX_SC_R26_OFF, 0)
85 Записывает в c->dwarf.loc[UNW_MIPS_R27] значение DWARF_LOC (sc_addr + LINUX_SC_R27_OFF, 0)
86 Записывает в c->dwarf.loc[UNW_MIPS_R28] значение DWARF_LOC (sc_addr + LINUX_SC_R28_OFF, 0)
87 Записывает в c->dwarf.loc[UNW_MIPS_R29] значение DWARF_LOC (sc_addr + LINUX_SC_R29_OFF, 0)
88 Записывает в c->dwarf.loc[UNW_MIPS_R30] значение DWARF_LOC (sc_addr + LINUX_SC_R30_OFF, 0)
89 Записывает в c->dwarf.loc[UNW_MIPS_R31] значение DWARF_LOC (sc_addr + LINUX_SC_R31_OFF, 0)
90 Записывает в c->dwarf.loc[UNW_MIPS_PC] значение DWARF_LOC (sc_addr + LINUX_SC_PC_OFF, 0)
93 Вызывает dwarf_get (&c->dwarf, c->dwarf.loc[UNW_MIPS_R29], &c->dwarf.cfa)
95 Если ((ret = dwarf_get(&c->dwarf, DWARF_LOC(sc_addr + LINUX_SC_PC_OFF, 0), &c->dwarf.ip)) < 0)
97   Возвращает ret
99 Если ((ret = dwarf_get(&c->dwarf, DWARF_LOC(sc_addr + LINUX_SC_R31_OFF, 0), &ra)) < 0)
101   Возвращает ret
102 Если ((ret = dwarf_get(&c->dwarf, DWARF_LOC(sc_addr + LINUX_SC_R30_OFF, 0), &fp)) < 0)
104   Возвращает ret
106 Вызывает Debug (2, "SH (ip=0x%016llx, ra=0x%016llx, sp=0x%016llx, fp=0x%016llx)\n", (unsigned long long)c->dwarf.ip, (unsigned long long)ra, (unsigned long long)c->dwarf.cfa, (unsigned long long)fp)
110 Записывает в c->dwarf.pi_valid значение 0
111 Записывает в c->dwarf.use_prev_instr значение 0
113 Возвращает 1
```

<a id="sym-1608378"></a>

## is_valid_fp_val

Source/ThirdParty/Android/libunwind/libunwind/src/mips/Gstep.c, строка 119 · function

```
int is_valid_fp_val(unw_word_t cfa_val,unw_word_t fp_val)
```

AST · строки 119–122

```
121 Возвращает fp_val > 0 && cfa_val > 0 && fp_val >cfa_val && (fp_val - cfa_val < 0x4000)
```

<a id="sym-1608379"></a>

## _step_n64

Source/ThirdParty/Android/libunwind/libunwind/src/mips/Gstep.c, строка 124 · function

```
int _step_n64(struct cursor * c)
```

AST · строки 124–204

```
126 Операция — #define FP_REG UNW_MIPS_R30
127 Операция — #define SP_REG UNW_MIPS_R29
128 Операция — #define RA_REG UNW_MIPS_R31
131 Объявляет — int ret;
132 Объявляет — unw_word_t current_fp_val = 0;
133 Объявляет — unw_word_t current_ra_val = 0;
134 Объявляет — unw_word_t current_sp_val = 0;
135 Объявляет — struct dwarf_loc up_fp_loc = DWARF_NULL_LOC;
136 Объявляет — struct dwarf_loc up_ra_loc = DWARF_NULL_LOC;
138 Записывает в ret значение dwarf_get (&c->dwarf, c->dwarf.loc[SP_REG], &current_sp_val)
139 Если (ret < 0)
141   Вызывает Debug (2, "returning %d [SP=0x%lx]\n", ret, DWARF_GET_LOC (c->dwarf.loc[FP_REG]))
143   Возвращает ret
145 Записывает в ret значение dwarf_get (&c->dwarf, c->dwarf.loc[FP_REG], &current_fp_val)
146 Если (ret < 0)
148   Вызывает Debug (2, "returning %d [FP=0x%lx]\n", ret, DWARF_GET_LOC (c->dwarf.loc[FP_REG]))
150   Возвращает ret
152 Записывает в ret значение dwarf_get (&c->dwarf, c->dwarf.loc[RA_REG], &current_ra_val)
153 Если (ret < 0)
155   Вызывает Debug (2, "returning %d [RA=0x%lx]\n", ret, DWARF_GET_LOC (c->dwarf.loc[RA_REG]))
157   Возвращает ret
160 Вызывает Debug(2, "BEGIN GUESSING WITH SP:%p FP:%p CFA:%p at %p, RA:%p\n", current_sp_val, current_fp_val, c->dwarf.cfa, c->dwarf.ip, current_ra_val )
165 Если (current_fp_val == current_sp_val)
167   Записывает в up_fp_loc значение c->dwarf.loc[FP_REG]
168   Записывает в up_ra_loc значение c->dwarf.loc[RA_REG]
169 Иначе
169   Если (is_valid_fp_val(c->dwarf.cfa, current_fp_val))
175     Записывает в up_fp_loc значение DWARF_MEM_LOC (c, current_fp_val+16)
176     Записывает в up_ra_loc значение DWARF_MEM_LOC (c, current_fp_val+24)
177     Объявляет — unw_word_t up_fp_val = 0;
178     Записывает в ret значение dwarf_get (&c->dwarf, up_fp_loc, &up_fp_val)
179     Если (ret > 0 && is_valid_fp_val(current_fp_val, up_fp_val))
180       Записывает в c->dwarf.loc[FP_REG] значение up_fp_loc
184 Если (DWARF_IS_NULL_LOC (up_fp_loc))
186   Записывает в ret значение 0
187   Вызывает Debug (2, "NULL %%fp loc, returning %d\n", ret)
188   Возвращает ret
191 Записывает в c->dwarf.loc[UNW_MIPS_PC] значение c->dwarf.loc[RA_REG]
192 Записывает в c->dwarf.loc[RA_REG] значение up_ra_loc
193 Записывает в c->dwarf.loc[SP_REG] значение up_fp_loc
194 Записывает в c->dwarf.loc[FP_REG] значение up_fp_loc
195 Записывает в c->dwarf.use_prev_instr значение 1
197 Если (c->dwarf.ip == current_ra_val && current_fp_val == current_sp_val)
199   Записывает в c->dwarf.ip значение 0
200 Иначе
201   Записывает в c->dwarf.ip значение current_ra_val
203 Возвращает (c->dwarf.ip == 0) ? 0 : 1
```

<a id="sym-1608380"></a>

## unw_step

Source/ThirdParty/Android/libunwind/libunwind/src/mips/Gstep.c, строка 207 · function

```
int unw_step(unw_cursor_t * cursor)
```

AST · строки 207–230

```
209 Объявляет — struct cursor *c = (struct cursor *) cursor;
210 Объявляет — int ret;
212 Записывает в ret значение mips_handle_signal_frame (cursor)
213 Если (ret < 0)
215   Записывает в ret значение dwarf_step (&c->dwarf)
217 Если (unlikely (ret == -UNW_ESTOPUNWIND))
218   Возвращает ret
220 Если (unlikely (ret < 0))
222   Ветка препроцессора — #if _MIPS_SIM == _ABI64
223     Возвращает _step_n64(c)
224     Ветка препроцессора — #else
225       Возвращает ret
229 Возвращает (c->dwarf.ip == 0) ? 0 : 1
```

<a id="sym-1608381"></a>

## main

Source/ThirdParty/Android/libunwind/libunwind/src/mips/gen-offsets.c, строка 12 · function

```
int main(void)
```

AST · строки 12–30

```
14 Вызывает printf ( "/* Linux-specific definitions: */\n\n" "/* Define various structure offsets to simplify cross-compilation.  */\n\n" "/* Offsets for MIPS Linux \"ucontext_t\":  */\n\n")
21 Вызывает UC ("FLAGS", uc_flags)
22 Вызывает UC ("LINK", uc_link)
23 Вызывает UC ("STACK", uc_stack)
24 Вызывает UC ("MCONTEXT", uc_mcontext)
25 Вызывает UC ("SIGMASK", uc_sigmask)
27 Вызывает UC ("MCONTEXT_GREGS", uc_mcontext.gregs)
29 Возвращает 0
```

<a id="sym-1608382"></a>

## unw_is_fpreg

Source/ThirdParty/Android/libunwind/libunwind/src/mips/is_fpreg.c, строка 31 · function

```
int unw_is_fpreg(int regnum)
```

AST · строки 31–35

```
34 Возвращает 0
```

<a id="sym-1608383"></a>

## unw_regname

Source/ThirdParty/Android/libunwind/libunwind/src/mips/regname.c, строка 40 · function

```
const char * unw_regname(unw_regnum_t reg)
```

AST · строки 40–48

```
42 Если (reg < (unw_regnum_t) ARRAY_SIZE (regname))
43   Возвращает regname[reg]
44 Иначе
44   Если (reg == UNW_MIPS_PC)
45     Возвращает "pc"
46   Иначе
47     Возвращает "???"
```

<a id="sym-1608384"></a>

## get_mem

Source/ThirdParty/Android/libunwind/libunwind/src/os-freebsd.c, строка 36 · function

```
void * get_mem(size_t sz)
```

AST · строки 36–44

```
38 Объявляет — void *res;
40 Записывает в res значение mmap(NULL, sz, PROT_READ | PROT_WRITE, MAP_ANON | MAP_PRIVATE, -1, 0)
41 Если (res == MAP_FAILED)
42   Возвращает (NULL)
43 Возвращает (res)
```

<a id="sym-1608385"></a>

## free_mem

Source/ThirdParty/Android/libunwind/libunwind/src/os-freebsd.c, строка 47 · function

```
void free_mem(void * ptr,size_t sz)
```

Передаёт управление munmap с аргументами ptr, sz. Сам вызов записан как отдельная инструкция.

AST · строки 47–50

```
49 Вызывает munmap(ptr, sz)
```

<a id="sym-1608386"></a>

## get_pid_by_tid

Source/ThirdParty/Android/libunwind/libunwind/src/os-freebsd.c, строка 53 · function

```
int get_pid_by_tid(int tid)
```

AST · строки 53–89

```
55 Объявляет — int mib[3], error;
56 Объявляет — size_t len, len1;
57 Объявляет — char *buf;
58 Объявляет — struct kinfo_proc *kv;
59 Объявляет — unsigned i, pid;
61 Записывает в len значение 0
62 Записывает в mib[0] значение CTL_KERN
63 Записывает в mib[1] значение KERN_PROC
64 Записывает в mib[2] значение KERN_PROC_ALL
66 Записывает в error значение sysctl(mib, 3, NULL, &len, NULL, 0)
67 Если (error == -1)
68   Возвращает (-1)
69 Записывает в len1 значение len * 4 / 3
70 Записывает в buf значение get_mem(len1)
71 Если (buf == NULL)
72   Возвращает (-1)
73 Записывает в len значение len1
74 Записывает в error значение sysctl(mib, 3, buf, &len, NULL, 0)
75 Если (error == -1)
76   Вызывает free_mem(buf, len1)
77   Возвращает (-1)
79 Записывает в pid значение -1
80 Цикл — for (i = 0, kv = (struct kinfo_proc *)buf; i < len / sizeof(*kv); i++, kv++)
82   Если (kv->ki_tid == tid)
83     Записывает в pid значение kv->ki_pid
84     Выходит из ближайшего цикла или switch — break;
87 Вызывает free_mem(buf, len1)
88 Возвращает (pid)
```

<a id="sym-1608387"></a>

## tdep_get_elf_image

Source/ThirdParty/Android/libunwind/libunwind/src/os-freebsd.c, строка 92 · function

```
int tdep_get_elf_image(struct elf_image * ei,pid_t pid,unw_word_t ip,unsigned long * segbase,unsigned long * mapoff,char * path,size_t pathlen)
```

AST · строки 92–145

```
95 Объявляет — int mib[4], error, ret;
96 Объявляет — size_t len, len1;
97 Объявляет — char *buf, *bp, *eb;
98 Объявляет — struct kinfo_vmentry *kv;
100 Записывает в len значение 0
101 Записывает в mib[0] значение CTL_KERN
102 Записывает в mib[1] значение KERN_PROC
103 Записывает в mib[2] значение KERN_PROC_VMMAP
104 Записывает в mib[3] значение pid
106 Записывает в error значение sysctl(mib, 4, NULL, &len, NULL, 0)
107 Если (error == -1)
108   Если (errno == ESRCH)
109     Записывает в mib[3] значение get_pid_by_tid(pid)
110     Если (mib[3] != -1)
111       Записывает в error значение sysctl(mib, 4, NULL, &len, NULL, 0)
112     Если (error == -1)
113       Возвращает (-UNW_EUNSPEC)
114   Иначе
115     Возвращает (-UNW_EUNSPEC)
117 Записывает в len1 значение len * 4 / 3
118 Записывает в buf значение get_mem(len1)
119 Если (buf == NULL)
120   Возвращает (-UNW_EUNSPEC)
121 Записывает в len значение len1
122 Записывает в error значение sysctl(mib, 4, buf, &len, NULL, 0)
123 Если (error == -1)
124   Вызывает free_mem(buf, len1)
125   Возвращает (-UNW_EUNSPEC)
127 Записывает в ret значение -UNW_EUNSPEC
128 Цикл — for (bp = buf, eb = buf + len; bp < eb; bp += kv->kve_structsize)
129   Записывает в kv значение (struct kinfo_vmentry *)(uintptr_t)bp
130   Если (ip < kv->kve_start || ip >= kv->kve_end)
131     Переходит к следующей итерации — continue;
132   Если (kv->kve_type != KVME_TYPE_VNODE)
133     Переходит к следующей итерации — continue;
134   Записывает в *segbase значение kv->kve_start
135   Записывает в *mapoff значение kv->kve_offset
136   Если (path)
138     Вызывает strncpy(path, kv->kve_path, pathlen)
140   Записывает в ret значение elf_map_image (ei, kv->kve_path)
141   Выходит из ближайшего цикла или switch — break;
143 Вызывает free_mem(buf, len1)
144 Возвращает (ret)
```

<a id="sym-1608388"></a>

## tdep_get_exe_image_path

Source/ThirdParty/Android/libunwind/libunwind/src/os-freebsd.c, строка 150 · function

```
void tdep_get_exe_image_path(char * path)
```

AST · строки 150–164

```
152 Объявляет — int mib[4], error;
153 Объявляет — size_t len;
155 Записывает в len значение 0
156 Записывает в mib[0] значение CTL_KERN
157 Записывает в mib[1] значение KERN_PROC
158 Записывает в mib[2] значение KERN_PROC_PATHNAME
159 Записывает в mib[3] значение getpid()
161 Записывает в error значение sysctl(mib, 4, path, &len, NULL, 0)
162 Если (error == -1)
163   Записывает в path[0] значение 0
```

<a id="sym-1608389"></a>

## tdep_get_elf_image

Source/ThirdParty/Android/libunwind/libunwind/src/os-hpux.c, строка 35 · function

```
HIDDEN int tdep_get_elf_image(struct elf_image * ei,pid_t pid,unw_word_t ip,unsigned long * segbase,unsigned long * mapoff,char * path,size_t pathlen)
```

AST · строки 35–67

```
39 Объявляет — struct load_module_desc lmd;
40 Объявляет — const char *path2;
42 Если (pid != getpid ())
44   Вызывает printf ("%s: remote case not implemented yet\n", __FUNCTION__)
45   Возвращает -UNW_ENOINFO
48 Если (!dlmodinfo (ip, &lmd, sizeof (lmd), NULL, 0, 0))
49   Возвращает -UNW_ENOINFO
51 Записывает в *segbase значение lmd.text_base
52 Записывает в *mapoff значение 0
54 Записывает в path2 значение dlgetname (&lmd, sizeof (lmd), NULL, 0, 0)
55 Если (!path2)
56   Возвращает -UNW_ENOINFO
57 Если (path)
59   Вызывает strncpy(path, path2, pathlen)
60   Записывает в path[pathlen - 1] значение '\0'
61   Если (strcmp(path, path2) != 0)
62     Вызывает Debug(1, "buffer size (%d) not big enough to hold path\n", pathlen)
64 Вызывает Debug(1, "segbase=%lx, mapoff=%lx, path=%s\n", *segbase, *mapoff, path)
66 Возвращает elf_map_image (ei, path)
```

<a id="sym-1608390"></a>

## tdep_get_exe_image_path

Source/ThirdParty/Android/libunwind/libunwind/src/os-hpux.c, строка 72 · function

```
void tdep_get_exe_image_path(char * path)
```

AST · строки 72–75

```
74 Записывает в path[0] значение 0
```

<a id="sym-1608391"></a>

## tdep_get_elf_image

Source/ThirdParty/Android/libunwind/libunwind/src/os-linux.c, строка 39 · function

```
int tdep_get_elf_image(struct elf_image * ei,pid_t pid,unw_word_t ip,unsigned long * segbase,unsigned long * mapoff,char * path,size_t pathlen)
```

AST · строки 39–107

```
43 Объявляет — struct map_iterator mi;
44 Объявляет — int found = 0, rc;
45 Объявляет — unsigned long hi;
46 Объявляет — char root[sizeof ("/proc/0123456789/root")], *cp;
47 Объявляет — char *full_path;
48 Объявляет — struct stat st;
49 Объявляет — char full_path_buff[FULL_PATH_BUFF_SZ];
51 Если (maps_init (&mi, pid) < 0)
52   Возвращает -1
54 Цикл с условием — while (maps_next (&mi, segbase, &hi, mapoff, NULL))
55   Если (ip >= *segbase && ip < hi)
57     Записывает в found значение 1
58     Выходит из ближайшего цикла или switch — break;
61 Если (!found)
63   Вызывает maps_close (&mi)
64   Возвращает -1
67 Записывает в full_path значение mi.path
70 Вызывает memcpy (root, "/proc/", 6)
71 Записывает в cp значение unw_ltoa (root + 6, pid)
72 Вызывает assert (cp + 6 < root + sizeof (root))
73 Вызывает memcpy (cp, "/root", 6)
75 Если (!stat(root, &st) && S_ISDIR(st.st_mode))
77   Объявляет — unsigned long _len = strlen(root) + strlen(mi.path) + 1;
78   Если (_len >= FULL_PATH_BUFF_SZ)
80     Записывает в full_path значение (char*) malloc(_len)
82   Иначе
84     Вызывает snprintf(full_path_buff, FULL_PATH_BUFF_SZ, "%s%s", root, mi.path)
85     Записывает в full_path значение &full_path_buff[0]
87   Если (!full_path)
88     Записывает в full_path значение mi.path
89   Иначе
91     Вызывает strcpy (full_path, root)
92     Вызывает strcat (full_path, mi.path)
96 Если (path)
98   Вызывает strncpy(path, full_path, pathlen)
100 Записывает в rc значение elf_map_image (ei, full_path)
102 Если (full_path && full_path != mi.path && full_path != &full_path_buff[0])
103   Вызывает free (full_path)
105 Вызывает maps_close (&mi)
106 Возвращает rc
```

<a id="sym-1608392"></a>

## tdep_get_exe_image_path

Source/ThirdParty/Android/libunwind/libunwind/src/os-linux.c, строка 112 · function

```
void tdep_get_exe_image_path(char * path)
```

Передаёт управление strcpy с аргументами path, "/proc/self/exe". Сам вызов записан как отдельная инструкция.

AST · строки 112–115

```
114 Вызывает strcpy(path, "/proc/self/exe")
```

<a id="sym-1608393"></a>

## callback

Source/ThirdParty/Android/libunwind/libunwind/src/os-qnx.c, строка 38 · function

```
int callback(const struct dl_phdr_info * info,size_t size,void * data)
```

AST · строки 38–54

```
40 Объявляет — int i;
41 Объявляет — struct cb_info *cbi = (struct cb_info*)data;
42 Цикл — for(i=0; i<info->dlpi_phnum; i++)
43   Объявляет — int segbase = info->dlpi_addr + info->dlpi_phdr[i].p_vaddr;
44   Если (cbi->ip >= segbase && cbi->ip < segbase + info->dlpi_phdr[i].p_memsz)
46     Записывает в cbi->path значение info->dlpi_name
47     Записывает в cbi->offset значение info->dlpi_phdr[i].p_offset
48     Записывает в cbi->segbase значение segbase
49     Возвращает 1
53 Возвращает 0
```

<a id="sym-1608394"></a>

## tdep_get_elf_image

Source/ThirdParty/Android/libunwind/libunwind/src/os-qnx.c, строка 57 · function

```
int tdep_get_elf_image(struct elf_image * ei,pid_t pid,unw_word_t ip,unsigned long * segbase,unsigned long * mapoff,char * path,size_t pathlen)
```

AST · строки 57–107

```
61 Объявляет — struct cb_info cbi;
62 Объявляет — int ret = -1;
63 Записывает в cbi.ip значение ip
64 Записывает в cbi.segbase значение 0
65 Записывает в cbi.offset значение 0
66 Записывает в cbi.path значение NULL
87 Если (pid != getpid())
90   Возвращает -1
93 Если (dl_iterate_phdr (callback, &cbi) != 0)
95   Если (path)
97     Вызывает strncpy (path, cbi.path, pathlen)
100   Записывает в *mapoff значение cbi.offset
101   Записывает в *segbase значение cbi.segbase
103   Записывает в ret значение elf_map_image (ei, cbi.path)
106 Возвращает ret
```

<a id="sym-1608395"></a>

## tdep_get_exe_image_path

Source/ThirdParty/Android/libunwind/libunwind/src/os-qnx.c, строка 112 · function

```
void tdep_get_exe_image_path(char * path)
```

AST · строки 112–115

```
114 Записывает в path[0] значение 0
```

<a id="sym-1608396"></a>

## tdep_get_elf_image

Source/ThirdParty/Android/libunwind/libunwind/src/os-solaris.c, строка 33 · function

```
int tdep_get_elf_image(struct elf_image * ei,pid_t pid,unw_word_t ip,unsigned long * segbase,unsigned long * mapoff,char * path,size_t pathlen)
```

AST · строки 33–63

```
37 Объявляет — struct map_iterator mi;
38 Объявляет — int found = 0, rc;
39 Объявляет — unsigned long hi;
41 Если (maps_init (&mi, pid) < 0)
42   Возвращает -1
44 Цикл с условием — while (maps_next (&mi, segbase, &hi, mapoff, NULL))
45   Если (ip >= *segbase && ip < hi)
47     Записывает в found значение 1
48     Выходит из ближайшего цикла или switch — break;
51 Если (!found)
53   Вызывает maps_close (&mi)
54   Возвращает -1
56 Если (path)
58   Вызывает strncpy(path, mi.path, pathlen)
60 Записывает в rc значение elf_map_image (ei, mi.path)
61 Вызывает maps_close (&mi)
62 Возвращает rc
```

<a id="sym-1608397"></a>

## tdep_get_exe_image_path

Source/ThirdParty/Android/libunwind/libunwind/src/os-solaris.c, строка 68 · function

```
void tdep_get_exe_image_path(char * path)
```

AST · строки 68–71

```
70 Вызывает strcpy(path, getexecname())
```

<a id="sym-1608398"></a>

## unw_apply_reg_state

Source/ThirdParty/Android/libunwind/libunwind/src/ppc/Gapply_reg_state.c, строка 31 · function

```
int unw_apply_reg_state(unw_cursor_t * cursor,void * reg_states_data)
```

AST · строки 31–37

```
34 Объявляет — struct cursor *c = (struct cursor *) cursor;
36 Возвращает dwarf_apply_reg_state (&c->dwarf, (dwarf_reg_state_t *)reg_states_data)
```

<a id="sym-1608399"></a>

## unw_get_proc_info

Source/ThirdParty/Android/libunwind/libunwind/src/ppc/Gget_proc_info.c, строка 30 · function

```
int unw_get_proc_info(unw_cursor_t * cursor,unw_proc_info_t * pi)
```

AST · строки 30–41

```
32 Объявляет — struct cursor *c = (struct cursor *) cursor;
33 Объявляет — int ret;
35 Записывает в ret значение dwarf_make_proc_info (&c->dwarf)
36 Если (ret < 0)
37   Возвращает ret
39 Записывает в *pi значение c->dwarf.pi
40 Возвращает 0
```

<a id="sym-1608400"></a>

## unw_get_save_loc

Source/ThirdParty/Android/libunwind/libunwind/src/ppc/Gget_save_loc.c, строка 30 · function

```
int unw_get_save_loc(unw_cursor_t * cursor,int reg,unw_save_loc_t * sloc)
```

AST · строки 30–34

```
33 Возвращает 0
```

<a id="sym-1608401"></a>

## unw_init_local

Source/ThirdParty/Android/libunwind/libunwind/src/ppc/Ginit_local.c, строка 38 · function

```
int unw_init_local(unw_cursor_t * cursor,ucontext_t * uc)
```

AST · строки 38–42

```
41 Возвращает -UNW_EINVAL
```

<a id="sym-1608402"></a>

## unw_init_local_common

Source/ThirdParty/Android/libunwind/libunwind/src/ppc/Ginit_local.c, строка 47 · function

```
int unw_init_local_common(unw_cursor_t * cursor,ucontext_t * uc,unsigned use_prev_instr)
```

AST · строки 47–63

```
49 Объявляет — struct cursor *c = (struct cursor *) cursor;
51 Если (!atomic_load(&tdep_init_done))
52   Вызывает tdep_init ()
54 Вызывает Debug (1, "(cursor=%p)\n", c)
56 Записывает в c->dwarf.as значение unw_local_addr_space
57 Записывает в c->dwarf.as_arg значение uc
58 Ветка препроцессора — #ifdef UNW_TARGET_PPC64
59   Возвращает common_init_ppc64 (c, use_prev_instr)
60   Ветка препроцессора — #else
61     Возвращает common_init_ppc32 (c, use_prev_instr)
```

<a id="sym-1608403"></a>

## unw_init_local

Source/ThirdParty/Android/libunwind/libunwind/src/ppc/Ginit_local.c, строка 66 · function

```
int unw_init_local(unw_cursor_t * cursor,ucontext_t * uc)
```

Возвращает результат unw_init_local_common с аргументами cursor, uc, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–69

```
68 Возвращает unw_init_local_common(cursor, uc, 1)
```

<a id="sym-1608404"></a>

## unw_init_local2

Source/ThirdParty/Android/libunwind/libunwind/src/ppc/Ginit_local.c, строка 72 · function

```
int unw_init_local2(unw_cursor_t * cursor,ucontext_t * uc,int flag)
```

AST · строки 72–86

```
74 Если (!flag)
76   Возвращает unw_init_local_common(cursor, uc, 1)
78 Иначе
78   Если (flag == UNW_INIT_SIGNAL_FRAME)
80     Возвращает unw_init_local_common(cursor, uc, 0)
82   Иначе
84     Возвращает -UNW_EINVAL
```

<a id="sym-1608405"></a>

## unw_init_remote

Source/ThirdParty/Android/libunwind/libunwind/src/ppc/Ginit_remote.c, строка 37 · function

```
int unw_init_remote(unw_cursor_t * cursor,unw_addr_space_t as,void * as_arg)
```

AST · строки 37–60

```
39 Ветка препроцессора — #ifdef UNW_LOCAL_ONLY
40   Возвращает -UNW_EINVAL
41   Ветка препроцессора — #else /* !UNW_LOCAL_ONLY */
42     Объявляет — struct cursor *c = (struct cursor *) cursor;
44     Если (!atomic_load(&tdep_init_done))
45       Вызывает tdep_init ()
47     Вызывает Debug (1, "(cursor=%p)\n", c)
49     Записывает в c->dwarf.as значение as
50     Записывает в c->dwarf.as_arg значение as_arg
52     Ветка препроцессора — #ifdef UNW_TARGET_PPC64
53       Возвращает common_init_ppc64 (c, 0)
54       Ветка препроцессора — #elif UNW_TARGET_PPC32
55         Возвращает common_init_ppc32 (c, 0)
56         Ветка препроцессора — #else
57           Операция — #error init_remote :: NO VALID PPC ARCH!
```

<a id="sym-1608406"></a>

## unw_is_signal_frame

Source/ThirdParty/Android/libunwind/libunwind/src/ppc/Gis_signal_frame.c, строка 31 · function

```
int unw_is_signal_frame(unw_cursor_t * cursor)
```

AST · строки 31–78

```
33 Объявляет — struct cursor *c = (struct cursor *) cursor;
34 Объявляет — unw_word_t w0, w1, i0, i1, i2, ip;
35 Объявляет — unw_addr_space_t as;
36 Объявляет — unw_accessors_t *a;
37 Объявляет — void *arg;
38 Объявляет — int ret;
40 Записывает в as значение c->dwarf.as
41 Записывает в as->validate значение 1
42 Записывает в arg значение c->dwarf.as_arg
51 Записывает в ip значение c->dwarf.ip
52 Если (ip == 0)
53   Возвращает 0
59 Записывает в a значение unw_get_accessors_int (as)
60 Если ((ret = (*a->access_mem) (as, ip, &w0, 0, arg)) < 0 || (ret = (*a->access_mem) (as, ip + 8, &w1, 0, arg)) < 0)
62   Возвращает 0
64 Если (tdep_big_endian (as))
66   Записывает в i0 значение w0 >> 32
67   Записывает в i1 значение w0 & 0xffffffffUL
68   Записывает в i2 значение w1 >> 32
70 Иначе
72   Записывает в i0 значение w0 & 0xffffffffUL
73   Записывает в i1 значение w0 >> 32
74   Записывает в i2 значение w1 & 0xffffffffUL
77 Возвращает (i0 == 0x38210080 && i1 == 0x380000ac && i2 == 0x44000002)
```

<a id="sym-1608407"></a>

## unw_reg_states_iterate

Source/ThirdParty/Android/libunwind/libunwind/src/ppc/Greg_states_iterate.c, строка 31 · function

```
int unw_reg_states_iterate(unw_cursor_t * cursor,unw_reg_states_callback cb,void * token)
```

AST · строки 31–37

```
34 Объявляет — struct cursor *c = (struct cursor *) cursor;
36 Возвращает dwarf_reg_states_iterate (&c->dwarf, cb, token)
```

<a id="sym-1608408"></a>

## unw_apply_reg_state

Source/ThirdParty/Android/libunwind/libunwind/src/ppc32/Gapply_reg_state.c, строка 31 · function

```
int unw_apply_reg_state(unw_cursor_t * cursor,void * reg_states_data)
```

AST · строки 31–37

```
34 Объявляет — struct cursor *c = (struct cursor *) cursor;
36 Возвращает dwarf_apply_reg_state (&c->dwarf, (dwarf_reg_state_t *)reg_states_data)
```

<a id="sym-1608409"></a>

## unw_create_addr_space

Source/ThirdParty/Android/libunwind/libunwind/src/ppc32/Gcreate_addr_space.c, строка 33 · function

```
unw_addr_space_t unw_create_addr_space(unw_accessors_t * a,int byte_order)
```

AST · строки 33–56

```
35 Ветка препроцессора — #ifdef UNW_LOCAL_ONLY
36   Возвращает NULL
37   Ветка препроцессора — #else
38     Объявляет — unw_addr_space_t as;
43     Если (byte_order != 0 && byte_order != UNW_BIG_ENDIAN)
44       Возвращает NULL
46     Записывает в as значение malloc (sizeof (*as))
47     Если (!as)
48       Возвращает NULL
50     Вызывает memset (as, 0, sizeof (*as))
52     Записывает в as->acc значение *a
54     Возвращает as
```

<a id="sym-1608410"></a>

## define_lock

Source/ThirdParty/Android/libunwind/libunwind/src/ppc32/Gglobal.c, строка 31 · prototype

```
HIDDEN define_lock(ppc32_lock)
```

Реализация для этой записи пока не установлена.

<a id="sym-1608411"></a>

## tdep_init

Source/ThirdParty/Android/libunwind/libunwind/src/ppc32/Gglobal.c, строка 112 · function

```
HIDDEN void tdep_init(void)
```

AST · строки 112–135

```
114 Объявляет — intrmask_t saved_mask;
116 Вызывает sigfillset (&unwi_full_mask)
118 Вызывает lock_acquire (&ppc32_lock, saved_mask)
120 Если (atomic_load(&tdep_init_done))
122   Переходит к метке — goto out;
124 Вызывает mi_init ()
126 Вызывает dwarf_init ()
128 Ветка препроцессора — #ifndef UNW_REMOTE_ONLY
129   Вызывает ppc32_local_addr_space_init ()
131 Вызывает atomic_store(&tdep_init_done, 1)
133 Операция — out: lock_release (&ppc32_lock, saved_mask);
```

<a id="sym-1608412"></a>

## uc_addr

Source/ThirdParty/Android/libunwind/libunwind/src/ppc32/Ginit.c, строка 46 · function

```
void * uc_addr(ucontext_t * uc,int reg)
```

AST с фрагментами · строки 46–94

```
48 Объявляет — void *addr;
50 Если ((unsigned) (reg - UNW_PPC32_R0) < 32)
50   Операция — 
51 Ветка препроцессора — #if defined(__linux__)
52   Записывает в addr значение &uc->uc_mcontext.uc_regs->gregs[reg - UNW_PPC32_R0]
53   Ветка препроцессора — #elif defined(__FreeBSD__)
54     Записывает в addr значение &uc->uc_mcontext.mc_gpr[reg - UNW_PPC32_R0]
57 Объявляет — else if ( ((unsigned) (reg - UNW_PPC32_F0) < 32) && ((unsigned) (reg - UNW_PPC32_F0) >= 0) )
60 Ветка препроцессора — #if defined(__linux__)
61   Записывает в addr значение &uc->uc_mcontext.uc_regs->fpregs.fpregs[reg - UNW_PPC32_F0]
62   Ветка препроцессора — #elif defined(__FreeBSD__)
63     Записывает в addr значение &uc->uc_mcontext.mc_fpreg[reg - UNW_PPC32_F0]
66 Фрагмент с неоднозначным синтаксисом — else { unsigned gregs_idx;
70 Выбор ветви — switch (reg)
72   Ветка UNW_PPC32_CTR
73     Записывает в gregs_idx значение CTR_IDX
74     Выходит из ближайшего цикла или switch — break;
75   Ветка UNW_PPC32_LR
76     Записывает в gregs_idx значение LINK_IDX
77     Выходит из ближайшего цикла или switch — break;
78   Ветка UNW_PPC32_XER
79     Записывает в gregs_idx значение XER_IDX
80     Выходит из ближайшего цикла или switch — break;
81   Ветка UNW_PPC32_CCR
82     Записывает в gregs_idx значение CCR_IDX
83     Выходит из ближайшего цикла или switch — break;
84   Ветка default
85     Возвращает NULL
87 Ветка препроцессора — #if defined(__linux__)
88   Записывает в addr значение &uc->uc_mcontext.uc_regs->gregs[gregs_idx]
89   Ветка препроцессора — #elif defined(__FreeBSD__)
90     Записывает в addr значение &uc->uc_mcontext.mc_gpr[gregs_idx]
```

<a id="sym-1608413"></a>

## tdep_uc_addr

Source/ThirdParty/Android/libunwind/libunwind/src/ppc32/Ginit.c, строка 99 · function

```
HIDDEN void * tdep_uc_addr(ucontext_t * uc,int reg)
```

AST · строки 99–102

```
101 Возвращает uc_addr (uc, reg)
```

<a id="sym-1608414"></a>

## put_unwind_info

Source/ThirdParty/Android/libunwind/libunwind/src/ppc32/Ginit.c, строка 107 · function

```
void put_unwind_info(unw_addr_space_t as,unw_proc_info_t * proc_info,void * arg)
```

AST · строки 107–110

```
108 Пустое тело функции.
```

<a id="sym-1608415"></a>

## get_dyn_info_list_addr

Source/ThirdParty/Android/libunwind/libunwind/src/ppc32/Ginit.c, строка 113 · function

```
int get_dyn_info_list_addr(unw_addr_space_t as,unw_word_t * dyn_info_list_addr,void * arg)
```

AST · строки 113–124

```
116 Ветка препроцессора — #ifndef UNW_LOCAL_ONLY
117   Операция — # pragma weak _U_dyn_info_list_addr
118   Если (!_U_dyn_info_list_addr)
119     Возвращает -UNW_ENOINFO
122 Записывает в *dyn_info_list_addr значение _U_dyn_info_list_addr ()
123 Возвращает 0
```

<a id="sym-1608416"></a>

## access_mem

Source/ThirdParty/Android/libunwind/libunwind/src/ppc32/Ginit.c, строка 127 · function

```
int access_mem(unw_addr_space_t as,unw_word_t addr,unw_word_t * val,int write,void * arg)
```

AST · строки 127–141

```
130 Если (write)
132   Вызывает Debug (12, "mem[%lx] <- %lx\n", addr, *val)
133   Записывает в *(unw_word_t *) addr значение *val
135 Иначе
137   Записывает в *val значение *(unw_word_t *) addr
138   Вызывает Debug (12, "mem[%lx] -> %lx\n", addr, *val)
140 Возвращает 0
```

<a id="sym-1608417"></a>

## access_reg

Source/ThirdParty/Android/libunwind/libunwind/src/ppc32/Ginit.c, строка 144 · function

```
int access_reg(unw_addr_space_t as,unw_regnum_t reg,unw_word_t * val,int write,void * arg)
```

AST · строки 144–173

```
147 Объявляет — unw_word_t *addr;
148 Объявляет — ucontext_t *uc = arg;
150 Если ( ((unsigned int) (reg - UNW_PPC32_F0) < 32) && ((unsigned int) (reg - UNW_PPC32_F0) >= 0))
152   Переходит к метке — goto badreg;
154 Записывает в addr значение uc_addr (uc, reg)
155 Если (!addr)
156   Переходит к метке — goto badreg;
158 Если (write)
160   Записывает в *(unw_word_t *) addr значение *val
161   Вызывает Debug (12, "%s <- %lx\n", unw_regname (reg), *val)
163 Иначе
165   Записывает в *val значение *(unw_word_t *) addr
166   Вызывает Debug (12, "%s -> %lx\n", unw_regname (reg), *val)
168 Возвращает 0
170 Операция — badreg: Debug (1, "bad register number %u\n", reg);
172 Возвращает -UNW_EBADREG
```

<a id="sym-1608418"></a>

## access_fpreg

Source/ThirdParty/Android/libunwind/libunwind/src/ppc32/Ginit.c, строка 176 · function

```
int access_fpreg(unw_addr_space_t as,unw_regnum_t reg,unw_fpreg_t * val,int write,void * arg)
```

AST · строки 176–205

```
179 Объявляет — ucontext_t *uc = arg;
180 Объявляет — unw_fpreg_t *addr;
182 Если ((unsigned) (reg - UNW_PPC32_F0) < 0)
183   Переходит к метке — goto badreg;
185 Записывает в addr значение uc_addr (uc, reg)
186 Если (!addr)
187   Переходит к метке — goto badreg;
189 Если (write)
191   Вызывает Debug (12, "%s <- %016Lf\n", unw_regname (reg), *val)
192   Записывает в *(unw_fpreg_t *) addr значение *val
194 Иначе
196   Записывает в *val значение *(unw_fpreg_t *) addr
197   Вызывает Debug (12, "%s -> %016Lf\n", unw_regname (reg), *val)
199 Возвращает 0
201 Операция — badreg: Debug (1, "bad register number %u\n", reg);
204 Возвращает -UNW_EBADREG
```

<a id="sym-1608419"></a>

## get_static_proc_name

Source/ThirdParty/Android/libunwind/libunwind/src/ppc32/Ginit.c, строка 208 · function

```
int get_static_proc_name(unw_addr_space_t as,unw_word_t ip,char * buf,size_t buf_len,unw_word_t * offp,void * arg)
```

AST · строки 208–213

```
212 Возвращает _Uelf32_get_proc_name (as, getpid (), ip, buf, buf_len, offp)
```

<a id="sym-1608420"></a>

## ppc32_local_addr_space_init

Source/ThirdParty/Android/libunwind/libunwind/src/ppc32/Ginit.c, строка 216 · function

```
HIDDEN void ppc32_local_addr_space_init(void)
```

AST · строки 216–229

```
218 Вызывает memset (&local_addr_space, 0, sizeof (local_addr_space))
219 Записывает в local_addr_space.caching_policy значение UNWI_DEFAULT_CACHING_POLICY
220 Записывает в local_addr_space.acc.find_proc_info значение dwarf_find_proc_info
221 Записывает в local_addr_space.acc.put_unwind_info значение put_unwind_info
222 Записывает в local_addr_space.acc.get_dyn_info_list_addr значение get_dyn_info_list_addr
223 Записывает в local_addr_space.acc.access_mem значение access_mem
224 Записывает в local_addr_space.acc.access_reg значение access_reg
225 Записывает в local_addr_space.acc.access_fpreg значение access_fpreg
226 Записывает в local_addr_space.acc.resume значение ppc32_local_resume
227 Записывает в local_addr_space.acc.get_proc_name значение get_static_proc_name
228 Вызывает unw_flush_cache (&local_addr_space, 0, 0)
```

<a id="sym-1608421"></a>

## unw_reg_states_iterate

Source/ThirdParty/Android/libunwind/libunwind/src/ppc32/Greg_states_iterate.c, строка 31 · function

```
int unw_reg_states_iterate(unw_cursor_t * cursor,unw_reg_states_callback cb,void * token)
```

AST · строки 31–37

```
34 Объявляет — struct cursor *c = (struct cursor *) cursor;
36 Возвращает dwarf_reg_states_iterate (&c->dwarf, cb, token)
```

<a id="sym-1608422"></a>

## tdep_access_reg

Source/ThirdParty/Android/libunwind/libunwind/src/ppc32/Gregs.c, строка 31 · function

```
HIDDEN int tdep_access_reg(struct cursor * c,unw_regnum_t reg,unw_word_t * valp,int write)
```

AST · строки 31–71

```
34 Объявляет — struct dwarf_loc loc;
36 Выбор ветви — switch (reg)
38   Ветка UNW_TDEP_IP
39     Если (write)
41       Записывает в c->dwarf.ip значение *valp
42       Если (c->dwarf.pi_valid && (*valp < c->dwarf.pi.start_ip || *valp >= c->dwarf.pi.end_ip))
44         Записывает в c->dwarf.pi_valid значение 0
46     Иначе
47       Записывает в *valp значение c->dwarf.ip
48     Возвращает 0
50   Ветка UNW_TDEP_SP
51     Если (write)
52       Возвращает -UNW_EREADONLYREG
53     Записывает в *valp значение c->dwarf.cfa
54     Возвращает 0
57   Ветка default
58     Выходит из ближайшего цикла или switch — break;
62 Если ((((unsigned) (reg - UNW_PPC32_F0)) <= 31))
63   Возвращает -UNW_EBADREG
65 Записывает в loc значение c->dwarf.loc[reg]
67 Если (write)
68   Возвращает dwarf_put (&c->dwarf, loc, *valp)
69 Иначе
70   Возвращает dwarf_get (&c->dwarf, loc, valp)
```

<a id="sym-1608423"></a>

## tdep_access_fpreg

Source/ThirdParty/Android/libunwind/libunwind/src/ppc32/Gregs.c, строка 74 · function

```
HIDDEN int tdep_access_fpreg(struct cursor * c,unw_regnum_t reg,unw_fpreg_t * valp,int write)
```

AST · строки 74–89

```
77 Объявляет — struct dwarf_loc loc;
79 Если ((unsigned) (reg - UNW_PPC32_F0) < 32)
81   Записывает в loc значение c->dwarf.loc[reg]
82   Если (write)
83     Возвращает dwarf_putfp (&c->dwarf, loc, *valp)
84   Иначе
85     Возвращает dwarf_getfp (&c->dwarf, loc, valp)
88 Возвращает -UNW_EBADREG
```

<a id="sym-1608424"></a>

## my_rt_sigreturn

Source/ThirdParty/Android/libunwind/libunwind/src/ppc32/Gresume.c, строка 37 · function

```
NORETURN long my_rt_sigreturn(void * new_sp)
```

AST · строки 37–41

```
40 Вызывает abort ()
```

<a id="sym-1608425"></a>

## ppc32_local_resume

Source/ThirdParty/Android/libunwind/libunwind/src/ppc32/Gresume.c, строка 44 · function

```
HIDDEN int ppc32_local_resume(unw_addr_space_t as,unw_cursor_t * cursor,void * arg)
```

AST · строки 44–48

```
47 Возвращает -UNW_EINVAL
```

<a id="sym-1608426"></a>

## establish_machine_state

Source/ThirdParty/Android/libunwind/libunwind/src/ppc32/Gresume.c, строка 56 · function

```
int establish_machine_state(struct cursor * c)
```

AST · строки 56–60

```
59 Возвращает 0
```

<a id="sym-1608427"></a>

## unw_resume

Source/ThirdParty/Android/libunwind/libunwind/src/ppc32/Gresume.c, строка 63 · function

```
int unw_resume(unw_cursor_t * cursor)
```

AST · строки 63–75

```
65 Объявляет — struct cursor *c = (struct cursor *) cursor;
66 Объявляет — int ret;
68 Вызывает Debug (1, "(cursor=%p)\n", c)
70 Если ((ret = establish_machine_state (c)) < 0)
71   Возвращает ret
73 Возвращает (*c->dwarf.as->acc.resume) (c->dwarf.as, (unw_cursor_t *) c, c->dwarf.as_arg)
```

<a id="sym-1608428"></a>

## unw_step

Source/ThirdParty/Android/libunwind/libunwind/src/ppc32/Gstep.c, строка 53 · function

```
int unw_step(unw_cursor_t * cursor)
```

AST · строки 53–309

```
55 Объявляет — struct cursor *c = (struct cursor *) cursor;
56 Объявляет — stack_frame_t dummy;
57 Объявляет — unw_word_t back_chain_offset, lr_save_offset;
58 Объявляет — struct dwarf_loc back_chain_loc, lr_save_loc, sp_loc, ip_loc;
59 Объявляет — int ret;
61 Вызывает Debug (1, "(cursor=%p, ip=0x%016lx)\n", c, (unsigned long) c->dwarf.ip)
63 Если (c->dwarf.ip == 0)
67   Возвращает 0
72 Записывает в ret значение dwarf_step (&c->dwarf)
74 Если (ret < 0 && ret != -UNW_ENOINFO)
76   Вызывает Debug (2, "returning %d\n", ret)
77   Возвращает ret
80 Если (unlikely (ret < 0))
82   Если (likely (unw_is_signal_frame (cursor) <= 0))
94     Записывает в back_chain_offset значение ((void *) &dummy.back_chain - (void *) &dummy)
95     Записывает в lr_save_offset значение ((void *) &dummy.lr_save - (void *) &dummy)
97     Записывает в back_chain_loc значение DWARF_LOC (c->dwarf.cfa + back_chain_offset, 0)
99     Если ((ret = dwarf_get (&c->dwarf, back_chain_loc, &c->dwarf.cfa)) < 0)
102       Вызывает Debug (2, "Unable to retrieve CFA from back chain in stack frame - %d\n", ret)
105       Возвращает ret
107     Если (c->dwarf.cfa == 0)
110       Возвращает 0
112     Записывает в lr_save_loc значение DWARF_LOC (c->dwarf.cfa + lr_save_offset, 0)
114     Если ((ret = dwarf_get (&c->dwarf, lr_save_loc, &c->dwarf.ip)) < 0)
116       Вызывает Debug (2, "Unable to retrieve IP from lr save in stack frame - %d\n", ret)
119       Возвращает ret
121     Записывает в ret значение 1
123   Иначе
135     Объявляет — unw_word_t ucontext = c->dwarf.cfa + __SIGNAL_FRAMESIZE;
137     Вызывает Debug (1, "signal frame, skip over trampoline\n")
139     Записывает в c->sigcontext_format значение PPC_SCF_LINUX_RT_SIGFRAME
140     Записывает в c->sigcontext_addr значение ucontext
142     Записывает в sp_loc значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_R1, 0)
143     Записывает в ip_loc значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_LINK, 0)
145     Записывает в ret значение dwarf_get (&c->dwarf, sp_loc, &c->dwarf.cfa)
146     Если (ret < 0)
148       Вызывает Debug (2, "returning %d\n", ret)
149       Возвращает ret
151     Записывает в ret значение dwarf_get (&c->dwarf, ip_loc, &c->dwarf.ip)
152     Если (ret < 0)
154       Вызывает Debug (2, "returning %d\n", ret)
155       Возвращает ret
162     Записывает в c->dwarf.loc[UNW_PPC32_R0] значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_R0, 0)
164     Записывает в c->dwarf.loc[UNW_PPC32_R1] значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_R1, 0)
166     Записывает в c->dwarf.loc[UNW_PPC32_R2] значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_R2, 0)
168     Записывает в c->dwarf.loc[UNW_PPC32_R3] значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_R3, 0)
170     Записывает в c->dwarf.loc[UNW_PPC32_R4] значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_R4, 0)
172     Записывает в c->dwarf.loc[UNW_PPC32_R5] значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_R5, 0)
174     Записывает в c->dwarf.loc[UNW_PPC32_R6] значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_R6, 0)
176     Записывает в c->dwarf.loc[UNW_PPC32_R7] значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_R7, 0)
178     Записывает в c->dwarf.loc[UNW_PPC32_R8] значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_R8, 0)
180     Записывает в c->dwarf.loc[UNW_PPC32_R9] значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_R9, 0)
182     Записывает в c->dwarf.loc[UNW_PPC32_R10] значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_R10, 0)
184     Записывает в c->dwarf.loc[UNW_PPC32_R11] значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_R11, 0)
186     Записывает в c->dwarf.loc[UNW_PPC32_R12] значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_R12, 0)
188     Записывает в c->dwarf.loc[UNW_PPC32_R13] значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_R13, 0)
190     Записывает в c->dwarf.loc[UNW_PPC32_R14] значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_R14, 0)
192     Записывает в c->dwarf.loc[UNW_PPC32_R15] значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_R15, 0)
194     Записывает в c->dwarf.loc[UNW_PPC32_R16] значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_R16, 0)
196     Записывает в c->dwarf.loc[UNW_PPC32_R17] значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_R17, 0)
198     Записывает в c->dwarf.loc[UNW_PPC32_R18] значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_R18, 0)
200     Записывает в c->dwarf.loc[UNW_PPC32_R19] значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_R19, 0)
202     Записывает в c->dwarf.loc[UNW_PPC32_R20] значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_R20, 0)
204     Записывает в c->dwarf.loc[UNW_PPC32_R21] значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_R21, 0)
206     Записывает в c->dwarf.loc[UNW_PPC32_R22] значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_R22, 0)
208     Записывает в c->dwarf.loc[UNW_PPC32_R23] значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_R23, 0)
210     Записывает в c->dwarf.loc[UNW_PPC32_R24] значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_R24, 0)
212     Записывает в c->dwarf.loc[UNW_PPC32_R25] значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_R25, 0)
214     Записывает в c->dwarf.loc[UNW_PPC32_R26] значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_R26, 0)
216     Записывает в c->dwarf.loc[UNW_PPC32_R27] значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_R27, 0)
218     Записывает в c->dwarf.loc[UNW_PPC32_R28] значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_R28, 0)
220     Записывает в c->dwarf.loc[UNW_PPC32_R29] значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_R29, 0)
222     Записывает в c->dwarf.loc[UNW_PPC32_R30] значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_R30, 0)
224     Записывает в c->dwarf.loc[UNW_PPC32_R31] значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_R31, 0)
227     Записывает в c->dwarf.loc[UNW_PPC32_LR] значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_LINK, 0)
229     Записывает в c->dwarf.loc[UNW_PPC32_CTR] значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_CTR, 0)
235     Записывает в c->dwarf.loc[UNW_PPC32_CCR] значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_CCR, 0)
237     Записывает в c->dwarf.loc[UNW_PPC32_XER] значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_XER, 0)
240     Записывает в c->dwarf.loc[UNW_PPC32_F0] значение DWARF_LOC (ucontext + UC_MCONTEXT_FREGS_R0, 0)
242     Записывает в c->dwarf.loc[UNW_PPC32_F1] значение DWARF_LOC (ucontext + UC_MCONTEXT_FREGS_R1, 0)
244     Записывает в c->dwarf.loc[UNW_PPC32_F2] значение DWARF_LOC (ucontext + UC_MCONTEXT_FREGS_R2, 0)
246     Записывает в c->dwarf.loc[UNW_PPC32_F3] значение DWARF_LOC (ucontext + UC_MCONTEXT_FREGS_R3, 0)
248     Записывает в c->dwarf.loc[UNW_PPC32_F4] значение DWARF_LOC (ucontext + UC_MCONTEXT_FREGS_R4, 0)
250     Записывает в c->dwarf.loc[UNW_PPC32_F5] значение DWARF_LOC (ucontext + UC_MCONTEXT_FREGS_R5, 0)
252     Записывает в c->dwarf.loc[UNW_PPC32_F6] значение DWARF_LOC (ucontext + UC_MCONTEXT_FREGS_R6, 0)
254     Записывает в c->dwarf.loc[UNW_PPC32_F7] значение DWARF_LOC (ucontext + UC_MCONTEXT_FREGS_R7, 0)
256     Записывает в c->dwarf.loc[UNW_PPC32_F8] значение DWARF_LOC (ucontext + UC_MCONTEXT_FREGS_R8, 0)
258     Записывает в c->dwarf.loc[UNW_PPC32_F9] значение DWARF_LOC (ucontext + UC_MCONTEXT_FREGS_R9, 0)
260     Записывает в c->dwarf.loc[UNW_PPC32_F10] значение DWARF_LOC (ucontext + UC_MCONTEXT_FREGS_R10, 0)
262     Записывает в c->dwarf.loc[UNW_PPC32_F11] значение DWARF_LOC (ucontext + UC_MCONTEXT_FREGS_R11, 0)
264     Записывает в c->dwarf.loc[UNW_PPC32_F12] значение DWARF_LOC (ucontext + UC_MCONTEXT_FREGS_R12, 0)
266     Записывает в c->dwarf.loc[UNW_PPC32_F13] значение DWARF_LOC (ucontext + UC_MCONTEXT_FREGS_R13, 0)
268     Записывает в c->dwarf.loc[UNW_PPC32_F14] значение DWARF_LOC (ucontext + UC_MCONTEXT_FREGS_R14, 0)
270     Записывает в c->dwarf.loc[UNW_PPC32_F15] значение DWARF_LOC (ucontext + UC_MCONTEXT_FREGS_R15, 0)
272     Записывает в c->dwarf.loc[UNW_PPC32_F16] значение DWARF_LOC (ucontext + UC_MCONTEXT_FREGS_R16, 0)
274     Записывает в c->dwarf.loc[UNW_PPC32_F17] значение DWARF_LOC (ucontext + UC_MCONTEXT_FREGS_R17, 0)
276     Записывает в c->dwarf.loc[UNW_PPC32_F18] значение DWARF_LOC (ucontext + UC_MCONTEXT_FREGS_R18, 0)
278     Записывает в c->dwarf.loc[UNW_PPC32_F19] значение DWARF_LOC (ucontext + UC_MCONTEXT_FREGS_R19, 0)
280     Записывает в c->dwarf.loc[UNW_PPC32_F20] значение DWARF_LOC (ucontext + UC_MCONTEXT_FREGS_R20, 0)
282     Записывает в c->dwarf.loc[UNW_PPC32_F21] значение DWARF_LOC (ucontext + UC_MCONTEXT_FREGS_R21, 0)
284     Записывает в c->dwarf.loc[UNW_PPC32_F22] значение DWARF_LOC (ucontext + UC_MCONTEXT_FREGS_R22, 0)
286     Записывает в c->dwarf.loc[UNW_PPC32_F23] значение DWARF_LOC (ucontext + UC_MCONTEXT_FREGS_R23, 0)
288     Записывает в c->dwarf.loc[UNW_PPC32_F24] значение DWARF_LOC (ucontext + UC_MCONTEXT_FREGS_R24, 0)
290     Записывает в c->dwarf.loc[UNW_PPC32_F25] значение DWARF_LOC (ucontext + UC_MCONTEXT_FREGS_R25, 0)
292     Записывает в c->dwarf.loc[UNW_PPC32_F26] значение DWARF_LOC (ucontext + UC_MCONTEXT_FREGS_R26, 0)
294     Записывает в c->dwarf.loc[UNW_PPC32_F27] значение DWARF_LOC (ucontext + UC_MCONTEXT_FREGS_R27, 0)
296     Записывает в c->dwarf.loc[UNW_PPC32_F28] значение DWARF_LOC (ucontext + UC_MCONTEXT_FREGS_R28, 0)
298     Записывает в c->dwarf.loc[UNW_PPC32_F29] значение DWARF_LOC (ucontext + UC_MCONTEXT_FREGS_R29, 0)
300     Записывает в c->dwarf.loc[UNW_PPC32_F30] значение DWARF_LOC (ucontext + UC_MCONTEXT_FREGS_R30, 0)
302     Записывает в c->dwarf.loc[UNW_PPC32_F31] значение DWARF_LOC (ucontext + UC_MCONTEXT_FREGS_R31, 0)
305     Записывает в ret значение 1
308 Возвращает ret
```

<a id="sym-1608429"></a>

## tdep_get_func_addr

Source/ThirdParty/Android/libunwind/libunwind/src/ppc32/get_func_addr.c, строка 31 · function

```
int tdep_get_func_addr(unw_addr_space_t as,unw_word_t symbol_val_addr,unw_word_t * real_func_addr)
```

AST · строки 31–36

```
34 Записывает в *real_func_addr значение symbol_val_addr
35 Возвращает 0
```

<a id="sym-1608430"></a>

## unw_is_fpreg

Source/ThirdParty/Android/libunwind/libunwind/src/ppc32/is_fpreg.c, строка 31 · function

```
int unw_is_fpreg(int regnum)
```

AST · строки 31–34

```
33 Возвращает (regnum >= UNW_PPC32_F0 && regnum <= UNW_PPC32_F31)
```

<a id="sym-1608431"></a>

## unw_regname

Source/ThirdParty/Android/libunwind/libunwind/src/ppc32/regname.c, строка 106 · function

```
const char * unw_regname(unw_regnum_t reg)
```

AST · строки 106–112

```
108 Если (reg < (unw_regnum_t) ARRAY_SIZE (regname))
109   Возвращает regname[reg]
110 Иначе
111   Возвращает "???"
```

<a id="sym-1608432"></a>

## unw_apply_reg_state

Source/ThirdParty/Android/libunwind/libunwind/src/ppc64/Gapply_reg_state.c, строка 31 · function

```
int unw_apply_reg_state(unw_cursor_t * cursor,void * reg_states_data)
```

AST · строки 31–37

```
34 Объявляет — struct cursor *c = (struct cursor *) cursor;
36 Возвращает dwarf_apply_reg_state (&c->dwarf, (dwarf_reg_state_t *)reg_states_data)
```

<a id="sym-1608433"></a>

## unw_create_addr_space

Source/ThirdParty/Android/libunwind/libunwind/src/ppc64/Gcreate_addr_space.c, строка 33 · function

```
unw_addr_space_t unw_create_addr_space(unw_accessors_t * a,int byte_order)
```

AST · строки 33–74

```
35 Ветка препроцессора — #ifdef UNW_LOCAL_ONLY
36   Возвращает NULL
37   Ветка препроцессора — #else
38     Объявляет — unw_addr_space_t as;
43     Если (byte_order != 0 && byte_order_is_valid(byte_order) == 0)
44       Возвращает NULL
46     Записывает в as значение malloc (sizeof (*as))
47     Если (!as)
48       Возвращает NULL
50     Вызывает memset (as, 0, sizeof (*as))
52     Записывает в as->acc значение *a
54     Если (byte_order == 0)
56       Записывает в as->big_endian значение target_is_big_endian()
57     Иначе
58       Записывает в as->big_endian значение byte_order_is_big_endian(byte_order)
61     Ветка препроцессора — #if defined(__FreeBSD__) && __FreeBSD__ >= 13
62       Записывает в as->abi значение UNW_PPC64_ABI_ELFv2
63       Ветка препроцессора — #else
66         Если (as->big_endian)
67           Записывает в as->abi значение UNW_PPC64_ABI_ELFv1
68         Иначе
69           Записывает в as->abi значение UNW_PPC64_ABI_ELFv2
72     Возвращает as
```

<a id="sym-1608434"></a>

## define_lock

Source/ThirdParty/Android/libunwind/libunwind/src/ppc64/Gglobal.c, строка 31 · prototype

```
HIDDEN define_lock(ppc64_lock)
```

Реализация для этой записи пока не установлена.

<a id="sym-1608435"></a>

## tdep_init

Source/ThirdParty/Android/libunwind/libunwind/src/ppc64/Gglobal.c, строка 159 · function

```
HIDDEN void tdep_init(void)
```

AST · строки 159–182

```
161 Объявляет — intrmask_t saved_mask;
163 Вызывает sigfillset (&unwi_full_mask)
165 Вызывает lock_acquire (&ppc64_lock, saved_mask)
167 Если (atomic_load(&tdep_init_done))
169   Переходит к метке — goto out;
171 Вызывает mi_init ()
173 Вызывает dwarf_init ()
175 Ветка препроцессора — #ifndef UNW_REMOTE_ONLY
176   Вызывает ppc64_local_addr_space_init ()
178 Вызывает atomic_store(&tdep_init_done, 1)
180 Операция — out: lock_release (&ppc64_lock, saved_mask);
```

<a id="sym-1608436"></a>

## uc_addr

Source/ThirdParty/Android/libunwind/libunwind/src/ppc64/Ginit.c, строка 46 · function

```
void * uc_addr(ucontext_t * uc,int reg)
```

AST с фрагментами · строки 46–102

```
48 Объявляет — void *addr;
50 Если ((unsigned) (reg - UNW_PPC64_R0) < 32)
50   Операция — 
51 Ветка препроцессора — #if defined(__linux__)
52   Записывает в addr значение &uc->uc_mcontext.gp_regs[reg - UNW_PPC64_R0]
53   Ветка препроцессора — #elif defined(__FreeBSD__)
54     Записывает в addr значение &uc->uc_mcontext.mc_gpr[reg - UNW_PPC64_R0]
57 Объявляет — else if ((unsigned) (reg - UNW_PPC64_F0) < 32)
58 Ветка препроцессора — #if defined(__linux__)
59   Записывает в addr значение &uc->uc_mcontext.fp_regs[reg - UNW_PPC64_F0]
60   Ветка препроцессора — #elif defined(__FreeBSD__)
61     Записывает в addr значение &uc->uc_mcontext.mc_fpreg[reg - UNW_PPC64_F0]
64 Объявляет — else if ((unsigned) (reg - UNW_PPC64_V0) < 32)
65 Ветка препроцессора — #if defined(__linux__)
66   Записывает в addr значение (uc->uc_mcontext.v_regs == 0) ? NULL : &uc->uc_mcontext.v_regs->vrregs[reg - UNW_PPC64_V0][0]
67   Ветка препроцессора — #elif defined(__FreeBSD__)
68     Записывает в addr значение &uc->uc_mcontext.mc_avec[(reg - UNW_PPC64_V0)*2]
71 Фрагмент с неоднозначным синтаксисом — else { unsigned gregs_idx;
75 Выбор ветви — switch (reg)
77   Ветка UNW_PPC64_NIP
78     Записывает в gregs_idx значение NIP_IDX
79     Выходит из ближайшего цикла или switch — break;
80   Ветка UNW_PPC64_CTR
81     Записывает в gregs_idx значение CTR_IDX
82     Выходит из ближайшего цикла или switch — break;
83   Ветка UNW_PPC64_LR
84     Записывает в gregs_idx значение LINK_IDX
85     Выходит из ближайшего цикла или switch — break;
86   Ветка UNW_PPC64_XER
87     Записывает в gregs_idx значение XER_IDX
88     Выходит из ближайшего цикла или switch — break;
89   Ветка UNW_PPC64_CR0
90     Записывает в gregs_idx значение CCR_IDX
91     Выходит из ближайшего цикла или switch — break;
92   Ветка default
93     Возвращает NULL
95 Ветка препроцессора — #if defined(__linux__)
96   Записывает в addr значение &uc->uc_mcontext.gp_regs[gregs_idx]
97   Ветка препроцессора — #elif defined(__FreeBSD__)
98     Записывает в addr значение &uc->uc_mcontext.mc_gpr[gregs_idx]
```

<a id="sym-1608437"></a>

## tdep_uc_addr

Source/ThirdParty/Android/libunwind/libunwind/src/ppc64/Ginit.c, строка 107 · function

```
HIDDEN void * tdep_uc_addr(ucontext_t * uc,int reg)
```

AST · строки 107–110

```
109 Возвращает uc_addr (uc, reg)
```

<a id="sym-1608438"></a>

## put_unwind_info

Source/ThirdParty/Android/libunwind/libunwind/src/ppc64/Ginit.c, строка 115 · function

```
void put_unwind_info(unw_addr_space_t as,unw_proc_info_t * proc_info,void * arg)
```

AST · строки 115–118

```
116 Пустое тело функции.
```

<a id="sym-1608439"></a>

## get_dyn_info_list_addr

Source/ThirdParty/Android/libunwind/libunwind/src/ppc64/Ginit.c, строка 121 · function

```
int get_dyn_info_list_addr(unw_addr_space_t as,unw_word_t * dyn_info_list_addr,void * arg)
```

AST · строки 121–132

```
124 Ветка препроцессора — #ifndef UNW_LOCAL_ONLY
125   Операция — # pragma weak _U_dyn_info_list_addr
126   Если (!_U_dyn_info_list_addr)
127     Возвращает -UNW_ENOINFO
130 Записывает в *dyn_info_list_addr значение _U_dyn_info_list_addr ()
131 Возвращает 0
```

<a id="sym-1608440"></a>

## access_mem

Source/ThirdParty/Android/libunwind/libunwind/src/ppc64/Ginit.c, строка 135 · function

```
int access_mem(unw_addr_space_t as,unw_word_t addr,unw_word_t * val,int write,void * arg)
```

AST · строки 135–149

```
138 Если (write)
140   Вызывает Debug (12, "mem[%lx] <- %lx\n", addr, *val)
141   Записывает в *(unw_word_t *) addr значение *val
143 Иначе
145   Записывает в *val значение *(unw_word_t *) addr
146   Вызывает Debug (12, "mem[%lx] -> %lx\n", addr, *val)
148 Возвращает 0
```

<a id="sym-1608441"></a>

## access_reg

Source/ThirdParty/Android/libunwind/libunwind/src/ppc64/Ginit.c, строка 152 · function

```
int access_reg(unw_addr_space_t as,unw_regnum_t reg,unw_word_t * val,int write,void * arg)
```

AST · строки 152–182

```
155 Объявляет — unw_word_t *addr;
156 Объявляет — ucontext_t *uc = arg;
158 Если (UNW_PPC64_F0 <= reg && reg <= UNW_PPC64_F31)
159   Переходит к метке — goto badreg;
160 Если (UNW_PPC64_V0 <= reg && reg <= UNW_PPC64_V31)
161   Переходит к метке — goto badreg;
163 Записывает в addr значение uc_addr (uc, reg)
164 Если (!addr)
165   Переходит к метке — goto badreg;
167 Если (write)
169   Записывает в *(unw_word_t *) addr значение *val
170   Вызывает Debug (12, "%s <- %lx\n", unw_regname (reg), *val)
172 Иначе
174   Записывает в *val значение *(unw_word_t *) addr
175   Вызывает Debug (12, "%s -> %lx\n", unw_regname (reg), *val)
177 Возвращает 0
179 Операция — badreg: Debug (1, "bad register number %u\n", reg);
181 Возвращает -UNW_EBADREG
```

<a id="sym-1608442"></a>

## access_fpreg

Source/ThirdParty/Android/libunwind/libunwind/src/ppc64/Ginit.c, строка 185 · function

```
int access_fpreg(unw_addr_space_t as,unw_regnum_t reg,unw_fpreg_t * val,int write,void * arg)
```

AST · строки 185–216

```
188 Объявляет — ucontext_t *uc = arg;
189 Объявляет — unw_fpreg_t *addr;
192 Если (!(((unsigned) (reg - UNW_PPC64_F0) < 32) ||((unsigned) (reg - UNW_PPC64_V0) < 32)))
194   Переходит к метке — goto badreg;
196 Записывает в addr значение uc_addr (uc, reg)
197 Если (!addr)
198   Переходит к метке — goto badreg;
200 Если (write)
202   Вызывает Debug (12, "%s <- %016Lf\n", unw_regname (reg), *val)
203   Записывает в *(unw_fpreg_t *) addr значение *val
205 Иначе
207   Записывает в *val значение *(unw_fpreg_t *) addr
208   Вызывает Debug (12, "%s -> %016Lf\n", unw_regname (reg), *val)
210 Возвращает 0
212 Операция — badreg: Debug (1, "bad register number %u\n", reg);
215 Возвращает -UNW_EBADREG
```

<a id="sym-1608443"></a>

## get_static_proc_name

Source/ThirdParty/Android/libunwind/libunwind/src/ppc64/Ginit.c, строка 219 · function

```
int get_static_proc_name(unw_addr_space_t as,unw_word_t ip,char * buf,size_t buf_len,unw_word_t * offp,void * arg)
```

AST · строки 219–224

```
223 Возвращает _Uelf64_get_proc_name (as, getpid (), ip, buf, buf_len, offp)
```

<a id="sym-1608444"></a>

## ppc64_local_addr_space_init

Source/ThirdParty/Android/libunwind/libunwind/src/ppc64/Ginit.c, строка 227 · function

```
HIDDEN void ppc64_local_addr_space_init(void)
```

AST · строки 227–246

```
229 Вызывает memset (&local_addr_space, 0, sizeof (local_addr_space))
230 Записывает в local_addr_space.big_endian значение target_is_big_endian()
231 Ветка препроцессора — #if _CALL_ELF == 2
232   Записывает в local_addr_space.abi значение UNW_PPC64_ABI_ELFv2
233   Ветка препроцессора — #else
234     Записывает в local_addr_space.abi значение UNW_PPC64_ABI_ELFv1
236 Записывает в local_addr_space.caching_policy значение UNWI_DEFAULT_CACHING_POLICY
237 Записывает в local_addr_space.acc.find_proc_info значение dwarf_find_proc_info
238 Записывает в local_addr_space.acc.put_unwind_info значение put_unwind_info
239 Записывает в local_addr_space.acc.get_dyn_info_list_addr значение get_dyn_info_list_addr
240 Записывает в local_addr_space.acc.access_mem значение access_mem
241 Записывает в local_addr_space.acc.access_reg значение access_reg
242 Записывает в local_addr_space.acc.access_fpreg значение access_fpreg
243 Записывает в local_addr_space.acc.resume значение ppc64_local_resume
244 Записывает в local_addr_space.acc.get_proc_name значение get_static_proc_name
245 Вызывает unw_flush_cache (&local_addr_space, 0, 0)
```

<a id="sym-1608445"></a>

## unw_reg_states_iterate

Source/ThirdParty/Android/libunwind/libunwind/src/ppc64/Greg_states_iterate.c, строка 31 · function

```
int unw_reg_states_iterate(unw_cursor_t * cursor,unw_reg_states_callback cb,void * token)
```

AST · строки 31–37

```
34 Объявляет — struct cursor *c = (struct cursor *) cursor;
36 Возвращает dwarf_reg_states_iterate (&c->dwarf, cb, token)
```

<a id="sym-1608446"></a>

## tdep_access_reg

Source/ThirdParty/Android/libunwind/libunwind/src/ppc64/Gregs.c, строка 31 · function

```
HIDDEN int tdep_access_reg(struct cursor * c,unw_regnum_t reg,unw_word_t * valp,int write)
```

AST · строки 31–113

```
34 Объявляет — struct dwarf_loc loc;
36 Выбор ветви — switch (reg)
38   Ветка UNW_PPC64_R0
39   Ветка UNW_PPC64_R2
40   Ветка UNW_PPC64_R3
41   Ветка UNW_PPC64_R4
42   Ветка UNW_PPC64_R5
43   Ветка UNW_PPC64_R6
44   Ветка UNW_PPC64_R7
45   Ветка UNW_PPC64_R8
46   Ветка UNW_PPC64_R9
47   Ветка UNW_PPC64_R10
48   Ветка UNW_PPC64_R11
49   Ветка UNW_PPC64_R12
50   Ветка UNW_PPC64_R13
51   Ветка UNW_PPC64_R14
52   Ветка UNW_PPC64_R15
53   Ветка UNW_PPC64_R16
54   Ветка UNW_PPC64_R17
55   Ветка UNW_PPC64_R18
56   Ветка UNW_PPC64_R19
57   Ветка UNW_PPC64_R20
58   Ветка UNW_PPC64_R21
59   Ветка UNW_PPC64_R22
60   Ветка UNW_PPC64_R23
61   Ветка UNW_PPC64_R24
62   Ветка UNW_PPC64_R25
63   Ветка UNW_PPC64_R26
64   Ветка UNW_PPC64_R27
65   Ветка UNW_PPC64_R28
66   Ветка UNW_PPC64_R29
67   Ветка UNW_PPC64_R30
68   Ветка UNW_PPC64_R31
69   Ветка UNW_PPC64_LR
70   Ветка UNW_PPC64_CTR
71   Ветка UNW_PPC64_CR0
72   Ветка UNW_PPC64_CR1
73   Ветка UNW_PPC64_CR2
74   Ветка UNW_PPC64_CR3
75   Ветка UNW_PPC64_CR4
76   Ветка UNW_PPC64_CR5
77   Ветка UNW_PPC64_CR6
78   Ветка UNW_PPC64_CR7
79   Ветка UNW_PPC64_VRSAVE
80   Ветка UNW_PPC64_VSCR
81   Ветка UNW_PPC64_SPE_ACC
82   Ветка UNW_PPC64_SPEFSCR
83     Записывает в loc значение c->dwarf.loc[reg]
84     Выходит из ближайшего цикла или switch — break;
86   Ветка UNW_TDEP_IP
87     Если (write)
89       Записывает в c->dwarf.ip значение *valp
90       Если (c->dwarf.pi_valid && (*valp < c->dwarf.pi.start_ip || *valp >= c->dwarf.pi.end_ip))
92         Записывает в c->dwarf.pi_valid значение 0
94     Иначе
95       Записывает в *valp значение c->dwarf.ip
96     Возвращает 0
98   Ветка UNW_TDEP_SP
99     Если (write)
100       Возвращает -UNW_EREADONLYREG
101     Записывает в *valp значение c->dwarf.cfa
102     Возвращает 0
104   Ветка default
105     Возвращает -UNW_EBADREG
106     Выходит из ближайшего цикла или switch — break;
109 Если (write)
110   Возвращает dwarf_put (&c->dwarf, loc, *valp)
111 Иначе
112   Возвращает dwarf_get (&c->dwarf, loc, valp)
```

<a id="sym-1608447"></a>

## tdep_access_fpreg

Source/ThirdParty/Android/libunwind/libunwind/src/ppc64/Gregs.c, строка 116 · function

```
HIDDEN int tdep_access_fpreg(struct cursor * c,unw_regnum_t reg,unw_fpreg_t * valp,int write)
```

AST · строки 116–140

```
119 Объявляет — struct dwarf_loc loc;
121 Если ((unsigned) (reg - UNW_PPC64_F0) < 32)
123   Записывает в loc значение c->dwarf.loc[reg]
124   Если (write)
125     Возвращает dwarf_putfp (&c->dwarf, loc, *valp)
126   Иначе
127     Возвращает dwarf_getfp (&c->dwarf, loc, valp)
129 Иначе
130   Если ((unsigned) (reg - UNW_PPC64_V0) < 32)
132     Записывает в loc значение c->dwarf.loc[reg]
133     Если (write)
134       Возвращает dwarf_putvr (&c->dwarf, loc, *valp)
135     Иначе
136       Возвращает dwarf_getvr (&c->dwarf, loc, valp)
139 Возвращает -UNW_EBADREG
```

<a id="sym-1608448"></a>

## my_rt_sigreturn

Source/ThirdParty/Android/libunwind/libunwind/src/ppc64/Gresume.c, строка 37 · function

```
NORETURN long my_rt_sigreturn(void * new_sp)
```

AST · строки 37–41

```
40 Вызывает abort ()
```

<a id="sym-1608449"></a>

## ppc64_local_resume

Source/ThirdParty/Android/libunwind/libunwind/src/ppc64/Gresume.c, строка 44 · function

```
HIDDEN int ppc64_local_resume(unw_addr_space_t as,unw_cursor_t * cursor,void * arg)
```

AST · строки 44–61

```
46 Объявляет — struct cursor *c = (struct cursor *) cursor;
47 Объявляет — ucontext_t *uc = (ucontext_t *)c->dwarf.as_arg;
49 Если (unlikely (c->sigcontext_format != PPC_SCF_NONE))
51   Вызывает my_rt_sigreturn(cursor)
52   Вызывает abort()
54 Иначе
56   Вызывает Debug (8, "resuming at ip=%llx via setcontext()\n", (unsigned long long) c->dwarf.ip)
58   Вызывает setcontext (uc)
60 Возвращает -UNW_EINVAL
```

<a id="sym-1608450"></a>

## establish_machine_state

Source/ThirdParty/Android/libunwind/libunwind/src/ppc64/Gresume.c, строка 69 · function

```
int establish_machine_state(struct cursor * c)
```

AST · строки 69–94

```
71 Объявляет — unw_addr_space_t as = c->dwarf.as;
72 Объявляет — void *arg = c->dwarf.as_arg;
73 Объявляет — unw_fpreg_t fpval;
74 Объявляет — unw_word_t val;
75 Объявляет — int reg;
77 Вызывает Debug (8, "copying out cursor state\n")
79 Цикл — for (reg = 0; reg <= UNW_REG_LAST; ++reg)
81   Вызывает Debug (16, "copying %s %d\n", unw_regname (reg), reg)
82   Если (unw_is_fpreg (reg))
84     Если (tdep_access_fpreg (c, reg, &fpval, 0) >= 0)
85       Вызывает as->acc.access_fpreg (as, reg, &fpval, 1, arg)
87   Иначе
89     Если (tdep_access_reg (c, reg, &val, 0) >= 0)
90       Вызывает as->acc.access_reg (as, reg, &val, 1, arg)
93 Возвращает 0
```

<a id="sym-1608451"></a>

## unw_resume

Source/ThirdParty/Android/libunwind/libunwind/src/ppc64/Gresume.c, строка 97 · function

```
int unw_resume(unw_cursor_t * cursor)
```

AST · строки 97–109

```
99 Объявляет — struct cursor *c = (struct cursor *) cursor;
100 Объявляет — int ret;
102 Вызывает Debug (1, "(cursor=%p)\n", c)
104 Если ((ret = establish_machine_state (c)) < 0)
105   Возвращает ret
107 Возвращает (*c->dwarf.as->acc.resume) (c->dwarf.as, (unw_cursor_t *) c, c->dwarf.as_arg)
```

<a id="sym-1608452"></a>

## unw_step

Source/ThirdParty/Android/libunwind/libunwind/src/ppc64/Gstep.c, строка 55 · function

```
int unw_step(unw_cursor_t * cursor)
```

AST · строки 55–473

```
57 Объявляет — struct cursor *c = (struct cursor *) cursor;
58 Объявляет — stack_frame_t dummy;
59 Объявляет — unw_word_t back_chain_offset, lr_save_offset, v_regs_ptr;
60 Объявляет — struct dwarf_loc back_chain_loc, lr_save_loc, sp_loc, ip_loc, v_regs_loc;
61 Объявляет — int ret, i;
63 Вызывает Debug (1, "(cursor=%p, ip=0x%016lx)\n", c, (unsigned long) c->dwarf.ip)
67 Записывает в ret значение dwarf_step (&c->dwarf)
69 Если (ret < 0 && ret != -UNW_ENOINFO)
71   Вызывает Debug (2, "returning %d\n", ret)
72   Возвращает ret
75 Если (unlikely (ret < 0))
77   Если (likely (unw_is_signal_frame (cursor) <= 0))
89     Записывает в back_chain_offset значение ((void *) &dummy.back_chain - (void *) &dummy)
90     Записывает в lr_save_offset значение ((void *) &dummy.lr_save - (void *) &dummy)
92     Записывает в back_chain_loc значение DWARF_LOC (c->dwarf.cfa + back_chain_offset, 0)
94     Если ((ret = dwarf_get (&c->dwarf, back_chain_loc, &c->dwarf.cfa)) < 0)
97       Вызывает Debug (2, "Unable to retrieve CFA from back chain in stack frame - %d\n", ret)
100       Возвращает ret
102     Если (c->dwarf.cfa == 0)
105       Возвращает 0
107     Записывает в lr_save_loc значение DWARF_LOC (c->dwarf.cfa + lr_save_offset, 0)
109     Если ((ret = dwarf_get (&c->dwarf, lr_save_loc, &c->dwarf.ip)) < 0)
111       Вызывает Debug (2, "Unable to retrieve IP from lr save in stack frame - %d\n", ret)
114       Возвращает ret
118     Цикл — for (i = 0; i < DWARF_NUM_PRESERVED_REGS; ++i)
119       Записывает в c->dwarf.loc[i] значение DWARF_NULL_LOC
121     Записывает в ret значение 1
123   Иначе
135     Объявляет — unw_word_t ucontext = c->dwarf.cfa + __SIGNAL_FRAMESIZE;
137     Вызывает Debug (1, "signal frame, skip over trampoline\n")
139     Записывает в c->sigcontext_format значение PPC_SCF_LINUX_RT_SIGFRAME
140     Записывает в c->sigcontext_addr значение ucontext
142     Записывает в sp_loc значение DWARF_LOC ((ucontext + UC_MCONTEXT_GREGS_R1), 0)
143     Записывает в ip_loc значение DWARF_LOC ((ucontext + UC_MCONTEXT_GREGS_NIP), 0)
145     Записывает в ret значение dwarf_get (&c->dwarf, sp_loc, &c->dwarf.cfa)
146     Если (ret < 0)
148       Вызывает Debug (2, "returning %d\n", ret)
149       Возвращает ret
151     Записывает в ret значение dwarf_get (&c->dwarf, ip_loc, &c->dwarf.ip)
152     Если (ret < 0)
154       Вызывает Debug (2, "returning %d\n", ret)
155       Возвращает ret
162     Записывает в c->dwarf.loc[UNW_PPC64_R0] значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_R0, 0)
164     Записывает в c->dwarf.loc[UNW_PPC64_R1] значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_R1, 0)
166     Записывает в c->dwarf.loc[UNW_PPC64_R2] значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_R2, 0)
168     Записывает в c->dwarf.loc[UNW_PPC64_R3] значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_R3, 0)
170     Записывает в c->dwarf.loc[UNW_PPC64_R4] значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_R4, 0)
172     Записывает в c->dwarf.loc[UNW_PPC64_R5] значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_R5, 0)
174     Записывает в c->dwarf.loc[UNW_PPC64_R6] значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_R6, 0)
176     Записывает в c->dwarf.loc[UNW_PPC64_R7] значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_R7, 0)
178     Записывает в c->dwarf.loc[UNW_PPC64_R8] значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_R8, 0)
180     Записывает в c->dwarf.loc[UNW_PPC64_R9] значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_R9, 0)
182     Записывает в c->dwarf.loc[UNW_PPC64_R10] значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_R10, 0)
184     Записывает в c->dwarf.loc[UNW_PPC64_R11] значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_R11, 0)
186     Записывает в c->dwarf.loc[UNW_PPC64_R12] значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_R12, 0)
188     Записывает в c->dwarf.loc[UNW_PPC64_R13] значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_R13, 0)
190     Записывает в c->dwarf.loc[UNW_PPC64_R14] значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_R14, 0)
192     Записывает в c->dwarf.loc[UNW_PPC64_R15] значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_R15, 0)
194     Записывает в c->dwarf.loc[UNW_PPC64_R16] значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_R16, 0)
196     Записывает в c->dwarf.loc[UNW_PPC64_R17] значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_R17, 0)
198     Записывает в c->dwarf.loc[UNW_PPC64_R18] значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_R18, 0)
200     Записывает в c->dwarf.loc[UNW_PPC64_R19] значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_R19, 0)
202     Записывает в c->dwarf.loc[UNW_PPC64_R20] значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_R20, 0)
204     Записывает в c->dwarf.loc[UNW_PPC64_R21] значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_R21, 0)
206     Записывает в c->dwarf.loc[UNW_PPC64_R22] значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_R22, 0)
208     Записывает в c->dwarf.loc[UNW_PPC64_R23] значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_R23, 0)
210     Записывает в c->dwarf.loc[UNW_PPC64_R24] значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_R24, 0)
212     Записывает в c->dwarf.loc[UNW_PPC64_R25] значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_R25, 0)
214     Записывает в c->dwarf.loc[UNW_PPC64_R26] значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_R26, 0)
216     Записывает в c->dwarf.loc[UNW_PPC64_R27] значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_R27, 0)
218     Записывает в c->dwarf.loc[UNW_PPC64_R28] значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_R28, 0)
220     Записывает в c->dwarf.loc[UNW_PPC64_R29] значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_R29, 0)
222     Записывает в c->dwarf.loc[UNW_PPC64_R30] значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_R30, 0)
224     Записывает в c->dwarf.loc[UNW_PPC64_R31] значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_R31, 0)
227     Записывает в c->dwarf.loc[UNW_PPC64_LR] значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_LINK, 0)
229     Записывает в c->dwarf.loc[UNW_PPC64_CTR] значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_CTR, 0)
234     Записывает в c->dwarf.loc[UNW_PPC64_CR0] значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_CCR, 0)
236     Записывает в c->dwarf.loc[UNW_PPC64_XER] значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_XER, 0)
238     Записывает в c->dwarf.loc[UNW_PPC64_NIP] значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_NIP, 0)
245     Записывает в c->dwarf.loc[UNW_PPC64_FRAME_POINTER] значение DWARF_NULL_LOC
247     Записывает в c->dwarf.loc[UNW_PPC64_F0] значение DWARF_LOC (ucontext + UC_MCONTEXT_FREGS_R0, 0)
249     Записывает в c->dwarf.loc[UNW_PPC64_F1] значение DWARF_LOC (ucontext + UC_MCONTEXT_FREGS_R1, 0)
251     Записывает в c->dwarf.loc[UNW_PPC64_F2] значение DWARF_LOC (ucontext + UC_MCONTEXT_FREGS_R2, 0)
253     Записывает в c->dwarf.loc[UNW_PPC64_F3] значение DWARF_LOC (ucontext + UC_MCONTEXT_FREGS_R3, 0)
255     Записывает в c->dwarf.loc[UNW_PPC64_F4] значение DWARF_LOC (ucontext + UC_MCONTEXT_FREGS_R4, 0)
257     Записывает в c->dwarf.loc[UNW_PPC64_F5] значение DWARF_LOC (ucontext + UC_MCONTEXT_FREGS_R5, 0)
259     Записывает в c->dwarf.loc[UNW_PPC64_F6] значение DWARF_LOC (ucontext + UC_MCONTEXT_FREGS_R6, 0)
261     Записывает в c->dwarf.loc[UNW_PPC64_F7] значение DWARF_LOC (ucontext + UC_MCONTEXT_FREGS_R7, 0)
263     Записывает в c->dwarf.loc[UNW_PPC64_F8] значение DWARF_LOC (ucontext + UC_MCONTEXT_FREGS_R8, 0)
265     Записывает в c->dwarf.loc[UNW_PPC64_F9] значение DWARF_LOC (ucontext + UC_MCONTEXT_FREGS_R9, 0)
267     Записывает в c->dwarf.loc[UNW_PPC64_F10] значение DWARF_LOC (ucontext + UC_MCONTEXT_FREGS_R10, 0)
269     Записывает в c->dwarf.loc[UNW_PPC64_F11] значение DWARF_LOC (ucontext + UC_MCONTEXT_FREGS_R11, 0)
271     Записывает в c->dwarf.loc[UNW_PPC64_F12] значение DWARF_LOC (ucontext + UC_MCONTEXT_FREGS_R12, 0)
273     Записывает в c->dwarf.loc[UNW_PPC64_F13] значение DWARF_LOC (ucontext + UC_MCONTEXT_FREGS_R13, 0)
275     Записывает в c->dwarf.loc[UNW_PPC64_F14] значение DWARF_LOC (ucontext + UC_MCONTEXT_FREGS_R14, 0)
277     Записывает в c->dwarf.loc[UNW_PPC64_F15] значение DWARF_LOC (ucontext + UC_MCONTEXT_FREGS_R15, 0)
279     Записывает в c->dwarf.loc[UNW_PPC64_F16] значение DWARF_LOC (ucontext + UC_MCONTEXT_FREGS_R16, 0)
281     Записывает в c->dwarf.loc[UNW_PPC64_F17] значение DWARF_LOC (ucontext + UC_MCONTEXT_FREGS_R17, 0)
283     Записывает в c->dwarf.loc[UNW_PPC64_F18] значение DWARF_LOC (ucontext + UC_MCONTEXT_FREGS_R18, 0)
285     Записывает в c->dwarf.loc[UNW_PPC64_F19] значение DWARF_LOC (ucontext + UC_MCONTEXT_FREGS_R19, 0)
287     Записывает в c->dwarf.loc[UNW_PPC64_F20] значение DWARF_LOC (ucontext + UC_MCONTEXT_FREGS_R20, 0)
289     Записывает в c->dwarf.loc[UNW_PPC64_F21] значение DWARF_LOC (ucontext + UC_MCONTEXT_FREGS_R21, 0)
291     Записывает в c->dwarf.loc[UNW_PPC64_F22] значение DWARF_LOC (ucontext + UC_MCONTEXT_FREGS_R22, 0)
293     Записывает в c->dwarf.loc[UNW_PPC64_F23] значение DWARF_LOC (ucontext + UC_MCONTEXT_FREGS_R23, 0)
295     Записывает в c->dwarf.loc[UNW_PPC64_F24] значение DWARF_LOC (ucontext + UC_MCONTEXT_FREGS_R24, 0)
297     Записывает в c->dwarf.loc[UNW_PPC64_F25] значение DWARF_LOC (ucontext + UC_MCONTEXT_FREGS_R25, 0)
299     Записывает в c->dwarf.loc[UNW_PPC64_F26] значение DWARF_LOC (ucontext + UC_MCONTEXT_FREGS_R26, 0)
301     Записывает в c->dwarf.loc[UNW_PPC64_F27] значение DWARF_LOC (ucontext + UC_MCONTEXT_FREGS_R27, 0)
303     Записывает в c->dwarf.loc[UNW_PPC64_F28] значение DWARF_LOC (ucontext + UC_MCONTEXT_FREGS_R28, 0)
305     Записывает в c->dwarf.loc[UNW_PPC64_F29] значение DWARF_LOC (ucontext + UC_MCONTEXT_FREGS_R29, 0)
307     Записывает в c->dwarf.loc[UNW_PPC64_F30] значение DWARF_LOC (ucontext + UC_MCONTEXT_FREGS_R30, 0)
309     Записывает в c->dwarf.loc[UNW_PPC64_F31] значение DWARF_LOC (ucontext + UC_MCONTEXT_FREGS_R31, 0)
314     Ветка препроцессора — #if defined(__linux__)
315       Записывает в v_regs_loc значение DWARF_LOC (ucontext + UC_MCONTEXT_V_REGS, 0)
316       Записывает в ret значение dwarf_get (&c->dwarf, v_regs_loc, &v_regs_ptr)
317       Ветка препроцессора — #elif defined(__FreeBSD__)
319         Записывает в v_regs_ptr значение (ucontext + UC_MCONTEXT_V_REGS)
320         Записывает в ret значение 0
323     Если (ret < 0)
325       Вызывает Debug (2, "returning %d\n", ret)
326       Возвращает ret
328     Если (v_regs_ptr != 0)
332       Записывает в c->dwarf.loc[UNW_PPC64_V0] значение DWARF_LOC (v_regs_ptr + UC_MCONTEXT_VREGS_R0, 0)
334       Записывает в c->dwarf.loc[UNW_PPC64_V1] значение DWARF_LOC (v_regs_ptr + UC_MCONTEXT_VREGS_R1, 0)
336       Записывает в c->dwarf.loc[UNW_PPC64_V2] значение DWARF_LOC (v_regs_ptr + UC_MCONTEXT_VREGS_R2, 0)
338       Записывает в c->dwarf.loc[UNW_PPC64_V3] значение DWARF_LOC (v_regs_ptr + UC_MCONTEXT_VREGS_R3, 0)
340       Записывает в c->dwarf.loc[UNW_PPC64_V4] значение DWARF_LOC (v_regs_ptr + UC_MCONTEXT_VREGS_R4, 0)
342       Записывает в c->dwarf.loc[UNW_PPC64_V5] значение DWARF_LOC (v_regs_ptr + UC_MCONTEXT_VREGS_R5, 0)
344       Записывает в c->dwarf.loc[UNW_PPC64_V6] значение DWARF_LOC (v_regs_ptr + UC_MCONTEXT_VREGS_R6, 0)
346       Записывает в c->dwarf.loc[UNW_PPC64_V7] значение DWARF_LOC (v_regs_ptr + UC_MCONTEXT_VREGS_R7, 0)
348       Записывает в c->dwarf.loc[UNW_PPC64_V8] значение DWARF_LOC (v_regs_ptr + UC_MCONTEXT_VREGS_R8, 0)
350       Записывает в c->dwarf.loc[UNW_PPC64_V9] значение DWARF_LOC (v_regs_ptr + UC_MCONTEXT_VREGS_R9, 0)
352       Записывает в c->dwarf.loc[UNW_PPC64_V10] значение DWARF_LOC (v_regs_ptr + UC_MCONTEXT_VREGS_R10, 0)
354       Записывает в c->dwarf.loc[UNW_PPC64_V11] значение DWARF_LOC (v_regs_ptr + UC_MCONTEXT_VREGS_R11, 0)
356       Записывает в c->dwarf.loc[UNW_PPC64_V12] значение DWARF_LOC (v_regs_ptr + UC_MCONTEXT_VREGS_R12, 0)
358       Записывает в c->dwarf.loc[UNW_PPC64_V13] значение DWARF_LOC (v_regs_ptr + UC_MCONTEXT_VREGS_R13, 0)
360       Записывает в c->dwarf.loc[UNW_PPC64_V14] значение DWARF_LOC (v_regs_ptr + UC_MCONTEXT_VREGS_R14, 0)
362       Записывает в c->dwarf.loc[UNW_PPC64_V15] значение DWARF_LOC (v_regs_ptr + UC_MCONTEXT_VREGS_R15, 0)
364       Записывает в c->dwarf.loc[UNW_PPC64_V16] значение DWARF_LOC (v_regs_ptr + UC_MCONTEXT_VREGS_R16, 0)
366       Записывает в c->dwarf.loc[UNW_PPC64_V17] значение DWARF_LOC (v_regs_ptr + UC_MCONTEXT_VREGS_R17, 0)
368       Записывает в c->dwarf.loc[UNW_PPC64_V18] значение DWARF_LOC (v_regs_ptr + UC_MCONTEXT_VREGS_R18, 0)
370       Записывает в c->dwarf.loc[UNW_PPC64_V19] значение DWARF_LOC (v_regs_ptr + UC_MCONTEXT_VREGS_R19, 0)
372       Записывает в c->dwarf.loc[UNW_PPC64_V20] значение DWARF_LOC (v_regs_ptr + UC_MCONTEXT_VREGS_R20, 0)
374       Записывает в c->dwarf.loc[UNW_PPC64_V21] значение DWARF_LOC (v_regs_ptr + UC_MCONTEXT_VREGS_R21, 0)
376       Записывает в c->dwarf.loc[UNW_PPC64_V22] значение DWARF_LOC (v_regs_ptr + UC_MCONTEXT_VREGS_R22, 0)
378       Записывает в c->dwarf.loc[UNW_PPC64_V23] значение DWARF_LOC (v_regs_ptr + UC_MCONTEXT_VREGS_R23, 0)
380       Записывает в c->dwarf.loc[UNW_PPC64_V24] значение DWARF_LOC (v_regs_ptr + UC_MCONTEXT_VREGS_R24, 0)
382       Записывает в c->dwarf.loc[UNW_PPC64_V25] значение DWARF_LOC (v_regs_ptr + UC_MCONTEXT_VREGS_R25, 0)
384       Записывает в c->dwarf.loc[UNW_PPC64_V26] значение DWARF_LOC (v_regs_ptr + UC_MCONTEXT_VREGS_R26, 0)
386       Записывает в c->dwarf.loc[UNW_PPC64_V27] значение DWARF_LOC (v_regs_ptr + UC_MCONTEXT_VREGS_R27, 0)
388       Записывает в c->dwarf.loc[UNW_PPC64_V28] значение DWARF_LOC (v_regs_ptr + UC_MCONTEXT_VREGS_R28, 0)
390       Записывает в c->dwarf.loc[UNW_PPC64_V29] значение DWARF_LOC (v_regs_ptr + UC_MCONTEXT_VREGS_R29, 0)
392       Записывает в c->dwarf.loc[UNW_PPC64_V30] значение DWARF_LOC (v_regs_ptr + UC_MCONTEXT_VREGS_R30, 0)
394       Записывает в c->dwarf.loc[UNW_PPC64_V31] значение DWARF_LOC (v_regs_ptr + UC_MCONTEXT_VREGS_R31, 0)
396       Записывает в c->dwarf.loc[UNW_PPC64_VRSAVE] значение DWARF_LOC (v_regs_ptr + UC_MCONTEXT_VREGS_VRSAVE, 0)
398       Записывает в c->dwarf.loc[UNW_PPC64_VSCR] значение DWARF_LOC (v_regs_ptr + UC_MCONTEXT_VREGS_VSCR, 0)
401     Иначе
403       Записывает в c->dwarf.loc[UNW_PPC64_V0] значение DWARF_NULL_LOC
404       Записывает в c->dwarf.loc[UNW_PPC64_V1] значение DWARF_NULL_LOC
405       Записывает в c->dwarf.loc[UNW_PPC64_V2] значение DWARF_NULL_LOC
406       Записывает в c->dwarf.loc[UNW_PPC64_V3] значение DWARF_NULL_LOC
407       Записывает в c->dwarf.loc[UNW_PPC64_V4] значение DWARF_NULL_LOC
408       Записывает в c->dwarf.loc[UNW_PPC64_V5] значение DWARF_NULL_LOC
409       Записывает в c->dwarf.loc[UNW_PPC64_V6] значение DWARF_NULL_LOC
410       Записывает в c->dwarf.loc[UNW_PPC64_V7] значение DWARF_NULL_LOC
411       Записывает в c->dwarf.loc[UNW_PPC64_V8] значение DWARF_NULL_LOC
412       Записывает в c->dwarf.loc[UNW_PPC64_V9] значение DWARF_NULL_LOC
413       Записывает в c->dwarf.loc[UNW_PPC64_V10] значение DWARF_NULL_LOC
414       Записывает в c->dwarf.loc[UNW_PPC64_V11] значение DWARF_NULL_LOC
415       Записывает в c->dwarf.loc[UNW_PPC64_V12] значение DWARF_NULL_LOC
416       Записывает в c->dwarf.loc[UNW_PPC64_V13] значение DWARF_NULL_LOC
417       Записывает в c->dwarf.loc[UNW_PPC64_V14] значение DWARF_NULL_LOC
418       Записывает в c->dwarf.loc[UNW_PPC64_V15] значение DWARF_NULL_LOC
419       Записывает в c->dwarf.loc[UNW_PPC64_V16] значение DWARF_NULL_LOC
420       Записывает в c->dwarf.loc[UNW_PPC64_V17] значение DWARF_NULL_LOC
421       Записывает в c->dwarf.loc[UNW_PPC64_V18] значение DWARF_NULL_LOC
422       Записывает в c->dwarf.loc[UNW_PPC64_V19] значение DWARF_NULL_LOC
423       Записывает в c->dwarf.loc[UNW_PPC64_V20] значение DWARF_NULL_LOC
424       Записывает в c->dwarf.loc[UNW_PPC64_V21] значение DWARF_NULL_LOC
425       Записывает в c->dwarf.loc[UNW_PPC64_V22] значение DWARF_NULL_LOC
426       Записывает в c->dwarf.loc[UNW_PPC64_V23] значение DWARF_NULL_LOC
427       Записывает в c->dwarf.loc[UNW_PPC64_V24] значение DWARF_NULL_LOC
428       Записывает в c->dwarf.loc[UNW_PPC64_V25] значение DWARF_NULL_LOC
429       Записывает в c->dwarf.loc[UNW_PPC64_V26] значение DWARF_NULL_LOC
430       Записывает в c->dwarf.loc[UNW_PPC64_V27] значение DWARF_NULL_LOC
431       Записывает в c->dwarf.loc[UNW_PPC64_V28] значение DWARF_NULL_LOC
432       Записывает в c->dwarf.loc[UNW_PPC64_V29] значение DWARF_NULL_LOC
433       Записывает в c->dwarf.loc[UNW_PPC64_V30] значение DWARF_NULL_LOC
434       Записывает в c->dwarf.loc[UNW_PPC64_V31] значение DWARF_NULL_LOC
435       Записывает в c->dwarf.loc[UNW_PPC64_VRSAVE] значение DWARF_NULL_LOC
436       Записывает в c->dwarf.loc[UNW_PPC64_VSCR] значение DWARF_NULL_LOC
438     Записывает в ret значение 1
442 Если (c->dwarf.ip == 0)
446   Вызывает Debug (2, "returning 0\n")
447   Возвращает 0
456 Объявляет — unw_word_t ip = c->dwarf.ip;
457 Объявляет — unw_addr_space_t as = c->dwarf.as;
458 Объявляет — unw_accessors_t *a = unw_get_accessors_int (as);
459 Объявляет — void *arg = c->dwarf.as_arg;
460 Объявляет — uint32_t toc_save = (as->abi == UNW_PPC64_ABI_ELFv2)? 24 : 40;
461 Объявляет — int32_t inst;
463 Если (fetch32 (as, a, &ip, &inst, arg) >= 0 && (uint32_t)inst == (0xE8410000U + toc_save))
467   Записывает в c->dwarf.loc[UNW_PPC64_R2] значение DWARF_LOC(c->dwarf.cfa + toc_save, 0)
471 Вызывает Debug (2, "returning %d with last return statement\n", ret)
472 Возвращает ret
```

<a id="sym-1608453"></a>

## tdep_get_func_addr

Source/ThirdParty/Android/libunwind/libunwind/src/ppc64/get_func_addr.c, строка 31 · function

```
int tdep_get_func_addr(unw_addr_space_t as,unw_word_t addr,unw_word_t * entry_point)
```

AST · строки 31–51

```
34 Если (as->abi == UNW_PPC64_ABI_ELFv1)
36   Объявляет — unw_accessors_t *a;
37   Объявляет — int ret;
39   Записывает в a значение unw_get_accessors_int (as)
43   Записывает в ret значение (*a->access_mem) (as, addr, entry_point, 0, NULL)
44   Если (ret < 0)
45     Возвращает ret
47 Иначе
48   Записывает в *entry_point значение addr
50 Возвращает 0
```

<a id="sym-1608454"></a>

## unw_is_fpreg

Source/ThirdParty/Android/libunwind/libunwind/src/ppc64/is_fpreg.c, строка 31 · function

```
int unw_is_fpreg(int regnum)
```

AST · строки 31–34

```
33 Возвращает (regnum >= UNW_PPC64_F0 && regnum <= UNW_PPC64_F31)
```

<a id="sym-1608455"></a>

## unw_regname

Source/ThirdParty/Android/libunwind/libunwind/src/ppc64/regname.c, строка 158 · function

```
const char * unw_regname(unw_regnum_t reg)
```

AST · строки 158–164

```
160 Если (reg < (unw_regnum_t) ARRAY_SIZE (regname))
161   Возвращает regname[reg]
162 Иначе
163   Возвращает "???"
```

<a id="sym-1608456"></a>

## _UPT_access_fpreg

Source/ThirdParty/Android/libunwind/libunwind/src/ptrace/_UPT_access_fpreg.c, строка 31 · function

```
int _UPT_access_fpreg(unw_addr_space_t as,unw_regnum_t reg,unw_fpreg_t * val,int write,void * arg)
```

AST · строки 31–72

```
34 Объявляет — unw_word_t *wp = (unw_word_t *) val;
35 Объявляет — struct UPT_info *ui = arg;
36 Объявляет — pid_t pid = ui->pid;
37 Объявляет — int i;
39 Если ((unsigned) reg >= ARRAY_SIZE (_UPT_reg_offset))
40   Возвращает -UNW_EBADREG
42 Записывает в errno значение 0
43 Если (write)
44   Цикл — for (i = 0; i < (int) (sizeof (*val) / sizeof (wp[i])); ++i)
46     Ветка препроцессора — #ifdef HAVE_TTRACE
47       Операция — # warning No support for ttrace() yet.
48       Ветка препроцессора — #else
50         Вызывает ptrace (PTRACE_POKEUSER, pid, (void*) (_UPT_reg_offset[reg] + i * sizeof(wp[i])), (void*) wp[i])
54     Если (errno)
55       Возвращает -UNW_EBADREG
57 Иначе
58   Цикл — for (i = 0; i < (int) (sizeof (*val) / sizeof (wp[i])); ++i)
60     Ветка препроцессора — #ifdef HAVE_TTRACE
61       Операция — # warning No support for ttrace() yet.
62       Ветка препроцессора — #else
64         Записывает в wp[i] значение ptrace (PTRACE_PEEKUSER, pid, (void*) (_UPT_reg_offset[reg] + i * sizeof(wp[i])), 0)
68     Если (errno)
69       Возвращает -UNW_EBADREG
71 Возвращает 0
```

<a id="sym-1608457"></a>

## _UPT_access_fpreg

Source/ThirdParty/Android/libunwind/libunwind/src/ptrace/_UPT_access_fpreg.c, строка 75 · function

```
int _UPT_access_fpreg(unw_addr_space_t as,unw_regnum_t reg,unw_fpreg_t * val,int write,void * arg)
```

AST с фрагментами · строки 75–139

```
78 Объявляет — struct UPT_info *ui = arg;
79 Объявляет — pid_t pid = ui->pid;
80 Объявляет — fpregset_t fpreg;
82 Ветка препроцессора — #if defined(__amd64__)
83   Если (1)
84     Возвращает -UNW_EBADREG
85   Ветка препроцессора — #elif defined(__i386__)
86     Если ((unsigned) reg < UNW_X86_ST0 || (unsigned) reg > UNW_X86_ST7)
87       Возвращает -UNW_EBADREG
88     Ветка препроцессора — #elif defined(__arm__)
89       Если ((unsigned) reg < UNW_ARM_F0 || (unsigned) reg > UNW_ARM_F7)
90         Возвращает -UNW_EBADREG
91       Ветка препроцессора — #elif defined(__aarch64__)
92         Если ((unsigned) reg < UNW_AARCH64_V0 || (unsigned) reg > UNW_AARCH64_V31)
93           Возвращает -UNW_EBADREG
94         Ветка препроцессора — #elif defined(__powerpc64__)
95           Если ((unsigned) reg < UNW_PPC64_F0 || (unsigned) reg > UNW_PPC64_F31)
96             Возвращает -UNW_EBADREG
97           Ветка препроцессора — #elif defined(__powerpc__)
98             Если ((unsigned) reg < UNW_PPC32_F0 || (unsigned) reg > UNW_PPC32_F31)
99               Возвращает -UNW_EBADREG
100             Ветка препроцессора — #else
101               Операция — #error Fix me
103 Если ((unsigned) reg >= ARRAY_SIZE (_UPT_reg_offset))
104   Возвращает -UNW_EBADREG
106 Если (ptrace(PT_GETFPREGS, pid, (caddr_t)&fpreg, 0) == -1)
107   Возвращает -UNW_EBADREG
108 Если (write)
109   Ветка препроцессора — #if defined(__amd64__)
110     Вызывает memcpy(&fpreg.fpr_xacc[reg], val, sizeof(unw_fpreg_t))
111     Ветка препроцессора — #elif defined(__i386__)
112       Вызывает memcpy(&fpreg.fpr_acc[reg], val, sizeof(unw_fpreg_t))
113       Ветка препроцессора — #elif defined(__arm__)
114         Вызывает memcpy(&fpreg.fpr[reg], val, sizeof(unw_fpreg_t))
115         Ветка препроцессора — #elif defined(__aarch64__)
116           Вызывает memcpy(&fpreg.fp_q[reg], val, sizeof(unw_fpreg_t))
117           Ветка препроцессора — #elif defined(__powerpc__)
118             Вызывает memcpy(&fpreg.fpreg[reg], val, sizeof(unw_fpreg_t))
119             Ветка препроцессора — #else
120               Операция — #error Fix me
122   Если (ptrace(PT_SETFPREGS, pid, (caddr_t)&fpreg, 0) == -1)
123     Возвращает -UNW_EBADREG
124 Фрагмент с неоднозначным синтаксисом — else
125 Ветка препроцессора — #if defined(__amd64__)
126   Вызывает memcpy(val, &fpreg.fpr_xacc[reg], sizeof(unw_fpreg_t))
127   Ветка препроцессора — #elif defined(__i386__)
128     Вызывает memcpy(val, &fpreg.fpr_acc[reg], sizeof(unw_fpreg_t))
129     Ветка препроцессора — #elif defined(__arm__)
130       Вызывает memcpy(val, &fpreg.fpr[reg], sizeof(unw_fpreg_t))
131       Ветка препроцессора — #elif defined(__aarch64__)
132         Вызывает memcpy(val, &fpreg.fp_q[reg], sizeof(unw_fpreg_t))
133         Ветка препроцессора — #elif defined(__powerpc__)
134           Вызывает memcpy(val, &fpreg.fpreg[reg], sizeof(unw_fpreg_t))
135           Ветка препроцессора — #else
136             Операция — #error Fix me
138 Возвращает 0
```

<a id="sym-1608458"></a>

## _UPT_access_fpreg

Source/ThirdParty/Android/libunwind/libunwind/src/ptrace/_UPT_access_fpreg.c, строка 143 · function

```
int _UPT_access_fpreg(unw_addr_space_t as,unw_regnum_t reg,unw_fpreg_t * val,int write,void * arg)
```

AST · строки 143–148

```
146 Операция — # pragma message("_UPT_access_fpreg is not implemented and not currently used.")
147 Возвращает -UNW_EBADREG
```

<a id="sym-1608459"></a>

## _UPT_access_mem

Source/ThirdParty/Android/libunwind/libunwind/src/ptrace/_UPT_access_mem.c, строка 31 · function

```
int _UPT_access_mem(unw_addr_space_t as,unw_word_t addr,unw_word_t * val,int write,void * arg)
```

AST · строки 31–97

```
34 Объявляет — struct UPT_info *ui = arg;
35 Объявляет — int i, end;
36 Объявляет — unw_word_t tmp_val;
38 Если (!ui)
39   Возвращает -UNW_EINVAL
41 Объявляет — pid_t pid = ui->pid;
47 Если (sizeof(long) == 4 && sizeof(unw_word_t) == 8)
48   Записывает в end значение 2
49 Иначе
50   Записывает в end значение 1
52 Цикл — for (i = 0; i < end; i++)
54   Объявляет — unw_word_t tmp_addr = i == 0 ? addr : addr + 4;
56   Записывает в errno значение 0
57   Если (write)
59     Ветка препроцессора — #if __BYTE_ORDER == __LITTLE_ENDIAN
60       Записывает в tmp_val значение i == 0 ? *val : *val >> 32
61       Ветка препроцессора — #else
62         Записывает в tmp_val значение i == 0 && end == 2 ? *val >> 32 : *val
65     Вызывает Debug (16, "mem[%lx] <- %lx\n", (long) tmp_addr, (long) tmp_val)
66     Ветка препроцессора — #ifdef HAVE_TTRACE
67       Операция — # warning No support for ttrace() yet.
68       Ветка препроцессора — #else
69         Вызывает ptrace (PTRACE_POKEDATA, pid, tmp_addr, tmp_val)
70         Если (errno)
71           Возвращает -UNW_EINVAL
74   Иначе
76     Ветка препроцессора — #ifdef HAVE_TTRACE
77       Операция — # warning No support for ttrace() yet.
78       Ветка препроцессора — #else
79         Записывает в tmp_val значение (unsigned long) ptrace (PTRACE_PEEKDATA, pid, tmp_addr, 0)
81         Если (i == 0)
82           Записывает в *val значение 0
84         Ветка препроцессора — #if __BYTE_ORDER == __LITTLE_ENDIAN
85           Обновляет *val операцией |= с tmp_val << (i * 32)
86           Ветка препроцессора — #else
87             Обновляет *val операцией |= с i == 0 && end == 2 ? tmp_val << 32 : tmp_val
90         Если (errno)
91           Возвращает -UNW_EINVAL
93     Вызывает Debug (16, "mem[%lx] -> %lx\n", (long) tmp_addr, (long) tmp_val)
96 Возвращает 0
```

<a id="sym-1608460"></a>

## _UPT_access_mem

Source/ThirdParty/Android/libunwind/libunwind/src/ptrace/_UPT_access_mem.c, строка 100 · function

```
int _UPT_access_mem(unw_addr_space_t as,unw_word_t addr,unw_word_t * val,int write,void * arg)
```

AST · строки 100–120

```
103 Объявляет — struct UPT_info *ui = arg;
104 Если (!ui)
105   Возвращает -UNW_EINVAL
106 Объявляет — pid_t pid = ui->pid;
107 Объявляет — struct ptrace_io_desc iod;
109 Записывает в iod.piod_offs значение (void *)addr
110 Записывает в iod.piod_addr значение val
111 Записывает в iod.piod_len значение sizeof(*val)
112 Записывает в iod.piod_op значение write ? PIOD_WRITE_D : PIOD_READ_D
113 Если (write)
114   Вызывает Debug (16, "mem[%lx] <- %lx\n", (long) addr, (long) *val)
115 Если (ptrace(PT_IO, pid, (caddr_t)&iod, 0) == -1)
116   Возвращает -UNW_EINVAL
117 Если (!write)
118   Вызывает Debug (16, "mem[%lx] -> %lx\n", (long) addr, (long) *val)
119 Возвращает 0
```

<a id="sym-1608461"></a>

## _UPT_access_reg

Source/ThirdParty/Android/libunwind/libunwind/src/ptrace/_UPT_access_reg.c, строка 42 · function

```
int _UPT_access_reg(unw_addr_space_t as,unw_regnum_t reg,unw_word_t * val,int write,void * arg)
```

AST · строки 42–81

```
45 Объявляет — struct UPT_info *ui = arg;
46 Объявляет — pid_t pid = ui->pid;
47 Объявляет — gregset_t regs;
48 Объявляет — char *r;
49 Объявляет — struct iovec loc;
51 Ветка препроцессора — #if UNW_DEBUG
52   Вызывает Debug(16, "using getregset: reg: %s [%u], val: %lx, write: %u\n", unw_regname(reg), (unsigned) reg, (long) val, write)
55   Если (write)
56     Вызывает Debug (16, "%s [%u] <- %lx\n", unw_regname (reg), (unsigned) reg, (long) *val)
58 Если ((unsigned) reg >= ARRAY_SIZE (_UPT_reg_offset))
60   Записывает в errno значение EINVAL
61   Переходит к метке — goto badreg;
64 Записывает в loc.iov_base значение &regs
65 Записывает в loc.iov_len значение sizeof(regs)
67 Записывает в r значение (char *)&regs + _UPT_reg_offset[reg]
68 Если (ptrace (PTRACE_GETREGSET, pid, NT_PRSTATUS, &loc) == -1)
69   Переходит к метке — goto badreg;
70 Если (write)
71   Вызывает memcpy(r, val, sizeof(unw_word_t))
72   Если (ptrace(PTRACE_SETREGSET, pid, NT_PRSTATUS, &loc) == -1)
73     Переходит к метке — goto badreg;
74 Иначе
75   Вызывает memcpy(val, r, sizeof(unw_word_t))
76 Возвращает 0
78 Операция — badreg: Debug (1, "bad register %s [%u] (error: %s)\n", unw_regname(reg), reg, strerror (errno));
80 Возвращает -UNW_EBADREG
```

<a id="sym-1608462"></a>

## _UPT_access_reg

Source/ThirdParty/Android/libunwind/libunwind/src/ptrace/_UPT_access_reg.c, строка 84 · function

```
int _UPT_access_reg(unw_addr_space_t as,unw_regnum_t reg,unw_word_t * val,int write,void * arg)
```

AST с фрагментами · строки 84–329

```
87 Объявляет — struct UPT_info *ui = arg;
88 Объявляет — pid_t pid = ui->pid;
90 Ветка препроцессора — #if UNW_DEBUG
91   Вызывает Debug(16, "using pokeuser: reg: %s [%u], val: %lx, write: %d\n", unw_regname(reg), (unsigned) reg, (long) val, write)
93   Если (write)
94     Вызывает Debug (16, "%s <- %lx\n", unw_regname (reg), (long) *val)
97 Ветка препроцессора — #if UNW_TARGET_IA64
98   Если ((unsigned) reg - UNW_IA64_NAT < 32)
100     Объявляет — unsigned long nat_bits, mask;
103     Записывает в mask значение ((unw_word_t) 1) << (reg - UNW_IA64_NAT)
104     Записывает в errno значение 0
105     Ветка препроцессора — #ifdef HAVE_TTRACE
106       Операция — # warning No support for ttrace() yet.
107       Ветка препроцессора — #else
108         Записывает в nat_bits значение ptrace (PTRACE_PEEKUSER, pid, PT_NAT_BITS, 0)
109         Если (errno)
110           Переходит к метке — goto badreg;
113     Если (write)
115       Если (*val)
116         Обновляет nat_bits операцией |= с mask
117       Иначе
118         Обновляет nat_bits операцией &= с ~mask
119       Ветка препроцессора — #ifdef HAVE_TTRACE
120         Операция — # warning No support for ttrace() yet.
121         Ветка препроцессора — #else
122           Записывает в errno значение 0
123           Вызывает ptrace (PTRACE_POKEUSER, pid, PT_NAT_BITS, nat_bits)
124           Если (errno)
125             Переходит к метке — goto badreg;
128     Переходит к метке — goto out;
130   Иначе
131     Выбор ветви — switch (reg)
133       Ветка UNW_IA64_GR + 0
134         Если (write)
135           Переходит к метке — goto badreg;
136         Записывает в *val значение 0
137         Возвращает 0
139       Ветка UNW_REG_IP
141         Объявляет — unsigned long ip, psr;
144         Ветка препроцессора — #ifdef HAVE_TTRACE
145           Операция — # warning No support for ttrace() yet.
146           Ветка препроцессора — #else
147             Записывает в errno значение 0
148             Записывает в psr значение ptrace (PTRACE_PEEKUSER, pid, PT_CR_IPSR, 0)
149             Если (errno)
150               Переходит к метке — goto badreg;
152         Если (write)
154           Записывает в ip значение *val & ~0xfUL
155           Записывает в psr значение (psr & ~0x3UL << 41) | (*val & 0x3)
156           Ветка препроцессора — #ifdef HAVE_TTRACE
157             Операция — # warning No support for ttrace() yet.
158             Ветка препроцессора — #else
159               Записывает в errno значение 0
160               Вызывает ptrace (PTRACE_POKEUSER, pid, PT_CR_IIP, ip)
161               Вызывает ptrace (PTRACE_POKEUSER, pid, PT_CR_IPSR, psr)
162               Если (errno)
163                 Переходит к метке — goto badreg;
166         Иначе
168           Ветка препроцессора — #ifdef HAVE_TTRACE
169             Операция — # warning No support for ttrace() yet.
170             Ветка препроцессора — #else
171               Записывает в errno значение 0
172               Записывает в ip значение ptrace (PTRACE_PEEKUSER, pid, PT_CR_IIP, 0)
173               Если (errno)
174                 Переходит к метке — goto badreg;
176           Записывает в *val значение ip + ((psr >> 41) & 0x3)
178         Переходит к метке — goto out;
181       Ветка UNW_IA64_AR_BSPSTORE
182         Записывает в reg значение UNW_IA64_AR_BSP
183         Выходит из ближайшего цикла или switch — break;
185       Ветка UNW_IA64_AR_BSP
186       Ветка UNW_IA64_BSP
188         Объявляет — unsigned long sof, cfm, bsp;
190         Ветка препроцессора — #ifdef HAVE_TTRACE
191           Операция — # warning No support for ttrace() yet.
192           Ветка препроцессора — #else
195             Записывает в errno значение 0
196             Записывает в cfm значение ptrace (PTRACE_PEEKUSER, pid, PT_CFM, 0)
197             Если (errno)
198               Переходит к метке — goto badreg;
200         Записывает в sof значение (cfm & 0x7f)
202         Если (write)
204           Записывает в bsp значение rse_skip_regs (*val, sof)
205           Ветка препроцессора — #ifdef HAVE_TTRACE
206             Операция — # warning No support for ttrace() yet.
207             Ветка препроцессора — #else
208               Записывает в errno значение 0
209               Вызывает ptrace (PTRACE_POKEUSER, pid, PT_AR_BSP, bsp)
210               Если (errno)
211                 Переходит к метке — goto badreg;
214         Иначе
216           Ветка препроцессора — #ifdef HAVE_TTRACE
217             Операция — # warning No support for ttrace() yet.
218             Ветка препроцессора — #else
219               Записывает в errno значение 0
220               Записывает в bsp значение ptrace (PTRACE_PEEKUSER, pid, PT_AR_BSP, 0)
221               Если (errno)
222                 Переходит к метке — goto badreg;
224           Записывает в *val значение rse_skip_regs (bsp, -sof)
226         Переходит к метке — goto out;
229       Ветка UNW_IA64_CFM
232         Если (write)
234           Объявляет — unsigned long new_sof, old_sof, cfm, bsp;
236           Ветка препроцессора — #ifdef HAVE_TTRACE
237             Операция — # warning No support for ttrace() yet.
238             Ветка препроцессора — #else
239               Записывает в errno значение 0
240               Записывает в bsp значение ptrace (PTRACE_PEEKUSER, pid, PT_AR_BSP, 0)
241               Записывает в cfm значение ptrace (PTRACE_PEEKUSER, pid, PT_CFM, 0)
243           Если (errno)
244             Переходит к метке — goto badreg;
245           Записывает в old_sof значение (cfm & 0x7f)
246           Записывает в new_sof значение (*val & 0x7f)
247           Если (old_sof != new_sof)
249             Записывает в bsp значение rse_skip_regs (bsp, -old_sof + new_sof)
250             Ветка препроцессора — #ifdef HAVE_TTRACE
251               Операция — # warning No support for ttrace() yet.
252               Ветка препроцессора — #else
253                 Записывает в errno значение 0
254                 Вызывает ptrace (PTRACE_POKEUSER, pid, PT_AR_BSP, 0)
255                 Если (errno)
256                   Переходит к метке — goto badreg;
259           Ветка препроцессора — #ifdef HAVE_TTRACE
260             Операция — # warning No support for ttrace() yet.
261             Ветка препроцессора — #else
262               Записывает в errno значение 0
263               Вызывает ptrace (PTRACE_POKEUSER, pid, PT_CFM, *val)
264               Если (errno)
265                 Переходит к метке — goto badreg;
267           Переходит к метке — goto out;
269         Выходит из ближайшего цикла или switch — break;
273 Ветка препроцессора — #if UNW_TARGET_RISCV
274   Если (reg == UNW_RISCV_X0)
275     Если (write)
276       Переходит к метке — goto badreg;
278     Записывает в *val значение 0
279     Возвращает 0
283 Если ((unsigned) reg >= ARRAY_SIZE (_UPT_reg_offset))
285   Ветка препроцессора — #if UNW_DEBUG
286     Вызывает Debug(2, "register out of range: >= %zu / %zu\n", sizeof(_UPT_reg_offset), sizeof(_UPT_reg_offset[0]))
288   Записывает в errno значение EINVAL
289   Переходит к метке — goto badreg;
292 Ветка препроцессора — #ifdef HAVE_TTRACE
293   Операция — # warning No support for ttrace() yet.
294   Ветка препроцессора — #else
295     Записывает в errno значение 0
296     Если (write)
298       Вызывает ptrace (PTRACE_POKEUSER, pid, (void*) (uintptr_t) _UPT_reg_offset[reg], (void*) *val)
300     Иначе
301       Ветка препроцессора — #if UNW_DEBUG
302         Вызывает Debug(16, "ptrace PEEKUSER pid: %lu , reg: %lu , offs: %lu\n", (unsigned long)pid, (unsigned long)reg, (unsigned long)_UPT_reg_offset[reg])
306       Записывает в *val значение ptrace (PTRACE_PEEKUSER, pid, (void*) (uintptr_t) _UPT_reg_offset[reg], 0)
309     Если (errno)
310       Ветка препроцессора — #if UNW_DEBUG
311         Вызывает Debug(2, "ptrace failure\n")
313       Переходит к метке — goto badreg;
317 Ветка препроцессора — #ifdef UNW_TARGET_IA64
318   Операция — out:
320 Ветка препроцессора — #if UNW_DEBUG
321   Если (!write)
322     Вызывает Debug (16, "%s[%u] -> %lx\n", unw_regname (reg), (unsigned) reg, (long) *val)
324 Возвращает 0
326 Операция — badreg: Debug (1, "bad register %s [%u] (error: %s)\n", unw_regname(reg), reg, strerror (errno));
328 Возвращает -UNW_EBADREG
```

<a id="sym-1608463"></a>

## _UPT_access_reg

Source/ThirdParty/Android/libunwind/libunwind/src/ptrace/_UPT_access_reg.c, строка 332 · function

```
int _UPT_access_reg(unw_addr_space_t as,unw_regnum_t reg,unw_word_t * val,int write,void * arg)
```

AST · строки 332–406

```
335 Объявляет — struct UPT_info *ui = arg;
336 Объявляет — pid_t pid = ui->pid;
338 Ветка препроцессора — #if defined(__mips__)
339   Объявляет — struct { uint64_t regs[32]; uint64_t lo; uint64_t hi; uint64_t epc; uint64_t badvaddr; uint64_t status; uint64_t cause; } regs;
350   Ветка препроцессора — #else
351     Объявляет — char *r;
352     Объявляет — gregset_t regs;
355 Ветка препроцессора — #if UNW_DEBUG
356   Вызывает Debug(16, "using getregs: reg: %s [%u], val: %lx, write: %u\n", unw_regname(reg), (unsigned) reg, (long) val, write)
358   Если (write)
359     Вызывает Debug (16, "%s [%u] <- %lx\n", unw_regname (reg), (unsigned) reg, (long) *val)
361 Ветка препроцессора — #if defined(__mips__)
362   Если (ptrace(PTRACE_GETREGS, pid, 0, (void*)&regs) == -1)
363     Переходит к метке — goto badreg;
364   Если (write)
366     Если (reg <= UNW_MIPS_R31)
367       Записывает в regs.regs[reg] значение *val
368     Иначе
368       Если (reg == UNW_MIPS_PC)
369         Записывает в regs.epc значение *val
370       Иначе
371         Переходит к метке — goto badreg;
372     Если (ptrace(PTRACE_SETREGS, pid, 0, (void*)&regs) == -1)
373       Переходит к метке — goto badreg;
375   Иначе
377     Если (reg <= UNW_MIPS_R31)
378       Записывает в *val значение regs.regs[reg]
379     Иначе
379       Если (reg == UNW_MIPS_PC)
380         Записывает в *val значение regs.epc
381       Иначе
382         Переходит к метке — goto badreg;
384   Ветка препроцессора — #else
385     Если ((unsigned) reg >= ARRAY_SIZE (_UPT_reg_offset))
387       Записывает в errno значение EINVAL
388       Переходит к метке — goto badreg;
390     Записывает в r значение (char *)&regs + _UPT_reg_offset[reg]
391     Если (ptrace(PT_GETREGS, pid, (caddr_t)&regs, 0) == -1)
392       Переходит к метке — goto badreg;
393     Если (write)
394       Вызывает memcpy(r, val, sizeof(unw_word_t))
395       Если (ptrace(PT_SETREGS, pid, (caddr_t)&regs, 0) == -1)
396         Переходит к метке — goto badreg;
397     Иначе
398       Вызывает memcpy(val, r, sizeof(unw_word_t))
401 Возвращает 0
403 Операция — badreg: Debug (1, "bad register %s [%u] (error: %s)\n", unw_regname(reg), reg, strerror (errno));
405 Возвращает -UNW_EBADREG
```

<a id="sym-1608464"></a>

## _UPT_access_reg

Source/ThirdParty/Android/libunwind/libunwind/src/ptrace/_UPT_access_reg.c, строка 410 · function

```
int _UPT_access_reg(unw_addr_space_t as,unw_regnum_t reg,unw_word_t * val,int write,void * arg)
```

AST · строки 410–461

```
413 Объявляет — struct UPT_info *ui = arg;
414 Объявляет — pid_t pid = ui->pid;
415 Ветка препроцессора — #if defined(__aarch64__)
416   Объявляет — struct user_pt_regs regs;
417   Объявляет — struct iovec io;
418   Записывает в io.iov_base значение &regs
419   Записывает в io.iov_len значение sizeof(regs)
421   Ветка препроцессора — #if UNW_DEBUG
422     Вызывает Debug(16, "using getregset: reg: %s [%u], val: %lx, write: %u\n", unw_regname(reg), (unsigned) reg, (long) val, write)
424     Если (write)
425       Вызывает Debug (16, "%s [%u] <- %lx\n", unw_regname (reg), (unsigned) reg, (long) *val)
427   Если (ptrace(PTRACE_GETREGSET, pid, (void*)NT_PRSTATUS, (void*)&io) == -1)
428     Переходит к метке — goto badreg;
429   Если (write)
431     Если (reg == UNW_AARCH64_SP)
432       Записывает в regs.sp значение *val
433     Иначе
433       Если (reg == UNW_AARCH64_PC)
434         Записывает в regs.pc значение *val
435       Иначе
435         Если (reg < UNW_AARCH64_SP)
436           Записывает в regs.regs[reg] значение *val
437         Иначе
438           Переходит к метке — goto badreg;
439     Если (ptrace(PTRACE_SETREGSET, pid, (void*)NT_PRSTATUS, (void*)&io) == -1)
440       Переходит к метке — goto badreg;
442   Иначе
444     Если (reg == UNW_AARCH64_SP)
445       Записывает в *val значение regs.sp
446     Иначе
446       Если (reg == UNW_AARCH64_PC)
447         Записывает в *val значение regs.pc
448       Иначе
448         Если (reg < UNW_AARCH64_SP)
449           Записывает в *val значение regs.regs[reg]
450         Иначе
451           Переходит к метке — goto badreg;
453   Ветка препроцессора — #else
454     Операция — #error Unsupported architecture for getregset
456 Возвращает 0
458 Операция — badreg: Debug (1, "bad register %s [%u] (error: %s)\n", unw_regname(reg), reg, strerror (errno));
460 Возвращает -UNW_EBADREG
```

<a id="sym-1608465"></a>

## _UPT_create

Source/ThirdParty/Android/libunwind/libunwind/src/ptrace/_UPT_create.c, строка 31 · function

```
void * _UPT_create(pid_t pid)
```

AST · строки 31–46

```
33 Объявляет — struct UPT_info *ui = malloc (sizeof (struct UPT_info));
35 Если (!ui)
36   Возвращает NULL
38 Вызывает memset (ui, 0, sizeof (*ui))
39 Записывает в ui->pid значение pid
40 Записывает в ui->edi.di_cache.format значение -1
41 Записывает в ui->edi.di_debug.format значение -1
42 Ветка препроцессора — #if UNW_TARGET_IA64
43   Записывает в ui->edi.ktab.format значение -1
45 Возвращает ui
```

<a id="sym-1608466"></a>

## _UPT_destroy

Source/ThirdParty/Android/libunwind/libunwind/src/ptrace/_UPT_destroy.c, строка 29 · function

```
void _UPT_destroy(void * ptr)
```

AST · строки 29–34

```
31 Объявляет — struct UPT_info *ui = (struct UPT_info *) ptr;
32 Вызывает invalidate_edi (&ui->edi)
33 Вызывает free (ptr)
```

<a id="sym-1608467"></a>

## get_unwind_info

Source/ThirdParty/Android/libunwind/libunwind/src/ptrace/_UPT_find_proc_info.c, строка 36 · function

```
int get_unwind_info(struct elf_dyn_info * edi,pid_t pid,unw_addr_space_t as,unw_word_t ip)
```

AST с фрагментами · строки 36–90

```
38 Объявляет — unsigned long segbase, mapoff;
39 Объявляет — char path[PATH_MAX];
41 Ветка препроцессора — #if UNW_TARGET_IA64 && defined(__linux__)
42   Если (!edi->ktab.start_ip && _Uia64_get_kernel_table (&edi->ktab) < 0)
43     Возвращает -UNW_ENOINFO
45   Если (edi->ktab.format != -1 && ip >= edi->ktab.start_ip && ip < edi->ktab.end_ip)
46     Возвращает 0
49 Если ((edi->di_cache.format != -1 && ip >= edi->di_cache.start_ip && ip < edi->di_cache.end_ip) #if UNW_TARGET_ARM || (edi->di_debug.format != -1 && ip >= edi->di_arm.start_ip && ip < edi->di_arm.end_ip) #endif || (edi->di_debug.format != -1 && ip >= edi->di_debug.start_ip && ip < edi->di_debug.end_ip))
57   Возвращает 0
59 Вызывает invalidate_edi(edi)
61 Если (tdep_get_elf_image (&edi->ei, pid, ip, &segbase, &mapoff, path, sizeof(path)) < 0)
63   Возвращает -UNW_ENOINFO
67 Если (tdep_find_unwind_table (edi, as, path, segbase, mapoff, ip) < 0)
68   Возвращает -UNW_ENOINFO
74 Если (edi->di_cache.format != -1 && (ip < edi->di_cache.start_ip || ip >= edi->di_cache.end_ip))
76   Записывает в edi->di_cache.format значение -1
78 Если (edi->di_debug.format != -1 && (ip < edi->di_debug.start_ip || ip >= edi->di_debug.end_ip))
80   Записывает в edi->di_debug.format значение -1
82 Если (edi->di_cache.format == -1 #if UNW_TARGET_ARM && edi->di_arm.format == -1 #endif && edi->di_debug.format == -1)
87   Возвращает -UNW_ENOINFO
89 Возвращает 0
```

<a id="sym-1608468"></a>

## _UPT_find_proc_info

Source/ThirdParty/Android/libunwind/libunwind/src/ptrace/_UPT_find_proc_info.c, строка 93 · function

```
int _UPT_find_proc_info(unw_addr_space_t as,unw_word_t ip,unw_proc_info_t * pi,int need_unwind_info,void * arg)
```

AST · строки 93–145

```
96 Объявляет — struct UPT_info *ui = arg;
97 Объявляет — int ret = -UNW_ENOINFO;
99 Если (get_unwind_info (&ui->edi, ui->pid, as, ip) < 0)
100   Возвращает -UNW_ENOINFO
102 Ветка препроцессора — #if UNW_TARGET_IA64
103   Если (ui->edi.ktab.format != -1)
111     Записывает в ret значение tdep_search_unwind_table (unw_local_addr_space, ip, &ui->edi.ktab, pi, need_unwind_info, arg)
113     Если (ret >= 0)
115       Если (!need_unwind_info)
116         Записывает в pi->unwind_info значение NULL
117       Иначе
119         Объявляет — void *mem = malloc (pi->unwind_info_size);
121         Если (!mem)
122           Возвращает -UNW_ENOMEM
123         Вызывает memcpy (mem, pi->unwind_info, pi->unwind_info_size)
124         Записывает в pi->unwind_info значение mem
130 Если (ret == -UNW_ENOINFO && ui->edi.di_cache.format != -1)
131   Записывает в ret значение tdep_search_unwind_table (as, ip, &ui->edi.di_cache, pi, need_unwind_info, arg)
134 Если (ret == -UNW_ENOINFO && ui->edi.di_debug.format != -1)
135   Записывает в ret значение tdep_search_unwind_table (as, ip, &ui->edi.di_debug, pi, need_unwind_info, arg)
138 Ветка препроцессора — #if UNW_TARGET_ARM
139   Если (ret == -UNW_ENOINFO && ui->edi.di_arm.format != -1)
140     Записывает в ret значение tdep_search_unwind_table (as, ip, &ui->edi.di_arm, pi, need_unwind_info, arg)
144 Возвращает ret
```

<a id="sym-1608469"></a>

## get_list_addr

Source/ThirdParty/Android/libunwind/libunwind/src/ptrace/_UPT_get_dyn_info_list_addr.c, строка 33 · function

```
int get_list_addr(unw_addr_space_t as,unw_word_t * dil_addr,void * arg,int * countp)
```

AST · строки 33–70

```
36 Объявляет — unsigned long lo, hi, off;
37 Объявляет — struct UPT_info *ui = arg;
38 Объявляет — struct map_iterator mi;
39 Объявляет — char path[PATH_MAX];
40 Объявляет — unw_word_t res;
41 Объявляет — int count = 0;
43 Вызывает maps_init (&mi, ui->pid)
44 Цикл с условием — while (maps_next (&mi, &lo, &hi, &off, NULL))
46   Если (off)
47     Переходит к следующей итерации — continue;
49   Вызывает invalidate_edi(&ui->edi)
51   Если (elf_map_image (&ui->edi.ei, path) < 0)
53     Переходит к следующей итерации — continue;
55   Вызывает Debug (16, "checking object %s\n", path)
57   Если (tdep_find_unwind_table (&ui->edi, as, path, lo, off, 0) > 0)
59     Записывает в res значение _Uia64_find_dyn_list (as, &ui->edi.di_cache, arg)
60     Если (res && count++ == 0)
62       Вызывает Debug (12, "dyn_info_list_addr = 0x%lx\n", (long) res)
63       Записывает в *dil_addr значение res
67 Вызывает maps_close (&mi)
68 Записывает в *countp значение count
69 Возвращает 0
```

<a id="sym-1608470"></a>

## get_list_addr

Source/ThirdParty/Android/libunwind/libunwind/src/ptrace/_UPT_get_dyn_info_list_addr.c, строка 80 · function

```
int get_list_addr(unw_addr_space_t as,unw_word_t * dil_addr,void * arg,int * countp)
```

AST · строки 80–86

```
83 Операция — # warning Implement get_list_addr(), please.
84 Записывает в *countp значение 0
85 Возвращает 0
```

<a id="sym-1608471"></a>

## _UPT_get_dyn_info_list_addr

Source/ThirdParty/Android/libunwind/libunwind/src/ptrace/_UPT_get_dyn_info_list_addr.c, строка 91 · function

```
int _UPT_get_dyn_info_list_addr(unw_addr_space_t as,unw_word_t * dil_addr,void * arg)
```

AST · строки 91–110

```
94 Объявляет — int count, ret;
96 Вызывает Debug (12, "looking for dyn_info list\n")
98 Если ((ret = get_list_addr (as, dil_addr, arg, &count)) < 0)
99   Возвращает ret
107 Вызывает assert (count <= 1)
109 Возвращает (count > 0) ? 0 : -UNW_ENOINFO
```

<a id="sym-1608472"></a>

## _UPT_get_proc_name

Source/ThirdParty/Android/libunwind/libunwind/src/ptrace/_UPT_get_proc_name.c, строка 30 · function

```
int _UPT_get_proc_name(unw_addr_space_t as,unw_word_t ip,char * buf,size_t buf_len,unw_word_t * offp,void * arg)
```

AST · строки 30–42

```
33 Объявляет — struct UPT_info *ui = arg;
35 Ветка препроцессора — #if UNW_ELF_CLASS == UNW_ELFCLASS64
36   Возвращает _Uelf64_get_proc_name (as, ui->pid, ip, buf, buf_len, offp)
37   Ветка препроцессора — #elif UNW_ELF_CLASS == UNW_ELFCLASS32
38     Возвращает _Uelf32_get_proc_name (as, ui->pid, ip, buf, buf_len, offp)
39     Ветка препроцессора — #else
40       Возвращает -UNW_ENOINFO
```

<a id="sym-1608473"></a>

## _UPT_put_unwind_info

Source/ThirdParty/Android/libunwind/libunwind/src/ptrace/_UPT_put_unwind_info.c, строка 29 · function

```
void _UPT_put_unwind_info(unw_addr_space_t as,unw_proc_info_t * pi,void * arg)
```

AST · строки 29–35

```
31 Если (!pi->unwind_info)
32   Завершает вызов без значения
33 Вызывает free (pi->unwind_info)
34 Записывает в pi->unwind_info значение NULL
```

<a id="sym-1608474"></a>

## _UPT_resume

Source/ThirdParty/Android/libunwind/libunwind/src/ptrace/_UPT_resume.c, строка 29 · function

```
int _UPT_resume(unw_addr_space_t as,unw_cursor_t * c,void * arg)
```

AST · строки 29–40

```
31 Объявляет — struct UPT_info *ui = arg;
33 Ветка препроцессора — #ifdef HAVE_TTRACE
34   Операция — # warning No support for ttrace() yet.
35   Ветка препроцессора — #elif HAVE_DECL_PTRACE_CONT
36     Возвращает ptrace (PTRACE_CONT, ui->pid, 0, 0)
37     Ветка препроцессора — #elif HAVE_DECL_PT_CONTINUE
38       Возвращает ptrace(PT_CONTINUE, ui->pid, (caddr_t)1, 0)
```

<a id="sym-1608475"></a>

## unw_apply_reg_state

Source/ThirdParty/Android/libunwind/libunwind/src/riscv/Gapply_reg_state.c, строка 30 · function

```
int unw_apply_reg_state(unw_cursor_t * cursor,void * reg_states_data)
```

AST · строки 30–36

```
33 Объявляет — struct cursor *c = (struct cursor *) cursor;
35 Возвращает dwarf_apply_reg_state (&c->dwarf, (dwarf_reg_state_t *)reg_states_data)
```

<a id="sym-1608476"></a>

## unw_create_addr_space

Source/ThirdParty/Android/libunwind/libunwind/src/riscv/Gcreate_addr_space.c, строка 31 · function

```
unw_addr_space_t unw_create_addr_space(unw_accessors_t * a,int byte_order)
```

AST · строки 31–54

```
33 Ветка препроцессора — #ifdef UNW_LOCAL_ONLY
34   Возвращает NULL
35   Ветка препроцессора — #else
36     Объявляет — unw_addr_space_t as;
41     Если (byte_order != 0 && byte_order != __LITTLE_ENDIAN)
42       Возвращает NULL
44     Записывает в as значение malloc (sizeof (*as))
45     Если (!as)
46       Возвращает NULL
48     Вызывает memset (as, 0, sizeof (*as))
50     Записывает в as->acc значение *a
52     Возвращает as
```

<a id="sym-1608477"></a>

## unw_get_proc_info

Source/ThirdParty/Android/libunwind/libunwind/src/riscv/Gget_proc_info.c, строка 28 · function

```
int unw_get_proc_info(unw_cursor_t * cursor,unw_proc_info_t * pi)
```

AST · строки 28–45

```
30 Объявляет — struct cursor *c = (struct cursor *) cursor;
31 Объявляет — int ret;
33 Записывает в ret значение dwarf_make_proc_info (&c->dwarf)
35 Если (ret < 0)
37   Вызывает memset (pi, 0, sizeof (*pi))
38   Записывает в pi->start_ip значение c->dwarf.ip
39   Записывает в pi->end_ip значение c->dwarf.ip + 1
40   Возвращает 0
43 Записывает в *pi значение c->dwarf.pi
44 Возвращает 0
```

<a id="sym-1608478"></a>

## unw_get_save_loc

Source/ThirdParty/Android/libunwind/libunwind/src/riscv/Gget_save_loc.c, строка 29 · function

```
int unw_get_save_loc(unw_cursor_t * cursor,int reg,unw_save_loc_t * sloc)
```

AST с фрагментами · строки 29–97

```
31 Объявляет — struct cursor *c = (struct cursor *) cursor;
32 Объявляет — dwarf_loc_t loc;
34 Выбор ветви — switch (reg)
36   Ветка UNW_RISCV_X1
37   Ветка UNW_RISCV_X2
38   Ветка UNW_RISCV_X3
39   Ветка UNW_RISCV_X4
40   Ветка UNW_RISCV_X5
41   Ветка UNW_RISCV_X6
42   Ветка UNW_RISCV_X7
43   Ветка UNW_RISCV_X8
44   Ветка UNW_RISCV_X9
45   Ветка UNW_RISCV_X10
46   Ветка UNW_RISCV_X11
47   Ветка UNW_RISCV_X12
48   Ветка UNW_RISCV_X13
49   Ветка UNW_RISCV_X14
50   Ветка UNW_RISCV_X15
51   Ветка UNW_RISCV_X16
52   Ветка UNW_RISCV_X17
53   Ветка UNW_RISCV_X18
54   Ветка UNW_RISCV_X19
55   Ветка UNW_RISCV_X20
56   Ветка UNW_RISCV_X21
57   Ветка UNW_RISCV_X22
58   Ветка UNW_RISCV_X23
59   Ветка UNW_RISCV_X24
60   Ветка UNW_RISCV_X25
61   Ветка UNW_RISCV_X26
62   Ветка UNW_RISCV_X27
63   Ветка UNW_RISCV_X28
64   Ветка UNW_RISCV_X29
65   Ветка UNW_RISCV_X30
66   Ветка UNW_RISCV_X31
67   Ветка UNW_RISCV_PC
68     Записывает в loc значение c->dwarf.loc[reg - UNW_RISCV_X0]
69     Выходит из ближайшего цикла или switch — break;
71   Ветка default
72     Записывает в loc значение DWARF_NULL_LOC
73     Выходит из ближайшего цикла или switch — break;
76 Вызывает memset (sloc, 0, sizeof (*sloc))
78 Если (DWARF_IS_NULL_LOC (loc))
80   Записывает в sloc->type значение UNW_SLT_NONE
81   Возвращает 0
84 Ветка препроцессора — #if !defined(UNW_LOCAL_ONLY)
85   Если (DWARF_IS_REG_LOC (loc))
87     Записывает в sloc->type значение UNW_SLT_REG
88     Записывает в sloc->u.regnum значение DWARF_GET_LOC (loc)
90   Фрагмент с неоднозначным синтаксисом — else
93 Записывает в sloc->type значение UNW_SLT_MEMORY
94 Записывает в sloc->u.addr значение DWARF_GET_LOC (loc)
96 Возвращает 0
```

<a id="sym-1608479"></a>

## define_lock

Source/ThirdParty/Android/libunwind/libunwind/src/riscv/Gglobal.c, строка 29 · prototype

```
HIDDEN define_lock(riscv_lock)
```

Реализация для этой записи пока не установлена.

<a id="sym-1608480"></a>

## tdep_init

Source/ThirdParty/Android/libunwind/libunwind/src/riscv/Gglobal.c, строка 104 · function

```
HIDDEN void tdep_init(void)
```

AST · строки 104–128

```
106 Объявляет — intrmask_t saved_mask;
108 Вызывает sigfillset (&unwi_full_mask)
110 Вызывает lock_acquire (&riscv_lock, saved_mask)
112 Если (atomic_load(&tdep_init_done))
114   Переходит к метке — goto out;
116 Вызывает mi_init ()
117 Вызывает dwarf_init ()
119 Ветка препроцессора — #ifndef UNW_REMOTE_ONLY
120   Вызывает tdep_init_mem_validate ()
122   Вызывает riscv_local_addr_space_init ()
124 Вызывает atomic_store(&tdep_init_done, 1)
126 Операция — out: lock_release (&riscv_lock, saved_mask);
```

<a id="sym-1608481"></a>

## uc_addr

Source/ThirdParty/Android/libunwind/libunwind/src/riscv/Ginit.c, строка 50 · function

```
void * uc_addr(unw_context_t * uc,int reg)
```

AST · строки 50–66

```
54 Объявляет — unw_word_t *regs = (unw_word_t*)&uc->uc_mcontext;
55 Если (reg >= UNW_RISCV_X1 && reg <= UNW_RISCV_X31)
56   Возвращает &regs[reg]
57 Иначе
57   Если (reg >= UNW_RISCV_F0 && reg <= UNW_RISCV_F31)
59     Объявляет — unw_fpreg_t *fpregs = (unw_fpreg_t*)(regs + 32);
60     Возвращает &fpregs[reg - UNW_RISCV_F0]
62   Иначе
62     Если (reg == UNW_RISCV_PC)
63       Возвращает &regs[0]
64     Иначе
65       Возвращает NULL
```

<a id="sym-1608482"></a>

## tdep_uc_addr

Source/ThirdParty/Android/libunwind/libunwind/src/riscv/Ginit.c, строка 71 · function

```
HIDDEN void * tdep_uc_addr(unw_context_t * uc,int reg)
```

AST · строки 71–74

```
73 Возвращает uc_addr (uc, reg)
```

<a id="sym-1608483"></a>

## put_unwind_info

Source/ThirdParty/Android/libunwind/libunwind/src/riscv/Ginit.c, строка 79 · function

```
void put_unwind_info(unw_addr_space_t as,unw_proc_info_t * proc_info,void * arg)
```

AST · строки 79–82

```
80 Пустое тело функции.
```

<a id="sym-1608484"></a>

## get_dyn_info_list_addr

Source/ThirdParty/Android/libunwind/libunwind/src/riscv/Ginit.c, строка 85 · function

```
int get_dyn_info_list_addr(unw_addr_space_t as,unw_word_t * dyn_info_list_addr,void * arg)
```

AST · строки 85–96

```
88 Ветка препроцессора — #ifndef UNW_LOCAL_ONLY
89   Операция — # pragma weak _U_dyn_info_list_addr
90   Если (!_U_dyn_info_list_addr)
91     Возвращает -UNW_ENOINFO
94 Записывает в *dyn_info_list_addr значение _U_dyn_info_list_addr ()
95 Возвращает 0
```

<a id="sym-1608485"></a>

## do_pipe2

Source/ThirdParty/Android/libunwind/libunwind/src/riscv/Ginit.c, строка 104 · function

```
void do_pipe2(int pipefd[2])
```

AST · строки 104–107

```
106 Вызывает pipe2 (pipefd, O_CLOEXEC | O_NONBLOCK)
```

<a id="sym-1608486"></a>

## set_pipe_flags

Source/ThirdParty/Android/libunwind/libunwind/src/riscv/Ginit.c, строка 110 · function

```
void set_pipe_flags(int fd)
```

AST · строки 110–120

```
112 Объявляет — int fd_flags = fcntl (fd, F_GETFD, 0);
113 Объявляет — int status_flags = fcntl (fd, F_GETFL, 0);
115 Обновляет fd_flags операцией |= с FD_CLOEXEC
116 Вызывает fcntl (fd, F_SETFD, fd_flags)
118 Обновляет status_flags операцией |= с O_NONBLOCK
119 Вызывает fcntl (fd, F_SETFL, status_flags)
```

<a id="sym-1608487"></a>

## do_pipe2

Source/ThirdParty/Android/libunwind/libunwind/src/riscv/Ginit.c, строка 123 · function

```
void do_pipe2(int pipefd[2])
```

AST · строки 123–128

```
125 Вызывает pipe (pipefd)
126 Вызывает set_pipe_flags(pipefd[0])
127 Вызывает set_pipe_flags(pipefd[1])
```

<a id="sym-1608488"></a>

## open_pipe

Source/ThirdParty/Android/libunwind/libunwind/src/riscv/Ginit.c, строка 132 · function

```
void open_pipe(void)
```

AST · строки 132–140

```
134 Если (mem_validate_pipe[0] != -1)
135   Вызывает close (mem_validate_pipe[0])
136 Если (mem_validate_pipe[1] != -1)
137   Вызывает close (mem_validate_pipe[1])
139 Вызывает do_pipe2 (mem_validate_pipe)
```

<a id="sym-1608489"></a>

## write_validate

Source/ThirdParty/Android/libunwind/libunwind/src/riscv/Ginit.c, строка 144 · function

```
ALWAYS_INLINE int write_validate(void * addr)
```

AST · строки 144–170

```
146 Объявляет — int ret = -1;
147 Объявляет — ssize_t bytes = 0;
149 Тело цикла — do
151   Объявляет — char buf;
152   Записывает в bytes значение read (mem_validate_pipe[0], &buf, 1)
149 Условие продолжения — ( errno == EINTR )
156 Объявляет — int valid_read = (bytes > 0 || errno == EAGAIN || errno == EWOULDBLOCK);
157 Если (!valid_read)
160   Вызывает open_pipe ()
163 Тело цикла — do
165   Записывает в ret значение write (mem_validate_pipe[1], addr, 1)
163 Условие продолжения — ( errno == EINTR )
169 Возвращает ret
```

<a id="sym-1608490"></a>

## msync_validate

Source/ThirdParty/Android/libunwind/libunwind/src/riscv/Ginit.c, строка 173 · function

```
int msync_validate(void * addr,size_t len)
```

AST · строки 173–181

```
175 Если (msync (addr, len, MS_ASYNC) != 0)
177   Возвращает -1
180 Возвращает write_validate (addr)
```

<a id="sym-1608491"></a>

## mincore_validate

Source/ThirdParty/Android/libunwind/libunwind/src/riscv/Ginit.c, строка 184 · function

```
int mincore_validate(void * addr,size_t len)
```

AST · строки 184–196

```
186 Объявляет — unsigned char mvec[2];
190 Если (mincore (addr, len, (unsigned char *)mvec) != 0)
192   Возвращает -1
195 Возвращает write_validate (addr)
```

<a id="sym-1608492"></a>

## tdep_init_mem_validate

Source/ThirdParty/Android/libunwind/libunwind/src/riscv/Ginit.c, строка 204 · function

```
HIDDEN void tdep_init_mem_validate(void)
```

AST с фрагментами · строки 204–229

```
206 Вызывает open_pipe ()
208 Ветка препроцессора — #ifdef HAVE_MINCORE
209   Объявляет — unsigned char present = 1;
210   Объявляет — size_t len = unw_page_size;
211   Объявляет — unw_word_t addr = uwn_page_start((unw_word_t)&present);
212   Объявляет — unsigned char mvec[1];
213   Объявляет — int ret;
214   Цикл с условием — while ((ret = mincore((void *)addr, len, (unsigned char *)mvec)) == -1 && errno == EAGAIN)
218   Если (ret == 0)
220     Вызывает Debug(1, "using mincore to validate memory\n")
221     Записывает в mem_validate_func значение mincore_validate
223   Фрагмент с неоднозначным синтаксисом — else
226 Вызывает Debug(1, "using msync to validate memory\n")
227 Записывает в mem_validate_func значение msync_validate
```

<a id="sym-1608493"></a>

## is_cached_valid_mem

Source/ThirdParty/Android/libunwind/libunwind/src/riscv/Ginit.c, строка 239 · function

```
int is_cached_valid_mem(unw_word_t addr)
```

AST · строки 239–248

```
241 Объявляет — int i;
242 Цикл — for (i = 0; i < NLGA; i++)
244   Если (addr == last_good_addr[i])
245     Возвращает 1
247 Возвращает 0
```

<a id="sym-1608494"></a>

## cache_valid_mem

Source/ThirdParty/Android/libunwind/libunwind/src/riscv/Ginit.c, строка 251 · function

```
void cache_valid_mem(unw_word_t addr)
```

AST · строки 251–267

```
253 Объявляет — int i, victim;
254 Записывает в victim значение lga_victim
255 Цикл — for (i = 0; i < NLGA; i++)
256   Если (last_good_addr[victim] == 0)
257     Записывает в last_good_addr[victim] значение addr
258     Завершает вызов без значения
260   Записывает в victim значение (victim + 1) % NLGA
264 Записывает в last_good_addr[victim] значение addr
265 Записывает в victim значение (victim + 1) % NLGA
266 Записывает в lga_victim значение victim
```

<a id="sym-1608495"></a>

## is_cached_valid_mem

Source/ThirdParty/Android/libunwind/libunwind/src/riscv/Ginit.c, строка 275 · function

```
int is_cached_valid_mem(unw_word_t addr)
```

AST · строки 275–284

```
277 Объявляет — int i;
278 Цикл — for (i = 0; i < NLGA; i++)
280   Если (addr == atomic_load(&last_good_addr[i]))
281     Возвращает 1
283 Возвращает 0
```

<a id="sym-1608496"></a>

## cache_valid_mem

Source/ThirdParty/Android/libunwind/libunwind/src/riscv/Ginit.c, строка 287 · function

```
void cache_valid_mem(unw_word_t addr)
```

AST · строки 287–303

```
289 Объявляет — int i, victim;
290 Записывает в victim значение atomic_load(&lga_victim)
291 Объявляет — unw_word_t zero = 0;
292 Цикл — for (i = 0; i < NLGA; i++)
293   Если (atomic_compare_exchange_strong(&last_good_addr[victim], &zero, addr))
294     Завершает вызов без значения
296   Записывает в victim значение (victim + 1) % NLGA
300 Вызывает atomic_store(&last_good_addr[victim], addr)
301 Записывает в victim значение (victim + 1) % NLGA
302 Вызывает atomic_store(&lga_victim, victim)
```

<a id="sym-1608497"></a>

## validate_mem

Source/ThirdParty/Android/libunwind/libunwind/src/riscv/Ginit.c, строка 307 · function

```
int validate_mem(unw_word_t addr)
```

AST · строки 307–324

```
309 Объявляет — size_t len = unw_page_size;
310 Записывает в addr значение uwn_page_start(addr)
312 Если (addr == 0)
313   Возвращает -1
315 Если (is_cached_valid_mem(addr))
316   Возвращает 0
318 Если (mem_validate_func ((void *) addr, len) == -1)
319   Возвращает -1
321 Вызывает cache_valid_mem(addr)
323 Возвращает 0
```

<a id="sym-1608498"></a>

## access_mem

Source/ThirdParty/Android/libunwind/libunwind/src/riscv/Ginit.c, строка 327 · function

```
int access_mem(unw_addr_space_t as,unw_word_t addr,unw_word_t * val,int write,void * arg)
```

AST · строки 327–349

```
330 Если (write)
332   Вызывает Debug (16, "mem[%p] <- %lx\n", addr, *val)
333   Записывает в *(unw_word_t *) (intptr_t) addr значение *val
335 Иначе
338   Объявляет — const struct cursor *c = (const struct cursor *)arg;
340   Если (likely (c != NULL) && unlikely (c->validate) && unlikely (validate_mem (addr)))
342     Вызывает Debug (16, "mem[%016lx] -> invalid\n", addr)
343     Возвращает -1
345   Записывает в *val значение *(unw_word_t *) addr
346   Вызывает Debug (16, "mem[%lx] -> %lx\n", addr, *val)
348 Возвращает 0
```

<a id="sym-1608499"></a>

## access_reg

Source/ThirdParty/Android/libunwind/libunwind/src/riscv/Ginit.c, строка 352 · function

```
int access_reg(unw_addr_space_t as,unw_regnum_t reg,unw_word_t * val,int write,void * arg)
```

AST · строки 352–380

```
355 Объявляет — unw_word_t *addr;
356 Объявляет — unw_tdep_context_t *uc = ((struct cursor *)arg)->uc;
358 Если (unw_is_fpreg (reg))
359   Переходит к метке — goto badreg;
361 Вызывает Debug (16, "reg = %s\n", unw_regname (reg))
362 Если (!(addr = uc_addr (uc, reg)))
363   Переходит к метке — goto badreg;
365 Если (write)
367   Записывает в *addr значение *val
368   Вызывает Debug (12, "%s <- %lx\n", unw_regname (reg), *val)
370 Иначе
372   Записывает в *val значение *(unw_word_t *) addr
373   Вызывает Debug (12, "%s -> %lx\n", unw_regname (reg), *val)
375 Возвращает 0
377 Операция — badreg: Debug (1, "bad register number %u\n", reg);
379 Возвращает -UNW_EBADREG
```

<a id="sym-1608500"></a>

## access_fpreg

Source/ThirdParty/Android/libunwind/libunwind/src/riscv/Ginit.c, строка 383 · function

```
int access_fpreg(unw_addr_space_t as,unw_regnum_t reg,unw_fpreg_t * fpval,int write,void * arg)
```

AST · строки 383–413

```
386 Объявляет — struct cursor *c = (struct cursor *)arg;
388 Объявляет — unw_fpreg_t *addr;
389 Объявляет — unw_context_t *uc = c->uc;
391 Если (!unw_is_fpreg (reg))
392   Переходит к метке — goto badreg;
394 Вызывает Debug (16, "reg = %s\n", unw_regname (reg))
395 Если (!(addr = uc_addr (uc, reg)))
396   Переходит к метке — goto badreg;
398 Если (write)
400   Записывает в *addr значение *fpval
401   Вызывает Debug (12, "%s <- %lx\n", unw_regname (reg), *fpval)
403 Иначе
405   Записывает в *fpval значение *(unw_word_t *) addr
406   Вызывает Debug (12, "%s -> %lx\n", unw_regname (reg), *fpval)
408 Возвращает 0
410 Операция — badreg: Debug (1, "bad register number %u\n", reg);
412 Возвращает -UNW_EBADREG
```

<a id="sym-1608501"></a>

## get_static_proc_name

Source/ThirdParty/Android/libunwind/libunwind/src/riscv/Ginit.c, строка 416 · function

```
int get_static_proc_name(unw_addr_space_t as,unw_word_t ip,char * buf,size_t buf_len,unw_word_t * offp,void * arg)
```

AST · строки 416–421

```
420 Возвращает elf_w (get_proc_name) (as, getpid (), ip, buf, buf_len, offp)
```

<a id="sym-1608502"></a>

## riscv_local_addr_space_init

Source/ThirdParty/Android/libunwind/libunwind/src/riscv/Ginit.c, строка 424 · function

```
HIDDEN void riscv_local_addr_space_init(void)
```

AST · строки 424–440

```
426 Вызывает memset (&local_addr_space, 0, sizeof (local_addr_space))
428 Записывает в local_addr_space.caching_policy значение UNWI_DEFAULT_CACHING_POLICY
429 Записывает в local_addr_space.addr_size значение sizeof (void *)
430 Записывает в local_addr_space.acc.find_proc_info значение dwarf_find_proc_info
431 Записывает в local_addr_space.acc.put_unwind_info значение put_unwind_info
432 Записывает в local_addr_space.acc.get_dyn_info_list_addr значение get_dyn_info_list_addr
433 Записывает в local_addr_space.acc.access_mem значение access_mem
434 Записывает в local_addr_space.acc.access_reg значение access_reg
435 Записывает в local_addr_space.acc.access_fpreg значение access_fpreg
436 Записывает в local_addr_space.acc.resume значение riscv_local_resume
437 Записывает в local_addr_space.acc.get_proc_name значение get_static_proc_name
438 Записывает в local_addr_space.big_endian значение target_is_big_endian()
439 Вызывает unw_flush_cache (&local_addr_space, 0, 0)
```

<a id="sym-1608503"></a>

## unw_init_local

Source/ThirdParty/Android/libunwind/libunwind/src/riscv/Ginit_local.c, строка 33 · function

```
int unw_init_local(unw_cursor_t * cursor,ucontext_t * uc)
```

AST · строки 33–36

```
35 Возвращает -UNW_EINVAL
```

<a id="sym-1608504"></a>

## unw_init_local_common

Source/ThirdParty/Android/libunwind/libunwind/src/riscv/Ginit_local.c, строка 41 · function

```
int unw_init_local_common(unw_cursor_t * cursor,ucontext_t * uc,unsigned use_prev_instr)
```

AST · строки 41–56

```
43 Объявляет — struct cursor *c = (struct cursor *) cursor;
45 Если (!atomic_load(&tdep_init_done))
46   Вызывает tdep_init ()
48 Вызывает Debug (1, "(cursor=%p)\n", c)
50 Записывает в c->dwarf.as значение unw_local_addr_space
51 Записывает в c->dwarf.as_arg значение cursor
52 Записывает в c->uc значение uc
53 Записывает в c->validate значение 1
55 Возвращает common_init (c, use_prev_instr)
```

<a id="sym-1608505"></a>

## unw_init_local

Source/ThirdParty/Android/libunwind/libunwind/src/riscv/Ginit_local.c, строка 59 · function

```
int unw_init_local(unw_cursor_t * cursor,unw_context_t * uc)
```

Возвращает результат unw_init_local_common с аргументами cursor, uc, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–62

```
61 Возвращает unw_init_local_common(cursor, uc, 1)
```

<a id="sym-1608506"></a>

## unw_init_local2

Source/ThirdParty/Android/libunwind/libunwind/src/riscv/Ginit_local.c, строка 65 · function

```
int unw_init_local2(unw_cursor_t * cursor,unw_context_t * uc,int flag)
```

AST · строки 65–79

```
67 Если (!flag)
69   Возвращает unw_init_local_common(cursor, uc, 1)
71 Иначе
71   Если (flag == UNW_INIT_SIGNAL_FRAME)
73     Возвращает unw_init_local_common(cursor, uc, 0)
75   Иначе
77     Возвращает -UNW_EINVAL
```

<a id="sym-1608507"></a>

## unw_init_remote

Source/ThirdParty/Android/libunwind/libunwind/src/riscv/Ginit_remote.c, строка 29 · function

```
int unw_init_remote(unw_cursor_t * cursor,unw_addr_space_t as,void * as_arg)
```

AST · строки 29–55

```
31 Ветка препроцессора — #ifdef UNW_LOCAL_ONLY
32   Возвращает -UNW_EINVAL
33   Ветка препроцессора — #else /* !UNW_LOCAL_ONLY */
34     Объявляет — struct cursor *c = (struct cursor *) cursor;
36     Если (!atomic_load(&tdep_init_done))
37       Вызывает tdep_init ()
39     Вызывает Debug (1, "(cursor=%p)\n", c)
41     Записывает в c->dwarf.as значение as
42     Если (as == unw_local_addr_space)
44       Записывает в c->dwarf.as_arg значение c
45       Записывает в c->uc значение as_arg
47     Иначе
49       Записывает в c->dwarf.as_arg значение as_arg
50       Записывает в c->uc значение 0
53     Возвращает common_init (c, 0)
```

<a id="sym-1608508"></a>

## unw_is_signal_frame

Source/ThirdParty/Android/libunwind/libunwind/src/riscv/Gis_signal_frame.c, строка 44 · function

```
int unw_is_signal_frame(unw_cursor_t * cursor)
```

AST · строки 44–79

```
46 Ветка препроцессора — #ifdef __linux__
47   Объявляет — struct cursor *c = (struct cursor*) cursor;
48   Объявляет — unw_word_t i0, i1, ip;
49   Объявляет — unw_addr_space_t as;
50   Объявляет — unw_accessors_t *a;
51   Объявляет — void *arg;
52   Объявляет — int ret;
54   Записывает в as значение c->dwarf.as
55   Записывает в a значение unw_get_accessors_int (as)
56   Записывает в arg значение c->dwarf.as_arg
58   Записывает в ip значение c->dwarf.ip
60   Если (!ip || !a->access_mem || (ip & (sizeof(unw_word_t) - 1)))
61     Возвращает 0
63   Если ((ret = (*a->access_mem) (as, ip, &i0, 0, arg)) < 0)
64     Возвращает ret
66   Если ((ret = (*a->access_mem) (as, ip + 4, &i1, 0, arg)) < 0)
67     Возвращает ret
69   Если ((i0 & 0xffffffff) == SIGRETURN_I0 && (i1 & 0xffffffff) == SIGRETURN_I1)
71     Вызывает Debug (8, "cursor at signal frame\n")
72     Возвращает 1
75   Возвращает 0
76   Ветка препроцессора — #else
77     Возвращает -UNW_ENOINFO
```

<a id="sym-1608509"></a>

## unw_reg_states_iterate

Source/ThirdParty/Android/libunwind/libunwind/src/riscv/Greg_states_iterate.c, строка 30 · function

```
int unw_reg_states_iterate(unw_cursor_t * cursor,unw_reg_states_callback cb,void * token)
```

AST · строки 30–36

```
33 Объявляет — struct cursor *c = (struct cursor *) cursor;
35 Возвращает dwarf_reg_states_iterate (&c->dwarf, cb, token)
```

<a id="sym-1608510"></a>

## tdep_access_reg

Source/ThirdParty/Android/libunwind/libunwind/src/riscv/Gregs.c, строка 29 · function

```
HIDDEN int tdep_access_reg(struct cursor * c,unw_regnum_t reg,unw_word_t * valp,int write)
```

AST · строки 29–74

```
32 Объявляет — dwarf_loc_t loc;
34 Если (reg >= UNW_RISCV_F0 && reg <= UNW_RISCV_F31)
35   Возвращает -UNW_EBADREG
37 Выбор ветви — switch (reg)
39   Ветка UNW_RISCV_X0
40     Если (write)
41       Возвращает -UNW_EREADONLYREG
42     Записывает в *valp значение 0
43     Возвращает 0
44   Ветка UNW_TDEP_IP
45     Если (write)
47       Вызывает Debug (16, "pc is now 0x%lx\n", *valp)
48       Записывает в c->dwarf.ip значение *valp
52     Записывает в loc значение c->dwarf.loc[0]
55     Выходит из ближайшего цикла или switch — break;
56   Ветка UNW_TDEP_SP
57     Если (write)
58       Возвращает -UNW_EREADONLYREG
59     Записывает в *valp значение c->dwarf.cfa
60     Возвращает 0
61   Ветка default
62     Записывает в loc значение c->dwarf.loc[reg]
63     Выходит из ближайшего цикла или switch — break;
66 Если (write)
68   Возвращает dwarf_put (&c->dwarf, loc, *valp)
70 Иначе
72   Возвращает dwarf_get (&c->dwarf, loc, valp)
```

<a id="sym-1608511"></a>

## tdep_access_fpreg

Source/ThirdParty/Android/libunwind/libunwind/src/riscv/Gregs.c, строка 77 · function

```
HIDDEN int tdep_access_fpreg(struct cursor * c,unw_regnum_t reg,unw_fpreg_t * valp,int write)
```

AST · строки 77–95

```
80 Объявляет — dwarf_loc_t loc;
82 Если (reg < UNW_RISCV_F0 || reg > UNW_RISCV_F31)
83   Возвращает -UNW_EBADREG
85 Записывает в loc значение c->dwarf.loc[reg]
87 Если (write)
89   Возвращает dwarf_putfp (&c->dwarf, loc, *valp)
91 Иначе
93   Возвращает dwarf_getfp (&c->dwarf, loc, valp)
```

<a id="sym-1608512"></a>

## riscv_local_resume

Source/ThirdParty/Android/libunwind/libunwind/src/riscv/Gresume.c, строка 33 · function

```
HIDDEN int riscv_local_resume(unw_addr_space_t as,unw_cursor_t * cursor,void * arg)
```

AST · строки 33–76

```
35 Ветка препроцессора — #ifdef __linux__
36   Объявляет — struct cursor *c = (struct cursor *) cursor;
37   Объявляет — ucontext_t *uc = c->uc;
39   Объявляет — unw_word_t *mcontext = (unw_word_t*) &uc->uc_mcontext;
40   Записывает в mcontext[0] значение c->dwarf.ip
42   Если (c->sigcontext_format == RISCV_SCF_NONE)
45     Записывает в mcontext[1] значение c->dwarf.ip
47     Вызывает Debug (8, "resuming at ip=0x%lx via setcontext()\n", c->dwarf.ip)
49     Вызывает setcontext(uc)
51   Иначе
53     Объявляет — struct sigcontext *sc = (struct sigcontext *) c->sigcontext_addr;
54     Объявляет — unw_word_t *regs = (unw_word_t*)sc;
56     Записывает в regs[0] значение c->dwarf.ip
57     Цикл — for (int i = UNW_RISCV_X1; i <= UNW_RISCV_F31; ++i)
58       Записывает в regs[i] значение mcontext[i]
61     Вызывает Debug (8, "resuming at ip=0x%lx via sigreturn() (trampoline @ 0x%lx, sp @ 0x%lx)\n", c->dwarf.ip, c->sigcontext_pc, c->sigcontext_sp)
64     Операция — __asm__ __volatile__ ( "mv sp, %0\n" "jr %1 \n" : : "r" (c->sigcontext_sp), "r" (c->sigcontext_pc) )
71   Вызывает unreachable()
72   Ветка препроцессора — #else
73     Операция — # warning Implement me
75 Возвращает -UNW_EINVAL
```

<a id="sym-1608513"></a>

## establish_machine_state

Source/ThirdParty/Android/libunwind/libunwind/src/riscv/Gresume.c, строка 81 · function

```
int establish_machine_state(struct cursor * c)
```

AST · строки 81–107

```
83 Объявляет — unw_addr_space_t as = c->dwarf.as;
84 Объявляет — void *arg = c->dwarf.as_arg;
85 Объявляет — unw_fpreg_t fpval;
86 Объявляет — unw_word_t val;
87 Объявляет — int reg;
89 Вызывает Debug (8, "copying out cursor state\n")
91 Цикл — for (reg = UNW_RISCV_X1; reg <= UNW_REG_LAST; ++reg)
93   Вызывает Debug (16, "copying %s %d\n", unw_regname (reg), reg)
94   Если (unw_is_fpreg (reg))
96     Если (tdep_access_fpreg (c, reg, &fpval, 0) >= 0)
97       Вызывает as->acc.access_fpreg (as, reg, &fpval, 1, arg)
99   Иначе
101     Если (tdep_access_reg (c, reg, &val, 0) >= 0)
102       Вызывает as->acc.access_reg (as, reg, &val, 1, arg)
106 Возвращает 0
```

<a id="sym-1608514"></a>

## unw_resume

Source/ThirdParty/Android/libunwind/libunwind/src/riscv/Gresume.c, строка 110 · function

```
int unw_resume(unw_cursor_t * cursor)
```

AST · строки 110–122

```
112 Объявляет — struct cursor *c = (struct cursor *) cursor;
113 Объявляет — int ret;
115 Вызывает Debug (1, "(cursor=%p)\n", c)
117 Если ((ret = establish_machine_state (c)) < 0)
118   Возвращает ret
120 Возвращает (*c->dwarf.as->acc.resume) (c->dwarf.as, (unw_cursor_t *)c, c->dwarf.as_arg)
```

<a id="sym-1608515"></a>

## riscv_handle_signal_frame

Source/ThirdParty/Android/libunwind/libunwind/src/riscv/Gstep.c, строка 30 · function

```
int riscv_handle_signal_frame(unw_cursor_t * cursor)
```

AST · строки 30–78

```
32 Объявляет — int ret, i;
33 Объявляет — struct cursor *c = (struct cursor *) cursor;
34 Объявляет — unw_word_t sp, sp_addr = c->dwarf.cfa;
35 Объявляет — struct dwarf_loc sp_loc = DWARF_LOC (sp_addr, 0);
37 Если ((ret = dwarf_get (&c->dwarf, sp_loc, &sp)) < 0)
38   Возвращает -UNW_EUNSPEC
40 Если (!unw_is_signal_frame (cursor))
41   Возвращает -UNW_EUNSPEC
43 Ветка препроцессора — #ifdef __linux__
47   Записывает в c->sigcontext_format значение RISCV_SCF_LINUX_RT_SIGFRAME
48   Записывает в c->sigcontext_addr значение sp_addr + sizeof (siginfo_t) + UC_MCONTEXT_REGS_OFF
49   Записывает в c->sigcontext_sp значение sp_addr
50   Записывает в c->sigcontext_pc значение c->dwarf.ip
51   Ветка препроцессора — #else
53     Возвращает -UNW_EUNSPEC
56 Цикл — for (i = 0; i < DWARF_NUM_PRESERVED_REGS; ++i)
57   Записывает в c->dwarf.loc[i] значение DWARF_NULL_LOC
63 Операция — #define SC_REG_OFFSET(X) (8 * X)
66 Записывает в c->dwarf.loc[UNW_TDEP_IP] значение DWARF_LOC (c->sigcontext_addr + SC_REG_OFFSET(UNW_RISCV_X0), 0)
68 Цикл — for (i = UNW_RISCV_X1; i <= UNW_RISCV_F31; i++)
70   Записывает в c->dwarf.loc[i] значение DWARF_LOC (c->sigcontext_addr + SC_REG_OFFSET(i), 0)
74 Вызывает dwarf_get (&c->dwarf, c->dwarf.loc[UNW_TDEP_SP], &c->dwarf.cfa)
75 Вызывает dwarf_get (&c->dwarf, c->dwarf.loc[UNW_TDEP_IP], &c->dwarf.ip)
77 Возвращает 1
```

<a id="sym-1608516"></a>

## unw_step

Source/ThirdParty/Android/libunwind/libunwind/src/riscv/Gstep.c, строка 81 · function

```
int unw_step(unw_cursor_t * cursor)
```

AST · строки 81–133

```
83 Объявляет — struct cursor *c = (struct cursor *) cursor;
84 Объявляет — int validate = c->validate;
85 Объявляет — int ret;
87 Вызывает Debug (1, "(cursor=%p, ip=0x%016lx, sp=0x%016lx)\n", c, c->dwarf.ip, c->dwarf.cfa)
91 Записывает в c->validate значение 1
94 Если (unw_is_signal_frame (cursor) > 0)
95   Возвращает riscv_handle_signal_frame (cursor)
98 Записывает в c->validate значение validate
101 Записывает в ret значение dwarf_step (&c->dwarf)
103 Если (unlikely (ret == -UNW_ESTOPUNWIND))
104   Возвращает ret
107 Если (unlikely (ret < 0))
109   Вызывает Debug (1, "DWARF unwinding failed (cursor=%p, ip=0x%016lx, sp=0x%016lx)\n", c, c->dwarf.ip, c->dwarf.cfa)
112   Записывает в c->dwarf.loc[UNW_RISCV_PC] значение c->dwarf.loc[UNW_RISCV_X1]
113   Записывает в c->dwarf.loc[UNW_RISCV_X1] значение DWARF_NULL_LOC
114   Если (!DWARF_IS_NULL_LOC (c->dwarf.loc[UNW_RISCV_PC]))
116     Записывает в ret значение dwarf_get (&c->dwarf, c->dwarf.loc[UNW_RISCV_PC], &c->dwarf.ip)
117     Если (ret < 0)
119       Вызывает Debug (2, "Failed to get PC from return address: %d\n", ret)
120       Возвращает ret
123     Вызывает Debug (2, "ra= 0x%016lx\n", c->dwarf.ip)
124     Записывает в ret значение 1
126   Иначе
128     Записывает в c->dwarf.ip значение 0
132 Возвращает (c->dwarf.ip == 0) ? 0 : 1
```

<a id="sym-1608517"></a>

## unw_is_fpreg

Source/ThirdParty/Android/libunwind/libunwind/src/riscv/is_fpreg.c, строка 28 · function

```
int unw_is_fpreg(int regnum)
```

AST · строки 28–31

```
30 Возвращает (regnum >= UNW_RISCV_F0 && regnum <= UNW_RISCV_F31)
```

<a id="sym-1608518"></a>

## unw_regname

Source/ThirdParty/Android/libunwind/libunwind/src/riscv/regname.c, строка 53 · function

```
const char * unw_regname(unw_regnum_t reg)
```

AST · строки 53–59

```
55 Если (reg < (unw_regnum_t) ARRAY_SIZE (regname))
56   Возвращает regname[reg]
57 Иначе
58   Возвращает "???"
```

<a id="sym-1608519"></a>

## unw_apply_reg_state

Source/ThirdParty/Android/libunwind/libunwind/src/s390x/Gapply_reg_state.c, строка 31 · function

```
int unw_apply_reg_state(unw_cursor_t * cursor,void * reg_states_data)
```

AST · строки 31–37

```
34 Объявляет — struct cursor *c = (struct cursor *) cursor;
36 Возвращает dwarf_apply_reg_state (&c->dwarf, (dwarf_reg_state_t *)reg_states_data)
```

<a id="sym-1608520"></a>

## unw_create_addr_space

Source/ThirdParty/Android/libunwind/libunwind/src/s390x/Gcreate_addr_space.c, строка 35 · function

```
unw_addr_space_t unw_create_addr_space(unw_accessors_t * a,int byte_order)
```

AST · строки 35–58

```
37 Ветка препроцессора — #ifdef UNW_LOCAL_ONLY
38   Возвращает NULL
39   Ветка препроцессора — #else
40     Объявляет — unw_addr_space_t as;
45     Если (byte_order != 0 && byte_order != UNW_BIG_ENDIAN)
46       Возвращает NULL
48     Записывает в as значение malloc (sizeof (*as))
49     Если (!as)
50       Возвращает NULL
52     Вызывает memset (as, 0, sizeof (*as))
54     Записывает в as->acc значение *a
56     Возвращает as
```

<a id="sym-1608521"></a>

## unw_get_proc_info

Source/ThirdParty/Android/libunwind/libunwind/src/s390x/Gget_proc_info.c, строка 31 · function

```
int unw_get_proc_info(unw_cursor_t * cursor,unw_proc_info_t * pi)
```

AST · строки 31–48

```
33 Объявляет — struct cursor *c = (struct cursor *) cursor;
35 Если (dwarf_make_proc_info (&c->dwarf) < 0)
41   Вызывает memset (pi, 0, sizeof (*pi))
42   Записывает в pi->start_ip значение c->dwarf.ip
43   Записывает в pi->end_ip значение c->dwarf.ip + 1
44   Возвращает 0
46 Записывает в *pi значение c->dwarf.pi
47 Возвращает 0
```

<a id="sym-1608522"></a>

## unw_get_save_loc

Source/ThirdParty/Android/libunwind/libunwind/src/s390x/Gget_save_loc.c, строка 32 · function

```
int unw_get_save_loc(unw_cursor_t * cursor,int reg,unw_save_loc_t * sloc)
```

AST с фрагментами · строки 32–86

```
34 Объявляет — struct cursor *c = (struct cursor *) cursor;
35 Объявляет — dwarf_loc_t loc;
37 Записывает в loc значение DWARF_NULL_LOC
39 Выбор ветви — switch (reg)
41   Ветка UNW_S390X_R6
42   Ветка UNW_S390X_R7
43   Ветка UNW_S390X_R8
44   Ветка UNW_S390X_R9
45   Ветка UNW_S390X_R10
46   Ветка UNW_S390X_R11
47   Ветка UNW_S390X_R12
48   Ветка UNW_S390X_R13
49   Ветка UNW_S390X_R15
50   Ветка UNW_S390X_F8
51   Ветка UNW_S390X_F9
52   Ветка UNW_S390X_F10
53   Ветка UNW_S390X_F11
54   Ветка UNW_S390X_F12
55   Ветка UNW_S390X_F13
56   Ветка UNW_S390X_F14
57   Ветка UNW_S390X_F15
58     Записывает в loc значение c->dwarf.loc[reg]
59     Выходит из ближайшего цикла или switch — break;
61   Ветка default
62     Выходит из ближайшего цикла или switch — break;
65 Вызывает memset (sloc, 0, sizeof (*sloc))
67 Если (DWARF_IS_NULL_LOC (loc))
69   Записывает в sloc->type значение UNW_SLT_NONE
70   Возвращает 0
73 Ветка препроцессора — #if !defined(UNW_LOCAL_ONLY)
74   Если (DWARF_IS_REG_LOC (loc))
76     Записывает в sloc->type значение UNW_SLT_REG
77     Записывает в sloc->u.regnum значение DWARF_GET_LOC (loc)
79   Фрагмент с неоднозначным синтаксисом — else
82 Записывает в sloc->type значение UNW_SLT_MEMORY
83 Записывает в sloc->u.addr значение DWARF_GET_LOC (loc)
85 Возвращает 0
```

<a id="sym-1608523"></a>

## define_lock

Source/ThirdParty/Android/libunwind/libunwind/src/s390x/Gglobal.c, строка 33 · prototype

```
HIDDEN define_lock(s390x_lock)
```

Реализация для этой записи пока не установлена.

<a id="sym-1608524"></a>

## tdep_init

Source/ThirdParty/Android/libunwind/libunwind/src/s390x/Gglobal.c, строка 76 · function

```
HIDDEN void tdep_init(void)
```

AST · строки 76–101

```
78 Объявляет — intrmask_t saved_mask;
80 Вызывает sigfillset (&unwi_full_mask)
82 Вызывает lock_acquire (&s390x_lock, saved_mask)
84 Если (atomic_load(&tdep_init_done))
86   Переходит к метке — goto out;
88 Вызывает mi_init ()
90 Вызывает dwarf_init ()
92 Ветка препроцессора — #ifndef UNW_REMOTE_ONLY
93   Вызывает tdep_init_mem_validate ()
95   Вызывает s390x_local_addr_space_init ()
97 Вызывает atomic_store(&tdep_init_done, 1)
99 Операция — out: lock_release (&s390x_lock, saved_mask);
```

<a id="sym-1608525"></a>

## uc_addr

Source/ThirdParty/Android/libunwind/libunwind/src/s390x/Ginit.c, строка 55 · function

```
void * uc_addr(ucontext_t * uc,int reg)
```

AST · строки 55–65

```
57 Если (reg >= UNW_S390X_R0 && reg <= UNW_S390X_R15)
58   Возвращает &uc->uc_mcontext.gregs[reg - UNW_S390X_R0]
59 Если (reg >= UNW_S390X_F0 && reg <= UNW_S390X_F15)
60   Возвращает &uc->uc_mcontext.fpregs.fprs[reg - UNW_S390X_F0]
61 Если (reg == UNW_S390X_IP)
62   Возвращает &uc->uc_mcontext.psw.addr
64 Возвращает NULL
```

<a id="sym-1608526"></a>

## tdep_uc_addr

Source/ThirdParty/Android/libunwind/libunwind/src/s390x/Ginit.c, строка 70 · function

```
HIDDEN void * tdep_uc_addr(ucontext_t * uc,int reg)
```

AST · строки 70–73

```
72 Возвращает uc_addr (uc, reg)
```

<a id="sym-1608527"></a>

## put_unwind_info

Source/ThirdParty/Android/libunwind/libunwind/src/s390x/Ginit.c, строка 78 · function

```
void put_unwind_info(unw_addr_space_t as,unw_proc_info_t * proc_info,void * arg)
```

AST · строки 78–81

```
79 Пустое тело функции.
```

<a id="sym-1608528"></a>

## get_dyn_info_list_addr

Source/ThirdParty/Android/libunwind/libunwind/src/s390x/Ginit.c, строка 84 · function

```
int get_dyn_info_list_addr(unw_addr_space_t as,unw_word_t * dyn_info_list_addr,void * arg)
```

AST · строки 84–95

```
87 Ветка препроцессора — #ifndef UNW_LOCAL_ONLY
88   Операция — # pragma weak _U_dyn_info_list_addr
89   Если (!_U_dyn_info_list_addr)
90     Возвращает -UNW_ENOINFO
93 Записывает в *dyn_info_list_addr значение _U_dyn_info_list_addr ()
94 Возвращает 0
```

<a id="sym-1608529"></a>

## open_pipe

Source/ThirdParty/Android/libunwind/libunwind/src/s390x/Ginit.c, строка 100 · function

```
void open_pipe(void)
```

AST · строки 100–107

```
103 Вызывает close (mem_validate_pipe[0])
104 Вызывает close (mem_validate_pipe[1])
106 Вызывает pipe2 (mem_validate_pipe, O_CLOEXEC | O_NONBLOCK)
```

<a id="sym-1608530"></a>

## write_validate

Source/ThirdParty/Android/libunwind/libunwind/src/s390x/Ginit.c, строка 111 · function

```
ALWAYS_INLINE int write_validate(void * addr)
```

AST · строки 111–138

```
113 Объявляет — int ret = -1;
114 Объявляет — ssize_t bytes = 0;
116 Тело цикла — do
118   Объявляет — char buf;
119   Записывает в bytes значение read (mem_validate_pipe[0], &buf, 1)
116 Условие продолжения — ( errno == EINTR )
123 Объявляет — int valid_read = (bytes > 0 || errno == EAGAIN || errno == EWOULDBLOCK);
124 Если (!valid_read)
127   Вызывает open_pipe ()
130 Тело цикла — do
133   Записывает в ret значение syscall (SYS_write, mem_validate_pipe[1], addr, 1)
130 Условие продолжения — ( errno == EINTR )
137 Возвращает ret
```

<a id="sym-1608531"></a>

## msync_validate

Source/ThirdParty/Android/libunwind/libunwind/src/s390x/Ginit.c, строка 141 · function

```
int msync_validate(void * addr,size_t len)
```

AST · строки 141–149

```
143 Если (msync (addr, len, MS_ASYNC) != 0)
145   Возвращает -1
148 Возвращает write_validate (addr)
```

<a id="sym-1608532"></a>

## mincore_validate

Source/ThirdParty/Android/libunwind/libunwind/src/s390x/Ginit.c, строка 152 · function

```
int mincore_validate(void * addr,size_t len)
```

AST · строки 152–170

```
154 Объявляет — unsigned char mvec[2];
155 Объявляет — size_t i;
159 Если (mincore (addr, len, mvec) != 0)
161   Возвращает -1
164 Цикл — for (i = 0; i < (len + unw_page_size - 1) / unw_page_size; i++)
166   Если (!(mvec[i] & 1))
166     Возвращает -1
169 Возвращает write_validate (addr)
```

<a id="sym-1608533"></a>

## tdep_init_mem_validate

Source/ThirdParty/Android/libunwind/libunwind/src/s390x/Ginit.c, строка 178 · function

```
HIDDEN void tdep_init_mem_validate(void)
```

AST с фрагментами · строки 178–203

```
180 Вызывает open_pipe ()
182 Ветка препроцессора — #ifdef HAVE_MINCORE
183   Объявляет — unsigned char present = 1;
184   Объявляет — size_t len = unw_page_size;
185   Объявляет — unw_word_t addr = uwn_page_start((unw_word_t)&present);
186   Объявляет — unsigned char mvec[1];
187   Объявляет — int ret;
188   Цикл с условием — while ((ret = mincore((void *)addr, len, mvec)) == -1 && errno == EAGAIN)
192   Если (ret == 0 && (mvec[0] & 1))
194     Вызывает Debug(1, "using mincore to validate memory\n")
195     Записывает в mem_validate_func значение mincore_validate
197   Фрагмент с неоднозначным синтаксисом — else
200 Вызывает Debug(1, "using msync to validate memory\n")
201 Записывает в mem_validate_func значение msync_validate
```

<a id="sym-1608534"></a>

## validate_mem

Source/ThirdParty/Android/libunwind/libunwind/src/s390x/Ginit.c, строка 211 · function

```
int validate_mem(unw_word_t addr)
```

AST · строки 211–244

```
213 Объявляет — int i, victim;
214 Объявляет — size_t len = unw_page_size;
215 Записывает в addr значение uwn_page_start(addr)
217 Если (addr == 0)
218   Возвращает -1
220 Цикл — for (i = 0; i < NLGA; i++)
222   Если (last_good_addr[i] && (addr == last_good_addr[i]))
223     Возвращает 0
226 Если (mem_validate_func ((void *) addr, len) == -1)
227   Возвращает -1
229 Записывает в victim значение lga_victim
230 Цикл — for (i = 0; i < NLGA; i++)
231   Если (!last_good_addr[victim])
232     Записывает в last_good_addr[victim++] значение addr
233     Возвращает 0
235   Записывает в victim значение (victim + 1) % NLGA
239 Записывает в last_good_addr[victim] значение addr
240 Записывает в victim значение (victim + 1) % NLGA
241 Записывает в lga_victim значение victim
243 Возвращает 0
```

<a id="sym-1608535"></a>

## access_mem

Source/ThirdParty/Android/libunwind/libunwind/src/s390x/Ginit.c, строка 247 · function

```
int access_mem(unw_addr_space_t as,unw_word_t addr,unw_word_t * val,int write,void * arg)
```

AST · строки 247–268

```
250 Если (unlikely (write))
252   Вызывает Debug (16, "mem[%016lx] <- %lx\n", addr, *val)
253   Записывает в *(unw_word_t *) addr значение *val
255 Иначе
258   Объявляет — const struct cursor *c = (const struct cursor *)arg;
259   Если (likely (c != NULL) && unlikely (c->validate) && unlikely (validate_mem (addr)))
261     Вызывает Debug (16, "mem[%016lx] -> invalid\n", addr)
262     Возвращает -1
264   Записывает в *val значение *(unw_word_t *) addr
265   Вызывает Debug (16, "mem[%016lx] -> %lx\n", addr, *val)
267 Возвращает 0
```

<a id="sym-1608536"></a>

## access_reg

Source/ThirdParty/Android/libunwind/libunwind/src/s390x/Ginit.c, строка 271 · function

```
int access_reg(unw_addr_space_t as,unw_regnum_t reg,unw_word_t * val,int write,void * arg)
```

AST · строки 271–298

```
274 Объявляет — unw_word_t *addr;
275 Объявляет — ucontext_t *uc = ((struct cursor *)arg)->uc;
277 Если (unw_is_fpreg (reg))
278   Переходит к метке — goto badreg;
280 Если (!(addr = uc_addr (uc, reg)))
281   Переходит к метке — goto badreg;
283 Если (write)
285   Записывает в *(unw_word_t *) addr значение *val
286   Вызывает Debug (12, "%s <- 0x%016lx\n", unw_regname (reg), *val)
288 Иначе
290   Записывает в *val значение *(unw_word_t *) addr
291   Вызывает Debug (12, "%s -> 0x%016lx\n", unw_regname (reg), *val)
293 Возвращает 0
295 Операция — badreg: Debug (1, "bad register number %u\n", reg);
297 Возвращает -UNW_EBADREG
```

<a id="sym-1608537"></a>

## access_fpreg

Source/ThirdParty/Android/libunwind/libunwind/src/s390x/Ginit.c, строка 301 · function

```
int access_fpreg(unw_addr_space_t as,unw_regnum_t reg,unw_fpreg_t * val,int write,void * arg)
```

AST · строки 301–331

```
304 Объявляет — ucontext_t *uc = ((struct cursor *)arg)->uc;
305 Объявляет — unw_fpreg_t *addr;
307 Если (!unw_is_fpreg (reg))
308   Переходит к метке — goto badreg;
310 Если (!(addr = uc_addr (uc, reg)))
311   Переходит к метке — goto badreg;
313 Если (write)
315   Вызывает Debug (12, "%s <- %08lx.%08lx.%08lx\n", unw_regname (reg), ((long *)val)[0], ((long *)val)[1], ((long *)val)[2])
317   Записывает в *(unw_fpreg_t *) addr значение *val
319 Иначе
321   Записывает в *val значение *(unw_fpreg_t *) addr
322   Вызывает Debug (12, "%s -> %08lx.%08lx.%08lx\n", unw_regname (reg), ((long *)val)[0], ((long *)val)[1], ((long *)val)[2])
325 Возвращает 0
327 Операция — badreg: Debug (1, "bad register number %u\n", reg);
330 Возвращает -UNW_EBADREG
```

<a id="sym-1608538"></a>

## get_static_proc_name

Source/ThirdParty/Android/libunwind/libunwind/src/s390x/Ginit.c, строка 334 · function

```
int get_static_proc_name(unw_addr_space_t as,unw_word_t ip,char * buf,size_t buf_len,unw_word_t * offp,void * arg)
```

AST · строки 334–339

```
338 Возвращает _Uelf64_get_proc_name (as, getpid (), ip, buf, buf_len, offp)
```

<a id="sym-1608539"></a>

## s390x_local_addr_space_init

Source/ThirdParty/Android/libunwind/libunwind/src/s390x/Ginit.c, строка 342 · function

```
HIDDEN void s390x_local_addr_space_init(void)
```

AST · строки 342–358

```
344 Вызывает memset (&local_addr_space, 0, sizeof (local_addr_space))
345 Записывает в local_addr_space.caching_policy значение UNW_CACHE_GLOBAL
346 Записывает в local_addr_space.acc.find_proc_info значение dwarf_find_proc_info
347 Записывает в local_addr_space.acc.put_unwind_info значение put_unwind_info
348 Записывает в local_addr_space.acc.get_dyn_info_list_addr значение get_dyn_info_list_addr
349 Записывает в local_addr_space.acc.access_mem значение access_mem
350 Записывает в local_addr_space.acc.access_reg значение access_reg
351 Записывает в local_addr_space.acc.access_fpreg значение access_fpreg
352 Записывает в local_addr_space.acc.resume значение s390x_local_resume
353 Записывает в local_addr_space.acc.get_proc_name значение get_static_proc_name
354 Вызывает unw_flush_cache (&local_addr_space, 0, 0)
356 Вызывает memset (last_good_addr, 0, sizeof (unw_word_t) * NLGA)
357 Записывает в lga_victim значение 0
```

<a id="sym-1608540"></a>

## unw_init_local

Source/ThirdParty/Android/libunwind/libunwind/src/s390x/Ginit_local.c, строка 34 · function

```
int unw_init_local(unw_cursor_t * cursor,ucontext_t * uc)
```

AST · строки 34–37

```
36 Возвращает -UNW_EINVAL
```

<a id="sym-1608541"></a>

## unw_init_local_common

Source/ThirdParty/Android/libunwind/libunwind/src/s390x/Ginit_local.c, строка 42 · function

```
int unw_init_local_common(unw_cursor_t * cursor,ucontext_t * uc,unsigned use_prev_instr)
```

AST · строки 42–56

```
44 Объявляет — struct cursor *c = (struct cursor *) cursor;
46 Если (unlikely (!atomic_load(&tdep_init_done)))
47   Вызывает tdep_init ()
49 Вызывает Debug (1, "(cursor=%p)\n", c)
51 Записывает в c->dwarf.as значение unw_local_addr_space
52 Записывает в c->dwarf.as_arg значение c
53 Записывает в c->uc значение uc
54 Записывает в c->validate значение 0
55 Возвращает common_init (c, use_prev_instr)
```

<a id="sym-1608542"></a>

## unw_init_local

Source/ThirdParty/Android/libunwind/libunwind/src/s390x/Ginit_local.c, строка 59 · function

```
int unw_init_local(unw_cursor_t * cursor,ucontext_t * uc)
```

Возвращает результат unw_init_local_common с аргументами cursor, uc, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–62

```
61 Возвращает unw_init_local_common(cursor, uc, 1)
```

<a id="sym-1608543"></a>

## unw_init_local2

Source/ThirdParty/Android/libunwind/libunwind/src/s390x/Ginit_local.c, строка 65 · function

```
int unw_init_local2(unw_cursor_t * cursor,ucontext_t * uc,int flag)
```

AST · строки 65–79

```
67 Если (!flag)
69   Возвращает unw_init_local_common(cursor, uc, 1)
71 Иначе
71   Если (flag == UNW_INIT_SIGNAL_FRAME)
73     Возвращает unw_init_local_common(cursor, uc, 0)
75   Иначе
77     Возвращает -UNW_EINVAL
```

<a id="sym-1608544"></a>

## unw_init_remote

Source/ThirdParty/Android/libunwind/libunwind/src/s390x/Ginit_remote.c, строка 32 · function

```
int unw_init_remote(unw_cursor_t * cursor,unw_addr_space_t as,void * as_arg)
```

AST · строки 32–57

```
34 Ветка препроцессора — #ifdef UNW_LOCAL_ONLY
35   Возвращает -UNW_EINVAL
36   Ветка препроцессора — #else /* !UNW_LOCAL_ONLY */
37     Объявляет — struct cursor *c = (struct cursor *) cursor;
39     Если (!atomic_load(&tdep_init_done))
40       Вызывает tdep_init ()
42     Вызывает Debug (1, "(cursor=%p)\n", c)
44     Записывает в c->dwarf.as значение as
45     Если (as == unw_local_addr_space)
47       Записывает в c->dwarf.as_arg значение c
48       Записывает в c->uc значение as_arg
50     Иначе
52       Записывает в c->dwarf.as_arg значение as_arg
53       Записывает в c->uc значение NULL
55     Возвращает common_init (c, 0)
```

<a id="sym-1608545"></a>

## unw_is_signal_frame

Source/ThirdParty/Android/libunwind/libunwind/src/s390x/Gis_signal_frame.c, строка 37 · function

```
int unw_is_signal_frame(unw_cursor_t * cursor)
```

AST · строки 37–77

```
39 Ветка препроцессора — #ifdef __linux__
40   Объявляет — struct cursor *c = (struct cursor *) cursor;
41   Объявляет — unw_word_t w0, ip;
42   Объявляет — unw_addr_space_t as;
43   Объявляет — unw_accessors_t *a;
44   Объявляет — void *arg;
45   Объявляет — int ret, shift = 48;
47   Записывает в as значение c->dwarf.as
48   Записывает в a значение unw_get_accessors (as)
49   Записывает в arg значение c->dwarf.as_arg
54   Записывает в ip значение c->dwarf.ip & ~7
55   Обновляет shift операцией -= с (c->dwarf.ip - ip) * 8
57   Записывает в ret значение (*a->access_mem) (as, ip, &w0, 0, arg)
58   Если (ret < 0)
59     Возвращает ret
62   Записывает в w0 значение (w0 >> shift) & 0xffff
65   Если (w0 == 0x0a77)
66     Возвращает 1
69   Если (w0 == 0x0aad)
70     Возвращает 2
72   Возвращает 0
74   Ветка препроцессора — #else
75     Возвращает -UNW_ENOINFO
```

<a id="sym-1608546"></a>

## unw_reg_states_iterate

Source/ThirdParty/Android/libunwind/libunwind/src/s390x/Greg_states_iterate.c, строка 31 · function

```
int unw_reg_states_iterate(unw_cursor_t * cursor,unw_reg_states_callback cb,void * token)
```

AST · строки 31–37

```
34 Объявляет — struct cursor *c = (struct cursor *) cursor;
36 Возвращает dwarf_reg_states_iterate (&c->dwarf, cb, token)
```

<a id="sym-1608547"></a>

## tdep_access_reg

Source/ThirdParty/Android/libunwind/libunwind/src/s390x/Gregs.c, строка 32 · function

```
HIDDEN int tdep_access_reg(struct cursor * c,unw_regnum_t reg,unw_word_t * valp,int write)
```

AST · строки 32–79

```
35 Объявляет — dwarf_loc_t loc = DWARF_NULL_LOC;
37 Выбор ветви — switch (reg)
39   Ветка UNW_S390X_CFA
40     Если (write)
41       Возвращает -UNW_EREADONLYREG
42     Записывает в *valp значение c->dwarf.cfa
43     Возвращает 0
45   Ветка UNW_S390X_R0
46   Ветка UNW_S390X_R1
47   Ветка UNW_S390X_R2
48   Ветка UNW_S390X_R3
49   Ветка UNW_S390X_R4
50   Ветка UNW_S390X_R5
51   Ветка UNW_S390X_R6
52   Ветка UNW_S390X_R7
53   Ветка UNW_S390X_R8
54   Ветка UNW_S390X_R9
55   Ветка UNW_S390X_R10
56   Ветка UNW_S390X_R11
57   Ветка UNW_S390X_R12
58   Ветка UNW_S390X_R13
59   Ветка UNW_S390X_R14
60   Ветка UNW_S390X_IP
61     Записывает в loc значение c->dwarf.loc[reg]
62     Выходит из ближайшего цикла или switch — break;
64   Ветка UNW_S390X_R15
65     Если (write)
66       Возвращает -UNW_EREADONLYREG
67     Записывает в loc значение c->dwarf.loc[reg]
68     Выходит из ближайшего цикла или switch — break;
70   Ветка default
71     Вызывает Debug (1, "bad register number %u\n", reg)
72     Возвращает -UNW_EBADREG
75 Если (write)
76   Возвращает dwarf_put (&c->dwarf, loc, *valp)
77 Иначе
78   Возвращает dwarf_get (&c->dwarf, loc, valp)
```

<a id="sym-1608548"></a>

## tdep_access_fpreg

Source/ThirdParty/Android/libunwind/libunwind/src/s390x/Gregs.c, строка 82 · function

```
HIDDEN int tdep_access_fpreg(struct cursor * c,unw_regnum_t reg,unw_fpreg_t * valp,int write)
```

AST · строки 82–116

```
85 Объявляет — dwarf_loc_t loc = DWARF_NULL_LOC;
87 Выбор ветви — switch (reg)
89   Ветка UNW_S390X_F0
90   Ветка UNW_S390X_F1
91   Ветка UNW_S390X_F2
92   Ветка UNW_S390X_F3
93   Ветка UNW_S390X_F4
94   Ветка UNW_S390X_F5
95   Ветка UNW_S390X_F6
96   Ветка UNW_S390X_F7
97   Ветка UNW_S390X_F8
98   Ветка UNW_S390X_F9
99   Ветка UNW_S390X_F10
100   Ветка UNW_S390X_F11
101   Ветка UNW_S390X_F12
102   Ветка UNW_S390X_F13
103   Ветка UNW_S390X_F14
104   Ветка UNW_S390X_F15
105     Записывает в loc значение c->dwarf.loc[reg]
106     Выходит из ближайшего цикла или switch — break;
107   Ветка default
108     Вызывает Debug (1, "bad register number %u\n", reg)
109     Возвращает -UNW_EBADREG
112 Если (write)
113   Возвращает dwarf_putfp (&c->dwarf, loc, *valp)
114 Иначе
115   Возвращает dwarf_getfp (&c->dwarf, loc, valp)
```

<a id="sym-1608549"></a>

## s390x_local_resume

Source/ThirdParty/Android/libunwind/libunwind/src/s390x/Gresume.c, строка 35 · function

```
HIDDEN int s390x_local_resume(unw_addr_space_t as,unw_cursor_t * cursor,void * arg)
```

AST · строки 35–96

```
37 Объявляет — struct cursor *c = (struct cursor *) cursor;
38 Объявляет — ucontext_t uc = *c->uc;
39 Объявляет — ucontext_t *rt = NULL;
40 Объявляет — struct sigcontext *sc = NULL;
41 Объявляет — int i;
42 Объявляет — unw_word_t sp, ip;
43 Записывает в uc.uc_mcontext.psw.addr значение c->dwarf.ip
49 Вызывает dwarf_make_proc_info (&c->dwarf)
51 Выбор ветви — switch (c->sigcontext_format)
53   Ветка S390X_SCF_NONE
54     Вызывает Debug (8, "resuming at ip=%llx via setcontext()\n", (unsigned long long) c->dwarf.ip)
56     Вызывает setcontext (&uc)
57     Вызывает abort()
58   Ветка S390X_SCF_LINUX_SIGFRAME
59     Вызывает Debug (8, "resuming at ip=%llx via signal trampoline\n", (unsigned long long) c->dwarf.ip)
61     Записывает в sc значение (struct sigcontext*)c->sigcontext_addr
62     Цикл — for (i = UNW_S390X_R0; i <= UNW_S390X_R15; ++i)
63       Записывает в sc->sregs->regs.gprs[i-UNW_S390X_R0] значение uc.uc_mcontext.gregs[i-UNW_S390X_R0]
64     Цикл — for (i = UNW_S390X_F0; i <= UNW_S390X_F15; ++i)
65       Записывает в sc->sregs->fpregs.fprs[i-UNW_S390X_F0] значение uc.uc_mcontext.fpregs.fprs[i-UNW_S390X_F0].d
66     Записывает в sc->sregs->regs.psw.addr значение uc.uc_mcontext.psw.addr
68     Записывает в sp значение c->sigcontext_sp
69     Записывает в ip значение c->sigcontext_pc
70     Операция — __asm__ __volatile__ ( "lgr %%r15, %[sp]\n" "br %[ip]\n" : : [sp] "r" (sp), [ip] "r" (ip) )
75     Вызывает abort()
76   Ветка S390X_SCF_LINUX_RT_SIGFRAME
77     Вызывает Debug (8, "resuming at ip=%llx via signal trampoline\n", (unsigned long long) c->dwarf.ip)
79     Записывает в rt значение (ucontext_t*)c->sigcontext_addr
80     Цикл — for (i = UNW_S390X_R0; i <= UNW_S390X_R15; ++i)
81       Записывает в rt->uc_mcontext.gregs[i-UNW_S390X_R0] значение uc.uc_mcontext.gregs[i-UNW_S390X_R0]
82     Цикл — for (i = UNW_S390X_F0; i <= UNW_S390X_F15; ++i)
83       Записывает в rt->uc_mcontext.fpregs.fprs[i-UNW_S390X_F0] значение uc.uc_mcontext.fpregs.fprs[i-UNW_S390X_F0]
84     Записывает в rt->uc_mcontext.psw.addr значение uc.uc_mcontext.psw.addr
86     Записывает в sp значение c->sigcontext_sp
87     Записывает в ip значение c->sigcontext_pc
88     Операция — __asm__ __volatile__ ( "lgr %%r15, %[sp]\n" "br %[ip]\n" : : [sp] "r" (sp), [ip] "r" (ip) )
93     Вызывает abort()
95 Возвращает -UNW_EINVAL
```

<a id="sym-1608550"></a>

## establish_machine_state

Source/ThirdParty/Android/libunwind/libunwind/src/s390x/Gresume.c, строка 104 · function

```
int establish_machine_state(struct cursor * c)
```

AST · строки 104–145

```
106 Объявляет — int (*access_reg) (unw_addr_space_t, unw_regnum_t, unw_word_t *, int write, void *);
108 Объявляет — int (*access_fpreg) (unw_addr_space_t, unw_regnum_t, unw_fpreg_t *, int write, void *);
110 Объявляет — unw_addr_space_t as = c->dwarf.as;
111 Объявляет — void *arg = c->dwarf.as_arg;
112 Объявляет — unw_fpreg_t fpval;
113 Объявляет — unw_word_t val;
114 Объявляет — int reg;
116 Записывает в access_reg значение as->acc.access_reg
117 Записывает в access_fpreg значение as->acc.access_fpreg
119 Вызывает Debug (8, "copying out cursor state\n")
121 Цикл — for (reg = 0; reg <= UNW_REG_LAST; ++reg)
123   Вызывает Debug (16, "copying %s %d\n", unw_regname (reg), reg)
124   Если (unw_is_fpreg (reg))
126     Если (tdep_access_fpreg (c, reg, &fpval, 0) >= 0)
127       Вызывает (*access_fpreg) (as, reg, &fpval, 1, arg)
129   Иначе
131     Если (tdep_access_reg (c, reg, &val, 0) >= 0)
132       Вызывает (*access_reg) (as, reg, &val, 1, arg)
136 Если (c->dwarf.args_size)
138   Если (tdep_access_reg (c, UNW_S390X_R15, &val, 0) >= 0)
140     Обновляет val операцией += с c->dwarf.args_size
141     Вызывает (*access_reg) (as, UNW_S390X_R15, &val, 1, arg)
144 Возвращает 0
```

<a id="sym-1608551"></a>

## unw_resume

Source/ThirdParty/Android/libunwind/libunwind/src/s390x/Gresume.c, строка 148 · function

```
int unw_resume(unw_cursor_t * cursor)
```

AST · строки 148–160

```
150 Объявляет — struct cursor *c = (struct cursor *) cursor;
151 Объявляет — int ret;
153 Вызывает Debug (1, "(cursor=%p)\n", c)
155 Если ((ret = establish_machine_state (c)) < 0)
156   Возвращает ret
158 Возвращает (*c->dwarf.as->acc.resume) (c->dwarf.as, (unw_cursor_t *) c, c->dwarf.as_arg)
```

<a id="sym-1608552"></a>

## s390x_handle_signal_frame

Source/ThirdParty/Android/libunwind/libunwind/src/s390x/Gstep.c, строка 33 · function

```
int s390x_handle_signal_frame(unw_cursor_t * cursor)
```

AST · строки 33–90

```
35 Объявляет — struct cursor *c = (struct cursor *) cursor;
36 Объявляет — int ret, i;
37 Объявляет — unw_word_t sc_addr, sp, *gprs, *fprs, *psw;
39 Записывает в ret значение dwarf_get (&c->dwarf, c->dwarf.loc[UNW_S390X_R15], &sp)
40 Если (ret < 0)
41   Возвращает ret
45 Записывает в c->sigcontext_sp значение sp
46 Записывает в c->sigcontext_pc значение c->dwarf.ip
47 Выбор ветви — switch (c->sigcontext_format)
49   Ветка S390X_SCF_LINUX_SIGFRAME
50     Записывает в sc_addr значение sp + 160
51     Записывает в gprs значение ((struct sigcontext*)sc_addr)->sregs->regs.gprs
52     Записывает в fprs значение (unw_word_t*)((struct sigcontext*)sc_addr)->sregs->fpregs.fprs
53     Записывает в psw значение &((struct sigcontext*)sc_addr)->sregs->regs.psw.addr
54     Выходит из ближайшего цикла или switch — break;
55   Ветка S390X_SCF_LINUX_RT_SIGFRAME
56     Записывает в sc_addr значение sp + sizeof(siginfo_t) + 8 + 160
57     Записывает в gprs значение ((ucontext_t*)sc_addr)->uc_mcontext.gregs
58     Записывает в fprs значение (unw_word_t*)((ucontext_t*)sc_addr)->uc_mcontext.fpregs.fprs
59     Записывает в psw значение &((ucontext_t*)sc_addr)->uc_mcontext.psw.addr
60     Выходит из ближайшего цикла или switch — break;
61   Ветка default
62     Возвращает -UNW_EUNSPEC
65 Записывает в c->sigcontext_addr значение sc_addr
67 Цикл — for (i = 0; i < DWARF_NUM_PRESERVED_REGS; ++i)
68   Записывает в c->dwarf.loc[i] значение DWARF_NULL_LOC
73 Цикл — for (i = UNW_S390X_R0; i <= UNW_S390X_R15; ++i)
74   Записывает в c->dwarf.loc[i] значение DWARF_MEM_LOC (c, (unw_word_t) &gprs[i-UNW_S390X_R0])
75 Цикл — for (i = UNW_S390X_F0; i <= UNW_S390X_F15; ++i)
76   Записывает в c->dwarf.loc[i] значение DWARF_MEM_LOC (c, (unw_word_t) &fprs[i-UNW_S390X_F0])
78 Записывает в c->dwarf.loc[UNW_S390X_IP] значение DWARF_MEM_LOC (c, (unw_word_t) psw)
83 Вызывает dwarf_get (&c->dwarf, c->dwarf.loc[UNW_S390X_R15], &c->dwarf.cfa)
84 Вызывает dwarf_get (&c->dwarf, c->dwarf.loc[UNW_S390X_IP], &c->dwarf.ip)
86 Записывает в c->dwarf.pi_valid значение 0
87 Записывает в c->dwarf.use_prev_instr значение 0
89 Возвращает 1
```

<a id="sym-1608553"></a>

## unw_step

Source/ThirdParty/Android/libunwind/libunwind/src/s390x/Gstep.c, строка 93 · function

```
int unw_step(unw_cursor_t * cursor)
```

AST · строки 93–149

```
95 Объявляет — struct cursor *c = (struct cursor *) cursor;
96 Объявляет — int ret = 0, val = c->validate, sig;
98 Ветка препроцессора — #if CONSERVATIVE_CHECKS
99   Записывает в c->validate значение 1
102 Вызывает Debug (1, "(cursor=%p, ip=0x%016lx, cfa=0x%016lx)\n", c, c->dwarf.ip, c->dwarf.cfa)
106 Записывает в c->sigcontext_format значение S390X_SCF_NONE
107 Записывает в ret значение dwarf_step (&c->dwarf)
109 Ветка препроцессора — #if CONSERVATIVE_CHECKS
110   Записывает в c->validate значение val
113 Если (unlikely (ret == -UNW_ENOINFO))
126   Записывает в c->validate значение 1
129   Записывает в sig значение unw_is_signal_frame (cursor)
130   Если (sig > 0)
132     Записывает в c->sigcontext_format значение sig
133     Записывает в ret значение s390x_handle_signal_frame (cursor)
135   Иначе
137     Записывает в c->dwarf.ip значение 0
138     Записывает в ret значение 0
141   Записывает в c->validate значение val
142   Возвращает ret
145 Если (unlikely (ret > 0 && c->dwarf.ip == 0))
146   Возвращает 0
148 Возвращает ret
```

<a id="sym-1608554"></a>

## unw_is_fpreg

Source/ThirdParty/Android/libunwind/libunwind/src/s390x/is_fpreg.c, строка 32 · function

```
int unw_is_fpreg(int regnum)
```

AST · строки 32–36

```
35 Возвращает regnum >= UNW_S390X_F0 && regnum <= UNW_S390X_F15
```

<a id="sym-1608555"></a>

## unw_regname

Source/ThirdParty/Android/libunwind/libunwind/src/s390x/regname.c, строка 51 · function

```
const char * unw_regname(unw_regnum_t reg)
```

AST · строки 51–57

```
53 Если (reg < (unw_regnum_t) ARRAY_SIZE (regname))
54   Возвращает regname[reg]
55 Иначе
56   Возвращает "???"
```

<a id="sym-1608556"></a>

## _longjmp

Source/ThirdParty/Android/libunwind/libunwind/src/setjmp/longjmp.c, строка 52 · prototype

```
void _longjmp(jmp_buf env,int val)
```

[Разбор связанной реализации](symbols-1609.md#sym-1608558)

<a id="sym-1608557"></a>

## longjmp

Source/ThirdParty/Android/libunwind/libunwind/src/setjmp/longjmp.c, строка 53 · prototype

```
void longjmp(jmp_buf env,int val)
```

[Разбор связанной реализации](symbols-1609.md#sym-1608560)

<a id="sym-1608558"></a>

## _longjmp

Source/ThirdParty/Android/libunwind/libunwind/src/setjmp/longjmp.c, строка 58 · function

```
void _longjmp(jmp_buf env,int val)
```

AST с фрагментами · строки 58–100

```
60 Объявляет — extern int _UI_longjmp_cont;
61 Объявляет — unw_context_t uc;
62 Объявляет — unw_cursor_t c;
63 Объявляет — unw_word_t sp;
64 Объявляет — unw_word_t *wp = (unw_word_t *) env;
66 Если (unw_getcontext (&uc) < 0 || unw_init_local (&c, &uc) < 0)
67   Вызывает abort ()
69 Тело цикла — do
71   Если (unw_get_reg (&c, UNW_REG_SP, &sp) < 0)
72     Вызывает abort ()
73   Ветка препроцессора — #ifdef __FreeBSD__
74     Если (sp != wp[JB_SP] + sizeof(unw_word_t))
76       Если (sp != wp[JB_SP])
76         Операция — 
78   Переходит к следующей итерации — continue;
80   Если (!bsp_match (&c, wp))
81     Переходит к следующей итерации — continue;
85   Вызывает assert (UNW_NUM_EH_REGS >= 2)
87   Если (unw_set_reg (&c, UNW_REG_EH + 0, wp[JB_RP]) < 0 || unw_set_reg (&c, UNW_REG_EH + 1, val) < 0 || unw_set_reg (&c, UNW_REG_IP, (unw_word_t) (uintptr_t) &_UI_longjmp_cont))
91     Вызывает abort ()
93   Вызывает unw_resume (&c)
95   Вызывает abort ()
69 Условие продолжения — (unw_step (&c) > 0)
99 Вызывает abort ()
```

<a id="sym-1608559"></a>

## longjmp

Source/ThirdParty/Android/libunwind/libunwind/src/setjmp/longjmp.c, строка 105 · prototype

```
void longjmp(jmp_buf env,int val)
```

[Разбор связанной реализации](symbols-1609.md#sym-1608560)

<a id="sym-1608560"></a>

## longjmp

Source/ThirdParty/Android/libunwind/libunwind/src/setjmp/longjmp.c, строка 110 · function

```
void longjmp(jmp_buf env,int val)
```

AST · строки 110–113

```
112 Вызывает _longjmp (env, val)
```

<a id="sym-1608561"></a>

## setjmp

Source/ThirdParty/Android/libunwind/libunwind/src/setjmp/setjmp.c, строка 39 · prototype

```
int setjmp(env)
```

Реализация для этой записи пока не установлена.

<a id="sym-1608562"></a>

## siglongjmp

Source/ThirdParty/Android/libunwind/libunwind/src/setjmp/siglongjmp.c, строка 56 · prototype

```
void siglongjmp(sigjmp_buf env,int val)
```

[Разбор связанной реализации](symbols-1609.md#sym-1608563)

<a id="sym-1608563"></a>

## siglongjmp

Source/ThirdParty/Android/libunwind/libunwind/src/setjmp/siglongjmp.c, строка 61 · function

```
void siglongjmp(sigjmp_buf env,int val)
```

AST с фрагментами · строки 61–131

```
63 Объявляет — unw_word_t *wp = (unw_word_t *) env;
64 Объявляет — extern int _UI_siglongjmp_cont;
65 Объявляет — extern int _UI_longjmp_cont;
66 Объявляет — unw_context_t uc;
67 Объявляет — unw_cursor_t c;
68 Объявляет — unw_word_t sp;
69 Объявляет — int *cont;
71 Если (unw_getcontext (&uc) < 0 || unw_init_local (&c, &uc) < 0)
72   Вызывает abort ()
74 Тело цикла — do
76   Если (unw_get_reg (&c, UNW_REG_SP, &sp) < 0)
77     Вызывает abort ()
78   Ветка препроцессора — #ifdef __FreeBSD__
79     Если (sp != wp[JB_SP] + sizeof(unw_word_t))
81       Если (sp != wp[JB_SP])
81         Операция — 
83   Переходит к следующей итерации — continue;
85   Если (!bsp_match (&c, wp))
86     Переходит к следующей итерации — continue;
91   Записывает в cont значение &_UI_longjmp_cont
96   Если (!resume_restores_sigmask (&c, wp) && wp[JB_MASK_SAVED])
99     Ветка препроцессора — #if defined(__linux__) || defined(__sun)
100       Если (UNW_NUM_EH_REGS < 4 || _NSIG > 16 * sizeof (unw_word_t))
104         Вызывает abort ()
105       Иначе
106         Если (unw_set_reg (&c, UNW_REG_EH + 2, wp[JB_MASK]) < 0 || (_NSIG > 8 * sizeof (unw_word_t) && unw_set_reg (&c, UNW_REG_EH + 3, wp[JB_MASK + 1]) < 0))
109           Вызывает abort ()
110       Ветка препроцессора — #elif defined(__FreeBSD__)
111         Если (unw_set_reg (&c, UNW_REG_EH + 2, &wp[JB_MASK]) < 0)
112           Вызывает abort()
113         Ветка препроцессора — #else
114           Операция — #error Port me
116     Записывает в cont значение &_UI_siglongjmp_cont
119   Если (unw_set_reg (&c, UNW_REG_EH + 0, wp[JB_RP]) < 0 || unw_set_reg (&c, UNW_REG_EH + 1, val) < 0 || unw_set_reg (&c, UNW_REG_IP, (unw_word_t) (uintptr_t) cont))
122     Вызывает abort ()
124   Вызывает unw_resume (&c)
126   Вызывает abort ()
74 Условие продолжения — (unw_step (&c) > 0)
130 Вызывает abort ()
```

<a id="sym-1608564"></a>

## sigsetjmp

Source/ThirdParty/Android/libunwind/libunwind/src/setjmp/sigsetjmp.c, строка 33 · function

```
int sigsetjmp(sigjmp_buf env,int savemask)
```

AST · строки 33–50

```
35 Объявляет — unw_word_t *wp = (unw_word_t *) env;
40 Записывает в wp[JB_SP] значение (unw_word_t) __builtin_frame_address (0)
41 Записывает в wp[JB_RP] значение (unw_word_t) __builtin_return_address (0)
42 Записывает в wp[JB_MASK_SAVED] значение savemask
46 Если (savemask && sigprocmask (SIG_BLOCK, NULL, (sigset_t *) (wp + JB_MASK)) < 0)
48   Вызывает abort ()
49 Возвращает 0
```

<a id="sym-1608565"></a>

## unw_apply_reg_state

Source/ThirdParty/Android/libunwind/libunwind/src/sh/Gapply_reg_state.c, строка 31 · function

```
int unw_apply_reg_state(unw_cursor_t * cursor,void * reg_states_data)
```

AST · строки 31–37

```
34 Объявляет — struct cursor *c = (struct cursor *) cursor;
36 Возвращает dwarf_apply_reg_state (&c->dwarf, (dwarf_reg_state_t *)reg_states_data)
```

<a id="sym-1608566"></a>

## unw_create_addr_space

Source/ThirdParty/Android/libunwind/libunwind/src/sh/Gcreate_addr_space.c, строка 31 · function

```
unw_addr_space_t unw_create_addr_space(unw_accessors_t * a,int byte_order)
```

AST · строки 31–58

```
33 Ветка препроцессора — #ifdef UNW_LOCAL_ONLY
34   Возвращает NULL
35   Ветка препроцессора — #else
36     Объявляет — unw_addr_space_t as;
39     Если (byte_order != 0 && byte_order_is_valid(byte_order) == 0)
40       Возвращает NULL
42     Записывает в as значение malloc (sizeof (*as))
43     Если (!as)
44       Возвращает NULL
46     Вызывает memset (as, 0, sizeof (*as))
48     Записывает в as->acc значение *a
51     Если (byte_order == 0 || byte_order == UNW_LITTLE_ENDIAN)
52       Записывает в as->big_endian значение 0
53     Иначе
54       Записывает в as->big_endian значение 1
56     Возвращает as
```

<a id="sym-1608567"></a>

## unw_get_proc_info

Source/ThirdParty/Android/libunwind/libunwind/src/sh/Gget_proc_info.c, строка 28 · function

```
int unw_get_proc_info(unw_cursor_t * cursor,unw_proc_info_t * pi)
```

AST · строки 28–39

```
30 Объявляет — struct cursor *c = (struct cursor *) cursor;
31 Объявляет — int ret;
33 Записывает в ret значение dwarf_make_proc_info (&c->dwarf)
34 Если (ret < 0)
35   Возвращает ret
37 Записывает в *pi значение c->dwarf.pi
38 Возвращает 0
```

<a id="sym-1608568"></a>

## unw_get_save_loc

Source/ThirdParty/Android/libunwind/libunwind/src/sh/Gget_save_loc.c, строка 29 · function

```
int unw_get_save_loc(unw_cursor_t * cursor,int reg,unw_save_loc_t * sloc)
```

AST с фрагментами · строки 29–83

```
31 Объявляет — struct cursor *c = (struct cursor *) cursor;
32 Объявляет — dwarf_loc_t loc;
34 Выбор ветви — switch (reg)
36   Ветка UNW_SH_R0
37   Ветка UNW_SH_R1
38   Ветка UNW_SH_R2
39   Ветка UNW_SH_R3
40   Ветка UNW_SH_R4
41   Ветка UNW_SH_R5
42   Ветка UNW_SH_R6
43   Ветка UNW_SH_R7
44   Ветка UNW_SH_R8
45   Ветка UNW_SH_R9
46   Ветка UNW_SH_R10
47   Ветка UNW_SH_R11
48   Ветка UNW_SH_R12
49   Ветка UNW_SH_R13
50   Ветка UNW_SH_R14
51   Ветка UNW_SH_R15
52   Ветка UNW_SH_PC
53   Ветка UNW_SH_PR
54     Записывает в loc значение c->dwarf.loc[reg]
55     Выходит из ближайшего цикла или switch — break;
57   Ветка default
58     Записывает в loc значение DWARF_NULL_LOC
59     Выходит из ближайшего цикла или switch — break;
62 Вызывает memset (sloc, 0, sizeof (*sloc))
64 Если (DWARF_IS_NULL_LOC (loc))
66   Записывает в sloc->type значение UNW_SLT_NONE
67   Возвращает 0
70 Ветка препроцессора — #if !defined(UNW_LOCAL_ONLY)
71   Если (DWARF_IS_REG_LOC (loc))
73     Записывает в sloc->type значение UNW_SLT_REG
74     Записывает в sloc->u.regnum значение DWARF_GET_LOC (loc)
76   Фрагмент с неоднозначным синтаксисом — else
79 Записывает в sloc->type значение UNW_SLT_MEMORY
80 Записывает в sloc->u.addr значение DWARF_GET_LOC (loc)
82 Возвращает 0
```

<a id="sym-1608569"></a>

## define_lock

Source/ThirdParty/Android/libunwind/libunwind/src/sh/Gglobal.c, строка 29 · prototype

```
HIDDEN define_lock(sh_lock)
```

Реализация для этой записи пока не установлена.

<a id="sym-1608570"></a>

## tdep_init

Source/ThirdParty/Android/libunwind/libunwind/src/sh/Gglobal.c, строка 33 · function

```
HIDDEN void tdep_init(void)
```

AST · строки 33–56

```
35 Объявляет — intrmask_t saved_mask;
37 Вызывает sigfillset (&unwi_full_mask)
39 Вызывает lock_acquire (&sh_lock, saved_mask)
41 Если (atomic_load(&tdep_init_done))
43   Переходит к метке — goto out;
45 Вызывает mi_init ()
47 Вызывает dwarf_init ()
49 Ветка препроцессора — #ifndef UNW_REMOTE_ONLY
50   Вызывает sh_local_addr_space_init ()
52 Вызывает atomic_store(&tdep_init_done, 1)
54 Операция — out: lock_release (&sh_lock, saved_mask);
```

<a id="sym-1608571"></a>

## uc_addr

Source/ThirdParty/Android/libunwind/libunwind/src/sh/Ginit.c, строка 43 · function

```
void * uc_addr(ucontext_t * uc,int reg)
```

AST · строки 43–49

```
45 Если (reg >= UNW_SH_R0 && reg <= UNW_SH_PR)
46   Возвращает &uc->uc_mcontext.gregs[reg]
47 Иначе
48   Возвращает NULL
```

<a id="sym-1608572"></a>

## tdep_uc_addr

Source/ThirdParty/Android/libunwind/libunwind/src/sh/Ginit.c, строка 54 · function

```
HIDDEN void * tdep_uc_addr(ucontext_t * uc,int reg)
```

AST · строки 54–57

```
56 Возвращает uc_addr (uc, reg)
```

<a id="sym-1608573"></a>

## put_unwind_info

Source/ThirdParty/Android/libunwind/libunwind/src/sh/Ginit.c, строка 62 · function

```
void put_unwind_info(unw_addr_space_t as,unw_proc_info_t * proc_info,void * arg)
```

AST · строки 62–65

```
63 Пустое тело функции.
```

<a id="sym-1608574"></a>

## get_dyn_info_list_addr

Source/ThirdParty/Android/libunwind/libunwind/src/sh/Ginit.c, строка 68 · function

```
int get_dyn_info_list_addr(unw_addr_space_t as,unw_word_t * dyn_info_list_addr,void * arg)
```

AST · строки 68–79

```
71 Ветка препроцессора — #ifndef UNW_LOCAL_ONLY
72   Операция — # pragma weak _U_dyn_info_list_addr
73   Если (!_U_dyn_info_list_addr)
74     Возвращает -UNW_ENOINFO
77 Записывает в *dyn_info_list_addr значение _U_dyn_info_list_addr ()
78 Возвращает 0
```

<a id="sym-1608575"></a>

## access_mem

Source/ThirdParty/Android/libunwind/libunwind/src/sh/Ginit.c, строка 82 · function

```
int access_mem(unw_addr_space_t as,unw_word_t addr,unw_word_t * val,int write,void * arg)
```

AST · строки 82–96

```
85 Если (write)
87   Вызывает Debug (16, "mem[%x] <- %x\n", addr, *val)
88   Записывает в *(unw_word_t *) addr значение *val
90 Иначе
92   Записывает в *val значение *(unw_word_t *) addr
93   Вызывает Debug (16, "mem[%x] -> %x\n", addr, *val)
95 Возвращает 0
```

<a id="sym-1608576"></a>

## access_reg

Source/ThirdParty/Android/libunwind/libunwind/src/sh/Ginit.c, строка 99 · function

```
int access_reg(unw_addr_space_t as,unw_regnum_t reg,unw_word_t * val,int write,void * arg)
```

AST · строки 99–126

```
102 Объявляет — unw_word_t *addr;
103 Объявляет — ucontext_t *uc = arg;
105 Если (unw_is_fpreg (reg))
106   Переходит к метке — goto badreg;
108 Если (!(addr = uc_addr (uc, reg)))
109   Переходит к метке — goto badreg;
111 Если (write)
113   Записывает в *(unw_word_t *) addr значение *val
114   Вызывает Debug (12, "%s <- %x\n", unw_regname (reg), *val)
116 Иначе
118   Записывает в *val значение *(unw_word_t *) addr
119   Вызывает Debug (12, "%s -> %x\n", unw_regname (reg), *val)
121 Возвращает 0
123 Операция — badreg: Debug (1, "bad register number %u\n", reg);
125 Возвращает -UNW_EBADREG
```

<a id="sym-1608577"></a>

## access_fpreg

Source/ThirdParty/Android/libunwind/libunwind/src/sh/Ginit.c, строка 129 · function

```
int access_fpreg(unw_addr_space_t as,unw_regnum_t reg,unw_fpreg_t * val,int write,void * arg)
```

AST · строки 129–159

```
132 Объявляет — ucontext_t *uc = arg;
133 Объявляет — unw_fpreg_t *addr;
135 Если (!unw_is_fpreg (reg))
136   Переходит к метке — goto badreg;
138 Если (!(addr = uc_addr (uc, reg)))
139   Переходит к метке — goto badreg;
141 Если (write)
143   Вызывает Debug (12, "%s <- %08lx.%08lx.%08lx\n", unw_regname (reg), ((long *)val)[0], ((long *)val)[1], ((long *)val)[2])
145   Записывает в *(unw_fpreg_t *) addr значение *val
147 Иначе
149   Записывает в *val значение *(unw_fpreg_t *) addr
150   Вызывает Debug (12, "%s -> %08lx.%08lx.%08lx\n", unw_regname (reg), ((long *)val)[0], ((long *)val)[1], ((long *)val)[2])
153 Возвращает 0
155 Операция — badreg: Debug (1, "bad register number %u\n", reg);
158 Возвращает -UNW_EBADREG
```

<a id="sym-1608578"></a>

## get_static_proc_name

Source/ThirdParty/Android/libunwind/libunwind/src/sh/Ginit.c, строка 162 · function

```
int get_static_proc_name(unw_addr_space_t as,unw_word_t ip,char * buf,size_t buf_len,unw_word_t * offp,void * arg)
```

AST · строки 162–167

```
166 Возвращает _Uelf32_get_proc_name (as, getpid (), ip, buf, buf_len, offp)
```

<a id="sym-1608579"></a>

## sh_local_addr_space_init

Source/ThirdParty/Android/libunwind/libunwind/src/sh/Ginit.c, строка 170 · function

```
HIDDEN void sh_local_addr_space_init(void)
```

AST · строки 170–183

```
172 Вызывает memset (&local_addr_space, 0, sizeof (local_addr_space))
173 Записывает в local_addr_space.caching_policy значение UNWI_DEFAULT_CACHING_POLICY
174 Записывает в local_addr_space.acc.find_proc_info значение dwarf_find_proc_info
175 Записывает в local_addr_space.acc.put_unwind_info значение put_unwind_info
176 Записывает в local_addr_space.acc.get_dyn_info_list_addr значение get_dyn_info_list_addr
177 Записывает в local_addr_space.acc.access_mem значение access_mem
178 Записывает в local_addr_space.acc.access_reg значение access_reg
179 Записывает в local_addr_space.acc.access_fpreg значение access_fpreg
180 Записывает в local_addr_space.acc.resume значение sh_local_resume
181 Записывает в local_addr_space.acc.get_proc_name значение get_static_proc_name
182 Вызывает unw_flush_cache (&local_addr_space, 0, 0)
```

<a id="sym-1608580"></a>

## unw_init_local

Source/ThirdParty/Android/libunwind/libunwind/src/sh/Ginit_local.c, строка 32 · function

```
int unw_init_local(unw_cursor_t * cursor,unw_context_t * uc)
```

AST · строки 32–35

```
34 Возвращает -UNW_EINVAL
```

<a id="sym-1608581"></a>

## unw_init_local_common

Source/ThirdParty/Android/libunwind/libunwind/src/sh/Ginit_local.c, строка 40 · function

```
int unw_init_local_common(unw_cursor_t * cursor,unw_context_t * uc,unsigned use_prev_instr)
```

AST · строки 40–53

```
42 Объявляет — struct cursor *c = (struct cursor *) cursor;
44 Если (!atomic_load(&tdep_init_done))
45   Вызывает tdep_init ()
47 Вызывает Debug (1, "(cursor=%p)\n", c)
49 Записывает в c->dwarf.as значение unw_local_addr_space
50 Записывает в c->dwarf.as_arg значение uc
52 Возвращает common_init (c, use_prev_instr)
```

<a id="sym-1608582"></a>

## unw_init_local

Source/ThirdParty/Android/libunwind/libunwind/src/sh/Ginit_local.c, строка 56 · function

```
int unw_init_local(unw_cursor_t * cursor,unw_context_t * uc)
```

Возвращает результат unw_init_local_common с аргументами cursor, uc, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–59

```
58 Возвращает unw_init_local_common(cursor, uc, 1)
```

<a id="sym-1608583"></a>

## unw_init_local2

Source/ThirdParty/Android/libunwind/libunwind/src/sh/Ginit_local.c, строка 62 · function

```
int unw_init_local2(unw_cursor_t * cursor,ucontext_t * uc,int flag)
```

AST · строки 62–76

```
64 Если (!flag)
66   Возвращает unw_init_local_common(cursor, uc, 1)
68 Иначе
68   Если (flag == UNW_INIT_SIGNAL_FRAME)
70     Возвращает unw_init_local_common(cursor, uc, 0)
72   Иначе
74     Возвращает -UNW_EINVAL
```

<a id="sym-1608584"></a>

## unw_init_remote

Source/ThirdParty/Android/libunwind/libunwind/src/sh/Ginit_remote.c, строка 29 · function

```
int unw_init_remote(unw_cursor_t * cursor,unw_addr_space_t as,void * as_arg)
```

AST · строки 29–45

```
31 Ветка препроцессора — #ifdef UNW_LOCAL_ONLY
32   Возвращает -UNW_EINVAL
33   Ветка препроцессора — #else /* !UNW_LOCAL_ONLY */
34     Объявляет — struct cursor *c = (struct cursor *) cursor;
36     Если (!atomic_load(&tdep_init_done))
37       Вызывает tdep_init ()
39     Вызывает Debug (1, "(cursor=%p)\n", c)
41     Записывает в c->dwarf.as значение as
42     Записывает в c->dwarf.as_arg значение as_arg
43     Возвращает common_init (c, 0)
```

<a id="sym-1608585"></a>

## unw_is_signal_frame

Source/ThirdParty/Android/libunwind/libunwind/src/sh/Gis_signal_frame.c, строка 67 · function

```
int unw_is_signal_frame(unw_cursor_t * cursor)
```

AST · строки 67–119

```
69 Ветка препроцессора — #ifdef __linux__
70   Объявляет — struct cursor *c = (struct cursor *) cursor;
71   Объявляет — unw_word_t w0, ip;
72   Объявляет — unw_addr_space_t as;
73   Объявляет — unw_accessors_t *a;
74   Объявляет — void *arg;
75   Объявляет — int ret;
77   Записывает в as значение c->dwarf.as
78   Записывает в a значение unw_get_accessors_int (as)
79   Записывает в arg значение c->dwarf.as_arg
81   Записывает в ip значение c->dwarf.ip
83   Записывает в ret значение (*a->access_mem) (as, ip, &w0, 0, arg)
84   Если (ret < 0)
85     Возвращает ret
87   Если (w0 != 0xc3109305)
88     Возвращает 0
90   Записывает в ret значение (*a->access_mem) (as, ip+4, &w0, 0, arg)
91   Если (ret < 0)
92     Возвращает ret
94   Если (w0 != 0x200b200b)
95     Возвращает 0
97   Записывает в ret значение (*a->access_mem) (as, ip+8, &w0, 0, arg)
98   Если (ret < 0)
99     Возвращает ret
101   Если (w0 != 0x200b200b)
102     Возвращает 0
104   Записывает в ret значение (*a->access_mem) (as, ip+12, &w0, 0, arg)
105   Если (ret < 0)
106     Возвращает ret
108   Если (w0 == 0x0077200b)
109     Возвращает 1
110   Иначе
110     Если (w0 == 0x00ad200b)
111       Возвращает 2
114   Возвращает 0
116   Ветка препроцессора — #else
117     Возвращает -UNW_ENOINFO
```

<a id="sym-1608586"></a>

## unw_reg_states_iterate

Source/ThirdParty/Android/libunwind/libunwind/src/sh/Greg_states_iterate.c, строка 31 · function

```
int unw_reg_states_iterate(unw_cursor_t * cursor,unw_reg_states_callback cb,void * token)
```

AST · строки 31–37

```
34 Объявляет — struct cursor *c = (struct cursor *) cursor;
36 Возвращает dwarf_reg_states_iterate (&c->dwarf, cb, token)
```

<a id="sym-1608587"></a>

## tdep_access_reg

Source/ThirdParty/Android/libunwind/libunwind/src/sh/Gregs.c, строка 29 · function

```
HIDDEN int tdep_access_reg(struct cursor * c,unw_regnum_t reg,unw_word_t * valp,int write)
```

AST · строки 29–73

```
32 Объявляет — dwarf_loc_t loc = DWARF_NULL_LOC;
34 Выбор ветви — switch (reg)
36   Ветка UNW_SH_PC
37     Если (write)
38       Записывает в c->dwarf.ip значение *valp
39   Ветка UNW_SH_R0
40   Ветка UNW_SH_R1
41   Ветка UNW_SH_R2
42   Ветка UNW_SH_R3
43   Ветка UNW_SH_R4
44   Ветка UNW_SH_R5
45   Ветка UNW_SH_R6
46   Ветка UNW_SH_R7
47   Ветка UNW_SH_R8
48   Ветка UNW_SH_R9
49   Ветка UNW_SH_R10
50   Ветка UNW_SH_R11
51   Ветка UNW_SH_R12
52   Ветка UNW_SH_R13
53   Ветка UNW_SH_R14
54   Ветка UNW_SH_PR
55     Записывает в loc значение c->dwarf.loc[reg]
56     Выходит из ближайшего цикла или switch — break;
58   Ветка UNW_SH_R15
59     Если (write)
60       Возвращает -UNW_EREADONLYREG
61     Записывает в *valp значение c->dwarf.cfa
62     Возвращает 0
64   Ветка default
65     Вызывает Debug (1, "bad register number %u\n", reg)
66     Возвращает -UNW_EBADREG
69 Если (write)
70   Возвращает dwarf_put (&c->dwarf, loc, *valp)
71 Иначе
72   Возвращает dwarf_get (&c->dwarf, loc, valp)
```

<a id="sym-1608588"></a>

## tdep_access_fpreg

Source/ThirdParty/Android/libunwind/libunwind/src/sh/Gregs.c, строка 76 · function

```
HIDDEN int tdep_access_fpreg(struct cursor * c,unw_regnum_t reg,unw_fpreg_t * valp,int write)
```

AST · строки 76–81

```
79 Вызывает Debug (1, "bad register number %u\n", reg)
80 Возвращает -UNW_EBADREG
```

<a id="sym-1608589"></a>

## sh_local_resume

Source/ThirdParty/Android/libunwind/libunwind/src/sh/Gresume.c, строка 33 · function

```
HIDDEN int sh_local_resume(unw_addr_space_t as,unw_cursor_t * cursor,void * arg)
```

AST · строки 33–115

```
35 Ветка препроцессора — #ifdef __linux__
36   Объявляет — struct cursor *c = (struct cursor *) cursor;
37   Объявляет — unw_tdep_context_t *uc = c->dwarf.as_arg;
39   Если (c->sigcontext_format == SH_SCF_NONE)
43     Объявляет — unsigned long regs[8];
44     Записывает в regs[0] значение uc->uc_mcontext.gregs[8]
45     Записывает в regs[1] значение uc->uc_mcontext.gregs[9]
46     Записывает в regs[2] значение uc->uc_mcontext.gregs[10]
47     Записывает в regs[3] значение uc->uc_mcontext.gregs[11]
48     Записывает в regs[4] значение uc->uc_mcontext.gregs[12]
49     Записывает в regs[5] значение uc->uc_mcontext.gregs[13]
50     Записывает в regs[6] значение uc->uc_mcontext.gregs[14]
51     Записывает в regs[7] значение uc->uc_mcontext.gregs[15]
52     Объявляет — unsigned long pc = uc->uc_mcontext.pr;
54     Операция — struct regs_overlay { char x[sizeof(regs)]; }
58     Операция — __asm__ __volatile__ ( "mov.l @%0+, r8\n" "mov.l @%0+, r9\n" "mov.l @%0+, r10\n" "mov.l @%0+, r11\n" "mov.l @%0+, r12\n" "mov.l @%0+, r13\n" "mov.l @%0+, r14\n" "mov.l @%0,  r15\n" "lds %1, pr\n" "rts\n" "nop\n" : : "r" (regs), "r" (pc), "m" (*(struct regs_overlay *)regs) )
76   Иначе
80     Объявляет — struct sigcontext *sc = (struct sigcontext *) c->sigcontext_addr;
81     Записывает в sc->sc_regs[0] значение uc->uc_mcontext.gregs[0]
82     Записывает в sc->sc_regs[1] значение uc->uc_mcontext.gregs[1]
83     Записывает в sc->sc_regs[2] значение uc->uc_mcontext.gregs[2]
84     Записывает в sc->sc_regs[3] значение uc->uc_mcontext.gregs[3]
85     Записывает в sc->sc_regs[4] значение uc->uc_mcontext.gregs[4]
86     Записывает в sc->sc_regs[5] значение uc->uc_mcontext.gregs[5]
87     Записывает в sc->sc_regs[6] значение uc->uc_mcontext.gregs[6]
88     Записывает в sc->sc_regs[7] значение uc->uc_mcontext.gregs[7]
89     Записывает в sc->sc_regs[8] значение uc->uc_mcontext.gregs[8]
90     Записывает в sc->sc_regs[9] значение uc->uc_mcontext.gregs[9]
91     Записывает в sc->sc_regs[10] значение uc->uc_mcontext.gregs[10]
92     Записывает в sc->sc_regs[11] значение uc->uc_mcontext.gregs[11]
93     Записывает в sc->sc_regs[12] значение uc->uc_mcontext.gregs[12]
94     Записывает в sc->sc_regs[13] значение uc->uc_mcontext.gregs[13]
95     Записывает в sc->sc_regs[14] значение uc->uc_mcontext.gregs[14]
96     Записывает в sc->sc_regs[15] значение uc->uc_mcontext.gregs[15]
97     Записывает в sc->sc_pc значение uc->uc_mcontext.pc
98     Записывает в sc->sc_pr значение uc->uc_mcontext.pr
102     Операция — __asm__ __volatile__ ( "mov %0, r15\n" "lds %1, pr\n" "rts\n" "nop\n" : : "r" (c->sigcontext_sp), "r" (c->sigcontext_pc) )
112   Вызывает unreachable()
114 Возвращает -UNW_EINVAL
```

<a id="sym-1608590"></a>

## establish_machine_state

Source/ThirdParty/Android/libunwind/libunwind/src/sh/Gresume.c, строка 120 · function

```
void establish_machine_state(struct cursor * c)
```

AST · строки 120–144

```
122 Объявляет — unw_addr_space_t as = c->dwarf.as;
123 Объявляет — void *arg = c->dwarf.as_arg;
124 Объявляет — unw_fpreg_t fpval;
125 Объявляет — unw_word_t val;
126 Объявляет — int reg;
128 Вызывает Debug (8, "copying out cursor state\n")
130 Цикл — for (reg = 0; reg <= UNW_REG_LAST; ++reg)
132   Вызывает Debug (16, "copying %s %d\n", unw_regname (reg), reg)
133   Если (unw_is_fpreg (reg))
135     Если (tdep_access_fpreg (c, reg, &fpval, 0) >= 0)
136       Вызывает as->acc.access_fpreg (as, reg, &fpval, 1, arg)
138   Иначе
140     Если (tdep_access_reg (c, reg, &val, 0) >= 0)
141       Вызывает as->acc.access_reg (as, reg, &val, 1, arg)
```

<a id="sym-1608591"></a>

## unw_resume

Source/ThirdParty/Android/libunwind/libunwind/src/sh/Gresume.c, строка 147 · function

```
int unw_resume(unw_cursor_t * cursor)
```

AST · строки 147–165

```
149 Объявляет — struct cursor *c = (struct cursor *) cursor;
151 Вызывает Debug (1, "(cursor=%p)\n", c)
153 Если (!c->dwarf.ip)
157   Вызывает Debug (1, "refusing to resume execution at address 0\n")
158   Возвращает -UNW_EINVAL
161 Вызывает establish_machine_state (c)
163 Возвращает (*c->dwarf.as->acc.resume) (c->dwarf.as, (unw_cursor_t *) c, c->dwarf.as_arg)
```

<a id="sym-1608592"></a>

## sh_handle_signal_frame

Source/ThirdParty/Android/libunwind/libunwind/src/sh/Gstep.c, строка 31 · function

```
int sh_handle_signal_frame(unw_cursor_t * cursor)
```

AST · строки 31–98

```
33 Объявляет — struct cursor *c = (struct cursor *) cursor;
34 Объявляет — int i, ret;
35 Объявляет — unw_word_t sc_addr, sp, sp_addr = c->dwarf.cfa;
36 Объявляет — struct dwarf_loc sp_loc = DWARF_LOC (sp_addr, 0);
38 Если ((ret = dwarf_get (&c->dwarf, sp_loc, &sp)) < 0)
39   Возвращает -UNW_EUNSPEC
41 Записывает в ret значение unw_is_signal_frame (cursor)
42 Вызывает Debug(1, "unw_is_signal_frame()=%d\n", ret)
46 Записывает в c->sigcontext_sp значение c->dwarf.cfa
47 Записывает в c->sigcontext_pc значение c->dwarf.ip
49 Если (ret == 1)
52   Записывает в c->sigcontext_format значение SH_SCF_LINUX_SIGFRAME
53   Записывает в sc_addr значение sp_addr
55 Иначе
55   Если (ret == 2)
58     Записывает в c->sigcontext_format значение SH_SCF_LINUX_RT_SIGFRAME
59     Записывает в sc_addr значение sp_addr + sizeof (siginfo_t) + LINUX_UC_MCONTEXT_OFF
61   Иначе
62     Возвращает -UNW_EUNSPEC
64 Записывает в c->sigcontext_addr значение sc_addr
66 Цикл — for (i = 0; i < DWARF_NUM_PRESERVED_REGS; ++i)
67   Записывает в c->dwarf.loc[i] значение DWARF_NULL_LOC
72 Записывает в c->dwarf.loc[UNW_SH_R0] значение DWARF_LOC (sc_addr + LINUX_SC_R0_OFF, 0)
73 Записывает в c->dwarf.loc[UNW_SH_R1] значение DWARF_LOC (sc_addr + LINUX_SC_R1_OFF, 0)
74 Записывает в c->dwarf.loc[UNW_SH_R2] значение DWARF_LOC (sc_addr + LINUX_SC_R2_OFF, 0)
75 Записывает в c->dwarf.loc[UNW_SH_R3] значение DWARF_LOC (sc_addr + LINUX_SC_R3_OFF, 0)
76 Записывает в c->dwarf.loc[UNW_SH_R4] значение DWARF_LOC (sc_addr + LINUX_SC_R4_OFF, 0)
77 Записывает в c->dwarf.loc[UNW_SH_R5] значение DWARF_LOC (sc_addr + LINUX_SC_R5_OFF, 0)
78 Записывает в c->dwarf.loc[UNW_SH_R6] значение DWARF_LOC (sc_addr + LINUX_SC_R6_OFF, 0)
79 Записывает в c->dwarf.loc[UNW_SH_R7] значение DWARF_LOC (sc_addr + LINUX_SC_R7_OFF, 0)
80 Записывает в c->dwarf.loc[UNW_SH_R8] значение DWARF_LOC (sc_addr + LINUX_SC_R8_OFF, 0)
81 Записывает в c->dwarf.loc[UNW_SH_R9] значение DWARF_LOC (sc_addr + LINUX_SC_R9_OFF, 0)
82 Записывает в c->dwarf.loc[UNW_SH_R10] значение DWARF_LOC (sc_addr + LINUX_SC_R10_OFF, 0)
83 Записывает в c->dwarf.loc[UNW_SH_R11] значение DWARF_LOC (sc_addr + LINUX_SC_R11_OFF, 0)
84 Записывает в c->dwarf.loc[UNW_SH_R12] значение DWARF_LOC (sc_addr + LINUX_SC_R12_OFF, 0)
85 Записывает в c->dwarf.loc[UNW_SH_R13] значение DWARF_LOC (sc_addr + LINUX_SC_R13_OFF, 0)
86 Записывает в c->dwarf.loc[UNW_SH_R14] значение DWARF_LOC (sc_addr + LINUX_SC_R14_OFF, 0)
87 Записывает в c->dwarf.loc[UNW_SH_R15] значение DWARF_LOC (sc_addr + LINUX_SC_R15_OFF, 0)
88 Записывает в c->dwarf.loc[UNW_SH_PR] значение DWARF_LOC (sc_addr + LINUX_SC_PR_OFF, 0)
89 Записывает в c->dwarf.loc[UNW_SH_PC] значение DWARF_LOC (sc_addr + LINUX_SC_PC_OFF, 0)
92 Вызывает dwarf_get (&c->dwarf, c->dwarf.loc[UNW_SH_R15], &c->dwarf.cfa)
93 Вызывает dwarf_get (&c->dwarf, c->dwarf.loc[UNW_SH_PC], &c->dwarf.ip)
95 Записывает в c->dwarf.pi_valid значение 0
97 Возвращает 1
```

<a id="sym-1608593"></a>

## unw_step

Source/ThirdParty/Android/libunwind/libunwind/src/sh/Gstep.c, строка 101 · function

```
int unw_step(unw_cursor_t * cursor)
```

AST · строки 101–120

```
103 Объявляет — struct cursor *c = (struct cursor *) cursor;
104 Объявляет — int ret;
106 Вызывает Debug (1, "(cursor=%p)\n", c)
108 Если (unw_is_signal_frame (cursor) > 0)
109   Возвращает sh_handle_signal_frame (cursor)
111 Записывает в ret значение dwarf_step (&c->dwarf)
113 Если (unlikely (ret == -UNW_ESTOPUNWIND))
114   Возвращает ret
116 Если (unlikely (ret < 0))
117   Возвращает 0
119 Возвращает (c->dwarf.ip == 0) ? 0 : 1
```

<a id="sym-1608594"></a>

## main

Source/ThirdParty/Android/libunwind/libunwind/src/sh/gen-offsets.c, строка 13 · function

```
int main(void)
```

AST · строки 13–51

```
15 Вызывает printf ( "/* Linux-specific definitions: */\n\n" "/* Define various structure offsets to simplify cross-compilation.  */\n\n" "/* Offsets for SH Linux \"ucontext_t\":  */\n\n")
22 Вызывает UC ("FLAGS", uc_flags)
23 Вызывает UC ("LINK", uc_link)
24 Вызывает UC ("STACK", uc_stack)
25 Вызывает UC ("MCONTEXT", uc_mcontext)
26 Вызывает UC ("SIGMASK", uc_sigmask)
28 Вызывает printf ("\n/* Offsets for SH Linux \"struct sigcontext\":  */\n\n")
30 Вызывает SC ("R0", sc_regs[0])
31 Вызывает SC ("R1", sc_regs[1])
32 Вызывает SC ("R2", sc_regs[2])
33 Вызывает SC ("R3", sc_regs[3])
34 Вызывает SC ("R4", sc_regs[4])
35 Вызывает SC ("R5", sc_regs[5])
36 Вызывает SC ("R6", sc_regs[6])
37 Вызывает SC ("R7", sc_regs[7])
38 Вызывает SC ("R8", sc_regs[8])
39 Вызывает SC ("R9", sc_regs[9])
40 Вызывает SC ("R10", sc_regs[10])
41 Вызывает SC ("R11", sc_regs[11])
42 Вызывает SC ("R12", sc_regs[12])
43 Вызывает SC ("R13", sc_regs[13])
44 Вызывает SC ("R14", sc_regs[14])
45 Вызывает SC ("R15", sc_regs[15])
47 Вызывает SC ("PC", sc_pc)
48 Вызывает SC ("PR", sc_pr)
50 Возвращает 0
```

<a id="sym-1608595"></a>

## unw_is_fpreg

Source/ThirdParty/Android/libunwind/libunwind/src/sh/is_fpreg.c, строка 28 · function

```
int unw_is_fpreg(int regnum)
```

AST · строки 28–32

```
31 Возвращает 0
```

<a id="sym-1608596"></a>

## unw_regname

Source/ThirdParty/Android/libunwind/libunwind/src/sh/regname.c, строка 50 · function

```
const char * unw_regname(unw_regnum_t reg)
```

AST · строки 50–56

```
52 Если (reg < (unw_regnum_t) ARRAY_SIZE (regname) && regname[reg] != NULL)
53   Возвращает regname[reg]
54 Иначе
55   Возвращает "???"
```

<a id="sym-1608597"></a>

## unw_apply_reg_state

Source/ThirdParty/Android/libunwind/libunwind/src/tilegx/Gapply_reg_state.c, строка 31 · function

```
int unw_apply_reg_state(unw_cursor_t * cursor,void * reg_states_data)
```

AST · строки 31–37

```
34 Объявляет — struct cursor *c = (struct cursor *) cursor;
36 Возвращает dwarf_apply_reg_state (&c->dwarf, (dwarf_reg_state_t *)reg_states_data)
```

<a id="sym-1608598"></a>

## unw_create_addr_space

Source/ThirdParty/Android/libunwind/libunwind/src/tilegx/Gcreate_addr_space.c, строка 31 · function

```
unw_addr_space_t unw_create_addr_space(unw_accessors_t * a,int byte_order)
```

AST · строки 31–62

```
33 Ветка препроцессора — #ifdef UNW_LOCAL_ONLY
34   Возвращает NULL
35   Ветка препроцессора — #else
40     Если (byte_order != 0 && byte_order_is_valid(byte_order) == 0)
41       Возвращает NULL
43     Объявляет — unw_addr_space_t as = malloc (sizeof (*as));
44     Если (!as)
45       Возвращает NULL
47     Вызывает memset (as, 0, sizeof (*as))
49     Записывает в as->acc значение *a
51     Если (byte_order == 0)
53       Записывает в as->big_endian значение target_is_big_endian()
54     Иначе
55       Записывает в as->big_endian значение (byte_order == UNW_BIG_ENDIAN)
57     Записывает в as->abi значение UNW_TILEGX_ABI_N64
58     Записывает в as->addr_size значение 8
60     Возвращает as
```

<a id="sym-1608599"></a>

## unw_get_proc_info

Source/ThirdParty/Android/libunwind/libunwind/src/tilegx/Gget_proc_info.c, строка 29 · function

```
int unw_get_proc_info(unw_cursor_t * cursor,unw_proc_info_t * pi)
```

AST · строки 29–48

```
31 Объявляет — struct cursor *c = (struct cursor *) cursor;
32 Объявляет — int ret;
34 Записывает в ret значение dwarf_make_proc_info (&c->dwarf)
36 Если (ret < 0)
40   Вызывает memset (pi, 0, sizeof (*pi))
41   Записывает в pi->start_ip значение c->dwarf.ip
42   Записывает в pi->end_ip значение c->dwarf.ip + 1
43   Возвращает 0
46 Записывает в *pi значение c->dwarf.pi
47 Возвращает 0
```

<a id="sym-1608600"></a>

## unw_get_save_loc

Source/ThirdParty/Android/libunwind/libunwind/src/tilegx/Gget_save_loc.c, строка 29 · function

```
int unw_get_save_loc(unw_cursor_t * cursor,int reg,unw_save_loc_t * sloc)
```

AST с фрагментами · строки 29–62

```
31 Объявляет — struct cursor *c = (struct cursor *) cursor;
32 Объявляет — dwarf_loc_t loc;
34 Записывает в loc значение DWARF_NULL_LOC
36 Если (reg <= UNW_TILEGX_R55)
37   Записывает в loc значение c->dwarf.loc[reg - UNW_TILEGX_R0]
38 Иначе
39   Вызывает printf("\nInvalid register!")
41 Вызывает memset (sloc, 0, sizeof (*sloc))
43 Если (DWARF_IS_NULL_LOC (loc))
45   Записывает в sloc->type значение UNW_SLT_NONE
46   Возвращает 0
49 Ветка препроцессора — #if !defined(UNW_LOCAL_ONLY)
50   Если (DWARF_IS_REG_LOC (loc))
52     Записывает в sloc->type значение UNW_SLT_REG
53     Записывает в sloc->u.regnum значение DWARF_GET_LOC (loc)
55   Фрагмент с неоднозначным синтаксисом — else
58 Записывает в sloc->type значение UNW_SLT_MEMORY
59 Записывает в sloc->u.addr значение DWARF_GET_LOC (loc)
61 Возвращает 0
```

<a id="sym-1608601"></a>

## tdep_init

Source/ThirdParty/Android/libunwind/libunwind/src/tilegx/Gglobal.c, строка 42 · function

```
HIDDEN void tdep_init(void)
```

AST · строки 42–64

```
44 Объявляет — intrmask_t saved_mask;
46 Вызывает sigfillset (&unwi_full_mask)
48 Вызывает lock_acquire (&tilegx_lock, saved_mask)
50 Если (atomic_load(&tdep_init_done))
52   Переходит к метке — goto out;
54 Вызывает mi_init ()
55 Вызывает dwarf_init ()
57 Ветка препроцессора — #ifndef UNW_REMOTE_ONLY
58   Вызывает tilegx_local_addr_space_init ()
60 Вызывает atomic_store(&tdep_init_done, 1)
62 Операция — out: lock_release (&tilegx_lock, saved_mask);
```

<a id="sym-1608602"></a>

## uc_addr

Source/ThirdParty/Android/libunwind/libunwind/src/tilegx/Ginit.c, строка 46 · function

```
void * uc_addr(ucontext_t * uc,int reg)
```

AST · строки 46–54

```
48 Если (reg >= UNW_TILEGX_R0 && reg < UNW_TILEGX_R0 + 56)
49   Возвращает &uc->uc_mcontext.gregs[reg - UNW_TILEGX_R0]
50 Иначе
50   Если (reg == UNW_TILEGX_PC)
51     Возвращает &uc->uc_mcontext.pc
52   Иначе
53     Возвращает NULL
```

<a id="sym-1608603"></a>

## tdep_uc_addr

Source/ThirdParty/Android/libunwind/libunwind/src/tilegx/Ginit.c, строка 59 · function

```
HIDDEN void * tdep_uc_addr(ucontext_t * uc,int reg)
```

AST · строки 59–63

```
61 Объявляет — char *addr = uc_addr (uc, reg);
62 Возвращает addr
```

<a id="sym-1608604"></a>

## put_unwind_info

Source/ThirdParty/Android/libunwind/libunwind/src/tilegx/Ginit.c, строка 68 · function

```
void put_unwind_info(unw_addr_space_t as,unw_proc_info_t * proc_info,void * arg)
```

AST · строки 68–71

```
69 Пустое тело функции.
```

<a id="sym-1608605"></a>

## get_dyn_info_list_addr

Source/ThirdParty/Android/libunwind/libunwind/src/tilegx/Ginit.c, строка 74 · function

```
int get_dyn_info_list_addr(unw_addr_space_t as,unw_word_t * dyn_info_list_addr,void * arg)
```

AST · строки 74–85

```
77 Ветка препроцессора — #ifndef UNW_LOCAL_ONLY
78   Операция — # pragma weak _U_dyn_info_list_addr
79   Если (!_U_dyn_info_list_addr)
80     Возвращает -UNW_ENOINFO
83 Записывает в *dyn_info_list_addr значение _U_dyn_info_list_addr ()
84 Возвращает 0
```

<a id="sym-1608606"></a>

## access_mem

Source/ThirdParty/Android/libunwind/libunwind/src/tilegx/Ginit.c, строка 88 · function

```
int access_mem(unw_addr_space_t as,unw_word_t addr,unw_word_t * val,int write,void * arg)
```

AST · строки 88–105

```
91 Если ((long long)addr & (sizeof(unw_word_t) - 1))
92   Возвращает 0
94 Если (write)
96   Вызывает Debug (16, "mem[%llx] <- %llx\n", (long long) addr, (long long) *val)
97   Записывает в *(unw_word_t *) (intptr_t) addr значение *val
99 Иначе
101   Записывает в *val значение *(unw_word_t *) (intptr_t) addr
102   Вызывает Debug (16, "mem[%llx] -> %llx\n", (long long) addr, (long long) *val)
104 Возвращает 0
```

<a id="sym-1608607"></a>

## access_reg

Source/ThirdParty/Android/libunwind/libunwind/src/tilegx/Ginit.c, строка 108 · function

```
int access_reg(unw_addr_space_t as,unw_regnum_t reg,unw_word_t * val,int write,void * arg)
```

AST · строки 108–136

```
111 Объявляет — unw_word_t *addr;
112 Объявляет — ucontext_t *uc = arg;
114 Если (unw_is_fpreg (reg))
115   Переходит к метке — goto badreg;
117 Вызывает Debug (16, "reg = %s\n", unw_regname (reg))
118 Если (!(addr = uc_addr (uc, reg)))
119   Переходит к метке — goto badreg;
121 Если (write)
123   Записывает в *(unw_word_t *) (intptr_t) addr значение (tilegx_reg_t) *val
124   Вызывает Debug (12, "%s <- %llx\n", unw_regname (reg), (long long) *val)
126 Иначе
128   Записывает в *val значение (tilegx_reg_t) *(unw_word_t *) (intptr_t) addr
129   Вызывает Debug (12, "%s -> %llx\n", unw_regname (reg), (long long) *val)
131 Возвращает 0
133 Операция — badreg: Debug (1, "bad register number %u\n", reg);
135 Возвращает -UNW_EBADREG
```

<a id="sym-1608608"></a>

## get_static_proc_name

Source/ThirdParty/Android/libunwind/libunwind/src/tilegx/Ginit.c, строка 139 · function

```
int get_static_proc_name(unw_addr_space_t as,unw_word_t ip,char * buf,size_t buf_len,unw_word_t * offp,void * arg)
```

AST · строки 139–144

```
143 Возвращает elf_w (get_proc_name) (as, getpid (), ip, buf, buf_len, offp)
```

<a id="sym-1608609"></a>

## tilegx_local_addr_space_init

Source/ThirdParty/Android/libunwind/libunwind/src/tilegx/Ginit.c, строка 147 · function

```
void tilegx_local_addr_space_init(void)
```

AST · строки 147–164

```
149 Вызывает memset (&local_addr_space, 0, sizeof (local_addr_space))
150 Записывает в local_addr_space.big_endian значение target_is_big_endian()
152 Записывает в local_addr_space.abi значение UNW_TILEGX_ABI_N64
153 Записывает в local_addr_space.addr_size значение sizeof (void *)
154 Записывает в local_addr_space.caching_policy значение UNWI_DEFAULT_CACHING_POLICY
155 Записывает в local_addr_space.acc.find_proc_info значение dwarf_find_proc_info
156 Записывает в local_addr_space.acc.put_unwind_info значение put_unwind_info
157 Записывает в local_addr_space.acc.get_dyn_info_list_addr значение get_dyn_info_list_addr
158 Записывает в local_addr_space.acc.access_mem значение access_mem
159 Записывает в local_addr_space.acc.access_reg значение access_reg
160 Записывает в local_addr_space.acc.access_fpreg значение NULL
161 Записывает в local_addr_space.acc.resume значение tilegx_local_resume
162 Записывает в local_addr_space.acc.get_proc_name значение get_static_proc_name
163 Вызывает unw_flush_cache (&local_addr_space, 0, 0)
```

<a id="sym-1608610"></a>

## unw_init_local

Source/ThirdParty/Android/libunwind/libunwind/src/tilegx/Ginit_local.c, строка 32 · function

```
int unw_init_local(unw_cursor_t * cursor,ucontext_t * uc)
```

AST · строки 32–35

```
34 Возвращает -UNW_EINVAL
```

<a id="sym-1608611"></a>

## unw_init_local_common

Source/ThirdParty/Android/libunwind/libunwind/src/tilegx/Ginit_local.c, строка 40 · function

```
int unw_init_local_common(unw_cursor_t * cursor,ucontext_t * uc,unsigned use_prev_instr)
```

AST · строки 40–55

```
42 Объявляет — struct cursor *c = (struct cursor *) cursor;
44 Если (!atomic_load(&tdep_init_done))
45   Вызывает tdep_init ()
47 Вызывает memset(c, 0, sizeof(unw_cursor_t))
49 Вызывает Debug (1, "(cursor=%p)\n", c)
51 Записывает в c->dwarf.as значение unw_local_addr_space
53 Записывает в c->dwarf.as_arg значение uc
54 Возвращает common_init (c, use_prev_instr)
```

<a id="sym-1608612"></a>

## unw_init_local

Source/ThirdParty/Android/libunwind/libunwind/src/tilegx/Ginit_local.c, строка 58 · function

```
int unw_init_local(unw_cursor_t * cursor,ucontext_t * uc)
```

Возвращает результат unw_init_local_common с аргументами cursor, uc, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает unw_init_local_common(cursor, uc, 1)
```

<a id="sym-1608613"></a>

## unw_init_local2

Source/ThirdParty/Android/libunwind/libunwind/src/tilegx/Ginit_local.c, строка 64 · function

```
int unw_init_local2(unw_cursor_t * cursor,ucontext_t * uc,int flag)
```

AST · строки 64–78

```
66 Если (!flag)
68   Возвращает unw_init_local_common(cursor, uc, 1)
70 Иначе
70   Если (flag == UNW_INIT_SIGNAL_FRAME)
72     Возвращает unw_init_local_common(cursor, uc, 0)
74   Иначе
76     Возвращает -UNW_EINVAL
```

<a id="sym-1608614"></a>

## unw_init_remote

Source/ThirdParty/Android/libunwind/libunwind/src/tilegx/Ginit_remote.c, строка 30 · function

```
int unw_init_remote(unw_cursor_t * cursor,unw_addr_space_t as,void * as_arg)
```

AST · строки 30–47

```
32 Ветка препроцессора — #ifdef UNW_LOCAL_ONLY
33   Возвращает -UNW_EINVAL
34   Ветка препроцессора — #else /* !UNW_LOCAL_ONLY */
35     Объявляет — struct cursor *c = (struct cursor *) cursor;
37     Если (!atomic_load(&tdep_init_done))
38       Вызывает tdep_init ()
40     Вызывает Debug (1, "(cursor=%p)\n", c)
42     Записывает в c->dwarf.as значение as
43     Записывает в c->dwarf.as_arg значение as_arg
45     Возвращает common_init (c, 0)
```

<a id="sym-1608615"></a>

## unw_is_signal_frame

Source/ThirdParty/Android/libunwind/libunwind/src/tilegx/Gis_signal_frame.c, строка 44 · function

```
int unw_is_signal_frame(unw_cursor_t * cursor)
```

AST · строки 44–75

```
46 Объявляет — struct cursor *c = (struct cursor*) cursor;
47 Объявляет — unw_word_t w0, w1, ip;
48 Объявляет — unw_addr_space_t as;
49 Объявляет — unw_accessors_t *a;
50 Объявляет — void *arg;
51 Объявляет — int ret;
53 Записывает в as значение c->dwarf.as
54 Записывает в a значение unw_get_accessors_int (as)
55 Записывает в arg значение c->dwarf.as_arg
57 Записывает в ip значение c->dwarf.ip
59 Если (!ip || !a->access_mem || (ip & (sizeof(unw_word_t) - 1)))
60   Возвращает 0
62 Если ((ret = (*a->access_mem) (as, ip, &w0, 0, arg)) < 0)
63   Возвращает ret
65 Если ((ret = (*a->access_mem) (as, ip + 8, &w1, 0, arg)) < 0)
66   Возвращает ret
69 Если (w0 == MOVELI_R10_RT_SIGRETURN && w1 == SWINT1)
72   Возвращает 1
74 Возвращает 0
```

<a id="sym-1608616"></a>

## tilegx_handle_signal_frame

Source/ThirdParty/Android/libunwind/libunwind/src/tilegx/Gis_signal_frame.c, строка 79 · function

```
HIDDEN int tilegx_handle_signal_frame(unw_cursor_t * cursor)
```

AST · строки 79–118

```
81 Объявляет — int i;
82 Объявляет — struct cursor *c = (struct cursor *) cursor;
83 Объявляет — unw_word_t sc_addr, sp, sp_addr = c->dwarf.cfa;
84 Объявляет — struct dwarf_loc sp_loc = DWARF_LOC (sp_addr, 0);
85 Объявляет — int ret;
87 Если ((ret = dwarf_get (&c->dwarf, sp_loc, &sp)) < 0)
88   Возвращает -UNW_EUNSPEC
92 Записывает в c->sigcontext_sp значение c->dwarf.cfa
93 Записывает в c->sigcontext_pc значение c->dwarf.ip
95 Записывает в c->sigcontext_addr значение sp_addr + sizeof (siginfo_t) + C_ABI_SAVE_AREA_SIZE
97 Записывает в sc_addr значение c->sigcontext_addr + LINUX_UC_MCONTEXT_OFF
99 Цикл — for (i = 0; i < DWARF_NUM_PRESERVED_REGS; ++i)
100   Записывает в c->dwarf.loc[i] значение DWARF_NULL_LOC
106 Операция — #define SC_REG_OFFSET(X) (8 * X)
108 Цикл — for (i = UNW_TILEGX_R0; i <= UNW_TILEGX_R55; i++)
110   Записывает в c->dwarf.loc[i] значение DWARF_LOC (sc_addr + SC_REG_OFFSET(i), 0)
114 Вызывает dwarf_get (&c->dwarf, c->dwarf.loc[UNW_TILEGX_R54], &c->dwarf.cfa)
115 Вызывает dwarf_get (&c->dwarf, c->dwarf.loc[UNW_TILEGX_R55], &c->dwarf.ip)
117 Возвращает 1
```

<a id="sym-1608617"></a>

## unw_reg_states_iterate

Source/ThirdParty/Android/libunwind/libunwind/src/tilegx/Greg_states_iterate.c, строка 31 · function

```
int unw_reg_states_iterate(unw_cursor_t * cursor,unw_reg_states_callback cb,void * token)
```

AST · строки 31–37

```
34 Объявляет — struct cursor *c = (struct cursor *) cursor;
36 Возвращает dwarf_reg_states_iterate (&c->dwarf, cb, token)
```

<a id="sym-1608618"></a>

## tdep_access_reg

Source/ThirdParty/Android/libunwind/libunwind/src/tilegx/Gregs.c, строка 29 · function

```
HIDDEN int tdep_access_reg(struct cursor * c,unw_regnum_t reg,unw_word_t * valp,int write)
```

AST · строки 29–68

```
32 Объявляет — dwarf_loc_t loc = DWARF_NULL_LOC;
34 Если (reg == UNW_TILEGX_R54 && !write)
36   Записывает в reg значение UNW_TILEGX_CFA
39 Если (reg <= UNW_TILEGX_R55)
40   Записывает в loc значение c->dwarf.loc[reg - UNW_TILEGX_R0]
41 Иначе
41   Если (reg == UNW_TILEGX_CFA)
43     Если (write)
44       Возвращает -UNW_EREADONLYREG
45     Записывает в *valp значение c->dwarf.cfa
46     Возвращает 0
48   Иначе
50     Вызывает Debug (1, "bad register number %u\n", reg)
51     Возвращает -UNW_EBADREG
54 Если (write)
56   Если (ci->dwarf.use_prev_instr == 0)
57     Если (reg == UNW_TILEGX_PC)
58       Записывает в c->dwarf.ip значение *valp
60   Иначе
61     Если (reg == UNW_TILEGX_R55)
62       Записывает в c->dwarf.ip значение *valp
64   Возвращает dwarf_put (&c->dwarf, loc, *valp)
66 Иначе
67   Возвращает dwarf_get (&c->dwarf, loc, valp)
```

<a id="sym-1608619"></a>

## tdep_access_fpreg

Source/ThirdParty/Android/libunwind/libunwind/src/tilegx/Gregs.c, строка 71 · function

```
HIDDEN int tdep_access_fpreg(struct cursor * c,unw_regnum_t reg,unw_fpreg_t * valp,int write)
```

AST · строки 71–76

```
74 Вызывает Debug (1, "bad register number %u\n", reg)
75 Возвращает -UNW_EBADREG
```

<a id="sym-1608620"></a>

## tilegx_local_resume

Source/ThirdParty/Android/libunwind/libunwind/src/tilegx/Gresume.c, строка 34 · function

```
HIDDEN int tilegx_local_resume(unw_addr_space_t as,unw_cursor_t * cursor,void * arg)
```

AST · строки 34–43

```
36 Объявляет — int i;
37 Объявляет — struct cursor *c = (struct cursor *) cursor;
38 Объявляет — ucontext_t *uc = c->dwarf.as_arg;
40 Вызывает Debug (1, "(cursor=%p\n", c)
42 Возвращает setcontext(uc)
```

<a id="sym-1608621"></a>

## establish_machine_state

Source/ThirdParty/Android/libunwind/libunwind/src/tilegx/Gresume.c, строка 48 · function

```
void establish_machine_state(struct cursor * c)
```

AST · строки 48–73

```
50 Объявляет — unw_addr_space_t as = c->dwarf.as;
51 Объявляет — void *arg = c->dwarf.as_arg;
52 Объявляет — unw_fpreg_t fpval;
53 Объявляет — unw_word_t val;
54 Объявляет — int reg;
56 Вызывает Debug (8, "copying out cursor state\n")
58 Цикл — for (reg = 0; reg <= UNW_REG_LAST; ++reg)
60   Вызывает Debug (16, "copying %s %d\n", unw_regname (reg), reg)
62   Если (unw_is_fpreg (reg))
64     Вызывает Debug (1, "no fp!")
65     Вызывает abort ()
67   Иначе
69     Если (tdep_access_reg (c, reg, &val, 0) >= 0)
70       Вызывает as->acc.access_reg (as, reg, &val, 1, arg)
```

<a id="sym-1608622"></a>

## unw_resume

Source/ThirdParty/Android/libunwind/libunwind/src/tilegx/Gresume.c, строка 76 · function

```
int unw_resume(unw_cursor_t * cursor)
```

AST · строки 76–94

```
78 Объявляет — struct cursor *c = (struct cursor *) cursor;
80 Вызывает Debug (1, "(cursor=%p) ip=0x%lx\n", c, c->dwarf.ip)
82 Если (!c->dwarf.ip)
86   Вызывает Debug (1, "refusing to resume execution at address 0\n")
87   Возвращает -UNW_EINVAL
90 Вызывает establish_machine_state (c)
92 Возвращает (*c->dwarf.as->acc.resume) (c->dwarf.as, (unw_cursor_t *) c, c->dwarf.as_arg)
```

<a id="sym-1608623"></a>

## unw_step

Source/ThirdParty/Android/libunwind/libunwind/src/tilegx/Gstep.c, строка 30 · function

```
int unw_step(unw_cursor_t * cursor)
```

AST · строки 30–53

```
32 Объявляет — struct cursor *c = (struct cursor *) cursor;
33 Объявляет — int ret;
35 Вызывает Debug (1, "(cursor=%p, ip=0x%016lx, sp=0x%016lx)\n", c, c->dwarf.ip, c->dwarf.cfa)
39 Если (unw_is_signal_frame (cursor) > 0)
40   Возвращает tilegx_handle_signal_frame (cursor)
43 Записывает в ret значение dwarf_step (&c->dwarf)
45 Если (unlikely (ret == -UNW_ESTOPUNWIND))
46   Возвращает ret
49 Если (unlikely (ret < 0))
50   Возвращает 0
52 Возвращает (c->dwarf.ip == 0) ? 0 : 1
```

<a id="sym-1608624"></a>

## main

Source/ThirdParty/Android/libunwind/libunwind/src/tilegx/gen-offsets.c, строка 12 · function

```
int main(void)
```

AST · строки 12–30

```
14 Вызывает printf ( "/* Linux-specific definitions: */\n\n" "/* Define various structure offsets to simplify cross-compilation.  */\n\n" "/* Offsets for TILEGX Linux \"ucontext_t\":  */\n\n")
21 Вызывает UC ("FLAGS", uc_flags)
22 Вызывает UC ("LINK", uc_link)
23 Вызывает UC ("STACK", uc_stack)
24 Вызывает UC ("MCONTEXT", uc_mcontext)
25 Вызывает UC ("SIGMASK", uc_sigmask)
27 Вызывает UC ("MCONTEXT_GREGS", uc_mcontext.gregs)
29 Возвращает 0
```

<a id="sym-1608625"></a>

## unw_is_fpreg

Source/ThirdParty/Android/libunwind/libunwind/src/tilegx/is_fpreg.c, строка 30 · function

```
int unw_is_fpreg(int regnum)
```

AST · строки 30–33

```
32 Возвращает 0
```

<a id="sym-1608626"></a>

## unw_regname

Source/ThirdParty/Android/libunwind/libunwind/src/tilegx/regname.c, строка 49 · function

```
const char * unw_regname(unw_regnum_t reg)
```

AST · строки 49–55

```
51 Если (reg < (unw_regnum_t) ARRAY_SIZE (regname))
52   Возвращает regname[reg]
53 Иначе
54   Возвращает "???"
```

<a id="sym-1608627"></a>

## _Unwind_Backtrace

Source/ThirdParty/Android/libunwind/libunwind/src/unwind/Backtrace.c, строка 29 · function

```
_Unwind_Reason_Code _Unwind_Backtrace(_Unwind_Trace_Fn trace,void * trace_parameter)
```

AST · строки 29–53

```
31 Объявляет — struct _Unwind_Context context;
32 Объявляет — unw_context_t uc;
33 Объявляет — int ret;
35 Если (_Unwind_InitContext (&context, &uc) < 0)
36   Возвращает _URC_FATAL_PHASE1_ERROR
40 Цикл с условием — while (1)
42   Если ((ret = unw_step (&context.cursor)) <= 0)
44     Если (ret == 0)
45       Возвращает _URC_END_OF_STACK
46     Иначе
47       Возвращает _URC_FATAL_PHASE1_ERROR
50   Если ((*trace) (&context, trace_parameter) != _URC_NO_REASON)
51     Возвращает _URC_FATAL_PHASE1_ERROR
```

<a id="sym-1608628"></a>

## __libunwind_Unwind_Backtrace

Source/ThirdParty/Android/libunwind/libunwind/src/unwind/Backtrace.c, строка 55 · prototype

```
_Unwind_Reason_Code __libunwind_Unwind_Backtrace(_Unwind_Trace_Fn,void *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1608629"></a>

## _Unwind_DeleteException

Source/ThirdParty/Android/libunwind/libunwind/src/unwind/DeleteException.c, строка 29 · function

```
void _Unwind_DeleteException(struct _Unwind_Exception * exception_object)
```

AST · строки 29–35

```
31 Объявляет — _Unwind_Exception_Cleanup_Fn cleanup = exception_object->exception_cleanup;
33 Если (cleanup)
34   Вызывает (*cleanup) (_URC_FOREIGN_EXCEPTION_CAUGHT, exception_object)
```

<a id="sym-1608630"></a>

## __libunwind_Unwind_DeleteException

Source/ThirdParty/Android/libunwind/libunwind/src/unwind/DeleteException.c, строка 37 · prototype

```
void __libunwind_Unwind_DeleteException(struct _Unwind_Exception *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1608631"></a>

## _Unwind_FindEnclosingFunction

Source/ThirdParty/Android/libunwind/libunwind/src/unwind/FindEnclosingFunction.c, строка 29 · function

```
void * _Unwind_FindEnclosingFunction(void * ip)
```

AST · строки 29–39

```
31 Объявляет — unw_proc_info_t pi;
33 Если (unw_get_proc_info_by_ip (unw_local_addr_space, (unw_word_t) (uintptr_t) ip, &pi, 0) < 0)
36   Возвращает NULL
38 Возвращает (void *) (uintptr_t) pi.start_ip
```

<a id="sym-1608632"></a>

## __libunwind_Unwind_FindEnclosingFunction

Source/ThirdParty/Android/libunwind/libunwind/src/unwind/FindEnclosingFunction.c, строка 41 · prototype

```
void * __libunwind_Unwind_FindEnclosingFunction(void *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1608633"></a>

## _Unwind_ForcedUnwind

Source/ThirdParty/Android/libunwind/libunwind/src/unwind/ForcedUnwind.c, строка 29 · function

```
_Unwind_Reason_Code _Unwind_ForcedUnwind(struct _Unwind_Exception * exception_object,_Unwind_Stop_Fn stop,void * stop_parameter)
```

AST · строки 29–48

```
32 Объявляет — struct _Unwind_Context context;
33 Объявляет — unw_context_t uc;
38 Если (!stop)
39   Возвращает _URC_FATAL_PHASE2_ERROR
41 Если (_Unwind_InitContext (&context, &uc) < 0)
42   Возвращает _URC_FATAL_PHASE2_ERROR
44 Записывает в exception_object->private_1 значение (unsigned long) stop
45 Записывает в exception_object->private_2 значение (unsigned long) stop_parameter
47 Возвращает _Unwind_Phase2 (exception_object, &context)
```

<a id="sym-1608634"></a>

## __libunwind_Unwind_ForcedUnwind

Source/ThirdParty/Android/libunwind/libunwind/src/unwind/ForcedUnwind.c, строка 50 · prototype

```
_Unwind_Reason_Code __libunwind_Unwind_ForcedUnwind(struct _Unwind_Exception *,_Unwind_Stop_Fn,void *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1608635"></a>

## _Unwind_GetBSP

Source/ThirdParty/Android/libunwind/libunwind/src/unwind/GetBSP.c, строка 29 · function

```
unsigned long _Unwind_GetBSP(struct _Unwind_Context * context)
```

AST · строки 29–39

```
31 Ветка препроцессора — #ifdef UNW_TARGET_IA64
32   Объявляет — unw_word_t val;
34   Вызывает unw_get_reg (&context->cursor, UNW_IA64_BSP, &val)
35   Возвращает val
36   Ветка препроцессора — #else
37     Возвращает 0
```

<a id="sym-1608636"></a>

## __libunwind_Unwind_GetBSP

Source/ThirdParty/Android/libunwind/libunwind/src/unwind/GetBSP.c, строка 41 · prototype

```
unsigned long __libunwind_Unwind_GetBSP(struct _Unwind_Context *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1608637"></a>

## _Unwind_GetCFA

Source/ThirdParty/Android/libunwind/libunwind/src/unwind/GetCFA.c, строка 29 · function

```
unsigned long _Unwind_GetCFA(struct _Unwind_Context * context)
```

AST · строки 29–35

```
31 Объявляет — unw_word_t val;
33 Вызывает unw_get_reg (&context->cursor, UNW_REG_SP, &val)
34 Возвращает val
```

<a id="sym-1608638"></a>

## __libunwind_Unwind_GetCFA

Source/ThirdParty/Android/libunwind/libunwind/src/unwind/GetCFA.c, строка 37 · prototype

```
unsigned long __libunwind_Unwind_GetCFA(struct _Unwind_Context *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1608639"></a>

## _Unwind_GetDataRelBase

Source/ThirdParty/Android/libunwind/libunwind/src/unwind/GetDataRelBase.c, строка 29 · function

```
unsigned long _Unwind_GetDataRelBase(struct _Unwind_Context * context)
```

AST · строки 29–36

```
31 Объявляет — unw_proc_info_t pi;
33 Записывает в pi.gp значение 0
34 Вызывает unw_get_proc_info (&context->cursor, &pi)
35 Возвращает pi.gp
```

<a id="sym-1608640"></a>

## __libunwind_Unwind_GetDataRelBase

Source/ThirdParty/Android/libunwind/libunwind/src/unwind/GetDataRelBase.c, строка 38 · prototype

```
unsigned long __libunwind_Unwind_GetDataRelBase(struct _Unwind_Context *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1608641"></a>

## _Unwind_GetGR

Source/ThirdParty/Android/libunwind/libunwind/src/unwind/GetGR.c, строка 29 · function

```
unsigned long _Unwind_GetGR(struct _Unwind_Context * context,int index)
```

AST · строки 29–40

```
31 Объявляет — unw_word_t val;
33 Если (index == UNW_REG_SP && context->end_of_stack)
36   Возвращает 0
38 Вызывает unw_get_reg (&context->cursor, index, &val)
39 Возвращает val
```

<a id="sym-1608642"></a>

## __libunwind_Unwind_GetGR

Source/ThirdParty/Android/libunwind/libunwind/src/unwind/GetGR.c, строка 42 · prototype

```
unsigned long __libunwind_Unwind_GetGR(struct _Unwind_Context *,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1608643"></a>

## _Unwind_GetIP

Source/ThirdParty/Android/libunwind/libunwind/src/unwind/GetIP.c, строка 29 · function

```
unsigned long _Unwind_GetIP(struct _Unwind_Context * context)
```

AST · строки 29–35

```
31 Объявляет — unw_word_t val;
33 Вызывает unw_get_reg (&context->cursor, UNW_REG_IP, &val)
34 Возвращает val
```

<a id="sym-1608644"></a>

## __libunwind_Unwind_GetIP

Source/ThirdParty/Android/libunwind/libunwind/src/unwind/GetIP.c, строка 37 · prototype

```
unsigned long __libunwind_Unwind_GetIP(struct _Unwind_Context *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1608645"></a>

## _Unwind_GetIPInfo

Source/ThirdParty/Android/libunwind/libunwind/src/unwind/GetIPInfo.c, строка 32 · function

```
unsigned long _Unwind_GetIPInfo(struct _Unwind_Context * context,int * ip_before_insn)
```

AST · строки 32–39

```
34 Объявляет — unw_word_t val;
36 Вызывает unw_get_reg (&context->cursor, UNW_REG_IP, &val)
37 Записывает в *ip_before_insn значение unw_is_signal_frame (&context->cursor)
38 Возвращает val
```

<a id="sym-1608646"></a>

## __libunwind_Unwind_GetIPInfo

Source/ThirdParty/Android/libunwind/libunwind/src/unwind/GetIPInfo.c, строка 41 · prototype

```
unsigned long __libunwind_Unwind_GetIPInfo(struct _Unwind_Context *,int *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1608647"></a>

## _Unwind_GetLanguageSpecificData

Source/ThirdParty/Android/libunwind/libunwind/src/unwind/GetLanguageSpecificData.c, строка 29 · function

```
unsigned long _Unwind_GetLanguageSpecificData(struct _Unwind_Context * context)
```

AST · строки 29–36

```
31 Объявляет — unw_proc_info_t pi;
33 Записывает в pi.lsda значение 0
34 Вызывает unw_get_proc_info (&context->cursor, &pi)
35 Возвращает pi.lsda
```

<a id="sym-1608648"></a>

## __libunwind_Unwind_GetLanguageSpecificData

Source/ThirdParty/Android/libunwind/libunwind/src/unwind/GetLanguageSpecificData.c, строка 39 · prototype

```
unsigned long __libunwind_Unwind_GetLanguageSpecificData(struct _Unwind_Context *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1608649"></a>

## _Unwind_GetRegionStart

Source/ThirdParty/Android/libunwind/libunwind/src/unwind/GetRegionStart.c, строка 29 · function

```
unsigned long _Unwind_GetRegionStart(struct _Unwind_Context * context)
```

AST · строки 29–36

```
31 Объявляет — unw_proc_info_t pi;
33 Записывает в pi.start_ip значение 0
34 Вызывает unw_get_proc_info (&context->cursor, &pi)
35 Возвращает pi.start_ip
```

<a id="sym-1608650"></a>

## __libunwind_Unwind_GetRegionStart

Source/ThirdParty/Android/libunwind/libunwind/src/unwind/GetRegionStart.c, строка 38 · prototype

```
unsigned long __libunwind_Unwind_GetRegionStart(struct _Unwind_Context *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1608651"></a>

## _Unwind_GetTextRelBase

Source/ThirdParty/Android/libunwind/libunwind/src/unwind/GetTextRelBase.c, строка 29 · function

```
unsigned long _Unwind_GetTextRelBase(struct _Unwind_Context * context)
```

AST · строки 29–32

```
31 Возвращает 0
```

<a id="sym-1608652"></a>

## __libunwind_Unwind_GetTextRelBase

Source/ThirdParty/Android/libunwind/libunwind/src/unwind/GetTextRelBase.c, строка 34 · prototype

```
unsigned long __libunwind_Unwind_GetTextRelBase(struct _Unwind_Context *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1608653"></a>

## _Unwind_RaiseException

Source/ThirdParty/Android/libunwind/libunwind/src/unwind/RaiseException.c, строка 29 · function

```
_Unwind_Reason_Code _Unwind_RaiseException(struct _Unwind_Exception * exception_object)
```

AST · строки 29–99

```
31 Объявляет — uint64_t exception_class = exception_object->exception_class;
32 Объявляет — _Unwind_Personality_Fn personality;
33 Объявляет — struct _Unwind_Context context;
34 Объявляет — _Unwind_Reason_Code reason;
35 Объявляет — unw_proc_info_t pi;
36 Объявляет — unw_context_t uc;
37 Объявляет — unw_word_t ip;
38 Объявляет — int ret;
40 Вызывает Debug (1, "(exception_object=%p)\n", exception_object)
42 Если (_Unwind_InitContext (&context, &uc) < 0)
43   Возвращает _URC_FATAL_PHASE1_ERROR
47 Цикл с условием — while (1)
49   Если ((ret = unw_step (&context.cursor)) <= 0)
51     Если (ret == 0)
53       Вызывает Debug (1, "no handler found\n")
54       Возвращает _URC_END_OF_STACK
56     Иначе
57       Возвращает _URC_FATAL_PHASE1_ERROR
60   Если (unw_get_proc_info (&context.cursor, &pi) < 0)
61     Возвращает _URC_FATAL_PHASE1_ERROR
63   Записывает в personality значение (_Unwind_Personality_Fn) (uintptr_t) pi.handler
64   Если (personality)
66     Записывает в reason значение (*personality) (_U_VERSION, _UA_SEARCH_PHASE, exception_class, exception_object, &context)
69     Если (reason != _URC_CONTINUE_UNWIND)
71       Если (reason == _URC_HANDLER_FOUND)
72         Выходит из ближайшего цикла или switch — break;
73       Иначе
75         Вызывает Debug (1, "personality returned %d\n", reason)
76         Возвращает _URC_FATAL_PHASE1_ERROR
87 Если (unw_get_reg (&context.cursor, UNW_REG_IP, &ip) < 0)
88   Возвращает _URC_FATAL_PHASE1_ERROR
89 Записывает в exception_object->private_1 значение 0
90 Записывает в exception_object->private_2 значение ip
92 Вызывает Debug (1, "found handler for IP=%lx; entering cleanup phase\n", (long) ip)
95 Если (unw_init_local (&context.cursor, &uc) < 0)
96   Возвращает _URC_FATAL_PHASE1_ERROR
98 Возвращает _Unwind_Phase2 (exception_object, &context)
```

<a id="sym-1608654"></a>

## __libunwind_Unwind_RaiseException

Source/ThirdParty/Android/libunwind/libunwind/src/unwind/RaiseException.c, строка 102 · prototype

```
_Unwind_Reason_Code __libunwind_Unwind_RaiseException(struct _Unwind_Exception *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1608655"></a>

## _Unwind_Resume

Source/ThirdParty/Android/libunwind/libunwind/src/unwind/Resume.c, строка 29 · function

```
void _Unwind_Resume(struct _Unwind_Exception * exception_object)
```

AST · строки 29–39

```
31 Объявляет — struct _Unwind_Context context;
32 Объявляет — unw_context_t uc;
34 Если (_Unwind_InitContext (&context, &uc) < 0)
35   Вызывает abort ()
37 Вызывает _Unwind_Phase2 (exception_object, &context)
38 Вызывает abort ()
```

<a id="sym-1608656"></a>

## __libunwind_Unwind_Resume

Source/ThirdParty/Android/libunwind/libunwind/src/unwind/Resume.c, строка 41 · prototype

```
void __libunwind_Unwind_Resume(struct _Unwind_Exception *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1608657"></a>

## _Unwind_Resume_or_Rethrow

Source/ThirdParty/Android/libunwind/libunwind/src/unwind/Resume_or_Rethrow.c, строка 29 · function

```
_Unwind_Reason_Code _Unwind_Resume_or_Rethrow(struct _Unwind_Exception * exception_object)
```

AST · строки 29–43

```
31 Объявляет — struct _Unwind_Context context;
32 Объявляет — unw_context_t uc;
34 Если (exception_object->private_1)
36   Если (_Unwind_InitContext (&context, &uc) < 0)
37     Возвращает _URC_FATAL_PHASE2_ERROR
39   Возвращает _Unwind_Phase2 (exception_object, &context)
41 Иначе
42   Возвращает _Unwind_RaiseException (exception_object)
```

<a id="sym-1608658"></a>

## __libunwind_Unwind_Resume_or_Rethrow

Source/ThirdParty/Android/libunwind/libunwind/src/unwind/Resume_or_Rethrow.c, строка 46 · prototype

```
_Unwind_Reason_Code __libunwind_Unwind_Resume_or_Rethrow(struct _Unwind_Exception *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1608659"></a>

## _Unwind_SetGR

Source/ThirdParty/Android/libunwind/libunwind/src/unwind/SetGR.c, строка 32 · function

```
void _Unwind_SetGR(struct _Unwind_Context * context,int index,unsigned long new_value)
```

AST · строки 32–44

```
35 Ветка препроцессора — #ifdef UNW_TARGET_X86
36   Записывает в index значение dwarf_to_unw_regnum(index)
38 Вызывает unw_set_reg (&context->cursor, index, new_value)
39 Ветка препроцессора — #ifdef UNW_TARGET_IA64
40   Если (index >= UNW_IA64_GR && index <= UNW_IA64_GR + 127)
42     Вызывает unw_set_reg (&context->cursor, UNW_IA64_NAT + (index - UNW_IA64_GR), 0)
```

<a id="sym-1608660"></a>

## __libunwind_Unwind_SetGR

Source/ThirdParty/Android/libunwind/libunwind/src/unwind/SetGR.c, строка 46 · prototype

```
void __libunwind_Unwind_SetGR(struct _Unwind_Context *,int,unsigned long)
```

Реализация для этой записи пока не установлена.

<a id="sym-1608661"></a>

## _Unwind_SetIP

Source/ThirdParty/Android/libunwind/libunwind/src/unwind/SetIP.c, строка 29 · function

```
void _Unwind_SetIP(struct _Unwind_Context * context,unsigned long new_value)
```

AST · строки 29–32

```
31 Вызывает unw_set_reg (&context->cursor, UNW_REG_IP, new_value)
```

<a id="sym-1608662"></a>

## __libunwind_Unwind_SetIP

Source/ThirdParty/Android/libunwind/libunwind/src/unwind/SetIP.c, строка 34 · prototype

```
void __libunwind_Unwind_SetIP(struct _Unwind_Context *,unsigned long)
```

Реализация для этой записи пока не установлена.

<a id="sym-1608663"></a>

## getpagesize

Source/ThirdParty/Android/libunwind/libunwind/src/win/pal-single-threaded.c, строка 39 · function

```
int getpagesize(void)
```

AST · строки 39–44

```
43 Возвращает 4096
```

<a id="sym-1608664"></a>

## sysconf

Source/ThirdParty/Android/libunwind/libunwind/src/win/pal-single-threaded.c, строка 46 · function

```
long sysconf(int name)
```

AST · строки 46–55

```
48 Если (name == _SC_PAGESIZE)
50   Возвращает getpagesize()
53 Записывает в errno значение EINVAL
54 Возвращает -1
```

<a id="sym-1608665"></a>

## mmap

Source/ThirdParty/Android/libunwind/libunwind/src/win/pal-single-threaded.c, строка 57 · function

```
void * mmap(void * addr,size_t length,int prot,int flags,int fd,size_t offset)
```

AST · строки 57–64

```
60 Если ((flags & MAP_ANONYMOUS) == 0)
61   Возвращает MAP_FAILED
63 Возвращает calloc(1, length)
```

<a id="sym-1608666"></a>

## munmap

Source/ThirdParty/Android/libunwind/libunwind/src/win/pal-single-threaded.c, строка 66 · function

```
int munmap(void * addr,size_t length)
```

AST · строки 66–70

```
68 Вызывает free(addr)
69 Возвращает 0
```

<a id="sym-1608667"></a>

## pthread_key_create

Source/ThirdParty/Android/libunwind/libunwind/src/win/pal-single-threaded.c, строка 72 · function

```
int pthread_key_create(pthread_key_t * key,void (* destroy)(void *))
```

AST · строки 72–76

```
75 Возвращает 0
```

<a id="sym-1608668"></a>

## pthread_setspecific

Source/ThirdParty/Android/libunwind/libunwind/src/win/pal-single-threaded.c, строка 78 · function

```
int pthread_setspecific(pthread_key_t key,const void * value)
```

AST · строки 78–82

```
81 Возвращает 0
```

<a id="sym-1608669"></a>

## pthread_mutex_init

Source/ThirdParty/Android/libunwind/libunwind/src/win/pal-single-threaded.c, строка 84 · function

```
int pthread_mutex_init(pthread_mutex_t * mutex,const pthread_mutexattr_t * attr)
```

AST · строки 84–89

```
88 Возвращает 0
```

<a id="sym-1608670"></a>

## pthread_mutex_lock

Source/ThirdParty/Android/libunwind/libunwind/src/win/pal-single-threaded.c, строка 91 · function

```
int pthread_mutex_lock(pthread_mutex_t * mutex)
```

AST · строки 91–96

```
95 Возвращает 0
```

<a id="sym-1608671"></a>

## pthread_mutex_unlock

Source/ThirdParty/Android/libunwind/libunwind/src/win/pal-single-threaded.c, строка 98 · function

```
int pthread_mutex_unlock(pthread_mutex_t * mutex)
```

AST · строки 98–103

```
102 Возвращает 0
```

<a id="sym-1608672"></a>

## pthread_once

Source/ThirdParty/Android/libunwind/libunwind/src/win/pal-single-threaded.c, строка 105 · function

```
int pthread_once(pthread_once_t * control,void (* init)(void))
```

AST · строки 105–118

```
107 Если (control == 0)
108   Возвращает -1
112 Если (*control != PTHREAD_ONCE_INIT)
114   Вызывает (*init)()
115   Записывает в *control значение ~PTHREAD_ONCE_INIT
117 Возвращает 0
```

<a id="sym-1608673"></a>

## sigfillset

Source/ThirdParty/Android/libunwind/libunwind/src/win/pal-single-threaded.c, строка 120 · function

```
int sigfillset(sigset_t * set)
```

AST · строки 120–123

```
122 Возвращает 0
```

<a id="sym-1608674"></a>

## read

Source/ThirdParty/Android/libunwind/libunwind/src/win/pal-single-threaded.c, строка 125 · function

```
ssize_t read(int fd,void * buf,size_t count)
```

AST · строки 125–130

```
129 Возвращает -1
```

<a id="sym-1608675"></a>

## write

Source/ThirdParty/Android/libunwind/libunwind/src/win/pal-single-threaded.c, строка 132 · function

```
ssize_t write(int fd,const void * buf,size_t nbyte)
```

AST · строки 132–137

```
136 Возвращает -1
```

<a id="sym-1608676"></a>

## close

Source/ThirdParty/Android/libunwind/libunwind/src/win/pal-single-threaded.c, строка 139 · function

```
int close(int fd)
```

AST · строки 139–144

```
143 Возвращает -1
```

<a id="sym-1608677"></a>

## unw_get_accessors_int

Source/ThirdParty/Android/libunwind/libunwind/src/win/pal-single-threaded.c, строка 147 · function

```
unw_accessors_t * unw_get_accessors_int(unw_addr_space_t as)
```

Возвращает результат unw_get_accessors с аргументами as. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 147–150

```
149 Возвращает unw_get_accessors(as)
```

<a id="sym-1608678"></a>

## stat

Source/ThirdParty/Android/libunwind/libunwind/src/win/pal-single-threaded.c, строка 152 · function

```
int stat(const char * path,struct stat * buf)
```

AST · строки 152–155

```
154 Возвращает 0
```

<a id="sym-1608679"></a>

## fstat

Source/ThirdParty/Android/libunwind/libunwind/src/win/pal-single-threaded.c, строка 157 · function

```
int fstat(int fd,struct stat * buf)
```

AST · строки 157–160

```
159 Возвращает 0
```

<a id="sym-1608680"></a>

## unw_apply_reg_state

Source/ThirdParty/Android/libunwind/libunwind/src/x86/Gapply_reg_state.c, строка 31 · function

```
int unw_apply_reg_state(unw_cursor_t * cursor,void * reg_states_data)
```

AST · строки 31–37

```
34 Объявляет — struct cursor *c = (struct cursor *) cursor;
36 Возвращает dwarf_apply_reg_state (&c->dwarf, (dwarf_reg_state_t *)reg_states_data)
```

<a id="sym-1608681"></a>

## unw_create_addr_space

Source/ThirdParty/Android/libunwind/libunwind/src/x86/Gcreate_addr_space.c, строка 35 · function

```
unw_addr_space_t unw_create_addr_space(unw_accessors_t * a,int byte_order)
```

AST · строки 35–58

```
37 Ветка препроцессора — #ifdef UNW_LOCAL_ONLY
38   Возвращает NULL
39   Ветка препроцессора — #else
40     Объявляет — unw_addr_space_t as;
45     Если (byte_order != 0 && byte_order != __LITTLE_ENDIAN)
46       Возвращает NULL
48     Записывает в as значение malloc (sizeof (*as))
49     Если (!as)
50       Возвращает NULL
52     Вызывает memset (as, 0, sizeof (*as))
54     Записывает в as->acc значение *a
56     Возвращает as
```

<a id="sym-1608682"></a>

## unw_get_proc_info

Source/ThirdParty/Android/libunwind/libunwind/src/x86/Gget_proc_info.c, строка 29 · function

```
int unw_get_proc_info(unw_cursor_t * cursor,unw_proc_info_t * pi)
```

AST · строки 29–45

```
31 Объявляет — struct cursor *c = (struct cursor *) cursor;
33 Если (dwarf_make_proc_info (&c->dwarf) < 0)
38   Вызывает memset (pi, 0, sizeof (*pi))
39   Записывает в pi->start_ip значение c->dwarf.ip
40   Записывает в pi->end_ip значение c->dwarf.ip + 1
41   Возвращает 0
43 Записывает в *pi значение c->dwarf.pi
44 Возвращает 0
```

<a id="sym-1608683"></a>

## unw_get_save_loc

Source/ThirdParty/Android/libunwind/libunwind/src/x86/Gget_save_loc.c, строка 29 · function

```
int unw_get_save_loc(unw_cursor_t * cursor,int reg,unw_save_loc_t * sloc)
```

AST с фрагментами · строки 29–133

```
31 Объявляет — struct cursor *c = (struct cursor *) cursor;
32 Объявляет — dwarf_loc_t loc;
34 Записывает в loc значение DWARF_NULL_LOC
36 Выбор ветви — switch (reg)
38   Ветка UNW_X86_EIP
38     Записывает в loc значение c->dwarf.loc[EIP]
38     Выходит из ближайшего цикла или switch — break;
39   Ветка UNW_X86_CFA
39     Выходит из ближайшего цикла или switch — break;
40   Ветка UNW_X86_EAX
40     Записывает в loc значение c->dwarf.loc[EAX]
40     Выходит из ближайшего цикла или switch — break;
41   Ветка UNW_X86_ECX
41     Записывает в loc значение c->dwarf.loc[ECX]
41     Выходит из ближайшего цикла или switch — break;
42   Ветка UNW_X86_EDX
42     Записывает в loc значение c->dwarf.loc[EDX]
42     Выходит из ближайшего цикла или switch — break;
43   Ветка UNW_X86_EBX
43     Записывает в loc значение c->dwarf.loc[EBX]
43     Выходит из ближайшего цикла или switch — break;
44   Ветка UNW_X86_ESP
44     Записывает в loc значение c->dwarf.loc[ESP]
44     Выходит из ближайшего цикла или switch — break;
45   Ветка UNW_X86_EBP
45     Записывает в loc значение c->dwarf.loc[EBP]
45     Выходит из ближайшего цикла или switch — break;
46   Ветка UNW_X86_ESI
46     Записывает в loc значение c->dwarf.loc[ESI]
46     Выходит из ближайшего цикла или switch — break;
47   Ветка UNW_X86_EDI
47     Записывает в loc значение c->dwarf.loc[EDI]
47     Выходит из ближайшего цикла или switch — break;
48   Ветка UNW_X86_EFLAGS
48     Записывает в loc значение c->dwarf.loc[EFLAGS]
48     Выходит из ближайшего цикла или switch — break;
49   Ветка UNW_X86_TRAPNO
49     Записывает в loc значение c->dwarf.loc[TRAPNO]
49     Выходит из ближайшего цикла или switch — break;
50   Ветка UNW_X86_ST0
50     Записывает в loc значение c->dwarf.loc[ST0]
50     Выходит из ближайшего цикла или switch — break;
52   Ветка UNW_X86_FCW
53   Ветка UNW_X86_FSW
54   Ветка UNW_X86_FTW
55   Ветка UNW_X86_FOP
56   Ветка UNW_X86_FCS
57   Ветка UNW_X86_FIP
58   Ветка UNW_X86_FEA
59   Ветка UNW_X86_FDS
60   Ветка UNW_X86_MXCSR
61   Ветка UNW_X86_GS
62   Ветка UNW_X86_FS
63   Ветка UNW_X86_ES
64   Ветка UNW_X86_DS
65   Ветка UNW_X86_SS
66   Ветка UNW_X86_CS
67   Ветка UNW_X86_TSS
68   Ветка UNW_X86_LDT
69     Записывает в loc значение x86_scratch_loc (c, reg)
70     Выходит из ближайшего цикла или switch — break;
73   Ветка UNW_X86_ST1
74   Ветка UNW_X86_ST2
75   Ветка UNW_X86_ST3
76   Ветка UNW_X86_ST4
77   Ветка UNW_X86_ST5
78   Ветка UNW_X86_ST6
79   Ветка UNW_X86_ST7
81   Ветка UNW_X86_XMM0_lo
82   Ветка UNW_X86_XMM0_hi
83   Ветка UNW_X86_XMM1_lo
84   Ветка UNW_X86_XMM1_hi
85   Ветка UNW_X86_XMM2_lo
86   Ветка UNW_X86_XMM2_hi
87   Ветка UNW_X86_XMM3_lo
88   Ветка UNW_X86_XMM3_hi
89   Ветка UNW_X86_XMM4_lo
90   Ветка UNW_X86_XMM4_hi
91   Ветка UNW_X86_XMM5_lo
92   Ветка UNW_X86_XMM5_hi
93   Ветка UNW_X86_XMM6_lo
94   Ветка UNW_X86_XMM6_hi
95   Ветка UNW_X86_XMM7_lo
96   Ветка UNW_X86_XMM7_hi
97   Ветка UNW_X86_XMM0
98   Ветка UNW_X86_XMM1
99   Ветка UNW_X86_XMM2
100   Ветка UNW_X86_XMM3
101   Ветка UNW_X86_XMM4
102   Ветка UNW_X86_XMM5
103   Ветка UNW_X86_XMM6
104   Ветка UNW_X86_XMM7
105     Записывает в loc значение x86_scratch_loc (c, reg)
106     Выходит из ближайшего цикла или switch — break;
108   Ветка default
109     Выходит из ближайшего цикла или switch — break;
112 Вызывает memset (sloc, 0, sizeof (*sloc))
114 Если (DWARF_IS_NULL_LOC (loc))
116   Записывает в sloc->type значение UNW_SLT_NONE
117   Возвращает 0
120 Ветка препроцессора — #if !defined(UNW_LOCAL_ONLY)
121   Если (DWARF_IS_REG_LOC (loc))
123     Записывает в sloc->type значение UNW_SLT_REG
124     Записывает в sloc->u.regnum значение DWARF_GET_LOC (loc)
126   Фрагмент с неоднозначным синтаксисом — else
129 Записывает в sloc->type значение UNW_SLT_MEMORY
130 Записывает в sloc->u.addr значение DWARF_GET_LOC (loc)
132 Возвращает 0
```

<a id="sym-1608684"></a>

## define_lock

Source/ThirdParty/Android/libunwind/libunwind/src/x86/Gglobal.c, строка 29 · prototype

```
HIDDEN define_lock(x86_lock)
```

Реализация для этой записи пока не установлена.

<a id="sym-1608685"></a>

## tdep_init

Source/ThirdParty/Android/libunwind/libunwind/src/x86/Gglobal.c, строка 44 · function

```
HIDDEN void tdep_init(void)
```

AST · строки 44–67

```
46 Объявляет — intrmask_t saved_mask;
48 Вызывает sigfillset (&unwi_full_mask)
50 Вызывает lock_acquire (&x86_lock, saved_mask)
52 Если (atomic_load(&tdep_init_done))
54   Переходит к метке — goto out;
56 Вызывает mi_init ()
58 Вызывает dwarf_init ()
60 Ветка препроцессора — #ifndef UNW_REMOTE_ONLY
61   Вызывает x86_local_addr_space_init ()
63 Вызывает atomic_store(&tdep_init_done, 1)
65 Операция — out: lock_release (&x86_lock, saved_mask);
```

<a id="sym-1608686"></a>

## tdep_uc_addr

Source/ThirdParty/Android/libunwind/libunwind/src/x86/Ginit.c, строка 50 · function

```
HIDDEN void * tdep_uc_addr(ucontext_t * uc,int reg)
```

AST · строки 50–53

```
52 Возвращает x86_r_uc_addr (uc, reg)
```

<a id="sym-1608687"></a>

## put_unwind_info

Source/ThirdParty/Android/libunwind/libunwind/src/x86/Ginit.c, строка 58 · function

```
void put_unwind_info(unw_addr_space_t as,unw_proc_info_t * proc_info,void * arg)
```

AST · строки 58–61

```
59 Пустое тело функции.
```

<a id="sym-1608688"></a>

## get_dyn_info_list_addr

Source/ThirdParty/Android/libunwind/libunwind/src/x86/Ginit.c, строка 64 · function

```
int get_dyn_info_list_addr(unw_addr_space_t as,unw_word_t * dyn_info_list_addr,void * arg)
```

AST · строки 64–75

```
67 Ветка препроцессора — #ifndef UNW_LOCAL_ONLY
68   Операция — # pragma weak _U_dyn_info_list_addr
69   Если (!_U_dyn_info_list_addr)
70     Возвращает -UNW_ENOINFO
73 Записывает в *dyn_info_list_addr значение _U_dyn_info_list_addr ()
74 Возвращает 0
```

<a id="sym-1608689"></a>

## validate_mem

Source/ThirdParty/Android/libunwind/libunwind/src/x86/Ginit.c, строка 83 · function

```
int validate_mem(unw_word_t addr)
```

AST с фрагментами · строки 83–123

```
85 Объявляет — int i, victim;
86 Ветка препроцессора — #ifdef HAVE_MINCORE
87   Объявляет — unsigned char mvec[2];
89 Объявляет — size_t len = unw_page_size;
90 Записывает в addr значение uwn_page_start(addr)
92 Если (addr == 0)
93   Возвращает -1
95 Цикл — for (i = 0; i < NLGA; i++)
97   Если (last_good_addr[i] && (addr == last_good_addr[i]))
98     Возвращает 0
101 Ветка препроцессора — #ifdef HAVE_MINCORE
102   Если (mincore ((void *) addr, len, mvec) == -1)
104     Если (msync ((void *) addr, len, MS_ASYNC) == -1)
104       Операция — 
106 Возвращает -1
108 Записывает в victim значение lga_victim
109 Цикл — for (i = 0; i < NLGA; i++)
110   Если (!last_good_addr[victim])
111     Записывает в last_good_addr[victim++] значение addr
112     Возвращает 0
114   Записывает в victim значение (victim + 1) % NLGA
118 Записывает в last_good_addr[victim] значение addr
119 Записывает в victim значение (victim + 1) % NLGA
120 Записывает в lga_victim значение victim
122 Возвращает 0
```

<a id="sym-1608690"></a>

## access_mem

Source/ThirdParty/Android/libunwind/libunwind/src/x86/Ginit.c, строка 126 · function

```
int access_mem(unw_addr_space_t as,unw_word_t addr,unw_word_t * val,int write,void * arg)
```

AST · строки 126–144

```
129 Если (write)
131   Вызывает Debug (16, "mem[%x] <- %x\n", addr, *val)
132   Записывает в *(unw_word_t *) addr значение *val
134 Иначе
137   Объявляет — const struct cursor *c = (const struct cursor *)arg;
138   Если (c && c->validate && validate_mem(addr))
139     Возвращает -1
140   Записывает в *val значение *(unw_word_t *) addr
141   Вызывает Debug (16, "mem[%x] -> %x\n", addr, *val)
143 Возвращает 0
```

<a id="sym-1608691"></a>

## access_reg

Source/ThirdParty/Android/libunwind/libunwind/src/x86/Ginit.c, строка 147 · function

```
int access_reg(unw_addr_space_t as,unw_regnum_t reg,unw_word_t * val,int write,void * arg)
```

AST · строки 147–174

```
150 Объявляет — unw_word_t *addr;
151 Объявляет — ucontext_t *uc = ((struct cursor *)arg)->uc;
153 Если (unw_is_fpreg (reg))
154   Переходит к метке — goto badreg;
156 Если (!(addr = x86_r_uc_addr (uc, reg)))
157   Переходит к метке — goto badreg;
159 Если (write)
161   Записывает в *(unw_word_t *) addr значение *val
162   Вызывает Debug (12, "%s <- %x\n", unw_regname (reg), *val)
164 Иначе
166   Записывает в *val значение *(unw_word_t *) addr
167   Вызывает Debug (12, "%s -> %x\n", unw_regname (reg), *val)
169 Возвращает 0
171 Операция — badreg: Debug (1, "bad register number %u\n", reg);
173 Возвращает -UNW_EBADREG
```

<a id="sym-1608692"></a>

## access_fpreg

Source/ThirdParty/Android/libunwind/libunwind/src/x86/Ginit.c, строка 177 · function

```
int access_fpreg(unw_addr_space_t as,unw_regnum_t reg,unw_fpreg_t * val,int write,void * arg)
```

AST · строки 177–207

```
180 Объявляет — ucontext_t *uc = ((struct cursor *)arg)->uc;
181 Объявляет — unw_fpreg_t *addr;
183 Если (!unw_is_fpreg (reg))
184   Переходит к метке — goto badreg;
186 Если (!(addr = x86_r_uc_addr (uc, reg)))
187   Переходит к метке — goto badreg;
189 Если (write)
191   Вызывает Debug (12, "%s <- %08lx.%08lx.%08lx\n", unw_regname (reg), ((long *)val)[0], ((long *)val)[1], ((long *)val)[2])
193   Записывает в *(unw_fpreg_t *) addr значение *val
195 Иначе
197   Записывает в *val значение *(unw_fpreg_t *) addr
198   Вызывает Debug (12, "%s -> %08lx.%08lx.%08lx\n", unw_regname (reg), ((long *)val)[0], ((long *)val)[1], ((long *)val)[2])
201 Возвращает 0
203 Операция — badreg: Debug (1, "bad register number %u\n", reg);
206 Возвращает -UNW_EBADREG
```

<a id="sym-1608693"></a>

## get_static_proc_name

Source/ThirdParty/Android/libunwind/libunwind/src/x86/Ginit.c, строка 210 · function

```
int get_static_proc_name(unw_addr_space_t as,unw_word_t ip,char * buf,size_t buf_len,unw_word_t * offp,void * arg)
```

AST · строки 210–215

```
214 Возвращает _Uelf32_get_proc_name (as, getpid (), ip, buf, buf_len, offp)
```

<a id="sym-1608694"></a>

## x86_local_addr_space_init

Source/ThirdParty/Android/libunwind/libunwind/src/x86/Ginit.c, строка 218 · function

```
HIDDEN void x86_local_addr_space_init(void)
```

AST · строки 218–231

```
220 Вызывает memset (&local_addr_space, 0, sizeof (local_addr_space))
221 Записывает в local_addr_space.caching_policy значение UNWI_DEFAULT_CACHING_POLICY
222 Записывает в local_addr_space.acc.find_proc_info значение dwarf_find_proc_info
223 Записывает в local_addr_space.acc.put_unwind_info значение put_unwind_info
224 Записывает в local_addr_space.acc.get_dyn_info_list_addr значение get_dyn_info_list_addr
225 Записывает в local_addr_space.acc.access_mem значение access_mem
226 Записывает в local_addr_space.acc.access_reg значение access_reg
227 Записывает в local_addr_space.acc.access_fpreg значение access_fpreg
228 Записывает в local_addr_space.acc.resume значение x86_local_resume
229 Записывает в local_addr_space.acc.get_proc_name значение get_static_proc_name
230 Вызывает unw_flush_cache (&local_addr_space, 0, 0)
```

<a id="sym-1608695"></a>

## unw_init_local

Source/ThirdParty/Android/libunwind/libunwind/src/x86/Ginit_local.c, строка 32 · function

```
int unw_init_local(unw_cursor_t * cursor,ucontext_t * uc)
```

AST · строки 32–35

```
34 Возвращает -UNW_EINVAL
```

<a id="sym-1608696"></a>

## unw_init_local_common

Source/ThirdParty/Android/libunwind/libunwind/src/x86/Ginit_local.c, строка 40 · function

```
int unw_init_local_common(unw_cursor_t * cursor,ucontext_t * uc,unsigned use_prev_instr)
```

AST · строки 40–54

```
42 Объявляет — struct cursor *c = (struct cursor *) cursor;
44 Если (!atomic_load(&tdep_init_done))
45   Вызывает tdep_init ()
47 Вызывает Debug (1, "(cursor=%p)\n", c)
49 Записывает в c->dwarf.as значение unw_local_addr_space
50 Записывает в c->dwarf.as_arg значение c
51 Записывает в c->uc значение uc
52 Записывает в c->validate значение 0
53 Возвращает common_init (c, use_prev_instr)
```

<a id="sym-1608697"></a>

## unw_init_local

Source/ThirdParty/Android/libunwind/libunwind/src/x86/Ginit_local.c, строка 57 · function

```
int unw_init_local(unw_cursor_t * cursor,ucontext_t * uc)
```

Возвращает результат unw_init_local_common с аргументами cursor, uc, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает unw_init_local_common(cursor, uc, 1)
```

<a id="sym-1608698"></a>

## unw_init_local2

Source/ThirdParty/Android/libunwind/libunwind/src/x86/Ginit_local.c, строка 63 · function

```
int unw_init_local2(unw_cursor_t * cursor,ucontext_t * uc,int flag)
```

AST · строки 63–77

```
65 Если (!flag)
67   Возвращает unw_init_local_common(cursor, uc, 1)
69 Иначе
69   Если (flag == UNW_INIT_SIGNAL_FRAME)
71     Возвращает unw_init_local_common(cursor, uc, 0)
73   Иначе
75     Возвращает -UNW_EINVAL
```

<a id="sym-1608699"></a>

## unw_init_remote

Source/ThirdParty/Android/libunwind/libunwind/src/x86/Ginit_remote.c, строка 30 · function

```
int unw_init_remote(unw_cursor_t * cursor,unw_addr_space_t as,void * as_arg)
```

AST · строки 30–56

```
32 Ветка препроцессора — #ifdef UNW_LOCAL_ONLY
33   Возвращает -UNW_EINVAL
34   Ветка препроцессора — #else /* !UNW_LOCAL_ONLY */
35     Объявляет — struct cursor *c = (struct cursor *) cursor;
37     Если (!atomic_load(&tdep_init_done))
38       Вызывает tdep_init ()
40     Вызывает Debug (1, "(cursor=%p)\n", c)
42     Записывает в c->dwarf.as значение as
43     Записывает в c->dwarf.as_arg значение as_arg
44     Если (as == unw_local_addr_space)
46       Записывает в c->dwarf.as_arg значение c
47       Записывает в c->uc значение as_arg
49     Иначе
51       Записывает в c->dwarf.as_arg значение as_arg
52       Записывает в c->uc значение 0
54     Возвращает common_init (c, 0)
```

<a id="sym-1608700"></a>

## unw_is_signal_frame

Source/ThirdParty/Android/libunwind/libunwind/src/x86/Gos-freebsd.c, строка 39 · function

```
int unw_is_signal_frame(unw_cursor_t * cursor)
```

AST · строки 39–102

```
41 Объявляет — struct cursor *c = (struct cursor *) cursor;
42 Объявляет — unw_word_t w0, w1, w2, w3, w4, w5, ip;
43 Объявляет — unw_addr_space_t as;
44 Объявляет — unw_accessors_t *a;
45 Объявляет — void *arg;
46 Объявляет — int ret;
48 Записывает в as значение c->dwarf.as
49 Записывает в a значение unw_get_accessors_int (as)
50 Записывает в arg значение c->dwarf.as_arg
75 Записывает в ip значение c->dwarf.ip
76 Записывает в ret значение X86_SCF_NONE
77 Записывает в c->sigcontext_format значение ret
78 Если ((*a->access_mem) (as, ip, &w0, 0, arg) < 0 || (*a->access_mem) (as, ip + 4, &w1, 0, arg) < 0 || (*a->access_mem) (as, ip + 8, &w2, 0, arg) < 0 || (*a->access_mem) (as, ip + 12, &w3, 0, arg) < 0)
82   Возвращает ret
83 Если (w0 == 0x2024448d && w1 == 0x01a1b850 && w2 == 0xcd500000 && (w3 & 0xff) == 0x80)
85   Записывает в ret значение X86_SCF_FREEBSD_SIGFRAME
86 Иначе
87   Если ((*a->access_mem) (as, ip + 16, &w4, 0, arg) < 0 || (*a->access_mem) (as, ip + 20, &w5, 0, arg) < 0)
89     Возвращает ret
90   Если (w0 == 0x2024448d && w1 == 0x5440f750 && w2 == 0x75000200 && w3 == 0x14688e03 && w4 == 0x0001a1b8 && w5 == 0x80cd5000)
92     Записывает в ret значение X86_SCF_FREEBSD_SIGFRAME
96 Если (ret == X86_SCF_NONE && (*a->access_mem) (as, ip - 2, &w0, 0, arg) >= 0 && (w0 & 0xffff) == 0x80cd)
98   Записывает в ret значение X86_SCF_FREEBSD_SYSCALL
99 Вызывает Debug (16, "returning %d\n", ret)
100 Записывает в c->sigcontext_format значение ret
101 Возвращает (ret)
```

<a id="sym-1608701"></a>

## x86_handle_signal_frame

Source/ThirdParty/Android/libunwind/libunwind/src/x86/Gos-freebsd.c, строка 105 · function

```
HIDDEN int x86_handle_signal_frame(unw_cursor_t * cursor)
```

AST · строки 105–153

```
107 Объявляет — struct cursor *c = (struct cursor *) cursor;
108 Объявляет — int ret;
110 Если (c->sigcontext_format == X86_SCF_FREEBSD_SIGFRAME)
111   Объявляет — struct sigframe *sf;
112   Объявляет — uintptr_t uc_addr;
113   Объявляет — struct dwarf_loc esp_loc;
115   Записывает в sf значение (struct sigframe *)c->dwarf.cfa
116   Записывает в uc_addr значение (uintptr_t)&(sf->sf_uc)
117   Записывает в c->sigcontext_addr значение c->dwarf.cfa
119   Записывает в esp_loc значение DWARF_LOC (uc_addr + FREEBSD_UC_MCONTEXT_ESP_OFF, 0)
120   Записывает в ret значение dwarf_get (&c->dwarf, esp_loc, &c->dwarf.cfa)
121   Если (ret < 0)
123     Вызывает Debug (2, "returning 0\n")
124     Возвращает 0
127   Цикл — for (i = 0; i < DWARF_NUM_PRESERVED_REGS; ++i)
128     Записывает в c->dwarf.loc[i] значение DWARF_NULL_LOC
130   Записывает в c->dwarf.loc[EIP] значение DWARF_LOC (uc_addr + FREEBSD_UC_MCONTEXT_EIP_OFF, 0)
131   Записывает в c->dwarf.loc[ESP] значение DWARF_LOC (uc_addr + FREEBSD_UC_MCONTEXT_ESP_OFF, 0)
132   Записывает в c->dwarf.loc[EAX] значение DWARF_LOC (uc_addr + FREEBSD_UC_MCONTEXT_EAX_OFF, 0)
133   Записывает в c->dwarf.loc[ECX] значение DWARF_LOC (uc_addr + FREEBSD_UC_MCONTEXT_ECX_OFF, 0)
134   Записывает в c->dwarf.loc[EDX] значение DWARF_LOC (uc_addr + FREEBSD_UC_MCONTEXT_EDX_OFF, 0)
135   Записывает в c->dwarf.loc[EBX] значение DWARF_LOC (uc_addr + FREEBSD_UC_MCONTEXT_EBX_OFF, 0)
136   Записывает в c->dwarf.loc[EBP] значение DWARF_LOC (uc_addr + FREEBSD_UC_MCONTEXT_EBP_OFF, 0)
137   Записывает в c->dwarf.loc[ESI] значение DWARF_LOC (uc_addr + FREEBSD_UC_MCONTEXT_ESI_OFF, 0)
138   Записывает в c->dwarf.loc[EDI] значение DWARF_LOC (uc_addr + FREEBSD_UC_MCONTEXT_EDI_OFF, 0)
139   Записывает в c->dwarf.loc[EFLAGS] значение DWARF_LOC (uc_addr + FREEBSD_UC_MCONTEXT_EFLAGS_OFF, 0)
140   Записывает в c->dwarf.loc[TRAPNO] значение DWARF_LOC (uc_addr + FREEBSD_UC_MCONTEXT_TRAPNO_OFF, 0)
141   Записывает в c->dwarf.loc[ST0] значение DWARF_NULL_LOC
142 Иначе
142   Если (c->sigcontext_format == X86_SCF_FREEBSD_SYSCALL)
143     Записывает в c->dwarf.loc[EIP] значение DWARF_LOC (c->dwarf.cfa, 0)
144     Записывает в c->dwarf.loc[ESP] значение DWARF_VAL_LOC (c, c->dwarf.cfa + 4)
145     Записывает в c->dwarf.loc[EAX] значение DWARF_NULL_LOC
146     Обновляет c->dwarf.cfa операцией += с 4
147     Записывает в c->dwarf.use_prev_instr значение 1
148   Иначе
149     Вызывает Debug (8, "Gstep: not handling frame format %d\n", c->sigcontext_format)
150     Вызывает abort()
152 Возвращает 0
```

<a id="sym-1608702"></a>

## x86_get_scratch_loc

Source/ThirdParty/Android/libunwind/libunwind/src/x86/Gos-freebsd.c, строка 156 · function

```
HIDDEN dwarf_loc_t x86_get_scratch_loc(struct cursor * c,unw_regnum_t reg)
```

AST · строки 156–314

```
158 Объявляет — unw_word_t addr = c->sigcontext_addr, off, xmm_off;
159 Объявляет — unw_word_t fpstate, fpformat;
160 Объявляет — int ret, is_fpstate = 0, is_xmmstate = 0;
162 Выбор ветви — switch (c->sigcontext_format)
164   Ветка X86_SCF_NONE
165     Возвращает DWARF_REG_LOC (&c->dwarf, reg)
167   Ветка X86_SCF_FREEBSD_SIGFRAME
168     Обновляет addr операцией += с offsetof(struct sigframe, sf_uc) + FREEBSD_UC_MCONTEXT_OFF
169     Выходит из ближайшего цикла или switch — break;
171   Ветка X86_SCF_FREEBSD_SIGFRAME4
172     Вызывает abort()
173     Выходит из ближайшего цикла или switch — break;
175   Ветка X86_SCF_FREEBSD_OSIGFRAME
177     Вызывает abort()
178     Выходит из ближайшего цикла или switch — break;
180   Ветка X86_SCF_FREEBSD_SYSCALL
182     Вызывает abort()
183     Выходит из ближайшего цикла или switch — break;
185   Ветка default
187     Вызывает abort()
188     Выходит из ближайшего цикла или switch — break;
191 Записывает в off значение 0
192 Выбор ветви — switch (reg)
194   Ветка UNW_X86_GS
194     Записывает в off значение FREEBSD_UC_MCONTEXT_GS_OFF
194     Выходит из ближайшего цикла или switch — break;
195   Ветка UNW_X86_FS
195     Записывает в off значение FREEBSD_UC_MCONTEXT_FS_OFF
195     Выходит из ближайшего цикла или switch — break;
196   Ветка UNW_X86_ES
196     Записывает в off значение FREEBSD_UC_MCONTEXT_ES_OFF
196     Выходит из ближайшего цикла или switch — break;
197   Ветка UNW_X86_DS
197     Записывает в off значение FREEBSD_UC_MCONTEXT_SS_OFF
197     Выходит из ближайшего цикла или switch — break;
198   Ветка UNW_X86_EDI
198     Записывает в off значение FREEBSD_UC_MCONTEXT_EDI_OFF
198     Выходит из ближайшего цикла или switch — break;
199   Ветка UNW_X86_ESI
199     Записывает в off значение FREEBSD_UC_MCONTEXT_ESI_OFF
199     Выходит из ближайшего цикла или switch — break;
200   Ветка UNW_X86_EBP
200     Записывает в off значение FREEBSD_UC_MCONTEXT_EBP_OFF
200     Выходит из ближайшего цикла или switch — break;
201   Ветка UNW_X86_ESP
201     Записывает в off значение FREEBSD_UC_MCONTEXT_ESP_OFF
201     Выходит из ближайшего цикла или switch — break;
202   Ветка UNW_X86_EBX
202     Записывает в off значение FREEBSD_UC_MCONTEXT_EBX_OFF
202     Выходит из ближайшего цикла или switch — break;
203   Ветка UNW_X86_EDX
203     Записывает в off значение FREEBSD_UC_MCONTEXT_EDX_OFF
203     Выходит из ближайшего цикла или switch — break;
204   Ветка UNW_X86_ECX
204     Записывает в off значение FREEBSD_UC_MCONTEXT_ECX_OFF
204     Выходит из ближайшего цикла или switch — break;
205   Ветка UNW_X86_EAX
205     Записывает в off значение FREEBSD_UC_MCONTEXT_EAX_OFF
205     Выходит из ближайшего цикла или switch — break;
206   Ветка UNW_X86_TRAPNO
206     Записывает в off значение FREEBSD_UC_MCONTEXT_TRAPNO_OFF
206     Выходит из ближайшего цикла или switch — break;
207   Ветка UNW_X86_EIP
207     Записывает в off значение FREEBSD_UC_MCONTEXT_EIP_OFF
207     Выходит из ближайшего цикла или switch — break;
208   Ветка UNW_X86_CS
208     Записывает в off значение FREEBSD_UC_MCONTEXT_CS_OFF
208     Выходит из ближайшего цикла или switch — break;
209   Ветка UNW_X86_EFLAGS
209     Записывает в off значение FREEBSD_UC_MCONTEXT_EFLAGS_OFF
209     Выходит из ближайшего цикла или switch — break;
210   Ветка UNW_X86_SS
210     Записывает в off значение FREEBSD_UC_MCONTEXT_SS_OFF
210     Выходит из ближайшего цикла или switch — break;
212   Ветка UNW_X86_FCW
213     Записывает в is_fpstate значение 1
214     Записывает в off значение FREEBSD_UC_MCONTEXT_CW_OFF
215     Записывает в xmm_off значение FREEBSD_UC_MCONTEXT_CW_XMM_OFF
216     Выходит из ближайшего цикла или switch — break;
217   Ветка UNW_X86_FSW
218     Записывает в is_fpstate значение 1
219     Записывает в off значение FREEBSD_UC_MCONTEXT_SW_OFF
220     Записывает в xmm_off значение FREEBSD_UC_MCONTEXT_SW_XMM_OFF
221     Выходит из ближайшего цикла или switch — break;
222   Ветка UNW_X86_FTW
223     Записывает в is_fpstate значение 1
224     Записывает в xmm_off значение FREEBSD_UC_MCONTEXT_TAG_XMM_OFF
225     Записывает в off значение FREEBSD_UC_MCONTEXT_TAG_OFF
226     Выходит из ближайшего цикла или switch — break;
227   Ветка UNW_X86_FCS
228     Записывает в is_fpstate значение 1
229     Записывает в off значение FREEBSD_UC_MCONTEXT_CSSEL_OFF
230     Записывает в xmm_off значение FREEBSD_UC_MCONTEXT_CSSEL_XMM_OFF
231     Выходит из ближайшего цикла или switch — break;
232   Ветка UNW_X86_FIP
233     Записывает в is_fpstate значение 1
234     Записывает в off значение FREEBSD_UC_MCONTEXT_IPOFF_OFF
235     Записывает в xmm_off значение FREEBSD_UC_MCONTEXT_IPOFF_XMM_OFF
236     Выходит из ближайшего цикла или switch — break;
237   Ветка UNW_X86_FEA
238     Записывает в is_fpstate значение 1
239     Записывает в off значение FREEBSD_UC_MCONTEXT_DATAOFF_OFF
240     Записывает в xmm_off значение FREEBSD_UC_MCONTEXT_DATAOFF_XMM_OFF
241     Выходит из ближайшего цикла или switch — break;
242   Ветка UNW_X86_FDS
243     Записывает в is_fpstate значение 1
244     Записывает в off значение FREEBSD_US_MCONTEXT_DATASEL_OFF
245     Записывает в xmm_off значение FREEBSD_US_MCONTEXT_DATASEL_XMM_OFF
246     Выходит из ближайшего цикла или switch — break;
247   Ветка UNW_X86_MXCSR
248     Записывает в is_fpstate значение 1
249     Записывает в is_xmmstate значение 1
250     Записывает в xmm_off значение FREEBSD_UC_MCONTEXT_MXCSR_XMM_OFF
251     Выходит из ближайшего цикла или switch — break;
254   Ветка UNW_X86_ST0
254   Ветка UNW_X86_ST1
254   Ветка UNW_X86_ST2
254   Ветка UNW_X86_ST3
255   Ветка UNW_X86_ST4
255   Ветка UNW_X86_ST5
255   Ветка UNW_X86_ST6
255   Ветка UNW_X86_ST7
256     Записывает в is_fpstate значение 1
257     Записывает в off значение FREEBSD_UC_MCONTEXT_ST0_OFF + 10*(reg - UNW_X86_ST0)
258     Записывает в xmm_off значение FREEBSD_UC_MCONTEXT_ST0_XMM_OFF + 10*(reg - UNW_X86_ST0)
259     Выходит из ближайшего цикла или switch — break;
262   Ветка UNW_X86_XMM0_lo
262   Ветка UNW_X86_XMM0_hi
263   Ветка UNW_X86_XMM1_lo
263   Ветка UNW_X86_XMM1_hi
264   Ветка UNW_X86_XMM2_lo
264   Ветка UNW_X86_XMM2_hi
265   Ветка UNW_X86_XMM3_lo
265   Ветка UNW_X86_XMM3_hi
266   Ветка UNW_X86_XMM4_lo
266   Ветка UNW_X86_XMM4_hi
267   Ветка UNW_X86_XMM5_lo
267   Ветка UNW_X86_XMM5_hi
268   Ветка UNW_X86_XMM6_lo
268   Ветка UNW_X86_XMM6_hi
269   Ветка UNW_X86_XMM7_lo
269   Ветка UNW_X86_XMM7_hi
270     Записывает в is_fpstate значение 1
271     Записывает в is_xmmstate значение 1
272     Записывает в xmm_off значение FREEBSD_UC_MCONTEXT_XMM0_OFF + 8*(reg - UNW_X86_XMM0_lo)
273     Выходит из ближайшего цикла или switch — break;
274   Ветка UNW_X86_XMM0
275   Ветка UNW_X86_XMM1
276   Ветка UNW_X86_XMM2
277   Ветка UNW_X86_XMM3
278   Ветка UNW_X86_XMM4
279   Ветка UNW_X86_XMM5
280   Ветка UNW_X86_XMM6
281   Ветка UNW_X86_XMM7
282     Записывает в is_fpstate значение 1
283     Записывает в is_xmmstate значение 1
284     Записывает в xmm_off значение FREEBSD_UC_MCONTEXT_XMM0_OFF + 16*(reg - UNW_X86_XMM0)
285     Выходит из ближайшего цикла или switch — break;
287   Ветка UNW_X86_FOP
288   Ветка UNW_X86_TSS
289   Ветка UNW_X86_LDT
290   Ветка default
291     Возвращает DWARF_REG_LOC (&c->dwarf, reg)
294 Если (is_fpstate)
296   Если ((ret = dwarf_get (&c->dwarf, DWARF_MEM_LOC (&c->dwarf, addr + FREEBSD_UC_MCONTEXT_FPSTATE_OFF), &fpstate)) < 0)
299     Возвращает DWARF_NULL_LOC
300   Если (fpstate == FREEBSD_UC_MCONTEXT_FPOWNED_NONE)
301     Возвращает DWARF_NULL_LOC
302   Если ((ret = dwarf_get (&c->dwarf, DWARF_MEM_LOC (&c->dwarf, addr + FREEBSD_UC_MCONTEXT_FPFORMAT_OFF), &fpformat)) < 0)
305     Возвращает DWARF_NULL_LOC
306   Если (fpformat == FREEBSD_UC_MCONTEXT_FPFMT_NODEV || (is_xmmstate && fpformat != FREEBSD_UC_MCONTEXT_FPFMT_XMM))
308     Возвращает DWARF_NULL_LOC
309   Если (is_xmmstate)
310     Записывает в off значение xmm_off
313 Возвращает DWARF_MEM_LOC (c, addr + off)
```

<a id="sym-1608703"></a>

## x86_r_uc_addr

Source/ThirdParty/Android/libunwind/libunwind/src/x86/Gos-freebsd.c, строка 318 · function

```
HIDDEN void * x86_r_uc_addr(ucontext_t * uc,int reg)
```

AST · строки 318–346

```
320 Объявляет — void *addr;
322 Выбор ветви — switch (reg)
324   Ветка UNW_X86_GS
324     Записывает в addr значение &uc->uc_mcontext.mc_gs
324     Выходит из ближайшего цикла или switch — break;
325   Ветка UNW_X86_FS
325     Записывает в addr значение &uc->uc_mcontext.mc_fs
325     Выходит из ближайшего цикла или switch — break;
326   Ветка UNW_X86_ES
326     Записывает в addr значение &uc->uc_mcontext.mc_es
326     Выходит из ближайшего цикла или switch — break;
327   Ветка UNW_X86_DS
327     Записывает в addr значение &uc->uc_mcontext.mc_ds
327     Выходит из ближайшего цикла или switch — break;
328   Ветка UNW_X86_EAX
328     Записывает в addr значение &uc->uc_mcontext.mc_eax
328     Выходит из ближайшего цикла или switch — break;
329   Ветка UNW_X86_EBX
329     Записывает в addr значение &uc->uc_mcontext.mc_ebx
329     Выходит из ближайшего цикла или switch — break;
330   Ветка UNW_X86_ECX
330     Записывает в addr значение &uc->uc_mcontext.mc_ecx
330     Выходит из ближайшего цикла или switch — break;
331   Ветка UNW_X86_EDX
331     Записывает в addr значение &uc->uc_mcontext.mc_edx
331     Выходит из ближайшего цикла или switch — break;
332   Ветка UNW_X86_ESI
332     Записывает в addr значение &uc->uc_mcontext.mc_esi
332     Выходит из ближайшего цикла или switch — break;
333   Ветка UNW_X86_EDI
333     Записывает в addr значение &uc->uc_mcontext.mc_edi
333     Выходит из ближайшего цикла или switch — break;
334   Ветка UNW_X86_EBP
334     Записывает в addr значение &uc->uc_mcontext.mc_ebp
334     Выходит из ближайшего цикла или switch — break;
335   Ветка UNW_X86_EIP
335     Записывает в addr значение &uc->uc_mcontext.mc_eip
335     Выходит из ближайшего цикла или switch — break;
336   Ветка UNW_X86_ESP
336     Записывает в addr значение &uc->uc_mcontext.mc_esp
336     Выходит из ближайшего цикла или switch — break;
337   Ветка UNW_X86_TRAPNO
337     Записывает в addr значение &uc->uc_mcontext.mc_trapno
337     Выходит из ближайшего цикла или switch — break;
338   Ветка UNW_X86_CS
338     Записывает в addr значение &uc->uc_mcontext.mc_cs
338     Выходит из ближайшего цикла или switch — break;
339   Ветка UNW_X86_EFLAGS
339     Записывает в addr значение &uc->uc_mcontext.mc_eflags
339     Выходит из ближайшего цикла или switch — break;
340   Ветка UNW_X86_SS
340     Записывает в addr значение &uc->uc_mcontext.mc_ss
340     Выходит из ближайшего цикла или switch — break;
342   Ветка default
343     Записывает в addr значение NULL
345 Возвращает addr
```

<a id="sym-1608704"></a>

## x86_local_resume

Source/ThirdParty/Android/libunwind/libunwind/src/x86/Gos-freebsd.c, строка 349 · function

```
HIDDEN int x86_local_resume(unw_addr_space_t as,unw_cursor_t * cursor,void * arg)
```

AST · строки 349–376

```
351 Объявляет — struct cursor *c = (struct cursor *) cursor;
352 Объявляет — ucontext_t *uc = c->uc;
358 Вызывает dwarf_make_proc_info (&c->dwarf)
360 Если (c->sigcontext_format == X86_SCF_NONE)
361   Вызывает Debug (8, "resuming at ip=%x via setcontext()\n", c->dwarf.ip)
362   Вызывает setcontext (uc)
363   Вызывает abort()
364 Иначе
364   Если (c->sigcontext_format == X86_SCF_FREEBSD_SIGFRAME)
365     Объявляет — struct sigcontext *sc = (struct sigcontext *) c->sigcontext_addr;
367     Вызывает Debug (8, "resuming at ip=%x via sigreturn(%p)\n", c->dwarf.ip, sc)
368     Вызывает sigreturn((ucontext_t *)((const char *)sc + FREEBSD_SC_UCONTEXT_OFF))
369     Вызывает abort()
370   Иначе
371     Вызывает Debug (8, "resuming at ip=%x for sigcontext format %d not implemented\n", c->dwarf.ip, c->sigcontext_format)
373     Вызывает abort()
375 Возвращает -UNW_EINVAL
```

<a id="sym-1608705"></a>

## unw_is_signal_frame

Source/ThirdParty/Android/libunwind/libunwind/src/x86/Gos-linux.c, строка 32 · function

```
int unw_is_signal_frame(unw_cursor_t * cursor)
```

AST · строки 32–70

```
34 Объявляет — struct cursor *c = (struct cursor *) cursor;
35 Объявляет — unw_word_t w0, w1, ip;
36 Объявляет — unw_addr_space_t as;
37 Объявляет — unw_accessors_t *a;
38 Объявляет — void *arg;
39 Объявляет — int ret;
41 Записывает в as значение c->dwarf.as
42 Записывает в a значение unw_get_accessors_int (as)
43 Записывает в arg значение c->dwarf.as_arg
61 Записывает в ip значение c->dwarf.ip
62 Если ((*a->access_mem) (as, ip, &w0, 0, arg) < 0 || (*a->access_mem) (as, ip + 4, &w1, 0, arg) < 0)
64   Записывает в ret значение 0
65 Иначе
66   Записывает в ret значение ((w0 == 0x0077b858 && w1 == 0x80cd0000) || (w0 == 0x0000adb8 && (w1 & 0xffffff) == 0x80cd00))
68 Вызывает Debug (16, "returning %d\n", ret)
69 Возвращает ret
```

<a id="sym-1608706"></a>

## x86_handle_signal_frame

Source/ThirdParty/Android/libunwind/libunwind/src/x86/Gos-linux.c, строка 73 · function

```
HIDDEN int x86_handle_signal_frame(unw_cursor_t * cursor)
```

AST · строки 73–140

```
75 Объявляет — struct cursor *c = (struct cursor *) cursor;
76 Объявляет — int i, ret;
83 Объявляет — unw_word_t sc_addr;
84 Объявляет — unw_word_t siginfo_ptr_addr = c->dwarf.cfa + 4;
85 Объявляет — unw_word_t sigcontext_ptr_addr = c->dwarf.cfa + 8;
86 Объявляет — unw_word_t siginfo_ptr, sigcontext_ptr;
87 Объявляет — struct dwarf_loc esp_loc, siginfo_ptr_loc, sigcontext_ptr_loc;
89 Записывает в siginfo_ptr_loc значение DWARF_LOC (siginfo_ptr_addr, 0)
90 Записывает в sigcontext_ptr_loc значение DWARF_LOC (sigcontext_ptr_addr, 0)
91 Записывает в ret значение (dwarf_get (&c->dwarf, siginfo_ptr_loc, &siginfo_ptr) | dwarf_get (&c->dwarf, sigcontext_ptr_loc, &sigcontext_ptr))
93 Если (ret < 0)
95   Вызывает Debug (2, "returning 0\n")
96   Возвращает 0
98 Если (siginfo_ptr < c->dwarf.cfa || siginfo_ptr > c->dwarf.cfa + 256 || sigcontext_ptr < c->dwarf.cfa || sigcontext_ptr > c->dwarf.cfa + 256)
104   Записывает в c->sigcontext_format значение X86_SCF_LINUX_SIGFRAME
105   Записывает в c->sigcontext_addr значение sc_addr = c->dwarf.cfa + 4
107 Иначе
114   Записывает в c->sigcontext_format значение X86_SCF_LINUX_RT_SIGFRAME
115   Записывает в c->sigcontext_addr значение sigcontext_ptr
116   Записывает в sc_addr значение sigcontext_ptr + LINUX_UC_MCONTEXT_OFF
118 Записывает в esp_loc значение DWARF_LOC (sc_addr + LINUX_SC_ESP_OFF, 0)
119 Записывает в ret значение dwarf_get (&c->dwarf, esp_loc, &c->dwarf.cfa)
120 Если (ret < 0)
122   Вызывает Debug (2, "returning 0\n")
123   Возвращает 0
126 Цикл — for (i = 0; i < DWARF_NUM_PRESERVED_REGS; ++i)
127   Записывает в c->dwarf.loc[i] значение DWARF_NULL_LOC
129 Записывает в c->dwarf.loc[EAX] значение DWARF_LOC (sc_addr + LINUX_SC_EAX_OFF, 0)
130 Записывает в c->dwarf.loc[ECX] значение DWARF_LOC (sc_addr + LINUX_SC_ECX_OFF, 0)
131 Записывает в c->dwarf.loc[EDX] значение DWARF_LOC (sc_addr + LINUX_SC_EDX_OFF, 0)
132 Записывает в c->dwarf.loc[EBX] значение DWARF_LOC (sc_addr + LINUX_SC_EBX_OFF, 0)
133 Записывает в c->dwarf.loc[EBP] значение DWARF_LOC (sc_addr + LINUX_SC_EBP_OFF, 0)
134 Записывает в c->dwarf.loc[ESI] значение DWARF_LOC (sc_addr + LINUX_SC_ESI_OFF, 0)
135 Записывает в c->dwarf.loc[EDI] значение DWARF_LOC (sc_addr + LINUX_SC_EDI_OFF, 0)
136 Записывает в c->dwarf.loc[EIP] значение DWARF_LOC (sc_addr + LINUX_SC_EIP_OFF, 0)
137 Записывает в c->dwarf.loc[ESP] значение DWARF_LOC (sc_addr + LINUX_SC_ESP_OFF, 0)
139 Возвращает 0
```

<a id="sym-1608707"></a>

## x86_get_scratch_loc

Source/ThirdParty/Android/libunwind/libunwind/src/x86/Gos-linux.c, строка 143 · function

```
HIDDEN dwarf_loc_t x86_get_scratch_loc(struct cursor * c,unw_regnum_t reg)
```

AST · строки 143–250

```
145 Объявляет — unw_word_t addr = c->sigcontext_addr, fpstate_addr, off;
146 Объявляет — int ret, is_fpstate = 0;
148 Выбор ветви — switch (c->sigcontext_format)
150   Ветка X86_SCF_NONE
151     Возвращает DWARF_REG_LOC (&c->dwarf, reg)
153   Ветка X86_SCF_LINUX_SIGFRAME
154     Выходит из ближайшего цикла или switch — break;
156   Ветка X86_SCF_LINUX_RT_SIGFRAME
157     Обновляет addr операцией += с LINUX_UC_MCONTEXT_OFF
158     Выходит из ближайшего цикла или switch — break;
160   Ветка default
161     Возвращает DWARF_NULL_LOC
164 Выбор ветви — switch (reg)
166   Ветка UNW_X86_GS
166     Записывает в off значение LINUX_SC_GS_OFF
166     Выходит из ближайшего цикла или switch — break;
167   Ветка UNW_X86_FS
167     Записывает в off значение LINUX_SC_FS_OFF
167     Выходит из ближайшего цикла или switch — break;
168   Ветка UNW_X86_ES
168     Записывает в off значение LINUX_SC_ES_OFF
168     Выходит из ближайшего цикла или switch — break;
169   Ветка UNW_X86_DS
169     Записывает в off значение LINUX_SC_DS_OFF
169     Выходит из ближайшего цикла или switch — break;
170   Ветка UNW_X86_EDI
170     Записывает в off значение LINUX_SC_EDI_OFF
170     Выходит из ближайшего цикла или switch — break;
171   Ветка UNW_X86_ESI
171     Записывает в off значение LINUX_SC_ESI_OFF
171     Выходит из ближайшего цикла или switch — break;
172   Ветка UNW_X86_EBP
172     Записывает в off значение LINUX_SC_EBP_OFF
172     Выходит из ближайшего цикла или switch — break;
173   Ветка UNW_X86_ESP
173     Записывает в off значение LINUX_SC_ESP_OFF
173     Выходит из ближайшего цикла или switch — break;
174   Ветка UNW_X86_EBX
174     Записывает в off значение LINUX_SC_EBX_OFF
174     Выходит из ближайшего цикла или switch — break;
175   Ветка UNW_X86_EDX
175     Записывает в off значение LINUX_SC_EDX_OFF
175     Выходит из ближайшего цикла или switch — break;
176   Ветка UNW_X86_ECX
176     Записывает в off значение LINUX_SC_ECX_OFF
176     Выходит из ближайшего цикла или switch — break;
177   Ветка UNW_X86_EAX
177     Записывает в off значение LINUX_SC_EAX_OFF
177     Выходит из ближайшего цикла или switch — break;
178   Ветка UNW_X86_TRAPNO
178     Записывает в off значение LINUX_SC_TRAPNO_OFF
178     Выходит из ближайшего цикла или switch — break;
179   Ветка UNW_X86_EIP
179     Записывает в off значение LINUX_SC_EIP_OFF
179     Выходит из ближайшего цикла или switch — break;
180   Ветка UNW_X86_CS
180     Записывает в off значение LINUX_SC_CS_OFF
180     Выходит из ближайшего цикла или switch — break;
181   Ветка UNW_X86_EFLAGS
181     Записывает в off значение LINUX_SC_EFLAGS_OFF
181     Выходит из ближайшего цикла или switch — break;
182   Ветка UNW_X86_SS
182     Записывает в off значение LINUX_SC_SS_OFF
182     Выходит из ближайшего цикла или switch — break;
188   Ветка UNW_X86_FCW
188     Записывает в is_fpstate значение 1
188     Записывает в off значение LINUX_FPSTATE_CW_OFF
188     Выходит из ближайшего цикла или switch — break;
189   Ветка UNW_X86_FSW
189     Записывает в is_fpstate значение 1
189     Записывает в off значение LINUX_FPSTATE_SW_OFF
189     Выходит из ближайшего цикла или switch — break;
190   Ветка UNW_X86_FTW
190     Записывает в is_fpstate значение 1
190     Записывает в off значение LINUX_FPSTATE_TAG_OFF
190     Выходит из ближайшего цикла или switch — break;
191   Ветка UNW_X86_FCS
191     Записывает в is_fpstate значение 1
191     Записывает в off значение LINUX_FPSTATE_CSSEL_OFF
191     Выходит из ближайшего цикла или switch — break;
192   Ветка UNW_X86_FIP
192     Записывает в is_fpstate значение 1
192     Записывает в off значение LINUX_FPSTATE_IPOFF_OFF
192     Выходит из ближайшего цикла или switch — break;
193   Ветка UNW_X86_FEA
193     Записывает в is_fpstate значение 1
193     Записывает в off значение LINUX_FPSTATE_DATAOFF_OFF
193     Выходит из ближайшего цикла или switch — break;
194   Ветка UNW_X86_FDS
194     Записывает в is_fpstate значение 1
194     Записывает в off значение LINUX_FPSTATE_DATASEL_OFF
194     Выходит из ближайшего цикла или switch — break;
195   Ветка UNW_X86_MXCSR
195     Записывает в is_fpstate значение 1
195     Записывает в off значение LINUX_FPSTATE_MXCSR_OFF
195     Выходит из ближайшего цикла или switch — break;
198   Ветка UNW_X86_ST0
198   Ветка UNW_X86_ST1
198   Ветка UNW_X86_ST2
198   Ветка UNW_X86_ST3
199   Ветка UNW_X86_ST4
199   Ветка UNW_X86_ST5
199   Ветка UNW_X86_ST6
199   Ветка UNW_X86_ST7
200     Записывает в is_fpstate значение 1
201     Записывает в off значение LINUX_FPSTATE_ST0_OFF + 10*(reg - UNW_X86_ST0)
202     Выходит из ближайшего цикла или switch — break;
205   Ветка UNW_X86_XMM0_lo
205   Ветка UNW_X86_XMM0_hi
206   Ветка UNW_X86_XMM1_lo
206   Ветка UNW_X86_XMM1_hi
207   Ветка UNW_X86_XMM2_lo
207   Ветка UNW_X86_XMM2_hi
208   Ветка UNW_X86_XMM3_lo
208   Ветка UNW_X86_XMM3_hi
209   Ветка UNW_X86_XMM4_lo
209   Ветка UNW_X86_XMM4_hi
210   Ветка UNW_X86_XMM5_lo
210   Ветка UNW_X86_XMM5_hi
211   Ветка UNW_X86_XMM6_lo
211   Ветка UNW_X86_XMM6_hi
212   Ветка UNW_X86_XMM7_lo
212   Ветка UNW_X86_XMM7_hi
213     Записывает в is_fpstate значение 1
214     Записывает в off значение LINUX_FPSTATE_XMM0_OFF + 8*(reg - UNW_X86_XMM0_lo)
215     Выходит из ближайшего цикла или switch — break;
216   Ветка UNW_X86_XMM0
217   Ветка UNW_X86_XMM1
218   Ветка UNW_X86_XMM2
219   Ветка UNW_X86_XMM3
220   Ветка UNW_X86_XMM4
221   Ветка UNW_X86_XMM5
222   Ветка UNW_X86_XMM6
223   Ветка UNW_X86_XMM7
224     Записывает в is_fpstate значение 1
225     Записывает в off значение LINUX_FPSTATE_XMM0_OFF + 16*(reg - UNW_X86_XMM0)
226     Выходит из ближайшего цикла или switch — break;
228   Ветка UNW_X86_FOP
229   Ветка UNW_X86_TSS
230   Ветка UNW_X86_LDT
231   Ветка default
232     Возвращает DWARF_REG_LOC (&c->dwarf, reg)
235 Если (is_fpstate)
237   Если ((ret = dwarf_get (&c->dwarf, DWARF_MEM_LOC (&c->dwarf, addr + LINUX_SC_FPSTATE_OFF), &fpstate_addr)) < 0)
241     Возвращает DWARF_NULL_LOC
243   Если (!fpstate_addr)
244     Возвращает DWARF_NULL_LOC
246   Возвращает DWARF_MEM_LOC (c, fpstate_addr + off)
248 Иначе
249   Возвращает DWARF_MEM_LOC (c, addr + off)
```

<a id="sym-1608708"></a>

## x86_r_uc_addr

Source/ThirdParty/Android/libunwind/libunwind/src/x86/Gos-linux.c, строка 254 · function

```
HIDDEN void * x86_r_uc_addr(ucontext_t * uc,int reg)
```

AST · строки 254–282

```
256 Объявляет — void *addr;
258 Выбор ветви — switch (reg)
260   Ветка UNW_X86_GS
260     Записывает в addr значение &uc->uc_mcontext.gregs[REG_GS]
260     Выходит из ближайшего цикла или switch — break;
261   Ветка UNW_X86_FS
261     Записывает в addr значение &uc->uc_mcontext.gregs[REG_FS]
261     Выходит из ближайшего цикла или switch — break;
262   Ветка UNW_X86_ES
262     Записывает в addr значение &uc->uc_mcontext.gregs[REG_ES]
262     Выходит из ближайшего цикла или switch — break;
263   Ветка UNW_X86_DS
263     Записывает в addr значение &uc->uc_mcontext.gregs[REG_DS]
263     Выходит из ближайшего цикла или switch — break;
264   Ветка UNW_X86_EAX
264     Записывает в addr значение &uc->uc_mcontext.gregs[REG_EAX]
264     Выходит из ближайшего цикла или switch — break;
265   Ветка UNW_X86_EBX
265     Записывает в addr значение &uc->uc_mcontext.gregs[REG_EBX]
265     Выходит из ближайшего цикла или switch — break;
266   Ветка UNW_X86_ECX
266     Записывает в addr значение &uc->uc_mcontext.gregs[REG_ECX]
266     Выходит из ближайшего цикла или switch — break;
267   Ветка UNW_X86_EDX
267     Записывает в addr значение &uc->uc_mcontext.gregs[REG_EDX]
267     Выходит из ближайшего цикла или switch — break;
268   Ветка UNW_X86_ESI
268     Записывает в addr значение &uc->uc_mcontext.gregs[REG_ESI]
268     Выходит из ближайшего цикла или switch — break;
269   Ветка UNW_X86_EDI
269     Записывает в addr значение &uc->uc_mcontext.gregs[REG_EDI]
269     Выходит из ближайшего цикла или switch — break;
270   Ветка UNW_X86_EBP
270     Записывает в addr значение &uc->uc_mcontext.gregs[REG_EBP]
270     Выходит из ближайшего цикла или switch — break;
271   Ветка UNW_X86_EIP
271     Записывает в addr значение &uc->uc_mcontext.gregs[REG_EIP]
271     Выходит из ближайшего цикла или switch — break;
272   Ветка UNW_X86_ESP
272     Записывает в addr значение &uc->uc_mcontext.gregs[REG_ESP]
272     Выходит из ближайшего цикла или switch — break;
273   Ветка UNW_X86_TRAPNO
273     Записывает в addr значение &uc->uc_mcontext.gregs[REG_TRAPNO]
273     Выходит из ближайшего цикла или switch — break;
274   Ветка UNW_X86_CS
274     Записывает в addr значение &uc->uc_mcontext.gregs[REG_CS]
274     Выходит из ближайшего цикла или switch — break;
275   Ветка UNW_X86_EFLAGS
275     Записывает в addr значение &uc->uc_mcontext.gregs[REG_EFL]
275     Выходит из ближайшего цикла или switch — break;
276   Ветка UNW_X86_SS
276     Записывает в addr значение &uc->uc_mcontext.gregs[REG_SS]
276     Выходит из ближайшего цикла или switch — break;
278   Ветка default
279     Записывает в addr значение NULL
281 Возвращает addr
```

<a id="sym-1608709"></a>

## x86_local_resume

Source/ThirdParty/Android/libunwind/libunwind/src/x86/Gos-linux.c, строка 285 · function

```
HIDDEN int x86_local_resume(unw_addr_space_t as,unw_cursor_t * cursor,void * arg)
```

AST · строки 285–313

```
287 Объявляет — struct cursor *c = (struct cursor *) cursor;
288 Объявляет — ucontext_t *uc = c->uc;
294 Вызывает dwarf_make_proc_info (&c->dwarf)
296 Если (unlikely (c->sigcontext_format != X86_SCF_NONE))
298   Объявляет — struct sigcontext *sc = (struct sigcontext *) c->sigcontext_addr;
300   Вызывает Debug (8, "resuming at ip=%x via sigreturn(%p)\n", c->dwarf.ip, sc)
301   Ветка препроцессора — #if !defined(__ANDROID__)
302     Вызывает x86_sigreturn (sc)
305 Иначе
307   Вызывает Debug (8, "resuming at ip=%x via setcontext()\n", c->dwarf.ip)
308   Ветка препроцессора — #if !defined(__ANDROID__)
309     Вызывает setcontext (uc)
312 Возвращает -UNW_EINVAL
```

<a id="sym-1608710"></a>

## x86_sigreturn

Source/ThirdParty/Android/libunwind/libunwind/src/x86/Gos-linux.c, строка 317 · function

```
HIDDEN void x86_sigreturn(unw_cursor_t * cursor)
```

AST · строки 317–334

```
319 Объявляет — struct cursor *c = (struct cursor *) cursor;
320 Объявляет — struct sigcontext *sc = (struct sigcontext *) c->sigcontext_addr;
321 Объявляет — mcontext_t *sc_mcontext = &((ucontext_t*)sc)->uc_mcontext;
323 Вызывает memcpy(sc_mcontext, &c->uc->uc_mcontext, DWARF_NUM_PRESERVED_REGS * sizeof(unw_word_t))
326 Вызывает Debug (8, "resuming at ip=%llx via sigreturn(%p)\n", (unsigned long long) c->dwarf.ip, sc)
328 Операция — __asm__ __volatile__ ("mov %0, %%esp;" "mov %1, %%eax;" "syscall" :: "r"(sc), "i"(SYS_rt_sigreturn) : "memory")
333 Вызывает abort()
```

<a id="sym-1608711"></a>

## unw_reg_states_iterate

Source/ThirdParty/Android/libunwind/libunwind/src/x86/Greg_states_iterate.c, строка 31 · function

```
int unw_reg_states_iterate(unw_cursor_t * cursor,unw_reg_states_callback cb,void * token)
```

AST · строки 31–37

```
34 Объявляет — struct cursor *c = (struct cursor *) cursor;
36 Возвращает dwarf_reg_states_iterate (&c->dwarf, cb, token)
```

<a id="sym-1608712"></a>

## x86_scratch_loc

Source/ThirdParty/Android/libunwind/libunwind/src/x86/Gregs.c, строка 30 · function

```
HIDDEN dwarf_loc_t x86_scratch_loc(struct cursor * c,unw_regnum_t reg)
```

AST · строки 30–36

```
32 Если (c->sigcontext_addr)
33   Возвращает x86_get_scratch_loc (c, reg)
34 Иначе
35   Возвращает DWARF_REG_LOC (&c->dwarf, reg)
```

<a id="sym-1608713"></a>

## tdep_access_reg

Source/ThirdParty/Android/libunwind/libunwind/src/x86/Gregs.c, строка 39 · function

```
HIDDEN int tdep_access_reg(struct cursor * c,unw_regnum_t reg,unw_word_t * valp,int write)
```

AST · строки 39–119

```
42 Объявляет — dwarf_loc_t loc = DWARF_NULL_LOC;
43 Объявляет — unsigned int mask;
44 Объявляет — int arg_num;
46 Выбор ветви — switch (reg)
49   Ветка UNW_X86_EIP
50     Если (write)
51       Записывает в c->dwarf.ip значение *valp
52     Записывает в loc значение c->dwarf.loc[EIP]
53     Выходит из ближайшего цикла или switch — break;
55   Ветка UNW_X86_CFA
56     Если (write)
57       Возвращает -UNW_EREADONLYREG
58     Записывает в *valp значение c->dwarf.cfa
59     Возвращает 0
61   Ветка UNW_X86_EAX
62   Ветка UNW_X86_EDX
63     Записывает в arg_num значение reg - UNW_X86_EAX
64     Записывает в mask значение (1 << arg_num)
65     Если (write)
67       Записывает в c->dwarf.eh_args[arg_num] значение *valp
68       Обновляет c->dwarf.eh_valid_mask операцией |= с mask
69       Возвращает 0
71     Иначе
71       Если ((c->dwarf.eh_valid_mask & mask) != 0)
73         Записывает в *valp значение c->dwarf.eh_args[arg_num]
74         Возвращает 0
76       Иначе
77         Записывает в loc значение c->dwarf.loc[(reg == UNW_X86_EAX) ? EAX : EDX]
78     Выходит из ближайшего цикла или switch — break;
80   Ветка UNW_X86_ECX
80     Записывает в loc значение c->dwarf.loc[ECX]
80     Выходит из ближайшего цикла или switch — break;
81   Ветка UNW_X86_EBX
81     Записывает в loc значение c->dwarf.loc[EBX]
81     Выходит из ближайшего цикла или switch — break;
83   Ветка UNW_X86_ESP
83     Записывает в loc значение c->dwarf.loc[ESP]
83     Выходит из ближайшего цикла или switch — break;
84   Ветка UNW_X86_EBP
84     Записывает в loc значение c->dwarf.loc[EBP]
84     Выходит из ближайшего цикла или switch — break;
85   Ветка UNW_X86_ESI
85     Записывает в loc значение c->dwarf.loc[ESI]
85     Выходит из ближайшего цикла или switch — break;
86   Ветка UNW_X86_EDI
86     Записывает в loc значение c->dwarf.loc[EDI]
86     Выходит из ближайшего цикла или switch — break;
87   Ветка UNW_X86_EFLAGS
87     Записывает в loc значение c->dwarf.loc[EFLAGS]
87     Выходит из ближайшего цикла или switch — break;
88   Ветка UNW_X86_TRAPNO
88     Записывает в loc значение c->dwarf.loc[TRAPNO]
88     Выходит из ближайшего цикла или switch — break;
90   Ветка UNW_X86_FCW
91   Ветка UNW_X86_FSW
92   Ветка UNW_X86_FTW
93   Ветка UNW_X86_FOP
94   Ветка UNW_X86_FCS
95   Ветка UNW_X86_FIP
96   Ветка UNW_X86_FEA
97   Ветка UNW_X86_FDS
98   Ветка UNW_X86_MXCSR
99   Ветка UNW_X86_GS
100   Ветка UNW_X86_FS
101   Ветка UNW_X86_ES
102   Ветка UNW_X86_DS
103   Ветка UNW_X86_SS
104   Ветка UNW_X86_CS
105   Ветка UNW_X86_TSS
106   Ветка UNW_X86_LDT
107     Записывает в loc значение x86_scratch_loc (c, reg)
108     Выходит из ближайшего цикла или switch — break;
110   Ветка default
111     Вызывает Debug (1, "bad register number %u\n", reg)
112     Возвращает -UNW_EBADREG
115 Если (write)
116   Возвращает dwarf_put (&c->dwarf, loc, *valp)
117 Иначе
118   Возвращает dwarf_get (&c->dwarf, loc, valp)
```

<a id="sym-1608714"></a>

## tdep_access_fpreg

Source/ThirdParty/Android/libunwind/libunwind/src/x86/Gregs.c, строка 122 · function

```
HIDDEN int tdep_access_fpreg(struct cursor * c,unw_regnum_t reg,unw_fpreg_t * valp,int write)
```

AST · строки 122–178

```
125 Объявляет — struct dwarf_loc loc = DWARF_NULL_LOC;
127 Выбор ветви — switch (reg)
129   Ветка UNW_X86_ST0
130     Записывает в loc значение c->dwarf.loc[ST0]
131     Выходит из ближайшего цикла или switch — break;
134   Ветка UNW_X86_ST1
135   Ветка UNW_X86_ST2
136   Ветка UNW_X86_ST3
137   Ветка UNW_X86_ST4
138   Ветка UNW_X86_ST5
139   Ветка UNW_X86_ST6
140   Ветка UNW_X86_ST7
142   Ветка UNW_X86_XMM0
143   Ветка UNW_X86_XMM1
144   Ветка UNW_X86_XMM2
145   Ветка UNW_X86_XMM3
146   Ветка UNW_X86_XMM4
147   Ветка UNW_X86_XMM5
148   Ветка UNW_X86_XMM6
149   Ветка UNW_X86_XMM7
150   Ветка UNW_X86_XMM0_lo
151   Ветка UNW_X86_XMM0_hi
152   Ветка UNW_X86_XMM1_lo
153   Ветка UNW_X86_XMM1_hi
154   Ветка UNW_X86_XMM2_lo
155   Ветка UNW_X86_XMM2_hi
156   Ветка UNW_X86_XMM3_lo
157   Ветка UNW_X86_XMM3_hi
158   Ветка UNW_X86_XMM4_lo
159   Ветка UNW_X86_XMM4_hi
160   Ветка UNW_X86_XMM5_lo
161   Ветка UNW_X86_XMM5_hi
162   Ветка UNW_X86_XMM6_lo
163   Ветка UNW_X86_XMM6_hi
164   Ветка UNW_X86_XMM7_lo
165   Ветка UNW_X86_XMM7_hi
166     Записывает в loc значение x86_scratch_loc (c, reg)
167     Выходит из ближайшего цикла или switch — break;
169   Ветка default
170     Вызывает Debug (1, "bad register number %u\n", reg)
171     Возвращает -UNW_EBADREG
174 Если (write)
175   Возвращает dwarf_putfp (&c->dwarf, loc, *valp)
176 Иначе
177   Возвращает dwarf_getfp (&c->dwarf, loc, valp)
```

<a id="sym-1608715"></a>

## establish_machine_state

Source/ThirdParty/Android/libunwind/libunwind/src/x86/Gresume.c, строка 35 · function

```
int establish_machine_state(struct cursor * c)
```

AST · строки 35–76

```
37 Объявляет — int (*access_reg) (unw_addr_space_t, unw_regnum_t, unw_word_t *, int write, void *);
39 Объявляет — int (*access_fpreg) (unw_addr_space_t, unw_regnum_t, unw_fpreg_t *, int write, void *);
41 Объявляет — unw_addr_space_t as = c->dwarf.as;
42 Объявляет — void *arg = c->dwarf.as_arg;
43 Объявляет — unw_fpreg_t fpval;
44 Объявляет — unw_word_t val;
45 Объявляет — int reg;
47 Записывает в access_reg значение as->acc.access_reg
48 Записывает в access_fpreg значение as->acc.access_fpreg
50 Вызывает Debug (8, "copying out cursor state\n")
52 Цикл — for (reg = 0; reg <= UNW_REG_LAST; ++reg)
54   Вызывает Debug (16, "copying %s %d\n", unw_regname (reg), reg)
55   Если (unw_is_fpreg (reg))
57     Если (tdep_access_fpreg (c, reg, &fpval, 0) >= 0)
58       Вызывает (*access_fpreg) (as, reg, &fpval, 1, arg)
60   Иначе
62     Если (tdep_access_reg (c, reg, &val, 0) >= 0)
63       Вызывает (*access_reg) (as, reg, &val, 1, arg)
67 Если (c->dwarf.args_size)
69   Если (tdep_access_reg (c, UNW_X86_ESP, &val, 0) >= 0)
71     Обновляет val операцией += с c->dwarf.args_size
72     Вызывает (*access_reg) (as, UNW_X86_ESP, &val, 1, arg)
75 Возвращает 0
```

<a id="sym-1608716"></a>

## unw_resume

Source/ThirdParty/Android/libunwind/libunwind/src/x86/Gresume.c, строка 79 · function

```
int unw_resume(unw_cursor_t * cursor)
```

AST · строки 79–91

```
81 Объявляет — struct cursor *c = (struct cursor *) cursor;
82 Объявляет — int ret;
84 Вызывает Debug (1, "(cursor=%p)\n", c)
86 Если ((ret = establish_machine_state (c)) < 0)
87   Возвращает ret
89 Возвращает (*c->dwarf.as->acc.resume) (c->dwarf.as, (unw_cursor_t *) c, c->dwarf.as_arg)
```

<a id="sym-1608717"></a>

## unw_step

Source/ThirdParty/Android/libunwind/libunwind/src/x86/Gstep.c, строка 30 · function

```
int unw_step(unw_cursor_t * cursor)
```

AST · строки 30–117

```
32 Объявляет — struct cursor *c = (struct cursor *) cursor;
33 Объявляет — int ret, i;
35 Вызывает Debug (1, "(cursor=%p, ip=0x%08x)\n", c, (unsigned) c->dwarf.ip)
38 Записывает в ret значение dwarf_step (&c->dwarf)
40 Если (ret < 0 && ret != -UNW_ENOINFO)
42   Вызывает Debug (2, "returning %d\n", ret)
43   Возвращает ret
46 Если (unlikely (ret < 0))
50   Объявляет — struct dwarf_loc ebp_loc, eip_loc, esp_loc;
54   Записывает в c->validate значение 1
56   Вызывает Debug (13, "dwarf_step() failed (ret=%d), trying frame-chain\n", ret)
58   Если (unw_is_signal_frame (cursor) > 0)
60     Записывает в ret значение x86_handle_signal_frame(cursor)
61     Если (ret < 0)
63       Вызывает Debug (2, "returning 0\n")
64       Возвращает 0
67   Иначе
69     Записывает в ret значение dwarf_get (&c->dwarf, c->dwarf.loc[EBP], &c->dwarf.cfa)
70     Если (ret < 0)
72       Вызывает Debug (2, "returning %d\n", ret)
73       Возвращает ret
76     Вызывает Debug (13, "[EBP=0x%x] = 0x%x\n", DWARF_GET_LOC (c->dwarf.loc[EBP]), c->dwarf.cfa)
79     Записывает в ebp_loc значение DWARF_LOC (c->dwarf.cfa, 0)
80     Записывает в esp_loc значение DWARF_VAL_LOC (c, c->dwarf.cfa + 8)
81     Записывает в eip_loc значение DWARF_LOC (c->dwarf.cfa + 4, 0)
82     Обновляет c->dwarf.cfa операцией += с 8
87     Цикл — for (i = 0; i < DWARF_NUM_PRESERVED_REGS; ++i)
88       Записывает в c->dwarf.loc[i] значение DWARF_NULL_LOC
90     Записывает в c->dwarf.loc[EBP] значение ebp_loc
91     Записывает в c->dwarf.loc[ESP] значение esp_loc
92     Записывает в c->dwarf.loc[EIP] значение eip_loc
93     Записывает в c->dwarf.use_prev_instr значение 1
96   Если (!DWARF_IS_NULL_LOC (c->dwarf.loc[EBP]))
98     Записывает в ret значение dwarf_get (&c->dwarf, c->dwarf.loc[EIP], &c->dwarf.ip)
99     Если (ret < 0)
101       Вызывает Debug (13, "dwarf_get([EIP=0x%x]) failed\n", DWARF_GET_LOC (c->dwarf.loc[EIP]))
102       Вызывает Debug (2, "returning %d\n", ret)
103       Возвращает ret
105     Иначе
107       Вызывает Debug (13, "[EIP=0x%x] = 0x%x\n", DWARF_GET_LOC (c->dwarf.loc[EIP]), c->dwarf.ip)
111   Иначе
112     Записывает в c->dwarf.ip значение 0
114 Записывает в ret значение (c->dwarf.ip == 0) ? 0 : 1
115 Вызывает Debug (2, "returning %d\n", ret)
116 Возвращает ret
```

<a id="sym-1608718"></a>

## unw_is_fpreg

Source/ThirdParty/Android/libunwind/libunwind/src/x86/is_fpreg.c, строка 29 · function

```
int unw_is_fpreg(int regnum)
```

AST · строки 29–34

```
31 Возвращает ((regnum >= UNW_X86_ST0 && regnum <= UNW_X86_ST7) || (regnum >= UNW_X86_XMM0_lo && regnum <= UNW_X86_XMM7_hi) || (regnum >= UNW_X86_XMM0 && regnum <= UNW_X86_XMM7))
```

<a id="sym-1608719"></a>

## unw_regname

Source/ThirdParty/Android/libunwind/libunwind/src/x86/regname.c, строка 21 · function

```
const char * unw_regname(unw_regnum_t reg)
```

AST · строки 21–27

```
23 Если (reg < (unw_regnum_t) ARRAY_SIZE (regname))
24   Возвращает regname[reg]
25 Иначе
26   Возвращает "???"
```

<a id="sym-1608720"></a>

## unw_apply_reg_state

Source/ThirdParty/Android/libunwind/libunwind/src/x86_64/Gapply_reg_state.c, строка 31 · function

```
int unw_apply_reg_state(unw_cursor_t * cursor,void * reg_states_data)
```

AST · строки 31–37

```
34 Объявляет — struct cursor *c = (struct cursor *) cursor;
36 Возвращает dwarf_apply_reg_state (&c->dwarf, (dwarf_reg_state_t *)reg_states_data)
```

<a id="sym-1608721"></a>

## unw_create_addr_space

Source/ThirdParty/Android/libunwind/libunwind/src/x86_64/Gcreate_addr_space.c, строка 38 · function

```
unw_addr_space_t unw_create_addr_space(unw_accessors_t * a,int byte_order)
```

AST · строки 38–61

```
40 Ветка препроцессора — #ifdef UNW_LOCAL_ONLY
41   Возвращает NULL
42   Ветка препроцессора — #else
43     Объявляет — unw_addr_space_t as;
48     Если (byte_order != 0 && byte_order != __LITTLE_ENDIAN)
49       Возвращает NULL
51     Записывает в as значение malloc (sizeof (*as))
52     Если (!as)
53       Возвращает NULL
55     Вызывает memset (as, 0, sizeof (*as))
57     Записывает в as->acc значение *a
59     Возвращает as
```

<a id="sym-1608722"></a>

## unw_get_proc_info

Source/ThirdParty/Android/libunwind/libunwind/src/x86_64/Gget_proc_info.c, строка 31 · function

```
int unw_get_proc_info(unw_cursor_t * cursor,unw_proc_info_t * pi)
```

AST · строки 31–48

```
33 Объявляет — struct cursor *c = (struct cursor *) cursor;
35 Если (dwarf_make_proc_info (&c->dwarf) < 0)
41   Вызывает memset (pi, 0, sizeof (*pi))
42   Записывает в pi->start_ip значение c->dwarf.ip
43   Записывает в pi->end_ip значение c->dwarf.ip + 1
44   Возвращает 0
46 Записывает в *pi значение c->dwarf.pi
47 Возвращает 0
```

<a id="sym-1608723"></a>

## unw_get_save_loc

Source/ThirdParty/Android/libunwind/libunwind/src/x86_64/Gget_save_loc.c, строка 31 · function

```
int unw_get_save_loc(unw_cursor_t * cursor,int reg,unw_save_loc_t * sloc)
```

AST с фрагментами · строки 31–74

```
33 Объявляет — struct cursor *c = (struct cursor *) cursor;
34 Объявляет — dwarf_loc_t loc;
36 Записывает в loc значение DWARF_NULL_LOC
38 Выбор ветви — switch (reg)
40   Ветка UNW_X86_64_RBX
40     Записывает в loc значение c->dwarf.loc[RBX]
40     Выходит из ближайшего цикла или switch — break;
41   Ветка UNW_X86_64_RSP
41     Записывает в loc значение c->dwarf.loc[RSP]
41     Выходит из ближайшего цикла или switch — break;
42   Ветка UNW_X86_64_RBP
42     Записывает в loc значение c->dwarf.loc[RBP]
42     Выходит из ближайшего цикла или switch — break;
43   Ветка UNW_X86_64_R12
43     Записывает в loc значение c->dwarf.loc[R12]
43     Выходит из ближайшего цикла или switch — break;
44   Ветка UNW_X86_64_R13
44     Записывает в loc значение c->dwarf.loc[R13]
44     Выходит из ближайшего цикла или switch — break;
45   Ветка UNW_X86_64_R14
45     Записывает в loc значение c->dwarf.loc[R14]
45     Выходит из ближайшего цикла или switch — break;
46   Ветка UNW_X86_64_R15
46     Записывает в loc значение c->dwarf.loc[R15]
46     Выходит из ближайшего цикла или switch — break;
47   Ветка UNW_X86_64_RIP
47     Записывает в loc значение c->dwarf.loc[RIP]
47     Выходит из ближайшего цикла или switch — break;
49   Ветка default
50     Выходит из ближайшего цикла или switch — break;
53 Вызывает memset (sloc, 0, sizeof (*sloc))
55 Если (DWARF_IS_NULL_LOC (loc))
57   Записывает в sloc->type значение UNW_SLT_NONE
58   Возвращает 0
61 Ветка препроцессора — #if !defined(UNW_LOCAL_ONLY)
62   Если (DWARF_IS_REG_LOC (loc))
64     Записывает в sloc->type значение UNW_SLT_REG
65     Записывает в sloc->u.regnum значение DWARF_GET_LOC (loc)
67   Фрагмент с неоднозначным синтаксисом — else
70 Записывает в sloc->type значение UNW_SLT_MEMORY
71 Записывает в sloc->u.addr значение DWARF_GET_LOC (loc)
73 Возвращает 0
```

<a id="sym-1608724"></a>

## define_lock

Source/ThirdParty/Android/libunwind/libunwind/src/x86_64/Gglobal.c, строка 33 · prototype

```
HIDDEN define_lock(x86_64_lock)
```

Реализация для этой записи пока не установлена.

<a id="sym-1608725"></a>

## tdep_init

Source/ThirdParty/Android/libunwind/libunwind/src/x86_64/Gglobal.c, строка 78 · function

```
HIDDEN void tdep_init(void)
```

AST · строки 78–106

```
80 Объявляет — intrmask_t saved_mask;
81 Объявляет — intrmask_t full_mask;
82 Вызывает sigfillset (&full_mask)
84 Вызывает SIGPROCMASK (SIG_SETMASK, &full_mask, &saved_mask)
85 Вызывает mutex_lock (&x86_64_lock)
87 Если (atomic_load(&tdep_init_done))
89   Переходит к метке — goto out;
91 Вызывает sigfillset (&unwi_full_mask)
92 Вызывает mi_init ()
94 Вызывает dwarf_init ()
96 Ветка препроцессора — #ifndef UNW_REMOTE_ONLY
97   Вызывает tdep_init_mem_validate ()
99   Вызывает x86_64_local_addr_space_init ()
101 Вызывает atomic_store(&tdep_init_done, 1)
103 Операция — out: mutex_unlock(&x86_64_lock);
105 Вызывает SIGPROCMASK (SIG_SETMASK, &saved_mask, NULL)
```

<a id="sym-1608726"></a>

## put_unwind_info

Source/ThirdParty/Android/libunwind/libunwind/src/x86_64/Ginit.c, строка 57 · function

```
void put_unwind_info(unw_addr_space_t as,unw_proc_info_t * proc_info,void * arg)
```

AST · строки 57–60

```
58 Пустое тело функции.
```

<a id="sym-1608727"></a>

## get_dyn_info_list_addr

Source/ThirdParty/Android/libunwind/libunwind/src/x86_64/Ginit.c, строка 63 · function

```
int get_dyn_info_list_addr(unw_addr_space_t as,unw_word_t * dyn_info_list_addr,void * arg)
```

AST · строки 63–74

```
66 Ветка препроцессора — #ifndef UNW_LOCAL_ONLY
67   Операция — # pragma weak _U_dyn_info_list_addr
68   Если (!_U_dyn_info_list_addr)
69     Возвращает -UNW_ENOINFO
72 Записывает в *dyn_info_list_addr значение _U_dyn_info_list_addr ()
73 Возвращает 0
```

<a id="sym-1608728"></a>

## do_pipe2

Source/ThirdParty/Android/libunwind/libunwind/src/x86_64/Ginit.c, строка 80 · function

```
void do_pipe2(int pipefd[2])
```

AST · строки 80–83

```
82 Вызывает pipe2 (pipefd, O_CLOEXEC | O_NONBLOCK)
```

<a id="sym-1608729"></a>

## set_pipe_flags

Source/ThirdParty/Android/libunwind/libunwind/src/x86_64/Ginit.c, строка 86 · function

```
void set_pipe_flags(int fd)
```

AST · строки 86–96

```
88 Объявляет — int fd_flags = fcntl (fd, F_GETFD, 0);
89 Объявляет — int status_flags = fcntl (fd, F_GETFL, 0);
91 Обновляет fd_flags операцией |= с FD_CLOEXEC
92 Вызывает fcntl (fd, F_SETFD, fd_flags)
94 Обновляет status_flags операцией |= с O_NONBLOCK
95 Вызывает fcntl (fd, F_SETFL, status_flags)
```

<a id="sym-1608730"></a>

## do_pipe2

Source/ThirdParty/Android/libunwind/libunwind/src/x86_64/Ginit.c, строка 99 · function

```
void do_pipe2(int pipefd[2])
```

AST · строки 99–104

```
101 Вызывает pipe (pipefd)
102 Вызывает set_pipe_flags(pipefd[0])
103 Вызывает set_pipe_flags(pipefd[1])
```

<a id="sym-1608731"></a>

## open_pipe

Source/ThirdParty/Android/libunwind/libunwind/src/x86_64/Ginit.c, строка 108 · function

```
void open_pipe(void)
```

AST · строки 108–116

```
110 Если (mem_validate_pipe[0] != -1)
111   Вызывает close (mem_validate_pipe[0])
112 Если (mem_validate_pipe[1] != -1)
113   Вызывает close (mem_validate_pipe[1])
115 Вызывает do_pipe2 (mem_validate_pipe)
```

<a id="sym-1608732"></a>

## write_validate

Source/ThirdParty/Android/libunwind/libunwind/src/x86_64/Ginit.c, строка 120 · function

```
ALWAYS_INLINE int write_validate(void * addr)
```

AST · строки 120–151

```
122 Объявляет — int ret = -1;
123 Объявляет — ssize_t bytes = 0;
125 Тело цикла — do
127   Объявляет — char buf;
128   Записывает в bytes значение read (mem_validate_pipe[0], &buf, 1)
125 Условие продолжения — ( errno == EINTR )
132 Объявляет — int valid_read = (bytes > 0 || errno == EAGAIN || errno == EWOULDBLOCK);
133 Если (!valid_read)
136   Вызывает open_pipe ()
139 Тело цикла — do
141   Ветка препроцессора — #ifdef HAVE_SYS_SYSCALL_H
143     Записывает в ret значение syscall (SYS_write, mem_validate_pipe[1], addr, 1)
144     Ветка препроцессора — #else
145       Записывает в ret значение write (mem_validate_pipe[1], addr, 1)
139 Условие продолжения — ( errno == EINTR )
150 Возвращает ret
```

<a id="sym-1608733"></a>

## msync_validate

Source/ThirdParty/Android/libunwind/libunwind/src/x86_64/Ginit.c, строка 154 · function

```
int msync_validate(void * addr,size_t len)
```

AST · строки 154–162

```
156 Если (msync (addr, len, MS_ASYNC) != 0)
158   Возвращает -1
161 Возвращает write_validate (addr)
```

<a id="sym-1608734"></a>

## mincore_validate

Source/ThirdParty/Android/libunwind/libunwind/src/x86_64/Ginit.c, строка 165 · function

```
int mincore_validate(void * addr,size_t len)
```

AST · строки 165–177

```
167 Объявляет — unsigned char mvec[2];
171 Если (mincore (addr, len, (unsigned char *)mvec) != 0)
173   Возвращает -1
176 Возвращает write_validate (addr)
```

<a id="sym-1608735"></a>

## tdep_init_mem_validate

Source/ThirdParty/Android/libunwind/libunwind/src/x86_64/Ginit.c, строка 185 · function

```
HIDDEN void tdep_init_mem_validate(void)
```

AST с фрагментами · строки 185–208

```
187 Вызывает open_pipe ()
189 Ветка препроцессора — #ifdef HAVE_MINCORE
190   Объявляет — unsigned char present = 1;
191   Объявляет — size_t len = unw_page_size;
192   Объявляет — unw_word_t addr = uwn_page_start((unw_word_t)&present);
193   Объявляет — unsigned char mvec[1];
194   Объявляет — int ret;
195   Цикл с условием — while ((ret = mincore ((void*)addr, len, (unsigned char *)mvec)) == -1 && errno == EAGAIN)
197   Если (ret == 0)
199     Вызывает Debug(1, "using mincore to validate memory\n")
200     Записывает в mem_validate_func значение mincore_validate
202   Фрагмент с неоднозначным синтаксисом — else
205 Вызывает Debug(1, "using msync to validate memory\n")
206 Записывает в mem_validate_func значение msync_validate
```

<a id="sym-1608736"></a>

## is_cached_valid_mem

Source/ThirdParty/Android/libunwind/libunwind/src/x86_64/Ginit.c, строка 218 · function

```
int is_cached_valid_mem(unw_word_t addr)
```

AST · строки 218–227

```
220 Объявляет — int i;
221 Цикл — for (i = 0; i < NLGA; i++)
223   Если (addr == last_good_addr[i])
224     Возвращает 1
226 Возвращает 0
```

<a id="sym-1608737"></a>

## cache_valid_mem

Source/ThirdParty/Android/libunwind/libunwind/src/x86_64/Ginit.c, строка 230 · function

```
void cache_valid_mem(unw_word_t addr)
```

AST · строки 230–246

```
232 Объявляет — int i, victim;
233 Записывает в victim значение lga_victim
234 Цикл — for (i = 0; i < NLGA; i++)
235   Если (last_good_addr[victim] == 0)
236     Записывает в last_good_addr[victim] значение addr
237     Завершает вызов без значения
239   Записывает в victim значение (victim + 1) % NLGA
243 Записывает в last_good_addr[victim] значение addr
244 Записывает в victim значение (victim + 1) % NLGA
245 Записывает в lga_victim значение victim
```

<a id="sym-1608738"></a>

## is_cached_valid_mem

Source/ThirdParty/Android/libunwind/libunwind/src/x86_64/Ginit.c, строка 254 · function

```
int is_cached_valid_mem(unw_word_t addr)
```

AST · строки 254–263

```
256 Объявляет — int i;
257 Цикл — for (i = 0; i < NLGA; i++)
259   Если (addr == atomic_load(&last_good_addr[i]))
260     Возвращает 1
262 Возвращает 0
```

<a id="sym-1608739"></a>

## cache_valid_mem

Source/ThirdParty/Android/libunwind/libunwind/src/x86_64/Ginit.c, строка 266 · function

```
void cache_valid_mem(unw_word_t addr)
```

AST · строки 266–282

```
268 Объявляет — int i, victim;
269 Записывает в victim значение atomic_load(&lga_victim)
270 Объявляет — unw_word_t zero = 0;
271 Цикл — for (i = 0; i < NLGA; i++)
272   Если (atomic_compare_exchange_strong(&last_good_addr[victim], &zero, addr))
273     Завершает вызов без значения
275   Записывает в victim значение (victim + 1) % NLGA
279 Вызывает atomic_store(&last_good_addr[victim], addr)
280 Записывает в victim значение (victim + 1) % NLGA
281 Вызывает atomic_store(&lga_victim, victim)
```

<a id="sym-1608740"></a>

## validate_mem

Source/ThirdParty/Android/libunwind/libunwind/src/x86_64/Ginit.c, строка 286 · function

```
int validate_mem(unw_word_t addr)
```

AST · строки 286–303

```
288 Объявляет — size_t len = unw_page_size;
289 Записывает в addr значение uwn_page_start(addr)
291 Если (addr == 0)
292   Возвращает -1
294 Если (is_cached_valid_mem(addr))
295   Возвращает 0
297 Если (mem_validate_func ((void *) addr, len) == -1)
298   Возвращает -1
300 Вызывает cache_valid_mem(addr)
302 Возвращает 0
```

<a id="sym-1608741"></a>

## access_mem

Source/ThirdParty/Android/libunwind/libunwind/src/x86_64/Ginit.c, строка 314 · function

```
int access_mem(unw_addr_space_t as,unw_word_t addr,unw_word_t * val,int write,void * arg)
```

AST · строки 314–338

```
317 Если (unlikely (write))
319   Вызывает Debug (16, "mem[%016lx] <- %lx\n", addr, *val)
320   Записывает в *(unw_word_t *) addr значение *val
322 Иначе
325   Если (unlikely (AS_ARG_GET_VALIDATE(arg)) && unlikely (validate_mem (addr)))
327     Вызывает Debug (16, "mem[%016lx] -> invalid\n", addr)
329     Записывает в ue_x86_64_validate_fault значение 1
330     Записывает в ue_x86_64_validate_fault_addr значение addr
332     Возвращает -1
334   Записывает в *val значение *(unw_word_t *) addr
335   Вызывает Debug (16, "mem[%016lx] -> %lx\n", addr, *val)
337 Возвращает 0
```

<a id="sym-1608742"></a>

## access_reg

Source/ThirdParty/Android/libunwind/libunwind/src/x86_64/Ginit.c, строка 341 · function

```
int access_reg(unw_addr_space_t as,unw_regnum_t reg,unw_word_t * val,int write,void * arg)
```

AST · строки 341–368

```
344 Объявляет — unw_word_t *addr;
345 Объявляет — ucontext_t *uc = AS_ARG_GET_UC_PTR(arg);
347 Если (unw_is_fpreg (reg))
348   Переходит к метке — goto badreg;
350 Если (!(addr = x86_64_r_uc_addr (uc, reg)))
351   Переходит к метке — goto badreg;
353 Если (write)
355   Записывает в *(unw_word_t *) addr значение *val
356   Вызывает Debug (12, "%s <- 0x%016lx\n", unw_regname (reg), *val)
358 Иначе
360   Записывает в *val значение *(unw_word_t *) addr
361   Вызывает Debug (12, "%s -> 0x%016lx\n", unw_regname (reg), *val)
363 Возвращает 0
365 Операция — badreg: Debug (1, "bad register number %u\n", reg);
367 Возвращает -UNW_EBADREG
```

<a id="sym-1608743"></a>

## access_fpreg

Source/ThirdParty/Android/libunwind/libunwind/src/x86_64/Ginit.c, строка 371 · function

```
int access_fpreg(unw_addr_space_t as,unw_regnum_t reg,unw_fpreg_t * val,int write,void * arg)
```

AST · строки 371–401

```
374 Объявляет — ucontext_t *uc = AS_ARG_GET_UC_PTR(arg);
375 Объявляет — unw_fpreg_t *addr;
377 Если (!unw_is_fpreg (reg))
378   Переходит к метке — goto badreg;
380 Если (!(addr = x86_64_r_uc_addr (uc, reg)))
381   Переходит к метке — goto badreg;
383 Если (write)
385   Вызывает Debug (12, "%s <- %08lx.%08lx.%08lx\n", unw_regname (reg), ((long *)val)[0], ((long *)val)[1], ((long *)val)[2])
387   Записывает в *(unw_fpreg_t *) addr значение *val
389 Иначе
391   Записывает в *val значение *(unw_fpreg_t *) addr
392   Вызывает Debug (12, "%s -> %08lx.%08lx.%08lx\n", unw_regname (reg), ((long *)val)[0], ((long *)val)[1], ((long *)val)[2])
395 Возвращает 0
397 Операция — badreg: Debug (1, "bad register number %u\n", reg);
400 Возвращает -UNW_EBADREG
```

<a id="sym-1608744"></a>

## get_static_proc_name

Source/ThirdParty/Android/libunwind/libunwind/src/x86_64/Ginit.c, строка 404 · function

```
int get_static_proc_name(unw_addr_space_t as,unw_word_t ip,char * buf,size_t buf_len,unw_word_t * offp,void * arg)
```

AST · строки 404–409

```
408 Возвращает _Uelf64_get_proc_name (as, getpid (), ip, buf, buf_len, offp)
```

<a id="sym-1608745"></a>

## x86_64_local_addr_space_init

Source/ThirdParty/Android/libunwind/libunwind/src/x86_64/Ginit.c, строка 412 · function

```
HIDDEN void x86_64_local_addr_space_init(void)
```

AST · строки 412–425

```
414 Вызывает memset (&local_addr_space, 0, sizeof (local_addr_space))
415 Записывает в local_addr_space.caching_policy значение UNWI_DEFAULT_CACHING_POLICY
416 Записывает в local_addr_space.acc.find_proc_info значение dwarf_find_proc_info
417 Записывает в local_addr_space.acc.put_unwind_info значение put_unwind_info
418 Записывает в local_addr_space.acc.get_dyn_info_list_addr значение get_dyn_info_list_addr
419 Записывает в local_addr_space.acc.access_mem значение access_mem
420 Записывает в local_addr_space.acc.access_reg значение access_reg
421 Записывает в local_addr_space.acc.access_fpreg значение access_fpreg
422 Записывает в local_addr_space.acc.resume значение x86_64_local_resume
423 Записывает в local_addr_space.acc.get_proc_name значение get_static_proc_name
424 Вызывает unw_flush_cache (&local_addr_space, 0, 0)
```

<a id="sym-1608746"></a>

## unw_set_validate

Source/ThirdParty/Android/libunwind/libunwind/src/x86_64/Ginit.c, строка 437 · function

```
void unw_set_validate(unw_cursor_t * cursor,int v)
```

AST · строки 437–444

```
439 Объявляет — struct cursor *c = (struct cursor *)cursor;
440 Объявляет — uintptr_t *packed = (uintptr_t *) &c->dwarf.as_arg;
441 Записывает в *packed значение (*packed & AS_ARG_UCONTEXT_MASK) | (AS_ARG_VALIDATE_MASK & (uintptr_t) v)
442 Записывает в ue_x86_64_validate_fault значение 0
443 Записывает в ue_x86_64_validate_fault_addr значение 0
```

<a id="sym-1608747"></a>

## unw_check_validate_fault

Source/ThirdParty/Android/libunwind/libunwind/src/x86_64/Ginit.c, строка 447 · function

```
int unw_check_validate_fault(unw_cursor_t * cursor)
```

AST · строки 447–451

```
449 Операция — (void) cursor
450 Возвращает ue_x86_64_validate_fault
```

<a id="sym-1608748"></a>

## unw_get_validate_fault_addr

Source/ThirdParty/Android/libunwind/libunwind/src/x86_64/Ginit.c, строка 454 · function

```
unw_word_t unw_get_validate_fault_addr(unw_cursor_t * cursor)
```

AST · строки 454–458

```
456 Операция — (void) cursor
457 Возвращает ue_x86_64_validate_fault_addr
```

<a id="sym-1608749"></a>

## unw_init_local

Source/ThirdParty/Android/libunwind/libunwind/src/x86_64/Ginit_local.c, строка 35 · function

```
int unw_init_local(unw_cursor_t * cursor,ucontext_t * uc)
```

AST · строки 35–38

```
37 Возвращает -UNW_EINVAL
```

<a id="sym-1608750"></a>

## unw_init_local_common

Source/ThirdParty/Android/libunwind/libunwind/src/x86_64/Ginit_local.c, строка 43 · function

```
int unw_init_local_common(unw_cursor_t * cursor,ucontext_t * uc,unsigned use_prev_instr)
```

AST · строки 43–55

```
45 Объявляет — struct cursor *c = (struct cursor *) cursor;
47 Если (unlikely (!atomic_load(&tdep_init_done)))
48   Вызывает tdep_init ()
50 Вызывает Debug (1, "(cursor=%p)\n", c)
52 Записывает в c->dwarf.as значение unw_local_addr_space
53 Записывает в c->dwarf.as_arg значение dwarf_build_as_arg(uc, /*validate*/ 0)
54 Возвращает common_init (c, use_prev_instr)
```

<a id="sym-1608751"></a>

## unw_init_local

Source/ThirdParty/Android/libunwind/libunwind/src/x86_64/Ginit_local.c, строка 58 · function

```
int unw_init_local(unw_cursor_t * cursor,ucontext_t * uc)
```

Возвращает результат unw_init_local_common с аргументами cursor, uc, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает unw_init_local_common(cursor, uc, 1)
```

<a id="sym-1608752"></a>

## unw_init_local2

Source/ThirdParty/Android/libunwind/libunwind/src/x86_64/Ginit_local.c, строка 64 · function

```
int unw_init_local2(unw_cursor_t * cursor,ucontext_t * uc,int flag)
```

AST · строки 64–78

```
66 Если (!flag)
68   Возвращает unw_init_local_common(cursor, uc, 1)
70 Иначе
70   Если (flag == UNW_INIT_SIGNAL_FRAME)
72     Возвращает unw_init_local_common(cursor, uc, 0)
74   Иначе
76     Возвращает -UNW_EINVAL
```

<a id="sym-1608753"></a>

## unw_init_remote

Source/ThirdParty/Android/libunwind/libunwind/src/x86_64/Ginit_remote.c, строка 33 · function

```
int unw_init_remote(unw_cursor_t * cursor,unw_addr_space_t as,void * as_arg)
```

AST · строки 33–56

```
35 Ветка препроцессора — #ifdef UNW_LOCAL_ONLY
36   Возвращает -UNW_EINVAL
37   Ветка препроцессора — #else /* !UNW_LOCAL_ONLY */
38     Объявляет — struct cursor *c = (struct cursor *) cursor;
40     Если (!atomic_load(&tdep_init_done))
41       Вызывает tdep_init ()
43     Вызывает Debug (1, "(cursor=%p)\n", c)
45     Записывает в c->dwarf.as значение as
46     Если (as == unw_local_addr_space)
48       Записывает в c->dwarf.as_arg значение dwarf_build_as_arg(as_arg, /*validate*/ 0)
50     Иначе
52       Записывает в c->dwarf.as_arg значение as_arg
54     Возвращает common_init (c, 0)
```

<a id="sym-1608754"></a>

## unw_is_signal_frame

Source/ThirdParty/Android/libunwind/libunwind/src/x86_64/Gos-freebsd.c, строка 37 · function

```
int unw_is_signal_frame(unw_cursor_t * cursor)
```

AST · строки 37–88

```
40 Объявляет — struct cursor *c = (struct cursor *) cursor;
41 Объявляет — unw_word_t w0, w1, w2, b0, ip;
42 Объявляет — unw_addr_space_t as;
43 Объявляет — unw_accessors_t *a;
44 Объявляет — void *arg;
45 Объявляет — int ret;
47 Записывает в as значение c->dwarf.as
48 Записывает в a значение unw_get_accessors_int (as)
49 Записывает в arg значение c->dwarf.as_arg
60 Записывает в ip значение c->dwarf.ip
61 Записывает в c->sigcontext_format значение X86_64_SCF_NONE
62 Если ((ret = (*a->access_mem) (as, ip, &w0, 0, arg)) < 0 || (ret = (*a->access_mem) (as, ip + 8, &w1, 0, arg)) < 0 || (ret = (*a->access_mem) (as, ip + 16, &w2, 0, arg)) < 0)
65   Возвращает 0
66 Обновляет w2 операцией &= с 0xffffff
67 Если (w0 == 0x48006a10247c8d48 && w1 == 0x050f000001a1c0c7 && w2 == 0x0000000000fdebf4)
71   Записывает в c->sigcontext_format значение X86_64_SCF_FREEBSD_SIGFRAME
72   Возвращает (c->sigcontext_format)
78 Если ((ret = (*a->access_mem) (as, ip - 5, &b0, 0, arg)) < 0)
79   Возвращает (0)
80 Вызывает Debug (12, "b0 0x%lx\n", b0)
81 Если ((b0 & 0xffffffffffffff) == 0x050fca89490000 || (b0 & 0xffffffffff) == 0x050fca8949)
84   Записывает в c->sigcontext_format значение X86_64_SCF_FREEBSD_SYSCALL
85   Возвращает (c->sigcontext_format)
87 Возвращает (X86_64_SCF_NONE)
```

<a id="sym-1608755"></a>

## x86_64_handle_signal_frame

Source/ThirdParty/Android/libunwind/libunwind/src/x86_64/Gos-freebsd.c, строка 91 · function

```
HIDDEN int x86_64_handle_signal_frame(unw_cursor_t * cursor)
```

AST · строки 91–157

```
93 Объявляет — struct cursor *c = (struct cursor *) cursor;
94 Объявляет — unw_word_t ucontext;
95 Объявляет — int i, ret;
97 Если (c->sigcontext_format == X86_64_SCF_FREEBSD_SIGFRAME)
99   Записывает в ucontext значение c->dwarf.cfa + offsetof(struct sigframe, sf_uc)
100   Записывает в c->sigcontext_addr значение c->dwarf.cfa
101   Вызывает Debug(1, "signal frame, skip over trampoline\n")
103   Объявляет — struct dwarf_loc rsp_loc = DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_RSP, 0);
104   Записывает в ret значение dwarf_get (&c->dwarf, rsp_loc, &c->dwarf.cfa)
105   Если (ret < 0)
107     Вызывает Debug (2, "returning %d\n", ret)
108     Возвращает ret
111   Цикл — for (i = 0; i < DWARF_NUM_PRESERVED_REGS; ++i)
112     Записывает в c->dwarf.loc[i] значение DWARF_NULL_LOC
114   Записывает в c->dwarf.loc[RAX] значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_RAX, 0)
115   Записывает в c->dwarf.loc[RDX] значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_RDX, 0)
116   Записывает в c->dwarf.loc[RCX] значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_RCX, 0)
117   Записывает в c->dwarf.loc[RBX] значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_RBX, 0)
118   Записывает в c->dwarf.loc[RSI] значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_RSI, 0)
119   Записывает в c->dwarf.loc[RDI] значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_RDI, 0)
120   Записывает в c->dwarf.loc[RBP] значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_RBP, 0)
121   Записывает в c->dwarf.loc[RSP] значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_RSP, 0)
122   Записывает в c->dwarf.loc[ R8] значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_R8, 0)
123   Записывает в c->dwarf.loc[ R9] значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_R9, 0)
124   Записывает в c->dwarf.loc[R10] значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_R10, 0)
125   Записывает в c->dwarf.loc[R11] значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_R11, 0)
126   Записывает в c->dwarf.loc[R12] значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_R12, 0)
127   Записывает в c->dwarf.loc[R13] значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_R13, 0)
128   Записывает в c->dwarf.loc[R14] значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_R14, 0)
129   Записывает в c->dwarf.loc[R15] значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_R15, 0)
130   Записывает в c->dwarf.loc[RIP] значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_RIP, 0)
132   Возвращает 0
134 Иначе
134   Если (c->sigcontext_format == X86_64_SCF_FREEBSD_SYSCALL)
136     Записывает в c->dwarf.loc[RCX] значение c->dwarf.loc[R10]
139     Записывает в c->dwarf.loc[RSP] значение DWARF_VAL_LOC (c, c->dwarf.cfa + 8)
140     Записывает в c->dwarf.loc[RIP] значение DWARF_LOC (c->dwarf.cfa, 0)
141     Записывает в ret значение dwarf_get (&c->dwarf, c->dwarf.loc[RIP], &c->dwarf.ip)
142     Вызывает Debug (1, "Frame Chain [RIP=0x%Lx] = 0x%Lx\n", (unsigned long long) DWARF_GET_LOC (c->dwarf.loc[RIP]), (unsigned long long) c->dwarf.ip)
145     Если (ret < 0)
147       Вызывает Debug (2, "returning %d\n", ret)
148       Возвращает ret
150     Обновляет c->dwarf.cfa операцией += с 8
151     Записывает в c->dwarf.use_prev_instr значение 1
152     Возвращает 1
154   Иначе
155     Возвращает -UNW_EBADFRAME
```

<a id="sym-1608756"></a>

## x86_64_r_uc_addr

Source/ThirdParty/Android/libunwind/libunwind/src/x86_64/Gos-freebsd.c, строка 161 · function

```
HIDDEN void * x86_64_r_uc_addr(ucontext_t * uc,int reg)
```

AST · строки 161–190

```
164 Объявляет — void *addr;
166 Выбор ветви — switch (reg)
168   Ветка UNW_X86_64_R8
168     Записывает в addr значение &uc->uc_mcontext.mc_r8
168     Выходит из ближайшего цикла или switch — break;
169   Ветка UNW_X86_64_R9
169     Записывает в addr значение &uc->uc_mcontext.mc_r9
169     Выходит из ближайшего цикла или switch — break;
170   Ветка UNW_X86_64_R10
170     Записывает в addr значение &uc->uc_mcontext.mc_r10
170     Выходит из ближайшего цикла или switch — break;
171   Ветка UNW_X86_64_R11
171     Записывает в addr значение &uc->uc_mcontext.mc_r11
171     Выходит из ближайшего цикла или switch — break;
172   Ветка UNW_X86_64_R12
172     Записывает в addr значение &uc->uc_mcontext.mc_r12
172     Выходит из ближайшего цикла или switch — break;
173   Ветка UNW_X86_64_R13
173     Записывает в addr значение &uc->uc_mcontext.mc_r13
173     Выходит из ближайшего цикла или switch — break;
174   Ветка UNW_X86_64_R14
174     Записывает в addr значение &uc->uc_mcontext.mc_r14
174     Выходит из ближайшего цикла или switch — break;
175   Ветка UNW_X86_64_R15
175     Записывает в addr значение &uc->uc_mcontext.mc_r15
175     Выходит из ближайшего цикла или switch — break;
176   Ветка UNW_X86_64_RDI
176     Записывает в addr значение &uc->uc_mcontext.mc_rdi
176     Выходит из ближайшего цикла или switch — break;
177   Ветка UNW_X86_64_RSI
177     Записывает в addr значение &uc->uc_mcontext.mc_rsi
177     Выходит из ближайшего цикла или switch — break;
178   Ветка UNW_X86_64_RBP
178     Записывает в addr значение &uc->uc_mcontext.mc_rbp
178     Выходит из ближайшего цикла или switch — break;
179   Ветка UNW_X86_64_RBX
179     Записывает в addr значение &uc->uc_mcontext.mc_rbx
179     Выходит из ближайшего цикла или switch — break;
180   Ветка UNW_X86_64_RDX
180     Записывает в addr значение &uc->uc_mcontext.mc_rdx
180     Выходит из ближайшего цикла или switch — break;
181   Ветка UNW_X86_64_RAX
181     Записывает в addr значение &uc->uc_mcontext.mc_rax
181     Выходит из ближайшего цикла или switch — break;
182   Ветка UNW_X86_64_RCX
182     Записывает в addr значение &uc->uc_mcontext.mc_rcx
182     Выходит из ближайшего цикла или switch — break;
183   Ветка UNW_X86_64_RSP
183     Записывает в addr значение &uc->uc_mcontext.mc_rsp
183     Выходит из ближайшего цикла или switch — break;
184   Ветка UNW_X86_64_RIP
184     Записывает в addr значение &uc->uc_mcontext.mc_rip
184     Выходит из ближайшего цикла или switch — break;
186   Ветка default
187     Записывает в addr значение NULL
189 Возвращает addr
```

<a id="sym-1608757"></a>

## x86_64_sigreturn

Source/ThirdParty/Android/libunwind/libunwind/src/x86_64/Gos-freebsd.c, строка 193 · function

```
HIDDEN NORETURN void x86_64_sigreturn(unw_cursor_t * cursor)
```

AST · строки 193–221

```
195 Объявляет — struct cursor *c = (struct cursor *) cursor;
196 Объявляет — ucontext_t *uc = (ucontext_t *)(c->sigcontext_addr + offsetof(struct sigframe, sf_uc));
199 Записывает в uc->uc_mcontext.mc_r8 значение dwarf_get_uc(&c->dwarf)->uc_mcontext.mc_r8
200 Записывает в uc->uc_mcontext.mc_r9 значение dwarf_get_uc(&c->dwarf)->uc_mcontext.mc_r9
201 Записывает в uc->uc_mcontext.mc_r10 значение dwarf_get_uc(&c->dwarf)->uc_mcontext.mc_r10
202 Записывает в uc->uc_mcontext.mc_r11 значение dwarf_get_uc(&c->dwarf)->uc_mcontext.mc_r11
203 Записывает в uc->uc_mcontext.mc_r12 значение dwarf_get_uc(&c->dwarf)->uc_mcontext.mc_r12
204 Записывает в uc->uc_mcontext.mc_r13 значение dwarf_get_uc(&c->dwarf)->uc_mcontext.mc_r13
205 Записывает в uc->uc_mcontext.mc_r14 значение dwarf_get_uc(&c->dwarf)->uc_mcontext.mc_r14
206 Записывает в uc->uc_mcontext.mc_r15 значение dwarf_get_uc(&c->dwarf)->uc_mcontext.mc_r15
207 Записывает в uc->uc_mcontext.mc_rdi значение dwarf_get_uc(&c->dwarf)->uc_mcontext.mc_rdi
208 Записывает в uc->uc_mcontext.mc_rsi значение dwarf_get_uc(&c->dwarf)->uc_mcontext.mc_rsi
209 Записывает в uc->uc_mcontext.mc_rbp значение dwarf_get_uc(&c->dwarf)->uc_mcontext.mc_rbp
210 Записывает в uc->uc_mcontext.mc_rbx значение dwarf_get_uc(&c->dwarf)->uc_mcontext.mc_rbx
211 Записывает в uc->uc_mcontext.mc_rdx значение dwarf_get_uc(&c->dwarf)->uc_mcontext.mc_rdx
212 Записывает в uc->uc_mcontext.mc_rax значение dwarf_get_uc(&c->dwarf)->uc_mcontext.mc_rax
213 Записывает в uc->uc_mcontext.mc_rcx значение dwarf_get_uc(&c->dwarf)->uc_mcontext.mc_rcx
214 Записывает в uc->uc_mcontext.mc_rsp значение dwarf_get_uc(&c->dwarf)->uc_mcontext.mc_rsp
215 Записывает в uc->uc_mcontext.mc_rip значение dwarf_get_uc(&c->dwarf)->uc_mcontext.mc_rip
217 Вызывает Debug (8, "resuming at ip=%llx via sigreturn(%p)\n", (unsigned long long) c->dwarf.ip, uc)
219 Вызывает sigreturn(uc)
220 Вызывает abort()
```

<a id="sym-1608758"></a>

## tdep_fetch_frame

Source/ThirdParty/Android/libunwind/libunwind/src/x86_64/Gos-linux.c, строка 35 · function

```
HIDDEN void tdep_fetch_frame(struct dwarf_cursor * dw,unw_word_t ip,int need_unwind_info)
```

AST · строки 35–49

```
37 Объявляет — struct cursor *c = (struct cursor *) dw;
38 Вызывает assert(! need_unwind_info || dw->pi_valid)
39 Вызывает assert(! need_unwind_info || dw->pi.unwind_info)
40 Если (dw->pi_valid && dw->pi.unwind_info && ((struct dwarf_cie_info *) dw->pi.unwind_info)->signal_frame)
43   Записывает в c->sigcontext_format значение X86_64_SCF_LINUX_RT_SIGFRAME
44 Иначе
45   Записывает в c->sigcontext_format значение X86_64_SCF_NONE
47 Вызывает Debug(5, "fetch frame ip=0x%lx cfa=0x%lx format=%d\n", dw->ip, dw->cfa, c->sigcontext_format)
```

<a id="sym-1608759"></a>

## tdep_cache_frame

Source/ThirdParty/Android/libunwind/libunwind/src/x86_64/Gos-linux.c, строка 52 · function

```
HIDDEN int tdep_cache_frame(struct dwarf_cursor * dw)
```

AST · строки 52–59

```
54 Объявляет — struct cursor *c = (struct cursor *) dw;
56 Вызывает Debug(5, "cache frame ip=0x%lx cfa=0x%lx format=%d\n", dw->ip, dw->cfa, c->sigcontext_format)
58 Возвращает c->sigcontext_format
```

<a id="sym-1608760"></a>

## tdep_reuse_frame

Source/ThirdParty/Android/libunwind/libunwind/src/x86_64/Gos-linux.c, строка 62 · function

```
HIDDEN void tdep_reuse_frame(struct dwarf_cursor * dw,int frame)
```

AST · строки 62–78

```
64 Объявляет — struct cursor *c = (struct cursor *) dw;
65 Записывает в c->sigcontext_format значение frame
66 Если (c->sigcontext_format == X86_64_SCF_LINUX_RT_SIGFRAME)
68   Записывает в c->frame_info.frame_type значение UNW_X86_64_FRAME_SIGRETURN
70   Записывает в c->frame_info.cfa_reg_offset значение 0
71   Записывает в c->sigcontext_addr значение dw->cfa
74 Вызывает Debug(5, "reuse frame ip=0x%lx cfa=0x%lx format=%d addr=0x%lx offset=%+d\n", dw->ip, dw->cfa, c->sigcontext_format, c->sigcontext_addr, (c->sigcontext_format == X86_64_SCF_LINUX_RT_SIGFRAME ? c->frame_info.cfa_reg_offset : 0))
```

<a id="sym-1608761"></a>

## unw_is_signal_frame

Source/ThirdParty/Android/libunwind/libunwind/src/x86_64/Gos-linux.c, строка 81 · function

```
int unw_is_signal_frame(unw_cursor_t * cursor)
```

AST · строки 81–85

```
83 Объявляет — struct cursor *c = (struct cursor *) cursor;
84 Возвращает c->sigcontext_format != X86_64_SCF_NONE
```

<a id="sym-1608762"></a>

## x86_64_handle_signal_frame

Source/ThirdParty/Android/libunwind/libunwind/src/x86_64/Gos-linux.c, строка 88 · function

```
HIDDEN int x86_64_handle_signal_frame(unw_cursor_t * cursor)
```

AST · строки 88–101

```
90 Ветка препроцессора — #if UNW_DEBUG /* To silence compiler warnings */
96   Объявляет — struct cursor *c = (struct cursor *) cursor;
97   Вызывает Debug(1, "old format signal frame? format=%d addr=0x%lx cfa=0x%lx\n", c->sigcontext_format, c->sigcontext_addr, c->dwarf.cfa)
100 Возвращает -UNW_EBADFRAME
```

<a id="sym-1608763"></a>

## x86_64_r_uc_addr

Source/ThirdParty/Android/libunwind/libunwind/src/x86_64/Gos-linux.c, строка 105 · function

```
HIDDEN void * x86_64_r_uc_addr(ucontext_t * uc,int reg)
```

AST · строки 105–134

```
108 Объявляет — void *addr;
110 Выбор ветви — switch (reg)
112   Ветка UNW_X86_64_R8
112     Записывает в addr значение &uc->uc_mcontext.gregs[REG_R8]
112     Выходит из ближайшего цикла или switch — break;
113   Ветка UNW_X86_64_R9
113     Записывает в addr значение &uc->uc_mcontext.gregs[REG_R9]
113     Выходит из ближайшего цикла или switch — break;
114   Ветка UNW_X86_64_R10
114     Записывает в addr значение &uc->uc_mcontext.gregs[REG_R10]
114     Выходит из ближайшего цикла или switch — break;
115   Ветка UNW_X86_64_R11
115     Записывает в addr значение &uc->uc_mcontext.gregs[REG_R11]
115     Выходит из ближайшего цикла или switch — break;
116   Ветка UNW_X86_64_R12
116     Записывает в addr значение &uc->uc_mcontext.gregs[REG_R12]
116     Выходит из ближайшего цикла или switch — break;
117   Ветка UNW_X86_64_R13
117     Записывает в addr значение &uc->uc_mcontext.gregs[REG_R13]
117     Выходит из ближайшего цикла или switch — break;
118   Ветка UNW_X86_64_R14
118     Записывает в addr значение &uc->uc_mcontext.gregs[REG_R14]
118     Выходит из ближайшего цикла или switch — break;
119   Ветка UNW_X86_64_R15
119     Записывает в addr значение &uc->uc_mcontext.gregs[REG_R15]
119     Выходит из ближайшего цикла или switch — break;
120   Ветка UNW_X86_64_RDI
120     Записывает в addr значение &uc->uc_mcontext.gregs[REG_RDI]
120     Выходит из ближайшего цикла или switch — break;
121   Ветка UNW_X86_64_RSI
121     Записывает в addr значение &uc->uc_mcontext.gregs[REG_RSI]
121     Выходит из ближайшего цикла или switch — break;
122   Ветка UNW_X86_64_RBP
122     Записывает в addr значение &uc->uc_mcontext.gregs[REG_RBP]
122     Выходит из ближайшего цикла или switch — break;
123   Ветка UNW_X86_64_RBX
123     Записывает в addr значение &uc->uc_mcontext.gregs[REG_RBX]
123     Выходит из ближайшего цикла или switch — break;
124   Ветка UNW_X86_64_RDX
124     Записывает в addr значение &uc->uc_mcontext.gregs[REG_RDX]
124     Выходит из ближайшего цикла или switch — break;
125   Ветка UNW_X86_64_RAX
125     Записывает в addr значение &uc->uc_mcontext.gregs[REG_RAX]
125     Выходит из ближайшего цикла или switch — break;
126   Ветка UNW_X86_64_RCX
126     Записывает в addr значение &uc->uc_mcontext.gregs[REG_RCX]
126     Выходит из ближайшего цикла или switch — break;
127   Ветка UNW_X86_64_RSP
127     Записывает в addr значение &uc->uc_mcontext.gregs[REG_RSP]
127     Выходит из ближайшего цикла или switch — break;
128   Ветка UNW_X86_64_RIP
128     Записывает в addr значение &uc->uc_mcontext.gregs[REG_RIP]
128     Выходит из ближайшего цикла или switch — break;
130   Ветка default
131     Записывает в addr значение NULL
133 Возвращает addr
```

<a id="sym-1608764"></a>

## x86_64_sigreturn

Source/ThirdParty/Android/libunwind/libunwind/src/x86_64/Gos-linux.c, строка 138 · function

```
HIDDEN NORETURN void x86_64_sigreturn(unw_cursor_t * cursor)
```

AST · строки 138–155

```
140 Объявляет — struct cursor *c = (struct cursor *) cursor;
141 Объявляет — struct sigcontext *sc = (struct sigcontext *) c->sigcontext_addr;
142 Объявляет — mcontext_t *sc_mcontext = &((ucontext_t*)sc)->uc_mcontext;
144 Вызывает memcpy(sc_mcontext, &dwarf_get_uc(&c->dwarf)->uc_mcontext, DWARF_NUM_PRESERVED_REGS * sizeof(unw_word_t))
147 Вызывает Debug (8, "resuming at ip=%llx via sigreturn(%p)\n", (unsigned long long) c->dwarf.ip, sc)
149 Операция — __asm__ __volatile__ ("mov %0, %%rsp;" "mov %1, %%rax;" "syscall" :: "r"((uint64_t)sc), "i"(SYS_rt_sigreturn) : "memory")
154 Вызывает abort()
```

<a id="sym-1608765"></a>

## unw_is_signal_frame

Source/ThirdParty/Android/libunwind/libunwind/src/x86_64/Gos-solaris.c, строка 39 · function

```
int unw_is_signal_frame(unw_cursor_t * cursor)
```

AST · строки 39–47

```
41 Объявляет — struct cursor *c = (struct cursor *) cursor;
43 Записывает в c->sigcontext_format значение (c->dwarf.ip == (unw_word_t)-1) ? X86_64_SCF_SOLARIS_SIGFRAME : X86_64_SCF_NONE
46 Возвращает (c->sigcontext_format)
```

<a id="sym-1608766"></a>

## x86_64_handle_signal_frame

Source/ThirdParty/Android/libunwind/libunwind/src/x86_64/Gos-solaris.c, строка 50 · function

```
HIDDEN int x86_64_handle_signal_frame(unw_cursor_t * cursor)
```

AST · строки 50–96

```
52 Объявляет — struct cursor *c = (struct cursor *) cursor;
53 Объявляет — unw_word_t ucontext = c->dwarf.cfa + sizeof (struct sigframe);
54 Объявляет — int i;
56 Если (c->sigcontext_format != X86_64_SCF_SOLARIS_SIGFRAME)
57   Возвращает -UNW_EBADFRAME
59 Записывает в c->sigcontext_addr значение c->dwarf.cfa
61 Вызывает Debug(1, "signal frame cfa = %lx ucontext = %lx\n", (uint64_t)c->dwarf.cfa, (uint64_t)ucontext)
64 Объявляет — struct dwarf_loc rsp_loc = DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_RSP, 0);
65 Объявляет — int ret = dwarf_get (&c->dwarf, rsp_loc, &c->dwarf.cfa);
67 Если (ret < 0)
69   Вызывает Debug (2, "return %d\n", ret)
70   Возвращает ret
73 Цикл — for (i = 0; i < DWARF_NUM_PRESERVED_REGS; ++i)
74   Записывает в c->dwarf.loc[i] значение DWARF_NULL_LOC
76 Записывает в c->dwarf.loc[RAX] значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_RAX, 0)
77 Записывает в c->dwarf.loc[RDX] значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_RDX, 0)
78 Записывает в c->dwarf.loc[RCX] значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_RCX, 0)
79 Записывает в c->dwarf.loc[RBX] значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_RBX, 0)
80 Записывает в c->dwarf.loc[RSI] значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_RSI, 0)
81 Записывает в c->dwarf.loc[RDI] значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_RDI, 0)
82 Записывает в c->dwarf.loc[RBP] значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_RBP, 0)
83 Записывает в c->dwarf.loc[RSP] значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_RSP, 0)
84 Записывает в c->dwarf.loc[ R8] значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_R8, 0)
85 Записывает в c->dwarf.loc[ R9] значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_R9, 0)
86 Записывает в c->dwarf.loc[R10] значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_R10, 0)
87 Записывает в c->dwarf.loc[R11] значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_R11, 0)
88 Записывает в c->dwarf.loc[R12] значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_R12, 0)
89 Записывает в c->dwarf.loc[R13] значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_R13, 0)
90 Записывает в c->dwarf.loc[R14] значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_R14, 0)
91 Записывает в c->dwarf.loc[R15] значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_R15, 0)
92 Записывает в c->dwarf.loc[RIP] значение DWARF_LOC (ucontext + UC_MCONTEXT_GREGS_RIP, 0)
94 Записывает в c->dwarf.use_prev_instr значение 1
95 Возвращает 0
```

<a id="sym-1608767"></a>

## x86_64_r_uc_addr

Source/ThirdParty/Android/libunwind/libunwind/src/x86_64/Gos-solaris.c, строка 100 · function

```
HIDDEN void * x86_64_r_uc_addr(ucontext_t * uc,int reg)
```

AST · строки 100–129

```
103 Объявляет — void *addr;
105 Выбор ветви — switch (reg)
107   Ветка UNW_X86_64_R8
107     Записывает в addr значение &uc->uc_mcontext.gregs[REG_R8]
107     Выходит из ближайшего цикла или switch — break;
108   Ветка UNW_X86_64_R9
108     Записывает в addr значение &uc->uc_mcontext.gregs[REG_R9]
108     Выходит из ближайшего цикла или switch — break;
109   Ветка UNW_X86_64_R10
109     Записывает в addr значение &uc->uc_mcontext.gregs[REG_R10]
109     Выходит из ближайшего цикла или switch — break;
110   Ветка UNW_X86_64_R11
110     Записывает в addr значение &uc->uc_mcontext.gregs[REG_R11]
110     Выходит из ближайшего цикла или switch — break;
111   Ветка UNW_X86_64_R12
111     Записывает в addr значение &uc->uc_mcontext.gregs[REG_R12]
111     Выходит из ближайшего цикла или switch — break;
112   Ветка UNW_X86_64_R13
112     Записывает в addr значение &uc->uc_mcontext.gregs[REG_R13]
112     Выходит из ближайшего цикла или switch — break;
113   Ветка UNW_X86_64_R14
113     Записывает в addr значение &uc->uc_mcontext.gregs[REG_R14]
113     Выходит из ближайшего цикла или switch — break;
114   Ветка UNW_X86_64_R15
114     Записывает в addr значение &uc->uc_mcontext.gregs[REG_R15]
114     Выходит из ближайшего цикла или switch — break;
115   Ветка UNW_X86_64_RDI
115     Записывает в addr значение &uc->uc_mcontext.gregs[REG_RDI]
115     Выходит из ближайшего цикла или switch — break;
116   Ветка UNW_X86_64_RSI
116     Записывает в addr значение &uc->uc_mcontext.gregs[REG_RSI]
116     Выходит из ближайшего цикла или switch — break;
117   Ветка UNW_X86_64_RBP
117     Записывает в addr значение &uc->uc_mcontext.gregs[REG_RBP]
117     Выходит из ближайшего цикла или switch — break;
118   Ветка UNW_X86_64_RBX
118     Записывает в addr значение &uc->uc_mcontext.gregs[REG_RBX]
118     Выходит из ближайшего цикла или switch — break;
119   Ветка UNW_X86_64_RDX
119     Записывает в addr значение &uc->uc_mcontext.gregs[REG_RDX]
119     Выходит из ближайшего цикла или switch — break;
120   Ветка UNW_X86_64_RAX
120     Записывает в addr значение &uc->uc_mcontext.gregs[REG_RAX]
120     Выходит из ближайшего цикла или switch — break;
121   Ветка UNW_X86_64_RCX
121     Записывает в addr значение &uc->uc_mcontext.gregs[REG_RCX]
121     Выходит из ближайшего цикла или switch — break;
122   Ветка UNW_X86_64_RSP
122     Записывает в addr значение &uc->uc_mcontext.gregs[REG_RSP]
122     Выходит из ближайшего цикла или switch — break;
123   Ветка UNW_X86_64_RIP
123     Записывает в addr значение &uc->uc_mcontext.gregs[REG_RIP]
123     Выходит из ближайшего цикла или switch — break;
125   Ветка default
126     Записывает в addr значение NULL
128 Возвращает addr
```

<a id="sym-1608768"></a>

## x86_64_sigreturn

Source/ThirdParty/Android/libunwind/libunwind/src/x86_64/Gos-solaris.c, строка 132 · function

```
HIDDEN NORETURN void x86_64_sigreturn(unw_cursor_t * cursor)
```

Передаёт управление abort без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 132–135

```
134 Вызывает abort()
```

<a id="sym-1608769"></a>

## unw_reg_states_iterate

Source/ThirdParty/Android/libunwind/libunwind/src/x86_64/Greg_states_iterate.c, строка 31 · function

```
int unw_reg_states_iterate(unw_cursor_t * cursor,unw_reg_states_callback cb,void * token)
```

AST · строки 31–37

```
34 Объявляет — struct cursor *c = (struct cursor *) cursor;
36 Возвращает dwarf_reg_states_iterate (&c->dwarf, cb, token)
```

<a id="sym-1608770"></a>

## tdep_access_reg

Source/ThirdParty/Android/libunwind/libunwind/src/x86_64/Gregs.c, строка 65 · function

```
HIDDEN int tdep_access_reg(struct cursor * c,unw_regnum_t reg,unw_word_t * valp,int write)
```

AST · строки 65–131

```
68 Объявляет — dwarf_loc_t loc = DWARF_NULL_LOC;
69 Объявляет — unsigned int mask;
70 Объявляет — int arg_num;
72 Выбор ветви — switch (reg)
75   Ветка UNW_X86_64_RIP
76     Если (write)
77       Записывает в c->dwarf.ip значение *valp
78     Записывает в loc значение c->dwarf.loc[RIP]
79     Выходит из ближайшего цикла или switch — break;
81   Ветка UNW_X86_64_CFA
82     Если (write)
83       Возвращает -UNW_EREADONLYREG
84     Записывает в *valp значение c->dwarf.cfa
85     Возвращает 0
87   Ветка UNW_X86_64_RAX
88   Ветка UNW_X86_64_RDX
89     Записывает в arg_num значение reg - UNW_X86_64_RAX
90     Записывает в mask значение (1 << arg_num)
91     Если (write)
93       Записывает в c->dwarf.eh_args[arg_num] значение *valp
94       Обновляет c->dwarf.eh_valid_mask операцией |= с mask
95       Возвращает 0
97     Иначе
97       Если ((c->dwarf.eh_valid_mask & mask) != 0)
99         Записывает в *valp значение c->dwarf.eh_args[arg_num]
100         Возвращает 0
102       Иначе
103         Записывает в loc значение c->dwarf.loc[(reg == UNW_X86_64_RAX) ? RAX : RDX]
104     Выходит из ближайшего цикла или switch — break;
106   Ветка UNW_X86_64_RCX
106     Записывает в loc значение c->dwarf.loc[RCX]
106     Выходит из ближайшего цикла или switch — break;
107   Ветка UNW_X86_64_RBX
107     Записывает в loc значение c->dwarf.loc[RBX]
107     Выходит из ближайшего цикла или switch — break;
109   Ветка UNW_X86_64_RSP
109     Записывает в loc значение c->dwarf.loc[RSP]
109     Выходит из ближайшего цикла или switch — break;
110   Ветка UNW_X86_64_RBP
110     Записывает в loc значение c->dwarf.loc[RBP]
110     Выходит из ближайшего цикла или switch — break;
111   Ветка UNW_X86_64_RSI
111     Записывает в loc значение c->dwarf.loc[RSI]
111     Выходит из ближайшего цикла или switch — break;
112   Ветка UNW_X86_64_RDI
112     Записывает в loc значение c->dwarf.loc[RDI]
112     Выходит из ближайшего цикла или switch — break;
113   Ветка UNW_X86_64_R8
113     Записывает в loc значение c->dwarf.loc[R8]
113     Выходит из ближайшего цикла или switch — break;
114   Ветка UNW_X86_64_R9
114     Записывает в loc значение c->dwarf.loc[R9]
114     Выходит из ближайшего цикла или switch — break;
115   Ветка UNW_X86_64_R10
115     Записывает в loc значение c->dwarf.loc[R10]
115     Выходит из ближайшего цикла или switch — break;
116   Ветка UNW_X86_64_R11
116     Записывает в loc значение c->dwarf.loc[R11]
116     Выходит из ближайшего цикла или switch — break;
117   Ветка UNW_X86_64_R12
117     Записывает в loc значение c->dwarf.loc[R12]
117     Выходит из ближайшего цикла или switch — break;
118   Ветка UNW_X86_64_R13
118     Записывает в loc значение c->dwarf.loc[R13]
118     Выходит из ближайшего цикла или switch — break;
119   Ветка UNW_X86_64_R14
119     Записывает в loc значение c->dwarf.loc[R14]
119     Выходит из ближайшего цикла или switch — break;
120   Ветка UNW_X86_64_R15
120     Записывает в loc значение c->dwarf.loc[R15]
120     Выходит из ближайшего цикла или switch — break;
122   Ветка default
123     Вызывает Debug (1, "bad register number %u\n", reg)
124     Возвращает -UNW_EBADREG
127 Если (write)
128   Возвращает dwarf_put (&c->dwarf, loc, *valp)
129 Иначе
130   Возвращает dwarf_get (&c->dwarf, loc, valp)
```

<a id="sym-1608771"></a>

## tdep_access_fpreg

Source/ThirdParty/Android/libunwind/libunwind/src/x86_64/Gregs.c, строка 134 · function

```
HIDDEN int tdep_access_fpreg(struct cursor * c,unw_regnum_t reg,unw_fpreg_t * valp,int write)
```

AST · строки 134–138

```
137 Возвращает -UNW_EBADREG
```

<a id="sym-1608772"></a>

## x86_64_local_resume

Source/ThirdParty/Android/libunwind/libunwind/src/x86_64/Gresume.c, строка 37 · function

```
HIDDEN int x86_64_local_resume(unw_addr_space_t as,unw_cursor_t * cursor,void * arg)
```

AST · строки 37–60

```
39 Объявляет — struct cursor *c = (struct cursor *) cursor;
40 Объявляет — ucontext_t *uc = dwarf_get_uc(&c->dwarf);
46 Вызывает dwarf_make_proc_info (&c->dwarf)
48 Если (unlikely (c->sigcontext_addr != X86_64_SCF_NONE))
50   Вызывает x86_64_sigreturn(cursor)
51   Вызывает abort()
53 Иначе
55   Вызывает Debug (8, "resuming at ip=%llx via setcontext()\n", (unsigned long long) c->dwarf.ip)
57   Вызывает setcontext (uc)
59 Возвращает -UNW_EINVAL
```

<a id="sym-1608773"></a>

## establish_machine_state

Source/ThirdParty/Android/libunwind/libunwind/src/x86_64/Gresume.c, строка 68 · function

```
int establish_machine_state(struct cursor * c)
```

AST · строки 68–109

```
70 Объявляет — int (*access_reg) (unw_addr_space_t, unw_regnum_t, unw_word_t *, int write, void *);
72 Объявляет — int (*access_fpreg) (unw_addr_space_t, unw_regnum_t, unw_fpreg_t *, int write, void *);
74 Объявляет — unw_addr_space_t as = c->dwarf.as;
75 Объявляет — void *arg = c->dwarf.as_arg;
76 Объявляет — unw_fpreg_t fpval;
77 Объявляет — unw_word_t val;
78 Объявляет — int reg;
80 Записывает в access_reg значение as->acc.access_reg
81 Записывает в access_fpreg значение as->acc.access_fpreg
83 Вызывает Debug (8, "copying out cursor state\n")
85 Цикл — for (reg = 0; reg <= UNW_REG_LAST; ++reg)
87   Вызывает Debug (16, "copying %s %d\n", unw_regname (reg), reg)
88   Если (unw_is_fpreg (reg))
90     Если (tdep_access_fpreg (c, reg, &fpval, 0) >= 0)
91       Вызывает (*access_fpreg) (as, reg, &fpval, 1, arg)
93   Иначе
95     Если (tdep_access_reg (c, reg, &val, 0) >= 0)
96       Вызывает (*access_reg) (as, reg, &val, 1, arg)
100 Если (c->dwarf.args_size)
102   Если (tdep_access_reg (c, UNW_X86_64_RSP, &val, 0) >= 0)
104     Обновляет val операцией += с c->dwarf.args_size
105     Вызывает (*access_reg) (as, UNW_X86_64_RSP, &val, 1, arg)
108 Возвращает 0
```

<a id="sym-1608774"></a>

## unw_resume

Source/ThirdParty/Android/libunwind/libunwind/src/x86_64/Gresume.c, строка 112 · function

```
int unw_resume(unw_cursor_t * cursor)
```

AST · строки 112–124

```
114 Объявляет — struct cursor *c = (struct cursor *) cursor;
115 Объявляет — int ret;
117 Вызывает Debug (1, "(cursor=%p)\n", c)
119 Если ((ret = establish_machine_state (c)) < 0)
120   Возвращает ret
122 Возвращает (*c->dwarf.as->acc.resume) (c->dwarf.as, (unw_cursor_t *) c, c->dwarf.as_arg)
```

<a id="sym-1608775"></a>

## tdep_stash_frame

Source/ThirdParty/Android/libunwind/libunwind/src/x86_64/Gstash_frame.c, строка 29 · function

```
HIDDEN void tdep_stash_frame(struct dwarf_cursor * d,struct dwarf_reg_state * rs)
```

AST · строки 29–119

```
31 Объявляет — struct cursor *c = (struct cursor *) dwarf_to_cursor (d);
32 Объявляет — unw_tdep_frame_t *f = &c->frame_info;
34 Вызывает Debug (4, "ip=0x%lx cfa=0x%lx type %d cfa [where=%d val=%ld] cfaoff=%ld" " ra=0x%lx rbp [where=%d val=%ld @0x%lx] rsp [where=%d val=%ld @0x%lx]\n", d->ip, d->cfa, f->frame_type, rs->reg.where[DWARF_CFA_REG_COLUMN], rs->reg.val[DWARF_CFA_REG_COLUMN], rs->reg.val[DWARF_CFA_OFF_COLUMN], DWARF_GET_LOC(d->loc[rs->ret_addr_column]), rs->reg.where[RBP], rs->reg.val[RBP], DWARF_GET_LOC(d->loc[RBP]), rs->reg.where[RSP], rs->reg.val[RSP], DWARF_GET_LOC(d->loc[RSP]))
44 Если (rs->reg.where[DWARF_CFA_REG_COLUMN] == DWARF_WHERE_EXPR && rs->reg.where[RBP] == DWARF_WHERE_EXPR)
49   Объявляет — unw_word_t cfa_addr = rs->reg.val[DWARF_CFA_REG_COLUMN];
50   Объявляет — unw_word_t rbp_addr = rs->reg.val[RBP];
51   Объявляет — unw_word_t cfa_offset;
53   Объявляет — int ret = dwarf_stack_aligned(d, cfa_addr, rbp_addr, &cfa_offset);
54   Если (ret)
55     Записывает в f->frame_type значение UNW_X86_64_FRAME_ALIGNED
56     Записывает в f->cfa_reg_offset значение cfa_offset
57     Записывает в f->cfa_reg_rsp значение 0
66 Если (f->frame_type == UNW_X86_64_FRAME_OTHER && (rs->reg.where[DWARF_CFA_REG_COLUMN] == DWARF_WHERE_REG) && (rs->reg.val[DWARF_CFA_REG_COLUMN] == RBP || rs->reg.val[DWARF_CFA_REG_COLUMN] == RSP) && labs((long) rs->reg.val[DWARF_CFA_OFF_COLUMN]) < (1 << 28) && DWARF_GET_LOC(d->loc[rs->ret_addr_column]) == d->cfa-8 && (rs->reg.where[RBP] == DWARF_WHERE_UNDEF || rs->reg.where[RBP] == DWARF_WHERE_SAME || (rs->reg.where[RBP] == DWARF_WHERE_CFAREL && labs((long) rs->reg.val[RBP]) < (1 << 14) && rs->reg.val[RBP]+1 != 0)) && (rs->reg.where[RSP] == DWARF_WHERE_UNDEF || rs->reg.where[RSP] == DWARF_WHERE_SAME || (rs->reg.where[RSP] == DWARF_WHERE_CFAREL && labs((long) rs->reg.val[RSP]) < (1 << 14) && rs->reg.val[RSP]+1 != 0)))
84   Записывает в f->frame_type значение UNW_X86_64_FRAME_STANDARD
85   Записывает в f->cfa_reg_rsp значение (rs->reg.val[DWARF_CFA_REG_COLUMN] == RSP)
86   Записывает в f->cfa_reg_offset значение rs->reg.val[DWARF_CFA_OFF_COLUMN]
87   Если (rs->reg.where[RBP] == DWARF_WHERE_CFAREL)
88     Записывает в f->rbp_cfa_offset значение rs->reg.val[RBP]
89   Если (rs->reg.where[RSP] == DWARF_WHERE_CFAREL)
90     Записывает в f->rsp_cfa_offset значение rs->reg.val[RSP]
91   Вызывает Debug (4, " standard frame\n")
95 Иначе
95   Если (f->frame_type == UNW_X86_64_FRAME_SIGRETURN)
101     Ветка препроцессора — #ifndef NDEBUG
102       Объявляет — const unw_word_t uc = c->sigcontext_addr;
104       Вызывает assert (DWARF_GET_LOC(d->loc[RIP]) - uc == UC_MCONTEXT_GREGS_RIP)
105       Вызывает assert (DWARF_GET_LOC(d->loc[RBP]) - uc == UC_MCONTEXT_GREGS_RBP)
106       Вызывает assert (DWARF_GET_LOC(d->loc[RSP]) - uc == UC_MCONTEXT_GREGS_RSP)
109     Вызывает Debug (4, " sigreturn frame\n")
112   Иначе
112     Если (f->frame_type == UNW_X86_64_FRAME_ALIGNED)
113       Вызывает Debug (4, " aligned frame, offset %i\n", f->cfa_reg_offset)
116     Иначе
117       Вызывает Debug (4, " unusual frame\n")
```

<a id="sym-1608776"></a>

## is_plt_entry

Source/ThirdParty/Android/libunwind/libunwind/src/x86_64/Gstep.c, строка 37 · function

```
int is_plt_entry(struct dwarf_cursor * c)
```

AST · строки 37–54

```
39 Объявляет — unw_word_t w0, w1;
40 Объявляет — unw_accessors_t *a;
41 Объявляет — int ret;
43 Записывает в a значение unw_get_accessors_int (c->as)
44 Если ((ret = (*a->access_mem) (c->as, c->ip, &w0, 0, c->as_arg)) < 0 || (ret = (*a->access_mem) (c->as, c->ip + 8, &w1, 0, c->as_arg)) < 0)
46   Возвращает 0
48 Записывает в ret значение (((w0 & 0xffff) == 0x25ff) && (((w0 >> 48) & 0xff) == 0x68) && (((w1 >> 24) & 0xff) == 0xe9))
52 Вызывает Debug (14, "ip=0x%lx => 0x%016lx 0x%016lx, ret = %d\n", c->ip, w0, w1, ret)
53 Возвращает ret
```

<a id="sym-1608777"></a>

## unw_step

Source/ThirdParty/Android/libunwind/libunwind/src/x86_64/Gstep.c, строка 57 · function

```
int unw_step(unw_cursor_t * cursor)
```

AST · строки 57–298

```
59 Объявляет — struct cursor *c = (struct cursor *) cursor;
60 Объявляет — int ret, i;
62 Ветка препроцессора — #if CONSERVATIVE_CHECKS
63   Объявляет — int val = 0;
64   Если (c->dwarf.as == unw_local_addr_space)
65     Записывает в val значение dwarf_get_validate(&c->dwarf)
66     Вызывает dwarf_set_validate(&c->dwarf, 1)
70 Вызывает Debug (1, "(cursor=%p, ip=0x%016lx, cfa=0x%016lx)\n", c, c->dwarf.ip, c->dwarf.cfa)
74 Записывает в c->sigcontext_format значение X86_64_SCF_NONE
75 Записывает в ret значение dwarf_step (&c->dwarf)
77 Ветка препроцессора — #if CONSERVATIVE_CHECKS
78   Если (c->dwarf.as == unw_local_addr_space)
79     Вызывает dwarf_set_validate(&c->dwarf, val)
83 Если (ret < 0 && ret != -UNW_ENOINFO)
85   Вызывает Debug (2, "returning %d\n", ret)
86   Возвращает ret
89 Если (likely (ret >= 0))
93   Если (DWARF_IS_NULL_LOC (c->dwarf.loc[RBP]))
95     Записывает в c->dwarf.ip значение 0
96     Записывает в ret значение 0
99 Иначе
113   Объявляет — unw_word_t invalid_prev_rip = 0;
114   Объявляет — unw_word_t prev_ip = c->dwarf.ip, prev_cfa = c->dwarf.cfa;
115   Объявляет — struct dwarf_loc rbp_loc = DWARF_NULL_LOC, rsp_loc = DWARF_NULL_LOC, rip_loc = DWARF_NULL_LOC;
119   Если (c->dwarf.as == unw_local_addr_space)
120     Вызывает dwarf_set_validate(&c->dwarf, 1)
123   Вызывает Debug (13, "dwarf_step() failed (ret=%d), trying frame-chain\n", ret)
125   Если (unw_is_signal_frame (cursor) > 0)
127     Записывает в ret значение x86_64_handle_signal_frame(cursor)
128     Если (ret < 0)
130       Вызывает Debug (2, "returning 0\n")
131       Возвращает 0
134   Иначе
134     Если (is_plt_entry (&c->dwarf))
137       Вызывает Debug (2, "found plt entry\n")
138       Записывает в c->frame_info.cfa_reg_offset значение 8
139       Записывает в c->frame_info.cfa_reg_rsp значение -1
140       Записывает в c->frame_info.frame_type значение UNW_X86_64_FRAME_STANDARD
141       Записывает в c->dwarf.loc[RIP] значение DWARF_LOC (c->dwarf.cfa, 0)
142       Обновляет c->dwarf.cfa операцией += с 8
144     Иначе
144       Если (DWARF_IS_NULL_LOC (c->dwarf.loc[RBP]))
146         Цикл — for (i = 0; i < DWARF_NUM_PRESERVED_REGS; ++i)
147           Записывает в c->dwarf.loc[i] значение DWARF_NULL_LOC
149       Иначе
151         Объявляет — unw_word_t rbp;
153         Записывает в ret значение dwarf_get (&c->dwarf, c->dwarf.loc[RBP], &rbp)
154         Если (ret < 0)
156           Вызывает Debug (2, "returning %d [RBP=0x%lx]\n", ret, DWARF_GET_LOC (c->dwarf.loc[RBP]))
158           Возвращает ret
161         Объявляет — unw_word_t not_used;
162         Записывает в invalid_prev_rip значение dwarf_get(&c->dwarf, DWARF_MEM_LOC(c->dwarf, prev_ip), &not_used)
164         Если (!rbp && invalid_prev_rip == 0)
167           Записывает в rbp_loc значение DWARF_NULL_LOC
168           Записывает в rsp_loc значение DWARF_NULL_LOC
169           Записывает в rip_loc значение DWARF_NULL_LOC
171         Иначе
179           Объявляет — int rip_fixup_success = 0;
180           Если (invalid_prev_rip != 0)
182             Вызывает Debug (2, "Previous RIP 0x%lx was invalid, attempting fixup\n", prev_ip)
183             Объявляет — unw_word_t rsp;
184             Записывает в ret значение dwarf_get (&c->dwarf, c->dwarf.loc[RSP], &rsp)
187             Объявляет — unw_word_t new_ip = 0;
188             Если (dwarf_get(&c->dwarf, DWARF_MEM_LOC(c->dwarf, rsp), &new_ip) == 0)
190               Вызывает Debug (2, "RSP 0x%lx looks valid\n", rsp)
191               Если ((ret = dwarf_get(&c->dwarf, DWARF_MEM_LOC(c->dwarf, new_ip), &not_used)) == 0)
193                 Вызывает Debug (2, "new_ip 0x%lx looks valid\n", new_ip)
194                 Записывает в rip_fixup_success значение 1
195                 Записывает в c->frame_info.cfa_reg_offset значение 8
196                 Записывает в c->frame_info.cfa_reg_rsp значение 1
197                 Записывает в c->frame_info.rbp_cfa_offset значение -1
198                 Записывает в c->frame_info.rsp_cfa_offset значение -1
199                 Записывает в c->frame_info.frame_type значение UNW_X86_64_FRAME_OTHER
205                 Обновляет c->dwarf.cfa операцией += с 8
207                 Записывает в rbp_loc значение DWARF_LOC (rbp, 0)
208                 Записывает в rsp_loc значение DWARF_LOC (rsp, 0)
209                 Записывает в rip_loc значение DWARF_LOC (rsp, 0)
211               Иначе
212                 Вызывает Debug (2, "new_ip 0x%lx dwarf_get(&c->dwarf, DWARF_MEM_LOC(c->dwarf, new_ip), &not_used) != 0\n", new_ip)
214             Иначе
215               Вызывает Debug (2, "rsp 0x%lx dwarf_get(&c->dwarf, DWARF_MEM_LOC(c->dwarf, rsp), &new_ip) != 0\n", rsp)
221           Если (!rip_fixup_success)
223             Вызывает Debug (2, "RIP fixup didn't work, falling back\n")
224             Объявляет — unw_word_t rbp1 = 0;
225             Записывает в rbp_loc значение DWARF_LOC(rbp, 0)
226             Записывает в rsp_loc значение DWARF_VAL_LOC(c, rbp + 16)
227             Записывает в rip_loc значение DWARF_LOC (rbp + 8, 0)
228             Записывает в ret значение dwarf_get (&c->dwarf, rbp_loc, &rbp1)
229             Вызывает Debug (1, "[RBP=0x%lx] = 0x%lx (cfa = 0x%lx) -> 0x%lx\n", (unsigned long) DWARF_GET_LOC (c->dwarf.loc[RBP]), rbp, c->dwarf.cfa, rbp1)
238             Если (ret < 0 || rbp < c->dwarf.cfa || (rbp - c->dwarf.cfa) > 0x4000)
242               Записывает в rip_loc значение DWARF_NULL_LOC
243               Записывает в rbp_loc значение DWARF_NULL_LOC
246             Записывает в c->frame_info.frame_type значение UNW_X86_64_FRAME_GUESSED
247             Записывает в c->frame_info.cfa_reg_rsp значение 0
248             Записывает в c->frame_info.cfa_reg_offset значение 16
249             Записывает в c->frame_info.rbp_cfa_offset значение -16
250             Обновляет c->dwarf.cfa операцией += с 16
255         Цикл — for (i = 0; i < DWARF_NUM_PRESERVED_REGS; ++i)
256           Записывает в c->dwarf.loc[i] значение DWARF_NULL_LOC
258         Записывает в c->dwarf.loc[RBP] значение rbp_loc
259         Записывает в c->dwarf.loc[RSP] значение rsp_loc
260         Записывает в c->dwarf.loc[RIP] значение rip_loc
261         Записывает в c->dwarf.use_prev_instr значение 1
264   Если (DWARF_IS_NULL_LOC (c->dwarf.loc[RBP]) && invalid_prev_rip == 0)
266     Записывает в ret значение 0
267     Вызывает Debug (2, "NULL %%rbp loc, returning %d\n", ret)
268     Возвращает ret
270   Если (!DWARF_IS_NULL_LOC (c->dwarf.loc[RIP]))
272     Записывает в ret значение dwarf_get (&c->dwarf, c->dwarf.loc[RIP], &c->dwarf.ip)
273     Вызывает Debug (1, "Frame Chain [RIP=0x%Lx] = 0x%Lx\n", (unsigned long long) DWARF_GET_LOC (c->dwarf.loc[RIP]), (unsigned long long) c->dwarf.ip)
276     Если (ret < 0)
278       Вызывает Debug (2, "returning %d\n", ret)
279       Возвращает ret
281     Ветка препроцессора — #if __sun
282       Если (c->dwarf.ip == 0)
284         Вызывает Debug (2, "returning 0\n")
285         Возвращает ret
288     Записывает в ret значение 1
290   Иначе
291     Записывает в c->dwarf.ip значение 0
293   Если (c->dwarf.ip == prev_ip && c->dwarf.cfa == prev_cfa)
294     Возвращает -UNW_EBADFRAME
296 Вызывает Debug (2, "returning %d\n", ret)
297 Возвращает ret
```

<a id="sym-1608778"></a>

## define_lock

Source/ThirdParty/Android/libunwind/libunwind/src/x86_64/Gtrace.c, строка 49 · prototype

```
define_lock(trace_init_lock)
```

Реализация для этой записи пока не установлена.

<a id="sym-1608779"></a>

## trace_cache_free

Source/ThirdParty/Android/libunwind/libunwind/src/x86_64/Gtrace.c, строка 59 · function

```
void trace_cache_free(void * arg)
```

AST · строки 59–75

```
61 Объявляет — unw_trace_cache_t *cache = arg;
62 Если (++cache->dtor_count < PTHREAD_DESTRUCTOR_ITERATIONS)
65   Вызывает pthread_setspecific(trace_cache_key, cache)
66   Вызывает Debug(5, "delayed freeing cache %p (%zx to go)\n", cache, PTHREAD_DESTRUCTOR_ITERATIONS - cache->dtor_count)
68   Завершает вызов без значения
70 Записывает в tls_cache_destroyed значение 1
71 Записывает в tls_cache значение NULL
72 Вызывает munmap (cache->frames, (1u << cache->log_size) * sizeof(unw_tdep_frame_t))
73 Вызывает mempool_free (&trace_cache_pool, cache)
74 Вызывает Debug(5, "freed cache %p\n", cache)
```

<a id="sym-1608780"></a>

## trace_cache_init_once

Source/ThirdParty/Android/libunwind/libunwind/src/x86_64/Gtrace.c, строка 79 · function

```
void trace_cache_init_once(void)
```

AST · строки 79–84

```
81 Вызывает pthread_key_create (&trace_cache_key, &trace_cache_free)
82 Вызывает mempool_init (&trace_cache_pool, sizeof (unw_trace_cache_t), 0)
83 Записывает в trace_cache_once_happen значение 1
```

<a id="sym-1608781"></a>

## trace_cache_buckets

Source/ThirdParty/Android/libunwind/libunwind/src/x86_64/Gtrace.c, строка 87 · function

```
unw_tdep_frame_t * trace_cache_buckets(size_t n)
```

AST · строки 87–98

```
89 Объявляет — unw_tdep_frame_t *frames;
90 Объявляет — size_t i;
92 Вызывает GET_MEMORY(frames, n * sizeof (unw_tdep_frame_t))
93 Если (likely(frames != NULL))
94   Цикл — for (i = 0; i < n; ++i)
95     Записывает в frames[i] значение empty_frame
97 Возвращает frames
```

<a id="sym-1608782"></a>

## trace_cache_create

Source/ThirdParty/Android/libunwind/libunwind/src/x86_64/Gtrace.c, строка 104 · function

```
unw_trace_cache_t * trace_cache_create(void)
```

AST · строки 104–136

```
106 Объявляет — unw_trace_cache_t *cache;
108 Если (tls_cache_destroyed)
112   Вызывает Debug(5, "refusing to reallocate cache: " "thread-locals are being deallocated\n")
114   Возвращает NULL
117 Если (! (cache = mempool_alloc(&trace_cache_pool)))
119   Вызывает Debug(5, "failed to allocate cache\n")
120   Возвращает NULL
123 Если (! (cache->frames = trace_cache_buckets(1u << HASH_MIN_BITS)))
125   Вызывает Debug(5, "failed to allocate buckets\n")
126   Вызывает mempool_free(&trace_cache_pool, cache)
127   Возвращает NULL
130 Записывает в cache->log_size значение HASH_MIN_BITS
131 Записывает в cache->used значение 0
132 Записывает в cache->dtor_count значение 0
133 Записывает в tls_cache_destroyed значение 0
134 Вызывает Debug(5, "allocated cache %p\n", cache)
135 Возвращает cache
```

<a id="sym-1608783"></a>

## trace_cache_expand

Source/ThirdParty/Android/libunwind/libunwind/src/x86_64/Gtrace.c, строка 141 · function

```
int trace_cache_expand(unw_trace_cache_t * cache)
```

AST · строки 141–159

```
143 Объявляет — size_t old_size = (1u << cache->log_size);
144 Объявляет — size_t new_log_size = cache->log_size + 2;
145 Объявляет — unw_tdep_frame_t *new_frames = trace_cache_buckets (1u << new_log_size);
147 Если (unlikely(! new_frames))
149   Вызывает Debug(5, "failed to expand cache to 2^%lu buckets\n", new_log_size)
150   Возвращает -UNW_ENOMEM
153 Вызывает Debug(5, "expanded cache from 2^%lu to 2^%lu buckets\n", cache->log_size, new_log_size)
154 Вызывает munmap(cache->frames, old_size * sizeof(unw_tdep_frame_t))
155 Записывает в cache->frames значение new_frames
156 Записывает в cache->log_size значение new_log_size
157 Записывает в cache->used значение 0
158 Возвращает 0
```

<a id="sym-1608784"></a>

## trace_cache_get_unthreaded

Source/ThirdParty/Android/libunwind/libunwind/src/x86_64/Gtrace.c, строка 162 · function

```
unw_trace_cache_t * trace_cache_get_unthreaded(void)
```

AST · строки 162–177

```
164 Объявляет — unw_trace_cache_t *cache;
165 Объявляет — intrmask_t saved_mask;
166 Объявляет — static unw_trace_cache_t *global_cache = NULL;
167 Вызывает lock_acquire (&trace_init_lock, saved_mask)
168 Если (! global_cache)
170   Вызывает mempool_init (&trace_cache_pool, sizeof (unw_trace_cache_t), 0)
171   Записывает в global_cache значение trace_cache_create ()
173 Записывает в cache значение global_cache
174 Вызывает lock_release (&trace_init_lock, saved_mask)
175 Вызывает Debug(5, "using cache %p\n", cache)
176 Возвращает cache
```

<a id="sym-1608785"></a>

## trace_cache_get

Source/ThirdParty/Android/libunwind/libunwind/src/x86_64/Gtrace.c, строка 181 · function

```
unw_trace_cache_t * trace_cache_get(void)
```

AST · строки 181–204

```
183 Объявляет — unw_trace_cache_t *cache;
184 Если (likely (pthread_once != NULL))
186   Вызывает pthread_once(&trace_cache_once, &trace_cache_init_once)
187   Если (!trace_cache_once_happen)
189     Возвращает trace_cache_get_unthreaded()
191   Если (! (cache = tls_cache))
193     Записывает в cache значение trace_cache_create()
194     Вызывает pthread_setspecific(trace_cache_key, cache)
195     Записывает в tls_cache значение cache
197   Вызывает Debug(5, "using cache %p\n", cache)
198   Возвращает cache
200 Иначе
202   Возвращает trace_cache_get_unthreaded()
```

<a id="sym-1608786"></a>

## trace_init_addr

Source/ThirdParty/Android/libunwind/libunwind/src/x86_64/Gtrace.c, строка 212 · function

```
unw_tdep_frame_t * trace_init_addr(unw_tdep_frame_t * f,unw_cursor_t * cursor,unw_word_t cfa,unw_word_t rip,unw_word_t rbp,unw_word_t rsp)
```

AST · строки 212–267

```
219 Объявляет — struct cursor *c = (struct cursor *) cursor;
220 Объявляет — struct dwarf_cursor *d = &c->dwarf;
221 Объявляет — int ret = -UNW_EINVAL;
224 Записывает в f->virtual_address значение rip
225 Записывает в f->frame_type значение UNW_X86_64_FRAME_OTHER
226 Записывает в f->last_frame значение 0
227 Записывает в f->cfa_reg_rsp значение -1
228 Записывает в f->cfa_reg_offset значение 0
229 Записывает в f->rbp_cfa_offset значение -1
230 Записывает в f->rsp_cfa_offset значение -1
236 Записывает в d->ip значение rip + d->use_prev_instr
237 Записывает в d->cfa значение cfa
238 Цикл — for(int i = 0; i < DWARF_NUM_PRESERVED_REGS; i++)
239   Записывает в d->loc[i] значение DWARF_NULL_LOC
241 Записывает в d->loc[UNW_X86_64_RIP] значение DWARF_REG_LOC (d, UNW_X86_64_RIP)
242 Записывает в d->loc[UNW_X86_64_RBP] значение DWARF_REG_LOC (d, UNW_X86_64_RBP)
243 Записывает в d->loc[UNW_X86_64_RSP] значение DWARF_REG_LOC (d, UNW_X86_64_RSP)
244 Записывает в c->frame_info значение *f
246 Если (likely(dwarf_put (d, d->loc[UNW_X86_64_RIP], rip) >= 0) && likely(dwarf_put (d, d->loc[UNW_X86_64_RBP], rbp) >= 0) && likely(dwarf_put (d, d->loc[UNW_X86_64_RSP], rsp) >= 0) && likely((ret = unw_step (cursor)) >= 0))
250   Записывает в *f значение c->frame_info
258 Если (ret == 0)
259   Записывает в f->last_frame значение -1
261 Вызывает Debug (3, "frame va %lx type %d last %d cfa %s+%d rbp @ cfa%+d rsp @ cfa%+d\n", f->virtual_address, f->frame_type, f->last_frame, f->cfa_reg_rsp ? "rsp" : "rbp", f->cfa_reg_offset, f->rbp_cfa_offset, f->rsp_cfa_offset)
266 Возвращает f
```

<a id="sym-1608787"></a>

## trace_lookup

Source/ThirdParty/Android/libunwind/libunwind/src/x86_64/Gtrace.c, строка 274 · function

```
unw_tdep_frame_t * trace_lookup(unw_cursor_t * cursor,unw_trace_cache_t * cache,unw_word_t cfa,unw_word_t rip,unw_word_t rbp,unw_word_t rsp)
```

AST · строки 274–332

```
286 Объявляет — uint64_t i, addr;
287 Объявляет — uint64_t cache_size = 1u << cache->log_size;
288 Объявляет — uint64_t slot = ((rip * 0x9e3779b97f4a7c16) >> 43) & (cache_size-1);
289 Объявляет — unw_tdep_frame_t *frame;
291 Цикл — for (i = 0; i < 16; ++i)
293   Записывает в frame значение &cache->frames[slot]
294   Записывает в addr значение frame->virtual_address
297   Если (likely(addr == rip))
299     Вызывает Debug (4, "found address after %ld steps\n", i)
300     Возвращает frame
304   Если (likely(! addr))
305     Выходит из ближайшего цикла или switch — break;
308   Если (++slot >= cache_size)
309     Обновляет slot операцией -= с cache_size
316 Вызывает Debug (4, "updating slot %lu after %ld steps, replacing 0x%lx\n", slot, i, addr)
317 Если (unlikely(addr || cache->used >= cache_size / 2))
319   Если (unlikely(trace_cache_expand (cache) < 0))
320     Возвращает NULL
322   Записывает в cache_size значение 1u << cache->log_size
323   Записывает в slot значение ((rip * 0x9e3779b97f4a7c16) >> 43) & (cache_size-1)
324   Записывает в frame значение &cache->frames[slot]
325   Записывает в addr значение frame->virtual_address
328 Если (! addr)
329   Операция — ++cache->used
331 Возвращает trace_init_addr (frame, cursor, cfa, rip, rbp, rsp)
```

<a id="sym-1608788"></a>

## tdep_trace

Source/ThirdParty/Android/libunwind/libunwind/src/x86_64/Gtrace.c, строка 398 · function

```
HIDDEN int tdep_trace(unw_cursor_t * cursor,void ** buffer,int * size)
```

AST · строки 398–560

```
400 Объявляет — struct cursor *c = (struct cursor *) cursor;
401 Объявляет — struct dwarf_cursor *d = &c->dwarf;
402 Объявляет — unw_trace_cache_t *cache;
403 Объявляет — unw_word_t rbp, rsp, rip, cfa;
404 Объявляет — int maxdepth = 0;
405 Объявляет — int depth = 0;
406 Объявляет — int ret;
407 Объявляет — int validate = 0;
410 Если (unlikely(! cursor || ! buffer || ! size || (maxdepth = *size) <= 0))
411   Возвращает -UNW_EINVAL
413 Вызывает Debug (1, "begin ip 0x%lx cfa 0x%lx\n", d->ip, d->cfa)
416 Записывает в d->stash_frames значение 1
420 Записывает в rip значение d->ip
421 Записывает в rsp значение cfa = d->cfa
422 Вызывает ACCESS_MEM_FAST(ret, 0, d, DWARF_GET_LOC(d->loc[UNW_X86_64_RBP]), rbp)
423 Вызывает assert(ret == 0)
426 Если (unlikely(! (cache = trace_cache_get())))
428   Вызывает Debug (1, "returning %d, cannot get trace cache\n", -UNW_ENOMEM)
429   Записывает в *size значение 0
430   Записывает в d->stash_frames значение 0
431   Возвращает -UNW_ENOMEM
438 Цикл с условием — while (depth < maxdepth)
440   Обновляет rip операцией -= с d->use_prev_instr
441   Вызывает Debug (2, "depth %d cfa 0x%lx rip 0x%lx rsp 0x%lx rbp 0x%lx\n", depth, cfa, rip, rsp, rbp)
449   Объявляет — unw_tdep_frame_t *f = trace_lookup (cursor, cache, cfa, rip, rbp, rsp);
452   Если (unlikely(! f))
454     Записывает в ret значение -UNW_ENOINFO
455     Выходит из ближайшего цикла или switch — break;
458   Вызывает Debug (3, "frame va %lx type %d last %d cfa %s+%d rbp @ cfa%+d rsp @ cfa%+d\n", f->virtual_address, f->frame_type, f->last_frame, f->cfa_reg_rsp ? "rsp" : "rbp", f->cfa_reg_offset, f->rbp_cfa_offset, f->rsp_cfa_offset)
463   Вызывает assert (f->virtual_address == rip)
470   Если (f->last_frame)
471     Выходит из ближайшего цикла или switch — break;
474   Выбор ветви — switch (f->frame_type)
476     Ветка UNW_X86_64_FRAME_GUESSED
478       Если (d->as == unw_local_addr_space)
479         Вызывает dwarf_set_validate(d, 1)
481     Ветка UNW_X86_64_FRAME_STANDARD
483       Записывает в cfa значение (f->cfa_reg_rsp ? rsp : rbp) + f->cfa_reg_offset
484       Если (d->as == unw_local_addr_space)
485         Записывает в validate значение dwarf_get_validate(d)
486       Вызывает ACCESS_MEM_FAST(ret, validate, d, cfa - 8, rip)
487       Если (likely(ret >= 0) && likely(f->rbp_cfa_offset != -1))
488         Вызывает ACCESS_MEM_FAST(ret, validate, d, cfa + f->rbp_cfa_offset, rbp)
491       Записывает в rsp значение cfa
494       Записывает в d->use_prev_instr значение 1
495       Выходит из ближайшего цикла или switch — break;
497     Ветка UNW_X86_64_FRAME_SIGRETURN
498       Записывает в cfa значение cfa + f->cfa_reg_offset
500       Если (d->as == unw_local_addr_space)
501         Записывает в validate значение dwarf_get_validate(d)
502       Вызывает ACCESS_MEM_FAST(ret, validate, d, cfa + UC_MCONTEXT_GREGS_RIP, rip)
503       Если (likely(ret >= 0))
504         Вызывает ACCESS_MEM_FAST(ret, validate, d, cfa + UC_MCONTEXT_GREGS_RBP, rbp)
505       Если (likely(ret >= 0))
506         Вызывает ACCESS_MEM_FAST(ret, validate, d, cfa + UC_MCONTEXT_GREGS_RSP, rsp)
510       Записывает в cfa значение rsp
513       Записывает в d->use_prev_instr значение 0
514       Выходит из ближайшего цикла или switch — break;
516     Ветка UNW_X86_64_FRAME_ALIGNED
519       Записывает в cfa значение (f->cfa_reg_rsp ? rsp : rbp) + f->cfa_reg_offset
520       Если (d->as == unw_local_addr_space)
521         Записывает в validate значение dwarf_get_validate(d)
522       Вызывает ACCESS_MEM_FAST(ret, validate, d, cfa, cfa)
523       Если (likely(ret >= 0))
524         Вызывает ACCESS_MEM_FAST(ret, validate, d, cfa - 8, rip)
525       Если (likely(ret >= 0))
526         Вызывает ACCESS_MEM_FAST(ret, validate, d, rbp, rbp)
529       Записывает в rsp значение cfa
532       Записывает в d->use_prev_instr значение 1
534       Выходит из ближайшего цикла или switch — break;
536     Ветка default
540       Записывает в ret значение -UNW_ESTOPUNWIND
541       Выходит из ближайшего цикла или switch — break;
544   Вызывает Debug (4, "new cfa 0x%lx rip 0x%lx rsp 0x%lx rbp 0x%lx\n", cfa, rip, rsp, rbp)
548   Если (unlikely(ret < 0 || rip < 0x4000))
549     Выходит из ближайшего цикла или switch — break;
552   Записывает в buffer[depth++] значение (void *) rip
555 Ветка препроцессора — #if UNW_DEBUG
556   Вызывает Debug (1, "returning %d, depth %d\n", ret, depth)
558 Записывает в *size значение depth
559 Возвращает ret
```

<a id="sym-1608789"></a>

## unw_is_fpreg

Source/ThirdParty/Android/libunwind/libunwind/src/x86_64/is_fpreg.c, строка 31 · function

```
int unw_is_fpreg(int regnum)
```

AST · строки 31–38

```
33 Ветка препроцессора — #if 0
34   Возвращает ((regnum >= UNW_X86_ST0 && regnum <= UNW_X86_ST7) || (regnum >= UNW_X86_XMM0_lo && regnum <= UNW_X86_XMM7_hi))
37 Возвращает 0
```

<a id="sym-1608790"></a>

## unw_regname

Source/ThirdParty/Android/libunwind/libunwind/src/x86_64/regname.c, строка 50 · function

```
const char * unw_regname(unw_regnum_t reg)
```

AST · строки 50–56

```
52 Если (reg < (unw_regnum_t) ARRAY_SIZE (regname))
53   Возвращает regname[reg]
54 Иначе
55   Возвращает "???"
```

<a id="sym-1608791"></a>

## flushrs

Source/ThirdParty/Android/libunwind/libunwind/tests/Gia64-test-nat.c, строка 54 · prototype

```
void flushrs(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1608792"></a>

## random_word

Source/ThirdParty/Android/libunwind/libunwind/tests/Gia64-test-nat.c, строка 118 · function

```
unw_word_t random_word(void)
```

AST · строки 118–126

```
120 Объявляет — unw_word_t val = random ();
122 Если (sizeof (unw_word_t) > 4)
123   Обновляет val операцией |= с ((unw_word_t) random ()) << 32
125 Возвращает val
```

<a id="sym-1608793"></a>

## sighandler

Source/ThirdParty/Android/libunwind/libunwind/tests/Gia64-test-nat.c, строка 129 · function

```
void sighandler(int signal,void * siginfo,void * context)
```

AST · строки 129–180

```
131 Объявляет — unsigned long *bsp, *arg1;
132 Объявляет — save_func_t **arg0;
133 Объявляет — ucontext_t *uc = context;
135 Ветка препроцессора — #if defined(__linux__)
137   Объявляет — long sof;
138   Объявляет — int sp;
140   Если (verbose)
141     Вызывает printf ("sighandler: signal %d sp=%p nat=%08lx pr=%lx\n", signal, &sp, uc->uc_mcontext.sc_nat, uc->uc_mcontext.sc_pr)
143   Записывает в sof значение uc->uc_mcontext.sc_cfm & 0x7f
144   Записывает в bsp значение (unsigned long *) rse_skip_regs (uc->uc_mcontext.sc_ar_bsp, -sof)
146   Ветка препроцессора — #elif defined(__hpux)
147     Если (__uc_get_ar (uc, UNW_IA64_AR_BSP - UNW_IA64_AR, &bsp) != 0)
149       Вызывает panic ("%s: reading of ar.bsp failed, errno=%d", __FUNCTION__, errno)
150       Завершает вызов без значения
154 Вызывает flushrs ()
155 Записывает в arg0 значение (save_func_t **) *bsp
156 Записывает в bsp значение (unsigned long *) rse_skip_regs ((uint64_t) bsp, 1)
157 Записывает в arg1 значение (unsigned long *) *bsp
159 Вызывает (*arg0[0]) (arg0 + 1, arg1)
162 Ветка препроцессора — #if defined(__linux__)
163   Операция — ++uc->uc_mcontext.sc_ip
164   Ветка препроцессора — #elif defined(HAVE_SYS_UC_ACCESS_H)
166     Объявляет — unsigned long ip;
168     Если (__uc_get_ip (uc, &ip) != 0)
170       Вызывает panic ("%s: reading of ip failed, errno=%d", __FUNCTION__, errno)
171       Завершает вызов без значения
173     Если (__uc_set_ip (uc, ip) != 0)
175       Вызывает panic ("%s: writing of ip failed, errno=%d", __FUNCTION__, errno)
176       Завершает вызов без значения
```

<a id="sym-1608794"></a>

## enable_sighandler

Source/ThirdParty/Android/libunwind/libunwind/tests/Gia64-test-nat.c, строка 183 · function

```
void enable_sighandler(void)
```

AST · строки 183–192

```
185 Объявляет — struct sigaction act;
187 Вызывает memset (&act, 0, sizeof (act))
188 Записывает в act.sa_handler значение (void (*)(int)) sighandler
189 Записывает в act.sa_flags значение SA_SIGINFO | SA_NODEFER
190 Если (sigaction (SIGSEGV, &act, NULL) < 0)
191   Вызывает panic ("sigaction: %s\n", strerror (errno))
```

<a id="sym-1608795"></a>

## disable_sighandler

Source/ThirdParty/Android/libunwind/libunwind/tests/Gia64-test-nat.c, строка 195 · function

```
void disable_sighandler(void)
```

AST · строки 195–204

```
197 Объявляет — struct sigaction act;
199 Вызывает memset (&act, 0, sizeof (act))
200 Записывает в act.sa_handler значение SIG_DFL
201 Записывает в act.sa_flags значение SA_SIGINFO | SA_NODEFER
202 Если (sigaction (SIGSEGV, &act, NULL) < 0)
203   Вызывает panic ("sigaction: %s\n", strerror (errno))
```

<a id="sym-1608796"></a>

## check_static_to_stacked

Source/ThirdParty/Android/libunwind/libunwind/tests/Gia64-test-nat.c, строка 207 · function

```
unw_word_t * check_static_to_stacked(unw_cursor_t * c,unw_word_t * vals)
```

AST · строки 207–250

```
209 Объявляет — unw_word_t r[4];
210 Объявляет — unw_word_t nat[4];
211 Объявляет — int i, ret;
213 Если (verbose)
214   Вызывает printf ("  %s()\n", __FUNCTION__)
216 Обновляет vals операцией -= с 4
218 Цикл — for (i = 0; i < 4; ++i)
219   Если ((ret = unw_get_reg (c, UNW_IA64_GR + 4 + i, &r[i])) < 0)
220     Вызывает panic ("%s: failed to read register r%d, error=%d\n", __FUNCTION__, 4 + i, ret)
223 Цикл — for (i = 0; i < 4; ++i)
224   Если ((ret = unw_get_reg (c, UNW_IA64_NAT + 4 + i, &nat[i])) < 0)
225     Вызывает panic ("%s: failed to read register nat%d, error=%d\n", __FUNCTION__, 4 + i, ret)
228 Цикл — for (i = 0; i < 4; ++i)
230   Если (verbose)
231     Вызывает printf ("    r%d = %c%016lx (expected %c%016lx)\n", 4 + i, nat[i] ? '*' : ' ', r[i], (vals[i] & 1) ? '*' : ' ', vals[i])
235   Если (vals[i] & 1)
237     Если (!nat[i])
238       Вызывает panic ("%s: r%d not a NaT!\n", __FUNCTION__, 4 + i)
240   Иначе
242     Если (nat[i])
243       Вызывает panic ("%s: r%d a NaT!\n", __FUNCTION__, 4 + i)
244     Если (r[i] != vals[i])
245       Вызывает panic ("%s: r%d=%lx instead of %lx!\n", __FUNCTION__, 4 + i, r[i], vals[i])
249 Возвращает vals
```

<a id="sym-1608797"></a>

## check_static_to_fr

Source/ThirdParty/Android/libunwind/libunwind/tests/Gia64-test-nat.c, строка 253 · function

```
unw_word_t * check_static_to_fr(unw_cursor_t * c,unw_word_t * vals)
```

AST · строки 253–287

```
255 Объявляет — unw_word_t r4;
256 Объявляет — unw_word_t nat4;
257 Объявляет — int ret;
259 Если (verbose)
260   Вызывает printf ("  %s()\n", __FUNCTION__)
262 Обновляет vals операцией -= с 1
264 Если ((ret = unw_get_reg (c, UNW_IA64_GR + 4, &r4)) < 0)
265   Вызывает panic ("%s: failed to read register r4, error=%d\n", __FUNCTION__, ret)
267 Если ((ret = unw_get_reg (c, UNW_IA64_NAT + 4, &nat4)) < 0)
268   Вызывает panic ("%s: failed to read register nat4, error=%d\n", __FUNCTION__, ret)
270 Если (verbose)
271   Вызывает printf ("    r4 = %c%016lx (expected %c%016lx)\n", nat4 ? '*' : ' ', r4, (vals[0] & 1) ? '*' : ' ', vals[0])
274 Если (vals[0] & 1)
276   Если (!nat4)
277     Вызывает panic ("%s: r4 not a NaT!\n", __FUNCTION__)
279 Иначе
281   Если (nat4)
282     Вызывает panic ("%s: r4 a NaT!\n", __FUNCTION__)
283   Если (r4 != vals[0])
284     Вызывает panic ("%s: r4=%lx instead of %lx!\n", __FUNCTION__, r4, vals[0])
286 Возвращает vals
```

<a id="sym-1608798"></a>

## check_static_to_br

Source/ThirdParty/Android/libunwind/libunwind/tests/Gia64-test-nat.c, строка 290 · function

```
unw_word_t * check_static_to_br(unw_cursor_t * c,unw_word_t * vals)
```

AST · строки 290–323

```
292 Объявляет — unw_word_t r4, nat4;
293 Объявляет — int ret;
295 Если (verbose)
296   Вызывает printf ("  %s()\n", __FUNCTION__)
298 Обновляет vals операцией -= с 1
300 Если ((ret = unw_get_reg (c, UNW_IA64_GR + 4, &r4)) < 0)
301   Вызывает panic ("%s: failed to read register r4, error=%d\n", __FUNCTION__, ret)
303 Если ((ret = unw_get_reg (c, UNW_IA64_NAT + 4, &nat4)) < 0)
304   Вызывает panic ("%s: failed to read register nat4, error=%d\n", __FUNCTION__, ret)
306 Если (verbose)
307   Вызывает printf ("    r4 = %c%016lx (expected %c%016lx)\n", nat4 ? '*' : ' ', r4, (vals[0] & 1) ? '*' : ' ', vals[0])
310 Если (vals[0] & 1)
312   Если (!nat4)
313     Вызывает panic ("%s: r4 not a NaT!\n", __FUNCTION__)
315 Иначе
317   Если (nat4)
318     Вызывает panic ("%s: r4 a NaT!\n", __FUNCTION__)
319   Если (r4 != vals[0])
320     Вызывает panic ("%s: r4=%lx instead of %lx!\n", __FUNCTION__, r4, vals[0])
322 Возвращает vals
```

<a id="sym-1608799"></a>

## check_static_to_mem

Source/ThirdParty/Android/libunwind/libunwind/tests/Gia64-test-nat.c, строка 326 · function

```
unw_word_t * check_static_to_mem(unw_cursor_t * c,unw_word_t * vals)
```

AST · строки 326–359

```
328 Объявляет — unw_word_t r5, nat5;
329 Объявляет — int ret;
331 Если (verbose)
332   Вызывает printf ("  %s()\n", __FUNCTION__)
334 Обновляет vals операцией -= с 1
336 Если ((ret = unw_get_reg (c, UNW_IA64_GR + 5, &r5)) < 0)
337   Вызывает panic ("%s: failed to read register r5, error=%d\n", __FUNCTION__, ret)
339 Если ((ret = unw_get_reg (c, UNW_IA64_NAT + 5, &nat5)) < 0)
340   Вызывает panic ("%s: failed to read register nat5, error=%d\n", __FUNCTION__, ret)
342 Если (verbose)
343   Вызывает printf ("    r5 = %c%016lx (expected %c%016lx)\n", nat5 ? '*' : ' ', r5, (vals[0] & 1) ? '*' : ' ', vals[0])
346 Если (vals[0] & 1)
348   Если (!nat5)
349     Вызывает panic ("%s: r5 not a NaT!\n", __FUNCTION__)
351 Иначе
353   Если (nat5)
354     Вызывает panic ("%s: r5 a NaT!\n", __FUNCTION__)
355   Если (r5 != vals[0])
356     Вызывает panic ("%s: r5=%lx instead of %lx!\n", __FUNCTION__, r5, vals[0])
358 Возвращает vals
```

<a id="sym-1608800"></a>

## check_static_to_memN

Source/ThirdParty/Android/libunwind/libunwind/tests/Gia64-test-nat.c, строка 362 · function

```
unw_word_t * check_static_to_memN(unw_cursor_t * c,unw_word_t * vals,const char * func)
```

AST · строки 362–395

```
364 Объявляет — unw_word_t r6, nat6;
365 Объявляет — int ret;
367 Если (verbose)
368   Вызывает printf ("  %s()\n", func)
370 Обновляет vals операцией -= с 1
372 Если ((ret = unw_get_reg (c, UNW_IA64_GR + 6, &r6)) < 0)
373   Вызывает panic ("%s: failed to read register r6, error=%d\n", __FUNCTION__, ret)
375 Если ((ret = unw_get_reg (c, UNW_IA64_NAT + 6, &nat6)) < 0)
376   Вызывает panic ("%s: failed to read register nat6, error=%d\n", __FUNCTION__, ret)
378 Если (verbose)
379   Вызывает printf ("    r6 = %c%016lx (expected %c%016lx)\n", nat6 ? '*' : ' ', r6, (vals[0] & 1) ? '*' : ' ', vals[0])
382 Если (vals[0] & 1)
384   Если (!nat6)
385     Вызывает panic ("%s: r6 not a NaT!\n", __FUNCTION__)
387 Иначе
389   Если (nat6)
390     Вызывает panic ("%s: r6 a NaT!\n", __FUNCTION__)
391   Если (r6 != vals[0])
392     Вызывает panic ("%s: r6=%lx instead of %lx!\n", __FUNCTION__, r6, vals[0])
394 Возвращает vals
```

<a id="sym-1608801"></a>

## check_static_to_mem2

Source/ThirdParty/Android/libunwind/libunwind/tests/Gia64-test-nat.c, строка 398 · function

```
unw_word_t * check_static_to_mem2(unw_cursor_t * c,unw_word_t * vals)
```

AST · строки 398–401

```
400 Возвращает check_static_to_memN (c, vals, __FUNCTION__)
```

<a id="sym-1608802"></a>

## check_static_to_mem3

Source/ThirdParty/Android/libunwind/libunwind/tests/Gia64-test-nat.c, строка 404 · function

```
unw_word_t * check_static_to_mem3(unw_cursor_t * c,unw_word_t * vals)
```

AST · строки 404–407

```
406 Возвращает check_static_to_memN (c, vals, __FUNCTION__)
```

<a id="sym-1608803"></a>

## check_static_to_mem4

Source/ThirdParty/Android/libunwind/libunwind/tests/Gia64-test-nat.c, строка 410 · function

```
unw_word_t * check_static_to_mem4(unw_cursor_t * c,unw_word_t * vals)
```

AST · строки 410–413

```
412 Возвращает check_static_to_memN (c, vals, __FUNCTION__)
```

<a id="sym-1608804"></a>

## check_static_to_mem5

Source/ThirdParty/Android/libunwind/libunwind/tests/Gia64-test-nat.c, строка 416 · function

```
unw_word_t * check_static_to_mem5(unw_cursor_t * c,unw_word_t * vals)
```

AST · строки 416–419

```
418 Возвращает check_static_to_memN (c, vals, __FUNCTION__)
```

<a id="sym-1608805"></a>

## check_static_to_scratch

Source/ThirdParty/Android/libunwind/libunwind/tests/Gia64-test-nat.c, строка 422 · function

```
unw_word_t * check_static_to_scratch(unw_cursor_t * c,unw_word_t * vals)
```

AST · строки 422–498

```
424 Объявляет — unw_word_t r[4], nat[4], ec, expected;
425 Объявляет — unw_fpreg_t f4;
426 Объявляет — int i, ret;
428 Если (verbose)
429   Вызывает printf ("  %s()\n", __FUNCTION__)
431 Обновляет vals операцией -= с 4
433 Цикл с условием — while (!unw_is_signal_frame (c))
434   Если ((ret = unw_step (c)) < 0)
435     Вызывает panic ("%s: unw_step (ret=%d): Failed to skip over signal handler\n", __FUNCTION__, ret)
437 Если ((ret = unw_step (c)) < 0)
438   Вызывает panic ("%s: unw_step (ret=%d): Failed to skip over signal handler\n", __FUNCTION__, ret)
441 Цикл — for (i = 0; i < 4; ++i)
442   Если ((ret = unw_get_reg (c, UNW_IA64_GR + 4 + i, &r[i])) < 0)
443     Вызывает panic ("%s: failed to read register r%d, error=%d\n", __FUNCTION__, 4 + i, ret)
446 Цикл — for (i = 0; i < 4; ++i)
447   Если ((ret = unw_get_reg (c, UNW_IA64_NAT + 4 + i, &nat[i])) < 0)
448     Вызывает panic ("%s: failed to read register nat%d, error=%d\n", __FUNCTION__, 4 + i, ret)
451 Цикл — for (i = 0; i < 4; ++i)
453   Если (verbose)
454     Вызывает printf ("    r%d = %c%016lx (expected %c%016lx)\n", 4 + i, nat[i] ? '*' : ' ', r[i], (vals[i] & 1) ? '*' : ' ', vals[i])
458   Если (vals[i] & 1)
460     Если (!nat[i])
461       Вызывает panic ("%s: r%d not a NaT!\n", __FUNCTION__, 4 + i)
463   Иначе
465     Если (nat[i])
466       Вызывает panic ("%s: r%d a NaT!\n", __FUNCTION__, 4 + i)
467     Если (r[i] != vals[i])
468       Вызывает panic ("%s: r%d=%lx instead of %lx!\n", __FUNCTION__, 4 + i, r[i], vals[i])
472 Если ((ret = unw_get_fpreg (c, UNW_IA64_FR + 4, &f4)) < 0)
473   Вызывает panic ("%s: failed to read f4, error=%d\n", __FUNCTION__, ret)
476 Если (nat[0])
478   Если (f4.raw.bits[0] != 0 || f4.raw.bits[1] != 0x1fffe)
479     Вызывает panic ("%s: f4=%016lx.%016lx instead of NaTVal!\n", __FUNCTION__, f4.raw.bits[1], f4.raw.bits[0])
482 Иначе
484   Если (f4.raw.bits[0] != r[0] || f4.raw.bits[1] != 0x1003e)
485     Вызывает panic ("%s: f4=%016lx.%016lx instead of %lx!\n", __FUNCTION__, f4.raw.bits[1], f4.raw.bits[0], r[0])
489 Если ((unw_get_reg (c, UNW_IA64_AR_EC, &ec)) < 0)
490   Вызывает panic ("%s: failed to read register ar.ec, error=%d\n", __FUNCTION__, ret)
492 Записывает в expected значение vals[0] & 0x3f
493 Если (ec != expected)
494   Вызывает panic ("%s: ar.ec=%016lx instead of %016lx!\n", __FUNCTION__, ec, expected)
497 Возвращает vals
```

<a id="sym-1608806"></a>

## check_pr

Source/ThirdParty/Android/libunwind/libunwind/tests/Gia64-test-nat.c, строка 501 · function

```
unw_word_t * check_pr(unw_cursor_t * c,unw_word_t * vals)
```

AST · строки 501–536

```
503 Объявляет — unw_word_t pr, expected;
504 Объявляет — int ret;
505 Операция — # define BIT(n) ((unw_word_t) 1 << (n))
506 Операция — # define DONTCARE (BIT( 6) | BIT( 7) | BIT( 8) | BIT( 9) | BIT(10) \ | BIT(11) | BIT(12) | BIT(13) | BIT(14) | BIT(15))
509 Если (verbose)
510   Вызывает printf ("  %s()\n", __FUNCTION__)
512 Обновляет vals операцией -= с 1
514 Если ((ret = unw_get_reg (c, UNW_IA64_PR, &pr)) < 0)
515   Вызывает panic ("%s: failed to read register pr, error=%d\n", __FUNCTION__, ret)
517 Обновляет pr операцией &= с ~DONTCARE
518 Записывает в expected значение (vals[0] & ~DONTCARE) | 1
520 Если (verbose)
521   Вызывает printf ("    pr = %016lx (expected %016lx)\n", pr, expected)
523 Если (pr != expected)
524   Вызывает panic ("%s: pr=%lx instead of %lx!\n", __FUNCTION__, pr, expected)
526 Если ((ret = unw_set_reg (c, UNW_IA64_PR, vals[0])) < 0)
527   Вызывает panic ("%s: failed to write register pr, error=%d\n", __FUNCTION__, ret)
529 Если ((ret = unw_get_reg (c, UNW_IA64_PR, &pr)) < 0)
530   Вызывает panic ("%s: failed to read register pr, error=%d\n", __FUNCTION__, ret)
532 Если (pr != vals[0])
533   Вызывает panic ("%s: secondary pr=%lx instead of %lx!\n", __FUNCTION__, pr, vals[0])
535 Возвращает vals
```

<a id="sym-1608807"></a>

## check_rotate_regs

Source/ThirdParty/Android/libunwind/libunwind/tests/Gia64-test-nat.c, строка 539 · function

```
unw_word_t * check_rotate_regs(unw_cursor_t * c,unw_word_t * vals)
```

AST · строки 539–544

```
541 Если (verbose)
542   Вызывает printf ("  %s()\n", __FUNCTION__)
543 Возвращает check_pr (c, vals - 1)
```

<a id="sym-1608808"></a>

## start_checks

Source/ThirdParty/Android/libunwind/libunwind/tests/Gia64-test-nat.c, строка 547 · function

```
void start_checks(void * funcs,unsigned long * vals)
```

AST · строки 547–570

```
549 Объявляет — unw_context_t uc;
550 Объявляет — unw_cursor_t c;
551 Объявляет — int i, ret;
553 Вызывает disable_sighandler ()
555 Вызывает unw_getcontext (&uc)
557 Если ((ret = unw_init_local (&c, &uc)) < 0)
558   Вызывает panic ("%s: unw_init_local (ret=%d)\n", __FUNCTION__, ret)
560 Если ((ret = unw_step (&c)) < 0)
561   Вызывает panic ("%s: unw_step (ret=%d)\n", __FUNCTION__, ret)
563 Цикл — for (i = 0; i < num_checks; ++i)
565   Записывает в vals значение (*checks[num_checks - 1 - i]) (&c, vals)
567   Если ((ret = unw_step (&c)) < 0)
568     Вызывает panic ("%s: unw_step (ret=%d)\n", __FUNCTION__, ret)
```

<a id="sym-1608809"></a>

## run_check

Source/ThirdParty/Android/libunwind/libunwind/tests/Gia64-test-nat.c, строка 573 · function

```
void run_check(int test)
```

AST · строки 573–601

```
575 Объявляет — int index, i;
577 Если (test == 1)
579   Записывает в num_checks значение MAX_CHECKS
580 Иначе
581   Записывает в num_checks значение (random () % MAX_CHECKS) + 1
583 Цикл — for (i = 0; i < num_checks * MAX_VALUES_PER_FUNC; ++i)
584   Записывает в values[i] значение random_word ()
586 Цикл — for (i = 0; i < num_checks; ++i)
588   Если (test == 1)
590     Записывает в index значение i % (int) ARRAY_SIZE (all_funcs)
591   Иначе
592     Записывает в index значение random () % (int) ARRAY_SIZE (all_funcs)
593   Записывает в funcs[i] значение all_funcs[index].func
594   Записывает в checks[i] значение all_funcs[index].check
597 Записывает в funcs[num_checks] значение start_checks
599 Вызывает enable_sighandler ()
600 Вызывает (*funcs[0]) (funcs + 1, values)
```

<a id="sym-1608810"></a>

## main

Source/ThirdParty/Android/libunwind/libunwind/tests/Gia64-test-nat.c, строка 604 · function

```
int main(int argc,char ** argv)
```

AST · строки 604–626

```
606 Объявляет — int i;
608 Если (argc > 1)
609   Записывает в verbose значение 1
611 Цикл — for (i = 0; i < NUM_RUNS; ++i)
613   Если (verbose)
614     Вызывает printf ("Run %d\n", i + 1)
615   Вызывает run_check (i + 1)
618 Если (nerrors > 0)
620   Вызывает fprintf (stderr, "FAILURE: detected %d errors\n", nerrors)
621   Вызывает exit (-1)
623 Если (verbose)
624   Вызывает printf ("SUCCESS.\n")
625 Возвращает 0
```

<a id="sym-1608811"></a>

## loadup

Source/ThirdParty/Android/libunwind/libunwind/tests/Gia64-test-rbs.c, строка 53 · prototype

```
int loadup(long iteration,int * values,int (* next_func[])())
```

Реализация для этой записи пока не установлена.

<a id="sym-1608812"></a>

## unwind_and_resume

Source/ThirdParty/Android/libunwind/libunwind/tests/Gia64-test-rbs.c, строка 93 · function

```
int unwind_and_resume(long iteration,int (* next_func[])())
```

AST · строки 93–130

```
95 Объявляет — unw_context_t uc;
96 Объявляет — unw_cursor_t c;
97 Объявляет — unw_word_t ip;
98 Объявляет — int i, ret;
100 Если (verbose)
101   Вызывает printf (" %s(iteration=%ld, next_func=%p)\n", __FUNCTION__, iteration, next_func)
104 Вызывает unw_getcontext (&uc)
105 Если ((ret = unw_init_local (&c, &uc)) < 0)
106   Вызывает panic ("unw_init_local (ret=%d)", ret)
108 Цикл — for (i = 0; i < unwind_count; ++i)
109   Если ((ret = unw_step (&c)) < 0)
110     Вызывает panic ("unw_step (ret=%d)", ret)
112 Если (unw_get_reg (&c, UNW_REG_IP, &ip) < 0 || unw_set_reg (&c, UNW_REG_IP, (unw_word_t) &resumption_point_label) < 0 || unw_set_reg (&c, UNW_REG_EH + 0, 0) /* ret val */ || unw_set_reg (&c, UNW_REG_EH + 1, ip))
116   Вызывает panic ("failed to redirect to resumption_point\n")
118 Если (verbose)
120   Объявляет — unw_word_t bsp;
121   Если (unw_get_reg (&c, UNW_IA64_BSP, &bsp) < 0)
122     Вызывает panic ("unw_get_reg() failed\n")
123   Вызывает printf ("  bsp=%lx, old ip=%lx, new ip=%p\n", bsp, ip, &resumption_point_label)
127 Записывает в ret значение unw_resume (&c)
128 Вызывает panic ("unw_resume() returned (ret=%d)!!\n", ret)
129 Возвращает 0
```

<a id="sym-1608813"></a>

## run_check

Source/ThirdParty/Android/libunwind/libunwind/tests/Gia64-test-rbs.c, строка 133 · function

```
int run_check(int test)
```

AST · строки 133–172

```
135 Объявляет — int nfuncs, nspills, n, ret, i, reg_values[88];
136 Объявляет — spill_func_t *func[NSTACKS + 1];
140 Цикл — for (i = 0; i < (int) ARRAY_SIZE (reg_values); ++i)
142   Записывает в reg_values[i] значение random ()
144   Если (reg_values[i] < 0x10000000)
145     Записывает в reg_values[i] значение 0
148 Записывает в nspills значение 0
149 Записывает в nfuncs значение 0
150 Тело цикла — do
152   Записывает в n значение random () % (int) ARRAY_SIZE (spill_funcs)
153   Записывает в func[nfuncs++] значение spill_funcs[n]
154   Обновляет nspills операцией += с 2 + n
150 Условие продолжения — (nspills < 128)
157 Записывает в func[nfuncs++] значение unwind_and_resume
159 Записывает в unwind_count значение 1 + (random () % (nfuncs + RECURSION_DEPTH - 1))
161 Если (verbose)
162   Вызывает printf ("test%d: nfuncs=%d, unwind_count=%d\n", test, nfuncs, unwind_count)
165 Записывает в ret значение loadup (RECURSION_DEPTH, reg_values, func)
166 Если (ret < 0)
167   Вызывает panic ("test%d: load() returned %d\n", test, ret)
168 Иначе
168   Если (ret != RECURSION_DEPTH + nfuncs - unwind_count)
169     Вызывает panic ("test%d: resumed wrong frame: expected %d, got %d\n", test, RECURSION_DEPTH + nfuncs - unwind_count, ret)
171 Возвращает 0
```

<a id="sym-1608814"></a>

## main

Source/ThirdParty/Android/libunwind/libunwind/tests/Gia64-test-rbs.c, строка 175 · function

```
int main(int argc,char ** argv)
```

AST · строки 175–193

```
177 Объявляет — int i;
179 Если (argc > 1)
180   Записывает в verbose значение 1
182 Цикл — for (i = 0; i < 100000; ++i)
183   Вызывает run_check (i + 1)
185 Если (nerrors > 0)
187   Вызывает fprintf (stderr, "FAILURE: detected %d errors\n", nerrors)
188   Вызывает exit (-1)
190 Если (verbose)
191   Вызывает printf ("SUCCESS.\n")
192 Возвращает 0
```

<a id="sym-1608815"></a>

## test_func

Source/ThirdParty/Android/libunwind/libunwind/tests/Gia64-test-readonly.c, строка 41 · prototype

```
void test_func(void (*)(void))
```

Реализация для этой записи пока не установлена.

<a id="sym-1608816"></a>

## checker

Source/ThirdParty/Android/libunwind/libunwind/tests/Gia64-test-readonly.c, строка 44 · function

```
void checker(void)
```

AST · строки 44–71

```
46 Объявляет — unw_fpreg_t fpval;
47 Объявляет — unw_context_t uc;
48 Объявляет — unw_cursor_t c;
49 Объявляет — int ret;
51 Записывает в fpval.raw.bits[0] значение 100
52 Записывает в fpval.raw.bits[1] значение 101
54 Вызывает unw_getcontext (&uc)
56 Если ((ret = unw_init_local (&c, &uc)) < 0)
57   Вызывает panic ("%s: unw_init_local (ret=%d)\n", __FUNCTION__, ret)
59 Если ((ret = unw_step (&c)) < 0)
60   Вызывает panic ("%s: unw_step (ret=%d)\n", __FUNCTION__, ret)
62 Если ((ret = unw_step (&c)) < 0)
63   Вызывает panic ("%s: unw_step (ret=%d)\n", __FUNCTION__, ret)
65 Если ((ret = unw_set_reg (&c, UNW_IA64_IP, 99)) != -UNW_EREADONLYREG)
66   Вызывает panic ("%s: unw_set_reg (ip) returned %d instead of %d\n", __FUNCTION__, ret, -UNW_EREADONLYREG)
68 Если ((ret = unw_set_reg (&c, UNW_IA64_AR_LC, 99)) != -UNW_EREADONLYREG)
69   Вызывает panic ("%s: unw_set_reg (ar.lc) returned %d instead of %d\n", __FUNCTION__, ret, -UNW_EREADONLYREG)
```

<a id="sym-1608817"></a>

## main

Source/ThirdParty/Android/libunwind/libunwind/tests/Gia64-test-readonly.c, строка 74 · function

```
int main(int argc,char ** argv)
```

AST · строки 74–89

```
76 Если (argc > 1)
77   Записывает в verbose значение 1
79 Вызывает test_func (checker)
81 Если (nerrors > 0)
83   Вызывает fprintf (stderr, "FAILURE: detected %d errors\n", nerrors)
84   Вызывает exit (-1)
86 Если (verbose)
87   Вызывает printf ("SUCCESS.\n")
88 Возвращает 0
```

<a id="sym-1608818"></a>

## touch_all

Source/ThirdParty/Android/libunwind/libunwind/tests/Gia64-test-stack.c, строка 49 · prototype

```
void touch_all(unsigned long recursion_depth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1608819"></a>

## flushrs

Source/ThirdParty/Android/libunwind/libunwind/tests/Gia64-test-stack.c, строка 50 · prototype

```
void flushrs(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1608820"></a>

## do_unwind_tests

Source/ThirdParty/Android/libunwind/libunwind/tests/Gia64-test-stack.c, строка 56 · function

```
void do_unwind_tests(void)
```

AST · строки 56–159

```
58 Объявляет — unw_word_t ip, sp, bsp, v0, v1, v2, v3, n0, n1, n2, n3, cfm, sof, sol, r32;
59 Объявляет — int ret, reg, i, l;
60 Объявляет — unw_context_t uc;
61 Объявляет — unw_cursor_t c;
63 Если (verbose)
64   Вызывает printf ("do_unwind_tests: here we go!\n")
67 Вызывает unw_getcontext (&uc)
68 Вызывает unw_init_local (&c, &uc)
69 Записывает в i значение 0
70 Тело цикла — do
72   Если (verbose)
74     Если ((ret = unw_get_reg (&c, UNW_IA64_IP, &ip)) < 0 || (ret = unw_get_reg (&c, UNW_IA64_SP, &sp)) < 0 || (ret = unw_get_reg (&c, UNW_IA64_BSP, &bsp)) < 0)
77       Выходит из ближайшего цикла или switch — break;
78     Вызывает printf ("ip=0x%16lx sp=0x%16lx bsp=0x%16lx\n", ip, sp, bsp)
80     Цикл — for (reg = 32; reg < 128; reg += 4)
82       Записывает в v0 значение v1 = v2 = v3 = 0
83       Записывает в n0 значение n1 = n2 = n3 = 0
84       Операция — (void) ((ret = unw_get_reg (&c, UNW_IA64_GR + reg, &v0)) < 0 || (ret = unw_get_reg (&c, UNW_IA64_NAT + reg, &n0)) < 0 || (ret = unw_get_reg (&c, UNW_IA64_GR + reg + 1, &v1)) < 0 || (ret = unw_get_reg (&c, UNW_IA64_NAT + reg + 1, &n1)) < 0 || (ret = unw_get_reg (&c, UNW_IA64_GR + reg + 2, &v2)) < 0 || (ret = unw_get_reg (&c, UNW_IA64_NAT + reg + 2, &n2)) < 0 || (ret = unw_get_reg (&c, UNW_IA64_GR + reg + 3, &v3)) < 0 || (ret = unw_get_reg (&c, UNW_IA64_NAT + reg + 3, &n3)) < 0)
93       Если (reg < 100)
94         Вызывает printf ("  r%d", reg)
95       Иначе
96         Вызывает printf (" r%d", reg)
97       Вызывает printf (" %c%016lx %c%016lx %c%016lx %c%016lx\n", n0 ? '*' : ' ', v0, n1 ? '*' : ' ', v1, n2 ? '*' : ' ', v2, n3 ? '*' : ' ', v3)
100       Если (ret < 0)
101         Выходит из ближайшего цикла или switch — break;
105   Если (i >= 1 && i <= NSTACKS)
107     Если ((ret = unw_get_reg (&c, UNW_IA64_CFM, &cfm)) < 0)
108       Выходит из ближайшего цикла или switch — break;
109     Записывает в sof значение cfm & 0x7f
110     Если (sof != (unw_word_t) (i & 1))
111       Вызывает panic ("\texpected sof=%d, found sof=%lu\n", i - 1, sof)
112     Если (sof == 1)
114       Если ((ret = unw_get_reg (&c, UNW_IA64_GR + 32, &r32)) < 0)
115         Выходит из ближайшего цикла или switch — break;
116       Если (r32 != (unw_word_t) (i - 1))
117         Вызывает panic ("\texpected r32=%d, found r32=%lu\n", i - 1, r32)
120   Иначе
120     Если (i > NSTACKS && i <= NSTACKS + RECURSION_DEPTH)
122       Если ((ret = unw_get_reg (&c, UNW_IA64_CFM, &cfm)) < 0)
123         Выходит из ближайшего цикла или switch — break;
124       Записывает в sof значение cfm & 0x7f
125       Записывает в sol значение (cfm >> 7) & 0x7f
126       Если (sof != 96)
127         Вызывает panic ("\texpected sof=96, found sof=%lu\n", sof)
128       Если (sol != 95)
129         Вызывает panic ("\texpected sol=95, found sol=%lu\n", sol)
131       Цикл — for (l = 2; l <= 93; ++l)
133         Если ((ret = unw_get_reg (&c, UNW_IA64_GR + 33 + l, &v0)) < 0 || (ret = unw_get_reg (&c, UNW_IA64_NAT + 33 + l, &n0)) < 0)
135           Выходит из ближайшего цикла или switch — break;
136         Выбор ветви — switch (l)
138           Ветка 2
138           Ветка 31
138           Ветка 73
138           Ветка 93
139             Если (!n0)
140               Вызывает panic ("\texpected loc%d to be a NaT!\n", l)
141             Выходит из ближайшего цикла или switch — break;
143           Ветка default
144             Если (n0)
145               Вызывает panic ("\tloc%d is unexpectedly a NaT!\n", l)
146             Записывает в v1 значение ((unw_word_t) (i - NSTACKS) << 32) + l
147             Если (v0 != v1)
148               Вызывает panic ("\tloc%d expected to be %lx, found to be %lx\n", l, v1, v0)
153   Операция — ++i
70 Условие продолжения — ((ret = unw_step (&c)) > 0)
157 Если (ret < 0)
158   Вызывает panic ("libunwind returned %d\n", ret)
```

<a id="sym-1608821"></a>

## main

Source/ThirdParty/Android/libunwind/libunwind/tests/Gia64-test-stack.c, строка 162 · function

```
int main(int argc,char ** argv)
```

AST · строки 162–176

```
164 Если (argc > 1)
165   Операция — ++verbose
167 Вызывает touch_all (RECURSION_DEPTH)
168 Если (nerrors)
170   Вызывает printf ("FAILURE: detected %d errors\n", nerrors)
171   Вызывает exit (-1)
173 Если (verbose)
174   Вызывает printf ("SUCCESS\n")
175 Возвращает 0
```

<a id="sym-1608822"></a>

## gettime

Source/ThirdParty/Android/libunwind/libunwind/tests/Gperf-simple.c, строка 49 · function

```
double gettime(void)
```

AST · строки 49–55

```
51 Объявляет — struct timeval tv;
53 Вызывает gettimeofday (&tv, NULL)
54 Возвращает tv.tv_sec + 1e-6*tv.tv_usec
```

<a id="sym-1608823"></a>

## measure_unwind

Source/ThirdParty/Android/libunwind/libunwind/tests/Gperf-simple.c, строка 58 · function

```
int NOINLINE measure_unwind(int maxlevel,double * step)
```

AST · строки 58–88

```
60 Объявляет — double stop, start;
61 Объявляет — unw_cursor_t cursor;
62 Объявляет — unw_context_t uc;
63 Объявляет — int ret, level = 0;
65 Вызывает unw_getcontext (&uc)
66 Если (unw_init_local (&cursor, &uc) < 0)
67   Вызывает panic ("unw_init_local() failed\n")
69 Записывает в start значение gettime ()
71 Тело цикла — do
73   Записывает в ret значение unw_step (&cursor)
74   Если (ret < 0)
75     Вызывает panic ("unw_step() failed\n")
76   Операция — ++level
71 Условие продолжения — (ret > 0)
80 Записывает в stop значение gettime ()
82 Если (level <= maxlevel)
83   Вызывает panic ("Unwound only %d levels, expected at least %d levels\n", level, maxlevel)
86 Записывает в *step значение (stop - start) / (double) level
87 Возвращает 0
```

<a id="sym-1608824"></a>

## f1

Source/ThirdParty/Android/libunwind/libunwind/tests/Gperf-simple.c, строка 90 · prototype

```
int f1(int,int,double *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1608825"></a>

## g1

Source/ThirdParty/Android/libunwind/libunwind/tests/Gperf-simple.c, строка 93 · function

```
int NOINLINE g1(int level,int maxlevel,double * step)
```

AST · строки 93–100

```
95 Если (level == maxlevel)
96   Возвращает measure_unwind (maxlevel, step)
97 Иначе
99   Возвращает f1 (level + 1, maxlevel, step) + level
```

<a id="sym-1608826"></a>

## f1

Source/ThirdParty/Android/libunwind/libunwind/tests/Gperf-simple.c, строка 103 · function

```
int NOINLINE f1(int level,int maxlevel,double * step)
```

AST · строки 103–110

```
105 Если (level == maxlevel)
106   Возвращает measure_unwind (maxlevel, step)
107 Иначе
109   Возвращает g1 (level + 1, maxlevel, step) + level
```

<a id="sym-1608827"></a>

## doit

Source/ThirdParty/Android/libunwind/libunwind/tests/Gperf-simple.c, строка 113 · function

```
void doit(const char * label)
```

AST · строки 113–134

```
115 Объявляет — double step, min_step, first_step, sum_step;
116 Объявляет — int i;
118 Записывает в sum_step значение first_step = 0.0
119 Записывает в min_step значение 1e99
120 Цикл — for (i = 0; i < iterations; ++i)
122   Вызывает f1 (0, maxlevel, &step)
124   Обновляет sum_step операцией += с step
126   Если (step < min_step)
127     Записывает в min_step значение step
129   Если (i == 0)
130     Записывает в first_step значение step
132 Вызывает printf ("%s: unw_step : 1st=%9.3f min=%9.3f avg=%9.3f nsec\n", label, 1e9*first_step, 1e9*min_step, 1e9*sum_step/iterations)
```

<a id="sym-1608828"></a>

## sum

Source/ThirdParty/Android/libunwind/libunwind/tests/Gperf-simple.c, строка 137 · function

```
long sum(void * buf,size_t size)
```

AST · строки 137–146

```
139 Объявляет — long s = 0;
140 Объявляет — char *cp = buf;
141 Объявляет — size_t i;
143 Цикл — for (i = 0; i < size; i += 8)
144   Обновляет s операцией += с cp[i]
145 Возвращает s
```

<a id="sym-1608829"></a>

## measure_init

Source/ThirdParty/Android/libunwind/libunwind/tests/Gperf-simple.c, строка 149 · function

```
void measure_init(void)
```

AST · строки 149–230

```
151 Операция — # define N 100
152 Операция — # define M 10 /* must be at least 2 to get steady-state */
153 Объявляет — double stop, start, get_cold, get_warm, init_cold, init_warm, delta;
154 Объявляет — struct { unw_cursor_t c; char padding[1024]; /* should be > 2 * max. cacheline size */ } cursor[N];
160 Объявляет — struct { unw_context_t uc; char padding[1024]; /* should be > 2 * max. cacheline size */ } uc[N];
166 Объявляет — int i, j;
172 Записывает в get_cold значение 1e99
173 Цикл — for (j = 0; j < M; ++j)
175   Обновляет dummy операцией += с sum (big, sizeof (big))
176   Цикл — for (i = 0; i < N; ++i)
177     Записывает в uc[i].padding[511] значение i
178   Записывает в start значение gettime ()
179   Цикл — for (i = 0; i < N; ++i)
180     Вызывает unw_getcontext (&uc[i].uc)
181   Записывает в stop значение gettime ()
182   Записывает в delta значение (stop - start) / N
183   Если (delta < get_cold)
184     Записывает в get_cold значение delta
187 Записывает в init_cold значение 1e99
188 Цикл — for (j = 0; j < M; ++j)
190   Обновляет dummy операцией += с sum (big, sizeof (big))
191   Цикл — for (i = 0; i < N; ++i)
192     Записывает в uc[i].padding[511] значение i
193   Записывает в start значение gettime ()
194   Цикл — for (i = 0; i < N; ++i)
195     Вызывает unw_init_local (&cursor[i].c, &uc[i].uc)
196   Записывает в stop значение gettime ()
197   Записывает в delta значение (stop - start) / N
198   Если (delta < init_cold)
199     Записывает в init_cold значение delta
202 Записывает в get_warm значение 1e99
203 Цикл — for (j = 0; j < M; ++j)
205   Записывает в start значение gettime ()
206   Цикл — for (i = 0; i < N; ++i)
207     Вызывает unw_getcontext (&uc[0].uc)
208   Записывает в stop значение gettime ()
209   Записывает в delta значение (stop - start) / N
210   Если (delta < get_warm)
211     Записывает в get_warm значение delta
214 Записывает в init_warm значение 1e99
215 Цикл — for (j = 0; j < M; ++j)
217   Записывает в start значение gettime ()
218   Цикл — for (i = 0; i < N; ++i)
219     Вызывает unw_init_local (&cursor[0].c, &uc[0].uc)
220   Записывает в stop значение gettime ()
221   Записывает в delta значение (stop - start) / N
222   Если (delta < init_warm)
223     Записывает в init_warm значение delta
226 Вызывает printf ("unw_getcontext : cold avg=%9.3f nsec, warm avg=%9.3f nsec\n", 1e9 * get_cold, 1e9 * get_warm)
228 Вызывает printf ("unw_init_local : cold avg=%9.3f nsec, warm avg=%9.3f nsec\n", 1e9 * init_cold, 1e9 * init_warm)
```

<a id="sym-1608830"></a>

## main

Source/ThirdParty/Android/libunwind/libunwind/tests/Gperf-simple.c, строка 233 · function

```
int main(int argc,char ** argv)
```

AST · строки 233–264

```
235 Объявляет — struct rlimit rlim;
237 Записывает в rlim.rlim_cur значение RLIM_INFINITY
238 Записывает в rlim.rlim_max значение RLIM_INFINITY
239 Вызывает setrlimit (RLIMIT_STACK, &rlim)
241 Вызывает memset (big, 0xaa, sizeof (big))
243 Если (argc > 1)
245   Записывает в maxlevel значение atol (argv[1])
246   Если (argc > 2)
247     Записывает в iterations значение atol (argv[2])
250 Вызывает measure_init ()
252 Вызывает doit ("default         ")
254 Вызывает unw_set_caching_policy (unw_local_addr_space, UNW_CACHE_NONE)
255 Вызывает doit ("no cache        ")
257 Вызывает unw_set_caching_policy (unw_local_addr_space, UNW_CACHE_GLOBAL)
258 Вызывает doit ("global cache    ")
260 Вызывает unw_set_caching_policy (unw_local_addr_space, UNW_CACHE_PER_THREAD)
261 Вызывает doit ("per-thread cache")
263 Возвращает 0
```

<a id="sym-1608831"></a>

## gettime

Source/ThirdParty/Android/libunwind/libunwind/tests/Gperf-trace.c, строка 49 · function

```
double gettime(void)
```

AST · строки 49–55

```
51 Объявляет — struct timeval tv;
53 Вызывает gettimeofday (&tv, NULL)
54 Возвращает tv.tv_sec + 1e-6*tv.tv_usec
```

<a id="sym-1608832"></a>

## measure_unwind

Source/ThirdParty/Android/libunwind/libunwind/tests/Gperf-trace.c, строка 58 · function

```
int NOINLINE measure_unwind(int maxlevel,double * step)
```

AST · строки 58–74

```
60 Объявляет — double stop, start;
61 Объявляет — int level = 0;
62 Объявляет — void *buffer[128];
64 Записывает в start значение gettime ()
65 Записывает в level значение unw_backtrace(buffer, 128)
66 Записывает в stop значение gettime ()
68 Если (level <= maxlevel)
69   Вызывает panic ("Unwound only %d levels, expected at least %d levels\n", level, maxlevel)
72 Записывает в *step значение (stop - start) / (double) level
73 Возвращает 0
```

<a id="sym-1608833"></a>

## f1

Source/ThirdParty/Android/libunwind/libunwind/tests/Gperf-trace.c, строка 76 · prototype

```
int f1(int,int,double *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1608834"></a>

## g1

Source/ThirdParty/Android/libunwind/libunwind/tests/Gperf-trace.c, строка 79 · function

```
int NOINLINE g1(int level,int maxlevel,double * step)
```

AST · строки 79–86

```
81 Если (level == maxlevel)
82   Возвращает measure_unwind (maxlevel, step)
83 Иначе
85   Возвращает f1 (level + 1, maxlevel, step) + level
```

<a id="sym-1608835"></a>

## f1

Source/ThirdParty/Android/libunwind/libunwind/tests/Gperf-trace.c, строка 89 · function

```
int NOINLINE f1(int level,int maxlevel,double * step)
```

AST · строки 89–96

```
91 Если (level == maxlevel)
92   Возвращает measure_unwind (maxlevel, step)
93 Иначе
95   Возвращает g1 (level + 1, maxlevel, step) + level
```

<a id="sym-1608836"></a>

## doit

Source/ThirdParty/Android/libunwind/libunwind/tests/Gperf-trace.c, строка 99 · function

```
void doit(const char * label)
```

AST · строки 99–120

```
101 Объявляет — double step, min_step, first_step, sum_step;
102 Объявляет — int i;
104 Записывает в sum_step значение first_step = 0.0
105 Записывает в min_step значение 1e99
106 Цикл — for (i = 0; i < iterations; ++i)
108   Вызывает f1 (0, maxlevel, &step)
110   Обновляет sum_step операцией += с step
112   Если (step < min_step)
113     Записывает в min_step значение step
115   Если (i == 0)
116     Записывает в first_step значение step
118 Вызывает printf ("%s: unw_step : 1st=%9.3f min=%9.3f avg=%9.3f nsec\n", label, 1e9*first_step, 1e9*min_step, 1e9*sum_step/iterations)
```

<a id="sym-1608837"></a>

## sum

Source/ThirdParty/Android/libunwind/libunwind/tests/Gperf-trace.c, строка 123 · function

```
long sum(void * buf,size_t size)
```

AST · строки 123–132

```
125 Объявляет — long s = 0;
126 Объявляет — char *cp = buf;
127 Объявляет — size_t i;
129 Цикл — for (i = 0; i < size; i += 8)
130   Обновляет s операцией += с cp[i]
131 Возвращает s
```

<a id="sym-1608838"></a>

## measure_init

Source/ThirdParty/Android/libunwind/libunwind/tests/Gperf-trace.c, строка 135 · function

```
void measure_init(void)
```

AST · строки 135–216

```
137 Операция — # define N 100
138 Операция — # define M 10 /* must be at least 2 to get steady-state */
139 Объявляет — double stop, start, get_cold, get_warm, init_cold, init_warm, delta;
140 Объявляет — struct { unw_cursor_t c; char padding[1024]; /* should be > 2 * max. cacheline size */ } cursor[N];
146 Объявляет — struct { unw_context_t uc; char padding[1024]; /* should be > 2 * max. cacheline size */ } uc[N];
152 Объявляет — int i, j;
158 Записывает в get_cold значение 1e99
159 Цикл — for (j = 0; j < M; ++j)
161   Обновляет dummy операцией += с sum (big, sizeof (big))
162   Цикл — for (i = 0; i < N; ++i)
163     Записывает в uc[i].padding[511] значение i
164   Записывает в start значение gettime ()
165   Цикл — for (i = 0; i < N; ++i)
166     Вызывает unw_getcontext (&uc[i].uc)
167   Записывает в stop значение gettime ()
168   Записывает в delta значение (stop - start) / N
169   Если (delta < get_cold)
170     Записывает в get_cold значение delta
173 Записывает в init_cold значение 1e99
174 Цикл — for (j = 0; j < M; ++j)
176   Обновляет dummy операцией += с sum (big, sizeof (big))
177   Цикл — for (i = 0; i < N; ++i)
178     Записывает в uc[i].padding[511] значение i
179   Записывает в start значение gettime ()
180   Цикл — for (i = 0; i < N; ++i)
181     Вызывает unw_init_local (&cursor[i].c, &uc[i].uc)
182   Записывает в stop значение gettime ()
183   Записывает в delta значение (stop - start) / N
184   Если (delta < init_cold)
185     Записывает в init_cold значение delta
188 Записывает в get_warm значение 1e99
189 Цикл — for (j = 0; j < M; ++j)
191   Записывает в start значение gettime ()
192   Цикл — for (i = 0; i < N; ++i)
193     Вызывает unw_getcontext (&uc[0].uc)
194   Записывает в stop значение gettime ()
195   Записывает в delta значение (stop - start) / N
196   Если (delta < get_warm)
197     Записывает в get_warm значение delta
200 Записывает в init_warm значение 1e99
201 Цикл — for (j = 0; j < M; ++j)
203   Записывает в start значение gettime ()
204   Цикл — for (i = 0; i < N; ++i)
205     Вызывает unw_init_local (&cursor[0].c, &uc[0].uc)
206   Записывает в stop значение gettime ()
207   Записывает в delta значение (stop - start) / N
208   Если (delta < init_warm)
209     Записывает в init_warm значение delta
212 Вызывает printf ("unw_getcontext : cold avg=%9.3f nsec, warm avg=%9.3f nsec\n", 1e9 * get_cold, 1e9 * get_warm)
214 Вызывает printf ("unw_init_local : cold avg=%9.3f nsec, warm avg=%9.3f nsec\n", 1e9 * init_cold, 1e9 * init_warm)
```

<a id="sym-1608839"></a>

## main

Source/ThirdParty/Android/libunwind/libunwind/tests/Gperf-trace.c, строка 219 · function

```
int main(int argc,char ** argv)
```

AST · строки 219–250

```
221 Объявляет — struct rlimit rlim;
223 Записывает в rlim.rlim_cur значение RLIM_INFINITY
224 Записывает в rlim.rlim_max значение RLIM_INFINITY
225 Вызывает setrlimit (RLIMIT_STACK, &rlim)
227 Вызывает memset (big, 0xaa, sizeof (big))
229 Если (argc > 1)
231   Записывает в maxlevel значение atol (argv[1])
232   Если (argc > 2)
233     Записывает в iterations значение atol (argv[2])
236 Вызывает measure_init ()
238 Вызывает doit ("default         ")
240 Вызывает unw_set_caching_policy (unw_local_addr_space, UNW_CACHE_NONE)
241 Вызывает doit ("no cache        ")
243 Вызывает unw_set_caching_policy (unw_local_addr_space, UNW_CACHE_GLOBAL)
244 Вызывает doit ("global cache    ")
246 Вызывает unw_set_caching_policy (unw_local_addr_space, UNW_CACHE_PER_THREAD)
247 Вызывает doit ("per-thread cache")
249 Возвращает 0
```

<a id="sym-1608840"></a>

## backtrace

Source/ThirdParty/Android/libunwind/libunwind/tests/Gtest-bt.c, строка 34 · prototype

```
int backtrace(void **,int)
```

[Одноимённые определения макроса](macros.md#macro-2265)

<a id="sym-1608841"></a>

## do_backtrace

Source/ThirdParty/Android/libunwind/libunwind/tests/Gtest-bt.c, строка 59 · function

```
void do_backtrace(void)
```

AST · строки 59–128

```
61 Объявляет — unw_word_t ip, sp, off;
62 Объявляет — unw_proc_info_t pi;
63 Объявляет — int ret;
65 Если (verbose)
66   Вызывает printf ("\texplicit backtrace:\n")
68 Вызывает unw_getcontext (&uc)
69 Если (unw_init_local (&cursor, &uc) < 0)
70   Вызывает panic ("unw_init_local failed!\n")
72 Тело цикла — do
74   Вызывает unw_get_reg (&cursor, UNW_REG_IP, &ip)
75   Вызывает unw_get_reg (&cursor, UNW_REG_SP, &sp)
76   Записывает в buf[0] значение '\0'
77   Если (unw_get_proc_name (&cursor, name, sizeof (name), &off) == 0)
79     Если (off)
80       Вызывает snprintf (buf, sizeof (buf), "<%s+0x%lx>", name, (long) off)
81     Иначе
82       Вызывает snprintf (buf, sizeof (buf), "<%s>", name)
84   Если (verbose)
86     Вызывает printf ("%016lx %-32s (sp=%016lx)\n", (long) ip, buf, (long) sp)
88     Если (unw_get_proc_info (&cursor, &pi) == 0)
90       Вызывает printf ("\tproc=0x%lx-0x%lx\n\thandler=0x%lx lsda=0x%lx gp=0x%lx", (long) pi.start_ip, (long) pi.end_ip, (long) pi.handler, (long) pi.lsda, (long) pi.gp)
95     Ветка препроцессора — #if UNW_TARGET_IA64
97       Объявляет — unw_word_t bsp;
99       Вызывает unw_get_reg (&cursor, UNW_IA64_BSP, &bsp)
100       Вызывает printf (" bsp=%lx", bsp)
103     Вызывает printf ("\n")
106   Записывает в ret значение unw_step (&cursor)
107   Если (ret < 0)
109     Вызывает unw_get_reg (&cursor, UNW_REG_IP, &ip)
110     Вызывает printf ("FAILURE: unw_step() returned %d for ip=%lx\n", ret, (long) ip)
112     Операция — ++num_errors
72 Условие продолжения — (ret > 0)
118 Объявляет — void *buffer[20];
119 Объявляет — int i, n;
121 Если (verbose)
122   Вызывает printf ("\n\tvia backtrace():\n")
123 Записывает в n значение backtrace (buffer, 20)
124 Если (verbose)
125   Цикл — for (i = 0; i < n; ++i)
126     Вызывает printf ("[%d] ip=%p\n", i, buffer[i])
```

<a id="sym-1608842"></a>

## foo

Source/ThirdParty/Android/libunwind/libunwind/tests/Gtest-bt.c, строка 131 · function

```
void foo(long val UNUSED)
```

AST · строки 131–134

```
133 Вызывает do_backtrace ()
```

<a id="sym-1608843"></a>

## bar

Source/ThirdParty/Android/libunwind/libunwind/tests/Gtest-bt.c, строка 137 · function

```
void bar(long v)
```

AST · строки 137–165

```
139 Объявляет — extern long f (long);
140 Объявляет — int arr[v];
146 Вызывает foo (f (arr[0]) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + f (v)) )))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))) )))))))))))))))))))))))))))))))))))))))))))))))))))))))
```

<a id="sym-1608844"></a>

## sighandler

Source/ThirdParty/Android/libunwind/libunwind/tests/Gtest-bt.c, строка 168 · function

```
void sighandler(int signal,void * siginfo UNUSED,void * context)
```

AST с фрагментами · строки 168–207

```
170 Операция — ucontext_t *uc UNUSED
171 Объявляет — int sp;
173 Записывает в uc значение context
175 Если (verbose)
177   Вызывает printf ("sighandler: got signal %d, sp=%p", signal, &sp)
178   Ветка препроцессора — #if UNW_TARGET_IA64
179     Ветка препроцессора — # if defined(__linux__) || defined __sun
180       Вызывает printf (" @ %lx", uc->uc_mcontext.sc_ip)
181       Ветка препроцессора — # else
183         Объявляет — uint16_t reason;
184         Объявляет — uint64_t ip;
186         Вызывает __uc_get_reason (uc, &reason)
187         Вызывает __uc_get_ip (uc, &ip)
188         Вызывает printf (" @ %lx (reason=%d)", ip, reason)
191     Ветка препроцессора — #elif UNW_TARGET_X86
192       Ветка препроцессора — #if defined __linux__ || defined __sun
193         Вызывает printf (" @ %lx", (unsigned long) uc->uc_mcontext.gregs[REG_EIP])
194         Ветка препроцессора — #elif defined __FreeBSD__
195           Вызывает printf (" @ %lx", (unsigned long) uc->uc_mcontext.mc_eip)
197       Ветка препроцессора — #elif UNW_TARGET_X86_64
198         Ветка препроцессора — #if defined __linux__ || defined __sun
199           Вызывает printf (" @ %lx", (unsigned long) uc->uc_mcontext.gregs[REG_RIP])
200           Ветка препроцессора — #elif defined __FreeBSD__
201             Вызывает printf (" @ %lx", (unsigned long) uc->uc_mcontext.mc_rip)
204   Вызывает printf ("\n")
206 Вызывает do_backtrace()
```

<a id="sym-1608845"></a>

## main

Source/ThirdParty/Android/libunwind/libunwind/tests/Gtest-bt.c, строка 210 · function

```
int main(int argc,char ** argv UNUSED)
```

AST · строки 210–263

```
212 Объявляет — struct sigaction act;
213 Объявляет — stack_t stk;
215 Записывает в verbose значение (argc > 1)
217 Если (verbose)
218   Вызывает printf ("Normal backtrace:\n")
220 Вызывает bar (1)
222 Вызывает memset (&act, 0, sizeof (act))
223 Записывает в act.sa_handler значение (void (*)(int)) sighandler
224 Записывает в act.sa_flags значение SA_SIGINFO
225 Если (sigaction (SIGTERM, &act, NULL) < 0)
226   Вызывает panic ("sigaction: %s\n", strerror (errno))
228 Если (verbose)
229   Вызывает printf ("\nBacktrace across signal handler:\n")
230 Вызывает kill (getpid (), SIGTERM)
232 Если (verbose)
233   Вызывает printf ("\nBacktrace across signal handler on alternate stack:\n")
234 Записывает в stk.ss_sp значение malloc (SIG_STACK_SIZE)
235 Если (!stk.ss_sp)
236   Вызывает panic ("failed to allocate %u bytes\n", SIG_STACK_SIZE)
237 Записывает в stk.ss_size значение SIG_STACK_SIZE
238 Записывает в stk.ss_flags значение 0
239 Если (sigaltstack (&stk, NULL) < 0)
240   Вызывает panic ("sigaltstack: %s\n", strerror (errno))
242 Вызывает memset (&act, 0, sizeof (act))
243 Записывает в act.sa_handler значение (void (*)(int)) sighandler
244 Записывает в act.sa_flags значение SA_ONSTACK | SA_SIGINFO
245 Если (sigaction (SIGTERM, &act, NULL) < 0)
246   Вызывает panic ("sigaction: %s\n", strerror (errno))
247 Вызывает kill (getpid (), SIGTERM)
249 Если (num_errors > 0)
251   Вызывает fprintf (stderr, "FAILURE: detected %d errors\n", num_errors)
252   Вызывает exit (-1)
254 Если (verbose)
255   Вызывает printf ("SUCCESS.\n")
257 Вызывает signal (SIGTERM, SIG_DFL)
258 Записывает в stk.ss_flags значение SS_DISABLE
259 Вызывает sigaltstack (&stk, NULL)
260 Вызывает free (stk.ss_sp)
262 Возвращает 0
```

<a id="sym-1608846"></a>

## handler

Source/ThirdParty/Android/libunwind/libunwind/tests/Gtest-concurrent.c, строка 51 · function

```
void handler(int sig UNUSED)
```

AST · строки 51–70

```
53 Объявляет — unw_word_t ip;
54 Объявляет — unw_context_t uc;
55 Объявляет — unw_cursor_t c;
56 Объявляет — int ret;
58 Вызывает unw_getcontext (&uc)
59 Вызывает unw_init_local (&c, &uc)
60 Тело цикла — do
62   Вызывает unw_get_reg (&c, UNW_REG_IP, &ip)
63   Если (verbose)
64     Вызывает printf ("%lx: IP=%lx\n", (long) pthread_self (), (unsigned long) ip)
60 Условие продолжения — ((ret = unw_step (&c)) > 0)
68 Если (ret < 0)
69   Вызывает panic ("unw_step() returned %d\n", ret)
```

<a id="sym-1608847"></a>

## worker

Source/ThirdParty/Android/libunwind/libunwind/tests/Gtest-concurrent.c, строка 73 · function

```
void * worker(void * arg UNUSED)
```

AST · строки 73–81

```
75 Вызывает signal (SIGUSR1, handler)
77 Если (verbose)
78   Вызывает printf ("sending SIGUSR1\n")
79 Вызывает pthread_kill (pthread_self (), SIGUSR1)
80 Возвращает NULL
```

<a id="sym-1608848"></a>

## doit

Source/ThirdParty/Android/libunwind/libunwind/tests/Gtest-concurrent.c, строка 84 · function

```
void doit(void)
```

AST · строки 84–104

```
86 Объявляет — pthread_t th[NTHREADS];
87 Объявляет — pthread_attr_t attr;
88 Объявляет — int i;
90 Вызывает pthread_attr_init (&attr)
91 Вызывает pthread_attr_setstacksize (&attr, PTHREAD_STACK_MIN + 64*1024)
93 Цикл — for (i = 0; i < NTHREADS; ++i)
94   Если (pthread_create (th + i, &attr, worker, NULL))
96     Вызывает fprintf (stderr, "FAILURE: Failed to create %u threads " "(after %u threads)\n", NTHREADS, i)
99     Вызывает exit (-1)
102 Цикл — for (i = 0; i < NTHREADS; ++i)
103   Вызывает pthread_join (th[i], NULL)
```

<a id="sym-1608849"></a>

## main

Source/ThirdParty/Android/libunwind/libunwind/tests/Gtest-concurrent.c, строка 107 · function

```
int main(int argc,char ** argv UNUSED)
```

AST · строки 107–136

```
109 Если (argc > 1)
110   Записывает в verbose значение 1
112 Если (verbose)
113   Вызывает printf ("Caching: none\n")
114 Вызывает unw_set_caching_policy (unw_local_addr_space, UNW_CACHE_NONE)
115 Вызывает doit ()
117 Если (verbose)
118   Вызывает printf ("Caching: global\n")
119 Вызывает unw_set_caching_policy (unw_local_addr_space, UNW_CACHE_GLOBAL)
120 Вызывает doit ()
122 Если (verbose)
123   Вызывает printf ("Caching: per-thread\n")
124 Вызывает unw_set_caching_policy (unw_local_addr_space, UNW_CACHE_PER_THREAD)
125 Вызывает doit ()
127 Если (nerrors)
129   Вызывает fprintf (stderr, "FAILURE: detected %d errors\n", nerrors)
130   Вызывает exit (-1)
133 Если (verbose)
134   Вызывает printf ("SUCCESS\n")
135 Возвращает 0
```

<a id="sym-1608850"></a>

## b

Source/ThirdParty/Android/libunwind/libunwind/tests/Gtest-exc.c, строка 51 · prototype

```
void b(int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1608851"></a>

## raise_exception

Source/ThirdParty/Android/libunwind/libunwind/tests/Gtest-exc.c, строка 54 · function

```
void raise_exception(void)
```

AST · строки 54–91

```
56 Объявляет — unw_cursor_t cursor;
57 Объявляет — unw_context_t uc;
58 Объявляет — int i;
59 Объявляет — unw_word_t ip;
60 Объявляет — unw_word_t sp;
62 Вызывает unw_getcontext (&uc)
63 Если (unw_init_local (&cursor, &uc) < 0)
65   Вызывает panic ("unw_init_local() failed!\n")
66   Завершает вызов без значения
69 Если (verbose)
71   Вызывает printf ("raise_exception(): sp=%p\n", (void*) &sp)
72   Вызывает unw_get_reg (&cursor, UNW_REG_IP, &ip)
73   Вызывает unw_get_reg (&cursor, UNW_REG_SP, &sp)
74   Вызывает printf ("\t #%-3d ip=%p sp=%p\n", 0, (void*) ip, (void*) sp)
78 Цикл — for (i = 0; i < depth + 2; ++i)
79   Если (unw_step (&cursor) < 0)
81     Вызывает panic ("unw_step() failed!\n")
82     Завершает вызов без значения
84   Иначе
84     Если (verbose)
86       Вызывает unw_get_reg (&cursor, UNW_REG_IP, &ip)
87       Вызывает unw_get_reg (&cursor, UNW_REG_SP, &sp)
88       Вызывает printf ("\t #%-3d ip=%p sp=%p\n", i + 1, (void*) ip, (void*) sp)
90 Вызывает unw_resume (&cursor)
```

<a id="sym-1608852"></a>

## get_bsp

Source/ThirdParty/Android/libunwind/libunwind/tests/Gtest-exc.c, строка 94 · function

```
uintptr_t get_bsp(void)
```

AST · строки 94–105

```
96 Ветка препроцессора — #if UNW_TARGET_IA64
97   Ветка препроцессора — # ifdef __INTEL_COMPILER
98     Возвращает __getReg (_IA64_REG_AR_BSP)
99     Ветка препроцессора — # else
100       Возвращает (uintptr_t) __builtin_ia64_bsp ()
102   Ветка препроцессора — #else
103     Возвращает 0
```

<a id="sym-1608853"></a>

## a

Source/ThirdParty/Android/libunwind/libunwind/tests/Gtest-exc.c, строка 108 · function

```
int NOINLINE a(int n)
```

AST · строки 108–137

```
110 Объявляет — long stack;
111 Объявляет — int result = 99;
113 Если (verbose)
114   Вызывает printf ("a(n=%d): sp=%p bsp=0x%lx\n", n, &stack, (unsigned long) get_bsp ())
117 Если (n > 0)
118   Вызывает a (n - 1)
119 Иначе
120   Вызывает b (16)
122 Если (verbose)
124   Вызывает printf ("exception handler: here we go (sp=%p, bsp=0x%lx)...\n", &stack, (unsigned long) get_bsp ())
129   Вызывает getpid ()
131 Если (n == depth)
133   Записывает в result значение 0
134   Записывает в got_here значение 1
136 Возвращает result
```

<a id="sym-1608854"></a>

## b

Source/ThirdParty/Android/libunwind/libunwind/tests/Gtest-exc.c, строка 140 · function

```
void NOINLINE b(int n)
```

AST · строки 140–149

```
142 Если ((n & 1) == 0)
144   Если (verbose)
145     Вызывает printf ("b(n=%d) calling raise_exception()\n", n)
146   Вызывает raise_exception ()
148 Вызывает panic ("FAILURE: b() returned from raise_exception()!!\n")
```

<a id="sym-1608855"></a>

## main

Source/ThirdParty/Android/libunwind/libunwind/tests/Gtest-exc.c, строка 152 · function

```
int main(int argc,char ** argv)
```

AST · строки 152–180

```
154 Объявляет — int result;
156 Если (argc > 1)
158   Операция — ++verbose
159   Записывает в depth значение atol (argv[1])
160   Если (depth < 1)
162     Вызывает fprintf (stderr, "Usage: %s depth\n" "  depth must be >= 1\n", argv[0])
164     Вызывает exit (-1)
168 Записывает в result значение a (depth)
169 Если (result != 0 || !got_here || nerrors > 0)
171   Вызывает fprintf (stderr, "FAILURE: test failed: result=%d got_here=%d nerrors=%d\n", result, got_here, nerrors)
174   Вызывает exit (-1)
177 Если (verbose)
178   Вызывает printf ("SUCCESS!\n")
179 Возвращает 0
```

<a id="sym-1608856"></a>

## Test_Class::Test_Class

Source/ThirdParty/Android/libunwind/libunwind/tests/Gtest-init.cxx, строка 43 · prototype

```
Test_Class::Test_Class(void)
```

[Разбор связанной реализации](symbols-1609.md#sym-1608860)

<a id="sym-1608857"></a>

## do_backtrace

Source/ThirdParty/Android/libunwind/libunwind/tests/Gtest-init.cxx, строка 49 · function

```
void do_backtrace(void)
```

AST · строки 49–77

```
51 Объявляет — char name[128], off[32];
52 Объявляет — unw_word_t ip, offset;
53 Объявляет — unw_cursor_t cursor;
54 Объявляет — unw_context_t uc;
55 Объявляет — int ret, count = 0;
57 Вызывает unw_getcontext (&uc)
58 Вызывает unw_init_local (&cursor, &uc)
60 Тело цикла — do
62   Вызывает unw_get_reg (&cursor, UNW_REG_IP, &ip)
63   Записывает в name[0] значение '\0'
64   Записывает в off[0] значение '\0'
65   Если (unw_get_proc_name (&cursor, name, sizeof (name), &offset) == 0 && offset > 0)
67     Вызывает snprintf (off, sizeof (off), "+0x%lx", (long) offset)
68   Если (verbose)
69     Вызывает printf ("  [%lx] <%s%s>\n", (long) ip, name, off)
70   Если (++count > 32)
71     Вызывает panic ("FAILURE: didn't reach beginning of unwind-chain\n")
60 Условие продолжения — ((ret = unw_step (&cursor)) > 0)
75 Если (ret < 0)
76   Вызывает panic ("FAILURE: unw_step() returned %d\n", ret)
```

<a id="sym-1608858"></a>

## b

Source/ThirdParty/Android/libunwind/libunwind/tests/Gtest-init.cxx, строка 80 · function

```
void b(void)
```

Передаёт управление do_backtrace без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 80–83

```
82 Вызывает do_backtrace()
```

<a id="sym-1608859"></a>

## a

Source/ThirdParty/Android/libunwind/libunwind/tests/Gtest-init.cxx, строка 86 · function

```
void a(void)
```

AST · строки 86–93

```
88 Если (verbose)
89   Вызывает printf ("do_backtrace() from atexit()-handler:\n")
90 Вызывает b()
91 Если (errors)
92   Вызывает abort ()
```

<a id="sym-1608860"></a>

## Test_Class::Test_Class

Source/ThirdParty/Android/libunwind/libunwind/tests/Gtest-init.cxx, строка 95 · function

```
Test_Class::Test_Class(void)
```

AST · строки 95–100

```
97 Если (verbose)
98   Вызывает printf ("do_backtrace() from constructor:\n")
99 Вызывает b()
```

<a id="sym-1608861"></a>

## main

Source/ThirdParty/Android/libunwind/libunwind/tests/Gtest-init.cxx, строка 103 · function

```
int main(int argc,char ** argv UNUSED)
```

AST · строки 103–107

```
105 Записывает в verbose значение argc > 1
106 Возвращает atexit (a)
```

<a id="sym-1608862"></a>

## malloc

Source/ThirdParty/Android/libunwind/libunwind/tests/Gtest-nomalloc.c, строка 38 · function

```
void * malloc(size_t s)
```

AST · строки 38–51

```
40 Объявляет — static void * (*func)();
42 Если (!func)
43   Записывает в func значение (void *(*)()) dlsym(RTLD_NEXT, "malloc")
45 Если (in_unwind)
46   Операция — num_errors++
47   Возвращает NULL
48 Иначе
49   Возвращает func(s)
```

<a id="sym-1608863"></a>

## do_backtrace

Source/ThirdParty/Android/libunwind/libunwind/tests/Gtest-nomalloc.c, строка 54 · function

```
void do_backtrace(void)
```

AST · строки 54–79

```
56 Объявляет — unw_word_t ip, sp;
57 Объявляет — unw_cursor_t cursor;
58 Объявляет — unw_context_t uc;
59 Объявляет — int ret;
61 Записывает в in_unwind значение 1
62 Вызывает unw_getcontext (&uc)
63 Если (unw_init_local (&cursor, &uc) < 0)
64   Вызывает panic ("unw_init_local failed!\n")
66 Тело цикла — do
68   Вызывает unw_get_reg (&cursor, UNW_REG_IP, &ip)
69   Вызывает unw_get_reg (&cursor, UNW_REG_SP, &sp)
71   Записывает в ret значение unw_step (&cursor)
72   Если (ret < 0)
74     Операция — ++num_errors
66 Условие продолжения — (ret > 0)
78 Записывает в in_unwind значение 0
```

<a id="sym-1608864"></a>

## foo3

Source/ThirdParty/Android/libunwind/libunwind/tests/Gtest-nomalloc.c, строка 82 · function

```
void foo3(void)
```

AST · строки 82–85

```
84 Вызывает do_backtrace ()
```

<a id="sym-1608865"></a>

## foo2

Source/ThirdParty/Android/libunwind/libunwind/tests/Gtest-nomalloc.c, строка 88 · function

```
void foo2(void)
```

AST · строки 88–91

```
90 Вызывает foo3 ()
```

<a id="sym-1608866"></a>

## foo1

Source/ThirdParty/Android/libunwind/libunwind/tests/Gtest-nomalloc.c, строка 94 · function

```
void foo1(void)
```

AST · строки 94–97

```
96 Вызывает foo2 ()
```

<a id="sym-1608867"></a>

## main

Source/ThirdParty/Android/libunwind/libunwind/tests/Gtest-nomalloc.c, строка 100 · function

```
int main(void)
```

AST · строки 100–110

```
102 Вызывает foo1()
104 Если (num_errors > 0)
106   Вызывает fprintf (stderr, "FAILURE: detected %d errors\n", num_errors)
107   Вызывает exit (-1)
109 Возвращает 0
```

<a id="sym-1608868"></a>

## get_bsp

Source/ThirdParty/Android/libunwind/libunwind/tests/Gtest-resume-sig.c, строка 53 · function

```
uintptr_t get_bsp(void)
```

AST · строки 53–64

```
55 Ветка препроцессора — #if UNW_TARGET_IA64
56   Ветка препроцессора — # ifdef __INTEL_COMPILER
57     Возвращает __getReg (_IA64_REG_AR_BSP)
58     Ветка препроцессора — # else
59       Возвращает (uintptr_t) __builtin_ia64_bsp ()
61   Ветка препроцессора — #else
62     Возвращает 0
```

<a id="sym-1608869"></a>

## handler

Source/ThirdParty/Android/libunwind/libunwind/tests/Gtest-resume-sig.c, строка 68 · function

```
void handler(int sig,siginfo_t * si UNUSED,void * ucontext UNUSED)
```

AST · строки 68–146

```
76 Объявляет — unw_word_t ip;
77 Объявляет — sigset_t mask;
78 Объявляет — unw_context_t uc;
79 Объявляет — unw_cursor_t c;
80 Объявляет — char foo;
81 Объявляет — int ret;
89 Вызывает memset(&uc, 0x0, sizeof(uc))
91 Ветка препроцессора — #if UNW_TARGET_IA64
92   Если (verbose)
93     Вызывает printf ("bsp = %llx\n", (unsigned long long) get_bsp ())
96 Если (verbose)
97   Вызывает printf ("got signal %d\n", sig)
99 Если (sig == SIGUSR1)
101   Операция — ++got_usr1
102   Записывает в sigusr1_sp значение &foo
104   Вызывает sigemptyset (&mask)
105   Вызывает sigaddset (&mask, SIGUSR2)
106   Вызывает sigprocmask (SIG_BLOCK, &mask, NULL)
107   Вызывает kill (getpid (), SIGUSR2)
109   Вызывает signal (SIGUSR1, SIG_IGN)
111   Если ((ret = unw_getcontext (&uc)) < 0)
112     Вызывает panic ("unw_getcontext() failed: ret=%d\n", ret)
113   Если ((ret = unw_init_local (&c, &uc)) < 0)
114     Вызывает panic ("unw_init_local() failed: ret=%d\n", ret)
116   Если ((ret = unw_step (&c)) < 0)
117     Вызывает panic ("unw_step(1) failed: ret=%d\n", ret)
119   Если ((ret = unw_step (&c)) < 0)
120     Вызывает panic ("unw_step(2) failed: ret=%d\n", ret)
122   Ветка препроцессора — #if defined(UNW_TARGET_TILEGX)
123     Если ((ret = unw_step (&c)) < 0)
124       Вызывает panic ("unw_step(2) failed: ret=%d\n", ret)
127   Если ((ret = unw_get_reg (&c, UNW_REG_IP, &ip)) < 0)
128     Вызывает panic ("unw_get_reg(IP) failed: ret=%d\n", ret)
129   Если (verbose)
130     Вызывает printf ("resuming at 0x%lx, with SIGUSR2 pending\n", (unsigned long) ip)
132   Вызывает unw_resume (&c)
134 Иначе
134   Если (sig == SIGUSR2)
136     Операция — ++got_usr2
137     Если (got_usr1)
139       Если (verbose)
140         Вызывает printf ("OK: stack still at %p\n", &foo)
142     Вызывает signal (SIGUSR2, SIG_IGN)
144   Иначе
145     Вызывает panic ("Got unexpected signal %d\n", sig)
```

<a id="sym-1608870"></a>

## main

Source/ThirdParty/Android/libunwind/libunwind/tests/Gtest-resume-sig.c, строка 149 · function

```
int main(int argc,char ** argv UNUSED)
```

AST · строки 149–200

```
151 Объявляет — struct sigaction sa;
152 Объявляет — float d = 1.0;
153 Объявляет — int n = 0;
155 Если (argc > 1)
156   Записывает в verbose значение 1
158 Вызывает memset (&sa, 0, sizeof(sa))
159 Ветка препроцессора — #ifdef TEST_WITH_SIGINFO
160   Записывает в sa.sa_sigaction значение handler
161   Записывает в sa.sa_flags значение SA_SIGINFO
162   Ветка препроцессора — #else
163     Записывает в sa.sa_handler значение handler
166 Если (sigaction (SIGUSR1, &sa, NULL) != 0 || sigaction (SIGUSR2, &sa, NULL) != 0)
169   Вызывает fprintf (stderr, "sigaction() failed: %s\n", strerror (errno))
170   Возвращает -1
176 Цикл с условием — while (d > 0.0)
178   Обновляет d операцией /= с 2.0
179   Операция — ++n
181 Если (n > 9999)
182   Возвращает -1
184 Если (verbose)
185   Вызывает printf ("sending SIGUSR1\n")
186 Вызывает kill (getpid (), SIGUSR1)
188 Если (!got_usr2)
189   Вызывает panic ("failed to get SIGUSR2\n")
191 Если (nerrors)
193   Вызывает fprintf (stderr, "FAILURE: detected %d errors\n", nerrors)
194   Вызывает exit (-1)
197 Если (verbose)
198   Вызывает printf ("SUCCESS\n")
199 Возвращает 0
```

<a id="sym-1608871"></a>

## backtrace

Source/ThirdParty/Android/libunwind/libunwind/tests/Gtest-trace.c, строка 33 · prototype

```
int backtrace(void **,int)
```

[Одноимённые определения макроса](macros.md#macro-2265)

<a id="sym-1608872"></a>

## do_backtrace

Source/ThirdParty/Android/libunwind/libunwind/tests/Gtest-trace.c, строка 59 · function

```
void do_backtrace(void)
```

AST · строки 59–140

```
61 Объявляет — unw_word_t ip;
62 Объявляет — int ret = -UNW_ENOINFO;
63 Объявляет — int depth = 0;
64 Объявляет — int i, n, m;
66 Если (verbose)
67   Вызывает printf ("\tnormal trace:\n")
69 Вызывает unw_getcontext (&uc)
70 Если (unw_init_local (&cursor, &uc) < 0)
71   Вызывает panic ("unw_init_local failed!\n")
73 Тело цикла — do
75   Вызывает unw_get_reg (&cursor, UNW_REG_IP, &ip)
76   Записывает в addresses[0][depth] значение (void *) ip
73 Условие продолжения — ((ret = unw_step (&cursor)) > 0 && ++depth < 128)
80 Если (ret < 0)
82   Вызывает unw_get_reg (&cursor, UNW_REG_IP, &ip)
83   Вызывает printf ("FAILURE: unw_step() returned %d for ip=%lx\n", ret, (long) ip)
84   Операция — ++num_errors
87 Если (verbose)
88   Цикл — for (i = 0; i < depth; ++i)
89     Вызывает printf ("\t #%-3d ip=%p\n", i, addresses[0][i])
91 Если (verbose)
92   Вызывает printf ("\n\tvia backtrace():\n")
94 Записывает в n значение backtrace (addresses[1], 128)
96 Если (verbose)
97   Цикл — for (i = 0; i < n; ++i)
98     Вызывает printf ("\t #%-3d ip=%p\n", i, addresses[1][i])
100 Если (verbose)
101   Вызывает printf ("\n\tvia unw_backtrace():\n")
103 Записывает в m значение unw_backtrace (addresses[2], 128)
105 Если (verbose)
106   Цикл — for (i = 0; i < m; ++i)
107     Вызывает printf ("\t #%-3d ip=%p\n", i, addresses[2][i])
109 Если (m != depth+1)
111   Вызывает printf ("FAILURE: unw_step() loop and unw_backtrace() depths differ: %d vs. %d\n", depth, m)
112   Операция — ++num_errors
115 Если (n != depth+1)
117   Вызывает printf ("FAILURE: unw_step() loop and backtrace() depths differ: %d vs. %d\n", depth, n)
118   Операция — ++num_errors
121 Если (n == m)
122   Цикл — for (i = 1; i < n; ++i) /* Allow one in difference in comparison, trace returns adjusted addresses. */
124     Если (labs((unw_word_t) addresses[1][i] - (unw_word_t) addresses[2][i]) > 1)
126       Вызывает printf ("FAILURE: backtrace() and unw_backtrace() addresses differ at %d: %p vs. %p\n", i, addresses[1][i], addresses[2][i])
128       Операция — ++num_errors
131 Если (n == depth+1)
132   Цикл — for (i = 1; i < depth; ++i) /* Allow one in difference in comparison, trace returns adjusted addresses. */
134     Если (labs((unw_word_t) addresses[0][i] - (unw_word_t) addresses[1][i]) > 1)
136       Вызывает printf ("FAILURE: unw_step() loop and backtrace() addresses differ at %d: %p vs. %p\n", i, addresses[0][i], addresses[1][i])
138       Операция — ++num_errors
```

<a id="sym-1608873"></a>

## foo

Source/ThirdParty/Android/libunwind/libunwind/tests/Gtest-trace.c, строка 143 · function

```
void foo(long val UNUSED)
```

AST · строки 143–146

```
145 Вызывает do_backtrace ()
```

<a id="sym-1608874"></a>

## bar

Source/ThirdParty/Android/libunwind/libunwind/tests/Gtest-trace.c, строка 149 · function

```
void bar(long v)
```

AST · строки 149–177

```
151 Объявляет — extern long f (long);
152 Объявляет — int arr[v];
158 Вызывает foo (f (arr[0]) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + (f (v) + f (v)) )))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))) )))))))))))))))))))))))))))))))))))))))))))))))))))))))
```

<a id="sym-1608875"></a>

## sighandler

Source/ThirdParty/Android/libunwind/libunwind/tests/Gtest-trace.c, строка 180 · function

```
void sighandler(int signal,void * siginfo UNUSED,void * context)
```

AST с фрагментами · строки 180–225

```
182 Операция — ucontext_t *uc UNUSED
183 Объявляет — int sp;
185 Записывает в uc значение context
187 Если (verbose)
189   Вызывает printf ("sighandler: got signal %d, sp=%p", signal, &sp)
190   Ветка препроцессора — #if UNW_TARGET_IA64
191     Ветка препроцессора — # if defined(__linux__)
192       Вызывает printf (" @ %lx", uc->uc_mcontext.sc_ip)
193       Ветка препроцессора — # else
195         Объявляет — uint16_t reason;
196         Объявляет — uint64_t ip;
198         Вызывает __uc_get_reason (uc, &reason)
199         Вызывает __uc_get_ip (uc, &ip)
200         Вызывает printf (" @ %lx (reason=%d)", ip, reason)
203     Ветка препроцессора — #elif UNW_TARGET_X86
204       Ветка препроцессора — #if defined __linux__
205         Вызывает printf (" @ %lx", (unsigned long) uc->uc_mcontext.gregs[REG_EIP])
206         Ветка препроцессора — #elif defined __FreeBSD__
207           Вызывает printf (" @ %lx", (unsigned long) uc->uc_mcontext.mc_eip)
209       Ветка препроцессора — #elif UNW_TARGET_X86_64
210         Ветка препроцессора — #if defined __linux__ || defined __sun
211           Вызывает printf (" @ %lx", (unsigned long) uc->uc_mcontext.gregs[REG_RIP])
212           Ветка препроцессора — #elif defined __FreeBSD__
213             Вызывает printf (" @ %lx", (unsigned long) uc->uc_mcontext.mc_rip)
215         Ветка препроцессора — #elif defined UNW_TARGET_ARM
216           Ветка препроцессора — #if defined __linux__
217             Вызывает printf (" @ %lx", (unsigned long) uc->uc_mcontext.arm_pc)
218             Ветка препроцессора — #elif defined __FreeBSD__
219               Вызывает printf (" @ %lx", (unsigned long) uc->uc_mcontext.__gregs[_REG_PC])
222   Вызывает printf ("\n")
224 Вызывает do_backtrace()
```

<a id="sym-1608876"></a>

## main

Source/ThirdParty/Android/libunwind/libunwind/tests/Gtest-trace.c, строка 228 · function

```
int main(int argc,char ** argv UNUSED)
```

AST · строки 228–282

```
230 Объявляет — struct sigaction act;
231 Объявляет — stack_t stk;
233 Записывает в verbose значение (argc > 1)
235 Если (verbose)
236   Вызывает printf ("Normal backtrace:\n")
238 Вызывает bar (1)
240 Вызывает memset (&act, 0, sizeof (act))
241 Записывает в act.sa_handler значение (void (*)(int)) sighandler
242 Записывает в act.sa_flags значение SA_SIGINFO
243 Если (sigaction (SIGTERM, &act, NULL) < 0)
244   Вызывает panic ("sigaction: %s\n", strerror (errno))
246 Если (verbose)
247   Вызывает printf ("\nBacktrace across signal handler:\n")
248 Вызывает kill (getpid (), SIGTERM)
250 Если (verbose)
251   Вызывает printf ("\nBacktrace across signal handler on alternate stack:\n")
252 Записывает в stk.ss_sp значение malloc (SIG_STACK_SIZE)
253 Если (!stk.ss_sp)
254   Вызывает panic ("failed to allocate %u bytes\n", SIG_STACK_SIZE)
255 Записывает в stk.ss_size значение SIG_STACK_SIZE
256 Записывает в stk.ss_flags значение 0
257 Если (sigaltstack (&stk, NULL) < 0)
258   Вызывает panic ("sigaltstack: %s\n", strerror (errno))
260 Вызывает memset (&act, 0, sizeof (act))
261 Записывает в act.sa_handler значение (void (*)(int)) sighandler
262 Записывает в act.sa_flags значение SA_ONSTACK | SA_SIGINFO
263 Если (sigaction (SIGTERM, &act, NULL) < 0)
264   Вызывает panic ("sigaction: %s\n", strerror (errno))
265 Вызывает kill (getpid (), SIGTERM)
267 Если (num_errors > 0)
269   Вызывает fprintf (stderr, "FAILURE: detected %d errors\n", num_errors)
270   Вызывает exit (-1)
273 Если (verbose)
274   Вызывает printf ("SUCCESS.\n")
276 Вызывает signal (SIGTERM, SIG_DFL)
277 Записывает в stk.ss_flags значение SS_DISABLE
278 Вызывает sigaltstack (&stk, NULL)
279 Вызывает free (stk.ss_sp)
281 Возвращает 0
```

<a id="sym-1608877"></a>

## DW_CFA_expression_testcase

Source/ThirdParty/Android/libunwind/libunwind/tests/Gx64-test-dwarf-expressions.c, строка 15 · prototype

```
int64_t DW_CFA_expression_testcase(int64_t regnum,int64_t height)
```

Комментарий исходника

```
Assembly routine which sets up the stack for the test then calls another one
which clobbers the stack, and which in turn calls recover_register below
```

<a id="sym-1608878"></a>

## recover_register

Source/ThirdParty/Android/libunwind/libunwind/tests/Gx64-test-dwarf-expressions.c, строка 20 · function

```
int64_t recover_register(int64_t regnum,int64_t height)
```

AST · строки 20–46

```
23 Объявляет — int rc, i;
24 Объявляет — unw_cursor_t cursor;
25 Объявляет — unw_context_t context;
26 Вызывает unw_getcontext(&context)
27 Вызывает unw_init_local(&cursor, &context)
29 Цикл — for (i = 0; i < height; ++i)
31   Записывает в rc значение unw_step(&cursor)
32   Если (rc < 0)
33     Вызывает panic("%s: unw_step failed on step %d with return code %d", __FUNCTION__, i, rc)
34   Иначе
34     Если (rc == 0)
35       Вызывает panic("%s: unw_step failed to reach the end of the stack", __FUNCTION__)
36   Объявляет — unw_word_t pc;
37   Записывает в rc значение unw_get_reg(&cursor, UNW_REG_IP, &pc)
38   Если (rc < 0 || pc == 0)
39     Вызывает panic("%s: unw_get_reg failed to locate the program counter", __FUNCTION__)
42 Объявляет — uint64_t value;
43 Если ((rc = unw_get_reg(&cursor, (unw_regnum_t) regnum, &value)) != 0)
44   Вызывает panic("%s: unw_get_reg failed to retrieve register %lu", __FUNCTION__, regnum)
45 Возвращает value
```

<a id="sym-1608879"></a>

## main

Source/ThirdParty/Android/libunwind/libunwind/tests/Gx64-test-dwarf-expressions.c, строка 49 · function

```
int main(int argc,char ** argv)
```

AST · строки 49–68

```
51 Если (argc > 1)
52   Записывает в verbose значение 1
54 Если (DW_CFA_expression_testcase(12, 1) != 0)
55   Вызывает panic("r12 should be clobbered at height 1 (DW_CFA_expression_inner)")
56 Если (DW_CFA_expression_testcase(12, 2) != 111222333)
57   Вызывает panic("r12 should be restored at height 2 (DW_CFA_expression_testcase)")
59 Если (nerrors > 0)
61   Вызывает fprintf (stderr, "FAILURE: detected %d errors\n", nerrors)
62   Вызывает exit (-1)
65 Если (verbose)
66   Вызывает printf ("SUCCESS.\n")
67 Возвращает 0
```

<a id="sym-1608880"></a>

## foo_0

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 47 · function

```
void foo_0(void)
```

AST · строки 47–54

```
49 Объявляет — void *buf[20];
50 Объявляет — int n;
52 Если ((n = unw_backtrace (buf, 20)) < 3)
53   Вызывает abort ()
```

<a id="sym-1608881"></a>

## foo_1

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 57 · function

```
void foo_1(void)
```

AST · строки 57–64

```
59 Объявляет — void *buf[20];
60 Объявляет — int n;
62 Если ((n = unw_backtrace (buf, 20)) < 3)
63   Вызывает abort ()
```

<a id="sym-1608882"></a>

## foo_2

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 67 · function

```
void foo_2(void)
```

AST · строки 67–74

```
69 Объявляет — void *buf[20];
70 Объявляет — int n;
72 Если ((n = unw_backtrace (buf, 20)) < 3)
73   Вызывает abort ()
```

<a id="sym-1608883"></a>

## foo_3

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 77 · function

```
void foo_3(void)
```

AST · строки 77–84

```
79 Объявляет — void *buf[20];
80 Объявляет — int n;
82 Если ((n = unw_backtrace (buf, 20)) < 3)
83   Вызывает abort ()
```

<a id="sym-1608884"></a>

## foo_4

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 87 · function

```
void foo_4(void)
```

AST · строки 87–94

```
89 Объявляет — void *buf[20];
90 Объявляет — int n;
92 Если ((n = unw_backtrace (buf, 20)) < 3)
93   Вызывает abort ()
```

<a id="sym-1608885"></a>

## foo_5

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 97 · function

```
void foo_5(void)
```

AST · строки 97–104

```
99 Объявляет — void *buf[20];
100 Объявляет — int n;
102 Если ((n = unw_backtrace (buf, 20)) < 3)
103   Вызывает abort ()
```

<a id="sym-1608886"></a>

## foo_6

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 107 · function

```
void foo_6(void)
```

AST · строки 107–114

```
109 Объявляет — void *buf[20];
110 Объявляет — int n;
112 Если ((n = unw_backtrace (buf, 20)) < 3)
113   Вызывает abort ()
```

<a id="sym-1608887"></a>

## foo_7

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 117 · function

```
void foo_7(void)
```

AST · строки 117–124

```
119 Объявляет — void *buf[20];
120 Объявляет — int n;
122 Если ((n = unw_backtrace (buf, 20)) < 3)
123   Вызывает abort ()
```

<a id="sym-1608888"></a>

## foo_8

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 127 · function

```
void foo_8(void)
```

AST · строки 127–134

```
129 Объявляет — void *buf[20];
130 Объявляет — int n;
132 Если ((n = unw_backtrace (buf, 20)) < 3)
133   Вызывает abort ()
```

<a id="sym-1608889"></a>

## foo_9

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 137 · function

```
void foo_9(void)
```

AST · строки 137–144

```
139 Объявляет — void *buf[20];
140 Объявляет — int n;
142 Если ((n = unw_backtrace (buf, 20)) < 3)
143   Вызывает abort ()
```

<a id="sym-1608890"></a>

## foo_10

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 147 · function

```
void foo_10(void)
```

AST · строки 147–154

```
149 Объявляет — void *buf[20];
150 Объявляет — int n;
152 Если ((n = unw_backtrace (buf, 20)) < 3)
153   Вызывает abort ()
```

<a id="sym-1608891"></a>

## foo_11

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 157 · function

```
void foo_11(void)
```

AST · строки 157–164

```
159 Объявляет — void *buf[20];
160 Объявляет — int n;
162 Если ((n = unw_backtrace (buf, 20)) < 3)
163   Вызывает abort ()
```

<a id="sym-1608892"></a>

## foo_12

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 167 · function

```
void foo_12(void)
```

AST · строки 167–174

```
169 Объявляет — void *buf[20];
170 Объявляет — int n;
172 Если ((n = unw_backtrace (buf, 20)) < 3)
173   Вызывает abort ()
```

<a id="sym-1608893"></a>

## foo_13

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 177 · function

```
void foo_13(void)
```

AST · строки 177–184

```
179 Объявляет — void *buf[20];
180 Объявляет — int n;
182 Если ((n = unw_backtrace (buf, 20)) < 3)
183   Вызывает abort ()
```

<a id="sym-1608894"></a>

## foo_14

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 187 · function

```
void foo_14(void)
```

AST · строки 187–194

```
189 Объявляет — void *buf[20];
190 Объявляет — int n;
192 Если ((n = unw_backtrace (buf, 20)) < 3)
193   Вызывает abort ()
```

<a id="sym-1608895"></a>

## foo_15

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 197 · function

```
void foo_15(void)
```

AST · строки 197–204

```
199 Объявляет — void *buf[20];
200 Объявляет — int n;
202 Если ((n = unw_backtrace (buf, 20)) < 3)
203   Вызывает abort ()
```

<a id="sym-1608896"></a>

## foo_16

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 207 · function

```
void foo_16(void)
```

AST · строки 207–214

```
209 Объявляет — void *buf[20];
210 Объявляет — int n;
212 Если ((n = unw_backtrace (buf, 20)) < 3)
213   Вызывает abort ()
```

<a id="sym-1608897"></a>

## foo_17

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 217 · function

```
void foo_17(void)
```

AST · строки 217–224

```
219 Объявляет — void *buf[20];
220 Объявляет — int n;
222 Если ((n = unw_backtrace (buf, 20)) < 3)
223   Вызывает abort ()
```

<a id="sym-1608898"></a>

## foo_18

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 227 · function

```
void foo_18(void)
```

AST · строки 227–234

```
229 Объявляет — void *buf[20];
230 Объявляет — int n;
232 Если ((n = unw_backtrace (buf, 20)) < 3)
233   Вызывает abort ()
```

<a id="sym-1608899"></a>

## foo_19

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 237 · function

```
void foo_19(void)
```

AST · строки 237–244

```
239 Объявляет — void *buf[20];
240 Объявляет — int n;
242 Если ((n = unw_backtrace (buf, 20)) < 3)
243   Вызывает abort ()
```

<a id="sym-1608900"></a>

## foo_20

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 247 · function

```
void foo_20(void)
```

AST · строки 247–254

```
249 Объявляет — void *buf[20];
250 Объявляет — int n;
252 Если ((n = unw_backtrace (buf, 20)) < 3)
253   Вызывает abort ()
```

<a id="sym-1608901"></a>

## foo_21

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 257 · function

```
void foo_21(void)
```

AST · строки 257–264

```
259 Объявляет — void *buf[20];
260 Объявляет — int n;
262 Если ((n = unw_backtrace (buf, 20)) < 3)
263   Вызывает abort ()
```

<a id="sym-1608902"></a>

## foo_22

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 267 · function

```
void foo_22(void)
```

AST · строки 267–274

```
269 Объявляет — void *buf[20];
270 Объявляет — int n;
272 Если ((n = unw_backtrace (buf, 20)) < 3)
273   Вызывает abort ()
```

<a id="sym-1608903"></a>

## foo_23

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 277 · function

```
void foo_23(void)
```

AST · строки 277–284

```
279 Объявляет — void *buf[20];
280 Объявляет — int n;
282 Если ((n = unw_backtrace (buf, 20)) < 3)
283   Вызывает abort ()
```

<a id="sym-1608904"></a>

## foo_24

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 287 · function

```
void foo_24(void)
```

AST · строки 287–294

```
289 Объявляет — void *buf[20];
290 Объявляет — int n;
292 Если ((n = unw_backtrace (buf, 20)) < 3)
293   Вызывает abort ()
```

<a id="sym-1608905"></a>

## foo_25

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 297 · function

```
void foo_25(void)
```

AST · строки 297–304

```
299 Объявляет — void *buf[20];
300 Объявляет — int n;
302 Если ((n = unw_backtrace (buf, 20)) < 3)
303   Вызывает abort ()
```

<a id="sym-1608906"></a>

## foo_26

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 307 · function

```
void foo_26(void)
```

AST · строки 307–314

```
309 Объявляет — void *buf[20];
310 Объявляет — int n;
312 Если ((n = unw_backtrace (buf, 20)) < 3)
313   Вызывает abort ()
```

<a id="sym-1608907"></a>

## foo_27

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 317 · function

```
void foo_27(void)
```

AST · строки 317–324

```
319 Объявляет — void *buf[20];
320 Объявляет — int n;
322 Если ((n = unw_backtrace (buf, 20)) < 3)
323   Вызывает abort ()
```

<a id="sym-1608908"></a>

## foo_28

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 327 · function

```
void foo_28(void)
```

AST · строки 327–334

```
329 Объявляет — void *buf[20];
330 Объявляет — int n;
332 Если ((n = unw_backtrace (buf, 20)) < 3)
333   Вызывает abort ()
```

<a id="sym-1608909"></a>

## foo_29

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 337 · function

```
void foo_29(void)
```

AST · строки 337–344

```
339 Объявляет — void *buf[20];
340 Объявляет — int n;
342 Если ((n = unw_backtrace (buf, 20)) < 3)
343   Вызывает abort ()
```

<a id="sym-1608910"></a>

## foo_30

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 347 · function

```
void foo_30(void)
```

AST · строки 347–354

```
349 Объявляет — void *buf[20];
350 Объявляет — int n;
352 Если ((n = unw_backtrace (buf, 20)) < 3)
353   Вызывает abort ()
```

<a id="sym-1608911"></a>

## foo_31

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 357 · function

```
void foo_31(void)
```

AST · строки 357–364

```
359 Объявляет — void *buf[20];
360 Объявляет — int n;
362 Если ((n = unw_backtrace (buf, 20)) < 3)
363   Вызывает abort ()
```

<a id="sym-1608912"></a>

## foo_32

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 367 · function

```
void foo_32(void)
```

AST · строки 367–374

```
369 Объявляет — void *buf[20];
370 Объявляет — int n;
372 Если ((n = unw_backtrace (buf, 20)) < 3)
373   Вызывает abort ()
```

<a id="sym-1608913"></a>

## foo_33

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 377 · function

```
void foo_33(void)
```

AST · строки 377–384

```
379 Объявляет — void *buf[20];
380 Объявляет — int n;
382 Если ((n = unw_backtrace (buf, 20)) < 3)
383   Вызывает abort ()
```

<a id="sym-1608914"></a>

## foo_34

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 387 · function

```
void foo_34(void)
```

AST · строки 387–394

```
389 Объявляет — void *buf[20];
390 Объявляет — int n;
392 Если ((n = unw_backtrace (buf, 20)) < 3)
393   Вызывает abort ()
```

<a id="sym-1608915"></a>

## foo_35

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 397 · function

```
void foo_35(void)
```

AST · строки 397–404

```
399 Объявляет — void *buf[20];
400 Объявляет — int n;
402 Если ((n = unw_backtrace (buf, 20)) < 3)
403   Вызывает abort ()
```

<a id="sym-1608916"></a>

## foo_36

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 407 · function

```
void foo_36(void)
```

AST · строки 407–414

```
409 Объявляет — void *buf[20];
410 Объявляет — int n;
412 Если ((n = unw_backtrace (buf, 20)) < 3)
413   Вызывает abort ()
```

<a id="sym-1608917"></a>

## foo_37

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 417 · function

```
void foo_37(void)
```

AST · строки 417–424

```
419 Объявляет — void *buf[20];
420 Объявляет — int n;
422 Если ((n = unw_backtrace (buf, 20)) < 3)
423   Вызывает abort ()
```

<a id="sym-1608918"></a>

## foo_38

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 427 · function

```
void foo_38(void)
```

AST · строки 427–434

```
429 Объявляет — void *buf[20];
430 Объявляет — int n;
432 Если ((n = unw_backtrace (buf, 20)) < 3)
433   Вызывает abort ()
```

<a id="sym-1608919"></a>

## foo_39

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 437 · function

```
void foo_39(void)
```

AST · строки 437–444

```
439 Объявляет — void *buf[20];
440 Объявляет — int n;
442 Если ((n = unw_backtrace (buf, 20)) < 3)
443   Вызывает abort ()
```

<a id="sym-1608920"></a>

## foo_40

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 447 · function

```
void foo_40(void)
```

AST · строки 447–454

```
449 Объявляет — void *buf[20];
450 Объявляет — int n;
452 Если ((n = unw_backtrace (buf, 20)) < 3)
453   Вызывает abort ()
```

<a id="sym-1608921"></a>

## foo_41

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 457 · function

```
void foo_41(void)
```

AST · строки 457–464

```
459 Объявляет — void *buf[20];
460 Объявляет — int n;
462 Если ((n = unw_backtrace (buf, 20)) < 3)
463   Вызывает abort ()
```

<a id="sym-1608922"></a>

## foo_42

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 467 · function

```
void foo_42(void)
```

AST · строки 467–474

```
469 Объявляет — void *buf[20];
470 Объявляет — int n;
472 Если ((n = unw_backtrace (buf, 20)) < 3)
473   Вызывает abort ()
```

<a id="sym-1608923"></a>

## foo_43

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 477 · function

```
void foo_43(void)
```

AST · строки 477–484

```
479 Объявляет — void *buf[20];
480 Объявляет — int n;
482 Если ((n = unw_backtrace (buf, 20)) < 3)
483   Вызывает abort ()
```

<a id="sym-1608924"></a>

## foo_44

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 487 · function

```
void foo_44(void)
```

AST · строки 487–494

```
489 Объявляет — void *buf[20];
490 Объявляет — int n;
492 Если ((n = unw_backtrace (buf, 20)) < 3)
493   Вызывает abort ()
```

<a id="sym-1608925"></a>

## foo_45

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 497 · function

```
void foo_45(void)
```

AST · строки 497–504

```
499 Объявляет — void *buf[20];
500 Объявляет — int n;
502 Если ((n = unw_backtrace (buf, 20)) < 3)
503   Вызывает abort ()
```

<a id="sym-1608926"></a>

## foo_46

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 507 · function

```
void foo_46(void)
```

AST · строки 507–514

```
509 Объявляет — void *buf[20];
510 Объявляет — int n;
512 Если ((n = unw_backtrace (buf, 20)) < 3)
513   Вызывает abort ()
```

<a id="sym-1608927"></a>

## foo_47

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 517 · function

```
void foo_47(void)
```

AST · строки 517–524

```
519 Объявляет — void *buf[20];
520 Объявляет — int n;
522 Если ((n = unw_backtrace (buf, 20)) < 3)
523   Вызывает abort ()
```

<a id="sym-1608928"></a>

## foo_48

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 527 · function

```
void foo_48(void)
```

AST · строки 527–534

```
529 Объявляет — void *buf[20];
530 Объявляет — int n;
532 Если ((n = unw_backtrace (buf, 20)) < 3)
533   Вызывает abort ()
```

<a id="sym-1608929"></a>

## foo_49

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 537 · function

```
void foo_49(void)
```

AST · строки 537–544

```
539 Объявляет — void *buf[20];
540 Объявляет — int n;
542 Если ((n = unw_backtrace (buf, 20)) < 3)
543   Вызывает abort ()
```

<a id="sym-1608930"></a>

## foo_50

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 547 · function

```
void foo_50(void)
```

AST · строки 547–554

```
549 Объявляет — void *buf[20];
550 Объявляет — int n;
552 Если ((n = unw_backtrace (buf, 20)) < 3)
553   Вызывает abort ()
```

<a id="sym-1608931"></a>

## foo_51

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 557 · function

```
void foo_51(void)
```

AST · строки 557–564

```
559 Объявляет — void *buf[20];
560 Объявляет — int n;
562 Если ((n = unw_backtrace (buf, 20)) < 3)
563   Вызывает abort ()
```

<a id="sym-1608932"></a>

## foo_52

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 567 · function

```
void foo_52(void)
```

AST · строки 567–574

```
569 Объявляет — void *buf[20];
570 Объявляет — int n;
572 Если ((n = unw_backtrace (buf, 20)) < 3)
573   Вызывает abort ()
```

<a id="sym-1608933"></a>

## foo_53

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 577 · function

```
void foo_53(void)
```

AST · строки 577–584

```
579 Объявляет — void *buf[20];
580 Объявляет — int n;
582 Если ((n = unw_backtrace (buf, 20)) < 3)
583   Вызывает abort ()
```

<a id="sym-1608934"></a>

## foo_54

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 587 · function

```
void foo_54(void)
```

AST · строки 587–594

```
589 Объявляет — void *buf[20];
590 Объявляет — int n;
592 Если ((n = unw_backtrace (buf, 20)) < 3)
593   Вызывает abort ()
```

<a id="sym-1608935"></a>

## foo_55

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 597 · function

```
void foo_55(void)
```

AST · строки 597–604

```
599 Объявляет — void *buf[20];
600 Объявляет — int n;
602 Если ((n = unw_backtrace (buf, 20)) < 3)
603   Вызывает abort ()
```

<a id="sym-1608936"></a>

## foo_56

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 607 · function

```
void foo_56(void)
```

AST · строки 607–614

```
609 Объявляет — void *buf[20];
610 Объявляет — int n;
612 Если ((n = unw_backtrace (buf, 20)) < 3)
613   Вызывает abort ()
```

<a id="sym-1608937"></a>

## foo_57

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 617 · function

```
void foo_57(void)
```

AST · строки 617–624

```
619 Объявляет — void *buf[20];
620 Объявляет — int n;
622 Если ((n = unw_backtrace (buf, 20)) < 3)
623   Вызывает abort ()
```

<a id="sym-1608938"></a>

## foo_58

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 627 · function

```
void foo_58(void)
```

AST · строки 627–634

```
629 Объявляет — void *buf[20];
630 Объявляет — int n;
632 Если ((n = unw_backtrace (buf, 20)) < 3)
633   Вызывает abort ()
```

<a id="sym-1608939"></a>

## foo_59

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 637 · function

```
void foo_59(void)
```

AST · строки 637–644

```
639 Объявляет — void *buf[20];
640 Объявляет — int n;
642 Если ((n = unw_backtrace (buf, 20)) < 3)
643   Вызывает abort ()
```

<a id="sym-1608940"></a>

## foo_60

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 647 · function

```
void foo_60(void)
```

AST · строки 647–654

```
649 Объявляет — void *buf[20];
650 Объявляет — int n;
652 Если ((n = unw_backtrace (buf, 20)) < 3)
653   Вызывает abort ()
```

<a id="sym-1608941"></a>

## foo_61

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 657 · function

```
void foo_61(void)
```

AST · строки 657–664

```
659 Объявляет — void *buf[20];
660 Объявляет — int n;
662 Если ((n = unw_backtrace (buf, 20)) < 3)
663   Вызывает abort ()
```

<a id="sym-1608942"></a>

## foo_62

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 667 · function

```
void foo_62(void)
```

AST · строки 667–674

```
669 Объявляет — void *buf[20];
670 Объявляет — int n;
672 Если ((n = unw_backtrace (buf, 20)) < 3)
673   Вызывает abort ()
```

<a id="sym-1608943"></a>

## foo_63

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 677 · function

```
void foo_63(void)
```

AST · строки 677–684

```
679 Объявляет — void *buf[20];
680 Объявляет — int n;
682 Если ((n = unw_backtrace (buf, 20)) < 3)
683   Вызывает abort ()
```

<a id="sym-1608944"></a>

## foo_64

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 687 · function

```
void foo_64(void)
```

AST · строки 687–694

```
689 Объявляет — void *buf[20];
690 Объявляет — int n;
692 Если ((n = unw_backtrace (buf, 20)) < 3)
693   Вызывает abort ()
```

<a id="sym-1608945"></a>

## foo_65

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 697 · function

```
void foo_65(void)
```

AST · строки 697–704

```
699 Объявляет — void *buf[20];
700 Объявляет — int n;
702 Если ((n = unw_backtrace (buf, 20)) < 3)
703   Вызывает abort ()
```

<a id="sym-1608946"></a>

## foo_66

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 707 · function

```
void foo_66(void)
```

AST · строки 707–714

```
709 Объявляет — void *buf[20];
710 Объявляет — int n;
712 Если ((n = unw_backtrace (buf, 20)) < 3)
713   Вызывает abort ()
```

<a id="sym-1608947"></a>

## foo_67

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 717 · function

```
void foo_67(void)
```

AST · строки 717–724

```
719 Объявляет — void *buf[20];
720 Объявляет — int n;
722 Если ((n = unw_backtrace (buf, 20)) < 3)
723   Вызывает abort ()
```

<a id="sym-1608948"></a>

## foo_68

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 727 · function

```
void foo_68(void)
```

AST · строки 727–734

```
729 Объявляет — void *buf[20];
730 Объявляет — int n;
732 Если ((n = unw_backtrace (buf, 20)) < 3)
733   Вызывает abort ()
```

<a id="sym-1608949"></a>

## foo_69

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 737 · function

```
void foo_69(void)
```

AST · строки 737–744

```
739 Объявляет — void *buf[20];
740 Объявляет — int n;
742 Если ((n = unw_backtrace (buf, 20)) < 3)
743   Вызывает abort ()
```

<a id="sym-1608950"></a>

## foo_70

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 747 · function

```
void foo_70(void)
```

AST · строки 747–754

```
749 Объявляет — void *buf[20];
750 Объявляет — int n;
752 Если ((n = unw_backtrace (buf, 20)) < 3)
753   Вызывает abort ()
```

<a id="sym-1608951"></a>

## foo_71

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 757 · function

```
void foo_71(void)
```

AST · строки 757–764

```
759 Объявляет — void *buf[20];
760 Объявляет — int n;
762 Если ((n = unw_backtrace (buf, 20)) < 3)
763   Вызывает abort ()
```

<a id="sym-1608952"></a>

## foo_72

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 767 · function

```
void foo_72(void)
```

AST · строки 767–774

```
769 Объявляет — void *buf[20];
770 Объявляет — int n;
772 Если ((n = unw_backtrace (buf, 20)) < 3)
773   Вызывает abort ()
```

<a id="sym-1608953"></a>

## foo_73

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 777 · function

```
void foo_73(void)
```

AST · строки 777–784

```
779 Объявляет — void *buf[20];
780 Объявляет — int n;
782 Если ((n = unw_backtrace (buf, 20)) < 3)
783   Вызывает abort ()
```

<a id="sym-1608954"></a>

## foo_74

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 787 · function

```
void foo_74(void)
```

AST · строки 787–794

```
789 Объявляет — void *buf[20];
790 Объявляет — int n;
792 Если ((n = unw_backtrace (buf, 20)) < 3)
793   Вызывает abort ()
```

<a id="sym-1608955"></a>

## foo_75

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 797 · function

```
void foo_75(void)
```

AST · строки 797–804

```
799 Объявляет — void *buf[20];
800 Объявляет — int n;
802 Если ((n = unw_backtrace (buf, 20)) < 3)
803   Вызывает abort ()
```

<a id="sym-1608956"></a>

## foo_76

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 807 · function

```
void foo_76(void)
```

AST · строки 807–814

```
809 Объявляет — void *buf[20];
810 Объявляет — int n;
812 Если ((n = unw_backtrace (buf, 20)) < 3)
813   Вызывает abort ()
```

<a id="sym-1608957"></a>

## foo_77

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 817 · function

```
void foo_77(void)
```

AST · строки 817–824

```
819 Объявляет — void *buf[20];
820 Объявляет — int n;
822 Если ((n = unw_backtrace (buf, 20)) < 3)
823   Вызывает abort ()
```

<a id="sym-1608958"></a>

## foo_78

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 827 · function

```
void foo_78(void)
```

AST · строки 827–834

```
829 Объявляет — void *buf[20];
830 Объявляет — int n;
832 Если ((n = unw_backtrace (buf, 20)) < 3)
833   Вызывает abort ()
```

<a id="sym-1608959"></a>

## foo_79

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 837 · function

```
void foo_79(void)
```

AST · строки 837–844

```
839 Объявляет — void *buf[20];
840 Объявляет — int n;
842 Если ((n = unw_backtrace (buf, 20)) < 3)
843   Вызывает abort ()
```

<a id="sym-1608960"></a>

## foo_80

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 847 · function

```
void foo_80(void)
```

AST · строки 847–854

```
849 Объявляет — void *buf[20];
850 Объявляет — int n;
852 Если ((n = unw_backtrace (buf, 20)) < 3)
853   Вызывает abort ()
```

<a id="sym-1608961"></a>

## foo_81

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 857 · function

```
void foo_81(void)
```

AST · строки 857–864

```
859 Объявляет — void *buf[20];
860 Объявляет — int n;
862 Если ((n = unw_backtrace (buf, 20)) < 3)
863   Вызывает abort ()
```

<a id="sym-1608962"></a>

## foo_82

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 867 · function

```
void foo_82(void)
```

AST · строки 867–874

```
869 Объявляет — void *buf[20];
870 Объявляет — int n;
872 Если ((n = unw_backtrace (buf, 20)) < 3)
873   Вызывает abort ()
```

<a id="sym-1608963"></a>

## foo_83

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 877 · function

```
void foo_83(void)
```

AST · строки 877–884

```
879 Объявляет — void *buf[20];
880 Объявляет — int n;
882 Если ((n = unw_backtrace (buf, 20)) < 3)
883   Вызывает abort ()
```

<a id="sym-1608964"></a>

## foo_84

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 887 · function

```
void foo_84(void)
```

AST · строки 887–894

```
889 Объявляет — void *buf[20];
890 Объявляет — int n;
892 Если ((n = unw_backtrace (buf, 20)) < 3)
893   Вызывает abort ()
```

<a id="sym-1608965"></a>

## foo_85

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 897 · function

```
void foo_85(void)
```

AST · строки 897–904

```
899 Объявляет — void *buf[20];
900 Объявляет — int n;
902 Если ((n = unw_backtrace (buf, 20)) < 3)
903   Вызывает abort ()
```

<a id="sym-1608966"></a>

## foo_86

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 907 · function

```
void foo_86(void)
```

AST · строки 907–914

```
909 Объявляет — void *buf[20];
910 Объявляет — int n;
912 Если ((n = unw_backtrace (buf, 20)) < 3)
913   Вызывает abort ()
```

<a id="sym-1608967"></a>

## foo_87

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 917 · function

```
void foo_87(void)
```

AST · строки 917–924

```
919 Объявляет — void *buf[20];
920 Объявляет — int n;
922 Если ((n = unw_backtrace (buf, 20)) < 3)
923   Вызывает abort ()
```

<a id="sym-1608968"></a>

## foo_88

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 927 · function

```
void foo_88(void)
```

AST · строки 927–934

```
929 Объявляет — void *buf[20];
930 Объявляет — int n;
932 Если ((n = unw_backtrace (buf, 20)) < 3)
933   Вызывает abort ()
```

<a id="sym-1608969"></a>

## foo_89

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 937 · function

```
void foo_89(void)
```

AST · строки 937–944

```
939 Объявляет — void *buf[20];
940 Объявляет — int n;
942 Если ((n = unw_backtrace (buf, 20)) < 3)
943   Вызывает abort ()
```

<a id="sym-1608970"></a>

## foo_90

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 947 · function

```
void foo_90(void)
```

AST · строки 947–954

```
949 Объявляет — void *buf[20];
950 Объявляет — int n;
952 Если ((n = unw_backtrace (buf, 20)) < 3)
953   Вызывает abort ()
```

<a id="sym-1608971"></a>

## foo_91

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 957 · function

```
void foo_91(void)
```

AST · строки 957–964

```
959 Объявляет — void *buf[20];
960 Объявляет — int n;
962 Если ((n = unw_backtrace (buf, 20)) < 3)
963   Вызывает abort ()
```

<a id="sym-1608972"></a>

## foo_92

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 967 · function

```
void foo_92(void)
```

AST · строки 967–974

```
969 Объявляет — void *buf[20];
970 Объявляет — int n;
972 Если ((n = unw_backtrace (buf, 20)) < 3)
973   Вызывает abort ()
```

<a id="sym-1608973"></a>

## foo_93

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 977 · function

```
void foo_93(void)
```

AST · строки 977–984

```
979 Объявляет — void *buf[20];
980 Объявляет — int n;
982 Если ((n = unw_backtrace (buf, 20)) < 3)
983   Вызывает abort ()
```

<a id="sym-1608974"></a>

## foo_94

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 987 · function

```
void foo_94(void)
```

AST · строки 987–994

```
989 Объявляет — void *buf[20];
990 Объявляет — int n;
992 Если ((n = unw_backtrace (buf, 20)) < 3)
993   Вызывает abort ()
```

<a id="sym-1608975"></a>

## foo_95

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 997 · function

```
void foo_95(void)
```

AST · строки 997–1004

```
999 Объявляет — void *buf[20];
1000 Объявляет — int n;
1002 Если ((n = unw_backtrace (buf, 20)) < 3)
1003   Вызывает abort ()
```

<a id="sym-1608976"></a>

## foo_96

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 1007 · function

```
void foo_96(void)
```

AST · строки 1007–1014

```
1009 Объявляет — void *buf[20];
1010 Объявляет — int n;
1012 Если ((n = unw_backtrace (buf, 20)) < 3)
1013   Вызывает abort ()
```

<a id="sym-1608977"></a>

## foo_97

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 1017 · function

```
void foo_97(void)
```

AST · строки 1017–1024

```
1019 Объявляет — void *buf[20];
1020 Объявляет — int n;
1022 Если ((n = unw_backtrace (buf, 20)) < 3)
1023   Вызывает abort ()
```

<a id="sym-1608978"></a>

## foo_98

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 1027 · function

```
void foo_98(void)
```

AST · строки 1027–1034

```
1029 Объявляет — void *buf[20];
1030 Объявляет — int n;
1032 Если ((n = unw_backtrace (buf, 20)) < 3)
1033   Вызывает abort ()
```

<a id="sym-1608979"></a>

## foo_99

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 1037 · function

```
void foo_99(void)
```

AST · строки 1037–1044

```
1039 Объявляет — void *buf[20];
1040 Объявляет — int n;
1042 Если ((n = unw_backtrace (buf, 20)) < 3)
1043   Вызывает abort ()
```

<a id="sym-1608980"></a>

## foo_100

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 1047 · function

```
void foo_100(void)
```

AST · строки 1047–1054

```
1049 Объявляет — void *buf[20];
1050 Объявляет — int n;
1052 Если ((n = unw_backtrace (buf, 20)) < 3)
1053   Вызывает abort ()
```

<a id="sym-1608981"></a>

## foo_101

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 1057 · function

```
void foo_101(void)
```

AST · строки 1057–1064

```
1059 Объявляет — void *buf[20];
1060 Объявляет — int n;
1062 Если ((n = unw_backtrace (buf, 20)) < 3)
1063   Вызывает abort ()
```

<a id="sym-1608982"></a>

## foo_102

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 1067 · function

```
void foo_102(void)
```

AST · строки 1067–1074

```
1069 Объявляет — void *buf[20];
1070 Объявляет — int n;
1072 Если ((n = unw_backtrace (buf, 20)) < 3)
1073   Вызывает abort ()
```

<a id="sym-1608983"></a>

## foo_103

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 1077 · function

```
void foo_103(void)
```

AST · строки 1077–1084

```
1079 Объявляет — void *buf[20];
1080 Объявляет — int n;
1082 Если ((n = unw_backtrace (buf, 20)) < 3)
1083   Вызывает abort ()
```

<a id="sym-1608984"></a>

## foo_104

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 1087 · function

```
void foo_104(void)
```

AST · строки 1087–1094

```
1089 Объявляет — void *buf[20];
1090 Объявляет — int n;
1092 Если ((n = unw_backtrace (buf, 20)) < 3)
1093   Вызывает abort ()
```

<a id="sym-1608985"></a>

## foo_105

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 1097 · function

```
void foo_105(void)
```

AST · строки 1097–1104

```
1099 Объявляет — void *buf[20];
1100 Объявляет — int n;
1102 Если ((n = unw_backtrace (buf, 20)) < 3)
1103   Вызывает abort ()
```

<a id="sym-1608986"></a>

## foo_106

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 1107 · function

```
void foo_106(void)
```

AST · строки 1107–1114

```
1109 Объявляет — void *buf[20];
1110 Объявляет — int n;
1112 Если ((n = unw_backtrace (buf, 20)) < 3)
1113   Вызывает abort ()
```

<a id="sym-1608987"></a>

## foo_107

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 1117 · function

```
void foo_107(void)
```

AST · строки 1117–1124

```
1119 Объявляет — void *buf[20];
1120 Объявляет — int n;
1122 Если ((n = unw_backtrace (buf, 20)) < 3)
1123   Вызывает abort ()
```

<a id="sym-1608988"></a>

## foo_108

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 1127 · function

```
void foo_108(void)
```

AST · строки 1127–1134

```
1129 Объявляет — void *buf[20];
1130 Объявляет — int n;
1132 Если ((n = unw_backtrace (buf, 20)) < 3)
1133   Вызывает abort ()
```

<a id="sym-1608989"></a>

## foo_109

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 1137 · function

```
void foo_109(void)
```

AST · строки 1137–1144

```
1139 Объявляет — void *buf[20];
1140 Объявляет — int n;
1142 Если ((n = unw_backtrace (buf, 20)) < 3)
1143   Вызывает abort ()
```

<a id="sym-1608990"></a>

## foo_110

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 1147 · function

```
void foo_110(void)
```

AST · строки 1147–1154

```
1149 Объявляет — void *buf[20];
1150 Объявляет — int n;
1152 Если ((n = unw_backtrace (buf, 20)) < 3)
1153   Вызывает abort ()
```

<a id="sym-1608991"></a>

## foo_111

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 1157 · function

```
void foo_111(void)
```

AST · строки 1157–1164

```
1159 Объявляет — void *buf[20];
1160 Объявляет — int n;
1162 Если ((n = unw_backtrace (buf, 20)) < 3)
1163   Вызывает abort ()
```

<a id="sym-1608992"></a>

## foo_112

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 1167 · function

```
void foo_112(void)
```

AST · строки 1167–1174

```
1169 Объявляет — void *buf[20];
1170 Объявляет — int n;
1172 Если ((n = unw_backtrace (buf, 20)) < 3)
1173   Вызывает abort ()
```

<a id="sym-1608993"></a>

## foo_113

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 1177 · function

```
void foo_113(void)
```

AST · строки 1177–1184

```
1179 Объявляет — void *buf[20];
1180 Объявляет — int n;
1182 Если ((n = unw_backtrace (buf, 20)) < 3)
1183   Вызывает abort ()
```

<a id="sym-1608994"></a>

## foo_114

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 1187 · function

```
void foo_114(void)
```

AST · строки 1187–1194

```
1189 Объявляет — void *buf[20];
1190 Объявляет — int n;
1192 Если ((n = unw_backtrace (buf, 20)) < 3)
1193   Вызывает abort ()
```

<a id="sym-1608995"></a>

## foo_115

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 1197 · function

```
void foo_115(void)
```

AST · строки 1197–1204

```
1199 Объявляет — void *buf[20];
1200 Объявляет — int n;
1202 Если ((n = unw_backtrace (buf, 20)) < 3)
1203   Вызывает abort ()
```

<a id="sym-1608996"></a>

## foo_116

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 1207 · function

```
void foo_116(void)
```

AST · строки 1207–1214

```
1209 Объявляет — void *buf[20];
1210 Объявляет — int n;
1212 Если ((n = unw_backtrace (buf, 20)) < 3)
1213   Вызывает abort ()
```

<a id="sym-1608997"></a>

## foo_117

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 1217 · function

```
void foo_117(void)
```

AST · строки 1217–1224

```
1219 Объявляет — void *buf[20];
1220 Объявляет — int n;
1222 Если ((n = unw_backtrace (buf, 20)) < 3)
1223   Вызывает abort ()
```

<a id="sym-1608998"></a>

## foo_118

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 1227 · function

```
void foo_118(void)
```

AST · строки 1227–1234

```
1229 Объявляет — void *buf[20];
1230 Объявляет — int n;
1232 Если ((n = unw_backtrace (buf, 20)) < 3)
1233   Вызывает abort ()
```

<a id="sym-1608999"></a>

## foo_119

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 1237 · function

```
void foo_119(void)
```

AST · строки 1237–1244

```
1239 Объявляет — void *buf[20];
1240 Объявляет — int n;
1242 Если ((n = unw_backtrace (buf, 20)) < 3)
1243   Вызывает abort ()
```

<a id="sym-1609000"></a>

## foo_120

Source/ThirdParty/Android/libunwind/libunwind/tests/Lrs-race.c, строка 1247 · function

```
void foo_120(void)
```

AST · строки 1247–1254

```
1249 Объявляет — void *buf[20];
1250 Объявляет — int n;
1252 Если ((n = unw_backtrace (buf, 20)) < 3)
1253   Вызывает abort ()
```

