# Записи 1297001–1298000

[По модулям](README.md) · [Предыдущий том](symbols-1297.md) · [Следующий том](symbols-1299.md)

<a id="sym-1297001"></a>

## USkeletalMesh::GetAssetImportData

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1640 · function

```
class:UAssetImportData * USkeletalMesh::GetAssetImportData() const
```

AST с фрагментами · строки 1640–1646

```
1642 Вызывает WaitUntilAsyncPropertyReleased(ESkeletalMeshAsyncProperties::AssetImportData)
1643 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return AssetImportData;
1645 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297002"></a>

## USkeletalMesh::SetAssetImportData

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1648 · function

```
void USkeletalMesh::SetAssetImportData(class UAssetImportData * InAssetImportData)
```

AST с фрагментами · строки 1648–1654

```
1650 Вызывает WaitUntilAsyncPropertyReleased(ESkeletalMeshAsyncProperties::AssetImportData)
1651 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS AssetImportData = InAssetImportData;
1653 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297003"></a>

## USkeletalMesh::GetSourceFileLabelFromIndex

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1656 · prototype

```
FText USkeletalMesh::GetSourceFileLabelFromIndex(int32 SourceFileIndex)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350874)

<a id="sym-1297004"></a>

## USkeletalMesh::GetThumbnailInfoMemberName

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1671 · function

```
FName USkeletalMesh::GetThumbnailInfoMemberName()
```

AST с фрагментами · строки 1671–1676

```
1673 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return GET_MEMBER_NAME_CHECKED(USkeletalMesh, ThumbnailInfo);
1675 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297005"></a>

## USkeletalMesh::GetThumbnailInfo

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1678 · function

```
UThumbnailInfo * USkeletalMesh::GetThumbnailInfo() const
```

AST с фрагментами · строки 1678–1684

```
1680 Вызывает WaitUntilAsyncPropertyReleased(ESkeletalMeshAsyncProperties::ThumbnailInfo)
1681 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return ThumbnailInfo;
1683 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297006"></a>

## USkeletalMesh::SetThumbnailInfo

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1686 · function

```
void USkeletalMesh::SetThumbnailInfo(UThumbnailInfo * InThumbnailInfo)
```

AST с фрагментами · строки 1686–1692

```
1688 Вызывает WaitUntilAsyncPropertyReleased(ESkeletalMeshAsyncProperties::ThumbnailInfo)
1689 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ThumbnailInfo = InThumbnailInfo;
1691 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297007"></a>

## USkeletalMesh::GetHasCustomDefaultEditorCameraMemberName

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1699 · function

```
FName USkeletalMesh::GetHasCustomDefaultEditorCameraMemberName()
```

AST с фрагментами · строки 1699–1704

```
1701 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return GET_MEMBER_NAME_CHECKED(USkeletalMesh, bHasCustomDefaultEditorCamera);
1703 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297008"></a>

## USkeletalMesh::GetHasCustomDefaultEditorCamera

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1706 · function

```
bool USkeletalMesh::GetHasCustomDefaultEditorCamera() const
```

AST с фрагментами · строки 1706–1712

```
1708 Вызывает WaitUntilAsyncPropertyReleased(ESkeletalMeshAsyncProperties::HasCustomDefaultEditorCamera, ESkinnedAssetAsyncPropertyLockType::ReadOnly)
1709 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return bHasCustomDefaultEditorCamera;
1711 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297009"></a>

## USkeletalMesh::SetHasCustomDefaultEditorCamera

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1714 · function

```
void USkeletalMesh::SetHasCustomDefaultEditorCamera(bool bInHasCustomDefaultEditorCamera)
```

AST с фрагментами · строки 1714–1720

```
1716 Вызывает WaitUntilAsyncPropertyReleased(ESkeletalMeshAsyncProperties::HasCustomDefaultEditorCamera)
1717 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS bHasCustomDefaultEditorCamera = bInHasCustomDefaultEditorCamera;
1719 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297010"></a>

## USkeletalMesh::GetDefaultEditorCameraLocationMemberName

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1727 · function

```
FName USkeletalMesh::GetDefaultEditorCameraLocationMemberName()
```

AST с фрагментами · строки 1727–1732

```
1729 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return GET_MEMBER_NAME_CHECKED(USkeletalMesh, DefaultEditorCameraLocation);
1731 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297011"></a>

## USkeletalMesh::GetDefaultEditorCameraLocation

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1734 · function

```
const FVector & USkeletalMesh::GetDefaultEditorCameraLocation() const
```

Границы Ctags с фрагментами · строки 1734–1740

```
1736 Вызывает WaitUntilAsyncPropertyReleased(ESkeletalMeshAsyncProperties::DefaultEditorCameraLocation, ESkinnedAssetAsyncPropertyLockType::ReadOnly)
1737 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return DefaultEditorCameraLocation;
1739 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297012"></a>

## USkeletalMesh::SetDefaultEditorCameraLocation

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1742 · function

```
void USkeletalMesh::SetDefaultEditorCameraLocation(FVector InDefaultEditorCameraLocation)
```

AST с фрагментами · строки 1742–1748

```
1744 Вызывает WaitUntilAsyncPropertyReleased(ESkeletalMeshAsyncProperties::DefaultEditorCameraLocation)
1745 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS DefaultEditorCameraLocation = InDefaultEditorCameraLocation;
1747 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297013"></a>

## USkeletalMesh::GetDefaultEditorCameraRotationMemberName

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1755 · function

```
FName USkeletalMesh::GetDefaultEditorCameraRotationMemberName()
```

AST с фрагментами · строки 1755–1760

```
1757 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return GET_MEMBER_NAME_CHECKED(USkeletalMesh, DefaultEditorCameraRotation);
1759 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297014"></a>

## USkeletalMesh::GetDefaultEditorCameraRotation

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1762 · function

```
const FRotator & USkeletalMesh::GetDefaultEditorCameraRotation() const
```

Границы Ctags с фрагментами · строки 1762–1768

```
1764 Вызывает WaitUntilAsyncPropertyReleased(ESkeletalMeshAsyncProperties::DefaultEditorCameraRotation, ESkinnedAssetAsyncPropertyLockType::ReadOnly)
1765 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return DefaultEditorCameraRotation;
1767 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297015"></a>

## USkeletalMesh::SetDefaultEditorCameraRotation

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1770 · function

```
void USkeletalMesh::SetDefaultEditorCameraRotation(FRotator InDefaultEditorCameraRotation)
```

AST с фрагментами · строки 1770–1776

```
1772 Вызывает WaitUntilAsyncPropertyReleased(ESkeletalMeshAsyncProperties::DefaultEditorCameraRotation)
1773 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS DefaultEditorCameraRotation = InDefaultEditorCameraRotation;
1775 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297016"></a>

## USkeletalMesh::GetDefaultEditorCameraLookAtMemberName

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1783 · function

```
FName USkeletalMesh::GetDefaultEditorCameraLookAtMemberName()
```

AST с фрагментами · строки 1783–1788

```
1785 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return GET_MEMBER_NAME_CHECKED(USkeletalMesh, DefaultEditorCameraLookAt);
1787 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297017"></a>

## USkeletalMesh::GetDefaultEditorCameraLookAt

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1790 · function

```
const FVector & USkeletalMesh::GetDefaultEditorCameraLookAt() const
```

Границы Ctags с фрагментами · строки 1790–1796

```
1792 Вызывает WaitUntilAsyncPropertyReleased(ESkeletalMeshAsyncProperties::DefaultEditorCameraLookAt, ESkinnedAssetAsyncPropertyLockType::ReadOnly)
1793 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return DefaultEditorCameraLookAt;
1795 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297018"></a>

## USkeletalMesh::SetDefaultEditorCameraLookAt

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1798 · function

```
void USkeletalMesh::SetDefaultEditorCameraLookAt(FVector InDefaultEditorCameraLookAt)
```

AST с фрагментами · строки 1798–1804

```
1800 Вызывает WaitUntilAsyncPropertyReleased(ESkeletalMeshAsyncProperties::DefaultEditorCameraLookAt)
1801 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS DefaultEditorCameraLookAt = InDefaultEditorCameraLookAt;
1803 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297019"></a>

## USkeletalMesh::GetDefaultEditorCameraOrthoZoomMemberName

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1811 · function

```
FName USkeletalMesh::GetDefaultEditorCameraOrthoZoomMemberName()
```

AST с фрагментами · строки 1811–1816

```
1813 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return GET_MEMBER_NAME_CHECKED(USkeletalMesh, DefaultEditorCameraOrthoZoom);
1815 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297020"></a>

## USkeletalMesh::GetDefaultEditorCameraOrthoZoom

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1818 · function

```
float USkeletalMesh::GetDefaultEditorCameraOrthoZoom() const
```

AST с фрагментами · строки 1818–1824

```
1820 Вызывает WaitUntilAsyncPropertyReleased(ESkeletalMeshAsyncProperties::DefaultEditorCameraOrthoZoom, ESkinnedAssetAsyncPropertyLockType::ReadOnly)
1821 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return DefaultEditorCameraOrthoZoom;
1823 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297021"></a>

## USkeletalMesh::SetDefaultEditorCameraOrthoZoom

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1826 · function

```
void USkeletalMesh::SetDefaultEditorCameraOrthoZoom(float InDefaultEditorCameraOrthoZoom)
```

AST с фрагментами · строки 1826–1832

```
1828 Вызывает WaitUntilAsyncPropertyReleased(ESkeletalMeshAsyncProperties::DefaultEditorCameraOrthoZoom)
1829 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS DefaultEditorCameraOrthoZoom = InDefaultEditorCameraOrthoZoom;
1831 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297022"></a>

## USkeletalMesh::GetPreviewAttachedAssetContainer

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1840 · function

```
FPreviewAssetAttachContainer & USkeletalMesh::GetPreviewAttachedAssetContainer()
```

Границы Ctags с фрагментами · строки 1840–1846

```
1842 Вызывает WaitUntilAsyncPropertyReleased(ESkeletalMeshAsyncProperties::PreviewAttachedAssetContainer)
1843 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return PreviewAttachedAssetContainer;
1845 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297023"></a>

## USkeletalMesh::GetPreviewAttachedAssetContainer

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1848 · function

```
const FPreviewAssetAttachContainer & USkeletalMesh::GetPreviewAttachedAssetContainer() const
```

Границы Ctags с фрагментами · строки 1848–1854

```
1850 Вызывает WaitUntilAsyncPropertyReleased(ESkeletalMeshAsyncProperties::PreviewAttachedAssetContainer, ESkinnedAssetAsyncPropertyLockType::ReadOnly)
1851 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return PreviewAttachedAssetContainer;
1853 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297024"></a>

## USkeletalMesh::SetPreviewAttachedAssetContainer

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1856 · function

```
void USkeletalMesh::SetPreviewAttachedAssetContainer(const FPreviewAssetAttachContainer & InPreviewAttachedAssetContainer)
```

AST с фрагментами · строки 1856–1862

```
1858 Вызывает WaitUntilAsyncPropertyReleased(ESkeletalMeshAsyncProperties::PreviewAttachedAssetContainer)
1859 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS PreviewAttachedAssetContainer = InPreviewAttachedAssetContainer;
1861 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297025"></a>

## USkeletalMesh::GetRequiresLODScreenSizeConversion

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1871 · function

```
bool USkeletalMesh::GetRequiresLODScreenSizeConversion() const
```

AST с фрагментами · строки 1871–1877

```
1873 Вызывает WaitUntilAsyncPropertyReleased(ESkeletalMeshAsyncProperties::RequiresLODScreenSizeConversion, ESkinnedAssetAsyncPropertyLockType::ReadOnly)
1874 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return bRequiresLODScreenSizeConversion;
1876 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297026"></a>

## USkeletalMesh::SetRequiresLODScreenSizeConversion

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1879 · function

```
void USkeletalMesh::SetRequiresLODScreenSizeConversion(bool bInRequiresLODScreenSizeConversion)
```

AST с фрагментами · строки 1879–1885

```
1881 Вызывает WaitUntilAsyncPropertyReleased(ESkeletalMeshAsyncProperties::RequiresLODScreenSizeConversion)
1882 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS bRequiresLODScreenSizeConversion = bInRequiresLODScreenSizeConversion;
1884 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297027"></a>

## USkeletalMesh::GetRequiresLODHysteresisConversion

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1894 · function

```
bool USkeletalMesh::GetRequiresLODHysteresisConversion() const
```

AST с фрагментами · строки 1894–1900

```
1896 Вызывает WaitUntilAsyncPropertyReleased(ESkeletalMeshAsyncProperties::RequiresLODHysteresisConversion, ESkinnedAssetAsyncPropertyLockType::ReadOnly)
1897 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return bRequiresLODHysteresisConversion;
1899 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297028"></a>

## USkeletalMesh::SetRequiresLODHysteresisConversion

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1902 · function

```
void USkeletalMesh::SetRequiresLODHysteresisConversion(bool bInRequiresLODHysteresisConversion)
```

AST с фрагментами · строки 1902–1908

```
1904 Вызывает WaitUntilAsyncPropertyReleased(ESkeletalMeshAsyncProperties::RequiresLODHysteresisConversion)
1905 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS bRequiresLODHysteresisConversion = bInRequiresLODHysteresisConversion;
1907 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297029"></a>

## USkeletalMesh::GetSupportRayTracing

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1920 · function

```
bool USkeletalMesh::GetSupportRayTracing() const
```

AST с фрагментами · строки 1920–1926

```
1922 Вызывает WaitUntilAsyncPropertyReleased(ESkeletalMeshAsyncProperties::bSupportRayTracing, ESkinnedAssetAsyncPropertyLockType::ReadOnly)
1923 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return bSupportRayTracing;
1925 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297030"></a>

## USkeletalMesh::SetSupportRayTracing

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1928 · function

```
void USkeletalMesh::SetSupportRayTracing(bool InSupportRayTracing)
```

AST с фрагментами · строки 1928–1934

```
1930 Вызывает WaitUntilAsyncPropertyReleased(ESkeletalMeshAsyncProperties::bSupportRayTracing)
1931 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS bSupportRayTracing = InSupportRayTracing;
1933 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297031"></a>

## USkeletalMesh::GetRayTracingMinLOD

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1944 · function

```
int32 USkeletalMesh::GetRayTracingMinLOD() const
```

AST с фрагментами · строки 1944–1950

```
1946 Вызывает WaitUntilAsyncPropertyReleased(ESkeletalMeshAsyncProperties::RayTracingMinLOD, ESkinnedAssetAsyncPropertyLockType::ReadOnly)
1947 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return RayTracingMinLOD;
1949 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297032"></a>

## USkeletalMesh::SetRayTracingMinLOD

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1952 · function

```
void USkeletalMesh::SetRayTracingMinLOD(int32 InRayTracingMinLOD)
```

AST с фрагментами · строки 1952–1958

```
1954 Вызывает WaitUntilAsyncPropertyReleased(ESkeletalMeshAsyncProperties::RayTracingMinLOD)
1955 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS RayTracingMinLOD = InRayTracingMinLOD;
1957 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297033"></a>

## USkeletalMesh::GetClothLODBiasMode

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1968 · function

```
EClothLODBiasMode USkeletalMesh::GetClothLODBiasMode() const
```

AST с фрагментами · строки 1968–1974

```
1970 Вызывает WaitUntilAsyncPropertyReleased(ESkeletalMeshAsyncProperties::ClothLODBiasMode, ESkinnedAssetAsyncPropertyLockType::ReadOnly)
1971 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return ClothLODBiasMode;
1973 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297034"></a>

## USkeletalMesh::SetClothLODBiasMode

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1976 · function

```
void USkeletalMesh::SetClothLODBiasMode(EClothLODBiasMode InClothLODBiasMode)
```

AST с фрагментами · строки 1976–1982

```
1978 Вызывает WaitUntilAsyncPropertyReleased(ESkeletalMeshAsyncProperties::ClothLODBiasMode)
1979 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ClothLODBiasMode = InClothLODBiasMode;
1981 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297035"></a>

## USkeletalMesh::GetMorphTargetsMemberName

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1988 · function

```
FName USkeletalMesh::GetMorphTargetsMemberName()
```

AST с фрагментами · строки 1988–1993

```
1990 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return GET_MEMBER_NAME_CHECKED(USkeletalMesh, MorphTargets);
1992 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297036"></a>

## USkeletalMesh::GetMorphTargets

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 1996 · function

```
TArray<TObjectPtr<UMorphTarget>> & USkeletalMesh::GetMorphTargets()
```

Границы Ctags с фрагментами · строки 1996–2002

```
1998 Вызывает WaitUntilAsyncPropertyReleased(ESkeletalMeshAsyncProperties::MorphTargets)
1999 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return MorphTargets;
2001 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297037"></a>

## USkeletalMesh::GetMorphTargets

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2005 · function

```
const TArray<TObjectPtr<UMorphTarget>> & USkeletalMesh::GetMorphTargets() const
```

Границы Ctags с фрагментами · строки 2005–2011

```
2007 Вызывает WaitUntilAsyncPropertyReleased(ESkeletalMeshAsyncProperties::MorphTargets, ESkinnedAssetAsyncPropertyLockType::ReadOnly)
2008 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return MorphTargets;
2010 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297038"></a>

## USkeletalMesh::GetMorphTargetsPtrConv

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2017 · function

```
TArray<UMorphTarget * > USkeletalMesh::GetMorphTargetsPtrConv() const
```

AST с фрагментами · строки 2017–2023

```
2019 Вызывает WaitUntilAsyncPropertyReleased(ESkeletalMeshAsyncProperties::MorphTargets, ESkinnedAssetAsyncPropertyLockType::ReadOnly)
2020 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return MorphTargets;
2022 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297039"></a>

## USkeletalMesh::SetMorphTargets

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2026 · function

```
void USkeletalMesh::SetMorphTargets(const TArray<UMorphTarget * > & InMorphTargets)
```

AST с фрагментами · строки 2026–2032

```
2028 Вызывает WaitUntilAsyncPropertyReleased(ESkeletalMeshAsyncProperties::MorphTargets)
2029 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS MorphTargets = InMorphTargets;
2031 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297040"></a>

## USkeletalMesh::K2_GetAllMorphTargetNames

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2039 · prototype

```
TArray<FString> USkeletalMesh::K2_GetAllMorphTargetNames() const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350875)

Комментарий исходника

```
Returns the list of all morph targets of this skeletal mesh
 @return	The list of morph targets
```

<a id="sym-1297041"></a>

## USkeletalMesh::GetRefSkeletonMemberName

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2048 · function

```
FName USkeletalMesh::GetRefSkeletonMemberName()
```

AST с фрагментами · строки 2048–2053

```
2050 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return GET_MEMBER_NAME_CHECKED(USkeletalMesh, RefSkeleton);
2052 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297042"></a>

## USkeletalMesh::GetRefSkeleton

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2056 · function

```
FReferenceSkeleton & USkeletalMesh::GetRefSkeleton()
```

Границы Ctags с фрагментами · строки 2056–2062

```
2058 Вызывает WaitUntilAsyncPropertyReleased(ESkeletalMeshAsyncProperties::RefSkeleton)
2059 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return RefSkeleton;
2061 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297043"></a>

## USkeletalMesh::GetRefSkeleton

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2065 · function

```
const FReferenceSkeleton & USkeletalMesh::GetRefSkeleton() const
```

Границы Ctags с фрагментами · строки 2065–2071

```
2067 Вызывает WaitUntilAsyncPropertyReleased(ESkeletalMeshAsyncProperties::RefSkeleton, ESkinnedAssetAsyncPropertyLockType::ReadOnly)
2068 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return RefSkeleton;
2070 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297044"></a>

## USkeletalMesh::SetRefSkeleton

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2073 · prototype

```
void USkeletalMesh::SetRefSkeleton(const FReferenceSkeleton & InRefSkeleton)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350886)

<a id="sym-1297045"></a>

## USkeletalMesh::GetMorphTargetIndexMapMemberName

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2079 · function

```
FName USkeletalMesh::GetMorphTargetIndexMapMemberName()
```

AST с фрагментами · строки 2079–2084

```
2081 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return GET_MEMBER_NAME_CHECKED(USkeletalMesh, MorphTargetIndexMap);
2083 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297046"></a>

## USkeletalMesh::GetMorphTargetIndexMap

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2086 · function

```
TMap<FName,int32> & USkeletalMesh::GetMorphTargetIndexMap()
```

Границы Ctags с фрагментами · строки 2086–2092

```
2088 Вызывает WaitUntilAsyncPropertyReleased(ESkeletalMeshAsyncProperties::MorphTargetIndexMap)
2089 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return MorphTargetIndexMap;
2091 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297047"></a>

## USkeletalMesh::GetMorphTargetIndexMap

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2094 · function

```
const TMap<FName,int32> & USkeletalMesh::GetMorphTargetIndexMap() const
```

Границы Ctags с фрагментами · строки 2094–2100

```
2096 Вызывает WaitUntilAsyncPropertyReleased(ESkeletalMeshAsyncProperties::MorphTargetIndexMap, ESkinnedAssetAsyncPropertyLockType::ReadOnly)
2097 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return MorphTargetIndexMap;
2099 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297048"></a>

## USkeletalMesh::SetMorphTargetIndexMap

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2102 · function

```
void USkeletalMesh::SetMorphTargetIndexMap(const TMap<FName,int32> & InMorphTargetIndexMap)
```

AST с фрагментами · строки 2102–2108

```
2104 Вызывает WaitUntilAsyncPropertyReleased(ESkeletalMeshAsyncProperties::MorphTargetIndexMap)
2105 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS MorphTargetIndexMap = InMorphTargetIndexMap;
2107 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297049"></a>

## USkeletalMesh::GetRefBasesInvMatrixMemberName

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2114 · function

```
FName USkeletalMesh::GetRefBasesInvMatrixMemberName()
```

AST с фрагментами · строки 2114–2119

```
2116 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return GET_MEMBER_NAME_CHECKED(USkeletalMesh, RefBasesInvMatrix);
2118 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297050"></a>

## USkeletalMesh::GetRefBasesInvMatrix

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2122 · function

```
TArray<FMatrix44f> & USkeletalMesh::GetRefBasesInvMatrix()
```

Границы Ctags с фрагментами · строки 2122–2128

```
2124 Вызывает WaitUntilAsyncPropertyReleased(ESkeletalMeshAsyncProperties::RefBasesInvMatrix)
2125 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return RefBasesInvMatrix;
2127 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297051"></a>

## USkeletalMesh::GetRefBasesInvMatrix

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2131 · function

```
const TArray<FMatrix44f> & USkeletalMesh::GetRefBasesInvMatrix() const
```

Границы Ctags с фрагментами · строки 2131–2137

```
2133 Вызывает WaitUntilAsyncPropertyReleased(ESkeletalMeshAsyncProperties::RefBasesInvMatrix, ESkinnedAssetAsyncPropertyLockType::ReadOnly)
2134 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return RefBasesInvMatrix;
2136 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297052"></a>

## USkeletalMesh::SetRefBasesInvMatrix

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2139 · function

```
void USkeletalMesh::SetRefBasesInvMatrix(const TArray<FMatrix44f> & InRefBasesInvMatrix)
```

AST с фрагментами · строки 2139–2145

```
2141 Вызывает WaitUntilAsyncPropertyReleased(ESkeletalMeshAsyncProperties::RefBasesInvMatrix)
2142 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS RefBasesInvMatrix = InRefBasesInvMatrix;
2144 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297053"></a>

## USkeletalMesh::GetFloorOffsetMemberName

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2154 · function

```
FName USkeletalMesh::GetFloorOffsetMemberName()
```

AST с фрагментами · строки 2154–2159

```
2156 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return GET_MEMBER_NAME_CHECKED(USkeletalMesh, FloorOffset);
2158 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297054"></a>

## USkeletalMesh::GetFloorOffset

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2161 · function

```
float USkeletalMesh::GetFloorOffset() const
```

AST с фрагментами · строки 2161–2167

```
2163 Вызывает WaitUntilAsyncPropertyReleased(ESkeletalMeshAsyncProperties::FloorOffset, ESkinnedAssetAsyncPropertyLockType::ReadOnly)
2164 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return FloorOffset;
2166 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297055"></a>

## USkeletalMesh::SetFloorOffset

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2169 · function

```
void USkeletalMesh::SetFloorOffset(float InFloorOffset)
```

AST с фрагментами · строки 2169–2175

```
2171 Вызывает WaitUntilAsyncPropertyReleased(ESkeletalMeshAsyncProperties::FloorOffset)
2172 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FloorOffset = InFloorOffset;
2174 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297056"></a>

## USkeletalMesh::GetClothingAssets_DEPRECATED

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2182 · function

```
TArray<FClothingAssetData_Legacy> & USkeletalMesh::GetClothingAssets_DEPRECATED()
```

Границы Ctags с фрагментами · строки 2182–2187

```
2184 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return ClothingAssets_DEPRECATED;
2186 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297057"></a>

## USkeletalMesh::GetBoneDrawSize

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2194 · function

```
float USkeletalMesh::GetBoneDrawSize() const
```

AST с фрагментами · строки 2194–2199

```
2196 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return BoneDrawSize;
2198 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297058"></a>

## USkeletalMesh::SetBoneDrawSize

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2201 · function

```
void USkeletalMesh::SetBoneDrawSize(float Size)
```

AST с фрагментами · строки 2201–2206

```
2203 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS BoneDrawSize = Size;
2205 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297059"></a>

## USkeletalMesh::GetPostProcessAnimBPLODThreshold

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2228 · function

```
int32 USkeletalMesh::GetPostProcessAnimBPLODThreshold() const
```

Возвращает результат GetPostProcessAnimGraphLODThreshold без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2228–2228

```
2228 Возвращает GetPostProcessAnimGraphLODThreshold()
```

<a id="sym-1297060"></a>

## USkeletalMesh::SetPostProcessAnimBPLODThreshold

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2230 · function

```
void USkeletalMesh::SetPostProcessAnimBPLODThreshold(int32 InPostProcessAnimBPLODThreshold)
```

Передаёт управление SetPostProcessAnimGraphLODThreshold с аргументами InPostProcessAnimBPLODThreshold. Сам вызов записан как отдельная инструкция.

AST · строки 2230–2230

```
2230 Вызывает SetPostProcessAnimGraphLODThreshold(InPostProcessAnimBPLODThreshold)
```

<a id="sym-1297061"></a>

## USkeletalMesh::ShouldEvaluatePostProcessAnimBP

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2232 · function

```
bool USkeletalMesh::ShouldEvaluatePostProcessAnimBP(int32 LODLevel) const
```

Возвращает результат ShouldEvaluatePostProcessAnimGraph с аргументами LODLevel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2232–2232

```
2232 Возвращает ShouldEvaluatePostProcessAnimGraph(LODLevel)
```

<a id="sym-1297062"></a>

## USkeletalMesh::GetPostProcessAnimGraphLODThreshold

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2234 · prototype

```
int32 USkeletalMesh::GetPostProcessAnimGraphLODThreshold() const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350887)

<a id="sym-1297063"></a>

## USkeletalMesh::SetPostProcessAnimGraphLODThreshold

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2235 · prototype

```
void USkeletalMesh::SetPostProcessAnimGraphLODThreshold(int32 LODThreshold)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350888)

<a id="sym-1297064"></a>

## USkeletalMesh::ShouldEvaluatePostProcessAnimGraph

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2236 · prototype

```
bool USkeletalMesh::ShouldEvaluatePostProcessAnimGraph(int32 LODLevel) const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350889)

<a id="sym-1297065"></a>

## USkeletalMesh::GetPostProcessAnimBlueprintMemberName

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2238 · function

```
FName USkeletalMesh::GetPostProcessAnimBlueprintMemberName()
```

AST с фрагментами · строки 2238–2243

```
2240 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return GET_MEMBER_NAME_CHECKED(USkeletalMesh, PostProcessAnimBlueprint);
2242 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297066"></a>

## USkeletalMesh::GetPostProcessAnimBlueprint

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2245 · function

```
TSubclassOf<UAnimInstance> USkeletalMesh::GetPostProcessAnimBlueprint() const
```

AST с фрагментами · строки 2245–2251

```
2247 Вызывает WaitUntilAsyncPropertyReleased(ESkeletalMeshAsyncProperties::PostProcessAnimBlueprint, ESkinnedAssetAsyncPropertyLockType::ReadOnly)
2248 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return PostProcessAnimBlueprint;
2250 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297067"></a>

## USkeletalMesh::SetPostProcessAnimBlueprint

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2253 · function

```
void USkeletalMesh::SetPostProcessAnimBlueprint(TSubclassOf<UAnimInstance> InPostProcessAnimBlueprint)
```

AST с фрагментами · строки 2253–2259

```
2255 Вызывает WaitUntilAsyncPropertyReleased(ESkeletalMeshAsyncProperties::PostProcessAnimBlueprint)
2256 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS PostProcessAnimBlueprint = InPostProcessAnimBlueprint;
2258 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297068"></a>

## USkeletalMesh::RemoveClothingAsset

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2263 · prototype

```
void USkeletalMesh::RemoveClothingAsset(int32 InLodIndex,int32 InSectionIndex)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350650)

Комментарий исходника

```
If the given section of the specified LOD has a clothing asset, unbind it and remove it from the asset array if it is no longer used.
```

<a id="sym-1297069"></a>

## USkeletalMesh::RemoveLegacyClothingSections

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2271 · prototype

```
void USkeletalMesh::RemoveLegacyClothingSections()
```

[Разбор связанной реализации](symbols-1351.md#sym-1350715)

Комментарий исходника

```
Clothing used to require the original section to be hidden and duplicated to a new rendered
section. This was mainly due to an older requirement that we use new render data so the
duplicated section allowed us not to destroy the original data. This method will undo this
process and restore the mesh now that this is no longer necessary.
```

<a id="sym-1297070"></a>

## USkeletalMesh::PrepareForAsyncCompilation

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2276 · prototype

```
void USkeletalMesh::PrepareForAsyncCompilation()
```

[Разбор связанной реализации](symbols-1351.md#sym-1350702)

Комментарий исходника

```
Handle some common preparation steps between async post load and async build. USkinnedAsset interface.
```

<a id="sym-1297071"></a>

## USkeletalMesh::IsAsyncTaskComplete

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2279 · prototype

```
bool USkeletalMesh::IsAsyncTaskComplete() const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350756)

Комментарий исходника

```
Returns false if there is currently an async task running. USkinnedAsset interface.
```

<a id="sym-1297072"></a>

## USkeletalMesh::GetSectionClothingAsset

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2287 · prototype

```
UClothingAssetBase * USkeletalMesh::GetSectionClothingAsset(int32 InLodIndex,int32 InSectionIndex)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350651)

Комментарий исходника

```
Given an LOD and section index, retrieve a clothing asset bound to that section.
If no clothing asset is in use, returns nullptr
```

<a id="sym-1297073"></a>

## USkeletalMesh::GetSectionClothingAsset

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2288 · prototype

```
const UClothingAssetBase * USkeletalMesh::GetSectionClothingAsset(int32 InLodIndex,int32 InSectionIndex) const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350653)

<a id="sym-1297074"></a>

## USkeletalMesh::GetMeshClothingAssetsMemberName

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2299 · function

```
FName USkeletalMesh::GetMeshClothingAssetsMemberName()
```

AST с фрагментами · строки 2299–2304

```
2301 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return GET_MEMBER_NAME_CHECKED(USkeletalMesh, MeshClothingAssets);
2303 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297075"></a>

## USkeletalMesh::GetMeshClothingAssets

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2306 · function

```
TArray<TObjectPtr<UClothingAssetBase>> & USkeletalMesh::GetMeshClothingAssets()
```

Границы Ctags с фрагментами · строки 2306–2312

```
2308 Вызывает WaitUntilAsyncPropertyReleased(ESkeletalMeshAsyncProperties::MeshClothingAssets)
2309 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return MeshClothingAssets;
2311 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297076"></a>

## USkeletalMesh::GetMeshClothingAssets

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2315 · function

```
const TArray<UClothingAssetBase * > & USkeletalMesh::GetMeshClothingAssets() const
```

Границы Ctags с фрагментами · строки 2315–2321

```
2317 Вызывает WaitUntilAsyncPropertyReleased(ESkeletalMeshAsyncProperties::MeshClothingAssets, ESkinnedAssetAsyncPropertyLockType::ReadOnly)
2318 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return MeshClothingAssets;
2320 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297077"></a>

## USkeletalMesh::SetMeshClothingAssets

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2324 · function

```
void USkeletalMesh::SetMeshClothingAssets(const TArray<UClothingAssetBase * > & InMeshClothingAssets)
```

AST с фрагментами · строки 2324–2330

```
2326 Вызывает WaitUntilAsyncPropertyReleased(ESkeletalMeshAsyncProperties::MeshClothingAssets)
2327 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS MeshClothingAssets = InMeshClothingAssets;
2329 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297078"></a>

## USkeletalMesh::GetClothingAsset

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2335 · prototype

```
UClothingAssetBase * USkeletalMesh::GetClothingAsset(const FGuid & InAssetGuid) const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350655)

Комментарий исходника

```
Get a clothing asset from its associated GUID (returns nullptr if no match is found)
```

<a id="sym-1297079"></a>

## USkeletalMesh::GetClothingAssetIndex

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2338 · prototype

```
int32 USkeletalMesh::GetClothingAssetIndex(UClothingAssetBase * InAsset) const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350657)

Комментарий исходника

```
Get the index in the clothing asset array for a given asset (INDEX_NONE if InAsset isn't in the array)
```

<a id="sym-1297080"></a>

## USkeletalMesh::GetClothingAssetIndex

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2341 · prototype

```
int32 USkeletalMesh::GetClothingAssetIndex(const FGuid & InAssetGuid) const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350658)

Комментарий исходника

```
Get the index in the clothing asset array for a given asset GUID (INDEX_NONE if there is no match)
```

<a id="sym-1297081"></a>

## USkeletalMesh::HasActiveClothingAssets

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2344 · prototype

```
bool USkeletalMesh::HasActiveClothingAssets() const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350659)

Комментарий исходника

```
Get whether or not any bound clothing assets exist for this mesh *
```

<a id="sym-1297082"></a>

## USkeletalMesh::HasActiveClothingAssetsForLOD

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2347 · prototype

```
bool USkeletalMesh::HasActiveClothingAssetsForLOD(int32 LODIndex) const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350660)

Комментарий исходника

```
Get whether or not any bound clothing assets exist for this mesh's given LOD*
```

<a id="sym-1297083"></a>

## USkeletalMesh::ComputeActiveClothingAssets

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2350 · prototype

```
bool USkeletalMesh::ComputeActiveClothingAssets() const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350661)

Комментарий исходника

```
Compute whether or not any bound clothing assets exist for this mesh *
```

<a id="sym-1297084"></a>

## USkeletalMesh::GetClothingAssetsInUse

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2353 · prototype

```
void USkeletalMesh::GetClothingAssetsInUse(TArray<UClothingAssetBase * > & OutClothingAssets) const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350662)

Комментарий исходника

```
Populates OutClothingAssets with all clothing assets that are mapped to sections in the mesh.
```

<a id="sym-1297085"></a>

## USkeletalMesh::AddClothingAsset

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2356 · prototype

```
void USkeletalMesh::AddClothingAsset(UClothingAssetBase * InNewAsset)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350649)

Комментарий исходника

```
Adds an asset to this mesh with validation and event broadcast
```

<a id="sym-1297086"></a>

## USkeletalMesh::GetSamplingInfoMemberName

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2358 · function

```
FName USkeletalMesh::GetSamplingInfoMemberName()
```

AST с фрагментами · строки 2358–2363

```
2360 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return GET_MEMBER_NAME_CHECKED(USkeletalMesh, SamplingInfo);
2362 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297087"></a>

## USkeletalMesh::GetSamplingInfo

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2365 · function

```
const FSkeletalMeshSamplingInfo & USkeletalMesh::GetSamplingInfo() const
```

Границы Ctags с фрагментами · строки 2365–2371

```
2367 Вызывает WaitUntilAsyncPropertyReleased(ESkeletalMeshAsyncProperties::SamplingInfo, ESkinnedAssetAsyncPropertyLockType::ReadOnly)
2368 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return SamplingInfo;
2370 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297088"></a>

## USkeletalMesh::GetSamplingInfoInternal

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2374 · function

```
FSkeletalMeshSamplingInfo & USkeletalMesh::GetSamplingInfoInternal()
```

Границы Ctags с фрагментами · строки 2374–2380

```
2376 Вызывает WaitUntilAsyncPropertyReleased(ESkeletalMeshAsyncProperties::SamplingInfo)
2377 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return SamplingInfo;
2379 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297089"></a>

## USkeletalMesh::SetSamplingInfo

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2384 · function

```
void USkeletalMesh::SetSamplingInfo(const FSkeletalMeshSamplingInfo & InSamplingInfo)
```

AST с фрагментами · строки 2384–2390

```
2386 Вызывает WaitUntilAsyncPropertyReleased(ESkeletalMeshAsyncProperties::SamplingInfo)
2387 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS SamplingInfo = InSamplingInfo;
2389 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297090"></a>

## USkeletalMesh::GetOnPreMeshChange

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2392 · function

```
const FOnPreMeshChange & USkeletalMesh::GetOnPreMeshChange() const
```

Границы Ctags · строки 2392–2392

```
2392 Возвращает OnPreMeshChange
```

<a id="sym-1297091"></a>

## USkeletalMesh::GetOnPreMeshChange

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2393 · function

```
FOnPreMeshChange & USkeletalMesh::GetOnPreMeshChange()
```

Границы Ctags · строки 2393–2393

```
2393 Возвращает OnPreMeshChange
```

<a id="sym-1297092"></a>

## USkeletalMesh::GetOnMeshChanged

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2394 · function

```
const FOnMeshChanged & USkeletalMesh::GetOnMeshChanged() const
```

Границы Ctags · строки 2394–2394

```
2394 Возвращает OnMeshChanged
```

<a id="sym-1297093"></a>

## USkeletalMesh::GetOnMeshChanged

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2395 · function

```
FOnMeshChanged & USkeletalMesh::GetOnMeshChanged()
```

Границы Ctags · строки 2395–2395

```
2395 Возвращает OnMeshChanged
```

<a id="sym-1297094"></a>

## USkeletalMesh::NeedCPUData

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2401 · prototype

```
bool USkeletalMesh::NeedCPUData(int32 LODIndex) const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350663)

Комментарий исходника

```
True if this mesh LOD needs to keep it's data on CPU. USkinnedAsset interface.
```

<a id="sym-1297095"></a>

## USkeletalMesh::GetAssetUserDataEditorOnly

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2420 · function

```
TArray<TObjectPtr<UAssetUserData>> & USkeletalMesh::GetAssetUserDataEditorOnly()
```

Границы Ctags с фрагментами · строки 2420–2425

```
2422 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return AssetUserDataEditorOnly;
2424 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297096"></a>

## USkeletalMesh::GetAssetUserDataEditorOnly

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2426 · function

```
const TArray<TObjectPtr<UAssetUserData>> & USkeletalMesh::GetAssetUserDataEditorOnly() const
```

Границы Ctags с фрагментами · строки 2426–2431

```
2428 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return AssetUserDataEditorOnly;
2430 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297097"></a>

## USkeletalMesh::GetCachedComposedRefPoseMatrices

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2454 · function

```
TArray<FMatrix> & USkeletalMesh::GetCachedComposedRefPoseMatrices()
```

Границы Ctags с фрагментами · строки 2454–2460

```
2456 Вызывает WaitUntilAsyncPropertyReleased(ESkeletalMeshAsyncProperties::CachedComposedRefPoseMatrices)
2457 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return CachedComposedRefPoseMatrices;
2459 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297098"></a>

## USkeletalMesh::GetCachedComposedRefPoseMatrices

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2462 · function

```
const TArray<FMatrix> & USkeletalMesh::GetCachedComposedRefPoseMatrices() const
```

Границы Ctags с фрагментами · строки 2462–2468

```
2464 Вызывает WaitUntilAsyncPropertyReleased(ESkeletalMeshAsyncProperties::CachedComposedRefPoseMatrices, ESkinnedAssetAsyncPropertyLockType::ReadOnly)
2465 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return CachedComposedRefPoseMatrices;
2467 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297099"></a>

## USkeletalMesh::InitResources

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2474 · prototype

```
void USkeletalMesh::InitResources()
```

[Разбор связанной реализации](symbols-1351.md#sym-1350664)

Комментарий исходника

```
Initialize the mesh's render resources.
```

<a id="sym-1297100"></a>

## USkeletalMesh::ReleaseResources

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2479 · prototype

```
void USkeletalMesh::ReleaseResources()
```

[Разбор связанной реализации](symbols-1351.md#sym-1350665)

Комментарий исходника

```
Releases the mesh's render resources.
```

<a id="sym-1297101"></a>

## USkeletalMesh::FlushRenderState

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2484 · prototype

```
void USkeletalMesh::FlushRenderState()
```

[Разбор связанной реализации](symbols-1351.md#sym-1350701)

Комментарий исходника

```
Flush current render state
```

<a id="sym-1297102"></a>

## USkeletalMesh::ReleaseCPUResources

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2487 · prototype

```
void USkeletalMesh::ReleaseCPUResources()
```

[Разбор связанной реализации](symbols-1351.md#sym-1350827)

Комментарий исходника

```
Release CPU access version of buffer
```

<a id="sym-1297103"></a>

## USkeletalMesh::AllocateResourceForRendering

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2490 · prototype

```
void USkeletalMesh::AllocateResourceForRendering()
```

[Разбор связанной реализации](symbols-1351.md#sym-1350812)

Комментарий исходника

```
Allocate a new FSkeletalMeshRenderData and assign to SkeletalMeshRenderData member.
```

<a id="sym-1297104"></a>

## USkeletalMesh::GetUVChannelData

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2499 · prototype

```
const FMeshUVChannelInfo * USkeletalMesh::GetUVChannelData(int32 MaterialIndex) const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350667)

Комментарий исходника

```
Returns the UV channel data for a given material index. Used by the texture streamer.
This data applies to all lod-section using the same material. USkinnedAsset interface.

@param MaterialIndex		the material index for which to get the data for.
@return the data, or null if none exists.
```

<a id="sym-1297105"></a>

## USkeletalMesh::CreateUserSectionsDataForLegacyAssets

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2508 · prototype

```
void USkeletalMesh::CreateUserSectionsDataForLegacyAssets()
```

[Разбор связанной реализации](symbols-1351.md#sym-1350753)

Комментарий исходника

```
When loading a legacy asset (saved before the skeletalmesh build refactor), we need to create the user sections data.
This function should be call only in the PostLoad
```

<a id="sym-1297106"></a>

## USkeletalMesh::PostLoadValidateUserSectionData

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2514 · prototype

```
void USkeletalMesh::PostLoadValidateUserSectionData()
```

[Разбор связанной реализации](symbols-1351.md#sym-1350755)

Комментарий исходника

```
This function will enforce the user section data is coherent with the sections.
```

<a id="sym-1297107"></a>

## USkeletalMesh::PostLoadVerifyAndFixBadTangent

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2522 · prototype

```
void USkeletalMesh::PostLoadVerifyAndFixBadTangent()
```

[Разбор связанной реализации](symbols-1351.md#sym-1350757)

Комментарий исходника

```
This function will ensure we have valid tangent in all LODs. If we found an invalid tangent axis, we will try to set it with the cross product of the two other axis.
If the two other axes are also bad, it will simply apply the triangle normals, which will facet the mesh.
It will validate tangents only for assets that do not have source build data. (This means assets imported before the build refactor that was done in UE 4.24.)
@note - If it finds a bad normal, it will LOG a warning to let the user know they have to re-import their mesh.
```

<a id="sym-1297108"></a>

## USkeletalMesh::PostLoadRecoverConvertLODModelsToMeshDescription

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2528 · prototype

```
void USkeletalMesh::PostLoadRecoverConvertLODModelsToMeshDescription()
```

[Разбор связанной реализации](symbols-1351.md#sym-1350761)

Комментарий исходника

```
After all loading is done and fixups completed, attempt to recover any LOD models into source model slots that
 are still empty.
```

<a id="sym-1297109"></a>

## USkeletalMesh::CheckForValidMinLODs

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2533 · prototype

```
void USkeletalMesh::CheckForValidMinLODs(FPerQualityLevelInt & QualityLocalMinLOD,FPerPlatformInt & LocalMinLOD,int32 & OutMinAvailableLOD,TArray<TPair<int32,FName>> & OutInvalidMinLODs) const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350686)

Комментарий исходника

```
Check if Quality and Platform MinLOD settings are valid
```

<a id="sym-1297110"></a>

## USkeletalMesh::ValidateAllLodMaterialIndexes

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2539 · prototype

```
void USkeletalMesh::ValidateAllLodMaterialIndexes()
```

[Разбор связанной реализации](symbols-1351.md#sym-1350754)

Комментарий исходника

```
This function will enforce valid material index in the sections and the LODMaterialMap of all LOD.
```

<a id="sym-1297111"></a>

## USkeletalMesh::StackPostEditChange

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2548 · prototype

```
int32 USkeletalMesh::StackPostEditChange()
```

[Разбор связанной реализации](symbols-1351.md#sym-1350678)

Комментарий исходника

```
This function will increment the PostEditChange stack counter.
It will return the stack counter value. (the value should be >= 1)
```

<a id="sym-1297112"></a>

## USkeletalMesh::UnStackPostEditChange

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2554 · prototype

```
int32 USkeletalMesh::UnStackPostEditChange()
```

[Разбор связанной реализации](symbols-1351.md#sym-1350679)

Комментарий исходника

```
This function will decrement the stack counter.
It will return the stack counter value. (the value should be >= 0)
```

<a id="sym-1297113"></a>

## USkeletalMesh::Build

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2561 · prototype

```
void USkeletalMesh::Build()
```

[Разбор связанной реализации](symbols-1351.md#sym-1350703)

Комментарий исходника

```
If derive data cache key do not match, regenerate derived data and re-create any render state based on that.
```

<a id="sym-1297114"></a>

## USkeletalMesh::LockPropertiesUntil

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2569 · prototype

```
FEvent * USkeletalMesh::LockPropertiesUntil()
```

[Разбор связанной реализации](symbols-1351.md#sym-1350708)

Комментарий исходника

```
Lock the skeletalmesh properties until the caller trigger the Event parameter.
The returned Event memory is all handle by the LockPropertiesUntil function, do not  return the event to the pool

@Return - Return the Event caller must trigger to unlock the skeletal mesh properties
```

<a id="sym-1297115"></a>

## USkeletalMesh::PostEditChangeProperty

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2571 · prototype

```
void USkeletalMesh::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350680)

<a id="sym-1297116"></a>

## USkeletalMesh::IsTransacting

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2576 · prototype

```
bool USkeletalMesh::IsTransacting() const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350681)

<a id="sym-1297117"></a>

## USkeletalMesh::PreEditChange

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2578 · prototype

```
void USkeletalMesh::PreEditChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350682)

<a id="sym-1297118"></a>

## USkeletalMesh::PreEditUndo

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2580 · prototype

```
void USkeletalMesh::PreEditUndo()
```

[Разбор связанной реализации](symbols-1351.md#sym-1350683)

<a id="sym-1297119"></a>

## USkeletalMesh::PostEditUndo

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2581 · prototype

```
void USkeletalMesh::PostEditUndo()
```

[Разбор связанной реализации](symbols-1351.md#sym-1350684)

<a id="sym-1297120"></a>

## USkeletalMesh::GetAssetRegistryTagMetadata

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2582 · prototype

```
void USkeletalMesh::GetAssetRegistryTagMetadata(TMap<FName,FAssetRegistryTagMetadata> & OutMetadata) const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350778)

<a id="sym-1297121"></a>

## USkeletalMesh::UpdateGenerateUpToData

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2584 · prototype

```
void USkeletalMesh::UpdateGenerateUpToData()
```

[Разбор связанной реализации](symbols-1351.md#sym-1350685)

<a id="sym-1297122"></a>

## USkeletalMesh::IsDataValid

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2586 · prototype

```
EDataValidationResult USkeletalMesh::IsDataValid(class FDataValidationContext & Context) const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350688)

<a id="sym-1297123"></a>

## USkeletalMesh::BeginDestroy

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2589 · prototype

```
void USkeletalMesh::BeginDestroy()
```

[Разбор связанной реализации](symbols-1351.md#sym-1350689)

<a id="sym-1297124"></a>

## USkeletalMesh::IsReadyForFinishDestroy

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2590 · prototype

```
bool USkeletalMesh::IsReadyForFinishDestroy()
```

[Разбор связанной реализации](symbols-1351.md#sym-1350690)

<a id="sym-1297125"></a>

## USkeletalMesh::PreSave

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2591 · prototype

```
void USkeletalMesh::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350712)

<a id="sym-1297126"></a>

## USkeletalMesh::Serialize

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2592 · prototype

```
void USkeletalMesh::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350698)

<a id="sym-1297127"></a>

## USkeletalMesh::DeclareCustomVersions

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2594 · prototype

```
void USkeletalMesh::DeclareCustomVersions(FArchive & Ar,const UClass * SpecificSubclass)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350699)

<a id="sym-1297128"></a>

## USkeletalMesh::PostInitProperties

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2596 · prototype

```
void USkeletalMesh::PostInitProperties()
```

[Разбор связанной реализации](symbols-1351.md#sym-1350622)

<a id="sym-1297129"></a>

## USkeletalMesh::PostLoad

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2597 · prototype

```
void USkeletalMesh::PostLoad()
```

[Разбор связанной реализации](symbols-1351.md#sym-1350768)

<a id="sym-1297130"></a>

## USkeletalMesh::AppendToClassSchema

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2599 · prototype

```
void USkeletalMesh::AppendToClassSchema(FAppendToClassSchemaContext & Context)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350766)

<a id="sym-1297131"></a>

## USkeletalMesh::DeclareConstructClasses

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2600 · prototype

```
void USkeletalMesh::DeclareConstructClasses(TArray<FTopLevelAssetPath> & OutConstructClasses,const UClass * SpecificSubclass)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350767)

<a id="sym-1297132"></a>

## USkeletalMesh::IsPostLoadThreadSafe

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2603 · prototype

```
bool USkeletalMesh::IsPostLoadThreadSafe() const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350763)

<a id="sym-1297133"></a>

## USkeletalMesh::GetAssetRegistryTags

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2604 · prototype

```
void USkeletalMesh::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350776)

<a id="sym-1297134"></a>

## USkeletalMesh::GetAssetRegistryTags

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2606 · prototype

```
void USkeletalMesh::GetAssetRegistryTags(TArray<FAssetRegistryTag> & OutTags) const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350775)

<a id="sym-1297135"></a>

## USkeletalMesh::GetDesc

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2607 · prototype

```
FString USkeletalMesh::GetDesc()
```

[Разбор связанной реализации](symbols-1351.md#sym-1350837)

<a id="sym-1297136"></a>

## USkeletalMesh::GetResourceSizeEx

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2608 · prototype

```
void USkeletalMesh::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350668)

<a id="sym-1297137"></a>

## USkeletalMesh::GetPreloadDependencies

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2609 · prototype

```
void USkeletalMesh::GetPreloadDependencies(TArray<UObject * > & OutDeps)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350700)

<a id="sym-1297138"></a>

## USkeletalMesh::CalcCumulativeLODSize

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2613 · prototype

```
int32 USkeletalMesh::CalcCumulativeLODSize(int32 NumLODs) const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350669)

Комментарий исходника

```
~ Begin UStreamableRenderAsset Interface.
```

<a id="sym-1297139"></a>

## USkeletalMesh::GetMipIoFilenameHash

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2614 · prototype

```
FIoFilenameHash USkeletalMesh::GetMipIoFilenameHash(const int32 MipIndex) const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350670)

<a id="sym-1297140"></a>

## USkeletalMesh::DoesMipDataExist

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2615 · prototype

```
bool USkeletalMesh::DoesMipDataExist(const int32 MipIndex) const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350671)

<a id="sym-1297141"></a>

## USkeletalMesh::StreamOut

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2616 · prototype

```
bool USkeletalMesh::StreamOut(int32 NewMipCount)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350673)

<a id="sym-1297142"></a>

## USkeletalMesh::StreamIn

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2617 · prototype

```
bool USkeletalMesh::StreamIn(int32 NewMipCount,bool bHighPrio)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350674)

<a id="sym-1297143"></a>

## USkeletalMesh::HasPendingRenderResourceInitialization

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2618 · prototype

```
bool USkeletalMesh::HasPendingRenderResourceInitialization() const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350672)

<a id="sym-1297144"></a>

## USkeletalMesh::GetRenderAssetType

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2619 · function

```
EStreamableRenderAssetType USkeletalMesh::GetRenderAssetType() const
```

AST · строки 2619–2619

```
2619 Возвращает EStreamableRenderAssetType::SkeletalMesh
```

<a id="sym-1297145"></a>

## USkeletalMesh::CancelAllPendingStreamingActions

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2626 · prototype

```
void USkeletalMesh::CancelAllPendingStreamingActions()
```

[Разбор связанной реализации](symbols-1351.md#sym-1350675)

Комментарий исходника

```
Cancels any pending static mesh streaming actions if possible.
Returns when no more async loading requests are in flight.
```

<a id="sym-1297146"></a>

## USkeletalMesh::CalculateInvRefMatrices

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2631 · prototype

```
void USkeletalMesh::CalculateInvRefMatrices()
```

[Разбор связанной реализации](symbols-1351.md#sym-1350713)

<a id="sym-1297147"></a>

## USkeletalMesh::CalculateRequiredBones

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2645 · prototype

```
void USkeletalMesh::CalculateRequiredBones(FSkeletalMeshLODModel & LODModel,const struct FReferenceSkeleton & RefSkeleton,const TMap<FBoneIndexType,FBoneIndexType> * BonesToRemove)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350714)

Комментарий исходника

```
Calculate the required bones for a Skeletal Mesh LOD, including possible extra influences
```

<a id="sym-1297148"></a>

## USkeletalMesh::AddSocket

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2651 · prototype

```
void USkeletalMesh::AddSocket(USkeletalMeshSocket * InSocket,bool bAddToSkeleton=false)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350790)

Комментарий исходника

```
Add a skeletal socket object to this SkeletalMesh, and optionally promotes it to USkeleton socket.
```

<a id="sym-1297149"></a>

## USkeletalMesh::FindSocket

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2658 · prototype

```
USkeletalMeshSocket * USkeletalMesh::FindSocket(FName InSocketName) const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350789)

Комментарий исходника

```
Find a socket object in this SkeletalMesh by name. 
Entering NAME_None will return NULL. If there are multiple sockets with the same name, will return the first one.
```

<a id="sym-1297150"></a>

## USkeletalMesh::FindSocketAndIndex

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2666 · prototype

```
USkeletalMeshSocket * USkeletalMesh::FindSocketAndIndex(FName InSocketName,int32 & OutIndex) const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350794)

Комментарий исходника

```
Find a socket object in this SkeletalMesh by name.
Entering NAME_None will return NULL. If there are multiple sockets with the same name, will return the first one.
  Also returns the index for the socket allowing for future fast access via GetSocketByIndex()
```

<a id="sym-1297151"></a>

## USkeletalMesh::FindSocketInfo

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2674 · prototype

```
USkeletalMeshSocket * USkeletalMesh::FindSocketInfo(FName InSocketName,FTransform & OutTransform,int32 & OutBoneIndex,int32 & OutIndex) const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350795)

Комментарий исходника

```
Find a socket object and asscociated info in this SkeletalMesh by name.
Entering NAME_None will return NULL. If there are multiple sockets with the same name, will return the first one.
Also returns the index for the socket allowing for future fast access via GetSocketByIndex()
Also rteturns the socket loca transform and the bone index (if any)
```

<a id="sym-1297152"></a>

## USkeletalMesh::NumSockets

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2678 · prototype

```
int32 USkeletalMesh::NumSockets() const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350796)

Комментарий исходника

```
Returns the number of sockets available. Both on this mesh and it's skeleton.
```

<a id="sym-1297153"></a>

## USkeletalMesh::GetSocketByIndex

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2682 · prototype

```
USkeletalMeshSocket * USkeletalMesh::GetSocketByIndex(int32 Index) const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350797)

Комментарий исходника

```
Returns a socket by index. Max index is NumSockets(). The meshes sockets are accessed first, then the skeletons.
```

<a id="sym-1297154"></a>

## USkeletalMesh::GetVertexColorData

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2690 · prototype

```
TMap<FVector3f,FColor> USkeletalMesh::GetVertexColorData(const uint32 PaintingMeshLODIndex=0) const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350798)

Комментарий исходника

```
Returns vertex color data by position.
For matching to reimported meshes that may have changed or copying vertex paint data from mesh to mesh.

@return	VertexColorData		Returns a map of vertex position and their associated color.
```

<a id="sym-1297155"></a>

## USkeletalMesh::RebuildSocketMap

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2693 · prototype

```
void USkeletalMesh::RebuildSocketMap()
```

[Разбор связанной реализации](symbols-1351.md#sym-1350799)

Комментарий исходника

```
Called to rebuild an out-of-date or invalid socket map
```

<a id="sym-1297156"></a>

## USkeletalMesh::GetRefPoseMatrix

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2696 · prototype

```
FMatrix USkeletalMesh::GetRefPoseMatrix(int32 BoneIndex) const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350800)

Комментарий исходника

```
@todo document
```

<a id="sym-1297157"></a>

## USkeletalMesh::GetComposedRefPoseMatrix

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2702 · prototype

```
FMatrix USkeletalMesh::GetComposedRefPoseMatrix(FName InBoneName) const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350801)

Комментарий исходника

```
Get the component orientation of a bone or socket. Transforms by parent bones.
USkinnedAsset interface.
```

<a id="sym-1297158"></a>

## USkeletalMesh::GetComposedRefPoseMatrix

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2703 · prototype

```
FMatrix USkeletalMesh::GetComposedRefPoseMatrix(int32 InBoneIndex) const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350802)

<a id="sym-1297159"></a>

## USkeletalMesh::GetMeshOnlySocketList

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2710 · prototype

```
TArray<TObjectPtr<USkeletalMeshSocket>> & USkeletalMesh::GetMeshOnlySocketList()
```

[Разбор связанной реализации](symbols-1351.md#sym-1350803)

Комментарий исходника

```
Returns the mesh only socket list - this ignores any sockets in the skeleton
Return value is a non-const reference so the socket list can be changed
```

<a id="sym-1297160"></a>

## USkeletalMesh::GetMeshOnlySocketList

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2717 · prototype

```
const TArray<USkeletalMeshSocket * > & USkeletalMesh::GetMeshOnlySocketList() const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350804)

Комментарий исходника

```
Const version
Returns the mesh only socket list - this ignores any sockets in the skeleton
Return value is a non-const reference so the socket list can be changed
```

<a id="sym-1297161"></a>

## USkeletalMesh::GetActiveSocketList

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2723 · prototype

```
TArray<USkeletalMeshSocket * > USkeletalMesh::GetActiveSocketList() const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350810)

Комментарий исходника

```
Returns the "active" socket list - all sockets from this mesh plus all non-duplicates from the skeleton
Const ref return value as this cannot be modified externally. USkinnedAsset interface.
```

<a id="sym-1297162"></a>

## USkeletalMesh::ValidatePreviewAttachedObjects

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2731 · prototype

```
int32 USkeletalMesh::ValidatePreviewAttachedObjects()
```

[Разбор связанной реализации](symbols-1351.md#sym-1350825)

Комментарий исходника

```
Makes sure all attached objects are valid and removes any that aren't.

@return		NumberOfBrokenAssets
```

<a id="sym-1297163"></a>

## USkeletalMesh::RemoveMeshSection

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2739 · prototype

```
void USkeletalMesh::RemoveMeshSection(int32 InLodIndex,int32 InSectionIndex)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350826)

Комментарий исходника

```
Removes a specified section from the skeletal mesh, this is a destructive action

@param InLodIndex Lod index to remove section from
@param InSectionIndex Section index to remove
```

<a id="sym-1297164"></a>

## USkeletalMesh::DebugVerifySkeletalMeshLOD

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2747 · prototype

```
void USkeletalMesh::DebugVerifySkeletalMeshLOD()
```

[Разбор связанной реализации](symbols-1351.md#sym-1350779)

Комментарий исходника

```
Verify SkeletalMeshLOD is set up correctly
```

<a id="sym-1297165"></a>

## USkeletalMesh::FindMorphTarget

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2757 · prototype

```
UMorphTarget * USkeletalMesh::FindMorphTarget(FName MorphTargetName) const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350785)

Комментарий исходника

```
Find a named MorphTarget from the MorphSets array in the SkinnedMeshComponent.
This searches the array in the same way as FindAnimSequence. USkinnedAsset interface.

@param MorphTargetName Name of MorphTarget to look for.

@return Pointer to found MorphTarget. Returns NULL if could not find target with that name.
```

<a id="sym-1297166"></a>

## USkeletalMesh::FindMorphTargetAndIndex

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2758 · prototype

```
UMorphTarget * USkeletalMesh::FindMorphTargetAndIndex(FName MorphTargetName,int32 & OutIndex) const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350786)

<a id="sym-1297167"></a>

## USkeletalMesh::InitMorphTargetsAndRebuildRenderData

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2761 · prototype

```
void USkeletalMesh::InitMorphTargetsAndRebuildRenderData()
```

[Разбор связанной реализации](symbols-1351.md#sym-1350780)

Комментарий исходника

```
Initialize morph targets and rebuild the render data
```

<a id="sym-1297168"></a>

## USkeletalMesh::RegisterMorphTarget

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2764 · prototype

```
bool USkeletalMesh::RegisterMorphTarget(UMorphTarget * MorphTarget,bool bInvalidateRenderData=true)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350781)

Комментарий исходника

```
if name conflicts, it will overwrite the reference
```

<a id="sym-1297169"></a>

## USkeletalMesh::UnregisterMorphTarget

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2766 · prototype

```
void USkeletalMesh::UnregisterMorphTarget(UMorphTarget * MorphTarget,bool bInvalidateRenderData=true)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350783)

<a id="sym-1297170"></a>

## USkeletalMesh::UnregisterAllMorphTarget

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2768 · prototype

```
void USkeletalMesh::UnregisterAllMorphTarget()
```

[Разбор связанной реализации](symbols-1351.md#sym-1350782)

<a id="sym-1297171"></a>

## USkeletalMesh::InitMorphTargets

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2771 · prototype

```
void USkeletalMesh::InitMorphTargets(bool bInKeepEmptyMorphTargets=false)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350784)

Комментарий исходника

```
Initialize MorphSets look up table : MorphTargetIndexMap
```

<a id="sym-1297172"></a>

## USkeletalMesh::RemoveMorphTargets

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2775 · prototype

```
bool USkeletalMesh::RemoveMorphTargets(TConstArrayView<FName> InMorphTargetNames,bool bInRebuildRenderMesh=false)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350787)

Комментарий исходника

```
Remove the morph targets with the specified names
```

<a id="sym-1297173"></a>

## USkeletalMesh::RemoveMorphTarget

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2785 · function

```
bool USkeletalMesh::RemoveMorphTarget(const FName InMorphTargetName,bool bInRebuildRenderMesh=false)
```

Возвращает результат RemoveMorphTargets с аргументами {InMorphTargetName}, bInRebuildRenderMesh. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2785–2788

```
2787 Возвращает RemoveMorphTargets({InMorphTargetName}, bInRebuildRenderMesh)
```

<a id="sym-1297174"></a>

## USkeletalMesh::RenameMorphTarget

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2792 · prototype

```
bool USkeletalMesh::RenameMorphTarget(FName InOldName,FName InNewName)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350788)

Комментарий исходника

```
Rename the morph target named InOldName to InNewName
```

<a id="sym-1297175"></a>

## USkeletalMesh::IsSectionUsingCloth

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2804 · prototype

```
bool USkeletalMesh::IsSectionUsingCloth(int32 InSectionIndex,bool bCheckCorrespondingSections=true) const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350838)

Комментарий исходника

```
Checks whether the provided section is using APEX cloth. if bCheckCorrespondingSections is true
disabled sections will defer to correspond sections to see if they use cloth (non-cloth sections
are disabled and another section added when cloth is enabled, using this flag allows for a check
on the original section to succeed)
@param InSectionIndex Index to check
@param bCheckCorrespondingSections Whether to check corresponding sections for disabled sections
```

<a id="sym-1297176"></a>

## USkeletalMesh::CreateBodySetup

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2806 · prototype

```
void USkeletalMesh::CreateBodySetup()
```

[Разбор связанной реализации](symbols-1351.md#sym-1350828)

<a id="sym-1297177"></a>

## USkeletalMesh::BuildPhysicsData

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2810 · prototype

```
void USkeletalMesh::BuildPhysicsData()
```

[Разбор связанной реализации](symbols-1351.md#sym-1350829)

Комментарий исходника

```
Trigger a physics build to ensure per poly collision is created
```

<a id="sym-1297178"></a>

## USkeletalMesh::AddBoneToReductionSetting

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2811 · prototype

```
void USkeletalMesh::AddBoneToReductionSetting(int32 LODIndex,const TArray<FName> & BoneNames)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350839)

<a id="sym-1297179"></a>

## USkeletalMesh::AddBoneToReductionSetting

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2812 · prototype

```
void USkeletalMesh::AddBoneToReductionSetting(int32 LODIndex,FName BoneName)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350840)

<a id="sym-1297180"></a>

## USkeletalMesh::ConvertLegacyLODScreenSize

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2817 · prototype

```
void USkeletalMesh::ConvertLegacyLODScreenSize()
```

[Разбор связанной реализации](symbols-1351.md#sym-1350841)

Комментарий исходника

```
Convert legacy screen size (based on fixed resolution) into screen size (diameter in screen units)
```

<a id="sym-1297181"></a>

## USkeletalMesh::GetPhysicsTriMeshData

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2822 · prototype

```
bool USkeletalMesh::GetPhysicsTriMeshData(struct FTriMeshCollisionData * CollisionData,bool InUseAllTriData)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350832)

Комментарий исходника

```
~ Begin Interface_CollisionDataProvider Interface
```

<a id="sym-1297182"></a>

## USkeletalMesh::GetTriMeshSizeEstimates

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2823 · prototype

```
bool USkeletalMesh::GetTriMeshSizeEstimates(struct FTriMeshCollisionDataEstimates & OutTriMeshEstimates,bool bInUseAllTriData) const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350831)

<a id="sym-1297183"></a>

## USkeletalMesh::ContainsPhysicsTriMeshData

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2824 · prototype

```
bool USkeletalMesh::ContainsPhysicsTriMeshData(bool InUseAllTriData) const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350830)

<a id="sym-1297184"></a>

## USkeletalMesh::WantsNegXTriMesh

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2825 · function

```
bool USkeletalMesh::WantsNegXTriMesh()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2825–2828

```
2827 Возвращает true
```

<a id="sym-1297185"></a>

## USkeletalMesh::GetMeshId

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2829 · function

```
void USkeletalMesh::GetMeshId(FString & OutMeshId)
```

AST · строки 2829–2829

```
2829 Записывает в OutMeshId значение TEXT("659304F7CF5D4F31BCC54A9FBB0B49E0")
```

<a id="sym-1297186"></a>

## USkeletalMesh::AddAssetUserData

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2833 · prototype

```
void USkeletalMesh::AddAssetUserData(UAssetUserData * InUserData)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350833)

Комментарий исходника

```
~ Begin IInterface_AssetUserData Interface
```

<a id="sym-1297187"></a>

## USkeletalMesh::RemoveUserDataOfClass

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2834 · prototype

```
void USkeletalMesh::RemoveUserDataOfClass(TSubclassOf<UAssetUserData> InUserDataClass)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350835)

<a id="sym-1297188"></a>

## USkeletalMesh::GetAssetUserDataOfClass

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2835 · prototype

```
UAssetUserData * USkeletalMesh::GetAssetUserDataOfClass(TSubclassOf<UAssetUserData> InUserDataClass)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350834)

<a id="sym-1297189"></a>

## USkeletalMesh::GetAssetUserDataArray

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2836 · prototype

```
const TArray<UAssetUserData * > * USkeletalMesh::GetAssetUserDataArray() const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350836)

<a id="sym-1297190"></a>

## USkeletalMesh::OnPostMeshCached

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2845 · function

```
FOnPostMeshCache & USkeletalMesh::OnPostMeshCached()
```

Границы Ctags · строки 2845–2845

```
2845 Возвращает PostMeshCached
```

<a id="sym-1297191"></a>

## USkeletalMesh::InvalidateDeriveDataCacheGUID

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2853 · prototype

```
void USkeletalMesh::InvalidateDeriveDataCacheGUID()
```

[Разбор связанной реализации](symbols-1351.md#sym-1350813)

Комментарий исходника

```
Force the creation of a new GUID use to build the derive data cache key.
Next time a build happen the whole skeletal mesh will be rebuild.
Use this when you change stuff not in the skeletal mesh ddc key, like the geometry (import, re-import)
Every big data should not be in the ddc key and should use this function, because its slow to create a key with big data.
```

<a id="sym-1297192"></a>

## USkeletalMesh::BuildDerivedDataKey

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2856 · prototype

```
FString USkeletalMesh::BuildDerivedDataKey(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350823)

Комментарий исходника

```
Generate the derived data key for the given platform. USkinnedAsset interface.
```

<a id="sym-1297193"></a>

## USkeletalMesh::GetDerivedDataKey

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2859 · prototype

```
FString USkeletalMesh::GetDerivedDataKey()
```

[Разбор связанной реализации](symbols-1351.md#sym-1350824)

Комментарий исходника

```
Generate the derived data key used to fetch derived data
```

<a id="sym-1297194"></a>

## USkeletalMesh::GetPlatformSkeletalMeshRenderData

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2862 · prototype

```
void USkeletalMesh::GetPlatformSkeletalMeshRenderData(const ITargetPlatform * Platform,FScopedSkeletalMeshRenderData & Out)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350696)

Комментарий исходника

```
Get a skeletal mesh render data for requested platform.
```

<a id="sym-1297195"></a>

## USkeletalMesh::CacheDerivedData

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2869 · prototype

```
void USkeletalMesh::CacheDerivedData(FSkinnedAssetCompilationContext * ContextPtr)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350816)

Комментарий исходника

```
Generate SkeletalMeshRenderData from ImportedModel
```

<a id="sym-1297196"></a>

## USkeletalMesh::PrepareDerivedDataForActiveTargetPlatforms

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2874 · prototype

```
void USkeletalMesh::PrepareDerivedDataForActiveTargetPlatforms()
```

[Разбор связанной реализации](symbols-1351.md#sym-1350769)

Комментарий исходника

```
Caches derived renderable for cooked platforms currently active.
```

<a id="sym-1297197"></a>

## USkeletalMesh::BeginBuildInternal

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2879 · prototype

```
void USkeletalMesh::BeginBuildInternal(FSkinnedAssetBuildContext & Context)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350704)

Комментарий исходника

```
Initial step for the building process - Can't be done in parallel. USkinnedAsset Interface.
```

<a id="sym-1297198"></a>

## USkeletalMesh::ExecuteBuildInternal

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2884 · prototype

```
void USkeletalMesh::ExecuteBuildInternal(FSkinnedAssetBuildContext & Context)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350705)

Комментарий исходника

```
Thread-safe part. USkinnedAsset Interface.
```

<a id="sym-1297199"></a>

## USkeletalMesh::FinishBuildInternal

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2889 · prototype

```
void USkeletalMesh::FinishBuildInternal(FSkinnedAssetBuildContext & Context)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350707)

Комментарий исходника

```
Complete the building process - Can't be done in parallel. USkinnedAsset Interface.
```

<a id="sym-1297200"></a>

## USkeletalMesh::ApplyFinishBuildInternalData

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2894 · prototype

```
void USkeletalMesh::ApplyFinishBuildInternalData(FSkinnedAssetCompilationContext * ContextPtr)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350706)

Комментарий исходника

```
Copy build/load context result data to the skeletalmesh member on the game thread - Can't be done in parallel.
```

<a id="sym-1297201"></a>

## USkeletalMesh::BeginAsyncTaskInternal

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2901 · prototype

```
void USkeletalMesh::BeginAsyncTaskInternal(FSkinnedAsyncTaskContext & Context)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350709)

Комментарий исходника

```
Initial step for the building process - Can't be done in parallel. USkinnedAsset Interface.
```

<a id="sym-1297202"></a>

## USkeletalMesh::ExecuteAsyncTaskInternal

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2906 · prototype

```
void USkeletalMesh::ExecuteAsyncTaskInternal(FSkinnedAsyncTaskContext & Context)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350710)

Комментарий исходника

```
Thread-safe part. USkinnedAsset Interface.
```

<a id="sym-1297203"></a>

## USkeletalMesh::FinishAsyncTaskInternal

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2911 · prototype

```
void USkeletalMesh::FinishAsyncTaskInternal(FSkinnedAsyncTaskContext & Context)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350711)

Комментарий исходника

```
Complete the building process - Can't be done in parallel. USkinnedAsset Interface.
```

<a id="sym-1297204"></a>

## USkeletalMesh::IsSocketOnMesh

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2916 · prototype

```
bool USkeletalMesh::IsSocketOnMesh(const FName & InSocketName) const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350811)

Комментарий исходника

```
Utility function to help with building the combined socket list
```

<a id="sym-1297205"></a>

## USkeletalMesh::InvalidateRenderData

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2921 · prototype

```
void USkeletalMesh::InvalidateRenderData()
```

Комментарий исходника

```
Create a new GUID for the source Model data, regenerate derived data and re-create any render state based on that.
```

<a id="sym-1297206"></a>

## USkeletalMesh::MoveDeprecatedShadowFlagToMaterials

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2928 · prototype

```
void USkeletalMesh::MoveDeprecatedShadowFlagToMaterials()
```

[Разбор связанной реализации](symbols-1351.md#sym-1350805)

Комментарий исходника

```
In older data, the bEnableShadowCasting flag was stored in LODInfo
so it needs moving over to materials
```

<a id="sym-1297207"></a>

## USkeletalMesh::RebuildRefSkeletonNameToIndexMap

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2933 · prototype

```
void USkeletalMesh::RebuildRefSkeletonNameToIndexMap()
```

[Разбор связанной реализации](symbols-1351.md#sym-1350774)

Комментарий исходника

```
Ask the reference skeleton to rebuild the NameToIndexMap array. This is use to load old package before this array was created.
```

<a id="sym-1297208"></a>

## USkeletalMesh::MoveMaterialFlagsToSections

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2941 · prototype

```
void USkeletalMesh::MoveMaterialFlagsToSections()
```

[Разбор связанной реализации](symbols-1351.md#sym-1350806)

Комментарий исходника

```
In version prior to FEditorObjectVersion::RefactorMeshEditorMaterials
The material slot is containing the "Cast Shadow" and the "Recompute Tangent" flag
We move those flag to sections to allow artist to control those flag at section level
since its a section flag.
```

<a id="sym-1297209"></a>

## USkeletalMesh::AreAllFlagsIdentical

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2948 · prototype

```
bool USkeletalMesh::AreAllFlagsIdentical(const TArray<bool> & BoolArray) const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350809)

Комментарий исходника

```
Test whether all the flags in an array are identical (could be moved to Array.h?)
```

<a id="sym-1297210"></a>

## USkeletalMesh::RegisterOnClothingChange

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2954 · prototype

```
FDelegateHandle USkeletalMesh::RegisterOnClothingChange(const FSimpleMulticastDelegate::FDelegate & InDelegate)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350807)

<a id="sym-1297211"></a>

## USkeletalMesh::UnregisterOnClothingChange

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2955 · prototype

```
void USkeletalMesh::UnregisterOnClothingChange(const FDelegateHandle & InHandle)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350808)

<a id="sym-1297212"></a>

## USkeletalMesh::GetMappableNodeData

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2963 · prototype

```
void USkeletalMesh::GetMappableNodeData(TArray<FName> & OutNames,TArray<FNodeItem> & OutTransforms) const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350873)

Комментарий исходника

```
INodeMappingProviderInterface
```

<a id="sym-1297213"></a>

## USkeletalMesh::WaitUntilAsyncPropertyReleased

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2969 · prototype

```
void USkeletalMesh::WaitUntilAsyncPropertyReleased(ESkeletalMeshAsyncProperties AsyncProperties,ESkinnedAssetAsyncPropertyLockType LockType=ESkinnedAssetAsyncPropertyLockType::ReadWrite) const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350884)

Комментарий исходника

```
Wait for the asset to finish compilation to protect internal skinned asset data from race conditions during async build.
This should be called before accessing all async accessible properties.
```

<a id="sym-1297214"></a>

## USkeletalMesh::GetAsyncPropertyName

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2972 · prototype

```
FString USkeletalMesh::GetAsyncPropertyName(uint64 Property) const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350885)

Комментарий исходника

```
Convert async property from enum value to string. USkinnedAsset interface.
```

<a id="sym-1297215"></a>

## USkeletalMesh::AddLODInfo

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2983 · prototype

```
FSkeletalMeshLODInfo & USkeletalMesh::AddLODInfo()
```

[Разбор связанной реализации](symbols-1351.md#sym-1350859)

Комментарий исходника

```
Add New LOD info entry to LODInfo array

This adds one entry with correct setting
If it's using LODSettings, it will copy from that setting
If not, it will auto calculate based on what is previous LOD setting
```

<a id="sym-1297216"></a>

## USkeletalMesh::AddLODInfo

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2991 · prototype

```
int32 USkeletalMesh::AddLODInfo(const FSkeletalMeshLODInfo & NewLODInfo)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350860)

Комментарий исходника

```
Add New LOD info entry with entry

This is used by  import code, where they want to override this

@param NewLODInfo : new LOD info to be added
```

<a id="sym-1297217"></a>

## USkeletalMesh::RemoveLODInfo

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 2997 · prototype

```
void USkeletalMesh::RemoveLODInfo(int32 Index)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350861)

Комментарий исходника

```
Remove LOD info of given index
```

<a id="sym-1297218"></a>

## USkeletalMesh::ResetLODInfo

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 3003 · prototype

```
void USkeletalMesh::ResetLODInfo()
```

[Разбор связанной реализации](symbols-1351.md#sym-1350862)

Комментарий исходника

```
Reset whole entry
```

<a id="sym-1297219"></a>

## USkeletalMesh::GetLODInfoArray

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 3009 · prototype

```
TArray<FSkeletalMeshLODInfo> & USkeletalMesh::GetLODInfoArray()
```

[Разбор связанной реализации](symbols-1351.md#sym-1350863)

Комментарий исходника

```
Returns whole array of LODInfo non-const. USkinnedAsset interface.
```

<a id="sym-1297220"></a>

## USkeletalMesh::GetLODInfoArray

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 3015 · prototype

```
const TArray<FSkeletalMeshLODInfo> & USkeletalMesh::GetLODInfoArray() const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350864)

Комментарий исходника

```
Returns whole array of LODInfo const. USkinnedAsset interface.
```

<a id="sym-1297221"></a>

## USkeletalMesh::GetLODInfo

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 3020 · prototype

```
FSkeletalMeshLODInfo * USkeletalMesh::GetLODInfo(int32 Index)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350843)

Комментарий исходника

```
Get LODInfo of the given index non-const. USkinnedAsset interface.
```

<a id="sym-1297222"></a>

## USkeletalMesh::GetLODInfo

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 3025 · prototype

```
const FSkeletalMeshLODInfo * USkeletalMesh::GetLODInfo(int32 Index) const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350844)

Комментарий исходника

```
Get LODInfo of the given index const. USkinnedAsset interface.
```

<a id="sym-1297223"></a>

## USkeletalMesh::CopyAutogeneratedLODInfoFromPreviousLOD

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 3032 · prototype

```
void USkeletalMesh::CopyAutogeneratedLODInfoFromPreviousLOD(int32 InLODIndex)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350845)

Комментарий исходника

```
Update the given LOD based on a previous LOD, setting it to auto-generated based on the
 first non-autogenerated LOD, with 50% reduction in triangle count per-LOD.
```

<a id="sym-1297224"></a>

## USkeletalMesh::GetOnVertexAttributesArrayChanged

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 3036 · prototype

```
FSimpleMulticastDelegate & USkeletalMesh::GetOnVertexAttributesArrayChanged()
```

[Разбор связанной реализации](symbols-1351.md#sym-1350846)

<a id="sym-1297225"></a>

## USkeletalMesh::GetBakePose

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 3042 · prototype

```
const UAnimSequence * USkeletalMesh::GetBakePose(int32 LODIndex) const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350847)

Комментарий исходника

```
Get BakePose for the given LOD
```

<a id="sym-1297226"></a>

## USkeletalMesh::GetDefaultLODSetting

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 3047 · prototype

```
const USkeletalMeshLODSettings * USkeletalMesh::GetDefaultLODSetting() const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350848)

Комментарий исходника

```
Get Default LOD Setting of this mesh
```

<a id="sym-1297227"></a>

## USkeletalMesh::IsValidLODIndex

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 3052 · prototype

```
bool USkeletalMesh::IsValidLODIndex(int32 Index) const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350849)

Комментарий исходника

```
Return true if given index's LOD is valid. USkinnedAsset interface.
```

<a id="sym-1297228"></a>

## USkeletalMesh::GetLODNum

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 3057 · prototype

```
int32 USkeletalMesh::GetLODNum() const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350850)

Комментарий исходника

```
Returns total number of LOD. USkinnedAsset interface.
```

<a id="sym-1297229"></a>

## USkeletalMesh::GetNumNaniteVertices

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 3060 · prototype

```
int32 USkeletalMesh::GetNumNaniteVertices() const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350851)

Комментарий исходника

```
Returns the number of vertices of the Nanite representation of this mesh.
```

<a id="sym-1297230"></a>

## USkeletalMesh::GetNumNaniteTriangles

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 3063 · prototype

```
int32 USkeletalMesh::GetNumNaniteTriangles() const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350852)

Комментарий исходника

```
Returns the number of triangles of the Nanite representation of this mesh.
```

<a id="sym-1297231"></a>

## USkeletalMesh::IsMaterialUsed

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 3066 · prototype

```
bool USkeletalMesh::IsMaterialUsed(int32 MaterialIndex) const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350853)

Комментарий исходника

```
USkinnedAsset interface.
```

<a id="sym-1297232"></a>

## USkeletalMesh::GetSkinWeightProfiles

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 3068 · function

```
const TArray<FSkinWeightProfileInfo> & USkeletalMesh::GetSkinWeightProfiles() const
```

Границы Ctags с фрагментами · строки 3068–3074

```
3070 Вызывает WaitUntilAsyncPropertyReleased(ESkeletalMeshAsyncProperties::SkinWeightProfiles, ESkinnedAssetAsyncPropertyLockType::ReadOnly)
3071 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return SkinWeightProfiles;
3073 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297233"></a>

## USkeletalMesh::GetSkinWeightProfiles

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 3076 · function

```
TArray<FSkinWeightProfileInfo> & USkeletalMesh::GetSkinWeightProfiles()
```

Границы Ctags с фрагментами · строки 3076–3082

```
3078 Вызывает WaitUntilAsyncPropertyReleased(ESkeletalMeshAsyncProperties::SkinWeightProfiles)
3079 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return SkinWeightProfiles;
3081 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297234"></a>

## USkeletalMesh::AddSkinWeightProfile

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 3083 · prototype

```
void USkeletalMesh::AddSkinWeightProfile(const FSkinWeightProfileInfo & Profile)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350854)

<a id="sym-1297235"></a>

## USkeletalMesh::RemoveSkinWeightProfiles

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 3086 · prototype

```
bool USkeletalMesh::RemoveSkinWeightProfiles(TConstArrayView<FName> InProfileName,bool bInRebuildRenderMesh=false)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350855)

<a id="sym-1297236"></a>

## USkeletalMesh::RemoveSkinWeightProfile

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 3095 · function

```
bool USkeletalMesh::RemoveSkinWeightProfile(const FName InProfileName,bool bInRebuildRenderMesh=false)
```

Возвращает результат RemoveSkinWeightProfiles с аргументами {InProfileName}, bInRebuildRenderMesh. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3095–3098

```
3097 Возвращает RemoveSkinWeightProfiles({InProfileName}, bInRebuildRenderMesh)
```

<a id="sym-1297237"></a>

## USkeletalMesh::GetNumSkinWeightProfiles

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 3101 · function

```
int32 USkeletalMesh::GetNumSkinWeightProfiles() const
```

AST с фрагментами · строки 3101–3107

```
3103 Вызывает WaitUntilAsyncPropertyReleased(ESkeletalMeshAsyncProperties::SkinWeightProfiles, ESkinnedAssetAsyncPropertyLockType::ReadOnly)
3104 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return SkinWeightProfiles.Num();
3106 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297238"></a>

## USkeletalMesh::ReleaseSkinWeightProfileResources

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 3110 · prototype

```
void USkeletalMesh::ReleaseSkinWeightProfileResources()
```

[Разбор связанной реализации](symbols-1351.md#sym-1350857)

Комментарий исходника

```
Releases all allocated Skin Weight Profile resources, assumes none are currently in use
```

<a id="sym-1297239"></a>

## USkeletalMesh::K2_GetAllSkinWeightProfileNames

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 3117 · prototype

```
TArray<FString> USkeletalMesh::K2_GetAllSkinWeightProfileNames() const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350858)

Комментарий исходника

```
Returns the list of the names of all the skin weight profile on this skeletal mesh
 @return	The list of skin weight profiles.
```

<a id="sym-1297240"></a>

## USkeletalMesh::SetDefaultMeshDeformer

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 3156 · function

```
void USkeletalMesh::SetDefaultMeshDeformer(UMeshDeformer * InMeshDeformer)
```

AST с фрагментами · строки 3156–3162

```
3158 Вызывает WaitUntilAsyncPropertyReleased(ESkeletalMeshAsyncProperties::DefaultMeshDeformer, ESkinnedAssetAsyncPropertyLockType::WriteOnly)
3159 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS DefaultMeshDeformer = InMeshDeformer;
3161 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297241"></a>

## USkeletalMesh::GetDefaultMeshDeformer

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 3166 · function

```
UMeshDeformer * USkeletalMesh::GetDefaultMeshDeformer() const
```

AST с фрагментами · строки 3166–3172

```
3168 Вызывает WaitUntilAsyncPropertyReleased(ESkeletalMeshAsyncProperties::DefaultMeshDeformer, ESkinnedAssetAsyncPropertyLockType::ReadOnly)
3169 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return DefaultMeshDeformer;
3171 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297242"></a>

## USkeletalMesh::SetTargetMeshDeformers

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 3175 · function

```
void USkeletalMesh::SetTargetMeshDeformers(UMeshDeformerCollection * InMeshDeformerCollection)
```

AST с фрагментами · строки 3175–3181

```
3177 Вызывает WaitUntilAsyncPropertyReleased(ESkeletalMeshAsyncProperties::TargetMeshDeformers, ESkinnedAssetAsyncPropertyLockType::WriteOnly)
3178 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS TargetMeshDeformers = InMeshDeformerCollection;
3180 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297243"></a>

## USkeletalMesh::GetTargetMeshDeformers

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 3185 · function

```
UMeshDeformerCollection * USkeletalMesh::GetTargetMeshDeformers() const
```

AST с фрагментами · строки 3185–3191

```
3187 Вызывает WaitUntilAsyncPropertyReleased(ESkeletalMeshAsyncProperties::TargetMeshDeformers, ESkinnedAssetAsyncPropertyLockType::ReadOnly)
3188 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return TargetMeshDeformers;
3190 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297244"></a>

## USkeletalMesh::HasHalfEdgeBuffer

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 3194 · prototype

```
bool USkeletalMesh::HasHalfEdgeBuffer(int32 LODIndex) const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350764)

Комментарий исходника

```
True if this mesh LOD builds the half edge buffer. USkinnedAsset interface.
```

<a id="sym-1297245"></a>

## USkeletalMesh::GetOverlayMaterial

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 3198 · function

```
class:UMaterialInterface * USkeletalMesh::GetOverlayMaterial() const
```

AST с фрагментами · строки 3198–3204

```
3200 Вызывает WaitUntilAsyncPropertyReleased(ESkeletalMeshAsyncProperties::OverlayMaterial, ESkinnedAssetAsyncPropertyLockType::ReadOnly)
3201 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return OverlayMaterial;
3203 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297246"></a>

## USkeletalMesh::SetOverlayMaterial

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 3208 · function

```
void USkeletalMesh::SetOverlayMaterial(class UMaterialInterface * NewOverlayMaterial)
```

AST с фрагментами · строки 3208–3214

```
3210 Вызывает WaitUntilAsyncPropertyReleased(ESkeletalMeshAsyncProperties::OverlayMaterial)
3211 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS OverlayMaterial = NewOverlayMaterial;
3213 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297247"></a>

## USkeletalMesh::GetOverlayMaterialMaxDrawDistance

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 3218 · function

```
float USkeletalMesh::GetOverlayMaterialMaxDrawDistance() const
```

AST с фрагментами · строки 3218–3224

```
3220 Вызывает WaitUntilAsyncPropertyReleased(ESkeletalMeshAsyncProperties::OverlayMaterialMaxDrawDistance, ESkinnedAssetAsyncPropertyLockType::ReadOnly)
3221 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return OverlayMaterialMaxDrawDistance;
3223 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297248"></a>

## USkeletalMesh::SetOverlayMaterialMaxDrawDistance

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 3228 · function

```
void USkeletalMesh::SetOverlayMaterialMaxDrawDistance(float InMaxDrawDistance)
```

AST с фрагментами · строки 3228–3234

```
3230 Вызывает WaitUntilAsyncPropertyReleased(ESkeletalMeshAsyncProperties::OverlayMaterialMaxDrawDistance)
3231 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS OverlayMaterialMaxDrawDistance = InMaxDrawDistance;
3233 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297249"></a>

## USkeletalMesh::GetForwardAxis

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 3238 · function

```
TEnumAsByte<EAxis::Type> USkeletalMesh::GetForwardAxis() const
```

AST · строки 3238–3241

```
3240 Возвращает ForwardAxis
```

<a id="sym-1297250"></a>

## USkeletalMesh::SetForwardAxis

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 3244 · function

```
void USkeletalMesh::SetForwardAxis(TEnumAsByte<EAxis::Type> InForwardAxis)
```

Выполняет присваивание ForwardAxis из InForwardAxis. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 3244–3247

```
3246 Записывает в ForwardAxis значение InForwardAxis
```

<a id="sym-1297251"></a>

## USkeletalMesh::BeginPostLoadInternal

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 3253 · prototype

```
void USkeletalMesh::BeginPostLoadInternal(FSkinnedAssetPostLoadContext & Context)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350765)

Комментарий исходника

```
Initial step for the Post Load process - Can't be done in parallel. USkinnedAsset Interface.
```

<a id="sym-1297252"></a>

## USkeletalMesh::ExecutePostLoadInternal

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 3258 · prototype

```
void USkeletalMesh::ExecutePostLoadInternal(FSkinnedAssetPostLoadContext & Context)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350770)

Комментарий исходника

```
Thread-safe part of the Post Load. USkinnedAsset interface.
```

<a id="sym-1297253"></a>

## USkeletalMesh::FinishPostLoadInternal

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 3263 · prototype

```
void USkeletalMesh::FinishPostLoadInternal(FSkinnedAssetPostLoadContext & Context)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350772)

Комментарий исходника

```
Complete the postload process - Can't be done in parallel. USkinnedAsset interface.
```

<a id="sym-1297254"></a>

## FSkeletalMeshBuildParameters::FSkeletalMeshBuildParameters

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 3283 · function

```
FSkeletalMeshBuildParameters::FSkeletalMeshBuildParameters(USkeletalMesh * InSkeletalMesh,const ITargetPlatform * InTargetPlatform,int32 InLODIndex,bool bInRegenDepLODs)
```

AST · строки 3283–3288

```
3284 Инициализирует — : SkeletalMesh(InSkeletalMesh) , TargetPlatform(InTargetPlatform) , LODIndex(InLODIndex) , bRegenDepLODs(bInRegenDepLODs)
3288 Пустое тело функции.
```

<a id="sym-1297255"></a>

## RefreshSkelMeshOnPhysicsAssetChange

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 3304 · prototype

```
void RefreshSkelMeshOnPhysicsAssetChange(const USkeletalMesh * InSkeletalMesh)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350677)

Комментарий исходника

```
Refresh Physics Asset Change

Physics Asset has been changed, so it will need to recreate physics state to reflect it
Utilities functions to propagate new Physics Asset for InSkeletalMesh

@param	InSkeletalMesh	SkeletalMesh that physics asset has been changed for
```

<a id="sym-1297256"></a>

## GetSkeletalMeshRefVertLocation

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 3306 · prototype

```
FVector GetSkeletalMeshRefVertLocation(const USkeletalMesh * Mesh,const FSkeletalMeshLODRenderData & LODData,const FSkinWeightVertexBuffer & SkinWeightVertexBuffer,const int32 VertIndex)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350904)

<a id="sym-1297257"></a>

## GetSkeletalMeshRefTangentBasis

Source/Runtime/Engine/Classes/Engine/SkeletalMesh.h, строка 3307 · prototype

```
void GetSkeletalMeshRefTangentBasis(const USkeletalMesh * Mesh,const FSkeletalMeshLODRenderData & LODData,const FSkinWeightVertexBuffer & SkinWeightVertexBuffer,const int32 VertIndex,FVector3f & OutTangentX,FVector3f & OutTangentY,FVector3f & OutTangentZ)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350906)

<a id="sym-1297258"></a>

## USkeletalMeshEditorData::PostLoad

Source/Runtime/Engine/Classes/Engine/SkeletalMeshEditorData.h, строка 41 · prototype

```
void USkeletalMeshEditorData::PostLoad()
```

[Разбор связанной реализации](symbols-1352.md#sym-1351138)

<a id="sym-1297259"></a>

## USkeletalMeshEditorData::GetLODImportedData

Source/Runtime/Engine/Classes/Engine/SkeletalMeshEditorData.h, строка 47 · prototype

```
FRawSkeletalMeshBulkData & USkeletalMeshEditorData::GetLODImportedData(int32 LODIndex)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351139)

Комментарий исходника

```
Return the imported source LOD data, create one if there is nothing.
Previous reference get by this function can be invalid if we have to add items
```

<a id="sym-1297260"></a>

## USkeletalMeshEditorData::IsLODImportDataValid

Source/Runtime/Engine/Classes/Engine/SkeletalMeshEditorData.h, строка 49 · prototype

```
bool USkeletalMeshEditorData::IsLODImportDataValid(int32 LODIndex)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351140)

<a id="sym-1297261"></a>

## USkeletalMeshEditorData::RemoveLODImportedData

Source/Runtime/Engine/Classes/Engine/SkeletalMeshEditorData.h, строка 51 · prototype

```
bool USkeletalMeshEditorData::RemoveLODImportedData(int32 LODIndex)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351141)

<a id="sym-1297262"></a>

## USkeletalMeshEditorData::Serialize

Source/Runtime/Engine/Classes/Engine/SkeletalMeshEditorData.h, строка 55 · prototype

```
void USkeletalMeshEditorData::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351142)

<a id="sym-1297263"></a>

## FBoneFilter::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Engine/SkeletalMeshLODSettings.h, строка 31 · prototype

```
FBoneFilter::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1297264"></a>

## FSkeletalMeshLODGroupSettings::FSkeletalMeshLODGroupSettings

Source/Runtime/Engine/Classes/Engine/SkeletalMeshLODSettings.h, строка 57 · function

```
GENERATED_USTRUCT_BODY () FSkeletalMeshLODGroupSettings::FSkeletalMeshLODGroupSettings()
```

AST · строки 57–63

```
58 Инициализирует — : ScreenSize(0.3f) , LODHysteresis(0.0f) , BoneFilterActionOption(EBoneFilterActionOption::Remove) , WeightOfPrioritization(1.f) , BakePose(nullptr)
63 Пустое тело функции.
```

<a id="sym-1297265"></a>

## FSkeletalMeshLODGroupSettings::GetReductionSettings

Source/Runtime/Engine/Classes/Engine/SkeletalMeshLODSettings.h, строка 66 · prototype

```
FSkeletalMeshOptimizationSettings FSkeletalMeshLODGroupSettings::GetReductionSettings() const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351215)

Комментарий исходника

```
Get Skeletal mesh optimizations setting structure for the given LOD level
```

<a id="sym-1297266"></a>

## FSkeletalMeshLODGroupSettings::GetSettings

Source/Runtime/Engine/Classes/Engine/SkeletalMeshLODSettings.h, строка 70 · function

```
FSkeletalMeshOptimizationSettings FSkeletalMeshLODGroupSettings::GetSettings() const
```

Возвращает результат GetReductionSettings без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–73

```
72 Возвращает GetReductionSettings()
```

<a id="sym-1297267"></a>

## FSkeletalMeshLODGroupSettings::GetScreenSize

Source/Runtime/Engine/Classes/Engine/SkeletalMeshLODSettings.h, строка 76 · prototype

```
const float FSkeletalMeshLODGroupSettings::GetScreenSize() const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351216)

Комментарий исходника

```
Get the correct screen size for the given LOD level
```

<a id="sym-1297268"></a>

## USkeletalMeshLODSettings::GetSettingsForLODLevel

Source/Runtime/Engine/Classes/Engine/SkeletalMeshLODSettings.h, строка 165 · prototype

```
const FSkeletalMeshLODGroupSettings & USkeletalMeshLODSettings::GetSettingsForLODLevel(const int32 LODIndex) const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351207)

Комментарий исходника

```
Retrieves the Skeletal mesh LOD group settings for the given name
```

<a id="sym-1297269"></a>

## USkeletalMeshLODSettings::HasValidSettings

Source/Runtime/Engine/Classes/Engine/SkeletalMeshLODSettings.h, строка 168 · function

```
const bool USkeletalMeshLODSettings::HasValidSettings() const
```

AST · строки 168–171

```
170 Возвращает LODGroups.Num() > 0
```

<a id="sym-1297270"></a>

## USkeletalMeshLODSettings::GetNumberOfSettings

Source/Runtime/Engine/Classes/Engine/SkeletalMeshLODSettings.h, строка 174 · prototype

```
int32 USkeletalMeshLODSettings::GetNumberOfSettings() const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351208)

Комментарий исходника

```
Returns the number of settings parsed from the ini file
```

<a id="sym-1297271"></a>

## USkeletalMeshLODSettings::SetLODSettingsToMesh

Source/Runtime/Engine/Classes/Engine/SkeletalMeshLODSettings.h, строка 180 · prototype

```
bool USkeletalMeshLODSettings::SetLODSettingsToMesh(USkeletalMesh * InMesh,int32 LODIndex) const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351209)

Комментарий исходника

```
Set InMesh->LODInfo with this LOD Settings for LODIndex
return true if succeed
```

<a id="sym-1297272"></a>

## USkeletalMeshLODSettings::SetLODSettingsToMesh

Source/Runtime/Engine/Classes/Engine/SkeletalMeshLODSettings.h, строка 186 · prototype

```
int32 USkeletalMeshLODSettings::SetLODSettingsToMesh(USkeletalMesh * InMesh) const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351211)

Комментарий исходника

```
Set InMesh->LODInfo with this LOD Settings
return # of settings that are set. Return N for 0-(N-1).
```

<a id="sym-1297273"></a>

## USkeletalMeshLODSettings::SetLODSettingsFromMesh

Source/Runtime/Engine/Classes/Engine/SkeletalMeshLODSettings.h, строка 191 · prototype

```
int32 USkeletalMeshLODSettings::SetLODSettingsFromMesh(USkeletalMesh * InMesh)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351212)

Комментарий исходника

```
Set this LOD Settings from InMesh->LODInfo 
return # of settings that are set. Return N for 0-(N-1).
```

<a id="sym-1297274"></a>

## USkeletalMeshLODSettings::PostEditChangeProperty

Source/Runtime/Engine/Classes/Engine/SkeletalMeshLODSettings.h, строка 195 · prototype

```
void USkeletalMeshLODSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351213)

<a id="sym-1297275"></a>

## USkeletalMeshLODSettings::Serialize

Source/Runtime/Engine/Classes/Engine/SkeletalMeshLODSettings.h, строка 197 · prototype

```
void USkeletalMeshLODSettings::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351214)

<a id="sym-1297276"></a>

## FSkeletalMeshAreaWeightedTriangleSampler::FSkeletalMeshAreaWeightedTriangleSampler

Source/Runtime/Engine/Classes/Engine/SkeletalMeshSampling.h, строка 14 · prototype

```
FSkeletalMeshAreaWeightedTriangleSampler::FSkeletalMeshAreaWeightedTriangleSampler()
```

[Разбор связанной реализации](symbols-1352.md#sym-1351286)

<a id="sym-1297277"></a>

## FSkeletalMeshAreaWeightedTriangleSampler::Init

Source/Runtime/Engine/Classes/Engine/SkeletalMeshSampling.h, строка 15 · prototype

```
void FSkeletalMeshAreaWeightedTriangleSampler::Init(USkeletalMesh * InOwner,int32 LODIndex,TArray<int32> * InTriangleIndices)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351287)

<a id="sym-1297278"></a>

## FSkeletalMeshAreaWeightedTriangleSampler::GetWeights

Source/Runtime/Engine/Classes/Engine/SkeletalMeshSampling.h, строка 16 · prototype

```
float FSkeletalMeshAreaWeightedTriangleSampler::GetWeights(TArray<float> & OutWeights)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351288)

<a id="sym-1297279"></a>

## FSkeletalMeshSamplingRegionBuiltData::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Engine/SkeletalMeshSampling.h, строка 29 · prototype

```
FSkeletalMeshSamplingRegionBuiltData::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1297280"></a>

## FSkeletalMeshSamplingRegionBuiltData::Serialize

Source/Runtime/Engine/Classes/Engine/SkeletalMeshSampling.h, строка 43 · prototype

```
bool FSkeletalMeshSamplingRegionBuiltData::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351291)

<a id="sym-1297281"></a>

## operator <<

Source/Runtime/Engine/Classes/Engine/SkeletalMeshSampling.h, строка 45 · function

```
FArchive & operator <<(FArchive & Ar,FSkeletalMeshSamplingRegionBuiltData & A)
```

Границы Ctags · строки 45–49

```
47 Вызывает A.Serialize(Ar)
48 Возвращает Ar
```

<a id="sym-1297282"></a>

## FSkeletalMeshSamplingLODBuiltData::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Engine/SkeletalMeshSampling.h, строка 62 · prototype

```
FSkeletalMeshSamplingLODBuiltData::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1297283"></a>

## FSkeletalMeshSamplingLODBuiltData::Serialize

Source/Runtime/Engine/Classes/Engine/SkeletalMeshSampling.h, строка 67 · prototype

```
bool FSkeletalMeshSamplingLODBuiltData::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351290)

<a id="sym-1297284"></a>

## operator <<

Source/Runtime/Engine/Classes/Engine/SkeletalMeshSampling.h, строка 69 · function

```
FArchive & operator <<(FArchive & Ar,FSkeletalMeshSamplingLODBuiltData & A)
```

Границы Ctags · строки 69–73

```
71 Вызывает A.Serialize(Ar)
72 Возвращает Ar
```

<a id="sym-1297285"></a>

## FSkeletalMeshSamplingBuiltData::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Engine/SkeletalMeshSampling.h, строка 85 · prototype

```
FSkeletalMeshSamplingBuiltData::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1297286"></a>

## FSkeletalMeshSamplingRegionBoneFilter::FSkeletalMeshSamplingRegionBoneFilter

Source/Runtime/Engine/Classes/Engine/SkeletalMeshSampling.h, строка 100 · prototype

```
GENERATED_USTRUCT_BODY () FSkeletalMeshSamplingRegionBoneFilter::FSkeletalMeshSamplingRegionBoneFilter()
```

Реализация для этой записи пока не установлена.

<a id="sym-1297287"></a>

## FSkeletalMeshSamplingRegionMaterialFilter::FSkeletalMeshSamplingRegionMaterialFilter

Source/Runtime/Engine/Classes/Engine/SkeletalMeshSampling.h, строка 120 · prototype

```
GENERATED_USTRUCT_BODY () FSkeletalMeshSamplingRegionMaterialFilter::FSkeletalMeshSamplingRegionMaterialFilter()
```

Реализация для этой записи пока не установлена.

<a id="sym-1297288"></a>

## FSkeletalMeshSamplingRegion::FSkeletalMeshSamplingRegion

Source/Runtime/Engine/Classes/Engine/SkeletalMeshSampling.h, строка 132 · prototype

```
GENERATED_USTRUCT_BODY () FSkeletalMeshSamplingRegion::FSkeletalMeshSamplingRegion()
```

Реализация для этой записи пока не установлена.

<a id="sym-1297289"></a>

## FSkeletalMeshSamplingRegion::GetFilteredBones

Source/Runtime/Engine/Classes/Engine/SkeletalMeshSampling.h, строка 165 · prototype

```
void FSkeletalMeshSamplingRegion::GetFilteredBones(struct FReferenceSkeleton & RefSkel,TArray<int32> & OutIncludedBoneIndices,TArray<int32> & OutExcludedBoneIndices)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351295)

<a id="sym-1297290"></a>

## FSkeletalMeshSamplingRegion::IsMaterialAllowed

Source/Runtime/Engine/Classes/Engine/SkeletalMeshSampling.h, строка 166 · prototype

```
bool FSkeletalMeshSamplingRegion::IsMaterialAllowed(FName MaterialName)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351296)

<a id="sym-1297291"></a>

## FSkeletalMeshSamplingInfo::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Engine/SkeletalMeshSampling.h, строка 172 · prototype

```
FSkeletalMeshSamplingInfo::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1297292"></a>

## FSkeletalMeshSamplingInfo::BuildRegions

Source/Runtime/Engine/Classes/Engine/SkeletalMeshSampling.h, строка 180 · prototype

```
void FSkeletalMeshSamplingInfo::BuildRegions(USkeletalMesh * SkeletalMesh)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351300)

Комментарий исходника

```
Rebuilds all data required for sampling.
```

<a id="sym-1297293"></a>

## FSkeletalMeshSamplingInfo::BuildWholeMesh

Source/Runtime/Engine/Classes/Engine/SkeletalMeshSampling.h, строка 181 · prototype

```
void FSkeletalMeshSamplingInfo::BuildWholeMesh(USkeletalMesh * SkeletalMesh)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351299)

<a id="sym-1297294"></a>

## FSkeletalMeshSamplingInfo::IsSamplingEnabled

Source/Runtime/Engine/Classes/Engine/SkeletalMeshSampling.h, строка 185 · prototype

```
bool FSkeletalMeshSamplingInfo::IsSamplingEnabled(const USkeletalMesh * OwnerMesh,int32 LODIndex) const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351301)

Комментарий исходника

```
True if this LOD is enabled for the whole mesh or a named region.
```

<a id="sym-1297295"></a>

## FSkeletalMeshSamplingInfo::GetWholeMeshLODBuiltData

Source/Runtime/Engine/Classes/Engine/SkeletalMeshSampling.h, строка 187 · function

```
const FSkeletalMeshSamplingLODBuiltData & FSkeletalMeshSamplingInfo::GetWholeMeshLODBuiltData(int32 LODIndex) const
```

Возвращает результат индексирования BuiltData.WholeMeshBuiltData значением LODIndex. Проверка допустимости индекса внутри оператора [] зависит от типа BuiltData.WholeMeshBuiltData.

Границы Ctags · строки 187–190

```
189 Возвращает BuiltData.WholeMeshBuiltData[LODIndex]
```

<a id="sym-1297296"></a>

## FSkeletalMeshSamplingInfo::IndexOfRegion

Source/Runtime/Engine/Classes/Engine/SkeletalMeshSampling.h, строка 192 · function

```
int32 FSkeletalMeshSamplingInfo::IndexOfRegion(FName RegionName) const
```

AST · строки 192–198

```
194 Возвращает Regions.IndexOfByPredicate([&RegionName](const FSkeletalMeshSamplingRegion& CheckRegion) { return CheckRegion.Name == RegionName; })
```

<a id="sym-1297297"></a>

## FSkeletalMeshSamplingInfo::IndexOfRegion::__anon21b46ef20302

Source/Runtime/Engine/Classes/Engine/SkeletalMeshSampling.h, строка 195 · function

```
FSkeletalMeshSamplingInfo::IndexOfRegion::__anon21b46ef20302(const FSkeletalMeshSamplingRegion& CheckRegion)
```

Лямбда AST · строки 195–197

```
194 Захват лямбды — [&RegionName]
196 Возвращает CheckRegion.Name == RegionName
```

<a id="sym-1297298"></a>

## FSkeletalMeshSamplingInfo::GetRegion

Source/Runtime/Engine/Classes/Engine/SkeletalMeshSampling.h, строка 200 · function

```
const FSkeletalMeshSamplingRegion & FSkeletalMeshSamplingInfo::GetRegion(int32 RegionIdx) const
```

Возвращает результат индексирования Regions значением RegionIdx. Проверка допустимости индекса внутри оператора [] зависит от типа Regions.

Границы Ctags · строки 200–203

```
202 Возвращает Regions[RegionIdx]
```

<a id="sym-1297299"></a>

## FSkeletalMeshSamplingInfo::GetRegion

Source/Runtime/Engine/Classes/Engine/SkeletalMeshSampling.h, строка 205 · function

```
const FSkeletalMeshSamplingRegion * FSkeletalMeshSamplingInfo::GetRegion(FName RegionName) const
```

AST · строки 205–213

```
207 Объявляет — int32 RegionIndex = IndexOfRegion(RegionName);
208 Если (RegionIndex != INDEX_NONE)
210   Возвращает &GetRegion(RegionIndex)
212 Возвращает nullptr
```

<a id="sym-1297300"></a>

## FSkeletalMeshSamplingInfo::GetBuiltData

Source/Runtime/Engine/Classes/Engine/SkeletalMeshSampling.h, строка 215 · function

```
const FSkeletalMeshSamplingBuiltData & FSkeletalMeshSamplingInfo::GetBuiltData() const
```

Границы Ctags · строки 215–218

```
217 Возвращает BuiltData
```

<a id="sym-1297301"></a>

## FSkeletalMeshSamplingInfo::GetRegionBuiltData

Source/Runtime/Engine/Classes/Engine/SkeletalMeshSampling.h, строка 220 · function

```
const FSkeletalMeshSamplingRegionBuiltData & FSkeletalMeshSamplingInfo::GetRegionBuiltData(int32 RegionIndex) const
```

Возвращает результат индексирования BuiltData.RegionBuiltData значением RegionIndex. Проверка допустимости индекса внутри оператора [] зависит от типа BuiltData.RegionBuiltData.

Границы Ctags · строки 220–223

```
222 Возвращает BuiltData.RegionBuiltData[RegionIndex]
```

<a id="sym-1297302"></a>

## FSkeletalMeshSamplingInfo::GetRegionBuiltData

Source/Runtime/Engine/Classes/Engine/SkeletalMeshSampling.h, строка 225 · function

```
const FSkeletalMeshSamplingRegionBuiltData * FSkeletalMeshSamplingInfo::GetRegionBuiltData(FName RegionName) const
```

AST · строки 225–233

```
227 Объявляет — int32 RegionIndex = IndexOfRegion(RegionName);
228 Если (RegionIndex != INDEX_NONE)
230   Возвращает &GetRegionBuiltData(RegionIndex)
232 Возвращает nullptr
```

<a id="sym-1297303"></a>

## USkeletalMeshSimplificationSettings::GetContainerName

Source/Runtime/Engine/Classes/Engine/SkeletalMeshSimplificationSettings.h, строка 19 · prototype

```
FName USkeletalMeshSimplificationSettings::GetContainerName() const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351361)

<a id="sym-1297304"></a>

## USkeletalMeshSimplificationSettings::GetCategoryName

Source/Runtime/Engine/Classes/Engine/SkeletalMeshSimplificationSettings.h, строка 20 · prototype

```
FName USkeletalMeshSimplificationSettings::GetCategoryName() const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351362)

<a id="sym-1297305"></a>

## USkeletalMeshSimplificationSettings::SetSkeletalMeshReductionModuleName

Source/Runtime/Engine/Classes/Engine/SkeletalMeshSimplificationSettings.h, строка 22 · prototype

```
void USkeletalMeshSimplificationSettings::SetSkeletalMeshReductionModuleName(FName InSkeletalMeshReductionModuleName)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351363)

<a id="sym-1297306"></a>

## USkeletalMeshSimplificationSettings::PostInitProperties

Source/Runtime/Engine/Classes/Engine/SkeletalMeshSimplificationSettings.h, строка 29 · prototype

```
void USkeletalMeshSimplificationSettings::PostInitProperties()
```

[Разбор связанной реализации](symbols-1352.md#sym-1351364)

<a id="sym-1297307"></a>

## USkeletalMeshSimplificationSettings::PostEditChangeProperty

Source/Runtime/Engine/Classes/Engine/SkeletalMeshSimplificationSettings.h, строка 31 · prototype

```
void USkeletalMeshSimplificationSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351365)

<a id="sym-1297308"></a>

## USkeletalMeshSocket::SetSocketParent

Source/Runtime/Engine/Classes/Engine/SkeletalMeshSocket.h, строка 47 · prototype

```
void USkeletalMeshSocket::SetSocketParent(USkeletalMesh * InSkeletalMesh,FName InBoneName)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350891)

Комментарий исходника

```
Change the sockets parent to a new bone. The skeleton is used to validate that the bone exists
```

<a id="sym-1297309"></a>

## USkeletalMeshSocket::GetSocketLocation

Source/Runtime/Engine/Classes/Engine/SkeletalMeshSocket.h, строка 51 · prototype

```
FVector USkeletalMeshSocket::GetSocketLocation(const class USkeletalMeshComponent * SkelComp) const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350892)

<a id="sym-1297310"></a>

## USkeletalMeshSocket::InitializeSocketFromLocation

Source/Runtime/Engine/Classes/Engine/SkeletalMeshSocket.h, строка 55 · prototype

```
void USkeletalMeshSocket::InitializeSocketFromLocation(const class USkeletalMeshComponent * SkelComp,FVector WorldLocation,FVector WorldNormal)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350890)

Комментарий исходника

```
Sets BoneName, RelativeLocation and RelativeRotation based on closest bone to WorldLocation and WorldNormal
```

<a id="sym-1297311"></a>

## USkeletalMeshSocket::GetSocketMatrix

Source/Runtime/Engine/Classes/Engine/SkeletalMeshSocket.h, строка 58 · prototype

```
bool USkeletalMeshSocket::GetSocketMatrix(FMatrix & OutMatrix,const class USkeletalMeshComponent * SkelComp) const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350893)

Комментарий исходника

```
Utility that returns the current matrix for this socket. Returns false if socket was not valid (bone not found etc)
```

<a id="sym-1297312"></a>

## USkeletalMeshSocket::GetSocketLocalTransform

Source/Runtime/Engine/Classes/Engine/SkeletalMeshSocket.h, строка 62 · prototype

```
FTransform USkeletalMeshSocket::GetSocketLocalTransform() const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350894)

Комментарий исходника

```
returns FTransform of Socket local transform
```

<a id="sym-1297313"></a>

## USkeletalMeshSocket::SetSocketLocalTransform

Source/Runtime/Engine/Classes/Engine/SkeletalMeshSocket.h, строка 67 · prototype

```
void USkeletalMeshSocket::SetSocketLocalTransform(FTransform InTransform)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350895)

Комментарий исходника

```
Sets the relative transform parameters of the socket to the given local FTransform
```

<a id="sym-1297314"></a>

## USkeletalMeshSocket::GetSocketTransform

Source/Runtime/Engine/Classes/Engine/SkeletalMeshSocket.h, строка 71 · prototype

```
FTransform USkeletalMeshSocket::GetSocketTransform(const class USkeletalMeshComponent * SkelComp) const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350896)

Комментарий исходника

```
Utility that returns the current transform for this socket.
```

<a id="sym-1297315"></a>

## USkeletalMeshSocket::GetSocketMatrixWithOffset

Source/Runtime/Engine/Classes/Engine/SkeletalMeshSocket.h, строка 83 · prototype

```
bool USkeletalMeshSocket::GetSocketMatrixWithOffset(FMatrix & OutMatrix,class USkeletalMeshComponent * SkelComp,const FVector & InOffset,const FRotator & InRotation) const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350897)

Комментарий исходника

```
Utility that returns the current matrix for this socket with an offset. Returns false if socket was not valid (bone not found etc) 

@param	OutMatrix		The resulting socket matrix
@param	SkelComp		The skeletal mesh component that the socket comes from
@param	InOffset		The additional offset to apply to the socket location
@param	InRotation		The additional rotation to apply to the socket rotation

@return	bool			true if successful, false if not
```

<a id="sym-1297316"></a>

## USkeletalMeshSocket::GetSocketPositionWithOffset

Source/Runtime/Engine/Classes/Engine/SkeletalMeshSocket.h, строка 95 · prototype

```
bool USkeletalMeshSocket::GetSocketPositionWithOffset(FVector & OutPosition,class USkeletalMeshComponent * SkelComp,const FVector & InOffset,const FRotator & InRotation) const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350898)

Комментарий исходника

```
Utility that returns the current position of this socket with an offset. Returns false if socket was not valid (bone not found etc)

@param	OutPosition		The resulting position
@param	SkelComp		The skeletal mesh component that the socket comes from
@param	InOffset		The additional offset to apply to the socket location
@param	InRotation		The additional rotation to apply to the socket rotation

@return	bool			true if successful, false if not
```

<a id="sym-1297317"></a>

## USkeletalMeshSocket::AttachActor

Source/Runtime/Engine/Classes/Engine/SkeletalMeshSocket.h, строка 105 · prototype

```
bool USkeletalMeshSocket::AttachActor(class AActor * Actor,class USkeletalMeshComponent * SkelComp) const
```

[Разбор связанной реализации](symbols-1351.md#sym-1350899)

Комментарий исходника

```
Utility to associate an actor with a socket

@param	Actor			The actor to attach to the socket
@param	SkelComp		The skeletal mesh component associated with this socket.

@return	bool			true if successful, false if not
```

<a id="sym-1297318"></a>

## USkeletalMeshSocket::Serialize

Source/Runtime/Engine/Classes/Engine/SkeletalMeshSocket.h, строка 107 · prototype

```
void USkeletalMeshSocket::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350902)

<a id="sym-1297319"></a>

## USkeletalMeshSocket::DECLARE_EVENT_TwoParams

Source/Runtime/Engine/Classes/Engine/SkeletalMeshSocket.h, строка 111 · prototype

```
USkeletalMeshSocket::DECLARE_EVENT_TwoParams(USkeletalMeshSocket,FSocketChangedEvent,const class USkeletalMeshSocket *,const class FProperty *)
```

Явное объявление · строки 111–111

```
Объявляет событие. Аргументы объявления — (USkeletalMeshSocket,FSocketChangedEvent,const class USkeletalMeshSocket *,const class FProperty *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-1297320"></a>

## USkeletalMeshSocket::OnPropertyChanged

Source/Runtime/Engine/Classes/Engine/SkeletalMeshSocket.h, строка 112 · function

```
FSocketChangedEvent & USkeletalMeshSocket::OnPropertyChanged()
```

Границы Ctags · строки 112–112

```
112 Возвращает ChangedEvent
```

<a id="sym-1297321"></a>

## USkeletalMeshSocket::PostEditChangeProperty

Source/Runtime/Engine/Classes/Engine/SkeletalMeshSocket.h, строка 115 · prototype

```
void USkeletalMeshSocket::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350900)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1297322"></a>

## USkeletalMeshSocket::CopyFrom

Source/Runtime/Engine/Classes/Engine/SkeletalMeshSocket.h, строка 119 · prototype

```
void USkeletalMeshSocket::CopyFrom(const class USkeletalMeshSocket * OtherSocket)
```

[Разбор связанной реализации](symbols-1351.md#sym-1350901)

Комментарий исходника

```
Utility function to copy socket
```

<a id="sym-1297323"></a>

## USkeletalMeshDescriptionBulkData::USkeletalMeshDescriptionBulkData

Source/Runtime/Engine/Classes/Engine/SkeletalMeshSourceModel.h, строка 21 · prototype

```
USkeletalMeshDescriptionBulkData::USkeletalMeshDescriptionBulkData()
```

[Разбор связанной реализации](symbols-1352.md#sym-1351366)

<a id="sym-1297324"></a>

## USkeletalMeshDescriptionBulkData::Initialize

Source/Runtime/Engine/Classes/Engine/SkeletalMeshSourceModel.h, строка 23 · prototype

```
void USkeletalMeshDescriptionBulkData::Initialize()
```

[Разбор связанной реализации](symbols-1352.md#sym-1351367)

<a id="sym-1297325"></a>

## FSkeletalMeshSourceModel::FSkeletalMeshSourceModel

Source/Runtime/Engine/Classes/Engine/SkeletalMeshSourceModel.h, строка 35 · prototype

```
FSkeletalMeshSourceModel::FSkeletalMeshSourceModel()
```

[Разбор связанной реализации](symbols-1352.md#sym-1351368)

<a id="sym-1297326"></a>

## FSkeletalMeshSourceModel::FSkeletalMeshSourceModel

Source/Runtime/Engine/Classes/Engine/SkeletalMeshSourceModel.h, строка 38 · prototype

```
FSkeletalMeshSourceModel::FSkeletalMeshSourceModel(const FSkeletalMeshSourceModel &)
```

Явное объявление · строки 38–38

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1297327"></a>

## FSkeletalMeshSourceModel::operator =

Source/Runtime/Engine/Classes/Engine/SkeletalMeshSourceModel.h, строка 39 · prototype

```
FSkeletalMeshSourceModel & FSkeletalMeshSourceModel::operator =(const FSkeletalMeshSourceModel &)
```

Явное объявление · строки 39–39

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1297328"></a>

## FSkeletalMeshSourceModel::FSkeletalMeshSourceModel

Source/Runtime/Engine/Classes/Engine/SkeletalMeshSourceModel.h, строка 42 · prototype

```
FSkeletalMeshSourceModel::FSkeletalMeshSourceModel(FSkeletalMeshSourceModel &&)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351369)

Комментарий исходника

```
Moving is permitted.
```

<a id="sym-1297329"></a>

## FSkeletalMeshSourceModel::operator =

Source/Runtime/Engine/Classes/Engine/SkeletalMeshSourceModel.h, строка 43 · prototype

```
FSkeletalMeshSourceModel & FSkeletalMeshSourceModel::operator =(FSkeletalMeshSourceModel &&)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351370)

<a id="sym-1297330"></a>

## FSkeletalMeshSourceModel::Initialize

Source/Runtime/Engine/Classes/Engine/SkeletalMeshSourceModel.h, строка 46 · prototype

```
void FSkeletalMeshSourceModel::Initialize(USkeletalMesh * InOwner)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351371)

Комментарий исходника

```
Initialize all sub-objects and other owned data that depends on knowing the skeletal mesh owner
```

<a id="sym-1297331"></a>

## FSkeletalMeshSourceModel::IsInitialized

Source/Runtime/Engine/Classes/Engine/SkeletalMeshSourceModel.h, строка 53 · prototype

```
bool FSkeletalMeshSourceModel::IsInitialized() const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351375)

Комментарий исходника

```
Returns \c true if this source model's bulk data sub-object has been created. Every accessor below requires it.
A source model can come back from a load without one, in which case Initialize must be called on it before it is used for anything.
```

<a id="sym-1297332"></a>

## FSkeletalMeshSourceModel::HasMeshDescription

Source/Runtime/Engine/Classes/Engine/SkeletalMeshSourceModel.h, строка 61 · prototype

```
bool FSkeletalMeshSourceModel::HasMeshDescription() const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351376)

Комментарий исходника

```
Returns \c true if there is mesh description data available on this bulk data object.
This says nothing about the validity of the actual mesh description data, only that it exists.
It's can be used as a quick way to verify without unpacking the bulk data into an accessible 
mesh description object.
```

<a id="sym-1297333"></a>

## FSkeletalMeshSourceModel::CreateMeshDescription

Source/Runtime/Engine/Classes/Engine/SkeletalMeshSourceModel.h, строка 68 · prototype

```
FMeshDescription * FSkeletalMeshSourceModel::CreateMeshDescription()
```

[Разбор связанной реализации](symbols-1352.md#sym-1351377)

Комментарий исходника

```
Create a new mesh description object on this container, obliterating whatever mesh might have
been there before. Does not invalidate the bulk data unless CommitMeshDescription is called.
Use this if wanting to start afresh.
```

<a id="sym-1297334"></a>

## FSkeletalMeshSourceModel::GetMeshDescription

Source/Runtime/Engine/Classes/Engine/SkeletalMeshSourceModel.h, строка 74 · prototype

```
FMeshDescription * FSkeletalMeshSourceModel::GetMeshDescription() const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351378)

Комментарий исходника

```
Gets the cached mesh description, if there was one, otherwise tries to load it from the bulk data.
If there is no bulk data, returns nullptr.
```

<a id="sym-1297335"></a>

## FSkeletalMeshSourceModel::CommitMeshDescription

Source/Runtime/Engine/Classes/Engine/SkeletalMeshSourceModel.h, строка 84 · prototype

```
void FSkeletalMeshSourceModel::CommitMeshDescription(bool bInUseHashAsGuid)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351379)

Комментарий исходника

```
Commits the currently cached mesh description (as retrieved via GetMeshDescription or TryGetMeshDescription)
into bulk storage so that it will be persisted.
\param bInUseHashAsGuid If set to \c true, then the DDC hash will be computed from the contents of the
  mesh itself, ensuring that if the same mesh is committed again, the DDC will not be updated. If set
  to \c false, then a new, random GUID is generated each time, causing the DDC to be updated regardless
  of whether the mesh changed or not.
```

<a id="sym-1297336"></a>

## FSkeletalMeshSourceModel::CloneMeshDescription

Source/Runtime/Engine/Classes/Engine/SkeletalMeshSourceModel.h, строка 89 · prototype

```
bool FSkeletalMeshSourceModel::CloneMeshDescription(FMeshDescription & OutMeshDescription) const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351380)

Комментарий исходника

```
Clones the current mesh description into the output object. Clones it from bulk storage if needed.
```

<a id="sym-1297337"></a>

## FSkeletalMeshSourceModel::ClearMeshDescription

Source/Runtime/Engine/Classes/Engine/SkeletalMeshSourceModel.h, строка 95 · prototype

```
void FSkeletalMeshSourceModel::ClearMeshDescription()
```

[Разбор связанной реализации](symbols-1352.md#sym-1351381)

Комментарий исходника

```
Clears the currently stored mesh description objects, leaving the bulk data as-is. 
Call this to free up some memory.
```

<a id="sym-1297338"></a>

## FSkeletalMeshSourceModel::ClearAllMeshData

Source/Runtime/Engine/Classes/Engine/SkeletalMeshSourceModel.h, строка 101 · prototype

```
void FSkeletalMeshSourceModel::ClearAllMeshData()
```

[Разбор связанной реализации](symbols-1352.md#sym-1351382)

Комментарий исходника

```
Call this to clear all geometry from this source data. Useful if falling back to using auto-generated
geometry for this LOD.
```

<a id="sym-1297339"></a>

## FSkeletalMeshSourceModel::GetMeshDescriptionBulkData

Source/Runtime/Engine/Classes/Engine/SkeletalMeshSourceModel.h, строка 106 · prototype

```
const FMeshDescriptionBulkData * FSkeletalMeshSourceModel::GetMeshDescriptionBulkData() const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351383)

Комментарий исходника

```
Return a read-only version of the bulk data.
```

<a id="sym-1297340"></a>

## FSkeletalMeshSourceModel::GetTriangleCountFast

Source/Runtime/Engine/Classes/Engine/SkeletalMeshSourceModel.h, строка 112 · function

```
int32 FSkeletalMeshSourceModel::GetTriangleCountFast() const
```

AST · строки 112–115

```
114 Возвращает TriangleCount
```

<a id="sym-1297341"></a>

## FSkeletalMeshSourceModel::GetVertexCountFast

Source/Runtime/Engine/Classes/Engine/SkeletalMeshSourceModel.h, строка 120 · function

```
int32 FSkeletalMeshSourceModel::GetVertexCountFast() const
```

AST · строки 120–123

```
122 Возвращает VertexCount
```

<a id="sym-1297342"></a>

## FSkeletalMeshSourceModel::GetBoundsFast

Source/Runtime/Engine/Classes/Engine/SkeletalMeshSourceModel.h, строка 129 · function

```
const FBoxSphereBounds & FSkeletalMeshSourceModel::GetBoundsFast() const
```

Границы Ctags · строки 129–132

```
131 Возвращает Bounds
```

<a id="sym-1297343"></a>

## FSkeletalMeshSourceModel::GetSkinWeightProfileNames

Source/Runtime/Engine/Classes/Engine/SkeletalMeshSourceModel.h, строка 137 · prototype

```
TConstArrayView<FName> FSkeletalMeshSourceModel::GetSkinWeightProfileNames() const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351372)

Комментарий исходника

```
Returns the list of names of alternate skin weight profiles stored on the mesh, if any.
```

<a id="sym-1297344"></a>

## FSkeletalMeshSourceModel::GetMorphTargetNames

Source/Runtime/Engine/Classes/Engine/SkeletalMeshSourceModel.h, строка 142 · prototype

```
TConstArrayView<FName> FSkeletalMeshSourceModel::GetMorphTargetNames() const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351373)

Комментарий исходника

```
Returns the list names of morph targets stored on the mesh, if any.
```

<a id="sym-1297345"></a>

## FSkeletalMeshSourceModel::GetVertexColorGuid

Source/Runtime/Engine/Classes/Engine/SkeletalMeshSourceModel.h, строка 147 · prototype

```
TOptional<FGuid> FSkeletalMeshSourceModel::GetVertexColorGuid() const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351374)

Комментарий исходника

```
Get the vertex color GUID as an optional value. If the mesh has no vertex colors defined, then
 an empty optional is returned.
```

<a id="sym-1297346"></a>

## FSkeletalMeshSourceModel::GetOwner

Source/Runtime/Engine/Classes/Engine/SkeletalMeshSourceModel.h, строка 151 · prototype

```
USkeletalMesh * FSkeletalMeshSourceModel::GetOwner() const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351384)

<a id="sym-1297347"></a>

## FSkeletalMeshSourceModel::EnsureRawMeshBulkDataIsConvertedToNew

Source/Runtime/Engine/Classes/Engine/SkeletalMeshSourceModel.h, строка 157 · prototype

```
void FSkeletalMeshSourceModel::EnsureRawMeshBulkDataIsConvertedToNew()
```

[Разбор связанной реализации](symbols-1352.md#sym-1351385)

Комментарий исходника

```
Ensures that any old raw mesh bulk data has been converted to new data. Used prior to saving out an
asset, since the old bulk data will not be saved out again and would otherwise be lost.
```

<a id="sym-1297348"></a>

## FSkeletalMeshSourceModel::LoadMeshDescriptionFromBulkData

Source/Runtime/Engine/Classes/Engine/SkeletalMeshSourceModel.h, строка 164 · prototype

```
bool FSkeletalMeshSourceModel::LoadMeshDescriptionFromBulkData(FMeshDescription & OutMeshDescription) const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351386)

Комментарий исходника

```
Tries to load an accessible mesh description from the bulk data. If the old bulk data exists and
the new mesh description bulk data doesn't, a conversion will be performed and the converted
old bulk data stored as new. Completely bypasses any cached mesh description object.
```

<a id="sym-1297349"></a>

## FSkeletalMeshSourceModel::UpgradeMorphTargets

Source/Runtime/Engine/Classes/Engine/SkeletalMeshSourceModel.h, строка 170 · prototype

```
void FSkeletalMeshSourceModel::UpgradeMorphTargets(FMeshDescription & InOutMeshDescription)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351387)

Комментарий исходника

```
If necessary, convert morph targets from the old FVector3f[2] storage to the split representation
where we store position per vertex, and normal per vertex instance
```

<a id="sym-1297350"></a>

## FSkeletalMeshSourceModel::ConvertRawMeshToMeshDescriptionBulkData

Source/Runtime/Engine/Classes/Engine/SkeletalMeshSourceModel.h, строка 177 · prototype

```
void FSkeletalMeshSourceModel::ConvertRawMeshToMeshDescriptionBulkData()
```

[Разбор связанной реализации](symbols-1352.md#sym-1351388)

Комментарий исходника

```
Convert already stored old raw import format to mesh description and commit to bulk data.
The new bulk data will default to using the mesh hash as the GUID, so that any future
commits on an unchanged mesh will not cause a DDC invalidation.
```

<a id="sym-1297351"></a>

## FSkeletalMeshSourceModel::UpdateCachedMeshStatistics

Source/Runtime/Engine/Classes/Engine/SkeletalMeshSourceModel.h, строка 184 · prototype

```
void FSkeletalMeshSourceModel::UpdateCachedMeshStatistics(const FMeshDescription * InMeshDescription)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351389)

Комментарий исходника

```
Update the cached triangle/vertex count and bounds values from the given mesh.
\param InMeshDescription The mesh description to update from. If \c nullptr then
  the statistics are reset to zero, for the counts, and an empty bounds.
```

<a id="sym-1297352"></a>

## FSkeletalMeshSourceModel::UpdateCachedMeshStatisticsFromBulkIfNeeded

Source/Runtime/Engine/Classes/Engine/SkeletalMeshSourceModel.h, строка 190 · prototype

```
void FSkeletalMeshSourceModel::UpdateCachedMeshStatisticsFromBulkIfNeeded()
```

[Разбор связанной реализации](symbols-1352.md#sym-1351391)

Комментарий исходника

```
Update the cached mesh statistics from either resident mesh, or by loading
 and then unloading the bulkd data, to conserve memory.
```

<a id="sym-1297353"></a>

## FSkeletalMeshSourceModel::UpdateBonesDataIfNeeded

Source/Runtime/Engine/Classes/Engine/SkeletalMeshSourceModel.h, строка 195 · prototype

```
void FSkeletalMeshSourceModel::UpdateBonesDataIfNeeded(FMeshDescription & InOutMeshDescription) const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351392)

Комментарий исходника

```
Update the MeshDescription bones data if needed so that it matches the skeletal mesh ref skeleton.
```

<a id="sym-1297354"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Engine/Classes/Engine/SkinnedAsset.h, строка 43 · prototype

```
ENUM_CLASS_FLAGS(ESkinnedAssetAsyncPropertyLockType)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1297355"></a>

## USkinnedAsset::USkinnedAsset

Source/Runtime/Engine/Classes/Engine/SkinnedAsset.h, строка 51 · prototype

```
USkinnedAsset::USkinnedAsset(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351911)

<a id="sym-1297356"></a>

## USkinnedAsset::~USkinnedAsset

Source/Runtime/Engine/Classes/Engine/SkinnedAsset.h, строка 52 · prototype

```
USkinnedAsset::~USkinnedAsset()
```

[Разбор связанной реализации](symbols-1352.md#sym-1351912)

<a id="sym-1297357"></a>

## USkinnedAsset::GetRefSkeleton

Source/Runtime/Engine/Classes/Engine/SkinnedAsset.h, строка 55 · prototype

```
struct:FReferenceSkeleton & USkinnedAsset::GetRefSkeleton()
```

Явное объявление · строки 55–55

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1297358"></a>

## USkinnedAsset::GetRefSkeleton

Source/Runtime/Engine/Classes/Engine/SkinnedAsset.h, строка 57 · prototype

```
const struct FReferenceSkeleton & USkinnedAsset::GetRefSkeleton() const
```

Явное объявление · строки 57–57

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1297359"></a>

## USkinnedAsset::GetLODInfo

Source/Runtime/Engine/Classes/Engine/SkinnedAsset.h, строка 61 · prototype

```
FSkeletalMeshLODInfo * USkinnedAsset::GetLODInfo(int32 Index)
```

Явное объявление · строки 61–61

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1297360"></a>

## USkinnedAsset::GetLODInfo

Source/Runtime/Engine/Classes/Engine/SkinnedAsset.h, строка 63 · prototype

```
const FSkeletalMeshLODInfo * USkinnedAsset::GetLODInfo(int32 Index) const
```

Явное объявление · строки 63–63

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1297361"></a>

## USkinnedAsset::IsValidMaterialIndex

Source/Runtime/Engine/Classes/Engine/SkinnedAsset.h, строка 67 · prototype

```
bool USkinnedAsset::IsValidMaterialIndex(int32 Index) const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351913)

Комментарий исходника

```
Return if the material index is valid.
```

<a id="sym-1297362"></a>

## USkinnedAsset::GetNumMaterials

Source/Runtime/Engine/Classes/Engine/SkinnedAsset.h, строка 70 · prototype

```
int32 USkinnedAsset::GetNumMaterials() const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351914)

Комментарий исходника

```
Return the number of materials of this mesh.
```

<a id="sym-1297363"></a>

## USkinnedAsset::GetShadowPhysicsAsset

Source/Runtime/Engine/Classes/Engine/SkinnedAsset.h, строка 73 · prototype

```
UPhysicsAsset * USkinnedAsset::GetShadowPhysicsAsset() const
```

Явное объявление · строки 73–73

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1297364"></a>

## USkinnedAsset::GetComposedRefPoseMatrix

Source/Runtime/Engine/Classes/Engine/SkinnedAsset.h, строка 77 · prototype

```
FMatrix USkinnedAsset::GetComposedRefPoseMatrix(FName InBoneName) const
```

Явное объявление · строки 77–77

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1297365"></a>

## USkinnedAsset::GetComposedRefPoseMatrix

Source/Runtime/Engine/Classes/Engine/SkinnedAsset.h, строка 81 · prototype

```
FMatrix USkinnedAsset::GetComposedRefPoseMatrix(int32 InBoneIndex) const
```

Явное объявление · строки 81–81

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1297366"></a>

## USkinnedAsset::GetUVChannelData

Source/Runtime/Engine/Classes/Engine/SkinnedAsset.h, строка 91 · prototype

```
const FMeshUVChannelInfo * USkinnedAsset::GetUVChannelData(int32 MaterialIndex) const
```

Явное объявление · строки 91–91

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1297367"></a>

## USkinnedAsset::GetSupportRayTracing

Source/Runtime/Engine/Classes/Engine/SkinnedAsset.h, строка 95 · prototype

```
bool USkinnedAsset::GetSupportRayTracing() const
```

Явное объявление · строки 95–95

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1297368"></a>

## USkinnedAsset::GetRayTracingMinLOD

Source/Runtime/Engine/Classes/Engine/SkinnedAsset.h, строка 99 · prototype

```
int32 USkinnedAsset::GetRayTracingMinLOD() const
```

Явное объявление · строки 99–99

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1297369"></a>

## USkinnedAsset::GetRefBasesInvMatrix

Source/Runtime/Engine/Classes/Engine/SkinnedAsset.h, строка 103 · prototype

```
TArray<FMatrix44f> & USkinnedAsset::GetRefBasesInvMatrix()
```

Явное объявление · строки 103–103

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1297370"></a>

## USkinnedAsset::GetRefBasesInvMatrix

Source/Runtime/Engine/Classes/Engine/SkinnedAsset.h, строка 105 · prototype

```
const TArray<FMatrix44f> & USkinnedAsset::GetRefBasesInvMatrix() const
```

Явное объявление · строки 105–105

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1297371"></a>

## USkinnedAsset::GetLODInfoArray

Source/Runtime/Engine/Classes/Engine/SkinnedAsset.h, строка 110 · prototype

```
TArray<FSkeletalMeshLODInfo> & USkinnedAsset::GetLODInfoArray()
```

Явное объявление · строки 110–110

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1297372"></a>

## USkinnedAsset::GetLODInfoArray

Source/Runtime/Engine/Classes/Engine/SkinnedAsset.h, строка 113 · prototype

```
const TArray<FSkeletalMeshLODInfo> & USkinnedAsset::GetLODInfoArray() const
```

Явное объявление · строки 113–113

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1297373"></a>

## USkinnedAsset::GetResourceForRendering

Source/Runtime/Engine/Classes/Engine/SkinnedAsset.h, строка 117 · prototype

```
class:FSkeletalMeshRenderData * USkinnedAsset::GetResourceForRendering() const
```

Явное объявление · строки 117–117

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1297374"></a>

## USkinnedAsset::GetDefaultMinLod

Source/Runtime/Engine/Classes/Engine/SkinnedAsset.h, строка 120 · prototype

```
int32 USkinnedAsset::GetDefaultMinLod() const
```

Явное объявление · строки 120–120

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1297375"></a>

## USkinnedAsset::GetMinLod

Source/Runtime/Engine/Classes/Engine/SkinnedAsset.h, строка 123 · prototype

```
const FPerPlatformInt & USkinnedAsset::GetMinLod() const
```

Явное объявление · строки 123–123

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1297376"></a>

## USkinnedAsset::IsMinLodQualityLevelEnable

Source/Runtime/Engine/Classes/Engine/SkinnedAsset.h, строка 127 · function

```
bool USkinnedAsset::IsMinLodQualityLevelEnable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 127–127

```
127 Возвращает false
```

<a id="sym-1297377"></a>

## USkinnedAsset::GetPhysicsAsset

Source/Runtime/Engine/Classes/Engine/SkinnedAsset.h, строка 129 · prototype

```
UPhysicsAsset * USkinnedAsset::GetPhysicsAsset() const
```

Явное объявление · строки 129–129

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1297378"></a>

## USkinnedAsset::GetMaterials

Source/Runtime/Engine/Classes/Engine/SkinnedAsset.h, строка 132 · prototype

```
TArray<FSkeletalMaterial> & USkinnedAsset::GetMaterials()
```

Явное объявление · строки 132–132

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1297379"></a>

## USkinnedAsset::GetMaterials

Source/Runtime/Engine/Classes/Engine/SkinnedAsset.h, строка 134 · prototype

```
const TArray<FSkeletalMaterial> & USkinnedAsset::GetMaterials() const
```

Явное объявление · строки 134–134

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1297380"></a>

## USkinnedAsset::GetLODNum

Source/Runtime/Engine/Classes/Engine/SkinnedAsset.h, строка 137 · prototype

```
int32 USkinnedAsset::GetLODNum() const
```

Явное объявление · строки 137–137

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1297381"></a>

## USkinnedAsset::IsMaterialUsed

Source/Runtime/Engine/Classes/Engine/SkinnedAsset.h, строка 140 · prototype

```
bool USkinnedAsset::IsMaterialUsed(int32 MaterialIndex) const
```

Явное объявление · строки 140–140

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1297382"></a>

## USkinnedAsset::GetBounds

Source/Runtime/Engine/Classes/Engine/SkinnedAsset.h, строка 143 · prototype

```
FBoxSphereBounds USkinnedAsset::GetBounds() const
```

Явное объявление · строки 143–143

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1297383"></a>

## USkinnedAsset::GetActiveSocketList

Source/Runtime/Engine/Classes/Engine/SkinnedAsset.h, строка 150 · prototype

```
TArray<class USkeletalMeshSocket * > USkinnedAsset::GetActiveSocketList() const
```

Явное объявление · строки 150–150

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1297384"></a>

## USkinnedAsset::FindSocket

Source/Runtime/Engine/Classes/Engine/SkinnedAsset.h, строка 158 · prototype

```
USkeletalMeshSocket * USkinnedAsset::FindSocket(FName InSocketName) const
```

Явное объявление · строки 158–158

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1297385"></a>

## USkinnedAsset::FindSocketInfo

Source/Runtime/Engine/Classes/Engine/SkinnedAsset.h, строка 168 · prototype

```
USkeletalMeshSocket * USkinnedAsset::FindSocketInfo(FName InSocketName,FTransform & OutTransform,int32 & OutBoneIndex,int32 & OutIndex) const
```

Явное объявление · строки 168–168

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1297386"></a>

## USkinnedAsset::GetSkeleton

Source/Runtime/Engine/Classes/Engine/SkinnedAsset.h, строка 171 · prototype

```
USkeleton * USkinnedAsset::GetSkeleton()
```

Явное объявление · строки 171–171

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1297387"></a>

## USkinnedAsset::GetSkeleton

Source/Runtime/Engine/Classes/Engine/SkinnedAsset.h, строка 173 · prototype

```
const USkeleton * USkinnedAsset::GetSkeleton() const
```

Явное объявление · строки 173–173

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1297388"></a>

## USkinnedAsset::SetSkeleton

Source/Runtime/Engine/Classes/Engine/SkinnedAsset.h, строка 175 · prototype

```
void USkinnedAsset::SetSkeleton(USkeleton * InSkeleton)
```

Явное объявление · строки 175–175

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1297389"></a>

## USkinnedAsset::GetDefaultMeshDeformer

Source/Runtime/Engine/Classes/Engine/SkinnedAsset.h, строка 178 · prototype

```
UMeshDeformer * USkinnedAsset::GetDefaultMeshDeformer() const
```

Явное объявление · строки 178–178

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1297390"></a>

## USkinnedAsset::GetTargetMeshDeformers

Source/Runtime/Engine/Classes/Engine/SkinnedAsset.h, строка 181 · prototype

```
UMeshDeformerCollection * USkinnedAsset::GetTargetMeshDeformers() const
```

Явное объявление · строки 181–181

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1297391"></a>

## USkinnedAsset::HasHalfEdgeBuffer

Source/Runtime/Engine/Classes/Engine/SkinnedAsset.h, строка 184 · prototype

```
bool USkinnedAsset::HasHalfEdgeBuffer(int32 LODIndex) const
```

Явное объявление · строки 184–184

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1297392"></a>

## USkinnedAsset::GetOverlayMaterial

Source/Runtime/Engine/Classes/Engine/SkinnedAsset.h, строка 187 · prototype

```
class:UMaterialInterface * USkinnedAsset::GetOverlayMaterial() const
```

Явное объявление · строки 187–187

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1297393"></a>

## USkinnedAsset::GetOverlayMaterialMaxDrawDistance

Source/Runtime/Engine/Classes/Engine/SkinnedAsset.h, строка 189 · prototype

```
float USkinnedAsset::GetOverlayMaterialMaxDrawDistance() const
```

Явное объявление · строки 189–189

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1297394"></a>

## USkinnedAsset::IsValidLODIndex

Source/Runtime/Engine/Classes/Engine/SkinnedAsset.h, строка 193 · prototype

```
bool USkinnedAsset::IsValidLODIndex(int32 Index) const
```

Явное объявление · строки 193–193

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1297395"></a>

## USkinnedAsset::GetMinLodIdx

Source/Runtime/Engine/Classes/Engine/SkinnedAsset.h, строка 196 · prototype

```
int32 USkinnedAsset::GetMinLodIdx(bool bForceLowestLODIdx=false) const
```

Явное объявление · строки 196–196

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1297396"></a>

## USkinnedAsset::GetMorphTargets

Source/Runtime/Engine/Classes/Engine/SkinnedAsset.h, строка 200 · function

```
TArray<TObjectPtr<UMorphTarget>> & USkinnedAsset::GetMorphTargets()
```

Границы Ctags · строки 200–201

```
201 Объявляет — static TArray<TObjectPtr<UMorphTarget>> Dummy;
201 Возвращает Dummy
```

<a id="sym-1297397"></a>

## USkinnedAsset::GetMorphTargets

Source/Runtime/Engine/Classes/Engine/SkinnedAsset.h, строка 202 · function

```
const TArray<TObjectPtr<UMorphTarget>> & USkinnedAsset::GetMorphTargets() const
```

Границы Ctags · строки 202–203

```
203 Объявляет — static const TArray<TObjectPtr<UMorphTarget>> Dummy;
203 Возвращает Dummy
```

<a id="sym-1297398"></a>

## USkinnedAsset::FindMorphTarget

Source/Runtime/Engine/Classes/Engine/SkinnedAsset.h, строка 206 · function

```
UMorphTarget * USkinnedAsset::FindMorphTarget(FName MorphTargetName) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 206–207

```
207 Возвращает nullptr
```

<a id="sym-1297399"></a>

## USkinnedAsset::NeedCPUData

Source/Runtime/Engine/Classes/Engine/SkinnedAsset.h, строка 210 · prototype

```
bool USkinnedAsset::NeedCPUData(int32 LODIndex) const
```

Явное объявление · строки 210–210

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1297400"></a>

## USkinnedAsset::GetHasVertexColors

Source/Runtime/Engine/Classes/Engine/SkinnedAsset.h, строка 214 · prototype

```
bool USkinnedAsset::GetHasVertexColors() const
```

Явное объявление · строки 214–214

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1297401"></a>

## USkinnedAsset::GetPlatformMinLODIdx

Source/Runtime/Engine/Classes/Engine/SkinnedAsset.h, строка 217 · prototype

```
int32 USkinnedAsset::GetPlatformMinLODIdx(const ITargetPlatform * TargetPlatform) const
```

Явное объявление · строки 217–217

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1297402"></a>

## USkinnedAsset::GetDisableBelowMinLodStripping

Source/Runtime/Engine/Classes/Engine/SkinnedAsset.h, строка 220 · prototype

```
const FPerPlatformBool & USkinnedAsset::GetDisableBelowMinLodStripping() const
```

Явное объявление · строки 220–220

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1297403"></a>

## USkinnedAsset::SetSkinWeightProfilesData

Source/Runtime/Engine/Classes/Engine/SkinnedAsset.h, строка 223 · function

```
void USkinnedAsset::SetSkinWeightProfilesData(int32 LODIndex,struct FSkinWeightProfilesData & SkinWeightProfilesData)
```

AST · строки 223–223

```
223 Пустое тело функции.
```

<a id="sym-1297404"></a>

## USkinnedAsset::GetSkinWeightProfilesData

Source/Runtime/Engine/Classes/Engine/SkinnedAsset.h, строка 224 · function

```
FSkinWeightProfilesData * USkinnedAsset::GetSkinWeightProfilesData(int32 LODIndex)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 224–224

```
224 Возвращает nullptr
```

<a id="sym-1297405"></a>

## USkinnedAsset::GetVertexBufferFlags

Source/Runtime/Engine/Classes/Engine/SkinnedAsset.h, строка 227 · prototype

```
ESkeletalMeshVertexFlags USkinnedAsset::GetVertexBufferFlags() const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351926)

Комментарий исходника

```
Computes flags for building vertex buffers.
```

<a id="sym-1297406"></a>

## USkinnedAsset::FillComponentSpaceTransforms

Source/Runtime/Engine/Classes/Engine/SkinnedAsset.h, строка 234 · prototype

```
void USkinnedAsset::FillComponentSpaceTransforms(const TArray<FTransform> & InBoneSpaceTransforms,const TArray<FBoneIndexType> & InFillComponentSpaceTransformsRequiredBones,TArray<FTransform> & OutComponentSpaceTransforms) const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351927)

Комментарий исходника

```
Take the BoneSpaceTransforms array (translation vector, rotation quaternion and scale vector) and update the array of component-space bone transformation matrices (ComponentSpaceTransforms).
It will work down hierarchy multiplying the component-space transform of the parent by the relative transform of the child.
This code also applies any per-bone rotators etc. as part of the composition process
```

<a id="sym-1297407"></a>

## USkinnedAsset::GetDetailedInfoInternal

Source/Runtime/Engine/Classes/Engine/SkinnedAsset.h, строка 243 · function

```
FString USkinnedAsset::GetDetailedInfoInternal() const
```

Возвращает результат GetPathName с аргументами nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 243–244

```
244 Возвращает GetPathName(nullptr)
```

<a id="sym-1297408"></a>

## USkinnedAsset::PostLoad

Source/Runtime/Engine/Classes/Engine/SkinnedAsset.h, строка 246 · prototype

```
void USkinnedAsset::PostLoad()
```

[Разбор связанной реализации](symbols-1352.md#sym-1351915)

<a id="sym-1297409"></a>

## USkinnedAsset::GetVertexFactoryTypesPerMaterialIndex

Source/Runtime/Engine/Classes/Engine/SkinnedAsset.h, строка 249 · prototype

```
void USkinnedAsset::GetVertexFactoryTypesPerMaterialIndex(FPSOPrecacheVertexFactoryDataPerMaterialIndexList & OutList,USkinnedMeshComponent * SkinnedMeshComponent,int32 MinLODIndex,bool bCPUSkin,ERHIFeatureLevel::Type FeatureLevel)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351916)

<a id="sym-1297410"></a>

## USkinnedAsset::GetLODPathName

Source/Runtime/Engine/Classes/Engine/SkinnedAsset.h, строка 252 · prototype

```
FString USkinnedAsset::GetLODPathName(const USkinnedAsset * Mesh,int32 LODIndex)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351931)

Комментарий исходника

```
Helper function for resource tracking, construct a string using the skinned asset's path name and LOD index .
```

<a id="sym-1297411"></a>

## USkinnedAsset::IsCompiling

Source/Runtime/Engine/Classes/Engine/SkinnedAsset.h, строка 256 · prototype

```
bool USkinnedAsset::IsCompiling() const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351918)

<a id="sym-1297412"></a>

## USkinnedAsset::IsCompiling

Source/Runtime/Engine/Classes/Engine/SkinnedAsset.h, строка 258 · function

```
bool USkinnedAsset::IsCompiling() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 258–258

```
258 Возвращает false
```

<a id="sym-1297413"></a>

## USkinnedAsset::BuildDerivedDataKey

Source/Runtime/Engine/Classes/Engine/SkinnedAsset.h, строка 263 · prototype

```
FString USkinnedAsset::BuildDerivedDataKey(const ITargetPlatform * TargetPlatform)
```

Явное объявление · строки 263–263

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1297414"></a>

## USkinnedAsset::IsInitialBuildDone

Source/Runtime/Engine/Classes/Engine/SkinnedAsset.h, строка 267 · prototype

```
bool USkinnedAsset::IsInitialBuildDone() const
```

Явное объявление · строки 267–267

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1297415"></a>

## USkinnedAsset::BuildLODModel

Source/Runtime/Engine/Classes/Engine/SkinnedAsset.h, строка 272 · function

```
void USkinnedAsset::BuildLODModel(const ITargetPlatform * TargetPlatform,int32 LODIndex)
```

AST · строки 272–272

```
272 Пустое тело функции.
```

<a id="sym-1297416"></a>

## USkinnedAsset::BuildLODModel

Source/Runtime/Engine/Classes/Engine/SkinnedAsset.h, строка 275 · function

```
void USkinnedAsset::BuildLODModel(FSkeletalMeshRenderData & RenderData,const ITargetPlatform * TargetPlatform,int32 LODIndex)
```

AST · строки 275–275

```
275 Пустое тело функции.
```

<a id="sym-1297417"></a>

## USkinnedAsset::GetEnableLODStreaming

Source/Runtime/Engine/Classes/Engine/SkinnedAsset.h, строка 278 · prototype

```
bool USkinnedAsset::GetEnableLODStreaming(const ITargetPlatform * TargetPlatform) const
```

Явное объявление · строки 278–278

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1297418"></a>

## USkinnedAsset::GetMaxNumStreamedLODs

Source/Runtime/Engine/Classes/Engine/SkinnedAsset.h, строка 282 · prototype

```
int32 USkinnedAsset::GetMaxNumStreamedLODs(const ITargetPlatform * TargetPlatform) const
```

Явное объявление · строки 282–282

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1297419"></a>

## USkinnedAsset::GetMaxNumOptionalLODs

Source/Runtime/Engine/Classes/Engine/SkinnedAsset.h, строка 285 · prototype

```
int32 USkinnedAsset::GetMaxNumOptionalLODs(const ITargetPlatform * TargetPlatform) const
```

Явное объявление · строки 285–285

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1297420"></a>

## USkinnedAsset::GetRequiredMemoryForCompile

Source/Runtime/Engine/Classes/Engine/SkinnedAsset.h, строка 288 · prototype

```
int64 USkinnedAsset::GetRequiredMemoryForCompile() const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351919)

<a id="sym-1297421"></a>

## USkinnedAsset::HasCompileDependencies

Source/Runtime/Engine/Classes/Engine/SkinnedAsset.h, строка 289 · function

```
bool USkinnedAsset::HasCompileDependencies() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 289–289

```
289 Возвращает false
```

<a id="sym-1297422"></a>

## USkinnedAsset::HasAnyDependenciesCompiling

Source/Runtime/Engine/Classes/Engine/SkinnedAsset.h, строка 290 · function

```
bool USkinnedAsset::HasAnyDependenciesCompiling() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 290–290

```
290 Возвращает false
```

<a id="sym-1297423"></a>

## USkinnedAsset::GetSkinnedAssetDependencies

Source/Runtime/Engine/Classes/Engine/SkinnedAsset.h, строка 291 · function

```
TArray<USkinnedAsset * > USkinnedAsset::GetSkinnedAssetDependencies() const
```

AST · строки 291–291

```
291 Возвращает {}
```

<a id="sym-1297424"></a>

## USkinnedAsset::GetUseLegacyMeshDerivedDataKey

Source/Runtime/Engine/Classes/Engine/SkinnedAsset.h, строка 296 · function

```
bool USkinnedAsset::GetUseLegacyMeshDerivedDataKey()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 296–296

```
296 Возвращает false
```

<a id="sym-1297425"></a>

## USkinnedAsset::GetImportedModel

Source/Runtime/Engine/Classes/Engine/SkinnedAsset.h, строка 299 · prototype

```
class:FSkeletalMeshModel * USkinnedAsset::GetImportedModel() const
```

Явное объявление · строки 299–299

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1297426"></a>

## USkinnedAsset::UpdateUVChannelData

Source/Runtime/Engine/Classes/Engine/SkinnedAsset.h, строка 308 · prototype

```
void USkinnedAsset::UpdateUVChannelData(bool bResetOverrides)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351920)

Комментарий исходника

```
Update the material UV channel data used by the texture streamer.

@param bResetOverrides True if overridden values should be reset.
```

<a id="sym-1297427"></a>

## USkinnedAsset::UpdateMaterialUVChannelData

Source/Runtime/Engine/Classes/Engine/SkinnedAsset.h, строка 312 · prototype

```
void USkinnedAsset::UpdateMaterialUVChannelData(FMeshUVChannelInfo & UVChannelData,int32 MaterialIndex)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351921)

<a id="sym-1297428"></a>

## USkinnedAsset::AcquireAsyncProperty

Source/Runtime/Engine/Classes/Engine/SkinnedAsset.h, строка 316 · prototype

```
void USkinnedAsset::AcquireAsyncProperty(uint64 AsyncProperties=MAX_uint64,ESkinnedAssetAsyncPropertyLockType LockType=ESkinnedAssetAsyncPropertyLockType::ReadWrite)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351922)

Комментарий исходника

```
Lock properties that should not be modified/accessed during async build.
```

<a id="sym-1297429"></a>

## USkinnedAsset::ReleaseAsyncProperty

Source/Runtime/Engine/Classes/Engine/SkinnedAsset.h, строка 318 · prototype

```
void USkinnedAsset::ReleaseAsyncProperty(uint64 AsyncProperties=MAX_uint64,ESkinnedAssetAsyncPropertyLockType LockType=ESkinnedAssetAsyncPropertyLockType::ReadWrite)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351923)

Комментарий исходника

```
Release properties that should not be modified/accessed during async build.
```

<a id="sym-1297430"></a>

## USkinnedAsset::WaitUntilAsyncPropertyReleasedInternal

Source/Runtime/Engine/Classes/Engine/SkinnedAsset.h, строка 324 · prototype

```
void USkinnedAsset::WaitUntilAsyncPropertyReleasedInternal(uint64 AsyncProperties,ESkinnedAssetAsyncPropertyLockType LockType=ESkinnedAssetAsyncPropertyLockType::ReadWrite) const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351924)

Комментарий исходника

```
Wait for the asset to finish compilation to protect internal skinned asset data from race conditions during async build.
A derived class may want to define its async properties as enums and cast them to uint64 when calling this function.
```

<a id="sym-1297431"></a>

## USkinnedAsset::BeginBuildInternal

Source/Runtime/Engine/Classes/Engine/SkinnedAsset.h, строка 328 · function

```
void USkinnedAsset::BeginBuildInternal(FSkinnedAssetBuildContext & Context)
```

AST · строки 328–328

```
328 Пустое тело функции.
```

<a id="sym-1297432"></a>

## USkinnedAsset::ExecuteBuildInternal

Source/Runtime/Engine/Classes/Engine/SkinnedAsset.h, строка 330 · function

```
void USkinnedAsset::ExecuteBuildInternal(FSkinnedAssetBuildContext & Context)
```

AST · строки 330–330

```
330 Пустое тело функции.
```

<a id="sym-1297433"></a>

## USkinnedAsset::FinishBuildInternal

Source/Runtime/Engine/Classes/Engine/SkinnedAsset.h, строка 332 · function

```
void USkinnedAsset::FinishBuildInternal(FSkinnedAssetBuildContext & Context)
```

AST · строки 332–332

```
332 Пустое тело функции.
```

<a id="sym-1297434"></a>

## USkinnedAsset::BeginAsyncTaskInternal

Source/Runtime/Engine/Classes/Engine/SkinnedAsset.h, строка 335 · function

```
void USkinnedAsset::BeginAsyncTaskInternal(FSkinnedAsyncTaskContext & Context)
```

AST · строки 335–335

```
335 Пустое тело функции.
```

<a id="sym-1297435"></a>

## USkinnedAsset::ExecuteAsyncTaskInternal

Source/Runtime/Engine/Classes/Engine/SkinnedAsset.h, строка 337 · function

```
void USkinnedAsset::ExecuteAsyncTaskInternal(FSkinnedAsyncTaskContext & Context)
```

AST · строки 337–337

```
337 Пустое тело функции.
```

<a id="sym-1297436"></a>

## USkinnedAsset::FinishAsyncTaskInternal

Source/Runtime/Engine/Classes/Engine/SkinnedAsset.h, строка 339 · function

```
void USkinnedAsset::FinishAsyncTaskInternal(FSkinnedAsyncTaskContext & Context)
```

AST · строки 339–339

```
339 Пустое тело функции.
```

<a id="sym-1297437"></a>

## USkinnedAsset::TryCancelAsyncTasks

Source/Runtime/Engine/Classes/Engine/SkinnedAsset.h, строка 344 · prototype

```
bool USkinnedAsset::TryCancelAsyncTasks()
```

[Разбор связанной реализации](symbols-1352.md#sym-1351930)

Комментарий исходника

```
Try to cancel any pending async tasks.
 Returns true if there is no more async tasks pending, false otherwise.
```

<a id="sym-1297438"></a>

## USkinnedAsset::BeginPostLoadInternal

Source/Runtime/Engine/Classes/Engine/SkinnedAsset.h, строка 352 · function

```
void USkinnedAsset::BeginPostLoadInternal(FSkinnedAssetPostLoadContext & Context)
```

AST · строки 352–352

```
352 Пустое тело функции.
```

<a id="sym-1297439"></a>

## USkinnedAsset::ExecutePostLoadInternal

Source/Runtime/Engine/Classes/Engine/SkinnedAsset.h, строка 354 · function

```
void USkinnedAsset::ExecutePostLoadInternal(FSkinnedAssetPostLoadContext & Context)
```

AST · строки 354–354

```
354 Пустое тело функции.
```

<a id="sym-1297440"></a>

## USkinnedAsset::FinishPostLoadInternal

Source/Runtime/Engine/Classes/Engine/SkinnedAsset.h, строка 356 · function

```
void USkinnedAsset::FinishPostLoadInternal(FSkinnedAssetPostLoadContext & Context)
```

AST · строки 356–356

```
356 Пустое тело функции.
```

<a id="sym-1297441"></a>

## USkinnedAsset::GetAsyncPropertyName

Source/Runtime/Engine/Classes/Engine/SkinnedAsset.h, строка 359 · function

```
FString USkinnedAsset::GetAsyncPropertyName(uint64 Property) const
```

Возвращает результат TEXT с аргументами "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 359–359

```
359 Возвращает TEXT("")
```

<a id="sym-1297442"></a>

## USkinnedAsset::PrepareForAsyncCompilation

Source/Runtime/Engine/Classes/Engine/SkinnedAsset.h, строка 363 · function

```
void USkinnedAsset::PrepareForAsyncCompilation()
```

AST · строки 363–363

```
363 Пустое тело функции.
```

<a id="sym-1297443"></a>

## USkinnedAsset::IsAsyncTaskComplete

Source/Runtime/Engine/Classes/Engine/SkinnedAsset.h, строка 365 · function

```
bool USkinnedAsset::IsAsyncTaskComplete() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 365–365

```
365 Возвращает true
```

<a id="sym-1297444"></a>

## USkinnedAsset::GetMeshLodInfoDummyArray

Source/Runtime/Engine/Classes/Engine/SkinnedAsset.h, строка 376 · prototype

```
TArray<FSkeletalMeshLODInfo> & USkinnedAsset::GetMeshLodInfoDummyArray()
```

[Разбор связанной реализации](symbols-1352.md#sym-1351928)

<a id="sym-1297445"></a>

## USkinnedAsset::GetSkeletalMaterialDummyArray

Source/Runtime/Engine/Classes/Engine/SkinnedAsset.h, строка 377 · prototype

```
TArray<FSkeletalMaterial> & USkinnedAsset::GetSkeletalMaterialDummyArray()
```

[Разбор связанной реализации](symbols-1352.md#sym-1351929)

<a id="sym-1297446"></a>

## FSkinnedAssetCompilationContext::FSkinnedAssetCompilationContext

Source/Runtime/Engine/Classes/Engine/SkinnedAssetAsyncCompileUtils.h, строка 20 · prototype

```
FSkinnedAssetCompilationContext::FSkinnedAssetCompilationContext()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1297447"></a>

## FSkinnedAssetCompilationContext::FSkinnedAssetCompilationContext

Source/Runtime/Engine/Classes/Engine/SkinnedAssetAsyncCompileUtils.h, строка 22 · prototype

```
FSkinnedAssetCompilationContext::FSkinnedAssetCompilationContext(const FSkinnedAssetCompilationContext &)
```

Явное объявление · строки 22–22

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1297448"></a>

## FSkinnedAssetCompilationContext::operator =

Source/Runtime/Engine/Classes/Engine/SkinnedAssetAsyncCompileUtils.h, строка 23 · prototype

```
FSkinnedAssetCompilationContext & FSkinnedAssetCompilationContext::operator =(const FSkinnedAssetCompilationContext &)
```

Явное объявление · строки 23–23

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1297449"></a>

## FSkinnedAssetCompilationContext::FSkinnedAssetCompilationContext

Source/Runtime/Engine/Classes/Engine/SkinnedAssetAsyncCompileUtils.h, строка 25 · prototype

```
FSkinnedAssetCompilationContext::FSkinnedAssetCompilationContext(FSkinnedAssetCompilationContext &&)
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1297450"></a>

## FSkinnedAssetCompilationContext::operator =

Source/Runtime/Engine/Classes/Engine/SkinnedAssetAsyncCompileUtils.h, строка 26 · prototype

```
FSkinnedAssetCompilationContext & FSkinnedAssetCompilationContext::operator =(FSkinnedAssetCompilationContext &&)
```

Явное объявление · строки 26–26

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1297451"></a>

## FSkinnedAsyncTaskContext::FSkinnedAsyncTaskContext

Source/Runtime/Engine/Classes/Engine/SkinnedAssetAsyncCompileUtils.h, строка 50 · function

```
FSkinnedAsyncTaskContext::FSkinnedAsyncTaskContext(FEvent * InEvent)
```

AST · строки 50–53

```
51 Инициализирует — : Event(InEvent)
52 Пустое тело функции.
```

<a id="sym-1297452"></a>

## FSkinnedAssetAsyncBuildScope::FSkinnedAssetAsyncBuildScope

Source/Runtime/Engine/Classes/Engine/SkinnedAssetAsyncCompileUtils.h, строка 63 · prototype

```
FSkinnedAssetAsyncBuildScope::FSkinnedAssetAsyncBuildScope(const USkinnedAsset * SkinnedAsset)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351934)

<a id="sym-1297453"></a>

## FSkinnedAssetAsyncBuildScope::~FSkinnedAssetAsyncBuildScope

Source/Runtime/Engine/Classes/Engine/SkinnedAssetAsyncCompileUtils.h, строка 64 · prototype

```
FSkinnedAssetAsyncBuildScope::~FSkinnedAssetAsyncBuildScope()
```

[Разбор связанной реализации](symbols-1352.md#sym-1351935)

<a id="sym-1297454"></a>

## FSkinnedAssetAsyncBuildScope::ShouldWaitOnLockedProperties

Source/Runtime/Engine/Classes/Engine/SkinnedAssetAsyncCompileUtils.h, строка 65 · prototype

```
bool FSkinnedAssetAsyncBuildScope::ShouldWaitOnLockedProperties(const USkinnedAsset * SkinnedAsset)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351936)

<a id="sym-1297455"></a>

## FSkinnedAssetAsyncBuildWorker::FSkinnedAssetAsyncBuildWorker

Source/Runtime/Engine/Classes/Engine/SkinnedAssetAsyncCompileUtils.h, строка 85 · function

```
FSkinnedAssetAsyncBuildWorker::FSkinnedAssetAsyncBuildWorker(USkinnedAsset * InSkinnedAsset,FSkinnedAssetBuildContext && InBuildContext)
```

AST · строки 85–91

```
88 Инициализирует — : SkinnedAsset(InSkinnedAsset) , BuildContext(MoveTemp(InBuildContext))
90 Пустое тело функции.
```

<a id="sym-1297456"></a>

## FSkinnedAssetAsyncBuildWorker::FSkinnedAssetAsyncBuildWorker

Source/Runtime/Engine/Classes/Engine/SkinnedAssetAsyncCompileUtils.h, строка 94 · function

```
FSkinnedAssetAsyncBuildWorker::FSkinnedAssetAsyncBuildWorker(USkinnedAsset * InSkinnedAsset,FSkinnedAssetPostLoadContext && InPostLoadContext)
```

AST · строки 94–100

```
97 Инициализирует — : SkinnedAsset(InSkinnedAsset) , PostLoadContext(MoveTemp(InPostLoadContext))
99 Пустое тело функции.
```

<a id="sym-1297457"></a>

## FSkinnedAssetAsyncBuildWorker::FSkinnedAssetAsyncBuildWorker

Source/Runtime/Engine/Classes/Engine/SkinnedAssetAsyncCompileUtils.h, строка 102 · function

```
FSkinnedAssetAsyncBuildWorker::FSkinnedAssetAsyncBuildWorker(USkinnedAsset * InSkinnedAsset,FSkinnedAsyncTaskContext && InAsyncTaskContext)
```

AST · строки 102–108

```
105 Инициализирует — : SkinnedAsset(InSkinnedAsset) , AsyncTaskContext(MoveTemp(InAsyncTaskContext))
107 Пустое тело функции.
```

<a id="sym-1297458"></a>

## FSkinnedAssetAsyncBuildWorker::GetStatId

Source/Runtime/Engine/Classes/Engine/SkinnedAssetAsyncCompileUtils.h, строка 110 · function

```
TStatId FSkinnedAssetAsyncBuildWorker::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FSkinnedAssetAsyncBuildWorker, STATGROUP_ThreadPoolAsyncTasks. Сам вызов записан как отдельная инструкция.

AST · строки 110–113

```
112 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FSkinnedAssetAsyncBuildWorker, STATGROUP_ThreadPoolAsyncTasks)
```

<a id="sym-1297459"></a>

## FSkinnedAssetAsyncBuildWorker::DoWork

Source/Runtime/Engine/Classes/Engine/SkinnedAssetAsyncCompileUtils.h, строка 115 · prototype

```
void FSkinnedAssetAsyncBuildWorker::DoWork()
```

[Разбор связанной реализации](symbols-1352.md#sym-1351937)

<a id="sym-1297460"></a>

## FSkinnedAssetAsyncBuildTask::FSkinnedAssetAsyncBuildTask

Source/Runtime/Engine/Classes/Engine/SkinnedAssetAsyncCompileUtils.h, строка 120 · function

```
FSkinnedAssetAsyncBuildTask::FSkinnedAssetAsyncBuildTask(USkinnedAsset * InSkinnedAsset,FSkinnedAssetPostLoadContext && InPostLoadContext)
```

AST · строки 120–126

```
123 Инициализирует — : FAsyncTask<FSkinnedAssetAsyncBuildWorker>(InSkinnedAsset, MoveTemp(InPostLoadContext)) , SkinnedAsset(InSkinnedAsset)
125 Пустое тело функции.
```

<a id="sym-1297461"></a>

## FSkinnedAssetAsyncBuildTask::FSkinnedAssetAsyncBuildTask

Source/Runtime/Engine/Classes/Engine/SkinnedAssetAsyncCompileUtils.h, строка 128 · function

```
FSkinnedAssetAsyncBuildTask::FSkinnedAssetAsyncBuildTask(USkinnedAsset * InSkinnedAsset,FSkinnedAssetBuildContext && InBuildContext)
```

AST · строки 128–134

```
131 Инициализирует — : FAsyncTask<FSkinnedAssetAsyncBuildWorker>(InSkinnedAsset, MoveTemp(InBuildContext)) , SkinnedAsset(InSkinnedAsset)
133 Пустое тело функции.
```

<a id="sym-1297462"></a>

## FSkinnedAssetAsyncBuildTask::FSkinnedAssetAsyncBuildTask

Source/Runtime/Engine/Classes/Engine/SkinnedAssetAsyncCompileUtils.h, строка 136 · function

```
FSkinnedAssetAsyncBuildTask::FSkinnedAssetAsyncBuildTask(USkinnedAsset * InSkinnedAsset,FSkinnedAsyncTaskContext && InAsyncTaskContext)
```

AST · строки 136–142

```
139 Инициализирует — : FAsyncTask<FSkinnedAssetAsyncBuildWorker>(InSkinnedAsset, MoveTemp(InAsyncTaskContext)) , SkinnedAsset(InSkinnedAsset)
141 Пустое тело функции.
```

<a id="sym-1297463"></a>

## FSectionReference::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Engine/SkinnedAssetCommon.h, строка 58 · prototype

```
FSectionReference::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1297464"></a>

## FSectionReference::FSectionReference

Source/Runtime/Engine/Classes/Engine/SkinnedAssetCommon.h, строка 64 · function

```
FSectionReference::FSectionReference()
```

AST · строки 64–67

```
65 Инициализирует — : SectionIndex(INDEX_NONE)
66 Пустое тело функции.
```

<a id="sym-1297465"></a>

## FSectionReference::FSectionReference

Source/Runtime/Engine/Classes/Engine/SkinnedAssetCommon.h, строка 69 · function

```
FSectionReference::FSectionReference(const int32 & InSectionIndex)
```

AST · строки 69–72

```
70 Инициализирует — : SectionIndex(InSectionIndex)
71 Пустое тело функции.
```

<a id="sym-1297466"></a>

## FSectionReference::operator ==

Source/Runtime/Engine/Classes/Engine/SkinnedAssetCommon.h, строка 74 · function

```
bool FSectionReference::operator ==(const FSectionReference & Other) const
```

Результат определяет оператор == для левого операнда SectionIndex и правого операнда Other.SectionIndex.

AST · строки 74–77

```
76 Возвращает SectionIndex == Other.SectionIndex
```

<a id="sym-1297467"></a>

## FSectionReference::IsValidToEvaluate

Source/Runtime/Engine/Classes/Engine/SkinnedAssetCommon.h, строка 81 · prototype

```
bool FSectionReference::IsValidToEvaluate(const FSkeletalMeshLODModel & LodModel) const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351948)

Комментарий исходника

```
return true if it has a valid section index for LodModel parameter *
```

<a id="sym-1297468"></a>

## FSectionReference::GetMeshLodSection

Source/Runtime/Engine/Classes/Engine/SkinnedAssetCommon.h, строка 83 · prototype

```
const FSkelMeshSection * FSectionReference::GetMeshLodSection(const FSkeletalMeshLODModel & LodModel) const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351949)

<a id="sym-1297469"></a>

## FSectionReference::GetMeshLodSectionIndex

Source/Runtime/Engine/Classes/Engine/SkinnedAssetCommon.h, строка 84 · prototype

```
int32 FSectionReference::GetMeshLodSectionIndex(const FSkeletalMeshLODModel & LodModel) const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351950)

<a id="sym-1297470"></a>

## FSectionReference::Serialize

Source/Runtime/Engine/Classes/Engine/SkinnedAssetCommon.h, строка 87 · function

```
bool FSectionReference::Serialize(FArchive & Ar)
```

AST · строки 87–91

```
89 Операция — Ar << SectionIndex
90 Возвращает true
```

<a id="sym-1297471"></a>

## operator <<

Source/Runtime/Engine/Classes/Engine/SkinnedAssetCommon.h, строка 93 · function

```
FArchive & operator <<(FArchive & Ar,FSectionReference & B)
```

Границы Ctags · строки 93–97

```
95 Вызывает B.Serialize(Ar)
96 Возвращает Ar
```

<a id="sym-1297472"></a>

## FMorphTargetImportedSourceFileInfo::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Engine/SkinnedAssetCommon.h, строка 103 · prototype

```
FMorphTargetImportedSourceFileInfo::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1297473"></a>

## FMorphTargetImportedSourceFileInfo::GetSourceFilename

Source/Runtime/Engine/Classes/Engine/SkinnedAssetCommon.h, строка 108 · prototype

```
const FString & FMorphTargetImportedSourceFileInfo::GetSourceFilename() const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351940)

<a id="sym-1297474"></a>

## FMorphTargetImportedSourceFileInfo::SetSourceFilename

Source/Runtime/Engine/Classes/Engine/SkinnedAssetCommon.h, строка 110 · prototype

```
void FMorphTargetImportedSourceFileInfo::SetSourceFilename(const FString & Filename)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351943)

<a id="sym-1297475"></a>

## FMorphTargetImportedSourceFileInfo::IsGeneratedByEngine

Source/Runtime/Engine/Classes/Engine/SkinnedAssetCommon.h, строка 112 · prototype

```
bool FMorphTargetImportedSourceFileInfo::IsGeneratedByEngine() const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351941)

<a id="sym-1297476"></a>

## FMorphTargetImportedSourceFileInfo::SetGeneratedByEngine

Source/Runtime/Engine/Classes/Engine/SkinnedAssetCommon.h, строка 114 · prototype

```
void FMorphTargetImportedSourceFileInfo::SetGeneratedByEngine(bool bInGeneratedByEngine)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351942)

<a id="sym-1297477"></a>

## FSkeletalMeshLODInfo::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Engine/SkinnedAssetCommon.h, строка 131 · function

```
FSkeletalMeshLODInfo::GENERATED_USTRUCT_BODY()
```

Текст тела в диапазоне Ctags · строки 131–139

```
139 Строка реализации — 1.0
```

<a id="sym-1297478"></a>

## FSkeletalMeshLODInfo::FThreadSafeBuildGUID::FThreadSafeBuildGUID

Source/Runtime/Engine/Classes/Engine/SkinnedAssetCommon.h, строка 267 · prototype

```
FSkeletalMeshLODInfo::FThreadSafeBuildGUID::FThreadSafeBuildGUID()
```

Явное объявление · строки 267–267

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1297479"></a>

## FSkeletalMeshLODInfo::FThreadSafeBuildGUID::FThreadSafeBuildGUID

Source/Runtime/Engine/Classes/Engine/SkinnedAssetCommon.h, строка 268 · function

```
FSkeletalMeshLODInfo::FThreadSafeBuildGUID::FThreadSafeBuildGUID(const FGuid & InGuid)
```

AST · строки 268–271

```
269 Инициализирует — : BuildGuid(InGuid)
270 Пустое тело функции.
```

<a id="sym-1297480"></a>

## FSkeletalMeshLODInfo::FThreadSafeBuildGUID::FThreadSafeBuildGUID

Source/Runtime/Engine/Classes/Engine/SkinnedAssetCommon.h, строка 273 · function

```
FSkeletalMeshLODInfo::FThreadSafeBuildGUID::FThreadSafeBuildGUID(const FThreadSafeBuildGUID & Other)
```

AST · строки 273–278

```
275 Объявляет — UE::TUniqueLock OtherLock(Other.Mutex);
276 Объявляет — UE::TUniqueLock Lock(Mutex);
277 Записывает в BuildGuid значение Other.BuildGuid
```

<a id="sym-1297481"></a>

## FSkeletalMeshLODInfo::FThreadSafeBuildGUID::operator =

Source/Runtime/Engine/Classes/Engine/SkinnedAssetCommon.h, строка 280 · function

```
FThreadSafeBuildGUID & FSkeletalMeshLODInfo::FThreadSafeBuildGUID::operator =(const FThreadSafeBuildGUID & Other)
```

Границы Ctags · строки 280–289

```
282 Если (&Other != this)
284   Объявляет — UE::TUniqueLock OtherLock(Other.Mutex);
285   Объявляет — UE::TUniqueLock Lock(Mutex);
286   Записывает в BuildGuid значение Other.BuildGuid
288 Возвращает *this
```

<a id="sym-1297482"></a>

## FSkeletalMeshLODInfo::FThreadSafeBuildGUID::operator ==

Source/Runtime/Engine/Classes/Engine/SkinnedAssetCommon.h, строка 291 · function

```
bool FSkeletalMeshLODInfo::FThreadSafeBuildGUID::operator ==(const FGuid & Other) const
```

AST · строки 291–295

```
293 Объявляет — UE::TUniqueLock Lock(Mutex);
294 Возвращает BuildGuid == Other
```

<a id="sym-1297483"></a>

## FSkeletalMeshLODInfo::FThreadSafeBuildGUID::operator ==

Source/Runtime/Engine/Classes/Engine/SkinnedAssetCommon.h, строка 297 · function

```
bool FSkeletalMeshLODInfo::FThreadSafeBuildGUID::operator ==(const FThreadSafeBuildGUID & Other) const
```

AST · строки 297–307

```
299 Если (&Other == this)
301   Возвращает true
304 Объявляет — UE::TUniqueLock OtherLock(Other.Mutex);
305 Объявляет — UE::TUniqueLock Lock(Mutex);
306 Возвращает BuildGuid == Other.BuildGuid
```

<a id="sym-1297484"></a>

## FSkeletalMeshLODInfo::FThreadSafeBuildGUID::operator =

Source/Runtime/Engine/Classes/Engine/SkinnedAssetCommon.h, строка 309 · function

```
void FSkeletalMeshLODInfo::FThreadSafeBuildGUID::operator =(const FGuid & Other)
```

AST · строки 309–313

```
311 Объявляет — UE::TUniqueLock Lock(Mutex);
312 Записывает в BuildGuid значение Other
```

<a id="sym-1297485"></a>

## FSkeletalMeshLODInfo::FThreadSafeBuildGUID::Invalidate

Source/Runtime/Engine/Classes/Engine/SkinnedAssetCommon.h, строка 315 · function

```
void FSkeletalMeshLODInfo::FThreadSafeBuildGUID::Invalidate()
```

AST · строки 315–319

```
317 Объявляет — UE::TUniqueLock Lock(Mutex);
318 Вызывает BuildGuid.Invalidate()
```

<a id="sym-1297486"></a>

## FSkeletalMeshLODInfo::FThreadSafeBuildGUID::operator FGuid

Source/Runtime/Engine/Classes/Engine/SkinnedAssetCommon.h, строка 321 · function

```
FSkeletalMeshLODInfo::FThreadSafeBuildGUID::operator FGuid() const
```

Границы Ctags · строки 321–325

```
323 Объявляет — UE::TUniqueLock Lock(Mutex);
324 Возвращает BuildGuid
```

<a id="sym-1297487"></a>

## FSkeletalMeshLODInfo::FThreadSafeBuildGUID::IsValid

Source/Runtime/Engine/Classes/Engine/SkinnedAssetCommon.h, строка 327 · function

```
bool FSkeletalMeshLODInfo::FThreadSafeBuildGUID::IsValid() const
```

AST · строки 327–331

```
329 Объявляет — UE::TUniqueLock Lock(Mutex);
330 Возвращает BuildGuid.IsValid()
```

<a id="sym-1297488"></a>

## FSkeletalMeshLODInfo::FThreadSafeBuildGUID::ToString

Source/Runtime/Engine/Classes/Engine/SkinnedAssetCommon.h, строка 333 · function

```
FString FSkeletalMeshLODInfo::FThreadSafeBuildGUID::ToString(EGuidFormats Format=EGuidFormats::Digits) const
```

AST · строки 333–339

```
335 Объявляет — UE::TUniqueLock Lock(Mutex);
336 Объявляет — FString Out;
337 Вызывает BuildGuid.AppendString(Out, Format)
338 Возвращает Out
```

<a id="sym-1297489"></a>

## FSkeletalMeshLODInfo::FThreadSafeBuildGUID::FThreadSafeBuildGUID

Source/Runtime/Engine/Classes/Engine/SkinnedAssetCommon.h, строка 341 · prototype

```
FSkeletalMeshLODInfo::FThreadSafeBuildGUID::FThreadSafeBuildGUID(FThreadSafeBuildGUID &&)
```

Явное объявление · строки 341–341

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1297490"></a>

## FSkeletalMeshLODInfo::FThreadSafeBuildGUID::operator =

Source/Runtime/Engine/Classes/Engine/SkinnedAssetCommon.h, строка 342 · prototype

```
FThreadSafeBuildGUID & FSkeletalMeshLODInfo::FThreadSafeBuildGUID::operator =(FThreadSafeBuildGUID &&)
```

Явное объявление · строки 342–342

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1297491"></a>

## FSkeletalMeshLODInfo::ComputeDeriveDataCacheKey

Source/Runtime/Engine/Classes/Engine/SkinnedAssetCommon.h, строка 350 · prototype

```
FGuid FSkeletalMeshLODInfo::ComputeDeriveDataCacheKey(const FSkeletalMeshLODGroupSettings * SkeletalMeshLODGroupSettings)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351947)

<a id="sym-1297492"></a>

## FSkeletalMeshLODInfo::FSkeletalMeshLODInfo

Source/Runtime/Engine/Classes/Engine/SkinnedAssetCommon.h, строка 353 · function

```
FSkeletalMeshLODInfo::FSkeletalMeshLODInfo()
```

AST · строки 353–364

```
354 Инициализирует — : bHasBeenSimplified(false) , bHasPerLODVertexColors(false) , bAllowCPUAccess(false) , bBuildHalfEdgeBuffers(false) , bAllowMeshDeformer(true) , bSupportUniformlyDistributedSampling(false) #if WITH_EDITORONLY_DATA , bImportWithBaseMesh(false)
363 Пустое тело функции.
```

<a id="sym-1297493"></a>

## FSkeletalMaterial::FSkeletalMaterial

Source/Runtime/Engine/Classes/Engine/SkinnedAssetCommon.h, строка 374 · function

```
GENERATED_USTRUCT_BODY () FSkeletalMaterial::FSkeletalMaterial()
```

AST · строки 374–385

```
375 Инициализирует — : MaterialInterface(nullptr) , MaterialSlotName(NAME_None) #if WITH_EDITORONLY_DATA , bEnableShadowCasting_DEPRECATED(true) , bRecomputeTangent_DEPRECATED(false) , ImportedMaterialSlotName(NAME_None) #endif , OverlayMaterialInterface(nullptr)
383 Пустое тело функции.
```

<a id="sym-1297494"></a>

## FSkeletalMaterial::FSkeletalMaterial

Source/Runtime/Engine/Classes/Engine/SkinnedAssetCommon.h, строка 387 · function

```
FSkeletalMaterial::FSkeletalMaterial(UMaterialInterface * InMaterialInterface,FName InMaterialSlotName,FName InImportedMaterialSlotName=NAME_None,UMaterialInterface * InOverlayMaterialInterface=nullptr)
```

AST · строки 387–402

```
392 Инициализирует — : MaterialInterface( InMaterialInterface ) , MaterialSlotName(InMaterialSlotName) #if WITH_EDITORONLY_DATA , bEnableShadowCasting_DEPRECATED(true) , bRecomputeTangent_DEPRECATED(false) , ImportedMaterialSlotName(InImportedMaterialSlotName) #endif , OverlayMaterialInterface(InOverlayMaterialInterface)
400 Пустое тело функции.
```

<a id="sym-1297495"></a>

## FSkeletalMaterial::FSkeletalMaterial

Source/Runtime/Engine/Classes/Engine/SkinnedAssetCommon.h, строка 404 · function

```
FSkeletalMaterial::FSkeletalMaterial(UMaterialInterface * InMaterialInterface,bool bInEnableShadowCasting=true,bool bInRecomputeTangent=false,FName InMaterialSlotName=NAME_None,FName InImportedMaterialSlotName=NAME_None,UMaterialInterface * InOverlayMaterialInterface=nullptr)
```

AST · строки 404–420

```
410 Инициализирует — : MaterialInterface( InMaterialInterface ) , MaterialSlotName(InMaterialSlotName) #if WITH_EDITORONLY_DATA , bEnableShadowCasting_DEPRECATED(bInEnableShadowCasting) , bRecomputeTangent_DEPRECATED(bInRecomputeTangent) , ImportedMaterialSlotName(InImportedMaterialSlotName) #endif , OverlayMaterialInterface(InOverlayMaterialInterface)
418 Пустое тело функции.
```

<a id="sym-1297496"></a>

## FSkeletalMaterial::DeclareCustomVersions

Source/Runtime/Engine/Classes/Engine/SkinnedAssetCommon.h, строка 424 · prototype

```
void FSkeletalMaterial::DeclareCustomVersions(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351955)

<a id="sym-1297497"></a>

## FSkeletalMaterialMinimalInfo::FSkeletalMaterialMinimalInfo

Source/Runtime/Engine/Classes/Engine/SkinnedAssetCommon.h, строка 460 · function

```
FSkeletalMaterialMinimalInfo::FSkeletalMaterialMinimalInfo(FName InMaterialSlotName=NAME_None,FString InMaterialObjectPath=FString ())
```

AST · строки 460–462

```
461 Инициализирует — : MaterialSlotName(InMaterialSlotName), MaterialObjectPath(InMaterialObjectPath)
462 Пустое тело функции.
```

<a id="sym-1297498"></a>

## ASkyLight::GetLifetimeReplicatedProps

Source/Runtime/Engine/Classes/Engine/SkyLight.h, строка 15 · prototype

```
void ASkyLight::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

[Разбор связанной реализации](symbols-1323.md#sym-1323000)

<a id="sym-1297499"></a>

## ASkyLight::ActorTypeSupportsDataLayer

Source/Runtime/Engine/Classes/Engine/SkyLight.h, строка 19 · function

```
bool ASkyLight::ActorTypeSupportsDataLayer() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 19–19

```
19 Возвращает true
```

<a id="sym-1297500"></a>

## ASkyLight::OnRep_bEnabled

Source/Runtime/Engine/Classes/Engine/SkyLight.h, строка 32 · prototype

```
void ASkyLight::OnRep_bEnabled()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323001)

Комментарий исходника

```
Replication Notification Callbacks
```

<a id="sym-1297501"></a>

## ASkyLight::GetLightComponent

Source/Runtime/Engine/Classes/Engine/SkyLight.h, строка 35 · function

```
class:USkyLightComponent * ASkyLight::GetLightComponent() const
```

AST · строки 35–35

```
35 Возвращает LightComponent
```

<a id="sym-1297502"></a>

## FSpecularProfileStruct::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Engine/SpecularProfile.h, строка 30 · prototype

```
FSpecularProfileStruct::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1297503"></a>

## FSpecularProfileStruct::FSpecularProfileStruct

Source/Runtime/Engine/Classes/Engine/SpecularProfile.h, строка 58 · prototype

```
FSpecularProfileStruct::FSpecularProfileStruct()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348480)

<a id="sym-1297504"></a>

## FSpecularProfileStruct::IsProcedural

Source/Runtime/Engine/Classes/Engine/SpecularProfile.h, строка 60 · function

```
bool FSpecularProfileStruct::IsProcedural() const
```

Результат определяет оператор == для левого операнда Texture и правого операнда nullptr.

AST · строки 60–60

```
60 Возвращает Texture == nullptr
```

<a id="sym-1297505"></a>

## FSpecularProfileStruct::Invalidate

Source/Runtime/Engine/Classes/Engine/SpecularProfile.h, строка 62 · function

```
void FSpecularProfileStruct::Invalidate()
```

AST · строки 62–65

```
64 Записывает в *this значение FSpecularProfileStruct()
```

<a id="sym-1297506"></a>

## USpecularProfile::BeginDestroy

Source/Runtime/Engine/Classes/Engine/SpecularProfile.h, строка 84 · prototype

```
void USpecularProfile::BeginDestroy()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348482)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1297507"></a>

## USpecularProfile::PostDuplicate

Source/Runtime/Engine/Classes/Engine/SpecularProfile.h, строка 85 · prototype

```
void USpecularProfile::PostDuplicate(EDuplicateMode::Type DuplicateMode)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348486)

<a id="sym-1297508"></a>

## USpecularProfile::PostEditChangeProperty

Source/Runtime/Engine/Classes/Engine/SpecularProfile.h, строка 87 · prototype

```
void USpecularProfile::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348484)

<a id="sym-1297509"></a>

## SpecularProfile::UpdateSpecularProfileTextureAtlas

Source/Runtime/Engine/Classes/Engine/SpecularProfile.h, строка 95 · prototype

```
void SpecularProfile::UpdateSpecularProfileTextureAtlas(FRDGBuilder & GraphBuilder,EShaderPlatform ShaderPlatform)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348492)

Комментарий исходника

```
Atlas - Initializes or updates the contents of the specular profile texture.
```

<a id="sym-1297510"></a>

## SpecularProfile::GetSpecularProfileTextureAtlas

Source/Runtime/Engine/Classes/Engine/SpecularProfile.h, строка 98 · prototype

```
FRHITexture * SpecularProfile::GetSpecularProfileTextureAtlas()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348490)

Комментарий исходника

```
Atlas - Returns the specular profile texture if it exists, or null.
```

<a id="sym-1297511"></a>

## SpecularProfile::GetSpecularProfileTextureAtlasWithFallback

Source/Runtime/Engine/Classes/Engine/SpecularProfile.h, строка 101 · prototype

```
FRHITexture * SpecularProfile::GetSpecularProfileTextureAtlasWithFallback()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348491)

Комментарий исходника

```
Atlas - Returns the specular profile texture if it exists, or black.
```

<a id="sym-1297512"></a>

## SpecularProfile::AddOrUpdateProfile

Source/Runtime/Engine/Classes/Engine/SpecularProfile.h, строка 104 · prototype

```
int32 SpecularProfile::AddOrUpdateProfile(const USpecularProfile * InProfile,const FGuid & InGuid,const FSpecularProfileStruct InSettings,const FTextureReference * InTexture)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348489)

Комментарий исходника

```
Profile - Initializes or updates the contents of the specular profile texture.
```

<a id="sym-1297513"></a>

## SpecularProfile::GetSpecularProfileParameterName

Source/Runtime/Engine/Classes/Engine/SpecularProfile.h, строка 107 · prototype

```
FName SpecularProfile::GetSpecularProfileParameterName(const USpecularProfile * InProfile)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348487)

Комментарий исходника

```
Profile - Returns the specular profile ID shader parameter name
```

<a id="sym-1297514"></a>

## SpecularProfile::GetSpecularProfileId

Source/Runtime/Engine/Classes/Engine/SpecularProfile.h, строка 110 · prototype

```
float SpecularProfile::GetSpecularProfileId(const USpecularProfile * In)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348488)

Комментарий исходника

```
Profile - Returns the specular profile ID for a given Specular Profile object
```

<a id="sym-1297515"></a>

## SpecularProfile::CreateSpecularProfileParameterName

Source/Runtime/Engine/Classes/Engine/SpecularProfile.h, строка 113 · prototype

```
FName SpecularProfile::CreateSpecularProfileParameterName(USpecularProfile * InProfile)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348494)

Комментарий исходника

```
Profile - Returns the shader parameter name for a Specular profile.
```

<a id="sym-1297516"></a>

## ASphereReflectionCapture::EditorApplyScale

Source/Runtime/Engine/Classes/Engine/SphereReflectionCapture.h, строка 30 · prototype

```
void ASphereReflectionCapture::EditorApplyScale(const FVector & DeltaScale,const FVector * PivotLocation,bool bAltDown,bool bShiftDown,bool bCtrlDown)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321908)

Комментарий исходника

```
~ Begin AActor Interface.
```

<a id="sym-1297517"></a>

## ASphereReflectionCapture::GetDrawCaptureRadius

Source/Runtime/Engine/Classes/Engine/SphereReflectionCapture.h, строка 35 · function

```
UDrawSphereComponent * ASphereReflectionCapture::GetDrawCaptureRadius() const
```

AST · строки 35–35

```
35 Возвращает DrawCaptureRadius
```

<a id="sym-1297518"></a>

## ASplineMeshActor::SetMobility

Source/Runtime/Engine/Classes/Engine/SplineMeshActor.h, строка 27 · prototype

```
void ASplineMeshActor::SetMobility(EComponentMobility::Type InMobility)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353655)

Комментарий исходника

```
Function to change mobility type
```

<a id="sym-1297519"></a>

## ASplineMeshActor::CheckForErrors

Source/Runtime/Engine/Classes/Engine/SplineMeshActor.h, строка 31 · prototype

```
void ASplineMeshActor::CheckForErrors()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353657)

Комментарий исходника

```
~ Begin AActor Interface
```

<a id="sym-1297520"></a>

## ASplineMeshActor::GetReferencedContentObjects

Source/Runtime/Engine/Classes/Engine/SplineMeshActor.h, строка 32 · prototype

```
bool ASplineMeshActor::GetReferencedContentObjects(TArray<UObject * > & Objects) const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353656)

<a id="sym-1297521"></a>

## ASplineMeshActor::GetDetailedInfoInternal

Source/Runtime/Engine/Classes/Engine/SplineMeshActor.h, строка 38 · prototype

```
FString ASplineMeshActor::GetDetailedInfoInternal() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353654)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-1297522"></a>

## ASplineMeshActor::GetSplineMeshComponent

Source/Runtime/Engine/Classes/Engine/SplineMeshActor.h, строка 43 · prototype

```
class:USplineMeshComponent * ASplineMeshActor::GetSplineMeshComponent() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353658)

Комментарий исходника

```
Returns SplineMeshComponent subobject *
```

<a id="sym-1297523"></a>

## FSplineMeshComponentDescriptorBase::FSplineMeshComponentDescriptorBase

Source/Runtime/Engine/Classes/Engine/SplineMeshComponentDescriptor.h, строка 24 · prototype

```
FSplineMeshComponentDescriptorBase::FSplineMeshComponentDescriptorBase()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353659)

<a id="sym-1297524"></a>

## FSplineMeshComponentDescriptorBase::FSplineMeshComponentDescriptorBase

Source/Runtime/Engine/Classes/Engine/SplineMeshComponentDescriptor.h, строка 25 · prototype

```
FSplineMeshComponentDescriptorBase::FSplineMeshComponentDescriptorBase(ENoInit)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353660)

<a id="sym-1297525"></a>

## FSplineMeshComponentDescriptorBase::~FSplineMeshComponentDescriptorBase

Source/Runtime/Engine/Classes/Engine/SplineMeshComponentDescriptor.h, строка 26 · prototype

```
FSplineMeshComponentDescriptorBase::~FSplineMeshComponentDescriptorBase()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353661)

<a id="sym-1297526"></a>

## FSplineMeshComponentDescriptorBase::CreateComponent

Source/Runtime/Engine/Classes/Engine/SplineMeshComponentDescriptor.h, строка 28 · prototype

```
USplineMeshComponent * FSplineMeshComponentDescriptorBase::CreateComponent(UObject * Outer,FName Name=NAME_None,EObjectFlags ObjectFlags=EObjectFlags::RF_NoFlags) const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353688)

<a id="sym-1297527"></a>

## FSplineMeshComponentDescriptorBase::InitFrom

Source/Runtime/Engine/Classes/Engine/SplineMeshComponentDescriptor.h, строка 30 · prototype

```
void FSplineMeshComponentDescriptorBase::InitFrom(const UStaticMeshComponent * Component,bool bInitBodyInstance=true)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353673)

<a id="sym-1297528"></a>

## FSplineMeshComponentDescriptorBase::ComputeHash

Source/Runtime/Engine/Classes/Engine/SplineMeshComponentDescriptor.h, строка 31 · prototype

```
uint32 FSplineMeshComponentDescriptorBase::ComputeHash() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353685)

<a id="sym-1297529"></a>

## FSplineMeshComponentDescriptorBase::InitComponent

Source/Runtime/Engine/Classes/Engine/SplineMeshComponentDescriptor.h, строка 32 · prototype

```
void FSplineMeshComponentDescriptorBase::InitComponent(USplineMeshComponent * SplineMeshComponent) const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353689)

<a id="sym-1297530"></a>

## FSplineMeshComponentDescriptorBase::PostLoadFixup

Source/Runtime/Engine/Classes/Engine/SplineMeshComponentDescriptor.h, строка 34 · prototype

```
void FSplineMeshComponentDescriptorBase::PostLoadFixup(UObject * Loader)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353678)

<a id="sym-1297531"></a>

## FSplineMeshComponentDescriptorBase::operator !=

Source/Runtime/Engine/Classes/Engine/SplineMeshComponentDescriptor.h, строка 36 · prototype

```
bool FSplineMeshComponentDescriptorBase::operator !=(const FSplineMeshComponentDescriptorBase & Other) const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353679)

<a id="sym-1297532"></a>

## FSplineMeshComponentDescriptorBase::operator ==

Source/Runtime/Engine/Classes/Engine/SplineMeshComponentDescriptor.h, строка 37 · prototype

```
bool FSplineMeshComponentDescriptorBase::operator ==(const FSplineMeshComponentDescriptorBase & Other) const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353682)

<a id="sym-1297533"></a>

## GetTypeHash

Source/Runtime/Engine/Classes/Engine/SplineMeshComponentDescriptor.h, строка 39 · function

```
uint32 GetTypeHash(const FSplineMeshComponentDescriptorBase & Key)
```

Возвращает результат Key.GetTypeHash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает Key.GetTypeHash()
```

<a id="sym-1297534"></a>

## FSplineMeshComponentDescriptorBase::GetTypeHash

Source/Runtime/Engine/Classes/Engine/SplineMeshComponentDescriptor.h, строка 44 · function

```
uint32 FSplineMeshComponentDescriptorBase::GetTypeHash() const
```

AST · строки 44–51

```
46 Если (Hash == 0)
48   Вызывает ComputeHash()
50 Возвращает Hash
```

<a id="sym-1297535"></a>

## FSplineMeshComponentDescriptor::FSplineMeshComponentDescriptor

Source/Runtime/Engine/Classes/Engine/SplineMeshComponentDescriptor.h, строка 211 · prototype

```
FSplineMeshComponentDescriptor::FSplineMeshComponentDescriptor()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353662)

<a id="sym-1297536"></a>

## FSplineMeshComponentDescriptor::FSplineMeshComponentDescriptor

Source/Runtime/Engine/Classes/Engine/SplineMeshComponentDescriptor.h, строка 212 · prototype

```
FSplineMeshComponentDescriptor::FSplineMeshComponentDescriptor(const FSoftSplineMeshComponentDescriptor & Other)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353663)

<a id="sym-1297537"></a>

## FSplineMeshComponentDescriptor::~FSplineMeshComponentDescriptor

Source/Runtime/Engine/Classes/Engine/SplineMeshComponentDescriptor.h, строка 213 · prototype

```
FSplineMeshComponentDescriptor::~FSplineMeshComponentDescriptor()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353666)

<a id="sym-1297538"></a>

## FSplineMeshComponentDescriptor::CreateFrom

Source/Runtime/Engine/Classes/Engine/SplineMeshComponentDescriptor.h, строка 214 · prototype

```
FSplineMeshComponentDescriptor FSplineMeshComponentDescriptor::CreateFrom(const TSubclassOf<UStaticMeshComponent> & ComponentClass)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353672)

<a id="sym-1297539"></a>

## FSplineMeshComponentDescriptor::InitFrom

Source/Runtime/Engine/Classes/Engine/SplineMeshComponentDescriptor.h, строка 216 · prototype

```
void FSplineMeshComponentDescriptor::InitFrom(const UStaticMeshComponent * Component,bool bInitBodyInstance=true)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353674)

<a id="sym-1297540"></a>

## FSplineMeshComponentDescriptor::ComputeHash

Source/Runtime/Engine/Classes/Engine/SplineMeshComponentDescriptor.h, строка 217 · prototype

```
uint32 FSplineMeshComponentDescriptor::ComputeHash() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353686)

<a id="sym-1297541"></a>

## FSplineMeshComponentDescriptor::InitComponent

Source/Runtime/Engine/Classes/Engine/SplineMeshComponentDescriptor.h, строка 218 · prototype

```
void FSplineMeshComponentDescriptor::InitComponent(USplineMeshComponent * SplineMeshComponent) const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353690)

<a id="sym-1297542"></a>

## FSplineMeshComponentDescriptor::operator !=

Source/Runtime/Engine/Classes/Engine/SplineMeshComponentDescriptor.h, строка 220 · prototype

```
bool FSplineMeshComponentDescriptor::operator !=(const FSplineMeshComponentDescriptor & Other) const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353680)

<a id="sym-1297543"></a>

## FSplineMeshComponentDescriptor::operator ==

Source/Runtime/Engine/Classes/Engine/SplineMeshComponentDescriptor.h, строка 221 · prototype

```
bool FSplineMeshComponentDescriptor::operator ==(const FSplineMeshComponentDescriptor & Other) const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353683)

<a id="sym-1297544"></a>

## operator <

Source/Runtime/Engine/Classes/Engine/SplineMeshComponentDescriptor.h, строка 223 · function

```
bool operator <(const FSplineMeshComponentDescriptor & Lhs,const FSplineMeshComponentDescriptor & Rhs)
```

Результат определяет оператор < для левого операнда Lhs.Hash и правого операнда Rhs.Hash.

AST · строки 223–226

```
225 Возвращает Lhs.Hash < Rhs.Hash
```

<a id="sym-1297545"></a>

## FSoftSplineMeshComponentDescriptor::FSoftSplineMeshComponentDescriptor

Source/Runtime/Engine/Classes/Engine/SplineMeshComponentDescriptor.h, строка 247 · prototype

```
FSoftSplineMeshComponentDescriptor::FSoftSplineMeshComponentDescriptor()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353667)

<a id="sym-1297546"></a>

## FSoftSplineMeshComponentDescriptor::FSoftSplineMeshComponentDescriptor

Source/Runtime/Engine/Classes/Engine/SplineMeshComponentDescriptor.h, строка 248 · prototype

```
FSoftSplineMeshComponentDescriptor::FSoftSplineMeshComponentDescriptor(const FSplineMeshComponentDescriptor & Other)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353668)

<a id="sym-1297547"></a>

## FSoftSplineMeshComponentDescriptor::~FSoftSplineMeshComponentDescriptor

Source/Runtime/Engine/Classes/Engine/SplineMeshComponentDescriptor.h, строка 249 · prototype

```
FSoftSplineMeshComponentDescriptor::~FSoftSplineMeshComponentDescriptor()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353671)

<a id="sym-1297548"></a>

## FSoftSplineMeshComponentDescriptor::CreateFrom

Source/Runtime/Engine/Classes/Engine/SplineMeshComponentDescriptor.h, строка 250 · prototype

```
FSoftSplineMeshComponentDescriptor FSoftSplineMeshComponentDescriptor::CreateFrom(const TSubclassOf<UStaticMeshComponent> & ComponentClass)
```

Реализация для этой записи пока не установлена.

<a id="sym-1297549"></a>

## FSoftSplineMeshComponentDescriptor::InitFrom

Source/Runtime/Engine/Classes/Engine/SplineMeshComponentDescriptor.h, строка 252 · prototype

```
void FSoftSplineMeshComponentDescriptor::InitFrom(const UStaticMeshComponent * Component,bool bInitBodyInstance=true)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353675)

<a id="sym-1297550"></a>

## FSoftSplineMeshComponentDescriptor::ComputeHash

Source/Runtime/Engine/Classes/Engine/SplineMeshComponentDescriptor.h, строка 253 · prototype

```
uint32 FSoftSplineMeshComponentDescriptor::ComputeHash() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353687)

<a id="sym-1297551"></a>

## FSoftSplineMeshComponentDescriptor::InitComponent

Source/Runtime/Engine/Classes/Engine/SplineMeshComponentDescriptor.h, строка 254 · prototype

```
void FSoftSplineMeshComponentDescriptor::InitComponent(USplineMeshComponent * SplineMeshComponent) const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353692)

<a id="sym-1297552"></a>

## FSoftSplineMeshComponentDescriptor::operator !=

Source/Runtime/Engine/Classes/Engine/SplineMeshComponentDescriptor.h, строка 256 · prototype

```
bool FSoftSplineMeshComponentDescriptor::operator !=(const FSoftSplineMeshComponentDescriptor & Other) const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353681)

<a id="sym-1297553"></a>

## FSoftSplineMeshComponentDescriptor::operator ==

Source/Runtime/Engine/Classes/Engine/SplineMeshComponentDescriptor.h, строка 257 · prototype

```
bool FSoftSplineMeshComponentDescriptor::operator ==(const FSoftSplineMeshComponentDescriptor & Other) const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353684)

<a id="sym-1297554"></a>

## operator <

Source/Runtime/Engine/Classes/Engine/SplineMeshComponentDescriptor.h, строка 259 · function

```
bool operator <(const FSoftSplineMeshComponentDescriptor & Lhs,const FSoftSplineMeshComponentDescriptor & Rhs)
```

Результат определяет оператор < для левого операнда Lhs.Hash и правого операнда Rhs.Hash.

AST · строки 259–262

```
261 Возвращает Lhs.Hash < Rhs.Hash
```

<a id="sym-1297555"></a>

## ASpotLight::SetInnerConeAngle

Source/Runtime/Engine/Classes/Engine/SpotLight.h, строка 28 · prototype

```
void ASpotLight::SetInnerConeAngle(float NewInnerConeAngle)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353758)

Комментарий исходника

```
BEGIN DEPRECATED (use component functions now in level script)
```

<a id="sym-1297556"></a>

## ASpotLight::SetOuterConeAngle

Source/Runtime/Engine/Classes/Engine/SpotLight.h, строка 30 · prototype

```
void ASpotLight::SetOuterConeAngle(float NewOuterConeAngle)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353759)

<a id="sym-1297557"></a>

## ASpotLight::EditorApplyScale

Source/Runtime/Engine/Classes/Engine/SpotLight.h, строка 39 · prototype

```
void ASpotLight::EditorApplyScale(const FVector & DeltaScale,const FVector * PivotLocation,bool bAltDown,bool bShiftDown,bool bCtrlDown)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353760)

Комментарий исходника

```
~ Begin AActor Interface.
```

<a id="sym-1297558"></a>

## ASpotLight::PostLoad

Source/Runtime/Engine/Classes/Engine/SpotLight.h, строка 44 · prototype

```
void ASpotLight::PostLoad()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353756)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1297559"></a>

## ASpotLight::LoadedFromAnotherClass

Source/Runtime/Engine/Classes/Engine/SpotLight.h, строка 46 · prototype

```
void ASpotLight::LoadedFromAnotherClass(const FName & OldClassName)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353757)

<a id="sym-1297560"></a>

## ASpotLight::PostEditChangeProperty

Source/Runtime/Engine/Classes/Engine/SpotLight.h, строка 47 · prototype

```
void ASpotLight::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353761)

<a id="sym-1297561"></a>

## ASpotLight::GetArrowComponent

Source/Runtime/Engine/Classes/Engine/SpotLight.h, строка 55 · function

```
class:UArrowComponent * ASpotLight::GetArrowComponent() const
```

AST · строки 55–55

```
55 Возвращает ArrowComponent
```

<a id="sym-1297562"></a>

## FRK4SpringConstants::FRK4SpringConstants

Source/Runtime/Engine/Classes/Engine/SpringInterpolator.h, строка 14 · function

```
FRK4SpringConstants::FRK4SpringConstants()
```

AST · строки 14–17

```
15 Инициализирует — : SpringStiffness(1.f) , DampingConstant(1.f)
17 Пустое тело функции.
```

<a id="sym-1297563"></a>

## FRK4SpringConstants::FRK4SpringConstants

Source/Runtime/Engine/Classes/Engine/SpringInterpolator.h, строка 19 · function

```
FRK4SpringConstants::FRK4SpringConstants(float InSpringStiffness,float InDampingConstant)
```

AST · строки 19–22

```
20 Инициализирует — : SpringStiffness(InSpringStiffness) , DampingConstant(InDampingConstant)
22 Пустое тело функции.
```

<a id="sym-1297564"></a>

## RK4Integrator::FRK4State::FRK4State

Source/Runtime/Engine/Classes/Engine/SpringInterpolator.h, строка 34 · function

```
RK4Integrator::FRK4State::FRK4State()
```

AST · строки 34–37

```
35 Инициализирует — : Position(T(0.f)) , Velocity(T(0.f))
37 Пустое тело функции.
```

<a id="sym-1297565"></a>

## RK4Integrator::FRK4State::FRK4State

Source/Runtime/Engine/Classes/Engine/SpringInterpolator.h, строка 39 · function

```
RK4Integrator::FRK4State::FRK4State(T InPosition,T InVelocity)
```

AST · строки 39–42

```
40 Инициализирует — : Position(InPosition) , Velocity(InVelocity)
42 Пустое тело функции.
```

<a id="sym-1297566"></a>

## RK4Integrator::FRK4StateDerivative::FRK4StateDerivative

Source/Runtime/Engine/Classes/Engine/SpringInterpolator.h, строка 51 · function

```
RK4Integrator::FRK4StateDerivative::FRK4StateDerivative()
```

AST · строки 51–54

```
52 Инициализирует — : Velocity(T(0.f)) , Acceleration(T(0.f))
54 Пустое тело функции.
```

<a id="sym-1297567"></a>

## RK4Integrator::FRK4StateDerivative::FRK4StateDerivative

Source/Runtime/Engine/Classes/Engine/SpringInterpolator.h, строка 56 · function

```
RK4Integrator::FRK4StateDerivative::FRK4StateDerivative(T InVelocity,T InAcceleration)
```

AST · строки 56–59

```
57 Инициализирует — : Velocity(InVelocity) , Acceleration(InAcceleration)
59 Пустое тело функции.
```

<a id="sym-1297568"></a>

## RK4Integrator::Accelerate

Source/Runtime/Engine/Classes/Engine/SpringInterpolator.h, строка 63 · function

```
T RK4Integrator::Accelerate(const FRK4State<T> & InCurrentState,const T & InTargetPosition,const FRK4SpringConstants & InSpringConstants)
```

AST · строки 63–66

```
65 Возвращает (InTargetPosition - InCurrentState.Position) * InSpringConstants.SpringStiffness - InCurrentState.Velocity * InSpringConstants.DampingConstant
```

<a id="sym-1297569"></a>

## RK4Integrator::Evaluate

Source/Runtime/Engine/Classes/Engine/SpringInterpolator.h, строка 69 · function

```
FRK4StateDerivative<T> RK4Integrator::Evaluate(const FRK4State<T> & InCurrentState,const FRK4StateDerivative<T> & InDerivativeState,const T & InTargetPosition,const FRK4SpringConstants & InSpringConstants,const float & InDeltaTime)
```

AST · строки 69–80

```
71 Объявляет — FRK4State<T> NewState;
72 Записывает в NewState.Position значение InCurrentState.Position + InDerivativeState.Velocity * InDeltaTime
73 Записывает в NewState.Velocity значение InCurrentState.Velocity + InDerivativeState.Acceleration * InDeltaTime
75 Объявляет — FRK4StateDerivative<T> NewStateDerivative;
76 Записывает в NewStateDerivative.Velocity значение NewState.Velocity
77 Записывает в NewStateDerivative.Acceleration значение RK4Integrator::Accelerate(NewState, InTargetPosition, InSpringConstants)
79 Возвращает NewStateDerivative
```

<a id="sym-1297570"></a>

## RK4Integrator::Integrate

Source/Runtime/Engine/Classes/Engine/SpringInterpolator.h, строка 83 · function

```
void RK4Integrator::Integrate(FRK4State<T> & InCurrentState,const T & InTargetPosition,const FRK4SpringConstants & InSpringConstants,const float & InDeltaTime)
```

AST · строки 83–96

```
85 Объявляет — const FRK4StateDerivative<T> z = FRK4StateDerivative<T>();
86 Объявляет — const FRK4StateDerivative<T> a = Evaluate(InCurrentState, z, InTargetPosition, InSpringConstants, 0.f);
87 Объявляет — const FRK4StateDerivative<T> b = Evaluate(InCurrentState, a, InTargetPosition, InSpringConstants, InDeltaTime*0.5f);
88 Объявляет — const FRK4StateDerivative<T> c = Evaluate(InCurrentState, b, InTargetPosition, InSpringConstants, InDeltaTime*0.5f);
89 Объявляет — const FRK4StateDerivative<T> d = Evaluate(InCurrentState, c, InTargetPosition, InSpringConstants, InDeltaTime);
91 Объявляет — const T Velocity = (1.0f / 6.0f) * (a.Velocity + 2.0f*(b.Velocity + c.Velocity) + d.Velocity);
92 Объявляет — const T Acceleration = (1.0f / 6.0f) * (a.Acceleration + 2.0f*(b.Acceleration + c.Acceleration) + d.Acceleration);
94 Обновляет InCurrentState.Position операцией += с Velocity * InDeltaTime
95 Обновляет InCurrentState.Velocity операцией += с Acceleration * InDeltaTime
```

<a id="sym-1297571"></a>

## FRK4SpringInterpolatorUtils::IsValidValue

Source/Runtime/Engine/Classes/Engine/SpringInterpolator.h, строка 111 · function

```
bool FRK4SpringInterpolatorUtils::IsValidValue(float Value,float MaxAbsoluteValue=RK4_SPRING_INTERPOLATOR_MAX_VALUE)
```

AST · строки 111–114

```
113 Возвращает FMath::Abs(Value) < MaxAbsoluteValue
```

<a id="sym-1297572"></a>

## FRK4SpringInterpolatorUtils::IsValidValue

Source/Runtime/Engine/Classes/Engine/SpringInterpolator.h, строка 116 · function

```
bool FRK4SpringInterpolatorUtils::IsValidValue(FVector Value,float MaxAbsoluteValue=RK4_SPRING_INTERPOLATOR_MAX_VALUE)
```

AST · строки 116–119

```
118 Возвращает Value.GetAbsMax() < MaxAbsoluteValue
```

<a id="sym-1297573"></a>

## FRK4SpringInterpolatorUtils::AreEqual

Source/Runtime/Engine/Classes/Engine/SpringInterpolator.h, строка 121 · function

```
bool FRK4SpringInterpolatorUtils::AreEqual(float A,float B,float ErrorTolerance=UE_KINDA_SMALL_NUMBER)
```

Возвращает результат FMath::IsNearlyEqual с аргументами A, B, ErrorTolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–124

```
123 Возвращает FMath::IsNearlyEqual(A, B, ErrorTolerance)
```

<a id="sym-1297574"></a>

## FRK4SpringInterpolatorUtils::AreEqual

Source/Runtime/Engine/Classes/Engine/SpringInterpolator.h, строка 126 · function

```
bool FRK4SpringInterpolatorUtils::AreEqual(FVector A,FVector B,float ErrorTolerance=UE_KINDA_SMALL_NUMBER)
```

Возвращает результат A.Equals с аргументами B, ErrorTolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–129

```
128 Возвращает A.Equals(B, ErrorTolerance)
```

<a id="sym-1297575"></a>

## FRK4SpringInterpolator::FRK4SpringInterpolator

Source/Runtime/Engine/Classes/Engine/SpringInterpolator.h, строка 148 · function

```
FRK4SpringInterpolator::FRK4SpringInterpolator(float InSpringStiffness=1.f,float InDampeningRatio=1.f)
```

AST · строки 148–155

```
149 Инициализирует — : StiffnessConstant(InSpringStiffness) , DampeningRatio(InDampeningRatio) , bIsInitialized(false) , bIsInMotion(false) , TimeRemaining(0.f) , LastPosition(0.f)
155 Пустое тело функции.
```

<a id="sym-1297576"></a>

## FRK4SpringInterpolator::SetDefaultSpringConstants

Source/Runtime/Engine/Classes/Engine/SpringInterpolator.h, строка 158 · function

```
void FRK4SpringInterpolator::SetDefaultSpringConstants(const float & InSpringStiffness,const float & InDampeningRatio=1.f)
```

AST · строки 158–162

```
160 Записывает в StiffnessConstant значение InSpringStiffness
161 Записывает в DampeningRatio значение InDampeningRatio
```

<a id="sym-1297577"></a>

## FRK4SpringInterpolator::SetSpringConstants

Source/Runtime/Engine/Classes/Engine/SpringInterpolator.h, строка 165 · function

```
void FRK4SpringInterpolator::SetSpringConstants(const float & InSpringStiffness,const float & InDampeningRatio=1.f)
```

AST · строки 165–170

```
167 Записывает в SpringConstants.SpringStiffness значение InSpringStiffness
168 Записывает в SpringConstants.DampingConstant значение InDampeningRatio * 2.f * FMath::Sqrt(InSpringStiffness)
169 Записывает в bIsInitialized значение true
```

<a id="sym-1297578"></a>

## FRK4SpringInterpolator::GetDefaultStiffnessConstant

Source/Runtime/Engine/Classes/Engine/SpringInterpolator.h, строка 172 · function

```
float FRK4SpringInterpolator::GetDefaultStiffnessConstant() const
```

AST · строки 172–175

```
174 Возвращает StiffnessConstant
```

<a id="sym-1297579"></a>

## FRK4SpringInterpolator::IsInMotion

Source/Runtime/Engine/Classes/Engine/SpringInterpolator.h, строка 177 · function

```
bool FRK4SpringInterpolator::IsInMotion() const
```

AST · строки 177–180

```
179 Возвращает bIsInMotion
```

<a id="sym-1297580"></a>

## FRK4SpringInterpolator::GetPosition

Source/Runtime/Engine/Classes/Engine/SpringInterpolator.h, строка 182 · function

```
T FRK4SpringInterpolator::GetPosition() const
```

AST · строки 182–185

```
184 Возвращает State.Position
```

<a id="sym-1297581"></a>

## FRK4SpringInterpolator::SetPosition

Source/Runtime/Engine/Classes/Engine/SpringInterpolator.h, строка 187 · function

```
void FRK4SpringInterpolator::SetPosition(const T & NewPosition)
```

Выполняет присваивание State.Position из NewPosition. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 187–190

```
189 Записывает в State.Position значение NewPosition
```

<a id="sym-1297582"></a>

## FRK4SpringInterpolator::OffsetPosition

Source/Runtime/Engine/Classes/Engine/SpringInterpolator.h, строка 192 · function

```
void FRK4SpringInterpolator::OffsetPosition(const T & Offset)
```

AST · строки 192–195

```
194 Обновляет State.Position операцией += с Offset
```

<a id="sym-1297583"></a>

## FRK4SpringInterpolator::GetLastDeltaPosition

Source/Runtime/Engine/Classes/Engine/SpringInterpolator.h, строка 197 · function

```
T FRK4SpringInterpolator::GetLastDeltaPosition() const
```

AST · строки 197–200

```
199 Возвращает (State.Position - LastPosition)
```

<a id="sym-1297584"></a>

## FRK4SpringInterpolator::GetVelocity

Source/Runtime/Engine/Classes/Engine/SpringInterpolator.h, строка 202 · function

```
T FRK4SpringInterpolator::GetVelocity() const
```

AST · строки 202–205

```
204 Возвращает State.Velocity
```

<a id="sym-1297585"></a>

## FRK4SpringInterpolator::SetVelocity

Source/Runtime/Engine/Classes/Engine/SpringInterpolator.h, строка 207 · function

```
void FRK4SpringInterpolator::SetVelocity(const T & NewVelocity)
```

AST · строки 207–211

```
209 Записывает в State.Velocity значение NewVelocity
210 Записывает в bIsInMotion значение bIsInMotion || !IsVelocityZero()
```

<a id="sym-1297586"></a>

## FRK4SpringInterpolator::OffsetVelocity

Source/Runtime/Engine/Classes/Engine/SpringInterpolator.h, строка 213 · function

```
void FRK4SpringInterpolator::OffsetVelocity(const T & Offset)
```

Передаёт управление SetVelocity с аргументами State.Velocity + Offset. Сам вызов записан как отдельная инструкция.

AST · строки 213–216

```
215 Вызывает SetVelocity(State.Velocity + Offset)
```

<a id="sym-1297587"></a>

## FRK4SpringInterpolator::IsPositionEqualTo

Source/Runtime/Engine/Classes/Engine/SpringInterpolator.h, строка 218 · function

```
bool FRK4SpringInterpolator::IsPositionEqualTo(const T & OtherPosition) const
```

AST · строки 218–221

```
220 Возвращает FRK4SpringInterpolatorUtils::AreEqual(GetPosition(), OtherPosition, RK4_SPRING_INTERPOLATOR_POSITION_TOLERANCE)
```

<a id="sym-1297588"></a>

## FRK4SpringInterpolator::IsVelocityZero

Source/Runtime/Engine/Classes/Engine/SpringInterpolator.h, строка 223 · function

```
bool FRK4SpringInterpolator::IsVelocityZero() const
```

AST · строки 223–226

```
225 Возвращает FRK4SpringInterpolatorUtils::AreEqual(GetVelocity(), T(0.f), RK4_SPRING_INTERPOLATOR_VELOCITY_TOLERANCE)
```

<a id="sym-1297589"></a>

## FRK4SpringInterpolator::Reset

Source/Runtime/Engine/Classes/Engine/SpringInterpolator.h, строка 228 · function

```
void FRK4SpringInterpolator::Reset(const T & DefaultPosition=T (0.f))
```

AST · строки 228–234

```
230 Записывает в State.Position значение DefaultPosition
231 Записывает в State.Velocity значение T(0.f)
232 Записывает в bIsInMotion значение false
233 Записывает в TimeRemaining значение 0.f
```

<a id="sym-1297590"></a>

## FRK4SpringInterpolator::Update

Source/Runtime/Engine/Classes/Engine/SpringInterpolator.h, строка 236 · function

```
T FRK4SpringInterpolator::Update(const T & InTargetPosition,const float & InDeltaTime)
```

AST · строки 236–281

```
238 Если (InDeltaTime > 0.f)
240   Записывает в LastPosition значение State.Position
241   Записывает в bIsInMotion значение bIsInMotion || !IsPositionEqualTo(InTargetPosition)
242   Если (bIsInMotion)
244     Если (!bIsInitialized)
246       Вызывает SetSpringConstants(StiffnessConstant, DampeningRatio)
247       Записывает в bIsInitialized значение true
250     Записывает в TimeRemaining значение FMath::Min(TimeRemaining + InDeltaTime, 0.1f)
252     Объявляет — const float StepTime = 1.f / FMath::Max(RK4_SPRING_INTERPOLATOR_UPDATE_RATE, 1.f);
254     Объявляет — int32 NumIterations = FMath::Min(FMath::TruncToInt(TimeRemaining / StepTime), RK4_SPRING_INTERPOLATOR_MAX_ITER);
255     Обновляет TimeRemaining операцией -= с float(NumIterations) * StepTime
257     Цикл с условием — while (NumIterations-- > 0)
259       Вызывает RK4Integrator::Integrate(State, InTargetPosition, SpringConstants, StepTime)
263     Если ((TimeRemaining > 0.f) && (TimeRemaining < StepTime))
265       Вызывает RK4Integrator::Integrate(State, InTargetPosition, SpringConstants, TimeRemaining)
266       Записывает в TimeRemaining значение 0.f
269     Объявляет — const bool bReachedPosition = IsPositionEqualTo(InTargetPosition);
270     Объявляет — const bool bVelocityIsZero = IsVelocityZero();
271     Если ((bReachedPosition && bVelocityIsZero) || !FRK4SpringInterpolatorUtils::IsValidValue(State.Velocity) || !FRK4SpringInterpolatorUtils::IsValidValue(State.Position))
275       Вызывает Reset(InTargetPosition)
280 Возвращает State.Position
```

<a id="sym-1297591"></a>

## FRK4SpringInterpolator::Update

Source/Runtime/Engine/Classes/Engine/SpringInterpolator.h, строка 283 · function

```
T FRK4SpringInterpolator::Update(const T & InNewPosition,const T & InTargetPosition,const float & InDeltaTime)
```

AST · строки 283–287

```
285 Вызывает SetPosition(InNewPosition)
286 Возвращает Update(InTargetPosition, InDeltaTime)
```

<a id="sym-1297592"></a>

## FFloatRK4SpringInterpolator::FFloatRK4SpringInterpolator

Source/Runtime/Engine/Classes/Engine/SpringInterpolator.h, строка 296 · function

```
FFloatRK4SpringInterpolator::FFloatRK4SpringInterpolator()
```

AST · строки 296–298

```
297 Инициализирует — : Super()
298 Пустое тело функции.
```

<a id="sym-1297593"></a>

## FFloatRK4SpringInterpolator::FFloatRK4SpringInterpolator

Source/Runtime/Engine/Classes/Engine/SpringInterpolator.h, строка 300 · function

```
FFloatRK4SpringInterpolator::FFloatRK4SpringInterpolator(const Super & Other)
```

AST · строки 300–302

```
301 Инициализирует — : Super(Other)
302 Пустое тело функции.
```

<a id="sym-1297594"></a>

## FVectorRK4SpringInterpolator::FVectorRK4SpringInterpolator

Source/Runtime/Engine/Classes/Engine/SpringInterpolator.h, строка 311 · function

```
FVectorRK4SpringInterpolator::FVectorRK4SpringInterpolator()
```

AST · строки 311–313

```
312 Инициализирует — : Super()
313 Пустое тело функции.
```

<a id="sym-1297595"></a>

## FVectorRK4SpringInterpolator::FVectorRK4SpringInterpolator

Source/Runtime/Engine/Classes/Engine/SpringInterpolator.h, строка 315 · function

```
FVectorRK4SpringInterpolator::FVectorRK4SpringInterpolator(const Super & Other)
```

AST · строки 315–317

```
316 Инициализирует — : Super(Other)
317 Пустое тело функции.
```

<a id="sym-1297596"></a>

## ToString

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 76 · function

```
const TCHAR * ToString(EStaticMeshAsyncProperties Value)
```

AST · строки 76–125

```
78 Выбор ветви — switch (Value)
80   Ветка EStaticMeshAsyncProperties::None
81     Возвращает TEXT("None")
82   Ветка EStaticMeshAsyncProperties::RenderData
83     Возвращает TEXT("RenderData")
84   Ветка EStaticMeshAsyncProperties::SourceModels
85     Возвращает TEXT("SourceModels")
86   Ветка EStaticMeshAsyncProperties::SectionInfoMap
87     Возвращает TEXT("SectionInfoMap")
88   Ветка EStaticMeshAsyncProperties::OriginalSectionInfoMap
89     Возвращает TEXT("OriginalSectionInfoMap")
90   Ветка EStaticMeshAsyncProperties::NavCollision
91     Возвращает TEXT("NavCollision")
92   Ветка EStaticMeshAsyncProperties::LightmapUVVersion
93     Возвращает TEXT("LightmapUVVersion")
94   Ветка EStaticMeshAsyncProperties::BodySetup
95     Возвращает TEXT("BodySetup")
96   Ветка EStaticMeshAsyncProperties::LightingGuid
97     Возвращает TEXT("LightingGuid")
98   Ветка EStaticMeshAsyncProperties::ExtendedBounds
99     Возвращает TEXT("ExtendedBounds")
100   Ветка EStaticMeshAsyncProperties::NegativeBoundsExtension
101     Возвращает TEXT("NegativeBoundsExtension")
102   Ветка EStaticMeshAsyncProperties::PositiveBoundsExtension
103     Возвращает TEXT("PositiveBoundsExtension")
104   Ветка EStaticMeshAsyncProperties::StaticMaterials
105     Возвращает TEXT("StaticMaterials")
106   Ветка EStaticMeshAsyncProperties::LightmapUVDensity
107     Возвращает TEXT("LightmapUVDensity")
108   Ветка EStaticMeshAsyncProperties::IsBuiltAtRuntime
109     Возвращает TEXT("IsBuiltAtRuntime")
110   Ветка EStaticMeshAsyncProperties::MinLOD
111     Возвращает TEXT("MinLOD")
112   Ветка EStaticMeshAsyncProperties::LightMapCoordinateIndex
113     Возвращает TEXT("LightMapCoordinateIndex")
114   Ветка EStaticMeshAsyncProperties::LightMapResolution
115     Возвращает TEXT("LightMapResolution")
116   Ветка EStaticMeshAsyncProperties::HiResSourceModel
117     Возвращает TEXT("HiResSourceModel")
118   Ветка EStaticMeshAsyncProperties::UseLegacyTangentScaling
119     Возвращает TEXT("UseLegacyTangentScaling")
120   Ветка EStaticMeshAsyncProperties::All
121   Ветка default
122     Вызывает check(false)
123     Возвращает TEXT("Unknown")
```

<a id="sym-1297597"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 127 · prototype

```
ENUM_CLASS_FLAGS(EStaticMeshAsyncProperties)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1297598"></a>

## FStaticMeshAsyncBuildScope::FStaticMeshAsyncBuildScope

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 138 · function

```
FStaticMeshAsyncBuildScope::FStaticMeshAsyncBuildScope(const UStaticMesh * StaticMesh)
```

AST · строки 138–142

```
140 Записывает в PreviousScope значение StaticMeshBeingAsyncCompiled
141 Записывает в StaticMeshBeingAsyncCompiled значение StaticMesh
```

<a id="sym-1297599"></a>

## FStaticMeshAsyncBuildScope::~FStaticMeshAsyncBuildScope

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 144 · function

```
FStaticMeshAsyncBuildScope::~FStaticMeshAsyncBuildScope()
```

AST · строки 144–148

```
146 Вызывает check(StaticMeshBeingAsyncCompiled)
147 Записывает в StaticMeshBeingAsyncCompiled значение PreviousScope
```

<a id="sym-1297600"></a>

## FStaticMeshAsyncBuildScope::ShouldWaitOnLockedProperties

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 150 · function

```
bool FStaticMeshAsyncBuildScope::ShouldWaitOnLockedProperties(const UStaticMesh * StaticMesh)
```

Результат определяет оператор != для левого операнда StaticMeshBeingAsyncCompiled и правого операнда StaticMesh.

AST · строки 150–153

```
152 Возвращает StaticMeshBeingAsyncCompiled != StaticMesh
```

<a id="sym-1297601"></a>

## FStaticMeshAsyncBuildWorker::FStaticMeshAsyncBuildWorker

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 172 · function

```
FStaticMeshAsyncBuildWorker::FStaticMeshAsyncBuildWorker(UStaticMesh * InStaticMesh,TUniquePtr<FStaticMeshBuildContext> && InBuildContext)
```

AST · строки 172–179

```
175 Инициализирует — : StaticMesh(InStaticMesh) , PostLoadContext(nullptr) , BuildContext(MoveTemp(InBuildContext))
178 Пустое тело функции.
```

<a id="sym-1297602"></a>

## FStaticMeshAsyncBuildWorker::FStaticMeshAsyncBuildWorker

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 182 · function

```
FStaticMeshAsyncBuildWorker::FStaticMeshAsyncBuildWorker(UStaticMesh * InStaticMesh,TUniquePtr<FStaticMeshPostLoadContext> && InPostLoadContext)
```

AST · строки 182–189

```
185 Инициализирует — : StaticMesh(InStaticMesh) , PostLoadContext(MoveTemp(InPostLoadContext)) , BuildContext(nullptr)
188 Пустое тело функции.
```

<a id="sym-1297603"></a>

## FStaticMeshAsyncBuildWorker::MarkAsCanceled

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 191 · prototype

```
void FStaticMeshAsyncBuildWorker::MarkAsCanceled()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353800)

<a id="sym-1297604"></a>

## FStaticMeshAsyncBuildWorker::GetStatId

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 193 · function

```
TStatId FStaticMeshAsyncBuildWorker::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FStaticMeshAsyncBuildWorker, STATGROUP_ThreadPoolAsyncTasks. Сам вызов записан как отдельная инструкция.

AST · строки 193–196

```
195 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FStaticMeshAsyncBuildWorker, STATGROUP_ThreadPoolAsyncTasks)
```

<a id="sym-1297605"></a>

## FStaticMeshAsyncBuildWorker::DoWork

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 198 · prototype

```
void FStaticMeshAsyncBuildWorker::DoWork()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353799)

<a id="sym-1297606"></a>

## FStaticMeshAsyncBuildTask::FStaticMeshAsyncBuildTask

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 203 · function

```
FStaticMeshAsyncBuildTask::FStaticMeshAsyncBuildTask(UStaticMesh * InStaticMesh,TUniquePtr<FStaticMeshPostLoadContext> && InPostLoadContext)
```

AST · строки 203–209

```
206 Инициализирует — : FAsyncTask<FStaticMeshAsyncBuildWorker>(InStaticMesh, MoveTemp(InPostLoadContext)) , StaticMesh(InStaticMesh)
208 Пустое тело функции.
```

<a id="sym-1297607"></a>

## FStaticMeshAsyncBuildTask::FStaticMeshAsyncBuildTask

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 211 · function

```
FStaticMeshAsyncBuildTask::FStaticMeshAsyncBuildTask(UStaticMesh * InStaticMesh,TUniquePtr<FStaticMeshBuildContext> && InBuildContext)
```

AST · строки 211–217

```
214 Инициализирует — : FAsyncTask<FStaticMeshAsyncBuildWorker>(InStaticMesh, MoveTemp(InBuildContext)) , StaticMesh(InStaticMesh)
216 Пустое тело функции.
```

<a id="sym-1297608"></a>

## FStaticMeshOptimizationSettings::FStaticMeshOptimizationSettings

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 305 · function

```
FStaticMeshOptimizationSettings::FStaticMeshOptimizationSettings()
```

AST · строки 305–316

```
306 Инициализирует — : ReductionMethod( OT_MaxDeviation ) , NumOfTrianglesPercentage( 1.0f ) , MaxDeviationPercentage( 0.0f ) , WeldingThreshold( 0.1f ) , bRecalcNormals( true ) , NormalsThreshold( 60.0f ) , SilhouetteImportance( IL_Normal ) , TextureImportance( IL_Normal ) , ShadingImportance( IL_Normal )
315 Пустое тело функции.
```

<a id="sym-1297609"></a>

## operator <<

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 319 · function

```
FArchive & operator <<(FArchive & Ar,FStaticMeshOptimizationSettings & Settings)
```

Границы Ctags · строки 319–332

```
321 Операция — Ar << Settings.ReductionMethod
322 Операция — Ar << Settings.MaxDeviationPercentage
323 Операция — Ar << Settings.NumOfTrianglesPercentage
324 Операция — Ar << Settings.SilhouetteImportance
325 Операция — Ar << Settings.TextureImportance
326 Операция — Ar << Settings.ShadingImportance
327 Операция — Ar << Settings.bRecalcNormals
328 Операция — Ar << Settings.NormalsThreshold
329 Операция — Ar << Settings.WeldingThreshold
331 Возвращает Ar
```

<a id="sym-1297610"></a>

## FMeshSectionInfo::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 346 · prototype

```
FMeshSectionInfo::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1297611"></a>

## FMeshSectionInfo::FMeshSectionInfo

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 373 · function

```
FMeshSectionInfo::FMeshSectionInfo()
```

AST · строки 373–381

```
374 Инициализирует — : MaterialIndex(0) , bEnableCollision(true) , bCastShadow(true) , bVisibleInRayTracing(true) , bAffectDistanceFieldLighting(true) , bForceOpaque(false)
380 Пустое тело функции.
```

<a id="sym-1297612"></a>

## FMeshSectionInfo::FMeshSectionInfo

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 384 · function

```
FMeshSectionInfo::FMeshSectionInfo(int32 InMaterialIndex)
```

AST · строки 384–392

```
385 Инициализирует — : MaterialIndex(InMaterialIndex) , bEnableCollision(true) , bCastShadow(true) , bVisibleInRayTracing(true) , bAffectDistanceFieldLighting(true) , bForceOpaque(false)
391 Пустое тело функции.
```

<a id="sym-1297613"></a>

## FMeshSectionInfoMap::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 405 · prototype

```
FMeshSectionInfoMap::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1297614"></a>

## FMeshSectionInfoMap::Serialize

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 412 · prototype

```
void FMeshSectionInfoMap::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354017)

Комментарий исходника

```
Serialize.
```

<a id="sym-1297615"></a>

## FMeshSectionInfoMap::Clear

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 415 · prototype

```
void FMeshSectionInfoMap::Clear()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354008)

Комментарий исходника

```
Clears all entries in the map resetting everything to default.
```

<a id="sym-1297616"></a>

## FMeshSectionInfoMap::GetSectionNumber

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 418 · prototype

```
int32 FMeshSectionInfoMap::GetSectionNumber(int32 LODIndex) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354009)

Комментарий исходника

```
Get the number of section for a LOD.
```

<a id="sym-1297617"></a>

## FMeshSectionInfoMap::IsValidSection

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 421 · prototype

```
bool FMeshSectionInfoMap::IsValidSection(int32 LODIndex,int32 SectionIndex) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354010)

Комментарий исходника

```
Return true if the section exist, false otherwise.
```

<a id="sym-1297618"></a>

## FMeshSectionInfoMap::Get

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 424 · prototype

```
FMeshSectionInfo FMeshSectionInfoMap::Get(int32 LODIndex,int32 SectionIndex) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354011)

Комментарий исходника

```
Gets per-section settings for the specified LOD + section.
```

<a id="sym-1297619"></a>

## FMeshSectionInfoMap::Set

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 427 · prototype

```
void FMeshSectionInfoMap::Set(int32 LODIndex,int32 SectionIndex,FMeshSectionInfo Info)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354012)

Комментарий исходника

```
Sets per-section settings for the specified LOD + section.
```

<a id="sym-1297620"></a>

## FMeshSectionInfoMap::Remove

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 430 · prototype

```
void FMeshSectionInfoMap::Remove(int32 LODIndex,int32 SectionIndex)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354013)

Комментарий исходника

```
Resets per-section settings for the specified LOD + section to defaults.
```

<a id="sym-1297621"></a>

## FMeshSectionInfoMap::CopyFrom

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 433 · prototype

```
void FMeshSectionInfoMap::CopyFrom(const FMeshSectionInfoMap & Other)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354014)

Комментарий исходника

```
Copies per-section settings from the specified section info map.
```

<a id="sym-1297622"></a>

## FMeshSectionInfoMap::AnySectionHasCollision

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 436 · prototype

```
bool FMeshSectionInfoMap::AnySectionHasCollision(int32 LodIndex) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354015)

Комментарий исходника

```
Returns true if any section of the specified LOD has collision enabled.
```

<a id="sym-1297623"></a>

## FAssetEditorOrbitCameraPosition::FAssetEditorOrbitCameraPosition

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 444 · function

```
GENERATED_USTRUCT_BODY () FAssetEditorOrbitCameraPosition::FAssetEditorOrbitCameraPosition()
```

AST · строки 444–450

```
445 Инициализирует — : bIsSet(false) , CamOrbitPoint(ForceInitToZero) , CamOrbitZoom(ForceInitToZero) , CamOrbitRotation(ForceInitToZero)
449 Пустое тело функции.
```

<a id="sym-1297624"></a>

## FAssetEditorOrbitCameraPosition::FAssetEditorOrbitCameraPosition

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 452 · function

```
FAssetEditorOrbitCameraPosition::FAssetEditorOrbitCameraPosition(const FVector & InCamOrbitPoint,const FVector & InCamOrbitZoom,const FRotator & InCamOrbitRotation)
```

AST · строки 452–458

```
453 Инициализирует — : bIsSet(true) , CamOrbitPoint(InCamOrbitPoint) , CamOrbitZoom(InCamOrbitZoom) , CamOrbitRotation(InCamOrbitRotation)
457 Пустое тело функции.
```

<a id="sym-1297625"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 479 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnPreMeshBuild,class UStaticMesh *)
```

Явное объявление · строки 479–479

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPreMeshBuild,class UStaticMesh *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1297626"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 481 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnPostMeshBuild,class UStaticMesh *)
```

Явное объявление · строки 481–481

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPostMeshBuild,class UStaticMesh *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1297627"></a>

## FStaticMaterial::FStaticMaterial

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 490 · prototype

```
GENERATED_USTRUCT_BODY () FStaticMaterial::FStaticMaterial()
```

Реализация для этой записи пока не установлена.

<a id="sym-1297628"></a>

## FStaticMaterial::FStaticMaterial

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 492 · prototype

```
FStaticMaterial::FStaticMaterial(class UMaterialInterface * InMaterialInterface,FName InMaterialSlotName=NAME_None,FName InImportedMaterialSlotName=NAME_None,class UMaterialInterface * InOverlayMaterialInterface=nullptr)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353934)

<a id="sym-1297629"></a>

## FStaticMaterialMinimalInfo::FStaticMaterialMinimalInfo

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 530 · function

```
GENERATED_USTRUCT_BODY () FStaticMaterialMinimalInfo::FStaticMaterialMinimalInfo(FName InMaterialSlotName=NAME_None,FString InMaterialObjectPath=FString ())
```

AST · строки 530–532

```
531 Инициализирует — : MaterialSlotName(InMaterialSlotName), MaterialObjectPath(InMaterialObjectPath)
532 Пустое тело функции.
```

<a id="sym-1297630"></a>

## FMaterialRemapIndex::FMaterialRemapIndex

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 553 · function

```
GENERATED_USTRUCT_BODY () FMaterialRemapIndex::FMaterialRemapIndex()
```

Выполняет присваивание ImportVersionKey из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 553–556

```
555 Записывает в ImportVersionKey значение 0
```

<a id="sym-1297631"></a>

## FMaterialRemapIndex::FMaterialRemapIndex

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 558 · function

```
FMaterialRemapIndex::FMaterialRemapIndex(uint32 VersionKey,TArray<int32> RemapArray)
```

AST · строки 558–562

```
559 Инициализирует — : ImportVersionKey(VersionKey) , MaterialRemap(RemapArray)
561 Пустое тело функции.
```

<a id="sym-1297632"></a>

## UStaticMesh::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 608 · prototype

```
UStaticMesh::DECLARE_MULTICAST_DELEGATE_OneParam(FOnExtendedBoundsChanged,const FBoxSphereBounds &)
```

Явное объявление · строки 608–608

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnExtendedBoundsChanged,const FBoxSphereBounds &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1297633"></a>

## UStaticMesh::DECLARE_MULTICAST_DELEGATE

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 611 · prototype

```
UStaticMesh::DECLARE_MULTICAST_DELEGATE(FOnMeshChanged)
```

Явное объявление · строки 611–611

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMeshChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1297634"></a>

## UStaticMesh::~UStaticMesh

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 614 · prototype

```
UStaticMesh::~UStaticMesh()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353939)

<a id="sym-1297635"></a>

## UStaticMesh::AcquireAsyncProperty

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 622 · prototype

```
void UStaticMesh::AcquireAsyncProperty(EStaticMeshAsyncProperties AsyncProperties=EStaticMeshAsyncProperties::All)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354062)

<a id="sym-1297636"></a>

## UStaticMesh::ReleaseAsyncProperty

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 623 · prototype

```
void UStaticMesh::ReleaseAsyncProperty(EStaticMeshAsyncProperties AsyncProperties=EStaticMeshAsyncProperties::All)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354063)

<a id="sym-1297637"></a>

## UStaticMesh::WaitUntilAsyncPropertyReleased

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 624 · prototype

```
void UStaticMesh::WaitUntilAsyncPropertyReleased(EStaticMeshAsyncProperties AsyncProperties) const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353940)

<a id="sym-1297638"></a>

## UStaticMesh::IsCompiling

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 637 · function

```
bool UStaticMesh::IsCompiling() const
```

AST · строки 637–637

```
637 Возвращает AsyncTask != nullptr || LockedProperties.load(std::memory_order_relaxed) != 0
```

<a id="sym-1297639"></a>

## UStaticMesh::HasAnyDependenciesCompiling

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 638 · prototype

```
bool UStaticMesh::HasAnyDependenciesCompiling() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353942)

<a id="sym-1297640"></a>

## UStaticMesh::GetRenderData

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 644 · prototype

```
FStaticMeshRenderData * UStaticMesh::GetRenderData()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353943)

<a id="sym-1297641"></a>

## UStaticMesh::GetRenderData

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 645 · prototype

```
const FStaticMeshRenderData * UStaticMesh::GetRenderData() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353944)

<a id="sym-1297642"></a>

## UStaticMesh::SetRenderData

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 646 · prototype

```
void UStaticMesh::SetRenderData(TUniquePtr<class FStaticMeshRenderData> && InRenderData)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353945)

<a id="sym-1297643"></a>

## UStaticMesh::RequestUpdateCachedRenderState

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 648 · prototype

```
void UStaticMesh::RequestUpdateCachedRenderState() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353898)

<a id="sym-1297644"></a>

## UStaticMesh::SetLightmapUVVersion

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 664 · function

```
void UStaticMesh::SetLightmapUVVersion(int32 InLightmapUVVersion)
```

AST с фрагментами · строки 664–670

```
666 Вызывает WaitUntilAsyncPropertyReleased(EStaticMeshAsyncProperties::LightmapUVVersion)
667 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS LightmapUVVersion = InLightmapUVVersion;
669 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297645"></a>

## UStaticMesh::GetSectionInfoMapName

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 690 · function

```
FName UStaticMesh::GetSectionInfoMapName()
```

AST с фрагментами · строки 690–695

```
692 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return GET_MEMBER_NAME_CHECKED(UStaticMesh, SectionInfoMap);
694 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297646"></a>

## UStaticMesh::GetLightmapUVVersion

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 760 · function

```
int32 UStaticMesh::GetLightmapUVVersion() const
```

AST с фрагментами · строки 760–766

```
762 Вызывает WaitUntilAsyncPropertyReleased(EStaticMeshAsyncProperties::LightmapUVVersion)
763 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return LightmapUVVersion;
765 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297647"></a>

## UStaticMesh::GetLODGroup

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 770 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FName UStaticMesh::GetLODGroup() const
```

AST · строки 770–773

```
772 Возвращает LODGroup
```

<a id="sym-1297648"></a>

## UStaticMesh::SetLODGroup_Unsafe

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 775 · function

```
void UStaticMesh::SetLODGroup_Unsafe(FName InLODGroup)
```

Выполняет присваивание LODGroup из InLODGroup. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 775–778

```
777 Записывает в LODGroup значение InLODGroup
```

<a id="sym-1297649"></a>

## UStaticMesh::SetLODStreaming

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 780 · function

```
void UStaticMesh::SetLODStreaming(EStaticMeshLODStreaming InLODStreaming)
```

Выполняет присваивание LODStreaming из InLODStreaming. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 780–783

```
782 Записывает в LODStreaming значение InLODStreaming
```

<a id="sym-1297650"></a>

## UStaticMesh::GetLODGroupMemberName

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 785 · function

```
FName UStaticMesh::GetLODGroupMemberName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UStaticMesh, LODGroup. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 785–788

```
787 Возвращает GET_MEMBER_NAME_CHECKED(UStaticMesh, LODGroup)
```

<a id="sym-1297651"></a>

## UStaticMesh::GetNumStreamedLODs

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 790 · function

```
const FPerPlatformInt & UStaticMesh::GetNumStreamedLODs() const
```

Границы Ctags · строки 790–793

```
792 Возвращает NumStreamedLODs
```

<a id="sym-1297652"></a>

## UStaticMesh::GetNumStreamedLODs

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 795 · function

```
FPerPlatformInt & UStaticMesh::GetNumStreamedLODs()
```

Границы Ctags · строки 795–798

```
797 Возвращает NumStreamedLODs
```

<a id="sym-1297653"></a>

## UStaticMesh::GetImportVersion

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 800 · function

```
int32 UStaticMesh::GetImportVersion()
```

AST · строки 800–803

```
802 Возвращает ImportVersion
```

<a id="sym-1297654"></a>

## UStaticMesh::SetImportVersion

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 805 · function

```
void UStaticMesh::SetImportVersion(int32 Version)
```

Выполняет присваивание ImportVersion из Version. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 805–808

```
807 Записывает в ImportVersion значение Version
```

<a id="sym-1297655"></a>

## UStaticMesh::GetMaterialRemapIndexPerImportVersion

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 810 · function

```
const TArray<FMaterialRemapIndex> & UStaticMesh::GetMaterialRemapIndexPerImportVersion()
```

Границы Ctags · строки 810–813

```
812 Возвращает MaterialRemapIndexPerImportVersion
```

<a id="sym-1297656"></a>

## UStaticMesh::AddMaterialRemapIndex

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 815 · function

```
void UStaticMesh::AddMaterialRemapIndex(const FMaterialRemapIndex & Index)
```

Передаёт управление MaterialRemapIndexPerImportVersion.Add с аргументами Index. Сам вызов записан как отдельная инструкция.

AST · строки 815–818

```
817 Вызывает MaterialRemapIndexPerImportVersion.Add(Index)
```

<a id="sym-1297657"></a>

## UStaticMesh::GetAutoComputeLODScreenSize

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 820 · function

```
bool UStaticMesh::GetAutoComputeLODScreenSize() const
```

AST · строки 820–823

```
822 Возвращает bAutoComputeLODScreenSize
```

<a id="sym-1297658"></a>

## UStaticMesh::SetAutoComputeLODScreenSize

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 825 · function

```
void UStaticMesh::SetAutoComputeLODScreenSize(bool bShouldCompute)
```

Выполняет присваивание bAutoComputeLODScreenSize из bShouldCompute. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 825–828

```
827 Записывает в bAutoComputeLODScreenSize значение bShouldCompute
```

<a id="sym-1297659"></a>

## UStaticMesh::GetAutoComputeLODScreenSizeMemberName

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 830 · function

```
FName UStaticMesh::GetAutoComputeLODScreenSizeMemberName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UStaticMesh, bAutoComputeLODScreenSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 830–833

```
832 Возвращает GET_MEMBER_NAME_CHECKED(UStaticMesh, bAutoComputeLODScreenSize)
```

<a id="sym-1297660"></a>

## UStaticMesh::GetRequiresLODDistanceConversion

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 835 · function

```
bool UStaticMesh::GetRequiresLODDistanceConversion() const
```

AST · строки 835–838

```
837 Возвращает bRequiresLODDistanceConversion
```

<a id="sym-1297661"></a>

## UStaticMesh::SetRequiresLODDistanceConversion

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 840 · function

```
void UStaticMesh::SetRequiresLODDistanceConversion(bool bRequiresConversion)
```

Выполняет присваивание bRequiresLODDistanceConversion из bRequiresConversion. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 840–843

```
842 Записывает в bRequiresLODDistanceConversion значение bRequiresConversion
```

<a id="sym-1297662"></a>

## UStaticMesh::GetRequiresLODScreenSizeConversion

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 845 · function

```
bool UStaticMesh::GetRequiresLODScreenSizeConversion() const
```

AST · строки 845–848

```
847 Возвращает bRequiresLODScreenSizeConversion
```

<a id="sym-1297663"></a>

## UStaticMesh::SetRequiresLODScreenSizeConversion

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 850 · function

```
void UStaticMesh::SetRequiresLODScreenSizeConversion(bool bRequiresConversion)
```

Выполняет присваивание bRequiresLODScreenSizeConversion из bRequiresConversion. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 850–853

```
852 Записывает в bRequiresLODScreenSizeConversion значение bRequiresConversion
```

<a id="sym-1297664"></a>

## UStaticMesh::GetNaniteSettings

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 855 · function

```
const FMeshNaniteSettings & UStaticMesh::GetNaniteSettings() const
```

Границы Ctags · строки 855–858

```
857 Возвращает NaniteSettings
```

<a id="sym-1297665"></a>

## UStaticMesh::GetNaniteSettings

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 859 · function

```
FMeshNaniteSettings & UStaticMesh::GetNaniteSettings()
```

Границы Ctags · строки 859–862

```
861 Возвращает NaniteSettings
```

<a id="sym-1297666"></a>

## UStaticMesh::SetNaniteSettings

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 864 · function

```
void UStaticMesh::SetNaniteSettings(const FMeshNaniteSettings & Settings)
```

Выполняет присваивание NaniteSettings из Settings. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 864–867

```
866 Записывает в NaniteSettings значение Settings
```

<a id="sym-1297667"></a>

## UStaticMesh::GetNaniteSettingsMemberName

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 869 · function

```
FName UStaticMesh::GetNaniteSettingsMemberName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UStaticMesh, NaniteSettings. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 869–872

```
871 Возвращает GET_MEMBER_NAME_CHECKED(UStaticMesh, NaniteSettings)
```

<a id="sym-1297668"></a>

## UStaticMesh::NotifyNaniteSettingsChanged

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 874 · function

```
void UStaticMesh::NotifyNaniteSettingsChanged()
```

AST · строки 874–879

```
876 Объявляет — FProperty* ChangedProperty = FindFProperty<FProperty>(UStaticMesh::StaticClass(), GET_MEMBER_NAME_CHECKED(UStaticMesh, NaniteSettings));
877 Объявляет — FPropertyChangedEvent Event(ChangedProperty);
878 Вызывает PostEditChangeProperty(Event)
```

<a id="sym-1297669"></a>

## UStaticMesh::IsLODScreenSizeAutoComputed

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 886 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS bool UStaticMesh::IsLODScreenSizeAutoComputed() const
```

AST с фрагментами · строки 886–891

```
888 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return bAutoComputeLODScreenSize;
890 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297670"></a>

## UStaticMesh::IsMinLodQualityLevelEnable

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 895 · prototype

```
bool UStaticMesh::IsMinLodQualityLevelEnable() const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354147)

Комментарий исходника

```
Check the QualitLevel property is enabled for MinLod.
```

<a id="sym-1297671"></a>

## UStaticMesh::GetQualityLevelMinLODMemberName

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 902 · function

```
FName UStaticMesh::GetQualityLevelMinLODMemberName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UStaticMesh, MinQualityLevelLOD. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 902–905

```
904 Возвращает GET_MEMBER_NAME_CHECKED(UStaticMesh, MinQualityLevelLOD)
```

<a id="sym-1297672"></a>

## UStaticMesh::GetQualityLevelMinLOD

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 907 · function

```
const FPerQualityLevelInt & UStaticMesh::GetQualityLevelMinLOD() const
```

Границы Ctags · строки 907–910

```
909 Возвращает MinQualityLevelLOD
```

<a id="sym-1297673"></a>

## UStaticMesh::SetQualityLevelMinLOD

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 912 · function

```
void UStaticMesh::SetQualityLevelMinLOD(FPerQualityLevelInt InMinLOD)
```

AST · строки 912–915

```
914 Записывает в MinQualityLevelLOD значение MoveTemp(InMinLOD)
```

<a id="sym-1297674"></a>

## UStaticMesh::GetMinimumLODForQualityLevels

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 918 · function

```
void UStaticMesh::GetMinimumLODForQualityLevels(TMap<FName,int32> & QualityLevelMinimumLODs) const
```

AST · строки 918–926

```
920 Ветка препроцессора — #if WITH_EDITORONLY_DATA
921   Перебор — for (const TPair<int32, int32>& Pair : GetQualityLevelMinLOD().PerQuality)
923     Вызывает QualityLevelMinimumLODs.Add(QualityLevelProperty::QualityLevelToFName(Pair.Key), Pair.Value)
```

<a id="sym-1297675"></a>

## UStaticMesh::GetMinimumLODForQualityLevel

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 929 · function

```
int32 UStaticMesh::GetMinimumLODForQualityLevel(const FName & QualityLevel) const
```

AST · строки 929–939

```
931 Ветка препроцессора — #if WITH_EDITORONLY_DATA
932   Объявляет — int32 QualityLevelKey = QualityLevelProperty::FNameToQualityLevel(QualityLevel);
933   Если (const int32* Result = GetQualityLevelMinLOD().PerQuality.Find(QualityLevelKey))
935     Возвращает *Result
938 Возвращает INDEX_NONE
```

<a id="sym-1297676"></a>

## UStaticMesh::SetMinLODForQualityLevels

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 942 · function

```
void UStaticMesh::SetMinLODForQualityLevels(const TMap<EPerQualityLevels,int32> & QualityLevelMinimumLODs,int32 Default=-1)
```

AST · строки 942–949

```
944 Ветка препроцессора — #if WITH_EDITORONLY_DATA
945   Вызывает WaitUntilAsyncPropertyReleased(EStaticMeshAsyncProperties::MinLOD)
946   Записывает в MinQualityLevelLOD.PerQuality значение QualityLevelProperty::ConvertQualityLevelData(QualityLevelMinimumLODs)
947   Записывает в MinQualityLevelLOD.Default значение Default >= 0 ? Default : MinQualityLevelLOD.Default
```

<a id="sym-1297677"></a>

## UStaticMesh::GetMinLODForQualityLevels

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 952 · function

```
void UStaticMesh::GetMinLODForQualityLevels(TMap<EPerQualityLevels,int32> & QualityLevelMinimumLODs,int32 & Default) const
```

AST · строки 952–959

```
954 Ветка препроцессора — #if WITH_EDITORONLY_DATA
955   Вызывает WaitUntilAsyncPropertyReleased(EStaticMeshAsyncProperties::MinLOD)
956   Записывает в QualityLevelMinimumLODs значение QualityLevelProperty::ConvertQualityLevelData(MinQualityLevelLOD.PerQuality)
957   Записывает в Default значение MinQualityLevelLOD.Default
```

<a id="sym-1297678"></a>

## UStaticMesh::GetMinLODIdx

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 962 · prototype

```
int32 UStaticMesh::GetMinLODIdx(bool bForceLowestLODIdx=false) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354145)

Комментарий исходника

```
Choose either PerPlatform or PerQuality override. Note: Enable PerQuality override in the Project Settings/ General Settings/ UseStaticMeshMinLODPerQualityLevels
```

<a id="sym-1297679"></a>

## UStaticMesh::GetDefaultMinLOD

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 963 · prototype

```
int32 UStaticMesh::GetDefaultMinLOD() const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354144)

<a id="sym-1297680"></a>

## UStaticMesh::SetMinLODIdx

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 964 · prototype

```
void UStaticMesh::SetMinLODIdx(int32 InMinLOD)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354146)

<a id="sym-1297681"></a>

## UStaticMesh::ComputeLODScreenSize

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 967 · prototype

```
float UStaticMesh::ComputeLODScreenSize(int32 LODIndex,float PreviousLODScreenSize=-1.0f)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353908)

Комментарий исходника

```
Computes the LOD Screen Size based on the LODIndex while keeping it within tolerance from the previous LODScreenSize
```

<a id="sym-1297682"></a>

## UStaticMesh::OnLodStrippingQualityLevelChanged

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 969 · prototype

```
void UStaticMesh::OnLodStrippingQualityLevelChanged(IConsoleVariable * Variable)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354148)

<a id="sym-1297683"></a>

## UStaticMesh::GetMinLOD

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 976 · function

```
const FPerPlatformInt & UStaticMesh::GetMinLOD() const
```

Границы Ctags с фрагментами · строки 976–982

```
978 Вызывает WaitUntilAsyncPropertyReleased(EStaticMeshAsyncProperties::MinLOD)
979 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return MinLOD;
981 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297684"></a>

## UStaticMesh::SetMinLOD

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 984 · function

```
void UStaticMesh::SetMinLOD(FPerPlatformInt InMinLOD)
```

AST с фрагментами · строки 984–990

```
986 Вызывает WaitUntilAsyncPropertyReleased(EStaticMeshAsyncProperties::MinLOD)
987 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS MinLOD = MoveTemp(InMinLOD);
989 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297685"></a>

## UStaticMesh::GetMinimumLODForPlatforms

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 993 · function

```
void UStaticMesh::GetMinimumLODForPlatforms(TMap<FName,int32> & PlatformMinimumLODs) const
```

AST · строки 993–998

```
995 Ветка препроцессора — #if WITH_EDITORONLY_DATA
996   Записывает в PlatformMinimumLODs значение GetMinLOD().PerPlatform
```

<a id="sym-1297686"></a>

## UStaticMesh::GetMinimumLODForPlatform

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1001 · function

```
int32 UStaticMesh::GetMinimumLODForPlatform(const FName & PlatformName) const
```

AST · строки 1001–1010

```
1003 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1004   Если (const int32* Result = GetMinLOD().PerPlatform.Find(PlatformName))
1006     Возвращает *Result
1009 Возвращает INDEX_NONE
```

<a id="sym-1297687"></a>

## UStaticMesh::SetMinimumLODForPlatforms

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1013 · function

```
void UStaticMesh::SetMinimumLODForPlatforms(const TMap<FName,int32> & PlatformMinimumLODs)
```

AST с фрагментами · строки 1013–1021

```
1015 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1016   Вызывает WaitUntilAsyncPropertyReleased(EStaticMeshAsyncProperties::MinLOD)
1017   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS MinLOD.PerPlatform = PlatformMinimumLODs;
1019   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297688"></a>

## UStaticMesh::SetMinimumLODForPlatform

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1024 · function

```
void UStaticMesh::SetMinimumLODForPlatform(const FName & PlatformName,int32 InMinLOD)
```

AST с фрагментами · строки 1024–1032

```
1026 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1027   Вызывает WaitUntilAsyncPropertyReleased(EStaticMeshAsyncProperties::MinLOD)
1028   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS MinLOD.PerPlatform.Add(PlatformName, InMinLOD);
1030   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297689"></a>

## UStaticMesh::IsNaniteEnabled

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1049 · prototype

```
bool UStaticMesh::IsNaniteEnabled() const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354149)

Комментарий исходника

```
Returns true if this SM should have Nanite built for it.
This also includes the result of IsNaniteForceEnabled().
```

<a id="sym-1297690"></a>

## UStaticMesh::IsNaniteForceEnabled

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1055 · prototype

```
bool UStaticMesh::IsNaniteForceEnabled() const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354150)

Комментарий исходника

```
Returns true if this SM should always have Nanite data built.
This forces the SM to be Nanite even if the flag in the editor is set to false.
```

<a id="sym-1297691"></a>

## UStaticMesh::IsNaniteAssembly

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1061 · prototype

```
bool UStaticMesh::IsNaniteAssembly() const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354151)

Комментарий исходника

```
Returns true if this SM is comprised of instanced copies of other SMs for at least
part of its own internal structure.
```

<a id="sym-1297692"></a>

## UStaticMesh::HasCachedNaniteAssemblyReferences

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1066 · prototype

```
bool UStaticMesh::HasCachedNaniteAssemblyReferences() const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354153)

Комментарий исходника

```
Returns whether or not Nanite Assembly reference meshes are adequately cached for build (always true for non-assemblies).
```

<a id="sym-1297693"></a>

## UStaticMesh::GetCachedNaniteAssemblyReferences

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1072 · prototype

```
const TArray<TObjectPtr<UStaticMesh>> & UStaticMesh::GetCachedNaniteAssemblyReferences() const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354154)

Комментарий исходника

```
Retrieves the cached array of static meshes referenced by the Nanite Assembly data.
NOTE: This array is only meant to contain anything during static mesh build.
```

<a id="sym-1297694"></a>

## UStaticMesh::RecacheNaniteAssemblyReferences

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1079 · prototype

```
void UStaticMesh::RecacheNaniteAssemblyReferences(bool bWaitForAsyncCompile=true)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354152)

Комментарий исходника

```
Caches the static meshes referenced by the Nanite Assembly data for the mesh to be used for build. Must
be called on the game thread before any asynchronous building. You should only need to call this externally
if caching render data manually (as opposed to using CacheDerivedData on the game thread or async mesh build).
```

<a id="sym-1297695"></a>

## UStaticMesh::ClearCachedNaniteAssemblyReferences

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1084 · prototype

```
void UStaticMesh::ClearCachedNaniteAssemblyReferences()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354155)

Комментарий исходника

```
Removes references previously cached using RecacheNaniteAssemblyReferences(). Must be called from the game thread.
```

<a id="sym-1297696"></a>

## UStaticMesh::IsNaniteLandscape

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1088 · function

```
bool UStaticMesh::IsNaniteLandscape() const
```

AST · строки 1088–1091

```
1090 Возвращает GetName().StartsWith(TEXT("LandscapeNaniteMesh"))
```

<a id="sym-1297697"></a>

## UStaticMesh::UpdateStaticMaterialsInfoCache

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1100 · prototype

```
void UStaticMesh::UpdateStaticMaterialsInfoCache(const TArray<FStaticMaterial> & InMaterials)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354157)

<a id="sym-1297698"></a>

## UStaticMesh::ExportStaticMaterialsInfo

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1101 · prototype

```
const FString UStaticMesh::ExportStaticMaterialsInfo() const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354158)

<a id="sym-1297699"></a>

## UStaticMesh::OnNaniteAssemblyReferenceBuilt

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1108 · prototype

```
void UStaticMesh::OnNaniteAssemblyReferenceBuilt(UStaticMesh * Reference)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354156)

<a id="sym-1297700"></a>

## UStaticMesh::GetStaticMaterialsName

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1112 · function

```
FName UStaticMesh::GetStaticMaterialsName()
```

AST с фрагментами · строки 1112–1117

```
1114 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return GET_MEMBER_NAME_CHECKED(UStaticMesh, StaticMaterials);
1116 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297701"></a>

## UStaticMesh::GetCopyOfStaticMaterialsInfo

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1119 · function

```
const TArray<FStaticMaterialMinimalInfo> UStaticMesh::GetCopyOfStaticMaterialsInfo() const
```

AST · строки 1119–1123

```
1121 Объявляет — FScopeLock Lock(&MaterialsInfoCriticalSection);
1122 Возвращает StaticMaterialsInfoCache
```

<a id="sym-1297702"></a>

## UStaticMesh::ImportStaticMaterialsInfo

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1125 · prototype

```
const TArray<FStaticMaterialMinimalInfo> UStaticMesh::ImportStaticMaterialsInfo(const FString & InData)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354159)

<a id="sym-1297703"></a>

## UStaticMesh::GetStaticMaterials

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1127 · function

```
TArray<FStaticMaterial> & UStaticMesh::GetStaticMaterials()
```

Границы Ctags с фрагментами · строки 1127–1133

```
1129 Вызывает WaitUntilAsyncPropertyReleased(EStaticMeshAsyncProperties::StaticMaterials)
1130 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return StaticMaterials;
1132 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297704"></a>

## UStaticMesh::GetStaticMaterials

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1136 · function

```
const TArray<FStaticMaterial> & UStaticMesh::GetStaticMaterials() const
```

Границы Ctags с фрагментами · строки 1136–1142

```
1138 Вызывает WaitUntilAsyncPropertyReleased(EStaticMeshAsyncProperties::StaticMaterials)
1139 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return StaticMaterials;
1141 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297705"></a>

## UStaticMesh::SetStaticMaterials

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1145 · function

```
void UStaticMesh::SetStaticMaterials(const TArray<FStaticMaterial> & InStaticMaterials)
```

AST с фрагментами · строки 1145–1152

```
1147 Вызывает WaitUntilAsyncPropertyReleased(EStaticMeshAsyncProperties::StaticMaterials)
1148 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS StaticMaterials = InStaticMaterials;
1150 Вызывает UpdateStaticMaterialsInfoCache(StaticMaterials)
1151 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297706"></a>

## UStaticMesh::SetLightmapUVDensity

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1159 · function

```
void UStaticMesh::SetLightmapUVDensity(float InLightmapUVDensity)
```

AST с фрагментами · строки 1159–1165

```
1161 Вызывает WaitUntilAsyncPropertyReleased(EStaticMeshAsyncProperties::LightmapUVDensity)
1162 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS LightmapUVDensity = InLightmapUVDensity;
1164 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297707"></a>

## UStaticMesh::GetLightmapUVDensity

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1167 · function

```
float UStaticMesh::GetLightmapUVDensity() const
```

AST с фрагментами · строки 1167–1173

```
1169 Вызывает WaitUntilAsyncPropertyReleased(EStaticMeshAsyncProperties::LightmapUVDensity)
1170 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return LightmapUVDensity;
1172 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297708"></a>

## UStaticMesh::GetLightMapResolution

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1179 · function

```
int32 UStaticMesh::GetLightMapResolution() const
```

AST с фрагментами · строки 1179–1185

```
1181 Вызывает WaitUntilAsyncPropertyReleased(EStaticMeshAsyncProperties::LightMapResolution)
1182 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return LightMapResolution;
1184 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297709"></a>

## UStaticMesh::SetLightMapResolution

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1187 · function

```
void UStaticMesh::SetLightMapResolution(int32 InLightMapResolution)
```

AST с фрагментами · строки 1187–1193

```
1189 Вызывает WaitUntilAsyncPropertyReleased(EStaticMeshAsyncProperties::LightMapResolution)
1190 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS LightMapResolution = InLightMapResolution;
1192 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297710"></a>

## UStaticMesh::GetLightMapResolutionName

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1195 · function

```
FName UStaticMesh::GetLightMapResolutionName()
```

AST с фрагментами · строки 1195–1200

```
1197 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return GET_MEMBER_NAME_CHECKED(UStaticMesh, LightMapResolution);
1199 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297711"></a>

## UStaticMesh::GetLightMapCoordinateIndex

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1207 · function

```
int32 UStaticMesh::GetLightMapCoordinateIndex() const
```

AST с фрагментами · строки 1207–1213

```
1209 Вызывает WaitUntilAsyncPropertyReleased(EStaticMeshAsyncProperties::LightMapCoordinateIndex)
1210 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return LightMapCoordinateIndex;
1212 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297712"></a>

## UStaticMesh::SetLightMapCoordinateIndex

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1215 · function

```
void UStaticMesh::SetLightMapCoordinateIndex(int32 InLightMapCoordinateIndex)
```

AST с фрагментами · строки 1215–1221

```
1217 Вызывает WaitUntilAsyncPropertyReleased(EStaticMeshAsyncProperties::LightMapCoordinateIndex)
1218 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS LightMapCoordinateIndex = InLightMapCoordinateIndex;
1220 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297713"></a>

## UStaticMesh::GetLightMapCoordinateIndexName

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1223 · function

```
FName UStaticMesh::GetLightMapCoordinateIndexName()
```

AST с фрагментами · строки 1223–1228

```
1225 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return GET_MEMBER_NAME_CHECKED(UStaticMesh, LightMapCoordinateIndex);
1227 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297714"></a>

## UStaticMesh::CanMeshPaintTextureColors

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1235 · prototype

```
bool UStaticMesh::CanMeshPaintTextureColors() const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354160)

Комментарий исходника

```
Whether to support per instance texture color mesh painting on components using this mesh.
```

<a id="sym-1297715"></a>

## UStaticMesh::GetBodySetup

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1259 · function

```
UBodySetup * UStaticMesh::GetBodySetup() const
```

AST с фрагментами · строки 1259–1265

```
1261 Вызывает WaitUntilAsyncPropertyReleased(EStaticMeshAsyncProperties::BodySetup)
1262 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return BodySetup;
1264 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297716"></a>

## UStaticMesh::SetBodySetup

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1267 · function

```
void UStaticMesh::SetBodySetup(UBodySetup * InBodySetup)
```

AST с фрагментами · строки 1267–1273

```
1269 Вызывает WaitUntilAsyncPropertyReleased(EStaticMeshAsyncProperties::BodySetup)
1270 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS BodySetup = InBodySetup;
1272 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297717"></a>

## UStaticMesh::GetBodySetupName

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1275 · function

```
FName UStaticMesh::GetBodySetupName()
```

AST с фрагментами · строки 1275–1280

```
1277 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return GET_MEMBER_NAME_CHECKED(UStaticMesh, BodySetup);
1279 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297718"></a>

## UStaticMesh::GetLegacyTangentScaling

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1331 · function

```
bool UStaticMesh::GetLegacyTangentScaling() const
```

AST с фрагментами · строки 1331–1337

```
1333 Вызывает WaitUntilAsyncPropertyReleased(EStaticMeshAsyncProperties::UseLegacyTangentScaling)
1334 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return bUseLegacyTangentScaling;
1336 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297719"></a>

## UStaticMesh::SetLegacyTangentScaling

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1339 · function

```
void UStaticMesh::SetLegacyTangentScaling(bool bInUseLegacyTangentScaling)
```

AST с фрагментами · строки 1339–1345

```
1341 Вызывает WaitUntilAsyncPropertyReleased(EStaticMeshAsyncProperties::UseLegacyTangentScaling)
1342 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS bUseLegacyTangentScaling = bInUseLegacyTangentScaling;
1344 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297720"></a>

## UStaticMesh::GetRayTracingProxySettings

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1353 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS const FMeshRayTracingProxySettings & UStaticMesh::GetRayTracingProxySettings() const
```

Границы Ctags · строки 1353–1356

```
1355 Возвращает RayTracingProxySettings
```

<a id="sym-1297721"></a>

## UStaticMesh::GetRayTracingProxySettings

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1357 · function

```
FMeshRayTracingProxySettings & UStaticMesh::GetRayTracingProxySettings()
```

Границы Ctags · строки 1357–1360

```
1359 Возвращает RayTracingProxySettings
```

<a id="sym-1297722"></a>

## UStaticMesh::SetRayTracingProxySettings

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1361 · function

```
void UStaticMesh::SetRayTracingProxySettings(const FMeshRayTracingProxySettings & Settings)
```

Выполняет присваивание RayTracingProxySettings из Settings. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1361–1364

```
1363 Записывает в RayTracingProxySettings значение Settings
```

<a id="sym-1297723"></a>

## UStaticMesh::GetRayTracingProxySettingsMemberName

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1366 · function

```
FName UStaticMesh::GetRayTracingProxySettingsMemberName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UStaticMesh, RayTracingProxySettings. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1366–1369

```
1368 Возвращает GET_MEMBER_NAME_CHECKED(UStaticMesh, RayTracingProxySettings)
```

<a id="sym-1297724"></a>

## UStaticMesh::NotifyRayTracingProxySettingsChanged

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1371 · function

```
void UStaticMesh::NotifyRayTracingProxySettingsChanged()
```

AST · строки 1371–1376

```
1373 Объявляет — FProperty* ChangedProperty = FindFProperty<FProperty>(UStaticMesh::StaticClass(), UStaticMesh::GetRayTracingProxySettingsMemberName());
1374 Объявляет — FPropertyChangedEvent Event(ChangedProperty);
1375 Вызывает PostEditChangeProperty(Event)
```

<a id="sym-1297725"></a>

## UStaticMesh::GetSupportRayTracingMemberName

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1388 · function

```
FName UStaticMesh::GetSupportRayTracingMemberName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UStaticMesh, bSupportRayTracing. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1388–1391

```
1390 Возвращает GET_MEMBER_NAME_CHECKED(UStaticMesh, bSupportRayTracing)
```

<a id="sym-1297726"></a>

## UStaticMesh::IsBuiltAtRuntime

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1404 · function

```
bool UStaticMesh::IsBuiltAtRuntime() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1404–1407

```
1406 Возвращает false
```

<a id="sym-1297727"></a>

## UStaticMesh::SetIsBuiltAtRuntime

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1410 · function

```
void UStaticMesh::SetIsBuiltAtRuntime(bool InIsBuiltAtRuntime)
```

AST · строки 1410–1412

```
1411 Пустое тело функции.
```

<a id="sym-1297728"></a>

## UStaticMesh::GetLightingGuid

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1473 · function

```
const FGuid & UStaticMesh::GetLightingGuid() const
```

Границы Ctags с фрагментами · строки 1473–1484

```
1475 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1476   Вызывает WaitUntilAsyncPropertyReleased(EStaticMeshAsyncProperties::LightingGuid)
1477   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return LightingGuid;
1479   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
1480   Ветка препроцессора — #else
1481     Объявляет — static const FGuid NullGuid( 0, 0, 0, 0 );
1482     Возвращает NullGuid
```

<a id="sym-1297729"></a>

## UStaticMesh::SetLightingGuid

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1486 · function

```
void UStaticMesh::SetLightingGuid(const FGuid & InLightingGuid=FGuid::NewGuid ())
```

AST с фрагментами · строки 1486–1494

```
1488 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1489   Вызывает WaitUntilAsyncPropertyReleased(EStaticMeshAsyncProperties::LightingGuid)
1490   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS LightingGuid = InLightingGuid;
1492   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297730"></a>

## UStaticMesh::GetPositiveBoundsExtension

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1511 · function

```
const FVector & UStaticMesh::GetPositiveBoundsExtension() const
```

Границы Ctags с фрагментами · строки 1511–1517

```
1514 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return PositiveBoundsExtension;
1516 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297731"></a>

## UStaticMesh::SetPositiveBoundsExtension

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1519 · function

```
void UStaticMesh::SetPositiveBoundsExtension(FVector InPositiveBoundsExtension)
```

AST с фрагментами · строки 1519–1525

```
1521 Вызывает WaitUntilAsyncPropertyReleased(EStaticMeshAsyncProperties::PositiveBoundsExtension)
1522 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS PositiveBoundsExtension = InPositiveBoundsExtension;
1524 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297732"></a>

## UStaticMesh::GetPositiveBoundsExtensionName

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1527 · function

```
FName UStaticMesh::GetPositiveBoundsExtensionName()
```

AST с фрагментами · строки 1527–1532

```
1529 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return GET_MEMBER_NAME_CHECKED(UStaticMesh, PositiveBoundsExtension);
1531 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297733"></a>

## UStaticMesh::GetNegativeBoundsExtension

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1539 · function

```
const FVector & UStaticMesh::GetNegativeBoundsExtension() const
```

Границы Ctags с фрагментами · строки 1539–1545

```
1542 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return NegativeBoundsExtension;
1544 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297734"></a>

## UStaticMesh::SetNegativeBoundsExtension

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1547 · function

```
void UStaticMesh::SetNegativeBoundsExtension(FVector InNegativeBoundsExtension)
```

AST с фрагментами · строки 1547–1553

```
1549 Вызывает WaitUntilAsyncPropertyReleased(EStaticMeshAsyncProperties::NegativeBoundsExtension)
1550 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS NegativeBoundsExtension = InNegativeBoundsExtension;
1552 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297735"></a>

## UStaticMesh::GetNegativeBoundsExtensionName

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1555 · function

```
FName UStaticMesh::GetNegativeBoundsExtensionName()
```

AST с фрагментами · строки 1555–1560

```
1557 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return GET_MEMBER_NAME_CHECKED(UStaticMesh, NegativeBoundsExtension);
1559 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297736"></a>

## UStaticMesh::GetExtendedBounds

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1568 · function

```
const FBoxSphereBounds & UStaticMesh::GetExtendedBounds() const
```

Границы Ctags с фрагментами · строки 1568–1574

```
1570 Вызывает WaitUntilAsyncPropertyReleased(EStaticMeshAsyncProperties::ExtendedBounds)
1571 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return ExtendedBounds;
1573 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297737"></a>

## UStaticMesh::SetExtendedBounds

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1576 · function

```
void UStaticMesh::SetExtendedBounds(const FBoxSphereBounds & InExtendedBounds)
```

AST с фрагментами · строки 1576–1586

```
1578 Вызывает WaitUntilAsyncPropertyReleased(EStaticMeshAsyncProperties::ExtendedBounds)
1579 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ExtendedBounds = InExtendedBounds;
1581 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
1583 Ветка препроцессора — #if WITH_EDITOR
1584   Вызывает OnExtendedBoundsChanged.Broadcast(InExtendedBounds)
```

<a id="sym-1297738"></a>

## UStaticMesh::RegisterMeshAttributes

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1620 · prototype

```
void UStaticMesh::RegisterMeshAttributes(FMeshDescription & MeshDescription)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354018)

Комментарий исходника

```
Registers the mesh attributes required by the mesh description for a static mesh.
```

<a id="sym-1297739"></a>

## UStaticMesh::GetMeshDescription

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1627 · prototype

```
FMeshDescription * UStaticMesh::GetMeshDescription(int32 LodIndex) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354028)

Комментарий исходника

```
Return the MeshDescription associate to the LODIndex. The mesh description can be created on the fly if it was null
and there is a FRawMesh data for this LODIndex.
```

<a id="sym-1297740"></a>

## UStaticMesh::CloneMeshDescription

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1635 · prototype

```
bool UStaticMesh::CloneMeshDescription(int32 LodIndex,FMeshDescription & OutMeshDescription) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354027)

Комментарий исходника

```
Clone the MeshDescription associated to the LODIndex.

This will make a copy of any pending mesh description that hasn't been committed or will deserialize
from the bulkdata or rawmesh directly if no current working copy exists.
```

<a id="sym-1297741"></a>

## UStaticMesh::IsMeshDescriptionValid

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1637 · prototype

```
bool UStaticMesh::IsMeshDescriptionValid(int32 LodIndex) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354029)

<a id="sym-1297742"></a>

## UStaticMesh::CreateMeshDescription

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1638 · prototype

```
FMeshDescription * UStaticMesh::CreateMeshDescription(int32 LodIndex)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354030)

<a id="sym-1297743"></a>

## UStaticMesh::CreateMeshDescription

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1639 · prototype

```
FMeshDescription * UStaticMesh::CreateMeshDescription(int32 LodIndex,FMeshDescription MeshDescription)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354031)

<a id="sym-1297744"></a>

## UStaticMesh::FCommitMeshDescriptionParams::FCommitMeshDescriptionParams

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1644 · function

```
UStaticMesh::FCommitMeshDescriptionParams::FCommitMeshDescriptionParams()
```

AST · строки 1644–1647

```
1645 Инициализирует — : bMarkPackageDirty(true) , bUseHashAsGuid(false)
1647 Пустое тело функции.
```

<a id="sym-1297745"></a>

## UStaticMesh::CommitMeshDescription

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1667 · prototype

```
void UStaticMesh::CommitMeshDescription(int32 LodIndex,const FCommitMeshDescriptionParams & Params=FCommitMeshDescriptionParams ())
```

[Разбор связанной реализации](symbols-1355.md#sym-1354032)

Комментарий исходника

```
Serialize the mesh description into its more optimized form.

@param	LodIndex	Index of the StaticMesh LOD.
@param	Params		Different options to use when committing mesh description
```

<a id="sym-1297746"></a>

## UStaticMesh::ClearMeshDescription

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1673 · prototype

```
void UStaticMesh::ClearMeshDescription(int32 LodIndex)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354033)

Комментарий исходника

```
Clears the cached mesh description for the given LOD.
Note that this does not empty the bulk data.
```

<a id="sym-1297747"></a>

## UStaticMesh::ClearMeshDescriptions

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1678 · prototype

```
void UStaticMesh::ClearMeshDescriptions()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354034)

Комментарий исходника

```
Clears cached mesh descriptions for all LODs.
```

<a id="sym-1297748"></a>

## UStaticMesh::LoadHiResMeshDescription

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1680 · prototype

```
bool UStaticMesh::LoadHiResMeshDescription(FMeshDescription & OutMeshDescription) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354035)

<a id="sym-1297749"></a>

## UStaticMesh::CloneHiResMeshDescription

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1681 · prototype

```
bool UStaticMesh::CloneHiResMeshDescription(FMeshDescription & OutMeshDescription) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354036)

<a id="sym-1297750"></a>

## UStaticMesh::CreateHiResMeshDescription

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1682 · prototype

```
FMeshDescription * UStaticMesh::CreateHiResMeshDescription()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354039)

<a id="sym-1297751"></a>

## UStaticMesh::CreateHiResMeshDescription

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1683 · prototype

```
FMeshDescription * UStaticMesh::CreateHiResMeshDescription(FMeshDescription MeshDescription)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354040)

<a id="sym-1297752"></a>

## UStaticMesh::GetHiResMeshDescription

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1684 · prototype

```
FMeshDescription * UStaticMesh::GetHiResMeshDescription() const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354037)

<a id="sym-1297753"></a>

## UStaticMesh::IsHiResMeshDescriptionValid

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1685 · prototype

```
bool UStaticMesh::IsHiResMeshDescriptionValid() const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354038)

<a id="sym-1297754"></a>

## UStaticMesh::CommitHiResMeshDescription

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1686 · prototype

```
void UStaticMesh::CommitHiResMeshDescription(const FCommitMeshDescriptionParams & Params=FCommitMeshDescriptionParams ())
```

[Разбор связанной реализации](symbols-1355.md#sym-1354041)

<a id="sym-1297755"></a>

## UStaticMesh::ClearHiResMeshDescription

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1687 · prototype

```
void UStaticMesh::ClearHiResMeshDescription()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354042)

<a id="sym-1297756"></a>

## UStaticMesh::ModifyMeshDescription

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1692 · prototype

```
bool UStaticMesh::ModifyMeshDescription(int32 LodIndex,bool bAlwaysMarkDirty=true)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354043)

Комментарий исходника

```
Performs a Modify on the StaticMeshDescription object pertaining to the given LODIndex
```

<a id="sym-1297757"></a>

## UStaticMesh::ModifyAllMeshDescriptions

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1697 · prototype

```
bool UStaticMesh::ModifyAllMeshDescriptions(bool bAlwaysMarkDirty=true)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354044)

Комментарий исходника

```
Performs a Modify on StaticMeshDescription objects for all LODs
```

<a id="sym-1297758"></a>

## UStaticMesh::ModifyHiResMeshDescription

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1702 · prototype

```
bool UStaticMesh::ModifyHiResMeshDescription(bool bAlwaysMarkDirty=true)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354045)

Комментарий исходника

```
Performs a Modify on the hi-res StaticMeshDescription
```

<a id="sym-1297759"></a>

## UStaticMesh::GetAssetImportData

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1709 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS class UAssetImportData * UStaticMesh::GetAssetImportData() const
```

AST · строки 1709–1712

```
1711 Возвращает AssetImportData
```

<a id="sym-1297760"></a>

## UStaticMesh::SetAssetImportData

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1717 · function

```
void UStaticMesh::SetAssetImportData(class UAssetImportData * InAssetImportData)
```

Выполняет присваивание AssetImportData из InAssetImportData. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1717–1720

```
1719 Записывает в AssetImportData значение InAssetImportData
```

<a id="sym-1297761"></a>

## UStaticMesh::GetAssetImportDataMemberName

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1722 · function

```
FName UStaticMesh::GetAssetImportDataMemberName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UStaticMesh, AssetImportData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1722–1725

```
1724 Возвращает GET_MEMBER_NAME_CHECKED(UStaticMesh, AssetImportData)
```

<a id="sym-1297762"></a>

## UStaticMesh::GetThumbnailInfo

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1730 · function

```
class:UThumbnailInfo * UStaticMesh::GetThumbnailInfo() const
```

AST · строки 1730–1733

```
1732 Возвращает ThumbnailInfo
```

<a id="sym-1297763"></a>

## UStaticMesh::SetThumbnailInfo

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1738 · function

```
void UStaticMesh::SetThumbnailInfo(class UThumbnailInfo * InThumbnailInfo)
```

Выполняет присваивание ThumbnailInfo из InThumbnailInfo. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1738–1741

```
1740 Записывает в ThumbnailInfo значение InThumbnailInfo
```

<a id="sym-1297764"></a>

## UStaticMesh::GetThumbnailInfoMemberName

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1743 · function

```
FName UStaticMesh::GetThumbnailInfoMemberName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UStaticMesh, ThumbnailInfo. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1743–1746

```
1745 Возвращает GET_MEMBER_NAME_CHECKED(UStaticMesh, ThumbnailInfo)
```

<a id="sym-1297765"></a>

## UStaticMesh::GetEditorCameraPosition

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1748 · function

```
const FAssetEditorOrbitCameraPosition & UStaticMesh::GetEditorCameraPosition()
```

Границы Ctags · строки 1748–1751

```
1750 Возвращает EditorCameraPosition
```

<a id="sym-1297766"></a>

## UStaticMesh::SetEditorCameraPosition

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1753 · function

```
void UStaticMesh::SetEditorCameraPosition(const FAssetEditorOrbitCameraPosition & Position)
```

Выполняет присваивание EditorCameraPosition из Position. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1753–1756

```
1755 Записывает в EditorCameraPosition значение Position
```

<a id="sym-1297767"></a>

## UStaticMesh::GetCustomizedCollision

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1758 · function

```
bool UStaticMesh::GetCustomizedCollision()
```

AST · строки 1758–1761

```
1760 Возвращает bCustomizedCollision
```

<a id="sym-1297768"></a>

## UStaticMesh::SetCustomizedCollision

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1763 · function

```
void UStaticMesh::SetCustomizedCollision(bool bInCustomizedCollision)
```

Выполняет присваивание bCustomizedCollision из bInCustomizedCollision. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1763–1766

```
1765 Записывает в bCustomizedCollision значение bInCustomizedCollision
```

<a id="sym-1297769"></a>

## UStaticMesh::AddUVChannel

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1774 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS bool UStaticMesh::AddUVChannel(int32 LODIndex)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354047)

Комментарий исходника

```
Adds an empty UV channel at the end of the existing channels on the given LOD of a StaticMesh.
@param	LODIndex			Index of the StaticMesh LOD.
@return true if a UV channel was added.
```

<a id="sym-1297770"></a>

## UStaticMesh::InsertUVChannel

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1782 · prototype

```
bool UStaticMesh::InsertUVChannel(int32 LODIndex,int32 UVChannelIndex)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354048)

Комментарий исходника

```
Inserts an empty UV channel at the specified channel index on the given LOD of a StaticMesh.
@param	LODIndex			Index of the StaticMesh LOD.
@param	UVChannelIndex		Index where to insert the UV channel.
@return true if a UV channel was added.
```

<a id="sym-1297771"></a>

## UStaticMesh::RemoveUVChannel

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1790 · prototype

```
bool UStaticMesh::RemoveUVChannel(int32 LODIndex,int32 UVChannelIndex)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354049)

Комментарий исходника

```
Removes the UV channel at the specified channel index on the given LOD of a StaticMesh.
@param	LODIndex			Index of the StaticMesh LOD.
@param	UVChannelIndex		Index where to remove the UV channel.
@return true if the UV channel was removed.
```

<a id="sym-1297772"></a>

## UStaticMesh::SetUVChannel

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1799 · prototype

```
bool UStaticMesh::SetUVChannel(int32 LODIndex,int32 UVChannelIndex,const TMap<FVertexInstanceID,FVector2D> & TexCoords)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354050)

Комментарий исходника

```
Sets the texture coordinates at the specified UV channel index on the given LOD of a StaticMesh.
@param	LODIndex			Index of the StaticMesh LOD.
@param	UVChannelIndex		Index where to remove the UV channel.
@param	TexCoords			The texture coordinates to set on the UV channel.
@return true if the UV channel could be set.
```

<a id="sym-1297773"></a>

## UStaticMesh::SetUVChannel

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1808 · prototype

```
bool UStaticMesh::SetUVChannel(int32 LODIndex,int32 UVChannelIndex,const TMap<FVertexInstanceID,FVector2f> & TexCoords)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354051)

Комментарий исходника

```
Sets the texture coordinates at the specified UV channel index on the given LOD of a StaticMesh.
@param	LODIndex			Index of the StaticMesh LOD.
@param	UVChannelIndex		Index where to remove the UV channel.
@param	TexCoords			The texture coordinates to set on the UV channel.
@return true if the UV channel could be set.
```

<a id="sym-1297774"></a>

## UStaticMesh::CreateStaticMeshDescription

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1814 · prototype

```
UStaticMeshDescription * UStaticMesh::CreateStaticMeshDescription(UObject * Outer=nullptr)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354082)

Комментарий исходника

```
Create an empty StaticMeshDescription object, to describe a static mesh at runtime
```

<a id="sym-1297775"></a>

## UStaticMesh::BuildFromStaticMeshDescriptions

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1818 · prototype

```
void UStaticMesh::BuildFromStaticMeshDescriptions(const TArray<UStaticMeshDescription * > & StaticMeshDescriptions,bool bBuildSimpleCollision=false,bool bFastBuild=true)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354084)

Комментарий исходника

```
Builds static mesh LODs from the array of StaticMeshDescriptions passed in
```

<a id="sym-1297776"></a>

## UStaticMesh::GetStaticMeshDescription

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1822 · prototype

```
UStaticMeshDescription * UStaticMesh::GetStaticMeshDescription(int32 LODIndex)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354083)

Комментарий исходника

```
Return a new StaticMeshDescription referencing the MeshDescription of the given LOD
```

<a id="sym-1297777"></a>

## UStaticMesh::FBuildMeshDescriptionsParams::FBuildMeshDescriptionsParams

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1840 · function

```
UStaticMesh::FBuildMeshDescriptionsParams::FBuildMeshDescriptionsParams()
```

AST · строки 1840–1847

```
1841 Инициализирует — : bMarkPackageDirty(true) , bUseHashAsGuid(false) , bBuildSimpleCollision(false) , bCommitMeshDescription(true) , bFastBuild(false) , bAllowCpuAccess(false)
1847 Пустое тело функции.
```

<a id="sym-1297778"></a>

## UStaticMesh::BuildFromMeshDescriptions

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1891 · prototype

```
bool UStaticMesh::BuildFromMeshDescriptions(const TArray<const FMeshDescription * > & MeshDescriptions,const FBuildMeshDescriptionsParams & Params=FBuildMeshDescriptionsParams ())
```

[Разбор связанной реализации](symbols-1355.md#sym-1354085)

Комментарий исходника

```
Builds static mesh render buffers from a list of MeshDescriptions, one per LOD.
```

<a id="sym-1297779"></a>

## UStaticMesh::BuildFromMeshDescription

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1894 · prototype

```
void UStaticMesh::BuildFromMeshDescription(const FMeshDescription & MeshDescription,FStaticMeshLODResources & LODResources)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354079)

Комментарий исходника

```
Builds a LOD resource from a MeshDescription
```

<a id="sym-1297780"></a>

## UStaticMesh::ExportStaticMeshLOD

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1897 · prototype

```
void UStaticMesh::ExportStaticMeshLOD(const FStaticMeshLODResources & InLODResources,FMeshDescription & OutMeshDescription) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354081)

Комментарий исходника

```
Exports static mesh LOD render data to a MeshDescription
```

<a id="sym-1297781"></a>

## UStaticMesh::GetNumUVChannels

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1904 · prototype

```
int32 UStaticMesh::GetNumUVChannels(int32 LODIndex) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354052)

Комментарий исходника

```
Returns the number of UV channels for the given LOD of a StaticMesh.
@param	LODIndex			Index of the StaticMesh LOD.
@return the number of UV channels.
```

<a id="sym-1297782"></a>

## UStaticMesh::SetNavCollision

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1913 · prototype

```
void UStaticMesh::SetNavCollision(UNavCollisionBase *)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354113)

<a id="sym-1297783"></a>

## UStaticMesh::GetNavCollision

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1914 · prototype

```
UNavCollisionBase * UStaticMesh::GetNavCollision() const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354114)

<a id="sym-1297784"></a>

## UStaticMesh::GetNavigationBounds

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1915 · prototype

```
FBox UStaticMesh::GetNavigationBounds(const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354115)

<a id="sym-1297785"></a>

## UStaticMesh::IsNavigationRelevant

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1916 · prototype

```
bool UStaticMesh::IsNavigationRelevant() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353941)

<a id="sym-1297786"></a>

## UStaticMesh::UStaticMesh

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1921 · prototype

```
UStaticMesh::UStaticMesh(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-1354.md#sym-1353938)

Комментарий исходника

```
Default constructor
```

<a id="sym-1297787"></a>

## UStaticMesh::PreEditChange

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1925 · prototype

```
void UStaticMesh::PreEditChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353971)

<a id="sym-1297788"></a>

## UStaticMesh::PostEditChangeProperty

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1926 · prototype

```
void UStaticMesh::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353972)

<a id="sym-1297789"></a>

## UStaticMesh::PostEditUndo

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1927 · prototype

```
void UStaticMesh::PostEditUndo()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353973)

<a id="sym-1297790"></a>

## UStaticMesh::IsDataValid

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1928 · prototype

```
EDataValidationResult UStaticMesh::IsDataValid(class FDataValidationContext & Context) const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353974)

<a id="sym-1297791"></a>

## UStaticMesh::GetAssetRegistryTagMetadata

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1929 · prototype

```
void UStaticMesh::GetAssetRegistryTagMetadata(TMap<FName,FAssetRegistryTagMetadata> & OutMetadata) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354004)

<a id="sym-1297792"></a>

## UStaticMesh::WillNeverCacheCookedPlatformDataAgain

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1931 · prototype

```
void UStaticMesh::WillNeverCacheCookedPlatformDataAgain()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354020)

<a id="sym-1297793"></a>

## UStaticMesh::ClearCachedCookedPlatformData

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1932 · prototype

```
void UStaticMesh::ClearCachedCookedPlatformData(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354021)

<a id="sym-1297794"></a>

## UStaticMesh::ClearAllCachedCookedPlatformData

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1933 · prototype

```
void UStaticMesh::ClearAllCachedCookedPlatformData()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354022)

<a id="sym-1297795"></a>

## UStaticMesh::BeginCacheForCookedPlatformData

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1934 · prototype

```
void UStaticMesh::BeginCacheForCookedPlatformData(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354023)

<a id="sym-1297796"></a>

## UStaticMesh::IsCachedCookedPlatformDataLoaded

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1935 · prototype

```
bool UStaticMesh::IsCachedCookedPlatformDataLoaded(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354024)

<a id="sym-1297797"></a>

## UStaticMesh::SetLODGroup

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1936 · prototype

```
void UStaticMesh::SetLODGroup(FName NewGroup,bool bRebuildImmediately=true,bool bAllowModify=true)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353975)

<a id="sym-1297798"></a>

## UStaticMesh::BroadcastNavCollisionChange

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1937 · prototype

```
void UStaticMesh::BroadcastNavCollisionChange()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353976)

<a id="sym-1297799"></a>

## UStaticMesh::GetOnExtendedBoundsChanged

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1939 · function

```
FOnExtendedBoundsChanged & UStaticMesh::GetOnExtendedBoundsChanged()
```

Границы Ctags · строки 1939–1939

```
1939 Возвращает OnExtendedBoundsChanged
```

<a id="sym-1297800"></a>

## UStaticMesh::GetOnMeshChanged

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1940 · function

```
FOnMeshChanged & UStaticMesh::GetOnMeshChanged()
```

Границы Ctags · строки 1940–1940

```
1940 Возвращает OnMeshChanged
```

<a id="sym-1297801"></a>

## UStaticMesh::SetCustomLOD

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1949 · prototype

```
bool UStaticMesh::SetCustomLOD(const UStaticMesh * SourceStaticMesh,int32 LodIndex,const FString & SourceDataFilename)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353986)

Комментарий исходника

```
Add or change the LOD data specified by LodIndex with the content of the sourceStaticMesh.

@Param SourceStaticMesh - The data we want to use to add or modify the specified lod
@Param LodIndex - The lod index we want to add or modify.
@Param SourceDataFilename - The source filename thta need to set into the LOD to allow re-import.
```

<a id="sym-1297802"></a>

## UStaticMesh::RemoveUnusedMaterialSlots

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1956 · prototype

```
void UStaticMesh::RemoveUnusedMaterialSlots(UStaticMesh * StaticMesh)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353988)

Комментарий исходника

```
Static function that remove any trailing unused material.

@Param StaticMesh - The static mesh we want to remove the trailing materials.
```

<a id="sym-1297803"></a>

## UStaticMesh::AddSourceModel

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1959 · prototype

```
FStaticMeshSourceModel & UStaticMesh::AddSourceModel()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353989)

Комментарий исходника

```
SourceModels API
```

<a id="sym-1297804"></a>

## UStaticMesh::SetNumSourceModels

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1962 · prototype

```
void UStaticMesh::SetNumSourceModels(int32 Num)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353990)

<a id="sym-1297805"></a>

## UStaticMesh::RemoveSourceModel

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1964 · prototype

```
void UStaticMesh::RemoveSourceModel(int32 Index)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353991)

<a id="sym-1297806"></a>

## UStaticMesh::GetSourceModels

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1965 · prototype

```
const TArray<FStaticMeshSourceModel> & UStaticMesh::GetSourceModels() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353983)

<a id="sym-1297807"></a>

## UStaticMesh::GetSourceModel

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1966 · prototype

```
FStaticMeshSourceModel & UStaticMesh::GetSourceModel(int32 Index)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353985)

<a id="sym-1297808"></a>

## UStaticMesh::GetSourceModel

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1967 · prototype

```
const FStaticMeshSourceModel & UStaticMesh::GetSourceModel(int32 Index) const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353984)

<a id="sym-1297809"></a>

## UStaticMesh::GetNumSourceModels

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1968 · prototype

```
int32 UStaticMesh::GetNumSourceModels() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353981)

<a id="sym-1297810"></a>

## UStaticMesh::IsSourceModelValid

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1969 · prototype

```
bool UStaticMesh::IsSourceModelValid(int32 Index) const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353982)

<a id="sym-1297811"></a>

## UStaticMesh::MoveSourceModels

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1970 · prototype

```
TArray<FStaticMeshSourceModel> && UStaticMesh::MoveSourceModels()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353992)

<a id="sym-1297812"></a>

## UStaticMesh::SetSourceModels

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1971 · prototype

```
void UStaticMesh::SetSourceModels(TArray<FStaticMeshSourceModel> && SourceModels)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353993)

<a id="sym-1297813"></a>

## UStaticMesh::GetHiResSourceModel

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1973 · prototype

```
FStaticMeshSourceModel & UStaticMesh::GetHiResSourceModel()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353995)

<a id="sym-1297814"></a>

## UStaticMesh::GetHiResSourceModel

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1974 · prototype

```
const FStaticMeshSourceModel & UStaticMesh::GetHiResSourceModel() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353994)

<a id="sym-1297815"></a>

## UStaticMesh::MoveHiResSourceModel

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1975 · prototype

```
FStaticMeshSourceModel && UStaticMesh::MoveHiResSourceModel()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353996)

<a id="sym-1297816"></a>

## UStaticMesh::SetHiResSourceModel

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1976 · prototype

```
void UStaticMesh::SetHiResSourceModel(FStaticMeshSourceModel && SourceModel)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353997)

<a id="sym-1297817"></a>

## UStaticMesh::GetSectionInfoMap

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1978 · prototype

```
FMeshSectionInfoMap & UStaticMesh::GetSectionInfoMap()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353977)

<a id="sym-1297818"></a>

## UStaticMesh::GetSectionInfoMap

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1979 · prototype

```
const FMeshSectionInfoMap & UStaticMesh::GetSectionInfoMap() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353978)

<a id="sym-1297819"></a>

## UStaticMesh::GetOriginalSectionInfoMap

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1980 · prototype

```
FMeshSectionInfoMap & UStaticMesh::GetOriginalSectionInfoMap()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353979)

<a id="sym-1297820"></a>

## UStaticMesh::GetOriginalSectionInfoMap

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1981 · prototype

```
const FMeshSectionInfoMap & UStaticMesh::GetOriginalSectionInfoMap() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353980)

<a id="sym-1297821"></a>

## UStaticMesh::IsAsyncTaskComplete

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1983 · prototype

```
bool UStaticMesh::IsAsyncTaskComplete() const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354061)

<a id="sym-1297822"></a>

## UStaticMesh::TryCancelAsyncTasks

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1988 · prototype

```
bool UStaticMesh::TryCancelAsyncTasks()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353998)

Комментарий исходника

```
Try to cancel any pending async tasks.
 Returns true if there is no more async tasks pending, false otherwise.
```

<a id="sym-1297823"></a>

## UStaticMesh::Serialize

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1993 · prototype

```
void UStaticMesh::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354059)

<a id="sym-1297824"></a>

## UStaticMesh::PostInitProperties

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1994 · prototype

```
void UStaticMesh::PostInitProperties()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353946)

<a id="sym-1297825"></a>

## UStaticMesh::PostLoad

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1995 · prototype

```
void UStaticMesh::PostLoad()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354065)

<a id="sym-1297826"></a>

## UStaticMesh::DeclareConstructClasses

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1997 · prototype

```
void UStaticMesh::DeclareConstructClasses(TArray<FTopLevelAssetPath> & OutConstructClasses,const UClass * SpecificSubclass)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354066)

<a id="sym-1297827"></a>

## UStaticMesh::AppendToClassSchema

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 1998 · prototype

```
void UStaticMesh::AppendToClassSchema(FAppendToClassSchemaContext & Context)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354067)

<a id="sym-1297828"></a>

## UStaticMesh::IsPostLoadThreadSafe

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2000 · prototype

```
bool UStaticMesh::IsPostLoadThreadSafe() const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354060)

<a id="sym-1297829"></a>

## UStaticMesh::BeginDestroy

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2001 · prototype

```
void UStaticMesh::BeginDestroy()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353999)

<a id="sym-1297830"></a>

## UStaticMesh::IsReadyForFinishDestroy

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2002 · prototype

```
bool UStaticMesh::IsReadyForFinishDestroy()
```

[Разбор связанной реализации](symbols-1354.md#sym-1354000)

<a id="sym-1297831"></a>

## UStaticMesh::GetAssetRegistryTags

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2003 · prototype

```
void UStaticMesh::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354003)

<a id="sym-1297832"></a>

## UStaticMesh::GetAssetRegistryTags

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2005 · prototype

```
void UStaticMesh::GetAssetRegistryTags(TArray<FAssetRegistryTag> & OutTags) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354002)

<a id="sym-1297833"></a>

## UStaticMesh::GetDesc

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2006 · prototype

```
FString UStaticMesh::GetDesc()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354095)

<a id="sym-1297834"></a>

## UStaticMesh::GetResourceSizeEx

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2007 · prototype

```
void UStaticMesh::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353949)

<a id="sym-1297835"></a>

## UStaticMesh::CanBeClusterRoot

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2008 · prototype

```
bool UStaticMesh::CanBeClusterRoot() const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354086)

<a id="sym-1297836"></a>

## UStaticMesh::CalcCumulativeLODSize

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2012 · prototype

```
int32 UStaticMesh::CalcCumulativeLODSize(int32 NumLODs) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354087)

Комментарий исходника

```
~ Begin UStreamableRenderAsset Interface
```

<a id="sym-1297837"></a>

## UStaticMesh::GetMipIoFilenameHash

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2013 · prototype

```
FIoFilenameHash UStaticMesh::GetMipIoFilenameHash(const int32 MipIndex) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354088)

<a id="sym-1297838"></a>

## UStaticMesh::DoesMipDataExist

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2014 · prototype

```
bool UStaticMesh::DoesMipDataExist(const int32 MipIndex) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354089)

<a id="sym-1297839"></a>

## UStaticMesh::HasPendingRenderResourceInitialization

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2015 · prototype

```
bool UStaticMesh::HasPendingRenderResourceInitialization() const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354090)

<a id="sym-1297840"></a>

## UStaticMesh::StreamOut

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2016 · prototype

```
bool UStaticMesh::StreamOut(int32 NewMipCount)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354091)

<a id="sym-1297841"></a>

## UStaticMesh::StreamIn

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2017 · prototype

```
bool UStaticMesh::StreamIn(int32 NewMipCount,bool bHighPrio)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354092)

<a id="sym-1297842"></a>

## UStaticMesh::GetRenderAssetType

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2018 · prototype

```
EStreamableRenderAssetType UStaticMesh::GetRenderAssetType() const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354093)

<a id="sym-1297843"></a>

## UStaticMesh::CancelAllPendingStreamingActions

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2025 · prototype

```
void UStaticMesh::CancelAllPendingStreamingActions()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354094)

Комментарий исходника

```
Cancels any pending static mesh streaming actions if possible.
Returns when no more async loading requests are in flight.
```

<a id="sym-1297844"></a>

## UStaticMesh::FBuildParameters::FBuildParameters

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2034 · function

```
UStaticMesh::FBuildParameters::FBuildParameters()
```

AST с фрагментами · строки 2034–2043

```
2035 Инициализирует — : bInSilent(false) , OutErrors(nullptr) , bInRebuildUVChannelData(false) , bInEnforceLightmapRestrictions(false)
2040 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS bIgnoreBoundsDiff = false;
2042 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297845"></a>

## UStaticMesh::FBuildParameters::FBuildParameters

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2048 · function

```
UStaticMesh::FBuildParameters::FBuildParameters(const FBuildParameters & Other)
```

AST с фрагментами · строки 2048–2058

```
2050 Записывает в bInSilent значение Other.bInSilent
2051 Записывает в OutErrors значение Other.OutErrors
2052 Записывает в bInRebuildUVChannelData значение Other.bInRebuildUVChannelData
2053 Записывает в bInEnforceLightmapRestrictions значение Other.bInEnforceLightmapRestrictions
2055 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS bIgnoreBoundsDiff = Other.bIgnoreBoundsDiff;
2057 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1297846"></a>

## UStaticMesh::Build

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2082 · prototype

```
void UStaticMesh::Build(bool bInSilent,TArray<FText> * OutErrors=nullptr)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354186)

Комментарий исходника

```
Rebuilds renderable data for this static mesh, automatically made async if enabled.
@param		bInSilent	If true will not popup a progress dialog.
@param [out]	OutErrors	If provided, will contain the errors that occurred during this process. This will prevent async static mesh compilation because OutErrors could get out of scope.
```

<a id="sym-1297847"></a>

## UStaticMesh::BatchBuild

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2091 · prototype

```
void UStaticMesh::BatchBuild(const TArray<UStaticMesh * > & InStaticMeshes,bool bInSilent,TFunction<bool (UStaticMesh *)> InProgressCallback=nullptr,TArray<FText> * OutErrors=nullptr)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354187)

Комментарий исходника

```
Rebuilds renderable data for a batch of static meshes.
@param		InStaticMeshes		The list of all static meshes to build.
@param		bInSilent			If true will not popup a progress dialog.
@param		InProgressCallback	If provided, will be used to abort task and report progress to higher level functions (should return true to continue, false to abort).
@param [out]	OutErrors			If provided, will contain the errors that occurred during this process. This will prevent async static mesh compilation because OutErrors could get out of scope.
```

<a id="sym-1297848"></a>

## UStaticMesh::Build

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2097 · prototype

```
void UStaticMesh::Build(const FBuildParameters & BuildParameters=FBuildParameters ())
```

[Разбор связанной реализации](symbols-1355.md#sym-1354180)

Комментарий исходника

```
Rebuilds renderable data for this static mesh, automatically made async if enabled.
@param		BuildParameters	  Contains all the information required to build the mesh.
```

<a id="sym-1297849"></a>

## UStaticMesh::BatchBuild

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2105 · prototype

```
void UStaticMesh::BatchBuild(const TArray<UStaticMesh * > & InStaticMeshes,const FBuildParameters & BuildParameters=FBuildParameters (),TFunction<bool (UStaticMesh *)> InProgressCallback=nullptr)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354181)

Комментарий исходника

```
Rebuilds renderable data for a batch of static meshes.
@param		InStaticMeshes		The list of all static meshes to build.
@param		BuildParameters	    Contains all the parameters required to build the mesh.
@param		InProgressCallback	If provided, will be used to abort task and report progress to higher level functions (should return true to continue, false to abort).
```

<a id="sym-1297850"></a>

## UStaticMesh::InitResources

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2110 · prototype

```
void UStaticMesh::InitResources()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353947)

Комментарий исходника

```
Initialize the static mesh's render resources.
```

<a id="sym-1297851"></a>

## UStaticMesh::ReleaseResources

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2115 · prototype

```
void UStaticMesh::ReleaseResources()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353970)

Комментарий исходника

```
Releases the static mesh's render resources.
```

<a id="sym-1297852"></a>

## UStaticMesh::UpdateUVChannelData

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2122 · prototype

```
void UStaticMesh::UpdateUVChannelData(bool bRebuildAll)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353965)

Комментарий исходника

```
Update missing material UV channel data used for texture streaming. 

@param bRebuildAll		If true, rebuild everything and not only missing data.
```

<a id="sym-1297853"></a>

## UStaticMesh::GetMaterialBox

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2132 · prototype

```
FBox UStaticMesh::GetMaterialBox(int32 MaterialIndex,const FTransform & Transform) const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353968)

Комментарий исходника

```
Returns the material bounding box. Computed from all lod-section using the material index.

@param MaterialIndex			Material Index to look at
@param TransformMatrix		Matrix to be applied to the position before computing the bounds

@return false if some parameters are invalid
```

<a id="sym-1297854"></a>

## UStaticMesh::GetUVChannelData

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2141 · prototype

```
const FMeshUVChannelInfo * UStaticMesh::GetUVChannelData(int32 MaterialIndex) const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353969)

Комментарий исходника

```
Returns the UV channel data for a given material index. Used by the texture streamer.
This data applies to all lod-section using the same material.

@param MaterialIndex		the material index for which to get the data for.
@return the data, or null if none exists.
```

<a id="sym-1297855"></a>

## UStaticMesh::GetNumVertices

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2147 · prototype

```
int32 UStaticMesh::GetNumVertices(int32 LODIndex) const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353952)

Комментарий исходника

```
Returns the number of vertices for the specified LOD.
```

<a id="sym-1297856"></a>

## UStaticMesh::GetNumTriangles

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2153 · prototype

```
int32 UStaticMesh::GetNumTriangles(int32 LODIndex) const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353953)

Комментарий исходника

```
Returns the number of triangles in the render data for the specified LOD.
```

<a id="sym-1297857"></a>

## UStaticMesh::GetNumTexCoords

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2159 · prototype

```
int32 UStaticMesh::GetNumTexCoords(int32 LODIndex) const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353954)

Комментарий исходника

```
Returns the number of tex coords for the specified LOD.
```

<a id="sym-1297858"></a>

## UStaticMesh::GetNumNaniteVertices

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2165 · prototype

```
int32 UStaticMesh::GetNumNaniteVertices() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353955)

Комментарий исходника

```
Returns the number of vertices of the Nanite representation of this mesh.
```

<a id="sym-1297859"></a>

## UStaticMesh::GetNumNaniteTriangles

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2171 · prototype

```
int32 UStaticMesh::GetNumNaniteTriangles() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353956)

Комментарий исходника

```
Returns the number of triangles of the Nanite representation of this mesh.
```

<a id="sym-1297860"></a>

## UStaticMesh::GetNumLODs

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2177 · prototype

```
int32 UStaticMesh::GetNumLODs() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353957)

Комментарий исходника

```
Returns the number of LODs used by the mesh.
```

<a id="sym-1297861"></a>

## UStaticMesh::HasValidRenderData

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2182 · prototype

```
bool UStaticMesh::HasValidRenderData(bool bCheckLODForVerts=true,int32 LODIndex=INDEX_NONE) const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353958)

Комментарий исходника

```
Returns true if the mesh has data that can be rendered.
```

<a id="sym-1297862"></a>

## UStaticMesh::HasValidNaniteData

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2187 · prototype

```
bool UStaticMesh::HasValidNaniteData() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353959)

Комментарий исходника

```
Returns true if the mesh has valid Nanite render data.
```

<a id="sym-1297863"></a>

## UStaticMesh::HasNaniteFallbackMesh

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2192 · prototype

```
bool UStaticMesh::HasNaniteFallbackMesh(EShaderPlatform ShaderPlatform) const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353960)

Комментарий исходника

```
Returns true if the mesh has Nanite fallback on a specific shader platform.
```

<a id="sym-1297864"></a>

## UStaticMesh::GetBounds

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2200 · prototype

```
FBoxSphereBounds UStaticMesh::GetBounds() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353961)

Комментарий исходника

```
Returns the number of bounds of the mesh.

@return	The bounding box represented as box origin with extents and also a sphere that encapsulates that box
```

<a id="sym-1297865"></a>

## UStaticMesh::GetBoundingBox

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2204 · prototype

```
FBox UStaticMesh::GetBoundingBox() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353962)

Комментарий исходника

```
Returns the bounding box, in local space including bounds extension(s), of the StaticMesh asset
```

<a id="sym-1297866"></a>

## UStaticMesh::GetNumSections

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2208 · prototype

```
int32 UStaticMesh::GetNumSections(int32 InLOD) const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353963)

Комментарий исходника

```
Returns number of Sections that this StaticMesh has, in the supplied LOD (LOD 0 is the highest)
```

<a id="sym-1297867"></a>

## UStaticMesh::GetMaterial

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2216 · prototype

```
UMaterialInterface * UStaticMesh::GetMaterial(int32 MaterialIndex) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354128)

Комментарий исходника

```
Gets a Material given a Material Index and an LOD number

@return Requested material
```

<a id="sym-1297868"></a>

## UStaticMesh::AddMaterial

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2222 · prototype

```
FName UStaticMesh::AddMaterial(UMaterialInterface * Material)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354130)

Комментарий исходника

```
Adds a new material and return its slot name
```

<a id="sym-1297869"></a>

## UStaticMesh::GetMaterialIndex

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2230 · prototype

```
int32 UStaticMesh::GetMaterialIndex(FName MaterialSlotName) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354131)

Комментарий исходника

```
Gets a Material index given a slot name

@return Requested material
```

<a id="sym-1297870"></a>

## UStaticMesh::GetMaterialIndexFromImportedMaterialSlotName

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2232 · prototype

```
int32 UStaticMesh::GetMaterialIndexFromImportedMaterialSlotName(FName ImportedMaterialSlotName) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354134)

<a id="sym-1297871"></a>

## UStaticMesh::GetUsedMaterials

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2235 · prototype

```
void UStaticMesh::GetUsedMaterials(TArray<UMaterialInterface * > & OutMaterials,TFunctionRef<UMaterialInterface * (int32)> OverrideMaterial) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354129)

<a id="sym-1297872"></a>

## UStaticMesh::GetLODForExport

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2241 · prototype

```
const FStaticMeshLODResources & UStaticMesh::GetLODForExport(int32 LODIndex) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354135)

Комментарий исходника

```
Returns the render data to use for exporting the specified LOD. This method should always
be called when exporting a static mesh.
```

<a id="sym-1297873"></a>

## UStaticMesh::CheckLightMapUVs

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2252 · prototype

```
void UStaticMesh::CheckLightMapUVs(UStaticMesh * InStaticMesh,TArray<FString> & InOutAssetsWithMissingUVSets,TArray<FString> & InOutAssetsWithBadUVSets,TArray<FString> & InOutAssetsWithValidUVSets,bool bInVerbose=true)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354121)

Комментарий исходника

```
Static: Processes the specified static mesh for light map UV problems

@param	InStaticMesh					Static mesh to process
@param	InOutAssetsWithMissingUVSets	Array of assets that we found with missing UV sets
@param	InOutAssetsWithBadUVSets		Array of assets that we found with bad UV sets
@param	InOutAssetsWithValidUVSets		Array of assets that we found with valid UV sets
@param	bInVerbose						If true, log the items as they are found
```

<a id="sym-1297874"></a>

## UStaticMesh::GetPhysicsTriMeshData

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2255 · prototype

```
bool UStaticMesh::GetPhysicsTriMeshData(struct FTriMeshCollisionData * CollisionData,bool InUseAllTriData)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354097)

Комментарий исходника

```
~ Begin Interface_CollisionDataProvider Interface
```

<a id="sym-1297875"></a>

## UStaticMesh::ContainsPhysicsTriMeshData

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2256 · prototype

```
bool UStaticMesh::ContainsPhysicsTriMeshData(bool InUseAllTriData) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354100)

<a id="sym-1297876"></a>

## UStaticMesh::PollAsyncPhysicsTriMeshData

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2257 · prototype

```
bool UStaticMesh::PollAsyncPhysicsTriMeshData(bool InUseAllTriData) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354104)

<a id="sym-1297877"></a>

## UStaticMesh::GetTriMeshSizeEstimates

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2258 · prototype

```
bool UStaticMesh::GetTriMeshSizeEstimates(struct FTriMeshCollisionDataEstimates & OutTriMeshEstimates,bool bInUseAllTriData) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354101)

<a id="sym-1297878"></a>

## UStaticMesh::GetPhysicsTriMeshDataCheckComplex

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2261 · prototype

```
bool UStaticMesh::GetPhysicsTriMeshDataCheckComplex(struct FTriMeshCollisionData * CollisionData,bool bInUseAllTriData,bool bInCheckComplexCollisionMesh)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354098)

<a id="sym-1297879"></a>

## UStaticMesh::PollAsyncPhysicsTriMeshDataCheckComplex

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2262 · prototype

```
bool UStaticMesh::PollAsyncPhysicsTriMeshDataCheckComplex(bool InUseAllTriData,bool bInCheckComplexCollisionMesh) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354099)

<a id="sym-1297880"></a>

## UStaticMesh::ContainsPhysicsTriMeshDataCheckComplex

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2263 · prototype

```
bool UStaticMesh::ContainsPhysicsTriMeshDataCheckComplex(bool InUseAllTriData,bool bInCheckComplexCollisionMesh) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354102)

<a id="sym-1297881"></a>

## UStaticMesh::SectionHasCollisionEnabled

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2264 · prototype

```
bool UStaticMesh::SectionHasCollisionEnabled(const FStaticMeshSection & Section,int32 LODIndex,int32 SectionIndex) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354103)

<a id="sym-1297882"></a>

## UStaticMesh::WantsNegXTriMesh

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2268 · function

```
bool UStaticMesh::WantsNegXTriMesh()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2268–2271

```
2270 Возвращает true
```

<a id="sym-1297883"></a>

## UStaticMesh::GetMeshId

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2272 · prototype

```
void UStaticMesh::GetMeshId(FString & OutMeshId)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354105)

<a id="sym-1297884"></a>

## UStaticMesh::GetNumSectionsWithCollision

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2276 · prototype

```
int32 UStaticMesh::GetNumSectionsWithCollision() const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354001)

Комментарий исходника

```
Return the number of sections of the StaticMesh with collision enabled
```

<a id="sym-1297885"></a>

## UStaticMesh::AddAssetUserData

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2279 · prototype

```
void UStaticMesh::AddAssetUserData(UAssetUserData * InUserData)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354106)

Комментарий исходника

```
~ Begin IInterface_AssetUserData Interface
```

<a id="sym-1297886"></a>

## UStaticMesh::RemoveUserDataOfClass

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2280 · prototype

```
void UStaticMesh::RemoveUserDataOfClass(TSubclassOf<UAssetUserData> InUserDataClass)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354108)

<a id="sym-1297887"></a>

## UStaticMesh::GetAssetUserDataOfClass

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2281 · prototype

```
UAssetUserData * UStaticMesh::GetAssetUserDataOfClass(TSubclassOf<UAssetUserData> InUserDataClass)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354107)

<a id="sym-1297888"></a>

## UStaticMesh::GetAssetUserDataArray

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2282 · prototype

```
const TArray<UAssetUserData * > * UStaticMesh::GetAssetUserDataArray() const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354109)

<a id="sym-1297889"></a>

## UStaticMesh::CreateBodySetup

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2289 · prototype

```
void UStaticMesh::CreateBodySetup()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354110)

Комментарий исходника

```
Create BodySetup for this staticmesh if it doesn't have one
```

<a id="sym-1297890"></a>

## UStaticMesh::CreateNavCollision

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2294 · prototype

```
void UStaticMesh::CreateNavCollision(const bool bIsUpdate=false)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354111)

Комментарий исходника

```
Calculates navigation collision for caching
```

<a id="sym-1297891"></a>

## UStaticMesh::RecreateNavCollision

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2299 · prototype

```
void UStaticMesh::RecreateNavCollision()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354112)

Комментарий исходника

```
Delete current NavCollision and create a new one if needed
```

<a id="sym-1297892"></a>

## UStaticMesh::MarkAsNotHavingNavigationData

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2302 · prototype

```
void UStaticMesh::MarkAsNotHavingNavigationData()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354116)

Комментарий исходника

```
Configures this SM as bHasNavigationData = false and clears stored NavCollision
```

<a id="sym-1297893"></a>

## UStaticMesh::AddSocket

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2309 · prototype

```
void UStaticMesh::AddSocket(UStaticMeshSocket * Socket)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354140)

Комментарий исходника

```
Add a socket object in this StaticMesh.
```

<a id="sym-1297894"></a>

## UStaticMesh::FindSocket

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2316 · prototype

```
class:UStaticMeshSocket * UStaticMesh::FindSocket(FName InSocketName) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354141)

Комментарий исходника

```
Find a socket object in this StaticMesh by name.
Entering NAME_None will return NULL. If there are multiple sockets with the same name, will return the first one.
```

<a id="sym-1297895"></a>

## UStaticMesh::RemoveSocket

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2322 · prototype

```
void UStaticMesh::RemoveSocket(UStaticMeshSocket * Socket)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354142)

Комментарий исходника

```
Remove a socket object in this StaticMesh by providing it's pointer. Use FindSocket() if needed.
```

<a id="sym-1297896"></a>

## UStaticMesh::GetSocketsByTag

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2328 · prototype

```
TArray<UStaticMeshSocket * > UStaticMesh::GetSocketsByTag(const FString & InSocketTag) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354143)

Комментарий исходника

```
Returns a list of sockets with the provided tag.
```

<a id="sym-1297897"></a>

## UStaticMesh::GetVertexColorData

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2336 · prototype

```
void UStaticMesh::GetVertexColorData(TMap<FVector3f,FColor> & VertexColorData)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354117)

Комментарий исходника

```
Returns vertex color data by position.
For matching to reimported meshes that may have changed or copying vertex paint data from mesh to mesh.

@param	VertexColorData		(out)A map of vertex position data and its color. The method fills this map.
```

<a id="sym-1297898"></a>

## UStaticMesh::SetVertexColorData

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2345 · prototype

```
void UStaticMesh::SetVertexColorData(const TMap<FVector3f,FColor> & VertexColorData)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354118)

Комментарий исходника

```
Sets vertex color data by position.
Map of vertex color data by position is matched to the vertex position in the mesh
and nearest matching vertex color is used.

@param	VertexColorData		A map of vertex position data and color.
```

<a id="sym-1297899"></a>

## UStaticMesh::RemoveVertexColors

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2348 · prototype

```
void UStaticMesh::RemoveVertexColors()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354119)

Комментарий исходника

```
Removes all vertex colors from this mesh and rebuilds it (Editor only
```

<a id="sym-1297900"></a>

## UStaticMesh::EnforceLightmapRestrictions

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2351 · prototype

```
void UStaticMesh::EnforceLightmapRestrictions(bool bUseRenderData=true)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354120)

Комментарий исходника

```
Make sure the Lightmap UV point on a valid UVChannel
```

<a id="sym-1297901"></a>

## UStaticMesh::CalculateExtendedBounds

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2354 · prototype

```
void UStaticMesh::CalculateExtendedBounds()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354056)

Комментарий исходника

```
Calculates the extended bounds
```

<a id="sym-1297902"></a>

## UStaticMesh::AreRenderingResourcesInitialized

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2356 · function

```
bool UStaticMesh::AreRenderingResourcesInitialized() const
```

AST · строки 2356–2356

```
2356 Возвращает bRenderingResourcesInitialized
```

<a id="sym-1297903"></a>

## UStaticMesh::GetLODPathName

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2359 · prototype

```
FName UStaticMesh::GetLODPathName(const UStaticMesh * Mesh,int32 LODIndex)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354057)

Комментарий исходника

```
Helper function for resource tracking, construct a name using the mesh's path name and LOD index .
```

<a id="sym-1297904"></a>

## UStaticMesh::SetMaterial

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2367 · prototype

```
void UStaticMesh::SetMaterial(int32 MaterialIndex,UMaterialInterface * NewMaterial)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354132)

Комментарий исходника

```
Sets a Material given a Material Index
```

<a id="sym-1297905"></a>

## UStaticMesh::CanLODsShareStaticLighting

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2372 · prototype

```
bool UStaticMesh::CanLODsShareStaticLighting() const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354136)

Комментарий исходника

```
Returns true if LODs of this static mesh may share texture lightmaps.
```

<a id="sym-1297906"></a>

## UStaticMesh::GetLODGroups

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2377 · prototype

```
void UStaticMesh::GetLODGroups(TArray<FName> & OutLODGroups)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353912)

Комментарий исходника

```
Retrieves the names of all LOD groups.
```

<a id="sym-1297907"></a>

## UStaticMesh::GetLODGroupsDisplayNames

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2382 · prototype

```
void UStaticMesh::GetLODGroupsDisplayNames(TArray<FText> & OutLODGroupsDisplayNames)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353913)

Комментарий исходника

```
Retrieves the localized display names of all LOD groups.
```

<a id="sym-1297908"></a>

## UStaticMesh::GenerateLodsInPackage

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2384 · prototype

```
void UStaticMesh::GenerateLodsInPackage()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354139)

<a id="sym-1297909"></a>

## UStaticMesh::PostDuplicate

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2386 · prototype

```
void UStaticMesh::PostDuplicate(bool bDuplicateForPIE)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353917)

<a id="sym-1297910"></a>

## UStaticMesh::OnPreMeshBuild

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2389 · function

```
FOnPreMeshBuild & UStaticMesh::OnPreMeshBuild()
```

Границы Ctags · строки 2389–2389

```
2389 Возвращает PreMeshBuild
```

<a id="sym-1297911"></a>

## UStaticMesh::OnPostMeshBuild

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2392 · function

```
FOnPostMeshBuild & UStaticMesh::OnPostMeshBuild()
```

Границы Ctags · строки 2392–2392

```
2392 Возвращает PostMeshBuild
```

<a id="sym-1297912"></a>

## UStaticMesh::IsReductionActive

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2396 · prototype

```
bool UStaticMesh::IsReductionActive(int32 LODIndex) const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353914)

Комментарий исходника

```
Return true if the reduction settings are setup to reduce a LOD
```

<a id="sym-1297913"></a>

## UStaticMesh::GetReductionSettings

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2399 · prototype

```
struct:FMeshReductionSettings UStaticMesh::GetReductionSettings(int32 LODIndex) const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353915)

Комментарий исходника

```
Get a copy of the reduction settings for a specified LOD index.
```

<a id="sym-1297914"></a>

## UStaticMesh::GetEnableLODStreaming

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2402 · prototype

```
bool UStaticMesh::GetEnableLODStreaming(const class ITargetPlatform * TargetPlatform) const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353916)

Комментарий исходника

```
Get whether this mesh should use LOD streaming for the given platform.
```

<a id="sym-1297915"></a>

## UStaticMesh::GetPlatformStaticMeshRenderData

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2405 · prototype

```
FStaticMeshRenderData & UStaticMesh::GetPlatformStaticMeshRenderData(UStaticMesh * Mesh,const ITargetPlatform * Platform)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354019)

Комментарий исходника

```
Get a static mesh render data for requested platform.
```

<a id="sym-1297916"></a>

## UStaticMesh::ConvertLegacyLODDistance

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2411 · prototype

```
void UStaticMesh::ConvertLegacyLODDistance()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354137)

Комментарий исходника

```
Converts legacy LODDistance in the source models to Display Factor
```

<a id="sym-1297917"></a>

## UStaticMesh::ConvertLegacyLODScreenArea

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2416 · prototype

```
void UStaticMesh::ConvertLegacyLODScreenArea()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354138)

Комментарий исходника

```
Converts legacy LOD screen area in the source models to resolution-independent screen size
```

<a id="sym-1297918"></a>

## UStaticMesh::FixupZeroTriangleSections

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2421 · prototype

```
void UStaticMesh::FixupZeroTriangleSections()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354197)

Комментарий исходника

```
Fixes up static meshes that were imported with sections that had zero triangles.
```

<a id="sym-1297919"></a>

## UStaticMesh::ConvertLegacySourceData

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2426 · prototype

```
void UStaticMesh::ConvertLegacySourceData()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354046)

Комментарий исходника

```
Converts legacy RawMesh to MeshDescription.
```

<a id="sym-1297920"></a>

## UStaticMesh::CanBuild

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2431 · prototype

```
bool UStaticMesh::CanBuild() const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354179)

Комментарий исходника

```
Verify if the static mesh can be built.
```

<a id="sym-1297921"></a>

## UStaticMesh::BeginBuildInternal

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2436 · prototype

```
void UStaticMesh::BeginBuildInternal(FStaticMeshBuildContext * Context=nullptr)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354189)

Комментарий исходника

```
Initial step for the static mesh building process - Can't be done in parallel.
```

<a id="sym-1297922"></a>

## UStaticMesh::ExecuteBuildInternal

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2441 · prototype

```
bool UStaticMesh::ExecuteBuildInternal(const FBuildParameters & BuildParameters)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354190)

Комментарий исходника

```
Build the static mesh
```

<a id="sym-1297923"></a>

## UStaticMesh::FinishBuildInternal

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2446 · prototype

```
void UStaticMesh::FinishBuildInternal(const TArray<IStaticMeshComponent * > & InAffectedComponents,bool bHasRenderDataChanged,bool bShouldComputeExtendedBounds=true)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354191)

Комментарий исходника

```
Complete the static mesh building process - Can't be done in parallel.
```

<a id="sym-1297924"></a>

## UStaticMesh::LoadMeshDescription

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2452 · prototype

```
bool UStaticMesh::LoadMeshDescription(int32 LodIndex,FMeshDescription & OutMeshDescription) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354026)

Комментарий исходника

```
Deserialize MeshDescription for the specified LodIndex from BulkData, DDC or RawMesh.
```

<a id="sym-1297925"></a>

## UStaticMesh::CacheDerivedData

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2459 · prototype

```
void UStaticMesh::CacheDerivedData()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354053)

Комментарий исходника

```
Caches derived renderable data.
```

<a id="sym-1297926"></a>

## UStaticMesh::GetBuildRequiredMemoryEstimate

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2464 · prototype

```
int64 UStaticMesh::GetBuildRequiredMemoryEstimate() const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354064)

Комментарий исходника

```
Get an estimate of the peak amount of memory required to build this mesh.
```

<a id="sym-1297927"></a>

## UStaticMesh::PrepareDerivedDataForActiveTargetPlatforms

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2469 · prototype

```
void UStaticMesh::PrepareDerivedDataForActiveTargetPlatforms()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354055)

Комментарий исходника

```
Caches derived renderable for cooked platforms currently active.
```

<a id="sym-1297928"></a>

## UStaticMesh::CheckForValidMinLODs

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2478 · prototype

```
void UStaticMesh::CheckForValidMinLODs(FPerQualityLevelInt & QualityLocalMinLOD,FPerPlatformInt & LocalMinLOD,int32 & OutMinAvailableLOD,TArray<TPair<int32,FName>> & OutInvalidMinLODs) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354072)

<a id="sym-1297929"></a>

## UStaticMesh::CheckForMissingShaderModels

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2479 · prototype

```
void UStaticMesh::CheckForMissingShaderModels()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354074)

<a id="sym-1297930"></a>

## UStaticMesh::BeginPostLoadInternal

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2498 · prototype

```
void UStaticMesh::BeginPostLoadInternal(FStaticMeshPostLoadContext & Context)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354068)

Комментарий исходника

```
Initial step for the Post Load process - Can't be done in parallel.
```

<a id="sym-1297931"></a>

## UStaticMesh::ExecutePostLoadInternal

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2503 · prototype

```
void UStaticMesh::ExecutePostLoadInternal(FStaticMeshPostLoadContext & Context)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354069)

Комментарий исходника

```
Thread-safe part of the Post Load
```

<a id="sym-1297932"></a>

## UStaticMesh::FinishPostLoadInternal

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2508 · prototype

```
void UStaticMesh::FinishPostLoadInternal(FStaticMeshPostLoadContext & Context)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354078)

Комментарий исходника

```
Complete the static mesh postload process - Can't be done in parallel.
```

<a id="sym-1297933"></a>

## FStaticMeshCompilationContext::FStaticMeshCompilationContext

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2514 · prototype

```
FStaticMeshCompilationContext::FStaticMeshCompilationContext()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354167)

<a id="sym-1297934"></a>

## FStaticMeshCompilationContext::FStaticMeshCompilationContext

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2516 · prototype

```
FStaticMeshCompilationContext::FStaticMeshCompilationContext(const FStaticMeshCompilationContext &)
```

Явное объявление · строки 2516–2516

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1297935"></a>

## FStaticMeshCompilationContext::operator =

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2517 · prototype

```
FStaticMeshCompilationContext & FStaticMeshCompilationContext::operator =(const FStaticMeshCompilationContext &)
```

Явное объявление · строки 2517–2517

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1297936"></a>

## FStaticMeshCompilationContext::FStaticMeshCompilationContext

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2519 · prototype

```
FStaticMeshCompilationContext::FStaticMeshCompilationContext(FStaticMeshCompilationContext &&)
```

Явное объявление · строки 2519–2519

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1297937"></a>

## FStaticMeshCompilationContext::operator =

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2520 · prototype

```
FStaticMeshCompilationContext & FStaticMeshCompilationContext::operator =(FStaticMeshCompilationContext &&)
```

Явное объявление · строки 2520–2520

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1297938"></a>

## FStaticMeshBuildContext::FStaticMeshBuildContext

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2538 · function

```
FStaticMeshBuildContext::FStaticMeshBuildContext(const UStaticMesh::FBuildParameters & InBuildParameters)
```

AST · строки 2538–2541

```
2539 Инициализирует — : BuildParameters(InBuildParameters)
2540 Пустое тело функции.
```

<a id="sym-1297939"></a>

## FStaticMeshBuildParameters::FStaticMeshBuildParameters

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2549 · function

```
FStaticMeshBuildParameters::FStaticMeshBuildParameters(UStaticMesh * InStaticMesh,const ITargetPlatform * InTargetPlatform,const FStaticMeshLODGroup & InLODGroup)
```

AST · строки 2549–2553

```
2550 Инициализирует — : StaticMesh(InStaticMesh) , TargetPlatform(InTargetPlatform) , LODGroup(InLODGroup)
2553 Пустое тело функции.
```

<a id="sym-1297940"></a>

## UE::Private::StaticMesh::BuildStaticMeshDerivedDataKey

Source/Runtime/Engine/Classes/Engine/StaticMesh.h, строка 2563 · prototype

```
FString UE::Private::StaticMesh::BuildStaticMeshDerivedDataKey(const ITargetPlatform * TargetPlatform,UStaticMesh * Mesh,const FStaticMeshLODGroup & LODGroup)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353925)

<a id="sym-1297941"></a>

## AStaticMeshActor::PostInitializeComponents

Source/Runtime/Engine/Classes/Engine/StaticMeshActor.h, строка 29 · prototype

```
void AStaticMeshActor::PostInitializeComponents()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354169)

<a id="sym-1297942"></a>

## AStaticMeshActor::SetMobility

Source/Runtime/Engine/Classes/Engine/StaticMeshActor.h, строка 45 · prototype

```
void AStaticMeshActor::SetMobility(EComponentMobility::Type InMobility)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354171)

Комментарий исходника

```
Function to change mobility type
```

<a id="sym-1297943"></a>

## AStaticMeshActor::CheckForErrors

Source/Runtime/Engine/Classes/Engine/StaticMeshActor.h, строка 49 · prototype

```
void AStaticMeshActor::CheckForErrors()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354177)

<a id="sym-1297944"></a>

## AStaticMeshActor::GetReferencedContentObjects

Source/Runtime/Engine/Classes/Engine/StaticMeshActor.h, строка 50 · prototype

```
bool AStaticMeshActor::GetReferencedContentObjects(TArray<UObject * > & Objects) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354175)

<a id="sym-1297945"></a>

## AStaticMeshActor::PostLoad

Source/Runtime/Engine/Classes/Engine/StaticMeshActor.h, строка 51 · prototype

```
void AStaticMeshActor::PostLoad()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354176)

<a id="sym-1297946"></a>

## AStaticMeshActor::Serialize

Source/Runtime/Engine/Classes/Engine/StaticMeshActor.h, строка 53 · prototype

```
void AStaticMeshActor::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354172)

<a id="sym-1297947"></a>

## AStaticMeshActor::GetGeometryGatheringMode

Source/Runtime/Engine/Classes/Engine/StaticMeshActor.h, строка 57 · function

```
ENavDataGatheringMode AStaticMeshActor::GetGeometryGatheringMode() const
```

AST · строки 57–57

```
57 Возвращает ENavDataGatheringMode::Default
```

<a id="sym-1297948"></a>

## AStaticMeshActor::GetDetailedInfoInternal

Source/Runtime/Engine/Classes/Engine/StaticMeshActor.h, строка 62 · prototype

```
FString AStaticMeshActor::GetDetailedInfoInternal() const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354170)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-1297949"></a>

## AStaticMeshActor::LoadedFromAnotherClass

Source/Runtime/Engine/Classes/Engine/StaticMeshActor.h, строка 64 · prototype

```
void AStaticMeshActor::LoadedFromAnotherClass(const FName & OldClassName)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354173)

<a id="sym-1297950"></a>

## AStaticMeshActor::PostEditChangeChainProperty

Source/Runtime/Engine/Classes/Engine/StaticMeshActor.h, строка 65 · prototype

```
void AStaticMeshActor::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354174)

<a id="sym-1297951"></a>

## AStaticMeshActor::GetStaticMeshComponent

Source/Runtime/Engine/Classes/Engine/StaticMeshActor.h, строка 71 · function

```
class:UStaticMeshComponent * AStaticMeshActor::GetStaticMeshComponent() const
```

AST · строки 71–71

```
71 Возвращает StaticMeshComponent
```

<a id="sym-1297952"></a>

## UStaticMeshSocket::GetSocketMatrix

Source/Runtime/Engine/Classes/Engine/StaticMeshSocket.h, строка 50 · prototype

```
bool UStaticMeshSocket::GetSocketMatrix(FMatrix & OutMatrix,class UStaticMeshComponent const * MeshComp) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354162)

Комментарий исходника

```
Utility that returns the current matrix for this socket. Returns false if socket was not valid
```

<a id="sym-1297953"></a>

## UStaticMeshSocket::GetSocketTransform

Source/Runtime/Engine/Classes/Engine/StaticMeshSocket.h, строка 53 · prototype

```
bool UStaticMeshSocket::GetSocketTransform(FTransform & OutTransform,class UStaticMeshComponent const * MeshComp) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354163)

Комментарий исходника

```
Utility that returns the current transform for this socket. Returns false if socket was not valid
```

<a id="sym-1297954"></a>

## UStaticMeshSocket::AttachActor

Source/Runtime/Engine/Classes/Engine/StaticMeshSocket.h, строка 63 · prototype

```
bool UStaticMeshSocket::AttachActor(AActor * Actor,class UStaticMeshComponent * MeshComp) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354164)

Комментарий исходника

```
Utility to associate an actor with a socket

@param	Actor			The actor to attach to the socket
@param	MeshComp		The static mesh component associated with this socket.

@return	bool			true if successful, false if not
```

<a id="sym-1297955"></a>

## UStaticMeshSocket::Serialize

Source/Runtime/Engine/Classes/Engine/StaticMeshSocket.h, строка 65 · prototype

```
void UStaticMeshSocket::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354166)

<a id="sym-1297956"></a>

## UStaticMeshSocket::DECLARE_EVENT_TwoParams

Source/Runtime/Engine/Classes/Engine/StaticMeshSocket.h, строка 70 · prototype

```
UStaticMeshSocket::DECLARE_EVENT_TwoParams(UStaticMeshSocket,FChangedEvent,const class UStaticMeshSocket *,const class FProperty *)
```

Явное объявление · строки 70–70

```
Объявляет событие. Аргументы объявления — (UStaticMeshSocket,FChangedEvent,const class UStaticMeshSocket *,const class FProperty *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-1297957"></a>

## UStaticMeshSocket::OnPropertyChanged

Source/Runtime/Engine/Classes/Engine/StaticMeshSocket.h, строка 71 · function

```
FChangedEvent & UStaticMeshSocket::OnPropertyChanged()
```

Границы Ctags · строки 71–71

```
71 Возвращает ChangedEvent
```

<a id="sym-1297958"></a>

## UStaticMeshSocket::PostEditChangeProperty

Source/Runtime/Engine/Classes/Engine/StaticMeshSocket.h, строка 74 · prototype

```
void UStaticMeshSocket::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354165)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1297959"></a>

## UStaticMeshDescriptionBulkData::UStaticMeshDescriptionBulkData

Source/Runtime/Engine/Classes/Engine/StaticMeshSourceData.h, строка 28 · prototype

```
UStaticMeshDescriptionBulkData::UStaticMeshDescriptionBulkData()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354375)

<a id="sym-1297960"></a>

## FStaticMeshSourceModel::IsRawMeshEmpty

Source/Runtime/Engine/Classes/Engine/StaticMeshSourceData.h, строка 57 · prototype

```
bool FStaticMeshSourceModel::IsRawMeshEmpty() const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354381)

Комментарий исходника

```
Accessor to Load and save the raw mesh or the mesh description depending on the editor settings.
Temporary until we deprecate the RawMesh.
```

<a id="sym-1297961"></a>

## FStaticMeshSourceModel::LoadRawMesh

Source/Runtime/Engine/Classes/Engine/StaticMeshSourceData.h, строка 58 · prototype

```
void FStaticMeshSourceModel::LoadRawMesh(struct FRawMesh & OutRawMesh) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354382)

<a id="sym-1297962"></a>

## FStaticMeshSourceModel::SaveRawMesh

Source/Runtime/Engine/Classes/Engine/StaticMeshSourceData.h, строка 59 · prototype

```
void FStaticMeshSourceModel::SaveRawMesh(struct FRawMesh & InRawMesh,bool bConvertToMeshdescription=true)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354383)

<a id="sym-1297963"></a>

## FStaticMeshSourceModel::FillMaterialName

Source/Runtime/Engine/Classes/Engine/StaticMeshSourceData.h, строка 61 · prototype

```
void FStaticMeshSourceModel::FillMaterialName(TMap<int32,FName> & OutMaterialMap) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354398)

<a id="sym-1297964"></a>

## FStaticMeshSourceModel::GetStaticMeshOwner

Source/Runtime/Engine/Classes/Engine/StaticMeshSourceData.h, строка 91 · prototype

```
UStaticMesh * FStaticMeshSourceModel::GetStaticMeshOwner() const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354384)

Комментарий исходника

```
Returns the static mesh which owns this source model.
```

<a id="sym-1297965"></a>

## FStaticMeshSourceModel::IsSourceModelInitialized

Source/Runtime/Engine/Classes/Engine/StaticMeshSourceData.h, строка 97 · prototype

```
bool FStaticMeshSourceModel::IsSourceModelInitialized() const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354385)

Комментарий исходника

```
Verify that this SourceModel has been fully initialized. It may still not contain valid data ( use IsMeshDescriptionValid() for that )
Currently this checks if StaticMeshDescriptionBulkData is allocated, which the other functions below all require via checks.
```

<a id="sym-1297966"></a>

## FStaticMeshSourceModel::CreateMeshDescription

Source/Runtime/Engine/Classes/Engine/StaticMeshSourceData.h, строка 102 · prototype

```
FMeshDescription * FStaticMeshSourceModel::CreateMeshDescription()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354393)

Комментарий исходника

```
Create a new MeshDescription object
```

<a id="sym-1297967"></a>

## FStaticMeshSourceModel::LoadMeshDescription

Source/Runtime/Engine/Classes/Engine/StaticMeshSourceData.h, строка 112 · prototype

```
bool FStaticMeshSourceModel::LoadMeshDescription(FMeshDescription & OutMeshDescription) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354386)

Комментарий исходника

```
Tries to initialize a MeshDescription into the given FMeshDescription object, returning whether it was successful.
It will try the following steps in order to obtain it:
- if there's valid StaticMeshDescriptionBulkData, unpack it from that
- if there's a valid DDC entry from a previously converted RawMesh, load it and unpack it
- if there's a valid RawMesh, convert it to MeshDescription and return that.
If all the above failed, then return failure.
```

<a id="sym-1297968"></a>

## FStaticMeshSourceModel::CloneMeshDescription

Source/Runtime/Engine/Classes/Engine/StaticMeshSourceData.h, строка 118 · prototype

```
bool FStaticMeshSourceModel::CloneMeshDescription(FMeshDescription & OutMeshDescription) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354387)

Комментарий исходника

```
If there's a valid cached MeshDescription, return a copy of it.
Otherwise unpack the mesh description from bulk data and return the result (without caching it).
```

<a id="sym-1297969"></a>

## FStaticMeshSourceModel::GetOrCacheMeshDescription

Source/Runtime/Engine/Classes/Engine/StaticMeshSourceData.h, строка 123 · prototype

```
FMeshDescription * FStaticMeshSourceModel::GetOrCacheMeshDescription()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354388)

Комментарий исходника

```
Gets the cached mesh description if there was one, otherwise loads, caches and returns it.
```

<a id="sym-1297970"></a>

## FStaticMeshSourceModel::GetCachedMeshDescription

Source/Runtime/Engine/Classes/Engine/StaticMeshSourceData.h, строка 128 · prototype

```
FMeshDescription * FStaticMeshSourceModel::GetCachedMeshDescription() const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354389)

Комментарий исходника

```
Gets the cached mesh description, or nullptr if there wasn't one
```

<a id="sym-1297971"></a>

## FStaticMeshSourceModel::GetCachedStaticMeshDescription

Source/Runtime/Engine/Classes/Engine/StaticMeshSourceData.h, строка 133 · prototype

```
UStaticMeshDescription * FStaticMeshSourceModel::GetCachedStaticMeshDescription() const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354390)

Комментарий исходника

```
Gets the cached StaticMeshDescription if there is one, or nullptr if not.
```

<a id="sym-1297972"></a>

## FStaticMeshSourceModel::GetMeshDescriptionBulkData

Source/Runtime/Engine/Classes/Engine/StaticMeshSourceData.h, строка 138 · prototype

```
FMeshDescriptionBulkData * FStaticMeshSourceModel::GetMeshDescriptionBulkData() const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354391)

Комментарий исходника

```
Gets the mesh description bulk data, or nullptr if not valid
```

<a id="sym-1297973"></a>

## FStaticMeshSourceModel::IsMeshDescriptionValid

Source/Runtime/Engine/Classes/Engine/StaticMeshSourceData.h, строка 143 · prototype

```
bool FStaticMeshSourceModel::IsMeshDescriptionValid() const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354392)

Комментарий исходника

```
Returns whether the cached mesh description is valid or not
```

<a id="sym-1297974"></a>

## FStaticMeshSourceModel::CommitMeshDescription

Source/Runtime/Engine/Classes/Engine/StaticMeshSourceData.h, строка 148 · prototype

```
void FStaticMeshSourceModel::CommitMeshDescription(bool bUseHashAsGuid)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354394)

Комментарий исходника

```
Commits the cached mesh description to bulk data
```

<a id="sym-1297975"></a>

## FStaticMeshSourceModel::ClearMeshDescription

Source/Runtime/Engine/Classes/Engine/StaticMeshSourceData.h, строка 153 · prototype

```
void FStaticMeshSourceModel::ClearMeshDescription()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354395)

Комментарий исходника

```
Clears the cached mesh description
```

<a id="sym-1297976"></a>

## FStaticMeshSourceModel::ResetReductionSetting

Source/Runtime/Engine/Classes/Engine/StaticMeshSourceData.h, строка 155 · prototype

```
void FStaticMeshSourceModel::ResetReductionSetting()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354396)

<a id="sym-1297977"></a>

## FStaticMeshSourceModel::FStaticMeshSourceModel

Source/Runtime/Engine/Classes/Engine/StaticMeshSourceData.h, строка 195 · prototype

```
FStaticMeshSourceModel::FStaticMeshSourceModel()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354376)

Комментарий исходника

```
Default constructor.
```

<a id="sym-1297978"></a>

## FStaticMeshSourceModel::~FStaticMeshSourceModel

Source/Runtime/Engine/Classes/Engine/StaticMeshSourceData.h, строка 198 · prototype

```
FStaticMeshSourceModel::~FStaticMeshSourceModel()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354377)

Комментарий исходника

```
Destructor.
```

<a id="sym-1297979"></a>

## FStaticMeshSourceModel::FStaticMeshSourceModel

Source/Runtime/Engine/Classes/Engine/StaticMeshSourceData.h, строка 201 · prototype

```
FStaticMeshSourceModel::FStaticMeshSourceModel(const FStaticMeshSourceModel &)
```

Явное объявление · строки 201–201

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1297980"></a>

## FStaticMeshSourceModel::operator =

Source/Runtime/Engine/Classes/Engine/StaticMeshSourceData.h, строка 202 · prototype

```
FStaticMeshSourceModel & FStaticMeshSourceModel::operator =(const FStaticMeshSourceModel &)
```

Явное объявление · строки 202–202

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1297981"></a>

## FStaticMeshSourceModel::FStaticMeshSourceModel

Source/Runtime/Engine/Classes/Engine/StaticMeshSourceData.h, строка 205 · prototype

```
FStaticMeshSourceModel::FStaticMeshSourceModel(FStaticMeshSourceModel && Other)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354378)

Комментарий исходника

```
Handle moving gracefully
```

<a id="sym-1297982"></a>

## FStaticMeshSourceModel::operator =

Source/Runtime/Engine/Classes/Engine/StaticMeshSourceData.h, строка 206 · prototype

```
FStaticMeshSourceModel & FStaticMeshSourceModel::operator =(FStaticMeshSourceModel && Other)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354379)

<a id="sym-1297983"></a>

## FStaticMeshSourceModel::CreateSubObjects

Source/Runtime/Engine/Classes/Engine/StaticMeshSourceData.h, строка 209 · prototype

```
void FStaticMeshSourceModel::CreateSubObjects(UStaticMesh * Owner)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354380)

Комментарий исходника

```
Initialize
```

<a id="sym-1297984"></a>

## FStaticMeshSourceModel::SerializeBulkData

Source/Runtime/Engine/Classes/Engine/StaticMeshSourceData.h, строка 213 · prototype

```
void FStaticMeshSourceModel::SerializeBulkData(FArchive & Ar,UObject * Owner)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354397)

Комментарий исходника

```
Serializes bulk data.
```

<a id="sym-1297985"></a>

## FStaticMeshSourceModel::ConvertRawMesh

Source/Runtime/Engine/Classes/Engine/StaticMeshSourceData.h, строка 215 · prototype

```
void FStaticMeshSourceModel::ConvertRawMesh(int32 LodIndex)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354401)

<a id="sym-1297986"></a>

## UE::StreamableManager::Private::WrapDelegate

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 58 · function

```
FStreamableDelegateWithHandle UE::StreamableManager::Private::WrapDelegate(const FStreamableDelegate & InDelegate)
```

AST · строки 58–71

```
60 Если (InDelegate.IsBound())
62   Возвращает FStreamableDelegateWithHandle::CreateLambda( [InDelegate](TSharedPtr<FStreamableHandle>) { // Delegates may get tick delayed so may not be safe to call if bound to a GC'd object InDelegate.ExecuteIfBound(); })
70 Возвращает FStreamableDelegateWithHandle()
```

<a id="sym-1297987"></a>

## UE::StreamableManager::Private::WrapDelegate::__anoncbbaac100102

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 64 · function

```
UE::StreamableManager::Private::WrapDelegate::__anoncbbaac100102(TSharedPtr<FStreamableHandle>)
```

Лямбда AST · строки 64–67

```
63 Захват лямбды — [InDelegate]
66 Вызывает InDelegate.ExecuteIfBound()
```

<a id="sym-1297988"></a>

## UE::StreamableManager::Private::WrapDelegate

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 73 · function

```
FStreamableDelegateWithHandle UE::StreamableManager::Private::WrapDelegate(FStreamableDelegate && InDelegate)
```

AST · строки 73–86

```
75 Если (InDelegate.IsBound())
77   Возвращает FStreamableDelegateWithHandle::CreateLambda( [InDelegate = MoveTemp(InDelegate)](TSharedPtr<FStreamableHandle>) { // Delegates may get tick delayed so may not be safe to call if bound to a GC'd object InDelegate.ExecuteIfBound(); })
85 Возвращает FStreamableDelegateWithHandle()
```

<a id="sym-1297989"></a>

## UE::StreamableManager::Private::WrapDelegate::__anoncbbaac100202

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 79 · function

```
UE::StreamableManager::Private::WrapDelegate::__anoncbbaac100202(TSharedPtr<FStreamableHandle>)
```

Лямбда AST · строки 79–82

```
78 Захват лямбды — [InDelegate = MoveTemp(InDelegate)]
81 Вызывает InDelegate.ExecuteIfBound()
```

<a id="sym-1297990"></a>

## FStreamableDownloadCachePin::FStreamableDownloadCachePin

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 96 · prototype

```
FStreamableDownloadCachePin::FStreamableDownloadCachePin()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354480)

<a id="sym-1297991"></a>

## FStreamableDownloadCachePin::~FStreamableDownloadCachePin

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 97 · prototype

```
FStreamableDownloadCachePin::~FStreamableDownloadCachePin()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354481)

<a id="sym-1297992"></a>

## FStreamableDownloadCachePin::Create

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 100 · function

```
FStreamableDownloadCachePin FStreamableDownloadCachePin::Create(DebugNameType && DebugNameOrLocation)
```

AST · строки 100–115

```
102 Объявляет — FStreamableDownloadCachePin Result;
103 Если (std::is_same_v<std::decay_t<DebugNameType>, UE::FSourceLocation>)
105   Записывает в Result.ContentHandle значение UE::IoStore::FOnDemandContentHandle::Create( UE::SourceLocation::FileAndLine(DebugNameOrLocation).ToString())
108 Иначе
110   Записывает в Result.ContentHandle значение UE::IoStore::FOnDemandContentHandle::Create( Forward<DebugNameType>(DebugNameOrLocation))
114 Возвращает Result
```

<a id="sym-1297993"></a>

## FStreamableDownloadCachePin::GetDebugName

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 117 · prototype

```
FString FStreamableDownloadCachePin::GetDebugName() const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354482)

<a id="sym-1297994"></a>

## FStreamableDownloadCachePin::Release

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 119 · prototype

```
void FStreamableDownloadCachePin::Release()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354483)

<a id="sym-1297995"></a>

## FStreamableDownloadCachePin::IsValid

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 120 · prototype

```
bool FStreamableDownloadCachePin::IsValid() const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354484)

<a id="sym-1297996"></a>

## FStreamableDownloadCachePin::operator bool

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 121 · function

```
FStreamableDownloadCachePin::operator bool() const
```

Возвращает результат IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 121–121

```
121 Возвращает IsValid()
```

<a id="sym-1297997"></a>

## FStreamableDownloadCachePin::operator ==

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 122 · prototype

```
bool FStreamableDownloadCachePin::operator ==(FStreamableDownloadCachePin & Other) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354485)

<a id="sym-1297998"></a>

## FStreamableHandleContextDataBase::GetInstanceTypeId

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 148 · function

```
TStreamableHandleContextDataTypeID FStreamableHandleContextDataBase::GetInstanceTypeId() const
```

AST · строки 148–151

```
150 Возвращает InstanceTypeId
```

<a id="sym-1297999"></a>

## FStreamableHandleContextDataBase::IsType

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 152 · function

```
bool FStreamableHandleContextDataBase::IsType() const
```

AST · строки 152–155

```
154 Возвращает GetInstanceTypeId() == SubClassType::GetClassTypeId()
```

<a id="sym-1298000"></a>

## FStreamableHandleContextDataBase::FStreamableHandleContextDataBase

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 158 · function

```
FStreamableHandleContextDataBase::FStreamableHandleContextDataBase(TStreamableHandleContextDataTypeID TypeId)
```

AST · строки 158–160

```
159 Инициализирует — : InstanceTypeId(TypeId)
160 Пустое тело функции.
```

