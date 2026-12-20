# Записи 1818001–1819000

[По модулям](README.md) · [Предыдущий том](symbols-1818.md) · [Следующий том](symbols-1820.md)

<a id="sym-1818001"></a>

## FI_ENUM

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 468 · function

```
FI_ENUM(FREE_IMAGE_DITHER)
```

Текст тела в диапазоне Ctags · строки 468–476

```
469 Строка реализации — FID_FS			= 0,	//! Floyd & Steinberg error diffusion
470 Строка реализации — FID_BAYER4x4	= 1,	//! Bayer ordered dispersed dot dithering (order 2 dithering matrix)
471 Строка реализации — FID_BAYER8x8	= 2,	//! Bayer ordered dispersed dot dithering (order 3 dithering matrix)
472 Строка реализации — FID_CLUSTER6x6	= 3,	//! Ordered clustered dot dithering (order 3 - 6x6 matrix)
473 Строка реализации — FID_CLUSTER8x8	= 4,	//! Ordered clustered dot dithering (order 4 - 8x8 matrix)
474 Строка реализации — FID_CLUSTER16x16= 5,	//! Ordered clustered dot dithering (order 8 - 16x16 matrix)
475 Строка реализации — FID_BAYER16x16	= 6		//! Bayer ordered dispersed dot dithering (order 4 dithering matrix)
```

<a id="sym-1818002"></a>

## FI_ENUM

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 481 · function

```
FI_ENUM(FREE_IMAGE_JPEG_OPERATION)
```

Текст тела в диапазоне Ctags · строки 481–490

```
482 Строка реализации — FIJPEG_OP_NONE			= 0,	//! no transformation
483 Строка реализации — FIJPEG_OP_FLIP_H		= 1,	//! horizontal flip
484 Строка реализации — FIJPEG_OP_FLIP_V		= 2,	//! vertical flip
485 Строка реализации — FIJPEG_OP_TRANSPOSE		= 3,	//! transpose across UL-to-LR axis
486 Строка реализации — FIJPEG_OP_TRANSVERSE	= 4,	//! transpose across UR-to-LL axis
487 Строка реализации — FIJPEG_OP_ROTATE_90		= 5,	//! 90-degree clockwise rotation
488 Строка реализации — FIJPEG_OP_ROTATE_180	= 6,	//! 180-degree rotation
489 Строка реализации — FIJPEG_OP_ROTATE_270	= 7		//! 270-degree clockwise (or 90 ccw)
```

<a id="sym-1818003"></a>

## FI_ENUM

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 495 · function

```
FI_ENUM(FREE_IMAGE_TMO)
```

Текст тела в диапазоне Ctags · строки 495–499

```
496 Строка реализации — FITMO_DRAGO03	 = 0,	//! Adaptive logarithmic mapping (F. Drago, 2003)
497 Строка реализации — FITMO_REINHARD05 = 1,	//! Dynamic range reduction inspired by photoreceptor physiology (E. Reinhard, 2005)
498 Строка реализации — FITMO_FATTAL02	 = 2	//! Gradient domain high dynamic range compression (R. Fattal, 2002)
```

<a id="sym-1818004"></a>

## FI_ENUM

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 504 · function

```
FI_ENUM(FREE_IMAGE_FILTER)
```

Текст тела в диапазоне Ctags · строки 504–511

```
505 Строка реализации — FILTER_BOX		  = 0,	//! Box, pulse, Fourier window, 1st order (constant) b-spline
506 Строка реализации — FILTER_BICUBIC	  = 1,	//! Mitchell & Netravali's two-param cubic filter
507 Строка реализации — FILTER_BILINEAR   = 2,	//! Bilinear filter
508 Строка реализации — FILTER_BSPLINE	  = 3,	//! 4th order (cubic) b-spline
509 Строка реализации — FILTER_CATMULLROM = 4,	//! Catmull-Rom spline, Overhauser spline
510 Строка реализации — FILTER_LANCZOS3	  = 5	//! Lanczos3 filter
```

<a id="sym-1818005"></a>

## FI_ENUM

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 516 · function

```
FI_ENUM(FREE_IMAGE_COLOR_CHANNEL)
```

Текст тела в диапазоне Ctags · строки 516–527

```
517 Строка реализации — FICC_RGB	= 0,	//! Use red, green and blue channels
518 Строка реализации — FICC_RED	= 1,	//! Use red channel
519 Строка реализации — FICC_GREEN	= 2,	//! Use green channel
520 Строка реализации — FICC_BLUE	= 3,	//! Use blue channel
521 Строка реализации — FICC_ALPHA	= 4,	//! Use alpha channel
522 Строка реализации — FICC_BLACK	= 5,	//! Use black channel
523 Строка реализации — FICC_REAL	= 6,	//! Complex images: use real part
524 Строка реализации — FICC_IMAG	= 7,	//! Complex images: use imaginary part
525 Строка реализации — FICC_MAG	= 8,	//! Complex images: use magnitude
526 Строка реализации — FICC_PHASE	= 9		//! Complex images: use phase
```

<a id="sym-1818006"></a>

## FI_ENUM

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 536 · function

```
FI_ENUM(FREE_IMAGE_MDTYPE)
```

Текст тела в диапазоне Ctags · строки 536–555

```
537 Строка реализации — FIDT_NOTYPE		= 0,	//! placeholder
538 Строка реализации — FIDT_BYTE		= 1,	//! 8-bit unsigned integer
539 Строка реализации — FIDT_ASCII		= 2,	//! 8-bit bytes w/ last byte null
540 Строка реализации — FIDT_SHORT		= 3,	//! 16-bit unsigned integer
541 Строка реализации — FIDT_LONG		= 4,	//! 32-bit unsigned integer
542 Строка реализации — FIDT_RATIONAL	= 5,	//! 64-bit unsigned fraction
543 Строка реализации — FIDT_SBYTE		= 6,	//! 8-bit signed integer
544 Строка реализации — FIDT_UNDEFINED	= 7,	//! 8-bit untyped data
545 Строка реализации — FIDT_SSHORT		= 8,	//! 16-bit signed integer
546 Строка реализации — FIDT_SLONG		= 9,	//! 32-bit signed integer
547 Строка реализации — FIDT_SRATIONAL	= 10,	//! 64-bit signed fraction
548 Строка реализации — FIDT_FLOAT		= 11,	//! 32-bit IEEE floating point
549 Строка реализации — FIDT_DOUBLE		= 12,	//! 64-bit IEEE floating point
550 Строка реализации — FIDT_IFD		= 13,	//! 32-bit unsigned integer (offset)
551 Строка реализации — FIDT_PALETTE	= 14,	//! 32-bit RGBQUAD
552 Строка реализации — FIDT_LONG8		= 16,	//! 64-bit unsigned integer
553 Строка реализации — FIDT_SLONG8		= 17,	//! 64-bit signed integer
554 Строка реализации — FIDT_IFD8		= 18	//! 64-bit unsigned integer (offset)
```

<a id="sym-1818007"></a>

## FI_ENUM

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 560 · function

```
FI_ENUM(FREE_IMAGE_MDMODEL)
```

Текст тела в диапазоне Ctags · строки 560–574

```
561 Строка реализации — FIMD_NODATA			= -1,
562 Строка реализации — FIMD_COMMENTS		= 0,	//! single comment or keywords
563 Строка реализации — FIMD_EXIF_MAIN		= 1,	//! Exif-TIFF metadata
564 Строка реализации — FIMD_EXIF_EXIF		= 2,	//! Exif-specific metadata
565 Строка реализации — FIMD_EXIF_GPS		= 3,	//! Exif GPS metadata
566 Строка реализации — FIMD_EXIF_MAKERNOTE = 4,	//! Exif maker note metadata
567 Строка реализации — FIMD_EXIF_INTEROP	= 5,	//! Exif interoperability metadata
568 Строка реализации — FIMD_IPTC			= 6,	//! IPTC/NAA metadata
569 Строка реализации — FIMD_XMP			= 7,	//! Abobe XMP metadata
570 Строка реализации — FIMD_GEOTIFF		= 8,	//! GeoTIFF metadata
571 Строка реализации — FIMD_ANIMATION		= 9,	//! Animation metadata
572 Строка реализации — FIMD_CUSTOM			= 10,	//! Used to attach other metadata types to a dib
573 Строка реализации — FIMD_EXIF_RAW		= 11	//! Exif metadata as a raw buffer
```

<a id="sym-1818008"></a>

## FI_STRUCT

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 579 · function

```
FI_STRUCT(FIMETADATA)
```

AST · строки 579–579

```
579 Объявляет — void *data;
```

<a id="sym-1818009"></a>

## FI_STRUCT

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 584 · function

```
FI_STRUCT(FITAG)
```

AST · строки 584–584

```
584 Объявляет — void *data;
```

<a id="sym-1818010"></a>

## FI_STRUCT

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 603 · function

```
FI_STRUCT(FreeImageIO)
```

AST · строки 603–608

```
604 Объявляет — FI_ReadProc read_proc;
605 Объявляет — FI_WriteProc write_proc;
606 Объявляет — FI_SeekProc seek_proc;
607 Объявляет — FI_TellProc tell_proc;
```

<a id="sym-1818011"></a>

## FI_STRUCT

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 619 · function

```
FI_STRUCT(FIMEMORY)
```

AST · строки 619–619

```
619 Объявляет — void *data;
```

<a id="sym-1818012"></a>

## FI_STRUCT

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 645 · function

```
FI_STRUCT(Plugin)
```

AST · строки 645–662

```
646 Объявляет — FI_FormatProc format_proc;
647 Объявляет — FI_DescriptionProc description_proc;
648 Объявляет — FI_ExtensionListProc extension_proc;
649 Объявляет — FI_RegExprProc regexpr_proc;
650 Объявляет — FI_OpenProc open_proc;
651 Объявляет — FI_CloseProc close_proc;
652 Объявляет — FI_PageCountProc pagecount_proc;
653 Объявляет — FI_PageCapabilityProc pagecapability_proc;
654 Объявляет — FI_LoadProc load_proc;
655 Объявляет — FI_SaveProc save_proc;
656 Объявляет — FI_ValidateProc validate_proc;
657 Объявляет — FI_MimeProc mime_proc;
658 Объявляет — FI_SupportsExportBPPProc supports_export_bpp_proc;
659 Объявляет — FI_SupportsExportTypeProc supports_export_type_proc;
660 Объявляет — FI_SupportsICCProfilesProc supports_icc_profiles_proc;
661 Объявляет — FI_SupportsNoPixelsProc supports_no_pixels_proc;
```

<a id="sym-1818013"></a>

## FreeImage_Initialise

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 792 · prototype

```
DLL_API void DLL_CALLCONV FreeImage_Initialise(BOOL load_local_plugins_only FI_DEFAULT (FALSE))
```

Реализация для этой записи пока не установлена.

<a id="sym-1818014"></a>

## FreeImage_DeInitialise

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 793 · prototype

```
DLL_API void DLL_CALLCONV FreeImage_DeInitialise(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818015"></a>

## FreeImage_GetVersion

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 797 · prototype

```
DLL_API const char * DLL_CALLCONV FreeImage_GetVersion(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818016"></a>

## FreeImage_GetCopyrightMessage

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 798 · prototype

```
DLL_API const char * DLL_CALLCONV FreeImage_GetCopyrightMessage(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818017"></a>

## FreeImage_SetOutputMessageStdCall

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 805 · prototype

```
DLL_API void DLL_CALLCONV FreeImage_SetOutputMessageStdCall(FreeImage_OutputMessageFunctionStdCall omf)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818018"></a>

## FreeImage_SetOutputMessage

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 806 · prototype

```
DLL_API void DLL_CALLCONV FreeImage_SetOutputMessage(FreeImage_OutputMessageFunction omf)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818019"></a>

## FreeImage_OutputMessageProc

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 807 · prototype

```
DLL_API void DLL_CALLCONV FreeImage_OutputMessageProc(int fif,const char * fmt,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818020"></a>

## FreeImage_Clone

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 813 · prototype

```
DLL_API FIBITMAP * DLL_CALLCONV FreeImage_Clone(FIBITMAP * dib)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818021"></a>

## FreeImage_Unload

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 814 · prototype

```
DLL_API void DLL_CALLCONV FreeImage_Unload(FIBITMAP * dib)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818022"></a>

## FreeImage_HasPixels

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 817 · prototype

```
DLL_API BOOL DLL_CALLCONV FreeImage_HasPixels(FIBITMAP * dib)
```

Комментарий исходника

```
Header loading routines
```

<a id="sym-1818023"></a>

## FreeImage_CloseMemory

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 831 · prototype

```
DLL_API void DLL_CALLCONV FreeImage_CloseMemory(FIMEMORY * stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818024"></a>

## FreeImage_TellMemory

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 834 · prototype

```
DLL_API long DLL_CALLCONV FreeImage_TellMemory(FIMEMORY * stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818025"></a>

## FreeImage_SeekMemory

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 835 · prototype

```
DLL_API BOOL DLL_CALLCONV FreeImage_SeekMemory(FIMEMORY * stream,long offset,int origin)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818026"></a>

## FreeImage_AcquireMemory

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 836 · prototype

```
DLL_API BOOL DLL_CALLCONV FreeImage_AcquireMemory(FIMEMORY * stream,BYTE ** data,DWORD * size_in_bytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818027"></a>

## FreeImage_ReadMemory

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 837 · prototype

```
DLL_API unsigned DLL_CALLCONV FreeImage_ReadMemory(void * buffer,unsigned size,unsigned count,FIMEMORY * stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818028"></a>

## FreeImage_WriteMemory

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 838 · prototype

```
DLL_API unsigned DLL_CALLCONV FreeImage_WriteMemory(const void * buffer,unsigned size,unsigned count,FIMEMORY * stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818029"></a>

## FreeImage_SaveMultiBitmapToMemory

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 841 · prototype

```
DLL_API BOOL DLL_CALLCONV FreeImage_SaveMultiBitmapToMemory(FREE_IMAGE_FORMAT fif,FIMULTIBITMAP * bitmap,FIMEMORY * stream,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818030"></a>

## FreeImage_GetFIFCount

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 847 · prototype

```
DLL_API int DLL_CALLCONV FreeImage_GetFIFCount(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818031"></a>

## FreeImage_SetPluginEnabled

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 848 · prototype

```
DLL_API int DLL_CALLCONV FreeImage_SetPluginEnabled(FREE_IMAGE_FORMAT fif,BOOL enable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818032"></a>

## FreeImage_IsPluginEnabled

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 849 · prototype

```
DLL_API int DLL_CALLCONV FreeImage_IsPluginEnabled(FREE_IMAGE_FORMAT fif)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818033"></a>

## FreeImage_GetFIFFromFormat

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 850 · prototype

```
DLL_API FREE_IMAGE_FORMAT DLL_CALLCONV FreeImage_GetFIFFromFormat(const char * format)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818034"></a>

## FreeImage_GetFIFFromMime

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 851 · prototype

```
DLL_API FREE_IMAGE_FORMAT DLL_CALLCONV FreeImage_GetFIFFromMime(const char * mime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818035"></a>

## FreeImage_GetFormatFromFIF

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 852 · prototype

```
DLL_API const char * DLL_CALLCONV FreeImage_GetFormatFromFIF(FREE_IMAGE_FORMAT fif)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818036"></a>

## FreeImage_GetFIFExtensionList

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 853 · prototype

```
DLL_API const char * DLL_CALLCONV FreeImage_GetFIFExtensionList(FREE_IMAGE_FORMAT fif)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818037"></a>

## FreeImage_GetFIFDescription

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 854 · prototype

```
DLL_API const char * DLL_CALLCONV FreeImage_GetFIFDescription(FREE_IMAGE_FORMAT fif)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818038"></a>

## FreeImage_GetFIFRegExpr

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 855 · prototype

```
DLL_API const char * DLL_CALLCONV FreeImage_GetFIFRegExpr(FREE_IMAGE_FORMAT fif)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818039"></a>

## FreeImage_GetFIFMimeType

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 856 · prototype

```
DLL_API const char * DLL_CALLCONV FreeImage_GetFIFMimeType(FREE_IMAGE_FORMAT fif)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818040"></a>

## FreeImage_GetFIFFromFilename

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 857 · prototype

```
DLL_API FREE_IMAGE_FORMAT DLL_CALLCONV FreeImage_GetFIFFromFilename(const char * filename)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818041"></a>

## FreeImage_GetFIFFromFilenameU

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 858 · prototype

```
DLL_API FREE_IMAGE_FORMAT DLL_CALLCONV FreeImage_GetFIFFromFilenameU(const wchar_t * filename)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818042"></a>

## FreeImage_FIFSupportsReading

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 859 · prototype

```
DLL_API BOOL DLL_CALLCONV FreeImage_FIFSupportsReading(FREE_IMAGE_FORMAT fif)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818043"></a>

## FreeImage_FIFSupportsWriting

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 860 · prototype

```
DLL_API BOOL DLL_CALLCONV FreeImage_FIFSupportsWriting(FREE_IMAGE_FORMAT fif)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818044"></a>

## FreeImage_FIFSupportsExportBPP

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 861 · prototype

```
DLL_API BOOL DLL_CALLCONV FreeImage_FIFSupportsExportBPP(FREE_IMAGE_FORMAT fif,int bpp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818045"></a>

## FreeImage_FIFSupportsExportType

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 862 · prototype

```
DLL_API BOOL DLL_CALLCONV FreeImage_FIFSupportsExportType(FREE_IMAGE_FORMAT fif,FREE_IMAGE_TYPE type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818046"></a>

## FreeImage_FIFSupportsICCProfiles

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 863 · prototype

```
DLL_API BOOL DLL_CALLCONV FreeImage_FIFSupportsICCProfiles(FREE_IMAGE_FORMAT fif)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818047"></a>

## FreeImage_FIFSupportsNoPixels

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 864 · prototype

```
DLL_API BOOL DLL_CALLCONV FreeImage_FIFSupportsNoPixels(FREE_IMAGE_FORMAT fif)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818048"></a>

## FreeImage_GetPageCount

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 872 · prototype

```
DLL_API int DLL_CALLCONV FreeImage_GetPageCount(FIMULTIBITMAP * bitmap)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818049"></a>

## FreeImage_AppendPage

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 873 · prototype

```
DLL_API void DLL_CALLCONV FreeImage_AppendPage(FIMULTIBITMAP * bitmap,FIBITMAP * data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818050"></a>

## FreeImage_InsertPage

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 874 · prototype

```
DLL_API void DLL_CALLCONV FreeImage_InsertPage(FIMULTIBITMAP * bitmap,int page,FIBITMAP * data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818051"></a>

## FreeImage_DeletePage

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 875 · prototype

```
DLL_API void DLL_CALLCONV FreeImage_DeletePage(FIMULTIBITMAP * bitmap,int page)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818052"></a>

## FreeImage_LockPage

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 876 · prototype

```
DLL_API FIBITMAP * DLL_CALLCONV FreeImage_LockPage(FIMULTIBITMAP * bitmap,int page)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818053"></a>

## FreeImage_UnlockPage

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 877 · prototype

```
DLL_API void DLL_CALLCONV FreeImage_UnlockPage(FIMULTIBITMAP * bitmap,FIBITMAP * data,BOOL changed)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818054"></a>

## FreeImage_MovePage

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 878 · prototype

```
DLL_API BOOL DLL_CALLCONV FreeImage_MovePage(FIMULTIBITMAP * bitmap,int target,int source)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818055"></a>

## FreeImage_GetLockedPageNumbers

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 879 · prototype

```
DLL_API BOOL DLL_CALLCONV FreeImage_GetLockedPageNumbers(FIMULTIBITMAP * bitmap,int * pages,int * count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818056"></a>

## FreeImage_Validate

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 888 · prototype

```
DLL_API BOOL DLL_CALLCONV FreeImage_Validate(FREE_IMAGE_FORMAT fif,const char * filename)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818057"></a>

## FreeImage_ValidateU

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 889 · prototype

```
DLL_API BOOL DLL_CALLCONV FreeImage_ValidateU(FREE_IMAGE_FORMAT fif,const wchar_t * filename)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818058"></a>

## FreeImage_ValidateFromHandle

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 890 · prototype

```
DLL_API BOOL DLL_CALLCONV FreeImage_ValidateFromHandle(FREE_IMAGE_FORMAT fif,FreeImageIO * io,fi_handle handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818059"></a>

## FreeImage_ValidateFromMemory

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 891 · prototype

```
DLL_API BOOL DLL_CALLCONV FreeImage_ValidateFromMemory(FREE_IMAGE_FORMAT fif,FIMEMORY * stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818060"></a>

## FreeImage_GetImageType

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 896 · prototype

```
DLL_API FREE_IMAGE_TYPE DLL_CALLCONV FreeImage_GetImageType(FIBITMAP * dib)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818061"></a>

## FreeImage_IsLittleEndian

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 900 · prototype

```
DLL_API BOOL DLL_CALLCONV FreeImage_IsLittleEndian(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818062"></a>

## FreeImage_LookupX11Color

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 901 · prototype

```
DLL_API BOOL DLL_CALLCONV FreeImage_LookupX11Color(const char * szColor,BYTE * nRed,BYTE * nGreen,BYTE * nBlue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818063"></a>

## FreeImage_LookupSVGColor

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 902 · prototype

```
DLL_API BOOL DLL_CALLCONV FreeImage_LookupSVGColor(const char * szColor,BYTE * nRed,BYTE * nGreen,BYTE * nBlue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818064"></a>

## FreeImage_GetBits

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 906 · prototype

```
DLL_API BYTE * DLL_CALLCONV FreeImage_GetBits(FIBITMAP * dib)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818065"></a>

## FreeImage_GetScanLine

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 907 · prototype

```
DLL_API BYTE * DLL_CALLCONV FreeImage_GetScanLine(FIBITMAP * dib,int scanline)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818066"></a>

## FreeImage_GetPixelIndex

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 909 · prototype

```
DLL_API BOOL DLL_CALLCONV FreeImage_GetPixelIndex(FIBITMAP * dib,unsigned x,unsigned y,BYTE * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818067"></a>

## FreeImage_GetPixelColor

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 910 · prototype

```
DLL_API BOOL DLL_CALLCONV FreeImage_GetPixelColor(FIBITMAP * dib,unsigned x,unsigned y,RGBQUAD * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818068"></a>

## FreeImage_SetPixelIndex

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 911 · prototype

```
DLL_API BOOL DLL_CALLCONV FreeImage_SetPixelIndex(FIBITMAP * dib,unsigned x,unsigned y,BYTE * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818069"></a>

## FreeImage_SetPixelColor

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 912 · prototype

```
DLL_API BOOL DLL_CALLCONV FreeImage_SetPixelColor(FIBITMAP * dib,unsigned x,unsigned y,RGBQUAD * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818070"></a>

## FreeImage_GetColorsUsed

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 916 · prototype

```
DLL_API unsigned DLL_CALLCONV FreeImage_GetColorsUsed(FIBITMAP * dib)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818071"></a>

## FreeImage_GetBPP

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 917 · prototype

```
DLL_API unsigned DLL_CALLCONV FreeImage_GetBPP(FIBITMAP * dib)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818072"></a>

## FreeImage_GetWidth

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 918 · prototype

```
DLL_API unsigned DLL_CALLCONV FreeImage_GetWidth(FIBITMAP * dib)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818073"></a>

## FreeImage_GetHeight

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 919 · prototype

```
DLL_API unsigned DLL_CALLCONV FreeImage_GetHeight(FIBITMAP * dib)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818074"></a>

## FreeImage_GetLine

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 920 · prototype

```
DLL_API unsigned DLL_CALLCONV FreeImage_GetLine(FIBITMAP * dib)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818075"></a>

## FreeImage_GetPitch

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 921 · prototype

```
DLL_API unsigned DLL_CALLCONV FreeImage_GetPitch(FIBITMAP * dib)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818076"></a>

## FreeImage_GetDIBSize

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 922 · prototype

```
DLL_API unsigned DLL_CALLCONV FreeImage_GetDIBSize(FIBITMAP * dib)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818077"></a>

## FreeImage_GetMemorySize

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 923 · prototype

```
DLL_API unsigned DLL_CALLCONV FreeImage_GetMemorySize(FIBITMAP * dib)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818078"></a>

## FreeImage_GetPalette

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 924 · prototype

```
DLL_API RGBQUAD * DLL_CALLCONV FreeImage_GetPalette(FIBITMAP * dib)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818079"></a>

## FreeImage_GetDotsPerMeterX

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 926 · prototype

```
DLL_API unsigned DLL_CALLCONV FreeImage_GetDotsPerMeterX(FIBITMAP * dib)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818080"></a>

## FreeImage_GetDotsPerMeterY

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 927 · prototype

```
DLL_API unsigned DLL_CALLCONV FreeImage_GetDotsPerMeterY(FIBITMAP * dib)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818081"></a>

## FreeImage_SetDotsPerMeterX

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 928 · prototype

```
DLL_API void DLL_CALLCONV FreeImage_SetDotsPerMeterX(FIBITMAP * dib,unsigned res)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818082"></a>

## FreeImage_SetDotsPerMeterY

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 929 · prototype

```
DLL_API void DLL_CALLCONV FreeImage_SetDotsPerMeterY(FIBITMAP * dib,unsigned res)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818083"></a>

## FreeImage_GetInfoHeader

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 931 · prototype

```
DLL_API BITMAPINFOHEADER * DLL_CALLCONV FreeImage_GetInfoHeader(FIBITMAP * dib)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818084"></a>

## FreeImage_GetInfo

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 932 · prototype

```
DLL_API BITMAPINFO * DLL_CALLCONV FreeImage_GetInfo(FIBITMAP * dib)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818085"></a>

## FreeImage_GetColorType

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 933 · prototype

```
DLL_API FREE_IMAGE_COLOR_TYPE DLL_CALLCONV FreeImage_GetColorType(FIBITMAP * dib)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818086"></a>

## FreeImage_GetRedMask

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 935 · prototype

```
DLL_API unsigned DLL_CALLCONV FreeImage_GetRedMask(FIBITMAP * dib)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818087"></a>

## FreeImage_GetGreenMask

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 936 · prototype

```
DLL_API unsigned DLL_CALLCONV FreeImage_GetGreenMask(FIBITMAP * dib)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818088"></a>

## FreeImage_GetBlueMask

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 937 · prototype

```
DLL_API unsigned DLL_CALLCONV FreeImage_GetBlueMask(FIBITMAP * dib)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818089"></a>

## FreeImage_GetTransparencyCount

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 939 · prototype

```
DLL_API unsigned DLL_CALLCONV FreeImage_GetTransparencyCount(FIBITMAP * dib)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818090"></a>

## FreeImage_GetTransparencyTable

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 940 · prototype

```
DLL_API BYTE * DLL_CALLCONV FreeImage_GetTransparencyTable(FIBITMAP * dib)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818091"></a>

## FreeImage_SetTransparent

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 941 · prototype

```
DLL_API void DLL_CALLCONV FreeImage_SetTransparent(FIBITMAP * dib,BOOL enabled)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818092"></a>

## FreeImage_SetTransparencyTable

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 942 · prototype

```
DLL_API void DLL_CALLCONV FreeImage_SetTransparencyTable(FIBITMAP * dib,BYTE * table,int count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818093"></a>

## FreeImage_IsTransparent

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 943 · prototype

```
DLL_API BOOL DLL_CALLCONV FreeImage_IsTransparent(FIBITMAP * dib)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818094"></a>

## FreeImage_SetTransparentIndex

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 944 · prototype

```
DLL_API void DLL_CALLCONV FreeImage_SetTransparentIndex(FIBITMAP * dib,int index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818095"></a>

## FreeImage_GetTransparentIndex

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 945 · prototype

```
DLL_API int DLL_CALLCONV FreeImage_GetTransparentIndex(FIBITMAP * dib)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818096"></a>

## FreeImage_HasBackgroundColor

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 947 · prototype

```
DLL_API BOOL DLL_CALLCONV FreeImage_HasBackgroundColor(FIBITMAP * dib)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818097"></a>

## FreeImage_GetBackgroundColor

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 948 · prototype

```
DLL_API BOOL DLL_CALLCONV FreeImage_GetBackgroundColor(FIBITMAP * dib,RGBQUAD * bkcolor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818098"></a>

## FreeImage_SetBackgroundColor

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 949 · prototype

```
DLL_API BOOL DLL_CALLCONV FreeImage_SetBackgroundColor(FIBITMAP * dib,RGBQUAD * bkcolor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818099"></a>

## FreeImage_GetThumbnail

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 951 · prototype

```
DLL_API FIBITMAP * DLL_CALLCONV FreeImage_GetThumbnail(FIBITMAP * dib)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818100"></a>

## FreeImage_SetThumbnail

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 952 · prototype

```
DLL_API BOOL DLL_CALLCONV FreeImage_SetThumbnail(FIBITMAP * dib,FIBITMAP * thumbnail)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818101"></a>

## FreeImage_GetICCProfile

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 956 · prototype

```
DLL_API FIICCPROFILE * DLL_CALLCONV FreeImage_GetICCProfile(FIBITMAP * dib)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818102"></a>

## FreeImage_CreateICCProfile

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 957 · prototype

```
DLL_API FIICCPROFILE * DLL_CALLCONV FreeImage_CreateICCProfile(FIBITMAP * dib,void * data,long size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818103"></a>

## FreeImage_DestroyICCProfile

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 958 · prototype

```
DLL_API void DLL_CALLCONV FreeImage_DestroyICCProfile(FIBITMAP * dib)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818104"></a>

## FreeImage_ConvertLine1To4

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 962 · prototype

```
DLL_API void DLL_CALLCONV FreeImage_ConvertLine1To4(BYTE * target,BYTE * source,int width_in_pixels)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818105"></a>

## FreeImage_ConvertLine8To4

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 963 · prototype

```
DLL_API void DLL_CALLCONV FreeImage_ConvertLine8To4(BYTE * target,BYTE * source,int width_in_pixels,RGBQUAD * palette)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818106"></a>

## FreeImage_ConvertLine16To4_555

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 964 · prototype

```
DLL_API void DLL_CALLCONV FreeImage_ConvertLine16To4_555(BYTE * target,BYTE * source,int width_in_pixels)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818107"></a>

## FreeImage_ConvertLine16To4_565

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 965 · prototype

```
DLL_API void DLL_CALLCONV FreeImage_ConvertLine16To4_565(BYTE * target,BYTE * source,int width_in_pixels)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818108"></a>

## FreeImage_ConvertLine24To4

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 966 · prototype

```
DLL_API void DLL_CALLCONV FreeImage_ConvertLine24To4(BYTE * target,BYTE * source,int width_in_pixels)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818109"></a>

## FreeImage_ConvertLine32To4

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 967 · prototype

```
DLL_API void DLL_CALLCONV FreeImage_ConvertLine32To4(BYTE * target,BYTE * source,int width_in_pixels)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818110"></a>

## FreeImage_ConvertLine1To8

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 968 · prototype

```
DLL_API void DLL_CALLCONV FreeImage_ConvertLine1To8(BYTE * target,BYTE * source,int width_in_pixels)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818111"></a>

## FreeImage_ConvertLine4To8

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 969 · prototype

```
DLL_API void DLL_CALLCONV FreeImage_ConvertLine4To8(BYTE * target,BYTE * source,int width_in_pixels)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818112"></a>

## FreeImage_ConvertLine16To8_555

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 970 · prototype

```
DLL_API void DLL_CALLCONV FreeImage_ConvertLine16To8_555(BYTE * target,BYTE * source,int width_in_pixels)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818113"></a>

## FreeImage_ConvertLine16To8_565

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 971 · prototype

```
DLL_API void DLL_CALLCONV FreeImage_ConvertLine16To8_565(BYTE * target,BYTE * source,int width_in_pixels)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818114"></a>

## FreeImage_ConvertLine24To8

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 972 · prototype

```
DLL_API void DLL_CALLCONV FreeImage_ConvertLine24To8(BYTE * target,BYTE * source,int width_in_pixels)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818115"></a>

## FreeImage_ConvertLine32To8

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 973 · prototype

```
DLL_API void DLL_CALLCONV FreeImage_ConvertLine32To8(BYTE * target,BYTE * source,int width_in_pixels)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818116"></a>

## FreeImage_ConvertLine1To16_555

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 974 · prototype

```
DLL_API void DLL_CALLCONV FreeImage_ConvertLine1To16_555(BYTE * target,BYTE * source,int width_in_pixels,RGBQUAD * palette)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818117"></a>

## FreeImage_ConvertLine4To16_555

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 975 · prototype

```
DLL_API void DLL_CALLCONV FreeImage_ConvertLine4To16_555(BYTE * target,BYTE * source,int width_in_pixels,RGBQUAD * palette)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818118"></a>

## FreeImage_ConvertLine8To16_555

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 976 · prototype

```
DLL_API void DLL_CALLCONV FreeImage_ConvertLine8To16_555(BYTE * target,BYTE * source,int width_in_pixels,RGBQUAD * palette)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818119"></a>

## FreeImage_ConvertLine16_565_To16_555

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 977 · prototype

```
DLL_API void DLL_CALLCONV FreeImage_ConvertLine16_565_To16_555(BYTE * target,BYTE * source,int width_in_pixels)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818120"></a>

## FreeImage_ConvertLine24To16_555

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 978 · prototype

```
DLL_API void DLL_CALLCONV FreeImage_ConvertLine24To16_555(BYTE * target,BYTE * source,int width_in_pixels)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818121"></a>

## FreeImage_ConvertLine32To16_555

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 979 · prototype

```
DLL_API void DLL_CALLCONV FreeImage_ConvertLine32To16_555(BYTE * target,BYTE * source,int width_in_pixels)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818122"></a>

## FreeImage_ConvertLine1To16_565

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 980 · prototype

```
DLL_API void DLL_CALLCONV FreeImage_ConvertLine1To16_565(BYTE * target,BYTE * source,int width_in_pixels,RGBQUAD * palette)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818123"></a>

## FreeImage_ConvertLine4To16_565

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 981 · prototype

```
DLL_API void DLL_CALLCONV FreeImage_ConvertLine4To16_565(BYTE * target,BYTE * source,int width_in_pixels,RGBQUAD * palette)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818124"></a>

## FreeImage_ConvertLine8To16_565

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 982 · prototype

```
DLL_API void DLL_CALLCONV FreeImage_ConvertLine8To16_565(BYTE * target,BYTE * source,int width_in_pixels,RGBQUAD * palette)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818125"></a>

## FreeImage_ConvertLine16_555_To16_565

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 983 · prototype

```
DLL_API void DLL_CALLCONV FreeImage_ConvertLine16_555_To16_565(BYTE * target,BYTE * source,int width_in_pixels)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818126"></a>

## FreeImage_ConvertLine24To16_565

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 984 · prototype

```
DLL_API void DLL_CALLCONV FreeImage_ConvertLine24To16_565(BYTE * target,BYTE * source,int width_in_pixels)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818127"></a>

## FreeImage_ConvertLine32To16_565

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 985 · prototype

```
DLL_API void DLL_CALLCONV FreeImage_ConvertLine32To16_565(BYTE * target,BYTE * source,int width_in_pixels)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818128"></a>

## FreeImage_ConvertLine1To24

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 986 · prototype

```
DLL_API void DLL_CALLCONV FreeImage_ConvertLine1To24(BYTE * target,BYTE * source,int width_in_pixels,RGBQUAD * palette)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818129"></a>

## FreeImage_ConvertLine4To24

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 987 · prototype

```
DLL_API void DLL_CALLCONV FreeImage_ConvertLine4To24(BYTE * target,BYTE * source,int width_in_pixels,RGBQUAD * palette)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818130"></a>

## FreeImage_ConvertLine8To24

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 988 · prototype

```
DLL_API void DLL_CALLCONV FreeImage_ConvertLine8To24(BYTE * target,BYTE * source,int width_in_pixels,RGBQUAD * palette)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818131"></a>

## FreeImage_ConvertLine16To24_555

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 989 · prototype

```
DLL_API void DLL_CALLCONV FreeImage_ConvertLine16To24_555(BYTE * target,BYTE * source,int width_in_pixels)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818132"></a>

## FreeImage_ConvertLine16To24_565

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 990 · prototype

```
DLL_API void DLL_CALLCONV FreeImage_ConvertLine16To24_565(BYTE * target,BYTE * source,int width_in_pixels)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818133"></a>

## FreeImage_ConvertLine32To24

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 991 · prototype

```
DLL_API void DLL_CALLCONV FreeImage_ConvertLine32To24(BYTE * target,BYTE * source,int width_in_pixels)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818134"></a>

## FreeImage_ConvertLine1To32

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 992 · prototype

```
DLL_API void DLL_CALLCONV FreeImage_ConvertLine1To32(BYTE * target,BYTE * source,int width_in_pixels,RGBQUAD * palette)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818135"></a>

## FreeImage_ConvertLine1To32MapTransparency

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 993 · prototype

```
DLL_API void DLL_CALLCONV FreeImage_ConvertLine1To32MapTransparency(BYTE * target,BYTE * source,int width_in_pixels,RGBQUAD * palette,BYTE * table,int transparent_pixels)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818136"></a>

## FreeImage_ConvertLine4To32

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 994 · prototype

```
DLL_API void DLL_CALLCONV FreeImage_ConvertLine4To32(BYTE * target,BYTE * source,int width_in_pixels,RGBQUAD * palette)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818137"></a>

## FreeImage_ConvertLine4To32MapTransparency

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 995 · prototype

```
DLL_API void DLL_CALLCONV FreeImage_ConvertLine4To32MapTransparency(BYTE * target,BYTE * source,int width_in_pixels,RGBQUAD * palette,BYTE * table,int transparent_pixels)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818138"></a>

## FreeImage_ConvertLine8To32

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 996 · prototype

```
DLL_API void DLL_CALLCONV FreeImage_ConvertLine8To32(BYTE * target,BYTE * source,int width_in_pixels,RGBQUAD * palette)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818139"></a>

## FreeImage_ConvertLine8To32MapTransparency

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 997 · prototype

```
DLL_API void DLL_CALLCONV FreeImage_ConvertLine8To32MapTransparency(BYTE * target,BYTE * source,int width_in_pixels,RGBQUAD * palette,BYTE * table,int transparent_pixels)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818140"></a>

## FreeImage_ConvertLine16To32_555

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 998 · prototype

```
DLL_API void DLL_CALLCONV FreeImage_ConvertLine16To32_555(BYTE * target,BYTE * source,int width_in_pixels)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818141"></a>

## FreeImage_ConvertLine16To32_565

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 999 · prototype

```
DLL_API void DLL_CALLCONV FreeImage_ConvertLine16To32_565(BYTE * target,BYTE * source,int width_in_pixels)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818142"></a>

## FreeImage_ConvertLine24To32

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 1000 · prototype

```
DLL_API void DLL_CALLCONV FreeImage_ConvertLine24To32(BYTE * target,BYTE * source,int width_in_pixels)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818143"></a>

## FreeImage_ConvertTo4Bits

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 1004 · prototype

```
DLL_API FIBITMAP * DLL_CALLCONV FreeImage_ConvertTo4Bits(FIBITMAP * dib)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818144"></a>

## FreeImage_ConvertTo8Bits

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 1005 · prototype

```
DLL_API FIBITMAP * DLL_CALLCONV FreeImage_ConvertTo8Bits(FIBITMAP * dib)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818145"></a>

## FreeImage_ConvertToGreyscale

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 1006 · prototype

```
DLL_API FIBITMAP * DLL_CALLCONV FreeImage_ConvertToGreyscale(FIBITMAP * dib)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818146"></a>

## FreeImage_ConvertTo16Bits555

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 1007 · prototype

```
DLL_API FIBITMAP * DLL_CALLCONV FreeImage_ConvertTo16Bits555(FIBITMAP * dib)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818147"></a>

## FreeImage_ConvertTo16Bits565

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 1008 · prototype

```
DLL_API FIBITMAP * DLL_CALLCONV FreeImage_ConvertTo16Bits565(FIBITMAP * dib)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818148"></a>

## FreeImage_ConvertTo24Bits

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 1009 · prototype

```
DLL_API FIBITMAP * DLL_CALLCONV FreeImage_ConvertTo24Bits(FIBITMAP * dib)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818149"></a>

## FreeImage_ConvertTo32Bits

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 1010 · prototype

```
DLL_API FIBITMAP * DLL_CALLCONV FreeImage_ConvertTo32Bits(FIBITMAP * dib)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818150"></a>

## FreeImage_ColorQuantize

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 1011 · prototype

```
DLL_API FIBITMAP * DLL_CALLCONV FreeImage_ColorQuantize(FIBITMAP * dib,FREE_IMAGE_QUANTIZE quantize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818151"></a>

## FreeImage_Threshold

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 1013 · prototype

```
DLL_API FIBITMAP * DLL_CALLCONV FreeImage_Threshold(FIBITMAP * dib,BYTE T)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818152"></a>

## FreeImage_Dither

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 1014 · prototype

```
DLL_API FIBITMAP * DLL_CALLCONV FreeImage_Dither(FIBITMAP * dib,FREE_IMAGE_DITHER algorithm)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818153"></a>

## FreeImage_ConvertFromRawBits

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 1016 · prototype

```
DLL_API FIBITMAP * DLL_CALLCONV FreeImage_ConvertFromRawBits(BYTE * bits,int width,int height,int pitch,unsigned bpp,unsigned red_mask,unsigned green_mask,unsigned blue_mask,BOOL topdown FI_DEFAULT (FALSE))
```

Реализация для этой записи пока не установлена.

<a id="sym-1818154"></a>

## FreeImage_ConvertFromRawBitsEx

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 1017 · prototype

```
DLL_API FIBITMAP * DLL_CALLCONV FreeImage_ConvertFromRawBitsEx(BOOL copySource,BYTE * bits,FREE_IMAGE_TYPE type,int width,int height,int pitch,unsigned bpp,unsigned red_mask,unsigned green_mask,unsigned blue_mask,BOOL topdown FI_DEFAULT (FALSE))
```

Реализация для этой записи пока не установлена.

<a id="sym-1818155"></a>

## FreeImage_ConvertToRawBits

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 1018 · prototype

```
DLL_API void DLL_CALLCONV FreeImage_ConvertToRawBits(BYTE * bits,FIBITMAP * dib,int pitch,unsigned bpp,unsigned red_mask,unsigned green_mask,unsigned blue_mask,BOOL topdown FI_DEFAULT (FALSE))
```

Реализация для этой записи пока не установлена.

<a id="sym-1818156"></a>

## FreeImage_ConvertToFloat

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 1020 · prototype

```
DLL_API FIBITMAP * DLL_CALLCONV FreeImage_ConvertToFloat(FIBITMAP * dib)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818157"></a>

## FreeImage_ConvertToRGBF

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 1021 · prototype

```
DLL_API FIBITMAP * DLL_CALLCONV FreeImage_ConvertToRGBF(FIBITMAP * dib)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818158"></a>

## FreeImage_ConvertToRGBAF

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 1022 · prototype

```
DLL_API FIBITMAP * DLL_CALLCONV FreeImage_ConvertToRGBAF(FIBITMAP * dib)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818159"></a>

## FreeImage_ConvertToUINT16

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 1023 · prototype

```
DLL_API FIBITMAP * DLL_CALLCONV FreeImage_ConvertToUINT16(FIBITMAP * dib)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818160"></a>

## FreeImage_ConvertToRGB16

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 1024 · prototype

```
DLL_API FIBITMAP * DLL_CALLCONV FreeImage_ConvertToRGB16(FIBITMAP * dib)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818161"></a>

## FreeImage_ConvertToRGBA16

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 1025 · prototype

```
DLL_API FIBITMAP * DLL_CALLCONV FreeImage_ConvertToRGBA16(FIBITMAP * dib)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818162"></a>

## FreeImage_ConvertToStandardType

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 1027 · prototype

```
DLL_API FIBITMAP * DLL_CALLCONV FreeImage_ConvertToStandardType(FIBITMAP * src,BOOL scale_linear FI_DEFAULT (TRUE))
```

Реализация для этой записи пока не установлена.

<a id="sym-1818163"></a>

## FreeImage_ConvertToType

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 1028 · prototype

```
DLL_API FIBITMAP * DLL_CALLCONV FreeImage_ConvertToType(FIBITMAP * src,FREE_IMAGE_TYPE dst_type,BOOL scale_linear FI_DEFAULT (TRUE))
```

Реализация для этой записи пока не установлена.

<a id="sym-1818164"></a>

## FreeImage_ZLibCompress

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 1041 · prototype

```
DLL_API DWORD DLL_CALLCONV FreeImage_ZLibCompress(BYTE * target,DWORD target_size,BYTE * source,DWORD source_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818165"></a>

## FreeImage_ZLibUncompress

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 1042 · prototype

```
DLL_API DWORD DLL_CALLCONV FreeImage_ZLibUncompress(BYTE * target,DWORD target_size,BYTE * source,DWORD source_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818166"></a>

## FreeImage_ZLibGZip

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 1043 · prototype

```
DLL_API DWORD DLL_CALLCONV FreeImage_ZLibGZip(BYTE * target,DWORD target_size,BYTE * source,DWORD source_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818167"></a>

## FreeImage_ZLibGUnzip

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 1044 · prototype

```
DLL_API DWORD DLL_CALLCONV FreeImage_ZLibGUnzip(BYTE * target,DWORD target_size,BYTE * source,DWORD source_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818168"></a>

## FreeImage_ZLibCRC32

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 1045 · prototype

```
DLL_API DWORD DLL_CALLCONV FreeImage_ZLibCRC32(DWORD crc,BYTE * source,DWORD source_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818169"></a>

## FreeImage_CreateTag

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 1052 · prototype

```
DLL_API FITAG * DLL_CALLCONV FreeImage_CreateTag(void)
```

Комментарий исходника

```
tag creation / destruction
```

<a id="sym-1818170"></a>

## FreeImage_DeleteTag

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 1053 · prototype

```
DLL_API void DLL_CALLCONV FreeImage_DeleteTag(FITAG * tag)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818171"></a>

## FreeImage_CloneTag

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 1054 · prototype

```
DLL_API FITAG * DLL_CALLCONV FreeImage_CloneTag(FITAG * tag)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818172"></a>

## FreeImage_GetTagKey

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 1057 · prototype

```
DLL_API const char * DLL_CALLCONV FreeImage_GetTagKey(FITAG * tag)
```

Комментарий исходника

```
tag getters and setters
```

<a id="sym-1818173"></a>

## FreeImage_GetTagDescription

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 1058 · prototype

```
DLL_API const char * DLL_CALLCONV FreeImage_GetTagDescription(FITAG * tag)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818174"></a>

## FreeImage_GetTagID

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 1059 · prototype

```
DLL_API WORD DLL_CALLCONV FreeImage_GetTagID(FITAG * tag)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818175"></a>

## FreeImage_GetTagType

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 1060 · prototype

```
DLL_API FREE_IMAGE_MDTYPE DLL_CALLCONV FreeImage_GetTagType(FITAG * tag)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818176"></a>

## FreeImage_GetTagCount

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 1061 · prototype

```
DLL_API DWORD DLL_CALLCONV FreeImage_GetTagCount(FITAG * tag)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818177"></a>

## FreeImage_GetTagLength

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 1062 · prototype

```
DLL_API DWORD DLL_CALLCONV FreeImage_GetTagLength(FITAG * tag)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818178"></a>

## FreeImage_GetTagValue

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 1063 · prototype

```
DLL_API const void * DLL_CALLCONV FreeImage_GetTagValue(FITAG * tag)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818179"></a>

## FreeImage_SetTagKey

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 1065 · prototype

```
DLL_API BOOL DLL_CALLCONV FreeImage_SetTagKey(FITAG * tag,const char * key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818180"></a>

## FreeImage_SetTagDescription

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 1066 · prototype

```
DLL_API BOOL DLL_CALLCONV FreeImage_SetTagDescription(FITAG * tag,const char * description)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818181"></a>

## FreeImage_SetTagID

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 1067 · prototype

```
DLL_API BOOL DLL_CALLCONV FreeImage_SetTagID(FITAG * tag,WORD id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818182"></a>

## FreeImage_SetTagType

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 1068 · prototype

```
DLL_API BOOL DLL_CALLCONV FreeImage_SetTagType(FITAG * tag,FREE_IMAGE_MDTYPE type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818183"></a>

## FreeImage_SetTagCount

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 1069 · prototype

```
DLL_API BOOL DLL_CALLCONV FreeImage_SetTagCount(FITAG * tag,DWORD count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818184"></a>

## FreeImage_SetTagLength

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 1070 · prototype

```
DLL_API BOOL DLL_CALLCONV FreeImage_SetTagLength(FITAG * tag,DWORD length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818185"></a>

## FreeImage_SetTagValue

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 1071 · prototype

```
DLL_API BOOL DLL_CALLCONV FreeImage_SetTagValue(FITAG * tag,const void * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818186"></a>

## FreeImage_FindFirstMetadata

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 1074 · prototype

```
DLL_API FIMETADATA * DLL_CALLCONV FreeImage_FindFirstMetadata(FREE_IMAGE_MDMODEL model,FIBITMAP * dib,FITAG ** tag)
```

Комментарий исходника

```
iterator
```

<a id="sym-1818187"></a>

## FreeImage_FindNextMetadata

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 1075 · prototype

```
DLL_API BOOL DLL_CALLCONV FreeImage_FindNextMetadata(FIMETADATA * mdhandle,FITAG ** tag)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818188"></a>

## FreeImage_FindCloseMetadata

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 1076 · prototype

```
DLL_API void DLL_CALLCONV FreeImage_FindCloseMetadata(FIMETADATA * mdhandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818189"></a>

## FreeImage_SetMetadata

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 1079 · prototype

```
DLL_API BOOL DLL_CALLCONV FreeImage_SetMetadata(FREE_IMAGE_MDMODEL model,FIBITMAP * dib,const char * key,FITAG * tag)
```

Комментарий исходника

```
metadata setter and getter
```

<a id="sym-1818190"></a>

## FreeImage_GetMetadata

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 1080 · prototype

```
DLL_API BOOL DLL_CALLCONV FreeImage_GetMetadata(FREE_IMAGE_MDMODEL model,FIBITMAP * dib,const char * key,FITAG ** tag)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818191"></a>

## FreeImage_SetMetadataKeyValue

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 1081 · prototype

```
DLL_API BOOL DLL_CALLCONV FreeImage_SetMetadataKeyValue(FREE_IMAGE_MDMODEL model,FIBITMAP * dib,const char * key,const char * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818192"></a>

## FreeImage_GetMetadataCount

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 1084 · prototype

```
DLL_API unsigned DLL_CALLCONV FreeImage_GetMetadataCount(FREE_IMAGE_MDMODEL model,FIBITMAP * dib)
```

Комментарий исходника

```
helpers
```

<a id="sym-1818193"></a>

## FreeImage_CloneMetadata

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 1085 · prototype

```
DLL_API BOOL DLL_CALLCONV FreeImage_CloneMetadata(FIBITMAP * dst,FIBITMAP * src)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818194"></a>

## FreeImage_TagToString

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 1088 · prototype

```
DLL_API const char * DLL_CALLCONV FreeImage_TagToString(FREE_IMAGE_MDMODEL model,FITAG * tag,char * Make FI_DEFAULT (NULL))
```

Комментарий исходника

```
tag to C string conversion
```

<a id="sym-1818195"></a>

## FreeImage_JPEGTransform

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 1094 · prototype

```
DLL_API BOOL DLL_CALLCONV FreeImage_JPEGTransform(const char * src_file,const char * dst_file,FREE_IMAGE_JPEG_OPERATION operation,BOOL perfect FI_DEFAULT (TRUE))
```

Реализация для этой записи пока не установлена.

<a id="sym-1818196"></a>

## FreeImage_JPEGTransformU

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 1095 · prototype

```
DLL_API BOOL DLL_CALLCONV FreeImage_JPEGTransformU(const wchar_t * src_file,const wchar_t * dst_file,FREE_IMAGE_JPEG_OPERATION operation,BOOL perfect FI_DEFAULT (TRUE))
```

Реализация для этой записи пока не установлена.

<a id="sym-1818197"></a>

## FreeImage_JPEGCrop

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 1096 · prototype

```
DLL_API BOOL DLL_CALLCONV FreeImage_JPEGCrop(const char * src_file,const char * dst_file,int left,int top,int right,int bottom)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818198"></a>

## FreeImage_JPEGCropU

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 1097 · prototype

```
DLL_API BOOL DLL_CALLCONV FreeImage_JPEGCropU(const wchar_t * src_file,const wchar_t * dst_file,int left,int top,int right,int bottom)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818199"></a>

## FreeImage_JPEGTransformFromHandle

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 1098 · prototype

```
DLL_API BOOL DLL_CALLCONV FreeImage_JPEGTransformFromHandle(FreeImageIO * src_io,fi_handle src_handle,FreeImageIO * dst_io,fi_handle dst_handle,FREE_IMAGE_JPEG_OPERATION operation,int * left,int * top,int * right,int * bottom,BOOL perfect FI_DEFAULT (TRUE))
```

Реализация для этой записи пока не установлена.

<a id="sym-1818200"></a>

## FreeImage_JPEGTransformCombined

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 1099 · prototype

```
DLL_API BOOL DLL_CALLCONV FreeImage_JPEGTransformCombined(const char * src_file,const char * dst_file,FREE_IMAGE_JPEG_OPERATION operation,int * left,int * top,int * right,int * bottom,BOOL perfect FI_DEFAULT (TRUE))
```

Реализация для этой записи пока не установлена.

<a id="sym-1818201"></a>

## FreeImage_JPEGTransformCombinedU

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 1100 · prototype

```
DLL_API BOOL DLL_CALLCONV FreeImage_JPEGTransformCombinedU(const wchar_t * src_file,const wchar_t * dst_file,FREE_IMAGE_JPEG_OPERATION operation,int * left,int * top,int * right,int * bottom,BOOL perfect FI_DEFAULT (TRUE))
```

Реализация для этой записи пока не установлена.

<a id="sym-1818202"></a>

## FreeImage_JPEGTransformCombinedFromMemory

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 1101 · prototype

```
DLL_API BOOL DLL_CALLCONV FreeImage_JPEGTransformCombinedFromMemory(FIMEMORY * src_stream,FIMEMORY * dst_stream,FREE_IMAGE_JPEG_OPERATION operation,int * left,int * top,int * right,int * bottom,BOOL perfect FI_DEFAULT (TRUE))
```

Реализация для этой записи пока не установлена.

<a id="sym-1818203"></a>

## FreeImage_Rotate

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 1109 · prototype

```
DLL_API FIBITMAP * DLL_CALLCONV FreeImage_Rotate(FIBITMAP * dib,double angle,const void * bkcolor FI_DEFAULT (NULL))
```

Комментарий исходника

```
rotation and flipping
```

<a id="sym-1818204"></a>

## FreeImage_RotateEx

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 1110 · prototype

```
DLL_API FIBITMAP * DLL_CALLCONV FreeImage_RotateEx(FIBITMAP * dib,double angle,double x_shift,double y_shift,double x_origin,double y_origin,BOOL use_mask)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818205"></a>

## FreeImage_FlipHorizontal

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 1111 · prototype

```
DLL_API BOOL DLL_CALLCONV FreeImage_FlipHorizontal(FIBITMAP * dib)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818206"></a>

## FreeImage_FlipVertical

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 1112 · prototype

```
DLL_API BOOL DLL_CALLCONV FreeImage_FlipVertical(FIBITMAP * dib)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818207"></a>

## FreeImage_Rescale

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 1115 · prototype

```
DLL_API FIBITMAP * DLL_CALLCONV FreeImage_Rescale(FIBITMAP * dib,int dst_width,int dst_height,FREE_IMAGE_FILTER filter FI_DEFAULT (FILTER_CATMULLROM))
```

Комментарий исходника

```
upsampling / downsampling
```

<a id="sym-1818208"></a>

## FreeImage_MakeThumbnail

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 1116 · prototype

```
DLL_API FIBITMAP * DLL_CALLCONV FreeImage_MakeThumbnail(FIBITMAP * dib,int max_pixel_size,BOOL convert FI_DEFAULT (TRUE))
```

Реализация для этой записи пока не установлена.

<a id="sym-1818209"></a>

## FreeImage_AdjustCurve

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 1120 · prototype

```
DLL_API BOOL DLL_CALLCONV FreeImage_AdjustCurve(FIBITMAP * dib,BYTE * LUT,FREE_IMAGE_COLOR_CHANNEL channel)
```

Комментарий исходника

```
color manipulation routines (point operations)
```

<a id="sym-1818210"></a>

## FreeImage_AdjustGamma

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 1121 · prototype

```
DLL_API BOOL DLL_CALLCONV FreeImage_AdjustGamma(FIBITMAP * dib,double gamma)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818211"></a>

## FreeImage_AdjustBrightness

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 1122 · prototype

```
DLL_API BOOL DLL_CALLCONV FreeImage_AdjustBrightness(FIBITMAP * dib,double percentage)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818212"></a>

## FreeImage_AdjustContrast

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 1123 · prototype

```
DLL_API BOOL DLL_CALLCONV FreeImage_AdjustContrast(FIBITMAP * dib,double percentage)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818213"></a>

## FreeImage_Invert

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 1124 · prototype

```
DLL_API BOOL DLL_CALLCONV FreeImage_Invert(FIBITMAP * dib)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818214"></a>

## FreeImage_GetHistogram

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 1125 · prototype

```
DLL_API BOOL DLL_CALLCONV FreeImage_GetHistogram(FIBITMAP * dib,DWORD * histo,FREE_IMAGE_COLOR_CHANNEL channel FI_DEFAULT (FICC_BLACK))
```

Реализация для этой записи пока не установлена.

<a id="sym-1818215"></a>

## FreeImage_GetAdjustColorsLookupTable

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 1126 · prototype

```
DLL_API int DLL_CALLCONV FreeImage_GetAdjustColorsLookupTable(BYTE * LUT,double brightness,double contrast,double gamma,BOOL invert)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818216"></a>

## FreeImage_AdjustColors

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 1127 · prototype

```
DLL_API BOOL DLL_CALLCONV FreeImage_AdjustColors(FIBITMAP * dib,double brightness,double contrast,double gamma,BOOL invert FI_DEFAULT (FALSE))
```

Реализация для этой записи пока не установлена.

<a id="sym-1818217"></a>

## FreeImage_ApplyColorMapping

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 1128 · prototype

```
DLL_API unsigned DLL_CALLCONV FreeImage_ApplyColorMapping(FIBITMAP * dib,RGBQUAD * srccolors,RGBQUAD * dstcolors,unsigned count,BOOL ignore_alpha,BOOL swap)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818218"></a>

## FreeImage_SwapColors

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 1129 · prototype

```
DLL_API unsigned DLL_CALLCONV FreeImage_SwapColors(FIBITMAP * dib,RGBQUAD * color_a,RGBQUAD * color_b,BOOL ignore_alpha)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818219"></a>

## FreeImage_ApplyPaletteIndexMapping

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 1130 · prototype

```
DLL_API unsigned DLL_CALLCONV FreeImage_ApplyPaletteIndexMapping(FIBITMAP * dib,BYTE * srcindices,BYTE * dstindices,unsigned count,BOOL swap)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818220"></a>

## FreeImage_SwapPaletteIndices

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 1131 · prototype

```
DLL_API unsigned DLL_CALLCONV FreeImage_SwapPaletteIndices(FIBITMAP * dib,BYTE * index_a,BYTE * index_b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818221"></a>

## FreeImage_GetChannel

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 1134 · prototype

```
DLL_API FIBITMAP * DLL_CALLCONV FreeImage_GetChannel(FIBITMAP * dib,FREE_IMAGE_COLOR_CHANNEL channel)
```

Комментарий исходника

```
channel processing routines
```

<a id="sym-1818222"></a>

## FreeImage_SetChannel

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 1135 · prototype

```
DLL_API BOOL DLL_CALLCONV FreeImage_SetChannel(FIBITMAP * dst,FIBITMAP * src,FREE_IMAGE_COLOR_CHANNEL channel)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818223"></a>

## FreeImage_GetComplexChannel

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 1136 · prototype

```
DLL_API FIBITMAP * DLL_CALLCONV FreeImage_GetComplexChannel(FIBITMAP * src,FREE_IMAGE_COLOR_CHANNEL channel)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818224"></a>

## FreeImage_SetComplexChannel

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 1137 · prototype

```
DLL_API BOOL DLL_CALLCONV FreeImage_SetComplexChannel(FIBITMAP * dst,FIBITMAP * src,FREE_IMAGE_COLOR_CHANNEL channel)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818225"></a>

## FreeImage_Copy

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 1140 · prototype

```
DLL_API FIBITMAP * DLL_CALLCONV FreeImage_Copy(FIBITMAP * dib,int left,int top,int right,int bottom)
```

Комментарий исходника

```
copy / paste / composite routines
```

<a id="sym-1818226"></a>

## FreeImage_Paste

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 1141 · prototype

```
DLL_API BOOL DLL_CALLCONV FreeImage_Paste(FIBITMAP * dst,FIBITMAP * src,int left,int top,int alpha)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818227"></a>

## FreeImage_CreateView

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 1142 · prototype

```
DLL_API FIBITMAP * DLL_CALLCONV FreeImage_CreateView(FIBITMAP * dib,unsigned left,unsigned top,unsigned right,unsigned bottom)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818228"></a>

## FreeImage_Composite

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 1144 · prototype

```
DLL_API FIBITMAP * DLL_CALLCONV FreeImage_Composite(FIBITMAP * fg,BOOL useFileBkg FI_DEFAULT (FALSE),RGBQUAD * appBkColor FI_DEFAULT (NULL),FIBITMAP * bg FI_DEFAULT (NULL))
```

Реализация для этой записи пока не установлена.

<a id="sym-1818229"></a>

## FreeImage_PreMultiplyWithAlpha

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/FreeImage.h, строка 1145 · prototype

```
DLL_API BOOL DLL_CALLCONV FreeImage_PreMultiplyWithAlpha(FIBITMAP * dib)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818230"></a>

## FUEFreeImageWrapper::IsValid

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/UEFreeImage.h, строка 20 · function

```
bool FUEFreeImageWrapper::IsValid()
```

Результат определяет оператор != для левого операнда FreeImageDllHandle и правого операнда nullptr.

AST · строки 20–20

```
20 Возвращает FreeImageDllHandle != nullptr
```

<a id="sym-1818231"></a>

## FUEFreeImageWrapper::FreeImage_Initialise

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/UEFreeImage.h, строка 22 · prototype

```
void FUEFreeImageWrapper::FreeImage_Initialise()
```

[Разбор связанной реализации](symbols-1819.md#sym-1818232)

<a id="sym-1818232"></a>

## FUEFreeImageWrapper::FreeImage_Initialise

Source/ThirdParty/FreeImage/FreeImage-3.18.0/Dist/UEFreeImage.h, строка 30 · function

```
void FUEFreeImageWrapper::FreeImage_Initialise()
```

AST · строки 30–54

```
32 Если (FreeImageDllHandle != nullptr)
34   Завершает вызов без значения
39 Вызывает check(IsInGameThread())
41 Если (FreeImageDllHandle == nullptr)
43   Объявляет — FString FreeImageDir = FPaths::Combine(FPaths::EngineDir(), TEXT("Binaries/ThirdParty/FreeImage"), FPlatformProcess::GetBinariesSubdirectory());
44   Объявляет — FString FreeImageLibDir = FPaths::Combine(FreeImageDir, TEXT(FREEIMAGE_LIB_FILENAME));
45   Вызывает FPlatformProcess::PushDllDirectory(*FreeImageDir)
46   Записывает в FreeImageDllHandle значение FPlatformProcess::GetDllHandle(*FreeImageLibDir)
47   Вызывает FPlatformProcess::PopDllDirectory(*FreeImageDir)
50 Если (FreeImageDllHandle)
52   Вызывает FreeImage_Initialise()
```

<a id="sym-1818233"></a>

## dlg__printf_format

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/dlg/dlg.h, строка 182 · prototype

```
DLG_API const char * dlg__printf_format(const char * format,...)
```

Комментарий исходника

```
- Private interface: not part of the abi/api but needed in macros -
Formats the given format string and arguments as printf would, uses the thread buffer.
```

<a id="sym-1818234"></a>

## dlg__do_log

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/dlg/dlg.h, строка 183 · prototype

```
DLG_API void dlg__do_log(enum dlg_level lvl,const char * const *,const char *,int,const char *,const char *,const char *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818235"></a>

## dlg__strip_root_path

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/dlg/dlg.h, строка 185 · prototype

```
DLG_API const char * dlg__strip_root_path(const char * file,const char * base)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818236"></a>

## dlg_set_handler

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/dlg/dlg.h, строка 211 · prototype

```
DLG_API void dlg_set_handler(dlg_handler handler,void * data)
```

Комментарий исходника

```
Sets the handler that is responsible for formatting and outputting log calls.
This function is not thread safe and the handler is set globally.
The handler itself must not change dlg tags or call a dlg macro (if it
does so, the provided string or tags array in 'origin' might get invalid).
The handler can also be used for various other things such as dealing
with failed assertions or filtering calls based on the passed tags.
The default handler is dlg_default_output (see its doc for more info).
If using c++ make sure the registered handler cannot throw e.g. by
wrapping everything into a try-catch blog.
```

<a id="sym-1818237"></a>

## dlg_default_output

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/dlg/dlg.h, строка 217 · prototype

```
DLG_API void dlg_default_output(const struct dlg_origin *,const char * string,void *)
```

Комментарий исходника

```
The default output handler.
Only use this to reset the output handler, prefer to use
dlg_generic_output (from output.h) which this function simply calls.
It also flushes the stream used and correctly outputs even from multiple threads.
```

<a id="sym-1818238"></a>

## dlg_get_handler

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/dlg/dlg.h, строка 225 · prototype

```
DLG_API dlg_handler dlg_get_handler(void ** data)
```

Комментарий исходника

```
Returns the currently active dlg handler and sets `data` to
its user data pointer. `data` must not be NULL.
Useful to create handler chains.
This function is not threadsafe, i.e. retrieving the handler while
changing it from another thread is unsafe.
See `dlg_set_handler`.
```

<a id="sym-1818239"></a>

## dlg_add_tag

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/dlg/dlg.h, строка 231 · prototype

```
DLG_API void dlg_add_tag(const char * tag,const char * func)
```

Комментарий исходника

```
Adds the given tag associated with the given function to the thread specific list.
If func is not NULL the tag will only applied to calls from the same function.
Remove the tag again calling dlg_remove_tag (with exactly the same pointers!).
Does not check if the tag is already present.
```

<a id="sym-1818240"></a>

## dlg_remove_tag

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/dlg/dlg.h, строка 238 · prototype

```
DLG_API bool dlg_remove_tag(const char * tag,const char * func)
```

Комментарий исходника

```
Removes a tag added with dlg_add_tag (has no effect for tags no present).
The pointers must be exactly the same pointers that were supplied to dlg_add_tag,
this function will not check using strcmp. When the same tag/func combination
is added multiple times, this function remove exactly one candidate, it is
undefined which. Returns whether a tag was found (and removed).
```

<a id="sym-1818241"></a>

## dlg_thread_buffer

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/dlg/dlg.h, строка 244 · prototype

```
DLG_API char ** dlg_thread_buffer(size_t ** size)
```

Комментарий исходника

```
Returns the thread-specific buffer and its size for dlg.
The buffer should only be used by formatting functions.
The buffer can be reallocated and the size changed, just make sure
to update both values correctly.
```

<a id="sym-1818242"></a>

## dlg_fprintf

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/dlg/output.h, строка 66 · prototype

```
DLG_API int dlg_fprintf(FILE * stream,const char * format,...)
```

Комментарий исходника

```
Like fprintf but fixes utf-8 output to console on windows.
On non-windows sytems just uses the corresponding standard library
functions. On windows, if dlg was compiled with the win_console option,
will first try to output it in a way that allows the default console
to display utf-8. If that fails, will fall back to the standard
library functions.
```

<a id="sym-1818243"></a>

## dlg_vfprintf

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/dlg/output.h, строка 67 · prototype

```
DLG_API int dlg_vfprintf(FILE * stream,const char * format,va_list list)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818244"></a>

## dlg_styled_fprintf

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/dlg/output.h, строка 72 · prototype

```
DLG_API int dlg_styled_fprintf(FILE * stream,struct dlg_style style,const char * format,...)
```

Комментарий исходника

```
Like dlg_printf, but also applies the given style to this output.
The style will always be applied (using escape sequences), independent of the given stream.
On windows escape sequences don't work out of the box, see dlg_win_init_ansi().
```

<a id="sym-1818245"></a>

## dlg_generic_output

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/dlg/output.h, строка 99 · prototype

```
DLG_API void dlg_generic_output(dlg_generic_output_handler output,void * data,unsigned int features,const struct dlg_origin * origin,const char * string,const struct dlg_style styles[6])
```

Реализация для этой записи пока не установлена.

<a id="sym-1818246"></a>

## dlg_generic_outputf

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/dlg/output.h, строка 116 · prototype

```
DLG_API void dlg_generic_outputf(dlg_generic_output_handler output,void * data,const char * format_string,const struct dlg_origin * origin,const char * string,const struct dlg_style styles[6])
```

Комментарий исходника

```
Generic output function, using a format string instead of feature flags.
Use following conversion characters:
%h - output the time in H:M:S format
%m - output the time in milliseconds
%t - output the full list of tags, comma separated
%f - output the function name noted in the origin
%o - output the file:line of the origin
%s - print the appropriate style escape sequence.
%r - print the escape sequence to reset the style.
%c - The content of the log/assert
%% - print the '%' character
Only the above specified conversion characters are valid, the rest are
written as it is.
```

<a id="sym-1818247"></a>

## dlg_generic_output_stream

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/dlg/output.h, строка 126 · prototype

```
DLG_API void dlg_generic_output_stream(FILE * stream,unsigned int features,const struct dlg_origin * origin,const char * string,const struct dlg_style styles[6])
```

Комментарий исходника

```
Generic output function. Used by the default output handler and might be useful
for custom output handlers (that don't want to manually format the output).
If stream is NULL uses stdout.
Automatically uses dlg_fprintf to assure correct utf-8 even on windows consoles.
Locks the stream (i.e. assures threadsafe access) when the associated feature
is passed (note that stdout/stderr might still mix from multiple threads).
```

<a id="sym-1818248"></a>

## dlg_generic_outputf_stream

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/dlg/output.h, строка 129 · prototype

```
DLG_API void dlg_generic_outputf_stream(FILE * stream,const char * format_string,const struct dlg_origin * origin,const char * string,const struct dlg_style styles[6],bool lock_stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818249"></a>

## dlg_generic_output_buf

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/dlg/output.h, строка 137 · prototype

```
DLG_API void dlg_generic_output_buf(char * buf,size_t * size,unsigned int features,const struct dlg_origin * origin,const char * string,const struct dlg_style styles[6])
```

Комментарий исходника

```
Generic output function (see dlg_generic_output) that uses a buffer instead of
a stream. buf must at least point to *size bytes. Will set *size to the number
of bytes written (capped to the given size), if buf == NULL will set *size
to the needed size. The size parameter must not be NULL.
```

<a id="sym-1818250"></a>

## dlg_generic_outputf_buf

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/dlg/output.h, строка 140 · prototype

```
DLG_API void dlg_generic_outputf_buf(char * buf,size_t * size,const char * format_string,const struct dlg_origin * origin,const char * string,const struct dlg_style styles[6])
```

Реализация для этой записи пока не установлена.

<a id="sym-1818251"></a>

## dlg_is_tty

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/dlg/output.h, строка 147 · prototype

```
DLG_API bool dlg_is_tty(FILE * stream)
```

Комментарий исходника

```
Returns if the given stream is a tty. Useful for custom output handlers
e.g. to determine whether to use color.
NOTE: Due to windows limitations currently returns false for wsl ttys.
```

<a id="sym-1818252"></a>

## dlg_escape_sequence

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/dlg/output.h, строка 153 · prototype

```
DLG_API void dlg_escape_sequence(struct dlg_style style,char buf[12])
```

Комментарий исходника

```
Returns the null-terminated escape sequence for the given style into buf.
Undefined behvaiour if any member of style has a value outside its enum range (will
probably result in a buffer overflow or garbage being printed).
If all member of style are 'none' will simply nullterminate the first buf char.
```

<a id="sym-1818253"></a>

## dlg_win_init_ansi

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/dlg/output.h, строка 166 · prototype

```
DLG_API bool dlg_win_init_ansi(void)
```

Комментарий исходника

```
Just returns true without other effect on non-windows systems or if dlg
was compiled without the win_console option.
On windows tries to set the console mode to ansi to make escape sequences work.
This works only on newer windows 10 versions. Returns false on error.
Only the first call to it will have an effect, following calls just return the result.
The function is threadsafe. Automatically called by the default output handler.
This will only be able to set the mode for the stdout and stderr consoles, so
other streams to consoles will still not work.
```

<a id="sym-1818254"></a>

## FT_Init_FreeType

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/freetype.h, строка 2351 · prototype

```
FT_Error FT_Init_FreeType(FT_Library * alibrary)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818255"></a>

## FT_Done_FreeType

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/freetype.h, строка 2371 · prototype

```
FT_Error FT_Done_FreeType(FT_Library library)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818256"></a>

## FT_New_Face

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/freetype.h, строка 2574 · prototype

```
FT_Error FT_New_Face(FT_Library library,const char * filepathname,FT_Long face_index,FT_Face * aface)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818257"></a>

## FT_New_Memory_Face

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/freetype.h, строка 2614 · prototype

```
FT_Error FT_New_Memory_Face(FT_Library library,const FT_Byte * file_base,FT_Long file_size,FT_Long face_index,FT_Face * aface)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818258"></a>

## FT_Open_Face

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/freetype.h, строка 2763 · prototype

```
FT_Error FT_Open_Face(FT_Library library,const FT_Open_Args * args,FT_Long face_index,FT_Face * aface)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818259"></a>

## FT_Attach_File

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/freetype.h, строка 2789 · prototype

```
FT_Error FT_Attach_File(FT_Face face,const char * filepathname)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818260"></a>

## FT_Attach_Stream

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/freetype.h, строка 2825 · prototype

```
FT_Error FT_Attach_Stream(FT_Face face,const FT_Open_Args * parameters)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818261"></a>

## FT_Reference_Face

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/freetype.h, строка 2855 · prototype

```
FT_Error FT_Reference_Face(FT_Face face)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818262"></a>

## FT_Done_Face

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/freetype.h, строка 2879 · prototype

```
FT_Error FT_Done_Face(FT_Face face)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818263"></a>

## FT_Select_Size

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/freetype.h, строка 2926 · prototype

```
FT_Error FT_Select_Size(FT_Face face,FT_Int strike_index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818264"></a>

## FT_Request_Size

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/freetype.h, строка 3090 · prototype

```
FT_Error FT_Request_Size(FT_Face face,FT_Size_Request req)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818265"></a>

## FT_Set_Char_Size

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/freetype.h, строка 3139 · prototype

```
FT_Error FT_Set_Char_Size(FT_Face face,FT_F26Dot6 char_width,FT_F26Dot6 char_height,FT_UInt horz_resolution,FT_UInt vert_resolution)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818266"></a>

## FT_Set_Pixel_Sizes

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/freetype.h, строка 3176 · prototype

```
FT_Error FT_Set_Pixel_Sizes(FT_Face face,FT_UInt pixel_width,FT_UInt pixel_height)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818267"></a>

## FT_Load_Glyph

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/freetype.h, строка 3231 · prototype

```
FT_Error FT_Load_Glyph(FT_Face face,FT_UInt glyph_index,FT_Int32 load_flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818268"></a>

## FT_Load_Char

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/freetype.h, строка 3281 · prototype

```
FT_Error FT_Load_Char(FT_Face face,FT_ULong char_code,FT_Int32 load_flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818269"></a>

## FT_Set_Transform

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/freetype.h, строка 3683 · prototype

```
void FT_Set_Transform(FT_Face face,FT_Matrix * matrix,FT_Vector * delta)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818270"></a>

## FT_Get_Transform

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/freetype.h, строка 3716 · prototype

```
void FT_Get_Transform(FT_Face face,FT_Matrix * matrix,FT_Vector * delta)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818271"></a>

## FT_Render_Glyph

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/freetype.h, строка 3915 · prototype

```
FT_Error FT_Render_Glyph(FT_GlyphSlot slot,FT_Render_Mode render_mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818272"></a>

## FT_Get_Kerning

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/freetype.h, строка 4022 · prototype

```
FT_Error FT_Get_Kerning(FT_Face face,FT_UInt left_glyph,FT_UInt right_glyph,FT_UInt kern_mode,FT_Vector * akerning)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818273"></a>

## FT_Get_Track_Kerning

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/freetype.h, строка 4066 · prototype

```
FT_Error FT_Get_Track_Kerning(FT_Face face,FT_Fixed point_size,FT_Int degree,FT_Fixed * akerning)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818274"></a>

## FT_Select_Charmap

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/freetype.h, строка 4110 · prototype

```
FT_Error FT_Select_Charmap(FT_Face face,FT_Encoding encoding)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818275"></a>

## FT_Set_Charmap

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/freetype.h, строка 4141 · prototype

```
FT_Error FT_Set_Charmap(FT_Face face,FT_CharMap charmap)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818276"></a>

## FT_Get_Charmap_Index

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/freetype.h, строка 4163 · prototype

```
FT_Int FT_Get_Charmap_Index(FT_CharMap charmap)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818277"></a>

## FT_Get_Char_Index

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/freetype.h, строка 4198 · prototype

```
FT_UInt FT_Get_Char_Index(FT_Face face,FT_ULong charcode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818278"></a>

## FT_Get_First_Char

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/freetype.h, строка 4253 · prototype

```
FT_ULong FT_Get_First_Char(FT_Face face,FT_UInt * agindex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818279"></a>

## FT_Get_Next_Char

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/freetype.h, строка 4290 · prototype

```
FT_ULong FT_Get_Next_Char(FT_Face face,FT_ULong char_code,FT_UInt * agindex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818280"></a>

## FT_Face_Properties

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/freetype.h, строка 4395 · prototype

```
FT_Error FT_Face_Properties(FT_Face face,FT_UInt num_properties,FT_Parameter * properties)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818281"></a>

## FT_Get_Name_Index

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/freetype.h, строка 4437 · prototype

```
FT_UInt FT_Get_Name_Index(FT_Face face,const FT_String * glyph_name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818282"></a>

## FT_Get_Glyph_Name

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/freetype.h, строка 4484 · prototype

```
FT_Error FT_Get_Glyph_Name(FT_Face face,FT_UInt glyph_index,FT_Pointer buffer,FT_UInt buffer_max)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818283"></a>

## FT_Get_Postscript_Name

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/freetype.h, строка 4524 · prototype

```
const char * FT_Get_Postscript_Name(FT_Face face)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818284"></a>

## FT_Get_SubGlyph_Info

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/freetype.h, строка 4604 · prototype

```
FT_Error FT_Get_SubGlyph_Info(FT_GlyphSlot glyph,FT_UInt sub_index,FT_Int * p_index,FT_UInt * p_flags,FT_Int * p_arg1,FT_Int * p_arg2,FT_Matrix * p_transform)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818285"></a>

## FT_Get_FSType_Flags

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/freetype.h, строка 4699 · prototype

```
FT_UShort FT_Get_FSType_Flags(FT_Face face)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818286"></a>

## FT_Face_GetCharVariantIndex

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/freetype.h, строка 4793 · prototype

```
FT_UInt FT_Face_GetCharVariantIndex(FT_Face face,FT_ULong charcode,FT_ULong variantSelector)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818287"></a>

## FT_Face_GetCharVariantIsDefault

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/freetype.h, строка 4830 · prototype

```
FT_Int FT_Face_GetCharVariantIsDefault(FT_Face face,FT_ULong charcode,FT_ULong variantSelector)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818288"></a>

## FT_Face_GetVariantSelectors

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/freetype.h, строка 4862 · prototype

```
FT_UInt32 * FT_Face_GetVariantSelectors(FT_Face face)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818289"></a>

## FT_Face_GetVariantsOfChar

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/freetype.h, строка 4896 · prototype

```
FT_UInt32 * FT_Face_GetVariantsOfChar(FT_Face face,FT_ULong charcode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818290"></a>

## FT_Face_GetCharsOfVariant

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/freetype.h, строка 4931 · prototype

```
FT_UInt32 * FT_Face_GetCharsOfVariant(FT_Face face,FT_ULong variantSelector)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818291"></a>

## FT_MulDiv

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/freetype.h, строка 4998 · prototype

```
FT_Long FT_MulDiv(FT_Long a,FT_Long b,FT_Long c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818292"></a>

## FT_MulFix

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/freetype.h, строка 5034 · prototype

```
FT_Long FT_MulFix(FT_Long a,FT_Long b)
```

[Одноимённые определения макроса](macros.md#macro-566)

<a id="sym-1818293"></a>

## FT_DivFix

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/freetype.h, строка 5058 · prototype

```
FT_Long FT_DivFix(FT_Long a,FT_Long b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818294"></a>

## FT_RoundFix

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/freetype.h, строка 5082 · prototype

```
FT_Fixed FT_RoundFix(FT_Fixed a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818295"></a>

## FT_CeilFix

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/freetype.h, строка 5104 · prototype

```
FT_Fixed FT_CeilFix(FT_Fixed a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818296"></a>

## FT_FloorFix

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/freetype.h, строка 5123 · prototype

```
FT_Fixed FT_FloorFix(FT_Fixed a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818297"></a>

## FT_Vector_Transform

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/freetype.h, строка 5146 · prototype

```
void FT_Vector_Transform(FT_Vector * vector,const FT_Matrix * matrix)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818298"></a>

## FT_Library_Version

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/freetype.h, строка 5217 · prototype

```
void FT_Library_Version(FT_Library library,FT_Int * amajor,FT_Int * aminor,FT_Int * apatch)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818299"></a>

## FT_Face_CheckTrueTypePatents

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/freetype.h, строка 5253 · prototype

```
FT_Bool FT_Face_CheckTrueTypePatents(FT_Face face)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818300"></a>

## FT_Face_SetUnpatentedHinting

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/freetype.h, строка 5282 · prototype

```
FT_Bool FT_Face_SetUnpatentedHinting(FT_Face face,FT_Bool value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818301"></a>

## FT_EXPORT

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftadvanc.h, строка 120 · prototype

```
FT_BEGIN_HEADER FT_EXPORT(FT_Error)
```

[Одноимённые определения макроса](macros.md#macro-564)

Комментарий исходника

```
************************************************************************

@function:
  FT_Get_Advance

@description:
  Retrieve the advance value of a given glyph outline in an @FT_Face.

@input:
  face ::
    The source @FT_Face handle.

  gindex ::
    The glyph index.

  load_flags ::
    A set of bit flags similar to those used when calling
    @FT_Load_Glyph, used to determine what kind of advances you need.

@output:
  padvance ::
    The advance value.  If scaling is performed (based on the value of
    `load_flags`), the advance value is in 16.16 format.  Otherwise, it
    is in font units.

    If @FT_LOAD_VERTICAL_LAYOUT is set, this is the vertical advance
    corresponding to a vertical layout.  Otherwise, it is the horizontal
    advance in a horizontal layout.

@return:
  FreeType error code.  0 means success.

@note:
  This function may fail if you use @FT_ADVANCE_FLAG_FAST_ONLY and if
  the corresponding font backend doesn't have a quick way to retrieve
  the advances.

  A scaled advance is returned in 16.16 format but isn't transformed by
  the affine transformation specified by @FT_Set_Transform.
```

<a id="sym-1818302"></a>

## FT_Get_Advances

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftadvanc.h, строка 174 · prototype

```
FT_Error FT_Get_Advances(FT_Face face,FT_UInt start,FT_UInt count,FT_Int32 load_flags,FT_Fixed * padvances)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818303"></a>

## FT_EXPORT

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftbbox.h, строка 84 · prototype

```
FT_BEGIN_HEADER FT_EXPORT(FT_Error)
```

[Одноимённые определения макроса](macros.md#macro-564)

Комментарий исходника

```
************************************************************************

@function:
  FT_Outline_Get_BBox

@description:
  Compute the exact bounding box of an outline.  This is slower than
  computing the control box.  However, it uses an advanced algorithm
  that returns _very_ quickly when the two boxes coincide.  Otherwise,
  the outline Bezier arcs are traversed to extract their extrema.

@input:
  outline ::
    A pointer to the source outline.

@output:
  abbox ::
    The outline's exact bounding box.

@return:
  FreeType error code.  0~means success.

@note:
  If the font is tricky and the glyph has been loaded with
  @FT_LOAD_NO_SCALE, the resulting BBox is meaningless.  To get
  reasonable values for the BBox it is necessary to load the glyph at a
  large ppem value (so that the hinting instructions can properly shift
  and scale the subglyphs), then extracting the BBox, which can be
  eventually converted back to font units.
```

<a id="sym-1818304"></a>

## FT_Get_BDF_Charset_ID

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftbdf.h, строка 157 · prototype

```
FT_Error FT_Get_BDF_Charset_ID(FT_Face face,const char ** acharset_encoding,const char ** acharset_registry)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818305"></a>

## FT_Get_BDF_Property

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftbdf.h, строка 201 · prototype

```
FT_Error FT_Get_BDF_Property(FT_Face face,const char * prop_name,BDF_PropertyRec * aproperty)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818306"></a>

## FT_EXPORT

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftbitmap.h, строка 76 · prototype

```
FT_BEGIN_HEADER FT_EXPORT(void)
```

[Одноимённые определения макроса](macros.md#macro-564)

Комментарий исходника

```
************************************************************************

@function:
  FT_Bitmap_Init

@description:
  Initialize a pointer to an @FT_Bitmap structure.

@inout:
  abitmap ::
    A pointer to the bitmap structure.

@note:
  A deprecated name for the same function is `FT_Bitmap_New`.
```

<a id="sym-1818307"></a>

## FT_Bitmap_New

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftbitmap.h, строка 82 · prototype

```
void FT_Bitmap_New(FT_Bitmap * abitmap)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818308"></a>

## FT_Bitmap_Copy

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftbitmap.h, строка 112 · prototype

```
FT_Error FT_Bitmap_Copy(FT_Library library,const FT_Bitmap * source,FT_Bitmap * target)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818309"></a>

## FT_Bitmap_Embolden

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftbitmap.h, строка 157 · prototype

```
FT_Error FT_Bitmap_Embolden(FT_Library library,FT_Bitmap * bitmap,FT_Pos xStrength,FT_Pos yStrength)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818310"></a>

## FT_Bitmap_Convert

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftbitmap.h, строка 204 · prototype

```
FT_Error FT_Bitmap_Convert(FT_Library library,const FT_Bitmap * source,FT_Bitmap * target,FT_Int alignment)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818311"></a>

## FT_Bitmap_Blend

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftbitmap.h, строка 264 · prototype

```
FT_Error FT_Bitmap_Blend(FT_Library library,const FT_Bitmap * source,const FT_Vector source_offset,FT_Bitmap * target,FT_Vector * atarget_offset,FT_Color color)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818312"></a>

## FT_GlyphSlot_Own_Bitmap

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftbitmap.h, строка 291 · prototype

```
FT_Error FT_GlyphSlot_Own_Bitmap(FT_GlyphSlot slot)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818313"></a>

## FT_Bitmap_Done

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftbitmap.h, строка 317 · prototype

```
FT_Error FT_Bitmap_Done(FT_Library library,FT_Bitmap * bitmap)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818314"></a>

## FT_EXPORT

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftbzip2.h, строка 90 · prototype

```
FT_BEGIN_HEADER FT_EXPORT(FT_Error)
```

[Одноимённые определения макроса](macros.md#macro-564)

Комментарий исходника

```
************************************************************************

@function:
  FT_Stream_OpenBzip2

@description:
  Open a new stream to parse bzip2-compressed font files.  This is
  mainly used to support the compressed `*.pcf.bz2` fonts that come with
  XFree86.

@input:
  stream ::
    The target embedding stream.

  source ::
    The source stream.

@return:
  FreeType error code.  0~means success.

@note:
  The source stream must be opened _before_ calling this function.

  Calling the internal function `FT_Stream_Close` on the new stream will
  **not** call `FT_Stream_Close` on the source stream.  None of the
  stream objects will be released to the heap.

  This function may return `FT_Err_Unimplemented_Feature` if your build
  of FreeType was not compiled with bzip2 support.
```

<a id="sym-1818315"></a>

## FTC_Manager_New

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftcache.h, строка 314 · prototype

```
FT_Error FTC_Manager_New(FT_Library library,FT_UInt max_faces,FT_UInt max_sizes,FT_ULong max_bytes,FTC_Face_Requester requester,FT_Pointer req_data,FTC_Manager * amanager)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818316"></a>

## FTC_Manager_Reset

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftcache.h, строка 337 · prototype

```
void FTC_Manager_Reset(FTC_Manager manager)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818317"></a>

## FTC_Manager_Done

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftcache.h, строка 353 · prototype

```
void FTC_Manager_Done(FTC_Manager manager)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818318"></a>

## FTC_Manager_LookupFace

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftcache.h, строка 400 · prototype

```
FT_Error FTC_Manager_LookupFace(FTC_Manager manager,FTC_FaceID face_id,FT_Face * aface)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818319"></a>

## FTC_Manager_LookupSize

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftcache.h, строка 504 · prototype

```
FT_Error FTC_Manager_LookupSize(FTC_Manager manager,FTC_Scaler scaler,FT_Size * asize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818320"></a>

## FTC_Node_Unref

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftcache.h, строка 527 · prototype

```
void FTC_Node_Unref(FTC_Node node,FTC_Manager manager)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818321"></a>

## FTC_Manager_RemoveFaceID

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftcache.h, строка 559 · prototype

```
void FTC_Manager_RemoveFaceID(FTC_Manager manager,FTC_FaceID face_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818322"></a>

## FTC_CMapCache_New

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftcache.h, строка 601 · prototype

```
FT_Error FTC_CMapCache_New(FTC_Manager manager,FTC_CMapCache * acache)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818323"></a>

## FTC_CMapCache_Lookup

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftcache.h, строка 633 · prototype

```
FT_UInt FTC_CMapCache_Lookup(FTC_CMapCache cache,FTC_FaceID face_id,FT_Int cmap_index,FT_UInt32 char_code)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818324"></a>

## FTC_ImageCache_New

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftcache.h, строка 736 · prototype

```
FT_Error FTC_ImageCache_New(FTC_Manager manager,FTC_ImageCache * acache)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818325"></a>

## FTC_ImageCache_Lookup

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftcache.h, строка 785 · prototype

```
FT_Error FTC_ImageCache_Lookup(FTC_ImageCache cache,FTC_ImageType type,FT_UInt gindex,FT_Glyph * aglyph,FTC_Node * anode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818326"></a>

## FTC_ImageCache_LookupScaler

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftcache.h, строка 844 · prototype

```
FT_Error FTC_ImageCache_LookupScaler(FTC_ImageCache cache,FTC_Scaler scaler,FT_ULong load_flags,FT_UInt gindex,FT_Glyph * aglyph,FTC_Node * anode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818327"></a>

## FTC_SBitCache_New

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftcache.h, строка 958 · prototype

```
FT_Error FTC_SBitCache_New(FTC_Manager manager,FTC_SBitCache * acache)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818328"></a>

## FTC_SBitCache_Lookup

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftcache.h, строка 1012 · prototype

```
FT_Error FTC_SBitCache_Lookup(FTC_SBitCache cache,FTC_ImageType type,FT_UInt gindex,FTC_SBit * sbit,FTC_Node * anode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818329"></a>

## FTC_SBitCache_LookupScaler

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftcache.h, строка 1072 · prototype

```
FT_Error FTC_SBitCache_LookupScaler(FTC_SBitCache cache,FTC_Scaler scaler,FT_ULong load_flags,FT_UInt gindex,FTC_SBit * sbit,FTC_Node * anode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818330"></a>

## FT_EXPORT

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftcid.h, строка 85 · prototype

```
FT_BEGIN_HEADER FT_EXPORT(FT_Error)
```

[Одноимённые определения макроса](macros.md#macro-564)

Комментарий исходника

```
************************************************************************

@function:
   FT_Get_CID_Registry_Ordering_Supplement

@description:
   Retrieve the Registry/Ordering/Supplement triple (also known as the
   "R/O/S") from a CID-keyed font.

@input:
   face ::
     A handle to the input face.

@output:
   registry ::
     The registry, as a C~string, owned by the face.

   ordering ::
     The ordering, as a C~string, owned by the face.

   supplement ::
     The supplement.

@return:
   FreeType error code.  0~means success.

@note:
   This function only works with CID faces, returning an error
   otherwise.

@since:
   2.3.6
```

<a id="sym-1818331"></a>

## FT_Get_CID_Is_Internally_CID_Keyed

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftcid.h, строка 121 · prototype

```
FT_Error FT_Get_CID_Is_Internally_CID_Keyed(FT_Face face,FT_Bool * is_cid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818332"></a>

## FT_Get_CID_From_Glyph_Index

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftcid.h, строка 155 · prototype

```
FT_Error FT_Get_CID_From_Glyph_Index(FT_Face face,FT_UInt glyph_index,FT_UInt * cid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818333"></a>

## FT_Palette_Data_Get

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftcolor.h, строка 211 · prototype

```
FT_Error FT_Palette_Data_Get(FT_Face face,FT_Palette_Data * apalette)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818334"></a>

## FT_Palette_Select

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftcolor.h, строка 264 · prototype

```
FT_Error FT_Palette_Select(FT_Face face,FT_UShort palette_index,FT_Color ** apalette)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818335"></a>

## FT_Palette_Set_Foreground_Color

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftcolor.h, строка 302 · prototype

```
FT_Error FT_Palette_Set_Foreground_Color(FT_Face face,FT_Color foreground_color)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818336"></a>

## FT_Get_Color_Glyph_Layer

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftcolor.h, строка 473 · prototype

```
FT_Bool FT_Get_Color_Glyph_Layer(FT_Face face,FT_UInt base_glyph,FT_UInt * aglyph_index,FT_UInt * acolor_index,FT_LayerIterator * iterator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818337"></a>

## FT_Get_Color_Glyph_Paint

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftcolor.h, строка 1498 · prototype

```
FT_Bool FT_Get_Color_Glyph_Paint(FT_Face face,FT_UInt base_glyph,FT_Color_Root_Transform root_transform,FT_OpaquePaint * paint)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818338"></a>

## FT_Get_Color_Glyph_ClipBox

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftcolor.h, строка 1540 · prototype

```
FT_Bool FT_Get_Color_Glyph_ClipBox(FT_Face face,FT_UInt base_glyph,FT_ClipBox * clip_box)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818339"></a>

## FT_Get_Paint_Layers

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftcolor.h, строка 1587 · prototype

```
FT_Bool FT_Get_Paint_Layers(FT_Face face,FT_LayerIterator * iterator,FT_OpaquePaint * paint)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818340"></a>

## FT_Get_Colorline_Stops

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftcolor.h, строка 1628 · prototype

```
FT_Bool FT_Get_Colorline_Stops(FT_Face face,FT_ColorStop * color_stop,FT_ColorStopIterator * iterator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818341"></a>

## FT_Get_Paint

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftcolor.h, строка 1664 · prototype

```
FT_Bool FT_Get_Paint(FT_Face face,FT_OpaquePaint opaque_paint,FT_COLR_Paint * paint)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818342"></a>

## FT_EXPORT

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/fterrors.h, строка 281 · prototype

```
FT_BEGIN_HEADER FT_EXPORT(const char *)
```

[Одноимённые определения макроса](macros.md#macro-564)

Комментарий исходника

````
************************************************************************

@function:
  FT_Error_String

@description:
  Retrieve the description of a valid FreeType error code.

@input:
  error_code ::
    A valid FreeType error code.

@return:
  A C~string or `NULL`, if any error occurred.

@note:
  FreeType has to be compiled with `FT_CONFIG_OPTION_ERROR_STRINGS` or
  `FT_DEBUG_LEVEL_ERROR` to get meaningful descriptions.
  'error_string' will be `NULL` otherwise.

  Module identification will be ignored:

  ```c
    strcmp( FT_Error_String(  FT_Err_Unknown_File_Format ),
            FT_Error_String( BDF_Err_Unknown_File_Format ) ) == 0;
  ```
````

<a id="sym-1818343"></a>

## FT_EXPORT

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftfntfmt.h, строка 76 · prototype

```
FT_BEGIN_HEADER FT_EXPORT(const char *)
```

[Одноимённые определения макроса](macros.md#macro-564)

Комментарий исходника

```
************************************************************************

@function:
 FT_Get_Font_Format

@description:
 Return a string describing the format of a given face.  Possible values
 are 'TrueType', 'Type~1', 'BDF', 'PCF', 'Type~42', 'CID~Type~1', 'CFF',
 'PFR', and 'Windows~FNT'.

 The return value is suitable to be used as an X11 FONT_PROPERTY.

@input:
 face ::
   Input face handle.

@return:
 Font format string.  `NULL` in case of error.

@note:
 A deprecated name for the same function is `FT_Get_X11_Font_Format`.
```

<a id="sym-1818344"></a>

## FT_Get_X11_Font_Format

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftfntfmt.h, строка 82 · prototype

```
const char * FT_Get_X11_Font_Format(FT_Face face)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818345"></a>

## FT_EXPORT

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftgasp.h, строка 131 · prototype

```
FT_BEGIN_HEADER FT_EXPORT(FT_Int)
```

[Одноимённые определения макроса](macros.md#macro-564)

Комментарий исходника

```
************************************************************************

@function:
  FT_Get_Gasp

@description:
  For a TrueType or OpenType font file, return the rasterizer behaviour
  flags from the font's 'gasp' table corresponding to a given character
  pixel size.

@input:
  face ::
    The source face handle.

  ppem ::
    The vertical character pixel size.

@return:
  Bit flags (see @FT_GASP_XXX), or @FT_GASP_NO_TABLE if there is no
  'gasp' table in the face.

@note:
  If you want to use the MM functionality of OpenType variation fonts
  (i.e., using @FT_Set_Var_Design_Coordinates and friends), call this
  function **after** setting an instance since the return values can
  change.

@since:
  2.3.0
```

<a id="sym-1818346"></a>

## FT_New_Glyph

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftglyph.h, строка 338 · prototype

```
FT_Error FT_New_Glyph(FT_Library library,FT_Glyph_Format format,FT_Glyph * aglyph)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818347"></a>

## FT_Get_Glyph

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftglyph.h, строка 369 · prototype

```
FT_Error FT_Get_Glyph(FT_GlyphSlot slot,FT_Glyph * aglyph)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818348"></a>

## FT_Glyph_Copy

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftglyph.h, строка 394 · prototype

```
FT_Error FT_Glyph_Copy(FT_Glyph source,FT_Glyph * target)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818349"></a>

## FT_Glyph_Transform

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftglyph.h, строка 426 · prototype

```
FT_Error FT_Glyph_Transform(FT_Glyph glyph,const FT_Matrix * matrix,const FT_Vector * delta)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818350"></a>

## FT_Glyph_Get_CBox

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftglyph.h, строка 548 · prototype

```
void FT_Glyph_Get_CBox(FT_Glyph glyph,FT_UInt bbox_mode,FT_BBox * acbox)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818351"></a>

## FT_Glyph_To_Bitmap

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftglyph.h, строка 658 · prototype

```
FT_Error FT_Glyph_To_Bitmap(FT_Glyph * the_glyph,FT_Render_Mode render_mode,const FT_Vector * origin,FT_Bool destroy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818352"></a>

## FT_Done_Glyph

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftglyph.h, строка 677 · prototype

```
void FT_Done_Glyph(FT_Glyph glyph)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818353"></a>

## FT_Matrix_Multiply

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftglyph.h, строка 715 · prototype

```
void FT_Matrix_Multiply(const FT_Matrix * a,FT_Matrix * b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818354"></a>

## FT_Matrix_Invert

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftglyph.h, строка 735 · prototype

```
FT_Error FT_Matrix_Invert(FT_Matrix * matrix)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818355"></a>

## FT_EXPORT

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftgxval.h, строка 224 · prototype

```
FT_BEGIN_HEADER FT_EXPORT(FT_Error)
```

[Одноимённые определения макроса](macros.md#macro-564)

Комментарий исходника

```
************************************************************************

@function:
   FT_TrueTypeGX_Validate

@description:
   Validate various TrueTypeGX tables to assure that all offsets and
   indices are valid.  The idea is that a higher-level library that
   actually does the text layout can access those tables without error
   checking (which can be quite time consuming).

@input:
   face ::
     A handle to the input face.

   validation_flags ::
     A bit field that specifies the tables to be validated.  See
     @FT_VALIDATE_GXXXX for possible values.

   table_length ::
     The size of the `tables` array.  Normally, @FT_VALIDATE_GX_LENGTH
     should be passed.

@output:
   tables ::
     The array where all validated sfnt tables are stored.  The array
     itself must be allocated by a client.

@return:
  FreeType error code.  0~means success.

@note:
  This function only works with TrueTypeGX fonts, returning an error
  otherwise.

  After use, the application should deallocate the buffers pointed to by
  each `tables` element, by calling @FT_TrueTypeGX_Free.  A `NULL` value
  indicates that the table either doesn't exist in the font, the
  application hasn't asked for validation, or the validator doesn't have
  the ability to validate the sfnt table.
```

<a id="sym-1818356"></a>

## FT_TrueTypeGX_Free

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftgxval.h, строка 251 · prototype

```
void FT_TrueTypeGX_Free(FT_Face face,FT_Bytes table)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818357"></a>

## FT_ClassicKern_Validate

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftgxval.h, строка 317 · prototype

```
FT_Error FT_ClassicKern_Validate(FT_Face face,FT_UInt validation_flags,FT_Bytes * ckern_table)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818358"></a>

## FT_ClassicKern_Free

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftgxval.h, строка 343 · prototype

```
void FT_ClassicKern_Free(FT_Face face,FT_Bytes table)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818359"></a>

## FT_EXPORT

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftgzip.h, строка 90 · prototype

```
FT_BEGIN_HEADER FT_EXPORT(FT_Error)
```

[Одноимённые определения макроса](macros.md#macro-564)

Комментарий исходника

```
************************************************************************

@function:
  FT_Stream_OpenGzip

@description:
  Open a new stream to parse gzip-compressed font files.  This is mainly
  used to support the compressed `*.pcf.gz` fonts that come with
  XFree86.

@input:
  stream ::
    The target embedding stream.

  source ::
    The source stream.

@return:
  FreeType error code.  0~means success.

@note:
  The source stream must be opened _before_ calling this function.

  Calling the internal function `FT_Stream_Close` on the new stream will
  **not** call `FT_Stream_Close` on the source stream.  None of the
  stream objects will be released to the heap.

  This function may return `FT_Err_Unimplemented_Feature` if your build
  of FreeType was not compiled with zlib support.
```

<a id="sym-1818360"></a>

## FT_Gzip_Uncompress

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftgzip.h, строка 137 · prototype

```
FT_Error FT_Gzip_Uncompress(FT_Memory memory,FT_Byte * output,FT_ULong * output_len,const FT_Byte * input,FT_ULong input_len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818361"></a>

## FT_Library_SetLcdFilter

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftlcdfil.h, строка 210 · prototype

```
FT_Error FT_Library_SetLcdFilter(FT_Library library,FT_LcdFilter filter)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818362"></a>

## FT_Library_SetLcdFilterWeights

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftlcdfil.h, строка 246 · prototype

```
FT_Error FT_Library_SetLcdFilterWeights(FT_Library library,unsigned char * weights)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818363"></a>

## FT_Library_SetLcdGeometry

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftlcdfil.h, строка 312 · prototype

```
FT_Error FT_Library_SetLcdGeometry(FT_Library library,FT_Vector sub[3])
```

Реализация для этой записи пока не установлена.

<a id="sym-1818364"></a>

## FT_EXPORT

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftlist.h, строка 94 · prototype

```
FT_BEGIN_HEADER FT_EXPORT(FT_ListNode)
```

[Одноимённые определения макроса](macros.md#macro-564)

Комментарий исходника

```
************************************************************************

@function:
  FT_List_Find

@description:
  Find the list node for a given listed object.

@input:
  list ::
    A pointer to the parent list.
  data ::
    The address of the listed object.

@return:
  List node.  `NULL` if it wasn't found.
```

<a id="sym-1818365"></a>

## FT_List_Add

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftlist.h, строка 114 · prototype

```
void FT_List_Add(FT_List list,FT_ListNode node)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818366"></a>

## FT_List_Insert

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftlist.h, строка 133 · prototype

```
void FT_List_Insert(FT_List list,FT_ListNode node)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818367"></a>

## FT_List_Remove

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftlist.h, строка 155 · prototype

```
void FT_List_Remove(FT_List list,FT_ListNode node)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818368"></a>

## FT_List_Up

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftlist.h, строка 174 · prototype

```
void FT_List_Up(FT_List list,FT_ListNode node)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818369"></a>

## FT_List_Iterate

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftlist.h, строка 223 · prototype

```
FT_Error FT_List_Iterate(FT_List list,FT_List_Iterator iterator,void * user)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818370"></a>

## FT_List_Finalize

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftlist.h, строка 283 · prototype

```
void FT_List_Finalize(FT_List list,FT_List_Destructor destroy,FT_Memory memory,void * user)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818371"></a>

## FT_EXPORT

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftlogging.h, строка 76 · prototype

```
FT_BEGIN_HEADER FT_EXPORT(void)
```

[Одноимённые определения макроса](macros.md#macro-564)

Комментарий исходника

````
************************************************************************

@function:
  FT_Trace_Set_Level

@description:
  Change the levels of tracing components of FreeType at run time.

@input:
  tracing_level ::
    New tracing value.

@example:
  The following call makes FreeType trace everything but the 'memory'
  component.

  ```
  FT_Trace_Set_Level( "any:7 memory:0" );
  ```

@note:
  This function does nothing if compilation option `FT_DEBUG_LOGGING`
  isn't set.

@since:
  2.11
````

<a id="sym-1818372"></a>

## FT_Trace_Set_Default_Level

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftlogging.h, строка 99 · prototype

```
void FT_Trace_Set_Default_Level(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818373"></a>

## FT_Set_Log_Handler

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftlogging.h, строка 153 · prototype

```
void FT_Set_Log_Handler(FT_Custom_Log_Handler handler)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818374"></a>

## FT_Set_Default_Log_Handler

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftlogging.h, строка 174 · prototype

```
void FT_Set_Default_Log_Handler(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818375"></a>

## FT_EXPORT

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftlzw.h, строка 88 · prototype

```
FT_BEGIN_HEADER FT_EXPORT(FT_Error)
```

[Одноимённые определения макроса](macros.md#macro-564)

Комментарий исходника

```
************************************************************************

@function:
  FT_Stream_OpenLZW

@description:
  Open a new stream to parse LZW-compressed font files.  This is mainly
  used to support the compressed `*.pcf.Z` fonts that come with XFree86.

@input:
  stream ::
    The target embedding stream.

  source ::
    The source stream.

@return:
  FreeType error code.  0~means success.

@note:
  The source stream must be opened _before_ calling this function.

  Calling the internal function `FT_Stream_Close` on the new stream will
  **not** call `FT_Stream_Close` on the source stream.  None of the
  stream objects will be released to the heap.

  This function may return `FT_Err_Unimplemented_Feature` if your build
  of FreeType was not compiled with LZW support.
```

<a id="sym-1818376"></a>

## FT_EXPORT

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftmac.h, строка 102 · prototype

```
FT_BEGIN_HEADER FT_EXPORT(FT_Error)
```

[Одноимённые определения макроса](macros.md#macro-564)

Комментарий исходника

````
************************************************************************

@function:
  FT_New_Face_From_FOND

@description:
  Create a new face object from a FOND resource.

@inout:
  library ::
    A handle to the library resource.

@input:
  fond ::
    A FOND resource.

  face_index ::
    Only supported for the -1 'sanity check' special case.

@output:
  aface ::
    A handle to a new face object.

@return:
  FreeType error code.  0~means success.

@example:
  This function can be used to create @FT_Face objects from fonts that
  are installed in the system as follows.

  ```
    fond  = GetResource( 'FOND', fontName );
    error = FT_New_Face_From_FOND( library, fond, 0, &face );
  ```
````

<a id="sym-1818377"></a>

## FT_GetFile_From_Mac_Name

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftmac.h, строка 133 · prototype

```
FT_Error FT_GetFile_From_Mac_Name(const char * fontName,FSSpec * pathSpec,FT_Long * face_index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818378"></a>

## FT_GetFile_From_Mac_ATS_Name

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftmac.h, строка 162 · prototype

```
FT_Error FT_GetFile_From_Mac_ATS_Name(const char * fontName,FSSpec * pathSpec,FT_Long * face_index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818379"></a>

## FT_GetFilePath_From_Mac_ATS_Name

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftmac.h, строка 196 · prototype

```
FT_Error FT_GetFilePath_From_Mac_ATS_Name(const char * fontName,UInt8 * path,UInt32 maxPathSize,FT_Long * face_index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818380"></a>

## FT_New_Face_From_FSSpec

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftmac.h, строка 235 · prototype

```
FT_Error FT_New_Face_From_FSSpec(FT_Library library,const FSSpec * spec,FT_Long face_index,FT_Face * aface)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818381"></a>

## FT_New_Face_From_FSRef

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftmac.h, строка 274 · prototype

```
FT_Error FT_New_Face_From_FSRef(FT_Library library,const FSRef * ref,FT_Long face_index,FT_Face * aface)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818382"></a>

## FT_Get_Multi_Master

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftmm.h, строка 356 · prototype

```
FT_Error FT_Get_Multi_Master(FT_Face face,FT_Multi_Master * amaster)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818383"></a>

## FT_Get_MM_Var

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftmm.h, строка 383 · prototype

```
FT_Error FT_Get_MM_Var(FT_Face face,FT_MM_Var ** amaster)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818384"></a>

## FT_Done_MM_Var

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftmm.h, строка 404 · prototype

```
FT_Error FT_Done_MM_Var(FT_Library library,FT_MM_Var * amaster)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818385"></a>

## FT_Set_MM_Design_Coordinates

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftmm.h, строка 446 · prototype

```
FT_Error FT_Set_MM_Design_Coordinates(FT_Face face,FT_UInt num_coords,FT_Long * coords)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818386"></a>

## FT_Set_Var_Design_Coordinates

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftmm.h, строка 499 · prototype

```
FT_Error FT_Set_Var_Design_Coordinates(FT_Face face,FT_UInt num_coords,FT_Fixed * coords)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818387"></a>

## FT_Get_Var_Design_Coordinates

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftmm.h, строка 539 · prototype

```
FT_Error FT_Get_Var_Design_Coordinates(FT_Face face,FT_UInt num_coords,FT_Fixed * coords)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818388"></a>

## FT_Set_MM_Blend_Coordinates

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftmm.h, строка 591 · prototype

```
FT_Error FT_Set_MM_Blend_Coordinates(FT_Face face,FT_UInt num_coords,FT_Fixed * coords)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818389"></a>

## FT_Get_MM_Blend_Coordinates

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftmm.h, строка 628 · prototype

```
FT_Error FT_Get_MM_Blend_Coordinates(FT_Face face,FT_UInt num_coords,FT_Fixed * coords)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818390"></a>

## FT_Set_Var_Blend_Coordinates

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftmm.h, строка 642 · prototype

```
FT_Error FT_Set_Var_Blend_Coordinates(FT_Face face,FT_UInt num_coords,FT_Fixed * coords)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818391"></a>

## FT_Get_Var_Blend_Coordinates

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftmm.h, строка 659 · prototype

```
FT_Error FT_Get_Var_Blend_Coordinates(FT_Face face,FT_UInt num_coords,FT_Fixed * coords)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818392"></a>

## FT_Set_MM_WeightVector

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftmm.h, строка 709 · prototype

```
FT_Error FT_Set_MM_WeightVector(FT_Face face,FT_UInt len,FT_Fixed * weightvector)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818393"></a>

## FT_Get_MM_WeightVector

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftmm.h, строка 753 · prototype

```
FT_Error FT_Get_MM_WeightVector(FT_Face face,FT_UInt * len,FT_Fixed * weightvector)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818394"></a>

## FT_Get_Var_Axis_Flags

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftmm.h, строка 805 · prototype

```
FT_Error FT_Get_Var_Axis_Flags(FT_MM_Var * master,FT_UInt axis_index,FT_UInt * flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818395"></a>

## FT_Set_Named_Instance

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftmm.h, строка 844 · prototype

```
FT_Error FT_Set_Named_Instance(FT_Face face,FT_UInt instance_index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818396"></a>

## FT_Get_Default_Named_Instance

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftmm.h, строка 879 · prototype

```
FT_Error FT_Get_Default_Named_Instance(FT_Face face,FT_UInt * instance_index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818397"></a>

## FT_Add_Module

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftmodapi.h, строка 276 · prototype

```
FT_Error FT_Add_Module(FT_Library library,const FT_Module_Class * clazz)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818398"></a>

## FT_Get_Module

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftmodapi.h, строка 303 · prototype

```
FT_Module FT_Get_Module(FT_Library library,const char * module_name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818399"></a>

## FT_Remove_Module

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftmodapi.h, строка 330 · prototype

```
FT_Error FT_Remove_Module(FT_Library library,FT_Module module)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818400"></a>

## FT_Property_Set

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftmodapi.h, строка 413 · prototype

```
FT_Error FT_Property_Set(FT_Library library,const FT_String * module_name,const FT_String * property_name,const void * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818401"></a>

## FT_Property_Get

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftmodapi.h, строка 476 · prototype

```
FT_Error FT_Property_Get(FT_Library library,const FT_String * module_name,const FT_String * property_name,void * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818402"></a>

## FT_Set_Default_Properties

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftmodapi.h, строка 523 · prototype

```
void FT_Set_Default_Properties(FT_Library library)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818403"></a>

## FT_Reference_Library

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftmodapi.h, строка 551 · prototype

```
FT_Error FT_Reference_Library(FT_Library library)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818404"></a>

## FT_New_Library

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftmodapi.h, строка 590 · prototype

```
FT_Error FT_New_Library(FT_Memory memory,FT_Library * alibrary)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818405"></a>

## FT_Done_Library

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftmodapi.h, строка 615 · prototype

```
FT_Error FT_Done_Library(FT_Library library)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818406"></a>

## FT_Set_Debug_Hook

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftmodapi.h, строка 699 · prototype

```
void FT_Set_Debug_Hook(FT_Library library,FT_UInt hook_index,FT_DebugHook_Func debug_hook)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818407"></a>

## FT_Add_Default_Modules

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftmodapi.h, строка 719 · prototype

```
void FT_Add_Default_Modules(FT_Library library)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818408"></a>

## FT_Get_TrueType_Engine_Type

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftmodapi.h, строка 797 · prototype

```
FT_TrueTypeEngineType FT_Get_TrueType_Engine_Type(FT_Library library)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818409"></a>

## FT_EXPORT

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftotval.h, строка 163 · prototype

```
FT_BEGIN_HEADER FT_EXPORT(FT_Error)
```

[Одноимённые определения макроса](macros.md#macro-564)

Комментарий исходника

```
************************************************************************

@function:
   FT_OpenType_Validate

@description:
   Validate various OpenType tables to assure that all offsets and
   indices are valid.  The idea is that a higher-level library that
   actually does the text layout can access those tables without error
   checking (which can be quite time consuming).

@input:
   face ::
     A handle to the input face.

   validation_flags ::
     A bit field that specifies the tables to be validated.  See
     @FT_VALIDATE_OTXXX for possible values.

@output:
   BASE_table ::
     A pointer to the BASE table.

   GDEF_table ::
     A pointer to the GDEF table.

   GPOS_table ::
     A pointer to the GPOS table.

   GSUB_table ::
     A pointer to the GSUB table.

   JSTF_table ::
     A pointer to the JSTF table.

@return:
  FreeType error code.  0~means success.

@note:
  This function only works with OpenType fonts, returning an error
  otherwise.

  After use, the application should deallocate the five tables with
  @FT_OpenType_Free.  A `NULL` value indicates that the table either
  doesn't exist in the font, or the application hasn't asked for
  validation.
```

<a id="sym-1818410"></a>

## FT_OpenType_Free

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftotval.h, строка 194 · prototype

```
void FT_OpenType_Free(FT_Face face,FT_Bytes table)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818411"></a>

## FT_EXPORT

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftoutln.h, строка 124 · prototype

```
FT_BEGIN_HEADER FT_EXPORT(FT_Error)
```

[Одноимённые определения макроса](macros.md#macro-564)

Комментарий исходника

```
************************************************************************

@function:
  FT_Outline_Decompose

@description:
  Walk over an outline's structure to decompose it into individual
  segments and Bezier arcs.  This function also emits 'move to'
  operations to indicate the start of new contours in the outline.

@input:
  outline ::
    A pointer to the source target.

  func_interface ::
    A table of 'emitters', i.e., function pointers called during
    decomposition to indicate path operations.

@inout:
  user ::
    A typeless pointer that is passed to each emitter during the
    decomposition.  It can be used to store the state during the
    decomposition.

@return:
  FreeType error code.  0~means success.

@note:
  Degenerate contours, segments, and Bezier arcs may be reported.  In
  most cases, it is best to filter these out before using the outline
  for stroking or other path modification purposes (which may cause
  degenerate segments to become non-degenerate and visible, like when
  stroke caps are used or the path is otherwise outset).  Some glyph
  outlines may contain deliberate degenerate single points for mark
  attachement.

  Similarly, the function returns success for an empty outline also
  (doing nothing, that is, not calling any emitter); if necessary, you
  should filter this out, too.
```

<a id="sym-1818412"></a>

## FT_Outline_New

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftoutln.h, строка 164 · prototype

```
FT_Error FT_Outline_New(FT_Library library,FT_UInt numPoints,FT_Int numContours,FT_Outline * anoutline)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818413"></a>

## FT_Outline_Done

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftoutln.h, строка 193 · prototype

```
FT_Error FT_Outline_Done(FT_Library library,FT_Outline * outline)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818414"></a>

## FT_Outline_Check

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftoutln.h, строка 217 · prototype

```
FT_Error FT_Outline_Check(FT_Outline * outline)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818415"></a>

## FT_Outline_Get_CBox

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftoutln.h, строка 249 · prototype

```
void FT_Outline_Get_CBox(const FT_Outline * outline,FT_BBox * acbox)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818416"></a>

## FT_Outline_Translate

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftoutln.h, строка 273 · prototype

```
void FT_Outline_Translate(const FT_Outline * outline,FT_Pos xOffset,FT_Pos yOffset)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818417"></a>

## FT_Outline_Copy

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftoutln.h, строка 300 · prototype

```
FT_Error FT_Outline_Copy(const FT_Outline * source,FT_Outline * target)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818418"></a>

## FT_Outline_Transform

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftoutln.h, строка 326 · prototype

```
void FT_Outline_Transform(const FT_Outline * outline,const FT_Matrix * matrix)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818419"></a>

## FT_Outline_Embolden

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftoutln.h, строка 376 · prototype

```
FT_Error FT_Outline_Embolden(FT_Outline * outline,FT_Pos strength)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818420"></a>

## FT_Outline_EmboldenXY

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftoutln.h, строка 394 · prototype

```
FT_Error FT_Outline_EmboldenXY(FT_Outline * outline,FT_Pos xstrength,FT_Pos ystrength)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818421"></a>

## FT_Outline_Reverse

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftoutln.h, строка 420 · prototype

```
void FT_Outline_Reverse(FT_Outline * outline)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818422"></a>

## FT_Outline_Get_Bitmap

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftoutln.h, строка 458 · prototype

```
FT_Error FT_Outline_Get_Bitmap(FT_Library library,FT_Outline * outline,const FT_Bitmap * abitmap)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818423"></a>

## FT_Outline_Render

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftoutln.h, строка 496 · prototype

```
FT_Error FT_Outline_Render(FT_Library library,FT_Outline * outline,FT_Raster_Params * params)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818424"></a>

## FT_Outline_Get_Orientation

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftoutln.h, строка 572 · prototype

```
FT_Orientation FT_Outline_Get_Orientation(FT_Outline * outline)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818425"></a>

## FT_EXPORT

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftpfr.h, строка 89 · prototype

```
FT_BEGIN_HEADER FT_EXPORT(FT_Error)
```

[Одноимённые определения макроса](macros.md#macro-564)

Комментарий исходника

```
************************************************************************

@function:
   FT_Get_PFR_Metrics

@description:
   Return the outline and metrics resolutions of a given PFR face.

@input:
   face ::
     Handle to the input face.  It can be a non-PFR face.

@output:
   aoutline_resolution ::
     Outline resolution.  This is equivalent to `face->units_per_EM` for
     non-PFR fonts.  Optional (parameter can be `NULL`).

   ametrics_resolution ::
     Metrics resolution.  This is equivalent to `outline_resolution` for
     non-PFR fonts.  Optional (parameter can be `NULL`).

   ametrics_x_scale ::
     A 16.16 fixed-point number used to scale distance expressed in
     metrics units to device subpixels.  This is equivalent to
     `face->size->x_scale`, but for metrics only.  Optional (parameter
     can be `NULL`).

   ametrics_y_scale ::
     Same as `ametrics_x_scale` but for the vertical direction.
     optional (parameter can be `NULL`).

@return:
   FreeType error code.  0~means success.

@note:
  If the input face is not a PFR, this function will return an error.
  However, in all cases, it will return valid values.
```

<a id="sym-1818426"></a>

## FT_Get_PFR_Kerning

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftpfr.h, строка 133 · prototype

```
FT_Error FT_Get_PFR_Kerning(FT_Face face,FT_UInt left,FT_UInt right,FT_Vector * avector)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818427"></a>

## FT_Get_PFR_Advance

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftpfr.h, строка 167 · prototype

```
FT_Error FT_Get_PFR_Advance(FT_Face face,FT_UInt gindex,FT_Pos * aadvance)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818428"></a>

## FT_Get_Renderer

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftrender.h, строка 192 · prototype

```
FT_Renderer FT_Get_Renderer(FT_Library library,FT_Glyph_Format format)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818429"></a>

## FT_Set_Renderer

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftrender.h, строка 231 · prototype

```
FT_Error FT_Set_Renderer(FT_Library library,FT_Renderer renderer,FT_UInt num_params,FT_Parameter * parameters)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818430"></a>

## FT_EXPORT

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftsizes.h, строка 98 · prototype

```
FT_BEGIN_HEADER FT_EXPORT(FT_Error)
```

[Одноимённые определения макроса](macros.md#macro-564)

Комментарий исходника

```
************************************************************************

@function:
  FT_New_Size

@description:
  Create a new size object from a given face object.

@input:
  face ::
    A handle to a parent face object.

@output:
  asize ::
    A handle to a new size object.

@return:
  FreeType error code.  0~means success.

@note:
  You need to call @FT_Activate_Size in order to select the new size for
  upcoming calls to @FT_Set_Pixel_Sizes, @FT_Set_Char_Size,
  @FT_Load_Glyph, @FT_Load_Char, etc.
```

<a id="sym-1818431"></a>

## FT_Done_Size

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftsizes.h, строка 120 · prototype

```
FT_Error FT_Done_Size(FT_Size size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818432"></a>

## FT_Activate_Size

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftsizes.h, строка 149 · prototype

```
FT_Error FT_Activate_Size(FT_Size size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818433"></a>

## FT_Get_Sfnt_Name_Count

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftsnames.h, строка 140 · prototype

```
FT_UInt FT_Get_Sfnt_Name_Count(FT_Face face)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818434"></a>

## FT_Get_Sfnt_Name

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftsnames.h, строка 181 · prototype

```
FT_Error FT_Get_Sfnt_Name(FT_Face face,FT_UInt idx,FT_SfntName * aname)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818435"></a>

## FT_Get_Sfnt_LangTag

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftsnames.h, строка 259 · prototype

```
FT_Error FT_Get_Sfnt_LangTag(FT_Face face,FT_UInt langID,FT_SfntLangTag * alangTag)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818436"></a>

## FT_Outline_GetInsideBorder

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftstroke.h, строка 225 · prototype

```
FT_StrokerBorder FT_Outline_GetInsideBorder(FT_Outline * outline)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818437"></a>

## FT_Outline_GetOutsideBorder

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftstroke.h, строка 246 · prototype

```
FT_StrokerBorder FT_Outline_GetOutsideBorder(FT_Outline * outline)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818438"></a>

## FT_Stroker_New

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftstroke.h, строка 269 · prototype

```
FT_Error FT_Stroker_New(FT_Library library,FT_Stroker * astroker)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818439"></a>

## FT_Stroker_Set

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftstroke.h, строка 310 · prototype

```
void FT_Stroker_Set(FT_Stroker stroker,FT_Fixed radius,FT_Stroker_LineCap line_cap,FT_Stroker_LineJoin line_join,FT_Fixed miter_limit)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818440"></a>

## FT_Stroker_Rewind

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftstroke.h, строка 332 · prototype

```
void FT_Stroker_Rewind(FT_Stroker stroker)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818441"></a>

## FT_Stroker_ParseOutline

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftstroke.h, строка 369 · prototype

```
FT_Error FT_Stroker_ParseOutline(FT_Stroker stroker,FT_Outline * outline,FT_Bool opened)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818442"></a>

## FT_Stroker_BeginSubPath

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftstroke.h, строка 400 · prototype

```
FT_Error FT_Stroker_BeginSubPath(FT_Stroker stroker,FT_Vector * to,FT_Bool open)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818443"></a>

## FT_Stroker_EndSubPath

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftstroke.h, строка 426 · prototype

```
FT_Error FT_Stroker_EndSubPath(FT_Stroker stroker)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818444"></a>

## FT_Stroker_LineTo

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftstroke.h, строка 453 · prototype

```
FT_Error FT_Stroker_LineTo(FT_Stroker stroker,FT_Vector * to)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818445"></a>

## FT_Stroker_ConicTo

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftstroke.h, строка 484 · prototype

```
FT_Error FT_Stroker_ConicTo(FT_Stroker stroker,FT_Vector * control,FT_Vector * to)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818446"></a>

## FT_Stroker_CubicTo

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftstroke.h, строка 519 · prototype

```
FT_Error FT_Stroker_CubicTo(FT_Stroker stroker,FT_Vector * control1,FT_Vector * control2,FT_Vector * to)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818447"></a>

## FT_Stroker_GetBorderCounts

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftstroke.h, строка 565 · prototype

```
FT_Error FT_Stroker_GetBorderCounts(FT_Stroker stroker,FT_StrokerBorder border,FT_UInt * anum_points,FT_UInt * anum_contours)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818448"></a>

## FT_Stroker_ExportBorder

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftstroke.h, строка 609 · prototype

```
void FT_Stroker_ExportBorder(FT_Stroker stroker,FT_StrokerBorder border,FT_Outline * outline)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818449"></a>

## FT_Stroker_GetCounts

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftstroke.h, строка 639 · prototype

```
FT_Error FT_Stroker_GetCounts(FT_Stroker stroker,FT_UInt * anum_points,FT_UInt * anum_contours)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818450"></a>

## FT_Stroker_Export

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftstroke.h, строка 664 · prototype

```
void FT_Stroker_Export(FT_Stroker stroker,FT_Outline * outline)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818451"></a>

## FT_Stroker_Done

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftstroke.h, строка 681 · prototype

```
void FT_Stroker_Done(FT_Stroker stroker)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818452"></a>

## FT_Glyph_Stroke

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftstroke.h, строка 715 · prototype

```
FT_Error FT_Glyph_Stroke(FT_Glyph * pglyph,FT_Stroker stroker,FT_Bool destroy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818453"></a>

## FT_Glyph_StrokeBorder

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftstroke.h, строка 756 · prototype

```
FT_Error FT_Glyph_StrokeBorder(FT_Glyph * pglyph,FT_Stroker stroker,FT_Bool inside,FT_Bool destroy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818454"></a>

## FT_EXPORT

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftsynth.h, строка 68 · prototype

```
FT_BEGIN_HEADER FT_EXPORT(void)
```

[Одноимённые определения макроса](macros.md#macro-564)

Комментарий исходника

```
You can also call @FT_Outline_Get_CBox to get precise values.
```

<a id="sym-1818455"></a>

## FT_GlyphSlot_AdjustWeight

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftsynth.h, строка 78 · prototype

```
void FT_GlyphSlot_AdjustWeight(FT_GlyphSlot slot,FT_Fixed xdelta,FT_Fixed ydelta)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818456"></a>

## FT_GlyphSlot_Oblique

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftsynth.h, строка 85 · prototype

```
void FT_GlyphSlot_Oblique(FT_GlyphSlot slot)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818457"></a>

## FT_GlyphSlot_Slant

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftsynth.h, строка 92 · prototype

```
void FT_GlyphSlot_Slant(FT_GlyphSlot slot,FT_Fixed xslant,FT_Fixed yslant)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818458"></a>

## FT_Sin

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/fttrigon.h, строка 124 · prototype

```
FT_Fixed FT_Sin(FT_Angle angle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818459"></a>

## FT_Cos

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/fttrigon.h, строка 148 · prototype

```
FT_Fixed FT_Cos(FT_Angle angle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818460"></a>

## FT_Tan

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/fttrigon.h, строка 168 · prototype

```
FT_Fixed FT_Tan(FT_Angle angle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818461"></a>

## FT_Atan2

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/fttrigon.h, строка 192 · prototype

```
FT_Angle FT_Atan2(FT_Fixed x,FT_Fixed y)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818462"></a>

## FT_Angle_Diff

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/fttrigon.h, строка 217 · prototype

```
FT_Angle FT_Angle_Diff(FT_Angle angle1,FT_Angle angle2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818463"></a>

## FT_Vector_Unit

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/fttrigon.h, строка 244 · prototype

```
void FT_Vector_Unit(FT_Vector * vec,FT_Angle angle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818464"></a>

## FT_Vector_Rotate

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/fttrigon.h, строка 266 · prototype

```
void FT_Vector_Rotate(FT_Vector * vec,FT_Angle angle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818465"></a>

## FT_Vector_Length

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/fttrigon.h, строка 288 · prototype

```
FT_Fixed FT_Vector_Length(FT_Vector * vec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818466"></a>

## FT_Vector_Polarize

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/fttrigon.h, строка 312 · prototype

```
void FT_Vector_Polarize(FT_Vector * vec,FT_Fixed * length,FT_Angle * angle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818467"></a>

## FT_Vector_From_Polar

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/fttrigon.h, строка 338 · prototype

```
void FT_Vector_From_Polar(FT_Vector * vec,FT_Fixed length,FT_Angle angle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818468"></a>

## FT_Get_WinFNT_Header

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/ftwinfnt.h, строка 259 · prototype

```
FT_Error FT_Get_WinFNT_Header(FT_Face face,FT_WinFNT_HeaderRec * aheader)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818469"></a>

## FT_MulFix_64

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/ftcalc.h, строка 91 · function

```
FT_BEGIN_HEADER FT_Long FT_MulFix_64(FT_Long a,FT_Long b)
```

AST · строки 91–100

```
94 Объявляет — FT_Int64 ab = MUL_INT64( a, b );
97 Записывает в ab значение ADD_INT64( ab, 0x8000 + ( ab >> 63 ) )
99 Возвращает (FT_Long)( ab >> 16 )
```

<a id="sym-1818470"></a>

## FT_MulDiv_No_Round

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/ftcalc.h, строка 247 · prototype

```
FT_Long FT_MulDiv_No_Round(FT_Long a,FT_Long b,FT_Long c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818471"></a>

## FT_Matrix_Multiply_Scaled

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/ftcalc.h, строка 260 · prototype

```
void FT_Matrix_Multiply_Scaled(const FT_Matrix * a,FT_Matrix * b,FT_Long scaling)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818472"></a>

## FT_Matrix_Check

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/ftcalc.h, строка 277 · prototype

```
FT_Bool FT_Matrix_Check(const FT_Matrix * matrix)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818473"></a>

## FT_Vector_Transform_Scaled

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/ftcalc.h, строка 285 · prototype

```
void FT_Vector_Transform_Scaled(FT_Vector * vector,const FT_Matrix * matrix,FT_Long scaling)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818474"></a>

## FT_Vector_NormLen

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/ftcalc.h, строка 299 · prototype

```
FT_UInt32 FT_Vector_NormLen(FT_Vector * vector)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818475"></a>

## ft_corner_orientation

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/ftcalc.h, строка 309 · prototype

```
FT_Int ft_corner_orientation(FT_Pos in_x,FT_Pos in_y,FT_Pos out_x,FT_Pos out_y)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818476"></a>

## ft_corner_is_flat

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/ftcalc.h, строка 321 · prototype

```
FT_Int ft_corner_is_flat(FT_Pos in_x,FT_Pos in_y,FT_Pos out_x,FT_Pos out_y)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818477"></a>

## FT_MSB_i386

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/ftcalc.h, строка 368 · function

```
FT_Int32 FT_MSB_i386(FT_UInt32 x)
```

AST · строки 368–376

```
370 Объявляет — unsigned long where;
373 Вызывает _BitScanReverse( &where, x )
375 Возвращает (FT_Int32)where
```

<a id="sym-1818478"></a>

## FT_MSB_i386

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/ftcalc.h, строка 385 · prototype

```
FT_Int32 FT_MSB_i386(FT_UInt32 x)
```

[Разбор связанной реализации](symbols-1819.md#sym-1818477)

<a id="sym-1818479"></a>

## FT_MSB

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/ftcalc.h, строка 425 · prototype

```
FT_Int FT_MSB(FT_UInt32 z)
```

[Одноимённые определения макроса](macros.md#macro-565)

<a id="sym-1818480"></a>

## FT_Hypot

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/ftcalc.h, строка 435 · prototype

```
FT_Fixed FT_Hypot(FT_Fixed x,FT_Fixed y)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818481"></a>

## FT_SqrtFixed

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/ftcalc.h, строка 459 · prototype

```
FT_UInt32 FT_SqrtFixed(FT_UInt32 x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818482"></a>

## FT_Trace_Get_Count

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/ftdebug.h, строка 185 · prototype

```
FT_Int FT_Trace_Get_Count(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818483"></a>

## FT_Trace_Get_Name

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/ftdebug.h, строка 209 · prototype

```
const char * FT_Trace_Get_Name(FT_Int idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818484"></a>

## FT_Trace_Disable

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/ftdebug.h, строка 222 · prototype

```
void FT_Trace_Disable(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818485"></a>

## FT_Trace_Enable

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/ftdebug.h, строка 235 · prototype

```
void FT_Trace_Enable(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818486"></a>

## FT_Message

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/ftdebug.h, строка 346 · prototype

```
void FT_Message(const char * fmt,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818487"></a>

## FT_Panic

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/ftdebug.h, строка 351 · prototype

```
void FT_Panic(const char * fmt,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818488"></a>

## FT_Throw

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/ftdebug.h, строка 356 · prototype

```
int FT_Throw(FT_Error error,int line,const char * file)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818489"></a>

## ft_debug_init

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/ftdebug.h, строка 364 · prototype

```
void ft_debug_init(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818490"></a>

## ft_log_handler

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/ftdebug.h, строка 376 · prototype

```
void ft_log_handler(const struct dlg_origin * origin,const char * string,void * data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818491"></a>

## ft_logging_init

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/ftdebug.h, строка 403 · prototype

```
void ft_logging_init(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818492"></a>

## ft_logging_deinit

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/ftdebug.h, строка 406 · prototype

```
void ft_logging_deinit(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818493"></a>

## ft_add_tag

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/ftdebug.h, строка 417 · prototype

```
void ft_add_tag(const char * tag)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818494"></a>

## ft_remove_tag

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/ftdebug.h, строка 420 · prototype

```
void ft_remove_tag(const char * tag)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818495"></a>

## FT_Logging_Callback

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/ftdebug.h, строка 431 · prototype

```
void FT_Logging_Callback(const char * fmt,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818496"></a>

## FT_GlyphLoader_New

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/ftgloadr.h, строка 79 · prototype

```
FT_Error FT_GlyphLoader_New(FT_Memory memory,FT_GlyphLoader * aloader)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818497"></a>

## FT_GlyphLoader_CreateExtra

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/ftgloadr.h, строка 84 · prototype

```
FT_Error FT_GlyphLoader_CreateExtra(FT_GlyphLoader loader)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818498"></a>

## FT_GlyphLoader_Done

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/ftgloadr.h, строка 88 · prototype

```
void FT_GlyphLoader_Done(FT_GlyphLoader loader)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818499"></a>

## FT_GlyphLoader_Reset

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/ftgloadr.h, строка 92 · prototype

```
void FT_GlyphLoader_Reset(FT_GlyphLoader loader)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818500"></a>

## FT_GlyphLoader_Rewind

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/ftgloadr.h, строка 96 · prototype

```
void FT_GlyphLoader_Rewind(FT_GlyphLoader loader)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818501"></a>

## FT_GlyphLoader_CheckPoints

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/ftgloadr.h, строка 101 · prototype

```
FT_Error FT_GlyphLoader_CheckPoints(FT_GlyphLoader loader,FT_UInt n_points,FT_UInt n_contours)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818502"></a>

## FT_GlyphLoader_CheckSubGlyphs

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/ftgloadr.h, строка 130 · prototype

```
FT_Error FT_GlyphLoader_CheckSubGlyphs(FT_GlyphLoader loader,FT_UInt n_subs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818503"></a>

## FT_GlyphLoader_Prepare

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/ftgloadr.h, строка 135 · prototype

```
void FT_GlyphLoader_Prepare(FT_GlyphLoader loader)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818504"></a>

## FT_GlyphLoader_Add

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/ftgloadr.h, строка 139 · prototype

```
void FT_GlyphLoader_Add(FT_GlyphLoader loader)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818505"></a>

## ft_hash_str_init

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/fthash.h, строка 95 · prototype

```
FT_Error ft_hash_str_init(FT_Hash hash,FT_Memory memory)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818506"></a>

## ft_hash_num_init

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/fthash.h, строка 99 · prototype

```
FT_Error ft_hash_num_init(FT_Hash hash,FT_Memory memory)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818507"></a>

## ft_hash_str_free

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/fthash.h, строка 103 · prototype

```
void ft_hash_str_free(FT_Hash hash,FT_Memory memory)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818508"></a>

## ft_hash_str_insert

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/fthash.h, строка 109 · prototype

```
FT_Error ft_hash_str_insert(const char * key,size_t data,FT_Hash hash,FT_Memory memory)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818509"></a>

## ft_hash_num_insert

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/fthash.h, строка 115 · prototype

```
FT_Error ft_hash_num_insert(FT_Int num,size_t data,FT_Hash hash,FT_Memory memory)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818510"></a>

## ft_hash_str_insert_no_overwrite

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/fthash.h, строка 121 · prototype

```
FT_Error ft_hash_str_insert_no_overwrite(const char * key,size_t data,FT_Hash hash,FT_Memory memory)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818511"></a>

## ft_hash_num_insert_no_overwrite

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/fthash.h, строка 127 · prototype

```
FT_Error ft_hash_num_insert_no_overwrite(FT_Int num,size_t data,FT_Hash hash,FT_Memory memory)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818512"></a>

## ft_hash_str_lookup

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/fthash.h, строка 133 · prototype

```
size_t * ft_hash_str_lookup(const char * key,FT_Hash hash)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818513"></a>

## ft_hash_num_lookup

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/fthash.h, строка 137 · prototype

```
size_t * ft_hash_num_lookup(FT_Int num,FT_Hash hash)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818514"></a>

## ft_hash_num_iterator

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/fthash.h, строка 141 · prototype

```
FT_Bool ft_hash_num_iterator(FT_UInt * idx,FT_Int * key,size_t * value,FT_Hash hash)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818515"></a>

## ft_hash_str_iterator

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/fthash.h, строка 147 · prototype

```
FT_Bool ft_hash_str_iterator(FT_UInt * idx,const char ** key,size_t * value,FT_Hash hash)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818516"></a>

## ft_mem_alloc

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/ftmemory.h, строка 127 · prototype

```
FT_Pointer ft_mem_alloc(FT_Memory memory,FT_Long size,FT_Error * p_error)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818517"></a>

## ft_mem_qalloc

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/ftmemory.h, строка 132 · prototype

```
FT_Pointer ft_mem_qalloc(FT_Memory memory,FT_Long size,FT_Error * p_error)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818518"></a>

## ft_mem_realloc

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/ftmemory.h, строка 137 · prototype

```
FT_Pointer ft_mem_realloc(FT_Memory memory,FT_Long item_size,FT_Long cur_count,FT_Long new_count,void * block,FT_Error * p_error)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818519"></a>

## ft_mem_qrealloc

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/ftmemory.h, строка 145 · prototype

```
FT_Pointer ft_mem_qrealloc(FT_Memory memory,FT_Long item_size,FT_Long cur_count,FT_Long new_count,void * block,FT_Error * p_error)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818520"></a>

## ft_mem_free

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/ftmemory.h, строка 153 · prototype

```
void ft_mem_free(FT_Memory memory,const void * P)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818521"></a>

## ft_mem_strdup

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/ftmemory.h, строка 357 · prototype

```
FT_Pointer ft_mem_strdup(FT_Memory memory,const char * str,FT_Error * p_error)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818522"></a>

## ft_mem_dup

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/ftmemory.h, строка 362 · prototype

```
FT_Pointer ft_mem_dup(FT_Memory memory,const void * address,FT_ULong size,FT_Error * p_error)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818523"></a>

## ft_mem_strcpyn

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/ftmemory.h, строка 388 · prototype

```
FT_Int ft_mem_strcpyn(char * dst,const char * src,FT_ULong size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818524"></a>

## FT_CMap_New

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/ftobjs.h, строка 262 · prototype

```
FT_Error FT_CMap_New(FT_CMap_Class clazz,FT_Pointer init_data,FT_CharMap charmap,FT_CMap * acmap)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818525"></a>

## FT_CMap_Done

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/ftobjs.h, строка 269 · prototype

```
void FT_CMap_Done(FT_CMap cmap)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818526"></a>

## ft_lcd_padding

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/ftobjs.h, строка 274 · prototype

```
void ft_lcd_padding(FT_BBox * cbox,FT_GlyphSlot slot,FT_Render_Mode mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818527"></a>

## find_unicode_charmap

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/ftobjs.h, строка 297 · prototype

```
FT_Error find_unicode_charmap(FT_Face face)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818528"></a>

## ft_lcd_filter_fir

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/ftobjs.h, строка 308 · prototype

```
void ft_lcd_filter_fir(FT_Bitmap * bitmap,FT_LcdFiveTapFilter weights)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818529"></a>

## FT_Get_Module_Interface

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/ftobjs.h, строка 587 · prototype

```
const void * FT_Get_Module_Interface(FT_Library library,const char * mod_name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818530"></a>

## ft_module_get_service

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/ftobjs.h, строка 591 · prototype

```
FT_Pointer ft_module_get_service(FT_Module module,const char * service_id,FT_Bool global)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818531"></a>

## ft_property_string_set

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/ftobjs.h, строка 597 · prototype

```
FT_Error ft_property_string_set(FT_Library library,const FT_String * module_name,const FT_String * property_name,FT_String * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818532"></a>

## FT_New_GlyphSlot

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/ftobjs.h, строка 652 · prototype

```
FT_Error FT_New_GlyphSlot(FT_Face face,FT_GlyphSlot * aslot)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818533"></a>

## FT_Done_GlyphSlot

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/ftobjs.h, строка 671 · prototype

```
void FT_Done_GlyphSlot(FT_GlyphSlot slot)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818534"></a>

## FT_Select_Metrics

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/ftobjs.h, строка 688 · prototype

```
void FT_Select_Metrics(FT_Face face,FT_ULong strike_index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818535"></a>

## FT_Request_Metrics

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/ftobjs.h, строка 694 · prototype

```
FT_Error FT_Request_Metrics(FT_Face face,FT_Size_Request req)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818536"></a>

## FT_Match_Size

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/ftobjs.h, строка 700 · prototype

```
FT_Error FT_Match_Size(FT_Face face,FT_Size_Request req,FT_Bool ignore_width,FT_ULong * size_index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818537"></a>

## ft_synthesize_vertical_metrics

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/ftobjs.h, строка 709 · prototype

```
void ft_synthesize_vertical_metrics(FT_Glyph_Metrics * metrics,FT_Pos advance)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818538"></a>

## ft_glyphslot_free_bitmap

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/ftobjs.h, строка 716 · prototype

```
void ft_glyphslot_free_bitmap(FT_GlyphSlot slot)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818539"></a>

## ft_glyphslot_preset_bitmap

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/ftobjs.h, строка 722 · prototype

```
FT_Bool ft_glyphslot_preset_bitmap(FT_GlyphSlot slot,FT_Render_Mode mode,const FT_Vector * origin)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818540"></a>

## ft_glyphslot_alloc_bitmap

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/ftobjs.h, строка 728 · prototype

```
FT_Error ft_glyphslot_alloc_bitmap(FT_GlyphSlot slot,FT_ULong size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818541"></a>

## ft_glyphslot_set_bitmap

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/ftobjs.h, строка 735 · prototype

```
void ft_glyphslot_set_bitmap(FT_GlyphSlot slot,FT_Byte * buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818542"></a>

## FT_Lookup_Renderer

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/ftobjs.h, строка 940 · prototype

```
FT_Renderer FT_Lookup_Renderer(FT_Library library,FT_Glyph_Format format,FT_ListNode * node)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818543"></a>

## FT_Render_Glyph_Internal

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/ftobjs.h, строка 945 · prototype

```
FT_Error FT_Render_Glyph_Internal(FT_Library library,FT_GlyphSlot slot,FT_Render_Mode render_mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818544"></a>

## FT_New_Memory

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/ftobjs.h, строка 977 · prototype

```
FT_Memory FT_New_Memory(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818545"></a>

## FT_Done_Memory

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/ftobjs.h, строка 993 · prototype

```
void FT_Done_Memory(FT_Memory memory)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818546"></a>

## FT_BASE_CALLBACK

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/ftpsprop.h, строка 29 · prototype

```
FT_BEGIN_HEADER FT_BASE_CALLBACK(FT_Error)
```

[Одноимённые определения макроса](macros.md#macro-563)

<a id="sym-1818547"></a>

## ps_property_get

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/ftpsprop.h, строка 36 · prototype

```
FT_Error ps_property_get(FT_Module module,const char * property_name,void * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818548"></a>

## FT_Raccess_Guess

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/ftrfork.h, строка 134 · prototype

```
void FT_Raccess_Guess(FT_Library library,FT_Stream stream,char * base_name,char ** new_names,FT_Long * offsets,FT_Error * errors)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818549"></a>

## FT_Raccess_Get_HeaderInfo

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/ftrfork.h, строка 174 · prototype

```
FT_Error FT_Raccess_Get_HeaderInfo(FT_Library library,FT_Stream stream,FT_Long rfork_offset,FT_Long * map_offset,FT_Long * rdata_pos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818550"></a>

## FT_Raccess_Get_DataOffsets

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/ftrfork.h, строка 230 · prototype

```
FT_Error FT_Raccess_Get_DataOffsets(FT_Library library,FT_Stream stream,FT_Long map_offset,FT_Long rdata_pos,FT_Long tag,FT_Bool sort_by_res_id,FT_Long ** offsets,FT_Long * count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818551"></a>

## ft_service_list_lookup

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/ftserv.h, строка 364 · prototype

```
FT_Pointer ft_service_list_lookup(FT_ServiceDesc service_descriptors,const char * service_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818552"></a>

## FT_Stream_Open

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/ftstream.h, строка 353 · prototype

```
FT_Error FT_Stream_Open(FT_Stream stream,const char * filepathname)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818553"></a>

## FT_Stream_New

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/ftstream.h, строка 361 · prototype

```
FT_Error FT_Stream_New(FT_Library library,const FT_Open_Args * args,FT_Stream * astream)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818554"></a>

## FT_Stream_Free

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/ftstream.h, строка 367 · prototype

```
void FT_Stream_Free(FT_Stream stream,FT_Int external)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818555"></a>

## FT_Stream_OpenMemory

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/ftstream.h, строка 372 · prototype

```
void FT_Stream_OpenMemory(FT_Stream stream,const FT_Byte * base,FT_ULong size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818556"></a>

## FT_Stream_Close

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/ftstream.h, строка 378 · prototype

```
void FT_Stream_Close(FT_Stream stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818557"></a>

## FT_Stream_Seek

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/ftstream.h, строка 383 · prototype

```
FT_Error FT_Stream_Seek(FT_Stream stream,FT_ULong pos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818558"></a>

## FT_Stream_Skip

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/ftstream.h, строка 388 · prototype

```
FT_Error FT_Stream_Skip(FT_Stream stream,FT_Long distance)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818559"></a>

## FT_Stream_Pos

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/ftstream.h, строка 393 · prototype

```
FT_ULong FT_Stream_Pos(FT_Stream stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818560"></a>

## FT_Stream_Read

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/ftstream.h, строка 398 · prototype

```
FT_Error FT_Stream_Read(FT_Stream stream,FT_Byte * buffer,FT_ULong count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818561"></a>

## FT_Stream_ReadAt

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/ftstream.h, строка 404 · prototype

```
FT_Error FT_Stream_ReadAt(FT_Stream stream,FT_ULong pos,FT_Byte * buffer,FT_ULong count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818562"></a>

## FT_Stream_TryRead

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/ftstream.h, строка 412 · prototype

```
FT_ULong FT_Stream_TryRead(FT_Stream stream,FT_Byte * buffer,FT_ULong count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818563"></a>

## FT_Stream_EnterFrame

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/ftstream.h, строка 427 · prototype

```
FT_Error FT_Stream_EnterFrame(FT_Stream stream,FT_ULong count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818564"></a>

## FT_Stream_ExitFrame

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/ftstream.h, строка 432 · prototype

```
void FT_Stream_ExitFrame(FT_Stream stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818565"></a>

## FT_Stream_ExtractFrame

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/ftstream.h, строка 447 · prototype

```
FT_Error FT_Stream_ExtractFrame(FT_Stream stream,FT_ULong count,FT_Byte ** pbytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818566"></a>

## FT_Stream_ReleaseFrame

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/ftstream.h, строка 453 · prototype

```
void FT_Stream_ReleaseFrame(FT_Stream stream,FT_Byte ** pbytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818567"></a>

## FT_Stream_GetByte

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/ftstream.h, строка 459 · prototype

```
FT_Byte FT_Stream_GetByte(FT_Stream stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818568"></a>

## FT_Stream_GetUShort

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/ftstream.h, строка 463 · prototype

```
FT_UInt16 FT_Stream_GetUShort(FT_Stream stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818569"></a>

## FT_Stream_GetUOffset

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/ftstream.h, строка 467 · prototype

```
FT_UInt32 FT_Stream_GetUOffset(FT_Stream stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818570"></a>

## FT_Stream_GetULong

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/ftstream.h, строка 471 · prototype

```
FT_UInt32 FT_Stream_GetULong(FT_Stream stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818571"></a>

## FT_Stream_GetUShortLE

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/ftstream.h, строка 475 · prototype

```
FT_UInt16 FT_Stream_GetUShortLE(FT_Stream stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818572"></a>

## FT_Stream_GetULongLE

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/ftstream.h, строка 479 · prototype

```
FT_UInt32 FT_Stream_GetULongLE(FT_Stream stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818573"></a>

## FT_Stream_ReadByte

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/ftstream.h, строка 484 · prototype

```
FT_Byte FT_Stream_ReadByte(FT_Stream stream,FT_Error * error)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818574"></a>

## FT_Stream_ReadUShort

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/ftstream.h, строка 489 · prototype

```
FT_UInt16 FT_Stream_ReadUShort(FT_Stream stream,FT_Error * error)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818575"></a>

## FT_Stream_ReadUOffset

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/ftstream.h, строка 494 · prototype

```
FT_ULong FT_Stream_ReadUOffset(FT_Stream stream,FT_Error * error)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818576"></a>

## FT_Stream_ReadULong

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/ftstream.h, строка 499 · prototype

```
FT_UInt32 FT_Stream_ReadULong(FT_Stream stream,FT_Error * error)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818577"></a>

## FT_Stream_ReadUShortLE

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/ftstream.h, строка 504 · prototype

```
FT_UInt16 FT_Stream_ReadUShortLE(FT_Stream stream,FT_Error * error)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818578"></a>

## FT_Stream_ReadULongLE

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/ftstream.h, строка 509 · prototype

```
FT_UInt32 FT_Stream_ReadULongLE(FT_Stream stream,FT_Error * error)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818579"></a>

## FT_Stream_ReadFields

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/ftstream.h, строка 515 · prototype

```
FT_Error FT_Stream_ReadFields(FT_Stream stream,const FT_Frame_Field * fields,void * structure)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818580"></a>

## ft_validator_init

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/ftvalid.h, строка 108 · prototype

```
void ft_validator_init(FT_Validator valid,const FT_Byte * base,const FT_Byte * limit,FT_ValidationLevel level)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818581"></a>

## ft_validator_run

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/ftvalid.h, строка 116 · prototype

```
FT_Int ft_validator_run(FT_Validator valid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818582"></a>

## ft_validator_error

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/ftvalid.h, строка 123 · prototype

```
void ft_validator_error(FT_Validator valid,FT_Error error)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818583"></a>

## FT_DEFINE_SERVICE

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/services/svbdf.h, строка 42 · function

```
FT_DEFINE_SERVICE(BDF)
```

AST · строки 42–46

```
44 Объявляет — FT_BDF_GetCharsetIdFunc get_charset_id;
45 Объявляет — FT_BDF_GetPropertyFunc get_property;
```

<a id="sym-1818584"></a>

## FT_DEFINE_SERVICE

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/services/svcfftl.h, строка 58 · function

```
FT_DEFINE_SERVICE(CFFLoad)
```

AST · строки 58–65

```
60 Объявляет — FT_Get_Standard_Encoding_Func get_standard_encoding;
61 Объявляет — FT_Load_Private_Dict_Func load_private_dict;
62 Объявляет — FT_FD_Select_Get_Func fd_select_get;
63 Объявляет — FT_Blend_Check_Vector_Func blend_check_vector;
64 Объявляет — FT_Blend_Build_Vector_Func blend_build_vector;
```

<a id="sym-1818585"></a>

## FT_DEFINE_SERVICE

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/services/svcid.h, строка 43 · function

```
FT_DEFINE_SERVICE(CID)
```

AST · строки 43–48

```
45 Объявляет — FT_CID_GetRegistryOrderingSupplementFunc get_ros;
46 Объявляет — FT_CID_GetIsInternallyCIDKeyedFunc get_is_cid;
47 Объявляет — FT_CID_GetCIDFromGlyphIndexFunc get_cid_from_glyph_index;
```

<a id="sym-1818586"></a>

## FT_DEFINE_SERVICE

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/services/svgldict.h, строка 48 · function

```
FT_DEFINE_SERVICE(GlyphDict)
```

AST · строки 48–52

```
50 Объявляет — FT_GlyphDict_GetNameFunc get_name;
51 Объявляет — FT_GlyphDict_NameIndexFunc name_index;
```

<a id="sym-1818587"></a>

## FT_DEFINE_SERVICE

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/services/svgxval.h, строка 53 · function

```
FT_DEFINE_SERVICE(GXvalidate)
```

AST · строки 53–56

```
55 Объявляет — gxv_validate_func validate;
```

<a id="sym-1818588"></a>

## FT_DEFINE_SERVICE

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/services/svgxval.h, строка 58 · function

```
FT_DEFINE_SERVICE(CKERNvalidate)
```

AST · строки 58–61

```
60 Объявляет — ckern_validate_func validate;
```

<a id="sym-1818589"></a>

## FT_DEFINE_SERVICE

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/services/svkern.h, строка 37 · function

```
FT_DEFINE_SERVICE(Kerning)
```

AST · строки 37–40

```
39 Объявляет — FT_Kerning_TrackGetFunc get_track;
```

<a id="sym-1818590"></a>

## FT_DEFINE_SERVICE

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/services/svmetric.h, строка 84 · function

```
FT_DEFINE_SERVICE(MetricsVariations)
```

AST · строки 84–97

```
86 Объявляет — FT_HAdvance_Adjust_Func hadvance_adjust;
87 Объявляет — FT_LSB_Adjust_Func lsb_adjust;
88 Объявляет — FT_RSB_Adjust_Func rsb_adjust;
90 Объявляет — FT_VAdvance_Adjust_Func vadvance_adjust;
91 Объявляет — FT_TSB_Adjust_Func tsb_adjust;
92 Объявляет — FT_BSB_Adjust_Func bsb_adjust;
93 Объявляет — FT_VOrg_Adjust_Func vorg_adjust;
95 Объявляет — FT_Metrics_Adjust_Func metrics_adjust;
96 Объявляет — FT_Size_Reset_Func size_reset;
```

<a id="sym-1818591"></a>

## FT_DEFINE_SERVICE

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/services/svmm.h, строка 135 · function

```
FT_DEFINE_SERVICE(MultiMasters)
```

AST · строки 135–158

```
137 Объявляет — FT_Get_MM_Func get_mm;
138 Объявляет — FT_Set_MM_Design_Func set_mm_design;
139 Объявляет — FT_Set_MM_Blend_Func set_mm_blend;
140 Объявляет — FT_Get_MM_Blend_Func get_mm_blend;
141 Объявляет — FT_Get_MM_Var_Func get_mm_var;
142 Объявляет — FT_Set_Var_Design_Func set_var_design;
143 Объявляет — FT_Get_Var_Design_Func get_var_design;
144 Объявляет — FT_Set_Named_Instance_Func set_named_instance;
145 Объявляет — FT_Get_Default_Named_Instance_Func get_default_named_instance;
146 Объявляет — FT_Set_MM_WeightVector_Func set_mm_weightvector;
147 Объявляет — FT_Get_MM_WeightVector_Func get_mm_weightvector;
150 Объявляет — FT_Construct_PS_Name_Func construct_ps_name;
151 Объявляет — FT_Var_Load_Delta_Set_Idx_Map_Func load_delta_set_idx_map;
152 Объявляет — FT_Var_Load_Item_Var_Store_Func load_item_var_store;
153 Объявляет — FT_Var_Get_Item_Delta_Func get_item_delta;
154 Объявляет — FT_Var_Done_Item_Var_Store_Func done_item_var_store;
155 Объявляет — FT_Var_Done_Delta_Set_Idx_Map_Func done_delta_set_idx_map;
156 Объявляет — FT_Get_Var_Blend_Func get_var_blend;
157 Объявляет — FT_Done_Blend_Func done_blend;
```

<a id="sym-1818592"></a>

## FT_DEFINE_SERVICE

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/services/svotval.h, строка 41 · function

```
FT_DEFINE_SERVICE(OTvalidate)
```

AST · строки 41–44

```
43 Объявляет — otv_validate_func validate;
```

<a id="sym-1818593"></a>

## FT_DEFINE_SERVICE

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/services/svpfr.h, строка 51 · function

```
FT_DEFINE_SERVICE(PfrMetrics)
```

AST · строки 51–57

```
53 Объявляет — FT_PFR_GetMetricsFunc get_metrics;
54 Объявляет — FT_PFR_GetKerningFunc get_kerning;
55 Объявляет — FT_PFR_GetAdvanceFunc get_advance;
```

<a id="sym-1818594"></a>

## FT_DEFINE_SERVICE

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/services/svpostnm.h, строка 44 · function

```
FT_DEFINE_SERVICE(PsFontName)
```

AST · строки 44–47

```
46 Объявляет — FT_PsName_GetFunc get_ps_font_name;
```

<a id="sym-1818595"></a>

## FT_DEFINE_SERVICE

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/services/svprop.h, строка 41 · function

```
FT_DEFINE_SERVICE(Properties)
```

AST · строки 41–45

```
43 Объявляет — FT_Properties_SetFunc set_property;
44 Объявляет — FT_Properties_GetFunc get_property;
```

<a id="sym-1818596"></a>

## FT_DEFINE_SERVICE

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/services/svpscmap.h, строка 105 · function

```
FT_DEFINE_SERVICE(PsCMaps)
```

AST · строки 105–117

```
107 Объявляет — PS_Unicode_ValueFunc unicode_value;
109 Объявляет — PS_Unicodes_InitFunc unicodes_init;
110 Объявляет — PS_Unicodes_CharIndexFunc unicodes_char_index;
111 Объявляет — PS_Unicodes_CharNextFunc unicodes_char_next;
113 Объявляет — PS_Macintosh_NameFunc macintosh_name;
114 Объявляет — PS_Adobe_Std_StringsFunc adobe_std_strings;
115 Объявляет — const unsigned short* adobe_std_encoding;
116 Объявляет — const unsigned short* adobe_expert_encoding;
```

<a id="sym-1818597"></a>

## FT_DEFINE_SERVICE

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/services/svpsinfo.h, строка 55 · function

```
FT_DEFINE_SERVICE(PsInfo)
```

AST · строки 55–62

```
57 Объявляет — PS_GetFontInfoFunc ps_get_font_info;
58 Объявляет — PS_GetFontExtraFunc ps_get_font_extra;
59 Объявляет — PS_HasGlyphNamesFunc ps_has_glyph_names;
60 Объявляет — PS_GetFontPrivateFunc ps_get_font_private;
61 Объявляет — PS_GetFontValueFunc ps_get_font_value;
```

<a id="sym-1818598"></a>

## FT_DEFINE_SERVICE

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/services/svsfnt.h, строка 65 · function

```
FT_DEFINE_SERVICE(SFNT_Table)
```

AST · строки 65–70

```
67 Объявляет — FT_SFNT_TableLoadFunc load_table;
68 Объявляет — FT_SFNT_TableGetFunc get_table;
69 Объявляет — FT_SFNT_TableInfoFunc table_info;
```

<a id="sym-1818599"></a>

## FT_DEFINE_SERVICE

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/services/svttcmap.h, строка 70 · function

```
FT_DEFINE_SERVICE(TTCMaps)
```

AST · строки 70–73

```
72 Объявляет — TT_CMap_Info_GetFunc get_cmap_info;
```

<a id="sym-1818600"></a>

## FT_DEFINE_SERVICE

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/services/svtteng.h, строка 39 · function

```
FT_BEGIN_HEADER FT_DEFINE_SERVICE(TrueTypeEngine)
```

AST · строки 39–42

```
41 Объявляет — FT_TrueTypeEngineType engine_type;
```

<a id="sym-1818601"></a>

## FT_DEFINE_SERVICE

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/services/svttglyf.h, строка 36 · function

```
FT_DEFINE_SERVICE(TTGlyf)
```

AST · строки 36–39

```
38 Объявляет — TT_Glyf_GetLocationFunc get_location;
```

<a id="sym-1818602"></a>

## FT_DEFINE_SERVICE

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/internal/services/svwinfnt.h, строка 36 · function

```
FT_DEFINE_SERVICE(WinFnt)
```

AST · строки 36–39

```
38 Объявляет — FT_WinFnt_GetHeaderFunc get_header;
```

<a id="sym-1818603"></a>

## FT_Has_PS_Glyph_Names

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/t1tables.h, строка 417 · prototype

```
FT_Int FT_Has_PS_Glyph_Names(FT_Face face)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818604"></a>

## FT_Get_PS_Font_Info

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/t1tables.h, строка 460 · prototype

```
FT_Error FT_Get_PS_Font_Info(FT_Face face,PS_FontInfo afont_info)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818605"></a>

## FT_Get_PS_Font_Private

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/t1tables.h, строка 503 · prototype

```
FT_Error FT_Get_PS_Font_Private(FT_Face face,PS_Private afont_private)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818606"></a>

## FT_Get_PS_Font_Value

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/t1tables.h, строка 722 · prototype

```
FT_Long FT_Get_PS_Font_Value(FT_Face face,PS_Dict_Keys key,FT_UInt idx,void * value,FT_Long value_len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818607"></a>

## FT_Get_Sfnt_Table

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/tttables.h, строка 686 · prototype

```
void * FT_Get_Sfnt_Table(FT_Face face,FT_Sfnt_Tag tag)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818608"></a>

## FT_Load_Sfnt_Table

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/tttables.h, строка 758 · prototype

```
FT_Error FT_Load_Sfnt_Table(FT_Face face,FT_ULong tag,FT_Long offset,FT_Byte * buffer,FT_ULong * length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818609"></a>

## FT_Sfnt_Table_Info

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/tttables.h, строка 801 · prototype

```
FT_Error FT_Sfnt_Table_Info(FT_Face face,FT_UInt table_index,FT_ULong * tag,FT_ULong * length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818610"></a>

## FT_Get_CMap_Language_ID

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/tttables.h, строка 828 · prototype

```
FT_ULong FT_Get_CMap_Language_ID(FT_CharMap charmap)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818611"></a>

## FT_Get_CMap_Format

Source/ThirdParty/FreeType2/FreeType2-2.14.1/include/freetype/tttables.h, строка 849 · prototype

```
FT_Long FT_Get_CMap_Format(FT_CharMap charmap)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818612"></a>

## gk_getopt

Source/ThirdParty/GKlib/8bd6bad/gk_getopt.h, строка 55 · prototype

```
int gk_getopt(int argc,char ** argv,char * shortopts)
```

Комментарий исходника

```
Function prototypes
```

<a id="sym-1818613"></a>

## gk_getopt_long

Source/ThirdParty/GKlib/8bd6bad/gk_getopt.h, строка 56 · prototype

```
int gk_getopt_long(int argc,char ** argv,char * shortopts,struct gk_option * longopts,int * longind)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818614"></a>

## gk_getopt_long_only

Source/ThirdParty/GKlib/8bd6bad/gk_getopt.h, строка 58 · prototype

```
int gk_getopt_long_only(int argc,char ** argv,char * shortopts,struct gk_option * longopts,int * longind)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818615"></a>

## imaxdiv

Source/ThirdParty/GKlib/8bd6bad/gk_ms_inttypes.h, строка 276 · function

```
imaxdiv_t __cdecl imaxdiv(intmax_t numer,intmax_t denom)
```

AST · строки 276–290

```
278 Объявляет — imaxdiv_t result;
280 Записывает в result.quot значение numer / denom
281 Записывает в result.rem значение numer % denom
283 Если (numer < 0 && result.rem > 0)
285   Операция — ++result.quot
286   Обновляет result.rem операцией -= с denom
289 Возвращает result
```

<a id="sym-1818616"></a>

## GK_MKBLAS_PROTO

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 20 · prototype

```
GK_MKBLAS_PROTO(gk_c,char,int)
```

[Одноимённые определения макроса](macros.md#macro-588)

Комментарий исходника

```
-------------------------------------------------------------
blas.c 
-------------------------------------------------------------
```

<a id="sym-1818617"></a>

## gk_fclose

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 39 · prototype

```
void gk_fclose(FILE *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818618"></a>

## gk_read

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 40 · prototype

```
ssize_t gk_read(int fd,void * vbuf,size_t count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818619"></a>

## gk_write

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 41 · prototype

```
ssize_t gk_write(int fd,void * vbuf,size_t count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818620"></a>

## gk_getline

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 42 · prototype

```
ssize_t gk_getline(char ** lineptr,size_t * n,FILE * stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818621"></a>

## gk_readfile

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 43 · prototype

```
char ** gk_readfile(char * fname,size_t * r_nlines)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818622"></a>

## gk_i32readfile

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 44 · prototype

```
int32_t * gk_i32readfile(char * fname,size_t * r_nlines)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818623"></a>

## gk_i64readfile

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 45 · prototype

```
int64_t * gk_i64readfile(char * fname,size_t * r_nlines)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818624"></a>

## gk_zreadfile

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 46 · prototype

```
ssize_t * gk_zreadfile(char * fname,size_t * r_nlines)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818625"></a>

## gk_creadfilebin

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 47 · prototype

```
char * gk_creadfilebin(char * fname,size_t * r_nelmnts)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818626"></a>

## gk_cwritefilebin

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 48 · prototype

```
size_t gk_cwritefilebin(char * fname,size_t n,char * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818627"></a>

## gk_i32readfilebin

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 49 · prototype

```
int32_t * gk_i32readfilebin(char * fname,size_t * r_nelmnts)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818628"></a>

## gk_i32writefilebin

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 50 · prototype

```
size_t gk_i32writefilebin(char * fname,size_t n,int32_t * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818629"></a>

## gk_i64readfilebin

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 51 · prototype

```
int64_t * gk_i64readfilebin(char * fname,size_t * r_nelmnts)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818630"></a>

## gk_i64writefilebin

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 52 · prototype

```
size_t gk_i64writefilebin(char * fname,size_t n,int64_t * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818631"></a>

## gk_zreadfilebin

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 53 · prototype

```
ssize_t * gk_zreadfilebin(char * fname,size_t * r_nelmnts)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818632"></a>

## gk_zwritefilebin

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 54 · prototype

```
size_t gk_zwritefilebin(char * fname,size_t n,ssize_t * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818633"></a>

## gk_freadfilebin

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 55 · prototype

```
float * gk_freadfilebin(char * fname,size_t * r_nelmnts)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818634"></a>

## gk_fwritefilebin

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 56 · prototype

```
size_t gk_fwritefilebin(char * fname,size_t n,float * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818635"></a>

## gk_dreadfilebin

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 57 · prototype

```
double * gk_dreadfilebin(char * fname,size_t * r_nelmnts)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818636"></a>

## gk_dwritefilebin

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 58 · prototype

```
size_t gk_dwritefilebin(char * fname,size_t n,double * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818637"></a>

## gk_fexists

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 66 · prototype

```
int gk_fexists(char *)
```

Комментарий исходника

```
-------------------------------------------------------------
fs.c
-------------------------------------------------------------
```

<a id="sym-1818638"></a>

## gk_dexists

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 67 · prototype

```
int gk_dexists(char *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818639"></a>

## gk_getfsize

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 68 · prototype

```
ssize_t gk_getfsize(char *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818640"></a>

## gk_getfilestats

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 69 · prototype

```
void gk_getfilestats(char * fname,size_t * r_nlines,size_t * r_ntokens,size_t * r_max_nlntokens,size_t * r_nbytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818641"></a>

## gk_getbasename

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 71 · prototype

```
char * gk_getbasename(char * path)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818642"></a>

## gk_getextname

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 72 · prototype

```
char * gk_getextname(char * path)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818643"></a>

## gk_getfilename

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 73 · prototype

```
char * gk_getfilename(char * path)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818644"></a>

## gk_getpathname

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 74 · prototype

```
char * gk_getpathname(char * path)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818645"></a>

## gk_mkpath

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 75 · prototype

```
int gk_mkpath(char *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818646"></a>

## gk_rmpath

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 76 · prototype

```
int gk_rmpath(char *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818647"></a>

## GK_MKALLOC_PROTO

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 83 · prototype

```
GK_MKALLOC_PROTO(gk_c,char)
```

[Одноимённые определения макроса](macros.md#macro-587)

Комментарий исходника

```
-------------------------------------------------------------
memory.c
-------------------------------------------------------------
```

<a id="sym-1818648"></a>

## gk_FreeMatrix

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 113 · prototype

```
void gk_FreeMatrix(void ***,size_t,size_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818649"></a>

## gk_malloc_init

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 114 · prototype

```
int gk_malloc_init()
```

Реализация для этой записи пока не установлена.

<a id="sym-1818650"></a>

## gk_malloc_cleanup

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 115 · prototype

```
void gk_malloc_cleanup(int showstats)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818651"></a>

## gk_malloc

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 116 · prototype

```
void * gk_malloc(size_t nbytes,char * msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818652"></a>

## gk_realloc

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 117 · prototype

```
void * gk_realloc(void * oldptr,size_t nbytes,char * msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818653"></a>

## gk_free

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 118 · prototype

```
void gk_free(void ** ptr1,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818654"></a>

## gk_GetCurMemoryUsed

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 119 · prototype

```
size_t gk_GetCurMemoryUsed()
```

Реализация для этой записи пока не установлена.

<a id="sym-1818655"></a>

## gk_GetMaxMemoryUsed

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 120 · prototype

```
size_t gk_GetMaxMemoryUsed()
```

Реализация для этой записи пока не установлена.

<a id="sym-1818656"></a>

## gk_GetVMInfo

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 121 · prototype

```
void gk_GetVMInfo(size_t * vmsize,size_t * vmrss)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818657"></a>

## gk_GetProcVmPeak

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 122 · prototype

```
size_t gk_GetProcVmPeak()
```

Реализация для этой записи пока не установлена.

<a id="sym-1818658"></a>

## gk_seq_ReadGKMODPSSM

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 129 · prototype

```
gk_seq_t * gk_seq_ReadGKMODPSSM(char * file_name)
```

Комментарий исходника

```
-------------------------------------------------------------
seq.c
-------------------------------------------------------------
```

<a id="sym-1818659"></a>

## gk_i2cc2i_create_common

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 130 · prototype

```
gk_i2cc2i_t * gk_i2cc2i_create_common(char * alphabet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818660"></a>

## gk_seq_init

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 131 · prototype

```
void gk_seq_init(gk_seq_t * seq)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818661"></a>

## gk_set_exit_on_error

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 138 · prototype

```
void gk_set_exit_on_error(int value)
```

Комментарий исходника

```
-------------------------------------------------------------
error.c
-------------------------------------------------------------
```

<a id="sym-1818662"></a>

## errexit

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 139 · prototype

```
void errexit(char *,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818663"></a>

## gk_errexit

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 140 · prototype

```
void gk_errexit(int signum,char *,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818664"></a>

## gk_sigtrap

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 141 · prototype

```
int gk_sigtrap()
```

Реализация для этой записи пока не установлена.

<a id="sym-1818665"></a>

## gk_siguntrap

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 142 · prototype

```
int gk_siguntrap()
```

Реализация для этой записи пока не установлена.

<a id="sym-1818666"></a>

## gk_sigthrow

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 143 · prototype

```
void gk_sigthrow(int signum)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818667"></a>

## gk_SetSignalHandlers

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 144 · prototype

```
void gk_SetSignalHandlers()
```

Реализация для этой записи пока не установлена.

<a id="sym-1818668"></a>

## gk_UnsetSignalHandlers

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 145 · prototype

```
void gk_UnsetSignalHandlers()
```

Реализация для этой записи пока не установлена.

<a id="sym-1818669"></a>

## gk_NonLocalExit_Handler

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 146 · prototype

```
void gk_NonLocalExit_Handler(int signum)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818670"></a>

## gk_strerror

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 147 · prototype

```
char * gk_strerror(int errnum)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818671"></a>

## PrintBackTrace

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 148 · prototype

```
void PrintBackTrace()
```

Реализация для этой записи пока не установлена.

<a id="sym-1818672"></a>

## gk_RandomPermute

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 154 · prototype

```
void gk_RandomPermute(size_t,int *,int)
```

Комментарий исходника

```
-------------------------------------------------------------
util.c
-------------------------------------------------------------
```

<a id="sym-1818673"></a>

## gk_array2csr

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 155 · prototype

```
void gk_array2csr(size_t n,size_t range,int * array,int * ptr,int * ind)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818674"></a>

## gk_log2

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 156 · prototype

```
int gk_log2(int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818675"></a>

## gk_ispow2

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 157 · prototype

```
int gk_ispow2(int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818676"></a>

## gk_flog2

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 158 · prototype

```
float gk_flog2(float)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818677"></a>

## gk_WClockSeconds

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 164 · prototype

```
gk_wclock_t gk_WClockSeconds(void)
```

Комментарий исходника

```
-------------------------------------------------------------
time.c
-------------------------------------------------------------
```

<a id="sym-1818678"></a>

## gk_CPUSeconds

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 165 · prototype

```
double gk_CPUSeconds(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818679"></a>

## gk_strchr_replace

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 170 · prototype

```
char * gk_strchr_replace(char * str,char * fromlist,char * tolist)
```

Комментарий исходника

```
-------------------------------------------------------------
string.c
-------------------------------------------------------------
```

<a id="sym-1818680"></a>

## gk_strstr_replace

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 171 · prototype

```
int gk_strstr_replace(char * str,char * pattern,char * replacement,char * options,char ** new_str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818681"></a>

## gk_strtprune

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 172 · prototype

```
char * gk_strtprune(char *,char *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818682"></a>

## gk_strhprune

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 173 · prototype

```
char * gk_strhprune(char *,char *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818683"></a>

## gk_strtoupper

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 174 · prototype

```
char * gk_strtoupper(char *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818684"></a>

## gk_strtolower

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 175 · prototype

```
char * gk_strtolower(char *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818685"></a>

## gk_strdup

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 176 · prototype

```
char * gk_strdup(char * orgstr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818686"></a>

## gk_strcasecmp

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 177 · prototype

```
int gk_strcasecmp(char * s1,char * s2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818687"></a>

## gk_strrcmp

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 178 · prototype

```
int gk_strrcmp(char * s1,char * s2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818688"></a>

## gk_time2str

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 179 · prototype

```
char * gk_time2str(time_t time)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818689"></a>

## gk_str2time

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 180 · prototype

```
time_t gk_str2time(char * str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818690"></a>

## gk_GetStringID

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 181 · prototype

```
int gk_GetStringID(gk_StringMap_t * strmap,char * key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818691"></a>

## gk_csorti

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 188 · prototype

```
void gk_csorti(size_t,char *)
```

Комментарий исходника

```
-------------------------------------------------------------
sort.c 
-------------------------------------------------------------
```

<a id="sym-1818692"></a>

## gk_csortd

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 189 · prototype

```
void gk_csortd(size_t,char *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818693"></a>

## gk_isorti

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 190 · prototype

```
void gk_isorti(size_t,int *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818694"></a>

## gk_isortd

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 191 · prototype

```
void gk_isortd(size_t,int *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818695"></a>

## gk_i32sorti

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 192 · prototype

```
void gk_i32sorti(size_t,int32_t *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818696"></a>

## gk_i32sortd

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 193 · prototype

```
void gk_i32sortd(size_t,int32_t *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818697"></a>

## gk_i64sorti

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 194 · prototype

```
void gk_i64sorti(size_t,int64_t *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818698"></a>

## gk_i64sortd

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 195 · prototype

```
void gk_i64sortd(size_t,int64_t *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818699"></a>

## gk_ui32sorti

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 196 · prototype

```
void gk_ui32sorti(size_t,uint32_t *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818700"></a>

## gk_ui32sortd

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 197 · prototype

```
void gk_ui32sortd(size_t,uint32_t *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818701"></a>

## gk_ui64sorti

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 198 · prototype

```
void gk_ui64sorti(size_t,uint64_t *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818702"></a>

## gk_ui64sortd

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 199 · prototype

```
void gk_ui64sortd(size_t,uint64_t *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818703"></a>

## gk_fsorti

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 200 · prototype

```
void gk_fsorti(size_t,float *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818704"></a>

## gk_fsortd

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 201 · prototype

```
void gk_fsortd(size_t,float *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818705"></a>

## gk_dsorti

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 202 · prototype

```
void gk_dsorti(size_t,double *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818706"></a>

## gk_dsortd

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 203 · prototype

```
void gk_dsortd(size_t,double *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818707"></a>

## gk_idxsorti

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 204 · prototype

```
void gk_idxsorti(size_t,gk_idx_t *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818708"></a>

## gk_idxsortd

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 205 · prototype

```
void gk_idxsortd(size_t,gk_idx_t *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818709"></a>

## gk_ckvsorti

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 206 · prototype

```
void gk_ckvsorti(size_t,gk_ckv_t *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818710"></a>

## gk_ckvsortd

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 207 · prototype

```
void gk_ckvsortd(size_t,gk_ckv_t *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818711"></a>

## gk_ikvsorti

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 208 · prototype

```
void gk_ikvsorti(size_t,gk_ikv_t *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818712"></a>

## gk_ikvsortd

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 209 · prototype

```
void gk_ikvsortd(size_t,gk_ikv_t *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818713"></a>

## gk_i32kvsorti

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 210 · prototype

```
void gk_i32kvsorti(size_t,gk_i32kv_t *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818714"></a>

## gk_i32kvsortd

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 211 · prototype

```
void gk_i32kvsortd(size_t,gk_i32kv_t *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818715"></a>

## gk_i64kvsorti

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 212 · prototype

```
void gk_i64kvsorti(size_t,gk_i64kv_t *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818716"></a>

## gk_i64kvsortd

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 213 · prototype

```
void gk_i64kvsortd(size_t,gk_i64kv_t *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818717"></a>

## gk_zkvsorti

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 214 · prototype

```
void gk_zkvsorti(size_t,gk_zkv_t *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818718"></a>

## gk_zkvsortd

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 215 · prototype

```
void gk_zkvsortd(size_t,gk_zkv_t *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818719"></a>

## gk_zukvsorti

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 216 · prototype

```
void gk_zukvsorti(size_t,gk_zukv_t *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818720"></a>

## gk_zukvsortd

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 217 · prototype

```
void gk_zukvsortd(size_t,gk_zukv_t *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818721"></a>

## gk_fkvsorti

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 218 · prototype

```
void gk_fkvsorti(size_t,gk_fkv_t *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818722"></a>

## gk_fkvsortd

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 219 · prototype

```
void gk_fkvsortd(size_t,gk_fkv_t *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818723"></a>

## gk_dkvsorti

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 220 · prototype

```
void gk_dkvsorti(size_t,gk_dkv_t *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818724"></a>

## gk_dkvsortd

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 221 · prototype

```
void gk_dkvsortd(size_t,gk_dkv_t *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818725"></a>

## gk_skvsorti

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 222 · prototype

```
void gk_skvsorti(size_t,gk_skv_t *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818726"></a>

## gk_skvsortd

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 223 · prototype

```
void gk_skvsortd(size_t,gk_skv_t *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818727"></a>

## gk_idxkvsorti

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 224 · prototype

```
void gk_idxkvsorti(size_t,gk_idxkv_t *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818728"></a>

## gk_idxkvsortd

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 225 · prototype

```
void gk_idxkvsortd(size_t,gk_idxkv_t *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818729"></a>

## gk_dfkvkselect

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 231 · prototype

```
int gk_dfkvkselect(size_t,int,gk_fkv_t *)
```

Комментарий исходника

```
-------------------------------------------------------------
Selection routines
-------------------------------------------------------------
```

<a id="sym-1818730"></a>

## gk_ifkvkselect

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 232 · prototype

```
int gk_ifkvkselect(size_t,int,gk_fkv_t *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818731"></a>

## GK_MKPQUEUE_PROTO

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 238 · prototype

```
GK_MKPQUEUE_PROTO(gk_ipq,gk_ipq_t,int,gk_idx_t)
```

[Одноимённые определения макроса](macros.md#macro-589)

Комментарий исходника

```
-------------------------------------------------------------
Priority queue 
-------------------------------------------------------------
```

<a id="sym-1818732"></a>

## HTable_Reset

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 250 · prototype

```
void HTable_Reset(gk_HTable_t * htable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818733"></a>

## HTable_Resize

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 251 · prototype

```
void HTable_Resize(gk_HTable_t * htable,int nelements)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818734"></a>

## HTable_Insert

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 252 · prototype

```
void HTable_Insert(gk_HTable_t * htable,int key,int val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818735"></a>

## HTable_Delete

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 253 · prototype

```
void HTable_Delete(gk_HTable_t * htable,int key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818736"></a>

## HTable_Search

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 254 · prototype

```
int HTable_Search(gk_HTable_t * htable,int key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818737"></a>

## HTable_GetNext

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 255 · prototype

```
int HTable_GetNext(gk_HTable_t * htable,int key,int * val,int type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818738"></a>

## HTable_SearchAndDelete

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 256 · prototype

```
int HTable_SearchAndDelete(gk_HTable_t * htable,int key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818739"></a>

## HTable_Destroy

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 257 · prototype

```
void HTable_Destroy(gk_HTable_t * htable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818740"></a>

## HTable_HFunction

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 258 · prototype

```
int HTable_HFunction(int nelements,int key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818741"></a>

## gk_strtokenize

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 264 · prototype

```
void gk_strtokenize(char * line,char * delim,gk_Tokens_t * tokens)
```

Комментарий исходника

```
-------------------------------------------------------------
Tokenizer routines
-------------------------------------------------------------
```

<a id="sym-1818742"></a>

## gk_freetokenslist

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 265 · prototype

```
void gk_freetokenslist(gk_Tokens_t * tokens)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818743"></a>

## encodeblock

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 270 · prototype

```
void encodeblock(unsigned char * in,unsigned char * out)
```

Комментарий исходника

```
-------------------------------------------------------------
Encoder/Decoder
-------------------------------------------------------------
```

<a id="sym-1818744"></a>

## decodeblock

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 271 · prototype

```
void decodeblock(unsigned char * in,unsigned char * out)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818745"></a>

## GKEncodeBase64

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 272 · prototype

```
void GKEncodeBase64(int nbytes,unsigned char * inbuffer,unsigned char * outbuffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818746"></a>

## GKDecodeBase64

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 273 · prototype

```
void GKDecodeBase64(int nbytes,unsigned char * inbuffer,unsigned char * outbuffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818747"></a>

## GK_MKRANDOM_PROTO

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 279 · prototype

```
GK_MKRANDOM_PROTO(gk_c,size_t,char)
```

[Одноимённые определения макроса](macros.md#macro-590)

Комментарий исходника

```
-------------------------------------------------------------
random.c
-------------------------------------------------------------
```

<a id="sym-1818748"></a>

## gk_randint64

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 288 · prototype

```
uint64_t gk_randint64(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818749"></a>

## gk_randint32

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 289 · prototype

```
uint32_t gk_randint32(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818750"></a>

## omp_set_num_threads

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 296 · prototype

```
void omp_set_num_threads(int num_threads)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818751"></a>

## omp_get_num_threads

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 297 · prototype

```
int omp_get_num_threads(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818752"></a>

## omp_get_max_threads

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 298 · prototype

```
int omp_get_max_threads(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818753"></a>

## omp_get_thread_num

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 299 · prototype

```
int omp_get_thread_num(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818754"></a>

## omp_get_num_procs

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 300 · prototype

```
int omp_get_num_procs(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818755"></a>

## omp_in_parallel

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 301 · prototype

```
int omp_in_parallel(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818756"></a>

## omp_set_dynamic

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 302 · prototype

```
void omp_set_dynamic(int num_threads)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818757"></a>

## omp_get_dynamic

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 303 · prototype

```
int omp_get_dynamic(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818758"></a>

## omp_set_nested

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 304 · prototype

```
void omp_set_nested(int nested)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818759"></a>

## omp_get_nested

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 305 · prototype

```
int omp_get_nested(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818760"></a>

## gk_csr_Create

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 312 · prototype

```
gk_csr_t * gk_csr_Create()
```

Комментарий исходника

```
-------------------------------------------------------------
CSR-related functions
-------------------------------------------------------------
```

<a id="sym-1818761"></a>

## gk_csr_Init

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 313 · prototype

```
void gk_csr_Init(gk_csr_t * mat)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818762"></a>

## gk_csr_Free

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 314 · prototype

```
void gk_csr_Free(gk_csr_t ** mat)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818763"></a>

## gk_csr_FreeContents

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 315 · prototype

```
void gk_csr_FreeContents(gk_csr_t * mat)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818764"></a>

## gk_csr_Dup

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 316 · prototype

```
gk_csr_t * gk_csr_Dup(gk_csr_t * mat)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818765"></a>

## gk_csr_ExtractSubmatrix

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 317 · prototype

```
gk_csr_t * gk_csr_ExtractSubmatrix(gk_csr_t * mat,int rstart,int nrows)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818766"></a>

## gk_csr_ExtractRows

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 318 · prototype

```
gk_csr_t * gk_csr_ExtractRows(gk_csr_t * mat,int nrows,int * rind)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818767"></a>

## gk_csr_ExtractPartition

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 319 · prototype

```
gk_csr_t * gk_csr_ExtractPartition(gk_csr_t * mat,int * part,int pid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818768"></a>

## gk_csr_Split

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 320 · prototype

```
gk_csr_t ** gk_csr_Split(gk_csr_t * mat,int * color)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818769"></a>

## gk_csr_DetermineFormat

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 321 · prototype

```
int gk_csr_DetermineFormat(char * filename,int format)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818770"></a>

## gk_csr_Read

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 322 · prototype

```
gk_csr_t * gk_csr_Read(char * filename,int format,int readvals,int numbering)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818771"></a>

## gk_csr_Write

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 323 · prototype

```
void gk_csr_Write(gk_csr_t * mat,char * filename,int format,int writevals,int numbering)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818772"></a>

## gk_csr_Prune

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 324 · prototype

```
gk_csr_t * gk_csr_Prune(gk_csr_t * mat,int what,int minf,int maxf)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818773"></a>

## gk_csr_LowFilter

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 325 · prototype

```
gk_csr_t * gk_csr_LowFilter(gk_csr_t * mat,int what,int norm,float fraction)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818774"></a>

## gk_csr_TopKPlusFilter

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 326 · prototype

```
gk_csr_t * gk_csr_TopKPlusFilter(gk_csr_t * mat,int what,int topk,float keepval)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818775"></a>

## gk_csr_ZScoreFilter

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 327 · prototype

```
gk_csr_t * gk_csr_ZScoreFilter(gk_csr_t * mat,int what,float zscore)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818776"></a>

## gk_csr_CompactColumns

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 328 · prototype

```
void gk_csr_CompactColumns(gk_csr_t * mat)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818777"></a>

## gk_csr_SortIndices

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 329 · prototype

```
void gk_csr_SortIndices(gk_csr_t * mat,int what)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818778"></a>

## gk_csr_CreateIndex

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 330 · prototype

```
void gk_csr_CreateIndex(gk_csr_t * mat,int what)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818779"></a>

## gk_csr_Normalize

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 331 · prototype

```
void gk_csr_Normalize(gk_csr_t * mat,int what,int norm)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818780"></a>

## gk_csr_Scale

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 332 · prototype

```
void gk_csr_Scale(gk_csr_t * mat,int type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818781"></a>

## gk_csr_ComputeSums

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 333 · prototype

```
void gk_csr_ComputeSums(gk_csr_t * mat,int what)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818782"></a>

## gk_csr_ComputeNorms

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 334 · prototype

```
void gk_csr_ComputeNorms(gk_csr_t * mat,int what)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818783"></a>

## gk_csr_ComputeSquaredNorms

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 335 · prototype

```
void gk_csr_ComputeSquaredNorms(gk_csr_t * mat,int what)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818784"></a>

## gk_csr_Shuffle

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 336 · prototype

```
gk_csr_t * gk_csr_Shuffle(gk_csr_t * mat,int what,int summetric)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818785"></a>

## gk_csr_Transpose

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 337 · prototype

```
gk_csr_t * gk_csr_Transpose(gk_csr_t * mat)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818786"></a>

## gk_csr_ComputeSimilarity

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 338 · prototype

```
float gk_csr_ComputeSimilarity(gk_csr_t * mat,int i1,int i2,int what,int simtype)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818787"></a>

## gk_csr_ComputePairSimilarity

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 339 · prototype

```
float gk_csr_ComputePairSimilarity(gk_csr_t * mat_a,gk_csr_t * mat_b,int i1,int i2,int what,int simtype)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818788"></a>

## gk_csr_GetSimilarRows

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 340 · prototype

```
int gk_csr_GetSimilarRows(gk_csr_t * mat,int nqterms,int * qind,float * qval,int simtype,int nsim,float minsim,gk_fkv_t * hits,int * _imarker,gk_fkv_t * i_cand)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818789"></a>

## gk_csr_FindConnectedComponents

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 343 · prototype

```
int gk_csr_FindConnectedComponents(gk_csr_t * mat,int32_t * cptr,int32_t * cind,int32_t * cids)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818790"></a>

## gk_csr_MakeSymmetric

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 345 · prototype

```
gk_csr_t * gk_csr_MakeSymmetric(gk_csr_t * mat,int op)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818791"></a>

## gk_csr_ReorderSymmetric

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 346 · prototype

```
gk_csr_t * gk_csr_ReorderSymmetric(gk_csr_t * mat,int32_t * perm,int32_t * iperm)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818792"></a>

## gk_csr_ComputeBFSOrderingSymmetric

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 347 · prototype

```
void gk_csr_ComputeBFSOrderingSymmetric(gk_csr_t * mat,int maxdegree,int v,int32_t ** r_perm,int32_t ** r_iperm)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818793"></a>

## gk_csr_ComputeBestFOrderingSymmetric

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 349 · prototype

```
void gk_csr_ComputeBestFOrderingSymmetric(gk_csr_t * mat,int v,int type,int32_t ** r_perm,int32_t ** r_iperm)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818794"></a>

## gk_find_frequent_itemsets

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 354 · prototype

```
void gk_find_frequent_itemsets(int ntrans,ssize_t * tranptr,int * tranind,int minfreq,int maxfreq,int minlen,int maxlen,void (* process_itemset)(void * stateptr,int nitems,int * itemind,int ntrans,int * tranind),void * stateptr)
```

Комментарий исходника

```
itemsets.c
```

<a id="sym-1818795"></a>

## ComputeAccuracy

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 362 · prototype

```
float ComputeAccuracy(int n,gk_fkv_t * list)
```

Комментарий исходника

```
evaluate.c
```

<a id="sym-1818796"></a>

## ComputeROCn

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 363 · prototype

```
float ComputeROCn(int n,int maxN,gk_fkv_t * list)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818797"></a>

## ComputeMedianRFP

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 364 · prototype

```
float ComputeMedianRFP(int n,gk_fkv_t * list)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818798"></a>

## ComputeMean

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 365 · prototype

```
float ComputeMean(int n,float * values)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818799"></a>

## ComputeStdDev

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 366 · prototype

```
float ComputeStdDev(int n,float * values)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818800"></a>

## gk_mcoreCreate

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 370 · prototype

```
gk_mcore_t * gk_mcoreCreate(size_t coresize)
```

Комментарий исходника

```
mcore.c
```

<a id="sym-1818801"></a>

## gk_gkmcoreCreate

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 371 · prototype

```
gk_mcore_t * gk_gkmcoreCreate()
```

Реализация для этой записи пока не установлена.

<a id="sym-1818802"></a>

## gk_mcoreDestroy

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 372 · prototype

```
void gk_mcoreDestroy(gk_mcore_t ** r_mcore,int showstats)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818803"></a>

## gk_gkmcoreDestroy

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 373 · prototype

```
void gk_gkmcoreDestroy(gk_mcore_t ** r_mcore,int showstats)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818804"></a>

## gk_mcoreMalloc

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 374 · prototype

```
void * gk_mcoreMalloc(gk_mcore_t * mcore,size_t nbytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818805"></a>

## gk_mcorePush

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 375 · prototype

```
void gk_mcorePush(gk_mcore_t * mcore)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818806"></a>

## gk_gkmcorePush

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 376 · prototype

```
void gk_gkmcorePush(gk_mcore_t * mcore)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818807"></a>

## gk_mcorePop

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 377 · prototype

```
void gk_mcorePop(gk_mcore_t * mcore)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818808"></a>

## gk_gkmcorePop

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 378 · prototype

```
void gk_gkmcorePop(gk_mcore_t * mcore)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818809"></a>

## gk_mcoreAdd

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 379 · prototype

```
void gk_mcoreAdd(gk_mcore_t * mcore,int type,size_t nbytes,void * ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818810"></a>

## gk_gkmcoreAdd

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 380 · prototype

```
void gk_gkmcoreAdd(gk_mcore_t * mcore,int type,size_t nbytes,void * ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818811"></a>

## gk_mcoreDel

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 381 · prototype

```
void gk_mcoreDel(gk_mcore_t * mcore,void * ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818812"></a>

## gk_gkmcoreDel

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 382 · prototype

```
void gk_gkmcoreDel(gk_mcore_t * mcore,void * ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818813"></a>

## gk_rw_PageRank

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 385 · prototype

```
int gk_rw_PageRank(gk_csr_t * mat,float lamda,float eps,int max_niter,float * pr)
```

Комментарий исходника

```
rw.c
```

<a id="sym-1818814"></a>

## gk_graph_Create

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 389 · prototype

```
gk_graph_t * gk_graph_Create()
```

Комментарий исходника

```
graph.c
```

<a id="sym-1818815"></a>

## gk_graph_Init

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 390 · prototype

```
void gk_graph_Init(gk_graph_t * graph)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818816"></a>

## gk_graph_Free

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 391 · prototype

```
void gk_graph_Free(gk_graph_t ** graph)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818817"></a>

## gk_graph_FreeContents

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 392 · prototype

```
void gk_graph_FreeContents(gk_graph_t * graph)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818818"></a>

## gk_graph_Read

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 393 · prototype

```
gk_graph_t * gk_graph_Read(char * filename,int format,int hasvals,int numbering,int isfewgts,int isfvwgts,int isfvsizes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818819"></a>

## gk_graph_Write

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 395 · prototype

```
void gk_graph_Write(gk_graph_t * graph,char * filename,int format,int numbering)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818820"></a>

## gk_graph_Dup

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 396 · prototype

```
gk_graph_t * gk_graph_Dup(gk_graph_t * graph)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818821"></a>

## gk_graph_Transpose

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 397 · prototype

```
gk_graph_t * gk_graph_Transpose(gk_graph_t * graph)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818822"></a>

## gk_graph_ExtractSubgraph

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 398 · prototype

```
gk_graph_t * gk_graph_ExtractSubgraph(gk_graph_t * graph,int vstart,int nvtxs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818823"></a>

## gk_graph_Reorder

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 399 · prototype

```
gk_graph_t * gk_graph_Reorder(gk_graph_t * graph,int32_t * perm,int32_t * iperm)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818824"></a>

## gk_graph_FindComponents

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 400 · prototype

```
int gk_graph_FindComponents(gk_graph_t * graph,int32_t * cptr,int32_t * cind)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818825"></a>

## gk_graph_ComputeBFSOrdering

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 401 · prototype

```
void gk_graph_ComputeBFSOrdering(gk_graph_t * graph,int v,int32_t ** r_perm,int32_t ** r_iperm)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818826"></a>

## gk_graph_ComputeBestFOrdering0

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 403 · prototype

```
void gk_graph_ComputeBestFOrdering0(gk_graph_t * graph,int v,int type,int32_t ** r_perm,int32_t ** r_iperm)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818827"></a>

## gk_graph_ComputeBestFOrdering

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 405 · prototype

```
void gk_graph_ComputeBestFOrdering(gk_graph_t * graph,int v,int type,int32_t ** r_perm,int32_t ** r_iperm)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818828"></a>

## gk_graph_SingleSourceShortestPaths

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 407 · prototype

```
void gk_graph_SingleSourceShortestPaths(gk_graph_t * graph,int v,void ** r_sps)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818829"></a>

## gk_graph_SortAdjacencies

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 408 · prototype

```
void gk_graph_SortAdjacencies(gk_graph_t * graph)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818830"></a>

## gk_graph_MakeSymmetric

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 409 · prototype

```
gk_graph_t * gk_graph_MakeSymmetric(gk_graph_t * graph,int op)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818831"></a>

## gk_cacheCreate

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 413 · prototype

```
gk_cache_t * gk_cacheCreate(uint32_t nway,uint32_t lnbits,size_t cnbits)
```

Комментарий исходника

```
cache.c
```

<a id="sym-1818832"></a>

## gk_cacheReset

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 414 · prototype

```
void gk_cacheReset(gk_cache_t * cache)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818833"></a>

## gk_cacheDestroy

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 415 · prototype

```
void gk_cacheDestroy(gk_cache_t ** r_cache)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818834"></a>

## gk_cacheLoad

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 416 · prototype

```
int gk_cacheLoad(gk_cache_t * cache,size_t addr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818835"></a>

## gk_cacheGetHitRate

Source/ThirdParty/GKlib/8bd6bad/gk_proto.h, строка 417 · prototype

```
double gk_cacheGetHitRate(gk_cache_t * cache)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818836"></a>

## re_set_syntax

Source/ThirdParty/GKlib/8bd6bad/gkregex.h, строка 444 · prototype

```
reg_syntax_t re_set_syntax(reg_syntax_t __syntax)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818837"></a>

## re_compile_pattern

Source/ThirdParty/GKlib/8bd6bad/gkregex.h, строка 449 · prototype

```
const char * re_compile_pattern(const char * __pattern,size_t __length,struct re_pattern_buffer * __buffer)
```

Комментарий исходника

```
Sets the current default syntax to SYNTAX, and return the old syntax.
You can also simply assign to the `re_syntax_options' variable.
```

<a id="sym-1818838"></a>

## re_compile_fastmap

Source/ThirdParty/GKlib/8bd6bad/gkregex.h, строка 456 · prototype

```
int re_compile_fastmap(struct re_pattern_buffer * __buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818839"></a>

## re_search

Source/ThirdParty/GKlib/8bd6bad/gkregex.h, строка 464 · prototype

```
int re_search(struct re_pattern_buffer * __buffer,const char * __string,int __length,int __start,int __range,struct re_registers * __regs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818840"></a>

## re_search_2

Source/ThirdParty/GKlib/8bd6bad/gkregex.h, строка 471 · prototype

```
int re_search_2(struct re_pattern_buffer * __buffer,const char * __string1,int __length1,const char * __string2,int __length2,int __start,int __range,struct re_registers * __regs,int __stop)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818841"></a>

## re_match

Source/ThirdParty/GKlib/8bd6bad/gkregex.h, строка 479 · prototype

```
int re_match(struct re_pattern_buffer * __buffer,const char * __string,int __length,int __start,struct re_registers * __regs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818842"></a>

## re_match_2

Source/ThirdParty/GKlib/8bd6bad/gkregex.h, строка 484 · prototype

```
int re_match_2(struct re_pattern_buffer * __buffer,const char * __string1,int __length1,const char * __string2,int __length2,int __start,struct re_registers * __regs,int __stop)
```

Комментарий исходника

```
Like `re_search', but return how many characters in STRING the regexp
in BUFFER matched, starting at position START.
```

<a id="sym-1818843"></a>

## re_set_registers

Source/ThirdParty/GKlib/8bd6bad/gkregex.h, строка 502 · prototype

```
void re_set_registers(struct re_pattern_buffer * __buffer,struct re_registers * __regs,unsigned int __num_regs,regoff_t * __starts,regoff_t * __ends)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818844"></a>

## re_comp

Source/ThirdParty/GKlib/8bd6bad/gkregex.h, строка 510 · prototype

```
char * re_comp(const char *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818845"></a>

## re_exec

Source/ThirdParty/GKlib/8bd6bad/gkregex.h, строка 511 · prototype

```
int re_exec(const char *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818846"></a>

## regcomp

Source/ThirdParty/GKlib/8bd6bad/gkregex.h, строка 537 · prototype

```
int regcomp(regex_t * __restrict __preg,const char * __restrict __pattern,int __cflags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818847"></a>

## regexec

Source/ThirdParty/GKlib/8bd6bad/gkregex.h, строка 541 · prototype

```
int regexec(const regex_t * __restrict __preg,const char * __restrict __string,size_t __nmatch,regmatch_t __pmatch[__restrict_arr],int __eflags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818848"></a>

## regerror

Source/ThirdParty/GKlib/8bd6bad/gkregex.h, строка 546 · prototype

```
size_t regerror(int __errcode,const regex_t * __restrict __preg,char * __restrict __errbuf,size_t __errbuf_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818849"></a>

## regfree

Source/ThirdParty/GKlib/8bd6bad/gkregex.h, строка 549 · prototype

```
void regfree(regex_t * __preg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818850"></a>

## getpid

Source/ThirdParty/GKlib/8bd6bad/win32/adapt.h, строка 12 · prototype

```
pid_t getpid(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1818851"></a>

## ArAsTrackable

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 731 · function

```
ArTrackable * ArAsTrackable(ArPlane * plane)
```

AST · строки 731–733

```
732 Возвращает reinterpret_cast<ArTrackable *>(plane)
```

<a id="sym-1818852"></a>

## ArAsTrackable

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 737 · function

```
ArTrackable * ArAsTrackable(ArPoint * point)
```

AST · строки 737–739

```
738 Возвращает reinterpret_cast<ArTrackable *>(point)
```

<a id="sym-1818853"></a>

## ArAsTrackable

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 743 · function

```
ArTrackable * ArAsTrackable(ArAugmentedImage * augmented_image)
```

AST · строки 743–745

```
744 Возвращает reinterpret_cast<ArTrackable *>(augmented_image)
```

<a id="sym-1818854"></a>

## ArAsPlane

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 749 · function

```
ArPlane * ArAsPlane(ArTrackable * trackable)
```

AST · строки 749–751

```
750 Возвращает reinterpret_cast<ArPlane *>(trackable)
```

<a id="sym-1818855"></a>

## ArAsPoint

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 755 · function

```
ArPoint * ArAsPoint(ArTrackable * trackable)
```

AST · строки 755–757

```
756 Возвращает reinterpret_cast<ArPoint *>(trackable)
```

<a id="sym-1818856"></a>

## ArAsTrackable

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 761 · function

```
ArTrackable * ArAsTrackable(ArInstantPlacementPoint * instant_placement_point)
```

AST · строки 761–764

```
763 Возвращает reinterpret_cast<ArTrackable *>(instant_placement_point)
```

<a id="sym-1818857"></a>

## ArAsInstantPlacementPoint

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 768 · function

```
ArInstantPlacementPoint * ArAsInstantPlacementPoint(ArTrackable * trackable)
```

AST · строки 768–771

```
770 Возвращает reinterpret_cast<ArInstantPlacementPoint *>(trackable)
```

<a id="sym-1818858"></a>

## ArAsAugmentedImage

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 775 · function

```
ArAugmentedImage * ArAsAugmentedImage(ArTrackable * trackable)
```

AST · строки 775–777

```
776 Возвращает reinterpret_cast<ArAugmentedImage *>(trackable)
```

<a id="sym-1818859"></a>

## ArAsTrackable

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 781 · function

```
ArTrackable * ArAsTrackable(ArAugmentedFace * face)
```

AST · строки 781–783

```
782 Возвращает reinterpret_cast<ArTrackable *>(face)
```

<a id="sym-1818860"></a>

## ArAsFace

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 787 · function

```
ArAugmentedFace * ArAsFace(ArTrackable * trackable)
```

AST · строки 787–789

```
788 Возвращает reinterpret_cast<ArAugmentedFace *>(trackable)
```

<a id="sym-1818861"></a>

## ArAsTrackable

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 793 · function

```
ArTrackable * ArAsTrackable(ArStreetscapeGeometry * streetscape_geometry)
```

AST · строки 793–795

```
794 Возвращает reinterpret_cast<ArTrackable *>(streetscape_geometry)
```

<a id="sym-1818862"></a>

## ArAsStreetscapeGeometry

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 799 · function

```
ArStreetscapeGeometry * ArAsStreetscapeGeometry(ArTrackable * trackable)
```

AST · строки 799–801

```
800 Возвращает reinterpret_cast<ArStreetscapeGeometry *>(trackable)
```

<a id="sym-1818863"></a>

## AR_DEFINE_ENUM

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 824 · function

```
AR_DEFINE_ENUM(ArTrackableType)
```

Текст тела в диапазоне Ctags · строки 824–860

```
828 Строка реализации — AR_TRACKABLE_BASE_TRACKABLE = 0x41520100,
831 Строка реализации — AR_TRACKABLE_PLANE = 0x41520101,
834 Строка реализации — AR_TRACKABLE_POINT = 0x41520102,
837 Строка реализации — AR_TRACKABLE_AUGMENTED_IMAGE = 0x41520104,
840 Строка реализации — AR_TRACKABLE_FACE = 0x41520105,
843 Строка реализации — AR_TRACKABLE_STREETSCAPE_GEOMETRY = 0x41520103,
846 Строка реализации — AR_TRACKABLE_EARTH = 0x41520109,
851 Строка реализации — AR_TRACKABLE_DEPTH_POINT = 0x41520111,
857 Строка реализации — AR_TRACKABLE_INSTANT_PLACEMENT_POINT = 0x41520112,
860 Строка реализации — AR_TRACKABLE_NOT_VALID = 0
```

<a id="sym-1818864"></a>

## AR_DEFINE_ENUM

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 866 · function

```
AR_DEFINE_ENUM(ArSessionFeature)
```

AST с фрагментами · строки 866–901

```
869 Операция — AR_SESSION_FEATURE_END_OF_LIST = 0, /// Use the front-facing (selfie) camera. When the front camera is selected, /// ARCore's behavior changes in the following ways: /// /// - The display will be mirrored. Specifically, /// @c ::ArCamera_getProjectionMatrix will include a horizontal flip in the /// generated projection matrix and APIs that reason about things in screen /// space, such as @c ::ArFrame_transformCoordinates2d, will mirror screen /// coordinates. Open GL apps should consider using @c glFrontFace to /// render mirrored assets without changing their winding direction. /// - @c ::ArCamera_getTrackingState will always output /// @c #AR_TRACKING_STATE_PAUSED. /// - @c ::ArFrame_hitTest will always output an empty list. /// - @c ::ArCamera_getDisplayOrientedPose will always output an identity /// pose. /// - @c ::ArSession_acquireNewAnchor will always return /// @c #AR_ERROR_NOT_TRACKING. /// - Planes will never be detected. /// - @c ::ArSession_configure will fail if the supplied configuration /// requests /// Cloud Anchors, Augmented Images, or Environmental HDR Lighting /// Estimation mode. /// /// @deprecated To create a session using the front-facing (selfie) /// camera, use @c ::ArSession_setCameraConfig with the desired config /// retrieved from @c ::ArSession_getSupportedCameraConfigsWithFilter. AR_SESSION_FEATURE_FRONT_CAMERA AR_DEPRECATED( "To create a session using the front-facing (selfie) camera, use " "@c ::ArSession_setCameraConfig with the desired config retrieved " "from @c ::ArSession_getSupportedCameraConfigsWithFilter.") = 1
```

<a id="sym-1818865"></a>

## AR_DEFINE_ENUM

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 905 · function

```
AR_DEFINE_ENUM(ArStatus)
```

Текст тела в диапазоне Ctags · строки 905–1052

```
907 Строка реализации — AR_SUCCESS = 0,
911 Строка реализации — AR_ERROR_INVALID_ARGUMENT = -1,
915 Строка реализации — AR_ERROR_FATAL = -2,
919 Строка реализации — AR_ERROR_SESSION_PAUSED = -3,
923 Строка реализации — AR_ERROR_SESSION_NOT_PAUSED = -4,
927 Строка реализации — AR_ERROR_NOT_TRACKING = -5,
931 Строка реализации — AR_ERROR_TEXTURE_NOT_SET = -6,
934 Строка реализации — AR_ERROR_MISSING_GL_CONTEXT = -7,
938 Строка реализации — AR_ERROR_UNSUPPORTED_CONFIGURATION = -8,
941 Строка реализации — AR_ERROR_CAMERA_PERMISSION_NOT_GRANTED = -9,
947 Строка реализации — AR_ERROR_DEADLINE_EXCEEDED = -10,
952 Строка реализации — AR_ERROR_RESOURCE_EXHAUSTED = -11,
957 Строка реализации — AR_ERROR_NOT_YET_AVAILABLE = -12,
961 Строка реализации — AR_ERROR_CAMERA_NOT_AVAILABLE = -13,
965 Строка реализации — AR_ERROR_CLOUD_ANCHORS_NOT_CONFIGURED = -14,
970 Строка реализации — AR_ERROR_INTERNET_PERMISSION_NOT_GRANTED = -15,
974 Строка реализации — AR_ERROR_ANCHOR_NOT_SUPPORTED_FOR_HOSTING = -16,
978 Строка реализации — AR_ERROR_IMAGE_INSUFFICIENT_QUALITY = -17,
981 Строка реализации — AR_ERROR_DATA_INVALID_FORMAT = -18,
985 Строка реализации — AR_ERROR_DATA_UNSUPPORTED_VERSION = -19,
992 Строка реализации — AR_ERROR_ILLEGAL_STATE = -20,
1003 Строка реализации — AR_ERROR_FINE_LOCATION_PERMISSION_NOT_GRANTED = -21,
1023 Строка реализации — AR_ERROR_GOOGLE_PLAY_SERVICES_LOCATION_LIBRARY_NOT_LINKED = -22,
1026 Строка реализации — AR_ERROR_RECORDING_FAILED = -23,
1029 Строка реализации — AR_ERROR_PLAYBACK_FAILED = -24,
1031 Строка реализации — AR_ERROR_SESSION_UNSUPPORTED = -25,
1034 Строка реализации — AR_ERROR_METADATA_NOT_FOUND = -26,
1037 Строка реализации — AR_UNAVAILABLE_ARCORE_NOT_INSTALLED = -100,
1040 Строка реализации — AR_UNAVAILABLE_DEVICE_NOT_COMPATIBLE = -101,
1044 Строка реализации — AR_UNAVAILABLE_APK_TOO_OLD = -103,
1048 Строка реализации — AR_UNAVAILABLE_SDK_TOO_OLD = -104,
1052 Строка реализации — AR_UNAVAILABLE_USER_DECLINED_INSTALLATION = -105
```

<a id="sym-1818866"></a>

## AR_DEFINE_ENUM

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 1057 · function

```
AR_DEFINE_ENUM(ArTrackingState)
```

Текст тела в диапазоне Ctags · строки 1057–1070

```
1059 Строка реализации — AR_TRACKING_STATE_TRACKING = 0,
1066 Строка реализации — AR_TRACKING_STATE_PAUSED = 1,
1070 Строка реализации — AR_TRACKING_STATE_STOPPED = 2
```

<a id="sym-1818867"></a>

## AR_DEFINE_ENUM

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 1074 · function

```
AR_DEFINE_ENUM(ArTrackingFailureReason)
```

Текст тела в диапазоне Ctags · строки 1074–1104

```
1080 Строка реализации — AR_TRACKING_FAILURE_REASON_NONE = 0,
1083 Строка реализации — AR_TRACKING_FAILURE_REASON_BAD_STATE = 1,
1090 Строка реализации — AR_TRACKING_FAILURE_REASON_INSUFFICIENT_LIGHT = 2,
1093 Строка реализации — AR_TRACKING_FAILURE_REASON_EXCESSIVE_MOTION = 3,
1097 Строка реализации — AR_TRACKING_FAILURE_REASON_INSUFFICIENT_FEATURES = 4,
1104 Строка реализации — AR_TRACKING_FAILURE_REASON_CAMERA_UNAVAILABLE = 5
```

<a id="sym-1818868"></a>

## AR_DEFINE_ENUM

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 1108 · function

```
AR_DEFINE_ENUM(ArCloudAnchorState)
```

AST с фрагментами · строки 1108–1179

```
1110 Операция — AR_CLOUD_ANCHOR_STATE_NONE = 0, /// A hosting/resolving task for the anchor is in progress. Once the task /// completes in the background, the anchor will get a new cloud state after /// the next @c ::ArSession_update call. AR_CLOUD_ANCHOR_STATE_TASK_IN_PROGRESS AR_DEPRECATED( "Not returned by async cloud anchor APIs - replaced by " "AR_FUTURE_STATE_PENDING.") = 1, /// A hosting/resolving task for this anchor completed successfully. AR_CLOUD_ANCHOR_STATE_SUCCESS = 2, /// A hosting/resolving task for this anchor finished with an internal /// error. The app should not attempt to recover from this error. AR_CLOUD_ANCHOR_STATE_ERROR_INTERNAL = -1, /// The authorization provided by the application is not valid. /// - The Google Cloud project may not have enabled the ARCore API. /// - It may fail if the operation you are trying to perform is not allowed. /// - When using API key authentication, this will happen if the API key in /// the manifest is invalid, unauthorized or missing. It may also fail if /// the API key is restricted to a set of apps not including the current /// one. /// - When using keyless authentication, this will happen if the developer /// fails to create OAuth client. It may also fail if Google Play Services /// isn't installed, is too old, or is malfunctioning for some reason (e.g.
    ///   services killed due to memory pressure).
    AR_CLOUD_ANCHOR_STATE_ERROR_NOT_AUTHORIZED = -2,

    AR_CLOUD_ANCHOR_STATE_ERROR_SERVICE_UNAVAILABLE AR_DEPRECATED(
        "AR_CLOUD_ANCHOR_STATE_ERROR_SERVICE_UNAVAILABLE is deprecated in "
        "ARCore SDK 1.12. See release notes to learn more.") = -3,

    /// The application has exhausted the request quota allotted to the given
    /// API key. The developer should request additional quota for the ARCore API
    /// for their API key from the Google Developers Console.
    AR_CLOUD_ANCHOR_STATE_ERROR_RESOURCE_EXHAUSTED = -4,

    /// Hosting failed, because the server could not successfully process the
    /// dataset for the given anchor. The developer should try again after the
    /// device has gathered more data from the environment.
    AR_CLOUD_ANCHOR_STATE_ERROR_HOSTING_DATASET_PROCESSING_FAILED = -5,

    /// Resolving failed, because the ARCore Cloud Anchor service could not find
    /// the provided Cloud Anchor ID.
    AR_CLOUD_ANCHOR_STATE_ERROR_CLOUD_ID_NOT_FOUND = -6,

    AR_CLOUD_ANCHOR_STATE_ERROR_RESOLVING_LOCALIZATION_NO_MATCH AR_DEPRECATED(
        "AR_CLOUD_ANCHOR_STATE_ERROR_RESOLVING_LOCALIZATION_NO_MATCH is "
        "deprecated in ARCore SDK 1.12. See release notes to learn more.") = -7,

    /// The Cloud Anchor could not be resolved because the SDK version used to
    /// resolve the anchor is older than and incompatible with the version used to
    /// host it.
    AR_CLOUD_ANCHOR_STATE_ERROR_RESOLVING_SDK_VERSION_TOO_OLD = -8,

    /// The Cloud Anchor could not be resolved because the SDK version used to
    /// resolve the anchor is newer than and incompatible with the version used to
    /// host it.
    AR_CLOUD_ANCHOR_STATE_ERROR_RESOLVING_SDK_VERSION_TOO_NEW = -9,

    /// The ARCore Cloud Anchor service was unreachable. This can happen for
    /// a number of reasons. The device might be in airplane mode or does not
    /// have a working internet connection. The request sent to the server might
    /// have timed out with no response, or there might be a bad network
    /// connection, DNS unavailability, firewall issues, or anything else that
    /// might affect the device's ability to connect to the ARCore Cloud Anchor /// service. AR_CLOUD_ANCHOR_STATE_ERROR_HOSTING_SERVICE_UNAVAILABLE = -10
```

<a id="sym-1818869"></a>

## AR_DEFINE_ENUM

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 1183 · function

```
AR_DEFINE_ENUM(ArAvailability)
```

Текст тела в диапазоне Ctags · строки 1183–1201

```
1185 Строка реализации — AR_AVAILABILITY_UNKNOWN_ERROR = 0,
1188 Строка реализации — AR_AVAILABILITY_UNKNOWN_CHECKING = 1,
1191 Строка реализации — AR_AVAILABILITY_UNKNOWN_TIMED_OUT = 2,
1193 Строка реализации — AR_AVAILABILITY_UNSUPPORTED_DEVICE_NOT_CAPABLE = 100,
1196 Строка реализации — AR_AVAILABILITY_SUPPORTED_NOT_INSTALLED = 201,
1199 Строка реализации — AR_AVAILABILITY_SUPPORTED_APK_TOO_OLD = 202,
1201 Строка реализации — AR_AVAILABILITY_SUPPORTED_INSTALLED = 203
```

<a id="sym-1818870"></a>

## AR_DEFINE_ENUM

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 1205 · function

```
AR_DEFINE_ENUM(ArInstallStatus)
```

Текст тела в диапазоне Ctags · строки 1205–1210

```
1207 Строка реализации — AR_INSTALL_STATUS_INSTALLED = 0,
1210 Строка реализации — AR_INSTALL_STATUS_INSTALL_REQUESTED = 1
```

<a id="sym-1818871"></a>

## AR_DEFINE_ENUM

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 1214 · function

```
AR_DEFINE_ENUM(ArInstallBehavior)
```

Текст тела в диапазоне Ctags · строки 1214–1223

```
1220 Строка реализации — AR_INSTALL_BEHAVIOR_REQUIRED = 0,
1223 Строка реализации — AR_INSTALL_BEHAVIOR_OPTIONAL = 1
```

<a id="sym-1818872"></a>

## AR_DEFINE_ENUM

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 1227 · function

```
AR_DEFINE_ENUM(ArInstallUserMessageType)
```

Текст тела в диапазоне Ctags · строки 1227–1234

```
1229 Строка реализации — AR_INSTALL_USER_MESSAGE_TYPE_APPLICATION = 0,
1231 Строка реализации — AR_INSTALL_USER_MESSAGE_TYPE_FEATURE = 1,
1234 Строка реализации — AR_INSTALL_USER_MESSAGE_TYPE_USER_ALREADY_INFORMED = 2
```

<a id="sym-1818873"></a>

## AR_DEFINE_ENUM

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 1238 · function

```
AR_DEFINE_ENUM(ArLightEstimationMode)
```

Текст тела в диапазоне Ctags · строки 1238–1249

```
1240 Строка реализации — AR_LIGHT_ESTIMATION_MODE_DISABLED = 0,
1243 Строка реализации — AR_LIGHT_ESTIMATION_MODE_AMBIENT_INTENSITY = 1,
1248 Строка реализации — AR_LIGHT_ESTIMATION_MODE_ENVIRONMENTAL_HDR = 2,
```

<a id="sym-1818874"></a>

## AR_DEFINE_ENUM

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 1253 · function

```
AR_DEFINE_ENUM(ArPlaneFindingMode)
```

Текст тела в диапазоне Ctags · строки 1253–1262

```
1255 Строка реализации — AR_PLANE_FINDING_MODE_DISABLED = 0,
1257 Строка реализации — AR_PLANE_FINDING_MODE_HORIZONTAL = 1,
1259 Строка реализации — AR_PLANE_FINDING_MODE_VERTICAL = 2,
1261 Строка реализации — AR_PLANE_FINDING_MODE_HORIZONTAL_AND_VERTICAL = 3,
```

<a id="sym-1818875"></a>

## AR_DEFINE_ENUM

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 1266 · function

```
AR_DEFINE_ENUM(ArRecordingStatus)
```

Текст тела в диапазоне Ctags · строки 1266–1273

```
1268 Строка реализации — AR_RECORDING_NONE = 0,
1270 Строка реализации — AR_RECORDING_OK = 1,
1272 Строка реализации — AR_RECORDING_IO_ERROR = 2,
```

<a id="sym-1818876"></a>

## AR_DEFINE_ENUM

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 1277 · function

```
AR_DEFINE_ENUM(ArUpdateMode)
```

Текст тела в диапазоне Ctags · строки 1277–1288

```
1283 Строка реализации — AR_UPDATE_MODE_BLOCKING = 0,
1287 Строка реализации — AR_UPDATE_MODE_LATEST_CAMERA_IMAGE = 1,
```

<a id="sym-1818877"></a>

## AR_DEFINE_ENUM

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 1293 · function

```
AR_DEFINE_ENUM(ArAugmentedFaceMode)
```

Текст тела в диапазоне Ctags · строки 1293–1300

```
1295 Строка реализации — AR_AUGMENTED_FACE_MODE_DISABLED = 0,
1299 Строка реализации — AR_AUGMENTED_FACE_MODE_MESH3D = 2,
```

<a id="sym-1818878"></a>

## AR_DEFINE_ENUM

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 1305 · function

```
AR_DEFINE_ENUM(ArAugmentedImageTrackingMethod)
```

Текст тела в диапазоне Ctags · строки 1305–1312

```
1307 Строка реализации — AR_AUGMENTED_IMAGE_TRACKING_METHOD_NOT_TRACKING = 0,
1309 Строка реализации — AR_AUGMENTED_IMAGE_TRACKING_METHOD_FULL_TRACKING = 1,
1312 Строка реализации — AR_AUGMENTED_IMAGE_TRACKING_METHOD_LAST_KNOWN_POSE = 2
```

<a id="sym-1818879"></a>

## AR_DEFINE_ENUM

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 1318 · function

```
AR_DEFINE_ENUM(ArAugmentedFaceRegionType)
```

Текст тела в диапазоне Ctags · строки 1318–1325

```
1320 Строка реализации — AR_AUGMENTED_FACE_REGION_NOSE_TIP = 0,
1322 Строка реализации — AR_AUGMENTED_FACE_REGION_FOREHEAD_LEFT = 1,
1324 Строка реализации — AR_AUGMENTED_FACE_REGION_FOREHEAD_RIGHT = 2,
```

<a id="sym-1818880"></a>

## AR_DEFINE_ENUM

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 1329 · function

```
AR_DEFINE_ENUM(ArFocusMode)
```

Текст тела в диапазоне Ctags · строки 1329–1332

```
1330 Строка реализации — AR_FOCUS_MODE_FIXED = 0,
1332 Строка реализации — AR_FOCUS_MODE_AUTO = 1
```

<a id="sym-1818881"></a>

## AR_DEFINE_ENUM

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 1338 · function

```
AR_DEFINE_ENUM(ArFlashMode)
```

Текст тела в диапазоне Ctags · строки 1338–1341

```
1339 Строка реализации — AR_FLASH_MODE_OFF = 0,
1341 Строка реализации — AR_FLASH_MODE_TORCH = 2
```

<a id="sym-1818882"></a>

## AR_DEFINE_ENUM

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 1361 · function

```
AR_DEFINE_ENUM(ArImageStabilizationMode)
```

Текст тела в диапазоне Ctags · строки 1361–1375

```
1365 Строка реализации — AR_IMAGE_STABILIZATION_MODE_OFF = 0,
1374 Строка реализации — AR_IMAGE_STABILIZATION_MODE_EIS = 1,
```

<a id="sym-1818883"></a>

## AR_DEFINE_ENUM

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 1381 · function

```
AR_DEFINE_ENUM(ArDepthMode)
```

Текст тела в диапазоне Ctags · строки 1381–1418

```
1386 Строка реализации — AR_DEPTH_MODE_DISABLED = 0,
1400 Строка реализации — AR_DEPTH_MODE_AUTOMATIC = 1,
1417 Строка реализации — AR_DEPTH_MODE_RAW_DEPTH_ONLY = 3,
```

<a id="sym-1818884"></a>

## AR_DEFINE_ENUM

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 1428 · function

```
AR_DEFINE_ENUM(ArTextureUpdateMode)
```

Текст тела в диапазоне Ctags · строки 1428–1454

```
1434 Строка реализации — AR_TEXTURE_UPDATE_MODE_BIND_TO_TEXTURE_EXTERNAL_OES = 0,
1453 Строка реализации — AR_TEXTURE_UPDATE_MODE_EXPOSE_HARDWARE_BUFFER = 1,
```

<a id="sym-1818885"></a>

## AR_DEFINE_ENUM

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 1475 · function

```
AR_DEFINE_ENUM(ArSemanticMode)
```

Текст тела в диапазоне Ctags · строки 1475–1490

```
1482 Строка реализации — AR_SEMANTIC_MODE_DISABLED = 0,
1489 Строка реализации — AR_SEMANTIC_MODE_ENABLED = 1,
```

<a id="sym-1818886"></a>

## AR_DEFINE_ENUM

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 1501 · function

```
AR_DEFINE_ENUM(ArSemanticLabel)
```

Текст тела в диапазоне Ctags · строки 1501–1539

```
1503 Строка реализации — AR_SEMANTIC_LABEL_UNLABELED = 0,
1506 Строка реализации — AR_SEMANTIC_LABEL_SKY = 1,
1510 Строка реализации — AR_SEMANTIC_LABEL_BUILDING = 2,
1513 Строка реализации — AR_SEMANTIC_LABEL_TREE = 3,
1516 Строка реализации — AR_SEMANTIC_LABEL_ROAD = 4,
1519 Строка реализации — AR_SEMANTIC_LABEL_SIDEWALK = 5,
1523 Строка реализации — AR_SEMANTIC_LABEL_TERRAIN = 6,
1526 Строка реализации — AR_SEMANTIC_LABEL_STRUCTURE = 7,
1531 Строка реализации — AR_SEMANTIC_LABEL_OBJECT = 8,
1534 Строка реализации — AR_SEMANTIC_LABEL_VEHICLE = 9,
1536 Строка реализации — AR_SEMANTIC_LABEL_PERSON = 10,
1538 Строка реализации — AR_SEMANTIC_LABEL_WATER = 11,
```

<a id="sym-1818887"></a>

## AR_DEFINE_ENUM

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 1543 · function

```
AR_DEFINE_ENUM(ArPlaneType)
```

Текст тела в диапазоне Ctags · строки 1543–1549

```
1545 Строка реализации — AR_PLANE_HORIZONTAL_UPWARD_FACING = 0,
1547 Строка реализации — AR_PLANE_HORIZONTAL_DOWNWARD_FACING = 1,
1549 Строка реализации — AR_PLANE_VERTICAL = 2
```

<a id="sym-1818888"></a>

## AR_DEFINE_ENUM

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 1553 · function

```
AR_DEFINE_ENUM(ArLightEstimateState)
```

Текст тела в диапазоне Ctags · строки 1553–1558

```
1556 Строка реализации — AR_LIGHT_ESTIMATE_STATE_NOT_VALID = 0,
1558 Строка реализации — AR_LIGHT_ESTIMATE_STATE_VALID = 1
```

<a id="sym-1818889"></a>

## AR_DEFINE_ENUM

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 1562 · function

```
AR_DEFINE_ENUM(ArPointOrientationMode)
```

Текст тела в диапазоне Ctags · строки 1562–1569

```
1565 Строка реализации — AR_POINT_ORIENTATION_INITIALIZED_TO_IDENTITY = 0,
1569 Строка реализации — AR_POINT_ORIENTATION_ESTIMATED_SURFACE_NORMAL = 1
```

<a id="sym-1818890"></a>

## AR_DEFINE_ENUM

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 1573 · function

```
AR_DEFINE_ENUM(ArInstantPlacementPointTrackingMethod)
```

Текст тела в диапазоне Ctags · строки 1573–1601

```
1577 Строка реализации — AR_INSTANT_PLACEMENT_POINT_TRACKING_METHOD_NOT_TRACKING = 0,
1592 Строка реализации — AR_INSTANT_PLACEMENT_POINT_TRACKING_METHOD_SCREENSPACE_WITH_APPROXIMATE_DISTANCE =  // NOLINT
1593 Строка реализации — 1,
1601 Строка реализации — AR_INSTANT_PLACEMENT_POINT_TRACKING_METHOD_FULL_TRACKING = 2
```

<a id="sym-1818891"></a>

## AR_DEFINE_ENUM

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 1613 · function

```
AR_DEFINE_ENUM(ArCloudAnchorMode)
```

Текст тела в диапазоне Ctags · строки 1613–1642

```
1620 Строка реализации — AR_CLOUD_ANCHOR_MODE_DISABLED = 0,
1641 Строка реализации — AR_CLOUD_ANCHOR_MODE_ENABLED = 1,
```

<a id="sym-1818892"></a>

## AR_DEFINE_ENUM

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 1679 · function

```
AR_DEFINE_ENUM(ArGeospatialMode)
```

Текст тела в диапазоне Ctags · строки 1679–1738

```
1688 Строка реализации — AR_GEOSPATIAL_MODE_DISABLED = 0,
1737 Строка реализации — AR_GEOSPATIAL_MODE_ENABLED = 2,
```

<a id="sym-1818893"></a>

## AR_DEFINE_ENUM

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 1758 · function

```
AR_DEFINE_ENUM(ArStreetscapeGeometryMode)
```

Текст тела в диапазоне Ctags · строки 1758–1770

```
1762 Строка реализации — AR_STREETSCAPE_GEOMETRY_MODE_DISABLED = 0,
1769 Строка реализации — AR_STREETSCAPE_GEOMETRY_MODE_ENABLED = 1,
```

<a id="sym-1818894"></a>

## AR_DEFINE_ENUM

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 1777 · function

```
AR_DEFINE_ENUM(ArStreetscapeGeometryType)
```

Текст тела в диапазоне Ctags · строки 1777–1782

```
1779 Строка реализации — AR_STREETSCAPE_GEOMETRY_TYPE_TERRAIN = 0,
1781 Строка реализации — AR_STREETSCAPE_GEOMETRY_TYPE_BUILDING = 1,
```

<a id="sym-1818895"></a>

## AR_DEFINE_ENUM

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 1791 · function

```
AR_DEFINE_ENUM(ArStreetscapeGeometryQuality)
```

Текст тела в диапазоне Ctags · строки 1791–1804

```
1794 Строка реализации — AR_STREETSCAPE_GEOMETRY_QUALITY_NONE = 0,
1798 Строка реализации — AR_STREETSCAPE_GEOMETRY_QUALITY_BUILDING_LOD_1 = 1,
1803 Строка реализации — AR_STREETSCAPE_GEOMETRY_QUALITY_BUILDING_LOD_2 = 2,
```

<a id="sym-1818896"></a>

## AR_DEFINE_ENUM

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 1810 · function

```
AR_DEFINE_ENUM(ArInstantPlacementMode)
```

Текст тела в диапазоне Ctags · строки 1810–1845

```
1819 Строка реализации — AR_INSTANT_PLACEMENT_MODE_DISABLED = 0,
1844 Строка реализации — AR_INSTANT_PLACEMENT_MODE_LOCAL_Y_UP = 2,
```

<a id="sym-1818897"></a>

## AR_DEFINE_ENUM

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 1849 · function

```
AR_DEFINE_ENUM(ArCoordinates2dType)
```

Текст тела в диапазоне Ctags · строки 1849–1867

```
1851 Строка реализации — AR_COORDINATES_2D_TEXTURE_TEXELS = 0,
1853 Строка реализации — AR_COORDINATES_2D_TEXTURE_NORMALIZED = 1,
1856 Строка реализации — AR_COORDINATES_2D_IMAGE_PIXELS = 2,
1858 Строка реализации — AR_COORDINATES_2D_IMAGE_NORMALIZED = 3,
1861 Строка реализации — AR_COORDINATES_2D_OPENGL_NORMALIZED_DEVICE_COORDINATES = 6,
1863 Строка реализации — AR_COORDINATES_2D_VIEW = 7,
1865 Строка реализации — AR_COORDINATES_2D_VIEW_NORMALIZED = 8,
```

<a id="sym-1818898"></a>

## AR_DEFINE_ENUM

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 1871 · function

```
AR_DEFINE_ENUM(ArCoordinates3dType)
```

Текст тела в диапазоне Ctags · строки 1871–1886

```
1878 Строка реализации — AR_COORDINATES_3D_EIS_TEXTURE_NORMALIZED = 0,
1885 Строка реализации — AR_COORDINATES_3D_EIS_NORMALIZED_DEVICE_COORDINATES = 1,
```

<a id="sym-1818899"></a>

## AR_DEFINE_ENUM

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 1891 · function

```
AR_DEFINE_ENUM(ArCameraConfigFacingDirection)
```

Текст тела в диапазоне Ctags · строки 1891–1920

```
1893 Строка реализации — AR_CAMERA_CONFIG_FACING_DIRECTION_BACK = 0,
1920 Строка реализации — AR_CAMERA_CONFIG_FACING_DIRECTION_FRONT = 1
```

<a id="sym-1818900"></a>

## AR_DEFINE_ENUM

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 1932 · function

```
AR_DEFINE_ENUM(ArFutureState)
```

Текст тела в диапазоне Ctags · строки 1932–1948

```
1938 Строка реализации — AR_FUTURE_STATE_PENDING = 0,
1942 Строка реализации — AR_FUTURE_STATE_CANCELLED = 1,
1947 Строка реализации — AR_FUTURE_STATE_DONE = 2,
```

<a id="sym-1818901"></a>

## AR_DEFINE_ENUM

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 1951 · function

```
AR_DEFINE_ENUM(ArGeospatialAnchorType)
```

Текст тела в диапазоне Ctags · строки 1951–1959

```
1952 Строка реализации — AR_GEOSPATIAL_ANCHOR_TYPE_UNKNOWN = 0,
1954 Строка реализации — AR_GEOSPATIAL_ANCHOR_TYPE_WGS84 = 1,
1956 Строка реализации — AR_GEOSPATIAL_ANCHOR_TYPE_TERRAIN = 2,
1958 Строка реализации — AR_GEOSPATIAL_ANCHOR_TYPE_ROOFTOP = 3,
```

<a id="sym-1818902"></a>

## AR_DEFINE_ENUM

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 1962 · function

```
AR_DEFINE_ENUM(ArGeospatialCreatorPlatform)
```

Текст тела в диапазоне Ctags · строки 1962–1983

```
1965 Строка реализации — AR_GEOSPATIAL_CREATOR_PLATFORM_UNKNOWN = 0,
1969 Строка реализации — AR_GEOSPATIAL_CREATOR_PLATFORM_DISABLED = 1,
1975 Строка реализации — AR_GEOSPATIAL_CREATOR_PLATFORM_OTHER = 2,
1979 Строка реализации — AR_GEOSPATIAL_CREATOR_PLATFORM_ARCORE_EXTENSIONS_UNITY = 3,
1982 Строка реализации — AR_GEOSPATIAL_CREATOR_PLATFORM_ADOBE_AERO = 4,
```

<a id="sym-1818903"></a>

## ArAsFuture

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 1998 · function

```
ArFuture * ArAsFuture(ArHostCloudAnchorFuture * future)
```

AST · строки 1998–2000

```
1999 Возвращает reinterpret_cast<ArFuture *>(future)
```

<a id="sym-1818904"></a>

## ArAsFuture

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 2013 · function

```
ArFuture * ArAsFuture(ArResolveCloudAnchorFuture * future)
```

AST · строки 2013–2015

```
2014 Возвращает reinterpret_cast<ArFuture *>(future)
```

<a id="sym-1818905"></a>

## ArAsFuture

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 2029 · function

```
ArFuture * ArAsFuture(ArResolveAnchorOnTerrainFuture * future)
```

AST · строки 2029–2031

```
2030 Возвращает reinterpret_cast<ArFuture *>(future)
```

<a id="sym-1818906"></a>

## ArAsFuture

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 2044 · function

```
ArFuture * ArAsFuture(ArResolveAnchorOnRooftopFuture * future)
```

AST · строки 2044–2046

```
2045 Возвращает reinterpret_cast<ArFuture *>(future)
```

<a id="sym-1818907"></a>

## ArCoreApk_checkAvailability

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 2079 · prototype

```
void ArCoreApk_checkAvailability(void * env,void * context,ArAvailability * out_availability)
```

Комментарий исходника

```
@ingroup ArCoreApk
Determines if ARCore is supported on this device. This may initiate a query
with a remote service to determine if the device is compatible, in which
case it will return immediately with @p out_availability set to
@c #AR_AVAILABILITY_UNKNOWN_CHECKING.

For ARCore-required apps (as indicated by the <a
href="https://developers.google.com/ar/develop/c/enable-arcore#ar_required">manifest
@c meta-data </a>) this function will assume device compatibility and will
always immediately return one of @c #AR_AVAILABILITY_SUPPORTED_INSTALLED,
@c #AR_AVAILABILITY_SUPPORTED_APK_TOO_OLD, or
@c #AR_AVAILABILITY_SUPPORTED_NOT_INSTALLED.

Note: A result @c #AR_AVAILABILITY_SUPPORTED_INSTALLED only indicates
presence of a suitably versioned ARCore APK. Session creation may still fail
if the ARCore APK has been side-loaded onto an unsupported device.

May be called prior to @c ::ArSession_create.

@param[in] env The application's @c JNIEnv object
@param[in] context A @c JOBject for an Android @c Context.
@param[out] out_availability A pointer to an @c ::ArAvailability to receive
the result.
```

<a id="sym-1818908"></a>

## ArCoreApk_checkAvailabilityAsync

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 2123 · prototype

```
void ArCoreApk_checkAvailabilityAsync(void * env,void * application_context,void * callback_context,ArAvailabilityCallback callback)
```

Комментарий исходника

```
@ingroup ArCoreApk
Asynchronously determines if ARCore is supported on this device. This may
initiate a query with a remote service to determine if the device is
compatible.

The callback will be invoked asynchronously on the Main thread.
Unlike the synchronous function @c ::ArCoreApk_checkAvailability, the result
will never be @c #AR_AVAILABILITY_UNKNOWN_CHECKING.

For ARCore-required apps (as indicated by the <a
href="https://developers.google.com/ar/develop/c/enable-arcore#ar_required">manifest
@c meta-data </a>) this function will assume device compatibility and the
callback will be asynchronously invoked on the Main thread with one of
@c #AR_AVAILABILITY_SUPPORTED_INSTALLED,
@c #AR_AVAILABILITY_SUPPORTED_APK_TOO_OLD, or
@c #AR_AVAILABILITY_SUPPORTED_NOT_INSTALLED.

Note: A result @c #AR_AVAILABILITY_SUPPORTED_INSTALLED only indicates
presence of a suitably versioned ARCore APK. Session creation may still fail
if the ARCore APK has been side-loaded onto an unsupported device.

May be called prior to @c ::ArSession_create.

@param[in] env The current thread's @c JNIEnv object
@param[in] application_context A @c JOBject for an Android @c Context.
@param[in] callback_context An arbitrary pointer which will be passed as the
first argument to the callback.
@param[in] callback The callback to invoke with the result on the Main
thread. Must not be @c NULL.
```

<a id="sym-1818909"></a>

## ArCoreApk_requestInstall

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 2187 · prototype

```
ArStatus ArCoreApk_requestInstall(void * env,void * application_activity,int32_t user_requested_install,ArInstallStatus * out_install_status)
```

Комментарий исходника

```
@ingroup ArCoreApk
On supported devices initiates download and installation of
Google Play Services for AR (ARCore) and ARCore device profile data, see
https://developers.google.com/ar/develop/c/enable-arcore.

Do not call this function unless @c ::ArCoreApk_checkAvailability has
returned either @c #AR_AVAILABILITY_SUPPORTED_APK_TOO_OLD or
@c #AR_AVAILABILITY_SUPPORTED_NOT_INSTALLED.

When your application launches or wishes to enter AR mode, call this
function with @p user_requested_install = 1.

If Google Play Services for AR and device profile data are fully installed
and up to date, this function will set @p out_install_status to
@c #AR_INSTALL_STATUS_INSTALLED.

If Google Play Services for AR or device profile data is not installed or
not up to date, the function will set @p out_install_status to
@c #AR_INSTALL_STATUS_INSTALL_REQUESTED and return immediately. The current
activity will then pause while the user is prompted to install
Google Play Services for AR (market://details?id=com.google.ar.core) and/or
ARCore downloads required device profile data.

When your activity resumes, call this function again, this time with
@p user_requested_install = 0. This will either set @p out_install_status
to @c #AR_INSTALL_STATUS_INSTALLED or return an error code indicating the
reason that installation could not be completed.

Once this function returns with @p out_install_status set to
@c #AR_INSTALL_STATUS_INSTALLED, it is safe to call @c ::ArSession_create.

Side-loading Google Play Services for AR (ARCore) on unsupported devices
will not work. Although @c ::ArCoreApk_checkAvailability may return
@c #AR_AVAILABILITY_SUPPORTED_APK_TOO_OLD or
@c #AR_AVAILABILITY_SUPPORTED_INSTALLED after side-loading the ARCore APK,
the device will still fail to create an AR session, because it is unable to
locate the required ARCore device profile data.

For more control over the message displayed and ease of exiting the process,
see @c ::ArCoreApk_requestInstallCustom.

<b>Caution:</b> The value of @p *out_install_status is only valid when
@c #AR_SUCCESS is returned.  Otherwise this value must be ignored.

@param[in] env The application's @c JNIEnv object
@param[in] application_activity A @c JObject referencing the application's
current Android @c Activity.
@param[in] user_requested_install if set, override the previous installation
failure message and always show the installation interface.
@param[out] out_install_status A pointer to an @c ::ArInstallStatus to
receive the resulting install status, if successful. Value is only valid
when the return value is @c #AR_SUCCESS.
@return @c #AR_SUCCESS, or any of:
- @c #AR_ERROR_FATAL if an error occurs while checking for or requesting
installation
- @c #AR_UNAVAILABLE_DEVICE_NOT_COMPATIBLE if ARCore is not supported
on this device.
- @c #AR_UNAVAILABLE_USER_DECLINED_INSTALLATION if the user previously
declined installation.
```

<a id="sym-1818910"></a>

## ArCoreApk_requestInstallCustom

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 2223 · prototype

```
ArStatus ArCoreApk_requestInstallCustom(void * env,void * application_activity,int32_t user_requested_install,ArInstallBehavior install_behavior,ArInstallUserMessageType message_type,ArInstallStatus * out_install_status)
```

Комментарий исходника

```
@ingroup ArCoreApk
Initiates installation of Google Play Services for AR (ARCore) and required
device profile data, with configurable behavior.

This is a more flexible version of @c ::ArCoreApk_requestInstall, allowing
the application control over the initial informational dialog and ease of
exiting or cancelling the installation.

Refer to @c ::ArCoreApk_requestInstall for correct use and expected runtime
behavior.

@param[in] env The application's @c JNIEnv object
@param[in] application_activity A @c JObject referencing the application's
current Android @c Activity.
@param[in] user_requested_install if set, override the previous installation
failure message and always show the installation interface.
@param[in] install_behavior controls the presence of the cancel button at
the user education screen and if tapping outside the education screen or
install-in-progress screen causes them to dismiss.
@param[in] message_type controls the text of the of message displayed
before showing the install prompt, or disables display of this message.
@param[out] out_install_status A pointer to an @c ::ArInstallStatus to
receive the resulting install status, if successful. Value is only valid
when the return value is @c #AR_SUCCESS.
@return @c #AR_SUCCESS, or any of:
- @c #AR_ERROR_FATAL if an error occurs while checking for or requesting
installation
- @c #AR_UNAVAILABLE_DEVICE_NOT_COMPATIBLE if ARCore is not supported
on this device.
- @c #AR_UNAVAILABLE_USER_DECLINED_INSTALLATION if the user previously
declined installation.
```

<a id="sym-1818911"></a>

## ArSession_create

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 2265 · prototype

```
ArStatus ArSession_create(void * env,void * context,ArSession ** out_session_pointer)
```

Комментарий исходника

```
@ingroup ArSession
Creates a new ARCore session.  Prior to calling this function, your app must
check that ARCore is installed by verifying that either:

- @c ::ArCoreApk_requestInstall or @c ::ArCoreApk_requestInstallCustom
returns
@c #AR_INSTALL_STATUS_INSTALLED, or
- @c ::ArCoreApk_checkAvailability returns
@c #AR_AVAILABILITY_SUPPORTED_INSTALLED.

This check must be performed prior to creating an @c ::ArSession, otherwise
@c ::ArSession creation will fail, and subsequent installation or upgrade of
ARCore will require an app restart and might cause Android to kill your app.

@param[in]  env                 The application's @c JNIEnv object
@param[in]  context A @c JObject for an Android @c Context
@param[out] out_session_pointer A pointer to an @c ::ArSession* to receive
the address of the newly allocated session.
@return @c #AR_SUCCESS or any of:
- @c #AR_ERROR_FATAL if an internal error occurred while creating the
session. `adb logcat` may contain useful information.
- @c #AR_ERROR_CAMERA_PERMISSION_NOT_GRANTED if your app does not have the
[CAMERA](https://developer.android.com/reference/android/Manifest.permission.html#CAMERA)
permission.
- @c #AR_UNAVAILABLE_ARCORE_NOT_INSTALLED if the ARCore APK is not present.
This can be prevented by the installation check described above.
- @c #AR_UNAVAILABLE_DEVICE_NOT_COMPATIBLE if the device is not compatible
with ARCore.  If encountered after completing the installation check, this
usually indicates a user has side-loaded ARCore onto an incompatible
device.
- @c #AR_UNAVAILABLE_APK_TOO_OLD if the installed ARCore APK is too old for
the ARCore SDK with which this application was built. This can be
prevented by the installation check described above.
- @c #AR_UNAVAILABLE_SDK_TOO_OLD if the ARCore SDK that this app was built
with is too old and no longer supported by the installed ARCore APK.
```

<a id="sym-1818912"></a>

## ArSession_createWithFeatures

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 2309 · prototype

```
ArStatus ArSession_createWithFeatures(void * env,void * context,const ArSessionFeature * features,ArSession ** out_session_pointer)
```

Комментарий исходника

```
@ingroup ArSession
Creates a new ARCore session requesting additional features.  Prior to
calling this function, your app must check that ARCore is installed by
verifying that either:

- @c ::ArCoreApk_requestInstall or @c ::ArCoreApk_requestInstallCustom
returns
@c #AR_INSTALL_STATUS_INSTALLED, or
- @c ::ArCoreApk_checkAvailability returns
@c #AR_AVAILABILITY_SUPPORTED_INSTALLED.

This check must be performed prior to creating an @c ::ArSession, otherwise
@c ::ArSession creation will fail, and subsequent installation or upgrade of
ARCore will require an app restart and might cause Android to kill your app.

@param[in]  env                 The application's @c JNIEnv object
@param[in]  context A @c JObject for an Android @c Context
@param[in]  features            The list of requested features, terminated
by with @c #AR_SESSION_FEATURE_END_OF_LIST.
@param[out] out_session_pointer A pointer to an @c ::ArSession* to receive
the address of the newly allocated session.
@return @c #AR_SUCCESS or any of:
- @c #AR_ERROR_FATAL if an internal error occurred while creating the
session. `adb logcat` may contain useful information.
- @c #AR_ERROR_CAMERA_PERMISSION_NOT_GRANTED if your app does not have the
[CAMERA](https://developer.android.com/reference/android/Manifest.permission.html#CAMERA)
permission.
- @c #AR_ERROR_INVALID_ARGUMENT if the requested features are mutually
incompatible.  See @c ::ArSessionFeature for details.
- @c #AR_UNAVAILABLE_ARCORE_NOT_INSTALLED if the ARCore APK is not present.
This can be prevented by the installation check described above.
- @c #AR_UNAVAILABLE_DEVICE_NOT_COMPATIBLE if the device is not compatible
with ARCore.  If encountered after completing the installation check, this
usually indicates a user has side-loaded ARCore onto an incompatible
device.
- @c #AR_UNAVAILABLE_APK_TOO_OLD if the installed ARCore APK is too old for
the ARCore SDK with which this application was built. This can be
prevented by the installation check described above.
- @c #AR_UNAVAILABLE_SDK_TOO_OLD if the ARCore SDK that this app was built
with is too old and no longer supported by the installed ARCore APK.
```

<a id="sym-1818913"></a>

## ArFuture_getState

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 2323 · prototype

```
void ArFuture_getState(const ArSession * session,const ArFuture * future,ArFutureState * out_state)
```

Комментарий исходника

```
@ingroup ArFuture
Gets the state of an asynchronous operation. See @c ::ArFutureState and
@ref future_concept "Futures in ARCore" for more details.

@param[in] session    The ARCore session.
@param[in] future     The handle for the asynchronous operation.
@param[out] out_state The state of the operation.
```

<a id="sym-1818914"></a>

## ArFuture_cancel

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 2337 · prototype

```
void ArFuture_cancel(const ArSession * session,ArFuture * future,int32_t * out_was_cancelled)
```

Комментарий исходника

```
@ingroup ArFuture
Tries to cancel execution of this operation. @p out_was_cancelled will be
set to 1 if the operation was cancelled by this invocation, and in that case
it is a best practice to free @c context memory provided to the
@ref future_callback "callback", if any.

@param[in] session The ARCore session.
@param[in] future The handle for the asynchronous operation.
@param[out] out_was_cancelled Set to 1 if this invocation successfully
cancelled the operation, 0 otherwise. You may pass @c NULL.
```

<a id="sym-1818915"></a>

## ArFuture_release

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 2346 · prototype

```
void ArFuture_release(ArFuture * future)
```

Комментарий исходника

```
@ingroup ArFuture
Releases a reference to a future. This does not mean that the operation will
be terminated - see @ref future_cancellation "cancelling a future".

This function may safely be called with @c NULL - it will do nothing.
```

<a id="sym-1818916"></a>

## ArConfig_create

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 2355 · prototype

```
void ArConfig_create(const ArSession * session,ArConfig ** out_config)
```

Комментарий исходника

```
@ingroup ArConfig
Creates a new configuration object and initializes it to a sensible default
configuration. Plane detection and Lighting Estimation are enabled, and
blocking update is selected. This configuration is guaranteed to be
supported on all devices that support ARCore.
```

<a id="sym-1818917"></a>

## ArConfig_destroy

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 2359 · prototype

```
void ArConfig_destroy(ArConfig * config)
```

Комментарий исходника

```
@ingroup ArConfig
Releases memory used by the provided configuration object.
```

<a id="sym-1818918"></a>

## ArConfig_getLightEstimationMode

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 2364 · prototype

```
void ArConfig_getLightEstimationMode(const ArSession * session,const ArConfig * config,ArLightEstimationMode * light_estimation_mode)
```

Комментарий исходника

```
@ingroup ArConfig
Stores the currently configured @c ::ArLightEstimationMode mode into
@p *light_estimation_mode.
```

<a id="sym-1818919"></a>

## ArConfig_setLightEstimationMode

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 2372 · prototype

```
void ArConfig_setLightEstimationMode(const ArSession * session,ArConfig * config,ArLightEstimationMode light_estimation_mode)
```

Комментарий исходника

```
@ingroup ArConfig
Sets the desired @c ::ArLightEstimationMode. See @c ::ArLightEstimationMode
for available options.
```

<a id="sym-1818920"></a>

## ArConfig_getPlaneFindingMode

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 2380 · prototype

```
void ArConfig_getPlaneFindingMode(const ArSession * session,const ArConfig * config,ArPlaneFindingMode * plane_finding_mode)
```

Комментарий исходника

```
@ingroup ArConfig
Stores the currently configured plane finding mode into
@p *plane_finding_mode.
```

<a id="sym-1818921"></a>

## ArConfig_setPlaneFindingMode

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 2387 · prototype

```
void ArConfig_setPlaneFindingMode(const ArSession * session,ArConfig * config,ArPlaneFindingMode plane_finding_mode)
```

Комментарий исходника

```
@ingroup ArConfig
Sets the desired plane finding mode. See @c ::ArPlaneFindingMode for
available options.
```

<a id="sym-1818922"></a>

## ArConfig_getUpdateMode

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 2394 · prototype

```
void ArConfig_getUpdateMode(const ArSession * session,const ArConfig * config,ArUpdateMode * update_mode)
```

Комментарий исходника

```
@ingroup ArConfig
Stores the currently configured behavior of @c ::ArSession_update into
@p *update_mode.
```

<a id="sym-1818923"></a>

## ArConfig_setUpdateMode

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 2401 · prototype

```
void ArConfig_setUpdateMode(const ArSession * session,ArConfig * config,ArUpdateMode update_mode)
```

Комментарий исходника

```
@ingroup ArConfig
Sets the behavior of @c ::ArSession_update. See
@c ::ArUpdateMode for available options.
```

<a id="sym-1818924"></a>

## ArConfig_getCloudAnchorMode

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 2407 · prototype

```
void ArConfig_getCloudAnchorMode(const ArSession * session,const ArConfig * config,ArCloudAnchorMode * out_cloud_anchor_mode)
```

Комментарий исходника

```
@ingroup ArConfig
Gets the current Cloud Anchor mode from the @c ::ArConfig.
```

<a id="sym-1818925"></a>

## ArConfig_setCloudAnchorMode

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 2414 · prototype

```
void ArConfig_setCloudAnchorMode(const ArSession * session,ArConfig * config,ArCloudAnchorMode cloud_anchor_mode)
```

Комментарий исходника

```
@ingroup ArConfig
Sets the desired cloud configuration. See @c ::ArCloudAnchorMode for
available options.
```

<a id="sym-1818926"></a>

## ArConfig_setAugmentedImageDatabase

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 2427 · prototype

```
void ArConfig_setAugmentedImageDatabase(const ArSession * session,ArConfig * config,const ArAugmentedImageDatabase * augmented_image_database)
```

Комментарий исходника

```
@ingroup ArConfig
Sets the image database in the session configuration.

Any images in the currently active image database that have a
@c #AR_TRACKING_STATE_TRACKING or @c #AR_TRACKING_STATE_PAUSED state will
immediately be set to the @c #AR_TRACKING_STATE_STOPPED state if a different
or @c NULL image database is set.

This function makes a copy of the image database.
```

<a id="sym-1818927"></a>

## ArConfig_getAugmentedImageDatabase

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 2440 · prototype

```
void ArConfig_getAugmentedImageDatabase(const ArSession * session,const ArConfig * config,ArAugmentedImageDatabase * out_augmented_image_database)
```

Комментарий исходника

```
@ingroup ArConfig
Returns the image database from the session configuration.

This function returns a copy of the internally stored image database, so any
changes to the copy will not affect the current configuration or session.

If no @c ::ArAugmentedImageDatabase has been configured, a new empty
database will be constructed using @c ::ArAugmentedImageDatabase_create.
```

<a id="sym-1818928"></a>

## ArConfig_getTextureUpdateMode

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 2448 · prototype

```
void ArConfig_getTextureUpdateMode(const ArSession * session,const ArConfig * config,ArTextureUpdateMode * out_texture_update_mode)
```

Комментарий исходника

```
@ingroup ArConfig
Stores the desired texture update mode from the given @p config into
@p out_texture_update_mode.
```

<a id="sym-1818929"></a>

## ArConfig_setTextureUpdateMode

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 2460 · prototype

```
void ArConfig_setTextureUpdateMode(const ArSession * session,ArConfig * config,ArTextureUpdateMode texture_update_mode)
```

Комментарий исходника

```
@ingroup ArConfig
Sets the desired texture update mode. See @c ::ArTextureUpdateMode for
available options.

Some values for @p texture_update_mode may not be supported on the current
device. If an unsupported value is set, @c ::ArSession_configure will throw
@c #AR_ERROR_UNSUPPORTED_CONFIGURATION.
```

<a id="sym-1818930"></a>

## ArConfig_getAugmentedFaceMode

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 2467 · prototype

```
void ArConfig_getAugmentedFaceMode(const ArSession * session,const ArConfig * config,ArAugmentedFaceMode * augmented_face_mode)
```

Комментарий исходника

```
@ingroup ArConfig
Stores the currently configured augmented face mode into
@p *augmented_face_mode.
```

<a id="sym-1818931"></a>

## ArConfig_setAugmentedFaceMode

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 2475 · prototype

```
void ArConfig_setAugmentedFaceMode(const ArSession * session,ArConfig * config,ArAugmentedFaceMode augmented_face_mode)
```

Комментарий исходника

```
@ingroup ArConfig
Sets the desired face mode. See @c ::ArAugmentedFaceMode for
available options. Augmented Faces is currently only supported when using
the front-facing (selfie) camera.
```

<a id="sym-1818932"></a>

## ArConfig_setFocusMode

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 2502 · prototype

```
void ArConfig_setFocusMode(const ArSession * session,ArConfig * config,ArFocusMode focus_mode)
```

Комментарий исходника

```
@ingroup ArConfig
On supported devices, selects the desired camera focus mode. On these
devices, the default desired focus mode is currently @c
#AR_FOCUS_MODE_FIXED, although this default might change in the future. See
the <a
href="https://developers.google.com/ar/devices">ARCore
supported devices</a> page for a list of devices on which ARCore does not
support changing the desired focus mode.

For optimal AR tracking performance, use the focus mode provided by the
default session config. While capturing pictures or video, use
@c #AR_FOCUS_MODE_AUTO. For optimal AR  tracking, revert to the default
focus mode once auto focus behavior is no longer needed. If your app
requires fixed focus camera, set @c #AR_FOCUS_MODE_FIXED before enabling the
AR session. This ensures that your app always uses fixed focus, even if the
default camera config focus mode changes in a future release.

To determine whether the configured ARCore camera supports auto focus, check
@c ACAMERA_LENS_INFO_MINIMUM_FOCUS_DISTANCE, which is 0 for fixed-focus
cameras.

The desired focus mode is ignored while an MP4 dataset file is being played
back.
```

<a id="sym-1818933"></a>

## ArConfig_getFocusMode

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 2512 · prototype

```
void ArConfig_getFocusMode(const ArSession * session,ArConfig * config,ArFocusMode * focus_mode)
```

Комментарий исходника

```
@ingroup ArConfig
Stores the currently configured desired focus mode into @p *focus_mode.
Note: The desired focus mode may be different from the actual focus
mode. See the
<a href="https://developers.google.com/ar/devices">ARCore
supported devices page</a> for a list of affected devices.
```

<a id="sym-1818934"></a>

## ArConfig_getFlashMode

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 2522 · prototype

```
void ArConfig_getFlashMode(const ArSession * session,const ArConfig * config,ArFlashMode * out_flash_mode)
```

Комментарий исходника

```
@ingroup ArConfig
Gets the current camera flash mode set on this config object.

@param[in]    session          The ARCore session.
@param[in]    config           The configuration object.
@param[inout] out_flash_mode   The current camera flash mode.
```

<a id="sym-1818935"></a>

## ArConfig_setFlashMode

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 2539 · prototype

```
void ArConfig_setFlashMode(const ArSession * session,ArConfig * config,ArFlashMode flash_mode)
```

Комментарий исходника

```
@ingroup ArConfig
Sets the camera flash mode.

See @c ::ArFlashMode for available options. The default flash
mode is @c #AR_FLASH_MODE_OFF. Note, on devices where camera flash hardware
is not supported, calling this function will do nothing.
See the <a
href="https://developers.google.com/ar/develop/camera/flash/c">documentation
page</a> for more information on how to query device flash capability.

@param[in]   session      The ARCore session.
@param[in]   config       The configuration object.
@param[in]   flash_mode   The desired camera flash mode.
```

<a id="sym-1818936"></a>

## ArConfig_getImageStabilizationMode

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 2550 · prototype

```
void ArConfig_getImageStabilizationMode(const ArSession * session,const ArConfig * config,ArImageStabilizationMode * out_image_stabilization_mode)
```

Комментарий исходника

```
@ingroup ArConfig
Gets the camera image stabilization mode set on this config
object.

@param[in]    session          The ARCore session.
@param[in]    config           The configuration object.
@param[inout] out_image_stabilization_mode     The current EIS mode.
```

<a id="sym-1818937"></a>

## ArConfig_setImageStabilizationMode

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 2565 · prototype

```
void ArConfig_setImageStabilizationMode(const ArSession * session,ArConfig * config,ArImageStabilizationMode image_stabilization_mode)
```

Комментарий исходника

```
@ingroup ArConfig
Sets the camera image stabilization mode.

See @c ::ArImageStabilizationMode for available options. Currently, the
default image stabilization mode is @c #AR_IMAGE_STABILIZATION_MODE_OFF.

@param[in]   session      The ARCore session.
@param[in]   config       The configuration object.
@param[in]   image_stabilization_mode     The desired camera image
stabilization mode.
```

<a id="sym-1818938"></a>

## ArConfig_setGeospatialMode

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 2572 · prototype

```
void ArConfig_setGeospatialMode(const ArSession * session,ArConfig * config,ArGeospatialMode geospatial_mode)
```

Комментарий исходника

```
@ingroup ArConfig
Sets the Geospatial mode. See @c ::ArGeospatialMode for available options.
```

<a id="sym-1818939"></a>

## ArConfig_getGeospatialMode

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 2583 · prototype

```
void ArConfig_getGeospatialMode(const ArSession * session,const ArConfig * config,ArGeospatialMode * out_geospatial_mode)
```

Комментарий исходника

```
@ingroup ArConfig
Gets the current geospatial mode set on the configuration.

@param[in]   session             The ARCore session.
@param[in]   config              The configuration object.
@param[out]  out_geospatial_mode The current geospatial mode set on the
config.
```

<a id="sym-1818940"></a>

## ArConfig_setStreetscapeGeometryMode

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 2590 · prototype

```
void ArConfig_setStreetscapeGeometryMode(const ArSession * session,ArConfig * config,ArStreetscapeGeometryMode streetscape_geometry_mode)
```

Комментарий исходника

```
@ingroup ArConfig
Sets the desired configuration for the Streetscape Geometry API. See @c
::ArStreetscapeGeometryMode for available options and usage information.
```

<a id="sym-1818941"></a>

## ArConfig_getStreetscapeGeometryMode

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 2602 · prototype

```
void ArConfig_getStreetscapeGeometryMode(const ArSession * session,const ArConfig * config,ArStreetscapeGeometryMode * out_streetscape_geometry_mode)
```

Комментарий исходника

```
@ingroup ArConfig
Gets the current Streetscape Geometry mode set on the configuration.

@param[in]   session             The ARCore session.
@param[in]   config              The configuration object.
@param[out]  out_streetscape_geometry_mode The current @c
::ArStreetscapeGeometry mode set on the config.
```

<a id="sym-1818942"></a>

## ArConfig_getDepthMode

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 2609 · prototype

```
void ArConfig_getDepthMode(const ArSession * session,const ArConfig * config,ArDepthMode * out_depth_mode)
```

Комментарий исходника

```
@ingroup ArConfig
Gets the currently configured desired @c ::ArDepthMode.
```

<a id="sym-1818943"></a>

## ArConfig_getSemanticMode

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 2615 · prototype

```
void ArConfig_getSemanticMode(const ArSession * session,const ArConfig * config,ArSemanticMode * out_semantic_mode)
```

Комментарий исходника

```
@ingroup ArConfig
Gets the currently configured @c ::ArSemanticMode.
```

<a id="sym-1818944"></a>

## ArConfig_setDepthMode

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 2633 · prototype

```
void ArConfig_setDepthMode(const ArSession * session,ArConfig * config,ArDepthMode mode)
```

Комментарий исходника

```
@ingroup ArConfig
Sets the desired @c ::ArDepthMode.

Notes:
- Not all devices support all modes. Use @c ::ArSession_isDepthModeSupported
to determine whether the current device and the selected camera support a
particular depth mode.
- With depth enabled through this call, calls to
@c ::ArFrame_acquireDepthImage16Bits and
@c ::ArFrame_acquireRawDepthImage16Bits can be made to acquire the latest
computed depth image.
- With depth enabled through this call, calling @c ::ArFrame_hitTest
generates an @c ::ArHitResultList that also includes @c ::ArDepthPoint
values that are sampled from the latest computed depth image.
```

<a id="sym-1818945"></a>

## ArConfig_setSemanticMode

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 2644 · prototype

```
void ArConfig_setSemanticMode(const ArSession * session,ArConfig * config,ArSemanticMode semantic_mode)
```

Комментарий исходника

```
@ingroup ArConfig
Sets the desired configuration for the Scene Semantics API. See
@c ::ArSemanticMode for available options and usage information.

Not all devices support all modes. Use
@c ::ArSession_isSemanticModeSupported to determine whether the current
device and the selected camera support a particular semantic mode.
```

<a id="sym-1818946"></a>

## ArConfig_setInstantPlacementMode

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 2650 · prototype

```
void ArConfig_setInstantPlacementMode(const ArSession * session,ArConfig * config,ArInstantPlacementMode instant_placement_mode)
```

Комментарий исходника

```
@ingroup ArConfig
Sets the current Instant Placement mode from the @c ::ArConfig.
```

<a id="sym-1818947"></a>

## ArConfig_getInstantPlacementMode

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 2657 · prototype

```
void ArConfig_getInstantPlacementMode(const ArSession * session,const ArConfig * config,ArInstantPlacementMode * instant_placement_mode)
```

Комментарий исходника

```
@ingroup ArConfig
Gets the current Instant Placement Region mode from the @c ::ArConfig.
```

<a id="sym-1818948"></a>

## ArCameraConfigList_create

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 2672 · prototype

```
void ArCameraConfigList_create(const ArSession * session,ArCameraConfigList ** out_list)
```

Комментарий исходника

```
@ingroup ArCameraConfig
Creates a camera config list object.

@param[in]   session      The ARCore session
@param[out]  out_list     A pointer to an @c ::ArCameraConfigList* to
receive the address of the newly allocated @c ::ArCameraConfigList.
```

<a id="sym-1818949"></a>

## ArCameraConfigList_destroy

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 2678 · prototype

```
void ArCameraConfigList_destroy(ArCameraConfigList * list)
```

Комментарий исходника

```
@ingroup ArCameraConfig
Releases the memory used by a camera config list object,
along with all the camera config references it holds.
```

<a id="sym-1818950"></a>

## ArCameraConfigList_getSize

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 2682 · prototype

```
void ArCameraConfigList_getSize(const ArSession * session,const ArCameraConfigList * list,int32_t * out_size)
```

Комментарий исходника

```
@ingroup ArCameraConfig
Retrieves the number of camera configs in this list.
```

<a id="sym-1818951"></a>

## ArCameraConfigList_getItem

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 2688 · prototype

```
void ArCameraConfigList_getItem(const ArSession * session,const ArCameraConfigList * list,int32_t index,ArCameraConfig * out_camera_config)
```

Комментарий исходника

```
@ingroup ArCameraConfig
Retrieves the specific camera config based on the position in this list.
```

<a id="sym-1818952"></a>

## ArCameraConfig_create

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 2701 · prototype

```
void ArCameraConfig_create(const ArSession * session,ArCameraConfig ** out_camera_config)
```

Комментарий исходника

```
@ingroup ArCameraConfig
Creates a camera config object.

@param[in]   session            The ARCore session
@param[out]  out_camera_config  Pointer to an @c ::ArCameraConfig* to
receive the address of the newly allocated @c ::ArCameraConfig.
```

<a id="sym-1818953"></a>

## ArCameraConfig_destroy

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 2706 · prototype

```
void ArCameraConfig_destroy(ArCameraConfig * camera_config)
```

Комментарий исходника

```
@ingroup ArCameraConfig
Releases the memory used by a camera config object.
```

<a id="sym-1818954"></a>

## ArCameraConfig_getImageDimensions

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 2710 · prototype

```
void ArCameraConfig_getImageDimensions(const ArSession * session,const ArCameraConfig * camera_config,int32_t * out_width,int32_t * out_height)
```

Комментарий исходника

```
@ingroup ArCameraConfig
Obtains the CPU camera image dimensions for the given camera config.
```

<a id="sym-1818955"></a>

## ArCameraConfig_getTextureDimensions

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 2717 · prototype

```
void ArCameraConfig_getTextureDimensions(const ArSession * session,const ArCameraConfig * camera_config,int32_t * out_width,int32_t * out_height)
```

Комментарий исходника

```
@ingroup ArCameraConfig
Obtains the GPU texture dimensions for the given camera config.
```

<a id="sym-1818956"></a>

## ArCameraConfig_getFpsRange

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 2728 · prototype

```
void ArCameraConfig_getFpsRange(const ArSession * session,const ArCameraConfig * camera_config,int32_t * out_min_fps,int32_t * out_max_fps)
```

Комментарий исходника

```
@ingroup ArCameraConfig
Obtains the minimum and maximum camera capture rate in frames per second
(fps) for the current camera config. Actual capture frame rate will vary
within this range, depending on lighting conditions. Frame rates will
generally be lower under poor lighting conditions to accommodate longer
exposure times.
```

<a id="sym-1818957"></a>

## ArCameraConfig_getDepthSensorUsage

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 2736 · prototype

```
void ArCameraConfig_getDepthSensorUsage(const ArSession * session,const ArCameraConfig * camera_config,uint32_t * out_depth_sensor_usage)
```

Комментарий исходника

```
@ingroup ArCameraConfig
Gets the depth sensor usage settings. @p out_depth_sensor_usage will contain
one of the values from @c ::ArCameraConfigDepthSensorUsage enum.
```

<a id="sym-1818958"></a>

## ArCameraConfig_getCameraId

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 2744 · prototype

```
void ArCameraConfig_getCameraId(const ArSession * session,const ArCameraConfig * camera_config,char ** out_camera_id)
```

Комментарий исходника

```
@ingroup ArCameraConfig
Obtains the camera id for the given camera config which is obtained from the
list of ARCore compatible camera configs. The acquired ID must be released
after use by the @c ::ArString_release function.
```

<a id="sym-1818959"></a>

## ArCameraConfig_getFacingDirection

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 2750 · prototype

```
void ArCameraConfig_getFacingDirection(const ArSession * session,const ArCameraConfig * camera_config,ArCameraConfigFacingDirection * out_facing)
```

Комментарий исходника

```
@ingroup ArCameraConfig
Obtains the facing direction of the camera selected by this config.
```

<a id="sym-1818960"></a>

## AR_DEFINE_ENUM

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 2762 · function

```
AR_DEFINE_ENUM(ArCameraConfigTargetFps)
```

Текст тела в диапазоне Ctags · строки 2762–2780

```
2768 Строка реализации — AR_CAMERA_CONFIG_TARGET_FPS_30 = 0x0001,
2779 Строка реализации — AR_CAMERA_CONFIG_TARGET_FPS_60 = 0x0002,
```

<a id="sym-1818961"></a>

## AR_DEFINE_ENUM

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 2784 · function

```
AR_DEFINE_ENUM(ArCameraConfigDepthSensorUsage)
```

Текст тела в диапазоне Ctags · строки 2784–2813

```
2797 Строка реализации — AR_CAMERA_CONFIG_DEPTH_SENSOR_USAGE_REQUIRE_AND_USE = 0x0001,
2812 Строка реализации — AR_CAMERA_CONFIG_DEPTH_SENSOR_USAGE_DO_NOT_USE = 0x0002,
```

<a id="sym-1818962"></a>

## AR_DEFINE_ENUM

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 2818 · function

```
AR_DEFINE_ENUM(ArCameraConfigStereoCameraUsage)
```

Текст тела в диапазоне Ctags · строки 2818–2850

```
2835 Строка реализации — AR_CAMERA_CONFIG_STEREO_CAMERA_USAGE_REQUIRE_AND_USE = 0x0001,
2849 Строка реализации — AR_CAMERA_CONFIG_STEREO_CAMERA_USAGE_DO_NOT_USE = 0x0002,
```

<a id="sym-1818963"></a>

## ArCameraConfig_getStereoCameraUsage

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 2858 · prototype

```
void ArCameraConfig_getStereoCameraUsage(const ArSession * session,const ArCameraConfig * camera_config,ArCameraConfigStereoCameraUsage * out_stereo_camera_usage)
```

Комментарий исходника

```
@ingroup ArCameraConfig
Gets the stereo multi-camera
(https://source.android.com/devices/camera/multi-camera) usage settings. @p
out_stereo_camera_usage will contain one of the values from
@c ::ArCameraConfigStereoCameraUsage enum.
TODO(b/166280987) Finalize documentation
```

<a id="sym-1818964"></a>

## ArCameraConfigFilter_create

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 2869 · prototype

```
void ArCameraConfigFilter_create(const ArSession * session,ArCameraConfigFilter ** out_filter)
```

Комментарий исходника

```
@ingroup ArCameraConfigFilter
Creates a camera config filter object.

@param[in]   session     The ARCore session
@param[out]  out_filter  A pointer to an @c ::ArCameraConfigFilter* to
receive the address of the newly allocated @c ::ArCameraConfigFilter
```

<a id="sym-1818965"></a>

## ArCameraConfigFilter_destroy

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 2876 · prototype

```
void ArCameraConfigFilter_destroy(ArCameraConfigFilter * filter)
```

Комментарий исходника

```
@ingroup ArCameraConfigFilter
Releases memory used by the provided camera config filter object.

@param[in] filter The filter to release memory for.
```

<a id="sym-1818966"></a>

## ArCameraConfigFilter_setTargetFps

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 2885 · prototype

```
void ArCameraConfigFilter_setTargetFps(const ArSession * session,ArCameraConfigFilter * filter,uint32_t fps_filters)
```

Комментарий исходника

```
@ingroup ArCameraConfigFilter
Sets the desired framerates to allow.

@param[in] session     The ARCore session
@param[in, out] filter The filter object to change
@param[in] fps_filters A 32bit integer representing multiple
@c ::ArCameraConfigTargetFps values, bitwise-or'd together
```

<a id="sym-1818967"></a>

## ArCameraConfigFilter_getTargetFps

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 2896 · prototype

```
void ArCameraConfigFilter_getTargetFps(const ArSession * session,ArCameraConfigFilter * filter,uint32_t * out_fps_filters)
```

Комментарий исходника

```
@ingroup ArCameraConfigFilter
Gets the desired framerates to allow.

@param[in]  session         The ARCore session
@param[in]  filter          The filter object to query
@param[out] out_fps_filters To be filled in with the desired framerates
allowed
```

<a id="sym-1818968"></a>

## ArCameraConfigFilter_setDepthSensorUsage

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 2908 · prototype

```
void ArCameraConfigFilter_setDepthSensorUsage(const ArSession * session,ArCameraConfigFilter * filter,uint32_t depth_sensor_usage_filters)
```

Комментарий исходника

```
@ingroup ArCameraConfigFilter
Sets the desired depth sensor usages to allow.

@param[in]      session                    The ARCore session
@param[in, out] filter                     The filter object to change
@param[in]      depth_sensor_usage_filters A 32bit integer representing
multiple @c ::ArCameraConfigDepthSensorUsage values, bitwise-or'd
together
```

<a id="sym-1818969"></a>

## ArCameraConfigFilter_getDepthSensorUsage

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 2920 · prototype

```
void ArCameraConfigFilter_getDepthSensorUsage(const ArSession * session,ArCameraConfigFilter * filter,uint32_t * out_depth_sensor_usage)
```

Комментарий исходника

```
@ingroup ArCameraConfigFilter
Gets the desired depth sensor usages to allow.

@param[in]  session                The ARCore session
@param[in]  filter                 The filter object to query
@param[out] out_depth_sensor_usage To be filled in with the desired depth
sensor usages allowed
```

<a id="sym-1818970"></a>

## ArCameraConfigFilter_setStereoCameraUsage

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 2935 · prototype

```
void ArCameraConfigFilter_setStereoCameraUsage(const ArSession * session,ArCameraConfigFilter * filter,uint32_t stereo_camera_usage_filters)
```

Комментарий исходника

```
@ingroup ArCameraConfigFilter
Sets the stereo multi-camera
(https://source.android.com/devices/camera/multi-camera) usage filter.
Default is to not filter.

@param[in]      session                      The ARCore session
@param[in, out] filter                       The filter object to change
@param[in]      stereo_camera_usage_filters  A 32bit integer representing
multiple @c ::ArCameraConfigStereoCameraUsage values, bitwise-or'd
together
TODO(b/166280987) Finalize documentation
```

<a id="sym-1818971"></a>

## ArCameraConfigFilter_getStereoCameraUsage

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 2949 · prototype

```
void ArCameraConfigFilter_getStereoCameraUsage(const ArSession * session,ArCameraConfigFilter * filter,uint32_t * out_stereo_camera_usage)
```

Комментарий исходника

```
@ingroup ArCameraConfigFilter
Get the stereo multi-camera
(https://source.android.com/devices/camera/multi-camera) usage filter state.

@param[in]  session                  The ARCore session
@param[in]  filter                   The filter object to query
@param[out] out_stereo_camera_usage  To be filled in with the desired stereo
camera usages allowed
TODO(b/166280987) Finalize documentation
```

<a id="sym-1818972"></a>

## ArCameraConfigFilter_setFacingDirection

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 2961 · prototype

```
void ArCameraConfigFilter_setFacingDirection(const ArSession * session,ArCameraConfigFilter * filter,ArCameraConfigFacingDirection facing_direction_filter)
```

Комментарий исходника

```
@ingroup ArCameraConfigFilter
Sets the desired camera facing direction to allow.

@param[in] session     The ARCore session
@param[in, out] filter The filter object to change
@param[in] facing_direction_filter A valid
@c ::ArCameraConfigFacingDirection enum value
```

<a id="sym-1818973"></a>

## ArCameraConfigFilter_getFacingDirection

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 2973 · prototype

```
void ArCameraConfigFilter_getFacingDirection(const ArSession * session,ArCameraConfigFilter * filter,ArCameraConfigFacingDirection * out_facing_direction_filter)
```

Комментарий исходника

```
@ingroup ArCameraConfigFilter
Gets the desired camera facing direction to allow.

@param[in]  session         The ARCore session
@param[in]  filter          The filter object to query
@param[out] out_facing_direction_filter To be filled in with the desired
camera facing direction allowed
```

<a id="sym-1818974"></a>

## ArRecordingConfig_create

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 2984 · prototype

```
void ArRecordingConfig_create(const ArSession * session,ArRecordingConfig ** out_config)
```

Комментарий исходника

```
@ingroup ArRecordingConfig
Creates a dataset recording config object.

@param[in]   session     The ARCore session
@param[out]  out_config  Pointer to an @c ::ArRecordingConfig* to receive
the address of the newly allocated @c ::ArRecordingConfig
```

<a id="sym-1818975"></a>

## ArRecordingConfig_destroy

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 2991 · prototype

```
void ArRecordingConfig_destroy(ArRecordingConfig * config)
```

Комментарий исходника

```
@ingroup ArRecordingConfig
Releases memory used by the provided recording config object.

@param[in] config The config to release memory for.
```

<a id="sym-1818976"></a>

## ArRecordingConfig_getMp4DatasetFilePath

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 3005 · prototype

```
void ArRecordingConfig_getMp4DatasetFilePath(const ArSession * session,const ArRecordingConfig * config,char ** out_mp4_dataset_file_path)
```

Комментарий исходника

```
@ingroup ArRecordingConfig
Gets the file path to save an MP4 dataset file for the recording.

This will be null if @c ::ArRecordingConfig_setMp4DatasetUri was used to set
the output.

@param[in]  session                   The ARCore session
@param[in]  config                    The config object to query
@param[out] out_mp4_dataset_file_path Pointer to an @c char* to receive
the address of the newly allocated file path.
@deprecated Deprecated in release 1.26.0. Use
@c ::ArRecordingConfig_getMp4DatasetUri instead.
```

<a id="sym-1818977"></a>

## ArRecordingConfig_setMp4DatasetFilePath

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 3019 · prototype

```
void ArRecordingConfig_setMp4DatasetFilePath(const ArSession * session,ArRecordingConfig * config,const char * mp4_dataset_file_path)
```

Комментарий исходника

```
@ingroup ArRecordingConfig
Sets the file path to save an MP4 dataset file for the recording.

@param[in] session               The ARCore session
@param[in, out] config           The config object to change
@param[in] mp4_dataset_file_path A string representing the file path
@deprecated Deprecated in release 1.26.0. Use
@c ::ArRecordingConfig_setMp4DatasetUri instead.
```

<a id="sym-1818978"></a>

## ArRecordingConfig_getMp4DatasetUri

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 3035 · prototype

```
void ArRecordingConfig_getMp4DatasetUri(const ArSession * session,const ArRecordingConfig * config,char ** out_mp4_dataset_uri)
```

Комментарий исходника

```
@ingroup ArRecordingConfig
Gets the URI that the MP4 dataset will be recorded to.

This will be null if @c ::ArRecordingConfig_setMp4DatasetFilePath was used
to set the output.

@param[in]  session             The ARCore session
@param[in]  config              The config object to query
@param[out] out_mp4_dataset_uri Pointer to a @c char* to receive
the address of the newly allocated URI.
```

<a id="sym-1818979"></a>

## ArRecordingConfig_setMp4DatasetUri

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 3050 · prototype

```
void ArRecordingConfig_setMp4DatasetUri(const ArSession * session,ArRecordingConfig * config,const char * mp4_dataset_uri)
```

Комментарий исходника

```
@ingroup ArRecordingConfig
Sets the file path to save an MP4 dataset file for the recording.

The URI must be able to be opened as a file descriptor for reading and
writing that supports @c lseek or @c #AR_ERROR_INVALID_ARGUMENT will be
returned when @c ::ArSession_startRecording is called.

@param[in] session         The ARCore session
@param[in, out] config     The config object to change
@param[in] mp4_dataset_uri The percent encoded, null terminated, URI to
write data to.
```

<a id="sym-1818980"></a>

## ArRecordingConfig_getAutoStopOnPause

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 3062 · prototype

```
void ArRecordingConfig_getAutoStopOnPause(const ArSession * session,const ArRecordingConfig * config,int32_t * out_config_enabled)
```

Комментарий исходника

```
@ingroup ArRecordingConfig
Gets the setting that indicates whether the recording should stop
automatically when the ARCore session is paused.

@param[in]  session            The ARCore session
@param[in]  config             The config object to query
@param[out] out_config_enabled To be filled in with the state used (1 for
enabled, 0 for disabled)
```

<a id="sym-1818981"></a>

## ArRecordingConfig_setAutoStopOnPause

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 3073 · prototype

```
void ArRecordingConfig_setAutoStopOnPause(const ArSession * session,ArRecordingConfig * config,int32_t config_enabled)
```

Комментарий исходника

```
@ingroup ArRecordingConfig
Specifies whether recording should stop automatically when the ARCore
session is paused.

@param[in] session        The ARCore session
@param[in, out] config    The config object to change
@param[in] config_enabled Desired state (1 to enable, 0 to disable)
```

<a id="sym-1818982"></a>

## ArRecordingConfig_getRecordingRotation

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 3085 · prototype

```
void ArRecordingConfig_getRecordingRotation(const ArSession * session,const ArRecordingConfig * config,int32_t * out_recording_rotation)
```

Комментарий исходника

```
@ingroup ArRecordingConfig
Gets the clockwise rotation in degrees that should be applied to the
recorded image.

@param[in]  session                The ARCore session
@param[in]  config                 The config object to query
@param[out] out_recording_rotation To be filled in with the clockwise
rotation in degrees (0, 90, 180, 270, or -1 for unspecified)
```

<a id="sym-1818983"></a>

## ArRecordingConfig_setRecordingRotation

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 3097 · prototype

```
void ArRecordingConfig_setRecordingRotation(const ArSession * session,ArRecordingConfig * config,int32_t recording_rotation)
```

Комментарий исходника

```
@ingroup ArRecordingConfig
Specifies the clockwise rotation in degrees that should be applied to the
recorded image.

@param[in] session            The ARCore session
@param[in, out] config        The config object to change
@param[in] recording_rotation The clockwise rotation in degrees (0, 90, 180,
or 270).
```

<a id="sym-1818984"></a>

## ArRecordingConfig_addTrack

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 3108 · prototype

```
void ArRecordingConfig_addTrack(const ArSession * session,ArRecordingConfig * config,const ArTrack * track)
```

Комментарий исходника

```
@ingroup ArRecordingConfig
Configures and adds a track.

@param[in] session               The ARCore session
@param[in, out] config           The @c ::ArRecordingConfig object to change
@param[in] track                 The @c ::ArTrack being added to the
recording config
```

<a id="sym-1818985"></a>

## ArTrack_create

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 3118 · prototype

```
void ArTrack_create(const ArSession * session,ArTrack ** out_track)
```

Комментарий исходника

```
@ingroup ArTrack
Initializes an @c ::ArTrack.

@param[in] session                   The ARCore session
@param[out] out_track                Pointer to an @c ::ArTrack to receive
the address of the newly allocated @c ::ArTrack
```

<a id="sym-1818986"></a>

## ArTrack_setId

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 3127 · prototype

```
void ArTrack_setId(const ArSession * session,ArTrack * track,const uint8_t * track_id_uuid_16)
```

Комментарий исходника

```
@ingroup ArTrack
Sets the  Track Id.

@param[in] session               The ARCore session
@param[in, out] track            The track object to change
@param[in] track_id_uuid_16      The track ID as UUID as a byte array of 16
bytes in size
```

<a id="sym-1818987"></a>

## ArTrack_setMetadata

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 3139 · prototype

```
void ArTrack_setMetadata(const ArSession * session,ArTrack * track,const uint8_t * track_metadata_buffer,size_t track_metadata_buffer_size)
```

Комментарий исходника

```
@ingroup ArTrack
Sets the Track Metadata.

@param[in] session                    The ARCore session
@param[in, out] track                 The external track object to change
@param[in] track_metadata_buffer      bytes describing arbitrary data about
the track.
@param[in] track_metadata_buffer_size size of the @p track_metadata_buffer
```

<a id="sym-1818988"></a>

## ArTrack_setMimeType

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 3155 · prototype

```
void ArTrack_setMimeType(const ArSession * session,ArTrack * track,const char * mime_type)
```

Комментарий исходника

```
@ingroup ArTrack
Sets the MIME type for the Data Track. Default value is
"application/text".

@param[in] session               The ARCore session
@param[in, out] track            The track object to change
@param[in] mime_type             The string representing the MIME type label
as a null-terminated string in UTF-8 format. This will be the MIME type set
on the additional stream created for this @c ::ArTrack, another convenient
means of identification, particularly for applications that do not support
UUID as a means of identification.
```

<a id="sym-1818989"></a>

## ArTrack_destroy

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 3163 · prototype

```
void ArTrack_destroy(ArTrack * track)
```

Комментарий исходника

```
@ingroup ArTrack
Releases memory used by the provided data track config object.

@param[in] track The track config object to release
```

<a id="sym-1818990"></a>

## ArSession_destroy

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 3173 · prototype

```
void ArSession_destroy(ArSession * session)
```

Комментарий исходника

```
@ingroup ArSession
Releases resources used by an ARCore session.
This function will take several seconds to complete. To prevent blocking
the main thread, call @c ::ArSession_pause on the main thread, and then call
@c ::ArSession_destroy on a background thread.
```

<a id="sym-1818991"></a>

## ArSession_checkSupported

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 3194 · prototype

```
ArStatus ArSession_checkSupported(const ArSession * session,const ArConfig * config)
```

Комментарий исходника

```
@ingroup ArSession
Before release 1.2.0: Checks if the provided configuration is usable on the
this device. If this function returns @c
#AR_ERROR_UNSUPPORTED_CONFIGURATION, calls to @c ::ArSession_configure with
this configuration will fail.

This function now always returns true. See documentation for each
configuration entry to know which configuration options & combinations are
supported.

@param[in] session The ARCore session
@param[in] config  The configuration to test
@return @c #AR_SUCCESS or:
- @c #AR_ERROR_INVALID_ARGUMENT if any of the arguments are @c NULL.
@deprecated Deprecated in release 1.2.0. Please refer to the release notes
(<a
href="https://github.com/google-ar/arcore-android-sdk/releases/tag/v1.2.0">release
notes 1.2.0</a>)
```

<a id="sym-1818992"></a>

## ArSession_configure

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 3246 · prototype

```
ArStatus ArSession_configure(ArSession * session,const ArConfig * config)
```

Комментарий исходника

```
@ingroup ArSession
Configures the session and verifies that the enabled features in the
specified session config are supported with the currently set camera config.

Should be called after @c ::ArSession_setCameraConfig to verify that all
requested session config features are supported. Features not supported with
the current camera config will otherwise be silently disabled when the
session is resumed by calling @c ::ArSession_resume.

The following configurations are unsupported and will return
@c #AR_ERROR_UNSUPPORTED_CONFIGURATION:

- When using the (default) back-facing camera:
- @c #AR_AUGMENTED_FACE_MODE_MESH3D.
- @c #AR_GEOSPATIAL_MODE_ENABLED on devices that do not support this
Geospatial mode. See @c ::ArSession_isGeospatialModeSupported.
- When using the front-facing (selfie) camera:
- Any config using @c ::ArConfig_setAugmentedImageDatabase.
- @c #AR_CLOUD_ANCHOR_MODE_ENABLED.
- @c #AR_LIGHT_ESTIMATION_MODE_ENVIRONMENTAL_HDR.
- @c #AR_GEOSPATIAL_MODE_ENABLED.
- When on an Android device with API level 26 or below:
- @c #AR_TEXTURE_UPDATE_MODE_EXPOSE_HARDWARE_BUFFER.

@param[in] session The ARCore session.
@param[in] config The new configuration setting for the session.

@return @c #AR_SUCCESS or any of:
- @c #AR_ERROR_FATAL
- @c #AR_ERROR_UNSUPPORTED_CONFIGURATION if the requested session config is
not supported.
See above restrictions.
- @c #AR_ERROR_INTERNET_PERMISSION_NOT_GRANTED if
@c #AR_GEOSPATIAL_MODE_ENABLED or
@c #AR_CLOUD_ANCHOR_MODE_ENABLED is set and the
Android <a
href="https://developer.android.com/training/basics/network-ops/connecting">
INTERNET</a> permission has not been granted.
- @c #AR_ERROR_FINE_LOCATION_PERMISSION_NOT_GRANTED if
@c #AR_GEOSPATIAL_MODE_ENABLED is set and the @c ACCESS_FINE_LOCATION
permission has not been granted.
- @c #AR_ERROR_GOOGLE_PLAY_SERVICES_LOCATION_LIBRARY_NOT_LINKED if
@c #AR_GEOSPATIAL_MODE_ENABLED is set and the <a
href="https://developers.google.com/android/guides/setup#declare-dependencies">Fused
Location Provider for Android library</a> could not be found. See @c
#AR_ERROR_GOOGLE_PLAY_SERVICES_LOCATION_LIBRARY_NOT_LINKED for additional
troubleshooting steps.
```

<a id="sym-1818993"></a>

## ArSession_getConfig

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 3254 · prototype

```
void ArSession_getConfig(ArSession * session,ArConfig * out_config)
```

Комментарий исходника

```
@ingroup ArSession
Gets the current config. More specifically, fills the given @c ::ArConfig
object with the copy of the configuration most recently set by
@c ::ArSession_configure. Note: if the session was not explicitly
configured, a default configuration is returned (same as
@c ::ArConfig_create).
```

<a id="sym-1818994"></a>

## ArSession_resume

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 3275 · prototype

```
ArStatus ArSession_resume(ArSession * session)
```

Комментарий исходника

```
@ingroup ArSession
Starts or resumes the ARCore Session.

Typically this should be called from <a
href="https://developer.android.com/reference/android/app/Activity.html#onResume()"
>@c Activity.onResume() </a>.

Note that if the camera configuration has been changed by
@c ::ArSession_setCameraConfig since the last call to @c ::ArSession_resume,
all images previously acquired using @c ::ArFrame_acquireCameraImage must be
released by calling @c ::ArImage_release before calling
@c ::ArSession_resume.  If there are open images, @c ::ArSession_resume will
return @c #AR_ERROR_ILLEGAL_STATE and the session will not resume.

@return @c #AR_SUCCESS or any of:
- @c #AR_ERROR_FATAL
- @c #AR_ERROR_CAMERA_PERMISSION_NOT_GRANTED
- @c #AR_ERROR_CAMERA_NOT_AVAILABLE
- @c #AR_ERROR_ILLEGAL_STATE
```

<a id="sym-1818995"></a>

## ArSession_pause

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 3291 · prototype

```
ArStatus ArSession_pause(ArSession * session)
```

Комментарий исходника

```
@ingroup ArSession
Pause the current session. This function will stop the camera feed and
release resources. The session can be restarted again by calling
@c ::ArSession_resume.

Typically this should be called from <a
href="https://developer.android.com/reference/android/app/Activity.html#onPause()"
>@c Activity.onPause() </a>.

Note that ARCore might continue consuming substantial computing resources
for up to 10 seconds after calling this function.

@return @c #AR_SUCCESS or any of:
- @c #AR_ERROR_FATAL
```

<a id="sym-1818996"></a>

## ArSession_setCameraTextureNames

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 3319 · prototype

```
void ArSession_setCameraTextureNames(ArSession * session,int32_t number_of_textures,const uint32_t * texture_ids)
```

Комментарий исходника

```
@ingroup ArSession
Sets the OpenGL texture names (IDs) that will be assigned to incoming camera
frames in sequence in a ring buffer. The textures must be bound to the
@c GL_TEXTURE_EXTERNAL_OES target for use. Shaders accessing these textures
must use a @c samplerExternalOES sampler.

The texture contents are not guaranteed to remain valid after another call
to @c ::ArSession_setCameraTextureName or
@c ::ArSession_setCameraTextureNames, and additionally are not guaranteed to
remain valid after a call to
@c ::ArSession_pause or @c ::ArSession_destroy.

Passing multiple textures allows for a multithreaded rendering pipeline,
unlike @c ::ArSession_setCameraTextureName.

Note: this function doesn't fail. If given invalid input, it logs an error
without setting the texture names.

When a configuration is active using @c
#AR_TEXTURE_UPDATE_MODE_EXPOSE_HARDWARE_BUFFER, values provided to this
function are ignored.

@param[in] session The ARCore session
@param[in] number_of_textures The number of textures being passed. This
must always be at least 1.
@param[in] texture_ids Pointer to the array of textures names (IDs)
```

<a id="sym-1818997"></a>

## ArSession_setCameraTextureName

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 3337 · prototype

```
void ArSession_setCameraTextureName(ArSession * session,uint32_t texture_id)
```

Комментарий исходника

```
@ingroup ArSession
Sets the OpenGL texture name (ID) that will allow GPU access to the camera
image. The texture must be bound to the @c GL_TEXTURE_EXTERNAL_OES target
for use. Shaders accessing this texture must use a @c samplerExternalOES
sampler.

The texture contents are not guaranteed to remain valid after another call
to @c ::ArSession_setCameraTextureName or
@c ::ArSession_setCameraTextureNames, and additionally are not guaranteed to
remain valid after a call to @c ::ArSession_pause or @c ::ArSession_destroy.

When a configuration is active using @c
#AR_TEXTURE_UPDATE_MODE_EXPOSE_HARDWARE_BUFFER, values provided to this
function are ignored.
```

<a id="sym-1818998"></a>

## ArSession_setDisplayGeometry

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 3352 · prototype

```
void ArSession_setDisplayGeometry(ArSession * session,int32_t rotation,int32_t width,int32_t height)
```

Комментарий исходника

```
@ingroup ArSession
Sets the aspect ratio, coordinate scaling, and display rotation. This data
is used by UV conversion, projection matrix generation, and hit test logic.

Note: this function always returns successfully. If given invalid input, it
logs a error and doesn't apply the changes.

@param[in] session   The ARCore session
@param[in] rotation  Display rotation specified by @c android.view.Surface
constants: @c ROTATION_0, @c ROTATION_90, @c ROTATION_180 and
@c ROTATION_270
@param[in] width     Width of the view, in pixels
@param[in] height    Height of the view, in pixels
```

<a id="sym-1818999"></a>

## ArSession_update

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 3397 · prototype

```
ArStatus ArSession_update(ArSession * session,ArFrame * out_frame)
```

Комментарий исходника

```
@ingroup ArSession
Updates the state of the ARCore system. This includes: receiving a new
camera frame, updating the location of the device, updating the location of
tracking anchors, updating detected planes, etc.

This call may cause off-screen OpenGL activity. Because of this, to avoid
unnecessary frame buffer flushes and reloads, this call should not be made
in the middle of rendering a frame or offscreen buffer.

This call may update the pose of all created anchors and detected planes.
The set of updated objects is accessible through
@c ::ArFrame_getUpdatedTrackables.

@c ::ArSession_update in blocking mode (see @c ::ArUpdateMode) will wait
until a new camera image is available, or until the built-in timeout
(currently 66ms) is reached.
If the camera image does not arrive by the built-in timeout, then
@c ::ArSession_update will return the most recent @c ::ArFrame object. For
some applications it may be important to know if a new frame was actually
obtained (for example, to avoid redrawing if the camera did not produce a
new frame). To do that, compare the current frame's timestamp, obtained via
@c ::ArFrame_getTimestamp, with the previously recorded frame timestamp. If
they are different, this is a new frame.

During startup the camera system may not produce actual images
immediately. In this common case, a frame with timestamp = 0 will be
returned.

@param[in]    session   The ARCore session
@param[inout] out_frame The Frame object to populate with the updated world
state.  This frame must have been previously created using
@c ::ArFrame_create.  The same @c ::ArFrame instance may be used when
calling this repeatedly.

@return @c #AR_SUCCESS or any of:
- @c #AR_ERROR_FATAL
- @c #AR_ERROR_SESSION_PAUSED
- @c #AR_ERROR_TEXTURE_NOT_SET
- @c #AR_ERROR_MISSING_GL_CONTEXT
- @c #AR_ERROR_CAMERA_NOT_AVAILABLE - camera was removed during runtime.
```

<a id="sym-1819000"></a>

## ArSession_acquireNewAnchor

Source/ThirdParty/GoogleARCore/include/arcore_c_api.h, строка 3406 · prototype

```
ArStatus ArSession_acquireNewAnchor(ArSession * session,const ArPose * pose,ArAnchor ** out_anchor)
```

Комментарий исходника

```
@ingroup ArSession
Defines a tracked location in the physical world.

@return @c #AR_SUCCESS or any of:
- @c #AR_ERROR_NOT_TRACKING
- @c #AR_ERROR_SESSION_PAUSED
- @c #AR_ERROR_RESOURCE_EXHAUSTED
```

