# Записи 1851001–1852000

[По модулям](README.md) · [Предыдущий том](symbols-1851.md) · [Следующий том](symbols-1853.md)

<a id="sym-1851001"></a>

## LAPACKE_ztb_trans

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/lapacke_utils.h, строка 286 · prototype

```
void LAPACKE_ztb_trans(int matrix_layout,char uplo,char diag,lapack_int n,lapack_int kd,const lapack_complex_double * in,lapack_int ldin,lapack_complex_double * out,lapack_int ldout)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851002"></a>

## LAPACKE_ztf_trans

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/lapacke_utils.h, строка 290 · prototype

```
void LAPACKE_ztf_trans(int matrix_layout,char transr,char uplo,char diag,lapack_int n,const lapack_complex_double * in,lapack_complex_double * out)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851003"></a>

## LAPACKE_ztp_trans

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/lapacke_utils.h, строка 293 · prototype

```
void LAPACKE_ztp_trans(int matrix_layout,char uplo,char diag,lapack_int n,const lapack_complex_double * in,lapack_complex_double * out)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851004"></a>

## LAPACKE_ztr_trans

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/lapacke_utils.h, строка 296 · prototype

```
void LAPACKE_ztr_trans(int matrix_layout,char uplo,char diag,lapack_int n,const lapack_complex_double * in,lapack_int ldin,lapack_complex_double * out,lapack_int ldout)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851005"></a>

## LAPACKE_ztz_trans

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/lapacke_utils.h, строка 299 · prototype

```
void LAPACKE_ztz_trans(int matrix_layout,char direct,char uplo,char diag,lapack_int m,lapack_int n,const lapack_complex_double * in,lapack_int ldin,lapack_complex_double * out,lapack_int ldout)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851006"></a>

## LAPACKE_c_nancheck

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/lapacke_utils.h, строка 313 · prototype

```
lapack_logical LAPACKE_c_nancheck(lapack_int n,const lapack_complex_float * x,lapack_int incx)
```

Комментарий исходника

```
NaN checkers for vectors
```

<a id="sym-1851007"></a>

## LAPACKE_d_nancheck

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/lapacke_utils.h, строка 316 · prototype

```
lapack_logical LAPACKE_d_nancheck(lapack_int n,const double * x,lapack_int incx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851008"></a>

## LAPACKE_s_nancheck

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/lapacke_utils.h, строка 319 · prototype

```
lapack_logical LAPACKE_s_nancheck(lapack_int n,const float * x,lapack_int incx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851009"></a>

## LAPACKE_z_nancheck

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/lapacke_utils.h, строка 322 · prototype

```
lapack_logical LAPACKE_z_nancheck(lapack_int n,const lapack_complex_double * x,lapack_int incx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851010"></a>

## LAPACKE_cgb_nancheck

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/lapacke_utils.h, строка 326 · prototype

```
lapack_logical LAPACKE_cgb_nancheck(int matrix_layout,lapack_int m,lapack_int n,lapack_int kl,lapack_int ku,const lapack_complex_float * ab,lapack_int ldab)
```

Комментарий исходника

```
NaN checkers for matrices
```

<a id="sym-1851011"></a>

## LAPACKE_cge_nancheck

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/lapacke_utils.h, строка 331 · prototype

```
lapack_logical LAPACKE_cge_nancheck(int matrix_layout,lapack_int m,lapack_int n,const lapack_complex_float * a,lapack_int lda)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851012"></a>

## LAPACKE_cgg_nancheck

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/lapacke_utils.h, строка 335 · prototype

```
lapack_logical LAPACKE_cgg_nancheck(int matrix_layout,lapack_int m,lapack_int n,const lapack_complex_float * a,lapack_int lda)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851013"></a>

## LAPACKE_cgt_nancheck

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/lapacke_utils.h, строка 339 · prototype

```
lapack_logical LAPACKE_cgt_nancheck(lapack_int n,const lapack_complex_float * dl,const lapack_complex_float * d,const lapack_complex_float * du)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851014"></a>

## LAPACKE_chb_nancheck

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/lapacke_utils.h, строка 343 · prototype

```
lapack_logical LAPACKE_chb_nancheck(int matrix_layout,char uplo,lapack_int n,lapack_int kd,const lapack_complex_float * ab,lapack_int ldab)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851015"></a>

## LAPACKE_che_nancheck

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/lapacke_utils.h, строка 347 · prototype

```
lapack_logical LAPACKE_che_nancheck(int matrix_layout,char uplo,lapack_int n,const lapack_complex_float * a,lapack_int lda)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851016"></a>

## LAPACKE_chp_nancheck

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/lapacke_utils.h, строка 351 · prototype

```
lapack_logical LAPACKE_chp_nancheck(lapack_int n,const lapack_complex_float * ap)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851017"></a>

## LAPACKE_chs_nancheck

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/lapacke_utils.h, строка 353 · prototype

```
lapack_logical LAPACKE_chs_nancheck(int matrix_layout,lapack_int n,const lapack_complex_float * a,lapack_int lda)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851018"></a>

## LAPACKE_cpb_nancheck

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/lapacke_utils.h, строка 356 · prototype

```
lapack_logical LAPACKE_cpb_nancheck(int matrix_layout,char uplo,lapack_int n,lapack_int kd,const lapack_complex_float * ab,lapack_int ldab)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851019"></a>

## LAPACKE_cpf_nancheck

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/lapacke_utils.h, строка 360 · prototype

```
lapack_logical LAPACKE_cpf_nancheck(lapack_int n,const lapack_complex_float * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851020"></a>

## LAPACKE_cpo_nancheck

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/lapacke_utils.h, строка 362 · prototype

```
lapack_logical LAPACKE_cpo_nancheck(int matrix_layout,char uplo,lapack_int n,const lapack_complex_float * a,lapack_int lda)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851021"></a>

## LAPACKE_cpp_nancheck

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/lapacke_utils.h, строка 366 · prototype

```
lapack_logical LAPACKE_cpp_nancheck(lapack_int n,const lapack_complex_float * ap)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851022"></a>

## LAPACKE_cpt_nancheck

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/lapacke_utils.h, строка 368 · prototype

```
lapack_logical LAPACKE_cpt_nancheck(lapack_int n,const float * d,const lapack_complex_float * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851023"></a>

## LAPACKE_csp_nancheck

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/lapacke_utils.h, строка 371 · prototype

```
lapack_logical LAPACKE_csp_nancheck(lapack_int n,const lapack_complex_float * ap)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851024"></a>

## LAPACKE_cst_nancheck

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/lapacke_utils.h, строка 373 · prototype

```
lapack_logical LAPACKE_cst_nancheck(lapack_int n,const lapack_complex_float * d,const lapack_complex_float * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851025"></a>

## LAPACKE_csy_nancheck

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/lapacke_utils.h, строка 376 · prototype

```
lapack_logical LAPACKE_csy_nancheck(int matrix_layout,char uplo,lapack_int n,const lapack_complex_float * a,lapack_int lda)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851026"></a>

## LAPACKE_ctb_nancheck

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/lapacke_utils.h, строка 380 · prototype

```
lapack_logical LAPACKE_ctb_nancheck(int matrix_layout,char uplo,char diag,lapack_int n,lapack_int kd,const lapack_complex_float * ab,lapack_int ldab)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851027"></a>

## LAPACKE_ctf_nancheck

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/lapacke_utils.h, строка 384 · prototype

```
lapack_logical LAPACKE_ctf_nancheck(int matrix_layout,char transr,char uplo,char diag,lapack_int n,const lapack_complex_float * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851028"></a>

## LAPACKE_ctp_nancheck

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/lapacke_utils.h, строка 388 · prototype

```
lapack_logical LAPACKE_ctp_nancheck(int matrix_layout,char uplo,char diag,lapack_int n,const lapack_complex_float * ap)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851029"></a>

## LAPACKE_ctr_nancheck

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/lapacke_utils.h, строка 391 · prototype

```
lapack_logical LAPACKE_ctr_nancheck(int matrix_layout,char uplo,char diag,lapack_int n,const lapack_complex_float * a,lapack_int lda)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851030"></a>

## LAPACKE_ctz_nancheck

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/lapacke_utils.h, строка 395 · prototype

```
lapack_logical LAPACKE_ctz_nancheck(int matrix_layout,char direct,char uplo,char diag,lapack_int m,lapack_int n,const lapack_complex_float * a,lapack_int lda)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851031"></a>

## LAPACKE_dgb_nancheck

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/lapacke_utils.h, строка 400 · prototype

```
lapack_logical LAPACKE_dgb_nancheck(int matrix_layout,lapack_int m,lapack_int n,lapack_int kl,lapack_int ku,const double * ab,lapack_int ldab)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851032"></a>

## LAPACKE_dge_nancheck

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/lapacke_utils.h, строка 405 · prototype

```
lapack_logical LAPACKE_dge_nancheck(int matrix_layout,lapack_int m,lapack_int n,const double * a,lapack_int lda)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851033"></a>

## LAPACKE_dgg_nancheck

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/lapacke_utils.h, строка 409 · prototype

```
lapack_logical LAPACKE_dgg_nancheck(int matrix_layout,lapack_int m,lapack_int n,const double * a,lapack_int lda)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851034"></a>

## LAPACKE_dgt_nancheck

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/lapacke_utils.h, строка 413 · prototype

```
lapack_logical LAPACKE_dgt_nancheck(lapack_int n,const double * dl,const double * d,const double * du)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851035"></a>

## LAPACKE_dhs_nancheck

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/lapacke_utils.h, строка 417 · prototype

```
lapack_logical LAPACKE_dhs_nancheck(int matrix_layout,lapack_int n,const double * a,lapack_int lda)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851036"></a>

## LAPACKE_dpb_nancheck

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/lapacke_utils.h, строка 420 · prototype

```
lapack_logical LAPACKE_dpb_nancheck(int matrix_layout,char uplo,lapack_int n,lapack_int kd,const double * ab,lapack_int ldab)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851037"></a>

## LAPACKE_dpf_nancheck

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/lapacke_utils.h, строка 424 · prototype

```
lapack_logical LAPACKE_dpf_nancheck(lapack_int n,const double * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851038"></a>

## LAPACKE_dpo_nancheck

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/lapacke_utils.h, строка 426 · prototype

```
lapack_logical LAPACKE_dpo_nancheck(int matrix_layout,char uplo,lapack_int n,const double * a,lapack_int lda)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851039"></a>

## LAPACKE_dpp_nancheck

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/lapacke_utils.h, строка 430 · prototype

```
lapack_logical LAPACKE_dpp_nancheck(lapack_int n,const double * ap)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851040"></a>

## LAPACKE_dpt_nancheck

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/lapacke_utils.h, строка 432 · prototype

```
lapack_logical LAPACKE_dpt_nancheck(lapack_int n,const double * d,const double * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851041"></a>

## LAPACKE_dsb_nancheck

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/lapacke_utils.h, строка 435 · prototype

```
lapack_logical LAPACKE_dsb_nancheck(int matrix_layout,char uplo,lapack_int n,lapack_int kd,const double * ab,lapack_int ldab)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851042"></a>

## LAPACKE_dsp_nancheck

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/lapacke_utils.h, строка 439 · prototype

```
lapack_logical LAPACKE_dsp_nancheck(lapack_int n,const double * ap)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851043"></a>

## LAPACKE_dst_nancheck

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/lapacke_utils.h, строка 441 · prototype

```
lapack_logical LAPACKE_dst_nancheck(lapack_int n,const double * d,const double * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851044"></a>

## LAPACKE_dsy_nancheck

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/lapacke_utils.h, строка 444 · prototype

```
lapack_logical LAPACKE_dsy_nancheck(int matrix_layout,char uplo,lapack_int n,const double * a,lapack_int lda)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851045"></a>

## LAPACKE_dtb_nancheck

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/lapacke_utils.h, строка 448 · prototype

```
lapack_logical LAPACKE_dtb_nancheck(int matrix_layout,char uplo,char diag,lapack_int n,lapack_int kd,const double * ab,lapack_int ldab)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851046"></a>

## LAPACKE_dtf_nancheck

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/lapacke_utils.h, строка 452 · prototype

```
lapack_logical LAPACKE_dtf_nancheck(int matrix_layout,char transr,char uplo,char diag,lapack_int n,const double * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851047"></a>

## LAPACKE_dtp_nancheck

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/lapacke_utils.h, строка 456 · prototype

```
lapack_logical LAPACKE_dtp_nancheck(int matrix_layout,char uplo,char diag,lapack_int n,const double * ap)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851048"></a>

## LAPACKE_dtr_nancheck

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/lapacke_utils.h, строка 459 · prototype

```
lapack_logical LAPACKE_dtr_nancheck(int matrix_layout,char uplo,char diag,lapack_int n,const double * a,lapack_int lda)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851049"></a>

## LAPACKE_dtz_nancheck

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/lapacke_utils.h, строка 463 · prototype

```
lapack_logical LAPACKE_dtz_nancheck(int matrix_layout,char direct,char uplo,char diag,lapack_int m,lapack_int n,const double * a,lapack_int lda)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851050"></a>

## LAPACKE_sgb_nancheck

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/lapacke_utils.h, строка 467 · prototype

```
lapack_logical LAPACKE_sgb_nancheck(int matrix_layout,lapack_int m,lapack_int n,lapack_int kl,lapack_int ku,const float * ab,lapack_int ldab)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851051"></a>

## LAPACKE_sge_nancheck

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/lapacke_utils.h, строка 472 · prototype

```
lapack_logical LAPACKE_sge_nancheck(int matrix_layout,lapack_int m,lapack_int n,const float * a,lapack_int lda)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851052"></a>

## LAPACKE_sgg_nancheck

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/lapacke_utils.h, строка 476 · prototype

```
lapack_logical LAPACKE_sgg_nancheck(int matrix_layout,lapack_int m,lapack_int n,const float * a,lapack_int lda)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851053"></a>

## LAPACKE_sgt_nancheck

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/lapacke_utils.h, строка 480 · prototype

```
lapack_logical LAPACKE_sgt_nancheck(lapack_int n,const float * dl,const float * d,const float * du)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851054"></a>

## LAPACKE_shs_nancheck

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/lapacke_utils.h, строка 484 · prototype

```
lapack_logical LAPACKE_shs_nancheck(int matrix_layout,lapack_int n,const float * a,lapack_int lda)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851055"></a>

## LAPACKE_spb_nancheck

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/lapacke_utils.h, строка 487 · prototype

```
lapack_logical LAPACKE_spb_nancheck(int matrix_layout,char uplo,lapack_int n,lapack_int kd,const float * ab,lapack_int ldab)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851056"></a>

## LAPACKE_spf_nancheck

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/lapacke_utils.h, строка 491 · prototype

```
lapack_logical LAPACKE_spf_nancheck(lapack_int n,const float * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851057"></a>

## LAPACKE_spo_nancheck

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/lapacke_utils.h, строка 493 · prototype

```
lapack_logical LAPACKE_spo_nancheck(int matrix_layout,char uplo,lapack_int n,const float * a,lapack_int lda)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851058"></a>

## LAPACKE_spp_nancheck

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/lapacke_utils.h, строка 497 · prototype

```
lapack_logical LAPACKE_spp_nancheck(lapack_int n,const float * ap)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851059"></a>

## LAPACKE_spt_nancheck

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/lapacke_utils.h, строка 499 · prototype

```
lapack_logical LAPACKE_spt_nancheck(lapack_int n,const float * d,const float * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851060"></a>

## LAPACKE_ssb_nancheck

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/lapacke_utils.h, строка 502 · prototype

```
lapack_logical LAPACKE_ssb_nancheck(int matrix_layout,char uplo,lapack_int n,lapack_int kd,const float * ab,lapack_int ldab)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851061"></a>

## LAPACKE_ssp_nancheck

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/lapacke_utils.h, строка 506 · prototype

```
lapack_logical LAPACKE_ssp_nancheck(lapack_int n,const float * ap)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851062"></a>

## LAPACKE_sst_nancheck

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/lapacke_utils.h, строка 508 · prototype

```
lapack_logical LAPACKE_sst_nancheck(lapack_int n,const float * d,const float * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851063"></a>

## LAPACKE_ssy_nancheck

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/lapacke_utils.h, строка 511 · prototype

```
lapack_logical LAPACKE_ssy_nancheck(int matrix_layout,char uplo,lapack_int n,const float * a,lapack_int lda)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851064"></a>

## LAPACKE_stb_nancheck

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/lapacke_utils.h, строка 515 · prototype

```
lapack_logical LAPACKE_stb_nancheck(int matrix_layout,char uplo,char diag,lapack_int n,lapack_int kd,const float * ab,lapack_int ldab)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851065"></a>

## LAPACKE_stf_nancheck

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/lapacke_utils.h, строка 519 · prototype

```
lapack_logical LAPACKE_stf_nancheck(int matrix_layout,char transr,char uplo,char diag,lapack_int n,const float * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851066"></a>

## LAPACKE_stp_nancheck

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/lapacke_utils.h, строка 523 · prototype

```
lapack_logical LAPACKE_stp_nancheck(int matrix_layout,char uplo,char diag,lapack_int n,const float * ap)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851067"></a>

## LAPACKE_str_nancheck

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/lapacke_utils.h, строка 526 · prototype

```
lapack_logical LAPACKE_str_nancheck(int matrix_layout,char uplo,char diag,lapack_int n,const float * a,lapack_int lda)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851068"></a>

## LAPACKE_stz_nancheck

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/lapacke_utils.h, строка 530 · prototype

```
lapack_logical LAPACKE_stz_nancheck(int matrix_layout,char direct,char uplo,char diag,lapack_int m,lapack_int n,const float * a,lapack_int lda)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851069"></a>

## LAPACKE_zgb_nancheck

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/lapacke_utils.h, строка 534 · prototype

```
lapack_logical LAPACKE_zgb_nancheck(int matrix_layout,lapack_int m,lapack_int n,lapack_int kl,lapack_int ku,const lapack_complex_double * ab,lapack_int ldab)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851070"></a>

## LAPACKE_zge_nancheck

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/lapacke_utils.h, строка 539 · prototype

```
lapack_logical LAPACKE_zge_nancheck(int matrix_layout,lapack_int m,lapack_int n,const lapack_complex_double * a,lapack_int lda)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851071"></a>

## LAPACKE_zgg_nancheck

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/lapacke_utils.h, строка 543 · prototype

```
lapack_logical LAPACKE_zgg_nancheck(int matrix_layout,lapack_int m,lapack_int n,const lapack_complex_double * a,lapack_int lda)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851072"></a>

## LAPACKE_zgt_nancheck

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/lapacke_utils.h, строка 547 · prototype

```
lapack_logical LAPACKE_zgt_nancheck(lapack_int n,const lapack_complex_double * dl,const lapack_complex_double * d,const lapack_complex_double * du)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851073"></a>

## LAPACKE_zhb_nancheck

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/lapacke_utils.h, строка 551 · prototype

```
lapack_logical LAPACKE_zhb_nancheck(int matrix_layout,char uplo,lapack_int n,lapack_int kd,const lapack_complex_double * ab,lapack_int ldab)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851074"></a>

## LAPACKE_zhe_nancheck

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/lapacke_utils.h, строка 555 · prototype

```
lapack_logical LAPACKE_zhe_nancheck(int matrix_layout,char uplo,lapack_int n,const lapack_complex_double * a,lapack_int lda)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851075"></a>

## LAPACKE_zhp_nancheck

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/lapacke_utils.h, строка 559 · prototype

```
lapack_logical LAPACKE_zhp_nancheck(lapack_int n,const lapack_complex_double * ap)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851076"></a>

## LAPACKE_zhs_nancheck

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/lapacke_utils.h, строка 561 · prototype

```
lapack_logical LAPACKE_zhs_nancheck(int matrix_layout,lapack_int n,const lapack_complex_double * a,lapack_int lda)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851077"></a>

## LAPACKE_zpb_nancheck

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/lapacke_utils.h, строка 564 · prototype

```
lapack_logical LAPACKE_zpb_nancheck(int matrix_layout,char uplo,lapack_int n,lapack_int kd,const lapack_complex_double * ab,lapack_int ldab)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851078"></a>

## LAPACKE_zpf_nancheck

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/lapacke_utils.h, строка 568 · prototype

```
lapack_logical LAPACKE_zpf_nancheck(lapack_int n,const lapack_complex_double * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851079"></a>

## LAPACKE_zpo_nancheck

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/lapacke_utils.h, строка 570 · prototype

```
lapack_logical LAPACKE_zpo_nancheck(int matrix_layout,char uplo,lapack_int n,const lapack_complex_double * a,lapack_int lda)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851080"></a>

## LAPACKE_zpp_nancheck

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/lapacke_utils.h, строка 574 · prototype

```
lapack_logical LAPACKE_zpp_nancheck(lapack_int n,const lapack_complex_double * ap)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851081"></a>

## LAPACKE_zpt_nancheck

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/lapacke_utils.h, строка 576 · prototype

```
lapack_logical LAPACKE_zpt_nancheck(lapack_int n,const double * d,const lapack_complex_double * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851082"></a>

## LAPACKE_zsp_nancheck

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/lapacke_utils.h, строка 579 · prototype

```
lapack_logical LAPACKE_zsp_nancheck(lapack_int n,const lapack_complex_double * ap)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851083"></a>

## LAPACKE_zst_nancheck

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/lapacke_utils.h, строка 581 · prototype

```
lapack_logical LAPACKE_zst_nancheck(lapack_int n,const lapack_complex_double * d,const lapack_complex_double * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851084"></a>

## LAPACKE_zsy_nancheck

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/lapacke_utils.h, строка 584 · prototype

```
lapack_logical LAPACKE_zsy_nancheck(int matrix_layout,char uplo,lapack_int n,const lapack_complex_double * a,lapack_int lda)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851085"></a>

## LAPACKE_ztb_nancheck

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/lapacke_utils.h, строка 588 · prototype

```
lapack_logical LAPACKE_ztb_nancheck(int matrix_layout,char uplo,char diag,lapack_int n,lapack_int kd,const lapack_complex_double * ab,lapack_int ldab)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851086"></a>

## LAPACKE_ztf_nancheck

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/lapacke_utils.h, строка 592 · prototype

```
lapack_logical LAPACKE_ztf_nancheck(int matrix_layout,char transr,char uplo,char diag,lapack_int n,const lapack_complex_double * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851087"></a>

## LAPACKE_ztp_nancheck

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/lapacke_utils.h, строка 596 · prototype

```
lapack_logical LAPACKE_ztp_nancheck(int matrix_layout,char uplo,char diag,lapack_int n,const lapack_complex_double * ap)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851088"></a>

## LAPACKE_ztr_nancheck

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/lapacke_utils.h, строка 599 · prototype

```
lapack_logical LAPACKE_ztr_nancheck(int matrix_layout,char uplo,char diag,lapack_int n,const lapack_complex_double * a,lapack_int lda)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851089"></a>

## LAPACKE_ztz_nancheck

Source/ThirdParty/OpenBLAS/Deploy/OpenBLAS-0.3.31/include/openblas/lapacke_utils.h, строка 603 · prototype

```
lapack_logical LAPACKE_ztz_nancheck(int matrix_layout,char direct,char uplo,char diag,lapack_int m,lapack_int n,const lapack_complex_double * a,lapack_int lda)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851090"></a>

## OCIO_NAMESPACE::ColorSpaceMenuParameters::Create

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 107 · prototype

```
ColorSpaceMenuParametersRcPtr OCIO_NAMESPACE::ColorSpaceMenuParameters::Create(ConstConfigRcPtr config)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851091"></a>

## OCIO_NAMESPACE::ColorSpaceMenuParameters::setConfig

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 109 · prototype

```
void OCIO_NAMESPACE::ColorSpaceMenuParameters::setConfig(ConstConfigRcPtr config)
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851092"></a>

## OCIO_NAMESPACE::ColorSpaceMenuParameters::getConfig

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 110 · prototype

```
ConstConfigRcPtr OCIO_NAMESPACE::ColorSpaceMenuParameters::getConfig() const
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851093"></a>

## OCIO_NAMESPACE::ColorSpaceMenuParameters::setRole

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 113 · prototype

```
void OCIO_NAMESPACE::ColorSpaceMenuParameters::setRole(const char * role)
```

Явное объявление · строки 113–113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851094"></a>

## OCIO_NAMESPACE::ColorSpaceMenuParameters::getRole

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 114 · prototype

```
const char * OCIO_NAMESPACE::ColorSpaceMenuParameters::getRole() const
```

Явное объявление · строки 114–114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851095"></a>

## OCIO_NAMESPACE::ColorSpaceMenuParameters::setIncludeColorSpaces

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 121 · prototype

```
void OCIO_NAMESPACE::ColorSpaceMenuParameters::setIncludeColorSpaces(bool include)
```

Явное объявление · строки 121–121

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851096"></a>

## OCIO_NAMESPACE::ColorSpaceMenuParameters::getIncludeColorSpaces

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 122 · prototype

```
bool OCIO_NAMESPACE::ColorSpaceMenuParameters::getIncludeColorSpaces() const
```

Явное объявление · строки 122–122

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851097"></a>

## OCIO_NAMESPACE::ColorSpaceMenuParameters::getSearchReferenceSpaceType

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 128 · prototype

```
SearchReferenceSpaceType OCIO_NAMESPACE::ColorSpaceMenuParameters::getSearchReferenceSpaceType() const
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851098"></a>

## OCIO_NAMESPACE::ColorSpaceMenuParameters::setSearchReferenceSpaceType

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 129 · prototype

```
void OCIO_NAMESPACE::ColorSpaceMenuParameters::setSearchReferenceSpaceType(SearchReferenceSpaceType colorSpaceType)
```

Явное объявление · строки 129–129

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851099"></a>

## OCIO_NAMESPACE::ColorSpaceMenuParameters::setIncludeNamedTransforms

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 135 · prototype

```
void OCIO_NAMESPACE::ColorSpaceMenuParameters::setIncludeNamedTransforms(bool include)
```

Явное объявление · строки 135–135

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851100"></a>

## OCIO_NAMESPACE::ColorSpaceMenuParameters::getIncludeNamedTransforms

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 136 · prototype

```
bool OCIO_NAMESPACE::ColorSpaceMenuParameters::getIncludeNamedTransforms() const
```

Явное объявление · строки 136–136

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851101"></a>

## OCIO_NAMESPACE::ColorSpaceMenuParameters::setTreatNoCategoryAsAny

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 143 · prototype

```
void OCIO_NAMESPACE::ColorSpaceMenuParameters::setTreatNoCategoryAsAny(bool value)
```

Явное объявление · строки 143–143

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851102"></a>

## OCIO_NAMESPACE::ColorSpaceMenuParameters::getTreatNoCategoryAsAny

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 144 · prototype

```
bool OCIO_NAMESPACE::ColorSpaceMenuParameters::getTreatNoCategoryAsAny() const
```

Явное объявление · строки 144–144

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851103"></a>

## OCIO_NAMESPACE::ColorSpaceMenuParameters::setAppCategories

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 150 · prototype

```
void OCIO_NAMESPACE::ColorSpaceMenuParameters::setAppCategories(const char * appCategories)
```

Явное объявление · строки 150–150

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851104"></a>

## OCIO_NAMESPACE::ColorSpaceMenuParameters::getAppCategories

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 151 · prototype

```
const char * OCIO_NAMESPACE::ColorSpaceMenuParameters::getAppCategories() const
```

Явное объявление · строки 151–151

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851105"></a>

## OCIO_NAMESPACE::ColorSpaceMenuParameters::setEncodings

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 157 · prototype

```
void OCIO_NAMESPACE::ColorSpaceMenuParameters::setEncodings(const char * encodings)
```

Явное объявление · строки 157–157

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851106"></a>

## OCIO_NAMESPACE::ColorSpaceMenuParameters::getEncodings

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 158 · prototype

```
const char * OCIO_NAMESPACE::ColorSpaceMenuParameters::getEncodings() const
```

Явное объявление · строки 158–158

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851107"></a>

## OCIO_NAMESPACE::ColorSpaceMenuParameters::setUserCategories

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 165 · prototype

```
void OCIO_NAMESPACE::ColorSpaceMenuParameters::setUserCategories(const char * userCategories)
```

Явное объявление · строки 165–165

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851108"></a>

## OCIO_NAMESPACE::ColorSpaceMenuParameters::getUserCategories

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 166 · prototype

```
const char * OCIO_NAMESPACE::ColorSpaceMenuParameters::getUserCategories() const
```

Явное объявление · строки 166–166

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851109"></a>

## OCIO_NAMESPACE::ColorSpaceMenuParameters::setIncludeRoles

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 173 · prototype

```
void OCIO_NAMESPACE::ColorSpaceMenuParameters::setIncludeRoles(bool include)
```

Явное объявление · строки 173–173

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851110"></a>

## OCIO_NAMESPACE::ColorSpaceMenuParameters::getIncludeRoles

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 174 · prototype

```
bool OCIO_NAMESPACE::ColorSpaceMenuParameters::getIncludeRoles() const
```

Явное объявление · строки 174–174

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851111"></a>

## OCIO_NAMESPACE::ColorSpaceMenuParameters::addColorSpace

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 189 · prototype

```
void OCIO_NAMESPACE::ColorSpaceMenuParameters::addColorSpace(const char * name)
```

Явное объявление · строки 189–189

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851112"></a>

## OCIO_NAMESPACE::ColorSpaceMenuParameters::getNumAddedColorSpaces

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 191 · prototype

```
size_t OCIO_NAMESPACE::ColorSpaceMenuParameters::getNumAddedColorSpaces() const
```

Явное объявление · строки 191–191

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851113"></a>

## OCIO_NAMESPACE::ColorSpaceMenuParameters::getAddedColorSpace

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 192 · prototype

```
const char * OCIO_NAMESPACE::ColorSpaceMenuParameters::getAddedColorSpace(size_t index) const
```

Явное объявление · строки 192–192

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851114"></a>

## OCIO_NAMESPACE::ColorSpaceMenuParameters::clearAddedColorSpaces

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 193 · prototype

```
void OCIO_NAMESPACE::ColorSpaceMenuParameters::clearAddedColorSpaces()
```

Явное объявление · строки 193–193

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851115"></a>

## OCIO_NAMESPACE::ColorSpaceMenuParameters::~ColorSpaceMenuParameters

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 196 · prototype

```
OCIO_NAMESPACE::ColorSpaceMenuParameters::~ColorSpaceMenuParameters()
```

Явное объявление · строки 196–196

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1851116"></a>

## OCIO_NAMESPACE::operator <<

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 199 · prototype

```
OCIOEXPORT std::ostream & OCIO_NAMESPACE::operator <<(std::ostream &,const ColorSpaceMenuParameters &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851117"></a>

## OCIO_NAMESPACE::ColorSpaceMenuHelper::Create

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 229 · prototype

```
ColorSpaceMenuHelperRcPtr OCIO_NAMESPACE::ColorSpaceMenuHelper::Create(ConstColorSpaceMenuParametersRcPtr parameters)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851118"></a>

## OCIO_NAMESPACE::ColorSpaceMenuHelper::getNumColorSpaces

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 232 · prototype

```
size_t OCIO_NAMESPACE::ColorSpaceMenuHelper::getNumColorSpaces() const
```

Явное объявление · строки 232–232

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851119"></a>

## OCIO_NAMESPACE::ColorSpaceMenuHelper::getName

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 237 · prototype

```
const char * OCIO_NAMESPACE::ColorSpaceMenuHelper::getName(size_t idx) const
```

Явное объявление · строки 237–237

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851120"></a>

## OCIO_NAMESPACE::ColorSpaceMenuHelper::getUIName

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 242 · prototype

```
const char * OCIO_NAMESPACE::ColorSpaceMenuHelper::getUIName(size_t idx) const
```

Явное объявление · строки 242–242

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851121"></a>

## OCIO_NAMESPACE::ColorSpaceMenuHelper::getIndexFromName

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 248 · prototype

```
size_t OCIO_NAMESPACE::ColorSpaceMenuHelper::getIndexFromName(const char * name) const
```

Явное объявление · строки 248–248

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851122"></a>

## OCIO_NAMESPACE::ColorSpaceMenuHelper::getIndexFromUIName

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 249 · prototype

```
size_t OCIO_NAMESPACE::ColorSpaceMenuHelper::getIndexFromUIName(const char * name) const
```

Явное объявление · строки 249–249

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851123"></a>

## OCIO_NAMESPACE::ColorSpaceMenuHelper::getDescription

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 251 · prototype

```
const char * OCIO_NAMESPACE::ColorSpaceMenuHelper::getDescription(size_t idx) const
```

Явное объявление · строки 251–251

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851124"></a>

## OCIO_NAMESPACE::ColorSpaceMenuHelper::getFamily

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 252 · prototype

```
const char * OCIO_NAMESPACE::ColorSpaceMenuHelper::getFamily(size_t idx) const
```

Явное объявление · строки 252–252

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851125"></a>

## OCIO_NAMESPACE::ColorSpaceMenuHelper::getNumHierarchyLevels

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 258 · prototype

```
size_t OCIO_NAMESPACE::ColorSpaceMenuHelper::getNumHierarchyLevels(size_t idx) const
```

Явное объявление · строки 258–258

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851126"></a>

## OCIO_NAMESPACE::ColorSpaceMenuHelper::getHierarchyLevel

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 259 · prototype

```
const char * OCIO_NAMESPACE::ColorSpaceMenuHelper::getHierarchyLevel(size_t idx,size_t i) const
```

Явное объявление · строки 259–259

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851127"></a>

## OCIO_NAMESPACE::ColorSpaceMenuHelper::getNameFromUIName

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 262 · prototype

```
const char * OCIO_NAMESPACE::ColorSpaceMenuHelper::getNameFromUIName(const char * uiName) const
```

Явное объявление · строки 262–262

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851128"></a>

## OCIO_NAMESPACE::ColorSpaceMenuHelper::getUINameFromName

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 264 · prototype

```
const char * OCIO_NAMESPACE::ColorSpaceMenuHelper::getUINameFromName(const char * name) const
```

Явное объявление · строки 264–264

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851129"></a>

## OCIO_NAMESPACE::ColorSpaceMenuHelper::ColorSpaceMenuHelper

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 266 · prototype

```
OCIO_NAMESPACE::ColorSpaceMenuHelper::ColorSpaceMenuHelper(const ColorSpaceMenuHelper &)
```

Явное объявление · строки 266–266

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1851130"></a>

## OCIO_NAMESPACE::ColorSpaceMenuHelper::operator =

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 267 · prototype

```
ColorSpaceMenuHelper & OCIO_NAMESPACE::ColorSpaceMenuHelper::operator =(const ColorSpaceMenuHelper &)
```

Явное объявление · строки 267–267

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1851131"></a>

## OCIO_NAMESPACE::ColorSpaceMenuHelper::~ColorSpaceMenuHelper

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 270 · prototype

```
OCIO_NAMESPACE::ColorSpaceMenuHelper::~ColorSpaceMenuHelper()
```

Явное объявление · строки 270–270

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1851132"></a>

## OCIO_NAMESPACE::ColorSpaceMenuHelper::ColorSpaceMenuHelper

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 273 · prototype

```
OCIO_NAMESPACE::ColorSpaceMenuHelper::ColorSpaceMenuHelper()
```

Явное объявление · строки 273–273

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1851133"></a>

## OCIO_NAMESPACE::operator <<

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 276 · prototype

```
OCIOEXPORT std::ostream & OCIO_NAMESPACE::operator <<(std::ostream &,const ColorSpaceMenuHelper &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851134"></a>

## OCIO_NAMESPACE::ColorSpaceHelpers::AddColorSpace

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 287 · prototype

```
OCIOEXPORT void OCIO_NAMESPACE::ColorSpaceHelpers::AddColorSpace(ConfigRcPtr & config,const char * name,const char * transformFilePath,const char * categories,const char * connectionColorSpaceName)
```

Комментарий исходника

```
Add a new color space to the config instance. The output of the userTransform must be in the
specified connectionColorSpace.

Note: If the config does not already use categories, we do not add them since that would 
make a big change to how existing color spaces show up in menus.
```

<a id="sym-1851135"></a>

## OCIO_NAMESPACE::DisplayViewHelpers::GetProcessor

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 305 · prototype

```
OCIOEXPORT ConstProcessorRcPtr OCIO_NAMESPACE::DisplayViewHelpers::GetProcessor(const ConstConfigRcPtr & config,const ConstContextRcPtr & context,const char * workingName,const char * displayName,const char * viewName,const ConstMatrixTransformRcPtr & channelView,TransformDirection direction)
```

Комментарий исходника

```
Get the processor from the working color space to (display, view) pair (forward) or (display,
view) pair to working (inverse). The working color space name could be a role name or a color
space name. ChannelView can be empty. If not already present, each of these functions adds
ExposureContrastTransforms to enable changing exposure, contrast, and gamma after the processor
has been created using dynamic properties.
```

<a id="sym-1851136"></a>

## OCIO_NAMESPACE::DisplayViewHelpers::GetProcessor

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 313 · prototype

```
OCIOEXPORT ConstProcessorRcPtr OCIO_NAMESPACE::DisplayViewHelpers::GetProcessor(const ConstConfigRcPtr & config,const char * workingName,const char * displayName,const char * viewName,const ConstMatrixTransformRcPtr & channelView,TransformDirection direction)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851137"></a>

## OCIO_NAMESPACE::DisplayViewHelpers::GetIdentityProcessor

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 321 · prototype

```
OCIOEXPORT ConstProcessorRcPtr OCIO_NAMESPACE::DisplayViewHelpers::GetIdentityProcessor(const ConstConfigRcPtr & config)
```

Комментарий исходника

```
Get an identity processor containing only the ExposureContrastTransforms.
```

<a id="sym-1851138"></a>

## OCIO_NAMESPACE::DisplayViewHelpers::AddDisplayView

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 327 · prototype

```
OCIOEXPORT void OCIO_NAMESPACE::DisplayViewHelpers::AddDisplayView(ConfigRcPtr & config,const char * displayName,const char * viewName,const char * lookDefinition,const char * colorSpaceName,const char * colorSpaceFamily,const char * colorSpaceDescription,const char * categories,const char * transformFilePath,const char * connectionColorSpaceName)
```

Комментарий исходника

```
Add a new (display, view) pair and the new color space to a configuration instance.
The input to the userTransform must be in the specified connectionColorSpace.
```

<a id="sym-1851139"></a>

## OCIO_NAMESPACE::DisplayViewHelpers::RemoveDisplayView

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 342 · prototype

```
OCIOEXPORT void OCIO_NAMESPACE::DisplayViewHelpers::RemoveDisplayView(ConfigRcPtr & config,const char * displayName,const char * viewName)
```

Комментарий исходника

```
Remove a (display, view) pair including the associated color space (only if not used).
Note that the view is always removed but the display is only removed if empty.
```

<a id="sym-1851140"></a>

## OCIO_NAMESPACE::LegacyViewingPipeline::Create

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 378 · prototype

```
LegacyViewingPipelineRcPtr OCIO_NAMESPACE::LegacyViewingPipeline::Create()
```

Реализация для этой записи пока не установлена.

<a id="sym-1851141"></a>

## OCIO_NAMESPACE::LegacyViewingPipeline::getDisplayViewTransform

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 380 · prototype

```
ConstDisplayViewTransformRcPtr OCIO_NAMESPACE::LegacyViewingPipeline::getDisplayViewTransform() const
```

Явное объявление · строки 380–380

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851142"></a>

## OCIO_NAMESPACE::LegacyViewingPipeline::setDisplayViewTransform

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 381 · prototype

```
void OCIO_NAMESPACE::LegacyViewingPipeline::setDisplayViewTransform(const ConstDisplayViewTransformRcPtr & dt)
```

Явное объявление · строки 381–381

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851143"></a>

## OCIO_NAMESPACE::LegacyViewingPipeline::getLinearCC

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 383 · prototype

```
ConstTransformRcPtr OCIO_NAMESPACE::LegacyViewingPipeline::getLinearCC() const
```

Явное объявление · строки 383–383

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851144"></a>

## OCIO_NAMESPACE::LegacyViewingPipeline::setLinearCC

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 384 · prototype

```
void OCIO_NAMESPACE::LegacyViewingPipeline::setLinearCC(const ConstTransformRcPtr & cc)
```

Явное объявление · строки 384–384

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851145"></a>

## OCIO_NAMESPACE::LegacyViewingPipeline::getColorTimingCC

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 386 · prototype

```
ConstTransformRcPtr OCIO_NAMESPACE::LegacyViewingPipeline::getColorTimingCC() const
```

Явное объявление · строки 386–386

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851146"></a>

## OCIO_NAMESPACE::LegacyViewingPipeline::setColorTimingCC

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 387 · prototype

```
void OCIO_NAMESPACE::LegacyViewingPipeline::setColorTimingCC(const ConstTransformRcPtr & cc)
```

Явное объявление · строки 387–387

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851147"></a>

## OCIO_NAMESPACE::LegacyViewingPipeline::getChannelView

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 389 · prototype

```
ConstTransformRcPtr OCIO_NAMESPACE::LegacyViewingPipeline::getChannelView() const
```

Явное объявление · строки 389–389

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851148"></a>

## OCIO_NAMESPACE::LegacyViewingPipeline::setChannelView

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 390 · prototype

```
void OCIO_NAMESPACE::LegacyViewingPipeline::setChannelView(const ConstTransformRcPtr & transform)
```

Явное объявление · строки 390–390

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851149"></a>

## OCIO_NAMESPACE::LegacyViewingPipeline::getDisplayCC

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 392 · prototype

```
ConstTransformRcPtr OCIO_NAMESPACE::LegacyViewingPipeline::getDisplayCC() const
```

Явное объявление · строки 392–392

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851150"></a>

## OCIO_NAMESPACE::LegacyViewingPipeline::setDisplayCC

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 393 · prototype

```
void OCIO_NAMESPACE::LegacyViewingPipeline::setDisplayCC(const ConstTransformRcPtr & cc)
```

Явное объявление · строки 393–393

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851151"></a>

## OCIO_NAMESPACE::LegacyViewingPipeline::setLooksOverrideEnabled

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 399 · prototype

```
void OCIO_NAMESPACE::LegacyViewingPipeline::setLooksOverrideEnabled(bool enable)
```

Явное объявление · строки 399–399

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851152"></a>

## OCIO_NAMESPACE::LegacyViewingPipeline::getLooksOverrideEnabled

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 400 · prototype

```
bool OCIO_NAMESPACE::LegacyViewingPipeline::getLooksOverrideEnabled() const
```

Явное объявление · строки 400–400

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851153"></a>

## OCIO_NAMESPACE::LegacyViewingPipeline::setLooksOverride

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 415 · prototype

```
void OCIO_NAMESPACE::LegacyViewingPipeline::setLooksOverride(const char * looks)
```

Явное объявление · строки 415–415

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851154"></a>

## OCIO_NAMESPACE::LegacyViewingPipeline::getLooksOverride

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 416 · prototype

```
const char * OCIO_NAMESPACE::LegacyViewingPipeline::getLooksOverride() const
```

Явное объявление · строки 416–416

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851155"></a>

## OCIO_NAMESPACE::LegacyViewingPipeline::getProcessor

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 418 · prototype

```
ConstProcessorRcPtr OCIO_NAMESPACE::LegacyViewingPipeline::getProcessor(const ConstConfigRcPtr & config,const ConstContextRcPtr & context) const
```

Явное объявление · строки 418–418

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851156"></a>

## OCIO_NAMESPACE::LegacyViewingPipeline::getProcessor

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 421 · prototype

```
ConstProcessorRcPtr OCIO_NAMESPACE::LegacyViewingPipeline::getProcessor(const ConstConfigRcPtr & config) const
```

Явное объявление · строки 421–421

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851157"></a>

## OCIO_NAMESPACE::LegacyViewingPipeline::LegacyViewingPipeline

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 423 · prototype

```
OCIO_NAMESPACE::LegacyViewingPipeline::LegacyViewingPipeline(const LegacyViewingPipeline &)
```

Явное объявление · строки 423–423

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1851158"></a>

## OCIO_NAMESPACE::LegacyViewingPipeline::operator =

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 424 · prototype

```
LegacyViewingPipeline & OCIO_NAMESPACE::LegacyViewingPipeline::operator =(const LegacyViewingPipeline &)
```

Явное объявление · строки 424–424

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1851159"></a>

## OCIO_NAMESPACE::LegacyViewingPipeline::~LegacyViewingPipeline

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 427 · prototype

```
OCIO_NAMESPACE::LegacyViewingPipeline::~LegacyViewingPipeline()
```

Явное объявление · строки 427–427

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1851160"></a>

## OCIO_NAMESPACE::LegacyViewingPipeline::LegacyViewingPipeline

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 430 · prototype

```
OCIO_NAMESPACE::LegacyViewingPipeline::LegacyViewingPipeline()
```

Явное объявление · строки 430–430

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1851161"></a>

## OCIO_NAMESPACE::operator <<

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 433 · prototype

```
OCIOEXPORT std::ostream & OCIO_NAMESPACE::operator <<(std::ostream &,const LegacyViewingPipeline &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851162"></a>

## OCIO_NAMESPACE::MixingSlider::setSliderMinEdge

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 458 · prototype

```
void OCIO_NAMESPACE::MixingSlider::setSliderMinEdge(float sliderMixingMinEdge)
```

Явное объявление · строки 458–458

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851163"></a>

## OCIO_NAMESPACE::MixingSlider::getSliderMinEdge

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 461 · prototype

```
float OCIO_NAMESPACE::MixingSlider::getSliderMinEdge() const
```

Явное объявление · строки 461–461

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851164"></a>

## OCIO_NAMESPACE::MixingSlider::setSliderMaxEdge

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 464 · prototype

```
void OCIO_NAMESPACE::MixingSlider::setSliderMaxEdge(float sliderMixingMaxEdge)
```

Явное объявление · строки 464–464

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851165"></a>

## OCIO_NAMESPACE::MixingSlider::getSliderMaxEdge

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 467 · prototype

```
float OCIO_NAMESPACE::MixingSlider::getSliderMaxEdge() const
```

Явное объявление · строки 467–467

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851166"></a>

## OCIO_NAMESPACE::MixingSlider::sliderToMixing

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 470 · prototype

```
float OCIO_NAMESPACE::MixingSlider::sliderToMixing(float sliderUnits) const
```

Явное объявление · строки 470–470

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851167"></a>

## OCIO_NAMESPACE::MixingSlider::mixingToSlider

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 473 · prototype

```
float OCIO_NAMESPACE::MixingSlider::mixingToSlider(float mixingUnits) const
```

Явное объявление · строки 473–473

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851168"></a>

## OCIO_NAMESPACE::MixingSlider::MixingSlider

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 475 · prototype

```
OCIO_NAMESPACE::MixingSlider::MixingSlider(const MixingSlider &)
```

Явное объявление · строки 475–475

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1851169"></a>

## OCIO_NAMESPACE::MixingSlider::operator =

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 476 · prototype

```
MixingSlider & OCIO_NAMESPACE::MixingSlider::operator =(const MixingSlider &)
```

Явное объявление · строки 476–476

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1851170"></a>

## OCIO_NAMESPACE::MixingSlider::~MixingSlider

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 479 · prototype

```
OCIO_NAMESPACE::MixingSlider::~MixingSlider()
```

Явное объявление · строки 479–479

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1851171"></a>

## OCIO_NAMESPACE::MixingSlider::MixingSlider

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 482 · prototype

```
OCIO_NAMESPACE::MixingSlider::MixingSlider()
```

Явное объявление · строки 482–482

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1851172"></a>

## OCIO_NAMESPACE::operator <<

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 485 · prototype

```
OCIOEXPORT std::ostream & OCIO_NAMESPACE::operator <<(std::ostream &,const MixingSlider &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851173"></a>

## OCIO_NAMESPACE::MixingColorSpaceManager::Create

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 494 · prototype

```
MixingColorSpaceManagerRcPtr OCIO_NAMESPACE::MixingColorSpaceManager::Create(ConstConfigRcPtr & config)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851174"></a>

## OCIO_NAMESPACE::MixingColorSpaceManager::getNumMixingSpaces

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 497 · prototype

```
size_t OCIO_NAMESPACE::MixingColorSpaceManager::getNumMixingSpaces() const
```

Явное объявление · строки 497–497

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851175"></a>

## OCIO_NAMESPACE::MixingColorSpaceManager::getMixingSpaceUIName

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 498 · prototype

```
const char * OCIO_NAMESPACE::MixingColorSpaceManager::getMixingSpaceUIName(size_t idx) const
```

Явное объявление · строки 498–498

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851176"></a>

## OCIO_NAMESPACE::MixingColorSpaceManager::getSelectedMixingSpaceIdx

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 499 · prototype

```
size_t OCIO_NAMESPACE::MixingColorSpaceManager::getSelectedMixingSpaceIdx() const
```

Явное объявление · строки 499–499

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851177"></a>

## OCIO_NAMESPACE::MixingColorSpaceManager::setSelectedMixingSpaceIdx

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 500 · prototype

```
void OCIO_NAMESPACE::MixingColorSpaceManager::setSelectedMixingSpaceIdx(size_t idx)
```

Явное объявление · строки 500–500

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851178"></a>

## OCIO_NAMESPACE::MixingColorSpaceManager::setSelectedMixingSpace

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 501 · prototype

```
void OCIO_NAMESPACE::MixingColorSpaceManager::setSelectedMixingSpace(const char * mixingSpace)
```

Явное объявление · строки 501–501

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851179"></a>

## OCIO_NAMESPACE::MixingColorSpaceManager::isPerceptuallyUniform

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 503 · prototype

```
bool OCIO_NAMESPACE::MixingColorSpaceManager::isPerceptuallyUniform() const
```

Явное объявление · строки 503–503

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851180"></a>

## OCIO_NAMESPACE::MixingColorSpaceManager::getNumMixingEncodings

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 506 · prototype

```
size_t OCIO_NAMESPACE::MixingColorSpaceManager::getNumMixingEncodings() const
```

Явное объявление · строки 506–506

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851181"></a>

## OCIO_NAMESPACE::MixingColorSpaceManager::getMixingEncodingName

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 507 · prototype

```
const char * OCIO_NAMESPACE::MixingColorSpaceManager::getMixingEncodingName(size_t idx) const
```

Явное объявление · строки 507–507

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851182"></a>

## OCIO_NAMESPACE::MixingColorSpaceManager::getSelectedMixingEncodingIdx

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 508 · prototype

```
size_t OCIO_NAMESPACE::MixingColorSpaceManager::getSelectedMixingEncodingIdx() const
```

Явное объявление · строки 508–508

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851183"></a>

## OCIO_NAMESPACE::MixingColorSpaceManager::setSelectedMixingEncodingIdx

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 509 · prototype

```
void OCIO_NAMESPACE::MixingColorSpaceManager::setSelectedMixingEncodingIdx(size_t idx)
```

Явное объявление · строки 509–509

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851184"></a>

## OCIO_NAMESPACE::MixingColorSpaceManager::setSelectedMixingEncoding

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 510 · prototype

```
void OCIO_NAMESPACE::MixingColorSpaceManager::setSelectedMixingEncoding(const char * mixingEncoding)
```

Явное объявление · строки 510–510

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851185"></a>

## OCIO_NAMESPACE::MixingColorSpaceManager::refresh

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 513 · prototype

```
void OCIO_NAMESPACE::MixingColorSpaceManager::refresh(ConstConfigRcPtr config)
```

Явное объявление · строки 513–513

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851186"></a>

## OCIO_NAMESPACE::MixingColorSpaceManager::getProcessor

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 515 · prototype

```
ConstProcessorRcPtr OCIO_NAMESPACE::MixingColorSpaceManager::getProcessor(const char * workingName,const char * displayName,const char * viewName,TransformDirection direction) const
```

Явное объявление · строки 515–515

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851187"></a>

## OCIO_NAMESPACE::MixingColorSpaceManager::getSlider

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 520 · prototype

```
MixingSlider & OCIO_NAMESPACE::MixingColorSpaceManager::getSlider()
```

Явное объявление · строки 520–520

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851188"></a>

## OCIO_NAMESPACE::MixingColorSpaceManager::getSlider

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 521 · prototype

```
MixingSlider & OCIO_NAMESPACE::MixingColorSpaceManager::getSlider(float sliderMixingMinEdge,float sliderMixingMaxEdge)
```

Явное объявление · строки 521–521

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851189"></a>

## OCIO_NAMESPACE::MixingColorSpaceManager::MixingColorSpaceManager

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 524 · prototype

```
OCIO_NAMESPACE::MixingColorSpaceManager::MixingColorSpaceManager(const MixingColorSpaceManager &)
```

Явное объявление · строки 524–524

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1851190"></a>

## OCIO_NAMESPACE::MixingColorSpaceManager::operator =

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 525 · prototype

```
MixingColorSpaceManager & OCIO_NAMESPACE::MixingColorSpaceManager::operator =(const MixingColorSpaceManager &)
```

Явное объявление · строки 525–525

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1851191"></a>

## OCIO_NAMESPACE::MixingColorSpaceManager::~MixingColorSpaceManager

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 528 · prototype

```
OCIO_NAMESPACE::MixingColorSpaceManager::~MixingColorSpaceManager()
```

Явное объявление · строки 528–528

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1851192"></a>

## OCIO_NAMESPACE::MixingColorSpaceManager::MixingColorSpaceManager

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 531 · prototype

```
OCIO_NAMESPACE::MixingColorSpaceManager::MixingColorSpaceManager()
```

Явное объявление · строки 531–531

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1851193"></a>

## OCIO_NAMESPACE::operator <<

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 534 · prototype

```
OCIOEXPORT std::ostream & OCIO_NAMESPACE::operator <<(std::ostream &,const MixingColorSpaceManager &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851194"></a>

## OCIO_NAMESPACE::ConfigMergingParameters::Create

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 563 · prototype

```
ConfigMergingParametersRcPtr OCIO_NAMESPACE::ConfigMergingParameters::Create()
```

Реализация для этой записи пока не установлена.

<a id="sym-1851195"></a>

## OCIO_NAMESPACE::ConfigMergingParameters::createEditableCopy

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 565 · prototype

```
ConfigMergingParametersRcPtr OCIO_NAMESPACE::ConfigMergingParameters::createEditableCopy() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851196"></a>

## OCIO_NAMESPACE::ConfigMergingParameters::setBaseConfigName

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 569 · prototype

```
void OCIO_NAMESPACE::ConfigMergingParameters::setBaseConfigName(const char * baseConfig)
```

Комментарий исходника

```
Set the file name of the base config. This is used along with the search path of
the ConfigMerger object.
```

<a id="sym-1851197"></a>

## OCIO_NAMESPACE::ConfigMergingParameters::getBaseConfigName

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 570 · prototype

```
const char * OCIO_NAMESPACE::ConfigMergingParameters::getBaseConfigName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851198"></a>

## OCIO_NAMESPACE::ConfigMergingParameters::setInputConfigName

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 574 · prototype

```
void OCIO_NAMESPACE::ConfigMergingParameters::setInputConfigName(const char * inputConfig)
```

Комментарий исходника

```
Set the file name of the input config. This is used along with the search path of
the ConfigMerger object.
```

<a id="sym-1851199"></a>

## OCIO_NAMESPACE::ConfigMergingParameters::getInputConfigName

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 575 · prototype

```
const char * OCIO_NAMESPACE::ConfigMergingParameters::getInputConfigName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851200"></a>

## OCIO_NAMESPACE::ConfigMergingParameters::setOutputName

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 579 · prototype

```
void OCIO_NAMESPACE::ConfigMergingParameters::setOutputName(const char * outputName)
```

Комментарий исходника

```
Set a name to use for this merger. This may be used as the input or base config name
in subsequent mergers.
```

<a id="sym-1851201"></a>

## OCIO_NAMESPACE::ConfigMergingParameters::getOutputName

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 580 · prototype

```
const char * OCIO_NAMESPACE::ConfigMergingParameters::getOutputName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851202"></a>

## OCIO_NAMESPACE::ConfigMergingParameters::setDefaultStrategy

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 587 · prototype

```
void OCIO_NAMESPACE::ConfigMergingParameters::setDefaultStrategy(const ConfigMergingParameters::MergeStrategies strategy)
```

Комментарий исходника

```
Set the default strategy. This will be used if the strategy for a given config section
is not set, and will be used for basic attributes such as the config description.
Default = STRATEGY_PREFER_INPUT.
```

<a id="sym-1851203"></a>

## OCIO_NAMESPACE::ConfigMergingParameters::getDefaultStrategy

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 588 · prototype

```
ConfigMergingParameters::MergeStrategies OCIO_NAMESPACE::ConfigMergingParameters::getDefaultStrategy() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851204"></a>

## OCIO_NAMESPACE::ConfigMergingParameters::setInputFamilyPrefix

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 592 · prototype

```
void OCIO_NAMESPACE::ConfigMergingParameters::setInputFamilyPrefix(const char * prefix)
```

Комментарий исходника

```
Set a prefix to add to the family of input config items. (It must use '/' as the
separator and will be replaced by the actual family separator of the config.)
```

<a id="sym-1851205"></a>

## OCIO_NAMESPACE::ConfigMergingParameters::getInputFamilyPrefix

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 593 · prototype

```
const char * OCIO_NAMESPACE::ConfigMergingParameters::getInputFamilyPrefix() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851206"></a>

## OCIO_NAMESPACE::ConfigMergingParameters::setBaseFamilyPrefix

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 597 · prototype

```
void OCIO_NAMESPACE::ConfigMergingParameters::setBaseFamilyPrefix(const char * prefix)
```

Комментарий исходника

```
Set a prefix to add to the family of base config items. (It must use '/' as the
separator and will be replaced by the actual family separator of the config.)
```

<a id="sym-1851207"></a>

## OCIO_NAMESPACE::ConfigMergingParameters::getBaseFamilyPrefix

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 598 · prototype

```
const char * OCIO_NAMESPACE::ConfigMergingParameters::getBaseFamilyPrefix() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851208"></a>

## OCIO_NAMESPACE::ConfigMergingParameters::setInputFirst

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 602 · prototype

```
void OCIO_NAMESPACE::ConfigMergingParameters::setInputFirst(bool enabled)
```

Комментарий исходника

```
If true, items from the input config will be higher in the file than those of the
base config. Default = true.
```

<a id="sym-1851209"></a>

## OCIO_NAMESPACE::ConfigMergingParameters::isInputFirst

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 603 · prototype

```
bool OCIO_NAMESPACE::ConfigMergingParameters::isInputFirst() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851210"></a>

## OCIO_NAMESPACE::ConfigMergingParameters::setErrorOnConflict

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 607 · prototype

```
void OCIO_NAMESPACE::ConfigMergingParameters::setErrorOnConflict(bool enabled)
```

Комментарий исходника

```
If true, throw an exception rather than log a warning when a conflict is detected.
Default = false.
```

<a id="sym-1851211"></a>

## OCIO_NAMESPACE::ConfigMergingParameters::isErrorOnConflict

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 608 · prototype

```
bool OCIO_NAMESPACE::ConfigMergingParameters::isErrorOnConflict() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851212"></a>

## OCIO_NAMESPACE::ConfigMergingParameters::setAvoidDuplicates

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 613 · prototype

```
void OCIO_NAMESPACE::ConfigMergingParameters::setAvoidDuplicates(bool enabled)
```

Комментарий исходника

```
If true, a color space from the input config is compared against those of the base
config. If it is mathematically equivalent, it is not added. Instead, its name and
aliases are added to the original color space. Default = true.
```

<a id="sym-1851213"></a>

## OCIO_NAMESPACE::ConfigMergingParameters::isAvoidDuplicates

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 614 · prototype

```
bool OCIO_NAMESPACE::ConfigMergingParameters::isAvoidDuplicates() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851214"></a>

## OCIO_NAMESPACE::ConfigMergingParameters::setAdjustInputReferenceSpace

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 620 · prototype

```
void OCIO_NAMESPACE::ConfigMergingParameters::setAdjustInputReferenceSpace(bool enabled)
```

Комментарий исходника

```
If true, the reference spaces of the base and input config are compared and color
spaces from the input config will be adjusted to use the reference space of the base.
If the interchange roles are not set, heuristics will be used to try and determine
the reference space. Default = true.
```

<a id="sym-1851215"></a>

## OCIO_NAMESPACE::ConfigMergingParameters::isAdjustInputReferenceSpace

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 621 · prototype

```
bool OCIO_NAMESPACE::ConfigMergingParameters::isAdjustInputReferenceSpace() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851216"></a>

## OCIO_NAMESPACE::ConfigMergingParameters::setName

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 626 · prototype

```
void OCIO_NAMESPACE::ConfigMergingParameters::setName(const char * mergedConfigName)
```

Комментарий исходника

```
Override the name of the merged config.
```

<a id="sym-1851217"></a>

## OCIO_NAMESPACE::ConfigMergingParameters::getName

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 627 · prototype

```
const char * OCIO_NAMESPACE::ConfigMergingParameters::getName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851218"></a>

## OCIO_NAMESPACE::ConfigMergingParameters::setDescription

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 630 · prototype

```
void OCIO_NAMESPACE::ConfigMergingParameters::setDescription(const char * mergedConfigDesc)
```

Комментарий исходника

```
Override the description of the merged config.
```

<a id="sym-1851219"></a>

## OCIO_NAMESPACE::ConfigMergingParameters::getDescription

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 631 · prototype

```
const char * OCIO_NAMESPACE::ConfigMergingParameters::getDescription() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851220"></a>

## OCIO_NAMESPACE::ConfigMergingParameters::addEnvironmentVar

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 634 · prototype

```
void OCIO_NAMESPACE::ConfigMergingParameters::addEnvironmentVar(const char * name,const char * defaultValue)
```

Комментарий исходника

```
Override a context variable in the merged config.
```

<a id="sym-1851221"></a>

## OCIO_NAMESPACE::ConfigMergingParameters::getNumEnvironmentVars

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 636 · prototype

```
int OCIO_NAMESPACE::ConfigMergingParameters::getNumEnvironmentVars() const
```

Комментарий исходника

```
Get the number of context variable overrides.
```

<a id="sym-1851222"></a>

## OCIO_NAMESPACE::ConfigMergingParameters::getEnvironmentVar

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 637 · prototype

```
const char * OCIO_NAMESPACE::ConfigMergingParameters::getEnvironmentVar(int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851223"></a>

## OCIO_NAMESPACE::ConfigMergingParameters::getEnvironmentVarValue

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 638 · prototype

```
const char * OCIO_NAMESPACE::ConfigMergingParameters::getEnvironmentVarValue(int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851224"></a>

## OCIO_NAMESPACE::ConfigMergingParameters::setSearchPath

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 641 · prototype

```
void OCIO_NAMESPACE::ConfigMergingParameters::setSearchPath(const char * path)
```

Комментарий исходника

```
Override the search_path of the merged config.
```

<a id="sym-1851225"></a>

## OCIO_NAMESPACE::ConfigMergingParameters::addSearchPath

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 642 · prototype

```
void OCIO_NAMESPACE::ConfigMergingParameters::addSearchPath(const char * path)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851226"></a>

## OCIO_NAMESPACE::ConfigMergingParameters::getSearchPath

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 643 · prototype

```
const char * OCIO_NAMESPACE::ConfigMergingParameters::getSearchPath() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851227"></a>

## OCIO_NAMESPACE::ConfigMergingParameters::setActiveDisplays

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 646 · prototype

```
void OCIO_NAMESPACE::ConfigMergingParameters::setActiveDisplays(const char * displays)
```

Комментарий исходника

```
Override the active_displays of the merged config.
```

<a id="sym-1851228"></a>

## OCIO_NAMESPACE::ConfigMergingParameters::getActiveDisplays

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 647 · prototype

```
const char * OCIO_NAMESPACE::ConfigMergingParameters::getActiveDisplays() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851229"></a>

## OCIO_NAMESPACE::ConfigMergingParameters::setActiveViews

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 650 · prototype

```
void OCIO_NAMESPACE::ConfigMergingParameters::setActiveViews(const char * views)
```

Комментарий исходника

```
Override the active_views of the merged config.
```

<a id="sym-1851230"></a>

## OCIO_NAMESPACE::ConfigMergingParameters::getActiveViews

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 651 · prototype

```
const char * OCIO_NAMESPACE::ConfigMergingParameters::getActiveViews() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851231"></a>

## OCIO_NAMESPACE::ConfigMergingParameters::setInactiveColorSpaces

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 654 · prototype

```
void OCIO_NAMESPACE::ConfigMergingParameters::setInactiveColorSpaces(const char * colorspaces)
```

Комментарий исходника

```
Override the inactive_colorspaces of the merged config.
```

<a id="sym-1851232"></a>

## OCIO_NAMESPACE::ConfigMergingParameters::getInactiveColorSpaces

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 655 · prototype

```
const char * OCIO_NAMESPACE::ConfigMergingParameters::getInactiveColorSpaces() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851233"></a>

## OCIO_NAMESPACE::ConfigMergingParameters::setRoles

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 660 · prototype

```
void OCIO_NAMESPACE::ConfigMergingParameters::setRoles(MergeStrategies strategy)
```

Комментарий исходника

```
Set the merge strategy for the roles section.
```

<a id="sym-1851234"></a>

## OCIO_NAMESPACE::ConfigMergingParameters::getRoles

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 661 · prototype

```
MergeStrategies OCIO_NAMESPACE::ConfigMergingParameters::getRoles() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851235"></a>

## OCIO_NAMESPACE::ConfigMergingParameters::setFileRules

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 664 · prototype

```
void OCIO_NAMESPACE::ConfigMergingParameters::setFileRules(MergeStrategies strategy)
```

Комментарий исходника

```
Set the merge strategy for the file_rules section.
```

<a id="sym-1851236"></a>

## OCIO_NAMESPACE::ConfigMergingParameters::getFileRules

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 665 · prototype

```
MergeStrategies OCIO_NAMESPACE::ConfigMergingParameters::getFileRules() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851237"></a>

## OCIO_NAMESPACE::ConfigMergingParameters::setDisplayViews

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 670 · prototype

```
void OCIO_NAMESPACE::ConfigMergingParameters::setDisplayViews(MergeStrategies strategy)
```

Комментарий исходника

```
Set the merge strategy for the displays/views section.
This includes shared_views, displays, viewing_rules,
virtual_display, active_display, and active_views.
```

<a id="sym-1851238"></a>

## OCIO_NAMESPACE::ConfigMergingParameters::getDisplayViews

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 671 · prototype

```
MergeStrategies OCIO_NAMESPACE::ConfigMergingParameters::getDisplayViews() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851239"></a>

## OCIO_NAMESPACE::ConfigMergingParameters::setViewTransforms

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 675 · prototype

```
void OCIO_NAMESPACE::ConfigMergingParameters::setViewTransforms(MergeStrategies strategy)
```

Комментарий исходника

```
Set the merge strategy for the view_transforms section.
This includes the view_transforms and default_view_transform.
```

<a id="sym-1851240"></a>

## OCIO_NAMESPACE::ConfigMergingParameters::getViewTransforms

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 676 · prototype

```
MergeStrategies OCIO_NAMESPACE::ConfigMergingParameters::getViewTransforms() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851241"></a>

## OCIO_NAMESPACE::ConfigMergingParameters::setLooks

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 679 · prototype

```
void OCIO_NAMESPACE::ConfigMergingParameters::setLooks(MergeStrategies strategy)
```

Комментарий исходника

```
Set the merge strategy for the looks section.
```

<a id="sym-1851242"></a>

## OCIO_NAMESPACE::ConfigMergingParameters::getLooks

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 680 · prototype

```
MergeStrategies OCIO_NAMESPACE::ConfigMergingParameters::getLooks() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851243"></a>

## OCIO_NAMESPACE::ConfigMergingParameters::setColorspaces

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 685 · prototype

```
void OCIO_NAMESPACE::ConfigMergingParameters::setColorspaces(MergeStrategies strategy)
```

Комментарий исходника

```
Set the merge strategy for the color spaces section.
This includes colorspaces, display_colorspaces, environment, search_path,
family_separator, and inactive_colorspaces.
```

<a id="sym-1851244"></a>

## OCIO_NAMESPACE::ConfigMergingParameters::getColorspaces

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 686 · prototype

```
MergeStrategies OCIO_NAMESPACE::ConfigMergingParameters::getColorspaces() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851245"></a>

## OCIO_NAMESPACE::ConfigMergingParameters::setNamedTransforms

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 689 · prototype

```
void OCIO_NAMESPACE::ConfigMergingParameters::setNamedTransforms(MergeStrategies strategy)
```

Комментарий исходника

```
Set the merge strategy for the named_transforms section.
```

<a id="sym-1851246"></a>

## OCIO_NAMESPACE::ConfigMergingParameters::getNamedTransforms

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 690 · prototype

```
MergeStrategies OCIO_NAMESPACE::ConfigMergingParameters::getNamedTransforms() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851247"></a>

## OCIO_NAMESPACE::ConfigMergingParameters::ConfigMergingParameters

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 692 · prototype

```
OCIO_NAMESPACE::ConfigMergingParameters::ConfigMergingParameters(const ConfigMergingParameters &)
```

Явное объявление · строки 692–692

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1851248"></a>

## OCIO_NAMESPACE::ConfigMergingParameters::operator =

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 693 · prototype

```
ConfigMergingParameters & OCIO_NAMESPACE::ConfigMergingParameters::operator =(const ConfigMergingParameters &)
```

Явное объявление · строки 693–693

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1851249"></a>

## OCIO_NAMESPACE::ConfigMergingParameters::~ConfigMergingParameters

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 696 · prototype

```
OCIO_NAMESPACE::ConfigMergingParameters::~ConfigMergingParameters()
```

Комментарий исходника

```
Do not use (needed only for pybind11).
```

<a id="sym-1851250"></a>

## OCIO_NAMESPACE::ConfigMergingParameters::ConfigMergingParameters

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 699 · prototype

```
OCIO_NAMESPACE::ConfigMergingParameters::ConfigMergingParameters()
```

Вхождение вызова · строки 699–699

```
699 В теле другой функции вызывается ConfigMergingParameters(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1851251"></a>

## OCIO_NAMESPACE::ConfigMergingParameters::deleter

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 701 · prototype

```
void OCIO_NAMESPACE::ConfigMergingParameters::deleter(ConfigMergingParameters * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851252"></a>

## OCIO_NAMESPACE::ConfigMergingParameters::getImpl

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 705 · function

```
Impl * OCIO_NAMESPACE::ConfigMergingParameters::getImpl()
```

AST · строки 705–705

```
705 Возвращает m_impl
```

<a id="sym-1851253"></a>

## OCIO_NAMESPACE::ConfigMergingParameters::getImpl

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 706 · function

```
const Impl * OCIO_NAMESPACE::ConfigMergingParameters::getImpl() const
```

AST · строки 706–706

```
706 Возвращает m_impl
```

<a id="sym-1851254"></a>

## OCIO_NAMESPACE::operator <<

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 709 · prototype

```
OCIOEXPORT std::ostream & OCIO_NAMESPACE::operator <<(std::ostream &,const ConfigMergingParameters &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851255"></a>

## OCIO_NAMESPACE::ConfigMerger::Create

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 779 · prototype

```
ConfigMergerRcPtr OCIO_NAMESPACE::ConfigMerger::Create()
```

Реализация для этой записи пока не установлена.

<a id="sym-1851256"></a>

## OCIO_NAMESPACE::ConfigMerger::CreateFromFile

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 782 · prototype

```
ConstConfigMergerRcPtr OCIO_NAMESPACE::ConfigMerger::CreateFromFile(const char * filepath)
```

Комментарий исходника

```
Create by parsing an OCIOM file.
```

<a id="sym-1851257"></a>

## OCIO_NAMESPACE::ConfigMerger::createEditableCopy

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 784 · prototype

```
ConfigMergerRcPtr OCIO_NAMESPACE::ConfigMerger::createEditableCopy() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851258"></a>

## OCIO_NAMESPACE::ConfigMerger::setSearchPath

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 788 · prototype

```
void OCIO_NAMESPACE::ConfigMerger::setSearchPath(const char * path)
```

Комментарий исходника

```
These search paths are used to locate the input and base config.
Set the entire search path. The ':' character is used to separate paths.
```

<a id="sym-1851259"></a>

## OCIO_NAMESPACE::ConfigMerger::addSearchPath

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 790 · prototype

```
void OCIO_NAMESPACE::ConfigMerger::addSearchPath(const char * path)
```

Комментарий исходника

```
Add a single path to the search paths.
```

<a id="sym-1851260"></a>

## OCIO_NAMESPACE::ConfigMerger::getNumSearchPaths

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 792 · prototype

```
int OCIO_NAMESPACE::ConfigMerger::getNumSearchPaths() const
```

Комментарий исходника

```
Get the number of search paths.
```

<a id="sym-1851261"></a>

## OCIO_NAMESPACE::ConfigMerger::getSearchPath

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 793 · prototype

```
const char * OCIO_NAMESPACE::ConfigMerger::getSearchPath(int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851262"></a>

## OCIO_NAMESPACE::ConfigMerger::setWorkingDir

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 802 · prototype

```
void OCIO_NAMESPACE::ConfigMerger::setWorkingDir(const char * dirname)
```

Комментарий исходника

```
\brief Set the home directory used to resolve relative search paths.

The working directory defaults to the location of the OCIOM file. It is used to convert
any relative paths to absolute. If no search paths have been set, the working directory
will be used as the fallback search path.
```

<a id="sym-1851263"></a>

## OCIO_NAMESPACE::ConfigMerger::getWorkingDir

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 803 · prototype

```
const char * OCIO_NAMESPACE::ConfigMerger::getWorkingDir() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851264"></a>

## OCIO_NAMESPACE::ConfigMerger::getParams

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 806 · prototype

```
ConfigMergingParametersRcPtr OCIO_NAMESPACE::ConfigMerger::getParams(int index) const
```

Комментарий исходника

```
Get the parameters for one of the merges. Returns null if index is out of range.
```

<a id="sym-1851265"></a>

## OCIO_NAMESPACE::ConfigMerger::getNumConfigMergingParameters

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 807 · prototype

```
int OCIO_NAMESPACE::ConfigMerger::getNumConfigMergingParameters() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851266"></a>

## OCIO_NAMESPACE::ConfigMerger::addParams

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 808 · prototype

```
void OCIO_NAMESPACE::ConfigMerger::addParams(ConfigMergingParametersRcPtr params)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851267"></a>

## OCIO_NAMESPACE::ConfigMerger::mergeConfigs

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 819 · prototype

```
ConstConfigMergerRcPtr OCIO_NAMESPACE::ConfigMerger::mergeConfigs() const
```

Комментарий исходника

```
\brief Execute the merge(s) based on the merger object.

Execute the merge(s) based on the merger object that was previously populated by using 
ConfigMerger::CreateFromFile or created from scratch by using ConfigMerger::Create() and 
programmatically configuring it.

\return a merger object (call getMergedConfig to obtain the result)
```

<a id="sym-1851268"></a>

## OCIO_NAMESPACE::ConfigMerger::getMergedConfig

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 822 · prototype

```
ConstConfigRcPtr OCIO_NAMESPACE::ConfigMerger::getMergedConfig() const
```

Комментарий исходника

```
Get the final merged config.
```

<a id="sym-1851269"></a>

## OCIO_NAMESPACE::ConfigMerger::getMergedConfig

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 825 · prototype

```
ConstConfigRcPtr OCIO_NAMESPACE::ConfigMerger::getMergedConfig(int index) const
```

Комментарий исходника

```
Get one of the merged configs (if there are a series of merges).  Returns null
if index is out of range.
```

<a id="sym-1851270"></a>

## OCIO_NAMESPACE::ConfigMerger::getNumMergedConfigs

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 826 · prototype

```
int OCIO_NAMESPACE::ConfigMerger::getNumMergedConfigs() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851271"></a>

## OCIO_NAMESPACE::ConfigMerger::serialize

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 829 · prototype

```
void OCIO_NAMESPACE::ConfigMerger::serialize(std::ostream & os) const
```

Комментарий исходника

```
Serialize to the OCIOM file format.
```

<a id="sym-1851272"></a>

## OCIO_NAMESPACE::ConfigMerger::setVersion

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 832 · prototype

```
void OCIO_NAMESPACE::ConfigMerger::setVersion(unsigned int major,unsigned int minor)
```

Комментарий исходника

```
Set the version of the OCIOM file format.
```

<a id="sym-1851273"></a>

## OCIO_NAMESPACE::ConfigMerger::getMajorVersion

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 833 · prototype

```
unsigned int OCIO_NAMESPACE::ConfigMerger::getMajorVersion() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851274"></a>

## OCIO_NAMESPACE::ConfigMerger::getMinorVersion

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 834 · prototype

```
unsigned int OCIO_NAMESPACE::ConfigMerger::getMinorVersion() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851275"></a>

## OCIO_NAMESPACE::ConfigMerger::ConfigMerger

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 836 · prototype

```
OCIO_NAMESPACE::ConfigMerger::ConfigMerger(const ConfigMerger &)
```

Явное объявление · строки 836–836

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1851276"></a>

## OCIO_NAMESPACE::ConfigMerger::operator =

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 837 · prototype

```
ConfigMerger & OCIO_NAMESPACE::ConfigMerger::operator =(const ConfigMerger &)
```

Явное объявление · строки 837–837

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1851277"></a>

## OCIO_NAMESPACE::ConfigMerger::~ConfigMerger

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 840 · prototype

```
OCIO_NAMESPACE::ConfigMerger::~ConfigMerger()
```

Комментарий исходника

```
Do not use (needed only for pybind11).
```

<a id="sym-1851278"></a>

## OCIO_NAMESPACE::ConfigMerger::ConfigMerger

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 843 · prototype

```
OCIO_NAMESPACE::ConfigMerger::ConfigMerger()
```

Вхождение вызова · строки 843–843

```
843 В теле другой функции вызывается ConfigMerger(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1851279"></a>

## OCIO_NAMESPACE::ConfigMerger::deleter

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 845 · prototype

```
void OCIO_NAMESPACE::ConfigMerger::deleter(ConfigMerger * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851280"></a>

## OCIO_NAMESPACE::ConfigMerger::getImpl

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 849 · function

```
Impl * OCIO_NAMESPACE::ConfigMerger::getImpl()
```

AST · строки 849–849

```
849 Возвращает m_impl
```

<a id="sym-1851281"></a>

## OCIO_NAMESPACE::ConfigMerger::getImpl

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 850 · function

```
const Impl * OCIO_NAMESPACE::ConfigMerger::getImpl() const
```

AST · строки 850–850

```
850 Возвращает m_impl
```

<a id="sym-1851282"></a>

## OCIO_NAMESPACE::operator <<

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 853 · prototype

```
OCIOEXPORT std::ostream & OCIO_NAMESPACE::operator <<(std::ostream &,const ConfigMerger &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851283"></a>

## OCIO_NAMESPACE::ConfigMergingHelpers::MergeConfigs

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 866 · prototype

```
OCIOEXPORT ConfigRcPtr OCIO_NAMESPACE::ConfigMergingHelpers::MergeConfigs(const ConfigMergingParametersRcPtr & params,const ConstConfigRcPtr & baseConfig,const ConstConfigRcPtr & inputConfig)
```

Комментарий исходника

```
\brief Merge the input into the base config, using the supplied merge parameters.

\param params ConfigMergingParameters controlling the merger.
\param params The base config.
\param params The input config to merge.
\return The merged config object.
```

<a id="sym-1851284"></a>

## OCIO_NAMESPACE::ConfigMergingHelpers::MergeColorSpace

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorAppHelpers.h, строка 882 · prototype

```
OCIOEXPORT ConfigRcPtr OCIO_NAMESPACE::ConfigMergingHelpers::MergeColorSpace(const ConfigMergingParametersRcPtr & params,const ConstConfigRcPtr & baseConfig,const ConstColorSpaceRcPtr & colorspace)
```

Комментарий исходника

```
\brief Merge a single color space into the base config, using the supplied merge parameters.

Note that the AdjustInputReferenceSpace merge parameter will be ignored and set to false.
To use automatic reference space conversion, add the color space to an input config that
has the necessary interchange role set.

\param params ConfigMergingParameters controlling the merger.
\param params The base config.
\param params The input color space to merge.
\return The merged config object.
```

<a id="sym-1851285"></a>

## OCIO_NAMESPACE::Exception::Exception

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 82 · prototype

```
OCIO_NAMESPACE::Exception::Exception()
```

Явное объявление · строки 82–82

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1851286"></a>

## OCIO_NAMESPACE::Exception::Exception

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 84 · prototype

```
OCIO_NAMESPACE::Exception::Exception(const char *)
```

Комментарий исходника

```
Constructor that takes a string as the exception message.
```

<a id="sym-1851287"></a>

## OCIO_NAMESPACE::Exception::Exception

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 86 · prototype

```
OCIO_NAMESPACE::Exception::Exception(const Exception &)
```

Комментарий исходника

```
Constructor that takes an existing exception.
```

<a id="sym-1851288"></a>

## OCIO_NAMESPACE::Exception::operator =

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 87 · prototype

```
Exception & OCIO_NAMESPACE::Exception::operator =(const Exception &)
```

Явное объявление · строки 87–87

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1851289"></a>

## OCIO_NAMESPACE::Exception::~Exception

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 89 · prototype

```
OCIO_NAMESPACE::Exception::~Exception()
```

Реализация для этой записи пока не установлена.

<a id="sym-1851290"></a>

## OCIO_NAMESPACE::ExceptionMissingFile::ExceptionMissingFile

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 102 · prototype

```
OCIO_NAMESPACE::ExceptionMissingFile::ExceptionMissingFile()
```

Явное объявление · строки 102–102

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1851291"></a>

## OCIO_NAMESPACE::ExceptionMissingFile::ExceptionMissingFile

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 104 · prototype

```
OCIO_NAMESPACE::ExceptionMissingFile::ExceptionMissingFile(const char *)
```

Комментарий исходника

```
Constructor that takes a string as the exception message.
```

<a id="sym-1851292"></a>

## OCIO_NAMESPACE::ExceptionMissingFile::ExceptionMissingFile

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 106 · prototype

```
OCIO_NAMESPACE::ExceptionMissingFile::ExceptionMissingFile(const ExceptionMissingFile &)
```

Комментарий исходника

```
Constructor that takes an existing exception.
```

<a id="sym-1851293"></a>

## OCIO_NAMESPACE::ExceptionMissingFile::operator =

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 107 · prototype

```
ExceptionMissingFile & OCIO_NAMESPACE::ExceptionMissingFile::operator =(const ExceptionMissingFile &)
```

Явное объявление · строки 107–107

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1851294"></a>

## OCIO_NAMESPACE::ExceptionMissingFile::~ExceptionMissingFile

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 109 · prototype

```
OCIO_NAMESPACE::ExceptionMissingFile::~ExceptionMissingFile()
```

Реализация для этой записи пока не установлена.

<a id="sym-1851295"></a>

## OCIO_NAMESPACE::ClearAllCaches

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 136 · prototype

```
OCIOEXPORT void OCIO_NAMESPACE::ClearAllCaches()
```

Комментарий исходника

```
During normal usage, OpenColorIO tends to cache certain global information (such
as the contents of LUTs on disk, intermediate results, etc.). Calling this function will flush
all such information. The global information are related to LUT file identifications, loaded LUT
file content and CDL transforms from loaded CDL files.

Under normal usage, this is not necessary, but it can be helpful in particular instances,
such as designing OCIO profiles, and wanting to re-read luts without restarting.

\note 
  This method does not apply to instance-specific caches such as the Processor cache in
  a Config instance or the GPU and CPU Processor caches in a Processor instance. So in cases
  where you still have a Config instance after calling ClearAllCaches, you should also call 
  the Config's clearProcessorCache method.
```

<a id="sym-1851296"></a>

## OCIO_NAMESPACE::GetVersion

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 144 · prototype

```
OCIOEXPORT const char * OCIO_NAMESPACE::GetVersion()
```

Комментарий исходника

```
\brief Get the version number for the library, as a dot-delimited string 
    (e.g., "1.0.0").

This is also available at compile time as OCIO_VERSION_FULL_STR.
```

<a id="sym-1851297"></a>

## OCIO_NAMESPACE::GetVersionHex

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 153 · prototype

```
OCIOEXPORT int OCIO_NAMESPACE::GetVersionHex()
```

Комментарий исходника

```
\brief Get the version number for the library, as a
single 4-byte hex number (e.g., 0x01050200 for "1.5.2"), to be used
for numeric comparisons.

This is also at compile time as OCIO_VERSION_HEX.
```

<a id="sym-1851298"></a>

## OCIO_NAMESPACE::GetLoggingLevel

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 162 · prototype

```
OCIOEXPORT LoggingLevel OCIO_NAMESPACE::GetLoggingLevel()
```

Комментарий исходника

```
\brief Get the global logging level.

You can override this at runtime using the \ref OCIO_LOGGING_LEVEL
environment variable. The client application that sets this should use
\ref SetLoggingLevel, and not the environment variable. The default value is INFO.
```

<a id="sym-1851299"></a>

## OCIO_NAMESPACE::SetLoggingLevel

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 165 · prototype

```
OCIOEXPORT void OCIO_NAMESPACE::SetLoggingLevel(LoggingLevel level)
```

Комментарий исходника

```
Set the global logging level.
```

<a id="sym-1851300"></a>

## OCIO_NAMESPACE::SetLoggingFunction

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 174 · prototype

```
OCIOEXPORT void OCIO_NAMESPACE::SetLoggingFunction(LoggingFunction logFunction)
```

Комментарий исходника

```
\brief Set the logging function to use; otherwise, use the default
(i.e. std::cerr).

\note 
    The logging mechanism is thread-safe.
```

<a id="sym-1851301"></a>

## OCIO_NAMESPACE::ResetToDefaultLoggingFunction

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 175 · prototype

```
OCIOEXPORT void OCIO_NAMESPACE::ResetToDefaultLoggingFunction()
```

Реализация для этой записи пока не установлена.

<a id="sym-1851302"></a>

## OCIO_NAMESPACE::LogMessage

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 177 · prototype

```
OCIOEXPORT void OCIO_NAMESPACE::LogMessage(LoggingLevel level,const char * message)
```

Комментарий исходника

```
Log a message using the library logging function.
```

<a id="sym-1851303"></a>

## OCIO_NAMESPACE::SetComputeHashFunction

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 186 · prototype

```
OCIOEXPORT void OCIO_NAMESPACE::SetComputeHashFunction(ComputeHashFunction hashFunction)
```

Комментарий исходника

```
\brief Set the Compute Hash Function to use; otherwise, use the default.

This is not used when using CreateFromFile with an OCIOZ archive or CreateFromConfigIOProxy.

\param ComputeHashFunction
```

<a id="sym-1851304"></a>

## OCIO_NAMESPACE::ResetComputeHashFunction

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 187 · prototype

```
OCIOEXPORT void OCIO_NAMESPACE::ResetComputeHashFunction()
```

Реализация для этой записи пока не установлена.

<a id="sym-1851305"></a>

## OCIO_NAMESPACE::GetEnvVariable

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 197 · prototype

```
OCIOEXPORT const char * OCIO_NAMESPACE::GetEnvVariable(const char * name)
```

Комментарий исходника

```
Another call modifies the string obtained from a previous call as the method always uses the
same memory buffer.
```

<a id="sym-1851306"></a>

## OCIO_NAMESPACE::SetEnvVariable

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 199 · prototype

```
OCIOEXPORT void OCIO_NAMESPACE::SetEnvVariable(const char * name,const char * value)
```

Комментарий исходника

```
\warning This method is not thread safe.
```

<a id="sym-1851307"></a>

## OCIO_NAMESPACE::UnsetEnvVariable

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 201 · prototype

```
OCIOEXPORT void OCIO_NAMESPACE::UnsetEnvVariable(const char * name)
```

Комментарий исходника

```
\warning This method is not thread safe.
```

<a id="sym-1851308"></a>

## OCIO_NAMESPACE::IsEnvVariablePresent

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 203 · prototype

```
OCIOEXPORT bool OCIO_NAMESPACE::IsEnvVariablePresent(const char * name)
```

Комментарий исходника

```
!cpp:function::
```

<a id="sym-1851309"></a>

## OCIO_NAMESPACE::GetCurrentConfig

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 206 · prototype

```
OCIOEXPORT ConstConfigRcPtr OCIO_NAMESPACE::GetCurrentConfig()
```

Комментарий исходника

```
Get the current configuration.
```

<a id="sym-1851310"></a>

## OCIO_NAMESPACE::SetCurrentConfig

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 209 · prototype

```
OCIOEXPORT void OCIO_NAMESPACE::SetCurrentConfig(const ConstConfigRcPtr & config)
```

Комментарий исходника

```
Set the current configuration. This will then store a copy of the specified config.
```

<a id="sym-1851311"></a>

## OCIO_NAMESPACE::ResolveConfigPath

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 231 · prototype

```
OCIOEXPORT const char * OCIO_NAMESPACE::ResolveConfigPath(const char * originalPath)
```

Комментарий исходника

```
\brief Make a config path forward-compatible by replacing special built-in config names 
       with the current name.

Application developers should call this function on any config path they intend to persist 
(e.g., to include in a file saved from a DCC).

As the built-in config collection evolves, special names such as "ocio://default" and 
"ocio://studio-config-latest" will point to newer versions of those configs. Therefore, it is 
recommended that application developers not save those strings and instead save the string that 
refers to the current version of that config. That way, it's guaranteed that there will be no 
change of behavior in the future. For example, as of OCIO 2.5, "ocio://default" should be saved
as "ocio://cg-config-v4.0.0_aces-v2.0_ocio-v2.5".

Note that there is no validation done on the path. That is left to the application since 
typically the application will load the config before attempting to save its path
and therefore catch, for example, a badly formed URI such as "ocio:default".

\return Resolved path if possible. Otherwise, the original path is returned unmodified.
```

<a id="sym-1851312"></a>

## OCIO_NAMESPACE::ExtractOCIOZArchive

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 248 · prototype

```
OCIOEXPORT void OCIO_NAMESPACE::ExtractOCIOZArchive(const char * archivePath,const char * destinationDir)
```

Комментарий исходника

```
\brief Extract an OCIO Config archive.

Converts an archived config file (.ocioz file) back to its original form as a config file
and associated LUT files.  This creates destinationDir and then creates a config.ocio file
at the root of that working directory and then unpacks the LUT files into their relative
locations relative to that working directory, creating any necessary sub-directories in the
process.  Note that configs which contain LUT files outside the working directory are not
archivable, and so this function will not create directories outside the working directory.

\param archivePath Absolute path to the .ocioz file.
\param destinationDir Absolute path of the directory you want to be created to contain the
contents of the unarchived config.
\throw Exception If the archive is not found or there is a problem extracting it.
```

<a id="sym-1851313"></a>

## OCIO_NAMESPACE::Config::Create

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 299 · prototype

```
ConfigRcPtr OCIO_NAMESPACE::Config::Create()
```

Комментарий исходника

```
\brief Create an empty config of the current version.

Note that an empty config will not pass validation since required elements will be missing.
\return The Config object.
```

<a id="sym-1851314"></a>

## OCIO_NAMESPACE::Config::CreateRaw

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 308 · prototype

```
ConstConfigRcPtr OCIO_NAMESPACE::Config::CreateRaw()
```

Комментарий исходника

```
\brief Create a fall-back config.

This may be useful to allow client apps to launch in cases when the
supplied config path is not loadable.
\return The Config object.
```

<a id="sym-1851315"></a>

## OCIO_NAMESPACE::Config::CreateFromEnv

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 320 · prototype

```
ConstConfigRcPtr OCIO_NAMESPACE::Config::CreateFromEnv()
```

Комментарий исходника

```
\brief Create a configuration using the OCIO environment variable.

Also supports the OCIO URI format for Built-in configs and supports archived configs.
See \ref Config::CreateFromFile.

If the variable is missing or empty, returns the same result as 
\ref Config::CreateRaw.
\return The Config object.
```

<a id="sym-1851316"></a>

## OCIO_NAMESPACE::Config::CreateFromFile

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 333 · prototype

```
ConstConfigRcPtr OCIO_NAMESPACE::Config::CreateFromFile(const char * filename)
```

Комментарий исходника

```
\brief Create a configuration using a specific config file.

Supports the OCIO URI format for Built-in configs.
See \ref Config::CreateFromBuiltinConfig.

Supports archived configs (.ocioz files).

\throw Exception If the file may not be read or does not parse.
\return The Config object.
```

<a id="sym-1851317"></a>

## OCIO_NAMESPACE::Config::CreateFromStream

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 349 · prototype

```
ConstConfigRcPtr OCIO_NAMESPACE::Config::CreateFromStream(std::istream & istream)
```

Комментарий исходника

```
\brief Create a configuration using a stream.

Note that CreateFromStream does not set the working directory so the caller would need to
set that separately in order to resolve FileTransforms.  This function is typically only
used for self-contained configs (no LUTs).

Configs created from CreateFromStream can not be archived unless the working directory is 
set and contains any necessary LUT files.

\param istream Stream to the config.
\throw Exception If the stream does not parse.
\return The Config object.
```

<a id="sym-1851318"></a>

## OCIO_NAMESPACE::Config::CreateFromConfigIOProxy

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 362 · prototype

```
ConstConfigRcPtr OCIO_NAMESPACE::Config::CreateFromConfigIOProxy(ConfigIOProxyRcPtr ciop)
```

Комментарий исходника

```
\brief Create a config from the supplied ConfigIOProxy object. This allows the calling
program to directly provide the config and associated LUTs rather than reading them from
the standard file system.

See the \ref ConfigIOProxy class documentation for more info.

\param ciop ConfigIOProxy object providing access to the config's files.
\throw Exception If the config may not be read from the proxy, or does not parse.
\return The Config object.
```

<a id="sym-1851319"></a>

## OCIO_NAMESPACE::Config::CreateFromBuiltinConfig

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 397 · prototype

```
ConstConfigRcPtr OCIO_NAMESPACE::Config::CreateFromBuiltinConfig(const char * configName)
```

Комментарий исходника

```
\brief Create a configuration using an OCIO built-in config.

\param configName Built-in config name (with or without the "ocio://" URI prefix).

Also supports the following OCIO URI format for Built-in configs:
 "ocio://default"                - Default Built-in config.
 "ocio://cg-config-latest"       - Latest Built-in CG config.
 "ocio://studio-config-latest"   - Latest Built-in Studio config.
 "ocio://<CONFIG NAME>"          - A specific Built-in config.

The available configNames are:

ACES Studio config, contains a more complete collection of color spaces and displays:
"studio-config-v1.0.0_aces-v1.3_ocio-v2.1"
"studio-config-v2.1.0_aces-v1.3_ocio-v2.3"
"studio-config-v2.2.0_aces-v1.3_ocio-v2.4"
"studio-config-v4.0.0_aces-v2.0_ocio-v2.5"

ACES CG config, basic color spaces for computer graphics apps:
"cg-config-v1.0.0_aces-v1.3_ocio-v2.1"
"cg-config-v2.1.0_aces-v1.3_ocio-v2.3"
"cg-config-v2.2.0_aces-v1.3_ocio-v2.4"
"cg-config-v4.0.0_aces-v2.0_ocio-v2.5"

More information is available at: 
%https://github.com/AcademySoftwareFoundation/OpenColorIO-Config-ACES

Information about the available configs is available from the \ref BuiltinConfigRegistry.

\throw Exception If the configName is not recognized.
\return One of the configs built into the OCIO library.
```

<a id="sym-1851320"></a>

## OCIO_NAMESPACE::Config::createEditableCopy

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 399 · prototype

```
ConfigRcPtr OCIO_NAMESPACE::Config::createEditableCopy() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851321"></a>

## OCIO_NAMESPACE::Config::getMajorVersion

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 402 · prototype

```
unsigned int OCIO_NAMESPACE::Config::getMajorVersion() const
```

Комментарий исходника

```
Get the configuration major version.
```

<a id="sym-1851322"></a>

## OCIO_NAMESPACE::Config::setMajorVersion

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 409 · prototype

```
void OCIO_NAMESPACE::Config::setMajorVersion(unsigned int major)
```

Комментарий исходника

```
Set the configuration major version.

Throws if it is not supported. Resets minor to the most recent minor for the given major.
```

<a id="sym-1851323"></a>

## OCIO_NAMESPACE::Config::getMinorVersion

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 412 · prototype

```
unsigned int OCIO_NAMESPACE::Config::getMinorVersion() const
```

Комментарий исходника

```
Get the configuration minor version.
```

<a id="sym-1851324"></a>

## OCIO_NAMESPACE::Config::setMinorVersion

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 415 · prototype

```
void OCIO_NAMESPACE::Config::setMinorVersion(unsigned int minor)
```

Комментарий исходника

```
Set the configuration minor version. Throws if it is not supported for the current major.
```

<a id="sym-1851325"></a>

## OCIO_NAMESPACE::Config::setVersion

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 418 · prototype

```
void OCIO_NAMESPACE::Config::setVersion(unsigned int major,unsigned int minor)
```

Комментарий исходника

```
Set the configuration major and minor versions. Throws if version is not supported.
```

<a id="sym-1851326"></a>

## OCIO_NAMESPACE::Config::upgradeToLatestVersion

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 421 · prototype

```
void OCIO_NAMESPACE::Config::upgradeToLatestVersion()
```

Комментарий исходника

```
Allows an older config to be serialized as the current version.
```

<a id="sym-1851327"></a>

## OCIO_NAMESPACE::Config::validate

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 430 · prototype

```
void OCIO_NAMESPACE::Config::validate() const
```

Комментарий исходника

```
\brief Performs a thorough validation for the most common user errors.

This will throw an exception if the config is malformed. The most
common error occurs when references are made to colorspaces that do not
exist.
```

<a id="sym-1851328"></a>

## OCIO_NAMESPACE::Config::getName

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 439 · prototype

```
const char * OCIO_NAMESPACE::Config::getName() const
```

Комментарий исходника

```
\brief Get/set a name string for the config.

The name string may be used to communicate config update details or similar information
to workflows external to OCIO in cases where the config path/filename itself does not
provide adequate information.
```

<a id="sym-1851329"></a>

## OCIO_NAMESPACE::Config::setName

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 440 · prototype

```
void OCIO_NAMESPACE::Config::setName(const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851330"></a>

## OCIO_NAMESPACE::Config::getFamilySeparator

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 448 · prototype

```
char OCIO_NAMESPACE::Config::getFamilySeparator() const
```

Комментарий исходника

```
\brief Get the family separator

A single character used to separate the family string into tokens for use in hierarchical
menus.  Defaults to '/'.
```

<a id="sym-1851331"></a>

## OCIO_NAMESPACE::Config::GetDefaultFamilySeparator

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 450 · prototype

```
char OCIO_NAMESPACE::Config::GetDefaultFamilySeparator()
```

Комментарий исходника

```
Get the default family separator i.e. '/' .
```

<a id="sym-1851332"></a>

## OCIO_NAMESPACE::Config::setFamilySeparator

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 457 · prototype

```
void OCIO_NAMESPACE::Config::setFamilySeparator(char separator)
```

Комментарий исходника

```
\brief Set the family separator

Succeeds if the characters is null or a valid character from the ASCII table i.e. from
value 32 (i.e. space) to 126 (i.e. '~'); otherwise, it throws an exception.
```

<a id="sym-1851333"></a>

## OCIO_NAMESPACE::Config::getDescription

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 459 · prototype

```
const char * OCIO_NAMESPACE::Config::getDescription() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851334"></a>

## OCIO_NAMESPACE::Config::setDescription

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 460 · prototype

```
void OCIO_NAMESPACE::Config::setDescription(const char * description)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851335"></a>

## OCIO_NAMESPACE::Config::serialize

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 468 · prototype

```
void OCIO_NAMESPACE::Config::serialize(std::ostream & os) const
```

Комментарий исходника

```
\brief Returns the string representation of the Config in YAML text form.

This is typically stored on disk in a file with the extension .ocio.
NB: This does not validate the config.  Applications should validate before serializing.
```

<a id="sym-1851336"></a>

## OCIO_NAMESPACE::Config::getCacheID

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 481 · prototype

```
const char * OCIO_NAMESPACE::Config::getCacheID() const
```

Комментарий исходника

```
This will produce a hash of the all colorspace definitions, etc. All external references, 
such as files used in FileTransforms, etc., will be incorporated into the cacheID. While 
the contents of the files are not read, the file system is queried for relevant information 
(mtime, inode) so that the config's cacheID will change when the underlying luts are updated.

If a context is not provided, the current Context will be used.

If a null context is provided, file references will not be taken into 
account (this is essentially a hash of Config::serialize).
```

<a id="sym-1851337"></a>

## OCIO_NAMESPACE::Config::getCacheID

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 482 · prototype

```
const char * OCIO_NAMESPACE::Config::getCacheID(const ConstContextRcPtr & context) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851338"></a>

## OCIO_NAMESPACE::Config::getCurrentContext

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 488 · prototype

```
ConstContextRcPtr OCIO_NAMESPACE::Config::getCurrentContext() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851339"></a>

## OCIO_NAMESPACE::Config::addEnvironmentVar

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 492 · prototype

```
void OCIO_NAMESPACE::Config::addEnvironmentVar(const char * name,const char * defaultValue)
```

Комментарий исходника

```
Add (or update) an environment variable with a default value.
But it removes it if the default value is null.
```

<a id="sym-1851340"></a>

## OCIO_NAMESPACE::Config::getNumEnvironmentVars

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 493 · prototype

```
int OCIO_NAMESPACE::Config::getNumEnvironmentVars() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851341"></a>

## OCIO_NAMESPACE::Config::getEnvironmentVarNameByIndex

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 494 · prototype

```
const char * OCIO_NAMESPACE::Config::getEnvironmentVarNameByIndex(int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851342"></a>

## OCIO_NAMESPACE::Config::getEnvironmentVarDefault

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 495 · prototype

```
const char * OCIO_NAMESPACE::Config::getEnvironmentVarDefault(const char * name) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851343"></a>

## OCIO_NAMESPACE::Config::clearEnvironmentVars

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 496 · prototype

```
void OCIO_NAMESPACE::Config::clearEnvironmentVars()
```

Реализация для этой записи пока не установлена.

<a id="sym-1851344"></a>

## OCIO_NAMESPACE::Config::setEnvironmentMode

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 509 · prototype

```
void OCIO_NAMESPACE::Config::setEnvironmentMode(EnvironmentMode mode)
```

Комментарий исходника

```
\brief The EnvironmentMode controls the behavior of loadEnvironment.
 * ENV_ENVIRONMENT_LOAD_PREDEFINED - Only update vars already added to the Context.
 * ENV_ENVIRONMENT_LOAD_ALL        - Load all env. vars into the Context.

\note Loading ALL the env. vars may reduce performance and reduce cache efficiency.

Client programs generally will not use these methods because the EnvironmentMode is
set automatically when a Config is loaded.  If the Config has an "environment"
section, the mode is set to LOAD_PREDEFINED, and otherwise set to LOAD_ALL.
```

<a id="sym-1851345"></a>

## OCIO_NAMESPACE::Config::getEnvironmentMode

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 510 · prototype

```
EnvironmentMode OCIO_NAMESPACE::Config::getEnvironmentMode() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851346"></a>

## OCIO_NAMESPACE::Config::loadEnvironment

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 512 · prototype

```
void OCIO_NAMESPACE::Config::loadEnvironment()
```

Комментарий исходника

```
Initialize the environment/context variables in the Config's Context.
```

<a id="sym-1851347"></a>

## OCIO_NAMESPACE::Config::getSearchPath

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 514 · prototype

```
const char * OCIO_NAMESPACE::Config::getSearchPath() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851348"></a>

## OCIO_NAMESPACE::Config::setSearchPath

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 521 · prototype

```
void OCIO_NAMESPACE::Config::setSearchPath(const char * path)
```

Комментарий исходника

```
\brief Set all search paths as a concatenated string, use ':' to separate the paths. 

See \ref addSearchPath for a more robust and platform-agnostic method of
setting the search paths.
```

<a id="sym-1851349"></a>

## OCIO_NAMESPACE::Config::getNumSearchPaths

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 523 · prototype

```
int OCIO_NAMESPACE::Config::getNumSearchPaths() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851350"></a>

## OCIO_NAMESPACE::Config::getSearchPath

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 530 · prototype

```
const char * OCIO_NAMESPACE::Config::getSearchPath(int index) const
```

Комментарий исходника

```
Get a search path from the list.

The paths are in the order they will be searched (that is, highest to
lowest priority).
```

<a id="sym-1851351"></a>

## OCIO_NAMESPACE::Config::clearSearchPaths

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 531 · prototype

```
void OCIO_NAMESPACE::Config::clearSearchPaths()
```

Реализация для этой записи пока не установлена.

<a id="sym-1851352"></a>

## OCIO_NAMESPACE::Config::addSearchPath

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 540 · prototype

```
void OCIO_NAMESPACE::Config::addSearchPath(const char * path)
```

Комментарий исходника

```
\brief Add a single search path to the end of the list.

Paths may be either absolute or relative. Relative paths are
relative to the working directory. Forward slashes will be
normalized to reverse for Windows. Environment (context) variables
may be used in paths.
```

<a id="sym-1851353"></a>

## OCIO_NAMESPACE::Config::getWorkingDir

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 542 · prototype

```
const char * OCIO_NAMESPACE::Config::getWorkingDir() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851354"></a>

## OCIO_NAMESPACE::Config::setWorkingDir

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 552 · prototype

```
void OCIO_NAMESPACE::Config::setWorkingDir(const char * dirname)
```

Комментарий исходника

```
\brief

The working directory defaults to the location of the
config file. It is used to convert any relative paths to absolute.
If no search paths have been set, the working directory will be used
as the fallback search path. No environment (context) variables may
be used in the working directory.
```

<a id="sym-1851355"></a>

## OCIO_NAMESPACE::Config::getColorSpaces

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 573 · prototype

```
ColorSpaceSetRcPtr OCIO_NAMESPACE::Config::getColorSpaces(const char * category) const
```

Комментарий исходника

```
\brief Get all active color spaces having a specific category
    in the order they appear in the config file.

\note
    If the category is null or empty, the method returns
    all the active color spaces like \ref Config::getNumColorSpaces
    and \ref Config::getColorSpaceNameByIndex do.

\note
    It's worth noticing that the method returns a copy of the
    selected color spaces decoupling the result from the config.
    Hence, any changes on the config do not affect the existing
    color space sets, and vice-versa.
```

<a id="sym-1851356"></a>

## OCIO_NAMESPACE::Config::getNumColorSpaces

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 579 · prototype

```
int OCIO_NAMESPACE::Config::getNumColorSpaces(SearchReferenceSpaceType searchReferenceType,ColorSpaceVisibility visibility) const
```

Комментарий исходника

```
\brief Work on the color spaces selected by the reference color space type
and visibility.
```

<a id="sym-1851357"></a>

## OCIO_NAMESPACE::Config::getColorSpaceNameByIndex

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 588 · prototype

```
const char * OCIO_NAMESPACE::Config::getColorSpaceNameByIndex(SearchReferenceSpaceType searchReferenceType,ColorSpaceVisibility visibility,int index) const
```

Комментарий исходника

```
\brief Work on the color spaces selected by the reference color space
     type and visibility (active or inactive).

Return empty for invalid index.
```

<a id="sym-1851358"></a>

## OCIO_NAMESPACE::Config::getNumColorSpaces

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 597 · prototype

```
int OCIO_NAMESPACE::Config::getNumColorSpaces() const
```

Комментарий исходника

```
\brief Work on the active color spaces only.

\note
    Only works from the list of active color spaces.
```

<a id="sym-1851359"></a>

## OCIO_NAMESPACE::Config::getColorSpaceNameByIndex

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 605 · prototype

```
const char * OCIO_NAMESPACE::Config::getColorSpaceNameByIndex(int index) const
```

Комментарий исходника

```
Work on the active color spaces only and return null for invalid index.

\note
     Only works from the list of active color spaces.
```

<a id="sym-1851360"></a>

## OCIO_NAMESPACE::Config::getIndexForColorSpace

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 615 · prototype

```
int OCIO_NAMESPACE::Config::getIndexForColorSpace(const char * name) const
```

Комментарий исходника

```
\brief Get an index from the active color spaces only
     and return -1 if the name is not found.

\note
   The fcn accepts either a color space name, role name, or alias.
   (Color space names take precedence over roles.)
```

<a id="sym-1851361"></a>

## OCIO_NAMESPACE::Config::getColorSpace

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 625 · prototype

```
ConstColorSpaceRcPtr OCIO_NAMESPACE::Config::getColorSpace(const char * name) const
```

Комментарий исходника

```
\brief Get the color space from all the color spaces
     (i.e. active and inactive) and return null if the name is not found.

\note
    The fcn accepts either a color space name, role name, or alias.
    (Color space names take precedence over roles.)
```

<a id="sym-1851362"></a>

## OCIO_NAMESPACE::Config::getCanonicalName

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 631 · prototype

```
const char * OCIO_NAMESPACE::Config::getCanonicalName(const char * name) const
```

Комментарий исходника

```
Accepts an alias, role name, named transform name, or color space name and returns the
color space name or the named transform name.
```

<a id="sym-1851363"></a>

## OCIO_NAMESPACE::Config::addColorSpace

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 644 · prototype

```
void OCIO_NAMESPACE::Config::addColorSpace(const ConstColorSpaceRcPtr & cs)
```

Комментарий исходника

```
\brief Add a color space to the configuration.

\note
   If another color space is already present with the same name,
   this will overwrite it. This stores a copy of the specified
   color space.
\note
   Adding a color space to a \ref Config does not affect any
   \ref ColorSpaceSet sets that have already been created.
```

<a id="sym-1851364"></a>

## OCIO_NAMESPACE::Config::removeColorSpace

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 656 · prototype

```
void OCIO_NAMESPACE::Config::removeColorSpace(const char * name)
```

Комментарий исходника

```
\brief Remove a color space from the configuration.

\note
   It does not throw an exception.  Name must be the canonical name.  If a role name or
   alias is provided or if the name is not in the config, nothing is done.
\note
   Removing a color space from a \ref Config does not affect any
   \ref ColorSpaceSet sets that have already been created.
```

<a id="sym-1851365"></a>

## OCIO_NAMESPACE::Config::isColorSpaceUsed

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 664 · prototype

```
bool OCIO_NAMESPACE::Config::isColorSpaceUsed(const char * name) const
```

Комментарий исходника

```
Return true if the color space is used by a transform, a role, or a look.

\note
   Name must be the canonical name.
```

<a id="sym-1851366"></a>

## OCIO_NAMESPACE::Config::clearColorSpaces

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 673 · prototype

```
void OCIO_NAMESPACE::Config::clearColorSpaces()
```

Комментарий исходника

```
\brief Remove all the color spaces from the configuration.

\note
   Removing color spaces from a \ref Config does not affect
   any \ref ColorSpaceSet sets that have already been created.
```

<a id="sym-1851367"></a>

## OCIO_NAMESPACE::Config::setInactiveColorSpaces

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 689 · prototype

```
void OCIO_NAMESPACE::Config::setInactiveColorSpaces(const char * inactiveColorSpaces)
```

Комментарий исходника

```
\brief Set/get a list of inactive color space or named transform names.

Notes:
* List can contain color space and/or named transform names.
* The inactive spaces are color spaces that should not appear in application menus.
* These color spaces will still work in Config::getProcessor calls.
* The argument is a comma-delimited string.  A null or empty string empties the list.
* The environment variable OCIO_INACTIVE_COLORSPACES may also be used to set the
  inactive color space list.
* The env. var. takes precedence over the inactive_colorspaces list in the config file.
* Setting the list via the API takes precedence over either the env. var. or the
  config file list.
```

<a id="sym-1851368"></a>

## OCIO_NAMESPACE::Config::getInactiveColorSpaces

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 690 · prototype

```
const char * OCIO_NAMESPACE::Config::getInactiveColorSpaces() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851369"></a>

## OCIO_NAMESPACE::Config::isInactiveColorSpace

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 693 · prototype

```
bool OCIO_NAMESPACE::Config::isInactiveColorSpace(const char * colorspace) const
```

Комментарий исходника

```
Return true if the color space name is present in the inactive_colorspaces list.
```

<a id="sym-1851370"></a>

## OCIO_NAMESPACE::Config::isColorSpaceLinear

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 730 · prototype

```
bool OCIO_NAMESPACE::Config::isColorSpaceLinear(const char * colorSpace,ReferenceSpaceType referenceSpaceType) const
```

Комментарий исходника

```
\brief Return true if the specified color space is linear.

The determination of linearity is made with respect to one of the two reference spaces 
(i.e., either the scene-referred one or the display-referred one). If the reference space 
type of the color space is the opposite of the requested reference space type, false is 
returned immediately rather than trying to invoke the default view transform to convert 
between the reference spaces.

Note: This function relies on heuristics that may sometimes give an incorrect result. 
For example, if the encoding attribute is not set appropriately or the sampled values fail 
to detect non-linearity.

The algorithm proceeds as follows:
-- If the color space isdata attribute is true, return false.
-- If the reference space type of the color space differs from the requested reference 
   space type, return false.
-- If the color space's encoding attribute is present, return true if it matches the 
   expected reference space type (i.e., "scene-linear" for REFERENCE_SPACE_SCENE or 
   "display-linear" for REFERENCE_SPACE_DISPLAY) and false otherwise.
-- If the color space has no to_reference or from_reference transform, return true.
-- Evaluate several points through the color space's transform and check if the output only 
   differs by a scale factor (which may be different per channel, e.g. allowing an arbitrary
   matrix transform, with no offset).

Note that the encoding test happens before the sampled value test to give config authors 
ultimate control over the linearity determination. For example, they could set the encoding 
attribute to indicate linearity if they want to ignore some areas of non-linearity 
(e.g., at extreme values). Or they could set it to indicate that a color space should not 
be considered linear, even if it is, in a mathematical sense.

\param colorSpace Color space to evaluate.
\param referenceSpaceType Evaluate linearity with respect to the specified reference space 
                          (either scene-referred or display-referred).
```

<a id="sym-1851371"></a>

## OCIO_NAMESPACE::Config::IdentifyBuiltinColorSpace

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 751 · prototype

```
const char * OCIO_NAMESPACE::Config::IdentifyBuiltinColorSpace(const ConstConfigRcPtr & srcConfig,const ConstConfigRcPtr & builtinConfig,const char * builtinColorSpaceName)
```

Комментарий исходника

```
\brief Find the name of the color space in the source config that is the same as 
       a color space in the default built-in config.  For example, setting the
       builtinColorSpaceName to "sRGB - Texture" (a color space name from that
       config), would return the name for the corresponding sRGB texture space in
       the current config (or empty if it was not found).  Note that this method
       relies on heuristics which may evolve over time and which may not work on
       all configs.

       The method only looks at active color spaces.  If the interchange roles are
       missing and heuristics are used, only scene-referred color spaces are searched.

\param srcConfig The config to search for the desired color space.
\param builtinConfig The built-in config to use.  See \ref Config::CreateFromBuiltinConfig.
\param builtinColorSpaceName Color space name in the built-in default config.
\return Matching color space name from the source config. Empty if not found.

\throw Exception if an interchange space cannot be found or the equivalent space cannot be found.
```

<a id="sym-1851372"></a>

## OCIO_NAMESPACE::Config::IdentifyInterchangeSpace

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 785 · prototype

```
void OCIO_NAMESPACE::Config::IdentifyInterchangeSpace(const char ** srcInterchangeName,const char ** builtinInterchangeName,const ConstConfigRcPtr & srcConfig,const char * srcColorSpaceName,const ConstConfigRcPtr & builtinConfig,const char * builtinColorSpaceName)
```

Комментарий исходника

```
\brief Identify the two names of a common color space that exists in both the 
       given config and the provided built-in config that may be used for converting
       color spaces between the two configs.  If both configs have the interchange
       role set, than the color spaces set to that role will be returned.  Otherwise,
       heuristics will be used to try and identify a known color space in the source
       config.  These are the same heuristics that are used for other methods such as
       identifyBuiltinColorSpace and GetProcessorTo/FromBuiltinColorSpace.

       Using this method in connection with GetProcessorFromConfigs is more efficient
       if you need to call GetProcessorTo/FromBuiltinColorSpace multiple times since it 
       is only necessary to run the heuristics once (to identify the interchange spaces).

       The srcColorSpaceName and builtinColorSpace name are used to decide which
       interchange role to use (scene- or display-referred).  However, they are not
       used if the interchange roles are not present and the heuristics are used.
       It is actually only the ReferenceSpaceType of the color spaces that are used,
       so it is not necessary to call this function multiple times if all the spaces
       are of the same type.  (These are the same arguments that would also be set if
       you were instead calling GetProcessorTo/FromBuiltinColorSpace.)

\param[out] srcInterchangeName Color space name from the source config.
\param[out] builtinInterchangeName Corresponding color space name from the built-in config.
\param srcConfig The config to search for the desired color space.
\param srcColorSpaceName Color space name in the given config to convert to/from.
\param builtinConfig The built-in config to use.  See \ref Config::CreateFromBuiltinConfig.
\param builtinColorSpaceName Color space name in the default built-in config.

\throw Exception if either the srcInterchange or builtinInterchange cannot be identified.
```

<a id="sym-1851373"></a>

## OCIO_NAMESPACE::Config::setRole

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 810 · prototype

```
void OCIO_NAMESPACE::Config::setRole(const char * role,const char * colorSpaceName)
```

Комментарий исходника

```
\brief

\note
   Setting the ``colorSpaceName`` name to a null string unsets it.
```

<a id="sym-1851374"></a>

## OCIO_NAMESPACE::Config::getNumRoles

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 811 · prototype

```
int OCIO_NAMESPACE::Config::getNumRoles() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851375"></a>

## OCIO_NAMESPACE::Config::hasRole

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 813 · prototype

```
bool OCIO_NAMESPACE::Config::hasRole(const char * role) const
```

Комментарий исходника

```
Return true if the role has been defined.
```

<a id="sym-1851376"></a>

## OCIO_NAMESPACE::Config::getRoleName

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 820 · prototype

```
const char * OCIO_NAMESPACE::Config::getRoleName(int index) const
```

Комментарий исходника

```
\brief Get the role name at index, this will return values
like 'scene_linear', 'compositing_log'.

Return empty string if index is out of range.
```

<a id="sym-1851377"></a>

## OCIO_NAMESPACE::Config::getRoleColorSpace

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 826 · prototype

```
const char * OCIO_NAMESPACE::Config::getRoleColorSpace(int index) const
```

Комментарий исходника

```
\brief Get the role color space at index.

Return empty string if index is out of range.
```

<a id="sym-1851378"></a>

## OCIO_NAMESPACE::Config::getRoleColorSpace

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 832 · prototype

```
const char * OCIO_NAMESPACE::Config::getRoleColorSpace(const char * roleName) const
```

Комментарий исходника

```
\brief Get the color space name used for the specified role.

Return an empty string if the role is not present
```

<a id="sym-1851379"></a>

## OCIO_NAMESPACE::Config::isViewShared

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 860 · prototype

```
bool OCIO_NAMESPACE::Config::isViewShared(const char * dispName,const char * viewName) const
```

Комментарий исходника

```
Check if a view within a given display is referencing one of the config's shared views.
```

<a id="sym-1851380"></a>

## OCIO_NAMESPACE::Config::addSharedView

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 863 · prototype

```
void OCIO_NAMESPACE::Config::addSharedView(const char * view,const char * viewTransformName,const char * colorSpaceName,const char * looks,const char * ruleName,const char * description)
```

Комментарий исходника

```
Will throw if view or colorSpaceName are null or empty.
```

<a id="sym-1851381"></a>

## OCIO_NAMESPACE::Config::removeSharedView

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 867 · prototype

```
void OCIO_NAMESPACE::Config::removeSharedView(const char * view)
```

Комментарий исходника

```
Remove a shared view.  Will throw if the view does not exist.
```

<a id="sym-1851382"></a>

## OCIO_NAMESPACE::Config::clearSharedViews

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 870 · prototype

```
void OCIO_NAMESPACE::Config::clearSharedViews()
```

Комментарий исходника

```
Clear all shared views. This will throw if any displays are still using the shared views.
```

<a id="sym-1851383"></a>

## OCIO_NAMESPACE::Config::getDefaultDisplay

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 872 · prototype

```
const char * OCIO_NAMESPACE::Config::getDefaultDisplay() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851384"></a>

## OCIO_NAMESPACE::Config::getNumDisplays

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 873 · prototype

```
int OCIO_NAMESPACE::Config::getNumDisplays() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851385"></a>

## OCIO_NAMESPACE::Config::getDisplay

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 875 · prototype

```
const char * OCIO_NAMESPACE::Config::getDisplay(int index) const
```

Комментарий исходника

```
Will return "" if the index is invalid.
```

<a id="sym-1851386"></a>

## OCIO_NAMESPACE::Config::getDefaultView

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 877 · prototype

```
const char * OCIO_NAMESPACE::Config::getDefaultView(const char * display) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851387"></a>

## OCIO_NAMESPACE::Config::getDefaultView

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 880 · prototype

```
const char * OCIO_NAMESPACE::Config::getDefaultView(const char * display,const char * colorspaceName) const
```

Комментарий исходника

```
Get the default view for a given color space using the viewing rules.
This is the preferred call to use if the color space being viewed is known.
```

<a id="sym-1851388"></a>

## OCIO_NAMESPACE::Config::getNumViews

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 886 · prototype

```
int OCIO_NAMESPACE::Config::getNumViews(const char * display) const
```

Комментарий исходника

```
Return the number of active views attached to the display including the number of
shared views if any. Return 0 if display does not exist.
```

<a id="sym-1851389"></a>

## OCIO_NAMESPACE::Config::getView

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 887 · prototype

```
const char * OCIO_NAMESPACE::Config::getView(const char * display,int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851390"></a>

## OCIO_NAMESPACE::Config::getNumViews

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 893 · prototype

```
int OCIO_NAMESPACE::Config::getNumViews(const char * display,const char * colorspaceName) const
```

Комментарий исходника

```
If the config has ViewingRules, get the number of active Views for this
colorspace. (If there are no rules, it returns all of them.)
```

<a id="sym-1851391"></a>

## OCIO_NAMESPACE::Config::getView

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 894 · prototype

```
const char * OCIO_NAMESPACE::Config::getView(const char * display,const char * colorspaceName,int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851392"></a>

## OCIO_NAMESPACE::Config::AreViewsEqual

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 908 · prototype

```
bool OCIO_NAMESPACE::Config::AreViewsEqual(const ConstConfigRcPtr & first,const ConstConfigRcPtr & second,const char * dispName,const char * viewName)
```

Комментарий исходника

```
\brief Compare views in a pair of configs.

Will return false if either of the views does not exist. This will return true even
if the view is display-defined in one config and a reference to a shared view in the
other config (both within the same display), as long as the contents match. The
description text (if any) is ignored, since it is not a functional difference.

Note that the comparison is only on the strings contained in the view definition,
the function does not attempt to compare that the color spaces or view transforms
being referenced are identical (only that they have the same name).
```

<a id="sym-1851393"></a>

## OCIO_NAMESPACE::Config::getDisplayViewTransformName

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 917 · prototype

```
const char * OCIO_NAMESPACE::Config::getDisplayViewTransformName(const char * display,const char * view) const
```

Комментарий исходника

```
Returns the view_transform attribute of the (display, view) pair. View can
be a shared view of the display. If display is null or empty, config shared views are used.
```

<a id="sym-1851394"></a>

## OCIO_NAMESPACE::Config::getDisplayViewColorSpaceName

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 922 · prototype

```
const char * OCIO_NAMESPACE::Config::getDisplayViewColorSpaceName(const char * display,const char * view) const
```

Комментарий исходника

```
Returns the colorspace attribute of the (display, view) pair.
(Note that this may be either a color space or a display color space.)
```

<a id="sym-1851395"></a>

## OCIO_NAMESPACE::Config::getDisplayViewLooks

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 924 · prototype

```
const char * OCIO_NAMESPACE::Config::getDisplayViewLooks(const char * display,const char * view) const
```

Комментарий исходника

```
Returns the looks attribute of a (display, view) pair.
```

<a id="sym-1851396"></a>

## OCIO_NAMESPACE::Config::getDisplayViewRule

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 926 · prototype

```
const char * OCIO_NAMESPACE::Config::getDisplayViewRule(const char * display,const char * view) const
```

Комментарий исходника

```
Returns the rule attribute of a (display, view) pair.
```

<a id="sym-1851397"></a>

## OCIO_NAMESPACE::Config::getDisplayViewDescription

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 928 · prototype

```
const char * OCIO_NAMESPACE::Config::getDisplayViewDescription(const char * display,const char * view) const
```

Комментарий исходника

```
Returns the description attribute of a (display, view) pair.
```

<a id="sym-1851398"></a>

## OCIO_NAMESPACE::Config::hasView

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 939 · prototype

```
bool OCIO_NAMESPACE::Config::hasView(const char * dispName,const char * viewName) const
```

Комментарий исходника

```
\brief Determine if a display and view exist.

This returns false if either the display or view doesn't exist. It works regardless
of whether the display or view are active, and it works regardless of whether the
view is display-defined or if the display has this as a shared view. It will only
check config-level shared views if dispName is null. It will not check config level
shared views if dispName is not null.
```

<a id="sym-1851399"></a>

## OCIO_NAMESPACE::Config::addDisplayView

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 945 · prototype

```
void OCIO_NAMESPACE::Config::addDisplayView(const char * display,const char * view,const char * colorSpaceName,const char * looks)
```

Комментарий исходника

```
For the (display, view) pair, specify which color space and look to use.
If a look is not desired, then just pass a null or empty string.
```

<a id="sym-1851400"></a>

## OCIO_NAMESPACE::Config::addDisplayView

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 960 · prototype

```
void OCIO_NAMESPACE::Config::addDisplayView(const char * display,const char * view,const char * viewTransformName,const char * colorSpaceName,const char * looks,const char * ruleName,const char * description)
```

Комментарий исходника

```
\brief

For the (display, view) pair, specify the color space or alternatively
specify the view transform and display color space.  The looks, viewing rule, and
description are optional.  Pass a null or empty string for any optional arguments.
If the view already exists, it is replaced.

Will throw if:
* Display, view or colorSpace are null or empty.
* Display already has a shared view with the same name.
```

<a id="sym-1851401"></a>

## OCIO_NAMESPACE::Config::addDisplaySharedView

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 973 · prototype

```
void OCIO_NAMESPACE::Config::addDisplaySharedView(const char * display,const char * sharedView)
```

Комментарий исходника

```
\brief Add a (reference to a) shared view to a display.

The shared view must be part of the config. See \ref Config::addSharedView

This will throw if:
* Display or view are null or empty.
* Display already has a view (shared or not) with the same name.
```

<a id="sym-1851402"></a>

## OCIO_NAMESPACE::Config::removeDisplayView

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 984 · prototype

```
void OCIO_NAMESPACE::Config::removeDisplayView(const char * display,const char * view)
```

Комментарий исходника

```
\brief Remove the view and the display if no more views.

It does not remove the associated color space. If the view name is a
shared view, it only removes the reference to the view from the display
but the shared view, remains in the config.

Will throw if the view does not exist.
```

<a id="sym-1851403"></a>

## OCIO_NAMESPACE::Config::clearDisplays

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 986 · prototype

```
void OCIO_NAMESPACE::Config::clearDisplays()
```

Комментарий исходника

```
Clear all the displays.
```

<a id="sym-1851404"></a>

## OCIO_NAMESPACE::Config::hasVirtualView

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1011 · prototype

```
bool OCIO_NAMESPACE::Config::hasVirtualView(const char * viewName) const
```

Комментарий исходника

```
\brief Determine if a virtual view exists.

This returns false if the virtual view doesn't exist. It works regardless of
whether the virtual view is active, and it works regardless of whether the virtual
view is display-defined or if the display has this as a shared virtual view.
```

<a id="sym-1851405"></a>

## OCIO_NAMESPACE::Config::isVirtualViewShared

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1014 · prototype

```
bool OCIO_NAMESPACE::Config::isVirtualViewShared(const char * viewName) const
```

Комментарий исходника

```
Check if a given virtual view is referencing one of the config's shared views.
```

<a id="sym-1851406"></a>

## OCIO_NAMESPACE::Config::addVirtualDisplayView

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1016 · prototype

```
void OCIO_NAMESPACE::Config::addVirtualDisplayView(const char * view,const char * viewTransformName,const char * colorSpaceName,const char * looks,const char * ruleName,const char * description)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851407"></a>

## OCIO_NAMESPACE::Config::addVirtualDisplaySharedView

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1023 · prototype

```
void OCIO_NAMESPACE::Config::addVirtualDisplaySharedView(const char * sharedView)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851408"></a>

## OCIO_NAMESPACE::Config::getVirtualDisplayNumViews

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1026 · prototype

```
int OCIO_NAMESPACE::Config::getVirtualDisplayNumViews(ViewType type) const
```

Комментарий исходника

```
Get the number of views associated to the virtual display.
```

<a id="sym-1851409"></a>

## OCIO_NAMESPACE::Config::getVirtualDisplayView

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1028 · prototype

```
const char * OCIO_NAMESPACE::Config::getVirtualDisplayView(ViewType type,int index) const
```

Комментарий исходника

```
Get the view name at a specific index.
```

<a id="sym-1851410"></a>

## OCIO_NAMESPACE::Config::AreVirtualViewsEqual

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1043 · prototype

```
bool OCIO_NAMESPACE::Config::AreVirtualViewsEqual(const ConstConfigRcPtr & first,const ConstConfigRcPtr & second,const char * viewName)
```

Комментарий исходника

```
\brief Compare virtual views in a pair of configs.

Will return false if either of the virtual views does not exist. This will return true
even if the virtual view is display-defined in one config and a reference to a shared
virtual view in the other config, as long as the contents match.

The description text (if any) is ignored, since it is not a functional difference.

Note that the comparison is only on the strings contained in the view definition,
the function does not attempt to compare that the color spaces or view transforms
being referenced are identical (only that they have the same name).
```

<a id="sym-1851411"></a>

## OCIO_NAMESPACE::Config::getVirtualDisplayViewTransformName

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1047 · prototype

```
const char * OCIO_NAMESPACE::Config::getVirtualDisplayViewTransformName(const char * view) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851412"></a>

## OCIO_NAMESPACE::Config::getVirtualDisplayViewColorSpaceName

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1048 · prototype

```
const char * OCIO_NAMESPACE::Config::getVirtualDisplayViewColorSpaceName(const char * view) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851413"></a>

## OCIO_NAMESPACE::Config::getVirtualDisplayViewLooks

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1049 · prototype

```
const char * OCIO_NAMESPACE::Config::getVirtualDisplayViewLooks(const char * view) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851414"></a>

## OCIO_NAMESPACE::Config::getVirtualDisplayViewRule

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1050 · prototype

```
const char * OCIO_NAMESPACE::Config::getVirtualDisplayViewRule(const char * view) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851415"></a>

## OCIO_NAMESPACE::Config::getVirtualDisplayViewDescription

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1051 · prototype

```
const char * OCIO_NAMESPACE::Config::getVirtualDisplayViewDescription(const char * view) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851416"></a>

## OCIO_NAMESPACE::Config::removeVirtualDisplayView

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1054 · prototype

```
void OCIO_NAMESPACE::Config::removeVirtualDisplayView(const char * view)
```

Комментарий исходника

```
Remove the view from the virtual display.
```

<a id="sym-1851417"></a>

## OCIO_NAMESPACE::Config::clearVirtualDisplay

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1057 · prototype

```
void OCIO_NAMESPACE::Config::clearVirtualDisplay()
```

Комментарий исходника

```
Clear the virtual display.
```

<a id="sym-1851418"></a>

## OCIO_NAMESPACE::Config::instantiateDisplayFromMonitorName

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1084 · prototype

```
int OCIO_NAMESPACE::Config::instantiateDisplayFromMonitorName(const char * monitorName)
```

Комментарий исходника

```
\brief Instantiate a new display from a virtual display, using the monitor name.

This method uses the virtual display to create an actual display for the given monitorName.
The new display will receive the views from the virtual display.

After the ICC profile is read, a display name will be created by combining the description
text from the profile with the monitorName obtained from the OS. Use the SystemMonitors class
to obtain the list of monitorName strings for the displays connected to the computer.

A new display color space will also be created using the display name. It will have a
from_display_reference transform that is a FileTransform pointing to the ICC profile.

Any instantiated display color spaces for a virtual display are intended to be temporary
(i.e. last as long as the current session). By default, they are not saved when writing a
config file. If there is a need to make it a permanent color space, it may be desirable to
copy the ICC profile somewhere under the config search_path.

Will throw if the config does not have a virtual display or if the monitorName does not exist.

If there is already a display or a display color space with the name monitorName, it will be
replaced/updated.

Returns the index of the display.
```

<a id="sym-1851419"></a>

## OCIO_NAMESPACE::Config::instantiateDisplayFromICCProfile

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1096 · prototype

```
int OCIO_NAMESPACE::Config::instantiateDisplayFromICCProfile(const char * ICCProfileFilepath)
```

Комментарий исходника

```
\brief Instantiate a new display from a virtual display, using an ICC profile.

On platforms such as Linux, where the SystemMonitors class is not able to obtain a list of
ICC profiles from the OS, this method may be used to manually specify a path to an ICC profile.

Will throw if the virtual display definition is missing from the config.

Returns the index of the display.
```

<a id="sym-1851420"></a>

## OCIO_NAMESPACE::Config::setActiveDisplays

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1120 · prototype

```
void OCIO_NAMESPACE::Config::setActiveDisplays(const char * displays)
```

Комментарий исходника

```
Set all active displays at once as a comma or colon delimited string. This replaces any
previous contents of the list.
```

<a id="sym-1851421"></a>

## OCIO_NAMESPACE::Config::getActiveDisplays

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1123 · prototype

```
const char * OCIO_NAMESPACE::Config::getActiveDisplays() const
```

Комментарий исходника

```
Get a string with all active displays (as it would appear in a config file).
Commas are always used as the separator.
```

<a id="sym-1851422"></a>

## OCIO_NAMESPACE::Config::getNumActiveDisplays

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1125 · prototype

```
int OCIO_NAMESPACE::Config::getNumActiveDisplays() const
```

Комментарий исходника

```
Get the number of active displays.
```

<a id="sym-1851423"></a>

## OCIO_NAMESPACE::Config::getActiveDisplay

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1127 · prototype

```
const char * OCIO_NAMESPACE::Config::getActiveDisplay(int index) const
```

Комментарий исходника

```
Get a single active display, by index. Returns nullptr if the index is out of range.
```

<a id="sym-1851424"></a>

## OCIO_NAMESPACE::Config::addActiveDisplay

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1130 · prototype

```
void OCIO_NAMESPACE::Config::addActiveDisplay(const char * display)
```

Комментарий исходника

```
Add a single active display to the end of the list. If the display is already present,
no action is taken.
```

<a id="sym-1851425"></a>

## OCIO_NAMESPACE::Config::removeActiveDisplay

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1132 · prototype

```
void OCIO_NAMESPACE::Config::removeActiveDisplay(const char * display)
```

Комментарий исходника

```
Remove a single display. Will throw if the display is not present.
```

<a id="sym-1851426"></a>

## OCIO_NAMESPACE::Config::clearActiveDisplays

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1134 · prototype

```
void OCIO_NAMESPACE::Config::clearActiveDisplays()
```

Комментарий исходника

```
Clear the active displays list.
```

<a id="sym-1851427"></a>

## OCIO_NAMESPACE::Config::setActiveViews

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1158 · prototype

```
void OCIO_NAMESPACE::Config::setActiveViews(const char * views)
```

Комментарий исходника

```
Set all active views at once as a comma or colon delimited string. This replaces any
previous contents of the list.
```

<a id="sym-1851428"></a>

## OCIO_NAMESPACE::Config::getActiveViews

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1161 · prototype

```
const char * OCIO_NAMESPACE::Config::getActiveViews() const
```

Комментарий исходника

```
Get a string with all active views (as it would appear in a config file).
Commas are always used as the separator.
```

<a id="sym-1851429"></a>

## OCIO_NAMESPACE::Config::getNumActiveViews

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1163 · prototype

```
int OCIO_NAMESPACE::Config::getNumActiveViews() const
```

Комментарий исходника

```
Get the number of active views.
```

<a id="sym-1851430"></a>

## OCIO_NAMESPACE::Config::getActiveView

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1165 · prototype

```
const char * OCIO_NAMESPACE::Config::getActiveView(int index) const
```

Комментарий исходника

```
Get a single active view, by index. Returns nullptr if the index is out of range.
```

<a id="sym-1851431"></a>

## OCIO_NAMESPACE::Config::addActiveView

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1168 · prototype

```
void OCIO_NAMESPACE::Config::addActiveView(const char * view)
```

Комментарий исходника

```
Add a single active view to the end of the list. If the view is already present,
no action is taken.
```

<a id="sym-1851432"></a>

## OCIO_NAMESPACE::Config::removeActiveView

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1170 · prototype

```
void OCIO_NAMESPACE::Config::removeActiveView(const char * view)
```

Комментарий исходника

```
Remove a single view. Will throw if the view is not present.
```

<a id="sym-1851433"></a>

## OCIO_NAMESPACE::Config::clearActiveViews

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1172 · prototype

```
void OCIO_NAMESPACE::Config::clearActiveViews()
```

Комментарий исходника

```
Clear the active views list.
```

<a id="sym-1851434"></a>

## OCIO_NAMESPACE::Config::getNumDisplaysAll

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1175 · prototype

```
int OCIO_NAMESPACE::Config::getNumDisplaysAll() const
```

Комментарий исходника

```
Get all displays in the config, ignoring the active_displays list.
```

<a id="sym-1851435"></a>

## OCIO_NAMESPACE::Config::getDisplayAll

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1176 · prototype

```
const char * OCIO_NAMESPACE::Config::getDisplayAll(int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851436"></a>

## OCIO_NAMESPACE::Config::getDisplayAllByName

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1177 · prototype

```
int OCIO_NAMESPACE::Config::getDisplayAllByName(const char *) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851437"></a>

## OCIO_NAMESPACE::Config::isDisplayTemporary

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1182 · prototype

```
bool OCIO_NAMESPACE::Config::isDisplayTemporary(int index) const
```

Комментарий исходника

```
Will be true for a display that was instantiated from a virtual display. These displays are
intended to be temporary (i.e. for the current session) and are not saved to a config file.
```

<a id="sym-1851438"></a>

## OCIO_NAMESPACE::Config::setDisplayTemporary

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1187 · prototype

```
void OCIO_NAMESPACE::Config::setDisplayTemporary(int index,bool isTemporary)
```

Комментарий исходника

```
Allows setting the flag that controls whether a display is temporary. This may be helpful,
for example, to share a config with a temporary instantiated display with an OFX plug-in.
```

<a id="sym-1851439"></a>

## OCIO_NAMESPACE::Config::getNumViews

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1195 · prototype

```
int OCIO_NAMESPACE::Config::getNumViews(ViewType type,const char * display) const
```

Комментарий исходника

```
Get either the shared or display-defined views for a display. The
active_views list is ignored.  Passing a null or empty display (with type=VIEW_SHARED)
returns the contents of the shared_views section of the config. Return 0 if display
does not exist.
```

<a id="sym-1851440"></a>

## OCIO_NAMESPACE::Config::getView

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1196 · prototype

```
const char * OCIO_NAMESPACE::Config::getView(ViewType type,const char * display,int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851441"></a>

## OCIO_NAMESPACE::Config::getViewingRules

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1203 · prototype

```
ConstViewingRulesRcPtr OCIO_NAMESPACE::Config::getViewingRules() const
```

Комментарий исходника

```
Get read-only version of the viewing rules.
```

<a id="sym-1851442"></a>

## OCIO_NAMESPACE::Config::setViewingRules

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1211 · prototype

```
void OCIO_NAMESPACE::Config::setViewingRules(ConstViewingRulesRcPtr viewingRules)
```

Комментарий исходника

```
\brief Set viewing rules.

\note
   The argument is cloned.
```

<a id="sym-1851443"></a>

## OCIO_NAMESPACE::Config::getDefaultLumaCoefs

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1230 · prototype

```
void OCIO_NAMESPACE::Config::getDefaultLumaCoefs(double * rgb) const
```

Комментарий исходника

```
\brief Get the default coefficients for computing luma.

\note
   There is no "1 size fits all" set of luma coefficients. (The
   values are typically different for each colorspace, and the
   application of them may be nonsensical depending on the
   intensity coding anyways). Thus, the 'right' answer is to make
   these functions on the ColorSpace class. However, it's
   often useful to have a config-wide default so here it is. We will
   add the colorspace specific luma call if/when another client is
   interesting in using it.
```

<a id="sym-1851444"></a>

## OCIO_NAMESPACE::Config::setDefaultLumaCoefs

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1232 · prototype

```
void OCIO_NAMESPACE::Config::setDefaultLumaCoefs(const double * rgb)
```

Комментарий исходника

```
These should be normalized (sum to 1.0 exactly).
```

<a id="sym-1851445"></a>

## OCIO_NAMESPACE::Config::getLook

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1241 · prototype

```
ConstLookRcPtr OCIO_NAMESPACE::Config::getLook(const char * name) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851446"></a>

## OCIO_NAMESPACE::Config::getNumLooks

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1243 · prototype

```
int OCIO_NAMESPACE::Config::getNumLooks() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851447"></a>

## OCIO_NAMESPACE::Config::getLookNameByIndex

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1245 · prototype

```
const char * OCIO_NAMESPACE::Config::getLookNameByIndex(int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851448"></a>

## OCIO_NAMESPACE::Config::addLook

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1247 · prototype

```
void OCIO_NAMESPACE::Config::addLook(const ConstLookRcPtr & look)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851449"></a>

## OCIO_NAMESPACE::Config::clearLooks

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1249 · prototype

```
void OCIO_NAMESPACE::Config::clearLooks()
```

Реализация для этой записи пока не установлена.

<a id="sym-1851450"></a>

## OCIO_NAMESPACE::Config::getNumViewTransforms

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1258 · prototype

```
int OCIO_NAMESPACE::Config::getNumViewTransforms() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851451"></a>

## OCIO_NAMESPACE::Config::getViewTransform

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1260 · prototype

```
ConstViewTransformRcPtr OCIO_NAMESPACE::Config::getViewTransform(const char * name) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851452"></a>

## OCIO_NAMESPACE::Config::getViewTransformNameByIndex

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1262 · prototype

```
const char * OCIO_NAMESPACE::Config::getViewTransformNameByIndex(int i) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851453"></a>

## OCIO_NAMESPACE::Config::addViewTransform

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1264 · prototype

```
void OCIO_NAMESPACE::Config::addViewTransform(const ConstViewTransformRcPtr & viewTransform)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851454"></a>

## OCIO_NAMESPACE::Config::getDefaultSceneToDisplayViewTransform

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1276 · prototype

```
ConstViewTransformRcPtr OCIO_NAMESPACE::Config::getDefaultSceneToDisplayViewTransform() const
```

Комментарий исходника

```
\brief

This view transform is the one that will be used by default if a ColorSpaceTransform is
needed between a scene-referred and display-referred color space.  The config author may
specify a transform to use via the default_view_transform entry in the config.  If that is
not present, or does not return a valid view transform from the scene-referred connection
space, the fall-back is to use the first valid view transform in the config.  Returns a
null ConstTransformRcPtr if there isn't one.
```

<a id="sym-1851455"></a>

## OCIO_NAMESPACE::Config::getDefaultViewTransformName

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1284 · prototype

```
const char * OCIO_NAMESPACE::Config::getDefaultViewTransformName() const
```

Комментарий исходника

```
Get or set the default_view_transform string from the config.

Note that if this is not the name of a valid view transform from the scene-referred
connection space, it will be ignored.
```

<a id="sym-1851456"></a>

## OCIO_NAMESPACE::Config::setDefaultViewTransformName

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1285 · prototype

```
void OCIO_NAMESPACE::Config::setDefaultViewTransformName(const char * defaultName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851457"></a>

## OCIO_NAMESPACE::Config::clearViewTransforms

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1288 · prototype

```
void OCIO_NAMESPACE::Config::clearViewTransforms()
```

Реализация для этой записи пока не установлена.

<a id="sym-1851458"></a>

## OCIO_NAMESPACE::Config::getNumNamedTransforms

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1297 · prototype

```
int OCIO_NAMESPACE::Config::getNumNamedTransforms(NamedTransformVisibility visibility) const
```

Комментарий исходника

```
\brief Work on the named transforms selected by visibility.
```

<a id="sym-1851459"></a>

## OCIO_NAMESPACE::Config::getNamedTransformNameByIndex

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1304 · prototype

```
const char * OCIO_NAMESPACE::Config::getNamedTransformNameByIndex(NamedTransformVisibility visibility,int index) const
```

Комментарий исходника

```
\brief Work on the named transforms selected by visibility (active or inactive).

Return an empty string for invalid index.
```

<a id="sym-1851460"></a>

## OCIO_NAMESPACE::Config::getNumNamedTransforms

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1308 · prototype

```
int OCIO_NAMESPACE::Config::getNumNamedTransforms() const
```

Комментарий исходника

```
Work on the active named transforms only.
```

<a id="sym-1851461"></a>

## OCIO_NAMESPACE::Config::getNamedTransformNameByIndex

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1311 · prototype

```
const char * OCIO_NAMESPACE::Config::getNamedTransformNameByIndex(int index) const
```

Комментарий исходника

```
Work on the active named transforms only and return an empty string for invalid index.
```

<a id="sym-1851462"></a>

## OCIO_NAMESPACE::Config::getIndexForNamedTransform

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1314 · prototype

```
int OCIO_NAMESPACE::Config::getIndexForNamedTransform(const char * name) const
```

Комментарий исходника

```
Get an index from the active named transforms only and return -1 if the name is not found.
```

<a id="sym-1851463"></a>

## OCIO_NAMESPACE::Config::getNamedTransform

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1320 · prototype

```
ConstNamedTransformRcPtr OCIO_NAMESPACE::Config::getNamedTransform(const char * name) const
```

Комментарий исходника

```
\brief Get the named transform from all the named transforms (i.e. active and inactive) and
    return null if the name is not found.
```

<a id="sym-1851464"></a>

## OCIO_NAMESPACE::Config::addNamedTransform

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1329 · prototype

```
void OCIO_NAMESPACE::Config::addNamedTransform(const ConstNamedTransformRcPtr & namedTransform)
```

Комментарий исходника

```
\brief Add or replace named transform.

\note
   Throws if namedTransform is null, name is missing, or no transform is set.  Also throws
   if the name or the aliases conflict with names or aliases already in the config.
```

<a id="sym-1851465"></a>

## OCIO_NAMESPACE::Config::removeNamedTransform

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1334 · prototype

```
void OCIO_NAMESPACE::Config::removeNamedTransform(const char * name)
```

Комментарий исходника

```
\brief Remove a named transform. (Does nothing if name is not found.)
```

<a id="sym-1851466"></a>

## OCIO_NAMESPACE::Config::clearNamedTransforms

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1337 · prototype

```
void OCIO_NAMESPACE::Config::clearNamedTransforms()
```

Комментарий исходника

```
Clear all named transforms.
```

<a id="sym-1851467"></a>

## OCIO_NAMESPACE::Config::getFileRules

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1344 · prototype

```
ConstFileRulesRcPtr OCIO_NAMESPACE::Config::getFileRules() const
```

Комментарий исходника

```
Get read-only version of the file rules.
```

<a id="sym-1851468"></a>

## OCIO_NAMESPACE::Config::setFileRules

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1352 · prototype

```
void OCIO_NAMESPACE::Config::setFileRules(ConstFileRulesRcPtr fileRules)
```

Комментарий исходника

```
\brief Set file rules.

\note
   The argument is cloned.
```

<a id="sym-1851469"></a>

## OCIO_NAMESPACE::Config::getColorSpaceFromFilepath

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1356 · prototype

```
const char * OCIO_NAMESPACE::Config::getColorSpaceFromFilepath(const char * filePath) const
```

Комментарий исходника

```
Get the color space of the first rule that matched filePath. (For v1 configs, this is
equivalent to calling parseColorSpaceFromString with strictparsing set to false.)
```

<a id="sym-1851470"></a>

## OCIO_NAMESPACE::Config::getColorSpaceFromFilepath

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1364 · prototype

```
const char * OCIO_NAMESPACE::Config::getColorSpaceFromFilepath(const char * filePath,size_t & ruleIndex) const
```

Комментарий исходника

```
Most applications will use the preceding method, but this method may be
used for applications that want to know which was the highest priority rule to match
filePath. \ref FileRules::getNumCustomKeys and custom keys methods
may then be used to get additional information about the matching rule.
```

<a id="sym-1851471"></a>

## OCIO_NAMESPACE::Config::filepathOnlyMatchesDefaultRule

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1373 · prototype

```
bool OCIO_NAMESPACE::Config::filepathOnlyMatchesDefaultRule(const char * filePath) const
```

Комментарий исходника

```
\brief

Returns true if the only rule matched by filePath is the default rule.
This is a convenience method for applications that want to require the user to manually
choose a color space when strictParsing is true and no other rules match.
```

<a id="sym-1851472"></a>

## OCIO_NAMESPACE::Config::parseColorSpaceFromString

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1385 · prototype

```
OCIO_DEPRECATED ("This was marked as deprecated starting in v2.0, please use Config::getColorSpaceFromFilepath().")const char * OCIO_NAMESPACE::Config::parseColorSpaceFromString(const char * str) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851473"></a>

## OCIO_NAMESPACE::Config::isStrictParsingEnabled

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1387 · prototype

```
bool OCIO_NAMESPACE::Config::isStrictParsingEnabled() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851474"></a>

## OCIO_NAMESPACE::Config::setStrictParsingEnabled

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1388 · prototype

```
void OCIO_NAMESPACE::Config::setStrictParsingEnabled(bool enabled)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851475"></a>

## OCIO_NAMESPACE::Config::getProcessor

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1400 · prototype

```
ConstProcessorRcPtr OCIO_NAMESPACE::Config::getProcessor(const ConstContextRcPtr & context,const ConstColorSpaceRcPtr & srcColorSpace,const ConstColorSpaceRcPtr & dstColorSpace) const
```

Комментарий исходника

```
Get the processor to apply a ColorSpaceTransform from a source to a destination
color space.
```

<a id="sym-1851476"></a>

## OCIO_NAMESPACE::Config::getProcessor

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1403 · prototype

```
ConstProcessorRcPtr OCIO_NAMESPACE::Config::getProcessor(const ConstColorSpaceRcPtr & srcColorSpace,const ConstColorSpaceRcPtr & dstColorSpace) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851477"></a>

## OCIO_NAMESPACE::Config::getProcessor

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1412 · prototype

```
ConstProcessorRcPtr OCIO_NAMESPACE::Config::getProcessor(const char * srcColorSpaceName,const char * dstColorSpaceName) const
```

Комментарий исходника

```
\brief

\note
   Names can be colorspace name, role name, or a combination of both.
```

<a id="sym-1851478"></a>

## OCIO_NAMESPACE::Config::getProcessor

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1414 · prototype

```
ConstProcessorRcPtr OCIO_NAMESPACE::Config::getProcessor(const ConstContextRcPtr & context,const char * srcColorSpaceName,const char * dstColorSpaceName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851479"></a>

## OCIO_NAMESPACE::Config::getProcessor

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1420 · prototype

```
ConstProcessorRcPtr OCIO_NAMESPACE::Config::getProcessor(const char * srcColorSpaceName,const char * display,const char * view,TransformDirection direction) const
```

Комментарий исходника

```
Get the processor to apply a DisplayViewTransform for a display and view.  Refer to the
Display/View Registration section above for more info on the display and view arguments.
```

<a id="sym-1851480"></a>

## OCIO_NAMESPACE::Config::getProcessor

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1425 · prototype

```
ConstProcessorRcPtr OCIO_NAMESPACE::Config::getProcessor(const ConstContextRcPtr & context,const char * srcColorSpaceName,const char * display,const char * view,TransformDirection direction) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851481"></a>

## OCIO_NAMESPACE::Config::getProcessor

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1432 · prototype

```
ConstProcessorRcPtr OCIO_NAMESPACE::Config::getProcessor(const ConstNamedTransformRcPtr & namedTransform,TransformDirection direction) const
```

Комментарий исходника

```
Get the processor to apply a NamedTransform in the specified direction.
```

<a id="sym-1851482"></a>

## OCIO_NAMESPACE::Config::getProcessor

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1434 · prototype

```
ConstProcessorRcPtr OCIO_NAMESPACE::Config::getProcessor(const ConstContextRcPtr & context,const ConstNamedTransformRcPtr & namedTransform,TransformDirection direction) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851483"></a>

## OCIO_NAMESPACE::Config::getProcessor

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1438 · prototype

```
ConstProcessorRcPtr OCIO_NAMESPACE::Config::getProcessor(const char * namedTransformName,TransformDirection direction) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851484"></a>

## OCIO_NAMESPACE::Config::getProcessor

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1440 · prototype

```
ConstProcessorRcPtr OCIO_NAMESPACE::Config::getProcessor(const ConstContextRcPtr & context,const char * namedTransformName,TransformDirection direction) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851485"></a>

## OCIO_NAMESPACE::Config::getProcessor

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1450 · prototype

```
ConstProcessorRcPtr OCIO_NAMESPACE::Config::getProcessor(const ConstTransformRcPtr & transform) const
```

Комментарий исходника

```
\brief Get the processor for the specified transform.

 Not often needed, but will allow for the re-use of atomic OCIO
 functionality (such as to apply an individual LUT file).
```

<a id="sym-1851486"></a>

## OCIO_NAMESPACE::Config::getProcessor

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1451 · prototype

```
ConstProcessorRcPtr OCIO_NAMESPACE::Config::getProcessor(const ConstTransformRcPtr & transform,TransformDirection direction) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851487"></a>

## OCIO_NAMESPACE::Config::getProcessor

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1453 · prototype

```
ConstProcessorRcPtr OCIO_NAMESPACE::Config::getProcessor(const ConstContextRcPtr & context,const ConstTransformRcPtr & transform,TransformDirection direction) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851488"></a>

## OCIO_NAMESPACE::Config::GetProcessorToBuiltinColorSpace

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1483 · prototype

```
ConstProcessorRcPtr OCIO_NAMESPACE::Config::GetProcessorToBuiltinColorSpace(ConstConfigRcPtr srcConfig,const char * srcColorSpaceName,const char * builtinColorSpaceName)
```

Комментарий исходника

```
\brief Get a Processor to or from a known external color space.

These methods provide a way to interface color spaces in a config with known standard 
external color spaces. The set of external color space are those contained in the current 
default Built-in config. This includes common spaces such as "Linear Rec.709 (sRGB)", 
"sRGB - Texture", "ACEScg", and "ACES2065-1".

If the source config defines the necessary Interchange Role (typically "aces_interchange"), 
then the conversion will be well-defined and equivalent to calling GetProcessorFromConfigs
with the source config and the Built-in config.

However, if the Interchange Roles are not present, heuristics will be used to try and 
identify a common color space in the source config that may be used to allow the conversion 
to proceed. If the heuristics fail to find a suitable space, an exception is thrown. 
The heuristics may evolve, so the results returned by this function for a given source config 
and color space may change in future releases of the library. However, the Interchange Roles 
are required in config versions 2.2 and higher, so it is hoped that the need for the heuristics 
will decrease over time.

\param srcConfig The user's source config.
\param srcColorSpaceName The name of the color space in the source config.
\param builtinColorSpaceName The name of the color space in the current default Built-in config.

\throw Exception if either the src or builtin interchange space cannot be identified.
```

<a id="sym-1851489"></a>

## OCIO_NAMESPACE::Config::GetProcessorFromBuiltinColorSpace

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1493 · prototype

```
ConstProcessorRcPtr OCIO_NAMESPACE::Config::GetProcessorFromBuiltinColorSpace(const char * builtinColorSpaceName,ConstConfigRcPtr srcConfig,const char * srcColorSpaceName)
```

Комментарий исходника

```
\brief See description of GetProcessorToBuiltinColorSpace.

\param builtinColorSpaceName The name of the color space in the current default Built-in config.
\param srcConfig The user's source config.
\param srcColorSpaceName The name of the color space in the source config.
```

<a id="sym-1851490"></a>

## OCIO_NAMESPACE::Config::GetProcessorFromConfigs

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1504 · prototype

```
ConstProcessorRcPtr OCIO_NAMESPACE::Config::GetProcessorFromConfigs(const ConstConfigRcPtr & srcConfig,const char * srcColorSpaceName,const ConstConfigRcPtr & dstConfig,const char * dstColorSpaceName)
```

Комментарий исходника

```
\brief Get a processor to convert between color spaces in two separate configs.

This relies on both configs having the aces_interchange role (when srcName
is scene-referred) or the role cie_xyz_d65_interchange (when srcName is
display-referred) defined.  An exception is thrown if that is not the case.
```

<a id="sym-1851491"></a>

## OCIO_NAMESPACE::Config::GetProcessorFromConfigs

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1508 · prototype

```
ConstProcessorRcPtr OCIO_NAMESPACE::Config::GetProcessorFromConfigs(const ConstContextRcPtr & srcContext,const ConstConfigRcPtr & srcConfig,const char * srcColorSpaceName,const ConstContextRcPtr & dstContext,const ConstConfigRcPtr & dstConfig,const char * dstColorSpaceName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851492"></a>

## OCIO_NAMESPACE::Config::GetProcessorFromConfigs

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1522 · prototype

```
ConstProcessorRcPtr OCIO_NAMESPACE::Config::GetProcessorFromConfigs(const ConstConfigRcPtr & srcConfig,const char * srcColorSpaceName,const char * srcInterchangeName,const ConstConfigRcPtr & dstConfig,const char * dstColorSpaceName,const char * dstInterchangeName)
```

Комментарий исходника

```
The srcInterchangeName and dstInterchangeName must refer to a pair of
color spaces in the two configs that are the same.  A role name may also be used.

Note: For all of the two-config GetProcessor functions, if either the source or 
destination color spaces are data spaces, the entire processor will be a no-op.
```

<a id="sym-1851493"></a>

## OCIO_NAMESPACE::Config::GetProcessorFromConfigs

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1529 · prototype

```
ConstProcessorRcPtr OCIO_NAMESPACE::Config::GetProcessorFromConfigs(const ConstContextRcPtr & srcContext,const ConstConfigRcPtr & srcConfig,const char * srcColorSpaceName,const char * srcInterchangeName,const ConstContextRcPtr & dstContext,const ConstConfigRcPtr & dstConfig,const char * dstColorSpaceName,const char * dstInterchangeName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851494"></a>

## OCIO_NAMESPACE::Config::GetProcessorFromConfigs

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1542 · prototype

```
ConstProcessorRcPtr OCIO_NAMESPACE::Config::GetProcessorFromConfigs(const ConstConfigRcPtr & srcConfig,const char * srcColorSpaceName,const ConstConfigRcPtr & dstConfig,const char * dstDisplay,const char * dstView,TransformDirection direction)
```

Комментарий исходника

```
\brief Get a processor to convert from a color space to a display and view in
     two separate configs.
```

<a id="sym-1851495"></a>

## OCIO_NAMESPACE::Config::GetProcessorFromConfigs

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1549 · prototype

```
ConstProcessorRcPtr OCIO_NAMESPACE::Config::GetProcessorFromConfigs(const ConstContextRcPtr & srcContext,const ConstConfigRcPtr & srcConfig,const char * srcColorSpaceName,const ConstContextRcPtr & dstContext,const ConstConfigRcPtr & dstConfig,const char * dstDisplay,const char * dstView,TransformDirection direction)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851496"></a>

## OCIO_NAMESPACE::Config::GetProcessorFromConfigs

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1562 · prototype

```
ConstProcessorRcPtr OCIO_NAMESPACE::Config::GetProcessorFromConfigs(const ConstConfigRcPtr & srcConfig,const char * srcColorSpaceName,const char * srcInterchangeName,const ConstConfigRcPtr & dstConfig,const char * dstDisplay,const char * dstView,const char * dstInterchangeName,TransformDirection direction)
```

Комментарий исходника

```
The srcInterchangeName and dstInterchangeName must refer to a pair of
color spaces in the two configs that are the same.  A role name may also be used.
```

<a id="sym-1851497"></a>

## OCIO_NAMESPACE::Config::GetProcessorFromConfigs

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1571 · prototype

```
ConstProcessorRcPtr OCIO_NAMESPACE::Config::GetProcessorFromConfigs(const ConstContextRcPtr & srcContext,const ConstConfigRcPtr & srcConfig,const char * srcColorSpaceName,const char * srcInterchangeName,const ConstContextRcPtr & dstContext,const ConstConfigRcPtr & dstConfig,const char * dstDisplay,const char * dstView,const char * dstInterchangeName,TransformDirection direction)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851498"></a>

## OCIO_NAMESPACE::Config::getProcessorCacheFlags

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1583 · prototype

```
ProcessorCacheFlags OCIO_NAMESPACE::Config::getProcessorCacheFlags() const
```

Комментарий исходника

```
Get the Processor Cache flags.
```

<a id="sym-1851499"></a>

## OCIO_NAMESPACE::Config::setProcessorCacheFlags

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1588 · prototype

```
void OCIO_NAMESPACE::Config::setProcessorCacheFlags(ProcessorCacheFlags flags) const
```

Комментарий исходника

```
Control the caching of processors in the config instance.  By default, caching is on.
The flags allow turning caching off entirely or only turning it off if dynamic
properties are being used by the processor.
```

<a id="sym-1851500"></a>

## OCIO_NAMESPACE::Config::clearProcessorCache

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1597 · prototype

```
void OCIO_NAMESPACE::Config::clearProcessorCache()
```

Комментарий исходника

```
\brief Clears this config's cache of Processor, CPUProcessor, and GPUProcessor instances. 

This must be done if any of the LUT files used by these Processors have been modified. 
Note that setProcessorCacheFlags(PROCESSOR_CACHE_OFF) turns off caching but does not clear 
any existing cache.
```

<a id="sym-1851501"></a>

## OCIO_NAMESPACE::Config::setConfigIOProxy

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1601 · prototype

```
void OCIO_NAMESPACE::Config::setConfigIOProxy(ConfigIOProxyRcPtr ciop)
```

Комментарий исходника

```
Set the ConfigIOProxy object used to provision the config and LUTs from somewhere other
than the file system.  (This is set on the config's embedded Context object.)
```

<a id="sym-1851502"></a>

## OCIO_NAMESPACE::Config::getConfigIOProxy

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1602 · prototype

```
ConfigIOProxyRcPtr OCIO_NAMESPACE::Config::getConfigIOProxy() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851503"></a>

## OCIO_NAMESPACE::Config::isArchivable

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1627 · prototype

```
bool OCIO_NAMESPACE::Config::isArchivable() const
```

Комментарий исходника

```
\brief Verify if the config is archivable.

A config is not archivable if any of the following are true:
-- The working directory is not set
-- It contains FileTransforms with a src outside the working directory
-- The search path contains paths outside the working directory
-- The search path contains paths that start with a context variable

Context variables are allowed but the intent is that they may only resolve to paths that
are within or below the working directory.  This is because the archiving function will
only archive files that are within the working directory in order to ensure that if it is
later expanded, that it will not create any files outside this directory.

For example, a context variable on the search path intended to contain the name of a 
sub-directory under the working directory must have the form "./$DIR_NAME" rather than just
"$DIR_NAME" to be considered archivable.  This is imperfect since there is no way to
prevent the context variable from creating a path outside the working dir, but it should
at least draw attention to the fact that the archive would fail if used with context vars
that try to abuse the intended functionality.

\return bool Archivable if true.
```

<a id="sym-1851504"></a>

## OCIO_NAMESPACE::Config::archive

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1653 · prototype

```
void OCIO_NAMESPACE::Config::archive(std::ostream & ostream) const
```

Комментарий исходника

```
\brief Archive the config and its LUTs into the specified output stream.

The config is archived by serializing the Config object into a file named "config.ocio" and
then walking through the current working directory and any sub-directories.  Any files that
have an extension matching a supported LUT file format are added to the archive.  Any files
that do not have an extension (or have some unsupported LUT extension, including .ocio),
will not be added to the archive. To reiterate, it is the in-memory Config object that is
archived, and not any .ocio file in the current working directory.  The directory structure
relative to the working directory is preserved.  No files outside the working directory are
archived so that if it is later expanded, no files will be created outside the working dir.

The reason the archive is created using all supported LUT file extensions rather than by
trying to resolve all the FileTransforms in the Config to specific files is because of the
goal to allow context variables to continue to work.

If a Config is created with CreateFromStream, CreateFromFile with an OCIOZ archive, or 
CreateFromConfigIOProxy, it cannot be archived unless the working directory is manually set 
to a directory that contains any necessary LUT files. 

The provided output stream must be closed by the caller, if necessary (e.g., an ofstream).

\param ostream The output stream to write to.
```

<a id="sym-1851505"></a>

## OCIO_NAMESPACE::Config::Config

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1655 · prototype

```
OCIO_NAMESPACE::Config::Config(const Config &)
```

Явное объявление · строки 1655–1655

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1851506"></a>

## OCIO_NAMESPACE::Config::operator =

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1656 · prototype

```
Config & OCIO_NAMESPACE::Config::operator =(const Config &)
```

Явное объявление · строки 1656–1656

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1851507"></a>

## OCIO_NAMESPACE::Config::~Config

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1659 · prototype

```
OCIO_NAMESPACE::Config::~Config()
```

Комментарий исходника

```
Do not use (needed only for pybind11).
```

<a id="sym-1851508"></a>

## OCIO_NAMESPACE::Config::Config

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1662 · prototype

```
OCIO_NAMESPACE::Config::Config()
```

Вхождение вызова · строки 1662–1662

```
1662 В теле другой функции вызывается Config(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1851509"></a>

## OCIO_NAMESPACE::Config::deleter

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1664 · prototype

```
void OCIO_NAMESPACE::Config::deleter(Config * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851510"></a>

## OCIO_NAMESPACE::Config::getImpl

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1668 · function

```
Impl * OCIO_NAMESPACE::Config::getImpl()
```

AST · строки 1668–1668

```
1668 Возвращает m_impl
```

<a id="sym-1851511"></a>

## OCIO_NAMESPACE::Config::getImpl

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1669 · function

```
const Impl * OCIO_NAMESPACE::Config::getImpl() const
```

AST · строки 1669–1669

```
1669 Возвращает m_impl
```

<a id="sym-1851512"></a>

## OCIO_NAMESPACE::operator <<

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1672 · prototype

```
OCIOEXPORT std::ostream & OCIO_NAMESPACE::operator <<(std::ostream &,const Config &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851513"></a>

## OCIO_NAMESPACE::FileRules::Create

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1739 · prototype

```
FileRulesRcPtr OCIO_NAMESPACE::FileRules::Create()
```

Комментарий исходника

```
Creates FileRules for a Config. File rules will contain the default rule
using the default role. The default rule cannot be removed.
```

<a id="sym-1851514"></a>

## OCIO_NAMESPACE::FileRules::createEditableCopy

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1742 · prototype

```
FileRulesRcPtr OCIO_NAMESPACE::FileRules::createEditableCopy() const
```

Комментарий исходника

```
The method clones the content decoupling the two instances.
```

<a id="sym-1851515"></a>

## OCIO_NAMESPACE::FileRules::getNumEntries

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1745 · prototype

```
size_t OCIO_NAMESPACE::FileRules::getNumEntries() const
```

Комментарий исходника

```
Does include default rule. Result will be at least 1.
```

<a id="sym-1851516"></a>

## OCIO_NAMESPACE::FileRules::getIndexForRule

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1748 · prototype

```
size_t OCIO_NAMESPACE::FileRules::getIndexForRule(const char * ruleName) const
```

Комментарий исходника

```
Get the index from the rule name. Throws if the rule is not found.
```

<a id="sym-1851517"></a>

## OCIO_NAMESPACE::FileRules::getName

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1751 · prototype

```
const char * OCIO_NAMESPACE::FileRules::getName(size_t ruleIndex) const
```

Комментарий исходника

```
Get name of the rule.
```

<a id="sym-1851518"></a>

## OCIO_NAMESPACE::FileRules::getPattern

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1754 · prototype

```
const char * OCIO_NAMESPACE::FileRules::getPattern(size_t ruleIndex) const
```

Комментарий исходника

```
Setting pattern will erase regex.
```

<a id="sym-1851519"></a>

## OCIO_NAMESPACE::FileRules::setPattern

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1755 · prototype

```
void OCIO_NAMESPACE::FileRules::setPattern(size_t ruleIndex,const char * pattern)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851520"></a>

## OCIO_NAMESPACE::FileRules::getExtension

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1758 · prototype

```
const char * OCIO_NAMESPACE::FileRules::getExtension(size_t ruleIndex) const
```

Комментарий исходника

```
Setting extension will erase regex.
```

<a id="sym-1851521"></a>

## OCIO_NAMESPACE::FileRules::setExtension

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1759 · prototype

```
void OCIO_NAMESPACE::FileRules::setExtension(size_t ruleIndex,const char * extension)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851522"></a>

## OCIO_NAMESPACE::FileRules::getRegex

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1762 · prototype

```
const char * OCIO_NAMESPACE::FileRules::getRegex(size_t ruleIndex) const
```

Комментарий исходника

```
Setting a regex will erase pattern & extension.
```

<a id="sym-1851523"></a>

## OCIO_NAMESPACE::FileRules::setRegex

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1763 · prototype

```
void OCIO_NAMESPACE::FileRules::setRegex(size_t ruleIndex,const char * regex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851524"></a>

## OCIO_NAMESPACE::FileRules::getColorSpace

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1766 · prototype

```
const char * OCIO_NAMESPACE::FileRules::getColorSpace(size_t ruleIndex) const
```

Комментарий исходника

```
Set the rule's color space (may also be a role).
```

<a id="sym-1851525"></a>

## OCIO_NAMESPACE::FileRules::setColorSpace

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1767 · prototype

```
void OCIO_NAMESPACE::FileRules::setColorSpace(size_t ruleIndex,const char * colorSpace)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851526"></a>

## OCIO_NAMESPACE::FileRules::getNumCustomKeys

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1770 · prototype

```
size_t OCIO_NAMESPACE::FileRules::getNumCustomKeys(size_t ruleIndex) const
```

Комментарий исходника

```
Get number of key/value pairs.
```

<a id="sym-1851527"></a>

## OCIO_NAMESPACE::FileRules::getCustomKeyName

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1772 · prototype

```
const char * OCIO_NAMESPACE::FileRules::getCustomKeyName(size_t ruleIndex,size_t key) const
```

Комментарий исходника

```
Get name of key.
```

<a id="sym-1851528"></a>

## OCIO_NAMESPACE::FileRules::getCustomKeyValue

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1774 · prototype

```
const char * OCIO_NAMESPACE::FileRules::getCustomKeyValue(size_t ruleIndex,size_t key) const
```

Комментарий исходника

```
Get value for the key.
```

<a id="sym-1851529"></a>

## OCIO_NAMESPACE::FileRules::setCustomKey

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1779 · prototype

```
void OCIO_NAMESPACE::FileRules::setCustomKey(size_t ruleIndex,const char * key,const char * value)
```

Комментарий исходника

```
Adds a key/value or replace value if key exists. Setting a NULL or an
empty value will erase the key.
```

<a id="sym-1851530"></a>

## OCIO_NAMESPACE::FileRules::insertRule

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1795 · prototype

```
void OCIO_NAMESPACE::FileRules::insertRule(size_t ruleIndex,const char * name,const char * colorSpace,const char * pattern,const char * extension)
```

Комментарий исходника

```
\brief Insert a rule at a given ruleIndex.

Rule currently at ruleIndex will be pushed to index: ruleIndex + 1.
Name must be unique.
- "Default" is a reserved name for the default rule. The default rule is automatically
added and can't be removed. (see \ref FileRules::setDefaultRuleColorSpace ).
- "ColorSpaceNamePathSearch" is also a reserved name
(see \ref FileRules::insertPathSearchRule ).

Will throw if pattern, extension or regex is a null or empty string.

Will throw if ruleIndex is not less than \ref FileRules::getNumEntries .
```

<a id="sym-1851531"></a>

## OCIO_NAMESPACE::FileRules::insertRule

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1797 · prototype

```
void OCIO_NAMESPACE::FileRules::insertRule(size_t ruleIndex,const char * name,const char * colorSpace,const char * regex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851532"></a>

## OCIO_NAMESPACE::FileRules::insertPathSearchRule

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1805 · prototype

```
void OCIO_NAMESPACE::FileRules::insertPathSearchRule(size_t ruleIndex)
```

Комментарий исходника

```
\brief Helper function to insert a rule. 

Uses \ref Config:parseColorSpaceFromString to search the path for any of
the color spaces named in the config (as per OCIO v1).
```

<a id="sym-1851533"></a>

## OCIO_NAMESPACE::FileRules::setDefaultRuleColorSpace

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1807 · prototype

```
void OCIO_NAMESPACE::FileRules::setDefaultRuleColorSpace(const char * colorSpace)
```

Комментарий исходника

```
Helper function to set the color space for the default rule.
```

<a id="sym-1851534"></a>

## OCIO_NAMESPACE::FileRules::removeRule

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1816 · prototype

```
void OCIO_NAMESPACE::FileRules::removeRule(size_t ruleIndex)
```

Комментарий исходника

```
\brief

\note
     Default rule can't be removed.
Will throw if ruleIndex + 1 is not less than \ref FileRules::getNumEntries .
```

<a id="sym-1851535"></a>

## OCIO_NAMESPACE::FileRules::increaseRulePriority

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1819 · prototype

```
void OCIO_NAMESPACE::FileRules::increaseRulePriority(size_t ruleIndex)
```

Комментарий исходника

```
Move a rule closer to the start of the list by one position.
```

<a id="sym-1851536"></a>

## OCIO_NAMESPACE::FileRules::decreaseRulePriority

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1822 · prototype

```
void OCIO_NAMESPACE::FileRules::decreaseRulePriority(size_t ruleIndex)
```

Комментарий исходника

```
Move a rule closer to the end of the list by one position.
```

<a id="sym-1851537"></a>

## OCIO_NAMESPACE::FileRules::isDefault

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1828 · prototype

```
bool OCIO_NAMESPACE::FileRules::isDefault() const
```

Комментарий исходника

```
Check if there is only the default rule using default role and no custom key. This is the
default FileRules state when creating a new config.
```

<a id="sym-1851538"></a>

## OCIO_NAMESPACE::FileRules::FileRules

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1830 · prototype

```
OCIO_NAMESPACE::FileRules::FileRules(const FileRules &)
```

Явное объявление · строки 1830–1830

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1851539"></a>

## OCIO_NAMESPACE::FileRules::operator =

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1831 · prototype

```
FileRules & OCIO_NAMESPACE::FileRules::operator =(const FileRules &)
```

Явное объявление · строки 1831–1831

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1851540"></a>

## OCIO_NAMESPACE::FileRules::~FileRules

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1834 · prototype

```
OCIO_NAMESPACE::FileRules::~FileRules()
```

Комментарий исходника

```
Do not use (needed only for pybind11).
```

<a id="sym-1851541"></a>

## OCIO_NAMESPACE::FileRules::FileRules

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1837 · prototype

```
OCIO_NAMESPACE::FileRules::FileRules()
```

Вхождение вызова · строки 1837–1837

```
1837 В теле другой функции вызывается FileRules(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1851542"></a>

## OCIO_NAMESPACE::FileRules::deleter

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1839 · prototype

```
void OCIO_NAMESPACE::FileRules::deleter(FileRules * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851543"></a>

## OCIO_NAMESPACE::FileRules::getImpl

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1845 · function

```
Impl * OCIO_NAMESPACE::FileRules::getImpl()
```

AST · строки 1845–1845

```
1845 Возвращает m_impl
```

<a id="sym-1851544"></a>

## OCIO_NAMESPACE::FileRules::getImpl

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1846 · function

```
const Impl * OCIO_NAMESPACE::FileRules::getImpl() const
```

AST · строки 1846–1846

```
1846 Возвращает m_impl
```

<a id="sym-1851545"></a>

## OCIO_NAMESPACE::operator <<

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1849 · prototype

```
OCIOEXPORT std::ostream & OCIO_NAMESPACE::operator <<(std::ostream &,const FileRules &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851546"></a>

## OCIO_NAMESPACE::ViewingRules::Create

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1879 · prototype

```
ViewingRulesRcPtr OCIO_NAMESPACE::ViewingRules::Create()
```

Комментарий исходника

```
Creates ViewingRules for a Config.
```

<a id="sym-1851547"></a>

## OCIO_NAMESPACE::ViewingRules::createEditableCopy

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1882 · prototype

```
ViewingRulesRcPtr OCIO_NAMESPACE::ViewingRules::createEditableCopy() const
```

Комментарий исходника

```
The method clones the content decoupling the two instances.
```

<a id="sym-1851548"></a>

## OCIO_NAMESPACE::ViewingRules::getNumEntries

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1884 · prototype

```
size_t OCIO_NAMESPACE::ViewingRules::getNumEntries() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851549"></a>

## OCIO_NAMESPACE::ViewingRules::getIndexForRule

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1890 · prototype

```
size_t OCIO_NAMESPACE::ViewingRules::getIndexForRule(const char * ruleName) const
```

Комментарий исходника

```
Get the index from the rule name. Will throw if there is no rule named
ruleName.
```

<a id="sym-1851550"></a>

## OCIO_NAMESPACE::ViewingRules::getName

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1893 · prototype

```
const char * OCIO_NAMESPACE::ViewingRules::getName(size_t ruleIndex) const
```

Комментарий исходника

```
Get name of the rule. Will throw if ruleIndex is invalid.
```

<a id="sym-1851551"></a>

## OCIO_NAMESPACE::ViewingRules::getNumColorSpaces

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1896 · prototype

```
size_t OCIO_NAMESPACE::ViewingRules::getNumColorSpaces(size_t ruleIndex) const
```

Комментарий исходника

```
Get number of colorspaces. Will throw if ruleIndex is invalid.
```

<a id="sym-1851552"></a>

## OCIO_NAMESPACE::ViewingRules::getColorSpace

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1898 · prototype

```
const char * OCIO_NAMESPACE::ViewingRules::getColorSpace(size_t ruleIndex,size_t colorSpaceIndex) const
```

Комментарий исходника

```
Get colorspace name. Will throw if ruleIndex or colorSpaceIndex is invalid.
```

<a id="sym-1851553"></a>

## OCIO_NAMESPACE::ViewingRules::addColorSpace

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1906 · prototype

```
void OCIO_NAMESPACE::ViewingRules::addColorSpace(size_t ruleIndex,const char * colorSpace)
```

Комментарий исходника

```
\brief

Add colorspace name. Will throw if:
* RuleIndex is invalid.
* \ref ViewingRules::getNumEncodings is not 0.
```

<a id="sym-1851554"></a>

## OCIO_NAMESPACE::ViewingRules::removeColorSpace

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1908 · prototype

```
void OCIO_NAMESPACE::ViewingRules::removeColorSpace(size_t ruleIndex,size_t colorSpaceIndex)
```

Комментарий исходника

```
Remove colorspace. Will throw if ruleIndex or colorSpaceIndex is invalid.
```

<a id="sym-1851555"></a>

## OCIO_NAMESPACE::ViewingRules::getNumEncodings

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1911 · prototype

```
size_t OCIO_NAMESPACE::ViewingRules::getNumEncodings(size_t ruleIndex) const
```

Комментарий исходника

```
Get number of encodings. Will throw if ruleIndex is invalid.
```

<a id="sym-1851556"></a>

## OCIO_NAMESPACE::ViewingRules::getEncoding

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1913 · prototype

```
const char * OCIO_NAMESPACE::ViewingRules::getEncoding(size_t ruleIndex,size_t encodingIndex) const
```

Комментарий исходника

```
Get encoding name. Will throw if ruleIndex or encodingIndex is invalid.
```

<a id="sym-1851557"></a>

## OCIO_NAMESPACE::ViewingRules::addEncoding

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1921 · prototype

```
void OCIO_NAMESPACE::ViewingRules::addEncoding(size_t ruleIndex,const char * encoding)
```

Комментарий исходника

```
\brief
Add encoding name. Will throw if:
* RuleIndex is invalid.
* \ref ViewingRules::getNumColorSpaces is not 0.
```

<a id="sym-1851558"></a>

## OCIO_NAMESPACE::ViewingRules::removeEncoding

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1923 · prototype

```
void OCIO_NAMESPACE::ViewingRules::removeEncoding(size_t ruleIndex,size_t encodingIndex)
```

Комментарий исходника

```
Remove encoding. Will throw if ruleIndex or encodingIndex is invalid.
```

<a id="sym-1851559"></a>

## OCIO_NAMESPACE::ViewingRules::getNumCustomKeys

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1926 · prototype

```
size_t OCIO_NAMESPACE::ViewingRules::getNumCustomKeys(size_t ruleIndex) const
```

Комментарий исходника

```
Get number of key/value pairs. Will throw if ruleIndex is invalid.
```

<a id="sym-1851560"></a>

## OCIO_NAMESPACE::ViewingRules::getCustomKeyName

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1928 · prototype

```
const char * OCIO_NAMESPACE::ViewingRules::getCustomKeyName(size_t ruleIndex,size_t keyIndex) const
```

Комментарий исходника

```
Get name of key. Will throw if ruleIndex or keyIndex is invalid.
```

<a id="sym-1851561"></a>

## OCIO_NAMESPACE::ViewingRules::getCustomKeyValue

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1930 · prototype

```
const char * OCIO_NAMESPACE::ViewingRules::getCustomKeyValue(size_t ruleIndex,size_t keyIndex) const
```

Комментарий исходника

```
Get value for the key. Will throw if ruleIndex or keyIndex is invalid.
```

<a id="sym-1851562"></a>

## OCIO_NAMESPACE::ViewingRules::setCustomKey

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1935 · prototype

```
void OCIO_NAMESPACE::ViewingRules::setCustomKey(size_t ruleIndex,const char * key,const char * value)
```

Комментарий исходника

```
Adds a key/value or replace value if key exists. Setting a NULL or an
empty value will erase the key. Will throw if ruleIndex is invalid.
```

<a id="sym-1851563"></a>

## OCIO_NAMESPACE::ViewingRules::insertRule

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1946 · prototype

```
void OCIO_NAMESPACE::ViewingRules::insertRule(size_t ruleIndex,const char * ruleName)
```

Комментарий исходника

```
\brief Insert a rule at a given ruleIndex.

Rule currently at ruleIndex will be pushed to index: ruleIndex + 1. If ruleIndex is 
\ref ViewingRules::getNumEntries, a new rule will be added at the end. Will throw if:
* RuleIndex is invalid (must be less than or equal to
  \ref ViewingRules::getNumEntries).
* RuleName already exists.
```

<a id="sym-1851564"></a>

## OCIO_NAMESPACE::ViewingRules::removeRule

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1949 · prototype

```
void OCIO_NAMESPACE::ViewingRules::removeRule(size_t ruleIndex)
```

Комментарий исходника

```
Remove a rule. Throws if ruleIndex is not valid.
```

<a id="sym-1851565"></a>

## OCIO_NAMESPACE::ViewingRules::ViewingRules

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1951 · prototype

```
OCIO_NAMESPACE::ViewingRules::ViewingRules(const ViewingRules &)
```

Явное объявление · строки 1951–1951

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1851566"></a>

## OCIO_NAMESPACE::ViewingRules::operator =

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1952 · prototype

```
ViewingRules & OCIO_NAMESPACE::ViewingRules::operator =(const ViewingRules &)
```

Явное объявление · строки 1952–1952

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1851567"></a>

## OCIO_NAMESPACE::ViewingRules::~ViewingRules

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1954 · prototype

```
OCIO_NAMESPACE::ViewingRules::~ViewingRules()
```

Комментарий исходника

```
Do not use (needed only for pybind11).
```

<a id="sym-1851568"></a>

## OCIO_NAMESPACE::ViewingRules::ViewingRules

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1957 · prototype

```
OCIO_NAMESPACE::ViewingRules::ViewingRules()
```

Вхождение вызова · строки 1957–1957

```
1957 В теле другой функции вызывается ViewingRules(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1851569"></a>

## OCIO_NAMESPACE::ViewingRules::deleter

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1959 · prototype

```
void OCIO_NAMESPACE::ViewingRules::deleter(ViewingRules * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851570"></a>

## OCIO_NAMESPACE::ViewingRules::getImpl

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1965 · function

```
Impl * OCIO_NAMESPACE::ViewingRules::getImpl()
```

AST · строки 1965–1965

```
1965 Возвращает m_impl
```

<a id="sym-1851571"></a>

## OCIO_NAMESPACE::ViewingRules::getImpl

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1966 · function

```
const Impl * OCIO_NAMESPACE::ViewingRules::getImpl() const
```

AST · строки 1966–1966

```
1966 Возвращает m_impl
```

<a id="sym-1851572"></a>

## OCIO_NAMESPACE::operator <<

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1969 · prototype

```
OCIOEXPORT std::ostream & OCIO_NAMESPACE::operator <<(std::ostream &,const ViewingRules &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851573"></a>

## OCIO_NAMESPACE::ColorSpace::Create

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1987 · prototype

```
ColorSpaceRcPtr OCIO_NAMESPACE::ColorSpace::Create()
```

Реализация для этой записи пока не установлена.

<a id="sym-1851574"></a>

## OCIO_NAMESPACE::ColorSpace::Create

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1989 · prototype

```
ColorSpaceRcPtr OCIO_NAMESPACE::ColorSpace::Create(ReferenceSpaceType referenceSpace)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851575"></a>

## OCIO_NAMESPACE::ColorSpace::createEditableCopy

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1991 · prototype

```
ColorSpaceRcPtr OCIO_NAMESPACE::ColorSpace::createEditableCopy() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851576"></a>

## OCIO_NAMESPACE::ColorSpace::getName

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1993 · prototype

```
const char * OCIO_NAMESPACE::ColorSpace::getName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851577"></a>

## OCIO_NAMESPACE::ColorSpace::setName

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1995 · prototype

```
void OCIO_NAMESPACE::ColorSpace::setName(const char * name)
```

Комментарий исходника

```
If the name is already an alias, that alias is removed.
```

<a id="sym-1851578"></a>

## OCIO_NAMESPACE::ColorSpace::getNumAliases

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1997 · prototype

```
size_t OCIO_NAMESPACE::ColorSpace::getNumAliases() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851579"></a>

## OCIO_NAMESPACE::ColorSpace::getAlias

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 1999 · prototype

```
const char * OCIO_NAMESPACE::ColorSpace::getAlias(size_t idx) const
```

Комментарий исходника

```
Return empty string if idx is out of range.
```

<a id="sym-1851580"></a>

## OCIO_NAMESPACE::ColorSpace::hasAlias

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2001 · prototype

```
bool OCIO_NAMESPACE::ColorSpace::hasAlias(const char * alias) const
```

Комментарий исходника

```
Return true if alias exists.
```

<a id="sym-1851581"></a>

## OCIO_NAMESPACE::ColorSpace::addAlias

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2009 · prototype

```
void OCIO_NAMESPACE::ColorSpace::addAlias(const char * alias)
```

Комментарий исходника

```
Add an alias for the color space name (the aliases may be used as a synonym for the
name).  Nothing will be added if the alias is already the color space name, one of its
aliases, or the argument is null.  The aliases must not conflict with existing roles,
color space names, named transform names, or other aliases.  This is verified when
adding the color space to the config.
```

<a id="sym-1851582"></a>

## OCIO_NAMESPACE::ColorSpace::removeAlias

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2011 · prototype

```
void OCIO_NAMESPACE::ColorSpace::removeAlias(const char * alias)
```

Комментарий исходника

```
Does nothing if alias is not present.
```

<a id="sym-1851583"></a>

## OCIO_NAMESPACE::ColorSpace::clearAliases

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2012 · prototype

```
void OCIO_NAMESPACE::ColorSpace::clearAliases()
```

Реализация для этой записи пока не установлена.

<a id="sym-1851584"></a>

## OCIO_NAMESPACE::ColorSpace::getFamily

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2019 · prototype

```
const char * OCIO_NAMESPACE::ColorSpace::getFamily() const
```

Комментарий исходника

```
Get the family, for use in user interfaces (optional)
The family string could use a '/' separator to indicate levels to be used
by hierarchical menus.
```

<a id="sym-1851585"></a>

## OCIO_NAMESPACE::ColorSpace::setFamily

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2021 · prototype

```
void OCIO_NAMESPACE::ColorSpace::setFamily(const char * family)
```

Комментарий исходника

```
Set the family, for use in user interfaces (optional)
```

<a id="sym-1851586"></a>

## OCIO_NAMESPACE::ColorSpace::getEqualityGroup

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2030 · prototype

```
const char * OCIO_NAMESPACE::ColorSpace::getEqualityGroup() const
```

Комментарий исходника

```
Get the ColorSpace group name (used for equality comparisons)
This allows no-op transforms between different colorspaces.
If an equalityGroup is not defined (an empty string), it will be considered
unique (i.e., it will not compare as equal to other ColorSpaces with an
empty equality group).
```

<a id="sym-1851587"></a>

## OCIO_NAMESPACE::ColorSpace::setEqualityGroup

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2031 · prototype

```
void OCIO_NAMESPACE::ColorSpace::setEqualityGroup(const char * equalityGroup)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851588"></a>

## OCIO_NAMESPACE::ColorSpace::getDescription

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2033 · prototype

```
const char * OCIO_NAMESPACE::ColorSpace::getDescription() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851589"></a>

## OCIO_NAMESPACE::ColorSpace::setDescription

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2034 · prototype

```
void OCIO_NAMESPACE::ColorSpace::setDescription(const char * description)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851590"></a>

## OCIO_NAMESPACE::ColorSpace::getInteropID

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2046 · prototype

```
const char * OCIO_NAMESPACE::ColorSpace::getInteropID() const
```

Комментарий исходника

```
Get/Set the interop ID for the color space. The interop ID is a
structured string defined by the Color Interop Forum. It is intended to
identify color spaces in a way that is portable across different configs,
making it suitable for use in various file formats. The Color Interop
Forum publishes ID strings for common color spaces. If you create your
own IDs, they must be preceded by a namespace string. The setter will
throw if the string does not follow certain rules (run ociocheck for a
more complete validation).
```

<a id="sym-1851591"></a>

## OCIO_NAMESPACE::ColorSpace::setInteropID

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2047 · prototype

```
void OCIO_NAMESPACE::ColorSpace::setInteropID(const char * interopID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851592"></a>

## OCIO_NAMESPACE::ColorSpace::getInterchangeAttribute

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2066 · prototype

```
const char * OCIO_NAMESPACE::ColorSpace::getInterchangeAttribute(const char * attrName) const
```

Комментарий исходника

```
Get/Set the interchange attributes.

Currently supported attribute names are "amf_transform_ids" and
"icc_profile_name". Using any other name will throw. If the attribute is
not defined, it will return an empty string. Setting the value to an empty
string will effectively delete the attribute.

The AMF transform IDs are used to identify specific transforms in the
ACES Metadata File. Multiple transform IDs can be specified in a
newline-separated string.

The ICC profile name identifies the ICC color profile associated with
this color space. This can be used to link OCIO color spaces with
corresponding ICC profiles for applications that need to work with both
color management systems.
```

<a id="sym-1851593"></a>

## OCIO_NAMESPACE::ColorSpace::setInterchangeAttribute

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2067 · prototype

```
void OCIO_NAMESPACE::ColorSpace::setInterchangeAttribute(const char * attrName,const char * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851594"></a>

## OCIO_NAMESPACE::ColorSpace::getInterchangeAttributes

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2068 · prototype

```
std::map<std::string,std::string> OCIO_NAMESPACE::ColorSpace::getInterchangeAttributes() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851595"></a>

## OCIO_NAMESPACE::ColorSpace::getBitDepth

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2070 · prototype

```
BitDepth OCIO_NAMESPACE::ColorSpace::getBitDepth() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851596"></a>

## OCIO_NAMESPACE::ColorSpace::setBitDepth

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2071 · prototype

```
void OCIO_NAMESPACE::ColorSpace::setBitDepth(BitDepth bitDepth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851597"></a>

## OCIO_NAMESPACE::ColorSpace::getReferenceSpaceType

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2074 · prototype

```
ReferenceSpaceType OCIO_NAMESPACE::ColorSpace::getReferenceSpaceType() const
```

Комментарий исходника

```
A display color space will use the display-referred reference space.
```

<a id="sym-1851598"></a>

## OCIO_NAMESPACE::ColorSpace::hasCategory

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2100 · prototype

```
bool OCIO_NAMESPACE::ColorSpace::hasCategory(const char * category) const
```

Комментарий исходника

```
Return true if the category is present.
```

<a id="sym-1851599"></a>

## OCIO_NAMESPACE::ColorSpace::addCategory

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2107 · prototype

```
void OCIO_NAMESPACE::ColorSpace::addCategory(const char * category)
```

Комментарий исходника

```
\brief Add a single category.

\note
    Will do nothing if the category already exists.
```

<a id="sym-1851600"></a>

## OCIO_NAMESPACE::ColorSpace::removeCategory

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2114 · prototype

```
void OCIO_NAMESPACE::ColorSpace::removeCategory(const char * category)
```

Комментарий исходника

```
\brief Remove a category.

\note 
    Will do nothing if the category is missing.
```

<a id="sym-1851601"></a>

## OCIO_NAMESPACE::ColorSpace::getNumCategories

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2116 · prototype

```
int OCIO_NAMESPACE::ColorSpace::getNumCategories() const
```

Комментарий исходника

```
Get the number of categories.
```

<a id="sym-1851602"></a>

## OCIO_NAMESPACE::ColorSpace::getCategory

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2123 · prototype

```
const char * OCIO_NAMESPACE::ColorSpace::getCategory(int index) const
```

Комментарий исходника

```
\brief Return the category name using its index

\note
    Will be null if the index is invalid.
```

<a id="sym-1851603"></a>

## OCIO_NAMESPACE::ColorSpace::clearCategories

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2125 · prototype

```
void OCIO_NAMESPACE::ColorSpace::clearCategories()
```

Комментарий исходника

```
Clear all the categories.
```

<a id="sym-1851604"></a>

## OCIO_NAMESPACE::ColorSpace::getEncoding

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2145 · prototype

```
const char * OCIO_NAMESPACE::ColorSpace::getEncoding() const
```

Комментарий исходника

```
*Encodings*

It is sometimes useful for applications to group color spaces based on how the color values
are digitally encoded.  For example, images in scene-linear, logarithmic, video, and data
color spaces could have different default views.  Unlike the Family and EqualityGroup
attributes of a color space, the list of Encodings is predefined in the OCIO documentation
(rather than being config-specific) to make it easier for applications to utilize.

Here is an example config entry that could appear under a ColorSpace:

\code{.yaml}
    encoding: scene-linear
\endcode

Encoding strings are not case-sensitive. Although users may add their own encodings, the
strings will typically come from a fixed set listed in the documentation (similar to roles).
```

<a id="sym-1851605"></a>

## OCIO_NAMESPACE::ColorSpace::setEncoding

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2146 · prototype

```
void OCIO_NAMESPACE::ColorSpace::setEncoding(const char * encoding)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851606"></a>

## OCIO_NAMESPACE::ColorSpace::isData

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2160 · prototype

```
bool OCIO_NAMESPACE::ColorSpace::isData() const
```

Комментарий исходника

```
*Data*

ColorSpaces that are data are treated a bit special. Basically, any colorspace transforms
you try to apply to them are ignored. (Think of applying a gamut mapping transform to an
ID pass). However, the setDataBypass method on ColorSpaceTransform and DisplayViewTransform
allow applications to process data when necessary.  (Think of sending mattes to an HDR
monitor.)

This is traditionally used for pixel data that represents non-color
pixel data, such as normals, point positions, ID information, etc.
```

<a id="sym-1851607"></a>

## OCIO_NAMESPACE::ColorSpace::setIsData

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2161 · prototype

```
void OCIO_NAMESPACE::ColorSpace::setIsData(bool isData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851608"></a>

## OCIO_NAMESPACE::ColorSpace::getAllocation

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2170 · prototype

```
Allocation OCIO_NAMESPACE::ColorSpace::getAllocation() const
```

Комментарий исходника

```
*Allocation*

If this colorspace needs to be transferred to a limited dynamic
range coding space (such as during display with a GPU path), use this
allocation to maximize bit efficiency.
```

<a id="sym-1851609"></a>

## OCIO_NAMESPACE::ColorSpace::setAllocation

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2171 · prototype

```
void OCIO_NAMESPACE::ColorSpace::setAllocation(Allocation allocation)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851610"></a>

## OCIO_NAMESPACE::ColorSpace::getAllocationNumVars

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2186 · prototype

```
int OCIO_NAMESPACE::ColorSpace::getAllocationNumVars() const
```

Комментарий исходника

```
Specify the optional variable values to configure the allocation.
If no variables are specified, the defaults are used.

ALLOCATION_UNIFORM::

   2 vars: [min, max]

ALLOCATION_LG2::

   2 vars: [lg2min, lg2max]
   3 vars: [lg2min, lg2max, linear_offset]
```

<a id="sym-1851611"></a>

## OCIO_NAMESPACE::ColorSpace::getAllocationVars

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2187 · prototype

```
void OCIO_NAMESPACE::ColorSpace::getAllocationVars(float * vars) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851612"></a>

## OCIO_NAMESPACE::ColorSpace::setAllocationVars

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2188 · prototype

```
void OCIO_NAMESPACE::ColorSpace::setAllocationVars(int numvars,const float * vars)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851613"></a>

## OCIO_NAMESPACE::ColorSpace::getTransform

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2196 · prototype

```
ConstTransformRcPtr OCIO_NAMESPACE::ColorSpace::getTransform(ColorSpaceDirection dir) const
```

Комментарий исходника

```
*Transform*

If a transform in the specified direction has been specified,
return it. Otherwise return a null ConstTransformRcPtr
```

<a id="sym-1851614"></a>

## OCIO_NAMESPACE::ColorSpace::setTransform

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2201 · prototype

```
void OCIO_NAMESPACE::ColorSpace::setTransform(const ConstTransformRcPtr & transform,ColorSpaceDirection dir)
```

Комментарий исходника

```
Specify the transform for the appropriate direction.
Setting the transform to null will clear it.
```

<a id="sym-1851615"></a>

## OCIO_NAMESPACE::ColorSpace::ColorSpace

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2203 · prototype

```
OCIO_NAMESPACE::ColorSpace::ColorSpace(const ColorSpace &)
```

Явное объявление · строки 2203–2203

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1851616"></a>

## OCIO_NAMESPACE::ColorSpace::operator =

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2204 · prototype

```
ColorSpace & OCIO_NAMESPACE::ColorSpace::operator =(const ColorSpace &)
```

Явное объявление · строки 2204–2204

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1851617"></a>

## OCIO_NAMESPACE::ColorSpace::~ColorSpace

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2206 · prototype

```
OCIO_NAMESPACE::ColorSpace::~ColorSpace()
```

Комментарий исходника

```
Do not use (needed only for pybind11).
```

<a id="sym-1851618"></a>

## OCIO_NAMESPACE::ColorSpace::ColorSpace

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2209 · prototype

```
OCIO_NAMESPACE::ColorSpace::ColorSpace(ReferenceSpaceType referenceSpace)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851619"></a>

## OCIO_NAMESPACE::ColorSpace::ColorSpace

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2210 · prototype

```
OCIO_NAMESPACE::ColorSpace::ColorSpace()
```

Вхождение вызова · строки 2210–2210

```
2210 В теле другой функции вызывается ColorSpace(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1851620"></a>

## OCIO_NAMESPACE::ColorSpace::deleter

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2212 · prototype

```
void OCIO_NAMESPACE::ColorSpace::deleter(ColorSpace * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851621"></a>

## OCIO_NAMESPACE::ColorSpace::getImpl

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2216 · function

```
Impl * OCIO_NAMESPACE::ColorSpace::getImpl()
```

AST · строки 2216–2216

```
2216 Возвращает m_impl
```

<a id="sym-1851622"></a>

## OCIO_NAMESPACE::ColorSpace::getImpl

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2217 · function

```
const Impl * OCIO_NAMESPACE::ColorSpace::getImpl() const
```

AST · строки 2217–2217

```
2217 Возвращает m_impl
```

<a id="sym-1851623"></a>

## OCIO_NAMESPACE::operator <<

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2220 · prototype

```
OCIOEXPORT std::ostream & OCIO_NAMESPACE::operator <<(std::ostream &,const ColorSpace &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851624"></a>

## OCIO_NAMESPACE::ColorSpaceSet::Create

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2245 · prototype

```
ColorSpaceSetRcPtr OCIO_NAMESPACE::ColorSpaceSet::Create()
```

Комментарий исходника

```
Create an empty set of color spaces.
```

<a id="sym-1851625"></a>

## OCIO_NAMESPACE::ColorSpaceSet::createEditableCopy

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2248 · prototype

```
ColorSpaceSetRcPtr OCIO_NAMESPACE::ColorSpaceSet::createEditableCopy() const
```

Комментарий исходника

```
Create a set containing a copy of all the color spaces.
```

<a id="sym-1851626"></a>

## OCIO_NAMESPACE::ColorSpaceSet::operator ==

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2256 · prototype

```
bool OCIO_NAMESPACE::ColorSpaceSet::operator ==(const ColorSpaceSet & css) const
```

Комментарий исходника

```
\brief Return true if the two sets are equal.

\note
   The comparison is done on the color space names (not a deep comparison).
```

<a id="sym-1851627"></a>

## OCIO_NAMESPACE::ColorSpaceSet::operator !=

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2258 · prototype

```
bool OCIO_NAMESPACE::ColorSpaceSet::operator !=(const ColorSpaceSet & css) const
```

Комментарий исходника

```
Return true if the two sets are different.
```

<a id="sym-1851628"></a>

## OCIO_NAMESPACE::ColorSpaceSet::getNumColorSpaces

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2261 · prototype

```
int OCIO_NAMESPACE::ColorSpaceSet::getNumColorSpaces() const
```

Комментарий исходника

```
Return the number of color spaces.
```

<a id="sym-1851629"></a>

## OCIO_NAMESPACE::ColorSpaceSet::getColorSpaceNameByIndex

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2266 · prototype

```
const char * OCIO_NAMESPACE::ColorSpaceSet::getColorSpaceNameByIndex(int index) const
```

Комментарий исходника

```
Return the color space name using its index.
This will be null if an invalid index is specified.
```

<a id="sym-1851630"></a>

## OCIO_NAMESPACE::ColorSpaceSet::getColorSpaceByIndex

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2271 · prototype

```
ConstColorSpaceRcPtr OCIO_NAMESPACE::ColorSpaceSet::getColorSpaceByIndex(int index) const
```

Комментарий исходника

```
Return the color space using its index.
This will be empty if an invalid index is specified.
```

<a id="sym-1851631"></a>

## OCIO_NAMESPACE::ColorSpaceSet::getColorSpace

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2281 · prototype

```
ConstColorSpaceRcPtr OCIO_NAMESPACE::ColorSpaceSet::getColorSpace(const char * name) const
```

Комментарий исходника

```
\brief

\note
  Only accepts color space names (i.e. no role name).

Will return null if the name is not found.
```

<a id="sym-1851632"></a>

## OCIO_NAMESPACE::ColorSpaceSet::getColorSpaceIndex

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2288 · prototype

```
int OCIO_NAMESPACE::ColorSpaceSet::getColorSpaceIndex(const char * name) const
```

Комментарий исходника

```
Will return -1 if the name is not found.

\note
   Only accepts color space names (i.e. no role name).
```

<a id="sym-1851633"></a>

## OCIO_NAMESPACE::ColorSpaceSet::hasColorSpace

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2299 · prototype

```
bool OCIO_NAMESPACE::ColorSpaceSet::hasColorSpace(const char * name) const
```

Комментарий исходника

```
\brief 

\note
    Only accepts color space names (i.e. no role name)

\param name 
\return true 
\return false
```

<a id="sym-1851634"></a>

## OCIO_NAMESPACE::ColorSpaceSet::addColorSpace

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2310 · prototype

```
void OCIO_NAMESPACE::ColorSpaceSet::addColorSpace(const ConstColorSpaceRcPtr & cs)
```

Комментарий исходника

```
\brief Add color space(s).

\note
   If another color space is already registered with the same name,
   this will overwrite it. This stores a copy of the specified
   color space(s). Throws if one of the aliases is already assigned as
   a name or alias to an existing color space.
```

<a id="sym-1851635"></a>

## OCIO_NAMESPACE::ColorSpaceSet::addColorSpaces

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2311 · prototype

```
void OCIO_NAMESPACE::ColorSpaceSet::addColorSpaces(const ConstColorSpaceSetRcPtr & cs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851636"></a>

## OCIO_NAMESPACE::ColorSpaceSet::removeColorSpace

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2319 · prototype

```
void OCIO_NAMESPACE::ColorSpaceSet::removeColorSpace(const char * name)
```

Комментарий исходника

```
\brief Remove color space(s) using color space names (i.e. no role name).

\note
   The removal of a missing color space does nothing.
```

<a id="sym-1851637"></a>

## OCIO_NAMESPACE::ColorSpaceSet::removeColorSpaces

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2320 · prototype

```
void OCIO_NAMESPACE::ColorSpaceSet::removeColorSpaces(const ConstColorSpaceSetRcPtr & cs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851638"></a>

## OCIO_NAMESPACE::ColorSpaceSet::clearColorSpaces

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2323 · prototype

```
void OCIO_NAMESPACE::ColorSpaceSet::clearColorSpaces()
```

Комментарий исходника

```
Clear all color spaces.
```

<a id="sym-1851639"></a>

## OCIO_NAMESPACE::ColorSpaceSet::~ColorSpaceSet

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2326 · prototype

```
OCIO_NAMESPACE::ColorSpaceSet::~ColorSpaceSet()
```

Комментарий исходника

```
Do not use (needed only for pybind11).
```

<a id="sym-1851640"></a>

## OCIO_NAMESPACE::ColorSpaceSet::ColorSpaceSet

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2329 · prototype

```
OCIO_NAMESPACE::ColorSpaceSet::ColorSpaceSet()
```

Вхождение вызова · строки 2329–2329

```
2329 В теле другой функции вызывается ColorSpaceSet(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1851641"></a>

## OCIO_NAMESPACE::ColorSpaceSet::ColorSpaceSet

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2331 · prototype

```
OCIO_NAMESPACE::ColorSpaceSet::ColorSpaceSet(const ColorSpaceSet &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851642"></a>

## OCIO_NAMESPACE::ColorSpaceSet::operator =

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2332 · prototype

```
ColorSpaceSet & OCIO_NAMESPACE::ColorSpaceSet::operator =(const ColorSpaceSet &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851643"></a>

## OCIO_NAMESPACE::ColorSpaceSet::deleter

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2334 · prototype

```
void OCIO_NAMESPACE::ColorSpaceSet::deleter(ColorSpaceSet * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851644"></a>

## OCIO_NAMESPACE::ColorSpaceSet::getImpl

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2338 · function

```
Impl * OCIO_NAMESPACE::ColorSpaceSet::getImpl()
```

AST · строки 2338–2338

```
2338 Возвращает m_impl
```

<a id="sym-1851645"></a>

## OCIO_NAMESPACE::ColorSpaceSet::getImpl

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2339 · function

```
const Impl * OCIO_NAMESPACE::ColorSpaceSet::getImpl() const
```

AST · строки 2339–2339

```
2339 Возвращает m_impl
```

<a id="sym-1851646"></a>

## OCIO_NAMESPACE::operator ||

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2355 · prototype

```
OCIOEXPORT ConstColorSpaceSetRcPtr OCIO_NAMESPACE::operator ||(const ConstColorSpaceSetRcPtr & lcss,const ConstColorSpaceSetRcPtr & rcss)
```

Комментарий исходника

```
\brief Perform the union of two sets.

\note
     This function provides operations on two color space sets
     where the result contains copied color spaces and no duplicates.

\param lcss 
\param rcss
```

<a id="sym-1851647"></a>

## OCIO_NAMESPACE::operator &&

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2367 · prototype

```
OCIOEXPORT ConstColorSpaceSetRcPtr OCIO_NAMESPACE::operator &&(const ConstColorSpaceSetRcPtr & lcss,const ConstColorSpaceSetRcPtr & rcss)
```

Комментарий исходника

```
\brief Perform the intersection of two sets.

\note
     This function provides operations on two color space sets
     where the result contains copied color spaces and no duplicates.

\param lcss 
\param rcss
```

<a id="sym-1851648"></a>

## OCIO_NAMESPACE::operator -

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2379 · prototype

```
OCIOEXPORT ConstColorSpaceSetRcPtr OCIO_NAMESPACE::operator -(const ConstColorSpaceSetRcPtr & lcss,const ConstColorSpaceSetRcPtr & rcss)
```

Комментарий исходника

```
\brief Perform the difference of two sets. 

\note
     This function provides operations on two color space sets
     where the result contains copied color spaces and no duplicates.

\param lcss 
\param rcss
```

<a id="sym-1851649"></a>

## OCIO_NAMESPACE::Look::Create

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2396 · prototype

```
LookRcPtr OCIO_NAMESPACE::Look::Create()
```

Реализация для этой записи пока не установлена.

<a id="sym-1851650"></a>

## OCIO_NAMESPACE::Look::createEditableCopy

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2398 · prototype

```
LookRcPtr OCIO_NAMESPACE::Look::createEditableCopy() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851651"></a>

## OCIO_NAMESPACE::Look::getName

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2400 · prototype

```
const char * OCIO_NAMESPACE::Look::getName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851652"></a>

## OCIO_NAMESPACE::Look::setName

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2401 · prototype

```
void OCIO_NAMESPACE::Look::setName(const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851653"></a>

## OCIO_NAMESPACE::Look::getProcessSpace

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2403 · prototype

```
const char * OCIO_NAMESPACE::Look::getProcessSpace() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851654"></a>

## OCIO_NAMESPACE::Look::setProcessSpace

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2404 · prototype

```
void OCIO_NAMESPACE::Look::setProcessSpace(const char * processSpace)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851655"></a>

## OCIO_NAMESPACE::Look::getTransform

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2406 · prototype

```
ConstTransformRcPtr OCIO_NAMESPACE::Look::getTransform() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851656"></a>

## OCIO_NAMESPACE::Look::setTransform

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2408 · prototype

```
void OCIO_NAMESPACE::Look::setTransform(const ConstTransformRcPtr & transform)
```

Комментарий исходника

```
Setting a transform to a non-null call makes it allowed.
```

<a id="sym-1851657"></a>

## OCIO_NAMESPACE::Look::getInverseTransform

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2410 · prototype

```
ConstTransformRcPtr OCIO_NAMESPACE::Look::getInverseTransform() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851658"></a>

## OCIO_NAMESPACE::Look::setInverseTransform

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2412 · prototype

```
void OCIO_NAMESPACE::Look::setInverseTransform(const ConstTransformRcPtr & transform)
```

Комментарий исходника

```
Setting a transform to a non-null call makes it allowed.
```

<a id="sym-1851659"></a>

## OCIO_NAMESPACE::Look::getDescription

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2414 · prototype

```
const char * OCIO_NAMESPACE::Look::getDescription() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851660"></a>

## OCIO_NAMESPACE::Look::setDescription

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2415 · prototype

```
void OCIO_NAMESPACE::Look::setDescription(const char * description)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851661"></a>

## OCIO_NAMESPACE::Look::getInterchangeAttribute

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2429 · prototype

```
const char * OCIO_NAMESPACE::Look::getInterchangeAttribute(const char * attrName) const
```

Комментарий исходника

```
Get/Set the interchange attributes.

Currently the only supported attribute name is "amf_transform_ids". Using
any other name will throw. If the attribute is not defined, it will return
an empty string. Setting the value to an empty string will effectively
delete the attribute.

The AMF transform IDs are used to identify specific transforms in the ACES
Metadata File. Multiple transform IDs can be specified in a
newline-separated string.
```

<a id="sym-1851662"></a>

## OCIO_NAMESPACE::Look::setInterchangeAttribute

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2430 · prototype

```
void OCIO_NAMESPACE::Look::setInterchangeAttribute(const char * attrName,const char * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851663"></a>

## OCIO_NAMESPACE::Look::getInterchangeAttributes

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2431 · prototype

```
std::map<std::string,std::string> OCIO_NAMESPACE::Look::getInterchangeAttributes() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851664"></a>

## OCIO_NAMESPACE::Look::Look

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2433 · prototype

```
OCIO_NAMESPACE::Look::Look(const Look &)
```

Явное объявление · строки 2433–2433

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1851665"></a>

## OCIO_NAMESPACE::Look::operator =

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2434 · prototype

```
Look & OCIO_NAMESPACE::Look::operator =(const Look &)
```

Явное объявление · строки 2434–2434

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1851666"></a>

## OCIO_NAMESPACE::Look::~Look

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2436 · prototype

```
OCIO_NAMESPACE::Look::~Look()
```

Комментарий исходника

```
Do not use (needed only for pybind11).
```

<a id="sym-1851667"></a>

## OCIO_NAMESPACE::Look::Look

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2439 · prototype

```
OCIO_NAMESPACE::Look::Look()
```

Вхождение вызова · строки 2439–2439

```
2439 В теле другой функции вызывается Look(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1851668"></a>

## OCIO_NAMESPACE::Look::deleter

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2441 · prototype

```
void OCIO_NAMESPACE::Look::deleter(Look * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851669"></a>

## OCIO_NAMESPACE::Look::getImpl

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2445 · function

```
Impl * OCIO_NAMESPACE::Look::getImpl()
```

AST · строки 2445–2445

```
2445 Возвращает m_impl
```

<a id="sym-1851670"></a>

## OCIO_NAMESPACE::Look::getImpl

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2446 · function

```
const Impl * OCIO_NAMESPACE::Look::getImpl() const
```

AST · строки 2446–2446

```
2446 Возвращает m_impl
```

<a id="sym-1851671"></a>

## OCIO_NAMESPACE::operator <<

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2449 · prototype

```
OCIOEXPORT std::ostream & OCIO_NAMESPACE::operator <<(std::ostream &,const Look &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851672"></a>

## OCIO_NAMESPACE::NamedTransform::Create

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2463 · prototype

```
NamedTransformRcPtr OCIO_NAMESPACE::NamedTransform::Create()
```

Реализация для этой записи пока не установлена.

<a id="sym-1851673"></a>

## OCIO_NAMESPACE::NamedTransform::createEditableCopy

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2465 · prototype

```
NamedTransformRcPtr OCIO_NAMESPACE::NamedTransform::createEditableCopy() const
```

Явное объявление · строки 2465–2465

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851674"></a>

## OCIO_NAMESPACE::NamedTransform::getName

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2467 · prototype

```
const char * OCIO_NAMESPACE::NamedTransform::getName() const
```

Явное объявление · строки 2467–2467

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851675"></a>

## OCIO_NAMESPACE::NamedTransform::setName

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2468 · prototype

```
void OCIO_NAMESPACE::NamedTransform::setName(const char * name)
```

Явное объявление · строки 2468–2468

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851676"></a>

## OCIO_NAMESPACE::NamedTransform::getNumAliases

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2471 · prototype

```
size_t OCIO_NAMESPACE::NamedTransform::getNumAliases() const
```

Явное объявление · строки 2471–2471

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851677"></a>

## OCIO_NAMESPACE::NamedTransform::getAlias

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2473 · prototype

```
const char * OCIO_NAMESPACE::NamedTransform::getAlias(size_t idx) const
```

Явное объявление · строки 2473–2473

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851678"></a>

## OCIO_NAMESPACE::NamedTransform::hasAlias

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2475 · prototype

```
bool OCIO_NAMESPACE::NamedTransform::hasAlias(const char * alias) const
```

Явное объявление · строки 2475–2475

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851679"></a>

## OCIO_NAMESPACE::NamedTransform::addAlias

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2480 · prototype

```
void OCIO_NAMESPACE::NamedTransform::addAlias(const char * alias)
```

Явное объявление · строки 2480–2480

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851680"></a>

## OCIO_NAMESPACE::NamedTransform::removeAlias

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2482 · prototype

```
void OCIO_NAMESPACE::NamedTransform::removeAlias(const char * alias)
```

Явное объявление · строки 2482–2482

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851681"></a>

## OCIO_NAMESPACE::NamedTransform::clearAliases

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2483 · prototype

```
void OCIO_NAMESPACE::NamedTransform::clearAliases()
```

Явное объявление · строки 2483–2483

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851682"></a>

## OCIO_NAMESPACE::NamedTransform::getFamily

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2486 · prototype

```
const char * OCIO_NAMESPACE::NamedTransform::getFamily() const
```

Явное объявление · строки 2486–2486

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851683"></a>

## OCIO_NAMESPACE::NamedTransform::setFamily

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2488 · prototype

```
void OCIO_NAMESPACE::NamedTransform::setFamily(const char * family)
```

Явное объявление · строки 2488–2488

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851684"></a>

## OCIO_NAMESPACE::NamedTransform::getDescription

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2490 · prototype

```
const char * OCIO_NAMESPACE::NamedTransform::getDescription() const
```

Явное объявление · строки 2490–2490

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851685"></a>

## OCIO_NAMESPACE::NamedTransform::setDescription

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2491 · prototype

```
void OCIO_NAMESPACE::NamedTransform::setDescription(const char * description)
```

Явное объявление · строки 2491–2491

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851686"></a>

## OCIO_NAMESPACE::NamedTransform::hasCategory

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2494 · prototype

```
bool OCIO_NAMESPACE::NamedTransform::hasCategory(const char * category) const
```

Явное объявление · строки 2494–2494

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851687"></a>

## OCIO_NAMESPACE::NamedTransform::addCategory

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2496 · prototype

```
void OCIO_NAMESPACE::NamedTransform::addCategory(const char * category)
```

Явное объявление · строки 2496–2496

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851688"></a>

## OCIO_NAMESPACE::NamedTransform::removeCategory

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2498 · prototype

```
void OCIO_NAMESPACE::NamedTransform::removeCategory(const char * category)
```

Явное объявление · строки 2498–2498

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851689"></a>

## OCIO_NAMESPACE::NamedTransform::getNumCategories

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2500 · prototype

```
int OCIO_NAMESPACE::NamedTransform::getNumCategories() const
```

Явное объявление · строки 2500–2500

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851690"></a>

## OCIO_NAMESPACE::NamedTransform::getCategory

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2502 · prototype

```
const char * OCIO_NAMESPACE::NamedTransform::getCategory(int index) const
```

Явное объявление · строки 2502–2502

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851691"></a>

## OCIO_NAMESPACE::NamedTransform::clearCategories

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2504 · prototype

```
void OCIO_NAMESPACE::NamedTransform::clearCategories()
```

Явное объявление · строки 2504–2504

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851692"></a>

## OCIO_NAMESPACE::NamedTransform::getEncoding

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2511 · prototype

```
const char * OCIO_NAMESPACE::NamedTransform::getEncoding() const
```

Явное объявление · строки 2511–2511

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851693"></a>

## OCIO_NAMESPACE::NamedTransform::setEncoding

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2512 · prototype

```
void OCIO_NAMESPACE::NamedTransform::setEncoding(const char * encoding)
```

Явное объявление · строки 2512–2512

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851694"></a>

## OCIO_NAMESPACE::NamedTransform::getTransform

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2514 · prototype

```
ConstTransformRcPtr OCIO_NAMESPACE::NamedTransform::getTransform(TransformDirection dir) const
```

Явное объявление · строки 2514–2514

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851695"></a>

## OCIO_NAMESPACE::NamedTransform::setTransform

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2515 · prototype

```
void OCIO_NAMESPACE::NamedTransform::setTransform(const ConstTransformRcPtr & transform,TransformDirection dir)
```

Явное объявление · строки 2515–2515

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851696"></a>

## OCIO_NAMESPACE::NamedTransform::GetTransform

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2521 · prototype

```
ConstTransformRcPtr OCIO_NAMESPACE::NamedTransform::GetTransform(const ConstNamedTransformRcPtr & nt,TransformDirection dir)
```

Комментарий исходника

```
Will create the transform from the inverse direction if the transform for requested
direction is missing.
```

<a id="sym-1851697"></a>

## OCIO_NAMESPACE::NamedTransform::NamedTransform

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2524 · prototype

```
OCIO_NAMESPACE::NamedTransform::NamedTransform(const NamedTransform &)
```

Явное объявление · строки 2524–2524

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1851698"></a>

## OCIO_NAMESPACE::NamedTransform::operator =

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2525 · prototype

```
NamedTransform & OCIO_NAMESPACE::NamedTransform::operator =(const NamedTransform &)
```

Явное объявление · строки 2525–2525

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1851699"></a>

## OCIO_NAMESPACE::NamedTransform::~NamedTransform

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2527 · prototype

```
OCIO_NAMESPACE::NamedTransform::~NamedTransform()
```

Явное объявление · строки 2527–2527

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1851700"></a>

## OCIO_NAMESPACE::NamedTransform::NamedTransform

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2530 · prototype

```
OCIO_NAMESPACE::NamedTransform::NamedTransform()
```

Явное объявление · строки 2530–2530

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1851701"></a>

## OCIO_NAMESPACE::operator <<

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2533 · prototype

```
OCIOEXPORT std::ostream & OCIO_NAMESPACE::operator <<(std::ostream &,const NamedTransform &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851702"></a>

## OCIO_NAMESPACE::ViewTransform::Create

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2553 · prototype

```
ViewTransformRcPtr OCIO_NAMESPACE::ViewTransform::Create(ReferenceSpaceType referenceSpace)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851703"></a>

## OCIO_NAMESPACE::ViewTransform::createEditableCopy

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2555 · prototype

```
ViewTransformRcPtr OCIO_NAMESPACE::ViewTransform::createEditableCopy() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851704"></a>

## OCIO_NAMESPACE::ViewTransform::getName

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2557 · prototype

```
const char * OCIO_NAMESPACE::ViewTransform::getName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851705"></a>

## OCIO_NAMESPACE::ViewTransform::setName

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2558 · prototype

```
void OCIO_NAMESPACE::ViewTransform::setName(const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851706"></a>

## OCIO_NAMESPACE::ViewTransform::getFamily

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2561 · prototype

```
const char * OCIO_NAMESPACE::ViewTransform::getFamily() const
```

Комментарий исходника

```
\see ColorSpace::getFamily
```

<a id="sym-1851707"></a>

## OCIO_NAMESPACE::ViewTransform::setFamily

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2563 · prototype

```
void OCIO_NAMESPACE::ViewTransform::setFamily(const char * family)
```

Комментарий исходника

```
\see ColorSpace::setFamily
```

<a id="sym-1851708"></a>

## OCIO_NAMESPACE::ViewTransform::getDescription

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2565 · prototype

```
const char * OCIO_NAMESPACE::ViewTransform::getDescription() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851709"></a>

## OCIO_NAMESPACE::ViewTransform::setDescription

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2566 · prototype

```
void OCIO_NAMESPACE::ViewTransform::setDescription(const char * description)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851710"></a>

## OCIO_NAMESPACE::ViewTransform::getInterchangeAttribute

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2580 · prototype

```
const char * OCIO_NAMESPACE::ViewTransform::getInterchangeAttribute(const char * attrName) const
```

Комментарий исходника

```
Get/Set the interchange attributes.

Currently the only supported attribute name is "amf_transform_ids". Using
any other name will throw. If the attribute is not defined, it will return
an empty string. Setting the value to an empty string will effectively
delete the attribute.

The AMF transform IDs are used to identify specific transforms in the ACES
Metadata File. Multiple transform IDs can be specified in a
newline-separated string.
```

<a id="sym-1851711"></a>

## OCIO_NAMESPACE::ViewTransform::setInterchangeAttribute

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2581 · prototype

```
void OCIO_NAMESPACE::ViewTransform::setInterchangeAttribute(const char * attrName,const char * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851712"></a>

## OCIO_NAMESPACE::ViewTransform::getInterchangeAttributes

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2582 · prototype

```
std::map<std::string,std::string> OCIO_NAMESPACE::ViewTransform::getInterchangeAttributes() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851713"></a>

## OCIO_NAMESPACE::ViewTransform::hasCategory

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2585 · prototype

```
bool OCIO_NAMESPACE::ViewTransform::hasCategory(const char * category) const
```

Комментарий исходника

```
\see ColorSpace::hasCategory
```

<a id="sym-1851714"></a>

## OCIO_NAMESPACE::ViewTransform::addCategory

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2587 · prototype

```
void OCIO_NAMESPACE::ViewTransform::addCategory(const char * category)
```

Комментарий исходника

```
\see ColorSpace::addCategory
```

<a id="sym-1851715"></a>

## OCIO_NAMESPACE::ViewTransform::removeCategory

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2589 · prototype

```
void OCIO_NAMESPACE::ViewTransform::removeCategory(const char * category)
```

Комментарий исходника

```
\see ColorSpace::removeCategory
```

<a id="sym-1851716"></a>

## OCIO_NAMESPACE::ViewTransform::getNumCategories

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2591 · prototype

```
int OCIO_NAMESPACE::ViewTransform::getNumCategories() const
```

Комментарий исходника

```
\see ColorSpace::getNumCategories
```

<a id="sym-1851717"></a>

## OCIO_NAMESPACE::ViewTransform::getCategory

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2593 · prototype

```
const char * OCIO_NAMESPACE::ViewTransform::getCategory(int index) const
```

Комментарий исходника

```
\see ColorSpace::getCategory
```

<a id="sym-1851718"></a>

## OCIO_NAMESPACE::ViewTransform::clearCategories

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2595 · prototype

```
void OCIO_NAMESPACE::ViewTransform::clearCategories()
```

Комментарий исходника

```
\see ColorSpace::clearCategories
```

<a id="sym-1851719"></a>

## OCIO_NAMESPACE::ViewTransform::getReferenceSpaceType

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2597 · prototype

```
ReferenceSpaceType OCIO_NAMESPACE::ViewTransform::getReferenceSpaceType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851720"></a>

## OCIO_NAMESPACE::ViewTransform::getTransform

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2603 · prototype

```
ConstTransformRcPtr OCIO_NAMESPACE::ViewTransform::getTransform(ViewTransformDirection dir) const
```

Комментарий исходника

```
If a transform in the specified direction has been specified, return it.
Otherwise return a null ConstTransformRcPtr
```

<a id="sym-1851721"></a>

## OCIO_NAMESPACE::ViewTransform::setTransform

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2609 · prototype

```
void OCIO_NAMESPACE::ViewTransform::setTransform(const ConstTransformRcPtr & transform,ViewTransformDirection dir)
```

Комментарий исходника

```
Specify the transform for the appropriate direction. Setting the transform
to null will clear it.
```

<a id="sym-1851722"></a>

## OCIO_NAMESPACE::ViewTransform::ViewTransform

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2611 · prototype

```
OCIO_NAMESPACE::ViewTransform::ViewTransform(const ViewTransform &)
```

Явное объявление · строки 2611–2611

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1851723"></a>

## OCIO_NAMESPACE::ViewTransform::operator =

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2612 · prototype

```
ViewTransform & OCIO_NAMESPACE::ViewTransform::operator =(const ViewTransform &)
```

Явное объявление · строки 2612–2612

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1851724"></a>

## OCIO_NAMESPACE::ViewTransform::~ViewTransform

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2614 · prototype

```
OCIO_NAMESPACE::ViewTransform::~ViewTransform()
```

Комментарий исходника

```
Do not use (needed only for pybind11).
```

<a id="sym-1851725"></a>

## OCIO_NAMESPACE::ViewTransform::ViewTransform

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2617 · prototype

```
OCIO_NAMESPACE::ViewTransform::ViewTransform()
```

Вхождение вызова · строки 2617–2617

```
2617 В теле другой функции вызывается ViewTransform(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1851726"></a>

## OCIO_NAMESPACE::ViewTransform::ViewTransform

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2618 · prototype

```
OCIO_NAMESPACE::ViewTransform::ViewTransform(ReferenceSpaceType referenceSpace)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851727"></a>

## OCIO_NAMESPACE::ViewTransform::deleter

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2620 · prototype

```
void OCIO_NAMESPACE::ViewTransform::deleter(ViewTransform * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851728"></a>

## OCIO_NAMESPACE::ViewTransform::getImpl

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2624 · function

```
Impl * OCIO_NAMESPACE::ViewTransform::getImpl()
```

AST · строки 2624–2624

```
2624 Возвращает m_impl
```

<a id="sym-1851729"></a>

## OCIO_NAMESPACE::ViewTransform::getImpl

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2625 · function

```
const Impl * OCIO_NAMESPACE::ViewTransform::getImpl() const
```

AST · строки 2625–2625

```
2625 Возвращает m_impl
```

<a id="sym-1851730"></a>

## OCIO_NAMESPACE::operator <<

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2628 · prototype

```
OCIOEXPORT std::ostream & OCIO_NAMESPACE::operator <<(std::ostream &,const ViewTransform &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851731"></a>

## OCIO_NAMESPACE::Processor::isNoOp

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2642 · prototype

```
bool OCIO_NAMESPACE::Processor::isNoOp() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851732"></a>

## OCIO_NAMESPACE::Processor::hasChannelCrosstalk

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2648 · prototype

```
bool OCIO_NAMESPACE::Processor::hasChannelCrosstalk() const
```

Комментарий исходника

```
True if the image transformation is non-separable.
For example, if a change in red may also cause a change in green or blue.
```

<a id="sym-1851733"></a>

## OCIO_NAMESPACE::Processor::getCacheID

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2654 · prototype

```
const char * OCIO_NAMESPACE::Processor::getCacheID() const
```

Комментарий исходника

```
Returns a hash string generated by hashing the cachedIDs of the (unoptimized) list of ops
contained in the Processor. (This forms part of the key used by the config's processor cache.)
```

<a id="sym-1851734"></a>

## OCIO_NAMESPACE::Processor::getProcessorMetadata

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2660 · prototype

```
ConstProcessorMetadataRcPtr OCIO_NAMESPACE::Processor::getProcessorMetadata() const
```

Комментарий исходника

```
The ProcessorMetadata contains technical information
such as the number of files and looks used in the processor.
```

<a id="sym-1851735"></a>

## OCIO_NAMESPACE::Processor::getFormatMetadata

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2667 · prototype

```
const FormatMetadata & OCIO_NAMESPACE::Processor::getFormatMetadata() const
```

Комментарий исходника

```
Get a FormatMetadata containing the top level metadata
for the processor.  For a processor from a CLF file, this corresponds to
the ProcessList metadata.
```

<a id="sym-1851736"></a>

## OCIO_NAMESPACE::Processor::getNumTransforms

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2673 · prototype

```
int OCIO_NAMESPACE::Processor::getNumTransforms() const
```

Комментарий исходника

```
Get the number of transforms that comprise the processor.
Each transform has a (potentially empty) FormatMetadata.
```

<a id="sym-1851737"></a>

## OCIO_NAMESPACE::Processor::getTransformFormatMetadata

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2679 · prototype

```
const FormatMetadata & OCIO_NAMESPACE::Processor::getTransformFormatMetadata(int index) const
```

Комментарий исходника

```
Get a FormatMetadata containing the metadata for a
transform within the processor. For a processor from a CLF file, this 
corresponds to the metadata associated with an individual process node.
```

<a id="sym-1851738"></a>

## OCIO_NAMESPACE::Processor::createGroupTransform

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2687 · prototype

```
GroupTransformRcPtr OCIO_NAMESPACE::Processor::createGroupTransform() const
```

Комментарий исходника

```
Return a \ref GroupTransform that contains a copy of the transforms that comprise the
processor. (Changes to it will not modify the original processor.) Note that the
GroupTransform::write method may be used to serialize a Processor.  Serializing to
CTF format is a useful technique for debugging Processor contents.
```

<a id="sym-1851739"></a>

## OCIO_NAMESPACE::Processor::getDynamicProperty

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2707 · prototype

```
DynamicPropertyRcPtr OCIO_NAMESPACE::Processor::getDynamicProperty(DynamicPropertyType type) const
```

Комментарий исходника

```
The returned pointer may be used to set the default value of any dynamic
properties of the requested type.  Throws if the requested property is not found.  Note
that if the processor contains several ops that support the requested property, only one
can be dynamic and only this one will be controlled.

\note The dynamic properties are a convenient way to change on-the-fly values without 
generating again and again a CPU or GPU processor instance. Color transformations can
contain dynamic properties from a ExposureContrastTransform for example.
So, Processor, CPUProcessor and GpuShaderCreator all have ways to manage dynamic
properties. However, the transform dynamic properties are decoupled between the types
of processor instances so that the same Processor can generate several independent CPU
and/or GPU processor instances i.e. changing the value of the exposure dynamic property
from a CPU processor  instance does not affect the corresponding GPU processor instance.
Processor creation will log a warning if there are more than one property of a given type.
There may be more than one property of a given type, but only one will respond to parameter
updates, the others will use their original parameter values.
```

<a id="sym-1851740"></a>

## OCIO_NAMESPACE::Processor::hasDynamicProperty

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2709 · prototype

```
bool OCIO_NAMESPACE::Processor::hasDynamicProperty(DynamicPropertyType type) const
```

Комментарий исходника

```
True if at least one dynamic property of that type exists.
```

<a id="sym-1851741"></a>

## OCIO_NAMESPACE::Processor::isDynamic

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2711 · prototype

```
bool OCIO_NAMESPACE::Processor::isDynamic() const
```

Комментарий исходника

```
True if at least one dynamic property of any type exists and is dynamic.
```

<a id="sym-1851742"></a>

## OCIO_NAMESPACE::Processor::getOptimizedProcessor

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2719 · prototype

```
ConstProcessorRcPtr OCIO_NAMESPACE::Processor::getOptimizedProcessor(OptimizationFlags oFlags) const
```

Комментарий исходника

```
Run the optimizer on a Processor to create a new Processor.
It is usually not necessary to call this since getting a CPUProcessor or GPUProcessor
will also optimize.  However if you need both, calling this method first makes getting
a CPU and GPU Processor faster since the optimization is effectively only done once.
```

<a id="sym-1851743"></a>

## OCIO_NAMESPACE::Processor::getOptimizedProcessor

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2725 · prototype

```
ConstProcessorRcPtr OCIO_NAMESPACE::Processor::getOptimizedProcessor(BitDepth inBD,BitDepth outBD,OptimizationFlags oFlags) const
```

Комментарий исходника

```
Create a Processor that is optimized for a specific in and out bit-depth (as CPUProcessor 
would do).  This method is provided primarily for diagnostic purposes.
```

<a id="sym-1851744"></a>

## OCIO_NAMESPACE::Processor::getDefaultGPUProcessor

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2733 · prototype

```
ConstGPUProcessorRcPtr OCIO_NAMESPACE::Processor::getDefaultGPUProcessor() const
```

Комментарий исходника

```
Get an optimized GPUProcessor instance.
```

<a id="sym-1851745"></a>

## OCIO_NAMESPACE::Processor::getOptimizedGPUProcessor

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2734 · prototype

```
ConstGPUProcessorRcPtr OCIO_NAMESPACE::Processor::getOptimizedGPUProcessor(OptimizationFlags oFlags) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851746"></a>

## OCIO_NAMESPACE::Processor::getOptimizedLegacyGPUProcessor

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2741 · prototype

```
ConstGPUProcessorRcPtr OCIO_NAMESPACE::Processor::getOptimizedLegacyGPUProcessor(OptimizationFlags oFlags,unsigned edgelen) const
```

Комментарий исходника

```
Get an optimized GPUProcessor instance that will emulate the OCIO v1 GPU path. This approach
bakes some of the ops into a single Lut3D and so is less accurate than the current GPU
processing methods.
```

<a id="sym-1851747"></a>

## OCIO_NAMESPACE::Processor::getDefaultCPUProcessor

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2776 · prototype

```
ConstCPUProcessorRcPtr OCIO_NAMESPACE::Processor::getDefaultCPUProcessor() const
```

Комментарий исходника

```
Get an optimized CPUProcessor instance.

\note
   This may provide higher fidelity than anticipated due to internal
   optimizations. For example, if the inputColorSpace and the
   outputColorSpace are members of the same equalitygroup, no conversion
   will be applied, even though strictly speaking quantization
   should be added.

\note
   The typical use case to apply color processing to an image is:

\code{.cpp}

    OCIO::ConstConfigRcPtr config = OCIO::GetCurrentConfig();

    OCIO::ConstProcessorRcPtr processor
        = config->getProcessor(colorSpace1, colorSpace2);

    OCIO::ConstCPUProcessorRcPtr cpuProcessor
        = processor->getDefaultCPUProcessor();

    OCIO::PackedImageDesc img(imgDataPtr, imgWidth, imgHeight, imgChannels);
    cpuProcessor->apply(img);

\endcode
```

<a id="sym-1851748"></a>

## OCIO_NAMESPACE::Processor::getOptimizedCPUProcessor

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2777 · prototype

```
ConstCPUProcessorRcPtr OCIO_NAMESPACE::Processor::getOptimizedCPUProcessor(OptimizationFlags oFlags) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851749"></a>

## OCIO_NAMESPACE::Processor::getOptimizedCPUProcessor

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2778 · prototype

```
ConstCPUProcessorRcPtr OCIO_NAMESPACE::Processor::getOptimizedCPUProcessor(BitDepth inBitDepth,BitDepth outBitDepth,OptimizationFlags oFlags) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851750"></a>

## OCIO_NAMESPACE::Processor::Processor

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2782 · prototype

```
OCIO_NAMESPACE::Processor::Processor(const Processor &)
```

Явное объявление · строки 2782–2782

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1851751"></a>

## OCIO_NAMESPACE::Processor::operator =

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2783 · prototype

```
Processor & OCIO_NAMESPACE::Processor::operator =(const Processor &)
```

Явное объявление · строки 2783–2783

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1851752"></a>

## OCIO_NAMESPACE::Processor::~Processor

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2785 · prototype

```
OCIO_NAMESPACE::Processor::~Processor()
```

Комментарий исходника

```
Do not use (needed only for pybind11).
```

<a id="sym-1851753"></a>

## OCIO_NAMESPACE::Processor::Processor

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2788 · prototype

```
OCIO_NAMESPACE::Processor::Processor()
```

Вхождение вызова · строки 2788–2788

```
2788 В теле другой функции вызывается Processor(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1851754"></a>

## OCIO_NAMESPACE::Processor::Create

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2790 · prototype

```
ProcessorRcPtr OCIO_NAMESPACE::Processor::Create()
```

Реализация для этой записи пока не установлена.

<a id="sym-1851755"></a>

## OCIO_NAMESPACE::Processor::deleter

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2792 · prototype

```
void OCIO_NAMESPACE::Processor::deleter(Processor * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851756"></a>

## OCIO_NAMESPACE::Processor::getImpl

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2798 · function

```
Impl * OCIO_NAMESPACE::Processor::getImpl()
```

AST · строки 2798–2798

```
2798 Возвращает m_impl
```

<a id="sym-1851757"></a>

## OCIO_NAMESPACE::Processor::getImpl

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2799 · function

```
const Impl * OCIO_NAMESPACE::Processor::getImpl() const
```

AST · строки 2799–2799

```
2799 Возвращает m_impl
```

<a id="sym-1851758"></a>

## OCIO_NAMESPACE::CPUProcessor::isNoOp

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2810 · prototype

```
bool OCIO_NAMESPACE::CPUProcessor::isNoOp() const
```

Комментарий исходника

```
The in and out bit-depths must be equal for isNoOp to be true.
```

<a id="sym-1851759"></a>

## OCIO_NAMESPACE::CPUProcessor::isIdentity

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2816 · prototype

```
bool OCIO_NAMESPACE::CPUProcessor::isIdentity() const
```

Комментарий исходника

```
Equivalent to isNoOp from the underlying Processor, i.e., it ignores 
in/out bit-depth differences.
```

<a id="sym-1851760"></a>

## OCIO_NAMESPACE::CPUProcessor::hasChannelCrosstalk

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2818 · prototype

```
bool OCIO_NAMESPACE::CPUProcessor::hasChannelCrosstalk() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851761"></a>

## OCIO_NAMESPACE::CPUProcessor::getCacheID

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2820 · prototype

```
const char * OCIO_NAMESPACE::CPUProcessor::getCacheID() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851762"></a>

## OCIO_NAMESPACE::CPUProcessor::getInputBitDepth

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2823 · prototype

```
BitDepth OCIO_NAMESPACE::CPUProcessor::getInputBitDepth() const
```

Комментарий исходника

```
Bit-depth of the input pixel buffer.
```

<a id="sym-1851763"></a>

## OCIO_NAMESPACE::CPUProcessor::getOutputBitDepth

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2825 · prototype

```
BitDepth OCIO_NAMESPACE::CPUProcessor::getOutputBitDepth() const
```

Комментарий исходника

```
Bit-depth of the output pixel buffer.
```

<a id="sym-1851764"></a>

## OCIO_NAMESPACE::CPUProcessor::getDynamicProperty

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2836 · prototype

```
DynamicPropertyRcPtr OCIO_NAMESPACE::CPUProcessor::getDynamicProperty(DynamicPropertyType type) const
```

Комментарий исходника

```
The returned pointer may be used to set the value of any dynamic properties
of the requested type.  Throws if the requested property is not found.  Note that if the
processor contains several ops that support the requested property, only one can be dynamic.

\note The dynamic properties in this object are decoupled from the ones in the
\ref Processor it was generated from. For each dynamic property in the Processor,
there is one in the CPU processor.
```

<a id="sym-1851765"></a>

## OCIO_NAMESPACE::CPUProcessor::hasDynamicProperty

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2838 · prototype

```
bool OCIO_NAMESPACE::CPUProcessor::hasDynamicProperty(DynamicPropertyType type) const
```

Комментарий исходника

```
True if at least one dynamic property of that type exists.
```

<a id="sym-1851766"></a>

## OCIO_NAMESPACE::CPUProcessor::isDynamic

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2840 · prototype

```
bool OCIO_NAMESPACE::CPUProcessor::isDynamic() const
```

Комментарий исходника

```
True if at least one dynamic property of any type exists and is dynamic.
```

<a id="sym-1851767"></a>

## OCIO_NAMESPACE::CPUProcessor::apply

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2846 · prototype

```
void OCIO_NAMESPACE::CPUProcessor::apply(const ImageDesc & imgDesc) const
```

Комментарий исходника

```
\brief Apply to an image with any kind of channel ordering while
respecting the input and output bit-depths.
```

<a id="sym-1851768"></a>

## OCIO_NAMESPACE::CPUProcessor::apply

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2847 · prototype

```
void OCIO_NAMESPACE::CPUProcessor::apply(const ImageDesc & srcImgDesc,ImageDesc & dstImgDesc) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851769"></a>

## OCIO_NAMESPACE::CPUProcessor::applyRGB

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2858 · prototype

```
void OCIO_NAMESPACE::CPUProcessor::applyRGB(float * pixel) const
```

Комментарий исходника

```
Apply to a single pixel respecting that the input and output bit-depths
be 32-bit float and the image buffer be packed RGB/RGBA.

\note
   This is not as efficient as applying to an entire image at once.
   If you are processing multiple pixels, and have the flexibility,
   use the above function instead.
```

<a id="sym-1851770"></a>

## OCIO_NAMESPACE::CPUProcessor::applyRGBA

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2859 · prototype

```
void OCIO_NAMESPACE::CPUProcessor::applyRGBA(float * pixel) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851771"></a>

## OCIO_NAMESPACE::CPUProcessor::CPUProcessor

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2861 · prototype

```
OCIO_NAMESPACE::CPUProcessor::CPUProcessor(const CPUProcessor &)
```

Явное объявление · строки 2861–2861

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1851772"></a>

## OCIO_NAMESPACE::CPUProcessor::operator =

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2862 · prototype

```
CPUProcessor & OCIO_NAMESPACE::CPUProcessor::operator =(const CPUProcessor &)
```

Явное объявление · строки 2862–2862

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1851773"></a>

## OCIO_NAMESPACE::CPUProcessor::~CPUProcessor

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2864 · prototype

```
OCIO_NAMESPACE::CPUProcessor::~CPUProcessor()
```

Комментарий исходника

```
Do not use (needed only for pybind11).
```

<a id="sym-1851774"></a>

## OCIO_NAMESPACE::CPUProcessor::CPUProcessor

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2867 · prototype

```
OCIO_NAMESPACE::CPUProcessor::CPUProcessor()
```

Вхождение вызова · строки 2867–2867

```
2867 В теле другой функции вызывается CPUProcessor(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1851775"></a>

## OCIO_NAMESPACE::CPUProcessor::deleter

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2869 · prototype

```
void OCIO_NAMESPACE::CPUProcessor::deleter(CPUProcessor * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851776"></a>

## OCIO_NAMESPACE::CPUProcessor::getImpl

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2875 · function

```
Impl * OCIO_NAMESPACE::CPUProcessor::getImpl()
```

AST · строки 2875–2875

```
2875 Возвращает m_impl
```

<a id="sym-1851777"></a>

## OCIO_NAMESPACE::CPUProcessor::getImpl

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2876 · function

```
const Impl * OCIO_NAMESPACE::CPUProcessor::getImpl() const
```

AST · строки 2876–2876

```
2876 Возвращает m_impl
```

<a id="sym-1851778"></a>

## OCIO_NAMESPACE::GPUProcessor::isNoOp

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2886 · prototype

```
bool OCIO_NAMESPACE::GPUProcessor::isNoOp() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851779"></a>

## OCIO_NAMESPACE::GPUProcessor::hasChannelCrosstalk

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2888 · prototype

```
bool OCIO_NAMESPACE::GPUProcessor::hasChannelCrosstalk() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851780"></a>

## OCIO_NAMESPACE::GPUProcessor::getCacheID

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2890 · prototype

```
const char * OCIO_NAMESPACE::GPUProcessor::getCacheID() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851781"></a>

## OCIO_NAMESPACE::GPUProcessor::extractGpuShaderInfo

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2893 · prototype

```
void OCIO_NAMESPACE::GPUProcessor::extractGpuShaderInfo(GpuShaderDescRcPtr & shaderDesc) const
```

Комментарий исходника

```
Extract & Store the shader information to implement the color processing.
```

<a id="sym-1851782"></a>

## OCIO_NAMESPACE::GPUProcessor::extractGpuShaderInfo

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2896 · prototype

```
void OCIO_NAMESPACE::GPUProcessor::extractGpuShaderInfo(GpuShaderCreatorRcPtr & shaderCreator) const
```

Комментарий исходника

```
Extract the shader information using a custom GpuShaderCreator class.
```

<a id="sym-1851783"></a>

## OCIO_NAMESPACE::GPUProcessor::GPUProcessor

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2898 · prototype

```
OCIO_NAMESPACE::GPUProcessor::GPUProcessor(const GPUProcessor &)
```

Явное объявление · строки 2898–2898

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1851784"></a>

## OCIO_NAMESPACE::GPUProcessor::operator =

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2899 · prototype

```
GPUProcessor & OCIO_NAMESPACE::GPUProcessor::operator =(const GPUProcessor &)
```

Явное объявление · строки 2899–2899

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1851785"></a>

## OCIO_NAMESPACE::GPUProcessor::~GPUProcessor

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2901 · prototype

```
OCIO_NAMESPACE::GPUProcessor::~GPUProcessor()
```

Комментарий исходника

```
Do not use (needed only for pybind11).
```

<a id="sym-1851786"></a>

## OCIO_NAMESPACE::GPUProcessor::GPUProcessor

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2904 · prototype

```
OCIO_NAMESPACE::GPUProcessor::GPUProcessor()
```

Вхождение вызова · строки 2904–2904

```
2904 В теле другой функции вызывается GPUProcessor(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1851787"></a>

## OCIO_NAMESPACE::GPUProcessor::deleter

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2906 · prototype

```
void OCIO_NAMESPACE::GPUProcessor::deleter(GPUProcessor * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851788"></a>

## OCIO_NAMESPACE::GPUProcessor::getImpl

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2912 · function

```
Impl * OCIO_NAMESPACE::GPUProcessor::getImpl()
```

AST · строки 2912–2912

```
2912 Возвращает m_impl
```

<a id="sym-1851789"></a>

## OCIO_NAMESPACE::GPUProcessor::getImpl

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2913 · function

```
const Impl * OCIO_NAMESPACE::GPUProcessor::getImpl() const
```

AST · строки 2913–2913

```
2913 Возвращает m_impl
```

<a id="sym-1851790"></a>

## OCIO_NAMESPACE::ProcessorMetadata::Create

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2927 · prototype

```
ProcessorMetadataRcPtr OCIO_NAMESPACE::ProcessorMetadata::Create()
```

Реализация для этой записи пока не установлена.

<a id="sym-1851791"></a>

## OCIO_NAMESPACE::ProcessorMetadata::getNumFiles

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2929 · prototype

```
int OCIO_NAMESPACE::ProcessorMetadata::getNumFiles() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851792"></a>

## OCIO_NAMESPACE::ProcessorMetadata::getFile

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2930 · prototype

```
const char * OCIO_NAMESPACE::ProcessorMetadata::getFile(int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851793"></a>

## OCIO_NAMESPACE::ProcessorMetadata::getNumLooks

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2932 · prototype

```
int OCIO_NAMESPACE::ProcessorMetadata::getNumLooks() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851794"></a>

## OCIO_NAMESPACE::ProcessorMetadata::getLook

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2933 · prototype

```
const char * OCIO_NAMESPACE::ProcessorMetadata::getLook(int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851795"></a>

## OCIO_NAMESPACE::ProcessorMetadata::addFile

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2935 · prototype

```
void OCIO_NAMESPACE::ProcessorMetadata::addFile(const char * fname)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851796"></a>

## OCIO_NAMESPACE::ProcessorMetadata::addLook

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2936 · prototype

```
void OCIO_NAMESPACE::ProcessorMetadata::addLook(const char * look)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851797"></a>

## OCIO_NAMESPACE::ProcessorMetadata::ProcessorMetadata

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2938 · prototype

```
OCIO_NAMESPACE::ProcessorMetadata::ProcessorMetadata(const ProcessorMetadata &)
```

Явное объявление · строки 2938–2938

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1851798"></a>

## OCIO_NAMESPACE::ProcessorMetadata::operator =

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2939 · prototype

```
ProcessorMetadata & OCIO_NAMESPACE::ProcessorMetadata::operator =(const ProcessorMetadata &)
```

Явное объявление · строки 2939–2939

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1851799"></a>

## OCIO_NAMESPACE::ProcessorMetadata::~ProcessorMetadata

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2941 · prototype

```
OCIO_NAMESPACE::ProcessorMetadata::~ProcessorMetadata()
```

Комментарий исходника

```
Do not use (needed only for pybind11).
```

<a id="sym-1851800"></a>

## OCIO_NAMESPACE::ProcessorMetadata::ProcessorMetadata

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2944 · prototype

```
OCIO_NAMESPACE::ProcessorMetadata::ProcessorMetadata()
```

Вхождение вызова · строки 2944–2944

```
2944 В теле другой функции вызывается ProcessorMetadata(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1851801"></a>

## OCIO_NAMESPACE::ProcessorMetadata::deleter

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2946 · prototype

```
void OCIO_NAMESPACE::ProcessorMetadata::deleter(ProcessorMetadata * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851802"></a>

## OCIO_NAMESPACE::ProcessorMetadata::getImpl

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2950 · function

```
Impl * OCIO_NAMESPACE::ProcessorMetadata::getImpl()
```

AST · строки 2950–2950

```
2950 Возвращает m_impl
```

<a id="sym-1851803"></a>

## OCIO_NAMESPACE::ProcessorMetadata::getImpl

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2951 · function

```
const Impl * OCIO_NAMESPACE::ProcessorMetadata::getImpl() const
```

AST · строки 2951–2951

```
2951 Возвращает m_impl
```

<a id="sym-1851804"></a>

## OCIO_NAMESPACE::Baker::Create

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2985 · prototype

```
BakerRcPtr OCIO_NAMESPACE::Baker::Create()
```

Комментарий исходника

```
Create a new Baker.
```

<a id="sym-1851805"></a>

## OCIO_NAMESPACE::Baker::createEditableCopy

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2988 · prototype

```
BakerRcPtr OCIO_NAMESPACE::Baker::createEditableCopy() const
```

Комментарий исходника

```
Create a copy of this Baker.
```

<a id="sym-1851806"></a>

## OCIO_NAMESPACE::Baker::getConfig

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2990 · prototype

```
ConstConfigRcPtr OCIO_NAMESPACE::Baker::getConfig() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851807"></a>

## OCIO_NAMESPACE::Baker::setConfig

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2992 · prototype

```
void OCIO_NAMESPACE::Baker::setConfig(const ConstConfigRcPtr & config)
```

Комментарий исходника

```
Set the config to use.
```

<a id="sym-1851808"></a>

## OCIO_NAMESPACE::Baker::getFormat

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2994 · prototype

```
const char * OCIO_NAMESPACE::Baker::getFormat() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851809"></a>

## OCIO_NAMESPACE::Baker::setFormat

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2996 · prototype

```
void OCIO_NAMESPACE::Baker::setFormat(const char * formatName)
```

Комментарий исходника

```
Set the LUT output format.
```

<a id="sym-1851810"></a>

## OCIO_NAMESPACE::Baker::getFormatMetadata

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 2998 · prototype

```
const FormatMetadata & OCIO_NAMESPACE::Baker::getFormatMetadata() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851811"></a>

## OCIO_NAMESPACE::Baker::getFormatMetadata

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3007 · prototype

```
FormatMetadata & OCIO_NAMESPACE::Baker::getFormatMetadata()
```

Комментарий исходника

```
Get editable *optional* format metadata. The metadata that will be used
varies based on the capability of the given file format.  Formats such as CSP,
IridasCube, and ResolveCube will create comments in the file header using the value of
any first-level children elements of the formatMetadata.  The CLF/CTF formats will make
use of the top-level "id" and "name" attributes and children elements "Description",
"InputDescriptor", "OutputDescriptor", and "Info".
```

<a id="sym-1851812"></a>

## OCIO_NAMESPACE::Baker::getInputSpace

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3009 · prototype

```
const char * OCIO_NAMESPACE::Baker::getInputSpace() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851813"></a>

## OCIO_NAMESPACE::Baker::setInputSpace

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3011 · prototype

```
void OCIO_NAMESPACE::Baker::setInputSpace(const char * inputSpace)
```

Комментарий исходника

```
Set the input ColorSpace that the LUT will be applied to.
```

<a id="sym-1851814"></a>

## OCIO_NAMESPACE::Baker::getShaperSpace

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3013 · prototype

```
const char * OCIO_NAMESPACE::Baker::getShaperSpace() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851815"></a>

## OCIO_NAMESPACE::Baker::setShaperSpace

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3020 · prototype

```
void OCIO_NAMESPACE::Baker::setShaperSpace(const char * shaperSpace)
```

Комментарий исходника

```
Set an *optional* ColorSpace or NamedTransform to shape the incoming
values of the LUT.  When baking 3DLUT, this will correspond to the 1D
shaper used to normalise incoming values to the unit range.  When baking
1D LUT, this will be used to determine the input range of the LUT.
```

<a id="sym-1851816"></a>

## OCIO_NAMESPACE::Baker::getLooks

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3022 · prototype

```
const char * OCIO_NAMESPACE::Baker::getLooks() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851817"></a>

## OCIO_NAMESPACE::Baker::setLooks

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3029 · prototype

```
void OCIO_NAMESPACE::Baker::setLooks(const char * looks)
```

Комментарий исходника

```
Set the looks to be applied during baking. Looks is a potentially comma
(or colon) delimited list of lookNames, where +/- prefixes are optionally allowed to
denote forward/inverse look specification. (And forward is assumed in the absence of
either).
```

<a id="sym-1851818"></a>

## OCIO_NAMESPACE::Baker::getTargetSpace

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3031 · prototype

```
const char * OCIO_NAMESPACE::Baker::getTargetSpace() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851819"></a>

## OCIO_NAMESPACE::Baker::setTargetSpace

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3033 · prototype

```
void OCIO_NAMESPACE::Baker::setTargetSpace(const char * targetSpace)
```

Комментарий исходника

```
Set the target (i.e., output) color space for the LUT. Must not be used if setDisplayView is used.
```

<a id="sym-1851820"></a>

## OCIO_NAMESPACE::Baker::getDisplay

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3035 · prototype

```
const char * OCIO_NAMESPACE::Baker::getDisplay() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851821"></a>

## OCIO_NAMESPACE::Baker::getView

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3036 · prototype

```
const char * OCIO_NAMESPACE::Baker::getView() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851822"></a>

## OCIO_NAMESPACE::Baker::setDisplayView

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3038 · prototype

```
void OCIO_NAMESPACE::Baker::setDisplayView(const char * display,const char * view)
```

Комментарий исходника

```
Set the display and view to apply during the baking. Must not be used if setTargetSpace is used.
```

<a id="sym-1851823"></a>

## OCIO_NAMESPACE::Baker::getShaperSize

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3040 · prototype

```
int OCIO_NAMESPACE::Baker::getShaperSize() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851824"></a>

## OCIO_NAMESPACE::Baker::setShaperSize

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3046 · prototype

```
void OCIO_NAMESPACE::Baker::setShaperSize(int shapersize)
```

Комментарий исходника

```
Override the default shaper LUT size. Default value is -1, which allows
each format to use its own most appropriate size. For the CLF format, the default uses
a half-domain LUT1D (which is ideal for scene-linear inputs).
```

<a id="sym-1851825"></a>

## OCIO_NAMESPACE::Baker::getCubeSize

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3048 · prototype

```
int OCIO_NAMESPACE::Baker::getCubeSize() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851826"></a>

## OCIO_NAMESPACE::Baker::setCubeSize

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3053 · prototype

```
void OCIO_NAMESPACE::Baker::setCubeSize(int cubesize)
```

Комментарий исходника

```
Override the main LUT (3d or 1d) sample size. Default value is -1, which allows
each format to use its own most appropriate size.
```

<a id="sym-1851827"></a>

## OCIO_NAMESPACE::Baker::bake

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3056 · prototype

```
void OCIO_NAMESPACE::Baker::bake(std::ostream & os) const
```

Комментарий исходника

```
Bake the LUT into the output stream.
```

<a id="sym-1851828"></a>

## OCIO_NAMESPACE::Baker::getNumFormats

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3059 · prototype

```
int OCIO_NAMESPACE::Baker::getNumFormats()
```

Комментарий исходника

```
Get the number of LUT bakers.
```

<a id="sym-1851829"></a>

## OCIO_NAMESPACE::Baker::getFormatNameByIndex

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3065 · prototype

```
const char * OCIO_NAMESPACE::Baker::getFormatNameByIndex(int index)
```

Комментарий исходника

```
Get the LUT baker format name at index, return empty string if an invalid
index is specified.
```

<a id="sym-1851830"></a>

## OCIO_NAMESPACE::Baker::getFormatExtensionByIndex

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3070 · prototype

```
const char * OCIO_NAMESPACE::Baker::getFormatExtensionByIndex(int index)
```

Комментарий исходника

```
Get the LUT baker format extension at index, return empty string if an
invalid index is specified.
```

<a id="sym-1851831"></a>

## OCIO_NAMESPACE::Baker::Baker

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3072 · prototype

```
OCIO_NAMESPACE::Baker::Baker(const Baker &)
```

Явное объявление · строки 3072–3072

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1851832"></a>

## OCIO_NAMESPACE::Baker::operator =

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3073 · prototype

```
Baker & OCIO_NAMESPACE::Baker::operator =(const Baker &)
```

Явное объявление · строки 3073–3073

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1851833"></a>

## OCIO_NAMESPACE::Baker::~Baker

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3075 · prototype

```
OCIO_NAMESPACE::Baker::~Baker()
```

Комментарий исходника

```
Do not use (needed only for pybind11).
```

<a id="sym-1851834"></a>

## OCIO_NAMESPACE::Baker::Baker

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3078 · prototype

```
OCIO_NAMESPACE::Baker::Baker()
```

Вхождение вызова · строки 3078–3078

```
3078 В теле другой функции вызывается Baker(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1851835"></a>

## OCIO_NAMESPACE::Baker::deleter

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3080 · prototype

```
void OCIO_NAMESPACE::Baker::deleter(Baker * o)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851836"></a>

## OCIO_NAMESPACE::Baker::getImpl

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3084 · function

```
Impl * OCIO_NAMESPACE::Baker::getImpl()
```

AST · строки 3084–3084

```
3084 Возвращает m_impl
```

<a id="sym-1851837"></a>

## OCIO_NAMESPACE::Baker::getImpl

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3085 · function

```
const Impl * OCIO_NAMESPACE::Baker::getImpl() const
```

AST · строки 3085–3085

```
3085 Возвращает m_impl
```

<a id="sym-1851838"></a>

## OCIO_NAMESPACE::ImageDesc::ImageDesc

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3103 · prototype

```
OCIO_NAMESPACE::ImageDesc::ImageDesc()
```

Вхождение вызова · строки 3103–3103

```
3103 В теле другой функции вызывается ImageDesc(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1851839"></a>

## OCIO_NAMESPACE::ImageDesc::~ImageDesc

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3104 · prototype

```
OCIO_NAMESPACE::ImageDesc::~ImageDesc()
```

Реализация для этой записи пока не установлена.

<a id="sym-1851840"></a>

## OCIO_NAMESPACE::ImageDesc::getRData

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3107 · prototype

```
void * OCIO_NAMESPACE::ImageDesc::getRData() const
```

Явное объявление · строки 3107–3107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851841"></a>

## OCIO_NAMESPACE::ImageDesc::getGData

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3109 · prototype

```
void * OCIO_NAMESPACE::ImageDesc::getGData() const
```

Явное объявление · строки 3109–3109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851842"></a>

## OCIO_NAMESPACE::ImageDesc::getBData

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3111 · prototype

```
void * OCIO_NAMESPACE::ImageDesc::getBData() const
```

Явное объявление · строки 3111–3111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851843"></a>

## OCIO_NAMESPACE::ImageDesc::getAData

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3116 · prototype

```
void * OCIO_NAMESPACE::ImageDesc::getAData() const
```

Явное объявление · строки 3116–3116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851844"></a>

## OCIO_NAMESPACE::ImageDesc::getBitDepth

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3119 · prototype

```
BitDepth OCIO_NAMESPACE::ImageDesc::getBitDepth() const
```

Явное объявление · строки 3119–3119

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851845"></a>

## OCIO_NAMESPACE::ImageDesc::getWidth

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3122 · prototype

```
long OCIO_NAMESPACE::ImageDesc::getWidth() const
```

Явное объявление · строки 3122–3122

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851846"></a>

## OCIO_NAMESPACE::ImageDesc::getHeight

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3124 · prototype

```
long OCIO_NAMESPACE::ImageDesc::getHeight() const
```

Явное объявление · строки 3124–3124

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851847"></a>

## OCIO_NAMESPACE::ImageDesc::getXStrideBytes

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3127 · prototype

```
ptrdiff_t OCIO_NAMESPACE::ImageDesc::getXStrideBytes() const
```

Явное объявление · строки 3127–3127

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851848"></a>

## OCIO_NAMESPACE::ImageDesc::getYStrideBytes

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3132 · prototype

```
ptrdiff_t OCIO_NAMESPACE::ImageDesc::getYStrideBytes() const
```

Явное объявление · строки 3132–3132

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851849"></a>

## OCIO_NAMESPACE::ImageDesc::isRGBAPacked

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3139 · prototype

```
bool OCIO_NAMESPACE::ImageDesc::isRGBAPacked() const
```

Явное объявление · строки 3139–3139

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851850"></a>

## OCIO_NAMESPACE::ImageDesc::isFloat

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3141 · prototype

```
bool OCIO_NAMESPACE::ImageDesc::isFloat() const
```

Явное объявление · строки 3141–3141

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851851"></a>

## OCIO_NAMESPACE::ImageDesc::ImageDesc

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3144 · prototype

```
OCIO_NAMESPACE::ImageDesc::ImageDesc(const ImageDesc &)
```

Вхождение вызова · строки 3144–3144

```
3144 В теле другой функции вызывается ImageDesc(const ImageDesc &). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1851852"></a>

## OCIO_NAMESPACE::ImageDesc::operator =

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3145 · prototype

```
ImageDesc & OCIO_NAMESPACE::ImageDesc::operator =(const ImageDesc &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851853"></a>

## OCIO_NAMESPACE::operator <<

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3148 · prototype

```
OCIOEXPORT std::ostream & OCIO_NAMESPACE::operator <<(std::ostream &,const ImageDesc &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851854"></a>

## OCIO_NAMESPACE::PackedImageDesc::PackedImageDesc

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3173 · prototype

```
OCIO_NAMESPACE::PackedImageDesc::PackedImageDesc(void * data,long width,long height,long numChannels)
```

Комментарий исходника

```
\note
   numChannels must be 3 (RGB) or 4 (RGBA).
```

<a id="sym-1851855"></a>

## OCIO_NAMESPACE::PackedImageDesc::PackedImageDesc

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3181 · prototype

```
OCIO_NAMESPACE::PackedImageDesc::PackedImageDesc(void * data,long width,long height,long numChannels,BitDepth bitDepth,ptrdiff_t chanStrideBytes,ptrdiff_t xStrideBytes,ptrdiff_t yStrideBytes)
```

Комментарий исходника

```
\note
   numChannels must be 3 (RGB) or 4 (RGBA).
```

<a id="sym-1851856"></a>

## OCIO_NAMESPACE::PackedImageDesc::PackedImageDesc

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3189 · prototype

```
OCIO_NAMESPACE::PackedImageDesc::PackedImageDesc(void * data,long width,long height,ChannelOrdering chanOrder)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851857"></a>

## OCIO_NAMESPACE::PackedImageDesc::PackedImageDesc

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3193 · prototype

```
OCIO_NAMESPACE::PackedImageDesc::PackedImageDesc(void * data,long width,long height,ChannelOrdering chanOrder,BitDepth bitDepth,ptrdiff_t chanStrideBytes,ptrdiff_t xStrideBytes,ptrdiff_t yStrideBytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851858"></a>

## OCIO_NAMESPACE::PackedImageDesc::~PackedImageDesc

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3201 · prototype

```
OCIO_NAMESPACE::PackedImageDesc::~PackedImageDesc()
```

Реализация для этой записи пока не установлена.

<a id="sym-1851859"></a>

## OCIO_NAMESPACE::PackedImageDesc::getChannelOrder

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3204 · prototype

```
ChannelOrdering OCIO_NAMESPACE::PackedImageDesc::getChannelOrder() const
```

Комментарий исходника

```
Get the channel ordering of all the pixels.
```

<a id="sym-1851860"></a>

## OCIO_NAMESPACE::PackedImageDesc::getBitDepth

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3207 · prototype

```
BitDepth OCIO_NAMESPACE::PackedImageDesc::getBitDepth() const
```

Комментарий исходника

```
Get the bit-depth.
```

<a id="sym-1851861"></a>

## OCIO_NAMESPACE::PackedImageDesc::getData

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3210 · prototype

```
void * OCIO_NAMESPACE::PackedImageDesc::getData() const
```

Комментарий исходника

```
Get a pointer to the first color channel of the first pixel.
```

<a id="sym-1851862"></a>

## OCIO_NAMESPACE::PackedImageDesc::getRData

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3212 · prototype

```
void * OCIO_NAMESPACE::PackedImageDesc::getRData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851863"></a>

## OCIO_NAMESPACE::PackedImageDesc::getGData

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3213 · prototype

```
void * OCIO_NAMESPACE::PackedImageDesc::getGData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851864"></a>

## OCIO_NAMESPACE::PackedImageDesc::getBData

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3214 · prototype

```
void * OCIO_NAMESPACE::PackedImageDesc::getBData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851865"></a>

## OCIO_NAMESPACE::PackedImageDesc::getAData

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3215 · prototype

```
void * OCIO_NAMESPACE::PackedImageDesc::getAData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851866"></a>

## OCIO_NAMESPACE::PackedImageDesc::getWidth

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3217 · prototype

```
long OCIO_NAMESPACE::PackedImageDesc::getWidth() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851867"></a>

## OCIO_NAMESPACE::PackedImageDesc::getHeight

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3218 · prototype

```
long OCIO_NAMESPACE::PackedImageDesc::getHeight() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851868"></a>

## OCIO_NAMESPACE::PackedImageDesc::getNumChannels

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3219 · prototype

```
long OCIO_NAMESPACE::PackedImageDesc::getNumChannels() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851869"></a>

## OCIO_NAMESPACE::PackedImageDesc::getChanStrideBytes

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3221 · prototype

```
ptrdiff_t OCIO_NAMESPACE::PackedImageDesc::getChanStrideBytes() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851870"></a>

## OCIO_NAMESPACE::PackedImageDesc::getXStrideBytes

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3222 · prototype

```
ptrdiff_t OCIO_NAMESPACE::PackedImageDesc::getXStrideBytes() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851871"></a>

## OCIO_NAMESPACE::PackedImageDesc::getYStrideBytes

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3223 · prototype

```
ptrdiff_t OCIO_NAMESPACE::PackedImageDesc::getYStrideBytes() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851872"></a>

## OCIO_NAMESPACE::PackedImageDesc::isRGBAPacked

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3225 · prototype

```
bool OCIO_NAMESPACE::PackedImageDesc::isRGBAPacked() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851873"></a>

## OCIO_NAMESPACE::PackedImageDesc::isFloat

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3226 · prototype

```
bool OCIO_NAMESPACE::PackedImageDesc::isFloat() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851874"></a>

## OCIO_NAMESPACE::PackedImageDesc::getImpl

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3231 · function

```
Impl * OCIO_NAMESPACE::PackedImageDesc::getImpl()
```

AST · строки 3231–3231

```
3231 Возвращает m_impl
```

<a id="sym-1851875"></a>

## OCIO_NAMESPACE::PackedImageDesc::getImpl

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3232 · function

```
const Impl * OCIO_NAMESPACE::PackedImageDesc::getImpl() const
```

AST · строки 3232–3232

```
3232 Возвращает m_impl
```

<a id="sym-1851876"></a>

## OCIO_NAMESPACE::PackedImageDesc::PackedImageDesc

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3234 · prototype

```
OCIO_NAMESPACE::PackedImageDesc::PackedImageDesc()
```

Вхождение вызова · строки 3234–3234

```
3234 В теле другой функции вызывается PackedImageDesc(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1851877"></a>

## OCIO_NAMESPACE::PackedImageDesc::PackedImageDesc

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3235 · prototype

```
OCIO_NAMESPACE::PackedImageDesc::PackedImageDesc(const PackedImageDesc &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851878"></a>

## OCIO_NAMESPACE::PackedImageDesc::operator =

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3236 · prototype

```
PackedImageDesc & OCIO_NAMESPACE::PackedImageDesc::operator =(const PackedImageDesc &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851879"></a>

## OCIO_NAMESPACE::PlanarImageDesc::PlanarImageDesc

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3256 · prototype

```
OCIO_NAMESPACE::PlanarImageDesc::PlanarImageDesc(void * rData,void * gData,void * bData,void * aData,long width,long height)
```

Вхождение вызова · строки 3256–3257

```
3256 В теле другой функции вызывается PlanarImageDesc(void * rData, void * gData, void * bData, void * aData, long width, long height). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1851880"></a>

## OCIO_NAMESPACE::PlanarImageDesc::PlanarImageDesc

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3266 · prototype

```
OCIO_NAMESPACE::PlanarImageDesc::PlanarImageDesc(void * rData,void * gData,void * bData,void * aData,long width,long height,BitDepth bitDepth,ptrdiff_t xStrideBytes,ptrdiff_t yStrideBytes)
```

Комментарий исходника

```
Note that although PlanarImageDesc is powerful enough to also describe
all PackedImageDesc scenarios, it is recommended to use
a PackedImageDesc where possible since that allows for additional
optimizations.
```

<a id="sym-1851881"></a>

## OCIO_NAMESPACE::PlanarImageDesc::~PlanarImageDesc

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3272 · prototype

```
OCIO_NAMESPACE::PlanarImageDesc::~PlanarImageDesc()
```

Реализация для этой записи пока не установлена.

<a id="sym-1851882"></a>

## OCIO_NAMESPACE::PlanarImageDesc::getRData

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3274 · prototype

```
void * OCIO_NAMESPACE::PlanarImageDesc::getRData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851883"></a>

## OCIO_NAMESPACE::PlanarImageDesc::getGData

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3275 · prototype

```
void * OCIO_NAMESPACE::PlanarImageDesc::getGData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851884"></a>

## OCIO_NAMESPACE::PlanarImageDesc::getBData

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3276 · prototype

```
void * OCIO_NAMESPACE::PlanarImageDesc::getBData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851885"></a>

## OCIO_NAMESPACE::PlanarImageDesc::getAData

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3277 · prototype

```
void * OCIO_NAMESPACE::PlanarImageDesc::getAData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851886"></a>

## OCIO_NAMESPACE::PlanarImageDesc::getBitDepth

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3280 · prototype

```
BitDepth OCIO_NAMESPACE::PlanarImageDesc::getBitDepth() const
```

Комментарий исходника

```
Get the bit-depth.
```

<a id="sym-1851887"></a>

## OCIO_NAMESPACE::PlanarImageDesc::getWidth

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3282 · prototype

```
long OCIO_NAMESPACE::PlanarImageDesc::getWidth() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851888"></a>

## OCIO_NAMESPACE::PlanarImageDesc::getHeight

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3283 · prototype

```
long OCIO_NAMESPACE::PlanarImageDesc::getHeight() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851889"></a>

## OCIO_NAMESPACE::PlanarImageDesc::getXStrideBytes

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3285 · prototype

```
ptrdiff_t OCIO_NAMESPACE::PlanarImageDesc::getXStrideBytes() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851890"></a>

## OCIO_NAMESPACE::PlanarImageDesc::getYStrideBytes

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3286 · prototype

```
ptrdiff_t OCIO_NAMESPACE::PlanarImageDesc::getYStrideBytes() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851891"></a>

## OCIO_NAMESPACE::PlanarImageDesc::isRGBAPacked

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3288 · prototype

```
bool OCIO_NAMESPACE::PlanarImageDesc::isRGBAPacked() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851892"></a>

## OCIO_NAMESPACE::PlanarImageDesc::isFloat

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3289 · prototype

```
bool OCIO_NAMESPACE::PlanarImageDesc::isFloat() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851893"></a>

## OCIO_NAMESPACE::PlanarImageDesc::getImpl

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3294 · function

```
Impl * OCIO_NAMESPACE::PlanarImageDesc::getImpl()
```

AST · строки 3294–3294

```
3294 Возвращает m_impl
```

<a id="sym-1851894"></a>

## OCIO_NAMESPACE::PlanarImageDesc::getImpl

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3295 · function

```
const Impl * OCIO_NAMESPACE::PlanarImageDesc::getImpl() const
```

AST · строки 3295–3295

```
3295 Возвращает m_impl
```

<a id="sym-1851895"></a>

## OCIO_NAMESPACE::PlanarImageDesc::PlanarImageDesc

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3297 · prototype

```
OCIO_NAMESPACE::PlanarImageDesc::PlanarImageDesc()
```

Вхождение вызова · строки 3297–3297

```
3297 В теле другой функции вызывается PlanarImageDesc(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1851896"></a>

## OCIO_NAMESPACE::PlanarImageDesc::PlanarImageDesc

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3298 · prototype

```
OCIO_NAMESPACE::PlanarImageDesc::PlanarImageDesc(const PlanarImageDesc &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851897"></a>

## OCIO_NAMESPACE::PlanarImageDesc::operator =

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3299 · prototype

```
PlanarImageDesc & OCIO_NAMESPACE::PlanarImageDesc::operator =(const PlanarImageDesc &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851898"></a>

## OCIO_NAMESPACE::GpuShaderCreator::clone

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3365 · prototype

```
GpuShaderCreatorRcPtr OCIO_NAMESPACE::GpuShaderCreator::clone() const
```

Явное объявление · строки 3365–3365

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851899"></a>

## OCIO_NAMESPACE::GpuShaderCreator::getUniqueID

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3367 · prototype

```
const char * OCIO_NAMESPACE::GpuShaderCreator::getUniqueID() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851900"></a>

## OCIO_NAMESPACE::GpuShaderCreator::setUniqueID

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3368 · prototype

```
void OCIO_NAMESPACE::GpuShaderCreator::setUniqueID(const char * uid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851901"></a>

## OCIO_NAMESPACE::GpuShaderCreator::getLanguage

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3370 · prototype

```
GpuLanguage OCIO_NAMESPACE::GpuShaderCreator::getLanguage() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851902"></a>

## OCIO_NAMESPACE::GpuShaderCreator::setLanguage

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3372 · prototype

```
void OCIO_NAMESPACE::GpuShaderCreator::setLanguage(GpuLanguage lang)
```

Комментарий исходника

```
Set the shader program language.
```

<a id="sym-1851903"></a>

## OCIO_NAMESPACE::GpuShaderCreator::getFunctionName

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3374 · prototype

```
const char * OCIO_NAMESPACE::GpuShaderCreator::getFunctionName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851904"></a>

## OCIO_NAMESPACE::GpuShaderCreator::setFunctionName

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3376 · prototype

```
void OCIO_NAMESPACE::GpuShaderCreator::setFunctionName(const char * name)
```

Комментарий исходника

```
Set the function name of the shader program.
```

<a id="sym-1851905"></a>

## OCIO_NAMESPACE::GpuShaderCreator::getPixelName

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3378 · prototype

```
const char * OCIO_NAMESPACE::GpuShaderCreator::getPixelName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851906"></a>

## OCIO_NAMESPACE::GpuShaderCreator::setPixelName

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3380 · prototype

```
void OCIO_NAMESPACE::GpuShaderCreator::setPixelName(const char * name)
```

Комментарий исходника

```
Set the pixel name variable holding the color values.
```

<a id="sym-1851907"></a>

## OCIO_NAMESPACE::GpuShaderCreator::getResourcePrefix

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3389 · prototype

```
const char * OCIO_NAMESPACE::GpuShaderCreator::getResourcePrefix() const
```

Комментарий исходника

```
\note
  Some applications require that textures, uniforms,
  and helper methods be uniquely named because several
  processor instances could coexist.
```

<a id="sym-1851908"></a>

## OCIO_NAMESPACE::GpuShaderCreator::setResourcePrefix

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3391 · prototype

```
void OCIO_NAMESPACE::GpuShaderCreator::setResourcePrefix(const char * prefix)
```

Комментарий исходника

```
Set a prefix to the resource name
```

<a id="sym-1851909"></a>

## OCIO_NAMESPACE::GpuShaderCreator::setDescriptorSetIndex

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3406 · prototype

```
void OCIO_NAMESPACE::GpuShaderCreator::setDescriptorSetIndex(unsigned index,unsigned textureBindingStart=1)
```

Комментарий исходника

```
\brief Set the descriptor set index and texture binding start index to use for the shader program.

\note Only supported for shading languages, such as Vulkan, that use descriptor sets and texture bindings.

\param index The descriptor set index to use.
\param textureBindingStart The texture binding start index to use. The default index starts at 1
                           and is incremented by 1 for each texture. Otherwise, the texture binding starts
                           at textureBindingStart and is incremented by 1 for each texture. 
                           The binding of a texture is equal to the texture index + textureBindingStart.
                           The texture binding start index must be greater than 0, as binding 0 is reserved
                           for the uniform buffer binding
```

<a id="sym-1851910"></a>

## OCIO_NAMESPACE::GpuShaderCreator::getDescriptorSetIndex

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3407 · prototype

```
unsigned OCIO_NAMESPACE::GpuShaderCreator::getDescriptorSetIndex() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851911"></a>

## OCIO_NAMESPACE::GpuShaderCreator::getTextureBindingStart

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3408 · prototype

```
unsigned OCIO_NAMESPACE::GpuShaderCreator::getTextureBindingStart() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851912"></a>

## OCIO_NAMESPACE::GpuShaderCreator::getCacheID

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3410 · prototype

```
const char * OCIO_NAMESPACE::GpuShaderCreator::getCacheID() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851913"></a>

## OCIO_NAMESPACE::GpuShaderCreator::begin

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3413 · prototype

```
void OCIO_NAMESPACE::GpuShaderCreator::begin(const char * uid)
```

Комментарий исходника

```
Start to collect the shader data.
```

<a id="sym-1851914"></a>

## OCIO_NAMESPACE::GpuShaderCreator::end

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3415 · prototype

```
void OCIO_NAMESPACE::GpuShaderCreator::end()
```

Комментарий исходника

```
End to collect the shader data.
```

<a id="sym-1851915"></a>

## OCIO_NAMESPACE::GpuShaderCreator::setTextureMaxWidth

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3418 · prototype

```
void OCIO_NAMESPACE::GpuShaderCreator::setTextureMaxWidth(unsigned maxWidth)
```

Явное объявление · строки 3418–3418

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851916"></a>

## OCIO_NAMESPACE::GpuShaderCreator::getTextureMaxWidth

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3419 · prototype

```
unsigned OCIO_NAMESPACE::GpuShaderCreator::getTextureMaxWidth() const
```

Явное объявление · строки 3419–3419

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851917"></a>

## OCIO_NAMESPACE::GpuShaderCreator::setAllowTexture1D

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3422 · prototype

```
void OCIO_NAMESPACE::GpuShaderCreator::setAllowTexture1D(bool allowed)
```

Явное объявление · строки 3422–3422

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851918"></a>

## OCIO_NAMESPACE::GpuShaderCreator::getAllowTexture1D

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3423 · prototype

```
bool OCIO_NAMESPACE::GpuShaderCreator::getAllowTexture1D() const
```

Явное объявление · строки 3423–3423

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851919"></a>

## OCIO_NAMESPACE::GpuShaderCreator::getNextResourceIndex

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3429 · prototype

```
unsigned OCIO_NAMESPACE::GpuShaderCreator::getNextResourceIndex()
```

Комментарий исходника

```
To avoid global texture sampler and uniform name clashes always append an increasing index
to the resource name.
```

<a id="sym-1851920"></a>

## OCIO_NAMESPACE::GpuShaderCreator::addUniform

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3444 · prototype

```
bool OCIO_NAMESPACE::GpuShaderCreator::addUniform(const char * name,const DoubleGetter & getDouble)
```

Явное объявление · строки 3444–3444

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851921"></a>

## OCIO_NAMESPACE::GpuShaderCreator::addUniform

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3447 · prototype

```
bool OCIO_NAMESPACE::GpuShaderCreator::addUniform(const char * name,const BoolGetter & getBool)
```

Явное объявление · строки 3447–3447

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851922"></a>

## OCIO_NAMESPACE::GpuShaderCreator::addUniform

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3450 · prototype

```
bool OCIO_NAMESPACE::GpuShaderCreator::addUniform(const char * name,const Float3Getter & getFloat3)
```

Явное объявление · строки 3450–3450

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851923"></a>

## OCIO_NAMESPACE::GpuShaderCreator::addUniform

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3457 · prototype

```
bool OCIO_NAMESPACE::GpuShaderCreator::addUniform(const char * name,const SizeGetter & getSize,const VectorFloatGetter & getVectorFloat,const unsigned maxSize)
```

Явное объявление · строки 3457–3457

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851924"></a>

## OCIO_NAMESPACE::GpuShaderCreator::addUniform

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3466 · prototype

```
bool OCIO_NAMESPACE::GpuShaderCreator::addUniform(const char * name,const SizeGetter & getSize,const VectorIntGetter & getVectorInt,const unsigned maxSize)
```

Явное объявление · строки 3466–3466

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851925"></a>

## OCIO_NAMESPACE::GpuShaderCreator::addDynamicProperty

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3472 · prototype

```
void OCIO_NAMESPACE::GpuShaderCreator::addDynamicProperty(DynamicPropertyRcPtr & prop)
```

Комментарий исходника

```
Adds the property (used internally).
```

<a id="sym-1851926"></a>

## OCIO_NAMESPACE::GpuShaderCreator::getNumDynamicProperties

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3475 · prototype

```
unsigned OCIO_NAMESPACE::GpuShaderCreator::getNumDynamicProperties() const
```

Комментарий исходника

```
Dynamic Property related methods.
```

<a id="sym-1851927"></a>

## OCIO_NAMESPACE::GpuShaderCreator::getDynamicProperty

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3476 · prototype

```
DynamicPropertyRcPtr OCIO_NAMESPACE::GpuShaderCreator::getDynamicProperty(unsigned index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851928"></a>

## OCIO_NAMESPACE::GpuShaderCreator::hasDynamicProperty

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3478 · prototype

```
bool OCIO_NAMESPACE::GpuShaderCreator::hasDynamicProperty(DynamicPropertyType type) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851929"></a>

## OCIO_NAMESPACE::GpuShaderCreator::getDynamicProperty

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3483 · prototype

```
DynamicPropertyRcPtr OCIO_NAMESPACE::GpuShaderCreator::getDynamicProperty(DynamicPropertyType type) const
```

Комментарий исходника

```
Dynamic properties allow changes once the fragment shader program has been created. The
steps are to get the appropriate DynamicProperty instance, and then change its value.
```

<a id="sym-1851930"></a>

## OCIO_NAMESPACE::GpuShaderCreator::addTexture

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3510 · prototype

```
unsigned OCIO_NAMESPACE::GpuShaderCreator::addTexture(const char * textureName,const char * samplerName,unsigned width,unsigned height,TextureType channel,TextureDimensions dimensions,Interpolation interpolation,const float * values)
```

Явное объявление · строки 3510–3510

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851931"></a>

## OCIO_NAMESPACE::GpuShaderCreator::add3DTexture

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3530 · prototype

```
unsigned OCIO_NAMESPACE::GpuShaderCreator::add3DTexture(const char * textureName,const char * samplerName,unsigned edgelen,Interpolation interpolation,const float * values)
```

Явное объявление · строки 3530–3530

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851932"></a>

## OCIO_NAMESPACE::GpuShaderCreator::addToParameterDeclareShaderCode

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3537 · prototype

```
void OCIO_NAMESPACE::GpuShaderCreator::addToParameterDeclareShaderCode(const char * shaderCode)
```

Комментарий исходника

```
Methods to specialize parts of a OCIO shader program
```

<a id="sym-1851933"></a>

## OCIO_NAMESPACE::GpuShaderCreator::addToTextureDeclareShaderCode

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3538 · prototype

```
void OCIO_NAMESPACE::GpuShaderCreator::addToTextureDeclareShaderCode(const char * shaderCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851934"></a>

## OCIO_NAMESPACE::GpuShaderCreator::addToHelperShaderCode

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3539 · prototype

```
void OCIO_NAMESPACE::GpuShaderCreator::addToHelperShaderCode(const char * shaderCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851935"></a>

## OCIO_NAMESPACE::GpuShaderCreator::addToFunctionHeaderShaderCode

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3540 · prototype

```
void OCIO_NAMESPACE::GpuShaderCreator::addToFunctionHeaderShaderCode(const char * shaderCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851936"></a>

## OCIO_NAMESPACE::GpuShaderCreator::addToFunctionShaderCode

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3541 · prototype

```
void OCIO_NAMESPACE::GpuShaderCreator::addToFunctionShaderCode(const char * shaderCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851937"></a>

## OCIO_NAMESPACE::GpuShaderCreator::addToFunctionFooterShaderCode

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3542 · prototype

```
void OCIO_NAMESPACE::GpuShaderCreator::addToFunctionFooterShaderCode(const char * shaderCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851938"></a>

## OCIO_NAMESPACE::GpuShaderCreator::createShaderText

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3552 · prototype

```
void OCIO_NAMESPACE::GpuShaderCreator::createShaderText(const char * shaderParameterDeclarations,const char * shaderTextureDeclarations,const char * shaderHelperMethods,const char * shaderFunctionHeader,const char * shaderFunctionBody,const char * shaderFunctionFooter)
```

Комментарий исходника

```
\brief Create the OCIO shader program

\note
  The OCIO shader program is decomposed to allow a specific implementation
  to change some parts. Some product integrations add the color processing
  within a client shader program, imposing constraints requiring this flexibility.
```

<a id="sym-1851939"></a>

## OCIO_NAMESPACE::GpuShaderCreator::finalize

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3559 · prototype

```
void OCIO_NAMESPACE::GpuShaderCreator::finalize()
```

Реализация для этой записи пока не установлена.

<a id="sym-1851940"></a>

## OCIO_NAMESPACE::GpuShaderCreator::GpuShaderCreator

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3561 · prototype

```
OCIO_NAMESPACE::GpuShaderCreator::GpuShaderCreator(const GpuShaderCreator &)
```

Явное объявление · строки 3561–3561

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1851941"></a>

## OCIO_NAMESPACE::GpuShaderCreator::operator =

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3562 · prototype

```
GpuShaderCreator & OCIO_NAMESPACE::GpuShaderCreator::operator =(const GpuShaderCreator &)
```

Явное объявление · строки 3562–3562

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1851942"></a>

## OCIO_NAMESPACE::GpuShaderCreator::~GpuShaderCreator

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3564 · prototype

```
OCIO_NAMESPACE::GpuShaderCreator::~GpuShaderCreator()
```

Комментарий исходника

```
Do not use (needed only for pybind11).
```

<a id="sym-1851943"></a>

## OCIO_NAMESPACE::GpuShaderCreator::GpuShaderCreator

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3567 · prototype

```
OCIO_NAMESPACE::GpuShaderCreator::GpuShaderCreator()
```

Вхождение вызова · строки 3567–3567

```
3567 В теле другой функции вызывается GpuShaderCreator(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1851944"></a>

## OCIO_NAMESPACE::GpuShaderCreator::getImpl

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3571 · function

```
Impl * OCIO_NAMESPACE::GpuShaderCreator::getImpl()
```

AST · строки 3571–3571

```
3571 Возвращает m_impl
```

<a id="sym-1851945"></a>

## OCIO_NAMESPACE::GpuShaderCreator::getImpl

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3572 · function

```
const Impl * OCIO_NAMESPACE::GpuShaderCreator::getImpl() const
```

AST · строки 3572–3572

```
3572 Возвращает m_impl
```

<a id="sym-1851946"></a>

## OCIO_NAMESPACE::GpuShaderDesc::CreateShaderDesc

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3730 · prototype

```
GpuShaderDescRcPtr OCIO_NAMESPACE::GpuShaderDesc::CreateShaderDesc()
```

Комментарий исходника

```
Create the default shader description.
```

<a id="sym-1851947"></a>

## OCIO_NAMESPACE::GpuShaderDesc::clone

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3732 · prototype

```
GpuShaderCreatorRcPtr OCIO_NAMESPACE::GpuShaderDesc::clone() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851948"></a>

## OCIO_NAMESPACE::GpuShaderDesc::getNumUniforms

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3766 · prototype

```
unsigned OCIO_NAMESPACE::GpuShaderDesc::getNumUniforms() const
```

Явное объявление · строки 3766–3766

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851949"></a>

## OCIO_NAMESPACE::GpuShaderDesc::getUniform

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3768 · prototype

```
const char * OCIO_NAMESPACE::GpuShaderDesc::getUniform(unsigned index,UniformData & data) const
```

Явное объявление · строки 3768–3768

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851950"></a>

## OCIO_NAMESPACE::GpuShaderDesc::getUniformBufferSize

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3778 · prototype

```
std::size_t OCIO_NAMESPACE::GpuShaderDesc::getUniformBufferSize() const
```

Явное объявление · строки 3778–3778

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851951"></a>

## OCIO_NAMESPACE::GpuShaderDesc::getNumTextures

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3786 · prototype

```
unsigned OCIO_NAMESPACE::GpuShaderDesc::getNumTextures() const
```

Явное объявление · строки 3786–3786

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851952"></a>

## OCIO_NAMESPACE::GpuShaderDesc::getTexture

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3787 · prototype

```
void OCIO_NAMESPACE::GpuShaderDesc::getTexture(unsigned index,const char * & textureName,const char * & samplerName,unsigned & width,unsigned & height,TextureType & channel,TextureDimensions & dimensions,Interpolation & interpolation) const
```

Явное объявление · строки 3787–3787

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851953"></a>

## OCIO_NAMESPACE::GpuShaderDesc::getTextureValues

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3795 · prototype

```
void OCIO_NAMESPACE::GpuShaderDesc::getTextureValues(unsigned index,const float * & values) const
```

Явное объявление · строки 3795–3795

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851954"></a>

## OCIO_NAMESPACE::GpuShaderDesc::getTextureShaderBindingIndex

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3797 · prototype

```
unsigned OCIO_NAMESPACE::GpuShaderDesc::getTextureShaderBindingIndex(unsigned index) const
```

Явное объявление · строки 3797–3797

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851955"></a>

## OCIO_NAMESPACE::GpuShaderDesc::getNum3DTextures

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3805 · prototype

```
unsigned OCIO_NAMESPACE::GpuShaderDesc::getNum3DTextures() const
```

Явное объявление · строки 3805–3805

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851956"></a>

## OCIO_NAMESPACE::GpuShaderDesc::get3DTexture

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3806 · prototype

```
void OCIO_NAMESPACE::GpuShaderDesc::get3DTexture(unsigned index,const char * & textureName,const char * & samplerName,unsigned & edgelen,Interpolation & interpolation) const
```

Явное объявление · строки 3806–3806

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851957"></a>

## OCIO_NAMESPACE::GpuShaderDesc::get3DTextureValues

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3811 · prototype

```
void OCIO_NAMESPACE::GpuShaderDesc::get3DTextureValues(unsigned index,const float * & values) const
```

Явное объявление · строки 3811–3811

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851958"></a>

## OCIO_NAMESPACE::GpuShaderDesc::get3DTextureShaderBindingIndex

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3813 · prototype

```
unsigned OCIO_NAMESPACE::GpuShaderDesc::get3DTextureShaderBindingIndex(unsigned index) const
```

Явное объявление · строки 3813–3813

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1851959"></a>

## OCIO_NAMESPACE::GpuShaderDesc::getShaderText

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3816 · prototype

```
const char * OCIO_NAMESPACE::GpuShaderDesc::getShaderText() const
```

Комментарий исходника

```
Get the complete OCIO shader program.
```

<a id="sym-1851960"></a>

## OCIO_NAMESPACE::GpuShaderDesc::GpuShaderDesc

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3818 · prototype

```
OCIO_NAMESPACE::GpuShaderDesc::GpuShaderDesc(const GpuShaderDesc &)
```

Явное объявление · строки 3818–3818

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1851961"></a>

## OCIO_NAMESPACE::GpuShaderDesc::operator =

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3819 · prototype

```
GpuShaderDesc & OCIO_NAMESPACE::GpuShaderDesc::operator =(const GpuShaderDesc &)
```

Явное объявление · строки 3819–3819

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1851962"></a>

## OCIO_NAMESPACE::GpuShaderDesc::~GpuShaderDesc

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3821 · prototype

```
OCIO_NAMESPACE::GpuShaderDesc::~GpuShaderDesc()
```

Комментарий исходника

```
Do not use (needed only for pybind11).
```

<a id="sym-1851963"></a>

## OCIO_NAMESPACE::GpuShaderDesc::GpuShaderDesc

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3824 · prototype

```
OCIO_NAMESPACE::GpuShaderDesc::GpuShaderDesc()
```

Вхождение вызова · строки 3824–3824

```
3824 В теле другой функции вызывается GpuShaderDesc(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1851964"></a>

## OCIO_NAMESPACE::Context::Create

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3868 · prototype

```
ContextRcPtr OCIO_NAMESPACE::Context::Create()
```

Реализация для этой записи пока не установлена.

<a id="sym-1851965"></a>

## OCIO_NAMESPACE::Context::createEditableCopy

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3870 · prototype

```
ContextRcPtr OCIO_NAMESPACE::Context::createEditableCopy() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851966"></a>

## OCIO_NAMESPACE::Context::getCacheID

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3872 · prototype

```
const char * OCIO_NAMESPACE::Context::getCacheID() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851967"></a>

## OCIO_NAMESPACE::Context::setSearchPath

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3874 · prototype

```
void OCIO_NAMESPACE::Context::setSearchPath(const char * path)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851968"></a>

## OCIO_NAMESPACE::Context::getSearchPath

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3875 · prototype

```
const char * OCIO_NAMESPACE::Context::getSearchPath() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851969"></a>

## OCIO_NAMESPACE::Context::getNumSearchPaths

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3877 · prototype

```
int OCIO_NAMESPACE::Context::getNumSearchPaths() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851970"></a>

## OCIO_NAMESPACE::Context::getSearchPath

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3878 · prototype

```
const char * OCIO_NAMESPACE::Context::getSearchPath(int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851971"></a>

## OCIO_NAMESPACE::Context::clearSearchPaths

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3879 · prototype

```
void OCIO_NAMESPACE::Context::clearSearchPaths()
```

Реализация для этой записи пока не установлена.

<a id="sym-1851972"></a>

## OCIO_NAMESPACE::Context::addSearchPath

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3880 · prototype

```
void OCIO_NAMESPACE::Context::addSearchPath(const char * path)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851973"></a>

## OCIO_NAMESPACE::Context::setWorkingDir

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3881 · prototype

```
void OCIO_NAMESPACE::Context::setWorkingDir(const char * dirname)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851974"></a>

## OCIO_NAMESPACE::Context::getWorkingDir

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3882 · prototype

```
const char * OCIO_NAMESPACE::Context::getWorkingDir() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851975"></a>

## OCIO_NAMESPACE::Context::setStringVar

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3887 · prototype

```
void OCIO_NAMESPACE::Context::setStringVar(const char * name,const char * value)
```

Комментарий исходника

```
Add (or update) a context variable. But it removes it if the value argument is null.
Note that a Context StringVar is the same thing as a Config EnvironmentVar and these
are both often referred to as a "context var".
```

<a id="sym-1851976"></a>

## OCIO_NAMESPACE::Context::getStringVar

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3890 · prototype

```
const char * OCIO_NAMESPACE::Context::getStringVar(const char * name) const
```

Комментарий исходника

```
Get the context variable value. It returns an empty string if the context
variable is null or does not exist.
```

<a id="sym-1851977"></a>

## OCIO_NAMESPACE::Context::getNumStringVars

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3892 · prototype

```
int OCIO_NAMESPACE::Context::getNumStringVars() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851978"></a>

## OCIO_NAMESPACE::Context::getStringVarNameByIndex

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3893 · prototype

```
const char * OCIO_NAMESPACE::Context::getStringVarNameByIndex(int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851979"></a>

## OCIO_NAMESPACE::Context::getStringVarByIndex

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3895 · prototype

```
const char * OCIO_NAMESPACE::Context::getStringVarByIndex(int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851980"></a>

## OCIO_NAMESPACE::Context::clearStringVars

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3897 · prototype

```
void OCIO_NAMESPACE::Context::clearStringVars()
```

Реализация для этой записи пока не установлена.

<a id="sym-1851981"></a>

## OCIO_NAMESPACE::Context::addStringVars

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3900 · prototype

```
void OCIO_NAMESPACE::Context::addStringVars(const ConstContextRcPtr & ctx)
```

Комментарий исходника

```
Add to the instance all the context variables from ctx.
```

<a id="sym-1851982"></a>

## OCIO_NAMESPACE::Context::setEnvironmentMode

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3903 · prototype

```
void OCIO_NAMESPACE::Context::setEnvironmentMode(EnvironmentMode mode)
```

Комментарий исходника

```
See \ref Config::setEnvironmentMode.
```

<a id="sym-1851983"></a>

## OCIO_NAMESPACE::Context::getEnvironmentMode

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3904 · prototype

```
EnvironmentMode OCIO_NAMESPACE::Context::getEnvironmentMode() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851984"></a>

## OCIO_NAMESPACE::Context::loadEnvironment

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3907 · prototype

```
void OCIO_NAMESPACE::Context::loadEnvironment()
```

Комментарий исходника

```
Seed string vars with the current environment, based on the EnvironmentMode setting.
```

<a id="sym-1851985"></a>

## OCIO_NAMESPACE::Context::resolveStringVar

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3912 · prototype

```
const char * OCIO_NAMESPACE::Context::resolveStringVar(const char * string) const
```

Комментарий исходника

```
Resolve all the context variables from the string. It could be color space
names or file names. Note that it recursively applies the context variable resolution.
Returns the string unchanged if it does not contain any context variable.
```

<a id="sym-1851986"></a>

## OCIO_NAMESPACE::Context::resolveStringVar

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3915 · prototype

```
const char * OCIO_NAMESPACE::Context::resolveStringVar(const char * string,ContextRcPtr & usedContextVars) const
```

Комментарий исходника

```
Resolve all the context variables from the string and return all the context
variables used to resolve the string (empty if no context variables were used).
```

<a id="sym-1851987"></a>

## OCIO_NAMESPACE::Context::resolveFileLocation

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3927 · prototype

```
const char * OCIO_NAMESPACE::Context::resolveFileLocation(const char * filename) const
```

Комментарий исходника

```
Build the resolved and expanded filepath using the search_path when needed,
and check if the filepath exists. If it cannot be resolved or found, an exception will be
thrown. The method argument is directly from the config file so it can be an absolute or
relative file path or a file name.

\note The filepath existence check could add a performance hit.

\note The context variable resolution is performed using :cpp:func:`resolveStringVar`.
```

<a id="sym-1851988"></a>

## OCIO_NAMESPACE::Context::resolveFileLocation

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3930 · prototype

```
const char * OCIO_NAMESPACE::Context::resolveFileLocation(const char * filename,ContextRcPtr & usedContextVars) const
```

Комментарий исходника

```
Build the resolved and expanded filepath and return all the context variables
used to resolve the filename (empty if no context variables were used).
```

<a id="sym-1851989"></a>

## OCIO_NAMESPACE::Context::setConfigIOProxy

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3934 · prototype

```
void OCIO_NAMESPACE::Context::setConfigIOProxy(ConfigIOProxyRcPtr ciop)
```

Комментарий исходника

```
Set the ConfigIOProxy object used to provision the config and LUTs from somewhere other
than the file system.
```

<a id="sym-1851990"></a>

## OCIO_NAMESPACE::Context::getConfigIOProxy

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3935 · prototype

```
ConfigIOProxyRcPtr OCIO_NAMESPACE::Context::getConfigIOProxy() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1851991"></a>

## OCIO_NAMESPACE::Context::Context

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3937 · prototype

```
OCIO_NAMESPACE::Context::Context(const Context &)
```

Явное объявление · строки 3937–3937

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1851992"></a>

## OCIO_NAMESPACE::Context::operator =

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3938 · prototype

```
Context & OCIO_NAMESPACE::Context::operator =(const Context &)
```

Явное объявление · строки 3938–3938

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1851993"></a>

## OCIO_NAMESPACE::Context::~Context

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3940 · prototype

```
OCIO_NAMESPACE::Context::~Context()
```

Комментарий исходника

```
Do not use (needed only for pybind11).
```

<a id="sym-1851994"></a>

## OCIO_NAMESPACE::Context::Context

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3943 · prototype

```
OCIO_NAMESPACE::Context::Context()
```

Вхождение вызова · строки 3943–3943

```
3943 В теле другой функции вызывается Context(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1851995"></a>

## OCIO_NAMESPACE::Context::deleter

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3945 · prototype

```
void OCIO_NAMESPACE::Context::deleter(Context * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851996"></a>

## OCIO_NAMESPACE::Context::getImpl

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3949 · function

```
Impl * OCIO_NAMESPACE::Context::getImpl()
```

AST · строки 3949–3949

```
3949 Возвращает m_impl
```

<a id="sym-1851997"></a>

## OCIO_NAMESPACE::Context::getImpl

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3950 · function

```
const Impl * OCIO_NAMESPACE::Context::getImpl() const
```

AST · строки 3950–3950

```
3950 Возвращает m_impl
```

<a id="sym-1851998"></a>

## OCIO_NAMESPACE::operator <<

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3953 · prototype

```
OCIOEXPORT std::ostream & OCIO_NAMESPACE::operator <<(std::ostream &,const Context &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1851999"></a>

## OCIO_NAMESPACE::BuiltinTransformRegistry::BuiltinTransformRegistry

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3966 · prototype

```
OCIO_NAMESPACE::BuiltinTransformRegistry::BuiltinTransformRegistry(const BuiltinTransformRegistry &)
```

Явное объявление · строки 3966–3966

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1852000"></a>

## OCIO_NAMESPACE::BuiltinTransformRegistry::operator =

Source/ThirdParty/OpenColorIO/Deploy/OpenColorIO/include/OpenColorIO/OpenColorIO.h, строка 3967 · prototype

```
BuiltinTransformRegistry & OCIO_NAMESPACE::BuiltinTransformRegistry::operator =(const BuiltinTransformRegistry &)
```

Явное объявление · строки 3967–3967

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

