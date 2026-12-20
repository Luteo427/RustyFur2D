# Записи 1266001–1267000

[По модулям](README.md) · [Предыдущий том](symbols-1266.md) · [Следующий том](symbols-1268.md)

<a id="sym-1266001"></a>

## FD3D12Adapter::InitDXGIFactoryVariants

Source/Runtime/D3D12RHI/Private/D3D12Adapter.cpp, строка 1809 · function

```
void FD3D12Adapter::InitDXGIFactoryVariants(IDXGIFactory2 * InDxgiFactory2)
```

AST · строки 1809–1826

```
1811 Ветка препроцессора — #if DXGI_MAX_FACTORY_INTERFACE >= 3
1812   Вызывает InDxgiFactory2->QueryInterface(IID_PPV_ARGS(DxgiFactory3.GetInitReference()))
1814 Ветка препроцессора — #if DXGI_MAX_FACTORY_INTERFACE >= 4
1815   Вызывает InDxgiFactory2->QueryInterface(IID_PPV_ARGS(DxgiFactory4.GetInitReference()))
1817 Ветка препроцессора — #if DXGI_MAX_FACTORY_INTERFACE >= 5
1818   Вызывает InDxgiFactory2->QueryInterface(IID_PPV_ARGS(DxgiFactory5.GetInitReference()))
1820 Ветка препроцессора — #if DXGI_MAX_FACTORY_INTERFACE >= 6
1821   Вызывает InDxgiFactory2->QueryInterface(IID_PPV_ARGS(DxgiFactory6.GetInitReference()))
1823 Ветка препроцессора — #if DXGI_MAX_FACTORY_INTERFACE >= 7
1824   Вызывает InDxgiFactory2->QueryInterface(IID_PPV_ARGS(DxgiFactory7.GetInitReference()))
```

<a id="sym-1266002"></a>

## FD3D12Adapter::EnumAdapters

Source/Runtime/D3D12RHI/Private/D3D12Adapter.cpp, строка 1828 · function

```
HRESULT FD3D12Adapter::EnumAdapters(IDXGIAdapter ** TempAdapter) const
```

AST · строки 1828–1835

```
1830 Ветка препроцессора — #if DXGI_MAX_FACTORY_INTERFACE >= 6
1831   Возвращает FD3D12AdapterDesc::EnumAdapters(Desc.AdapterIndex, Desc.GpuPreference, DxgiFactory2, DxgiFactory6, TempAdapter)
1832   Ветка препроцессора — #else
1833     Возвращает DxgiFactory2->EnumAdapters(Desc.AdapterIndex, TempAdapter)
```

<a id="sym-1266003"></a>

## FD3D12Adapter::EndFrame

Source/Runtime/D3D12RHI/Private/D3D12Adapter.cpp, строка 1837 · function

```
void FD3D12Adapter::EndFrame()
```

AST · строки 1837–1875

```
1839 Перебор — for (uint32 GPUIndex : FRHIGPUMask::All())
1841   Объявляет — uint64 FrameLag = 20;
1842   Вызывает GetUploadHeapAllocator(GPUIndex).CleanUpAllocations(FrameLag)
1845 Если (TransientMemoryCache)
1847   Вызывает TransientMemoryCache->GarbageCollect()
1850 Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
1851   Перебор — for (uint32 GPUIndex : FRHIGPUMask::All())
1853     Вызывает GetDevice(GPUIndex)->GetBindlessDescriptorManager().GarbageCollect()
1857 Ветка препроцессора — #if TRACK_RESOURCE_ALLOCATIONS
1858   Объявляет — FScopeLock Lock(&TrackedAllocationDataCS);
1861   Объявляет — int32 ReleaseCount = 0;
1862   Объявляет — uint64 CurrentFrameID = GetFrameFence().GetNextFenceToSignal();
1863   Цикл — for (; ReleaseCount < ReleasedAllocationData.Num(); ++ReleaseCount)
1865     Если (ReleasedAllocationData[ReleaseCount].ReleasedFrameID + GTrackedReleasedAllocationFrameRetention > CurrentFrameID)
1867       Выходит из ближайшего цикла или switch — break;
1870   Если (ReleaseCount > 0)
1872     Вызывает ReleasedAllocationData.RemoveAt(0, ReleaseCount, EAllowShrinking::No)
```

<a id="sym-1266004"></a>

## FD3D12Adapter::GetTransientUniformBufferAllocator

Source/Runtime/D3D12RHI/Private/D3D12Adapter.cpp, строка 1877 · function

```
FD3D12FastConstantAllocator & FD3D12Adapter::GetTransientUniformBufferAllocator()
```

Границы Ctags · строки 1877–1892

```
1880 Возвращает FTransientUniformBufferAllocator::Get([this]() -> FTransientUniformBufferAllocator* { FTransientUniformBufferAllocator* Alloc = new FTransientUniformBufferAllocator(this, Devices[0], FRHIGPUMask::All()); // Register so the underlying resource location can be freed during adapter cleanup instead of when thread local allocation is destroyed { FScopeLock Lock(&TransientUniformBufferAllocatorsCS); TransientUniformBufferAllocators.Add(Alloc); } return Alloc; })
```

<a id="sym-1266005"></a>

## FD3D12Adapter::GetTransientUniformBufferAllocator::__anone39282020302

Source/Runtime/D3D12RHI/Private/D3D12Adapter.cpp, строка 1881 · function

```
FTransientUniformBufferAllocator * FD3D12Adapter::GetTransientUniformBufferAllocator::__anone39282020302()
```

Лямбда AST · строки 1881–1891

```
1880 Захват лямбды — [this]
1882 Объявляет — FTransientUniformBufferAllocator* Alloc = new FTransientUniformBufferAllocator(this, Devices[0], FRHIGPUMask::All());
1886 Объявляет — FScopeLock Lock(&TransientUniformBufferAllocatorsCS);
1887 Вызывает TransientUniformBufferAllocators.Add(Alloc)
1890 Возвращает Alloc
```

<a id="sym-1266006"></a>

## FD3D12Adapter::ReleaseTransientUniformBufferAllocator

Source/Runtime/D3D12RHI/Private/D3D12Adapter.cpp, строка 1894 · function

```
void FD3D12Adapter::ReleaseTransientUniformBufferAllocator(FTransientUniformBufferAllocator * InAllocator)
```

AST · строки 1894–1898

```
1896 Объявляет — FScopeLock Lock(&TransientUniformBufferAllocatorsCS);
1897 Вызывает verify(TransientUniformBufferAllocators.Remove(InAllocator) == 1)
```

<a id="sym-1266007"></a>

## FD3D12Adapter::CollectMemoryStats

Source/Runtime/D3D12RHI/Private/D3D12Adapter.cpp, строка 1900 · function

```
const FRHIMemoryStats & FD3D12Adapter::CollectMemoryStats()
```

Границы Ctags · строки 1900–1942

```
1902 Ветка препроцессора — #if PLATFORM_WINDOWS
1903   Объявляет — const uint64 UpdateFrame = FrameFence != nullptr ? FrameFence->GetNextFenceToSignal() : 0;
1906   Если (MemoryStatsUpdateFrame == UpdateFrame)
1908     Возвращает MemoryStats
1910   Записывает в MemoryStatsUpdateFrame значение UpdateFrame
1912   Если (FAILED(UE::DXGIUtilities::GetD3DMemoryStats(GetAdapter(), MemoryStats)))
1914     Возвращает MemoryStats
1918   Записывает в GDemotedLocalMemorySize значение MemoryStats.DemotedLocal
1920   Ветка препроцессора — #if ENABLE_RESIDENCY_MANAGEMENT
1926     Объявляет — const bool bEvictResidentResources = GEnableResidencyManagement && GD3D12EvictAllResidentResourcesInBackground && !FApp::HasFocus();
1927     Объявляет — uint64 LocalMemoryBudgetLimit = bEvictResidentResources ? 0 : MemoryStats.BudgetLocal;
1930     Если (GD3D12ResidencyDebugBudgetMB >= 0)
1932       Записывает в LocalMemoryBudgetLimit значение (uint64)GD3D12ResidencyDebugBudgetMB * 1024 * 1024
1935     Перебор — for (uint32 GPUIndex : FRHIGPUMask::All())
1937       Вызывает GetDevice(GPUIndex)->GetResidencyManager().SetLocalMemoryBudgetLimit(LocalMemoryBudgetLimit)
1941 Возвращает MemoryStats
```

<a id="sym-1266008"></a>

## FD3D12Adapter::BlockUntilIdle

Source/Runtime/D3D12RHI/Private/D3D12Adapter.cpp, строка 1944 · function

```
void FD3D12Adapter::BlockUntilIdle()
```

AST · строки 1944–1950

```
1946 Перебор — for (uint32 GPUIndex : FRHIGPUMask::All())
1948   Вызывает GetDevice(GPUIndex)->BlockUntilIdle()
```

<a id="sym-1266009"></a>

## FD3D12Adapter::TrackAllocationData

Source/Runtime/D3D12RHI/Private/D3D12Adapter.cpp, строка 1953 · function

```
void FD3D12Adapter::TrackAllocationData(FD3D12ResourceLocation * InAllocation,uint64 InAllocationSize,bool bCollectCallstack)
```

AST · строки 1953–1972

```
1955 Ветка препроцессора — #if TRACK_RESOURCE_ALLOCATIONS
1956   Объявляет — FTrackedAllocationData AllocationData;
1957   Записывает в AllocationData.ResourceAllocation значение InAllocation
1958   Записывает в AllocationData.AllocationSize значение InAllocationSize
1959   Если (bCollectCallstack)
1961     Записывает в AllocationData.StackDepth значение FPlatformStackWalk::CaptureStackBackTrace(&AllocationData.Stack[0], FTrackedAllocationData::MaxStackDepth)
1963   Иначе
1965     Записывает в AllocationData.StackDepth значение 0
1968   Объявляет — FScopeLock Lock(&TrackedAllocationDataCS);
1969   Вызывает check(!TrackedAllocationData.Contains(InAllocation))
1970   Вызывает TrackedAllocationData.Add(InAllocation, AllocationData)
```

<a id="sym-1266010"></a>

## FD3D12Adapter::ReleaseTrackedAllocationData

Source/Runtime/D3D12RHI/Private/D3D12Adapter.cpp, строка 1974 · function

```
void FD3D12Adapter::ReleaseTrackedAllocationData(FD3D12ResourceLocation * InAllocation,bool bDefragFree)
```

AST · строки 1974–1996

```
1976 Ветка препроцессора — #if TRACK_RESOURCE_ALLOCATIONS
1977   Объявляет — FScopeLock Lock(&TrackedAllocationDataCS);
1979   Объявляет — D3D12_GPU_VIRTUAL_ADDRESS GPUAddress = InAllocation->GetGPUVirtualAddress();
1980   Если (GPUAddress != 0)
1982     Объявляет — FReleasedAllocationData ReleasedData;
1983     Записывает в ReleasedData.GPUVirtualAddress значение GPUAddress
1984     Записывает в ReleasedData.AllocationSize значение InAllocation->GetSize()
1985     Записывает в ReleasedData.ResourceName значение InAllocation->GetResource()->GetName()
1986     Записывает в ReleasedData.ResourceDesc значение InAllocation->GetResource()->GetDesc()
1987     Записывает в ReleasedData.ReleasedFrameID значение GetFrameFence().GetNextFenceToSignal()
1988     Записывает в ReleasedData.bDefragFree значение bDefragFree
1989     Записывает в ReleasedData.bBackBuffer значение InAllocation->GetResource()->IsBackBuffer()
1990     Записывает в ReleasedData.bTransient значение InAllocation->IsTransient()
1991     Вызывает ReleasedAllocationData.Add(ReleasedData)
1994   Вызывает verify(TrackedAllocationData.Remove(InAllocation) == 1)
```

<a id="sym-1266011"></a>

## FD3D12Adapter::TrackHeapAllocation

Source/Runtime/D3D12RHI/Private/D3D12Adapter.cpp, строка 1999 · function

```
void FD3D12Adapter::TrackHeapAllocation(FD3D12Heap * InHeap)
```

AST · строки 1999–2006

```
2001 Ветка препроцессора — #if TRACK_RESOURCE_ALLOCATIONS
2002   Объявляет — FScopeLock Lock(&TrackedAllocationDataCS);
2003   Вызывает check(!TrackedHeaps.Contains(InHeap))
2004   Вызывает TrackedHeaps.Add(InHeap)
```

<a id="sym-1266012"></a>

## FD3D12Adapter::ReleaseTrackedHeap

Source/Runtime/D3D12RHI/Private/D3D12Adapter.cpp, строка 2008 · function

```
void FD3D12Adapter::ReleaseTrackedHeap(FD3D12Heap * InHeap)
```

AST · строки 2008–2027

```
2010 Ветка препроцессора — #if TRACK_RESOURCE_ALLOCATIONS
2011   Объявляет — FScopeLock Lock(&TrackedAllocationDataCS);
2013   Объявляет — D3D12_GPU_VIRTUAL_ADDRESS GPUVirtualAddress = InHeap->GetGPUVirtualAddress();
2014   Если (GPUVirtualAddress != 0 || IsTrackingAllAllocations())
2016     Объявляет — FReleasedAllocationData ReleasedData;
2017     Записывает в ReleasedData.GPUVirtualAddress значение GPUVirtualAddress
2018     Записывает в ReleasedData.AllocationSize значение InHeap->GetHeapDesc().SizeInBytes
2019     Записывает в ReleasedData.ResourceName значение InHeap->GetName()
2020     Записывает в ReleasedData.ReleasedFrameID значение GetFrameFence().GetNextFenceToSignal()
2021     Записывает в ReleasedData.bHeap значение true
2022     Вызывает ReleasedAllocationData.Add(ReleasedData)
2025   Вызывает verify(TrackedHeaps.Remove(InHeap) == 1)
```

<a id="sym-1266013"></a>

## FD3D12Adapter::FindResourcesNearGPUAddress

Source/Runtime/D3D12RHI/Private/D3D12Adapter.cpp, строка 2029 · function

```
void FD3D12Adapter::FindResourcesNearGPUAddress(D3D12_GPU_VIRTUAL_ADDRESS InGPUVirtualAddress,uint64 InRange,TArray<FAllocatedResourceResult> & OutResources)
```

AST · строки 2029–2060

```
2031 Ветка препроцессора — #if TRACK_RESOURCE_ALLOCATIONS
2032   Объявляет — FScopeLock Lock(&TrackedAllocationDataCS);
2034   Объявляет — TArray<FTrackedAllocationData> Allocations;
2035   Вызывает TrackedAllocationData.GenerateValueArray(Allocations)
2036   Объявляет — FInt64Range TrackRange((int64)(InGPUVirtualAddress - InRange), (int64)(InGPUVirtualAddress + InRange));
2037   Перебор — for (FTrackedAllocationData& AllocationData : Allocations)
2039     Объявляет — D3D12_GPU_VIRTUAL_ADDRESS GPUAddress = AllocationData.ResourceAllocation->GetResource()->GetGPUVirtualAddress();
2040     Объявляет — FInt64Range AllocationRange((int64)GPUAddress, (int64)(GPUAddress + AllocationData.AllocationSize));
2041     Если (TrackRange.Overlaps(AllocationRange))
2043       Объявляет — bool bContainsAllocation = AllocationRange.Contains(InGPUVirtualAddress);
2044       Объявляет — int64 Distance = bContainsAllocation ? 0 : ((InGPUVirtualAddress < GPUAddress) ? GPUAddress - InGPUVirtualAddress : InGPUVirtualAddress - AllocationRange.GetUpperBoundValue());
2045       Вызывает check(Distance >= 0)
2047       Объявляет — FAllocatedResourceResult Result;
2048       Записывает в Result.Allocation значение AllocationData.ResourceAllocation
2049       Записывает в Result.Distance значение Distance
2050       Вызывает OutResources.Add(Result)
2055   Вызывает Algo::Sort(OutResources, [InGPUVirtualAddress](const FAllocatedResourceResult& InLHS, const FAllocatedResourceResult& InRHS) { return InLHS.Distance < InRHS.Distance; })
```

<a id="sym-1266014"></a>

## FD3D12Adapter::FindResourcesNearGPUAddress::__anone39282020402

Source/Runtime/D3D12RHI/Private/D3D12Adapter.cpp, строка 2056 · function

```
FD3D12Adapter::FindResourcesNearGPUAddress::__anone39282020402(const FAllocatedResourceResult& InLHS, const FAllocatedResourceResult& InRHS)
```

Лямбда AST · строки 2056–2058

```
2055 Захват лямбды — [InGPUVirtualAddress]
2057 Возвращает InLHS.Distance < InRHS.Distance
```

<a id="sym-1266015"></a>

## FD3D12Adapter::FindHeapsContainingGPUAddress

Source/Runtime/D3D12RHI/Private/D3D12Adapter.cpp, строка 2062 · function

```
void FD3D12Adapter::FindHeapsContainingGPUAddress(D3D12_GPU_VIRTUAL_ADDRESS InGPUVirtualAddress,TArray<FD3D12Heap * > & OutHeaps)
```

AST · строки 2062–2077

```
2064 Ветка препроцессора — #if TRACK_RESOURCE_ALLOCATIONS
2065   Объявляет — FScopeLock Lock(&TrackedAllocationDataCS);
2067   Перебор — for (FD3D12Heap* AllocatedHeap : TrackedHeaps)
2069     Объявляет — D3D12_GPU_VIRTUAL_ADDRESS GPUAddress = AllocatedHeap->GetGPUVirtualAddress();
2070     Объявляет — FInt64Range HeapRange((int64)GPUAddress, (int64)(GPUAddress + AllocatedHeap->GetHeapDesc().SizeInBytes));
2071     Если (HeapRange.Contains(InGPUVirtualAddress))
2073       Вызывает OutHeaps.Add(AllocatedHeap)
```

<a id="sym-1266016"></a>

## FD3D12Adapter::FindReleasedAllocationData

Source/Runtime/D3D12RHI/Private/D3D12Adapter.cpp, строка 2079 · function

```
void FD3D12Adapter::FindReleasedAllocationData(D3D12_GPU_VIRTUAL_ADDRESS InGPUVirtualAddress,TArray<FReleasedAllocationData> & OutAllocationData)
```

AST · строки 2079–2093

```
2081 Ветка препроцессора — #if TRACK_RESOURCE_ALLOCATIONS
2082   Объявляет — FScopeLock Lock(&TrackedAllocationDataCS);
2084   Перебор — for (FReleasedAllocationData& AllocationData : ReleasedAllocationData)
2086     Если (InGPUVirtualAddress >= AllocationData.GPUVirtualAddress && InGPUVirtualAddress < (AllocationData.GPUVirtualAddress + AllocationData.AllocationSize))
2089       Вызывает OutAllocationData.EmplaceAt(0, AllocationData)
```

<a id="sym-1266017"></a>

## __anone39282020502

Source/Runtime/D3D12RHI/Private/D3D12Adapter.cpp, строка 2101 · function

```
__anone39282020502(FOutputDevice& OutputDevice)
```

Лямбда AST · строки 2101–2103

```
2100 Захват лямбды — []
2102 Вызывает FD3D12DynamicRHI::GetD3DRHI()->GetAdapter().DumpTrackedAllocationData(OutputDevice, false, false)
```

<a id="sym-1266018"></a>

## __anone39282020602

Source/Runtime/D3D12RHI/Private/D3D12Adapter.cpp, строка 2110 · function

```
__anone39282020602(FOutputDevice& OutputDevice)
```

Лямбда AST · строки 2110–2112

```
2109 Захват лямбды — []
2111 Вызывает FD3D12DynamicRHI::GetD3DRHI()->GetAdapter().DumpTrackedAllocationData(OutputDevice, false, true)
```

<a id="sym-1266019"></a>

## __anone39282020702

Source/Runtime/D3D12RHI/Private/D3D12Adapter.cpp, строка 2119 · function

```
__anone39282020702(FOutputDevice& OutputDevice)
```

Лямбда AST · строки 2119–2121

```
2118 Захват лямбды — []
2120 Вызывает FD3D12DynamicRHI::GetD3DRHI()->GetAdapter().DumpTrackedAllocationData(OutputDevice, true, false)
```

<a id="sym-1266020"></a>

## __anone39282020802

Source/Runtime/D3D12RHI/Private/D3D12Adapter.cpp, строка 2128 · function

```
__anone39282020802(FOutputDevice& OutputDevice)
```

Лямбда AST · строки 2128–2130

```
2127 Захват лямбды — []
2129 Вызывает FD3D12DynamicRHI::GetD3DRHI()->GetAdapter().DumpTrackedAllocationData(OutputDevice, true, true)
```

<a id="sym-1266021"></a>

## FD3D12Adapter::DumpTrackedAllocationData

Source/Runtime/D3D12RHI/Private/D3D12Adapter.cpp, строка 2133 · function

```
void FD3D12Adapter::DumpTrackedAllocationData(FOutputDevice & OutputDevice,bool bResidentOnly,bool bWithCallstack)
```

AST с фрагментами · строки 2133–2254

```
2135 Объявляет — FScopeLock Lock(&TrackedAllocationDataCS);
2137 Объявляет — TArray<FTrackedAllocationData> Allocations;
2138 Вызывает TrackedAllocationData.GenerateValueArray(Allocations)
2139 Вызывает Allocations.Sort([](const FTrackedAllocationData& InLHS, const FTrackedAllocationData& InRHS) { return InLHS.AllocationSize > InRHS.AllocationSize; })
2144 Объявляет — TArray<FTrackedAllocationData> BufferAllocations;
2145 Объявляет — TArray<FTrackedAllocationData> TextureAllocations;
2146 Объявляет — uint64 TotalAllocatedBufferSize = 0;
2147 Объявляет — uint64 TotalResidentBufferSize = 0;
2148 Объявляет — uint64 TotalAllocatedTextureSize = 0;
2149 Объявляет — uint64 TotalResidentTextureSize = 0;
2150 Перебор — for (FTrackedAllocationData& AllocationData : Allocations)
2152   Объявляет — D3D12_RESOURCE_DESC ResourceDesc = AllocationData.ResourceAllocation->GetResource()->GetDesc();
2153   Если (ResourceDesc.Dimension == D3D12_RESOURCE_DIMENSION_BUFFER)
2155     Вызывает BufferAllocations.Add(AllocationData)
2156     Обновляет TotalAllocatedBufferSize операцией += с AllocationData.AllocationSize
2158     Обновляет TotalResidentBufferSize операцией += с (AllocationData.ResourceAllocation->GetResource()->IsResident()) ? AllocationData.AllocationSize : 0
2160   Иначе
2162     Вызывает TextureAllocations.Add(AllocationData)
2163     Обновляет TotalAllocatedTextureSize операцией += с AllocationData.AllocationSize
2165     Обновляет TotalResidentTextureSize операцией += с (AllocationData.ResourceAllocation->GetResource()->IsResident()) ? AllocationData.AllocationSize : 0
2169 Объявляет — const size_t STRING_SIZE = 16 * 1024;
2170 Объявляет — ANSICHAR StackTrace[STRING_SIZE];
2172 Объявляет — FString OutputData;
2173 Обновляет OutputData операцией += с FString::Printf(TEXT("\n%d Tracked Texture Allocations (Total size: %4.3fMB - Resident: %4.3fMB):\n"), TextureAllocations.Num(), TotalAllocatedTextureSize / (1024.0f * 1024), TotalResidentTextureSize / (1024.0f * 1024))
2174 Перебор — for (const FTrackedAllocationData& AllocationData : TextureAllocations)
2176   Объявляет — D3D12_RESOURCE_DESC ResourceDesc = AllocationData.ResourceAllocation->GetResource()->GetDesc();
2178   Объявляет — bool bResident = true;
2179   Ветка препроцессора — #if ENABLE_RESIDENCY_MANAGEMENT
2180     Записывает в bResident значение AllocationData.ResourceAllocation->GetResource()->IsResident()
2182   Если (!bResident && bResidentOnly)
2184     Переходит к следующей итерации — continue;
2187   Объявляет — FString Flags;
2188   Если (EnumHasAnyFlags(ResourceDesc.Flags, D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET))
2190     Обновляет Flags операцией += с "RT"
2192   Иначе
2192     Если (EnumHasAnyFlags(ResourceDesc.Flags, D3D12_RESOURCE_FLAG_ALLOW_DEPTH_STENCIL))
2194       Обновляет Flags операцией += с "DS"
2196   Если (EnumHasAnyFlags(ResourceDesc.Flags, D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS))
2198     Обновляет Flags операцией += с EnumHasAnyFlags(ResourceDesc.Flags, D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET | D3D12_RESOURCE_FLAG_ALLOW_DEPTH_STENCIL) ? "|UAV" : "UAV"
2201   Обновляет OutputData операцией += с FString::Printf(TEXT("\tName: %s - Size: %3.3fMB - Width: %" UINT64_FMT " - Height: %d - DepthOrArraySize: %d - MipLevels: %d - Flags: %s - Resident: %s\n"), *AllocationData.ResourceAllocation->GetResource()->GetName().ToString(), AllocationData.AllocationSize / (1024.0f * 1024), ResourceDesc.Width, ResourceDesc.Height, ResourceDesc.DepthOrArraySize, ResourceDesc.MipLevels, Flags.IsEmpty() ? TEXT("None") : *Flags, bResident ? TEXT("Yes") : TEXT("No"))
2208   Если (bWithCallstack)
2210     Объявляет — static uint32 EntriesToSkip = 3;
2211     Цикл — for (uint32 Index = EntriesToSkip; Index < AllocationData.StackDepth; ++Index)
2213       Записывает в StackTrace[0] значение 0
2214       Вызывает FPlatformStackWalk::ProgramCounterToHumanReadableString(Index, AllocationData.Stack[Index], StackTrace, STRING_SIZE, nullptr)
2215       Обновляет OutputData операцией += с FString::Printf(TEXT("\t\t%d %s\n"), Index - EntriesToSkip, ANSI_TO_TCHAR(StackTrace))
2220 Обновляет OutputData операцией += с FString::Printf(TEXT("\n\n%d Tracked Buffer Allocations (Total size: %4.3fMB - Resident: %4.3fMB):\n"), BufferAllocations.Num(), TotalAllocatedBufferSize / (1024.0f * 1024), TotalResidentBufferSize / (1024.0f * 1024))
2221 Перебор — for (const FTrackedAllocationData& AllocationData : BufferAllocations)
2223   Объявляет — D3D12_RESOURCE_DESC ResourceDesc = AllocationData.ResourceAllocation->GetResource()->GetDesc();
2225   Объявляет — bool bResident = true;
2226   Ветка препроцессора — #if ENABLE_RESIDENCY_MANAGEMENT
2227     Записывает в bResident значение AllocationData.ResourceAllocation->GetResource()->IsResident()
2229   Если (!bResident && bResidentOnly)
2231     Переходит к следующей итерации — continue;
2234   Обновляет OutputData операцией += с FString::Printf(TEXT("\tName: %s - Size: %3.3fMB - Width: %" UINT64_FMT " - UAV: %s - Resident: %s\n"), *AllocationData.ResourceAllocation->GetResource()->GetName().ToString(), AllocationData.AllocationSize / (1024.0f * 1024), ResourceDesc.Width, EnumHasAnyFlags(ResourceDesc.Flags, D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS) ? TEXT("Yes") : TEXT("No"), bResident ? TEXT("Yes") : TEXT("No"))
2241   Если (bWithCallstack)
2243     Объявляет — static uint32 EntriesToSkip = 3;
2244     Цикл — for (uint32 Index = EntriesToSkip; Index < AllocationData.StackDepth; ++Index)
2246       Записывает в StackTrace[0] значение 0
2247       Вызывает FPlatformStackWalk::ProgramCounterToHumanReadableString(Index, AllocationData.Stack[Index], StackTrace, STRING_SIZE, nullptr)
2248       Обновляет OutputData операцией += с FString::Printf(TEXT("\t\t%d %s\n"), Index - EntriesToSkip, ANSI_TO_TCHAR(StackTrace))
2253 Вызывает OutputDevice.Log(OutputData)
```

<a id="sym-1266022"></a>

## FD3D12Adapter::DumpTrackedAllocationData::__anone39282020902

Source/Runtime/D3D12RHI/Private/D3D12Adapter.cpp, строка 2140 · function

```
FD3D12Adapter::DumpTrackedAllocationData::__anone39282020902(const FTrackedAllocationData& InLHS, const FTrackedAllocationData& InRHS)
```

Лямбда AST · строки 2140–2142

```
2139 Захват лямбды — []
2141 Возвращает InLHS.AllocationSize > InRHS.AllocationSize
```

<a id="sym-1266023"></a>

## FD3D12Adapter::SetResidencyPriority

Source/Runtime/D3D12RHI/Private/D3D12Adapter.cpp, строка 2258 · function

```
void FD3D12Adapter::SetResidencyPriority(ID3D12Pageable * Pageable,D3D12_RESIDENCY_PRIORITY HeapPriority,uint32 GPUIndex,TOptional<uint64> ResourceSize)
```

AST · строки 2258–2307

```
2260 Ветка препроцессора — #if D3D12_MAX_DEVICE_INTERFACE >= 5
2263   Вызывает checkf(GPUIndex <= 0xFF, TEXT("GPUIndex value must fit into a byte, as it's packed into private data ID"))
2265   Объявляет — FD3D12Device* NodeDevice = GetDevice(GPUIndex);
2266   Объявляет — ID3D12Device5* D3DDevice5 = NodeDevice->GetParentAdapter()->GetD3DDevice5();
2267   Если (!D3DDevice5)
2269     Завершает вызов без значения
2272   Объявляет — const GUID DataGuid = GUID{ 0xB365961D, 0xA209, 0x4475, { 0x84, 0x9B, 0xDA, 0xFF, 0x90, 0x91, 0x2E, uint8(GPUIndex) } };
2274   Объявляет — const uint32 DataSize = uint32(sizeof(HeapPriority));
2275   Объявляет — uint32 ExistingDataSize = DataSize;
2276   Объявляет — D3D12_RESIDENCY_PRIORITY ExistingPriority = (D3D12_RESIDENCY_PRIORITY)0;
2278   Объявляет — const HRESULT Result = Pageable->GetPrivateData(DataGuid, &ExistingDataSize, &ExistingPriority);
2279   Объявляет — const bool bExistingDataValid = SUCCEEDED(Result) && ExistingDataSize == DataSize;
2281   Объявляет — uint32 SizeGroup = 0;
2283   Если (ResourceSize.IsSet())
2291     Записывает в SizeGroup значение uint32(FMath::Min<uint64>((*ResourceSize >> 20u) / 10u, 0xFFFFu))
2293   Иначе
2293     Если (bExistingDataValid)
2296       Записывает в SizeGroup значение uint32(ExistingPriority) & 0xFFFFu
2299   Записывает в HeapPriority значение D3D12_RESIDENCY_PRIORITY((uint32(HeapPriority) & 0xFFFF0000u) | SizeGroup)
2301   Если (!bExistingDataValid || ExistingPriority != HeapPriority)
2303     Вызывает D3DDevice5->SetResidencyPriority(1, &Pageable, &HeapPriority)
2304     Вызывает Pageable->SetPrivateData(DataGuid, DataSize, &HeapPriority)
```

<a id="sym-1266024"></a>

## FD3D12Adapter::CreateTransition

Source/Runtime/D3D12RHI/Private/D3D12Adapter.cpp, строка 2309 · function

```
void FD3D12Adapter::CreateTransition(FRHITransition * Transition,const FRHITransitionCreateInfo & CreateInfo)
```

AST · строки 2309–2315

```
2313 Вызывает check(Barriers)
2314 Возвращает Barriers->CreateTransition(Transition, CreateInfo)
```

<a id="sym-1266025"></a>

## FD3D12Adapter::ReleaseTransition

Source/Runtime/D3D12RHI/Private/D3D12Adapter.cpp, строка 2317 · function

```
void FD3D12Adapter::ReleaseTransition(FRHITransition * Transition)
```

AST · строки 2317–2321

```
2319 Вызывает check(Barriers)
2320 Возвращает Barriers->ReleaseTransition(Transition)
```

<a id="sym-1266026"></a>

## FD3D12Adapter::CreateBarriersForContext

Source/Runtime/D3D12RHI/Private/D3D12Adapter.cpp, строка 2323 · function

```
TUniquePtr<FD3D12BarriersFactory::BarriersForContextType> FD3D12Adapter::CreateBarriersForContext()
```

AST · строки 2323–2327

```
2325 Возвращает TUniquePtr<FD3D12BarriersFactory::BarriersForContextType>( FD3D12BarriersFactory::CreateBarriersForContext(PreferredBarrierImplType))
```

<a id="sym-1266027"></a>

## FD3D12AdapterDesc::FD3D12AdapterDesc

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 64 · prototype

```
FD3D12AdapterDesc::FD3D12AdapterDesc()
```

[Разбор связанной реализации](symbols-1266.md#sym-1265982)

<a id="sym-1266028"></a>

## FD3D12AdapterDesc::FD3D12AdapterDesc

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 65 · prototype

```
FD3D12AdapterDesc::FD3D12AdapterDesc(const DXGI_ADAPTER_DESC & InDesc,int32 InAdapterIndex,const FD3D12DeviceBasicInfo & DeviceInfo)
```

[Разбор связанной реализации](symbols-1266.md#sym-1265983)

<a id="sym-1266029"></a>

## FD3D12AdapterDesc::IsValid

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 67 · prototype

```
bool FD3D12AdapterDesc::IsValid() const
```

[Разбор связанной реализации](symbols-1266.md#sym-1265984)

<a id="sym-1266030"></a>

## FD3D12AdapterDesc::EnumAdapters

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 70 · prototype

```
HRESULT FD3D12AdapterDesc::EnumAdapters(int32 AdapterIndex,DXGI_GPU_PREFERENCE GpuPreference,IDXGIFactory2 * DxgiFactory2,IDXGIFactory6 * DxgiFactory6,IDXGIAdapter ** TempAdapter)
```

[Разбор связанной реализации](symbols-1266.md#sym-1265985)

<a id="sym-1266031"></a>

## FD3D12AdapterDesc::EnumAdapters

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 71 · prototype

```
HRESULT FD3D12AdapterDesc::EnumAdapters(IDXGIFactory2 * DxgiFactory2,IDXGIFactory6 * DxgiFactory6,IDXGIAdapter ** TempAdapter) const
```

[Разбор связанной реализации](symbols-1266.md#sym-1265986)

<a id="sym-1266032"></a>

## FD3D12MemoryInfo::IsOverBudget

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 127 · function

```
bool FD3D12MemoryInfo::IsOverBudget() const
```

Результат определяет оператор > для левого операнда DemotedLocalMemory и правого операнда 0.

AST · строки 127–130

```
129 Возвращает DemotedLocalMemory > 0
```

<a id="sym-1266033"></a>

## FTransientUniformBufferAllocator::FTransientUniformBufferAllocator

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 136 · function

```
FTransientUniformBufferAllocator::FTransientUniformBufferAllocator(FD3D12Adapter * InAdapter,FD3D12Device * Parent,FRHIGPUMask VisibiltyMask)
```

AST · строки 136–136

```
136 Инициализирует — : FD3D12FastConstantAllocator(Parent, VisibiltyMask), Adapter(InAdapter)
136 Пустое тело функции.
```

<a id="sym-1266034"></a>

## FTransientUniformBufferAllocator::~FTransientUniformBufferAllocator

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 137 · prototype

```
FTransientUniformBufferAllocator::~FTransientUniformBufferAllocator()
```

[Разбор связанной реализации](symbols-1266.md#sym-1265980)

<a id="sym-1266035"></a>

## FTransientUniformBufferAllocator::Cleanup

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 139 · prototype

```
void FTransientUniformBufferAllocator::Cleanup()
```

[Разбор связанной реализации](symbols-1266.md#sym-1265981)

<a id="sym-1266036"></a>

## FD3D12Adapter::FD3D12Adapter

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 151 · prototype

```
FD3D12Adapter::FD3D12Adapter(FD3D12AdapterDesc & DescIn)
```

[Разбор связанной реализации](symbols-1266.md#sym-1265987)

<a id="sym-1266037"></a>

## FD3D12Adapter::~FD3D12Adapter

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 152 · prototype

```
FD3D12Adapter::~FD3D12Adapter()
```

[Разбор связанной реализации](symbols-1266.md#sym-1265998)

<a id="sym-1266038"></a>

## FD3D12Adapter::CleanupResources

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 154 · prototype

```
void FD3D12Adapter::CleanupResources()
```

[Разбор связанной реализации](symbols-1266.md#sym-1265997)

<a id="sym-1266039"></a>

## FD3D12Adapter::InitializeDevices

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 156 · prototype

```
void FD3D12Adapter::InitializeDevices()
```

[Разбор связанной реализации](symbols-1266.md#sym-1265991)

<a id="sym-1266040"></a>

## FD3D12Adapter::InitializeExplicitDescriptorHeap

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 157 · prototype

```
void FD3D12Adapter::InitializeExplicitDescriptorHeap()
```

[Разбор связанной реализации](symbols-1266.md#sym-1265994)

<a id="sym-1266041"></a>

## FD3D12Adapter::InitializeRayTracing

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 158 · prototype

```
void FD3D12Adapter::InitializeRayTracing()
```

[Разбор связанной реализации](symbols-1266.md#sym-1265995)

<a id="sym-1266042"></a>

## FD3D12Adapter::GetAdapterIndex

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 161 · function

```
const uint32 FD3D12Adapter::GetAdapterIndex() const
```

AST · строки 161–161

```
161 Возвращает Desc.AdapterIndex
```

<a id="sym-1266043"></a>

## FD3D12Adapter::GetFeatureLevel

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 162 · function

```
const D3D_FEATURE_LEVEL FD3D12Adapter::GetFeatureLevel() const
```

AST · строки 162–162

```
162 Возвращает Desc.MaxSupportedFeatureLevel
```

<a id="sym-1266044"></a>

## FD3D12Adapter::GetHighestShaderModel

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 163 · function

```
D3D_SHADER_MODEL FD3D12Adapter::GetHighestShaderModel() const
```

AST · строки 163–163

```
163 Возвращает Desc.MaxSupportedShaderModel
```

<a id="sym-1266045"></a>

## FD3D12Adapter::GetD3DDevice

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 165 · function

```
ID3D12Device * FD3D12Adapter::GetD3DDevice() const
```

AST · строки 165–165

```
165 Возвращает RootDevice
```

<a id="sym-1266046"></a>

## FD3D12Adapter::GetD3DDevice1

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 167 · function

```
ID3D12Device1 * FD3D12Adapter::GetD3DDevice1() const
```

AST · строки 167–167

```
167 Возвращает RootDevice1
```

<a id="sym-1266047"></a>

## FD3D12Adapter::GetD3DDevice2

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 170 · function

```
ID3D12Device2 * FD3D12Adapter::GetD3DDevice2() const
```

AST · строки 170–170

```
170 Возвращает RootDevice2
```

<a id="sym-1266048"></a>

## FD3D12Adapter::GetD3DDevice3

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 173 · function

```
ID3D12Device3 * FD3D12Adapter::GetD3DDevice3() const
```

AST · строки 173–173

```
173 Возвращает RootDevice3
```

<a id="sym-1266049"></a>

## FD3D12Adapter::GetD3DDevice4

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 176 · function

```
ID3D12Device4 * FD3D12Adapter::GetD3DDevice4() const
```

AST · строки 176–176

```
176 Возвращает RootDevice4
```

<a id="sym-1266050"></a>

## FD3D12Adapter::GetD3DDevice5

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 179 · function

```
ID3D12Device5 * FD3D12Adapter::GetD3DDevice5()
```

Границы Ctags · строки 179–179

```
179 Возвращает RootDevice5
```

<a id="sym-1266051"></a>

## FD3D12Adapter::GetD3DDevice6

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 182 · function

```
ID3D12Device6 * FD3D12Adapter::GetD3DDevice6()
```

Границы Ctags · строки 182–182

```
182 Возвращает RootDevice6
```

<a id="sym-1266052"></a>

## FD3D12Adapter::GetD3DDevice7

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 185 · function

```
ID3D12Device7 * FD3D12Adapter::GetD3DDevice7()
```

Границы Ctags · строки 185–185

```
185 Возвращает RootDevice7
```

<a id="sym-1266053"></a>

## FD3D12Adapter::GetD3DDevice8

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 188 · function

```
ID3D12Device8 * FD3D12Adapter::GetD3DDevice8()
```

Границы Ctags · строки 188–188

```
188 Возвращает RootDevice8
```

<a id="sym-1266054"></a>

## FD3D12Adapter::GetD3DDevice9

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 191 · function

```
ID3D12Device9 * FD3D12Adapter::GetD3DDevice9()
```

Границы Ctags · строки 191–191

```
191 Возвращает RootDevice9
```

<a id="sym-1266055"></a>

## FD3D12Adapter::GetD3DDevice10

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 194 · function

```
ID3D12Device10 * FD3D12Adapter::GetD3DDevice10()
```

Границы Ctags · строки 194–194

```
194 Возвращает RootDevice10
```

<a id="sym-1266056"></a>

## FD3D12Adapter::GetD3DDevice11

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 197 · function

```
ID3D12Device11 * FD3D12Adapter::GetD3DDevice11()
```

Границы Ctags · строки 197–197

```
197 Возвращает RootDevice11
```

<a id="sym-1266057"></a>

## FD3D12Adapter::GetD3DDevice12

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 200 · function

```
ID3D12Device12 * FD3D12Adapter::GetD3DDevice12()
```

Границы Ctags · строки 200–200

```
200 Возвращает RootDevice12
```

<a id="sym-1266058"></a>

## FD3D12Adapter::GetDXGIFactory2

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 203 · function

```
IDXGIFactory2 * FD3D12Adapter::GetDXGIFactory2() const
```

AST · строки 203–203

```
203 Возвращает DxgiFactory2
```

<a id="sym-1266059"></a>

## FD3D12Adapter::GetDXGIFactory3

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 205 · function

```
IDXGIFactory3 * FD3D12Adapter::GetDXGIFactory3() const
```

AST · строки 205–205

```
205 Возвращает DxgiFactory3
```

<a id="sym-1266060"></a>

## FD3D12Adapter::GetDXGIFactory4

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 208 · function

```
IDXGIFactory4 * FD3D12Adapter::GetDXGIFactory4() const
```

AST · строки 208–208

```
208 Возвращает DxgiFactory4
```

<a id="sym-1266061"></a>

## FD3D12Adapter::GetDXGIFactory5

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 211 · function

```
IDXGIFactory5 * FD3D12Adapter::GetDXGIFactory5() const
```

AST · строки 211–211

```
211 Возвращает DxgiFactory5
```

<a id="sym-1266062"></a>

## FD3D12Adapter::GetDXGIFactory6

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 214 · function

```
IDXGIFactory6 * FD3D12Adapter::GetDXGIFactory6() const
```

AST · строки 214–214

```
214 Возвращает DxgiFactory6
```

<a id="sym-1266063"></a>

## FD3D12Adapter::GetDXGIFactory7

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 217 · function

```
IDXGIFactory7 * FD3D12Adapter::GetDXGIFactory7() const
```

AST · строки 217–217

```
217 Возвращает DxgiFactory7
```

<a id="sym-1266064"></a>

## FD3D12Adapter::IsDebugDevice

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 220 · function

```
const bool FD3D12Adapter::IsDebugDevice() const
```

AST · строки 220–220

```
220 Возвращает bDebugDevice
```

<a id="sym-1266065"></a>

## FD3D12Adapter::GetResourceHeapTier

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 222 · function

```
const D3D12_RESOURCE_HEAP_TIER FD3D12Adapter::GetResourceHeapTier() const
```

AST · строки 222–222

```
222 Возвращает Desc.ResourceHeapTier
```

<a id="sym-1266066"></a>

## FD3D12Adapter::GetResourceBindingTier

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 223 · function

```
const D3D12_RESOURCE_BINDING_TIER FD3D12Adapter::GetResourceBindingTier() const
```

AST · строки 223–223

```
223 Возвращает Desc.ResourceBindingTier
```

<a id="sym-1266067"></a>

## FD3D12Adapter::GetRootSignatureVersion

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 224 · function

```
const D3D_ROOT_SIGNATURE_VERSION FD3D12Adapter::GetRootSignatureVersion() const
```

AST · строки 224–224

```
224 Возвращает RootSignatureVersion
```

<a id="sym-1266068"></a>

## FD3D12Adapter::IsDepthBoundsTestSupported

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 226 · function

```
const bool FD3D12Adapter::IsDepthBoundsTestSupported() const
```

AST · строки 226–226

```
226 Возвращает bDepthBoundsTestSupported
```

<a id="sym-1266069"></a>

## FD3D12Adapter::IsHeapNotZeroedSupported

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 227 · function

```
const bool FD3D12Adapter::IsHeapNotZeroedSupported() const
```

AST · строки 227–227

```
227 Возвращает bHeapNotZeroedSupported
```

<a id="sym-1266070"></a>

## FD3D12Adapter::IsHeapCreateNotResidentSupported

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 228 · function

```
const bool FD3D12Adapter::IsHeapCreateNotResidentSupported() const
```

AST · строки 228–228

```
228 Возвращает bHeapCreateNotResidentSupported
```

<a id="sym-1266071"></a>

## FD3D12Adapter::AreCopyQueueTimestampQueriesSupported

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 230 · function

```
const bool FD3D12Adapter::AreCopyQueueTimestampQueriesSupported() const
```

AST · строки 230–230

```
230 Возвращает bCopyQueueTimestampQueriesSupported
```

<a id="sym-1266072"></a>

## FD3D12Adapter::GetD3DAdapterDesc

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 232 · function

```
const DXGI_ADAPTER_DESC & FD3D12Adapter::GetD3DAdapterDesc() const
```

Границы Ctags · строки 232–232

```
232 Возвращает Desc.Desc
```

<a id="sym-1266073"></a>

## FD3D12Adapter::GetAdapter

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 233 · function

```
IDXGIAdapter * FD3D12Adapter::GetAdapter()
```

Границы Ctags · строки 233–233

```
233 Возвращает DxgiAdapter
```

<a id="sym-1266074"></a>

## FD3D12Adapter::GetDesc

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 235 · function

```
const FD3D12AdapterDesc & FD3D12Adapter::GetDesc() const
```

Границы Ctags · строки 235–235

```
235 Возвращает Desc
```

<a id="sym-1266075"></a>

## FD3D12Adapter::GetViewports

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 237 · function

```
TArray<FD3D12Viewport * > & FD3D12Adapter::GetViewports()
```

Границы Ctags · строки 237–237

```
237 Возвращает Viewports
```

<a id="sym-1266076"></a>

## FD3D12Adapter::GetMaxDescriptorsForHeapType

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 239 · function

```
int32 FD3D12Adapter::GetMaxDescriptorsForHeapType(ERHIDescriptorHeapType InHeapType)
```

AST · строки 239–239

```
239 Возвращает InHeapType == ERHIDescriptorHeapType::Sampler ? MaxSamplerDescriptors : MaxNonSamplerDescriptors
```

<a id="sym-1266077"></a>

## FD3D12Adapter::GetDrawIndirectCommandSignature

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 241 · function

```
ID3D12CommandSignature * FD3D12Adapter::GetDrawIndirectCommandSignature()
```

Границы Ctags · строки 241–241

```
241 Возвращает DrawIndirectCommandSignature
```

<a id="sym-1266078"></a>

## FD3D12Adapter::GetDrawIndexedIndirectCommandSignature

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 242 · function

```
ID3D12CommandSignature * FD3D12Adapter::GetDrawIndexedIndirectCommandSignature()
```

Границы Ctags · строки 242–242

```
242 Возвращает DrawIndexedIndirectCommandSignature
```

<a id="sym-1266079"></a>

## FD3D12Adapter::GetDispatchIndirectGraphicsCommandSignature

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 243 · function

```
ID3D12CommandSignature * FD3D12Adapter::GetDispatchIndirectGraphicsCommandSignature()
```

Границы Ctags · строки 243–243

```
243 Возвращает DispatchIndirectGraphicsCommandSignature
```

<a id="sym-1266080"></a>

## FD3D12Adapter::GetDispatchIndirectComputeCommandSignature

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 244 · function

```
ID3D12CommandSignature * FD3D12Adapter::GetDispatchIndirectComputeCommandSignature()
```

Границы Ctags · строки 244–244

```
244 Возвращает DispatchIndirectComputeCommandSignature
```

<a id="sym-1266081"></a>

## FD3D12Adapter::GetDispatchIndirectMeshCommandSignature

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 246 · function

```
ID3D12CommandSignature * FD3D12Adapter::GetDispatchIndirectMeshCommandSignature()
```

Границы Ctags · строки 246–246

```
246 Возвращает DispatchIndirectMeshCommandSignature
```

<a id="sym-1266082"></a>

## FD3D12Adapter::GetDispatchRaysIndirectCommandSignature

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 248 · function

```
ID3D12CommandSignature * FD3D12Adapter::GetDispatchRaysIndirectCommandSignature()
```

Границы Ctags · строки 248–248

```
248 Возвращает DispatchRaysIndirectCommandSignature
```

<a id="sym-1266083"></a>

## FD3D12Adapter::GetPSOCache

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 250 · function

```
FD3D12PipelineStateCache & FD3D12Adapter::GetPSOCache()
```

Границы Ctags · строки 250–250

```
250 Возвращает PipelineStateCache
```

<a id="sym-1266084"></a>

## FD3D12Adapter::GetRootSignature

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 252 · prototype

```
const FD3D12RootSignature * FD3D12Adapter::GetRootSignature(const FBoundShaderStateInput & BoundShaderState)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269494)

<a id="sym-1266085"></a>

## FD3D12Adapter::GetRootSignature

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 253 · prototype

```
const FD3D12RootSignature * FD3D12Adapter::GetRootSignature(const class FD3D12ComputeShader * Shader)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269495)

<a id="sym-1266086"></a>

## FD3D12Adapter::GetRootSignature

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 254 · prototype

```
const FD3D12RootSignature * FD3D12Adapter::GetRootSignature(ERHIShaderBundleMode ShaderBundleMode,bool bBindless)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269496)

<a id="sym-1266087"></a>

## FD3D12Adapter::GetRootSignature

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 256 · prototype

```
const FD3D12RootSignature * FD3D12Adapter::GetRootSignature(const class FD3D12WorkGraphShader * Shader)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269497)

<a id="sym-1266088"></a>

## FD3D12Adapter::GetGlobalWorkGraphRootSignature

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 257 · prototype

```
const FD3D12RootSignature * FD3D12Adapter::GetGlobalWorkGraphRootSignature(const FRHIShaderBindingLayout & ShaderBindingLayout)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269498)

<a id="sym-1266089"></a>

## FD3D12Adapter::GetWorkGraphGraphicsRootSignature

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 258 · prototype

```
const FD3D12RootSignature * FD3D12Adapter::GetWorkGraphGraphicsRootSignature(const FBoundShaderStateInput & BoundShaderState)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269499)

<a id="sym-1266090"></a>

## FD3D12Adapter::GetLocalRootSignature

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 260 · prototype

```
const FD3D12RootSignature * FD3D12Adapter::GetLocalRootSignature(const class FD3D12RayTracingShader * Shader)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269501)

<a id="sym-1266091"></a>

## FD3D12Adapter::GetGlobalRayTracingRootSignature

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 261 · prototype

```
const FD3D12RootSignature * FD3D12Adapter::GetGlobalRayTracingRootSignature(const FRHIShaderBindingLayout & ShaderBindingLayout)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269500)

<a id="sym-1266092"></a>

## FD3D12Adapter::GetRootSignatureManager

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 263 · function

```
FD3D12RootSignatureManager * FD3D12Adapter::GetRootSignatureManager()
```

Применяет унарный оператор & к RootSignatureManager и возвращает результат.

Границы Ctags · строки 263–266

```
265 Возвращает &RootSignatureManager
```

<a id="sym-1266093"></a>

## FD3D12Adapter::GetFrameFence

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 268 · function

```
FD3D12ManualFence & FD3D12Adapter::GetFrameFence()
```

Границы Ctags · строки 268–268

```
268 Вызывает check(FrameFence)
268 Возвращает *FrameFence
```

<a id="sym-1266094"></a>

## FD3D12Adapter::GetDevice

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 270 · function

```
FD3D12Device * FD3D12Adapter::GetDevice(uint32 GPUIndex) const
```

AST · строки 270–274

```
272 Вызывает check(GPUIndex < GNumExplicitGPUsForRendering)
273 Возвращает Devices[GPUIndex]
```

<a id="sym-1266095"></a>

## FD3D12Adapter::GetDevices

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 276 · function

```
TConstArrayView<FD3D12Device * > FD3D12Adapter::GetDevices() const
```

AST · строки 276–279

```
278 Возвращает MakeArrayView(Devices.GetData(), GNumExplicitGPUsForRendering)
```

<a id="sym-1266096"></a>

## FD3D12Adapter::GetVRSTileSize

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 281 · function

```
uint32 FD3D12Adapter::GetVRSTileSize() const
```

AST · строки 281–281

```
281 Возвращает VRSTileSize
```

<a id="sym-1266097"></a>

## FD3D12Adapter::CreateDXGIFactory

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 283 · prototype

```
void FD3D12Adapter::CreateDXGIFactory(bool bWithDebug)
```

[Разбор связанной реализации](symbols-1266.md#sym-1266000)

<a id="sym-1266098"></a>

## FD3D12Adapter::CreateDXGIFactory

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 284 · prototype

```
void FD3D12Adapter::CreateDXGIFactory(TRefCountPtr<IDXGIFactory2> & DxgiFactory2,bool bWithDebug)
```

[Разбор связанной реализации](symbols-1266.md#sym-1265999)

<a id="sym-1266099"></a>

## FD3D12Adapter::InitDXGIFactoryVariants

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 285 · prototype

```
void FD3D12Adapter::InitDXGIFactoryVariants(IDXGIFactory2 * InDxgiFactory2)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266001)

<a id="sym-1266100"></a>

## FD3D12Adapter::EnumAdapters

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 286 · prototype

```
HRESULT FD3D12Adapter::EnumAdapters(IDXGIAdapter ** TempAdapter) const
```

[Разбор связанной реализации](symbols-1267.md#sym-1266002)

<a id="sym-1266101"></a>

## FD3D12Adapter::GetUploadHeapAllocator

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 288 · function

```
FD3D12UploadHeapAllocator & FD3D12Adapter::GetUploadHeapAllocator(uint32 GPUIndex)
```

Границы Ctags · строки 288–291

```
290 Возвращает *(UploadHeapAllocator[GPUIndex])
```

<a id="sym-1266102"></a>

## FD3D12Adapter::GetDebugFlags

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 293 · function

```
uint32 FD3D12Adapter::GetDebugFlags() const
```

AST · строки 293–293

```
293 Возвращает DebugFlags
```

<a id="sym-1266103"></a>

## FD3D12Adapter::EndFrame

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 295 · prototype

```
void FD3D12Adapter::EndFrame()
```

[Разбор связанной реализации](symbols-1267.md#sym-1266003)

<a id="sym-1266104"></a>

## FD3D12Adapter::CreateCommittedResource

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 298 · function

```
HRESULT FD3D12Adapter::CreateCommittedResource(const FD3D12ResourceDesc & InDesc,FRHIGPUMask CreationNode,const D3D12_HEAP_PROPERTIES & HeapProps,ED3D12Access InInitialD3D12Access,const D3D12_CLEAR_VALUE * ClearValue,FD3D12Resource ** ppOutResource,const TCHAR * Name,bool bVerifyHResult=true)
```

Возвращает результат CreateCommittedResource с аргументами  InDesc, CreationNode, HeapProps, InInitialD3D12Access, ED3D12ResourceStateMode::Default, ED3D12Access::Unknown, ClearValue, ppOutResource, Name, bVerifyHResult. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 298–318

```
307 Возвращает CreateCommittedResource( InDesc, CreationNode, HeapProps, InInitialD3D12Access, ED3D12ResourceStateMode::Default, ED3D12Access::Unknown, ClearValue, ppOutResource, Name, bVerifyHResult)
```

<a id="sym-1266105"></a>

## FD3D12Adapter::CreateCommittedResource

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 320 · prototype

```
HRESULT FD3D12Adapter::CreateCommittedResource(const FD3D12ResourceDesc & Desc,FRHIGPUMask CreationNode,const D3D12_HEAP_PROPERTIES & HeapProps,ED3D12Access InInitialD3D12Access,ED3D12ResourceStateMode InResourceStateMode,ED3D12Access InDefaultD3D12Access,const D3D12_CLEAR_VALUE * ClearValue,FD3D12Resource ** ppOutResource,const TCHAR * Name,bool bVerifyHResult=true)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268602)

<a id="sym-1266106"></a>

## FD3D12Adapter::CreateCommittedResourceRaw

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 331 · function

```
HRESULT FD3D12Adapter::CreateCommittedResourceRaw(const D3D12_HEAP_PROPERTIES & InHeapProps,D3D12_HEAP_FLAGS InHeapFlags,const FD3D12ResourceDesc & InDesc,ED3D12Access InInitialD3D12Access,const D3D12_CLEAR_VALUE * InClearValue,TRefCountPtr<ID3D12Resource> & OutResource)
```

Возвращает результат Barriers->CreateCommittedResource с аргументами  *this, InHeapProps, InHeapFlags, InDesc, InInitialD3D12Access, InClearValue, OutResource. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 331–347

```
339 Возвращает Barriers->CreateCommittedResource( *this, InHeapProps, InHeapFlags, InDesc, InInitialD3D12Access, InClearValue, OutResource)
```

<a id="sym-1266107"></a>

## FD3D12Adapter::CreatePlacedResource

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 349 · function

```
HRESULT FD3D12Adapter::CreatePlacedResource(const FD3D12ResourceDesc & InDesc,FD3D12Heap * BackingHeap,uint64 HeapOffset,ED3D12Access InInitialD3D12Access,const D3D12_CLEAR_VALUE * ClearValue,FD3D12Resource ** ppOutResource,const TCHAR * Name,bool bVerifyHResult=true)
```

Возвращает результат CreatePlacedResource с аргументами  InDesc, BackingHeap, HeapOffset, InInitialD3D12Access, ED3D12ResourceStateMode::Default, InInitialD3D12Access, ClearValue, ppOutResource, Name, bVerifyHResult. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 349–369

```
358 Возвращает CreatePlacedResource( InDesc, BackingHeap, HeapOffset, InInitialD3D12Access, ED3D12ResourceStateMode::Default, InInitialD3D12Access, ClearValue, ppOutResource, Name, bVerifyHResult)
```

<a id="sym-1266108"></a>

## FD3D12Adapter::CreatePlacedResource

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 371 · prototype

```
HRESULT FD3D12Adapter::CreatePlacedResource(const FD3D12ResourceDesc & Desc,FD3D12Heap * BackingHeap,uint64 HeapOffset,ED3D12Access InInitialD3D12Access,ED3D12ResourceStateMode InResourceStateMode,ED3D12Access InDefaultD3D12Access,const D3D12_CLEAR_VALUE * ClearValue,FD3D12Resource ** ppOutResource,const TCHAR * Name,bool bVerifyHResult=true)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268604)

<a id="sym-1266109"></a>

## FD3D12Adapter::CreateReservedResource

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 382 · prototype

```
HRESULT FD3D12Adapter::CreateReservedResource(const FD3D12ResourceDesc & Desc,FRHIGPUMask CreationNode,ED3D12Access InInitialD3D12Access,ED3D12ResourceStateMode InResourceStateMode,ED3D12Access InDefaultD3D12Access,const D3D12_CLEAR_VALUE * ClearValue,FD3D12Resource ** ppOutResource,const TCHAR * Name,bool bVerifyHResult=true)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268603)

<a id="sym-1266110"></a>

## FD3D12Adapter::CreateBuffer

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 392 · prototype

```
HRESULT FD3D12Adapter::CreateBuffer(D3D12_HEAP_TYPE HeapType,FRHIGPUMask CreationNode,FRHIGPUMask VisibleNodes,uint64 HeapSize,FD3D12Resource ** ppOutResource,const TCHAR * Name,D3D12_RESOURCE_FLAGS Flags=D3D12_RESOURCE_FLAG_NONE)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268606)

<a id="sym-1266111"></a>

## FD3D12Adapter::CreateBuffer

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 400 · prototype

```
HRESULT FD3D12Adapter::CreateBuffer(D3D12_HEAP_TYPE HeapType,FRHIGPUMask CreationNode,FRHIGPUMask VisibleNodes,ED3D12Access InInitialD3D12Access,ED3D12ResourceStateMode InResourceStateMode,ED3D12Access InDefaultD3D12Access,uint64 HeapSize,FD3D12Resource ** ppOutResource,const TCHAR * Name,D3D12_RESOURCE_FLAGS Flags=D3D12_RESOURCE_FLAG_NONE)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268607)

<a id="sym-1266112"></a>

## FD3D12Adapter::CreateBuffer

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 411 · prototype

```
HRESULT FD3D12Adapter::CreateBuffer(const D3D12_HEAP_PROPERTIES & HeapProps,FRHIGPUMask CreationNode,ED3D12Access InInitialD3D12Access,ED3D12ResourceStateMode InResourceStateMode,ED3D12Access InDefaultD3D12Access,uint64 HeapSize,FD3D12Resource ** ppOutResource,const TCHAR * Name,D3D12_RESOURCE_FLAGS Flags=D3D12_RESOURCE_FLAG_NONE)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268608)

<a id="sym-1266113"></a>

## FD3D12Adapter::CreateRHIBuffer

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 421 · prototype

```
FD3D12Buffer * FD3D12Adapter::CreateRHIBuffer(const D3D12_RESOURCE_DESC & Desc,uint32 Alignment,const FRHIBufferCreateDesc & CreateDesc,ED3D12ResourceStateMode InResourceStateMode,ED3D12Access InCreateD3D12Access,bool bKeepUnlocked=false,ID3D12ResourceAllocator * ResourceAllocator=nullptr)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266479)

<a id="sym-1266114"></a>

## FD3D12Adapter::CreateUAVAliasResourceDesc

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 432 · prototype

```
void FD3D12Adapter::CreateUAVAliasResourceDesc(const FD3D12ResourceLocation & Location)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268609)

<a id="sym-1266115"></a>

## FD3D12Adapter::CreateLinkedObject

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 436 · function

```
ObjectType * FD3D12Adapter::CreateLinkedObject(FRHIGPUMask GPUMask,const CreationCoreFunction & pfnCreationCore)
```

AST · строки 436–443

```
438 Возвращает FD3D12LinkedAdapterObject<typename ObjectType::LinkedObjectType>::template CreateLinkedObjects<ObjectType>( GPUMask, [this](uint32 GPUIndex) { return GetDevice(GPUIndex); }, pfnCreationCore )
```

<a id="sym-1266116"></a>

## FD3D12Adapter::CreateLinkedObject::__anond8b742a70102

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 440 · function

```
FD3D12Adapter::CreateLinkedObject::__anond8b742a70102(uint32 GPUIndex)
```

Лямбда AST · строки 440–440

```
440 Захват лямбды — [this]
440 Возвращает GetDevice(GPUIndex)
```

<a id="sym-1266117"></a>

## FD3D12Adapter::GetDefaultContextRedirector

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 445 · function

```
FD3D12CommandContextRedirector & FD3D12Adapter::GetDefaultContextRedirector()
```

Границы Ctags · строки 445–445

```
445 Возвращает DefaultContextRedirector
```

<a id="sym-1266118"></a>

## FD3D12Adapter::GetOrCreateTransientHeapCache

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 447 · prototype

```
FD3D12TransientHeapCache & FD3D12Adapter::GetOrCreateTransientHeapCache()
```

[Разбор связанной реализации](symbols-1266.md#sym-1265990)

<a id="sym-1266119"></a>

## FD3D12Adapter::GetTransientUniformBufferAllocator

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 449 · prototype

```
FD3D12FastConstantAllocator & FD3D12Adapter::GetTransientUniformBufferAllocator()
```

[Разбор связанной реализации](symbols-1267.md#sym-1266004)

<a id="sym-1266120"></a>

## FD3D12Adapter::ReleaseTransientUniformBufferAllocator

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 450 · prototype

```
void FD3D12Adapter::ReleaseTransientUniformBufferAllocator(FTransientUniformBufferAllocator * InAllocator)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266006)

<a id="sym-1266121"></a>

## FD3D12Adapter::BlockUntilIdle

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 452 · prototype

```
void FD3D12Adapter::BlockUntilIdle()
```

[Разбор связанной реализации](symbols-1267.md#sym-1266008)

<a id="sym-1266122"></a>

## FD3D12Adapter::CollectMemoryStats

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 454 · prototype

```
const FRHIMemoryStats & FD3D12Adapter::CollectMemoryStats()
```

[Разбор связанной реализации](symbols-1267.md#sym-1266007)

<a id="sym-1266123"></a>

## FD3D12Adapter::GetMemoryStats

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 455 · function

```
const FRHIMemoryStats & FD3D12Adapter::GetMemoryStats() const
```

Границы Ctags · строки 455–455

```
455 Возвращает MemoryStats
```

<a id="sym-1266124"></a>

## FD3D12Adapter::GetMemoryStatsUpdateFrame

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 456 · function

```
uint64 FD3D12Adapter::GetMemoryStatsUpdateFrame() const
```

AST · строки 456–456

```
456 Возвращает MemoryStatsUpdateFrame
```

<a id="sym-1266125"></a>

## FD3D12Adapter::IsTrackingAllAllocations

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 458 · function

```
bool FD3D12Adapter::IsTrackingAllAllocations() const
```

AST · строки 458–458

```
458 Возвращает bTrackAllAllocation
```

<a id="sym-1266126"></a>

## FD3D12Adapter::TrackAllocationData

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 459 · prototype

```
void FD3D12Adapter::TrackAllocationData(FD3D12ResourceLocation * InAllocation,uint64 InAllocationSize,bool bCollectCallstack)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266009)

<a id="sym-1266127"></a>

## FD3D12Adapter::ReleaseTrackedAllocationData

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 460 · prototype

```
void FD3D12Adapter::ReleaseTrackedAllocationData(FD3D12ResourceLocation * InAllocation,bool bDefragFree)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266010)

<a id="sym-1266128"></a>

## FD3D12Adapter::TrackHeapAllocation

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 461 · prototype

```
void FD3D12Adapter::TrackHeapAllocation(FD3D12Heap * InHeap)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266011)

<a id="sym-1266129"></a>

## FD3D12Adapter::ReleaseTrackedHeap

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 462 · prototype

```
void FD3D12Adapter::ReleaseTrackedHeap(FD3D12Heap * InHeap)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266012)

<a id="sym-1266130"></a>

## FD3D12Adapter::DumpTrackedAllocationData

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 463 · prototype

```
void FD3D12Adapter::DumpTrackedAllocationData(FOutputDevice & OutputDevice,bool bResidentOnly,bool bWithCallstack)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266021)

<a id="sym-1266131"></a>

## FD3D12Adapter::FindResourcesNearGPUAddress

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 470 · prototype

```
void FD3D12Adapter::FindResourcesNearGPUAddress(D3D12_GPU_VIRTUAL_ADDRESS InGPUVirtualAddress,uint64 InRange,TArray<FAllocatedResourceResult> & OutResources)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266013)

<a id="sym-1266132"></a>

## FD3D12Adapter::FindHeapsContainingGPUAddress

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 471 · prototype

```
void FD3D12Adapter::FindHeapsContainingGPUAddress(D3D12_GPU_VIRTUAL_ADDRESS InGPUVirtualAddress,TArray<FD3D12Heap * > & OutHeaps)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266015)

<a id="sym-1266133"></a>

## FD3D12Adapter::FindReleasedAllocationData

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 485 · prototype

```
void FD3D12Adapter::FindReleasedAllocationData(D3D12_GPU_VIRTUAL_ADDRESS InGPUVirtualAddress,TArray<FReleasedAllocationData> & OutAllocationData)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266016)

<a id="sym-1266134"></a>

## FD3D12Adapter::SetResidencyPriority

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 498 · prototype

```
void FD3D12Adapter::SetResidencyPriority(ID3D12Pageable * Pageable,D3D12_RESIDENCY_PRIORITY HeapPriority,uint32 GPUIndex,TOptional<uint64> ResourceSize={})
```

[Разбор связанной реализации](symbols-1267.md#sym-1266023)

Комментарий исходника

```
Controls the heuristics used by Windows Video Memory Manager to demote resources from GPU physical memory when it is
overcommitted or fragmented. The D3D12 RHI performs access tracking and manual residency management, however it is
still possible to overcommit under some conditions on low-VRAM GPUs.
Render targets, depth buffers and UAVs are assigned high residency priority by default. 
To differentiate between high priority resources, the size is packed into low 16 bits of the priority value (in units of 10MB).
If ResourceSize parameter is specified, the final priority value will be packed in a mannner consistent with the
default priority assignment. Current priority value is stored in the Pageable private data. The size bits will be
preserved if priority changes but the size is not provided in subsequent calls to this function.
See https://learn.microsoft.com/en-us/windows/win32/direct3d12/residency.
```

<a id="sym-1266135"></a>

## FD3D12Adapter::GetBindlessDescriptorAllocator

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 502 · function

```
FD3D12BindlessDescriptorAllocator & FD3D12Adapter::GetBindlessDescriptorAllocator()
```

Границы Ctags · строки 502–502

```
502 Возвращает BindlessDescriptorAllocator
```

<a id="sym-1266136"></a>

## FD3D12Adapter::CreateTransition

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 505 · prototype

```
void FD3D12Adapter::CreateTransition(FRHITransition * Transition,const FRHITransitionCreateInfo & CreateInfo)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266024)

<a id="sym-1266137"></a>

## FD3D12Adapter::ReleaseTransition

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 508 · prototype

```
void FD3D12Adapter::ReleaseTransition(FRHITransition * Transition)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266025)

<a id="sym-1266138"></a>

## FD3D12Adapter::CreateBarriersForContext

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 511 · prototype

```
TUniquePtr<FD3D12BarriersFactory::BarriersForContextType> FD3D12Adapter::CreateBarriersForContext()
```

[Разбор связанной реализации](symbols-1267.md#sym-1266026)

<a id="sym-1266139"></a>

## FD3D12Adapter::CreateRootDevice

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 515 · prototype

```
void FD3D12Adapter::CreateRootDevice(bool bWithDebug)
```

[Разбор связанной реализации](symbols-1266.md#sym-1265988)

<a id="sym-1266140"></a>

## FD3D12Adapter::CreateD3DInfoQueue

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 517 · prototype

```
void FD3D12Adapter::CreateD3DInfoQueue()
```

[Разбор связанной реализации](symbols-1266.md#sym-1265989)

<a id="sym-1266141"></a>

## FD3D12Adapter::AllocateBuffer

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 519 · prototype

```
void FD3D12Adapter::AllocateBuffer(FD3D12Device * Device,const D3D12_RESOURCE_DESC & Desc,uint32 Size,EBufferUsageFlags InUsage,ED3D12ResourceStateMode InResourceStateMode,ED3D12Access InCreatED3D12Access,uint32 Alignment,FD3D12Buffer * Buffer,FD3D12ResourceLocation & ResourceLocation,ID3D12ResourceAllocator * ResourceAllocator,const TCHAR * InDebugName,const FName & OwnerName)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266478)

<a id="sym-1266142"></a>

## FD3D12Adapter::CreateCommandSignatures

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 536 · prototype

```
void FD3D12Adapter::CreateCommandSignatures()
```

[Разбор связанной реализации](symbols-1266.md#sym-1265996)

Комментарий исходника

```
Creates default root and execute indirect signatures
```

<a id="sym-1266143"></a>

## FD3D12Adapter::TraceMemoryAllocation

Source/Runtime/D3D12RHI/Private/D3D12Adapter.h, строка 696 · prototype

```
void FD3D12Adapter::TraceMemoryAllocation(FD3D12Resource * Resource)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268605)

Комментарий исходника

```
Insight memory trace helper
```

<a id="sym-1266144"></a>

## LLM_DEFINE_TAG

Source/Runtime/D3D12RHI/Private/D3D12Allocation.cpp, строка 193 · prototype

```
LLM_DEFINE_TAG(D3D12AllocatorUnused,NAME_None,NAME_None,GET_STATFNAME (STAT_D3D12AllocatorUnusedLLM),GET_STATFNAME (STAT_EngineSummaryLLM))
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-1266145"></a>

## LLM_DEFINE_TAG

Source/Runtime/D3D12RHI/Private/D3D12Allocation.cpp, строка 195 · prototype

```
LLM_DEFINE_TAG(D3D12AllocatorWasted,NAME_None,NAME_None,GET_STATFNAME (STAT_D3D12AllocatorWastedLLM),GET_STATFNAME (STAT_EngineSummaryLLM))
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-1266146"></a>

## GetPoolAllocationStrategy

Source/Runtime/D3D12RHI/Private/D3D12Allocation.cpp, строка 208 · function

```
ERHIPoolAllocationStrategy GetPoolAllocationStrategy(uint32 AllocationStrategyIndex)
```

AST · строки 208–213

```
212 Возвращает (AllocationStrategyIndex == 0) ? ERHIPoolAllocationStrategy::Immediate : ERHIPoolAllocationStrategy::Async
```

<a id="sym-1266147"></a>

## FD3D12ResourceAllocator::FD3D12ResourceAllocator

Source/Runtime/D3D12RHI/Private/D3D12Allocation.cpp, строка 218 · function

```
FD3D12ResourceAllocator::FD3D12ResourceAllocator(FD3D12Device * ParentDevice,FRHIGPUMask VisibleNodes,const FD3D12ResourceInitConfig & InInitConfig,const FString & Name,uint32 MaxSizeForPooling)
```

AST · строки 218–237

```
223 Инициализирует — : FD3D12DeviceChild(ParentDevice) , FD3D12MultiNodeGPUObject(ParentDevice->GetGPUMask(), VisibleNodes) , InitConfig(InInitConfig) , DebugName(Name) , Initialized(false) , MaximumAllocationSizeForPooling(MaxSizeForPooling) #if D3D12RHI_TRACK_DETAILED_STATS , SpaceAlignedUsed(0) , SpaceActualUsed(0) , NumBlocksInDeferredDeletionQueue(0) , PeakUsage(0) , FailedAllocationSpace(0)
236 Пустое тело функции.
```

<a id="sym-1266148"></a>

## FD3D12ResourceAllocator::~FD3D12ResourceAllocator

Source/Runtime/D3D12RHI/Private/D3D12Allocation.cpp, строка 239 · function

```
FD3D12ResourceAllocator::~FD3D12ResourceAllocator()
```

AST · строки 239–241

```
240 Пустое тело функции.
```

<a id="sym-1266149"></a>

## FD3D12BuddyAllocator::FD3D12BuddyAllocator

Source/Runtime/D3D12RHI/Private/D3D12Allocation.cpp, строка 247 · function

```
FD3D12BuddyAllocator::FD3D12BuddyAllocator(FD3D12Device * ParentDevice,FRHIGPUMask VisibleNodes,const FD3D12ResourceInitConfig & InInitConfig,const FString & Name,EResourceAllocationStrategy InAllocationStrategy,uint32 MaxSizeForPooling,uint32 InMaxBlockSize,uint32 InMinBlockSize,HeapId InTraceParentHeapId)
```

AST · строки 247–276

```
256 Инициализирует — : FD3D12ResourceAllocator(ParentDevice, VisibleNodes, InInitConfig, Name, MaxSizeForPooling) , MaxBlockSize(InMaxBlockSize) , MinBlockSize(InMinBlockSize) , AllocationStrategy(InAllocationStrategy) , BackingHeap(nullptr) , LastUsedFrameFence(0) , TotalSizeUsed(0) , HeapFullMessageDisplayed(false)
265 Ветка препроцессора — #if UE_MEMORY_TRACE_ENABLED
266   Записывает в TraceHeapId значение MemoryTrace_HeapSpec(InTraceParentHeapId, AllocationStrategy == EResourceAllocationStrategy::kPlacedResource ? TEXT("BuddyAllocator (PlacedResource)") : TEXT("BuddyAllocator (ManualSubAllocation)"))
270 Вызывает check((MaxBlockSize / MinBlockSize) * MinBlockSize == MaxBlockSize)
271 Вызывает check(0 == ((MaxBlockSize / MinBlockSize) & ((MaxBlockSize / MinBlockSize) - 1)))
272 Вызывает check(0 == (MinBlockSize % 16))
273 Записывает в MaxOrder значение UnitSizeToOrder(SizeToUnitSize(MaxBlockSize))
275 Вызывает Reset()
```

<a id="sym-1266150"></a>

## FD3D12BuddyAllocator::Initialize

Source/Runtime/D3D12RHI/Private/D3D12Allocation.cpp, строка 278 · function

```
void FD3D12BuddyAllocator::Initialize()
```

AST · строки 278–374

```
280 Объявляет — FD3D12Device* Device = GetParentDevice();
281 Объявляет — FD3D12Adapter* Adapter = Device->GetParentAdapter();
283 Если (AllocationStrategy == EResourceAllocationStrategy::kPlacedResource)
285   Объявляет — D3D12_HEAP_PROPERTIES HeapProps = CD3DX12_HEAP_PROPERTIES(InitConfig.HeapType);
286   Записывает в HeapProps.CreationNodeMask значение GetGPUMask().GetNative()
287   Записывает в HeapProps.VisibleNodeMask значение GetVisibilityMask().GetNative()
289   Объявляет — D3D12_HEAP_DESC Desc = {};
290   Записывает в Desc.SizeInBytes значение MaxBlockSize
291   Записывает в Desc.Properties значение HeapProps
292   Записывает в Desc.Alignment значение 0
293   Записывает в Desc.Flags значение InitConfig.HeapFlags
294   Если (Adapter->IsHeapNotZeroedSupported())
296     Обновляет Desc.Flags операцией |= с FD3D12_HEAP_FLAG_CREATE_NOT_ZEROED
299   Вызывает CA_SUPPRESS(6286)
300   Объявляет — const bool bShouldTrackResource = (GNumExplicitGPUsForRendering == 1) || IsGPUOnly(HeapProps.Type);
302   Ветка препроцессора — #if ENABLE_RESIDENCY_MANAGEMENT
303     Если (!GD3D12StartResourceResident && bShouldTrackResource)
305       Обновляет Desc.Flags операцией |= с D3D12_HEAP_FLAG_CREATE_NOT_RESIDENT
309   Объявляет — ID3D12Heap* Heap = nullptr;
311   Вызывает LLM_PLATFORM_SCOPE(ELLMTag::GraphicsPlatform)
313   Ветка препроцессора — #if PLATFORM_WINDOWS
315     Вызывает LLM_SCOPED_PAUSE_TRACKING_FOR_TRACKER(ELLMTracker::Default, ELLMAllocType::System)
316     Вызывает VERIFYD3D12RESULT(Adapter->GetD3DDevice()->CreateHeap(&Desc, IID_PPV_ARGS(&Heap)))
317     Вызывает LLM_SCOPED_PAUSE_TRACKING_WITH_ENUM_AND_AMOUNT_BYTAG(D3D12AllocatorUnused, MaxBlockSize, ELLMTracker::Platform, ELLMAllocType::System)
318     Ветка препроцессора — #else
319       Вызывает LLM_SCOPE_BYTAG(D3D12AllocatorUnused)
320       Вызывает VERIFYD3D12RESULT(Adapter->GetD3DDevice()->CreateHeap(&Desc, IID_PPV_ARGS(&Heap)))
324   Записывает в BackingHeap значение new FD3D12Heap(GetParentDevice(), GetVisibilityMask(), TraceHeapId)
325   Вызывает BackingHeap->SetHeap(Heap, TEXT("BuddyAllocator Heap"))
327   Если (bShouldTrackResource)
329     Вызывает BackingHeap->BeginTrackingResidency(Desc.SizeInBytes)
332 Иначе
335   Объявляет — const D3D12_HEAP_PROPERTIES HeapProps = CD3DX12_HEAP_PROPERTIES(InitConfig.HeapType, GetGPUMask().GetNative(), GetVisibilityMask().GetNative());
336   Ветка препроцессора — #if PLATFORM_WINDOWS
337     Вызывает LLM_SCOPED_PAUSE_TRACKING_FOR_TRACKER(ELLMTracker::Default, ELLMAllocType::System)
338     Вызывает VERIFYD3D12RESULT( Adapter->CreateBuffer( HeapProps, GetGPUMask(), InitConfig.InitialD3D12Access, ED3D12ResourceStateMode::SingleState, InitConfig.InitialD3D12Access, MaxBlockSize, BackingResource.GetInitReference(), TEXT("Resource Allocator Underlying Buffer"), InitConfig.ResourceFlags))
349     Вызывает LLM_SCOPED_PAUSE_TRACKING_WITH_ENUM_AND_AMOUNT_BYTAG(D3D12AllocatorUnused, MaxBlockSize, ELLMTracker::Platform, ELLMAllocType::System)
350     Ветка препроцессора — #else
351       Вызывает LLM_SCOPE_BYTAG(D3D12AllocatorUnused)
352       Вызывает VERIFYD3D12RESULT( Adapter->CreateBuffer( HeapProps, GetGPUMask(), InitConfig.InitialD3D12Access, ED3D12ResourceStateMode::SingleState, InitConfig.InitialD3D12Access, MaxBlockSize, BackingResource.GetInitReference(), TEXT("Resource Allocator Underlying Buffer"), InitConfig.ResourceFlags))
364   Ветка препроцессора — #if UE_MEMORY_TRACE_ENABLED
365     Вызывает MemoryTrace_MarkAllocAsHeap(BackingResource->GetGPUVirtualAddress(), TraceHeapId)
369   Если (IsCPUAccessible(InitConfig.HeapType))
371     Вызывает BackingResource->Map()
```

<a id="sym-1266151"></a>

## FD3D12BuddyAllocator::Destroy

Source/Runtime/D3D12RHI/Private/D3D12Allocation.cpp, строка 376 · function

```
void FD3D12BuddyAllocator::Destroy()
```

Передаёт управление ReleaseAllResources без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 376–379

```
378 Вызывает ReleaseAllResources()
```

<a id="sym-1266152"></a>

## FD3D12BuddyAllocator::AllocateBlock

Source/Runtime/D3D12RHI/Private/D3D12Allocation.cpp, строка 381 · function

```
uint32 FD3D12BuddyAllocator::AllocateBlock(uint32 order)
```

AST · строки 381–417

```
383 Объявляет — uint32 offset;
385 Если (order > MaxOrder)
388   Вызывает check(false)
390   Вызывает UE_LOGF(LogD3D12RHI, Fatal, "Buddy Allocator cant allocate a block that large (order %d)", order)
393 Если (FreeBlocks[order].Num() == 0)
396   Объявляет — uint32 left = AllocateBlock(order + 1);
398   Объявляет — uint32 size = OrderToUnitSize(order);
400   Объявляет — uint32 right = left + size;
402   Вызывает FreeBlocks[order].Add(right)
404   Записывает в offset значение left
407 Иначе
409   Объявляет — TSet<uint32>::TConstIterator it(FreeBlocks[order]);
410   Записывает в offset значение *it
413   Вызывает FreeBlocks[order].Remove(*it)
416 Возвращает offset
```

<a id="sym-1266153"></a>

## FD3D12BuddyAllocator::DeallocateBlock

Source/Runtime/D3D12RHI/Private/D3D12Allocation.cpp, строка 419 · function

```
void FD3D12BuddyAllocator::DeallocateBlock(uint32 offset,uint32 order)
```

AST · строки 419–440

```
422 Объявляет — uint32 size = OrderToUnitSize(order);
424 Объявляет — uint32 buddy = GetBuddyOffset(offset, size);
426 Объявляет — uint32* it = FreeBlocks[order].Find(buddy);
428 Если (it != nullptr)
431   Вызывает DeallocateBlock(FMath::Min(offset, buddy), order + 1)
433   Вызывает FreeBlocks[order].Remove(*it)
435 Иначе
438   Вызывает FreeBlocks[order].Add(offset)
```

<a id="sym-1266154"></a>

## FD3D12BuddyAllocator::Allocate

Source/Runtime/D3D12RHI/Private/D3D12Allocation.cpp, строка 442 · function

```
void FD3D12BuddyAllocator::Allocate(uint32 SizeInBytes,uint32 Alignment,FD3D12ResourceLocation & ResourceLocation)
```

AST с фрагментами · строки 442–538

```
444 Объявляет — FScopeLock Lock(&CS);
446 Если (Initialized == false)
448   Вызывает Initialize()
449   Записывает в Initialized значение true
452 Объявляет — uint32 SizeToAllocate = SizeInBytes;
455 Записывает в Alignment значение Align(FMath::Max(Alignment, 16u), 16u)
458 Если (MinBlockSize % Alignment != 0)
460   Записывает в SizeToAllocate значение SizeInBytes + Alignment
464 Объявляет — const uint32 UnitSize = SizeToUnitSize(SizeToAllocate);
465 Объявляет — const uint32 Order = UnitSizeToOrder(UnitSize);
466 Объявляет — const uint32 Offset = AllocateBlock(Order);
468 Объявляет — const uint32 AllocSize = uint32(OrderToUnitSize(Order) * MinBlockSize);
469 Объявляет — const uint32 AllocationBlockOffset = uint32(Offset * MinBlockSize);
470 Объявляет — uint32 Padding = 0;
472 Если (AllocationBlockOffset % Alignment != 0)
474   Объявляет — uint32 AlignedBlockOffset = AlignArbitrary(AllocationBlockOffset, Alignment);
475   Записывает в Padding значение AlignedBlockOffset - AllocationBlockOffset
477   Вызывает check((Padding + SizeInBytes) <= AllocSize)
480 Вызывает INCREASE_ALLOC_COUNTER(SpaceAlignedUsed, AllocSize)
481 Вызывает INCREASE_ALLOC_COUNTER(SpaceActualUsed, SizeInBytes)
483 Ветка препроцессора — #if PLATFORM_WINDOWS
485   Вызывает LLM_SCOPED_PAUSE_TRACKING_WITH_ENUM_AND_AMOUNT_BYTAG(D3D12AllocatorUnused, 0 - int64(SizeInBytes), ELLMTracker::Platform, ELLMAllocType::System)
486   Вызывает LLM_SCOPED_PAUSE_TRACKING_WITH_ENUM_AND_AMOUNT_BYTAG(D3D12AllocatorWasted, int64(AllocSize - SizeInBytes), ELLMTracker::Platform, ELLMAllocType::System)
489 Обновляет TotalSizeUsed операцией += с AllocSize
491 Ветка препроцессора — #if D3D12RHI_TRACK_DETAILED_STATS
492   Если (SpaceActualUsed > PeakUsage)
494     Записывает в PeakUsage значение SpaceActualUsed
497 Объявляет — const uint32 AlignedOffsetFromResourceBase = AllocationBlockOffset + Padding;
498 Вызывает check((AlignedOffsetFromResourceBase % Alignment) == 0)
501 Объявляет — FD3D12BuddyAllocatorPrivateData& PrivateData = ResourceLocation.GetBuddyAllocatorPrivateData();
502 Записывает в PrivateData.Order значение Order
503 Записывает в PrivateData.Offset значение Offset
505 Вызывает ResourceLocation.SetType(FD3D12ResourceLocation::ResourceLocationType::eSubAllocation)
506 Вызывает ResourceLocation.SetAllocator((FD3D12BaseAllocatorType*)this)
507 Вызывает ResourceLocation.SetSize(SizeInBytes)
509 Если (AllocationStrategy == EResourceAllocationStrategy::kManualSubAllocation)
511   Вызывает ResourceLocation.SetOffsetFromBaseOfResource(AlignedOffsetFromResourceBase)
512   Вызывает ResourceLocation.SetResource(BackingResource)
513   Вызывает ResourceLocation.SetGPUVirtualAddress(BackingResource->GetGPUVirtualAddress() + AlignedOffsetFromResourceBase)
515   Если (IsCPUAccessible(InitConfig.HeapType))
517     Вызывает ResourceLocation.SetMappedBaseAddress((uint8*)BackingResource->GetResourceBaseAddress() + AlignedOffsetFromResourceBase)
520 Иначе
526 Ветка препроцессора — #if !PLATFORM_WINDOWS
528   Вызывает LLM_SCOPED_PAUSE_TRACKING_WITH_ENUM_AND_AMOUNT_BYTAG(D3D12AllocatorUnused, 0 - int64(AllocSize), ELLMTracker::Default, ELLMAllocType::System)
530   Вызывает LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelAlloc(ELLMTracker::Default, ResourceLocation.GetAddressForLLMTracking(), AllocSize))
```

<a id="sym-1266155"></a>

## FD3D12BuddyAllocator::TryAllocate

Source/Runtime/D3D12RHI/Private/D3D12Allocation.cpp, строка 540 · function

```
bool FD3D12BuddyAllocator::TryAllocate(uint32 SizeInBytes,uint32 Alignment,FD3D12ResourceLocation & ResourceLocation)
```

AST · строки 540–554

```
542 Объявляет — FScopeLock Lock(&CS);
544 Если (CanAllocate(SizeInBytes, Alignment))
546   Вызывает Allocate(SizeInBytes, Alignment, ResourceLocation)
547   Возвращает true
549 Иначе
551   Вызывает INCREASE_ALLOC_COUNTER(FailedAllocationSpace, SizeInBytes)
552   Возвращает false
```

<a id="sym-1266156"></a>

## FD3D12BuddyAllocator::Deallocate

Source/Runtime/D3D12RHI/Private/D3D12Allocation.cpp, строка 556 · function

```
void FD3D12BuddyAllocator::Deallocate(FD3D12ResourceLocation & ResourceLocation)
```

AST · строки 556–597

```
558 Вызывает check(IsOwner(ResourceLocation))
560 Объявляет — FScopeLock Lock(&CS);
562 Объявляет — FD3D12Adapter* Adapter = GetParentDevice()->GetParentAdapter();
563 Объявляет — FD3D12ManualFence& FrameFence = Adapter->GetFrameFence();
565 Объявляет — RetiredBlock& Block = DeferredDeletionQueue.Emplace_GetRef();
566 Записывает в Block.FrameFence значение FrameFence.GetNextFenceToSignal()
568 Объявляет — FD3D12BuddyAllocatorPrivateData& PrivateData = ResourceLocation.GetBuddyAllocatorPrivateData();
569 Записывает в Block.Data.Order значение PrivateData.Order
570 Записывает в Block.Data.Offset значение PrivateData.Offset
571 Записывает в Block.AllocationSize значение ResourceLocation.GetSize()
574 Записывает в LastUsedFrameFence значение FMath::Max(LastUsedFrameFence, Block.FrameFence)
576 Если (ResourceLocation.GetResource()->IsPlacedResource())
578   Записывает в Block.PlacedResource значение ResourceLocation.GetResource()
581 Вызывает INCREASE_ALLOC_COUNTER(NumBlocksInDeferredDeletionQueue, 1)
584 Ветка препроцессора — #if !PLATFORM_WINDOWS
591   Вызывает LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelFree(ELLMTracker::Default, ResourceLocation.GetAddressForLLMTracking()))
593   Объявляет — const uint32 AllocSize = uint32(OrderToUnitSize(Block.Data.Order) * MinBlockSize);
594   Вызывает LLM_SCOPED_PAUSE_TRACKING_WITH_ENUM_AND_AMOUNT_BYTAG(D3D12AllocatorUnused, int64(AllocSize), ELLMTracker::Default, ELLMAllocType::System)
```

<a id="sym-1266157"></a>

## FD3D12BuddyAllocator::DeallocateInternal

Source/Runtime/D3D12RHI/Private/D3D12Allocation.cpp, строка 599 · function

```
void FD3D12BuddyAllocator::DeallocateInternal(RetiredBlock & Block)
```

AST · строки 599–620

```
601 Вызывает DeallocateBlock(Block.Data.Offset, Block.Data.Order)
603 Объявляет — const uint32 Size = uint32(OrderToUnitSize(Block.Data.Order) * MinBlockSize);
604 Вызывает DECREASE_ALLOC_COUNTER(SpaceAlignedUsed, Size)
605 Вызывает DECREASE_ALLOC_COUNTER(SpaceActualUsed, Block.AllocationSize)
606 Ветка препроцессора — #if PLATFORM_WINDOWS
607   Вызывает LLM_SCOPED_PAUSE_TRACKING_WITH_ENUM_AND_AMOUNT_BYTAG(D3D12AllocatorUnused, int64(Block.AllocationSize), ELLMTracker::Platform, ELLMAllocType::System)
608   Вызывает LLM_SCOPED_PAUSE_TRACKING_WITH_ENUM_AND_AMOUNT_BYTAG(D3D12AllocatorWasted, 0 - int64(Size - Block.AllocationSize), ELLMTracker::Platform, ELLMAllocType::System)
611 Обновляет TotalSizeUsed операцией -= с Size
613 Если (AllocationStrategy == EResourceAllocationStrategy::kPlacedResource)
616   Вызывает check(Block.PlacedResource != nullptr)
617   Вызывает Block.PlacedResource->Release()
618   Записывает в Block.PlacedResource значение nullptr
```

<a id="sym-1266158"></a>

## FD3D12BuddyAllocator::CleanUpAllocations

Source/Runtime/D3D12RHI/Private/D3D12Allocation.cpp, строка 622 · function

```
void FD3D12BuddyAllocator::CleanUpAllocations()
```

AST · строки 622–651

```
624 Объявляет — FScopeLock Lock(&CS);
626 Объявляет — FD3D12Adapter* Adapter = GetParentDevice()->GetParentAdapter();
627 Объявляет — FD3D12ManualFence& FrameFence = Adapter->GetFrameFence();
629 Объявляет — uint32 PopCount = 0;
630 Цикл — for (int32 i = 0; i < DeferredDeletionQueue.Num(); i++)
632   Объявляет — RetiredBlock& Block = DeferredDeletionQueue[i];
634   Если (FrameFence.IsFenceComplete(Block.FrameFence, /* bUpdateCachedFenceValue */ false))
636     Вызывает DeallocateInternal(Block)
637     Вызывает DECREASE_ALLOC_COUNTER(NumBlocksInDeferredDeletionQueue, 1)
638     Записывает в PopCount значение i + 1
640   Иначе
642     Выходит из ближайшего цикла или switch — break;
646 Если (PopCount)
649   Вызывает DeferredDeletionQueue.RemoveAt(0, PopCount, EAllowShrinking::No)
```

<a id="sym-1266159"></a>

## FD3D12BuddyAllocator::ReleaseAllResources

Source/Runtime/D3D12RHI/Private/D3D12Allocation.cpp, строка 653 · function

```
void FD3D12BuddyAllocator::ReleaseAllResources()
```

AST · строки 653–687

```
655 Ветка препроцессора — #if PLATFORM_WINDOWS
656   Вызывает LLM_SCOPED_PAUSE_TRACKING_FOR_TRACKER(ELLMTracker::Default, ELLMAllocType::System)
657   Вызывает LLM_SCOPED_PAUSE_TRACKING_WITH_ENUM_AND_AMOUNT_BYTAG(D3D12AllocatorUnused, 0 - int64(MaxBlockSize), ELLMTracker::Platform, ELLMAllocType::System)
660 Ветка препроцессора — #if UE_MEMORY_TRACE_ENABLED
661   Если (AllocationStrategy != EResourceAllocationStrategy::kPlacedResource)
664     Объявляет — D3D12_GPU_VIRTUAL_ADDRESS GPUAddress = BackingResource ? BackingResource->GetGPUVirtualAddress() : 0;
665     Если (GPUAddress > 0)
667       Вызывает MemoryTrace_UnmarkAllocAsHeap(GPUAddress, TraceHeapId)
668       Вызывает MemoryTrace_Free(GPUAddress, EMemoryTraceRootHeap::VideoMemory)
674 Перебор — for (RetiredBlock& Block : DeferredDeletionQueue)
676   Вызывает DeallocateInternal(Block)
677   Вызывает DECREASE_ALLOC_COUNTER(NumBlocksInDeferredDeletionQueue, 1)
680 Вызывает DeferredDeletionQueue.Empty()
682 Если (BackingResource)
684   Вызывает ensure(BackingResource->GetRefCount() == 1 || GNumExplicitGPUsForRendering > 1)
685   Записывает в BackingResource значение nullptr
```

<a id="sym-1266160"></a>

## FD3D12BuddyAllocator::DumpAllocatorStats

Source/Runtime/D3D12RHI/Private/D3D12Allocation.cpp, строка 689 · function

```
void FD3D12BuddyAllocator::DumpAllocatorStats(class FOutputDevice & Ar)
```

AST · строки 689–715

```
691 Ветка препроцессора — #if defined(UE_BUILD_DEBUG)
692   Объявляет — FBufferedOutputDevice BufferedOutput;
695   Объявляет — FD3D12DynamicRHI* D3DRHI = FD3D12DynamicRHI::GetD3DRHI();
696   Объявляет — FName categoryName(&DebugName.GetCharArray()[0]);
698   Вызывает BufferedOutput.CategorizedLogf(categoryName, ELogVerbosity::Log, TEXT(""))
699   Вызывает BufferedOutput.CategorizedLogf(categoryName, ELogVerbosity::Log, TEXT("Heap Size | MinBlock Size | Space Used | Peak Usage | Unpooled Allocations | Internal Fragmentation | Blocks in Deferred Delete Queue "))
700   Вызывает BufferedOutput.CategorizedLogf(categoryName, ELogVerbosity::Log, TEXT("----------"))
702   Объявляет — uint64 InternalFragmentation = SpaceAlignedUsed - SpaceActualUsed;
703   Вызывает BufferedOutput.CategorizedLogf(categoryName, ELogVerbosity::Log, TEXT("% 10i % 10i % 16i % 12i % 13i % 8i % 10I"), MaxBlockSize, MinBlockSize, SpaceAlignedUsed, PeakUsage, FailedAllocationSpace, InternalFragmentation, NumBlocksInDeferredDeletionQueue)
713   Вызывает BufferedOutput.RedirectTo(Ar)
```

<a id="sym-1266161"></a>

## FD3D12BuddyAllocator::UpdateMemoryStats

Source/Runtime/D3D12RHI/Private/D3D12Allocation.cpp, строка 718 · function

```
void FD3D12BuddyAllocator::UpdateMemoryStats(uint32 & IOMemoryAllocated,uint32 & IOMemoryUsed,uint32 & IOMemoryFree,uint32 & IOAlignmentWaste,uint32 & IOAllocatedPageCount,uint32 & IOFullPageCount)
```

AST · строки 718–729

```
720 Ветка препроцессора — #if D3D12RHI_TRACK_DETAILED_STATS
721   Обновляет IOMemoryAllocated операцией += с MaxBlockSize
722   Обновляет IOMemoryUsed операцией += с SpaceActualUsed
723   Обновляет IOMemoryFree операцией += с (MaxBlockSize - SpaceAlignedUsed)
724   Обновляет IOAlignmentWaste операцией += с SpaceAlignedUsed - SpaceActualUsed
725   Операция — IOAllocatedPageCount++
726   Если (MaxBlockSize == SpaceAlignedUsed)
727     Операция — IOFullPageCount++
```

<a id="sym-1266162"></a>

## FD3D12BuddyAllocator::CanAllocate

Source/Runtime/D3D12RHI/Private/D3D12Allocation.cpp, строка 732 · function

```
bool FD3D12BuddyAllocator::CanAllocate(uint32 size,uint32 alignment)
```

AST · строки 732–761

```
734 Если (TotalSizeUsed == MaxBlockSize)
736   Возвращает false
739 Объявляет — uint32 sizeToAllocate = size;
741 Если (alignment != 0 && MinBlockSize % alignment != 0)
743   Записывает в sizeToAllocate значение size + alignment
746 Объявляет — uint32 blockSize = MaxBlockSize;
748 Цикл — for (int32 i = FreeBlocks.Num() - 1; i >= 0; i--)
750   Если (FreeBlocks[i].Num() && blockSize >= sizeToAllocate)
752     Возвращает true
756   Записывает в blockSize значение blockSize >> 1
758   Если (blockSize < sizeToAllocate)
758     Возвращает false
760 Возвращает false
```

<a id="sym-1266163"></a>

## FD3D12BuddyAllocator::Reset

Source/Runtime/D3D12RHI/Private/D3D12Allocation.cpp, строка 763 · function

```
void FD3D12BuddyAllocator::Reset()
```

AST · строки 763–771

```
766 Вызывает FreeBlocks.Empty()
769 Вызывает FreeBlocks.SetNum(MaxOrder + 1)
770 Вызывает FreeBlocks[MaxOrder].Add((uint32)0)
```

<a id="sym-1266164"></a>

## FD3D12MultiBuddyAllocator::FD3D12MultiBuddyAllocator

Source/Runtime/D3D12RHI/Private/D3D12Allocation.cpp, строка 777 · function

```
FD3D12MultiBuddyAllocator::FD3D12MultiBuddyAllocator(FD3D12Device * ParentDevice,FRHIGPUMask VisibleNodes,const FD3D12ResourceInitConfig & InInitConfig,const FString & Name,EResourceAllocationStrategy InAllocationStrategy,uint32 InMaxAllocationSize,uint32 InDefaultPoolSize,uint32 InMinBlockSize,HeapId InTraceParentHeapId,ERHIPoolAllocationStrategy InPoolAllocationStrategy,uint16 InOverFlowPoolsCount)
```

AST · строки 777–798

```
788 Инициализирует — : FD3D12ResourceAllocator(ParentDevice, VisibleNodes, InInitConfig, Name, InMaxAllocationSize) , AllocationStrategy(InAllocationStrategy) , MinBlockSize(InMinBlockSize) , DefaultPoolSize(InDefaultPoolSize) , PoolAllocationStrategy(InPoolAllocationStrategy) , OverFlowPoolsCount(InOverFlowPoolsCount)
795 Ветка препроцессора — #if UE_MEMORY_TRACE_ENABLED
796   Записывает в TraceHeapId значение MemoryTrace_HeapSpec(InTraceParentHeapId, *Name)
```

<a id="sym-1266165"></a>

## FD3D12MultiBuddyAllocator::~FD3D12MultiBuddyAllocator

Source/Runtime/D3D12RHI/Private/D3D12Allocation.cpp, строка 800 · function

```
FD3D12MultiBuddyAllocator::~FD3D12MultiBuddyAllocator()
```

Передаёт управление Destroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 800–803

```
802 Вызывает Destroy()
```

<a id="sym-1266166"></a>

## FD3D12MultiBuddyAllocator::TryAllocate

Source/Runtime/D3D12RHI/Private/D3D12Allocation.cpp, строка 805 · function

```
bool FD3D12MultiBuddyAllocator::TryAllocate(uint32 SizeInBytes,uint32 Alignment,FD3D12ResourceLocation & ResourceLocation)
```

AST · строки 805–883

```
807 Если (PoolAllocationStrategy == ERHIPoolAllocationStrategy::Async)
809   Вызывает CS.Lock()
812   Если (Allocators.IsEmpty())
814     Вызывает Initialize()
818   Объявляет — bool AllocationSuccess = false;
820   Цикл — for (int32 i = 0; i < Allocators.Num(); i++)
822     Если (Allocators[i]->TryAllocate(SizeInBytes, Alignment, ResourceLocation))
824       Записывает в AllocationSuccess значение true
825       Выходит из ближайшего цикла или switch — break;
830   Если (!AllocationSuccess)
833     Если (OverFlowAllocators.Num())
835       Вызывает Allocators.Add(OverFlowAllocators.Pop())
836       Записывает в AllocationSuccess значение Allocators.Last()->TryAllocate(SizeInBytes, Alignment, ResourceLocation)
841     Если (!AllocationSuccess)
843       Вызывает Allocators.Add(CreateNewAllocator(SizeInBytes))
844       Записывает в AllocationSuccess значение Allocators.Last()->TryAllocate(SizeInBytes, Alignment, ResourceLocation)
849   Если ((OverFlowAllocators.Num() < OverFlowPoolsCount) && (PoolAllocationStatus == ERHIPoolAllocationStatus::Idle))
851     Записывает в PoolAllocationStatus значение ERHIPoolAllocationStatus::Allocating
853     Вызывает CS.Unlock()
855     Вызывает AsyncTask(ENamedThreads::AnyBackgroundHiPriTask, [this]() { NewAllocatorAsyncAllocate(); })
860   Иначе
862     Вызывает CS.Unlock()
865   Возвращает AllocationSuccess
867 Иначе
869   Объявляет — FScopeLock Lock(&CS);
871   Цикл — for (int32 i = 0; i < Allocators.Num(); i++)
873     Если (Allocators[i]->TryAllocate(SizeInBytes, Alignment, ResourceLocation))
875       Возвращает true
879   Вызывает Allocators.Add(CreateNewAllocator(SizeInBytes))
880   Возвращает Allocators.Last()->TryAllocate(SizeInBytes, Alignment, ResourceLocation)
```

<a id="sym-1266167"></a>

## FD3D12MultiBuddyAllocator::TryAllocate::__anon04ee71470102

Source/Runtime/D3D12RHI/Private/D3D12Allocation.cpp, строка 856 · function

```
FD3D12MultiBuddyAllocator::TryAllocate::__anon04ee71470102()
```

Лямбда AST · строки 856–858

```
855 Захват лямбды — [this]
857 Вызывает NewAllocatorAsyncAllocate()
```

<a id="sym-1266168"></a>

## FD3D12MultiBuddyAllocator::Deallocate

Source/Runtime/D3D12RHI/Private/D3D12Allocation.cpp, строка 885 · function

```
void FD3D12MultiBuddyAllocator::Deallocate(FD3D12ResourceLocation & ResourceLocation)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 885–889

```
888 Вызывает check(false)
```

<a id="sym-1266169"></a>

## FD3D12MultiBuddyAllocator::CreateNewAllocator

Source/Runtime/D3D12RHI/Private/D3D12Allocation.cpp, строка 891 · function

```
FD3D12BuddyAllocator * FD3D12MultiBuddyAllocator::CreateNewAllocator(uint32 InMinSizeInBytes)
```

AST · строки 891–907

```
893 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FD3D12MultiBuddyAllocator::CreateNewAllocator)
895 Вызывает check(InMinSizeInBytes <= MaximumAllocationSizeForPooling)
896 Объявляет — uint32 AllocationSize = (InMinSizeInBytes > DefaultPoolSize) ? FMath::RoundUpToPowerOfTwo(InMinSizeInBytes) : DefaultPoolSize;
898 Возвращает new FD3D12BuddyAllocator(GetParentDevice(), GetVisibilityMask(), InitConfig, DebugName, AllocationStrategy, AllocationSize, AllocationSize, MinBlockSize, TraceHeapId)
```

<a id="sym-1266170"></a>

## FD3D12MultiBuddyAllocator::NewAllocatorAsyncAllocate

Source/Runtime/D3D12RHI/Private/D3D12Allocation.cpp, строка 909 · function

```
void FD3D12MultiBuddyAllocator::NewAllocatorAsyncAllocate()
```

AST · строки 909–931

```
911 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FD3D12MultiBuddyAllocator::NewAllocatorAsyncAllocate)
913 Объявляет — FD3D12BuddyAllocator* NewBuddyAllocator = CreateNewAllocator(MaximumAllocationSizeForPooling);
916 Объявляет — FScopeLock Lock(&CS);
918 Вызывает check(PoolAllocationStrategy == ERHIPoolAllocationStrategy::Async)
920 Если (PoolAllocationStatus == ERHIPoolAllocationStatus::Allocating)
922   Вызывает OverFlowAllocators.Add(NewBuddyAllocator)
924 Иначе
926   Операция — delete NewBuddyAllocator
929 Записывает в PoolAllocationStatus значение ERHIPoolAllocationStatus::Idle
```

<a id="sym-1266171"></a>

## FD3D12MultiBuddyAllocator::Initialize

Source/Runtime/D3D12RHI/Private/D3D12Allocation.cpp, строка 933 · function

```
void FD3D12MultiBuddyAllocator::Initialize()
```

AST · строки 933–952

```
935 Если (PoolAllocationStrategy == ERHIPoolAllocationStrategy::Async)
937   Вызывает Allocators.Add(CreateNewAllocator(MaximumAllocationSizeForPooling))
939   Вызывает check(OverFlowPoolsCount > 0)
941   Записывает в PoolAllocationStatus значение ERHIPoolAllocationStatus::Allocating
943   Вызывает AsyncTask(ENamedThreads::AnyBackgroundHiPriTask, [this]() { NewAllocatorAsyncAllocate(); })
948 Иначе
950   Вызывает Allocators.Add(CreateNewAllocator(MaximumAllocationSizeForPooling))
```

<a id="sym-1266172"></a>

## FD3D12MultiBuddyAllocator::Initialize::__anon04ee71470202

Source/Runtime/D3D12RHI/Private/D3D12Allocation.cpp, строка 944 · function

```
FD3D12MultiBuddyAllocator::Initialize::__anon04ee71470202()
```

Лямбда AST · строки 944–946

```
943 Захват лямбды — [this]
945 Вызывает NewAllocatorAsyncAllocate()
```

<a id="sym-1266173"></a>

## FD3D12MultiBuddyAllocator::Destroy

Source/Runtime/D3D12RHI/Private/D3D12Allocation.cpp, строка 954 · function

```
void FD3D12MultiBuddyAllocator::Destroy()
```

Передаёт управление ReleaseAllResources без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 954–957

```
956 Вызывает ReleaseAllResources()
```

<a id="sym-1266174"></a>

## FD3D12MultiBuddyAllocator::CleanUpAllocations

Source/Runtime/D3D12RHI/Private/D3D12Allocation.cpp, строка 959 · function

```
void FD3D12MultiBuddyAllocator::CleanUpAllocations(uint64 InFrameLag)
```

AST · строки 959–983

```
961 Объявляет — FScopeLock Lock(&CS);
963 Перебор — for (auto*& Allocator : Allocators)
965   Вызывает Allocator->CleanUpAllocations()
969 Объявляет — FD3D12Adapter* Adapter = GetParentDevice()->GetParentAdapter();
970 Объявляет — FD3D12ManualFence& FrameFence = Adapter->GetFrameFence();
972 Объявляет — const uint64 CompletedFence = FrameFence.GetCompletedFenceValue(/* bUpdateCachedFenceValue */ true);
974 Цикл — for (int32 i = (Allocators.Num() - 1); i >= 0; i--)
976   Если (Allocators[i]->IsEmpty() && (Allocators[i]->GetLastUsedFrameFence() + InFrameLag <= CompletedFence))
978     Вызывает Allocators[i]->Destroy()
979     Операция — delete(Allocators[i])
980     Вызывает Allocators.RemoveAt(i)
```

<a id="sym-1266175"></a>

## FD3D12MultiBuddyAllocator::DumpAllocatorStats

Source/Runtime/D3D12RHI/Private/D3D12Allocation.cpp, строка 985 · function

```
void FD3D12MultiBuddyAllocator::DumpAllocatorStats(class FOutputDevice & Ar)
```

AST · строки 985–988

```
986 Пустое тело функции.
```

<a id="sym-1266176"></a>

## FD3D12MultiBuddyAllocator::UpdateMemoryStats

Source/Runtime/D3D12RHI/Private/D3D12Allocation.cpp, строка 990 · function

```
void FD3D12MultiBuddyAllocator::UpdateMemoryStats(uint32 & IOMemoryAllocated,uint32 & IOMemoryUsed,uint32 & IOMemoryFree,uint32 & IOAlignmentWaste,uint32 & IOAllocatedPageCount,uint32 & IOFullPageCount)
```

AST · строки 990–1000

```
992 Ветка препроцессора — #if D3D12RHI_TRACK_DETAILED_STATS
993   Объявляет — FScopeLock Lock(&CS);
995   Перебор — for (FD3D12BuddyAllocator* Allocator : Allocators)
997     Вызывает Allocator->UpdateMemoryStats(IOMemoryAllocated, IOMemoryUsed, IOMemoryFree, IOAlignmentWaste, IOAllocatedPageCount, IOFullPageCount)
```

<a id="sym-1266177"></a>

## FD3D12MultiBuddyAllocator::ReleaseAllResources

Source/Runtime/D3D12RHI/Private/D3D12Allocation.cpp, строка 1002 · function

```
void FD3D12MultiBuddyAllocator::ReleaseAllResources()
```

AST · строки 1002–1030

```
1004 Если (PoolAllocationStrategy == ERHIPoolAllocationStrategy::Async)
1006   Объявляет — FScopeLock Lock(&CS);
1007   Записывает в PoolAllocationStatus значение ERHIPoolAllocationStatus::ShutDown
1010 Цикл — for (int32 c = 0; c < OverFlowAllocators.Num(); c++)
1012   Если (OverFlowAllocators[c] != nullptr)
1014     Вызывает OverFlowAllocators[c]->Destroy()
1015     Операция — delete(OverFlowAllocators[c])
1019 Цикл — for (int32 i = (Allocators.Num() - 1); i >= 0; i--)
1021   Если (Allocators[i])
1023     Вызывает Allocators[i]->Destroy()
1024     Операция — delete(Allocators[i])
1028 Вызывает OverFlowAllocators.Empty()
1029 Вызывает Allocators.Empty()
```

<a id="sym-1266178"></a>

## FD3D12MultiBuddyAllocator::Reset

Source/Runtime/D3D12RHI/Private/D3D12Allocation.cpp, строка 1032 · function

```
void FD3D12MultiBuddyAllocator::Reset()
```

AST · строки 1032–1035

```
1033 Пустое тело функции.
```

<a id="sym-1266179"></a>

## FD3D12UploadHeapAllocator::FD3D12UploadHeapAllocator

Source/Runtime/D3D12RHI/Private/D3D12Allocation.cpp, строка 1041 · function

```
FD3D12UploadHeapAllocator::FD3D12UploadHeapAllocator(FD3D12Adapter * InParent,FD3D12Device * InParentDevice,const FString & InName)
```

AST · строки 1041–1087

```
1042 Инициализирует — : FD3D12AdapterChild(InParent) , FD3D12DeviceChild(InParentDevice) , FD3D12MultiNodeGPUObject(InParentDevice->GetGPUMask(), FRHIGPUMask::All()) // Upload memory, thus they can be trivially visibile to all GPUs , TraceHeapId(MemoryTrace_HeapSpec(EMemoryTraceRootHeap::VideoMemory, *FString(InName + TEXT(" (UploadHeapAllocator)")))) , SmallBlockAllocator( InParentDevice , GetVisibilityMask() , FD3D12ResourceInitConfig::CreateUpload() , TEXT("Small Block Multi Buddy Allocator") , EResourceAllocationStrategy::kManualSubAllocation , GD3D12UploadHeapSmallBlockMaxAllocationSize , GD3D12UploadHeapSmallBlockPoolSize , D3D12_TEXTURE_DATA_PLACEMENT_ALIGNMENT , TraceHeapId , GetPoolAllocationStrategy(GD3D12UploadHeapPoolAllocationStrategy) , GD3D12UploadHeapOverFlowPoolsCount) , BigBlockAllocator( InParentDevice , GetVisibilityMask() , FD3D12ResourceInitConfig::CreateUpload() , TEXT("Big Block Pool Allocator") , EResourceAllocationStrategy::kManualSubAllocation , GD3D12UploadHeapBigBlockPoolSize , D3D12_TEXTURE_DATA_PLACEMENT_ALIGNMENT , GD3D12UploadHeapBigBlockMaxAllocationSize , FRHIMemoryPool::EFreeListOrder::SortByOffset , false /*defrag*/ , TraceHeapId , GetPoolAllocationStrategy(GD3D12UploadHeapPoolAllocationStrategy) , GD3D12UploadHeapOverFlowPoolsCount) , FastConstantPageAllocator( InParentDevice , GetVisibilityMask() , FD3D12ResourceInitConfig::CreateUpload() , TEXT("Fast Constant Page Multi Buddy Allocator") , EResourceAllocationStrategy::kManualSubAllocation , GD3D12FastConstantAllocatorPageSize * 64 , GD3D12UploadHeapSmallBlockPoolSize , GD3D12FastConstantAllocatorPageSize , TraceHeapId , GetPoolAllocationStrategy(GD3D12UploadHeapPoolAllocationStrategy) , GD3D12UploadHeapOverFlowPoolsCount)
1086 Пустое тело функции.
```

<a id="sym-1266180"></a>

## FD3D12UploadHeapAllocator::Init

Source/Runtime/D3D12RHI/Private/D3D12Allocation.cpp, строка 1089 · function

```
void FD3D12UploadHeapAllocator::Init()
```

AST · строки 1089–1093

```
1091 Вызывает SmallBlockAllocator.Initialize()
1092 Вызывает BigBlockAllocator.Initialize(ERHIPoolResourceTypes::Buffers)
```

<a id="sym-1266181"></a>

## FD3D12UploadHeapAllocator::Destroy

Source/Runtime/D3D12RHI/Private/D3D12Allocation.cpp, строка 1095 · function

```
void FD3D12UploadHeapAllocator::Destroy()
```

AST · строки 1095–1100

```
1097 Вызывает SmallBlockAllocator.Destroy()
1098 Вызывает BigBlockAllocator.Destroy()
1099 Вызывает FastConstantPageAllocator.Destroy()
```

<a id="sym-1266182"></a>

## FD3D12UploadHeapAllocator::AllocUploadResource

Source/Runtime/D3D12RHI/Private/D3D12Allocation.cpp, строка 1103 · function

```
void * FD3D12UploadHeapAllocator::AllocUploadResource(uint32 InSize,uint32 InAlignment,FD3D12ResourceLocation & ResourceLocation)
```

AST · строки 1103–1137

```
1105 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FD3D12UploadHeapAllocator::AllocUploadResource)
1107 Вызывает check(InSize > 0)
1108 Вызывает ResourceLocation.Clear()
1111 Если (InSize <= SmallBlockAllocator.GetMaximumAllocationSizeForPooling())
1113   Вызывает verify(SmallBlockAllocator.TryAllocate(InSize, InAlignment, ResourceLocation))
1115 Иначе
1117   Объявляет — FD3D12ScopeLock Lock(&BigBlockCS);
1120   Объявляет — const D3D12_RESOURCE_DESC ResourceDesc = CD3DX12_RESOURCE_DESC::Buffer(InSize, D3D12_RESOURCE_FLAG_NONE);
1121   Вызывает BigBlockAllocator.AllocateResource( GetParentDevice()->GetGPUIndex(), D3D12_HEAP_TYPE_UPLOAD, ResourceDesc, InSize, InAlignment, ED3D12Access::GenericRead, ED3D12ResourceStateMode::SingleState, ED3D12Access::GenericRead, nullptr, nullptr, ResourceLocation)
1133   Вызывает ResourceLocation.UnlockPoolData()
1136 Возвращает ResourceLocation.GetMappedBaseAddress()
```

<a id="sym-1266183"></a>

## FD3D12UploadHeapAllocator::AllocFastConstantAllocationPage

Source/Runtime/D3D12RHI/Private/D3D12Allocation.cpp, строка 1140 · function

```
void * FD3D12UploadHeapAllocator::AllocFastConstantAllocationPage(uint32 InSize,uint32 InAlignment,FD3D12ResourceLocation & ResourceLocation)
```

AST · строки 1140–1148

```
1142 Вызывает check(InSize > 0)
1143 Вызывает check(InSize <= FastConstantPageAllocator.GetMaximumAllocationSizeForPooling())
1145 Вызывает ResourceLocation.Clear()
1146 Вызывает verify(FastConstantPageAllocator.TryAllocate(InSize, InAlignment, ResourceLocation))
1147 Возвращает ResourceLocation.GetMappedBaseAddress()
```

<a id="sym-1266184"></a>

## FD3D12UploadHeapAllocator::CleanUpAllocations

Source/Runtime/D3D12RHI/Private/D3D12Allocation.cpp, строка 1151 · function

```
void FD3D12UploadHeapAllocator::CleanUpAllocations(uint64 InFrameLag)
```

AST · строки 1151–1159

```
1153 Вызывает SmallBlockAllocator.CleanUpAllocations(InFrameLag)
1155 Объявляет — FD3D12ScopeLock Lock(&BigBlockCS);
1156 Вызывает BigBlockAllocator.CleanUpAllocations(InFrameLag)
1158 Вызывает FastConstantPageAllocator.CleanUpAllocations(InFrameLag)
```

<a id="sym-1266185"></a>

## FD3D12UploadHeapAllocator::UpdateMemoryStats

Source/Runtime/D3D12RHI/Private/D3D12Allocation.cpp, строка 1162 · function

```
void FD3D12UploadHeapAllocator::UpdateMemoryStats()
```

AST · строки 1162–1187

```
1164 Объявляет — uint32 MemoryAllocated = 0;
1165 Объявляет — uint32 MemoryUsed = 0;
1166 Объявляет — uint32 FreeMemory = 0;
1167 Объявляет — uint32 EndFreeMemory = 0;
1168 Объявляет — uint32 AlignmentWaste = 0;
1169 Объявляет — uint32 AllocatedPageCount = 0;
1170 Объявляет — uint32 FullPageCount = 0;
1172 Ветка препроцессора — #if D3D12RHI_TRACK_DETAILED_STATS
1173   Вызывает SmallBlockAllocator.UpdateMemoryStats(MemoryAllocated, MemoryUsed, FreeMemory, AlignmentWaste, AllocatedPageCount, FullPageCount)
1175   Объявляет — FD3D12ScopeLock Lock(&BigBlockCS);
1176   Вызывает BigBlockAllocator.UpdateMemoryStats(MemoryAllocated, MemoryUsed, FreeMemory, EndFreeMemory, AlignmentWaste, AllocatedPageCount, FullPageCount)
1178   Вызывает FastConstantPageAllocator.UpdateMemoryStats(MemoryAllocated, MemoryUsed, FreeMemory, AlignmentWaste, AllocatedPageCount, FullPageCount)
1181 Вызывает SET_MEMORY_STAT(STAT_D3D12UploadPoolMemoryAllocated, MemoryAllocated)
1182 Вызывает SET_MEMORY_STAT(STAT_D3D12UploadPoolMemoryUsed, MemoryUsed)
1183 Вызывает SET_MEMORY_STAT(STAT_D3D12UploadPoolMemoryFree, FreeMemory)
1184 Вызывает SET_MEMORY_STAT(STAT_D3D12UploadPoolAlignmentWaste, AlignmentWaste)
1185 Вызывает SET_DWORD_STAT(STAT_D3D12UploadPoolPageCount, AllocatedPageCount)
1186 Вызывает SET_DWORD_STAT(STAT_D3D12UploadPoolFullPages, FullPageCount)
```

<a id="sym-1266186"></a>

## FD3D12DefaultBufferPool::GetResourceAllocatorInitConfig

Source/Runtime/D3D12RHI/Private/D3D12Allocation.cpp, строка 1194 · function

```
FD3D12ResourceInitConfig FD3D12DefaultBufferPool::GetResourceAllocatorInitConfig(D3D12_HEAP_TYPE InHeapType,D3D12_RESOURCE_FLAGS InResourceFlags,EBufferUsageFlags InBufferUsage)
```

AST с фрагментами · строки 1194–1234

```
1196 Объявляет — FD3D12ResourceInitConfig InitConfig;
1197 Записывает в InitConfig.HeapType значение InHeapType
1198 Записывает в InitConfig.ResourceFlags значение InResourceFlags
1200 Ветка препроцессора — #if D3D12_RHI_RAYTRACING
1202   Если (EnumHasAnyFlags(InBufferUsage, BUF_AccelerationStructure))
1206     Вызывает check(InBufferUsage == BUF_AccelerationStructure)
1207     Вызывает check(EnumHasAnyFlags(InResourceFlags, D3D12_RESOURCE_FLAG_RAYTRACING_ACCELERATION_STRUCTURE))
1208     Записывает в InitConfig.InitialD3D12Access значение ED3D12Access::BVHRead | ED3D12Access::BVHWrite
1210   Фрагмент с неоднозначным синтаксисом — else
1212 Если (InitConfig.HeapType == D3D12_HEAP_TYPE_READBACK)
1214   Записывает в InitConfig.InitialD3D12Access значение ED3D12Access::CopyDest
1216 Иначе
1216   Если (EnumHasAnyFlags(InBufferUsage, BUF_UnorderedAccess))
1218     Вызывает check(InResourceFlags & D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS)
1219     Записывает в InitConfig.InitialD3D12Access значение ED3D12Access::UAVMask
1221   Иначе
1223     Записывает в InitConfig.InitialD3D12Access значение ED3D12Access::GenericRead
1226 Записывает в InitConfig.HeapFlags значение D3D12_HEAP_FLAG_ALLOW_ONLY_BUFFERS
1227 Если (EnumHasAnyFlags(InBufferUsage, BUF_DrawIndirect))
1229   Вызывает check(InResourceFlags & D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS)
1230   Обновляет InitConfig.HeapFlags операцией |= с D3D12RHI_HEAP_FLAG_ALLOW_INDIRECT_BUFFERS
1233 Возвращает InitConfig
```

<a id="sym-1266187"></a>

## FD3D12DefaultBufferPool::GetResourceAllocationStrategy

Source/Runtime/D3D12RHI/Private/D3D12Allocation.cpp, строка 1237 · function

```
EResourceAllocationStrategy FD3D12DefaultBufferPool::GetResourceAllocationStrategy(D3D12_RESOURCE_FLAGS InResourceFlags,ED3D12ResourceStateMode InResourceStateMode,uint32 Alignment)
```

AST · строки 1237–1253

```
1239 Если (Alignment > kD3D12ManualSubAllocationAlignment)
1241   Возвращает EResourceAllocationStrategy::kPlacedResource
1245 Объявляет — ED3D12ResourceStateMode ResourceStateMode = InResourceStateMode;
1246 Если (ResourceStateMode == ED3D12ResourceStateMode::Default)
1248   Записывает в ResourceStateMode значение (InResourceFlags & D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS) ? ED3D12ResourceStateMode::MultiState : ED3D12ResourceStateMode::SingleState
1252 Возвращает (ResourceStateMode == ED3D12ResourceStateMode::MultiState) ? EResourceAllocationStrategy::kPlacedResource : EResourceAllocationStrategy::kManualSubAllocation
```

<a id="sym-1266188"></a>

## FD3D12DefaultBufferPool::FD3D12DefaultBufferPool

Source/Runtime/D3D12RHI/Private/D3D12Allocation.cpp, строка 1261 · function

```
FD3D12DefaultBufferPool::FD3D12DefaultBufferPool(FD3D12Device * InParent,FD3D12MultiBuddyAllocator * InAllocator)
```

AST · строки 1261–1266

```
1262 Инициализирует — : FD3D12DeviceChild(InParent) , FD3D12MultiNodeGPUObject(InAllocator->GetGPUMask(), InAllocator->GetVisibilityMask()) , Allocator(InAllocator)
1265 Пустое тело функции.
```

<a id="sym-1266189"></a>

## FD3D12DefaultBufferPool::SupportsAllocation

Source/Runtime/D3D12RHI/Private/D3D12Allocation.cpp, строка 1269 · function

```
bool FD3D12DefaultBufferPool::SupportsAllocation(D3D12_HEAP_TYPE InHeapType,D3D12_RESOURCE_FLAGS InResourceFlags,EBufferUsageFlags InBufferUsage,ED3D12ResourceStateMode InResourceStateMode,uint32 Alignment) const
```

AST · строки 1269–1274

```
1271 Объявляет — FD3D12ResourceInitConfig InitConfig = GetResourceAllocatorInitConfig(InHeapType, InResourceFlags, InBufferUsage);
1272 Объявляет — EResourceAllocationStrategy AllocationStrategy = GetResourceAllocationStrategy(InResourceFlags, InResourceStateMode, Alignment);
1273 Возвращает (Allocator->GetInitConfig() == InitConfig && Allocator->GetAllocationStrategy() == AllocationStrategy)
```

<a id="sym-1266190"></a>

## FD3D12DefaultBufferPool::CleanUpAllocations

Source/Runtime/D3D12RHI/Private/D3D12Allocation.cpp, строка 1277 · function

```
void FD3D12DefaultBufferPool::CleanUpAllocations(uint64 FrameLag)
```

Передаёт управление Allocator->CleanUpAllocations с аргументами FrameLag. Сам вызов записан как отдельная инструкция.

AST · строки 1277–1280

```
1279 Вызывает Allocator->CleanUpAllocations(FrameLag)
```

<a id="sym-1266191"></a>

## FD3D12DefaultBufferPool::AllocDefaultResource

Source/Runtime/D3D12RHI/Private/D3D12Allocation.cpp, строка 1283 · function

```
void FD3D12DefaultBufferPool::AllocDefaultResource(D3D12_HEAP_TYPE InHeapType,const D3D12_RESOURCE_DESC & Desc,EBufferUsageFlags InUsage,ED3D12ResourceStateMode InResourceStateMode,ED3D12Access InCreateD3D12Access,uint32 Alignment,const TCHAR * Name,FD3D12ResourceLocation & ResourceLocation)
```

AST · строки 1283–1395

```
1293 Объявляет — FD3D12Device* Device = GetParentDevice();
1294 Объявляет — FD3D12Adapter* Adapter = Device->GetParentAdapter();
1297 Вызывает ResourceLocation.Clear()
1299 Если (Desc.Width == 0)
1301   Завершает вызов без значения
1304 Ветка препроцессора — #if DO_CHECK
1306   Если (InHeapType == D3D12_HEAP_TYPE_READBACK)
1308     Вызывает check(InCreateD3D12Access == ED3D12Access::CopyDest)
1310   Иначе
1310     Если (InHeapType == D3D12_HEAP_TYPE_UPLOAD)
1312       Вызывает check(InCreateD3D12Access == ED3D12Access::GenericRead)
1314   Ветка препроцессора — #if D3D12_RHI_RAYTRACING
1315     Вложенное определение — else if (EnumHasAnyFlags(InUsage, BUF_AccelerationStructure))
1327 Объявляет — const bool PoolResource = Desc.Width < Allocator->GetMaximumAllocationSizeForPooling()/* && ((Desc.Width % (1024 * 64)) != 0)*/;
1329 Если (PoolResource)
1331   Объявляет — const bool bPlacedResource = (Allocator->GetAllocationStrategy() == EResourceAllocationStrategy::kPlacedResource);
1334   Если (bPlacedResource)
1337     Вызывает check((Desc.Flags & Allocator->GetInitConfig().ResourceFlags & D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS) != 0 || InHeapType == D3D12_HEAP_TYPE_READBACK || Alignment > kD3D12ManualSubAllocationAlignment || InResourceStateMode == ED3D12ResourceStateMode::MultiState)
1339   Иначе
1342     Вызывает check(Desc.Flags == Allocator->GetInitConfig().ResourceFlags)
1345   Если (Allocator->TryAllocate(Desc.Width, Alignment, ResourceLocation))
1347     Если (bPlacedResource)
1349       Вызывает check(ResourceLocation.GetResource() == nullptr)
1351       Объявляет — FD3D12Heap* BackingHeap = ((FD3D12BuddyAllocator*) ResourceLocation.GetAllocator())->GetBackingHeap();
1352       Объявляет — uint64 HeapOffset = ResourceLocation.GetAllocator()->GetAllocationOffsetInBytes(ResourceLocation.GetBuddyAllocatorPrivateData());
1354       Объявляет — FD3D12Resource* NewResource = nullptr;
1355       Вызывает VERIFYD3D12RESULT(Adapter->CreatePlacedResource( Desc, BackingHeap, HeapOffset, InCreateD3D12Access, // @TODO - Is this right? We're ignoring InResourceStateMode ED3D12ResourceStateMode::MultiState, ED3D12Access::Unknown, nullptr, &NewResource, Name))
1367       Вызывает ResourceLocation.SetResource(NewResource)
1369     Иначе
1375     Завершает вызов без значения
1381 Объявляет — FD3D12Resource* NewResource = nullptr;
1382 Вызывает VERIFYD3D12RESULT(Adapter->CreateBuffer( InHeapType, GetGPUMask(), GetVisibilityMask(), InCreateD3D12Access, InResourceStateMode, InCreateD3D12Access, Desc.Width, &NewResource, Name, Desc.Flags))
1394 Вызывает ResourceLocation.AsStandAlone(NewResource, Desc.Width)
```

<a id="sym-1266192"></a>

## FD3D12DefaultBufferPool::UpdateMemoryStats

Source/Runtime/D3D12RHI/Private/D3D12Allocation.cpp, строка 1399 · function

```
void FD3D12DefaultBufferPool::UpdateMemoryStats(uint32 & IOMemoryAllocated,uint32 & IOMemoryUsed,uint32 & IOMemoryFree,uint32 & IOMemoryEndFree,uint32 & IOAlignmentWaste,uint32 & IOAllocatedPageCount,uint32 & IOFullPageCount)
```

Передаёт управление Allocator->UpdateMemoryStats с аргументами IOMemoryAllocated, IOMemoryUsed, IOMemoryFree, IOAlignmentWaste, IOAllocatedPageCount, IOFullPageCount. Сам вызов записан как отдельная инструкция.

AST · строки 1399–1402

```
1401 Вызывает Allocator->UpdateMemoryStats(IOMemoryAllocated, IOMemoryUsed, IOMemoryFree, IOAlignmentWaste, IOAllocatedPageCount, IOFullPageCount)
```

<a id="sym-1266193"></a>

## FD3D12DefaultBufferAllocator::FD3D12DefaultBufferAllocator

Source/Runtime/D3D12RHI/Private/D3D12Allocation.cpp, строка 1410 · function

```
FD3D12DefaultBufferAllocator::FD3D12DefaultBufferAllocator(FD3D12Device * InParent,FRHIGPUMask VisibleNodes)
```

AST · строки 1410–1416

```
1411 Инициализирует — : FD3D12DeviceChild(InParent) , FD3D12MultiNodeGPUObject(InParent->GetGPUMask(), VisibleNodes) , TraceHeapId(MemoryTrace_HeapSpec(EMemoryTraceRootHeap::VideoMemory, TEXT("Default Buffer Allocator")))
1415 Вызывает FMemory::Memset(DefaultBufferPools, 0)
```

<a id="sym-1266194"></a>

## FD3D12DefaultBufferAllocator::CreateBufferPool

Source/Runtime/D3D12RHI/Private/D3D12Allocation.cpp, строка 1418 · function

```
FD3D12BufferPool * FD3D12DefaultBufferAllocator::CreateBufferPool(D3D12_HEAP_TYPE InHeapType,D3D12_RESOURCE_FLAGS InResourceFlags,EBufferUsageFlags InBufferUsage,ED3D12ResourceStateMode InResourceStateMode,uint32 Alignment)
```

AST · строки 1418–1488

```
1420 Объявляет — FD3D12Device* Device = GetParentDevice();
1421 Объявляет — FD3D12ResourceInitConfig InitConfig = FD3D12BufferPool::GetResourceAllocatorInitConfig(InHeapType, InResourceFlags, InBufferUsage);
1425 Объявляет — FRHIGPUMask VisibleNodes = EnumHasAnyFlags(InBufferUsage, EBufferUsageFlags::NNE) ? FRHIGPUMask::GPU0() : GetVisibilityMask();
1427 Ветка препроцессора — #if USE_BUFFER_POOL_ALLOCATOR
1429   Объявляет — const FString Name(L"D3D12 Pool Allocator");
1430   Объявляет — EResourceAllocationStrategy AllocationStrategy = FD3D12PoolAllocator::GetResourceAllocationStrategy(InResourceFlags, InResourceStateMode, Alignment);
1431   Объявляет — uint64 PoolSize = InHeapType == D3D12_HEAP_TYPE_READBACK ? READBACK_BUFFER_POOL_DEFAULT_POOL_SIZE : BUFFER_POOL_DEFAULT_POOL_SIZE;
1432   Объявляет — uint64 PoolAlignment = (AllocationStrategy == EResourceAllocationStrategy::kPlacedResource) ? MIN_PLACED_RESOURCE_SIZE : kD3D12ManualSubAllocationAlignment;
1433   Объявляет — uint64 MaxAllocationSize = InHeapType == D3D12_HEAP_TYPE_READBACK ? READBACK_BUFFER_POOL_MAX_ALLOC_SIZE : BUFFER_POOL_DEFAULT_POOL_MAX_ALLOC_SIZE;
1434   Объявляет — FRHIMemoryPool::EFreeListOrder FreeListOrder = FRHIMemoryPool::EFreeListOrder::SortBySize;
1437   Объявляет — bool bDefragEnabled = (InitConfig.HeapType == D3D12_HEAP_TYPE_DEFAULT);
1439   Объявляет — ERHIPoolAllocationStrategy PoolAllocationStrategy = GetPoolAllocationStrategy(GD3D12DefaultBufferPoolAllocationStrategy);
1440   Объявляет — uint16 OverFlowPoolCount = GD3D12DefaultBufferOverFlowPoolsCount;
1442   Ветка препроцессора — #if D3D12_RHI_RAYTRACING
1446     Если (EnumHasAnyFlags(InitConfig.InitialD3D12Access, ED3D12Access::BVHRead | ED3D12Access::BVHWrite))
1448       Записывает в bDefragEnabled значение false
1451       Записывает в PoolSize значение BUFFER_POOL_RT_ACCELERATION_STRUCTURE_POOL_SIZE
1452       Записывает в MaxAllocationSize значение BUFFER_POOL_RT_ACCELERATION_STRUCTURE_MAX_ALLOC_SIZE
1454       Записывает в PoolAllocationStrategy значение ERHIPoolAllocationStrategy::Immediate
1455       Записывает в OverFlowPoolCount значение 0
1459   Объявляет — FD3D12BufferPool* NewPool = new FD3D12PoolAllocator(Device, VisibleNodes, InitConfig, Name, AllocationStrategy, PoolSize, PoolAlignment, MaxAllocationSize, FreeListOrder, bDefragEnabled, TraceHeapId, PoolAllocationStrategy, OverFlowPoolCount);
1461   Ветка препроцессора — #else // USE_BUFFER_POOL_ALLOCATOR
1463     Объявляет — EResourceAllocationStrategy AllocationStrategy = FD3D12DefaultBufferPool::GetResourceAllocationStrategy(InResourceFlags, InResourceStateMode, Alignment);
1466     Объявляет — uint32 MinBlockSize = (AllocationStrategy == EResourceAllocationStrategy::kPlacedResource) ? MIN_PLACED_RESOURCE_SIZE : 16;
1468     Объявляет — const FString Name(L"Default Buffer Multi Buddy Allocator");
1469     Объявляет — FD3D12MultiBuddyAllocator* Allocator = new FD3D12MultiBuddyAllocator(Device, VisibleNodes, InitConfig, Name, AllocationStrategy, InHeapType == D3D12_HEAP_TYPE_READBACK ? READBACK_BUFFER_POOL_MAX_ALLOC_SIZE : DEFAULT_BUFFER_POOL_MAX_ALLOC_SIZE, InHeapType == D3D12_HEAP_TYPE_READBACK ? READBACK_BUFFER_POOL_DEFAULT_POOL_SIZE : DEFAULT_BUFFER_POOL_DEFAULT_POOL_SIZE, MinBlockSize, TraceHeapId, ERHIPoolAllocationStrategy::Immediate, 0 );
1482     Объявляет — FD3D12DefaultBufferPool* NewPool = new FD3D12DefaultBufferPool(Device, Allocator);
1486 Вызывает DefaultBufferPools.Add(NewPool)
1487 Возвращает NewPool
```

<a id="sym-1266195"></a>

## FD3D12DefaultBufferAllocator::IsPlacedResource

Source/Runtime/D3D12RHI/Private/D3D12Allocation.cpp, строка 1491 · function

```
bool FD3D12DefaultBufferAllocator::IsPlacedResource(D3D12_RESOURCE_FLAGS InResourceFlags,ED3D12ResourceStateMode InResourceStateMode,uint32 Alignment)
```

AST · строки 1491–1495

```
1493 Объявляет — EResourceAllocationStrategy AllocationStrategy = FD3D12BufferPool::GetResourceAllocationStrategy(InResourceFlags, InResourceStateMode, Alignment);
1494 Возвращает (AllocationStrategy == EResourceAllocationStrategy::kPlacedResource)
```

<a id="sym-1266196"></a>

## FD3D12DefaultBufferAllocator::GetDefaultInitialD3D12Access

Source/Runtime/D3D12RHI/Private/D3D12Allocation.cpp, строка 1498 · function

```
ED3D12Access FD3D12DefaultBufferAllocator::GetDefaultInitialD3D12Access(D3D12_HEAP_TYPE InHeapType,EBufferUsageFlags InBufferFlags,ED3D12ResourceStateMode InResourceStateMode)
```

AST с фрагментами · строки 1498–1528

```
1504 Если (InHeapType == D3D12_HEAP_TYPE_READBACK)
1506   Возвращает ED3D12Access::CopyDest
1508 Иначе
1508   Если (InHeapType == D3D12_HEAP_TYPE_UPLOAD)
1510     Возвращает ED3D12Access::GenericRead
1512   Иначе
1512     Если (InBufferFlags == BUF_UnorderedAccess && InResourceStateMode == ED3D12ResourceStateMode::SingleState)
1514       Вызывает check(InHeapType == D3D12_HEAP_TYPE_DEFAULT)
1515       Возвращает ED3D12Access::UAVMask
1517 Ветка препроцессора — #if D3D12_RHI_RAYTRACING
1518   Вложенное определение — else if (EnumHasAnyFlags(InBufferFlags, BUF_AccelerationStructure))
1524 Операция — else { return ED3D12Access::GenericRead; }
```

<a id="sym-1266197"></a>

## FD3D12DefaultBufferAllocator::AllocDefaultResource

Source/Runtime/D3D12RHI/Private/D3D12Allocation.cpp, строка 1532 · function

```
void FD3D12DefaultBufferAllocator::AllocDefaultResource(D3D12_HEAP_TYPE InHeapType,const D3D12_RESOURCE_DESC & InResourceDesc,EBufferUsageFlags InBufferUsage,ED3D12ResourceStateMode InResourceStateMode,ED3D12Access InCreateD3D12Access,FD3D12ResourceLocation & ResourceLocation,uint32 Alignment,const TCHAR * Name)
```

AST · строки 1532–1631

```
1542 Объявляет — FD3D12Adapter* Adapter = GetParentDevice()->GetParentAdapter();
1545 Если (!GD3D12AllowPoolAllocateIndirectArgBuffers && EnumHasAnyFlags(InBufferUsage, BUF_DrawIndirect))
1547   Вызывает ResourceLocation.Clear()
1550   Объявляет — FD3D12Resource* NewResource = nullptr;
1551   Объявляет — const D3D12_HEAP_PROPERTIES HeapProps = CD3DX12_HEAP_PROPERTIES(InHeapType, GetGPUMask().GetNative(), EnumHasAnyFlags(InBufferUsage, EBufferUsageFlags::NNE) ? FRHIGPUMask::GPU0().GetNative() : GetVisibilityMask().GetNative());
1552   Объявляет — D3D12_RESOURCE_DESC Desc = InResourceDesc;
1553   Записывает в Desc.Alignment значение 0
1554   Вызывает VERIFYD3D12RESULT(Adapter->CreateCommittedResource( Desc, GetGPUMask(), HeapProps, InCreateD3D12Access, InResourceStateMode, InCreateD3D12Access, nullptr, &NewResource, Name, false))
1566   Вызывает ResourceLocation.AsStandAlone(NewResource, InResourceDesc.Width)
1568   Завершает вызов без значения
1571 Если (EnumHasAnyFlags(InBufferUsage, BUF_ReservedResource))
1573   Вызывает ResourceLocation.Clear()
1575   Объявляет — FD3D12Resource* NewResource = nullptr;
1576   Вызывает checkf(Alignment % GRHIGlobals.ReservedResources.TileSizeInBytes == 0, TEXT("Reserved buffer alignment is expected to be a multiple of the reserved resource tile size"))
1578   Объявляет — FD3D12ResourceDesc Desc = InResourceDesc;
1579   Записывает в Desc.Alignment значение Alignment
1580   Записывает в Desc.bReservedResource значение true
1581   Вызывает VERIFYD3D12RESULT(Adapter->CreateReservedResource( Desc, GetGPUMask(), InCreateD3D12Access, InResourceStateMode, InCreateD3D12Access, nullptr, &NewResource, Name, false))
1592   Вызывает ResourceLocation.AsStandAlone(NewResource, InResourceDesc.Width)
1594   Завершает вызов без значения
1597 Объявляет — FScopeLock Lock(&CS);
1601 Объявляет — D3D12_RESOURCE_DESC ResourceDesc = InResourceDesc;
1602 Записывает в ResourceDesc.Flags значение ResourceDesc.Flags & (~D3D12_RESOURCE_FLAG_DENY_SHADER_RESOURCE)
1605 Объявляет — FD3D12BufferPool* BufferPool = nullptr;
1606 Перебор — for (FD3D12BufferPool* Pool : DefaultBufferPools)
1608   Если (Pool->SupportsAllocation(InHeapType, ResourceDesc.Flags, InBufferUsage, InResourceStateMode, Alignment))
1610     Записывает в BufferPool значение Pool
1611     Выходит из ближайшего цикла или switch — break;
1616 Если (BufferPool == nullptr)
1618   Записывает в BufferPool значение CreateBufferPool(InHeapType, ResourceDesc.Flags, InBufferUsage, InResourceStateMode, Alignment)
1622 Вызывает BufferPool->AllocDefaultResource( InHeapType, ResourceDesc, InBufferUsage, InResourceStateMode, InCreateD3D12Access, Alignment, Name, ResourceLocation)
```

<a id="sym-1266198"></a>

## FD3D12DefaultBufferAllocator::FreeDefaultBufferPools

Source/Runtime/D3D12RHI/Private/D3D12Allocation.cpp, строка 1634 · function

```
void FD3D12DefaultBufferAllocator::FreeDefaultBufferPools()
```

AST · строки 1634–1649

```
1636 Объявляет — FScopeLock Lock(&CS);
1638 Перебор — for (FD3D12BufferPool*& DefaultBufferPool : DefaultBufferPools)
1640   Если (DefaultBufferPool)
1643     Вызывает DefaultBufferPool->CleanUpAllocations(0)
1645     Операция — delete DefaultBufferPool
1646     Записывает в DefaultBufferPool значение nullptr
```

<a id="sym-1266199"></a>

## FD3D12DefaultBufferAllocator::BeginFrame

Source/Runtime/D3D12RHI/Private/D3D12Allocation.cpp, строка 1652 · function

```
void FD3D12DefaultBufferAllocator::BeginFrame(FD3D12ContextArray const & Contexts)
```

AST · строки 1652–1694

```
1654 Ветка препроцессора — #if USE_BUFFER_POOL_ALLOCATOR
1655   Объявляет — FScopeLock Lock(&CS);
1657   Если (GD3D12VRAMBufferPoolDefrag > 0 && GD3D12VRAMBufferPoolDefragMaxCopySizePerFrame > 0)
1659     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DefragBufferPool)
1661     Объявляет — uint32 MaxCopySize = GD3D12VRAMBufferPoolDefragMaxCopySizePerFrame;
1662     Объявляет — uint32 CopySize = 0;
1663     Перебор — for (FD3D12BufferPool* DefaultBufferPool : DefaultBufferPools)
1665       Если (DefaultBufferPool)
1667         Вызывает DefaultBufferPool->Defrag(Contexts, MaxCopySize, CopySize)
1670         Если (CopySize >= MaxCopySize)
1672           Выходит из ближайшего цикла или switch — break;
1680   Объявляет — FD3D12CommandContext& CommandContext = *Contexts[ERHIPipeline::Graphics]->GetSingleDeviceContext(GetParentDevice()->GetGPUIndex());
1682   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FlushPendingBufferCopyOps)
1683   Вызывает RHI_BREADCRUMB_EVENT(CommandContext, "BufferPoolCopyOps")
1685   Перебор — for (FD3D12BufferPool* DefaultBufferPool : DefaultBufferPools)
1687     Если (DefaultBufferPool)
1689       Вызывает DefaultBufferPool->FlushPendingCopyOps(CommandContext)
```

<a id="sym-1266200"></a>

## FD3D12DefaultBufferAllocator::CleanupFreeBlocks

Source/Runtime/D3D12RHI/Private/D3D12Allocation.cpp, строка 1697 · function

```
void FD3D12DefaultBufferAllocator::CleanupFreeBlocks(uint64 InFrameLag)
```

AST · строки 1697–1708

```
1699 Объявляет — FScopeLock Lock(&CS);
1701 Перебор — for (FD3D12BufferPool* DefaultBufferPool : DefaultBufferPools)
1703   Если (DefaultBufferPool)
1705     Вызывает DefaultBufferPool->CleanUpAllocations(InFrameLag)
```

<a id="sym-1266201"></a>

## FD3D12DefaultBufferAllocator::UpdateMemoryStats

Source/Runtime/D3D12RHI/Private/D3D12Allocation.cpp, строка 1710 · function

```
void FD3D12DefaultBufferAllocator::UpdateMemoryStats()
```

AST · строки 1710–1747

```
1712 Объявляет — FScopeLock Lock(&CS);
1714 Объявляет — uint32 MemoryAllocated = 0;
1715 Объявляет — uint32 MemoryUsed = 0;
1716 Объявляет — uint32 FreeMemory = 0;
1717 Объявляет — uint32 EndFreeMemory = 0;
1718 Объявляет — uint32 AlignmentWaste = 0;
1719 Объявляет — uint32 AllocatedPageCount = 0;
1720 Объявляет — uint32 FullPageCount = 0;
1722 Ветка препроцессора — #if D3D12RHI_TRACK_DETAILED_STATS
1723   Перебор — for (FD3D12BufferPool* DefaultBufferPool : DefaultBufferPools)
1725     Если (DefaultBufferPool)
1727       Вызывает DefaultBufferPool->UpdateMemoryStats(MemoryAllocated, MemoryUsed, FreeMemory, EndFreeMemory, AlignmentWaste, AllocatedPageCount, FullPageCount)
1735 Объявляет — uint32 Fragmentation = FreeMemory - EndFreeMemory;
1736 Объявляет — uint32 FragmentationUsed = MemoryUsed + AlignmentWaste + Fragmentation;
1737 Объявляет — float FragmentationPercentage = FragmentationUsed == 0 ? 0.0 : float(Fragmentation) / float(FragmentationUsed);
1739 Вызывает SET_MEMORY_STAT(STAT_D3D12BufferPoolMemoryAllocated, MemoryAllocated)
1740 Вызывает SET_MEMORY_STAT(STAT_D3D12BufferPoolMemoryUsed, MemoryUsed)
1741 Вызывает SET_MEMORY_STAT(STAT_D3D12BufferPoolMemoryFree, FreeMemory)
1742 Вызывает SET_MEMORY_STAT(STAT_D3D12BufferPoolAlignmentWaste, AlignmentWaste)
1743 Вызывает SET_DWORD_STAT(STAT_D3D12BufferPoolPageCount, AllocatedPageCount)
1744 Вызывает SET_DWORD_STAT(STAT_D3D12BufferPoolFullPages, FullPageCount)
1745 Вызывает SET_MEMORY_STAT(STAT_D3D12BufferPoolFragmentation, Fragmentation)
1746 Вызывает SET_FLOAT_STAT(STAT_D3D12BufferPoolFragmentationPercentage, FragmentationPercentage)
```

<a id="sym-1266202"></a>

## FD3D12TextureAllocatorPool::FD3D12TextureAllocatorPool

Source/Runtime/D3D12RHI/Private/D3D12Allocation.cpp, строка 1754 · function

```
FD3D12TextureAllocatorPool::FD3D12TextureAllocatorPool(FD3D12Device * Device,FRHIGPUMask VisibilityNode)
```

Внешние ветви препроцессора по исходному тексту

```
#if USE_TEXTURE_POOL_ALLOCATOR
```

AST · строки 1754–1828

```
1754 Инициализирует — : FD3D12DeviceChild(Device), FD3D12MultiNodeGPUObject(Device->GetGPUMask(), VisibilityNode), TraceHeapId(MemoryTrace_HeapSpec(EMemoryTraceRootHeap::VideoMemory, TEXT("Texture Allocator Pool")))
1759 Объявляет — FD3D12ResourceInitConfig SharedInitConfig;
1762 Записывает в SharedInitConfig.HeapType значение D3D12_HEAP_TYPE_DEFAULT
1765 Записывает в SharedInitConfig.ResourceFlags значение D3D12_RESOURCE_FLAG_NONE
1766 Записывает в SharedInitConfig.InitialD3D12Access значение ED3D12Access::Common
1768 Объявляет — EResourceAllocationStrategy AllocationStrategy = EResourceAllocationStrategy::kPlacedResource;
1769 Объявляет — FRHIMemoryPool::EFreeListOrder FreeListOrder = FRHIMemoryPool::EFreeListOrder::SortBySize;
1772 Объявляет — FD3D12ResourceInitConfig InitConfig = SharedInitConfig;
1773 Записывает в InitConfig.HeapFlags значение D3D12_HEAP_FLAG_ALLOW_ONLY_NON_RT_DS_TEXTURES
1775 Объявляет — const FString Name(L"D3D12 ReadOnly4K Texture Pool Allocator");
1776 Объявляет — uint64 PoolSize = 4 * 1024 * 1024;
1777 Объявляет — uint64 MaxAllocationSize = PoolSize;
1778 Объявляет — bool bDefragEnabled = false;
1779 Объявляет — FD3D12PoolAllocator* ReadOnly4KPool = new FD3D12PoolAllocator(Device, GetVisibilityMask(), InitConfig, Name, AllocationStrategy, PoolSize, D3D12_SMALL_RESOURCE_PLACEMENT_ALIGNMENT, MaxAllocationSize, FreeListOrder, bDefragEnabled, TraceHeapId, ERHIPoolAllocationStrategy::Immediate, 0);
1780 Вызывает ReadOnly4KPool->Initialize(ERHIPoolResourceTypes::NonRTDSTextures)
1782 Записывает в PoolAllocators[(int)EPoolType::ReadOnly4K] значение ReadOnly4KPool
1786 Объявляет — FD3D12ResourceInitConfig InitConfig = SharedInitConfig;
1787 Записывает в InitConfig.HeapFlags значение D3D12_HEAP_FLAG_ALLOW_ONLY_NON_RT_DS_TEXTURES
1789 Объявляет — const FString Name(L"D3D12 ReadOnly Texture Pool Allocator");
1790 Объявляет — uint64 PoolSize = GD3D12PoolAllocatorReadOnlyTextureVRAMPoolSize;
1791 Объявляет — uint64 MaxAllocationSize = GD3D12PoolAllocatorReadOnlyTextureVRAMMaxAllocationSize;
1792 Объявляет — bool bDefragEnabled = true;
1793 Объявляет — FD3D12PoolAllocator* ReadOnlyPool = new FD3D12PoolAllocator(Device, GetVisibilityMask(), InitConfig, Name, AllocationStrategy, PoolSize, D3D12_DEFAULT_RESOURCE_PLACEMENT_ALIGNMENT, MaxAllocationSize, FreeListOrder, bDefragEnabled, TraceHeapId, ERHIPoolAllocationStrategy::Immediate, 0);
1794 Вызывает ReadOnlyPool->Initialize(ERHIPoolResourceTypes::NonRTDSTextures)
1796 Записывает в PoolAllocators[(int)EPoolType::ReadOnly] значение ReadOnlyPool
1800 Объявляет — FD3D12ResourceInitConfig InitConfig = SharedInitConfig;
1801 Записывает в InitConfig.HeapFlags значение D3D12_HEAP_FLAG_ALLOW_ONLY_RT_DS_TEXTURES
1803 Объявляет — const FString Name(L"D3D12 RT Texture Pool Allocator");
1804 Объявляет — uint64 PoolSize = GD3D12PoolAllocatorRTUAVTextureVRAMPoolSize;
1805 Объявляет — uint64 MaxAllocationSize = GD3D12PoolAllocatorRTUAVTextureVRAMMaxAllocationSize;
1807 Объявляет — bool bDefragEnabled = false;
1808 Объявляет — FD3D12PoolAllocator* RTPool = new FD3D12PoolAllocator(Device, GetVisibilityMask(), InitConfig, Name, AllocationStrategy, PoolSize, D3D12_DEFAULT_RESOURCE_PLACEMENT_ALIGNMENT, MaxAllocationSize, FreeListOrder, bDefragEnabled, TraceHeapId, ERHIPoolAllocationStrategy::Immediate, 0);
1809 Вызывает RTPool->Initialize(ERHIPoolResourceTypes::NonRTDSTextures)
1811 Записывает в PoolAllocators[(int)EPoolType::RenderTarget] значение RTPool
1815 Объявляет — FD3D12ResourceInitConfig InitConfig = SharedInitConfig;
1816 Записывает в InitConfig.HeapFlags значение D3D12_HEAP_FLAG_ALLOW_ONLY_NON_RT_DS_TEXTURES
1818 Объявляет — const FString Name(L"D3D12 UAV Texture Pool Allocator");
1819 Объявляет — uint64 PoolSize = GD3D12PoolAllocatorRTUAVTextureVRAMPoolSize;
1820 Объявляет — uint64 MaxAllocationSize = GD3D12PoolAllocatorRTUAVTextureVRAMMaxAllocationSize;
1822 Объявляет — bool bDefragEnabled = false;
1823 Объявляет — FD3D12PoolAllocator* UAVPool = new FD3D12PoolAllocator(Device, GetVisibilityMask(), InitConfig, Name, AllocationStrategy, PoolSize, D3D12_DEFAULT_RESOURCE_PLACEMENT_ALIGNMENT, MaxAllocationSize, FreeListOrder, bDefragEnabled, TraceHeapId, ERHIPoolAllocationStrategy::Immediate, 0);
1824 Вызывает UAVPool->Initialize(ERHIPoolResourceTypes::NonRTDSTextures)
1826 Записывает в PoolAllocators[(int)EPoolType::UAV] значение UAVPool
```

<a id="sym-1266203"></a>

## FD3D12TextureAllocatorPool::Destroy

Source/Runtime/D3D12RHI/Private/D3D12Allocation.cpp, строка 1830 · function

```
void FD3D12TextureAllocatorPool::Destroy()
```

AST · строки 1830–1838

```
1832 Цикл — for (uint32 PoolIndex = 0; PoolIndex < (uint32)EPoolType::Count; ++PoolIndex)
1834   Вызывает PoolAllocators[PoolIndex]->CleanUpAllocations(0)
1835   Операция — delete PoolAllocators[PoolIndex]
1836   Записывает в PoolAllocators[PoolIndex] значение nullptr
```

<a id="sym-1266204"></a>

## FD3D12TextureAllocatorPool::AllocateTexture

Source/Runtime/D3D12RHI/Private/D3D12Allocation.cpp, строка 1840 · function

```
HRESULT FD3D12TextureAllocatorPool::AllocateTexture(FD3D12ResourceDesc Desc,const D3D12_CLEAR_VALUE * ClearValue,EPixelFormat UEFormat,FD3D12ResourceLocation & TextureLocation,ED3D12Access InInitialD3D12Access,ED3D12Access InDefaultD3D12Access,const TCHAR * Name)
```

Внешние ветви препроцессора по исходному тексту

```
#if USE_TEXTURE_POOL_ALLOCATOR
```

AST · строки 1840–1875

```
1850 Объявляет — bool b4KAligment = FD3D12Texture::CanBe4KAligned(Desc, (EPixelFormat)UEFormat);
1851 Записывает в Desc.Alignment значение b4KAligment ? D3D12_SMALL_RESOURCE_PLACEMENT_ALIGNMENT : (Desc.SampleDesc.Count > 1 ? D3D12_DEFAULT_MSAA_RESOURCE_PLACEMENT_ALIGNMENT : D3D12_DEFAULT_RESOURCE_PLACEMENT_ALIGNMENT)
1853 Объявляет — const D3D12_RESOURCE_ALLOCATION_INFO Info = GetParentDevice()->GetResourceAllocationInfoUncached(Desc);
1855 Объявляет — const bool bIsRenderTarget = EnumHasAnyFlags(Desc.Flags, D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET | D3D12_RESOURCE_FLAG_ALLOW_DEPTH_STENCIL);
1856 Объявляет — const bool bIsReadOnly = !bIsRenderTarget && !EnumHasAnyFlags(Desc.Flags, D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS) && !Desc.NeedsUAVAliasWorkarounds();
1858 Объявляет — ED3D12ResourceStateMode ResourceStateMode = bIsReadOnly ? ED3D12ResourceStateMode::Default : ED3D12ResourceStateMode::MultiState;
1859 Объявляет — EPoolType PoolType = bIsReadOnly ? (b4KAligment ? EPoolType::ReadOnly4K : EPoolType::ReadOnly) : (bIsRenderTarget ? EPoolType::RenderTarget : EPoolType::UAV);
1861 Вызывает PoolAllocators[(int)PoolType]->AllocateResource( GetParentDevice()->GetGPUIndex(), D3D12_HEAP_TYPE_DEFAULT, Desc, Info.SizeInBytes, Info.Alignment, InInitialD3D12Access, ResourceStateMode, InDefaultD3D12Access, ClearValue, Name, TextureLocation)
1874 Возвращает S_OK
```

<a id="sym-1266205"></a>

## FD3D12TextureAllocatorPool::BeginFrame

Source/Runtime/D3D12RHI/Private/D3D12Allocation.cpp, строка 1878 · function

```
void FD3D12TextureAllocatorPool::BeginFrame(FD3D12ContextArray const & Contexts)
```

AST · строки 1878–1904

```
1880 Если (GD3D12VRAMTexturePoolDefrag > 0 && GD3D12VRAMTexturePoolDefragMaxCopySizePerFrame > 0)
1882   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DefragTexturePool)
1884   Объявляет — uint32 MaxCopySize = GD3D12VRAMTexturePoolDefragMaxCopySizePerFrame;
1885   Объявляет — uint32 CopySize = 0;
1886   Цикл — for (uint32 PoolIndex = 0; PoolIndex < (uint32)EPoolType::Count; ++PoolIndex)
1888     Вызывает PoolAllocators[PoolIndex]->Defrag(Contexts, MaxCopySize, CopySize)
1894 Объявляет — FD3D12CommandContext& CommandContext = *Contexts[ERHIPipeline::Graphics]->GetSingleDeviceContext(GetParentDevice()->GetGPUIndex());
1896 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FlushPendingTextureCopyOps)
1897 Вызывает RHI_BREADCRUMB_EVENT(CommandContext, "TexturePoolCopyOps")
1899 Цикл — for (uint32 PoolIndex = 0; PoolIndex < (uint32)EPoolType::Count; ++PoolIndex)
1901   Вызывает PoolAllocators[PoolIndex]->FlushPendingCopyOps(CommandContext)
```

<a id="sym-1266206"></a>

## FD3D12TextureAllocatorPool::CleanUpAllocations

Source/Runtime/D3D12RHI/Private/D3D12Allocation.cpp, строка 1906 · function

```
void FD3D12TextureAllocatorPool::CleanUpAllocations()
```

AST · строки 1906–1912

```
1908 Цикл — for (uint32 PoolIndex = 0; PoolIndex < (uint32)EPoolType::Count; ++PoolIndex)
1910   Вызывает PoolAllocators[PoolIndex]->CleanUpAllocations(20)
```

<a id="sym-1266207"></a>

## FD3D12TextureAllocatorPool::GetMemoryStats

Source/Runtime/D3D12RHI/Private/D3D12Allocation.cpp, строка 1915 · function

```
bool FD3D12TextureAllocatorPool::GetMemoryStats(uint64 & OutTotalAllocated,uint64 & OutTotalUnused) const
```

AST · строки 1915–1934

```
1917 Объявляет — uint32 MemoryAllocated = 0;
1918 Объявляет — uint32 MemoryUsed = 0;
1919 Объявляет — uint32 FreeMemory = 0;
1920 Объявляет — uint32 EndFreeMemory = 0;
1921 Объявляет — uint32 AlignmentWaste = 0;
1922 Объявляет — uint32 AllocatedPageCount = 0;
1923 Объявляет — uint32 FullPageCount = 0;
1925 Цикл — for (uint32 PoolIndex = 0; PoolIndex < (uint32)EPoolType::Count; ++PoolIndex)
1927   Вызывает PoolAllocators[PoolIndex]->UpdateMemoryStats(MemoryAllocated, MemoryUsed, FreeMemory, EndFreeMemory, AlignmentWaste, AllocatedPageCount, FullPageCount)
1930 Записывает в OutTotalAllocated значение MemoryAllocated
1931 Записывает в OutTotalUnused значение FreeMemory
1933 Возвращает true
```

<a id="sym-1266208"></a>

## FD3D12TextureAllocator::FD3D12TextureAllocator

Source/Runtime/D3D12RHI/Private/D3D12Allocation.cpp, строка 1938 · function

```
FD3D12TextureAllocator::FD3D12TextureAllocator(FD3D12Device * Device,FRHIGPUMask VisibleNodes,const FString & Name,uint32 HeapSize,D3D12_HEAP_FLAGS Flags,HeapId InTraceParentHeapId)
```

AST · строки 1938–1962

```
1943 Инициализирует — : FD3D12MultiBuddyAllocator(Device, VisibleNodes, FD3D12ResourceInitConfig { D3D12_HEAP_TYPE_DEFAULT, Flags | D3D12_HEAP_FLAG_DENY_BUFFERS, D3D12_RESOURCE_FLAG_NONE, ED3D12Access::GenericRead, }, Name, EResourceAllocationStrategy::kPlacedResource, D3D12_DEFAULT_RESOURCE_PLACEMENT_ALIGNMENT, HeapSize, D3D12_SMALL_RESOURCE_PLACEMENT_ALIGNMENT, InTraceParentHeapId, ERHIPoolAllocationStrategy::Immediate, 0)
1961 Пустое тело функции.
```

<a id="sym-1266209"></a>

## FD3D12TextureAllocator::~FD3D12TextureAllocator

Source/Runtime/D3D12RHI/Private/D3D12Allocation.cpp, строка 1964 · function

```
FD3D12TextureAllocator::~FD3D12TextureAllocator()
```

AST · строки 1964–1966

```
1965 Пустое тело функции.
```

<a id="sym-1266210"></a>

## FD3D12TextureAllocator::AllocateTexture

Source/Runtime/D3D12RHI/Private/D3D12Allocation.cpp, строка 1968 · function

```
HRESULT FD3D12TextureAllocator::AllocateTexture(FD3D12ResourceDesc Desc,const D3D12_CLEAR_VALUE * ClearValue,FD3D12ResourceLocation & TextureLocation,ED3D12Access InInitialD3D12Access,ED3D12Access InDefaultD3D12Access,const TCHAR * Name)
```

AST · строки 1968–2029

```
1976 Объявляет — FD3D12Device* Device = GetParentDevice();
1977 Объявляет — FD3D12Adapter* Adapter = Device->GetParentAdapter();
1979 Объявляет — HRESULT hr = S_OK;
1980 Объявляет — FD3D12Resource* NewResource = nullptr;
1982 Вызывает TextureLocation.Clear()
1984 Объявляет — D3D12_RESOURCE_ALLOCATION_INFO Info = Device->GetResourceAllocationInfoUncached(Desc);
1986 Если (Info.SizeInBytes < D3D12_DEFAULT_RESOURCE_PLACEMENT_ALIGNMENT)
1988   Если (TryAllocate(Info.SizeInBytes, Info.Alignment, TextureLocation))
1990     Объявляет — FD3D12Heap* BackingHeap = ((FD3D12BuddyAllocator*)TextureLocation.GetAllocator())->GetBackingHeap();
1991     Объявляет — uint64 HeapOffset = TextureLocation.GetAllocator()->GetAllocationOffsetInBytes(TextureLocation.GetBuddyAllocatorPrivateData());
1993     Записывает в hr значение Adapter->CreatePlacedResource( Desc, BackingHeap, HeapOffset, InInitialD3D12Access, ED3D12ResourceStateMode::Default, InDefaultD3D12Access, ClearValue, &NewResource, Name, false)
2005     Вызывает TextureLocation.SetType(FD3D12ResourceLocation::ResourceLocationType::eSubAllocation)
2006     Вызывает TextureLocation.SetResource(NewResource)
2008     Возвращает hr
2013 Записывает в Desc.Alignment значение 0
2014 Объявляет — const D3D12_HEAP_PROPERTIES HeapProps = CD3DX12_HEAP_PROPERTIES(D3D12_HEAP_TYPE_DEFAULT, GetGPUMask().GetNative(), (uint32)GetVisibilityMask().GetNative());
2016 Записывает в hr значение Adapter->CreateCommittedResource( Desc, GetGPUMask(), HeapProps, InInitialD3D12Access, ClearValue, &NewResource, Name, false)
2026 Вызывает TextureLocation.AsStandAlone(NewResource, Info.SizeInBytes)
2028 Возвращает hr
```

<a id="sym-1266211"></a>

## FD3D12TextureAllocatorPool::FD3D12TextureAllocatorPool

Source/Runtime/D3D12RHI/Private/D3D12Allocation.cpp, строка 2031 · function

```
FD3D12TextureAllocatorPool::FD3D12TextureAllocatorPool(FD3D12Device * Device,FRHIGPUMask VisibilityNode)
```

Внешние ветви препроцессора по исходному тексту

```
#if USE_TEXTURE_POOL_ALLOCATOR → #else
```

AST · строки 2031–2036

```
2031 Инициализирует — : FD3D12DeviceChild(Device), FD3D12MultiNodeGPUObject(Device->GetGPUMask(), VisibilityNode), TraceHeapId(MemoryTrace_HeapSpec(EMemoryTraceRootHeap::VideoMemory, TEXT("Texture Allocator Pool"))), ReadOnlyTexturePool(Device, VisibilityNode, FString(L"Small Non-DS/RT Texture allocator"), TEXTURE_POOL_SIZE, D3D12_HEAP_FLAG_ALLOW_ONLY_NON_RT_DS_TEXTURES, TraceHeapId)
2036 Пустое тело функции.
```

<a id="sym-1266212"></a>

## FD3D12TextureAllocatorPool::AllocateTexture

Source/Runtime/D3D12RHI/Private/D3D12Allocation.cpp, строка 2038 · function

```
HRESULT FD3D12TextureAllocatorPool::AllocateTexture(FD3D12ResourceDesc Desc,const D3D12_CLEAR_VALUE * ClearValue,EPixelFormat UEFormat,FD3D12ResourceLocation & TextureLocation,ED3D12Access InInitialD3D12Access,ED3D12Access InDefaultD3D12Access,const TCHAR * Name)
```

Внешние ветви препроцессора по исходному тексту

```
#if USE_TEXTURE_POOL_ALLOCATOR → #else
```

AST · строки 2038–2073

```
2047 Если (FD3D12Texture::CanBe4KAligned(Desc, (EPixelFormat)UEFormat))
2049   Записывает в Desc.Alignment значение D3D12_SMALL_RESOURCE_PLACEMENT_ALIGNMENT
2050   Возвращает ReadOnlyTexturePool.AllocateTexture( Desc, ClearValue, TextureLocation, InInitialD3D12Access, InDefaultD3D12Access, Name)
2059 Объявляет — FD3D12Adapter* Adapter = GetParentDevice()->GetParentAdapter();
2060 Объявляет — FD3D12Resource* Resource = nullptr;
2062 Объявляет — const D3D12_HEAP_PROPERTIES HeapProps = CD3DX12_HEAP_PROPERTIES(D3D12_HEAP_TYPE_DEFAULT, GetGPUMask().GetNative(), GetVisibilityMask().GetNative());
2063 Объявляет — const D3D12_RESOURCE_ALLOCATION_INFO Info = GetParentDevice()->GetResourceAllocationInfoUncached(Desc);
2065 Объявляет — HRESULT hr = Adapter->CreateCommittedResource(Desc, GetGPUMask(), HeapProps, InInitialD3D12Access, ClearValue, &Resource, Name, false);
2067 Если (SUCCEEDED(hr))
2069   Вызывает TextureLocation.AsStandAlone(Resource, Info.SizeInBytes)
2072 Возвращает hr
```

<a id="sym-1266213"></a>

## FD3D12FastAllocator::FD3D12FastAllocator

Source/Runtime/D3D12RHI/Private/D3D12Allocation.cpp, строка 2080 · function

```
FD3D12FastAllocator::FD3D12FastAllocator(FD3D12Device * Parent,FRHIGPUMask VisibiltyMask,D3D12_HEAP_TYPE InHeapType,uint32 PageSize)
```

AST · строки 2080–2085

```
2081 Инициализирует — : FD3D12DeviceChild(Parent) , FD3D12MultiNodeGPUObject(Parent->GetGPUMask(), VisibiltyMask) , PagePool(Parent, VisibiltyMask, InHeapType, PageSize) , CurrentAllocatorPage(nullptr)
2085 Пустое тело функции.
```

<a id="sym-1266214"></a>

## FD3D12FastAllocator::FD3D12FastAllocator

Source/Runtime/D3D12RHI/Private/D3D12Allocation.cpp, строка 2087 · function

```
FD3D12FastAllocator::FD3D12FastAllocator(FD3D12Device * Parent,FRHIGPUMask VisibiltyMask,const D3D12_HEAP_PROPERTIES & InHeapProperties,uint32 PageSize)
```

AST · строки 2087–2092

```
2088 Инициализирует — : FD3D12DeviceChild(Parent) , FD3D12MultiNodeGPUObject(Parent->GetGPUMask(), VisibiltyMask) , PagePool(Parent, VisibiltyMask, InHeapProperties, PageSize) , CurrentAllocatorPage(nullptr)
2092 Пустое тело функции.
```

<a id="sym-1266215"></a>

## FD3D12FastAllocator::Allocate

Source/Runtime/D3D12RHI/Private/D3D12Allocation.cpp, строка 2094 · function

```
void * FD3D12FastAllocator::Allocate(uint32 Size,uint32 Alignment,class FD3D12ResourceLocation * ResourceLocation)
```

AST · строки 2094–2162

```
2097 Вызывает checkf(!ResourceLocation->IsValid(), TEXT("The supplied resource location already has a valid resource. You should Clear() it first or it may leak."))
2099 Если (Size > PagePool.GetPageSize())
2101   Объявляет — FD3D12Adapter* Adapter = GetParentDevice()->GetParentAdapter();
2104   Если (PagePool.GetHeapType() == D3D12_HEAP_TYPE_UPLOAD)
2106     Возвращает Adapter->GetUploadHeapAllocator(GetGPUMask().ToIndex()).AllocUploadResource(Size, Alignment, *ResourceLocation)
2110   Если (Alignment)
2112     Записывает в Alignment значение (D3D_BUFFER_ALIGNMENT % Alignment) == 0 ? 0 : Alignment
2115   Объявляет — FD3D12Resource* Resource = nullptr;
2116   Объявляет — FString ResourceName;
2117   Ветка препроцессора — #if NAME_OBJECTS
2118     Объявляет — static int64 ID = 0;
2119     Объявляет — const int64 UniqueID = FPlatformAtomics::InterlockedIncrement(&ID);
2120     Записывает в ResourceName значение FString::Printf(TEXT("Stand Alone Fast Allocation %lld"), UniqueID)
2122   Вызывает VERIFYD3D12RESULT(Adapter->CreateBuffer(PagePool.GetHeapType(), GetGPUMask(), GetVisibilityMask(), Size + Alignment, &Resource, *ResourceName))
2123   Вызывает ResourceLocation->AsStandAlone(Resource, Size + Alignment)
2125   Возвращает PagePool.IsCPUWritable() ? Resource->GetResourceBaseAddress() : nullptr
2127 Иначе
2129   Объявляет — FD3D12ScopeLock Lock(&CS);
2131   Объявляет — const uint32 Offset = (CurrentAllocatorPage) ? CurrentAllocatorPage->NextFastAllocOffset : 0;
2132   Объявляет — uint32 CurrentOffset = AlignArbitrary(Offset, Alignment);
2135   Если (CurrentAllocatorPage == nullptr || PagePool.GetPageSize() < CurrentOffset + Size)
2137     Если (CurrentAllocatorPage)
2139       Вызывает PagePool.ReturnFastAllocatorPage(CurrentAllocatorPage)
2141     Записывает в CurrentAllocatorPage значение PagePool.RequestFastAllocatorPage()
2143     Записывает в CurrentOffset значение AlignArbitrary(CurrentAllocatorPage->NextFastAllocOffset, Alignment)
2146   Вызывает check(PagePool.GetPageSize() - Size >= CurrentOffset)
2149   Вызывает ResourceLocation->AsFastAllocation(CurrentAllocatorPage->FastAllocBuffer.GetReference(), Size, CurrentAllocatorPage->FastAllocBuffer->GetGPUVirtualAddress(), CurrentAllocatorPage->FastAllocData, 0, CurrentOffset)
2156   Записывает в CurrentAllocatorPage->NextFastAllocOffset значение CurrentOffset + Size
2157   Вызывает CurrentAllocatorPage->UpdateFence()
2159   Вызывает check(ResourceLocation->GetMappedBaseAddress())
2160   Возвращает ResourceLocation->GetMappedBaseAddress()
```

<a id="sym-1266216"></a>

## FD3D12FastAllocator::CleanupPages

Source/Runtime/D3D12RHI/Private/D3D12Allocation.cpp, строка 2164 · function

```
void FD3D12FastAllocator::CleanupPages(uint64 FrameLag)
```

AST · строки 2164–2168

```
2166 Объявляет — FD3D12ScopeLock Lock(&CS);
2167 Вызывает PagePool.CleanupPages(FrameLag)
```

<a id="sym-1266217"></a>

## FD3D12FastAllocator::Destroy

Source/Runtime/D3D12RHI/Private/D3D12Allocation.cpp, строка 2170 · function

```
void FD3D12FastAllocator::Destroy()
```

AST · строки 2170–2180

```
2172 Объявляет — FD3D12ScopeLock Lock(&CS);
2173 Если (CurrentAllocatorPage)
2175   Вызывает PagePool.ReturnFastAllocatorPage(CurrentAllocatorPage)
2176   Записывает в CurrentAllocatorPage значение nullptr
2179 Вызывает PagePool.Destroy()
```

<a id="sym-1266218"></a>

## FD3D12FastAllocatorPagePool::FD3D12FastAllocatorPagePool

Source/Runtime/D3D12RHI/Private/D3D12Allocation.cpp, строка 2182 · function

```
FD3D12FastAllocatorPagePool::FD3D12FastAllocatorPagePool(FD3D12Device * Parent,FRHIGPUMask VisibiltyMask,D3D12_HEAP_TYPE InHeapType,uint32 Size)
```

AST · строки 2182–2187

```
2183 Инициализирует — : FD3D12DeviceChild(Parent) , FD3D12MultiNodeGPUObject(Parent->GetGPUMask(), VisibiltyMask) , PageSize(Size) , HeapProperties(CD3DX12_HEAP_PROPERTIES(InHeapType, Parent->GetGPUMask().GetNative(), VisibiltyMask.GetNative()))
2187 Пустое тело функции.
```

<a id="sym-1266219"></a>

## FD3D12FastAllocatorPagePool::FD3D12FastAllocatorPagePool

Source/Runtime/D3D12RHI/Private/D3D12Allocation.cpp, строка 2189 · function

```
FD3D12FastAllocatorPagePool::FD3D12FastAllocatorPagePool(FD3D12Device * Parent,FRHIGPUMask VisibiltyMask,const D3D12_HEAP_PROPERTIES & InHeapProperties,uint32 Size)
```

AST · строки 2189–2194

```
2190 Инициализирует — : FD3D12DeviceChild(Parent) , FD3D12MultiNodeGPUObject(Parent->GetGPUMask(), VisibiltyMask) , PageSize(Size) , HeapProperties(InHeapProperties)
2194 Пустое тело функции.
```

<a id="sym-1266220"></a>

## FD3D12FastAllocatorPagePool::RequestFastAllocatorPage

Source/Runtime/D3D12RHI/Private/D3D12Allocation.cpp, строка 2196 · function

```
FD3D12FastAllocatorPage * FD3D12FastAllocatorPagePool::RequestFastAllocatorPage()
```

AST · строки 2196–2235

```
2198 Объявляет — FD3D12Device* Device = GetParentDevice();
2199 Объявляет — FD3D12Adapter* Adapter = Device->GetParentAdapter();
2200 Объявляет — FD3D12ManualFence& Fence = Adapter->GetFrameFence();
2202 Объявляет — const uint64 CompletedFence = Fence.GetCompletedFenceValue(/* bUpdateCachedFenceValue */ true);
2204 Цикл — for (int32 Index = 0; Index < Pool.Num(); Index++)
2206   Объявляет — FD3D12FastAllocatorPage* Page = Pool[Index];
2209   Если (Page->FastAllocBuffer->GetRefCount() == 1 && Page->FrameFence <= CompletedFence)
2212     Вызывает Page->Reset()
2213     Вызывает Pool.RemoveAt(Index)
2214     Возвращает Page
2218 Объявляет — FD3D12FastAllocatorPage* Page = new FD3D12FastAllocatorPage(PageSize);
2220 Объявляет — const ED3D12Access InitialD3D12Access = DetermineInitialBufferD3D12Access(HeapProperties.Type, &HeapProperties);
2221 Вызывает VERIFYD3D12RESULT(Adapter->CreateBuffer( HeapProperties, GetGPUMask(), InitialD3D12Access, ED3D12ResourceStateMode::SingleState, InitialD3D12Access, PageSize, Page->FastAllocBuffer.GetInitReference(), TEXT("Fast Allocator Page")))
2230 Вызывает Page->FastAllocBuffer->DoNotDeferDelete()
2232 Записывает в Page->FastAllocData значение Page->FastAllocBuffer->Map()
2234 Возвращает Page
```

<a id="sym-1266221"></a>

## FD3D12FastAllocatorPage::~FD3D12FastAllocatorPage

Source/Runtime/D3D12RHI/Private/D3D12Allocation.cpp, строка 2237 · function

```
FD3D12FastAllocatorPage::~FD3D12FastAllocatorPage()
```

AST · строки 2237–2243

```
2239 Ветка препроцессора — #if UE_MEMORY_TRACE_ENABLED
2241   Вызывает MemoryTrace_Free(FastAllocBuffer->GetGPUVirtualAddress(), EMemoryTraceRootHeap::VideoMemory)
```

<a id="sym-1266222"></a>

## FD3D12FastAllocatorPage::UpdateFence

Source/Runtime/D3D12RHI/Private/D3D12Allocation.cpp, строка 2245 · function

```
void FD3D12FastAllocatorPage::UpdateFence()
```

AST · строки 2245–2252

```
2250 Объявляет — FD3D12Adapter* Adapter = FastAllocBuffer->GetParentDevice()->GetParentAdapter();
2251 Записывает в FrameFence значение FMath::Max(FrameFence, Adapter->GetFrameFence().GetNextFenceToSignal())
```

<a id="sym-1266223"></a>

## FD3D12FastAllocatorPagePool::ReturnFastAllocatorPage

Source/Runtime/D3D12RHI/Private/D3D12Allocation.cpp, строка 2254 · function

```
void FD3D12FastAllocatorPagePool::ReturnFastAllocatorPage(FD3D12FastAllocatorPage * Page)
```

AST · строки 2254–2260

```
2258 Вызывает Page->UpdateFence()
2259 Вызывает Pool.Add(Page)
```

<a id="sym-1266224"></a>

## FD3D12FastAllocatorPagePool::CleanupPages

Source/Runtime/D3D12RHI/Private/D3D12Allocation.cpp, строка 2262 · function

```
void FD3D12FastAllocatorPagePool::CleanupPages(uint64 FrameLag)
```

AST · строки 2262–2290

```
2264 Если (Pool.Num() <= GD3D12FastAllocatorMinPagesToRetain)
2266   Завершает вызов без значения
2269 Объявляет — FD3D12Adapter* Adapter = GetParentDevice()->GetParentAdapter();
2270 Объявляет — FD3D12ManualFence& FrameFence = Adapter->GetFrameFence();
2272 Объявляет — const uint64 CompletedFence = FrameFence.GetCompletedFenceValue(/* bUpdateCachedFenceValue */ true);
2275 Цикл — for (int32 Index = 0; Index < Pool.Num(); Index++)
2277   Объявляет — FD3D12FastAllocatorPage* Page = Pool[Index];
2280   Если (Page->FastAllocBuffer->GetRefCount() == 1 && Page->FrameFence + FrameLag <= CompletedFence)
2283     Вызывает Pool.RemoveAt(Index)
2284     Операция — delete(Page)
2287     Завершает вызов без значения
```

<a id="sym-1266225"></a>

## FD3D12FastAllocatorPagePool::Destroy

Source/Runtime/D3D12RHI/Private/D3D12Allocation.cpp, строка 2292 · function

```
void FD3D12FastAllocatorPagePool::Destroy()
```

AST · строки 2292–2305

```
2294 Цикл — for (int32 i = 0; i < Pool.Num(); i++)
2298   Объявляет — FD3D12FastAllocatorPage *Page = Pool[i];
2299   Операция — delete(Page)
2300   Записывает в Page значение nullptr
2304 Вызывает Pool.Empty()
```

<a id="sym-1266226"></a>

## FD3D12FastConstantAllocator::FD3D12FastConstantAllocator

Source/Runtime/D3D12RHI/Private/D3D12Allocation.cpp, строка 2307 · function

```
FD3D12FastConstantAllocator::FD3D12FastConstantAllocator(FD3D12Device * Parent,FRHIGPUMask VisibiltyMask)
```

AST · строки 2307–2315

```
2308 Инициализирует — : FD3D12DeviceChild(Parent) , FD3D12MultiNodeGPUObject(Parent->GetGPUMask(), VisibiltyMask) , UnderlyingResource(Parent) , Offset(GD3D12FastConstantAllocatorPageSize) // Initial offset is at end of page so that first Allocate() call triggers a page allocation , PageSize(GD3D12FastConstantAllocatorPageSize)
2314 Вызывает check(PageSize % D3D12_CONSTANT_BUFFER_DATA_PLACEMENT_ALIGNMENT == 0)
```

<a id="sym-1266227"></a>

## FD3D12FastConstantAllocator::Allocate

Source/Runtime/D3D12RHI/Private/D3D12Allocation.cpp, строка 2317 · function

```
void * FD3D12FastConstantAllocator::Allocate(uint32 Bytes,FD3D12ResourceLocation & OutLocation,FD3D12ConstantBufferView * OutCBView)
```

AST · строки 2317–2349

```
2319 Вызывает check(Bytes <= PageSize)
2321 Объявляет — const uint32 AlignedSize = Align(Bytes, D3D12_CONSTANT_BUFFER_DATA_PLACEMENT_ALIGNMENT);
2323 Если (Offset + AlignedSize > PageSize)
2325   Записывает в Offset значение 0
2327   Объявляет — FD3D12Device* Device = GetParentDevice();
2328   Объявляет — FD3D12Adapter* Adapter = Device->GetParentAdapter();
2330   Объявляет — FD3D12UploadHeapAllocator& Allocator = Adapter->GetUploadHeapAllocator(Device->GetGPUIndex());
2331   Вызывает Allocator.AllocFastConstantAllocationPage(PageSize, D3D12_CONSTANT_BUFFER_DATA_PLACEMENT_ALIGNMENT, UnderlyingResource)
2334 Вызывает OutLocation.AsFastAllocation(UnderlyingResource.GetResource(), AlignedSize, UnderlyingResource.GetGPUVirtualAddress(), UnderlyingResource.GetMappedBaseAddress(), UnderlyingResource.GetOffsetFromBaseOfResource(), // AllocUploadResource returns a suballocated resource where we're suballocating (again) from Offset)
2341 Если (OutCBView)
2343   Вызывает OutCBView->CreateView(&UnderlyingResource, Offset, AlignedSize)
2346 Обновляет Offset операцией += с AlignedSize
2348 Возвращает OutLocation.GetMappedBaseAddress()
```

<a id="sym-1266228"></a>

## FD3D12ResourceAllocator::FD3D12ResourceAllocator

Source/Runtime/D3D12RHI/Private/D3D12Allocation.h, строка 31 · prototype

```
FD3D12ResourceAllocator::FD3D12ResourceAllocator(FD3D12Device * ParentDevice,FRHIGPUMask VisibleNodes,const FD3D12ResourceInitConfig & InInitConfig,const FString & Name,uint32 MaxSizeForPooling)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266147)

<a id="sym-1266229"></a>

## FD3D12ResourceAllocator::~FD3D12ResourceAllocator

Source/Runtime/D3D12RHI/Private/D3D12Allocation.h, строка 36 · prototype

```
FD3D12ResourceAllocator::~FD3D12ResourceAllocator()
```

[Разбор связанной реализации](symbols-1267.md#sym-1266148)

<a id="sym-1266230"></a>

## FD3D12ResourceAllocator::GetInitConfig

Source/Runtime/D3D12RHI/Private/D3D12Allocation.h, строка 38 · function

```
const FD3D12ResourceInitConfig & FD3D12ResourceAllocator::GetInitConfig() const
```

Границы Ctags · строки 38–38

```
38 Возвращает InitConfig
```

<a id="sym-1266231"></a>

## FD3D12ResourceAllocator::GetMaximumAllocationSizeForPooling

Source/Runtime/D3D12RHI/Private/D3D12Allocation.h, строка 39 · function

```
const uint32 FD3D12ResourceAllocator::GetMaximumAllocationSizeForPooling() const
```

AST · строки 39–39

```
39 Возвращает MaximumAllocationSizeForPooling
```

<a id="sym-1266232"></a>

## FD3D12BuddyAllocator::FD3D12BuddyAllocator

Source/Runtime/D3D12RHI/Private/D3D12Allocation.h, строка 89 · prototype

```
FD3D12BuddyAllocator::FD3D12BuddyAllocator(FD3D12Device * ParentDevice,FRHIGPUMask VisibleNodes,const FD3D12ResourceInitConfig & InInitConfig,const FString & Name,EResourceAllocationStrategy InAllocationStrategy,uint32 MaxSizeForPooling,uint32 InMaxBlockSize,uint32 InMinBlockSize,HeapId InTraceParentHeapId)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266149)

<a id="sym-1266233"></a>

## FD3D12BuddyAllocator::TryAllocate

Source/Runtime/D3D12RHI/Private/D3D12Allocation.h, строка 99 · prototype

```
bool FD3D12BuddyAllocator::TryAllocate(uint32 SizeInBytes,uint32 Alignment,FD3D12ResourceLocation & ResourceLocation)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266155)

<a id="sym-1266234"></a>

## FD3D12BuddyAllocator::Deallocate

Source/Runtime/D3D12RHI/Private/D3D12Allocation.h, строка 101 · prototype

```
void FD3D12BuddyAllocator::Deallocate(FD3D12ResourceLocation & ResourceLocation)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266156)

<a id="sym-1266235"></a>

## FD3D12BuddyAllocator::Initialize

Source/Runtime/D3D12RHI/Private/D3D12Allocation.h, строка 103 · prototype

```
void FD3D12BuddyAllocator::Initialize()
```

[Разбор связанной реализации](symbols-1267.md#sym-1266150)

<a id="sym-1266236"></a>

## FD3D12BuddyAllocator::Destroy

Source/Runtime/D3D12RHI/Private/D3D12Allocation.h, строка 105 · prototype

```
void FD3D12BuddyAllocator::Destroy()
```

[Разбор связанной реализации](symbols-1267.md#sym-1266151)

<a id="sym-1266237"></a>

## FD3D12BuddyAllocator::CleanUpAllocations

Source/Runtime/D3D12RHI/Private/D3D12Allocation.h, строка 107 · prototype

```
void FD3D12BuddyAllocator::CleanUpAllocations()
```

[Разбор связанной реализации](symbols-1267.md#sym-1266158)

<a id="sym-1266238"></a>

## FD3D12BuddyAllocator::DumpAllocatorStats

Source/Runtime/D3D12RHI/Private/D3D12Allocation.h, строка 109 · prototype

```
void FD3D12BuddyAllocator::DumpAllocatorStats(class FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266160)

<a id="sym-1266239"></a>

## FD3D12BuddyAllocator::UpdateMemoryStats

Source/Runtime/D3D12RHI/Private/D3D12Allocation.h, строка 110 · prototype

```
void FD3D12BuddyAllocator::UpdateMemoryStats(uint32 & IOMemoryAllocated,uint32 & IOMemoryUsed,uint32 & IOMemoryFree,uint32 & IOAlignmentWaste,uint32 & IOAllocatedPageCount,uint32 & IOFullPageCount)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266161)

<a id="sym-1266240"></a>

## FD3D12BuddyAllocator::ReleaseAllResources

Source/Runtime/D3D12RHI/Private/D3D12Allocation.h, строка 112 · prototype

```
void FD3D12BuddyAllocator::ReleaseAllResources()
```

[Разбор связанной реализации](symbols-1267.md#sym-1266159)

<a id="sym-1266241"></a>

## FD3D12BuddyAllocator::Reset

Source/Runtime/D3D12RHI/Private/D3D12Allocation.h, строка 114 · prototype

```
void FD3D12BuddyAllocator::Reset()
```

[Разбор связанной реализации](symbols-1267.md#sym-1266163)

<a id="sym-1266242"></a>

## FD3D12BuddyAllocator::IsEmpty

Source/Runtime/D3D12RHI/Private/D3D12Allocation.h, строка 116 · function

```
bool FD3D12BuddyAllocator::IsEmpty()
```

AST · строки 116–119

```
118 Возвращает FreeBlocks[MaxOrder].Num() == 1
```

<a id="sym-1266243"></a>

## FD3D12BuddyAllocator::GetLastUsedFrameFence

Source/Runtime/D3D12RHI/Private/D3D12Allocation.h, строка 120 · function

```
uint64 FD3D12BuddyAllocator::GetLastUsedFrameFence() const
```

AST · строки 120–120

```
120 Возвращает LastUsedFrameFence
```

<a id="sym-1266244"></a>

## FD3D12BuddyAllocator::GetTotalSizeUsed

Source/Runtime/D3D12RHI/Private/D3D12Allocation.h, строка 122 · function

```
uint32 FD3D12BuddyAllocator::GetTotalSizeUsed() const
```

AST · строки 122–122

```
122 Возвращает TotalSizeUsed
```

<a id="sym-1266245"></a>

## FD3D12BuddyAllocator::GetAllocationOffsetInBytes

Source/Runtime/D3D12RHI/Private/D3D12Allocation.h, строка 123 · function

```
uint64 FD3D12BuddyAllocator::GetAllocationOffsetInBytes(const FD3D12BuddyAllocatorPrivateData & AllocatorPrivateData) const
```

AST · строки 123–123

```
123 Возвращает uint64(AllocatorPrivateData.Offset) * MinBlockSize
```

<a id="sym-1266246"></a>

## FD3D12BuddyAllocator::GetBackingHeap

Source/Runtime/D3D12RHI/Private/D3D12Allocation.h, строка 125 · function

```
FD3D12Heap * FD3D12BuddyAllocator::GetBackingHeap()
```

AST · строки 125–125

```
125 Вызывает check(AllocationStrategy == EResourceAllocationStrategy::kPlacedResource)
125 Возвращает BackingHeap.GetReference()
```

<a id="sym-1266247"></a>

## FD3D12BuddyAllocator::IsOwner

Source/Runtime/D3D12RHI/Private/D3D12Allocation.h, строка 127 · function

```
bool FD3D12BuddyAllocator::IsOwner(FD3D12ResourceLocation & ResourceLocation)
```

AST · строки 127–130

```
129 Возвращает ResourceLocation.GetAllocator() == (FD3D12BaseAllocatorType*)this
```

<a id="sym-1266248"></a>

## FD3D12BuddyAllocator::SizeToUnitSize

Source/Runtime/D3D12RHI/Private/D3D12Allocation.h, строка 162 · function

```
uint32 FD3D12BuddyAllocator::SizeToUnitSize(uint32 size) const
```

AST · строки 162–165

```
164 Возвращает (size + (MinBlockSize - 1)) / MinBlockSize
```

<a id="sym-1266249"></a>

## FD3D12BuddyAllocator::UnitSizeToOrder

Source/Runtime/D3D12RHI/Private/D3D12Allocation.h, строка 167 · function

```
uint32 FD3D12BuddyAllocator::UnitSizeToOrder(uint32 size) const
```

AST · строки 167–172

```
169 Объявляет — unsigned long Result;
170 Вызывает _BitScanReverse(&Result, size + size - 1)
171 Возвращает Result
```

<a id="sym-1266250"></a>

## FD3D12BuddyAllocator::GetBuddyOffset

Source/Runtime/D3D12RHI/Private/D3D12Allocation.h, строка 174 · function

```
uint32 FD3D12BuddyAllocator::GetBuddyOffset(const uint32 & offset,const uint32 & size)
```

AST · строки 174–177

```
176 Возвращает offset ^ size
```

<a id="sym-1266251"></a>

## FD3D12BuddyAllocator::OrderToUnitSize

Source/Runtime/D3D12RHI/Private/D3D12Allocation.h, строка 179 · function

```
uint32 FD3D12BuddyAllocator::OrderToUnitSize(uint32 order) const
```

AST · строки 179–179

```
179 Возвращает ((uint32)1) << order
```

<a id="sym-1266252"></a>

## FD3D12BuddyAllocator::AllocateBlock

Source/Runtime/D3D12RHI/Private/D3D12Allocation.h, строка 180 · prototype

```
uint32 FD3D12BuddyAllocator::AllocateBlock(uint32 order)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266152)

<a id="sym-1266253"></a>

## FD3D12BuddyAllocator::DeallocateBlock

Source/Runtime/D3D12RHI/Private/D3D12Allocation.h, строка 181 · prototype

```
void FD3D12BuddyAllocator::DeallocateBlock(uint32 offset,uint32 order)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266153)

<a id="sym-1266254"></a>

## FD3D12BuddyAllocator::CanAllocate

Source/Runtime/D3D12RHI/Private/D3D12Allocation.h, строка 183 · prototype

```
bool FD3D12BuddyAllocator::CanAllocate(uint32 size,uint32 alignment)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266162)

<a id="sym-1266255"></a>

## FD3D12BuddyAllocator::DeallocateInternal

Source/Runtime/D3D12RHI/Private/D3D12Allocation.h, строка 185 · prototype

```
void FD3D12BuddyAllocator::DeallocateInternal(RetiredBlock & Block)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266157)

<a id="sym-1266256"></a>

## FD3D12BuddyAllocator::Allocate

Source/Runtime/D3D12RHI/Private/D3D12Allocation.h, строка 187 · prototype

```
void FD3D12BuddyAllocator::Allocate(uint32 SizeInBytes,uint32 Alignment,FD3D12ResourceLocation & ResourceLocation)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266154)

<a id="sym-1266257"></a>

## FD3D12MultiBuddyAllocator::FD3D12MultiBuddyAllocator

Source/Runtime/D3D12RHI/Private/D3D12Allocation.h, строка 201 · prototype

```
FD3D12MultiBuddyAllocator::FD3D12MultiBuddyAllocator(FD3D12Device * ParentDevice,FRHIGPUMask VisibleNodes,const FD3D12ResourceInitConfig & InInitConfig,const FString & Name,EResourceAllocationStrategy InAllocationStrategy,uint32 InMaxAllocationSize,uint32 InDefaultPoolSize,uint32 InMinBlockSize,HeapId InTraceParentHeapId,ERHIPoolAllocationStrategy InPoolAllocationStrategy,uint16 InOverFlowPoolsCount)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266164)

<a id="sym-1266258"></a>

## FD3D12MultiBuddyAllocator::~FD3D12MultiBuddyAllocator

Source/Runtime/D3D12RHI/Private/D3D12Allocation.h, строка 212 · prototype

```
FD3D12MultiBuddyAllocator::~FD3D12MultiBuddyAllocator()
```

[Разбор связанной реализации](symbols-1267.md#sym-1266165)

<a id="sym-1266259"></a>

## FD3D12MultiBuddyAllocator::GetAllocationStrategy

Source/Runtime/D3D12RHI/Private/D3D12Allocation.h, строка 214 · function

```
const EResourceAllocationStrategy FD3D12MultiBuddyAllocator::GetAllocationStrategy() const
```

AST · строки 214–214

```
214 Возвращает AllocationStrategy
```

<a id="sym-1266260"></a>

## FD3D12MultiBuddyAllocator::TryAllocate

Source/Runtime/D3D12RHI/Private/D3D12Allocation.h, строка 216 · prototype

```
bool FD3D12MultiBuddyAllocator::TryAllocate(uint32 SizeInBytes,uint32 Alignment,FD3D12ResourceLocation & ResourceLocation)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266166)

<a id="sym-1266261"></a>

## FD3D12MultiBuddyAllocator::Deallocate

Source/Runtime/D3D12RHI/Private/D3D12Allocation.h, строка 218 · prototype

```
void FD3D12MultiBuddyAllocator::Deallocate(FD3D12ResourceLocation & ResourceLocation)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266168)

<a id="sym-1266262"></a>

## FD3D12MultiBuddyAllocator::Initialize

Source/Runtime/D3D12RHI/Private/D3D12Allocation.h, строка 220 · prototype

```
void FD3D12MultiBuddyAllocator::Initialize()
```

[Разбор связанной реализации](symbols-1267.md#sym-1266171)

<a id="sym-1266263"></a>

## FD3D12MultiBuddyAllocator::Destroy

Source/Runtime/D3D12RHI/Private/D3D12Allocation.h, строка 222 · prototype

```
void FD3D12MultiBuddyAllocator::Destroy()
```

[Разбор связанной реализации](symbols-1267.md#sym-1266173)

<a id="sym-1266264"></a>

## FD3D12MultiBuddyAllocator::CleanUpAllocations

Source/Runtime/D3D12RHI/Private/D3D12Allocation.h, строка 224 · prototype

```
void FD3D12MultiBuddyAllocator::CleanUpAllocations(uint64 InFrameLag)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266174)

<a id="sym-1266265"></a>

## FD3D12MultiBuddyAllocator::DumpAllocatorStats

Source/Runtime/D3D12RHI/Private/D3D12Allocation.h, строка 226 · prototype

```
void FD3D12MultiBuddyAllocator::DumpAllocatorStats(class FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266175)

<a id="sym-1266266"></a>

## FD3D12MultiBuddyAllocator::UpdateMemoryStats

Source/Runtime/D3D12RHI/Private/D3D12Allocation.h, строка 227 · prototype

```
void FD3D12MultiBuddyAllocator::UpdateMemoryStats(uint32 & IOMemoryAllocated,uint32 & IOMemoryUsed,uint32 & IOMemoryFree,uint32 & IOAlignmentWaste,uint32 & IOAllocatedPageCount,uint32 & IOFullPageCount)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266176)

<a id="sym-1266267"></a>

## FD3D12MultiBuddyAllocator::ReleaseAllResources

Source/Runtime/D3D12RHI/Private/D3D12Allocation.h, строка 229 · prototype

```
void FD3D12MultiBuddyAllocator::ReleaseAllResources()
```

[Разбор связанной реализации](symbols-1267.md#sym-1266177)

<a id="sym-1266268"></a>

## FD3D12MultiBuddyAllocator::Reset

Source/Runtime/D3D12RHI/Private/D3D12Allocation.h, строка 231 · prototype

```
void FD3D12MultiBuddyAllocator::Reset()
```

[Разбор связанной реализации](symbols-1267.md#sym-1266178)

<a id="sym-1266269"></a>

## FD3D12MultiBuddyAllocator::CreateNewAllocator

Source/Runtime/D3D12RHI/Private/D3D12Allocation.h, строка 234 · prototype

```
FD3D12BuddyAllocator * FD3D12MultiBuddyAllocator::CreateNewAllocator(uint32 InMinSizeInBytes)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266169)

<a id="sym-1266270"></a>

## FD3D12MultiBuddyAllocator::NewAllocatorAsyncAllocate

Source/Runtime/D3D12RHI/Private/D3D12Allocation.h, строка 235 · prototype

```
void FD3D12MultiBuddyAllocator::NewAllocatorAsyncAllocate()
```

[Разбор связанной реализации](symbols-1267.md#sym-1266170)

<a id="sym-1266271"></a>

## FD3D12UploadHeapAllocator::FD3D12UploadHeapAllocator

Source/Runtime/D3D12RHI/Private/D3D12Allocation.h, строка 262 · prototype

```
FD3D12UploadHeapAllocator::FD3D12UploadHeapAllocator(FD3D12Adapter * InParent,FD3D12Device * InParentDevice,const FString & InName)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266179)

<a id="sym-1266272"></a>

## FD3D12UploadHeapAllocator::Init

Source/Runtime/D3D12RHI/Private/D3D12Allocation.h, строка 264 · prototype

```
void FD3D12UploadHeapAllocator::Init()
```

[Разбор связанной реализации](symbols-1267.md#sym-1266180)

<a id="sym-1266273"></a>

## FD3D12UploadHeapAllocator::Destroy

Source/Runtime/D3D12RHI/Private/D3D12Allocation.h, строка 265 · prototype

```
void FD3D12UploadHeapAllocator::Destroy()
```

[Разбор связанной реализации](symbols-1267.md#sym-1266181)

<a id="sym-1266274"></a>

## FD3D12UploadHeapAllocator::AllocUploadResource

Source/Runtime/D3D12RHI/Private/D3D12Allocation.h, строка 268 · prototype

```
void * FD3D12UploadHeapAllocator::AllocUploadResource(uint32 InSize,uint32 InAlignment,FD3D12ResourceLocation & ResourceLocation)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266182)

Комментарий исходника

```
Allocates <size> bytes from the end of an available resource heap.
```

<a id="sym-1266275"></a>

## FD3D12UploadHeapAllocator::AllocFastConstantAllocationPage

Source/Runtime/D3D12RHI/Private/D3D12Allocation.h, строка 269 · prototype

```
void * FD3D12UploadHeapAllocator::AllocFastConstantAllocationPage(uint32 InSize,uint32 InAlignment,FD3D12ResourceLocation & ResourceLocation)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266183)

<a id="sym-1266276"></a>

## FD3D12UploadHeapAllocator::CleanUpAllocations

Source/Runtime/D3D12RHI/Private/D3D12Allocation.h, строка 271 · prototype

```
void FD3D12UploadHeapAllocator::CleanUpAllocations(uint64 InFrameLag)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266184)

<a id="sym-1266277"></a>

## FD3D12UploadHeapAllocator::UpdateMemoryStats

Source/Runtime/D3D12RHI/Private/D3D12Allocation.h, строка 272 · prototype

```
void FD3D12UploadHeapAllocator::UpdateMemoryStats()
```

[Разбор связанной реализации](symbols-1267.md#sym-1266185)

<a id="sym-1266278"></a>

## FD3D12DefaultBufferPool::FD3D12DefaultBufferPool

Source/Runtime/D3D12RHI/Private/D3D12Allocation.h, строка 292 · prototype

```
FD3D12DefaultBufferPool::FD3D12DefaultBufferPool(FD3D12Device * InParent,FD3D12MultiBuddyAllocator * InAllocator)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266188)

<a id="sym-1266279"></a>

## FD3D12DefaultBufferPool::~FD3D12DefaultBufferPool

Source/Runtime/D3D12RHI/Private/D3D12Allocation.h, строка 293 · function

```
FD3D12DefaultBufferPool::~FD3D12DefaultBufferPool()
```

AST · строки 293–293

```
293 Операция — delete Allocator
```

<a id="sym-1266280"></a>

## FD3D12DefaultBufferPool::SupportsAllocation

Source/Runtime/D3D12RHI/Private/D3D12Allocation.h, строка 295 · prototype

```
bool FD3D12DefaultBufferPool::SupportsAllocation(D3D12_HEAP_TYPE InHeapType,D3D12_RESOURCE_FLAGS InResourceFlags,EBufferUsageFlags InBufferUsage,ED3D12ResourceStateMode InResourceStateMode,uint32 Alignment) const
```

[Разбор связанной реализации](symbols-1267.md#sym-1266189)

<a id="sym-1266281"></a>

## FD3D12DefaultBufferPool::AllocDefaultResource

Source/Runtime/D3D12RHI/Private/D3D12Allocation.h, строка 296 · prototype

```
void FD3D12DefaultBufferPool::AllocDefaultResource(D3D12_HEAP_TYPE InHeapType,const D3D12_RESOURCE_DESC & InDesc,EBufferUsageFlags InBufferUsage,ED3D12ResourceStateMode InResourceStateMode,ED3D12Access InCreateD3D12Access,uint32 InAlignment,const TCHAR * InName,FD3D12ResourceLocation & ResourceLocation)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266191)

<a id="sym-1266282"></a>

## FD3D12DefaultBufferPool::CleanUpAllocations

Source/Runtime/D3D12RHI/Private/D3D12Allocation.h, строка 305 · prototype

```
void FD3D12DefaultBufferPool::CleanUpAllocations(uint64 InFrameLag)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266190)

<a id="sym-1266283"></a>

## FD3D12DefaultBufferPool::UpdateMemoryStats

Source/Runtime/D3D12RHI/Private/D3D12Allocation.h, строка 306 · prototype

```
void FD3D12DefaultBufferPool::UpdateMemoryStats(uint32 & IOMemoryAllocated,uint32 & IOMemoryUsed,uint32 & IOMemoryFree,uint32 & IOMemoryEndFree,uint32 & IOAlignmentWaste,uint32 & IOAllocatedPageCount,uint32 & IOFullPageCount)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266192)

<a id="sym-1266284"></a>

## FD3D12DefaultBufferPool::GetResourceAllocatorInitConfig

Source/Runtime/D3D12RHI/Private/D3D12Allocation.h, строка 308 · prototype

```
FD3D12ResourceInitConfig FD3D12DefaultBufferPool::GetResourceAllocatorInitConfig(D3D12_HEAP_TYPE InHeapType,D3D12_RESOURCE_FLAGS InResourceFlags,EBufferUsageFlags InBufferUsage)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266186)

<a id="sym-1266285"></a>

## FD3D12DefaultBufferPool::GetResourceAllocationStrategy

Source/Runtime/D3D12RHI/Private/D3D12Allocation.h, строка 309 · prototype

```
EResourceAllocationStrategy FD3D12DefaultBufferPool::GetResourceAllocationStrategy(D3D12_RESOURCE_FLAGS InResourceFlags,ED3D12ResourceStateMode InResourceStateMode,uint32 Alignment)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266187)

<a id="sym-1266286"></a>

## FD3D12DefaultBufferAllocator::FD3D12DefaultBufferAllocator

Source/Runtime/D3D12RHI/Private/D3D12Allocation.h, строка 326 · prototype

```
FD3D12DefaultBufferAllocator::FD3D12DefaultBufferAllocator(FD3D12Device * InParent,FRHIGPUMask VisibleNodes)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266193)

<a id="sym-1266287"></a>

## FD3D12DefaultBufferAllocator::AllocDefaultResource

Source/Runtime/D3D12RHI/Private/D3D12Allocation.h, строка 329 · prototype

```
void FD3D12DefaultBufferAllocator::AllocDefaultResource(D3D12_HEAP_TYPE InHeapType,const D3D12_RESOURCE_DESC & pDesc,EBufferUsageFlags InBufferUsage,ED3D12ResourceStateMode InResourceStateMode,ED3D12Access InCreateD3D12Access,FD3D12ResourceLocation & ResourceLocation,uint32 Alignment,const TCHAR * Name)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266197)

Комментарий исходника

```
Grab a buffer from the available buffers or create a new buffer if none are available
```

<a id="sym-1266288"></a>

## FD3D12DefaultBufferAllocator::FreeDefaultBufferPools

Source/Runtime/D3D12RHI/Private/D3D12Allocation.h, строка 339 · prototype

```
void FD3D12DefaultBufferAllocator::FreeDefaultBufferPools()
```

[Разбор связанной реализации](symbols-1267.md#sym-1266198)

<a id="sym-1266289"></a>

## FD3D12DefaultBufferAllocator::BeginFrame

Source/Runtime/D3D12RHI/Private/D3D12Allocation.h, строка 340 · prototype

```
void FD3D12DefaultBufferAllocator::BeginFrame(FD3D12ContextArray const & Contexts)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266199)

<a id="sym-1266290"></a>

## FD3D12DefaultBufferAllocator::CleanupFreeBlocks

Source/Runtime/D3D12RHI/Private/D3D12Allocation.h, строка 341 · prototype

```
void FD3D12DefaultBufferAllocator::CleanupFreeBlocks(uint64 InFrameLag)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266200)

<a id="sym-1266291"></a>

## FD3D12DefaultBufferAllocator::UpdateMemoryStats

Source/Runtime/D3D12RHI/Private/D3D12Allocation.h, строка 342 · prototype

```
void FD3D12DefaultBufferAllocator::UpdateMemoryStats()
```

[Разбор связанной реализации](symbols-1267.md#sym-1266201)

<a id="sym-1266292"></a>

## FD3D12DefaultBufferAllocator::IsPlacedResource

Source/Runtime/D3D12RHI/Private/D3D12Allocation.h, строка 344 · prototype

```
bool FD3D12DefaultBufferAllocator::IsPlacedResource(D3D12_RESOURCE_FLAGS InResourceFlags,ED3D12ResourceStateMode InResourceStateMode,uint32 Alignment)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266195)

<a id="sym-1266293"></a>

## FD3D12DefaultBufferAllocator::GetDefaultInitialD3D12Access

Source/Runtime/D3D12RHI/Private/D3D12Allocation.h, строка 345 · prototype

```
ED3D12Access FD3D12DefaultBufferAllocator::GetDefaultInitialD3D12Access(D3D12_HEAP_TYPE InHeapType,EBufferUsageFlags InBufferFlags,ED3D12ResourceStateMode InResourceStateMode)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266196)

<a id="sym-1266294"></a>

## FD3D12DefaultBufferAllocator::CreateBufferPool

Source/Runtime/D3D12RHI/Private/D3D12Allocation.h, строка 349 · prototype

```
FD3D12BufferPool * FD3D12DefaultBufferAllocator::CreateBufferPool(D3D12_HEAP_TYPE InHeapType,D3D12_RESOURCE_FLAGS InResourceFlags,EBufferUsageFlags InBufferUsage,ED3D12ResourceStateMode InResourceStateMode,uint32 Alignment)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266194)

<a id="sym-1266295"></a>

## FD3D12FastAllocatorPage::FD3D12FastAllocatorPage

Source/Runtime/D3D12RHI/Private/D3D12Allocation.h, строка 362 · function

```
FD3D12FastAllocatorPage::FD3D12FastAllocatorPage()
```

AST · строки 362–366

```
363 Инициализирует — : PageSize(0) , NextFastAllocOffset(0) , FastAllocData(nullptr) , FrameFence(0)
366 Пустое тело функции.
```

<a id="sym-1266296"></a>

## FD3D12FastAllocatorPage::FD3D12FastAllocatorPage

Source/Runtime/D3D12RHI/Private/D3D12Allocation.h, строка 368 · function

```
FD3D12FastAllocatorPage::FD3D12FastAllocatorPage(uint32 Size)
```

AST · строки 368–372

```
369 Инициализирует — : PageSize(Size) , NextFastAllocOffset(0) , FastAllocData(nullptr) , FrameFence(0)
372 Пустое тело функции.
```

<a id="sym-1266297"></a>

## FD3D12FastAllocatorPage::~FD3D12FastAllocatorPage

Source/Runtime/D3D12RHI/Private/D3D12Allocation.h, строка 374 · prototype

```
FD3D12FastAllocatorPage::~FD3D12FastAllocatorPage()
```

[Разбор связанной реализации](symbols-1267.md#sym-1266221)

<a id="sym-1266298"></a>

## FD3D12FastAllocatorPage::Reset

Source/Runtime/D3D12RHI/Private/D3D12Allocation.h, строка 376 · function

```
void FD3D12FastAllocatorPage::Reset()
```

AST · строки 376–380

```
378 Записывает в NextFastAllocOffset значение 0
379 Записывает в FrameFence значение 0
```

<a id="sym-1266299"></a>

## FD3D12FastAllocatorPage::UpdateFence

Source/Runtime/D3D12RHI/Private/D3D12Allocation.h, строка 382 · prototype

```
void FD3D12FastAllocatorPage::UpdateFence()
```

[Разбор связанной реализации](symbols-1267.md#sym-1266222)

<a id="sym-1266300"></a>

## FD3D12FastAllocatorPagePool::FD3D12FastAllocatorPagePool

Source/Runtime/D3D12RHI/Private/D3D12Allocation.h, строка 394 · prototype

```
FD3D12FastAllocatorPagePool::FD3D12FastAllocatorPagePool(FD3D12Device * Parent,FRHIGPUMask VisibiltyMask,D3D12_HEAP_TYPE InHeapType,uint32 Size)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266218)

<a id="sym-1266301"></a>

## FD3D12FastAllocatorPagePool::FD3D12FastAllocatorPagePool

Source/Runtime/D3D12RHI/Private/D3D12Allocation.h, строка 396 · prototype

```
FD3D12FastAllocatorPagePool::FD3D12FastAllocatorPagePool(FD3D12Device * Parent,FRHIGPUMask VisibiltyMask,const D3D12_HEAP_PROPERTIES & InHeapProperties,uint32 Size)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266219)

<a id="sym-1266302"></a>

## FD3D12FastAllocatorPagePool::RequestFastAllocatorPage

Source/Runtime/D3D12RHI/Private/D3D12Allocation.h, строка 398 · prototype

```
FD3D12FastAllocatorPage * FD3D12FastAllocatorPagePool::RequestFastAllocatorPage()
```

[Разбор связанной реализации](symbols-1267.md#sym-1266220)

<a id="sym-1266303"></a>

## FD3D12FastAllocatorPagePool::ReturnFastAllocatorPage

Source/Runtime/D3D12RHI/Private/D3D12Allocation.h, строка 399 · prototype

```
void FD3D12FastAllocatorPagePool::ReturnFastAllocatorPage(FD3D12FastAllocatorPage * Page)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266223)

<a id="sym-1266304"></a>

## FD3D12FastAllocatorPagePool::CleanupPages

Source/Runtime/D3D12RHI/Private/D3D12Allocation.h, строка 400 · prototype

```
void FD3D12FastAllocatorPagePool::CleanupPages(uint64 FrameLag)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266224)

<a id="sym-1266305"></a>

## FD3D12FastAllocatorPagePool::GetPageSize

Source/Runtime/D3D12RHI/Private/D3D12Allocation.h, строка 402 · function

```
uint32 FD3D12FastAllocatorPagePool::GetPageSize() const
```

AST · строки 402–402

```
402 Возвращает PageSize
```

<a id="sym-1266306"></a>

## FD3D12FastAllocatorPagePool::GetHeapType

Source/Runtime/D3D12RHI/Private/D3D12Allocation.h, строка 404 · function

```
D3D12_HEAP_TYPE FD3D12FastAllocatorPagePool::GetHeapType() const
```

AST · строки 404–404

```
404 Возвращает HeapProperties.Type
```

<a id="sym-1266307"></a>

## FD3D12FastAllocatorPagePool::IsCPUWritable

Source/Runtime/D3D12RHI/Private/D3D12Allocation.h, строка 405 · function

```
bool FD3D12FastAllocatorPagePool::IsCPUWritable() const
```

AST · строки 405–405

```
405 Возвращает ::IsCPUWritable(GetHeapType(), &HeapProperties)
```

<a id="sym-1266308"></a>

## FD3D12FastAllocatorPagePool::Destroy

Source/Runtime/D3D12RHI/Private/D3D12Allocation.h, строка 407 · prototype

```
void FD3D12FastAllocatorPagePool::Destroy()
```

[Разбор связанной реализации](symbols-1267.md#sym-1266225)

<a id="sym-1266309"></a>

## FD3D12FastAllocator::FD3D12FastAllocator

Source/Runtime/D3D12RHI/Private/D3D12Allocation.h, строка 420 · prototype

```
FD3D12FastAllocator::FD3D12FastAllocator(FD3D12Device * Parent,FRHIGPUMask VisibiltyMask,D3D12_HEAP_TYPE InHeapType,uint32 PageSize)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266213)

<a id="sym-1266310"></a>

## FD3D12FastAllocator::FD3D12FastAllocator

Source/Runtime/D3D12RHI/Private/D3D12Allocation.h, строка 421 · prototype

```
FD3D12FastAllocator::FD3D12FastAllocator(FD3D12Device * Parent,FRHIGPUMask VisibiltyMask,const D3D12_HEAP_PROPERTIES & InHeapProperties,uint32 PageSize)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266214)

<a id="sym-1266311"></a>

## FD3D12FastAllocator::Allocate

Source/Runtime/D3D12RHI/Private/D3D12Allocation.h, строка 423 · prototype

```
void * FD3D12FastAllocator::Allocate(uint32 Size,uint32 Alignment,class FD3D12ResourceLocation * ResourceLocation)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266215)

<a id="sym-1266312"></a>

## FD3D12FastAllocator::Destroy

Source/Runtime/D3D12RHI/Private/D3D12Allocation.h, строка 424 · prototype

```
void FD3D12FastAllocator::Destroy()
```

[Разбор связанной реализации](symbols-1267.md#sym-1266217)

<a id="sym-1266313"></a>

## FD3D12FastAllocator::CleanupPages

Source/Runtime/D3D12RHI/Private/D3D12Allocation.h, строка 426 · prototype

```
void FD3D12FastAllocator::CleanupPages(uint64 FrameLag)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266216)

<a id="sym-1266314"></a>

## FD3D12FastConstantAllocator::FD3D12FastConstantAllocator

Source/Runtime/D3D12RHI/Private/D3D12Allocation.h, строка 439 · prototype

```
FD3D12FastConstantAllocator::FD3D12FastConstantAllocator(FD3D12Device * Parent,FRHIGPUMask VisibiltyMask)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266226)

<a id="sym-1266315"></a>

## FD3D12FastConstantAllocator::Allocate

Source/Runtime/D3D12RHI/Private/D3D12Allocation.h, строка 441 · prototype

```
void * FD3D12FastConstantAllocator::Allocate(uint32 Bytes,class FD3D12ResourceLocation & OutLocation,FD3D12ConstantBufferView * OutCBView)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266227)

<a id="sym-1266316"></a>

## FD3D12FastConstantAllocator::ClearResource

Source/Runtime/D3D12RHI/Private/D3D12Allocation.h, строка 442 · function

```
void FD3D12FastConstantAllocator::ClearResource()
```

Передаёт управление UnderlyingResource.Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 442–442

```
442 Вызывает UnderlyingResource.Clear()
```

<a id="sym-1266317"></a>

## FD3D12TextureAllocatorPool::FD3D12TextureAllocatorPool

Source/Runtime/D3D12RHI/Private/D3D12Allocation.h, строка 459 · prototype

```
FD3D12TextureAllocatorPool::FD3D12TextureAllocatorPool(FD3D12Device * Device,FRHIGPUMask VisibilityNode)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1267.md#sym-1266202) · [вариант 2](symbols-1267.md#sym-1266211)

<a id="sym-1266318"></a>

## FD3D12TextureAllocatorPool::AllocateTexture

Source/Runtime/D3D12RHI/Private/D3D12Allocation.h, строка 461 · prototype

```
HRESULT FD3D12TextureAllocatorPool::AllocateTexture(FD3D12ResourceDesc Desc,const D3D12_CLEAR_VALUE * ClearValue,EPixelFormat UEFormat,FD3D12ResourceLocation & TextureLocation,ED3D12Access InInitialD3D12Access,ED3D12Access InDefaultD3D12Access,const TCHAR * Name)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1267.md#sym-1266204) · [вариант 2](symbols-1267.md#sym-1266212)

<a id="sym-1266319"></a>

## FD3D12TextureAllocatorPool::BeginFrame

Source/Runtime/D3D12RHI/Private/D3D12Allocation.h, строка 470 · prototype

```
void FD3D12TextureAllocatorPool::BeginFrame(FD3D12ContextArray const & Contexts)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266205)

<a id="sym-1266320"></a>

## FD3D12TextureAllocatorPool::CleanUpAllocations

Source/Runtime/D3D12RHI/Private/D3D12Allocation.h, строка 471 · prototype

```
void FD3D12TextureAllocatorPool::CleanUpAllocations()
```

[Разбор связанной реализации](symbols-1267.md#sym-1266206)

<a id="sym-1266321"></a>

## FD3D12TextureAllocatorPool::Destroy

Source/Runtime/D3D12RHI/Private/D3D12Allocation.h, строка 472 · prototype

```
void FD3D12TextureAllocatorPool::Destroy()
```

[Разбор связанной реализации](symbols-1267.md#sym-1266203)

<a id="sym-1266322"></a>

## FD3D12TextureAllocatorPool::GetMemoryStats

Source/Runtime/D3D12RHI/Private/D3D12Allocation.h, строка 473 · prototype

```
bool FD3D12TextureAllocatorPool::GetMemoryStats(uint64 & OutTotalAllocated,uint64 & OutTotalUnused) const
```

[Разбор связанной реализации](symbols-1267.md#sym-1266207)

<a id="sym-1266323"></a>

## FD3D12TextureAllocator::FD3D12TextureAllocator

Source/Runtime/D3D12RHI/Private/D3D12Allocation.h, строка 493 · prototype

```
FD3D12TextureAllocator::FD3D12TextureAllocator(FD3D12Device * Device,FRHIGPUMask VisibleNodes,const FString & Name,uint32 HeapSize,D3D12_HEAP_FLAGS Flags,HeapId InTraceParentHeapId)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266208)

<a id="sym-1266324"></a>

## FD3D12TextureAllocator::~FD3D12TextureAllocator

Source/Runtime/D3D12RHI/Private/D3D12Allocation.h, строка 495 · prototype

```
FD3D12TextureAllocator::~FD3D12TextureAllocator()
```

[Разбор связанной реализации](symbols-1267.md#sym-1266209)

<a id="sym-1266325"></a>

## FD3D12TextureAllocator::AllocateTexture

Source/Runtime/D3D12RHI/Private/D3D12Allocation.h, строка 497 · prototype

```
HRESULT FD3D12TextureAllocator::AllocateTexture(FD3D12ResourceDesc Desc,const D3D12_CLEAR_VALUE * ClearValue,FD3D12ResourceLocation & TextureLocation,ED3D12Access InInitialD3D12Access,ED3D12Access InDefaultD3D12Access,const TCHAR * Name)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266210)

<a id="sym-1266326"></a>

## FD3D12TextureAllocatorPool::FD3D12TextureAllocatorPool

Source/Runtime/D3D12RHI/Private/D3D12Allocation.h, строка 509 · prototype

```
FD3D12TextureAllocatorPool::FD3D12TextureAllocatorPool(FD3D12Device * Device,FRHIGPUMask VisibilityNode)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1267.md#sym-1266202) · [вариант 2](symbols-1267.md#sym-1266211)

<a id="sym-1266327"></a>

## FD3D12TextureAllocatorPool::AllocateTexture

Source/Runtime/D3D12RHI/Private/D3D12Allocation.h, строка 511 · prototype

```
HRESULT FD3D12TextureAllocatorPool::AllocateTexture(FD3D12ResourceDesc Desc,const D3D12_CLEAR_VALUE * ClearValue,EPixelFormat UEFormat,FD3D12ResourceLocation & TextureLocation,ED3D12Access InInitialD3D12Access,ED3D12Access InDefaultD3D12Access,const TCHAR * Name)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1267.md#sym-1266204) · [вариант 2](symbols-1267.md#sym-1266212)

<a id="sym-1266328"></a>

## FD3D12TextureAllocatorPool::BeginFrame

Source/Runtime/D3D12RHI/Private/D3D12Allocation.h, строка 520 · function

```
void FD3D12TextureAllocatorPool::BeginFrame(FD3D12ContextArray const & Contexts)
```

AST · строки 520–520

```
520 Пустое тело функции.
```

<a id="sym-1266329"></a>

## FD3D12TextureAllocatorPool::CleanUpAllocations

Source/Runtime/D3D12RHI/Private/D3D12Allocation.h, строка 521 · function

```
void FD3D12TextureAllocatorPool::CleanUpAllocations()
```

Передаёт управление ReadOnlyTexturePool.CleanUpAllocations с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 521–521

```
521 Вызывает ReadOnlyTexturePool.CleanUpAllocations(0)
```

<a id="sym-1266330"></a>

## FD3D12TextureAllocatorPool::Destroy

Source/Runtime/D3D12RHI/Private/D3D12Allocation.h, строка 523 · function

```
void FD3D12TextureAllocatorPool::Destroy()
```

Передаёт управление ReadOnlyTexturePool.Destroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 523–523

```
523 Вызывает ReadOnlyTexturePool.Destroy()
```

<a id="sym-1266331"></a>

## FD3D12TextureAllocatorPool::GetMemoryStats

Source/Runtime/D3D12RHI/Private/D3D12Allocation.h, строка 524 · function

```
bool FD3D12TextureAllocatorPool::GetMemoryStats(uint64 & OutTotalAllocated,uint64 & OutTotalUnused) const
```

AST · строки 524–524

```
524 Записывает в OutTotalAllocated значение 0
524 Записывает в OutTotalUnused значение 0
524 Возвращает false
```

<a id="sym-1266332"></a>

## TD3D12BarriersFactory::CreateBarriersForAdapter

Source/Runtime/D3D12RHI/Private/D3D12BarriersFactory.h, строка 155 · function

```
BarriersForAdapterType * TD3D12BarriersFactory::CreateBarriersForAdapter(ED3D12BarrierImplementationType PreferredType)
```

AST · строки 155–159

```
158 Возвращает CreateBarriersInternal<EComponentType::Adapter, TFactoryEntries...>(PreferredType)
```

<a id="sym-1266333"></a>

## TD3D12BarriersFactory::CreateBarriersForContext

Source/Runtime/D3D12RHI/Private/D3D12BarriersFactory.h, строка 162 · function

```
BarriersForContextType * TD3D12BarriersFactory::CreateBarriersForContext(ED3D12BarrierImplementationType PreferredType)
```

AST · строки 162–166

```
165 Возвращает CreateBarriersInternal<EComponentType::Context, TFactoryEntries...>(PreferredType)
```

<a id="sym-1266334"></a>

## TD3D12BarriersFactory::CreateBarriersInternal

Source/Runtime/D3D12RHI/Private/D3D12BarriersFactory.h, строка 189 · function

```
CreateBarriersInternalReturnType<InComponentType>::Type * TD3D12BarriersFactory::CreateBarriersInternal(ED3D12BarrierImplementationType PreferredType)
```

AST · строки 189–229

```
195 Если (sizeof...(TRest) == 1)
197   Если (InComponentType == EComponentType::Adapter)
199     Возвращает new TFirst::AdapterImplType()
201   Иначе
201     Если (InComponentType == EComponentType::Context)
203       Возвращает new TFirst::ContextImplType()
205     Иначе
207       Операция — static_assert(sizeof(InComponentType) == 0, "Unknown adapter type");
210 Иначе
210   Если (TFirst::ImplType == PreferredType)
212     Если (InComponentType == EComponentType::Adapter)
214       Возвращает new TFirst::AdapterImplType()
216     Иначе
216       Если (InComponentType == EComponentType::Context)
218         Возвращает new TFirst::ContextImplType()
220       Иначе
222         Операция — static_assert(sizeof(InComponentType) == 0, "Unknown adapter type");
225   Иначе
227     Возвращает CreateBarriersInternal<InComponentType, TRest...>(PreferredType)
```

<a id="sym-1266335"></a>

## TD3D12BarriersFactory::CheckThatLastTypeInPackIs

Source/Runtime/D3D12RHI/Private/D3D12BarriersFactory.h, строка 232 · function

```
bool TD3D12BarriersFactory::CheckThatLastTypeInPackIs()
```

AST · строки 232–242

```
234 Если (sizeof...(TRest) == 0)
236   Возвращает std::is_same_v<TFirst, T>
238 Иначе
240   Возвращает CheckThatLastTypeInPackIs<T, TRest...>()
```

<a id="sym-1266336"></a>

## TD3D12BarriersFactory::CheckThatNoImplTypeAppearsMoreThanOnce

Source/Runtime/D3D12RHI/Private/D3D12BarriersFactory.h, строка 245 · function

```
bool TD3D12BarriersFactory::CheckThatNoImplTypeAppearsMoreThanOnce(TStaticArray<bool,static_cast<uint32> (ED3D12BarrierImplementationType::Invalid)> SeenTypes={})
```

Границы Ctags · строки 245–261

```
248 Если (sizeof...(TRest) == 0)
250   Возвращает true
252 Иначе
252   Если (SeenTypes[static_cast<uint32>(TFirst::ImplType)])
254     Возвращает false
256   Иначе
258     Записывает в SeenTypes[static_cast<uint32>(TFirst::ImplType)] значение true
259     Возвращает CheckThatNoImplTypeAppearsMoreThanOnce<TRest...>(SeenTypes)
```

<a id="sym-1266337"></a>

## UE::D3D12BindlessDescriptors::CreateCpuHeap

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.cpp, строка 42 · function

```
FD3D12DescriptorHeap * UE::D3D12BindlessDescriptors::CreateCpuHeap(FD3D12Device * InDevice,ERHIDescriptorHeapType InType,uint32 InNewNumDescriptorsPerHeap)
```

Границы Ctags · строки 42–54

```
44 Вызывает LLM_SCOPE_BYNAME(TEXT("RHIMisc/BindlessDescriptorHeap/CPU"))
46 Объявляет — const TCHAR* const HeapName = (InType == ERHIDescriptorHeapType::Standard) ? TEXT("BindlessResourcesCPU") : TEXT("BindlessSamplersCPU");
48 Возвращает InDevice->GetDescriptorHeapManager().AllocateIndependentHeap( HeapName, InType, InNewNumDescriptorsPerHeap, ED3D12DescriptorHeapFlags::None )
```

<a id="sym-1266338"></a>

## UE::D3D12BindlessDescriptors::CreateGpuHeap

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.cpp, строка 56 · function

```
FD3D12DescriptorHeap * UE::D3D12BindlessDescriptors::CreateGpuHeap(FD3D12Device * InDevice,ERHIDescriptorHeapType InType,uint32 InNewNumDescriptorsPerHeap)
```

Границы Ctags · строки 56–69

```
58 Вызывает LLM_SCOPE_BYNAME(TEXT("RHIMisc/BindlessDescriptorHeap/GPU"))
59 Вызывает SCOPED_NAMED_EVENT_F(TEXT("CreateNewBindlessHeap (%d)"), FColor::Turquoise, InNewNumDescriptorsPerHeap)
61 Объявляет — const TCHAR* const HeapName = (InType == ERHIDescriptorHeapType::Standard) ? TEXT("BindlessResources") : TEXT("BindlessSamplers");
63 Возвращает InDevice->GetDescriptorHeapManager().AllocateIndependentHeap( HeapName, InType, InNewNumDescriptorsPerHeap, ED3D12DescriptorHeapFlags::GpuVisible )
```

<a id="sym-1266339"></a>

## UE::D3D12BindlessDescriptors::DeferredFreeHeap

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.cpp, строка 71 · function

```
void UE::D3D12BindlessDescriptors::DeferredFreeHeap(FD3D12Device * InDevice,FD3D12DescriptorHeap * InHeap)
```

Границы Ctags · строки 71–74

```
73 Вызывает FD3D12DynamicRHI::GetD3DRHI()->DeferredDelete(InHeap, FD3D12DeferredDeleteObject::EType::BindlessDescriptorHeap)
```

<a id="sym-1266340"></a>

## FD3D12BindlessSamplerManager::FD3D12BindlessSamplerManager

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.cpp, строка 79 · function

```
FD3D12BindlessSamplerManager::FD3D12BindlessSamplerManager(FD3D12Device * InDevice,FD3D12BindlessDescriptorAllocator & InAllocator)
```

AST · строки 79–84

```
80 Инициализирует — : FD3D12DeviceChild(InDevice) , GpuHeap(UE::D3D12BindlessDescriptors::CreateGpuHeap(InDevice, ERHIDescriptorHeapType::Sampler, InAllocator.GetSamplerCapacity())) , Configuration(InAllocator.GetConfiguration())
83 Пустое тело функции.
```

<a id="sym-1266341"></a>

## FD3D12BindlessSamplerManager::CleanupResources

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.cpp, строка 86 · function

```
void FD3D12BindlessSamplerManager::CleanupResources()
```

Выполняет присваивание GpuHeap из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 86–89

```
88 Записывает в GpuHeap значение nullptr
```

<a id="sym-1266342"></a>

## FD3D12BindlessSamplerManager::InitializeDescriptor

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.cpp, строка 91 · function

```
void FD3D12BindlessSamplerManager::InitializeDescriptor(FRHIDescriptorHandle DstHandle,const FD3D12SamplerState * SamplerState)
```

AST · строки 91–96

```
93 Вызывает check(DstHandle.GetType() == ERHIDescriptorType::Sampler)
95 Вызывает UE::D3D12Descriptors::CopyDescriptor(GetParentDevice(), GpuHeap, DstHandle, SamplerState->OfflineDescriptor)
```

<a id="sym-1266343"></a>

## FD3D12BindlessSamplerManager::OpenCommandList

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.cpp, строка 98 · function

```
void FD3D12BindlessSamplerManager::OpenCommandList(FD3D12CommandContext & Context)
```

AST · строки 98–104

```
100 Если (IsBindlessEnabledForAnyGraphics(GetConfiguration()))
102   Вызывает Context.StateCache.SetNewBindlessSamplerHeap(GetHeap())
```

<a id="sym-1266344"></a>

## FD3D12BindlessSamplerManager::CloseCommandList

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.cpp, строка 106 · function

```
void FD3D12BindlessSamplerManager::CloseCommandList(FD3D12CommandContext & Context)
```

AST · строки 106–112

```
108 Если (IsBindlessEnabledForAnyGraphics(GetConfiguration()))
110   Вызывает Context.StateCache.SetNewBindlessSamplerHeap(nullptr)
```

<a id="sym-1266345"></a>

## FD3D12BindlessSamplerManager::GetExplicitHeapForContext

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.cpp, строка 114 · function

```
FD3D12DescriptorHeap * FD3D12BindlessSamplerManager::GetExplicitHeapForContext(FD3D12CommandContext & Context) const
```

Возвращает результат GetHeap без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–117

```
116 Возвращает GetHeap()
```

<a id="sym-1266346"></a>

## FD3D12BindlessDescriptorAllocator::FD3D12BindlessDescriptorAllocator

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.cpp, строка 122 · function

```
FD3D12BindlessDescriptorAllocator::FD3D12BindlessDescriptorAllocator(FD3D12Adapter * InParent)
```

AST · строки 122–125

```
123 Инициализирует — : FD3D12AdapterChild(InParent)
124 Пустое тело функции.
```

<a id="sym-1266347"></a>

## FD3D12BindlessDescriptorAllocator::Init

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.cpp, строка 127 · function

```
void FD3D12BindlessDescriptorAllocator::Init()
```

AST · строки 127–177

```
129 Вызывает LLM_SCOPE_BYNAME(TEXT("RHIMisc/BindlessDescriptorAllocator"))
131 Записывает в BindlessConfiguration значение UE::RHICore::GetBindlessConfigurationOnStartup(GMaxRHIShaderPlatform)
133 Записывает в MaxResourceHeapSize значение GetParentAdapter()->GetMaxDescriptorsForHeapType(ERHIDescriptorHeapType::Standard)
134 Записывает в MaxSamplerHeapSize значение GetParentAdapter()->GetMaxDescriptorsForHeapType(ERHIDescriptorHeapType::Sampler)
136 Вызывает check(MaxResourceHeapSize != 0 && MaxSamplerHeapSize != 0)
138 Если (BindlessConfiguration != ERHIBindlessConfiguration::Disabled)
140   Объявляет — uint32 NumResourceDescriptors = FMath::Max<int32>(GBindlessResourceDescriptorHeapSize, 1);
141   Ветка препроцессора — #if D3D12RHI_USE_CONSTANT_BUFFER_VIEWS
142     Обновляет NumResourceDescriptors операцией += с GBindlessOnlineDescriptorHeapBlockSize
145   Объявляет — uint32 NumSamplerDescriptors = FMath::Max<int32>(GBindlessSamplerDescriptorHeapSize, 1);
146   Если (NumSamplerDescriptors > D3D12_MAX_SHADER_VISIBLE_SAMPLER_HEAP_SIZE)
148     Вызывает UE_LOGF(LogD3D12RHI, Error, "D3D12.Bindless.SamplerDescriptorHeapSize was set to %d, which is higher than the D3D12 maximum of %d. Adjusting the value to prevent a crash.", NumSamplerDescriptors, D3D12_MAX_SHADER_VISIBLE_SAMPLER_HEAP_SIZE )
152     Записывает в NumSamplerDescriptors значение D3D12_MAX_SHADER_VISIBLE_SAMPLER_HEAP_SIZE
155   Вызывает UE_LOGF(LogD3D12RHI, Log, "Bindless is enabled (Configuration=%ls). Initializing allocators with %d Resource and %d Sampler descriptors", GetBindlessConfigurationString(BindlessConfiguration), NumResourceDescriptors, NumSamplerDescriptors)
157   Объявляет — const TStatId ResourceStats[] = { GET_STATID(STAT_ResourceDescriptorsAllocated), GET_STATID(STAT_BindlessResourceDescriptorsAllocated), };
163   Записывает в ResourceAllocator значение new FRHIHeapDescriptorAllocator(D3D12DescriptorTypeMaskFromHeapType(ERHIDescriptorHeapType::Standard), NumResourceDescriptors, ResourceStats)
165   Объявляет — const TStatId SamplerStats[] = { GET_STATID(STAT_SamplerDescriptorsAllocated), GET_STATID(STAT_BindlessSamplerDescriptorsAllocated), };
171   Записывает в SamplerAllocator значение new FRHIHeapDescriptorAllocator(D3D12DescriptorTypeMaskFromHeapType(ERHIDescriptorHeapType::Sampler), NumSamplerDescriptors, SamplerStats)
174   Вызывает GRHIGlobals.DescriptorTypeGroups.Emplace(ResourceAllocator->GetTypeMask())
175   Вызывает GRHIGlobals.DescriptorTypeGroups.Emplace(SamplerAllocator->GetTypeMask())
```

<a id="sym-1266348"></a>

## FD3D12BindlessDescriptorAllocator::AllocateDescriptor

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.cpp, строка 179 · function

```
FRHIDescriptorHandle FD3D12BindlessDescriptorAllocator::AllocateDescriptor(ERHIDescriptorType DescriptorType)
```

AST · строки 179–210

```
181 Если (DescriptorType == ERHIDescriptorType::Sampler)
183   Если (!AreSamplersBindless())
185     Возвращает FRHIDescriptorHandle()
188   Объявляет — const FRHIDescriptorHandle Result = SamplerAllocator->Allocate(DescriptorType);
189   Вызывает check(Result.IsValid())
190   Возвращает Result
193 Если (!AreResourcesBindless())
195   Возвращает FRHIDescriptorHandle()
198 Объявляет — FRHIDescriptorHandle Result = ResourceAllocator->Allocate(DescriptorType);
200 Ветка препроцессора — #if D3D12RHI_BINDLESS_RESOURCE_MANAGER_SUPPORTS_RESIZING
201   Если (!Result.IsValid())
203     Объявляет — TOptional<FRHIDescriptorAllocation> Allocation = ResizeGrowAndAllocate(1);
204     Записывает в Result значение FRHIDescriptorHandle(DescriptorType, Allocation->StartIndex)
208 Вызывает check(Result.IsValid())
209 Возвращает Result
```

<a id="sym-1266349"></a>

## FD3D12BindlessDescriptorAllocator::AllocateDescriptors

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.cpp, строка 212 · function

```
TOptional<FRHIDescriptorAllocation> FD3D12BindlessDescriptorAllocator::AllocateDescriptors(ERHIDescriptorTypeMask DescriptorTypeMask,uint32 DescriptorCount)
```

AST · строки 212–227

```
214 Если (SamplerAllocator && SamplerAllocator->HandlesAllocations(DescriptorTypeMask))
216   Вызывает check(!EnumHasAnyFlags(DescriptorTypeMask, ERHIDescriptorTypeMask::Standard))
217   Возвращает SamplerAllocator->Allocate(DescriptorCount)
220 Если (ResourceAllocator && ResourceAllocator->HandlesAllocations(DescriptorTypeMask))
222   Вызывает check(!EnumHasAnyFlags(DescriptorTypeMask, ERHIDescriptorTypeMask::Sampler))
223   Возвращает ResourceAllocator->Allocate(DescriptorCount)
226 Возвращает TOptional<FRHIDescriptorAllocation>()
```

<a id="sym-1266350"></a>

## FD3D12BindlessDescriptorAllocator::ResizeGrowAndAllocate

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.cpp, строка 230 · function

```
TOptional<FRHIDescriptorAllocation> FD3D12BindlessDescriptorAllocator::ResizeGrowAndAllocate(uint32 NumAllocations)
```

AST · строки 230–261

```
232 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FD3D12Adapter::BindlessResourceAllocateHandle(GrowHeap))
234 Объявляет — FScopeLock ScopeLock(&ResourceHeapsCS);
237 Если (TOptional<FRHIDescriptorAllocation> Allocation = ResourceAllocator->Allocate(NumAllocations))
239   Возвращает Allocation
243 Объявляет — uint32 CurrentNumDescriptors = ResourceAllocator->GetCapacity();
244 Объявляет — uint32 NewNumDescriptors = FMath::Min<uint32>(CurrentNumDescriptors * 2, MaxResourceHeapSize);
246 Если (CurrentNumDescriptors == NewNumDescriptors)
248   Вызывает UE_LOGF(LogD3D12RHI, Fatal, "Hit D3D12 device limits on descriptors when attempting to allocate larger descriptor heap of size %d.", NewNumDescriptors)
251 Объявляет — TOptional<FRHIDescriptorAllocation> Allocation = ResourceAllocator->ResizeGrowAndAllocate(NewNumDescriptors, NumAllocations);
254 Перебор — for (FD3D12Device* ParentDevice : GetParentAdapter()->GetDevices())
256   Вызывает checkSlow(ParentDevice->GetBindlessDescriptorManager().GetResourceManager() != nullptr)
257   Вызывает ParentDevice->GetBindlessDescriptorManager().GetResourceManager()->GrowCPUHeap(CurrentNumDescriptors, NewNumDescriptors)
260 Возвращает Allocation
```

<a id="sym-1266351"></a>

## FD3D12BindlessDescriptorAllocator::FreeDescriptor

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.cpp, строка 264 · function

```
void FD3D12BindlessDescriptorAllocator::FreeDescriptor(FRHIDescriptorHandle Handle)
```

AST · строки 264–282

```
266 Если (Handle.IsValid())
268   Если (SamplerAllocator && SamplerAllocator->HandlesAllocation(Handle.GetType()))
270     Вызывает SamplerAllocator->Free(Handle)
272   Иначе
272     Если (ResourceAllocator && ResourceAllocator->HandlesAllocation(Handle.GetType()))
274       Вызывает ResourceAllocator->Free(Handle)
276     Иначе
279       Вызывает checkNoEntry()
```

<a id="sym-1266352"></a>

## FD3D12BindlessDescriptorAllocator::FreeDescriptors

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.cpp, строка 284 · function

```
void FD3D12BindlessDescriptorAllocator::FreeDescriptors(FRHIDescriptorAllocation Allocation,ERHIDescriptorTypeMask TypeMask)
```

AST · строки 284–299

```
286 Если (SamplerAllocator && SamplerAllocator->HandlesAllocations(TypeMask))
288   Вызывает SamplerAllocator->Free(Allocation)
290 Иначе
290   Если (ResourceAllocator && ResourceAllocator->HandlesAllocations(TypeMask))
292     Вызывает ResourceAllocator->Free(Allocation)
294   Иначе
297     Вызывает checkNoEntry()
```

<a id="sym-1266353"></a>

## FD3D12BindlessResourceManager::FD3D12BindlessResourceManager

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.cpp, строка 306 · function

```
FD3D12BindlessResourceManager::FD3D12BindlessResourceManager(FD3D12Device * InDevice,FD3D12BindlessDescriptorAllocator & InAllocator)
```

AST · строки 306–317

```
307 Инициализирует — : FD3D12DeviceChild(InDevice) , HeapsCS(InAllocator.GetResourceHeapsCS()) , CpuHeap(UE::D3D12BindlessDescriptors::CreateCpuHeap(InDevice, ERHIDescriptorHeapType::Standard, InAllocator.GetResourceCapacity())) , Configuration(InAllocator.GetConfiguration())
312 Если (IsBindlessEnabledForAnyGraphics(GetConfiguration()))
315   Записывает в ActiveGpuHeapIndex значение AddActiveGPUHeap()
```

<a id="sym-1266354"></a>

## FD3D12BindlessResourceManager::GrowCPUHeap

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.cpp, строка 319 · function

```
void FD3D12BindlessResourceManager::GrowCPUHeap(uint32 OriginalNumDescriptors,uint32 NewNumDescriptors)
```

AST · строки 319–332

```
322 Объявляет — FD3D12DescriptorHeapPtr NewCpuHeap = UE::D3D12BindlessDescriptors::CreateCpuHeap(GetParentDevice(), ERHIDescriptorHeapType::Standard, NewNumDescriptors);
323 Вызывает UE::D3D12Descriptors::CopyDescriptors(GetParentDevice(), NewCpuHeap, CpuHeap, 0, OriginalNumDescriptors)
324 Записывает в CpuHeap значение NewCpuHeap
327 Если (ActiveGpuHeapIndex >= 0)
329   Записывает в bRequestNewActiveGpuHeap значение true
330   Записывает в bCPUHeapResized значение true
```

<a id="sym-1266355"></a>

## FD3D12BindlessResourceManager::CleanupResources

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.cpp, строка 334 · function

```
void FD3D12BindlessResourceManager::CleanupResources()
```

AST · строки 334–339

```
336 Вызывает CpuHeap.SafeRelease()
338 Вызывает ReleaseGPUHeaps()
```

<a id="sym-1266356"></a>

## FD3D12BindlessResourceManager::ReleaseGPUHeaps

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.cpp, строка 341 · function

```
void FD3D12BindlessResourceManager::ReleaseGPUHeaps()
```

AST · строки 341–373

```
344 Перебор — for (FGpuHeapData& GpuHeap : ActiveGpuHeaps)
346   Если (GpuHeap.bInUse)
349     Вызывает GetParentDevice()->GetDescriptorHeapManager().DeferredFreeHeap(GpuHeap.GpuHeap)
351   Иначе
353     Вызывает GpuHeap.GpuHeap.SafeRelease()
356 Вызывает ActiveGpuHeaps.Empty()
358 Перебор — for (FGpuHeapData& GpuHeap : PooledGpuHeaps)
360   Вызывает GpuHeap.GpuHeap.SafeRelease()
362 Вызывает PooledGpuHeaps.Empty()
364 Вызывает SET_DWORD_STAT(STAT_D3D12BindlessResourceHeapsInUseByGPU, 0)
365 Вызывает SET_DWORD_STAT(STAT_D3D12BindlessResourceHeapsAllocated, 0)
366 Вызывает SET_DWORD_STAT(STAT_D3D12BindlessResourceHeapsActive, 0)
367 Вызывает SET_MEMORY_STAT(STAT_D3D12BindlessResourceHeapGPUMemoryUsage, 0)
369 Записывает в ActiveGpuHeapIndex значение -1
370 Записывает в InUseGPUHeaps значение 0
371 Записывает в bRequestNewActiveGpuHeap значение false
```

<a id="sym-1266357"></a>

## FD3D12BindlessResourceManager::AddActiveGPUHeap

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.cpp, строка 375 · function

```
int FD3D12BindlessResourceManager::AddActiveGPUHeap()
```

AST · строки 375–403

```
377 Объявляет — int NewHeapIndex = ActiveGpuHeaps.Num();
379 Объявляет — FGpuHeapData& GpuHeapData = ActiveGpuHeaps.AddDefaulted_GetRef();
382 Если (!PooledGpuHeaps.IsEmpty())
384   Записывает в GpuHeapData значение PooledGpuHeaps.Pop(EAllowShrinking::No)
386 Иначе
388   Записывает в GpuHeapData.GpuHeap значение UE::D3D12BindlessDescriptors::CreateGpuHeap(GetParentDevice(), CpuHeap->GetType(), CpuHeap->GetNumDescriptors())
390   Вызывает INC_DWORD_STAT(STAT_D3D12BindlessResourceHeapsAllocated)
391   Вызывает INC_MEMORY_STAT_BY(STAT_D3D12BindlessResourceHeapGPUMemoryUsage, GpuHeapData.GpuHeap->GetMemorySize())
394 Вызывает INC_DWORD_STAT(STAT_D3D12BindlessResourceHeapsActive)
397 Вызывает CopyCpuHeap(GpuHeapData.GpuHeap)
399 Записывает в GpuHeapData.bInUse значение true
400 Вызывает UpdateInUseGPUHeaps(true)
402 Возвращает NewHeapIndex
```

<a id="sym-1266358"></a>

## FD3D12BindlessResourceManager::UpdateInUseGPUHeaps

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.cpp, строка 405 · function

```
void FD3D12BindlessResourceManager::UpdateInUseGPUHeaps(bool bInUse)
```

AST · строки 405–418

```
407 Если (bInUse)
409   Операция — InUseGPUHeaps++
410   Записывает в MaxInUseGPUHeaps значение FMath::Max(MaxInUseGPUHeaps, InUseGPUHeaps)
411   Вызывает INC_DWORD_STAT(STAT_D3D12BindlessResourceHeapsInUseByGPU)
413 Иначе
415   Операция — InUseGPUHeaps--
416   Вызывает DEC_DWORD_STAT(STAT_D3D12BindlessResourceHeapsInUseByGPU)
```

<a id="sym-1266359"></a>

## FD3D12BindlessResourceManager::GarbageCollect

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.cpp, строка 420 · function

```
void FD3D12BindlessResourceManager::GarbageCollect()
```

AST · строки 420–492

```
422 Объявляет — FScopeLock ScopeLock(&HeapsCS);
425 Если (GetConfiguration() == ERHIBindlessConfiguration::RayTracing && (LastUsedExplicitHeapCycle + GBindlessResourceDescriptorGarbageCollectLatency < GarbageCollectCycle))
427   Вызывает ReleaseGPUHeaps()
429 Иначе
431   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FD3D12BindlessResourceManager::GarbageCollect)
434   Вызывает MovingWindowMaxInUseGPUHeaps.PushValue(MaxInUseGPUHeaps)
435   Записывает в MaxInUseGPUHeaps значение InUseGPUHeaps
438   Объявляет — int32 TargetActiveGPUHeaps = MovingWindowMaxInUseGPUHeaps.GetMax() + 4;
439   Если (ActiveGpuHeaps.Num() > TargetActiveGPUHeaps)
441     Цикл — for (int32 HeapIndex = 0; HeapIndex < ActiveGpuHeaps.Num(); ++HeapIndex)
443       Объявляет — FGpuHeapData& GpuHeap = ActiveGpuHeaps[HeapIndex];
444       Если (!GpuHeap.bInUse)
446         Вызывает GpuHeap.UpdatedIndices.Empty()
447         Записывает в GpuHeap.LastUsedGarbageCollectCycle значение GarbageCollectCycle
449         Вызывает PooledGpuHeaps.Add(GpuHeap)
450         Вызывает ActiveGpuHeaps.RemoveAtSwap(HeapIndex, EAllowShrinking::No)
452         Вызывает DEC_DWORD_STAT(STAT_D3D12BindlessResourceHeapsActive)
455         Если (ActiveGpuHeapIndex == ActiveGpuHeaps.Num())
457           Записывает в ActiveGpuHeapIndex значение HeapIndex
460         Операция — HeapIndex--
463         Если (ActiveGpuHeaps.Num() <= TargetActiveGPUHeaps)
465           Выходит из ближайшего цикла или switch — break;
472   Если (GBindlessResourceDescriptorGarbageCollectLatency > 0)
474     Цикл — for (int32 HeapIndex = 0; HeapIndex < PooledGpuHeaps.Num(); ++HeapIndex)
476       Объявляет — FGpuHeapData& GpuHeap = PooledGpuHeaps[HeapIndex];
477       Вызывает check(!GpuHeap.bInUse)
478       Если ((GpuHeap.LastUsedGarbageCollectCycle + GBindlessResourceDescriptorGarbageCollectLatency <= GarbageCollectCycle))
480         Вызывает DEC_DWORD_STAT(STAT_D3D12BindlessResourceHeapsAllocated)
481         Вызывает DEC_MEMORY_STAT_BY(STAT_D3D12BindlessResourceHeapGPUMemoryUsage, GpuHeap.GpuHeap->GetMemorySize())
483         Вызывает GpuHeap.GpuHeap.SafeRelease()
484         Вызывает PooledGpuHeaps.RemoveAtSwap(HeapIndex, EAllowShrinking::No)
485         Операция — HeapIndex--
491 Операция — GarbageCollectCycle++
```

<a id="sym-1266360"></a>

## FD3D12BindlessResourceManager::Recycle

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.cpp, строка 494 · function

```
void FD3D12BindlessResourceManager::Recycle(FD3D12DescriptorHeap * DescriptorHeap)
```

AST · строки 494–512

```
496 Объявляет — FScopeLock ScopeLock(&HeapsCS);
498 Объявляет — bool bFound = false;
499 Перебор — for (FGpuHeapData& GpuHeap : ActiveGpuHeaps)
501   Если (GpuHeap.GpuHeap == DescriptorHeap)
503     Вызывает check(GpuHeap.bInUse)
504     Записывает в GpuHeap.bInUse значение false
505     Записывает в bFound значение true
507     Вызывает UpdateInUseGPUHeaps(false)
509     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1266361"></a>

## FD3D12BindlessResourceManager::InitializeDescriptor

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.cpp, строка 514 · function

```
void FD3D12BindlessResourceManager::InitializeDescriptor(FRHIDescriptorHandle DstHandle,const FD3D12View * View)
```

AST · строки 514–535

```
516 Если (DstHandle.IsValid())
518   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FD3D12BindlessResourceManager::InitializeDescriptor)
520   Объявляет — FScopeLock ScopeLock(&HeapsCS);
523   Объявляет — FD3D12OfflineDescriptor OfflineCpuHandle = View->GetOfflineCpuHandle();
524   Вызывает UE::D3D12Descriptors::CopyDescriptor(GetParentDevice(), CpuHeap, DstHandle, OfflineCpuHandle)
527   Если (ActiveGpuHeapIndex >= 0 && !bCPUHeapResized)
529     Вызывает UE::D3D12Descriptors::CopyDescriptor(GetParentDevice(), ActiveGpuHeaps[ActiveGpuHeapIndex].GpuHeap, DstHandle, OfflineCpuHandle)
530     Вызывает ActiveGpuHeaps[ActiveGpuHeapIndex].UpdatedIndices.Add(DstHandle.GetIndex())
533   Вызывает INC_DWORD_STAT(STAT_D3D12BindlessResourceDescriptorsInitialized)
```

<a id="sym-1266362"></a>

## FD3D12BindlessResourceManager::UpdateDescriptor

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.cpp, строка 537 · function

```
void FD3D12BindlessResourceManager::UpdateDescriptor(FD3D12ContextArray const & Contexts,FRHIDescriptorHandle DstHandle,const FD3D12View * View)
```

AST · строки 537–569

```
539 Если (DstHandle.IsValid())
541   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FD3D12BindlessResourceManager::UpdateDescriptor)
543   Объявляет — FScopeLock ScopeLock(&HeapsCS);
546   Вызывает UE::D3D12Descriptors::CopyDescriptor(GetParentDevice(), CpuHeap, DstHandle, View->GetOfflineCpuHandle())
549   Если (ActiveGpuHeapIndex >= 0)
552     Объявляет — uint32 const GPUIndex = GetParentDevice()->GetGPUIndex();
553     Перебор — for (FD3D12CommandContextBase* ContextBase : Contexts)
555       Если (ContextBase)
557         Объявляет — FD3D12CommandContext& Context = *ContextBase->GetSingleDeviceContext(GPUIndex);
558         Вызывает Context.GetBindlessState().RefreshDescriptorHeap()
559         Вызывает check(!Context.GetExecutingCommandList().AllowParallelTranslate())
563     Записывает в bRequestNewActiveGpuHeap значение true
564     Вызывает ActiveGpuHeaps[ActiveGpuHeapIndex].UpdatedIndices.Add(DstHandle.GetIndex())
567   Вызывает INC_DWORD_STAT(STAT_D3D12BindlessResourceDescriptorsUpdated)
```

<a id="sym-1266363"></a>

## FD3D12BindlessResourceManager::FlushPendingDescriptorUpdates

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.cpp, строка 571 · function

```
void FD3D12BindlessResourceManager::FlushPendingDescriptorUpdates(FD3D12CommandContext & Context)
```

AST · строки 571–591

```
573 Объявляет — FD3D12ContextBindlessState& State = Context.GetBindlessState();
576 Если (State.bRefreshHeap || bRequestNewActiveGpuHeap)
579   Вызывает FinalizeHeapOnState(State)
582   Вызывает AssignHeapToState(State)
584   Если (IsBindlessEnabledForAnyGraphics(GetConfiguration()) && ensure(Context.IsOpen()))
588     Вызывает Context.StateCache.SetNewBindlessResourcesHeap(State.CurrentGpuHeap)
```

<a id="sym-1266364"></a>

## FD3D12BindlessResourceManager::OpenCommandList

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.cpp, строка 593 · function

```
void FD3D12BindlessResourceManager::OpenCommandList(FD3D12CommandContext & Context)
```

AST · строки 593–605

```
595 Объявляет — FD3D12ContextBindlessState& State = Context.GetBindlessState();
598 Вызывает AssignHeapToState(State)
600 Если (IsBindlessEnabledForAnyGraphics(GetConfiguration()))
603   Вызывает Context.StateCache.SetNewBindlessResourcesHeap(State.CurrentGpuHeap)
```

<a id="sym-1266365"></a>

## FD3D12BindlessResourceManager::CloseCommandList

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.cpp, строка 607 · function

```
void FD3D12BindlessResourceManager::CloseCommandList(FD3D12CommandContext & Context)
```

AST · строки 607–619

```
609 Объявляет — FD3D12ContextBindlessState& State = Context.GetBindlessState();
612 Вызывает FinalizeHeapOnState(State)
614 Если (IsBindlessEnabledForAnyGraphics(GetConfiguration()))
617   Вызывает Context.StateCache.SetNewBindlessResourcesHeap(nullptr)
```

<a id="sym-1266366"></a>

## FD3D12BindlessResourceManager::FinalizeContext

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.cpp, строка 621 · function

```
void FD3D12BindlessResourceManager::FinalizeContext(FD3D12CommandContext & Context)
```

AST · строки 621–633

```
623 Если (Context.IsOpen())
625   Вызывает Context.CloseCommandList()
628 Объявляет — FD3D12ContextBindlessState& State = Context.GetBindlessState();
632 Вызывает FinalizeHeapOnState(State)
```

<a id="sym-1266367"></a>

## FD3D12BindlessResourceManager::GetHeap

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.cpp, строка 635 · function

```
FD3D12DescriptorHeap * FD3D12BindlessResourceManager::GetHeap(ERHIPipeline Pipeline) const
```

AST · строки 635–639

```
637 Вызывает checkNoEntry()
638 Возвращает nullptr
```

<a id="sym-1266368"></a>

## FD3D12BindlessResourceManager::GetExplicitHeapForContext

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.cpp, строка 641 · function

```
FD3D12DescriptorHeap * FD3D12BindlessResourceManager::GetExplicitHeapForContext(FD3D12CommandContext & Context)
```

AST · строки 641–656

```
643 Объявляет — FD3D12ContextBindlessState& State = Context.GetBindlessState();
646 Если (State.CurrentGpuHeap == nullptr && GetConfiguration() == ERHIBindlessConfiguration::RayTracing)
648   Объявляет — FScopeLock ScopeLock(&HeapsCS);
649   Записывает в ActiveGpuHeapIndex значение AddActiveGPUHeap()
650   Записывает в State.CurrentGpuHeap значение ActiveGpuHeaps[ActiveGpuHeapIndex].GpuHeap
653 Записывает в LastUsedExplicitHeapCycle значение GarbageCollectCycle
654 Вызывает check(State.CurrentGpuHeap)
655 Возвращает State.CurrentGpuHeap
```

<a id="sym-1266369"></a>

## FD3D12BindlessResourceManager::CopyCpuHeap

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.cpp, строка 658 · function

```
void FD3D12BindlessResourceManager::CopyCpuHeap(FD3D12DescriptorHeap * DestinationHeap)
```

AST · строки 658–669

```
661 Объявляет — FRHIDescriptorAllocatorRange AllocatedRange(0, 0);
662 Если (GetParentDevice()->GetBindlessDescriptorAllocator().GetResourceAllocatedRange(AllocatedRange))
664   Объявляет — const uint32 NumDescriptorsToCopy = AllocatedRange.Last - AllocatedRange.First + 1;
665   Вызывает UE::D3D12Descriptors::CopyDescriptors(GetParentDevice(), DestinationHeap, CpuHeap, AllocatedRange.First, NumDescriptorsToCopy)
667   Вызывает INC_DWORD_STAT_BY(STAT_D3D12BindlessResourceGPUDescriptorsCopied, NumDescriptorsToCopy)
```

<a id="sym-1266370"></a>

## FD3D12BindlessResourceManager::AssignHeapToState

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.cpp, строка 671 · function

```
void FD3D12BindlessResourceManager::AssignHeapToState(FD3D12ContextBindlessState & State)
```

AST · строки 671–688

```
673 Вызывает checkf(State.CurrentGpuHeap == nullptr, TEXT("FinalizeHeapOnState was not called before AssignHeapToState"))
675 Объявляет — FScopeLock ScopeLock(&HeapsCS);
678 Если (ActiveGpuHeapIndex >= 0)
681   Записывает в State.CurrentGpuHeap значение ActiveGpuHeaps[ActiveGpuHeapIndex].GpuHeap
683 Иначе
686   Вызывает check(GetConfiguration() != ERHIBindlessConfiguration::All)
```

<a id="sym-1266371"></a>

## FD3D12BindlessResourceManager::FinalizeHeapOnState

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.cpp, строка 690 · function

```
void FD3D12BindlessResourceManager::FinalizeHeapOnState(FD3D12ContextBindlessState & State)
```

AST · строки 690–698

```
693 Вызывает CheckRequestNewActiveGPUHeap()
696 Записывает в State.CurrentGpuHeap значение nullptr
697 Записывает в State.bRefreshHeap значение false
```

<a id="sym-1266372"></a>

## FD3D12BindlessResourceManager::CheckRequestNewActiveGPUHeap

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.cpp, строка 700 · function

```
void FD3D12BindlessResourceManager::CheckRequestNewActiveGPUHeap()
```

AST · строки 700–794

```
702 Если (!bRequestNewActiveGpuHeap)
704   Завершает вызов без значения
707 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FD3D12BindlessResourceManager::RequestNewActiveGPUHeap)
709 Объявляет — FScopeLock ScopeLock(&HeapsCS);
711 Если (!bRequestNewActiveGpuHeap)
713   Завершает вызов без значения
716 Объявляет — int32 NewActiveGpuHeapIndex = -1;
717 Если (bCPUHeapResized)
720   Вызывает ReleaseGPUHeaps()
722 Иначе
725   Записывает в ActiveGpuHeaps[ActiveGpuHeapIndex].LastUsedGarbageCollectCycle значение GarbageCollectCycle
728   Вызывает UE::D3D12BindlessDescriptors::DeferredFreeHeap(GetParentDevice(), ActiveGpuHeaps[ActiveGpuHeapIndex].GpuHeap)
730   Объявляет — int32 NumGpuHeaps = ActiveGpuHeaps.Num();
733   Цикл — for (int32 GpuHeapIndex = 0; GpuHeapIndex < NumGpuHeaps; ++GpuHeapIndex)
735     Если (GpuHeapIndex != ActiveGpuHeapIndex)
737       Вызывает ActiveGpuHeaps[GpuHeapIndex].UpdatedIndices.Append(ActiveGpuHeaps[ActiveGpuHeapIndex].UpdatedIndices)
742   Цикл — for (int32 NextIndex = 1; NextIndex < NumGpuHeaps; ++NextIndex)
744     Объявляет — int32 GpuHeapIndex = (ActiveGpuHeapIndex + NextIndex) % NumGpuHeaps;
747     Если (GpuHeapIndex != ActiveGpuHeapIndex && !ActiveGpuHeaps[GpuHeapIndex].bInUse)
749       Записывает в NewActiveGpuHeapIndex значение GpuHeapIndex
750       Выходит из ближайшего цикла или switch — break;
756 Если (NewActiveGpuHeapIndex >= 0)
762   Объявляет — FGpuHeapData& GpuHeapData = ActiveGpuHeaps[NewActiveGpuHeapIndex];
763   Вызывает INC_DWORD_STAT_BY(STAT_D3D12BindlessResourceGPUDescriptorsCopied, GpuHeapData.UpdatedIndices.Num())
768   Если (GpuHeapData.UpdatedIndices.Num() > (int32)GpuHeapData.GpuHeap->GetNumDescriptors() || GpuHeapData.UpdatedIndices.Num() > GBindlessHeapUpdateUniqueUploadThreshold)
771     Вызывает Algo::Sort(GpuHeapData.UpdatedIndices)
772     Вызывает GpuHeapData.UpdatedIndices.SetNum(Algo::Unique(GpuHeapData.UpdatedIndices))
775   Вызывает UE::D3D12Descriptors::CopyDescriptors(GetParentDevice(), GpuHeapData.GpuHeap, CpuHeap, GpuHeapData.UpdatedIndices)
776   Вызывает GpuHeapData.UpdatedIndices.Reset()
779   Записывает в GpuHeapData.bInUse значение true
780   Вызывает UpdateInUseGPUHeaps(true)
782 Иначе
784   Записывает в NewActiveGpuHeapIndex значение AddActiveGPUHeap()
788 Записывает в bRequestNewActiveGpuHeap значение false
789 Записывает в bCPUHeapResized значение false
792 Записывает в ActiveGpuHeapIndex значение NewActiveGpuHeapIndex
793 Вызывает INC_DWORD_STAT(STAT_D3D12BindlessResourceHeapsVersioned)
```

<a id="sym-1266373"></a>

## FD3D12BindlessDescriptorManager::FD3D12BindlessDescriptorManager

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.cpp, строка 801 · function

```
FD3D12BindlessDescriptorManager::FD3D12BindlessDescriptorManager(FD3D12Device * InDevice,FD3D12BindlessDescriptorAllocator & InAllocator)
```

AST · строки 801–805

```
802 Инициализирует — : FD3D12DeviceChild(InDevice) , Allocator(InAllocator)
804 Пустое тело функции.
```

<a id="sym-1266374"></a>

## FD3D12BindlessDescriptorManager::~FD3D12BindlessDescriptorManager

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.cpp, строка 807 · prototype

```
FD3D12BindlessDescriptorManager::~FD3D12BindlessDescriptorManager()
```

Явное объявление · строки 807–807

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1266375"></a>

## FD3D12BindlessDescriptorManager::Init

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.cpp, строка 809 · function

```
void FD3D12BindlessDescriptorManager::Init()
```

AST · строки 809–818

```
811 Записывает в Configuration значение Allocator.GetConfiguration()
813 Если (Configuration != ERHIBindlessConfiguration::Disabled)
815   Записывает в ResourceManager значение MakeUnique<FD3D12BindlessResourceManager>(GetParentDevice(), Allocator)
816   Записывает в SamplerManager значение MakeUnique<FD3D12BindlessSamplerManager>(GetParentDevice(), Allocator)
```

<a id="sym-1266376"></a>

## FD3D12BindlessDescriptorManager::CleanupResources

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.cpp, строка 820 · function

```
void FD3D12BindlessDescriptorManager::CleanupResources()
```

AST · строки 820–831

```
822 Если (ResourceManager)
824   Вызывает ResourceManager->CleanupResources()
827 Если (SamplerManager)
829   Вызывает SamplerManager->CleanupResources()
```

<a id="sym-1266377"></a>

## FD3D12BindlessDescriptorManager::GarbageCollect

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.cpp, строка 833 · function

```
void FD3D12BindlessDescriptorManager::GarbageCollect()
```

AST · строки 833–839

```
835 Если (ResourceManager)
837   Вызывает ResourceManager->GarbageCollect()
```

<a id="sym-1266378"></a>

## FD3D12BindlessDescriptorManager::Recycle

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.cpp, строка 841 · function

```
void FD3D12BindlessDescriptorManager::Recycle(FD3D12DescriptorHeap * DescriptorHeap)
```

AST · строки 841–847

```
843 Если (ResourceManager)
845   Вызывает ResourceManager->Recycle(DescriptorHeap)
```

<a id="sym-1266379"></a>

## FD3D12BindlessDescriptorManager::ImmediateFree

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.cpp, строка 849 · function

```
void FD3D12BindlessDescriptorManager::ImmediateFree(FRHIDescriptorHandle InHandle)
```

Передаёт управление Allocator.FreeDescriptor с аргументами InHandle. Сам вызов записан как отдельная инструкция.

AST · строки 849–852

```
851 Вызывает Allocator.FreeDescriptor(InHandle)
```

<a id="sym-1266380"></a>

## FD3D12BindlessDescriptorManager::DeferredFreeFromDestructor

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.cpp, строка 854 · function

```
void FD3D12BindlessDescriptorManager::DeferredFreeFromDestructor(FRHIDescriptorHandle InHandle)
```

AST · строки 854–860

```
856 Если (InHandle.IsValid())
858   Вызывает FD3D12DynamicRHI::GetD3DRHI()->DeferredDelete(InHandle, GetParentDevice())
```

<a id="sym-1266381"></a>

## FD3D12BindlessDescriptorManager::InitializeDescriptor

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.cpp, строка 862 · function

```
void FD3D12BindlessDescriptorManager::InitializeDescriptor(FRHIDescriptorHandle DstHandle,const FD3D12SamplerState * SamplerState)
```

AST · строки 862–872

```
864 Если (SamplerManager)
866   Вызывает SamplerManager->InitializeDescriptor(DstHandle, SamplerState)
867   Завершает вызов без значения
871 Вызывает checkNoEntry()
```

<a id="sym-1266382"></a>

## FD3D12BindlessDescriptorManager::InitializeDescriptor

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.cpp, строка 874 · function

```
void FD3D12BindlessDescriptorManager::InitializeDescriptor(FRHIDescriptorHandle DstHandle,const FD3D12View * View)
```

AST · строки 874–884

```
876 Если (ResourceManager && ResourceManager->HandlesAllocation(DstHandle.GetType()))
878   Вызывает ResourceManager->InitializeDescriptor(DstHandle, View)
879   Завершает вызов без значения
883 Вызывает checkNoEntry()
```

<a id="sym-1266383"></a>

## FD3D12BindlessDescriptorManager::UpdateDescriptor

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.cpp, строка 886 · function

```
void FD3D12BindlessDescriptorManager::UpdateDescriptor(FD3D12ContextArray const & Contexts,FRHIDescriptorHandle DstHandle,const FD3D12View * View)
```

AST · строки 886–896

```
888 Если (ResourceManager)
890   Вызывает ResourceManager->UpdateDescriptor(Contexts, DstHandle, View)
891   Завершает вызов без значения
895 Вызывает checkNoEntry()
```

<a id="sym-1266384"></a>

## FD3D12BindlessDescriptorManager::FinalizeContext

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.cpp, строка 898 · function

```
void FD3D12BindlessDescriptorManager::FinalizeContext(FD3D12CommandContext & Context)
```

AST · строки 898–904

```
900 Если (ResourceManager)
902   Вызывает ResourceManager->FinalizeContext(Context)
```

<a id="sym-1266385"></a>

## FD3D12BindlessDescriptorManager::OpenCommandList

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.cpp, строка 906 · function

```
void FD3D12BindlessDescriptorManager::OpenCommandList(FD3D12CommandContext & Context)
```

AST · строки 906–917

```
908 Если (ResourceManager)
910   Вызывает ResourceManager->OpenCommandList(Context)
913 Если (SamplerManager)
915   Вызывает SamplerManager->OpenCommandList(Context)
```

<a id="sym-1266386"></a>

## FD3D12BindlessDescriptorManager::CloseCommandList

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.cpp, строка 919 · function

```
void FD3D12BindlessDescriptorManager::CloseCommandList(FD3D12CommandContext & Context)
```

AST · строки 919–930

```
921 Если (ResourceManager)
923   Вызывает ResourceManager->CloseCommandList(Context)
926 Если (SamplerManager)
928   Вызывает SamplerManager->CloseCommandList(Context)
```

<a id="sym-1266387"></a>

## FD3D12BindlessDescriptorManager::FlushPendingDescriptorUpdates

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.cpp, строка 932 · function

```
void FD3D12BindlessDescriptorManager::FlushPendingDescriptorUpdates(FD3D12CommandContext & Context)
```

AST · строки 932–938

```
934 Если (ResourceManager)
936   Вызывает ResourceManager->FlushPendingDescriptorUpdates(Context)
```

<a id="sym-1266388"></a>

## FD3D12BindlessDescriptorManager::GetExplicitHeapsForContext

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.cpp, строка 940 · function

```
FD3D12DescriptorHeapPair FD3D12BindlessDescriptorManager::GetExplicitHeapsForContext(FD3D12CommandContext & Context,ERHIBindlessConfiguration InConfiguration)
```

AST · строки 940–951

```
942 Объявляет — FD3D12DescriptorHeapPair Result{};
944 Если (GetConfiguration() != ERHIBindlessConfiguration::Disabled && GetConfiguration() >= InConfiguration)
946   Записывает в Result.ResourceHeap значение ResourceManager->GetExplicitHeapForContext(Context)
947   Записывает в Result.SamplerHeap значение SamplerManager->GetExplicitHeapForContext(Context)
950 Возвращает Result
```

<a id="sym-1266389"></a>

## FD3D12BindlessDescriptorManager::AllocateResourceHeapsForAllPipelines

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.cpp, строка 954 · function

```
TRHIPipelineArray<FD3D12DescriptorHeapPtr> FD3D12BindlessDescriptorManager::AllocateResourceHeapsForAllPipelines(int32 InSize)
```

AST · строки 954–964

```
956 Если (ResourceManager)
958   Возвращает ResourceManager->AllocateResourceHeapsForAllPipelines(InSize)
962 Вызывает checkNoEntry()
963 Возвращает TRHIPipelineArray<FD3D12DescriptorHeapPtr>()
```

<a id="sym-1266390"></a>

## UE::D3D12BindlessDescriptors::CreateCpuHeap

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.h, строка 28 · prototype

```
FD3D12DescriptorHeap * UE::D3D12BindlessDescriptors::CreateCpuHeap(FD3D12Device * InDevice,ERHIDescriptorHeapType InType,uint32 InNewNumDescriptorsPerHeap)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266337)

<a id="sym-1266391"></a>

## UE::D3D12BindlessDescriptors::CreateGpuHeap

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.h, строка 29 · prototype

```
FD3D12DescriptorHeap * UE::D3D12BindlessDescriptors::CreateGpuHeap(FD3D12Device * InDevice,ERHIDescriptorHeapType InType,uint32 InNewNumDescriptorsPerHeap)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266338)

<a id="sym-1266392"></a>

## UE::D3D12BindlessDescriptors::DeferredFreeHeap

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.h, строка 30 · prototype

```
void UE::D3D12BindlessDescriptors::DeferredFreeHeap(FD3D12Device * InDevice,FD3D12DescriptorHeap * InHeap)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266339)

<a id="sym-1266393"></a>

## FD3D12BindlessDescriptorAllocator::FD3D12BindlessDescriptorAllocator

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.h, строка 37 · prototype

```
FD3D12BindlessDescriptorAllocator::FD3D12BindlessDescriptorAllocator()
```

Явное объявление · строки 37–37

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1266394"></a>

## FD3D12BindlessDescriptorAllocator::FD3D12BindlessDescriptorAllocator

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.h, строка 38 · prototype

```
FD3D12BindlessDescriptorAllocator::FD3D12BindlessDescriptorAllocator(FD3D12Adapter * InParent)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266346)

<a id="sym-1266395"></a>

## FD3D12BindlessDescriptorAllocator::Init

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.h, строка 40 · prototype

```
void FD3D12BindlessDescriptorAllocator::Init()
```

[Разбор связанной реализации](symbols-1267.md#sym-1266347)

<a id="sym-1266396"></a>

## FD3D12BindlessDescriptorAllocator::GetConfiguration

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.h, строка 42 · function

```
ERHIBindlessConfiguration FD3D12BindlessDescriptorAllocator::GetConfiguration() const
```

AST · строки 42–42

```
42 Возвращает BindlessConfiguration
```

<a id="sym-1266397"></a>

## FD3D12BindlessDescriptorAllocator::AreResourcesBindless

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.h, строка 44 · function

```
bool FD3D12BindlessDescriptorAllocator::AreResourcesBindless() const
```

Результат определяет оператор != для левого операнда ResourceAllocator и правого операнда nullptr.

AST · строки 44–44

```
44 Возвращает ResourceAllocator != nullptr
```

<a id="sym-1266398"></a>

## FD3D12BindlessDescriptorAllocator::AreSamplersBindless

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.h, строка 45 · function

```
bool FD3D12BindlessDescriptorAllocator::AreSamplersBindless() const
```

Результат определяет оператор != для левого операнда SamplerAllocator и правого операнда nullptr.

AST · строки 45–45

```
45 Возвращает SamplerAllocator != nullptr
```

<a id="sym-1266399"></a>

## FD3D12BindlessDescriptorAllocator::AllocateDescriptor

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.h, строка 48 · prototype

```
FRHIDescriptorHandle FD3D12BindlessDescriptorAllocator::AllocateDescriptor(ERHIDescriptorType DescriptorType)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266348)

Комментарий исходника

```
Bindless descriptor allocators are stored in the adapter, so descriptor handles can be allocated once and shared for multi-GPU objects
```

<a id="sym-1266400"></a>

## FD3D12BindlessDescriptorAllocator::AllocateDescriptors

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.h, строка 49 · prototype

```
TOptional<FRHIDescriptorAllocation> FD3D12BindlessDescriptorAllocator::AllocateDescriptors(ERHIDescriptorTypeMask DescriptorTypeMask,uint32 DescriptorCount)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266349)

<a id="sym-1266401"></a>

## FD3D12BindlessDescriptorAllocator::FreeDescriptor

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.h, строка 51 · prototype

```
void FD3D12BindlessDescriptorAllocator::FreeDescriptor(FRHIDescriptorHandle Handle)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266351)

<a id="sym-1266402"></a>

## FD3D12BindlessDescriptorAllocator::FreeDescriptors

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.h, строка 52 · prototype

```
void FD3D12BindlessDescriptorAllocator::FreeDescriptors(FRHIDescriptorAllocation Allocation,ERHIDescriptorTypeMask TypeMask)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266352)

<a id="sym-1266403"></a>

## FD3D12BindlessDescriptorAllocator::GetResourceHeapsCS

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.h, строка 54 · function

```
FCriticalSection & FD3D12BindlessDescriptorAllocator::GetResourceHeapsCS()
```

Границы Ctags · строки 54–54

```
54 Возвращает ResourceHeapsCS
```

<a id="sym-1266404"></a>

## FD3D12BindlessDescriptorAllocator::GetResourceCapacity

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.h, строка 56 · function

```
uint32 FD3D12BindlessDescriptorAllocator::GetResourceCapacity() const
```

Возвращает результат ResourceAllocator->GetCapacity без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–56

```
56 Возвращает ResourceAllocator->GetCapacity()
```

<a id="sym-1266405"></a>

## FD3D12BindlessDescriptorAllocator::GetSamplerCapacity

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.h, строка 57 · function

```
uint32 FD3D12BindlessDescriptorAllocator::GetSamplerCapacity() const
```

Возвращает результат SamplerAllocator->GetCapacity без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–57

```
57 Возвращает SamplerAllocator->GetCapacity()
```

<a id="sym-1266406"></a>

## FD3D12BindlessDescriptorAllocator::GetResourceAllocatedRange

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.h, строка 59 · function

```
bool FD3D12BindlessDescriptorAllocator::GetResourceAllocatedRange(FRHIDescriptorAllocatorRange & OutAllocatedRange) const
```

Возвращает результат ResourceAllocator->GetAllocatedRange с аргументами OutAllocatedRange. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–59

```
59 Возвращает ResourceAllocator->GetAllocatedRange(OutAllocatedRange)
```

<a id="sym-1266407"></a>

## FD3D12BindlessDescriptorAllocator::GetResourceAllocator

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.h, строка 62 · function

```
FRHIHeapDescriptorAllocator * FD3D12BindlessDescriptorAllocator::GetResourceAllocator()
```

AST · строки 62–62

```
62 Возвращает ResourceAllocator
```

<a id="sym-1266408"></a>

## FD3D12BindlessDescriptorAllocator::ResizeGrowAndAllocate

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.h, строка 67 · prototype

```
TOptional<FRHIDescriptorAllocation> FD3D12BindlessDescriptorAllocator::ResizeGrowAndAllocate(uint32 NumAllocations)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266350)

<a id="sym-1266409"></a>

## FD3D12BindlessSamplerManager::FD3D12BindlessSamplerManager

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.h, строка 84 · prototype

```
FD3D12BindlessSamplerManager::FD3D12BindlessSamplerManager()
```

Явное объявление · строки 84–84

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1266410"></a>

## FD3D12BindlessSamplerManager::FD3D12BindlessSamplerManager

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.h, строка 85 · prototype

```
FD3D12BindlessSamplerManager::FD3D12BindlessSamplerManager(FD3D12Device * InDevice,FD3D12BindlessDescriptorAllocator & InAllocator)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266340)

<a id="sym-1266411"></a>

## FD3D12BindlessSamplerManager::CleanupResources

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.h, строка 87 · prototype

```
void FD3D12BindlessSamplerManager::CleanupResources()
```

[Разбор связанной реализации](symbols-1267.md#sym-1266341)

<a id="sym-1266412"></a>

## FD3D12BindlessSamplerManager::InitializeDescriptor

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.h, строка 89 · prototype

```
void FD3D12BindlessSamplerManager::InitializeDescriptor(FRHIDescriptorHandle DstHandle,const FD3D12SamplerState * SamplerState)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266342)

<a id="sym-1266413"></a>

## FD3D12BindlessSamplerManager::OpenCommandList

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.h, строка 91 · prototype

```
void FD3D12BindlessSamplerManager::OpenCommandList(FD3D12CommandContext & Context)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266343)

<a id="sym-1266414"></a>

## FD3D12BindlessSamplerManager::CloseCommandList

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.h, строка 92 · prototype

```
void FD3D12BindlessSamplerManager::CloseCommandList(FD3D12CommandContext & Context)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266344)

<a id="sym-1266415"></a>

## FD3D12BindlessSamplerManager::GetExplicitHeapForContext

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.h, строка 94 · prototype

```
FD3D12DescriptorHeap * FD3D12BindlessSamplerManager::GetExplicitHeapForContext(FD3D12CommandContext & Context) const
```

[Разбор связанной реализации](symbols-1267.md#sym-1266345)

<a id="sym-1266416"></a>

## FD3D12BindlessSamplerManager::GetHeap

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.h, строка 96 · function

```
FD3D12DescriptorHeap * FD3D12BindlessSamplerManager::GetHeap() const
```

Возвращает результат GpuHeap.GetReference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–96

```
96 Возвращает GpuHeap.GetReference()
```

<a id="sym-1266417"></a>

## FD3D12BindlessSamplerManager::GetConfiguration

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.h, строка 97 · function

```
ERHIBindlessConfiguration FD3D12BindlessSamplerManager::GetConfiguration() const
```

AST · строки 97–97

```
97 Возвращает Configuration
```

<a id="sym-1266418"></a>

## FD3D12BindlessSamplerManager::GetTypeMask

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.h, строка 99 · function

```
ERHIDescriptorTypeMask FD3D12BindlessSamplerManager::GetTypeMask() const
```

AST · строки 99–102

```
101 Возвращает ERHIDescriptorTypeMask::Sampler
```

<a id="sym-1266419"></a>

## FD3D12BindlessSamplerManager::HandlesAllocation

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.h, строка 104 · function

```
bool FD3D12BindlessSamplerManager::HandlesAllocation(ERHIDescriptorType InType) const
```

AST · строки 104–107

```
106 Возвращает EnumHasAnyFlags(GetTypeMask(), RHIDescriptorTypeMaskFromType(InType))
```

<a id="sym-1266420"></a>

## FD3D12ContextBindlessState::FD3D12ContextBindlessState

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.h, строка 122 · prototype

```
FD3D12ContextBindlessState::FD3D12ContextBindlessState()
```

Явное объявление · строки 122–122

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1266421"></a>

## FD3D12ContextBindlessState::~FD3D12ContextBindlessState

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.h, строка 123 · function

```
FD3D12ContextBindlessState::~FD3D12ContextBindlessState()
```

Передаёт управление check с аргументами !bRefreshHeap. Сам вызов записан как отдельная инструкция.

AST · строки 123–126

```
125 Вызывает check(!bRefreshHeap)
```

<a id="sym-1266422"></a>

## FD3D12ContextBindlessState::RefreshDescriptorHeap

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.h, строка 128 · function

```
void FD3D12ContextBindlessState::RefreshDescriptorHeap()
```

Выполняет присваивание bRefreshHeap из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 128–131

```
130 Записывает в bRefreshHeap значение true
```

<a id="sym-1266423"></a>

## FMovingWindowMax::FMovingWindowMax

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.h, строка 139 · function

```
FMovingWindowMax::FMovingWindowMax()
```

AST · строки 139–144

```
140 Инициализирует — : RemoveNextIdx(0) , NumValuesUsed(0)
143 Операция — static_assert(ArraySize > 0, "ArraySize must be greater than zero");
```

<a id="sym-1266424"></a>

## FMovingWindowMax::PushValue

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.h, строка 146 · function

```
void FMovingWindowMax::PushValue(T Value)
```

AST · строки 146–158

```
148 Если (ArraySize == NumValuesUsed)
150   Записывает в ValuesArray[RemoveNextIdx] значение Value
151   Записывает в RemoveNextIdx значение (RemoveNextIdx + 1) % ArraySize
153 Иначе
155   Записывает в ValuesArray[NumValuesUsed] значение Value
156   Операция — ++NumValuesUsed
```

<a id="sym-1266425"></a>

## FMovingWindowMax::GetMax

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.h, строка 160 · function

```
T FMovingWindowMax::GetMax() const
```

AST · строки 160–168

```
162 Объявляет — T Max = static_cast<T>(0);
163 Цикл — for (int32 Index = 0; Index < NumValuesUsed; ++Index)
165   Записывает в Max значение FMath::Max(Max, ValuesArray[Index])
167 Возвращает Max
```

<a id="sym-1266426"></a>

## FD3D12BindlessResourceManager::FD3D12BindlessResourceManager

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.h, строка 182 · prototype

```
FD3D12BindlessResourceManager::FD3D12BindlessResourceManager()
```

Явное объявление · строки 182–182

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1266427"></a>

## FD3D12BindlessResourceManager::FD3D12BindlessResourceManager

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.h, строка 183 · prototype

```
FD3D12BindlessResourceManager::FD3D12BindlessResourceManager(FD3D12Device * InDevice,FD3D12BindlessDescriptorAllocator & InAllocator)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266353)

<a id="sym-1266428"></a>

## FD3D12BindlessResourceManager::CleanupResources

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.h, строка 185 · prototype

```
void FD3D12BindlessResourceManager::CleanupResources()
```

[Разбор связанной реализации](symbols-1267.md#sym-1266355)

<a id="sym-1266429"></a>

## FD3D12BindlessResourceManager::GarbageCollect

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.h, строка 187 · prototype

```
void FD3D12BindlessResourceManager::GarbageCollect()
```

[Разбор связанной реализации](symbols-1267.md#sym-1266359)

<a id="sym-1266430"></a>

## FD3D12BindlessResourceManager::Recycle

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.h, строка 188 · prototype

```
void FD3D12BindlessResourceManager::Recycle(FD3D12DescriptorHeap * DescriptorHeap)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266360)

<a id="sym-1266431"></a>

## FD3D12BindlessResourceManager::InitializeDescriptor

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.h, строка 190 · prototype

```
void FD3D12BindlessResourceManager::InitializeDescriptor(FRHIDescriptorHandle DstHandle,const FD3D12View * View)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266361)

<a id="sym-1266432"></a>

## FD3D12BindlessResourceManager::UpdateDescriptor

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.h, строка 191 · prototype

```
void FD3D12BindlessResourceManager::UpdateDescriptor(FD3D12ContextArray const & Contexts,FRHIDescriptorHandle DstHandle,const FD3D12View * View)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266362)

<a id="sym-1266433"></a>

## FD3D12BindlessResourceManager::FlushPendingDescriptorUpdates

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.h, строка 193 · prototype

```
void FD3D12BindlessResourceManager::FlushPendingDescriptorUpdates(FD3D12CommandContext & Context)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266363)

<a id="sym-1266434"></a>

## FD3D12BindlessResourceManager::OpenCommandList

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.h, строка 195 · prototype

```
void FD3D12BindlessResourceManager::OpenCommandList(FD3D12CommandContext & Context)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266364)

<a id="sym-1266435"></a>

## FD3D12BindlessResourceManager::CloseCommandList

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.h, строка 196 · prototype

```
void FD3D12BindlessResourceManager::CloseCommandList(FD3D12CommandContext & Context)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266365)

<a id="sym-1266436"></a>

## FD3D12BindlessResourceManager::FinalizeContext

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.h, строка 197 · prototype

```
void FD3D12BindlessResourceManager::FinalizeContext(FD3D12CommandContext & Context)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266366)

<a id="sym-1266437"></a>

## FD3D12BindlessResourceManager::GetHeap

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.h, строка 199 · prototype

```
FD3D12DescriptorHeap * FD3D12BindlessResourceManager::GetHeap(ERHIPipeline Pipeline) const
```

[Разбор связанной реализации](symbols-1267.md#sym-1266367)

<a id="sym-1266438"></a>

## FD3D12BindlessResourceManager::GetExplicitHeapForContext

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.h, строка 200 · prototype

```
FD3D12DescriptorHeap * FD3D12BindlessResourceManager::GetExplicitHeapForContext(FD3D12CommandContext & Context)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266368)

<a id="sym-1266439"></a>

## FD3D12BindlessResourceManager::GetConfiguration

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.h, строка 202 · function

```
ERHIBindlessConfiguration FD3D12BindlessResourceManager::GetConfiguration() const
```

AST · строки 202–202

```
202 Возвращает Configuration
```

<a id="sym-1266440"></a>

## FD3D12BindlessResourceManager::GrowCPUHeap

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.h, строка 205 · prototype

```
void FD3D12BindlessResourceManager::GrowCPUHeap(uint32 OriginalNumDescriptors,uint32 NewNumDescriptors)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266354)

Комментарий исходника

```
Called from FD3D12Adapter::AllocateBindlessResourceHandle
```

<a id="sym-1266441"></a>

## FD3D12BindlessResourceManager::GetTypeMask

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.h, строка 207 · function

```
ERHIDescriptorTypeMask FD3D12BindlessResourceManager::GetTypeMask() const
```

AST · строки 207–210

```
209 Возвращает ERHIDescriptorTypeMask::CBV | ERHIDescriptorTypeMask::SRV | ERHIDescriptorTypeMask::UAV
```

<a id="sym-1266442"></a>

## FD3D12BindlessResourceManager::HandlesAllocation

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.h, строка 212 · function

```
bool FD3D12BindlessResourceManager::HandlesAllocation(ERHIDescriptorType InType) const
```

AST · строки 212–215

```
214 Возвращает EnumHasAnyFlags(GetTypeMask(), RHIDescriptorTypeMaskFromType(InType))
```

<a id="sym-1266443"></a>

## FD3D12BindlessResourceManager::CopyCpuHeap

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.h, строка 218 · prototype

```
void FD3D12BindlessResourceManager::CopyCpuHeap(FD3D12DescriptorHeap * DestinationHeap)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266369)

<a id="sym-1266444"></a>

## FD3D12BindlessResourceManager::AssignHeapToState

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.h, строка 219 · prototype

```
void FD3D12BindlessResourceManager::AssignHeapToState(FD3D12ContextBindlessState & State)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266370)

<a id="sym-1266445"></a>

## FD3D12BindlessResourceManager::FinalizeHeapOnState

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.h, строка 220 · prototype

```
void FD3D12BindlessResourceManager::FinalizeHeapOnState(FD3D12ContextBindlessState & State)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266371)

<a id="sym-1266446"></a>

## FD3D12BindlessResourceManager::CheckRequestNewActiveGPUHeap

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.h, строка 222 · prototype

```
void FD3D12BindlessResourceManager::CheckRequestNewActiveGPUHeap()
```

[Разбор связанной реализации](symbols-1267.md#sym-1266372)

<a id="sym-1266447"></a>

## FD3D12BindlessResourceManager::AddActiveGPUHeap

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.h, строка 223 · prototype

```
int FD3D12BindlessResourceManager::AddActiveGPUHeap()
```

[Разбор связанной реализации](symbols-1267.md#sym-1266357)

<a id="sym-1266448"></a>

## FD3D12BindlessResourceManager::ReleaseGPUHeaps

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.h, строка 224 · prototype

```
void FD3D12BindlessResourceManager::ReleaseGPUHeaps()
```

[Разбор связанной реализации](symbols-1267.md#sym-1266356)

<a id="sym-1266449"></a>

## FD3D12BindlessResourceManager::UpdateInUseGPUHeaps

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.h, строка 225 · prototype

```
void FD3D12BindlessResourceManager::UpdateInUseGPUHeaps(bool bInUse)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266358)

<a id="sym-1266450"></a>

## FD3D12BindlessDescriptorManager::FD3D12BindlessDescriptorManager

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.h, строка 267 · prototype

```
FD3D12BindlessDescriptorManager::FD3D12BindlessDescriptorManager(FD3D12Device * InDevice,FD3D12BindlessDescriptorAllocator & InAllocator)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266373)

<a id="sym-1266451"></a>

## FD3D12BindlessDescriptorManager::~FD3D12BindlessDescriptorManager

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.h, строка 268 · prototype

```
FD3D12BindlessDescriptorManager::~FD3D12BindlessDescriptorManager()
```

[Разбор связанной реализации](symbols-1267.md#sym-1266374)

<a id="sym-1266452"></a>

## FD3D12BindlessDescriptorManager::Init

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.h, строка 270 · prototype

```
void FD3D12BindlessDescriptorManager::Init()
```

[Разбор связанной реализации](symbols-1267.md#sym-1266375)

<a id="sym-1266453"></a>

## FD3D12BindlessDescriptorManager::CleanupResources

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.h, строка 271 · prototype

```
void FD3D12BindlessDescriptorManager::CleanupResources()
```

[Разбор связанной реализации](symbols-1267.md#sym-1266376)

<a id="sym-1266454"></a>

## FD3D12BindlessDescriptorManager::GetAllocator

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.h, строка 273 · function

```
FD3D12BindlessDescriptorAllocator & FD3D12BindlessDescriptorManager::GetAllocator()
```

Границы Ctags · строки 273–276

```
275 Возвращает Allocator
```

<a id="sym-1266455"></a>

## FD3D12BindlessDescriptorManager::GetResourceManager

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.h, строка 278 · function

```
FD3D12BindlessResourceManager * FD3D12BindlessDescriptorManager::GetResourceManager() const
```

Возвращает результат ResourceManager.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 278–281

```
280 Возвращает ResourceManager.Get()
```

<a id="sym-1266456"></a>

## FD3D12BindlessDescriptorManager::GetSamplerManager

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.h, строка 283 · function

```
FD3D12BindlessSamplerManager * FD3D12BindlessDescriptorManager::GetSamplerManager() const
```

Возвращает результат SamplerManager.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 283–286

```
285 Возвращает SamplerManager.Get()
```

<a id="sym-1266457"></a>

## FD3D12BindlessDescriptorManager::GetConfiguration

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.h, строка 288 · function

```
ERHIBindlessConfiguration FD3D12BindlessDescriptorManager::GetConfiguration() const
```

AST · строки 288–291

```
290 Возвращает Configuration
```

<a id="sym-1266458"></a>

## FD3D12BindlessDescriptorManager::ImmediateFree

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.h, строка 293 · prototype

```
void FD3D12BindlessDescriptorManager::ImmediateFree(FRHIDescriptorHandle InHandle)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266379)

<a id="sym-1266459"></a>

## FD3D12BindlessDescriptorManager::DeferredFreeFromDestructor

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.h, строка 294 · prototype

```
void FD3D12BindlessDescriptorManager::DeferredFreeFromDestructor(FRHIDescriptorHandle InHandle)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266380)

<a id="sym-1266460"></a>

## FD3D12BindlessDescriptorManager::GarbageCollect

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.h, строка 296 · prototype

```
void FD3D12BindlessDescriptorManager::GarbageCollect()
```

[Разбор связанной реализации](symbols-1267.md#sym-1266377)

<a id="sym-1266461"></a>

## FD3D12BindlessDescriptorManager::Recycle

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.h, строка 297 · prototype

```
void FD3D12BindlessDescriptorManager::Recycle(FD3D12DescriptorHeap * DescriptorHeap)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266378)

<a id="sym-1266462"></a>

## FD3D12BindlessDescriptorManager::InitializeDescriptor

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.h, строка 299 · prototype

```
void FD3D12BindlessDescriptorManager::InitializeDescriptor(FRHIDescriptorHandle DstHandle,const FD3D12SamplerState * SamplerState)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266381)

<a id="sym-1266463"></a>

## FD3D12BindlessDescriptorManager::InitializeDescriptor

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.h, строка 300 · prototype

```
void FD3D12BindlessDescriptorManager::InitializeDescriptor(FRHIDescriptorHandle DstHandle,const FD3D12View * View)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266382)

<a id="sym-1266464"></a>

## FD3D12BindlessDescriptorManager::UpdateDescriptor

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.h, строка 301 · prototype

```
void FD3D12BindlessDescriptorManager::UpdateDescriptor(FD3D12ContextArray const & Contexts,FRHIDescriptorHandle DstHandle,const FD3D12View * SourceView)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266383)

<a id="sym-1266465"></a>

## FD3D12BindlessDescriptorManager::FinalizeContext

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.h, строка 303 · prototype

```
void FD3D12BindlessDescriptorManager::FinalizeContext(FD3D12CommandContext & Context)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266384)

<a id="sym-1266466"></a>

## FD3D12BindlessDescriptorManager::OpenCommandList

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.h, строка 305 · prototype

```
void FD3D12BindlessDescriptorManager::OpenCommandList(FD3D12CommandContext & Context)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266385)

<a id="sym-1266467"></a>

## FD3D12BindlessDescriptorManager::CloseCommandList

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.h, строка 306 · prototype

```
void FD3D12BindlessDescriptorManager::CloseCommandList(FD3D12CommandContext & Context)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266386)

<a id="sym-1266468"></a>

## FD3D12BindlessDescriptorManager::FlushPendingDescriptorUpdates

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.h, строка 308 · prototype

```
void FD3D12BindlessDescriptorManager::FlushPendingDescriptorUpdates(FD3D12CommandContext & Context)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266387)

<a id="sym-1266469"></a>

## FD3D12BindlessDescriptorManager::SetHeapsForRayTracing

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.h, строка 309 · prototype

```
void FD3D12BindlessDescriptorManager::SetHeapsForRayTracing(FD3D12CommandContext & Context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1266470"></a>

## FD3D12BindlessDescriptorManager::GetExplicitHeapsForContext

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.h, строка 311 · prototype

```
FD3D12DescriptorHeapPair FD3D12BindlessDescriptorManager::GetExplicitHeapsForContext(FD3D12CommandContext & Context,ERHIBindlessConfiguration InConfiguration)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266388)

<a id="sym-1266471"></a>

## FD3D12BindlessDescriptorManager::AllocateResourceHeapsForAllPipelines

Source/Runtime/D3D12RHI/Private/D3D12BindlessDescriptors.h, строка 314 · prototype

```
TRHIPipelineArray<FD3D12DescriptorHeapPtr> FD3D12BindlessDescriptorManager::AllocateResourceHeapsForAllPipelines(int32 InSize)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266389)

<a id="sym-1266472"></a>

## FD3D12Buffer::~FD3D12Buffer

Source/Runtime/D3D12RHI/Private/D3D12Buffer.cpp, строка 15 · function

```
FD3D12Buffer::~FD3D12Buffer()
```

AST · строки 15–28

```
17 Если (EnumHasAnyFlags(GetUsage(), EBufferUsageFlags::VertexBuffer) && GetParentDevice())
19   Объявляет — FD3D12CommandContext& DefaultContext = GetParentDevice()->GetDefaultCommandContext();
20   Вызывает DefaultContext.StateCache.ClearVertexBuffer(&ResourceLocation)
23 Объявляет — bool bTransient = ResourceLocation.IsTransient();
24 Если (!bTransient)
26   Вызывает D3D12BufferStats::UpdateBufferStats(*this, false)
```

<a id="sym-1266473"></a>

## FD3D12Buffer::UploadResourceData

Source/Runtime/D3D12RHI/Private/D3D12Buffer.cpp, строка 30 · function

```
void FD3D12Buffer::UploadResourceData(FD3D12CommandContext & CommandContext,ED3D12Access InDestinationD3D12Access,FD3D12ResourceLocation & DestinationResourceLocation,const FD3D12ResourceLocation & SourceResourceLocation,uint32 Size)
```

AST · строки 30–76

```
37 Объявляет — FD3D12Resource* Destination = DestinationResourceLocation.GetResource();
38 Вызывает check(Destination->GetDesc().Dimension == D3D12_RESOURCE_DIMENSION_BUFFER)
42 Объявляет — const ERHIPipeline Pipe = CommandContext.GetPipeline();
43 Объявляет — const ED3D12Access InitialAccess = Destination->GetInitialAccess();
46 Если (!Destination->RequiresResourceStateTracking())
48   Вызывает CommandContext.AddBarrier(Destination, InitialAccess, ED3D12Access::CopyDest, D3D12_RESOURCE_BARRIER_ALL_SUBRESOURCES)
51 Вызывает CommandContext.FlushResourceBarriers()
53 Вызывает CommandContext.CopyBufferRegionChecked( Destination->GetResource(), Destination->GetName(), DestinationResourceLocation.GetOffsetFromBaseOfResource(), SourceResourceLocation.GetResource()->GetResource(), FName(), SourceResourceLocation.GetOffsetFromBaseOfResource(), Size)
61 Если (InDestinationD3D12Access != ED3D12Access::CopyDest)
63   Вызывает CommandContext.AddBarrier(Destination, ED3D12Access::CopyDest, InDestinationD3D12Access, D3D12_RESOURCE_BARRIER_ALL_SUBRESOURCES)
66 Вызывает CommandContext.UpdateResidency(SourceResourceLocation.GetResource())
67 Вызывает CommandContext.UpdateResidency(Destination)
69 Вызывает CommandContext.ConditionalSplitCommandList()
72 Вызывает check(Destination->RequiresResourceStateTracking() || (Destination->GetDefaultAccess() == InDestinationD3D12Access))
75 Вызывает DestinationResourceLocation.UnlockPoolData()
```

<a id="sym-1266474"></a>

## AllocateUploadMemory

Source/Runtime/D3D12RHI/Private/D3D12Buffer.cpp, строка 78 · function

```
FD3D12ResourceLocation AllocateUploadMemory(FD3D12Device * Device,uint32 Size,uint32 Alignment)
```

AST · строки 78–90

```
80 Объявляет — FD3D12ResourceLocation Location(Device);
81 Если (!IsInRHIThread() && !IsInRenderingThread())
83   Вызывает Device->GetParentAdapter()->GetUploadHeapAllocator(Device->GetGPUIndex()).AllocUploadResource(Size, Alignment, Location)
85 Иначе
87   Вызывает Device->GetDefaultFastAllocator().Allocate(Size, Alignment, &Location)
89 Возвращает Location
```

<a id="sym-1266475"></a>

## AllocateUploadMemory

Source/Runtime/D3D12RHI/Private/D3D12Buffer.cpp, строка 92 · function

```
FD3D12ResourceLocation AllocateUploadMemory(FD3D12Buffer * Buffer,const FRHIBufferDesc & Desc)
```

AST · строки 92–95

```
94 Возвращает AllocateUploadMemory(Buffer->GetParentDevice(), Desc.Size, Buffer->BufferAlignment)
```

<a id="sym-1266476"></a>

## FD3D12CommandContext::CopyBufferRegionChecked

Source/Runtime/D3D12RHI/Private/D3D12Buffer.cpp, строка 97 · function

```
void FD3D12CommandContext::CopyBufferRegionChecked(ID3D12Resource * DestResource,const FName & DestName,uint64 DestOffset,ID3D12Resource * SourceResource,const FName & SourceName,uint64 SourceOffset,uint32 ByteCount)
```

AST · строки 97–114

```
103 Ветка препроцессора — #if ENABLE_COPY_BUFFER_REGION_CHECK
104   Вызывает RHI_BREADCRUMB_CHECK_SHIPPINGF(*this, DestOffset + ByteCount <= DestResource->GetDesc().Width, TEXT("Dest byte range out of bounds for: '%s'"), *DestName.ToString())
105   Вызывает RHI_BREADCRUMB_CHECK_SHIPPINGF(*this, SourceOffset + ByteCount <= SourceResource->GetDesc().Width, TEXT("Source byte range out of bounds for: '%s'"), *SourceName.ToString())
109 Вызывает GraphicsCommandList()->CopyBufferRegion( DestResource, DestOffset, SourceResource, SourceOffset, ByteCount )
```

<a id="sym-1266477"></a>

## FD3D12Buffer::UploadResourceDataViaCopyQueue

Source/Runtime/D3D12RHI/Private/D3D12Buffer.cpp, строка 116 · function

```
FD3D12SyncPointRef FD3D12Buffer::UploadResourceDataViaCopyQueue(FD3D12CommandContext & OwningContext,FResourceArrayUploadInterface * InResourceArray)
```

AST · строки 116–165

```
118 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UploadResourceDataViaCopyQueue)
121 Вызывает check(IsInRHIThread() || IsInRenderingThread())
122 Вызывает check(!(GetUsage() & EBufferUsageFlags::AnyDynamic))
124 Объявляет — uint32 BufferSize = GetSize();
127 Объявляет — FD3D12ResourceLocation SrcResourceLoc(GetParentDevice());
128 Объявляет — void* pData = GetParentDevice()->GetDefaultFastAllocator().Allocate(BufferSize, 4UL, &SrcResourceLoc);
129 Вызывает check(pData)
131 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CopyToUploadMemory)
132 Вызывает FMemory::Memcpy(pData, InResourceArray->GetResourceData(), BufferSize)
136 Объявляет — FD3D12Device* Device = SrcResourceLoc.GetParentDevice();
138 Объявляет — FD3D12SyncPointRef SyncPoint;
140 Объявляет — FD3D12CopyScope CopyScope(Device, ED3D12SyncPointType::GPUOnly);
141 Записывает в SyncPoint значение CopyScope.GetSyncPoint()
143 Вызывает RHI_BREADCRUMB_CHECK_SHIPPING(OwningContext, ResourceLocation.GetOffsetFromBaseOfResource() + BufferSize <= ResourceLocation.GetResource()->GetDesc().Width)
144 Вызывает RHI_BREADCRUMB_CHECK_SHIPPING(OwningContext, SrcResourceLoc.GetOffsetFromBaseOfResource() + BufferSize <= SrcResourceLoc.GetResource()->GetDesc().Width)
147 Вызывает CopyScope.Context.CopyCommandList()->CopyBufferRegion( ResourceLocation.GetResource()->GetResource(), ResourceLocation.GetOffsetFromBaseOfResource(), SrcResourceLoc.GetResource()->GetResource(), SrcResourceLoc.GetOffsetFromBaseOfResource(), BufferSize)
154 Вызывает CopyScope.Context.UpdateResidency(ResourceLocation.GetResource())
155 Вызывает CopyScope.Context.UpdateResidency(SrcResourceLoc.GetResource())
159 Вызывает ResourceLocation.UnlockPoolData()
162 Вызывает InResourceArray->Discard()
164 Возвращает SyncPoint
```

<a id="sym-1266478"></a>

## FD3D12Adapter::AllocateBuffer

Source/Runtime/D3D12RHI/Private/D3D12Buffer.cpp, строка 168 · function

```
void FD3D12Adapter::AllocateBuffer(FD3D12Device * Device,const D3D12_RESOURCE_DESC & InDesc,uint32 Size,EBufferUsageFlags InUsage,ED3D12ResourceStateMode InResourceStateMode,ED3D12Access InCreateD3D12Access,uint32 Alignment,FD3D12Buffer * Buffer,FD3D12ResourceLocation & ResourceLocation,ID3D12ResourceAllocator * ResourceAllocator,const TCHAR * InDebugName,const FName & OwnerName)
```

AST · строки 168–233

```
181 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(D3D12RHI::AllocateBuffer)
184 Если (Size == 0)
186   Вызывает UE_LOGF( LogD3D12RHI, Fatal, "Attempt to create zero-sized buffer '%ls', owner '%ls', usage 0x%x", InDebugName ? InDebugName : TEXT("(null)"), *OwnerName.ToString(), static_cast<uint32>(InUsage) )
193 Если (EnumHasAnyFlags(InUsage, EBufferUsageFlags::AnyDynamic))
195   Вызывает check(ResourceAllocator == nullptr)
196   Вызывает check(InResourceStateMode != ED3D12ResourceStateMode::MultiState)
197   Вызывает check(InCreateD3D12Access == ED3D12Access::GenericRead)
198   Вызывает GetUploadHeapAllocator(Device->GetGPUIndex()).AllocUploadResource(Size, Alignment, ResourceLocation)
199   Вызывает check(ResourceLocation.GetSize() >= Size)
201 Иначе
203   Если (ResourceAllocator)
205     Вызывает ResourceAllocator->AllocateResource( Device->GetGPUIndex(), D3D12_HEAP_TYPE_DEFAULT, InDesc, InDesc.Width, Alignment, InCreateD3D12Access, InResourceStateMode, InCreateD3D12Access, nullptr, InDebugName, ResourceLocation)
218   Иначе
220     Вызывает Device->GetDefaultBufferAllocator().AllocDefaultResource( D3D12_HEAP_TYPE_DEFAULT, InDesc, InUsage, InResourceStateMode, InCreateD3D12Access, ResourceLocation, Alignment, InDebugName)
230   Вызывает ResourceLocation.SetOwner(Buffer)
231   Вызывает check(ResourceLocation.GetSize() >= Size)
```

<a id="sym-1266479"></a>

## FD3D12Adapter::CreateRHIBuffer

Source/Runtime/D3D12RHI/Private/D3D12Buffer.cpp, строка 241 · function

```
FD3D12Buffer * FD3D12Adapter::CreateRHIBuffer(const D3D12_RESOURCE_DESC & InDesc,uint32 Alignment,const FRHIBufferCreateDesc & CreateDesc,ED3D12ResourceStateMode InResourceStateMode,ED3D12Access InCreateD3D12Access,bool bKeepUnlocked,ID3D12ResourceAllocator * ResourceAllocator)
```

AST · строки 241–318

```
250 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(D3D12RHI::CreateRHIBuffer)
251 Вызывает SCOPE_CYCLE_COUNTER(STAT_D3D12CreateBufferTime)
253 Вызывает LLM_SCOPE_DYNAMIC_STAT_OBJECTPATH_FNAME(CreateDesc.OwnerName, ELLMTagSet::Assets)
254 Вызывает LLM_SCOPE_DYNAMIC_STAT_OBJECTPATH_FNAME(CreateDesc.GetTraceClassName(), ELLMTagSet::AssetClasses)
255 Вызывает UE_TRACE_METADATA_SCOPE_ASSET_FNAME(CreateDesc.DebugName, CreateDesc.GetTraceClassName(), CreateDesc.OwnerName)
257 Вызывает check(InDesc.Width >= CreateDesc.Size)
259 Объявляет — const bool bDynamic = EnumHasAnyFlags(CreateDesc.Usage, EBufferUsageFlags::AnyDynamic);
260 Объявляет — FD3D12Buffer* BufferOut = nullptr;
267 Объявляет — FRHIGPUMask GPUMask = EnumHasAnyFlags(CreateDesc.Usage, EBufferUsageFlags::NNE) ? FRHIGPUMask::GPU0() : CreateDesc.GPUMask;
269 Объявляет — const uint32 FirstGPUIndex = GPUMask.GetFirstIndex();
271 Объявляет — FD3D12Buffer* NewBuffer0 = nullptr;
272 Записывает в BufferOut значение CreateLinkedObject<FD3D12Buffer>(GPUMask, [&](FD3D12Device* Device, FD3D12Buffer* FirstLinkedObject) { FD3D12Buffer* NewBuffer = new FD3D12Buffer(Device, CreateDesc); NewBuffer->BufferAlignment = Alignment; if (!bDynamic || (Device->GetGPUIndex() == FirstGPUIndex) || EnumHasAnyFlags(CreateDesc.Usage, EBufferUsageFlags::MultiGPUAllocate)) { AllocateBuffer( Device, InDesc, CreateDesc.Size, CreateDesc.Usage, InResourceStateMode, InCreateD3D12Access, Alignment, NewBuffer, NewBuffer->ResourceLocation, ResourceAllocator, CreateDesc.DebugName, CreateDesc.OwnerName); NewBuffer0 = NewBuffer; } else { check(NewBuffer0); FD3D12ResourceLocation::ReferenceNode(Device, NewBuffer->ResourceLocation, NewBuffer0->ResourceLocation); } // Unlock immediately if there is no initial data if (!bDynamic && !bKeepUnlocked) { NewBuffer->ResourceLocation.UnlockPoolData(); } return NewBuffer; })
312 Если (!BufferOut->ResourceLocation.IsTransient())
314   Вызывает D3D12BufferStats::UpdateBufferStats(*BufferOut, true)
317 Возвращает BufferOut
```

<a id="sym-1266480"></a>

## FD3D12Adapter::CreateRHIBuffer::__anon2939e8db0102

Source/Runtime/D3D12RHI/Private/D3D12Buffer.cpp, строка 273 · function

```
FD3D12Adapter::CreateRHIBuffer::__anon2939e8db0102(FD3D12Device* Device, FD3D12Buffer* FirstLinkedObject)
```

Лямбда AST · строки 273–309

```
272 Захват лямбды — [&]
274 Объявляет — FD3D12Buffer* NewBuffer = new FD3D12Buffer(Device, CreateDesc);
275 Записывает в NewBuffer->BufferAlignment значение Alignment
277 Если (!bDynamic || (Device->GetGPUIndex() == FirstGPUIndex) || EnumHasAnyFlags(CreateDesc.Usage, EBufferUsageFlags::MultiGPUAllocate))
279   Вызывает AllocateBuffer( Device, InDesc, CreateDesc.Size, CreateDesc.Usage, InResourceStateMode, InCreateD3D12Access, Alignment, NewBuffer, NewBuffer->ResourceLocation, ResourceAllocator, CreateDesc.DebugName, CreateDesc.OwnerName)
293   Записывает в NewBuffer0 значение NewBuffer
295 Иначе
297   Вызывает check(NewBuffer0)
298   Вызывает FD3D12ResourceLocation::ReferenceNode(Device, NewBuffer->ResourceLocation, NewBuffer0->ResourceLocation)
303 Если (!bDynamic && !bKeepUnlocked)
305   Вызывает NewBuffer->ResourceLocation.UnlockPoolData()
308 Возвращает NewBuffer
```

<a id="sym-1266481"></a>

## FD3D12Buffer::Rename

Source/Runtime/D3D12RHI/Private/D3D12Buffer.cpp, строка 320 · function

```
void FD3D12Buffer::Rename(FD3D12ContextArray const & Contexts,FD3D12ResourceLocation & NewLocation)
```

AST · строки 320–324

```
322 Вызывает FD3D12ResourceLocation::TransferOwnership(ResourceLocation, NewLocation)
323 Вызывает ResourceRenamed(Contexts)
```

<a id="sym-1266482"></a>

## FD3D12Buffer::RenameLDAChain

Source/Runtime/D3D12RHI/Private/D3D12Buffer.cpp, строка 326 · function

```
void FD3D12Buffer::RenameLDAChain(FD3D12ContextArray const & Contexts,FD3D12ResourceLocation & NewLocation)
```

AST · строки 326–348

```
330 Вызывает Rename(Contexts, NewLocation)
332 Если (GNumExplicitGPUsForRendering > 1)
334   Вызывает ensure(GetParentDevice() == NewLocation.GetParentDevice())
336   Если (EnumHasAnyFlags(GetUsage(), EBufferUsageFlags::MultiGPUAllocate) == false)
338     Вызывает ensure(IsHeadLink())
341     Цикл — for (auto NextBuffer = ++FLinkedObjectIterator(this); NextBuffer; ++NextBuffer)
343       Вызывает FD3D12ResourceLocation::ReferenceNode(NextBuffer->GetParentDevice(), NextBuffer->ResourceLocation, ResourceLocation)
344       Вызывает NextBuffer->ResourceRenamed(Contexts)
```

<a id="sym-1266483"></a>

## FD3D12Buffer::TakeOwnership

Source/Runtime/D3D12RHI/Private/D3D12Buffer.cpp, строка 350 · function

```
void FD3D12Buffer::TakeOwnership(FD3D12Buffer & Other)
```

AST · строки 350–360

```
352 Вызывает check(!Other.LockedData.bLocked)
355 Вызывает ReleaseOwnership()
358 Вызывает FRHIBuffer::TakeOwnership(Other)
359 Вызывает FD3D12ResourceLocation::TransferOwnership(ResourceLocation, Other.ResourceLocation)
```

<a id="sym-1266484"></a>

## FD3D12Buffer::ReleaseOwnership

Source/Runtime/D3D12RHI/Private/D3D12Buffer.cpp, строка 362 · function

```
void FD3D12Buffer::ReleaseOwnership()
```

AST · строки 362–375

```
364 Вызывает check(!LockedData.bLocked)
365 Вызывает check(IsHeadLink())
367 Вызывает FRHIBuffer::ReleaseOwnership()
369 Если (!ResourceLocation.IsTransient())
371   Вызывает D3D12BufferStats::UpdateBufferStats(*this, false)
374 Вызывает ResourceLocation.Clear()
```

<a id="sym-1266485"></a>

## FD3D12Buffer::GetResourceDescAndAlignment

Source/Runtime/D3D12RHI/Private/D3D12Buffer.cpp, строка 377 · function

```
void FD3D12Buffer::GetResourceDescAndAlignment(const FRHIBufferCreateDesc & CreateDesc,D3D12_RESOURCE_DESC & ResourceDesc,uint32 & Alignment)
```

AST · строки 377–424

```
379 Записывает в ResourceDesc значение CD3DX12_RESOURCE_DESC::Buffer(CreateDesc.Size)
382 Записывает в ResourceDesc.Width значение Align(ResourceDesc.Width, RHI_RAW_VIEW_ALIGNMENT)
384 Если (EnumHasAnyFlags(CreateDesc.Usage, EBufferUsageFlags::UnorderedAccess))
386   Обновляет ResourceDesc.Flags операцией |= с D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS
389 Если (!EnumHasAnyFlags(CreateDesc.Usage, EBufferUsageFlags::ShaderResource | EBufferUsageFlags::AccelerationStructure))
391   Обновляет ResourceDesc.Flags операцией |= с D3D12_RESOURCE_FLAG_DENY_SHADER_RESOURCE
394 Если (EnumHasAnyFlags(CreateDesc.Usage, EBufferUsageFlags::DrawIndirect))
396   Обновляет ResourceDesc.Flags операцией |= с D3D12RHI_RESOURCE_FLAG_ALLOW_INDIRECT_BUFFER
399 Если (EnumHasAnyFlags(CreateDesc.Usage, EBufferUsageFlags::Shared))
401   Обновляет ResourceDesc.Flags операцией |= с D3D12_RESOURCE_FLAG_ALLOW_SIMULTANEOUS_ACCESS
404 Ветка препроцессора — #if D3D12_RHI_RAYTRACING
405   Если (EnumHasAnyFlags(CreateDesc.Usage, EBufferUsageFlags::AccelerationStructure))
407     Обновляет ResourceDesc.Flags операцией |= с D3D12_RESOURCE_FLAG_RAYTRACING_ACCELERATION_STRUCTURE
411 Если (EnumHasAnyFlags(CreateDesc.Usage, EBufferUsageFlags::ReservedResource))
413   Вызывает checkf(CreateDesc.Stride <= GRHIGlobals.ReservedResources.TileSizeInBytes, TEXT("Reserved buffer stride %d must not be greater than the reserved resource tile size %d"), CreateDesc.Stride, GRHIGlobals.ReservedResources.TileSizeInBytes)
417   Записывает в Alignment значение GRHIGlobals.ReservedResources.TileSizeInBytes
419 Иначе
422   Записывает в Alignment значение (CreateDesc.Stride > 0) && (EnumHasAnyFlags(CreateDesc.Usage, EBufferUsageFlags::StructuredBuffer) || !EnumHasAnyFlags(CreateDesc.Usage, EBufferUsageFlags::ByteAddressBuffer | EBufferUsageFlags::DrawIndirect)) ? FMath::LeastCommonMultiplier(CreateDesc.Stride, RHI_RAW_VIEW_ALIGNMENT) : RHI_RAW_VIEW_ALIGNMENT
```

<a id="sym-1266486"></a>

## FD3D12Buffer::UpdateAllocationTags

Source/Runtime/D3D12RHI/Private/D3D12Buffer.cpp, строка 427 · function

```
void FD3D12Buffer::UpdateAllocationTags() const
```

AST · строки 427–465

```
429 Объявляет — FD3D12Resource* D3D12Resource = GetResource();
430 Если (D3D12Resource)
432   Объявляет — auto ExecuteUpdateAllocationTags = [](uint64 LLMPtr, uint64 TracePtr, uint64 Size, bool bVideoMemory=true) { // PLATFORM_WINDOWS does not perform per buffer LLM tracking currently #if !PLATFORM_WINDOWS LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelFree(ELLMTracker::Default, (const void*)LLMPtr)); LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelAlloc(ELLMTracker::Default, (const void*)LLMPtr, Size)); #endif // #if !PLATFORM_WINDOWS #if D3D12RHI_PLATFORM_HAS_UNIFIED_MEMORY bVideoMemory = false; #endif #if UE_MEMORY_TRACE_ENABLED if (UE_TRACE_CHANNELEXPR_IS_ENABLED(MemAllocChannel)) { MemoryTrace_UpdateAlloc(TracePtr, bVideoMemory ? EMemoryTraceRootHeap::VideoMemory : EMemoryTraceRootHeap::SystemMemory); } #endif };
452   Если (D3D12Resource->IsReservedResource())
454     Вызывает D3D12Resource->GetBackingHeapsGpuAddresses(ExecuteUpdateAllocationTags)
456     Вызывает ExecuteUpdateAllocationTags((uint64)D3D12Resource->ReservedResourceData.Get(), (uint64)D3D12Resource->ReservedResourceData.Get(), sizeof(FD3D12Resource::FD3D12ReservedResourceData), false)
458   Иначе
460     Объявляет — FD3D12ResourceLocation::EAllocatorType AllocatorType = ResourceLocation.GetAllocatorType();
461     Объявляет — uint64 AddressForLLM = (AllocatorType == FD3D12ResourceLocation::AT_Pool || AllocatorType == FD3D12ResourceLocation::AT_Default) ? (uint64)ResourceLocation.GetAddressForLLMTracking() : ResourceLocation.GetGPUVirtualAddress();
462     Вызывает ExecuteUpdateAllocationTags(AddressForLLM, (uint64)ResourceLocation.GetGPUVirtualAddress(), ResourceLocation.GetSize())
```

<a id="sym-1266487"></a>

## FD3D12Buffer::UpdateAllocationTags::__anon2939e8db0202

Source/Runtime/D3D12RHI/Private/D3D12Buffer.cpp, строка 433 · function

```
FD3D12Buffer::UpdateAllocationTags::__anon2939e8db0202(uint64 LLMPtr, uint64 TracePtr, uint64 Size, bool bVideoMemory=true)
```

Лямбда AST · строки 433–450

```
432 Захват лямбды — []
435 Ветка препроцессора — #if !PLATFORM_WINDOWS
436   Вызывает LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelFree(ELLMTracker::Default, (const void*)LLMPtr))
437   Вызывает LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelAlloc(ELLMTracker::Default, (const void*)LLMPtr, Size))
440 Ветка препроцессора — #if D3D12RHI_PLATFORM_HAS_UNIFIED_MEMORY
441   Записывает в bVideoMemory значение false
444 Ветка препроцессора — #if UE_MEMORY_TRACE_ENABLED
445   Если (UE_TRACE_CHANNELEXPR_IS_ENABLED(MemAllocChannel))
447     Вызывает MemoryTrace_UpdateAlloc(TracePtr, bVideoMemory ? EMemoryTraceRootHeap::VideoMemory : EMemoryTraceRootHeap::SystemMemory)
```

<a id="sym-1266488"></a>

## FD3D12DynamicRHI::RHIUpdateAllocationTags

Source/Runtime/D3D12RHI/Private/D3D12Buffer.cpp, строка 467 · function

```
void FD3D12DynamicRHI::RHIUpdateAllocationTags(FRHICommandListBase & RHICmdList,FRHIBuffer * BufferRHI)
```

AST · строки 467–471

```
469 Вызывает check(RHICmdList.IsBottomOfPipe())
470 Вызывает FD3D12DynamicRHI::ResourceCast(BufferRHI)->UpdateAllocationTags()
```

<a id="sym-1266489"></a>

## FD3D12DynamicRHI::CreateBufferInternal

Source/Runtime/D3D12RHI/Private/D3D12Buffer.cpp, строка 474 · function

```
FD3D12DynamicRHI::FCreateBufferInternalResult FD3D12DynamicRHI::CreateBufferInternal(const FRHIBufferCreateDesc & CreateDesc,bool bHasInitialData,ID3D12ResourceAllocator * ResourceAllocator)
```

AST · строки 474–519

```
476 Объявляет — D3D12_RESOURCE_DESC Desc{};
477 Объявляет — uint32 Alignment{};
478 Вызывает FD3D12Buffer::GetResourceDescAndAlignment(CreateDesc, Desc, Alignment)
480 Объявляет — ED3D12ResourceStateMode StateMode = EnumHasAllFlags(CreateDesc.Usage, EBufferUsageFlags::AccelerationStructure) ? ED3D12ResourceStateMode::SingleState : ED3D12ResourceStateMode::Default;
484 Объявляет — const bool bIsDynamic = EnumHasAnyFlags(CreateDesc.Usage, EBufferUsageFlags::AnyDynamic);
486 Если (EnumHasAnyFlags(CreateDesc.Usage, EBufferUsageFlags::ReservedResource))
488   Вызывает checkf(!bHasInitialData, TEXT("Reserved resources may not have initial data"))
489   Вызывает checkf(!bIsDynamic, TEXT("Reserved resources may not be dynamic"))
490   Вызывает checkf(!ResourceAllocator, TEXT("Reserved resources may not use a custom resource allocator"))
493 Объявляет — const D3D12_HEAP_TYPE HeapType = bIsDynamic ? D3D12_HEAP_TYPE_UPLOAD : D3D12_HEAP_TYPE_DEFAULT;
494 Объявляет — const FD3D12Resource::FD3D12ResourceTypeHelper Type(Desc, HeapType);
497 Объявляет — const bool bSupportResourceStateTracking = !bIsDynamic && FD3D12DefaultBufferAllocator::IsPlacedResource(Desc.Flags, StateMode, Alignment) && Type.bWritable;
500 Объявляет — const ED3D12Access DesiredD3D12Access = bSupportResourceStateTracking ? Type.GetOptimalInitialD3D12Access(ConvertToD3D12Access(CreateDesc.InitialState), false) : FD3D12DefaultBufferAllocator::GetDefaultInitialD3D12Access(HeapType, CreateDesc.Usage, StateMode);
505 Объявляет — const ED3D12Access CreatED3D12Access = (bHasInitialData && bSupportResourceStateTracking) ? ED3D12Access::CopyDest : DesiredD3D12Access;
508 Объявляет — FD3D12Buffer* Buffer = GetAdapter().CreateRHIBuffer( Desc, Alignment, CreateDesc, StateMode, CreatED3D12Access, bHasInitialData, ResourceAllocator);
516 Вызывает check(Buffer->ResourceLocation.IsValid())
518 Возвращает FCreateBufferInternalResult{ Buffer, DesiredD3D12Access }
```

<a id="sym-1266490"></a>

## CreateBufferInitializerForWriting

Source/Runtime/D3D12RHI/Private/D3D12Buffer.cpp, строка 521 · function

```
FRHIBufferInitializer CreateBufferInitializerForWriting(FRHICommandListBase & RHICmdList,const FD3D12DynamicRHI::FCreateBufferInternalResult & CreateResult,const FRHIBufferCreateDesc & CreateDesc)
```

AST · строки 521–561

```
523 Объявляет — FD3D12Buffer* Buffer = CreateResult.Buffer;
524 Объявляет — ED3D12Access DesiredD3D12Access = CreateResult.DesiredD3D12Access;
526 Если (EnumHasAnyFlags(CreateDesc.Usage, EBufferUsageFlags::AnyDynamic))
529   Объявляет — const FD3D12ResourceLocation& UploadLocation = Buffer->ResourceLocation;
530   Возвращает UE::RHICore::FDefaultBufferInitializer(RHICmdList, Buffer, UploadLocation.GetMappedBaseAddress(), UploadLocation.GetSize())
533 Объявляет — FD3D12ResourceLocation UploadLocation(AllocateUploadMemory(Buffer, CreateDesc));
536 Объявляет — void* WritableData = UploadLocation.GetMappedBaseAddress();
538 Возвращает UE::RHICore::FCustomBufferInitializer(RHICmdList, Buffer, WritableData, CreateDesc.Size, [Buffer = TRefCountPtr<FD3D12Buffer>(Buffer), DesiredD3D12Access, UploadLocation = MoveTemp(UploadLocation)](FRHICommandListBase& RHICmdList) mutable { RHICmdList.EnqueueLambda( [Buffer = Buffer.GetReference(), DesiredD3D12Access, UploadLocation = MoveTemp(UploadLocation)](FRHICommandListBase& ExecutingCmdList) { const FRHIGPUMask EffectiveMask = ExecutingCmdList.GetGPUMask(); for (uint32 GPUIndex : EffectiveMask) { FD3D12CommandContext& CommandContext = FD3D12CommandContext::Get(ExecutingCmdList, GPUIndex); FD3D12Buffer* DeviceBuffer = CommandContext.RetrieveObject<FD3D12Buffer>(Buffer, GPUIndex); Buffer->UploadResourceData( CommandContext, DesiredD3D12Access, DeviceBuffer->ResourceLocation, UploadLocation, Buffer->GetSize()); } }); return TRefCountPtr<FRHIBuffer>(MoveTemp(Buffer)); })
```

<a id="sym-1266491"></a>

## CreateBufferInitializerForWriting::__anon2939e8db0302

Source/Runtime/D3D12RHI/Private/D3D12Buffer.cpp, строка 540 · function

```
CreateBufferInitializerForWriting::__anon2939e8db0302(FRHICommandListBase& RHICmdList)
```

Лямбда AST · строки 540–560

```
539 Захват лямбды — [Buffer = TRefCountPtr<FD3D12Buffer>(Buffer), DesiredD3D12Access, UploadLocation = MoveTemp(UploadLocation)]
541 Вызывает RHICmdList.EnqueueLambda( [Buffer = Buffer.GetReference(), DesiredD3D12Access, UploadLocation = MoveTemp(UploadLocation)](FRHICommandListBase& ExecutingCmdList) { const FRHIGPUMask EffectiveMask = ExecutingCmdList.GetGPUMask(); for (uint32 GPUIndex : EffectiveMask) { FD3D12CommandContext& CommandContext = FD3D12CommandContext::Get(ExecutingCmdList, GPUIndex); FD3D12Buffer* DeviceBuffer = CommandContext.RetrieveObject<FD3D12Buffer>(Buffer, GPUIndex); Buffer->UploadResourceData( CommandContext, DesiredD3D12Access, DeviceBuffer->ResourceLocation, UploadLocation, Buffer->GetSize()); } })
559 Возвращает TRefCountPtr<FRHIBuffer>(MoveTemp(Buffer))
```

<a id="sym-1266492"></a>

## CreateBufferInitializerForWriting::__anon2939e8db0302::__anon2939e8db0402

Source/Runtime/D3D12RHI/Private/D3D12Buffer.cpp, строка 543 · function

```
CreateBufferInitializerForWriting::__anon2939e8db0302::__anon2939e8db0402(FRHICommandListBase& ExecutingCmdList)
```

Лямбда AST · строки 543–557

```
542 Захват лямбды — [Buffer = Buffer.GetReference(), DesiredD3D12Access, UploadLocation = MoveTemp(UploadLocation)]
544 Объявляет — const FRHIGPUMask EffectiveMask = ExecutingCmdList.GetGPUMask();
545 Перебор — for (uint32 GPUIndex : EffectiveMask)
547   Объявляет — FD3D12CommandContext& CommandContext = FD3D12CommandContext::Get(ExecutingCmdList, GPUIndex);
548   Объявляет — FD3D12Buffer* DeviceBuffer = CommandContext.RetrieveObject<FD3D12Buffer>(Buffer, GPUIndex);
550   Вызывает Buffer->UploadResourceData( CommandContext, DesiredD3D12Access, DeviceBuffer->ResourceLocation, UploadLocation, Buffer->GetSize())
```

<a id="sym-1266493"></a>

## FD3D12DynamicRHI::RHICreateBufferInitializer

Source/Runtime/D3D12RHI/Private/D3D12Buffer.cpp, строка 563 · function

```
FRHIBufferInitializer FD3D12DynamicRHI::RHICreateBufferInitializer(FRHICommandListBase & RHICmdList,const FRHIBufferCreateDesc & CreateDesc)
```

AST · строки 563–635

```
565 Вызывает LLM_SCOPE_DYNAMIC_STAT_OBJECTPATH_FNAME(CreateDesc.OwnerName, ELLMTagSet::Assets)
566 Вызывает LLM_SCOPE_DYNAMIC_STAT_OBJECTPATH_FNAME(CreateDesc.GetTraceClassName(), ELLMTagSet::AssetClasses)
567 Вызывает UE_TRACE_METADATA_SCOPE_ASSET_FNAME(CreateDesc.DebugName, CreateDesc.GetTraceClassName(), CreateDesc.OwnerName)
569 Если (CreateDesc.IsNull())
571   Объявляет — FD3D12Buffer* Buffer = GetAdapter().CreateLinkedObject<FD3D12Buffer>( CreateDesc.GPUMask, [CreateDesc](FD3D12Device* Device, FD3D12Buffer* FirstLinkedObject) { return new FD3D12Buffer(Device, CreateDesc); });
578   Возвращает UE::RHICore::FDefaultBufferInitializer(RHICmdList, Buffer)
581 Ветка препроцессора — #if D3D12RHI_PLATFORM_HAS_UNIFIED_MEMORY
583   Объявляет — constexpr bool bCreateAsCopyDest = false;
584   Объявляет — FCreateBufferInternalResult CreateResult = CreateBufferInternal(CreateDesc, bCreateAsCopyDest, nullptr);
586   Объявляет — const FD3D12ResourceLocation& UploadLocation = CreateResult.Buffer->ResourceLocation;
588   Объявляет — void* const WritableData = reinterpret_cast<void*>(UploadLocation.GetGPUVirtualAddress());
589   Объявляет — const uint64 WritableSize = UploadLocation.GetSize();
591   Возвращает UE::RHICore::CreateUnifiedMemoryBufferInitializer(RHICmdList, CreateDesc, CreateResult.Buffer, WritableData)
592   Ветка препроцессора — #else
593     Объявляет — const bool bCreateAsCopyDest = (CreateDesc.InitAction != ERHIBufferInitAction::Default);
595     Объявляет — FCreateBufferInternalResult CreateResult = CreateBufferInternal(CreateDesc, bCreateAsCopyDest, nullptr);
597     Если (CreateDesc.InitAction == ERHIBufferInitAction::Default)
600       Возвращает UE::RHICore::FDefaultBufferInitializer(RHICmdList, CreateResult.Buffer)
604     Если (CreateDesc.InitAction == ERHIBufferInitAction::ResourceArray)
606       Объявляет — FRHIBufferInitializer Initializer = CreateBufferInitializerForWriting(RHICmdList, CreateResult, CreateDesc);
609       Объявляет — FResourceArrayUploadInterface* InitialData = CreateDesc.InitialData;
610       Вызывает Initializer.WriteData(InitialData->GetResourceData(), InitialData->GetResourceDataSize())
613       Вызывает InitialData->Discard()
615       Возвращает MoveTemp(Initializer)
618     Если (CreateDesc.InitAction == ERHIBufferInitAction::Zeroed)
620       Объявляет — FRHIBufferInitializer Initializer = CreateBufferInitializerForWriting(RHICmdList, CreateResult, CreateDesc);
623       Вызывает Initializer.FillWithValue(0)
625       Возвращает MoveTemp(Initializer)
628     Если (CreateDesc.InitAction == ERHIBufferInitAction::Initializer)
630       Возвращает CreateBufferInitializerForWriting(RHICmdList, CreateResult, CreateDesc)
633     Возвращает UE::RHICore::HandleUnknownBufferInitializerInitAction(RHICmdList, CreateDesc)
```

<a id="sym-1266494"></a>

## FD3D12DynamicRHI::RHICreateBufferInitializer::__anon2939e8db0502

Source/Runtime/D3D12RHI/Private/D3D12Buffer.cpp, строка 574 · function

```
FD3D12DynamicRHI::RHICreateBufferInitializer::__anon2939e8db0502(FD3D12Device* Device, FD3D12Buffer* FirstLinkedObject)
```

Лямбда AST · строки 574–576

```
573 Захват лямбды — [CreateDesc]
575 Возвращает new FD3D12Buffer(Device, CreateDesc)
```

<a id="sym-1266495"></a>

## FD3D12DynamicRHI::LockBuffer

Source/Runtime/D3D12RHI/Private/D3D12Buffer.cpp, строка 637 · function

```
void * FD3D12DynamicRHI::LockBuffer(FRHICommandListBase & RHICmdList,FD3D12Buffer * Buffer,uint32 BufferSize,EBufferUsageFlags BufferUsage,uint32 Offset,uint32 Size,EResourceLockMode LockMode)
```

AST · строки 637–762

```
639 Вызывает SCOPE_CYCLE_COUNTER(STAT_D3D12LockBufferTime)
640 Вызывает UE_TRACE_METADATA_SCOPE_ASSET_FNAME(Buffer->GetName(), Buffer->GetName(), Buffer->GetOwnerName())
642 Вызывает checkf(Size <= BufferSize, TEXT("Requested lock size %u is larger than the total size %u for buffer '%s'."), Size, BufferSize, *Buffer->GetName().ToString())
644 Объявляет — FD3D12LockedResource& LockedData = Buffer->LockedData;
645 Вызывает check(LockedData.bLocked == false)
647 Объявляет — FD3D12Adapter& Adapter = GetAdapter();
649 Объявляет — void* Data = nullptr;
652 Если (EnumHasAnyFlags(BufferUsage, EBufferUsageFlags::AnyDynamic))
654   Вызывает check(LockMode == RLM_WriteOnly || LockMode == RLM_WriteOnly_NoOverwrite)
656   Если (LockedData.bHasNeverBeenLocked || LockMode == RLM_WriteOnly_NoOverwrite)
659     Записывает в Data значение Buffer->ResourceLocation.GetMappedBaseAddress()
660     Вызывает check(!!Data)
662   Иначе
664     Объявляет — FD3D12Device* Device = Buffer->GetParentDevice();
666     Объявляет — FD3D12ResourceLocation NewLocation(Device);
667     Записывает в Data значение Adapter.GetUploadHeapAllocator(Device->GetGPUIndex()).AllocUploadResource(BufferSize, Buffer->BufferAlignment, NewLocation)
669     Вызывает RHICmdList.EnqueueLambdaMultiPipe(GetEnabledRHIPipelines(), FRHICommandListBase::EThreadFence::Enabled, TEXT("FD3D12DynamicRHI::LockBuffer"), [ Resource = Buffer, NewLocation = MoveTemp(NewLocation) ](FD3D12ContextArray const& Contexts) mutable { const static FLazyName ExecuteName(TEXT("FRHICommandRenameUploadBuffer::Execute")); UE_TRACE_METADATA_SCOPE_ASSET_FNAME(Resource->GetName(), ExecuteName, Resource->GetOwnerName()); for (FD3D12Buffer& DeviceBuffer : *Resource) { for (FD3D12CommandContextBase* ContextBase : Contexts) { if (FD3D12CommandContext* Context = ContextBase ? ContextBase->GetSingleDeviceContext(DeviceBuffer.GetParentDevice()->GetGPUIndex()) : nullptr) { // Clear the resource if still bound to make sure the SRVs are rebound again on next operation. This needs to happen // on the RHI timeline when this command runs at the top of the pipe (which can happen when locking buffers in // RLM_WriteOnly_NoOverwrite mode). Context->ConditionalClearShaderResource(&DeviceBuffer.ResourceLocation, EShaderParameterTypeMask::SRVMask); } } } #if UE_MEMORY_TRACE_ENABLED // This memory trace happens before RenameLDAChain so the old & new GPU addresses are correct MemoryTrace_ReallocFree(Resource->ResourceLocation.GetGPUVirtualAddress(), EMemoryTraceRootHeap::VideoMemory); MemoryTrace_ReallocAlloc(NewLocation.GetGPUVirtualAddress(), Resource->ResourceLocation.GetSize(), Resource->BufferAlignment, EMemoryTraceRootHeap::VideoMemory); #endif Resource->RenameLDAChain(Contexts, NewLocation); })
701 Иначе
704   Объявляет — FD3D12Device* Device = Buffer->GetParentDevice();
705   Объявляет — FD3D12Resource* pResource = Buffer->ResourceLocation.GetResource();
708   Если (LockMode == RLM_ReadOnly)
710     Записывает в LockedData.bLockedForReadOnly значение true
712     Объявляет — FD3D12Resource* StagingBuffer = nullptr;
714     Объявляет — const FRHIGPUMask Node = Device->GetGPUMask();
715     Вызывает VERIFYD3D12RESULT(Adapter.CreateBuffer(D3D12_HEAP_TYPE_READBACK, Node, Node, Offset + Size, &StagingBuffer, nullptr))
718     Вызывает RHICmdList.EnqueueLambda([Node, StagingBuffer, pResource, Buffer, Offset, Size](FRHICommandListBase& ExecutingCmdList) { FD3D12CommandContext& Context = FD3D12CommandContext::Get(ExecutingCmdList, Node.GetFirstIndex()); uint64 SubAllocOffset = Buffer->ResourceLocation.GetOffsetFromBaseOfResource(); FScopedResourceBarrier ScopeResourceBarrierSource( Context, pResource, ED3D12Access::CopySrc, 0); // Don't need to transition upload heaps Context.FlushResourceBarriers(); // Must flush so the desired state is actually set. Context.UpdateResidency(StagingBuffer); Context.UpdateResidency(pResource); Context.CopyBufferRegionChecked( StagingBuffer->GetResource(), StagingBuffer->GetName(), 0, pResource->GetResource(), pResource->GetName(), SubAllocOffset + Offset, Size); })
742     Вызывает RHICmdList.GetAsImmediate().SubmitAndBlockUntilGPUIdle()
744     Вызывает LockedData.ResourceLocation.AsStandAlone(StagingBuffer, Size)
745     Записывает в Data значение LockedData.ResourceLocation.GetMappedBaseAddress()
747   Иначе
750     Записывает в Data значение Adapter.GetUploadHeapAllocator(Device->GetGPUIndex()).AllocUploadResource(Size, D3D12_TEXTURE_DATA_PLACEMENT_ALIGNMENT, LockedData.ResourceLocation)
754 Записывает в LockedData.LockOffset значение Offset
755 Записывает в LockedData.LockSize значение Size
756 Записывает в LockedData.bLocked значение true
757 Записывает в LockedData.bHasNeverBeenLocked значение false
760 Вызывает check(Data != nullptr)
761 Возвращает Data
```

<a id="sym-1266496"></a>

## FD3D12DynamicRHI::LockBuffer::__anon2939e8db0602

Source/Runtime/D3D12RHI/Private/D3D12Buffer.cpp, строка 674 · function

```
FD3D12DynamicRHI::LockBuffer::__anon2939e8db0602(FD3D12ContextArray const& Contexts)
```

Лямбда AST · строки 674–698

```
670 Захват лямбды — [ Resource = Buffer, NewLocation = MoveTemp(NewLocation) ]
675 Объявляет — const static FLazyName ExecuteName(TEXT("FRHICommandRenameUploadBuffer::Execute"));
676 Вызывает UE_TRACE_METADATA_SCOPE_ASSET_FNAME(Resource->GetName(), ExecuteName, Resource->GetOwnerName())
678 Перебор — for (FD3D12Buffer& DeviceBuffer : *Resource)
680   Перебор — for (FD3D12CommandContextBase* ContextBase : Contexts)
682     Если (FD3D12CommandContext* Context = ContextBase ? ContextBase->GetSingleDeviceContext(DeviceBuffer.GetParentDevice()->GetGPUIndex()) : nullptr)
687       Вызывает Context->ConditionalClearShaderResource(&DeviceBuffer.ResourceLocation, EShaderParameterTypeMask::SRVMask)
692 Ветка препроцессора — #if UE_MEMORY_TRACE_ENABLED
694   Вызывает MemoryTrace_ReallocFree(Resource->ResourceLocation.GetGPUVirtualAddress(), EMemoryTraceRootHeap::VideoMemory)
695   Вызывает MemoryTrace_ReallocAlloc(NewLocation.GetGPUVirtualAddress(), Resource->ResourceLocation.GetSize(), Resource->BufferAlignment, EMemoryTraceRootHeap::VideoMemory)
697 Вызывает Resource->RenameLDAChain(Contexts, NewLocation)
```

<a id="sym-1266497"></a>

## FD3D12DynamicRHI::LockBuffer::__anon2939e8db0702

Source/Runtime/D3D12RHI/Private/D3D12Buffer.cpp, строка 719 · function

```
FD3D12DynamicRHI::LockBuffer::__anon2939e8db0702(FRHICommandListBase& ExecutingCmdList)
```

Лямбда AST · строки 719–740

```
718 Захват лямбды — [Node, StagingBuffer, pResource, Buffer, Offset, Size]
720 Объявляет — FD3D12CommandContext& Context = FD3D12CommandContext::Get(ExecutingCmdList, Node.GetFirstIndex());
721 Объявляет — uint64 SubAllocOffset = Buffer->ResourceLocation.GetOffsetFromBaseOfResource();
723 Объявляет — FScopedResourceBarrier ScopeResourceBarrierSource( Context, pResource, ED3D12Access::CopySrc, 0);
730 Вызывает Context.FlushResourceBarriers()
732 Вызывает Context.UpdateResidency(StagingBuffer)
733 Вызывает Context.UpdateResidency(pResource)
735 Вызывает Context.CopyBufferRegionChecked( StagingBuffer->GetResource(), StagingBuffer->GetName(), 0, pResource->GetResource(), pResource->GetName(), SubAllocOffset + Offset, Size)
```

<a id="sym-1266498"></a>

## FD3D12DynamicRHI::UnlockBuffer

Source/Runtime/D3D12RHI/Private/D3D12Buffer.cpp, строка 764 · function

```
void FD3D12DynamicRHI::UnlockBuffer(FRHICommandListBase & RHICmdList,FD3D12Buffer * Buffer,EBufferUsageFlags BufferUsage)
```

AST с фрагментами · строки 764–834

```
766 Вызывает SCOPE_CYCLE_COUNTER(STAT_D3D12UnlockBufferTime)
768 Объявляет — FD3D12LockedResource& LockedData = Buffer->LockedData;
769 Вызывает check(LockedData.bLocked == true)
772 Если (EnumHasAnyFlags(BufferUsage, EBufferUsageFlags::AnyDynamic))
776 Иначе
776   Если (LockedData.bLockedForReadOnly)
780   Иначе
783     Вызывает check(Buffer->IsHeadLink())
785     Фрагмент с неоднозначным синтаксисом — RHICmdList.EnqueueLambda([
786     Ветка препроцессора — #if EXECUTE_DEBUG_COMMAND_LISTS
787       Фрагмент с неоднозначным синтаксисом — this, #endif RootBuffer = Buffer, LockedData = MoveTemp(LockedData) ](FRHICommandListBase& ExecutingCmdList)
793       Перебор — for (FD3D12Buffer& Buffer : *RootBuffer)
795         Объявляет — FD3D12CommandContext& Context = FD3D12CommandContext::Get(ExecutingCmdList, Buffer.GetParentDevice()->GetGPUIndex());
797         Объявляет — FD3D12Resource* SourceResource = LockedData.ResourceLocation.GetResource();
798         Объявляет — uint32 SourceFullOffset = LockedData.ResourceLocation.GetOffsetFromBaseOfResource();
800         Объявляет — FD3D12Resource* DestResource = Buffer.ResourceLocation.GetResource();
801         Объявляет — uint32 DestFullOffset = Buffer.ResourceLocation.GetOffsetFromBaseOfResource() + LockedData.LockOffset;
804         Вызывает Context.ConditionalClearShaderResource(&Buffer.ResourceLocation, EShaderParameterTypeMask::SRVMask)
806         Объявляет — FScopedResourceBarrier ScopeResourceBarrierDest( Context, DestResource, ED3D12Access::CopyDest, 0);
813         Вызывает Context.FlushResourceBarriers()
815         Вызывает Context.UpdateResidency(DestResource)
816         Вызывает Context.UpdateResidency(SourceResource)
818         Вызывает Context.CopyBufferRegionChecked( DestResource->GetResource(), DestResource->GetName(), DestFullOffset, SourceResource->GetResource(), SourceResource->GetName(), SourceFullOffset, LockedData.LockSize )
826         Вызывает Context.ConditionalSplitCommandList()
828         Вызывает DEBUG_RHI_EXECUTE_COMMAND_LIST(this)
830       Фрагмент с неоднозначным синтаксисом — )
830       Операция — ;
833 Вызывает LockedData.Reset()
```

<a id="sym-1266499"></a>

## FD3D12DynamicRHI::UnlockBuffer::__anon2939e8db0802

Source/Runtime/D3D12RHI/Private/D3D12Buffer.cpp, строка 792 · function

```
FD3D12DynamicRHI::UnlockBuffer::__anon2939e8db0802(FRHICommandListBase& ExecutingCmdList)
```

Тело лямбды · строки 792–830

```
793 Перебор — for (FD3D12Buffer& Buffer : *RootBuffer)
795   Объявляет — FD3D12CommandContext& Context = FD3D12CommandContext::Get(ExecutingCmdList, Buffer.GetParentDevice()->GetGPUIndex());
797   Объявляет — FD3D12Resource* SourceResource = LockedData.ResourceLocation.GetResource();
798   Объявляет — uint32 SourceFullOffset = LockedData.ResourceLocation.GetOffsetFromBaseOfResource();
800   Объявляет — FD3D12Resource* DestResource = Buffer.ResourceLocation.GetResource();
801   Объявляет — uint32 DestFullOffset = Buffer.ResourceLocation.GetOffsetFromBaseOfResource() + LockedData.LockOffset;
804   Вызывает Context.ConditionalClearShaderResource(&Buffer.ResourceLocation, EShaderParameterTypeMask::SRVMask)
806   Объявляет — FScopedResourceBarrier ScopeResourceBarrierDest( Context, DestResource, ED3D12Access::CopyDest, 0);
813   Вызывает Context.FlushResourceBarriers()
815   Вызывает Context.UpdateResidency(DestResource)
816   Вызывает Context.UpdateResidency(SourceResource)
818   Вызывает Context.CopyBufferRegionChecked( DestResource->GetResource(), DestResource->GetName(), DestFullOffset, SourceResource->GetResource(), SourceResource->GetName(), SourceFullOffset, LockedData.LockSize )
826   Вызывает Context.ConditionalSplitCommandList()
828   Вызывает DEBUG_RHI_EXECUTE_COMMAND_LIST(this)
```

<a id="sym-1266500"></a>

## FD3D12DynamicRHI::RHILockBuffer

Source/Runtime/D3D12RHI/Private/D3D12Buffer.cpp, строка 836 · function

```
void * FD3D12DynamicRHI::RHILockBuffer(FRHICommandListBase & RHICmdList,FRHIBuffer * BufferRHI,uint32 Offset,uint32 Size,EResourceLockMode LockMode)
```

AST · строки 836–859

```
841 Вызывает check(!EnumHasAnyFlags(BufferRHI->GetUsage(), EBufferUsageFlags::MultiGPUAllocate))
843 Объявляет — bool bNeedTransition = ( (!(EnumHasAnyFlags(BufferRHI->GetUsage(), BUF_AnyDynamic))) && (LockMode == EResourceLockMode::RLM_ReadOnly) );
845 Если (RHICmdList.NeedsExtraTransitions() && bNeedTransition)
847   Вызывает RHICmdList.TransitionInternal(FRHITransitionInfo(BufferRHI, ERHIAccess::Unknown, ERHIAccess::CopySrc, EResourceTransitionFlags::IgnoreAfterState), ERHITransitionCreateFlags::AllowDuringRenderPass)
850 Объявляет — FD3D12Buffer* Buffer = FD3D12DynamicRHI::ResourceCast(BufferRHI);
851 Объявляет — void* retval = LockBuffer(RHICmdList, Buffer, Buffer->GetSize(), Buffer->GetUsage(), Offset, Size, LockMode);
853 Если (RHICmdList.NeedsExtraTransitions() && bNeedTransition)
855   Вызывает RHICmdList.TransitionInternal(FRHITransitionInfo(BufferRHI, ERHIAccess::CopySrc, ERHIAccess::Unknown, EResourceTransitionFlags::IgnoreAfterState), ERHITransitionCreateFlags::AllowDuringRenderPass)
858 Возвращает retval
```

<a id="sym-1266501"></a>

## FD3D12DynamicRHI::RHILockBufferMGPU

Source/Runtime/D3D12RHI/Private/D3D12Buffer.cpp, строка 861 · function

```
void * FD3D12DynamicRHI::RHILockBufferMGPU(FRHICommandListBase & RHICmdList,FRHIBuffer * BufferRHI,uint32 GPUIndex,uint32 Offset,uint32 Size,EResourceLockMode LockMode)
```

AST · строки 861–870

```
866 Вызывает check(EnumHasAnyFlags(BufferRHI->GetUsage(), EBufferUsageFlags::MultiGPUAllocate))
868 Объявляет — FD3D12Buffer* Buffer = FD3D12DynamicRHI::ResourceCast(BufferRHI, GPUIndex);
869 Возвращает LockBuffer(RHICmdList, Buffer, Buffer->GetSize(), Buffer->GetUsage(), Offset, Size, LockMode)
```

<a id="sym-1266502"></a>

## FD3D12DynamicRHI::RHIUnlockBuffer

Source/Runtime/D3D12RHI/Private/D3D12Buffer.cpp, строка 872 · function

```
void FD3D12DynamicRHI::RHIUnlockBuffer(FRHICommandListBase & RHICmdList,FRHIBuffer * BufferRHI)
```

AST · строки 872–892

```
874 Вызывает check(!EnumHasAnyFlags(BufferRHI->GetUsage(), EBufferUsageFlags::MultiGPUAllocate))
876 Объявляет — FD3D12Buffer* Buffer = FD3D12DynamicRHI::ResourceCast(BufferRHI);
877 Объявляет — FD3D12LockedResource& LockedData = Buffer->LockedData;
879 Объявляет — const bool bNeedTransition = (!((EnumHasAnyFlags(Buffer->GetUsage(), BUF_AnyDynamic)) || LockedData.bLockedForReadOnly));
881 Если (RHICmdList.NeedsExtraTransitions() && bNeedTransition)
883   Вызывает RHICmdList.TransitionInternal(FRHITransitionInfo(Buffer, ERHIAccess::Unknown, ERHIAccess::CopyDest, EResourceTransitionFlags::IgnoreAfterState), ERHITransitionCreateFlags::AllowDuringRenderPass)
886 Вызывает UnlockBuffer(RHICmdList, Buffer, Buffer->GetUsage())
888 Если (RHICmdList.NeedsExtraTransitions() && bNeedTransition )
890   Вызывает RHICmdList.TransitionInternal(FRHITransitionInfo(Buffer, ERHIAccess::CopyDest, ERHIAccess::Unknown, EResourceTransitionFlags::IgnoreAfterState), ERHITransitionCreateFlags::AllowDuringRenderPass)
```

<a id="sym-1266503"></a>

## FD3D12DynamicRHI::RHIUnlockBufferMGPU

Source/Runtime/D3D12RHI/Private/D3D12Buffer.cpp, строка 894 · function

```
void FD3D12DynamicRHI::RHIUnlockBufferMGPU(FRHICommandListBase & RHICmdList,FRHIBuffer * BufferRHI,uint32 GPUIndex)
```

AST · строки 894–900

```
896 Вызывает check(EnumHasAnyFlags(BufferRHI->GetUsage(), EBufferUsageFlags::MultiGPUAllocate))
898 Объявляет — FD3D12Buffer* Buffer = FD3D12DynamicRHI::ResourceCast(BufferRHI, GPUIndex);
899 Вызывает UnlockBuffer(RHICmdList, Buffer, Buffer->GetUsage())
```

<a id="sym-1266504"></a>

## FD3D12DynamicRHI::RHIBindDebugLabelName

Source/Runtime/D3D12RHI/Private/D3D12Buffer.cpp, строка 902 · function

```
void FD3D12DynamicRHI::RHIBindDebugLabelName(FRHICommandListBase & RHICmdList,FRHIBuffer * BufferRHI,const TCHAR * Name)
```

AST · строки 902–953

```
904 Если (BufferRHI == nullptr || !GD3D12BindResourceLabels)
906   Завершает вызов без значения
909 Ветка препроцессора — #if RHI_USE_RESOURCE_DEBUG_NAME
911   Вызывает BufferRHI->SetName(Name)
913   Объявляет — FD3D12Buffer* Buffer = FD3D12DynamicRHI::ResourceCast(BufferRHI);
916   Если (ShouldSetD3D12ResourceName(Buffer->ResourceLocation))
918     Если (GNumExplicitGPUsForRendering > 1)
922       Операция — static_assert(MAX_NUM_GPUS <= 10);
924       Объявляет — static const TCHAR NameSuffix[] = TEXT(" (GPU #)");
925       Объявляет — constexpr int32 NameSuffixLengthWithTerminator = (int32)UE_ARRAY_COUNT(NameSuffix);
926       Объявляет — constexpr int32 NameBufferLength = 256;
927       Объявляет — constexpr int32 GPUIndexSuffixOffset = 6;
931       Объявляет — int32 NameLength = FMath::Min(FCString::Strlen(Name), NameBufferLength - NameSuffixLengthWithTerminator);
932       Объявляет — int32 GPUIndexOffset = NameLength + GPUIndexSuffixOffset;
934       Объявляет — TCHAR DebugName[NameBufferLength];
935       Вызывает FMemory::Memcpy(&DebugName[0], Name, NameLength * sizeof(TCHAR))
936       Вызывает FMemory::Memcpy(&DebugName[NameLength], NameSuffix, NameSuffixLengthWithTerminator * sizeof(TCHAR))
938       Цикл — for (FD3D12Buffer::FLinkedObjectIterator BufferIt(Buffer); BufferIt; ++BufferIt)
940         Объявляет — FD3D12Resource* Resource = BufferIt->GetResource();
942         Записывает в DebugName[GPUIndexOffset] значение TEXT('0') + BufferIt->GetParentDevice()->GetGPUIndex()
944         Вызывает SetD3D12ResourceName(BufferIt->GetResource(), DebugName)
947     Иначе
949       Вызывает SetD3D12ResourceName(Buffer->GetResource(), Name)
```

<a id="sym-1266505"></a>

## FD3D12CommandContext::RHICopyBufferRegion

Source/Runtime/D3D12RHI/Private/D3D12Buffer.cpp, строка 955 · function

```
void FD3D12CommandContext::RHICopyBufferRegion(FRHIBuffer * DestBufferRHI,uint64 DstOffset,FRHIBuffer * SourceBufferRHI,uint64 SrcOffset,uint64 NumBytes)
```

AST · строки 955–999

```
957 Объявляет — FD3D12Buffer* SourceBuffer = RetrieveObject<FD3D12Buffer>(SourceBufferRHI);
958 Объявляет — FD3D12Buffer* DestBuffer = RetrieveObject<FD3D12Buffer>(DestBufferRHI);
960 Объявляет — FD3D12Device* BufferDevice = SourceBuffer->GetParentDevice();
961 Вызывает check(BufferDevice == DestBuffer->GetParentDevice())
962 Вызывает check(BufferDevice == GetParentDevice())
964 Объявляет — FD3D12Resource* pSourceResource = SourceBuffer->ResourceLocation.GetResource();
965 Объявляет — D3D12_RESOURCE_DESC const& SourceBufferDesc = pSourceResource->GetDesc();
967 Объявляет — FD3D12Resource* pDestResource = DestBuffer->ResourceLocation.GetResource();
968 Объявляет — D3D12_RESOURCE_DESC const& DestBufferDesc = pDestResource->GetDesc();
970 Вызывает checkf(pSourceResource != pDestResource, TEXT("CopyBufferRegion cannot be used on the same resource. This can happen when both the source and the dest are suballocated from the same resource."))
972 Вызывает check(DstOffset + NumBytes <= DestBufferDesc.Width)
973 Вызывает check(SrcOffset + NumBytes <= SourceBufferDesc.Width)
975 Объявляет — FScopedResourceBarrier ScopeResourceBarrierSrc( *this, pSourceResource, ED3D12Access::CopySrc, 0);
980 Объявляет — FScopedResourceBarrier ScopeResourceBarrierDst( *this, pDestResource, ED3D12Access::CopyDest, 0);
985 Вызывает FlushResourceBarriers()
987 Вызывает CopyBufferRegionChecked( pDestResource->GetResource(), pDestResource->GetName(), DestBuffer->ResourceLocation.GetOffsetFromBaseOfResource() + DstOffset, pSourceResource->GetResource(), pSourceResource->GetName(), SourceBuffer->ResourceLocation.GetOffsetFromBaseOfResource() + SrcOffset, NumBytes )
995 Вызывает UpdateResidency(pSourceResource)
996 Вызывает UpdateResidency(pDestResource)
998 Вызывает ConditionalSplitCommandList()
```

<a id="sym-1266506"></a>

## FD3D12CommandContextBase::FD3D12CommandContextBase

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.cpp, строка 49 · function

```
FD3D12CommandContextBase::FD3D12CommandContextBase(class FD3D12Adapter * InParentAdapter,FRHIGPUMask InGPUMask)
```

AST · строки 49–54

```
50 Инициализирует — : FD3D12AdapterChild(InParentAdapter) , GPUMask(InGPUMask) , PhysicalGPUMask(InGPUMask)
53 Пустое тело функции.
```

<a id="sym-1266507"></a>

## FD3D12CommandContext::FD3D12CommandContext

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.cpp, строка 56 · function

```
FD3D12CommandContext::FD3D12CommandContext(FD3D12Device * InParent,ED3D12QueueType QueueType,bool InIsDefaultContext)
```

AST · строки 56–79

```
57 Инициализирует — : FD3D12ContextCommon(InParent, QueueType, InIsDefaultContext) , FD3D12CommandContextBase(InParent->GetParentAdapter(), InParent->GetGPUMask()) , FD3D12DeviceChild(InParent) , ConstantsAllocator(InParent, InParent->GetGPUMask()) , StateCache(*this, InParent->GetGPUMask()) , StageConstantBuffers{ FD3D12ConstantBuffer(InParent, ConstantsAllocator), FD3D12ConstantBuffer(InParent, ConstantsAllocator), FD3D12ConstantBuffer(InParent, ConstantsAllocator), FD3D12ConstantBuffer(InParent, ConstantsAllocator), FD3D12ConstantBuffer(InParent, ConstantsAllocator), FD3D12ConstantBuffer(InParent, ConstantsAllocator), }
71 Вызывает StaticUniformBuffers.AddZeroed(FUniformBufferStaticSlotRegistry::Get().GetSlotCount())
72 Вызывает ClearState()
78 Вызывает IF_RENDER_TRACING_ENABLED(RenderTracing::D3D12::AssociateContext(this, this))
```

<a id="sym-1266508"></a>

## FD3D12CommandContext::~FD3D12CommandContext

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.cpp, строка 81 · function

```
FD3D12CommandContext::~FD3D12CommandContext()
```

Передаёт управление ClearState без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 81–84

```
83 Вызывает ClearState()
```

<a id="sym-1266509"></a>

## FD3D12ContextCommon::WriteMarker

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.cpp, строка 86 · function

```
void FD3D12ContextCommon::WriteMarker(D3D12_GPU_VIRTUAL_ADDRESS Address,uint32 Value,EMarkerType Type)
```

AST · строки 86–100

```
88 Если (!GraphicsCommandList2())
89   Завершает вызов без значения
91 Объявляет — D3D12_WRITEBUFFERIMMEDIATE_PARAMETER Parameter;
92 Записывает в Parameter.Dest значение Address
93 Записывает в Parameter.Value значение Value
95 Объявляет — D3D12_WRITEBUFFERIMMEDIATE_MODE Mode = Type == EMarkerType::In ? D3D12_WRITEBUFFERIMMEDIATE_MODE_MARKER_IN : D3D12_WRITEBUFFERIMMEDIATE_MODE_MARKER_OUT;
99 Вызывает GraphicsCommandList2()->WriteBufferImmediate(1, &Parameter, &Mode)
```

<a id="sym-1266510"></a>

## FD3D12ContextCommon::BindDiagnosticBuffer

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.cpp, строка 102 · function

```
void FD3D12ContextCommon::BindDiagnosticBuffer(FD3D12RootSignature const * RootSignature,ED3D12PipelineType PipelineType)
```

AST · строки 102–120

```
104 Объявляет — int8 const Slot = RootSignature->GetDiagnosticBufferSlot();
105 Если (Slot < 0)
106   Завершает вызов без значения
108 Объявляет — FD3D12DiagnosticBuffer* DiagBuffer = Device->GetQueue(QueueType).DiagnosticBuffer.Get();
109 Если (DiagBuffer && DiagBuffer->IsValid())
111   Объявляет — D3D12_GPU_VIRTUAL_ADDRESS DataAddress = DiagBuffer->GetGPUQueueData();
113   Выбор ветви — switch (PipelineType)
115     Ветка default
115       Вызывает checkNoEntry()
115       Операция — [[fallthrough]];
116     Ветка ED3D12PipelineType::Graphics
116       Вызывает GraphicsCommandList()->SetGraphicsRootUnorderedAccessView(Slot, DataAddress)
116       Выходит из ближайшего цикла или switch — break;
117     Ветка ED3D12PipelineType::Compute
117       Вызывает GraphicsCommandList()->SetComputeRootUnorderedAccessView (Slot, DataAddress)
117       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1266511"></a>

## FD3D12CommandContext::RHIBeginBreadcrumbGPU

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.cpp, строка 123 · function

```
void FD3D12CommandContext::RHIBeginBreadcrumbGPU(FRHIBreadcrumbNode * Breadcrumb)
```

AST · строки 123–179

```
125 Объявляет — FD3D12DiagnosticBuffer* DiagBuffer = Device->GetQueue(QueueType).DiagnosticBuffer.Get();
126 Если (DiagBuffer && DiagBuffer->IsValid() && UE::RHI::UseGPUCrashBreadcrumbs())
128   Объявляет — D3D12_GPU_VIRTUAL_ADDRESS Marker = DiagBuffer->GetGPUQueueMarkerIn();
129   Вызывает WriteMarker(Marker, Breadcrumb->ID, EMarkerType::In)
132 Ветка препроцессора — #if NV_AFTERMATH
133   Вызывает UE::RHICore::Nvidia::Aftermath::D3D12::BeginBreadcrumb(AftermathHandle(), Breadcrumb)
135 Ветка препроцессора — #if INTEL_GPU_CRASH_DUMPS
136   Вызывает UE::RHICore::Intel::GPUCrashDumps::D3D12::BeginBreadcrumb(GraphicsCommandList().Get(), Breadcrumb)
139 Объявляет — const TCHAR* NameStr = nullptr;
140 Объявляет — FRHIBreadcrumb::FBuffer Buffer;
141 Объявляет — auto GetNameStr = [&]() { if (!NameStr) { NameStr = Breadcrumb->GetTCHAR(Buffer); } return NameStr; };
151 Если (ShouldEmitBreadcrumbs())
153   Ветка препроцессора — #if WITH_AMD_AGS
154     Если (AGSContext* const AmdAgsContext = FD3D12DynamicRHI::GetD3DRHI()->GetAmdAgsContext())
156       Если (GEmitRgpFrameMarkers)
158         Вызывает agsDriverExtensionsDX12_PushMarker(AmdAgsContext, GraphicsCommandList().Get(), TCHAR_TO_ANSI(GetNameStr()))
163   Ветка препроцессора — #if USE_PIX
164     Если (FD3D12DynamicRHI::GetD3DRHI()->IsPixEventEnabled())
166       Объявляет — uint32 Color = PIX_COLOR(Breadcrumb->Data.Color.R, Breadcrumb->Data.Color.G, Breadcrumb->Data.Color.B);
167       Вызывает PIXBeginEvent(GraphicsCommandList().Get(), Color, TEXT("%s"), GetNameStr())
173 Вызывает FlushProfilerStats()
175 Объявляет — auto& Event = GetCommandList().EmplaceProfilerEvent<UE::RHI::GPUProfiler::FEvent::FBeginBreadcrumb>(Breadcrumb);
176 Объявляет — FD3D12QueryLocation TimestampQuery = AllocateQuery(ED3D12QueryType::ProfilerTimestampTOP, &Event.GPUTimestampTOP);
177 Вызывает EndQuery(TimestampQuery)
```

<a id="sym-1266512"></a>

## FD3D12CommandContext::RHIBeginBreadcrumbGPU::__anon257f7f850102

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.cpp, строка 142 · function

```
FD3D12CommandContext::RHIBeginBreadcrumbGPU::__anon257f7f850102()
```

Лямбда AST · строки 142–148

```
141 Захват лямбды — [&]
143 Если (!NameStr)
145   Записывает в NameStr значение Breadcrumb->GetTCHAR(Buffer)
147 Возвращает NameStr
```

<a id="sym-1266513"></a>

## FD3D12CommandContext::RHIEndBreadcrumbGPU

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.cpp, строка 181 · function

```
void FD3D12CommandContext::RHIEndBreadcrumbGPU(FRHIBreadcrumbNode * Breadcrumb)
```

AST · строки 181–225

```
184 Вызывает FlushProfilerStats()
186 Объявляет — auto& Event = GetCommandList().EmplaceProfilerEvent<UE::RHI::GPUProfiler::FEvent::FEndBreadcrumb>(Breadcrumb);
187 Объявляет — FD3D12QueryLocation TimestampQuery = AllocateQuery(ED3D12QueryType::ProfilerTimestampBOP, &Event.GPUTimestampBOP);
188 Вызывает EndQuery(TimestampQuery)
192 Если (ShouldEmitBreadcrumbs())
194   Ветка препроцессора — #if USE_PIX
195     Если (FD3D12DynamicRHI::GetD3DRHI()->IsPixEventEnabled())
197       Вызывает PIXEndEvent(GraphicsCommandList().Get())
201   Ветка препроцессора — #if WITH_AMD_AGS
202     Если (AGSContext* const AmdAgsContext = FD3D12DynamicRHI::GetD3DRHI()->GetAmdAgsContext())
204       Если (GEmitRgpFrameMarkers)
206         Вызывает agsDriverExtensionsDX12_PopMarker(AmdAgsContext, GraphicsCommandList().Get())
212 Ветка препроцессора — #if NV_AFTERMATH
213   Вызывает UE::RHICore::Nvidia::Aftermath::D3D12::EndBreadcrumb(AftermathHandle(), Breadcrumb)
215 Ветка препроцессора — #if INTEL_GPU_CRASH_DUMPS
216   Вызывает UE::RHICore::Intel::GPUCrashDumps::D3D12::EndBreadcrumb(GraphicsCommandList().Get(), Breadcrumb)
219 Объявляет — FD3D12DiagnosticBuffer* DiagBuffer = Device->GetQueue(QueueType).DiagnosticBuffer.Get();
220 Если (DiagBuffer && DiagBuffer->IsValid() && UE::RHI::UseGPUCrashBreadcrumbs())
222   Объявляет — D3D12_GPU_VIRTUAL_ADDRESS Marker = DiagBuffer->GetGPUQueueMarkerOut();
223   Вызывает WriteMarker(Marker, Breadcrumb->ID, EMarkerType::Out)
```

<a id="sym-1266514"></a>

## FD3D12ContextCommon::FD3D12ContextCommon

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.cpp, строка 228 · function

```
FD3D12ContextCommon::FD3D12ContextCommon(FD3D12Device * Device,ED3D12QueueType QueueType,bool bIsDefaultContext)
```

AST · строки 228–237

```
229 Инициализирует — : Device(Device) , QueueType(QueueType) , bIsDefaultContext(bIsDefaultContext) , TimestampQueries(Device, QueueType, D3D12_QUERY_TYPE_TIMESTAMP) , OcclusionQueries(Device, QueueType, D3D12_QUERY_TYPE_OCCLUSION) , PipelineStatsQueries(Device, QueueType, D3D12_QUERY_TYPE_PIPELINE_STATISTICS) , Barriers(Device->GetParentAdapter()->CreateBarriersForContext())
236 Пустое тело функции.
```

<a id="sym-1266515"></a>

## FD3D12ContextCommon::WaitSyncPoint

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.cpp, строка 239 · function

```
void FD3D12ContextCommon::WaitSyncPoint(FD3D12SyncPoint * SyncPoint)
```

AST · строки 239–250

```
241 Если (IsPendingCommands())
243   Вызывает CloseCommandList()
246 Объявляет — FD3D12Payload* Payload = GetPayload(EPhase::Wait);
247 Вызывает Payload->SyncPointsToWait.Add(SyncPoint)
249 Вызывает IF_RENDER_TRACING_ENABLED(RenderTracing::D3D12::WaitSyncPoint(Payload, SyncPoint))
```

<a id="sym-1266516"></a>

## FD3D12ContextCommon::SignalSyncPoint

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.cpp, строка 252 · function

```
void FD3D12ContextCommon::SignalSyncPoint(FD3D12SyncPoint * SyncPoint)
```

AST · строки 252–263

```
254 Если (IsPendingCommands())
256   Вызывает CloseCommandList()
259 Объявляет — FD3D12Payload* Payload = GetPayload(EPhase::Signal);
260 Вызывает Payload->SyncPointsToSignal.Add(SyncPoint)
262 Вызывает IF_RENDER_TRACING_ENABLED(RenderTracing::D3D12::SignalSyncPoint(Payload, SyncPoint))
```

<a id="sym-1266517"></a>

## FD3D12ContextCommon::SignalManualFence

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.cpp, строка 265 · function

```
void FD3D12ContextCommon::SignalManualFence(ID3D12Fence * Fence,uint64 Value)
```

AST · строки 265–276

```
267 Если (IsPendingCommands())
269   Вызывает CloseCommandList()
272 Объявляет — FD3D12Payload* Payload = GetPayload(EPhase::Signal);
273 Вызывает Payload->ManualFencesToSignal.Emplace(Fence, Value, nullptr)
275 Вызывает IF_RENDER_TRACING_ENABLED(RenderTracing::D3D12::SignalManualFence(Payload, Fence, Value))
```

<a id="sym-1266518"></a>

## FD3D12ContextCommon::WaitManualFence

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.cpp, строка 278 · function

```
void FD3D12ContextCommon::WaitManualFence(ID3D12Fence * Fence,uint64 Value,const TSharedPtr<std::atomic<bool>> & bHasSignalled)
```

AST · строки 278–289

```
280 Если (IsPendingCommands())
282   Вызывает CloseCommandList()
285 Объявляет — FD3D12Payload* Payload = GetPayload(EPhase::Wait);
286 Вызывает Payload->ManualFencesToWait.Emplace(Fence, Value, bHasSignalled)
288 Вызывает IF_RENDER_TRACING_ENABLED(RenderTracing::D3D12::WaitManualFence(Payload, Fence, Value))
```

<a id="sym-1266519"></a>

## FD3D12ContextCommon::AllocateQuery

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.cpp, строка 291 · function

```
FD3D12QueryLocation FD3D12ContextCommon::AllocateQuery(ED3D12QueryType Type,void * Target)
```

AST · строки 291–311

```
293 Выбор ветви — switch (Type)
295   Ветка default
296     Вызывает checkNoEntry()
297     Операция — [[fallthrough]];
299   Ветка ED3D12QueryType::TimestampRaw
300   Ветка ED3D12QueryType::TimestampMicroseconds
301   Ветка ED3D12QueryType::ProfilerTimestampTOP
302   Ветка ED3D12QueryType::ProfilerTimestampBOP
303     Возвращает TimestampQueries.Allocate(Type, Target)
305   Ветка ED3D12QueryType::Occlusion
306     Возвращает OcclusionQueries.Allocate(Type, Target)
308   Ветка ED3D12QueryType::PipelineStats
309     Возвращает PipelineStatsQueries.Allocate(Type, Target)
```

<a id="sym-1266520"></a>

## FD3D12ContextCommon::InsertTimestamp

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.cpp, строка 313 · function

```
FD3D12QueryLocation FD3D12ContextCommon::InsertTimestamp(ED3D12Units Units,uint64 * Target)
```

AST · строки 313–330

```
315 Объявляет — ED3D12QueryType Type;
316 Выбор ветви — switch (Units)
318   Ветка default
319     Вызывает checkNoEntry()
320     Операция — [[fallthrough]];
322   Ветка ED3D12Units::Microseconds
322     Записывает в Type значение ED3D12QueryType::TimestampMicroseconds
322     Выходит из ближайшего цикла или switch — break;
323   Ветка ED3D12Units::Raw
323     Записывает в Type значение ED3D12QueryType::TimestampRaw
323     Выходит из ближайшего цикла или switch — break;
326 Объявляет — FD3D12QueryLocation Location = AllocateQuery(Type, Target);
327 Вызывает EndQuery(Location)
329 Возвращает Location
```

<a id="sym-1266521"></a>

## FD3D12ContextCommon::SetReservedBufferCommitSize

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.cpp, строка 332 · function

```
void FD3D12ContextCommon::SetReservedBufferCommitSize(FD3D12Buffer * Buffer,uint64 CommitSizeInBytes)
```

AST · строки 332–346

```
334 Если (IsPendingCommands())
336   Вызывает CloseCommandList()
339 Объявляет — FD3D12CommitReservedResourceDesc CommitDesc;
340 Записывает в CommitDesc.Resource значение Buffer->GetResource()
341 Записывает в CommitDesc.CommitSizeInBytes значение CommitSizeInBytes
343 Вызывает checkf(CommitDesc.Resource, TEXT("FD3D12CommitReservedResourceDesc::Resource must be set"))
345 Вызывает GetPayload(EPhase::UpdateReservedResources)->ReservedResourcesToCommit.Add(CommitDesc)
```

<a id="sym-1266522"></a>

## FD3D12ContextCommon::OpenCommandList

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.cpp, строка 348 · function

```
void FD3D12ContextCommon::OpenCommandList()
```

AST · строки 348–367

```
350 Вызывает LLM_SCOPE_BYNAME(TEXT("RHIMisc/OpenCommandList"))
351 Вызывает checkf(!IsOpen(), TEXT("Command list is already open."))
353 Если (CommandAllocator == nullptr)
356   Записывает в CommandAllocator значение Device->ObtainCommandAllocator(QueueType)
360 Записывает в CommandList значение Device->ObtainCommandList(CommandAllocator, &TimestampQueries, &PipelineStatsQueries)
361 Объявляет — FD3D12Payload* Payload = GetPayload(EPhase::Execute);
362 Вызывает Payload->CommandListsToExecute.Add(CommandList)
364 Вызывает IF_RENDER_TRACING_ENABLED(RenderTracing::D3D12::OpenCommandList(Payload, CommandList->BaseCommandList().GetNoRefCount()))
366 Вызывает check(ActiveQueries == 0)
```

<a id="sym-1266523"></a>

## FD3D12CommandContext::OpenCommandList

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.cpp, строка 369 · function

```
void FD3D12CommandContext::OpenCommandList()
```

AST · строки 369–376

```
371 Вызывает FD3D12ContextCommon::OpenCommandList()
375 Вызывает StateCache.GetDescriptorCache()->OpenCommandList()
```

<a id="sym-1266524"></a>

## FD3D12ContextCommon::CloseCommandList

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.cpp, строка 378 · function

```
void FD3D12ContextCommon::CloseCommandList()
```

AST · строки 378–400

```
380 Вызывает checkf(IsPendingCommands(), TEXT("The command list is empty."))
383 Вызывает FlushResourceBarriers()
385 Вызывает checkf(IsOpen(), TEXT("Command list is not open."))
386 Вызывает checkf(Payloads.Num() && CurrentPhase == EPhase::Execute, TEXT("Expected the current payload to be in the execute phase."))
388 Вызывает checkf(ActiveQueries == 0, TEXT("All queries must be completed before the command list is closed."))
390 Объявляет — FD3D12Payload* Payload = GetPayload(EPhase::Execute);
392 Вызывает IF_RENDER_TRACING_ENABLED(RenderTracing::D3D12::CloseCommandList(Payload, CommandList->BaseCommandList().GetNoRefCount()))
394 Вызывает CommandList->Close()
395 Записывает в CommandList значение nullptr
397 Вызывает TimestampQueries .CloseAndReset(Payload->BatchedObjects.QueryRanges)
398 Вызывает OcclusionQueries .CloseAndReset(Payload->BatchedObjects.QueryRanges)
399 Вызывает PipelineStatsQueries.CloseAndReset(Payload->BatchedObjects.QueryRanges)
```

<a id="sym-1266525"></a>

## FD3D12CommandContext::CloseCommandList

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.cpp, строка 402 · function

```
void FD3D12CommandContext::CloseCommandList()
```

AST · строки 402–421

```
405 Вызывает FD3D12ContextCommon::CloseCommandList()
407 Вызывает StateCache.GetDescriptorCache()->CloseCommandList()
409 Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
411   Вызывает GetParentDevice()->GetBindlessDescriptorManager().CloseCommandList(*this)
416 Вызывает StateCache.DirtyStateForNewCommandList()
418 Ветка препроцессора — #if RHI_RAYTRACING
419   Вызывает RayTracingShaderTables.Empty()
```

<a id="sym-1266526"></a>

## FD3D12ContextCommon::Finalize

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.cpp, строка 423 · function

```
void FD3D12ContextCommon::Finalize(TArray<FD3D12Payload * > & OutPayloads)
```

AST · строки 423–479

```
425 Если (IsPendingCommands())
427   Вызывает CloseCommandList()
431 Если (BatchedSyncPoints.ToWait.Num())
433   Объявляет — FD3D12Payload* Payload = Payloads.Num() ? Payloads[0] : GetPayload(EPhase::Wait);
437   Ветка препроцессора — #if UE_RENDER_TRACING_ENABLED
438     Перебор — for (const FD3D12SyncPointRef& SyncPoint : BatchedSyncPoints.ToWait)
440       Вызывает RenderTracing::D3D12::WaitSyncPoint(Payload, SyncPoint)
444   Вызывает Payload->SyncPointsToWait.Append(BatchedSyncPoints.ToWait)
445   Вызывает BatchedSyncPoints.ToWait.Reset()
448 Если (BatchedSyncPoints.ToSignal.Num())
450   Объявляет — FD3D12Payload* Payload = GetPayload(EPhase::Signal);
452   Ветка препроцессора — #if UE_RENDER_TRACING_ENABLED
453     Перебор — for (const FD3D12SyncPointRef& SyncPoint : BatchedSyncPoints.ToSignal)
455       Вызывает RenderTracing::D3D12::SignalSyncPoint(Payload, SyncPoint)
459   Вызывает Payload->SyncPointsToSignal.Append(BatchedSyncPoints.ToSignal)
460   Вызывает BatchedSyncPoints.ToSignal.Reset()
465 Если (CommandAllocator)
467   Вызывает GetPayload(EPhase::Signal)->AllocatorsToRelease.Add(CommandAllocator)
468   Записывает в CommandAllocator значение nullptr
471 Вызывает check(!TimestampQueries.HasQueries())
472 Вызывает check(!OcclusionQueries.HasQueries())
473 Вызывает check(!PipelineStatsQueries.HasQueries())
475 Записывает в ContextSyncPoint значение nullptr
478 Вызывает OutPayloads.Append(MoveTemp(Payloads))
```

<a id="sym-1266527"></a>

## FD3D12ContextCommon::GetRHIPipeline

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.cpp, строка 481 · function

```
ERHIPipeline FD3D12ContextCommon::GetRHIPipeline() const
```

AST · строки 481–495

```
483 Выбор ветви — switch (QueueType)
485   Ветка ED3D12QueueType::Direct
486     Возвращает ERHIPipeline::Graphics
487   Ветка ED3D12QueueType::Async
488     Возвращает ERHIPipeline::AsyncCompute
489   Ветка default
490     Вызывает checkNoEntry()
491     Возвращает ERHIPipeline::None
493 Операция — static_assert(static_cast<uint32>(ERHIPipeline::Num) == 2, "Above logic only handles two types of pipes");
```

<a id="sym-1266528"></a>

## FD3D12CommandContext::GetFrameFenceCounter

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.cpp, строка 497 · function

```
uint32 FD3D12CommandContext::GetFrameFenceCounter() const
```

AST · строки 497–500

```
499 Возвращает GetParentDevice()->GetParentAdapter()->GetFrameFence().GetNextFenceToSignal()
```

<a id="sym-1266529"></a>

## FD3D12CommandContext::Finalize

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.cpp, строка 502 · function

```
void FD3D12CommandContext::Finalize(TArray<FD3D12Payload * > & OutPayloads)
```

AST · строки 502–511

```
504 Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
505   Вызывает GetParentDevice()->GetBindlessDescriptorManager().FinalizeContext(*this)
508 Вызывает FlushProfilerStats()
510 Вызывает FD3D12ContextCommon::Finalize(OutPayloads)
```

<a id="sym-1266530"></a>

## FD3D12CommandContext::GetBindlessResourcesHeap

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.cpp, строка 514 · function

```
FD3D12DescriptorHeap * FD3D12CommandContext::GetBindlessResourcesHeap()
```

AST · строки 514–520

```
517 Вызывает OpenIfNotAlready()
519 Возвращает StateCache.GetDescriptorCache()->GetBindlessResourcesHeap()
```

<a id="sym-1266531"></a>

## FD3D12QueryAllocator::Allocate

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.cpp, строка 523 · function

```
FD3D12QueryLocation FD3D12QueryAllocator::Allocate(ED3D12QueryType Type,void * Target)
```

AST · строки 523–547

```
525 Вызывает check(Type != ED3D12QueryType::None)
528 Если (!CurrentRange || CurrentRange->IsFull(CurrentHeap))
530   Объявляет — TRefCountPtr<FD3D12QueryHeap> Heap = Device->ObtainQueryHeap(QueueType, QueryType);
531   Если (!Heap)
534     Возвращает {}
537   Записывает в CurrentHeap значение Heap
538   Записывает в CurrentRange значение &Heaps.FindOrAdd(MoveTemp(Heap))
541 Возвращает FD3D12QueryLocation( CurrentHeap, CurrentRange->End++, Type, Target )
```

<a id="sym-1266532"></a>

## FD3D12QueryAllocator::CloseAndReset

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.cpp, строка 549 · function

```
void FD3D12QueryAllocator::CloseAndReset(TMap<TRefCountPtr<FD3D12QueryHeap>,TArray<FD3D12QueryRange>> & OutRanges)
```

AST · строки 549–577

```
551 Если (HasQueries())
553   Перебор — for (auto const& Pair : Heaps)
555     Вызывает OutRanges.FindOrAdd(Pair.Key).Emplace(Pair.Value)
558   Если (CurrentRange->IsFull(CurrentHeap))
561     Вызывает Heaps.Reset()
563     Записывает в CurrentRange значение nullptr
564     Записывает в CurrentHeap значение nullptr
566   Иначе
569     Объявляет — FD3D12QueryRange LastRange = *CurrentRange;
570     Записывает в LastRange.Start значение LastRange.End
572     Вызывает Heaps.Reset()
573     Записывает в CurrentRange значение &Heaps.FindOrAdd(CurrentHeap)
574     Записывает в *CurrentRange значение LastRange
```

<a id="sym-1266533"></a>

## FD3D12CopyScope::FD3D12CopyScope

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.cpp, строка 579 · function

```
FD3D12CopyScope::FD3D12CopyScope(FD3D12Device * Device,ED3D12SyncPointType SyncPointType,FD3D12SyncPointRef const & WaitSyncPoint)
```

AST · строки 579–588

```
580 Инициализирует — : Device(Device) , SyncPoint(FD3D12SyncPoint::Create(SyncPointType, UE_D3D12_STATIC_FNAME("CopyScope"))) , Context(*Device->ObtainContextCopy())
584 Если (WaitSyncPoint)
586   Вызывает Context.BatchedSyncPoints.ToWait.Add(WaitSyncPoint)
```

<a id="sym-1266534"></a>

## FD3D12CopyScope::~FD3D12CopyScope

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.cpp, строка 590 · function

```
FD3D12CopyScope::~FD3D12CopyScope()
```

AST · строки 590–605

```
592 Ветка препроцессора — #if DO_CHECK
593   Вызывает checkf(bSyncPointRetrieved, TEXT("The copy sync point must be retrieved before the end of the scope."))
596 Вызывает Context.SignalSyncPoint(SyncPoint)
598 Объявляет — TArray<FD3D12Payload*> Payloads;
599 Вызывает Context.Finalize(Payloads)
601 Вызывает Context.ClearState()
602 Вызывает Device->ReleaseContext(&Context)
604 Вызывает FD3D12DynamicRHI::GetD3DRHI()->SubmitPayloads(MoveTemp(Payloads))
```

<a id="sym-1266535"></a>

## FD3D12CopyScope::GetSyncPoint

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.cpp, строка 607 · function

```
FD3D12SyncPoint * FD3D12CopyScope::GetSyncPoint() const
```

AST · строки 607–614

```
609 Ветка препроцессора — #if DO_CHECK
610   Записывает в bSyncPointRetrieved значение true
613 Возвращает SyncPoint
```

<a id="sym-1266536"></a>

## FD3D12ContextCommon::NewPayload

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.cpp, строка 616 · function

```
void FD3D12ContextCommon::NewPayload()
```

AST · строки 616–621

```
618 Объявляет — FD3D12Payload* Payload = new FD3D12Payload(Device->GetQueue(QueueType));
619 Вызывает IF_RENDER_TRACING_ENABLED(RenderTracing::D3D12::AddPayload(this, Payload))
620 Вызывает Payloads.Add(Payload)
```

<a id="sym-1266537"></a>

## FD3D12ContextCommon::SetPresent

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.cpp, строка 624 · function

```
void FD3D12ContextCommon::SetPresent(FD3D12PresentArgs & PresentArgs)
```

AST · строки 624–634

```
626 Если (IsPendingCommands())
628   Вызывает CloseCommandList()
631 Объявляет — FD3D12Payload* PresentPayload = GetPayload(EPhase::Signal);
632 Вызывает check(PresentPayload->PresentArgs.IsValid() == false)
633 Записывает в PresentPayload->PresentArgs значение PresentArgs
```

<a id="sym-1266538"></a>

## FD3D12ContextCommon::FlushCommands

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.cpp, строка 636 · function

```
void FD3D12ContextCommon::FlushCommands(ED3D12FlushFlags FlushFlags)
```

AST · строки 636–684

```
638 Ветка препроцессора — #if D3D12RHI_IDLE_AFTER_EVERY_GPU_EVENT
639   Если (!IsDefaultContext())
641     Завершает вызов без значения
646 Вызывает check(IsDefaultContext())
648 Если (IsPendingCommands())
650   Вызывает CloseCommandList()
653 Объявляет — FD3D12SyncPointRef SyncPoint;
654 Объявляет — FGraphEventRef SubmissionEvent;
656 Если (EnumHasAnyFlags(FlushFlags, ED3D12FlushFlags::WaitForCompletion))
658   Записывает в SyncPoint значение FD3D12SyncPoint::Create(ED3D12SyncPointType::GPUAndCPU, UE_D3D12_STATIC_FNAME("WaitForCompletion"))
659   Вызывает SignalSyncPoint(SyncPoint)
662 Если (EnumHasAnyFlags(FlushFlags, ED3D12FlushFlags::WaitForSubmission))
664   Записывает в SubmissionEvent значение FGraphEvent::CreateGraphEvent()
665   Записывает в GetPayload(EPhase::Signal)->SubmissionEvent значение SubmissionEvent
669 Объявляет — TArray<FD3D12Payload*> LocalPayloads;
670 Вызывает Finalize(LocalPayloads)
671 Вызывает FD3D12DynamicRHI::GetD3DRHI()->SubmitPayloads(MoveTemp(LocalPayloads))
674 Если (SyncPoint)
676   Вызывает SyncPoint->Wait()
679 Если (SubmissionEvent && !SubmissionEvent->IsComplete())
681   Вызывает SCOPED_NAMED_EVENT_TEXT("Submission_Wait", FColor::Turquoise)
682   Вызывает SubmissionEvent->Wait()
```

<a id="sym-1266539"></a>

## FD3D12ContextCommon::ConditionalSplitCommandList

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.cpp, строка 686 · function

```
void FD3D12ContextCommon::ConditionalSplitCommandList()
```

AST · строки 686–694

```
689 Если (IsOpen() && ActiveQueries == 0 && GD3D12MaxCommandsPerCommandList > 0 && CommandList->State.NumCommands > (uint32)GD3D12MaxCommandsPerCommandList)
691   Вызывает UE_LOGF(LogD3D12RHI, Verbose, "Splitting command lists because too many commands have been enqueued already (%d commands)", CommandList->State.NumCommands)
692   Вызывает CloseCommandList()
```

<a id="sym-1266540"></a>

## FD3D12CommandContext::ClearState

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.cpp, строка 696 · function

```
void FD3D12CommandContext::ClearState(EClearStateMode Mode)
```

AST · строки 696–710

```
698 Вызывает StateCache.ClearState()
700 Записывает в bDiscardSharedGraphicsConstants значение false
701 Записывает в bDiscardSharedComputeConstants значение false
703 Вызывает FMemory::Memzero(BoundUniformBuffers, sizeof(BoundUniformBuffers))
704 Вызывает FMemory::Memzero(DirtyUniformBuffers, sizeof(DirtyUniformBuffers))
706 Если (Mode == EClearStateMode::All)
708   Вызывает FMemory::Memzero(StaticUniformBuffers.GetData(), StaticUniformBuffers.Num() * sizeof(FRHIUniformBuffer*))
```

<a id="sym-1266541"></a>

## FD3D12CommandContext::ConditionalClearShaderResource

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.cpp, строка 712 · function

```
void FD3D12CommandContext::ConditionalClearShaderResource(FD3D12ResourceLocation * Resource,EShaderParameterTypeMask ShaderParameterTypeMask)
```

AST · строки 712–720

```
714 Вызывает check(Resource)
716 Цикл — for (int32 Index = 0; Index < SF_NumStandardFrequencies; Index++)
718   Вызывает StateCache.ClearResourceViewCaches(static_cast<EShaderFrequency>(Index), Resource, ShaderParameterTypeMask)
```

<a id="sym-1266542"></a>

## FD3D12CommandContext::ClearShaderResources

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.cpp, строка 722 · function

```
void FD3D12CommandContext::ClearShaderResources(FD3D12UnorderedAccessView * UAV,EShaderParameterTypeMask ShaderParameterTypeMask)
```

AST · строки 722–728

```
724 Если (UAV)
726   Вызывает ConditionalClearShaderResource(UAV->GetResourceLocation(), ShaderParameterTypeMask)
```

<a id="sym-1266543"></a>

## FD3D12CommandContext::ClearShaderResources

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.cpp, строка 730 · function

```
void FD3D12CommandContext::ClearShaderResources(FD3D12BaseShaderResource * Resource,EShaderParameterTypeMask ShaderParameterTypeMask)
```

AST · строки 730–736

```
732 Если (Resource)
734   Вызывает ConditionalClearShaderResource(&Resource->ResourceLocation, ShaderParameterTypeMask)
```

<a id="sym-1266544"></a>

## FD3D12CommandContext::ClearAllShaderResources

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.cpp, строка 738 · function

```
void FD3D12CommandContext::ClearAllShaderResources()
```

Передаёт управление StateCache.ClearSRVs без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 738–741

```
740 Вызывает StateCache.ClearSRVs()
```

<a id="sym-1266545"></a>

## FD3D12DynamicRHI::UpdateMemoryStats

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.cpp, строка 743 · function

```
void FD3D12DynamicRHI::UpdateMemoryStats()
```

AST · строки 743–764

```
745 Ветка препроцессора — #if PLATFORM_WINDOWS && (STATS || CSV_PROFILER_STATS)
746   Вызывает SCOPE_CYCLE_COUNTER(STAT_D3DUpdateVideoMemoryStats)
748   Если (FD3D12Adapter* const Adapter = ChosenAdapter.Get())
751     Записывает в MemoryStats значение Adapter->CollectMemoryStats()
752     Вызывает UpdateD3DMemoryStatsAndCSV(MemoryStats, true)
754     Ветка препроцессора — #if STATS
755       Объявляет — uint64 MaxTexAllocWastage = 0;
756       Перебор — for (FD3D12Device* Device : Adapter->GetDevices())
758         Вызывает Device->GetDefaultBufferAllocator().UpdateMemoryStats()
759         Вызывает Adapter->GetUploadHeapAllocator(Device->GetGPUIndex()).UpdateMemoryStats()
```

<a id="sym-1266546"></a>

## FD3D12DynamicRHI::RHIGetCommandContext

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.cpp, строка 766 · function

```
IRHIComputeContext * FD3D12DynamicRHI::RHIGetCommandContext(ERHIPipeline Pipeline)
```

AST · строки 766–808

```
768 Объявляет — FRHIGPUMask GPUMask = FRHIGPUMask::All();
770 Если (GPUMask.HasSingleIndex())
772   Объявляет — FD3D12Device* Device = GetAdapter().GetDevice(GPUMask.ToIndex());
774   Объявляет — FD3D12CommandContext* CmdContext;
775   Выбор ветви — switch (Pipeline)
777     Ветка default
777       Вызывает checkNoEntry()
778     Ветка ERHIPipeline::Graphics
778       Записывает в CmdContext значение Device->ObtainContextGraphics()
778       Выходит из ближайшего цикла или switch — break;
779     Ветка ERHIPipeline::AsyncCompute
779       Записывает в CmdContext значение Device->ObtainContextCompute()
779       Выходит из ближайшего цикла или switch — break;
782   Вызывает check(CmdContext->GetPhysicalGPUMask() == GPUMask)
784   Возвращает CmdContext
786 Иначе
788   Объявляет — FD3D12CommandContextRedirector* CmdContextRedirector = new FD3D12CommandContextRedirector(&GetAdapter(), GetD3DCommandQueueType(Pipeline), false);
789   Вызывает CmdContextRedirector->SetPhysicalGPUMask(GPUMask)
791   Перебор — for (uint32 GPUIndex : GPUMask)
793     Объявляет — FD3D12Device* Device = GetAdapter().GetDevice(GPUIndex);
795     Объявляет — FD3D12CommandContext* CmdContext;
796     Выбор ветви — switch (Pipeline)
798       Ветка default
798         Вызывает checkNoEntry()
799       Ветка ERHIPipeline::Graphics
799         Записывает в CmdContext значение Device->ObtainContextGraphics()
799         Выходит из ближайшего цикла или switch — break;
800       Ветка ERHIPipeline::AsyncCompute
800         Записывает в CmdContext значение Device->ObtainContextCompute()
800         Выходит из ближайшего цикла или switch — break;
803     Вызывает CmdContextRedirector->SetPhysicalContext(CmdContext)
806   Возвращает CmdContextRedirector
```

<a id="sym-1266547"></a>

## FD3D12DynamicRHI::RHICreateTransition

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.cpp, строка 810 · function

```
void FD3D12DynamicRHI::RHICreateTransition(FRHITransition * Transition,const FRHITransitionCreateInfo & CreateInfo)
```

AST · строки 810–813

```
812 Вызывает GetAdapter().CreateTransition(Transition, CreateInfo)
```

<a id="sym-1266548"></a>

## FD3D12DynamicRHI::RHIReleaseTransition

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.cpp, строка 815 · function

```
void FD3D12DynamicRHI::RHIReleaseTransition(FRHITransition * Transition)
```

AST · строки 815–818

```
817 Вызывает GetAdapter().ReleaseTransition(Transition)
```

<a id="sym-1266549"></a>

## FD3D12DynamicRHI::RHICreateTransientResourceAllocator

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.cpp, строка 820 · function

```
IRHITransientResourceAllocator * FD3D12DynamicRHI::RHICreateTransientResourceAllocator()
```

AST · строки 820–823

```
822 Возвращает new FD3D12TransientResourceHeapAllocator(GetAdapter().GetOrCreateTransientHeapCache())
```

<a id="sym-1266550"></a>

## FD3D12CommandContextRedirector::FD3D12CommandContextRedirector

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.cpp, строка 831 · function

```
FD3D12CommandContextRedirector::FD3D12CommandContextRedirector(class FD3D12Adapter * InParent,ED3D12QueueType QueueType,bool InIsDefaultContext)
```

AST · строки 831–838

```
832 Инициализирует — : FD3D12CommandContextBase(InParent, FRHIGPUMask::All()) , QueueType(QueueType) , bIsDefaultContext(InIsDefaultContext)
836 Перебор — for (FD3D12CommandContext*& Context : PhysicalContexts)
837   Записывает в Context значение nullptr
```

<a id="sym-1266551"></a>

## FD3D12CommandContextRedirector::RHITransferResources

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.cpp, строка 841 · function

```
void FD3D12CommandContextRedirector::RHITransferResources(TConstArrayView<FTransferResourceParams> Params)
```

AST с фрагментами · строки 841–1064

```
843 Если (Params.Num() == 0)
844   Завершает вызов без значения
846 Объявляет — auto MGPUSync = [this](FRHIGPUMask SignalMask, TOptional<FRHIGPUMask> WaitMask = {}) { FRHIGPUMask CombinedMask = SignalMask; if (WaitMask.IsSet()) { CombinedMask |= WaitMask.GetValue(); } // Signal a sync point on each source GPU TStaticArray<FD3D12SyncPointRef, MAX_NUM_GPUS> SyncPoints; for (uint32 GPUIndex : SignalMask) { SyncPoints[GPUIndex] = FD3D12SyncPoint::Create(ED3D12SyncPointType::GPUOnly, UE_D3D12_STATIC_FNAME("TransferResources")); PhysicalContexts[GPUIndex]->SignalSyncPoint(SyncPoints[GPUIndex]); } // Wait for sync points if (WaitMask.IsSet()) { for (uint32 WaitGPUIndex : WaitMask.GetValue()) { for (uint32 SignalGPUIndex : SignalMask) { PhysicalContexts[WaitGPUIndex]->WaitSyncPoint(SyncPoints[SignalGPUIndex]); } } } return SyncPoints; };
878 Объявляет — FRHIGPUMask SrcMask, DstMask;
879 Объявляет — bool bLockstep = GD3D12UnsafeCrossGPUTransfers == false;
880 Объявляет — bool bDelayFence = false;
883 Объявляет — bool bFirst = true;
884 Перебор — for (const FTransferResourceParams& Param : Params)
886   Объявляет — FD3D12CommandContext* SrcContext = PhysicalContexts[Param.SrcGPUIndex];
887   Объявляет — FD3D12CommandContext* DstContext = PhysicalContexts[Param.DestGPUIndex];
888   Если (!ensure(SrcContext && DstContext))
890     Переходит к следующей итерации — continue;
894   Обновляет bLockstep операцией |= с Param.bLockStepGPUs
897   Если (bFirst)
899     Записывает в SrcMask значение FRHIGPUMask::FromIndex(Param.SrcGPUIndex)
900     Записывает в DstMask значение FRHIGPUMask::FromIndex(Param.DestGPUIndex)
901     Записывает в bDelayFence значение Param.DelayedFence != nullptr
902     Записывает в bFirst значение false
904   Иначе
906     Обновляет SrcMask операцией |= с FRHIGPUMask::FromIndex(Param.SrcGPUIndex)
907     Обновляет DstMask операцией |= с FRHIGPUMask::FromIndex(Param.DestGPUIndex)
908     Вызывает check(bDelayFence == (Param.DelayedFence != nullptr))
911   Объявляет — FD3D12Resource* SrcResource;
912   Объявляет — FD3D12Resource* DstResource;
914   Если (Param.Texture)
916     Вызывает check(Param.Buffer == nullptr)
918     Записывает в SrcResource значение FD3D12CommandContext::RetrieveTexture(Param.Texture, Param.SrcGPUIndex )->GetResource()
919     Записывает в DstResource значение FD3D12CommandContext::RetrieveTexture(Param.Texture, Param.DestGPUIndex)->GetResource()
921   Иначе
923     Вызывает check(Param.Buffer != nullptr)
925     Записывает в SrcResource значение FD3D12DynamicRHI::ResourceCast(Param.Buffer.GetReference(), Param.SrcGPUIndex )->GetResource()
926     Записывает в DstResource значение FD3D12DynamicRHI::ResourceCast(Param.Buffer.GetReference(), Param.DestGPUIndex)->GetResource()
932 Перебор — for (const FTransferResourceParams& Param : Params)
934   Если (Param.PreTransferFence)
936     Объявляет — FTransferResourceFenceData* FenceData = Param.PreTransferFence;
937     Перебор — for (uint32 GPUIndex : FenceData->Mask)
939       Объявляет — FD3D12SyncPoint* SyncPoint = static_cast<FD3D12SyncPoint*>(FenceData->SyncPoints[GPUIndex]);
941       Вызывает PhysicalContexts[GPUIndex]->WaitSyncPoint(SyncPoint)
943       Вызывает SyncPoint->Release()
946     Операция — delete FenceData
951 Если (bLockstep)
954   Вызывает MGPUSync(SrcMask | DstMask, SrcMask | DstMask)
956 Иначе
958   Перебор — for (const FTransferResourceParams& Param : Params)
960     Если (Param.bPullData)
963       Вызывает MGPUSync(SrcMask, DstMask)
964       Выходит из ближайшего цикла или switch — break;
970 Перебор — for (const FTransferResourceParams& Param : Params)
972   Объявляет — FD3D12CommandContext* SrcContext = PhysicalContexts[Param.SrcGPUIndex];
973   Объявляет — FD3D12CommandContext* DstContext = PhysicalContexts[Param.DestGPUIndex];
974   Если (!ensure(SrcContext && DstContext))
976     Переходит к следующей итерации — continue;
979   Объявляет — FD3D12CommandContext* CopyContext = Param.bPullData ? DstContext : SrcContext;
981   Если (Param.Texture)
983     Объявляет — FD3D12Texture* SrcTexture = FD3D12CommandContext::RetrieveTexture(Param.Texture, Param.SrcGPUIndex);
984     Объявляет — FD3D12Texture* DstTexture = FD3D12CommandContext::RetrieveTexture(Param.Texture, Param.DestGPUIndex);
987     Если (Param.Max.Z == 0)
989       Вызывает CopyContext->GraphicsCommandList()->CopyResource(DstTexture->GetResource()->GetResource(), SrcTexture->GetResource()->GetResource())
991       Вызывает CopyContext->UpdateResidency(SrcTexture->GetResource())
992       Вызывает CopyContext->UpdateResidency(DstTexture->GetResource())
994     Иначе
997       Вызывает check(Param.Texture->GetTexture2D() != nullptr)
999       Вызывает ensureMsgf( Param.Min.X >= 0 && Param.Min.Y >= 0 && Param.Min.Z >= 0 && Param.Max.X >= 0 && Param.Max.Y >= 0 && Param.Max.Z >= 0, TEXT("Invalid rect for texture transfer: %i, %i, %i, %i, %i, %i"), Param.Min.X, Param.Min.Y, Param.Min.Z, Param.Max.X, Param.Max.Y, Param.Max.Z)
1004       Объявляет — D3D12_BOX Box = { (UINT)Param.Min.X, (UINT)Param.Min.Y, (UINT)Param.Min.Z, (UINT)Param.Max.X, (UINT)Param.Max.Y, (UINT)Param.Max.Z };
1006       Объявляет — CD3DX12_TEXTURE_COPY_LOCATION SrcLocation(SrcTexture->GetResource()->GetResource(), 0);
1007       Объявляет — CD3DX12_TEXTURE_COPY_LOCATION DstLocation(DstTexture->GetResource()->GetResource(), 0);
1009       Вызывает CopyContext->CopyTextureRegionChecked(&DstLocation, Box.left, Box.top, Box.front, DstTexture->GetFormat(), &SrcLocation, &Box, SrcTexture->GetFormat(), DstTexture->GetName(), SrcTexture->GetName())
1011       Вызывает CopyContext->UpdateResidency(SrcTexture->GetResource())
1012       Вызывает CopyContext->UpdateResidency(DstTexture->GetResource())
1015   Иначе
1017     Объявляет — FD3D12Resource* SrcResource = FD3D12DynamicRHI::ResourceCast(Param.Buffer.GetReference(), Param.SrcGPUIndex)->GetResource();
1018     Объявляет — FD3D12Resource* DstResource = FD3D12DynamicRHI::ResourceCast(Param.Buffer.GetReference(), Param.DestGPUIndex)->GetResource();
1020     Вызывает CopyContext->GraphicsCommandList()->CopyResource(DstResource->GetResource(), SrcResource->GetResource())
1022     Вызывает CopyContext->UpdateResidency(SrcResource)
1023     Вызывает CopyContext->UpdateResidency(DstResource)
1028 Если (bLockstep)
1031   Вызывает MGPUSync(SrcMask | DstMask, SrcMask | DstMask)
1033 Иначе
1033   Если (bDelayFence)
1035     Объявляет — auto SyncPoints = MGPUSync(SrcMask | DstMask);
1037     Перебор — for (const FTransferResourceParams& Param : Params)
1039       Вызывает check(Param.DelayedFence)
1040       Записывает в Param.DelayedFence->Mask значение SrcMask | DstMask
1043       Цикл — for (int32 Index = 0; Index < SyncPoints.Num(); ++Index)
1045         Объявляет — FD3D12SyncPointRef& SyncPoint = SyncPoints[Index];
1047         Если (SyncPoint)
1049           Вызывает SyncPoint->AddRef()
1050           Записывает в Param.DelayedFence->SyncPoints[Index] значение SyncPoint.GetReference()
1052         Иначе
1054           Записывает в Param.DelayedFence->SyncPoints[Index] значение nullptr
1059   Иначе
1062     Вызывает MGPUSync(SrcMask, DstMask)
```

<a id="sym-1266552"></a>

## FD3D12CommandContextRedirector::RHITransferResources::__anon257f7f850202

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.cpp, строка 847 · function

```
FD3D12CommandContextRedirector::RHITransferResources::__anon257f7f850202(FRHIGPUMask SignalMask, TOptional<FRHIGPUMask> WaitMask = {})
```

Лямбда AST · строки 847–875

```
846 Захват лямбды — [this]
848 Объявляет — FRHIGPUMask CombinedMask = SignalMask;
849 Если (WaitMask.IsSet())
851   Обновляет CombinedMask операцией |= с WaitMask.GetValue()
855 Объявляет — TStaticArray<FD3D12SyncPointRef, MAX_NUM_GPUS> SyncPoints;
856 Перебор — for (uint32 GPUIndex : SignalMask)
858   Записывает в SyncPoints[GPUIndex] значение FD3D12SyncPoint::Create(ED3D12SyncPointType::GPUOnly, UE_D3D12_STATIC_FNAME("TransferResources"))
859   Вызывает PhysicalContexts[GPUIndex]->SignalSyncPoint(SyncPoints[GPUIndex])
863 Если (WaitMask.IsSet())
865   Перебор — for (uint32 WaitGPUIndex : WaitMask.GetValue())
867     Перебор — for (uint32 SignalGPUIndex : SignalMask)
869       Вызывает PhysicalContexts[WaitGPUIndex]->WaitSyncPoint(SyncPoints[SignalGPUIndex])
874 Возвращает SyncPoints
```

<a id="sym-1266553"></a>

## FD3D12CommandContextRedirector::RHITransferResourceSignal

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.cpp, строка 1066 · function

```
void FD3D12CommandContextRedirector::RHITransferResourceSignal(TConstArrayView<FTransferResourceFenceData * > FenceDatas,FRHIGPUMask SrcGPUMask)
```

AST · строки 1066–1082

```
1068 Вызывает check(FenceDatas.Num() == SrcGPUMask.GetNumActive())
1070 Объявляет — uint32 FenceIndex = 0;
1071 Перебор — for (uint32 SrcGPUIndex : SrcGPUMask)
1073   Объявляет — FD3D12SyncPointRef SyncPoint = FD3D12SyncPoint::Create(ED3D12SyncPointType::GPUOnly, UE_D3D12_STATIC_FNAME("TransferResourceSignal"));
1074   Вызывает SyncPoint->AddRef()
1076   Вызывает PhysicalContexts[SrcGPUIndex]->SignalSyncPoint(SyncPoint)
1078   Объявляет — FTransferResourceFenceData* FenceData = FenceDatas[FenceIndex++];
1079   Записывает в FenceData->Mask значение FRHIGPUMask::FromIndex(SrcGPUIndex)
1080   Записывает в FenceData->SyncPoints[SrcGPUIndex] значение SyncPoint
```

<a id="sym-1266554"></a>

## FD3D12CommandContextRedirector::RHITransferResourceWait

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.cpp, строка 1084 · function

```
void FD3D12CommandContextRedirector::RHITransferResourceWait(TConstArrayView<FTransferResourceFenceData * > FenceDatas)
```

AST · строки 1084–1120

```
1086 Объявляет — FRHIGPUMask AllMasks;
1087 Цикл — for (int32 Index = 0; Index < FenceDatas.Num(); ++Index)
1089   Записывает в AllMasks значение Index == 0 ? FenceDatas[Index]->Mask : FenceDatas[Index]->Mask | AllMasks
1094 Перебор — for (FTransferResourceFenceData* FenceData : FenceDatas)
1097   Перебор — for (uint32 WaitGPUIndex : FenceData->Mask)
1099     Перебор — for (void* SyncPointPtr : FenceData->SyncPoints)
1101       Если (SyncPointPtr)
1103         Объявляет — FD3D12SyncPoint* SyncPoint = static_cast<FD3D12SyncPoint*>(SyncPointPtr);
1104         Вызывает PhysicalContexts[WaitGPUIndex]->WaitSyncPoint(SyncPoint)
1110   Перебор — for (void* SyncPointPtr : FenceData->SyncPoints)
1112     Если (SyncPointPtr)
1114       Вызывает static_cast<FD3D12SyncPoint*>(SyncPointPtr)->Release()
1118   Операция — delete FenceData
```

<a id="sym-1266555"></a>

## FD3D12CommandContextRedirector::RHICrossGPUTransfer

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.cpp, строка 1122 · function

```
void FD3D12CommandContextRedirector::RHICrossGPUTransfer(TConstArrayView<FTransferResourceParams> Params,TConstArrayView<FCrossGPUTransferFence * > PreTransfer,TConstArrayView<FCrossGPUTransferFence * > PostTransfer)
```

AST · строки 1122–1201

```
1124 Если (Params.Num() == 0)
1125   Завершает вызов без значения
1128 Перебор — for (FCrossGPUTransferFence* PreTransferSyncPoint : PreTransfer)
1130   Объявляет — FD3D12SyncPoint* SyncPoint = static_cast<FD3D12SyncPoint*>(PreTransferSyncPoint->SyncPoint);
1132   Вызывает PhysicalContexts[PreTransferSyncPoint->WaitGPUIndex]->WaitSyncPoint(SyncPoint)
1134   Вызывает SyncPoint->Release()
1136   Операция — delete PreTransferSyncPoint
1140 Перебор — for (const FTransferResourceParams& Param : Params)
1142   Объявляет — FD3D12CommandContext* SrcContext = PhysicalContexts[Param.SrcGPUIndex];
1144   Если (Param.Texture)
1146     Объявляет — FD3D12Texture* SrcTexture = FD3D12CommandContext::RetrieveTexture(Param.Texture, Param.SrcGPUIndex);
1147     Объявляет — FD3D12Texture* DstTexture = FD3D12CommandContext::RetrieveTexture(Param.Texture, Param.DestGPUIndex);
1150     Если (Param.Max.Z == 0)
1152       Вызывает SrcContext->GraphicsCommandList()->CopyResource(DstTexture->GetResource()->GetResource(), SrcTexture->GetResource()->GetResource())
1154       Вызывает SrcContext->UpdateResidency(SrcTexture->GetResource())
1155       Вызывает SrcContext->UpdateResidency(DstTexture->GetResource())
1157     Иначе
1160       Вызывает check(Param.Texture->GetTexture2D() != nullptr)
1162       Вызывает ensureMsgf( Param.Min.X >= 0 && Param.Min.Y >= 0 && Param.Min.Z >= 0 && Param.Max.X >= 0 && Param.Max.Y >= 0 && Param.Max.Z >= 0, TEXT("Invalid rect for texture transfer: %i, %i, %i, %i, %i, %i"), Param.Min.X, Param.Min.Y, Param.Min.Z, Param.Max.X, Param.Max.Y, Param.Max.Z)
1167       Объявляет — D3D12_BOX Box = { (UINT)Param.Min.X, (UINT)Param.Min.Y, (UINT)Param.Min.Z, (UINT)Param.Max.X, (UINT)Param.Max.Y, (UINT)Param.Max.Z };
1169       Объявляет — CD3DX12_TEXTURE_COPY_LOCATION SrcLocation(SrcTexture->GetResource()->GetResource(), 0);
1170       Объявляет — CD3DX12_TEXTURE_COPY_LOCATION DstLocation(DstTexture->GetResource()->GetResource(), 0);
1172       Вызывает SrcContext->CopyTextureRegionChecked(&DstLocation, Box.left, Box.top, Box.front, DstTexture->GetFormat(), &SrcLocation, &Box, SrcTexture->GetFormat(), DstTexture->GetName(), SrcTexture->GetName())
1174       Вызывает SrcContext->UpdateResidency(SrcTexture->GetResource())
1175       Вызывает SrcContext->UpdateResidency(DstTexture->GetResource())
1178   Иначе
1180     Объявляет — FD3D12Resource* SrcResource = FD3D12DynamicRHI::ResourceCast(Param.Buffer.GetReference(), Param.SrcGPUIndex)->GetResource();
1181     Объявляет — FD3D12Resource* DstResource = FD3D12DynamicRHI::ResourceCast(Param.Buffer.GetReference(), Param.DestGPUIndex)->GetResource();
1183     Вызывает SrcContext->GraphicsCommandList()->CopyResource(DstResource->GetResource(), SrcResource->GetResource())
1185     Вызывает SrcContext->UpdateResidency(SrcResource)
1186     Вызывает SrcContext->UpdateResidency(DstResource)
1192 Объявляет — FD3D12SyncPointRef SyncPoint = FD3D12SyncPoint::Create(ED3D12SyncPointType::GPUOnly, UE_D3D12_STATIC_FNAME("RHICrossGPUTransfer"));
1193 Вызывает PhysicalContexts[Params[0].SrcGPUIndex]->SignalSyncPoint(SyncPoint)
1195 Перебор — for (FCrossGPUTransferFence* PostTransferSyncPoint : PostTransfer)
1198   Вызывает SyncPoint->AddRef()
1199   Записывает в PostTransferSyncPoint->SyncPoint значение SyncPoint.GetReference()
```

<a id="sym-1266556"></a>

## FD3D12CommandContextRedirector::RHICrossGPUTransferSignal

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.cpp, строка 1203 · function

```
void FD3D12CommandContextRedirector::RHICrossGPUTransferSignal(TConstArrayView<FTransferResourceParams> Params,TConstArrayView<FCrossGPUTransferFence * > PreTransfer)
```

AST · строки 1203–1214

```
1205 Перебор — for (FCrossGPUTransferFence* TransferSyncPoint : PreTransfer)
1207   Объявляет — FD3D12SyncPointRef SyncPoint = FD3D12SyncPoint::Create(ED3D12SyncPointType::GPUOnly, UE_D3D12_STATIC_FNAME("RHICrossGPUTransferSignal"));
1208   Вызывает SyncPoint->AddRef()
1210   Вызывает PhysicalContexts[TransferSyncPoint->SignalGPUIndex]->SignalSyncPoint(SyncPoint)
1212   Записывает в TransferSyncPoint->SyncPoint значение SyncPoint
```

<a id="sym-1266557"></a>

## FD3D12CommandContextRedirector::RHICrossGPUTransferWait

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.cpp, строка 1216 · function

```
void FD3D12CommandContextRedirector::RHICrossGPUTransferWait(TConstArrayView<FCrossGPUTransferFence * > PostTransfer)
```

AST · строки 1216–1230

```
1218 Перебор — for (FCrossGPUTransferFence* TransferSyncPoint : PostTransfer)
1220   Если (TransferSyncPoint->SyncPoint)
1222     Объявляет — FD3D12SyncPoint* SyncPoint = static_cast<FD3D12SyncPoint*>(TransferSyncPoint->SyncPoint);
1223     Вызывает PhysicalContexts[TransferSyncPoint->WaitGPUIndex]->WaitSyncPoint(SyncPoint)
1225     Вызывает SyncPoint->Release()
1228   Операция — delete TransferSyncPoint
```

<a id="sym-1266558"></a>

## FD3D12DeferredDeleteObject::FD3D12DeferredDeleteObject

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 116 · function

```
FD3D12DeferredDeleteObject::FD3D12DeferredDeleteObject(FD3D12Resource * RHIObject)
```

AST · строки 116–119

```
117 Инициализирует — : Type(EType::RHIObject) , RHIObject(RHIObject)
119 Пустое тело функции.
```

<a id="sym-1266559"></a>

## FD3D12DeferredDeleteObject::FD3D12DeferredDeleteObject

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 121 · function

```
FD3D12DeferredDeleteObject::FD3D12DeferredDeleteObject(FD3D12Heap * InHeap)
```

AST · строки 121–124

```
122 Инициализирует — : Type(EType::Heap) , Heap(InHeap)
124 Пустое тело функции.
```

<a id="sym-1266560"></a>

## FD3D12DeferredDeleteObject::FD3D12DeferredDeleteObject

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 126 · function

```
FD3D12DeferredDeleteObject::FD3D12DeferredDeleteObject(FD3D12DescriptorHeap * InDescriptorHeap,EType Type)
```

AST · строки 126–135

```
127 Инициализирует — : Type(Type) , DescriptorHeap(InDescriptorHeap)
130 Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
131   Вызывает check(Type == EType::BindlessDescriptorHeap || Type == EType::DescriptorHeap)
132   Ветка препроцессора — #else
133     Вызывает check(Type == EType::DescriptorHeap)
```

<a id="sym-1266561"></a>

## FD3D12DeferredDeleteObject::FD3D12DeferredDeleteObject

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 137 · function

```
FD3D12DeferredDeleteObject::FD3D12DeferredDeleteObject(ID3D12Object * D3DObject)
```

AST · строки 137–140

```
138 Инициализирует — : Type(EType::D3DObject) , D3DObject(D3DObject)
140 Пустое тело функции.
```

<a id="sym-1266562"></a>

## FD3D12DeferredDeleteObject::FD3D12DeferredDeleteObject

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 143 · function

```
FD3D12DeferredDeleteObject::FD3D12DeferredDeleteObject(FRHIDescriptorAllocation Allocation,ERHIDescriptorTypeMask TypeMask,FD3D12Device * Device)
```

AST · строки 143–146

```
144 Инициализирует — : Type(EType::DescriptorAllocation) , DescriptorAllocation({ Allocation, TypeMask, Device })
146 Пустое тело функции.
```

<a id="sym-1266563"></a>

## FD3D12DeferredDeleteObject::FD3D12DeferredDeleteObject

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 148 · function

```
FD3D12DeferredDeleteObject::FD3D12DeferredDeleteObject(FRHIDescriptorHandle Handle,FD3D12Device * Device)
```

AST · строки 148–151

```
149 Инициализирует — : Type(EType::BindlessDescriptor) , BindlessDescriptor({ Handle, Device })
151 Пустое тело функции.
```

<a id="sym-1266564"></a>

## FD3D12DeferredDeleteObject::FD3D12DeferredDeleteObject

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 154 · function

```
FD3D12DeferredDeleteObject::FD3D12DeferredDeleteObject(void * Ptr,EType Type)
```

AST · строки 154–159

```
155 Инициализирует — : Type(Type) , CPUAllocation(Ptr)
158 Вызывает check(Type == EType::CPUAllocation)
```

<a id="sym-1266565"></a>

## FD3D12DeferredDeleteObject::FD3D12DeferredDeleteObject

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 161 · function

```
FD3D12DeferredDeleteObject::FD3D12DeferredDeleteObject(FD3D12OnlineDescriptorBlock * Block,FD3D12OnlineDescriptorManager * Manager)
```

AST · строки 161–164

```
162 Инициализирует — : Type(EType::DescriptorBlock) , DescriptorBlock({ Block, Manager })
164 Пустое тело функции.
```

<a id="sym-1266566"></a>

## FD3D12DeferredDeleteObject::FD3D12DeferredDeleteObject

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 166 · function

```
FD3D12DeferredDeleteObject::FD3D12DeferredDeleteObject(FPlatformMemory::FPlatformVirtualMemoryBlock & VirtualBlock,ETextureCreateFlags Flags,uint64 CommittedTextureSize,void * RawMemory)
```

AST · строки 166–169

```
167 Инициализирует — : Type(EType::VirtualAllocation) , VirtualAllocDescriptor({ VirtualBlock, Flags, CommittedTextureSize, RawMemory })
169 Пустое тело функции.
```

<a id="sym-1266567"></a>

## FD3D12DeferredDeleteObject::FD3D12DeferredDeleteObject

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 171 · function

```
FD3D12DeferredDeleteObject::FD3D12DeferredDeleteObject(TUniqueFunction<void ()> && Func)
```

AST · строки 171–174

```
172 Инициализирует — : Type(EType::Func) , Func(new TUniqueFunction<void()>(MoveTemp(Func)))
174 Пустое тело функции.
```

<a id="sym-1266568"></a>

## FD3D12DeferredDeleteObject::FD3D12DeferredDeleteObject

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 176 · function

```
FD3D12DeferredDeleteObject::FD3D12DeferredDeleteObject(FD3D12Texture * InTexture,TUniquePtr<FD3D12LockedResource> && InLockedResource,uint32 InSubresource)
```

AST · строки 176–188

```
177 Инициализирует — : Type(EType::TextureStagingBuffer)
180 Записывает в TextureStagingBufferData.Texture значение InTexture
181 Вызывает InTexture->AddRef()
184 Объявляет — TUniquePtr<FD3D12LockedResource>* LockedResource = new (TextureStagingBufferData.LockedResourceStorage) TUniquePtr<FD3D12LockedResource>();
185 Записывает в *LockedResource значение MoveTemp(InLockedResource)
187 Записывает в TextureStagingBufferData.Subresource значение InSubresource
```

<a id="sym-1266569"></a>

## FD3D12ContextCommon::FD3D12ContextCommon

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 218 · prototype

```
FD3D12ContextCommon::FD3D12ContextCommon(FD3D12Device * Device,ED3D12QueueType QueueType,bool bIsDefaultContext)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266514)

<a id="sym-1266570"></a>

## FD3D12ContextCommon::~FD3D12ContextCommon

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 221 · prototype

```
FD3D12ContextCommon::~FD3D12ContextCommon()
```

Явное объявление · строки 221–221

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1266571"></a>

## FD3D12ContextCommon::OpenCommandList

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 224 · prototype

```
void FD3D12ContextCommon::OpenCommandList()
```

[Разбор связанной реализации](symbols-1267.md#sym-1266522)

<a id="sym-1266572"></a>

## FD3D12ContextCommon::CloseCommandList

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 225 · prototype

```
void FD3D12ContextCommon::CloseCommandList()
```

[Разбор связанной реализации](symbols-1267.md#sym-1266524)

<a id="sym-1266573"></a>

## FD3D12ContextCommon::ClearState

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 234 · function

```
void FD3D12ContextCommon::ClearState(EClearStateMode ClearStateMode=EClearStateMode::All)
```

AST · строки 234–234

```
234 Пустое тело функции.
```

<a id="sym-1266574"></a>

## FD3D12ContextCommon::ConditionalClearShaderResource

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 235 · function

```
void FD3D12ContextCommon::ConditionalClearShaderResource(FD3D12ResourceLocation * Resource,EShaderParameterTypeMask ShaderParameterTypeMask)
```

AST · строки 235–235

```
235 Пустое тело функции.
```

<a id="sym-1266575"></a>

## FD3D12ContextCommon::SignalSyncPoint

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 239 · prototype

```
void FD3D12ContextCommon::SignalSyncPoint(FD3D12SyncPoint * SyncPoint)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266516)

Комментарий исходника

```
Inserts a command to signal the specified sync point
```

<a id="sym-1266576"></a>

## FD3D12ContextCommon::WaitSyncPoint

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 242 · prototype

```
void FD3D12ContextCommon::WaitSyncPoint(FD3D12SyncPoint * SyncPoint)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266515)

Комментарий исходника

```
Inserts a command that blocks the GPU queue until the specified sync point is signaled.
```

<a id="sym-1266577"></a>

## FD3D12ContextCommon::SignalManualFence

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 245 · prototype

```
void FD3D12ContextCommon::SignalManualFence(ID3D12Fence * Fence,uint64 Value)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266517)

Комментарий исходника

```
Inserts a command that signals the specified D3D12 fence object.
```

<a id="sym-1266578"></a>

## FD3D12ContextCommon::WaitManualFence

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 248 · prototype

```
void FD3D12ContextCommon::WaitManualFence(ID3D12Fence * Fence,uint64 Value,const TSharedPtr<std::atomic<bool>> & bHasSignalled)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266518)

Комментарий исходника

```
Inserts a command that waits the specified D3D12 fence object.
```

<a id="sym-1266579"></a>

## FD3D12ContextCommon::InsertTimestamp

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 252 · prototype

```
FD3D12QueryLocation FD3D12ContextCommon::InsertTimestamp(ED3D12Units Units,uint64 * Target)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266520)

Комментарий исходника

```
Inserts a timestamp query command. "Target" specifies the optional
location the result will be written to by the interrupt handler thread.
```

<a id="sym-1266580"></a>

## FD3D12ContextCommon::AllocateQuery

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 255 · prototype

```
FD3D12QueryLocation FD3D12ContextCommon::AllocateQuery(ED3D12QueryType Type,void * Target)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266519)

Комментарий исходника

```
Allocates a query of the specified type, returning its location.
```

<a id="sym-1266581"></a>

## FD3D12ContextCommon::SetReservedBufferCommitSize

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 260 · prototype

```
void FD3D12ContextCommon::SetReservedBufferCommitSize(FD3D12Buffer * Buffer,uint64 CommitSizeInBytes)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266521)

Комментарий исходника

```
Resizes physical memory allocation for a buffer. Allocates new backing heaps as necessary.
Causes the command list to be split, as reserved resource update operations are performed on the D3D12 queue.
The actual work is deferred via FD3D12Payload.
```

<a id="sym-1266582"></a>

## FD3D12ContextCommon::Finalize

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 264 · prototype

```
void FD3D12ContextCommon::Finalize(TArray<FD3D12Payload * > & OutPayloads)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266526)

Комментарий исходника

```
Complete recording of the current command list set, and appends the resulting
payloads to the given array. Resets the context so new commands can be recorded.
```

<a id="sym-1266583"></a>

## FD3D12ContextCommon::IsAsyncComputeContext

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 271 · function

```
bool FD3D12ContextCommon::IsAsyncComputeContext() const
```

Результат определяет оператор == для левого операнда QueueType и правого операнда ED3D12QueueType::Async.

AST · строки 271–271

```
271 Возвращает QueueType == ED3D12QueueType::Async
```

<a id="sym-1266584"></a>

## FD3D12ContextCommon::GetRHIPipeline

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 272 · prototype

```
ERHIPipeline FD3D12ContextCommon::GetRHIPipeline() const
```

[Разбор связанной реализации](symbols-1267.md#sym-1266527)

<a id="sym-1266585"></a>

## FD3D12ContextCommon::IsDefaultContext

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 276 · function

```
bool FD3D12ContextCommon::IsDefaultContext() const
```

AST · строки 276–276

```
276 Возвращает bIsDefaultContext
```

<a id="sym-1266586"></a>

## FD3D12ContextCommon::IsOpen

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 278 · function

```
bool FD3D12ContextCommon::IsOpen() const
```

Результат определяет оператор != для левого операнда CommandList и правого операнда nullptr.

AST · строки 278–278

```
278 Возвращает CommandList != nullptr
```

<a id="sym-1266587"></a>

## FD3D12ContextCommon::IsPendingCommands

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 279 · function

```
bool FD3D12ContextCommon::IsPendingCommands() const
```

AST · строки 279–279

```
279 Возвращает IsOpen() || Barriers->GetNumPendingBarriers()
```

<a id="sym-1266588"></a>

## FD3D12ContextCommon::GetContextSyncPoint

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 281 · function

```
FD3D12SyncPoint * FD3D12ContextCommon::GetContextSyncPoint()
```

AST · строки 281–290

```
283 Если (!ContextSyncPoint)
285   Записывает в ContextSyncPoint значение FD3D12SyncPoint::Create(ED3D12SyncPointType::GPUAndCPU, UE_D3D12_STATIC_FNAME("ContextSyncPoint"))
286   Вызывает BatchedSyncPoints.ToSignal.Add(ContextSyncPoint)
289 Возвращает ContextSyncPoint
```

<a id="sym-1266589"></a>

## FD3D12ContextCommon::BindDiagnosticBuffer

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 300 · prototype

```
void FD3D12ContextCommon::BindDiagnosticBuffer(FD3D12RootSignature const * RootSignature,ED3D12PipelineType PipelineType)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266510)

<a id="sym-1266590"></a>

## FD3D12ContextCommon::GetTimestampQueries

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 302 · function

```
FD3D12QueryAllocator & FD3D12ContextCommon::GetTimestampQueries()
```

Границы Ctags · строки 302–305

```
304 Возвращает TimestampQueries
```

<a id="sym-1266591"></a>

## FD3D12ContextCommon::BeginRecursiveCommand

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 329 · function

```
void FD3D12ContextCommon::BeginRecursiveCommand()
```

AST · строки 329–332

```
330 Пустое тело функции.
```

<a id="sym-1266592"></a>

## FD3D12ContextCommon::GetCommandList

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 335 · function

```
FD3D12CommandList & FD3D12ContextCommon::GetCommandList()
```

Границы Ctags · строки 335–340

```
337 Вызывает OpenIfNotAlready()
339 Возвращает *CommandList
```

<a id="sym-1266593"></a>

## FD3D12ContextCommon::WriteMarker

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 344 · prototype

```
void FD3D12ContextCommon::WriteMarker(D3D12_GPU_VIRTUAL_ADDRESS Address,uint32 Value,EMarkerType Type)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266509)

<a id="sym-1266594"></a>

## FD3D12ContextCommon::GetPayload

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 354 · function

```
FD3D12Payload * FD3D12ContextCommon::GetPayload(EPhase Phase)
```

AST · строки 354–363

```
356 Если (Payloads.Num() == 0 || Phase < CurrentPhase)
358   Вызывает NewPayload()
361 Записывает в CurrentPhase значение Phase
362 Возвращает Payloads.Last()
```

<a id="sym-1266595"></a>

## FD3D12ContextCommon::NewPayload

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 365 · prototype

```
void FD3D12ContextCommon::NewPayload()
```

[Разбор связанной реализации](symbols-1267.md#sym-1266536)

<a id="sym-1266596"></a>

## FD3D12ContextCommon::OpenIfNotAlready

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 373 · function

```
void FD3D12ContextCommon::OpenIfNotAlready()
```

AST · строки 373–379

```
375 Если (!CommandList)
377   Вызывает OpenCommandList()
```

<a id="sym-1266597"></a>

## FD3D12ContextCommon::SetPresent

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 382 · prototype

```
void FD3D12ContextCommon::SetPresent(FD3D12PresentArgs & PresentArgs)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266537)

Комментарий исходника

```
Set the Present Params in the context for the Submission Thread to call the native Present
```

<a id="sym-1266598"></a>

## FD3D12ContextCommon::FlushCommands

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 385 · prototype

```
void FD3D12ContextCommon::FlushCommands(ED3D12FlushFlags FlushFlags=ED3D12FlushFlags::None)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266538)

Комментарий исходника

```
Flushes any pending commands in this context to the GPU.
```

<a id="sym-1266599"></a>

## FD3D12ContextCommon::ConditionalSplitCommandList

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 389 · prototype

```
void FD3D12ContextCommon::ConditionalSplitCommandList()
```

[Разбор связанной реализации](symbols-1267.md#sym-1266539)

Комментарий исходника

```
Closes the current command list if the number of enqueued commands exceeds
the threshold defined by the "D3D12.MaxCommandsPerCommandList" cvar.
```

<a id="sym-1266600"></a>

## FD3D12ContextCommon::BaseCommandList

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 391 · function

```
auto FD3D12ContextCommon::BaseCommandList()
```

AST · строки 391–391

```
391 Возвращает GetCommandList().BaseCommandList()
```

<a id="sym-1266601"></a>

## FD3D12ContextCommon::CopyCommandList

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 392 · function

```
auto FD3D12ContextCommon::CopyCommandList()
```

AST · строки 392–392

```
392 Возвращает GetCommandList().CopyCommandList()
```

<a id="sym-1266602"></a>

## FD3D12ContextCommon::GraphicsCommandList

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 393 · function

```
auto FD3D12ContextCommon::GraphicsCommandList()
```

AST · строки 393–393

```
393 Возвращает GetCommandList().GraphicsCommandList()
```

<a id="sym-1266603"></a>

## FD3D12ContextCommon::GraphicsCommandList1

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 395 · function

```
auto FD3D12ContextCommon::GraphicsCommandList1()
```

AST · строки 395–395

```
395 Возвращает GetCommandList().GraphicsCommandList1()
```

<a id="sym-1266604"></a>

## FD3D12ContextCommon::GraphicsCommandList2

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 398 · function

```
auto FD3D12ContextCommon::GraphicsCommandList2()
```

AST · строки 398–398

```
398 Возвращает GetCommandList().GraphicsCommandList2()
```

<a id="sym-1266605"></a>

## FD3D12ContextCommon::GraphicsCommandList3

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 401 · function

```
auto FD3D12ContextCommon::GraphicsCommandList3()
```

AST · строки 401–401

```
401 Возвращает GetCommandList().GraphicsCommandList3()
```

<a id="sym-1266606"></a>

## FD3D12ContextCommon::GraphicsCommandList4

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 404 · function

```
auto FD3D12ContextCommon::GraphicsCommandList4()
```

AST · строки 404–404

```
404 Возвращает GetCommandList().GraphicsCommandList4()
```

<a id="sym-1266607"></a>

## FD3D12ContextCommon::GraphicsCommandList5

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 407 · function

```
auto FD3D12ContextCommon::GraphicsCommandList5()
```

AST · строки 407–407

```
407 Возвращает GetCommandList().GraphicsCommandList5()
```

<a id="sym-1266608"></a>

## FD3D12ContextCommon::GraphicsCommandList6

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 410 · function

```
auto FD3D12ContextCommon::GraphicsCommandList6()
```

AST · строки 410–410

```
410 Возвращает GetCommandList().GraphicsCommandList6()
```

<a id="sym-1266609"></a>

## FD3D12ContextCommon::GraphicsCommandList7

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 413 · function

```
auto FD3D12ContextCommon::GraphicsCommandList7()
```

AST · строки 413–413

```
413 Возвращает GetCommandList().GraphicsCommandList7()
```

<a id="sym-1266610"></a>

## FD3D12ContextCommon::GraphicsCommandList8

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 416 · function

```
auto FD3D12ContextCommon::GraphicsCommandList8()
```

AST · строки 416–416

```
416 Возвращает GetCommandList().GraphicsCommandList8()
```

<a id="sym-1266611"></a>

## FD3D12ContextCommon::GraphicsCommandList9

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 419 · function

```
auto FD3D12ContextCommon::GraphicsCommandList9()
```

AST · строки 419–419

```
419 Возвращает GetCommandList().GraphicsCommandList9()
```

<a id="sym-1266612"></a>

## FD3D12ContextCommon::GraphicsCommandList10

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 422 · function

```
auto FD3D12ContextCommon::GraphicsCommandList10()
```

AST · строки 422–422

```
422 Возвращает GetCommandList().GraphicsCommandList10()
```

<a id="sym-1266613"></a>

## FD3D12ContextCommon::DebugCommandList

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 426 · function

```
auto FD3D12ContextCommon::DebugCommandList()
```

AST · строки 426–426

```
426 Возвращает GetCommandList().DebugCommandList()
```

<a id="sym-1266614"></a>

## FD3D12ContextCommon::RayTracingCommandList

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 429 · function

```
auto FD3D12ContextCommon::RayTracingCommandList()
```

AST · строки 429–429

```
429 Возвращает GetCommandList().RayTracingCommandList()
```

<a id="sym-1266615"></a>

## FD3D12ContextCommon::AftermathHandle

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 432 · function

```
auto FD3D12ContextCommon::AftermathHandle()
```

AST · строки 432–432

```
432 Возвращает GetCommandList().AftermathHandle()
```

<a id="sym-1266616"></a>

## FD3D12ContextCommon::BeginQuery

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 435 · function

```
void FD3D12ContextCommon::BeginQuery(FD3D12QueryLocation const & Location)
```

AST · строки 435–435

```
435 Вызывает GetCommandList().BeginQuery(Location)
```

<a id="sym-1266617"></a>

## FD3D12ContextCommon::EndQuery

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 436 · function

```
void FD3D12ContextCommon::EndQuery(FD3D12QueryLocation const & Location)
```

AST · строки 436–436

```
436 Вызывает GetCommandList().EndQuery (Location)
```

<a id="sym-1266618"></a>

## FD3D12ContextCommon::UpdateResidency

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 439 · function

```
void FD3D12ContextCommon::UpdateResidency(const FD3D12Resource * Resource)
```

AST · строки 439–439

```
439 Вызывает check(Resource)
439 Вызывает GetCommandList().UpdateResidency(Resource)
```

<a id="sym-1266619"></a>

## FD3D12ContextCommon::UpdateResidency

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 441 · function

```
void FD3D12ContextCommon::UpdateResidency(const FD3D12Resource * Resource)
```

AST · строки 441–441

```
441 Пустое тело функции.
```

<a id="sym-1266620"></a>

## FD3D12ContextCommon::AddGlobalBarrier

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 445 · prototype

```
void FD3D12ContextCommon::AddGlobalBarrier(ED3D12Access InD3D12AccessBefore,ED3D12Access InD3D12AccessAfter)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266815)

Комментарий исходника

```
Resource transition / barrier functions. These get batched and recorded into the command list when FlushResourceBarriers() is called.
```

<a id="sym-1266621"></a>

## FD3D12ContextCommon::AddBarrier

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 449 · prototype

```
void FD3D12ContextCommon::AddBarrier(const FD3D12Resource * pResource,ED3D12Access InD3D12AccessBefore,ED3D12Access InD3D12AccessAfter,uint32 Subresource)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266816)

<a id="sym-1266622"></a>

## FD3D12ContextCommon::FlushResourceBarriers

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 456 · prototype

```
void FD3D12ContextCommon::FlushResourceBarriers()
```

[Разбор связанной реализации](symbols-1267.md#sym-1266817)

Комментарий исходника

```
Flushes the batched resource barriers to the current command list
```

<a id="sym-1266623"></a>

## FD3D12ContextCopy::FD3D12ContextCopy

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 466 · function

```
FD3D12ContextCopy::FD3D12ContextCopy(FD3D12Device * Device)
```

AST · строки 466–468

```
467 Инициализирует — : FD3D12ContextCommon(Device, ED3D12QueueType::Copy, false)
468 Пустое тело функции.
```

<a id="sym-1266624"></a>

## FD3D12CopyScope::GetSyncPoint

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 488 · prototype

```
FD3D12SyncPoint * FD3D12CopyScope::GetSyncPoint() const
```

[Разбор связанной реализации](symbols-1267.md#sym-1266535)

<a id="sym-1266625"></a>

## FD3D12CopyScope::FD3D12CopyScope

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 490 · prototype

```
FD3D12CopyScope::FD3D12CopyScope(FD3D12Device * Device,ED3D12SyncPointType SyncPointType,FD3D12SyncPointRef const & WaitSyncPoint={})
```

[Разбор связанной реализации](symbols-1267.md#sym-1266533)

<a id="sym-1266626"></a>

## FD3D12CopyScope::~FD3D12CopyScope

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 491 · prototype

```
FD3D12CopyScope::~FD3D12CopyScope()
```

[Разбор связанной реализации](symbols-1267.md#sym-1266534)

<a id="sym-1266627"></a>

## FD3D12CommandContextBase::FD3D12CommandContextBase

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 499 · prototype

```
FD3D12CommandContextBase::FD3D12CommandContextBase(FD3D12Adapter * InParent,FRHIGPUMask InGPUMask)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266506)

<a id="sym-1266628"></a>

## FD3D12CommandContextBase::GetGPUMask

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 501 · function

```
FRHIGPUMask FD3D12CommandContextBase::GetGPUMask() const
```

AST · строки 501–501

```
501 Возвращает GPUMask
```

<a id="sym-1266629"></a>

## FD3D12CommandContextBase::GetPhysicalGPUMask

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 502 · function

```
FRHIGPUMask FD3D12CommandContextBase::GetPhysicalGPUMask() const
```

AST · строки 502–502

```
502 Возвращает PhysicalGPUMask
```

<a id="sym-1266630"></a>

## FD3D12CommandContextBase::RHISetAsyncComputeBudget

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 504 · function

```
void FD3D12CommandContextBase::RHISetAsyncComputeBudget(EAsyncComputeBudget Budget)
```

AST · строки 504–504

```
504 Пустое тело функции.
```

<a id="sym-1266631"></a>

## FD3D12CommandContextBase::AsRedirector

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 506 · function

```
class:FD3D12CommandContextRedirector * FD3D12CommandContextBase::AsRedirector()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 506–506

```
506 Возвращает nullptr
```

<a id="sym-1266632"></a>

## FD3D12CommandContextBase::Get

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 508 · function

```
FD3D12CommandContextBase & FD3D12CommandContextBase::Get(FRHICommandListBase & RHICmdList)
```

Границы Ctags · строки 508–511

```
510 Возвращает static_cast<FD3D12CommandContextBase&>(RHICmdList.GetComputeContext().GetLowestLevelContext())
```

<a id="sym-1266633"></a>

## FD3D12CommandContextBase::Get

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 513 · function

```
FD3D12CommandContextBase * FD3D12CommandContextBase::Get(IRHIComputeContext * RHIContext)
```

AST · строки 513–516

```
515 Возвращает RHIContext ? static_cast<FD3D12CommandContextBase*>(&RHIContext->GetLowestLevelContext()) : nullptr
```

<a id="sym-1266634"></a>

## FD3D12CommandContextBase::GetSingleDeviceContext

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 518 · prototype

```
FD3D12CommandContext * FD3D12CommandContextBase::GetSingleDeviceContext(uint32 InGPUIndex)
```

Явное объявление · строки 518–518

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1266635"></a>

## FD3D12CommandContext::FD3D12CommandContext

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 531 · prototype

```
FD3D12CommandContext::FD3D12CommandContext(class FD3D12Device * InParent,ED3D12QueueType QueueType,bool InIsDefaultContext)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266507)

<a id="sym-1266636"></a>

## FD3D12CommandContext::~FD3D12CommandContext

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 532 · prototype

```
FD3D12CommandContext::~FD3D12CommandContext()
```

[Разбор связанной реализации](symbols-1267.md#sym-1266508)

<a id="sym-1266637"></a>

## FD3D12CommandContext::Get

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 534 · function

```
FD3D12CommandContext & FD3D12CommandContext::Get(FRHICommandListBase & RHICmdList,uint32 GPUIndex)
```

Границы Ctags · строки 534–542

```
536 Объявляет — FD3D12CommandContextBase& Base = FD3D12CommandContextBase::Get(RHICmdList);
537 Ветка препроцессора — #if WITH_MGPU
538   Возвращает *Base.GetSingleDeviceContext(GPUIndex)
539   Ветка препроцессора — #else
540     Возвращает static_cast<FD3D12CommandContext&>(Base)
```

<a id="sym-1266638"></a>

## FD3D12CommandContext::OpenCommandList

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 544 · prototype

```
void FD3D12CommandContext::OpenCommandList()
```

[Разбор связанной реализации](symbols-1267.md#sym-1266523)

<a id="sym-1266639"></a>

## FD3D12CommandContext::CloseCommandList

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 545 · prototype

```
void FD3D12CommandContext::CloseCommandList()
```

[Разбор связанной реализации](symbols-1267.md#sym-1266525)

<a id="sym-1266640"></a>

## FD3D12CommandContext::GetPipeline

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 547 · function

```
ERHIPipeline FD3D12CommandContext::GetPipeline() const
```

AST · строки 547–552

```
549 Возвращает QueueType == ED3D12QueueType::Direct ? ERHIPipeline::Graphics : ERHIPipeline::AsyncCompute
```

<a id="sym-1266641"></a>

## FD3D12CommandContext::ClearState

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 554 · prototype

```
void FD3D12CommandContext::ClearState(EClearStateMode ClearStateMode=EClearStateMode::All)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266540)

<a id="sym-1266642"></a>

## FD3D12CommandContext::ConditionalClearShaderResource

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 555 · prototype

```
void FD3D12CommandContext::ConditionalClearShaderResource(FD3D12ResourceLocation * Resource,EShaderParameterTypeMask ShaderParameterTypeMask)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266541)

<a id="sym-1266643"></a>

## FD3D12CommandContext::ClearShaderResources

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 556 · prototype

```
void FD3D12CommandContext::ClearShaderResources(FD3D12UnorderedAccessView * UAV,EShaderParameterTypeMask ShaderParameterTypeMask)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266542)

<a id="sym-1266644"></a>

## FD3D12CommandContext::ClearShaderResources

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 557 · prototype

```
void FD3D12CommandContext::ClearShaderResources(FD3D12BaseShaderResource * Resource,EShaderParameterTypeMask ShaderParameterTypeMask)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266543)

<a id="sym-1266645"></a>

## FD3D12CommandContext::ClearAllShaderResources

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 558 · prototype

```
void FD3D12CommandContext::ClearAllShaderResources()
```

[Разбор связанной реализации](symbols-1267.md#sym-1266544)

<a id="sym-1266646"></a>

## FD3D12CommandContext::FlushProfilerStats

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 560 · function

```
void FD3D12CommandContext::FlushProfilerStats()
```

AST · строки 560–568

```
563 Если (StatEvent)
565   Записывает в GetCommandList().EmplaceProfilerEvent<UE::RHI::GPUProfiler::FEvent::FStats>() значение StatEvent
566   Записывает в StatEvent значение {}
```

<a id="sym-1266647"></a>

## FD3D12CommandContext::InvalidateTextureCache

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 605 · function

```
void FD3D12CommandContext::InvalidateTextureCache()
```

Выполняет присваивание bNeedFlushTextureCache из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 605–605

```
605 Записывает в bNeedFlushTextureCache значение true
```

<a id="sym-1266648"></a>

## FD3D12CommandContext::FlushTextureCacheIfNeeded

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 606 · function

```
void FD3D12CommandContext::FlushTextureCacheIfNeeded()
```

AST · строки 606–614

```
608 Если (bNeedFlushTextureCache)
610   Вызывает FlushTextureCache()
612   Записывает в bNeedFlushTextureCache значение false
```

<a id="sym-1266649"></a>

## FD3D12CommandContext::FlushTextureCache

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 615 · function

```
void FD3D12CommandContext::FlushTextureCache()
```

Границы Ctags · строки 615–615

```
615 Пустое тело функции.
```

<a id="sym-1266650"></a>

## FD3D12CommandContext::CommitNonComputeShaderConstants

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 624 · prototype

```
void FD3D12CommandContext::CommitNonComputeShaderConstants()
```

[Разбор связанной реализации](symbols-1267.md#sym-1266934)

Комментарий исходника

```
needs to be called before each draw call
```

<a id="sym-1266651"></a>

## FD3D12CommandContext::CommitComputeShaderConstants

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 627 · prototype

```
void FD3D12CommandContext::CommitComputeShaderConstants()
```

[Разбор связанной реализации](symbols-1267.md#sym-1266935)

Комментарий исходника

```
needs to be called before each dispatch call
```

<a id="sym-1266652"></a>

## FD3D12CommandContext::SetResourcesFromTables

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 629 · prototype

```
void FD3D12CommandContext::SetResourcesFromTables(const ShaderType * RESTRICT)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1097](symbols-1267.md#sym-1266937) · [строка 1130](symbols-1267.md#sym-1266938)

<a id="sym-1266653"></a>

## FD3D12CommandContext::SetSRVParameter

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 631 · prototype

```
void FD3D12CommandContext::SetSRVParameter(EShaderFrequency Frequency,uint32 SRVIndex,FD3D12ShaderResourceView * SRV)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266912)

<a id="sym-1266654"></a>

## FD3D12CommandContext::SetUAVParameter

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 632 · prototype

```
void FD3D12CommandContext::SetUAVParameter(EShaderFrequency Frequency,uint32 UAVIndex,FD3D12UnorderedAccessView * UAV)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266911)

<a id="sym-1266655"></a>

## FD3D12CommandContext::CommitGraphicsResourceTables

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 634 · prototype

```
void FD3D12CommandContext::CommitGraphicsResourceTables()
```

[Разбор связанной реализации](symbols-1267.md#sym-1266937)

<a id="sym-1266656"></a>

## FD3D12CommandContext::CommitComputeResourceTables

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 635 · prototype

```
void FD3D12CommandContext::CommitComputeResourceTables()
```

[Разбор связанной реализации](symbols-1267.md#sym-1266938)

<a id="sym-1266657"></a>

## FD3D12CommandContext::ResolveTextureUsingShader

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 638 · prototype

```
void FD3D12CommandContext::ResolveTextureUsingShader(FD3D12Texture * SourceTexture,FD3D12Texture * DestTexture,FD3D12RenderTargetView * DestSurfaceRTV,FD3D12DepthStencilView * DestSurfaceDSV,const D3D12_RESOURCE_DESC & ResolveTargetDesc,const FResolveRect & SourceRect,const FResolveRect & DestRect,typename TPixelShader::FParameter PixelShaderParameter)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268541)

<a id="sym-1266658"></a>

## FD3D12CommandContext::SetDepthBounds

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 649 · prototype

```
void FD3D12CommandContext::SetDepthBounds(float MinDepth,float MaxDepth)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266954)

<a id="sym-1266659"></a>

## FD3D12CommandContext::SetShadingRate

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 650 · prototype

```
void FD3D12CommandContext::SetShadingRate(EVRSShadingRate ShadingRate,FD3D12Resource * ShadingRateImage,const TStaticArray<EVRSRateCombiner,ED3D12VRSCombinerStages::Num> & Combiners)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266956)

<a id="sym-1266660"></a>

## FD3D12CommandContext::SetAsyncComputeBudgetInternal

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 652 · function

```
void FD3D12CommandContext::SetAsyncComputeBudgetInternal(EAsyncComputeBudget Budget)
```

AST · строки 652–652

```
652 Пустое тело функции.
```

<a id="sym-1266661"></a>

## FD3D12CommandContext::RHIBeginTransitions

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 654 · prototype

```
void FD3D12CommandContext::RHIBeginTransitions(TArrayView<const FRHITransition * > Transitions)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266899)

<a id="sym-1266662"></a>

## FD3D12CommandContext::RHIEndTransitions

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 655 · prototype

```
void FD3D12CommandContext::RHIEndTransitions(TArrayView<const FRHITransition * > Transitions)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266900)

<a id="sym-1266663"></a>

## FD3D12CommandContext::RHISetComputePipelineState

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 658 · prototype

```
void FD3D12CommandContext::RHISetComputePipelineState(FRHIComputePipelineState * ComputePipelineState)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266910)

Комментарий исходника

```
IRHIComputeContext interface
```

<a id="sym-1266664"></a>

## FD3D12CommandContext::RHIDispatchComputeShader

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 659 · prototype

```
void FD3D12CommandContext::RHIDispatchComputeShader(uint32 ThreadGroupCountX,uint32 ThreadGroupCountY,uint32 ThreadGroupCountZ)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266897)

<a id="sym-1266665"></a>

## FD3D12CommandContext::RHIDispatchIndirectComputeShader

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 660 · prototype

```
void FD3D12CommandContext::RHIDispatchIndirectComputeShader(FRHIBuffer * ArgumentBuffer,uint32 ArgumentOffset)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266898)

<a id="sym-1266666"></a>

## FD3D12CommandContext::RHISetStaticUniformBuffers

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 661 · prototype

```
void FD3D12CommandContext::RHISetStaticUniformBuffers(const FUniformBufferStaticBindings & InUniformBuffers)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266901)

<a id="sym-1266667"></a>

## FD3D12CommandContext::RHISetStaticUniformBuffer

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 662 · prototype

```
void FD3D12CommandContext::RHISetStaticUniformBuffer(FUniformBufferStaticSlot Slot,FRHIUniformBuffer * Buffer)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266902)

<a id="sym-1266668"></a>

## FD3D12CommandContext::RHISetShaderParameters

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 663 · prototype

```
void FD3D12CommandContext::RHISetShaderParameters(FRHIComputeShader * Shader,TConstArrayView<uint8> InParametersData,TConstArrayView<FRHIShaderParameter> InParameters,TConstArrayView<FRHIShaderParameterResource> InResourceParameters,TConstArrayView<FRHIShaderParameterResource> InBindlessParameters)
```

Реализация для этой записи пока не установлена.

<a id="sym-1266669"></a>

## FD3D12CommandContext::RHISetShaderUnbinds

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 664 · prototype

```
void FD3D12CommandContext::RHISetShaderUnbinds(FRHIComputeShader * Shader,TConstArrayView<FRHIShaderParameterUnbind> InUnbinds)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266927)

<a id="sym-1266670"></a>

## FD3D12CommandContext::RHISetShaderUnbinds

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 665 · prototype

```
void FD3D12CommandContext::RHISetShaderUnbinds(FRHIGraphicsShader * Shader,TConstArrayView<FRHIShaderParameterUnbind> InUnbinds)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266926)

<a id="sym-1266671"></a>

## FD3D12CommandContext::RHIBeginBreadcrumbGPU

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 667 · prototype

```
void FD3D12CommandContext::RHIBeginBreadcrumbGPU(FRHIBreadcrumbNode * Breadcrumb)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266511)

<a id="sym-1266672"></a>

## FD3D12CommandContext::RHIEndBreadcrumbGPU

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 668 · prototype

```
void FD3D12CommandContext::RHIEndBreadcrumbGPU(FRHIBreadcrumbNode * Breadcrumb)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266513)

<a id="sym-1266673"></a>

## FD3D12CommandContext::RHISetMultipleViewports

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 672 · prototype

```
void FD3D12CommandContext::RHISetMultipleViewports(uint32 Count,const FViewportBounds * Data)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268939)

Комментарий исходника

```
IRHICommandContext interface
```

<a id="sym-1266674"></a>

## FD3D12CommandContext::RHIClearUAVFloat

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 673 · prototype

```
void FD3D12CommandContext::RHIClearUAVFloat(FRHIUnorderedAccessView * UnorderedAccessViewRHI,const FVector4f & Values)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269437)

<a id="sym-1266675"></a>

## FD3D12CommandContext::RHIClearUAVUint

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 674 · prototype

```
void FD3D12CommandContext::RHIClearUAVUint(FRHIUnorderedAccessView * UnorderedAccessViewRHI,const FUintVector4 & Values)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269438)

<a id="sym-1266676"></a>

## FD3D12CommandContext::RHICopyTexture

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 675 · prototype

```
void FD3D12CommandContext::RHICopyTexture(FRHITexture * SourceTexture,FRHITexture * DestTexture,const FRHICopyTextureInfo & CopyInfo)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269273)

<a id="sym-1266677"></a>

## FD3D12CommandContext::RHICopyBufferRegion

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 676 · prototype

```
void FD3D12CommandContext::RHICopyBufferRegion(FRHIBuffer * DestBuffer,uint64 DstOffset,FRHIBuffer * SourceBuffer,uint64 SrcOffset,uint64 NumBytes)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266505)

<a id="sym-1266678"></a>

## FD3D12CommandContext::RHICopyToStagingBuffer

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 677 · prototype

```
void FD3D12CommandContext::RHICopyToStagingBuffer(FRHIBuffer * SourceBuffer,FRHIStagingBuffer * DestinationStagingBuffer,uint32 Offset,uint32 NumBytes)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266903)

<a id="sym-1266679"></a>

## FD3D12CommandContext::RHIBeginRenderQuery

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 678 · prototype

```
void FD3D12CommandContext::RHIBeginRenderQuery(FRHIRenderQuery * RenderQuery)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267869)

<a id="sym-1266680"></a>

## FD3D12CommandContext::RHIEndRenderQuery

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 679 · prototype

```
void FD3D12CommandContext::RHIEndRenderQuery(FRHIRenderQuery * RenderQuery)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267872)

<a id="sym-1266681"></a>

## FD3D12CommandContext::RHISetStreamSource

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 680 · prototype

```
void FD3D12CommandContext::RHISetStreamSource(uint32 StreamIndex,FRHIBuffer * VertexBuffer,uint32 Offset)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266893)

<a id="sym-1266682"></a>

## FD3D12CommandContext::RHISetViewport

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 681 · prototype

```
void FD3D12CommandContext::RHISetViewport(float MinX,float MinY,float MinZ,float MaxX,float MaxY,float MaxZ)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266904)

<a id="sym-1266683"></a>

## FD3D12CommandContext::RHISetStereoViewport

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 682 · prototype

```
void FD3D12CommandContext::RHISetStereoViewport(float LeftMinX,float RightMinX,float LeftMinY,float RightMinY,float MinZ,float LeftMaxX,float RightMaxX,float LeftMaxY,float RightMaxY,float MaxZ)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266905)

<a id="sym-1266684"></a>

## FD3D12CommandContext::RHISetScissorRect

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 683 · prototype

```
void FD3D12CommandContext::RHISetScissorRect(bool bEnable,uint32 MinX,uint32 MinY,uint32 MaxX,uint32 MaxY)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266906)

<a id="sym-1266685"></a>

## FD3D12CommandContext::RHISetGraphicsPipelineState

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 684 · prototype

```
void FD3D12CommandContext::RHISetGraphicsPipelineState(FRHIGraphicsPipelineState * GraphicsPipelineState,uint32 StencilRef,bool bApplyAdditionalState)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266909)

<a id="sym-1266686"></a>

## FD3D12CommandContext::RHISetShaderParameters

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 685 · prototype

```
void FD3D12CommandContext::RHISetShaderParameters(FRHIGraphicsShader * Shader,TConstArrayView<uint8> InParametersData,TConstArrayView<FRHIShaderParameter> InParameters,TConstArrayView<FRHIShaderParameterResource> InResourceParameters,TConstArrayView<FRHIShaderParameterResource> InBindlessParameters)
```

Реализация для этой записи пока не установлена.

<a id="sym-1266687"></a>

## FD3D12CommandContext::RHISetStencilRef

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 686 · prototype

```
void FD3D12CommandContext::RHISetStencilRef(uint32 StencilRef)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266928)

<a id="sym-1266688"></a>

## FD3D12CommandContext::RHISetBlendFactor

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 687 · prototype

```
void FD3D12CommandContext::RHISetBlendFactor(const FLinearColor & BlendFactor)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266929)

<a id="sym-1266689"></a>

## FD3D12CommandContext::SetRenderTargets

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 689 · prototype

```
void FD3D12CommandContext::SetRenderTargets(uint32 NumSimultaneousRenderTargets,const FRHIRenderTargetView * NewRenderTargets,const FRHIDepthRenderTargetView * NewDepthStencilTarget)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266931)

<a id="sym-1266690"></a>

## FD3D12CommandContext::SetRenderTargetsAndClear

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 690 · prototype

```
void FD3D12CommandContext::SetRenderTargetsAndClear(const FRHISetRenderTargetsInfo & RenderTargetsInfo)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266933)

<a id="sym-1266691"></a>

## FD3D12CommandContext::RHISetShaderRootConstants

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 692 · prototype

```
void FD3D12CommandContext::RHISetShaderRootConstants(const FUint32Vector4 & Constants)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266939)

<a id="sym-1266692"></a>

## FD3D12CommandContext::RHIDispatchComputeShaderBundle

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 695 · prototype

```
void FD3D12CommandContext::RHIDispatchComputeShaderBundle(FRHIShaderBundle * ShaderBundle,FRHIBuffer * RecordArgBuffer,TConstArrayView<FRHIShaderParameterResource> SharedBindlessParameters,TConstArrayView<FRHIShaderBundleComputeDispatch> Dispatches,ERHIShaderBundleMethod Method)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266940)

<a id="sym-1266693"></a>

## FD3D12CommandContext::RHIDispatchGraphicsShaderBundle

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 702 · prototype

```
void FD3D12CommandContext::RHIDispatchGraphicsShaderBundle(FRHIShaderBundle * ShaderBundle,FRHIBuffer * RecordArgBuffer,const FRHIShaderBundleGraphicsState & BundleState,TConstArrayView<FRHIShaderParameterResource> SharedBindlessParameters,TConstArrayView<FRHIShaderBundleGraphicsDispatch> Dispatches,ERHIShaderBundleMethod Method)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266941)

<a id="sym-1266694"></a>

## FD3D12CommandContext::RHIDrawPrimitive

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 710 · prototype

```
void FD3D12CommandContext::RHIDrawPrimitive(uint32 BaseVertexIndex,uint32 NumPrimitives,uint32 NumInstances)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266944)

<a id="sym-1266695"></a>

## FD3D12CommandContext::RHIDrawPrimitiveIndirect

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 711 · prototype

```
void FD3D12CommandContext::RHIDrawPrimitiveIndirect(FRHIBuffer * ArgumentBuffer,uint32 ArgumentOffset)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266945)

<a id="sym-1266696"></a>

## FD3D12CommandContext::RHIDrawIndexedPrimitive

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 712 · prototype

```
void FD3D12CommandContext::RHIDrawIndexedPrimitive(FRHIBuffer * IndexBuffer,int32 BaseVertexIndex,uint32 FirstInstance,uint32 NumVertices,uint32 StartIndex,uint32 NumPrimitives,uint32 NumInstances)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266946)

<a id="sym-1266697"></a>

## FD3D12CommandContext::RHIDrawIndexedPrimitiveIndirect

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 713 · prototype

```
void FD3D12CommandContext::RHIDrawIndexedPrimitiveIndirect(FRHIBuffer * IndexBuffer,FRHIBuffer * ArgumentBuffer,uint32 ArgumentOffset)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266948)

<a id="sym-1266698"></a>

## FD3D12CommandContext::RHIMultiDrawIndexedPrimitiveIndirect

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 714 · prototype

```
void FD3D12CommandContext::RHIMultiDrawIndexedPrimitiveIndirect(FRHIBuffer * IndexBuffer,FRHIBuffer * ArgumentBuffer,uint32 ArgumentOffset,FRHIBuffer * CountBuffer,uint32 CountBufferOffset,uint32 MaxDrawArguments)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266947)

<a id="sym-1266699"></a>

## FD3D12CommandContext::RHIDispatchMeshShader

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 716 · prototype

```
void FD3D12CommandContext::RHIDispatchMeshShader(uint32 ThreadGroupCountX,uint32 ThreadGroupCountY,uint32 ThreadGroupCountZ)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266949)

<a id="sym-1266700"></a>

## FD3D12CommandContext::RHIDispatchIndirectMeshShader

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 717 · prototype

```
void FD3D12CommandContext::RHIDispatchIndirectMeshShader(FRHIBuffer * ArgumentBuffer,uint32 ArgumentOffset)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266950)

<a id="sym-1266701"></a>

## FD3D12CommandContext::RHISetDepthBounds

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 719 · prototype

```
void FD3D12CommandContext::RHISetDepthBounds(float MinDepth,float MaxDepth)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266953)

<a id="sym-1266702"></a>

## FD3D12CommandContext::RHISetShadingRate

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 720 · prototype

```
void FD3D12CommandContext::RHISetShadingRate(EVRSShadingRate ShadingRate,EVRSRateCombiner Combiner)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266955)

<a id="sym-1266703"></a>

## FD3D12CommandContext::RHIClearMRTImpl

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 722 · prototype

```
void FD3D12CommandContext::RHIClearMRTImpl(bool * bClearColorArray,int32 NumClearColors,const FLinearColor * ColorArray,bool bClearDepth,float Depth,bool bClearStencil,uint32 Stencil)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266951)

<a id="sym-1266704"></a>

## FD3D12CommandContext::RHIBeginRenderPass

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 724 · function

```
void FD3D12CommandContext::RHIBeginRenderPass(const FRHIRenderPassInfo & InInfo,const TCHAR * InName)
```

AST · строки 724–731

```
726 Объявляет — FRHISetRenderTargetsInfo RTInfo;
727 Вызывает InInfo.ConvertToRenderTargetsInfo(RTInfo)
728 Вызывает SetRenderTargetsAndClear(RTInfo)
730 Записывает в RenderPassInfo значение InInfo
```

<a id="sym-1266705"></a>

## FD3D12CommandContext::RHIEndRenderPass

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 733 · function

```
void FD3D12CommandContext::RHIEndRenderPass()
```

AST · строки 733–745

```
735 Вызывает UE::RHICore::ResolveRenderPassTargets(RenderPassInfo, [this](UE::RHICore::FResolveTextureInfo Info) { ResolveTexture(Info); })
744 Вызывает StateCache.ClearVertexBuffers()
```

<a id="sym-1266706"></a>

## FD3D12CommandContext::RHIEndRenderPass::__anon1531036a0802

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 736 · function

```
FD3D12CommandContext::RHIEndRenderPass::__anon1531036a0802(UE::RHICore::FResolveTextureInfo Info)
```

Лямбда AST · строки 736–738

```
735 Захват лямбды — [this]
737 Вызывает ResolveTexture(Info)
```

<a id="sym-1266707"></a>

## FD3D12CommandContext::ResolveTexture

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 747 · prototype

```
void FD3D12CommandContext::ResolveTexture(UE::RHICore::FResolveTextureInfo Info)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268545)

<a id="sym-1266708"></a>

## FD3D12CommandContext::RHIBindAccelerationStructureMemory

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 750 · prototype

```
void FD3D12CommandContext::RHIBindAccelerationStructureMemory(FRHIRayTracingScene * Scene,FRHIBuffer * Buffer,uint32 BufferOffset)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268433)

<a id="sym-1266709"></a>

## FD3D12CommandContext::BuildAccelerationStructuresInternal

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 751 · prototype

```
void FD3D12CommandContext::BuildAccelerationStructuresInternal(TConstArrayView<D3D12_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_DESC> BuildDesc)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268428)

<a id="sym-1266710"></a>

## FD3D12CommandContext::BuildAccelerationStructuresInternalEx

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 753 · prototype

```
void FD3D12CommandContext::BuildAccelerationStructuresInternalEx(const TArrayView<NVAPI_D3D12_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_DESC_EX> ParamsArray)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268429)

<a id="sym-1266711"></a>

## FD3D12CommandContext::UnregisterAccelerationStructuresInternalMGPU

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 757 · prototype

```
void FD3D12CommandContext::UnregisterAccelerationStructuresInternalMGPU(TConstArrayView<FRayTracingGeometryBuildParams> Params,FRHIGPUMask GPUMask)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268430)

Комментарий исходника

```
Should be called before RHIBuildAccelerationStructures when multiple GPU support is present (for example, from FD3D12CommandContextRedirector::RHIBuildAccelerationStructures)
```

<a id="sym-1266712"></a>

## FD3D12CommandContext::RHIExecuteMultiIndirectClusterOperation

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 759 · prototype

```
void FD3D12CommandContext::RHIExecuteMultiIndirectClusterOperation(const FRayTracingClusterOperationParams & Params)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268489)

<a id="sym-1266713"></a>

## FD3D12CommandContext::RHIBuildAccelerationStructures

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 760 · prototype

```
void FD3D12CommandContext::RHIBuildAccelerationStructures(TConstArrayView<FRayTracingGeometryBuildParams> Params,const FRHIBufferRange & ScratchBufferRange)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268431)

<a id="sym-1266714"></a>

## FD3D12CommandContext::RHIBuildAccelerationStructures

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 761 · prototype

```
void FD3D12CommandContext::RHIBuildAccelerationStructures(TConstArrayView<FRayTracingSceneBuildParams> Params)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268432)

<a id="sym-1266715"></a>

## FD3D12CommandContext::RHICommitShaderBindingTable

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 762 · prototype

```
void FD3D12CommandContext::RHICommitShaderBindingTable(FRHIShaderBindingTable * SBT,FRHIBuffer * InlineBindingDataBuffer)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268434)

<a id="sym-1266716"></a>

## FD3D12CommandContext::RHIRayTraceDispatch

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 764 · prototype

```
void FD3D12CommandContext::RHIRayTraceDispatch(FRHIRayTracingPipelineState * RayTracingPipelineState,FRHIRayTracingShader * RayGenShader,FRHIShaderBindingTable * InSBT,const FRayTracingShaderBindings & GlobalResourceBindings,uint32 Width,uint32 Height)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268472)

<a id="sym-1266717"></a>

## FD3D12CommandContext::RHIRayTraceDispatchIndirect

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 767 · prototype

```
void FD3D12CommandContext::RHIRayTraceDispatchIndirect(FRHIRayTracingPipelineState * RayTracingPipelineState,FRHIRayTracingShader * RayGenShader,FRHIShaderBindingTable * InSBT,const FRayTracingShaderBindings & GlobalResourceBindings,FRHIBuffer * ArgumentBuffer,uint32 ArgumentOffset)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268473)

<a id="sym-1266718"></a>

## FD3D12CommandContext::RHISetBindingsOnShaderBindingTable

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 771 · prototype

```
void FD3D12CommandContext::RHISetBindingsOnShaderBindingTable(FRHIShaderBindingTable * InSBT,FRHIRayTracingPipelineState * Pipeline,uint32 NumBindings,const FRayTracingLocalShaderBindings * Bindings,ERayTracingBindingType BindingType)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268477)

<a id="sym-1266719"></a>

## FD3D12CommandContext::ResourceCast

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 777 · function

```
TReturnType * FD3D12CommandContext::ResourceCast(TRHIType * Resource)
```

Границы Ctags · строки 777–780

```
779 Возвращает static_cast<TReturnType*>(Resource)
```

<a id="sym-1266720"></a>

## FD3D12CommandContext::ResourceCast

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 783 · function

```
TReturnType * FD3D12CommandContext::ResourceCast(TRHIType * Resource,uint32 GPUIndex)
```

Границы Ctags · строки 783–787

```
785 Объявляет — TReturnType* Object = ResourceCast<TRHIType, TReturnType>(Resource);
786 Возвращает Object ? static_cast<TReturnType*>(Object->GetLinkedObject(GPUIndex)) : nullptr
```

<a id="sym-1266721"></a>

## FD3D12CommandContext::RetrieveObject

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 790 · function

```
ObjectType * FD3D12CommandContext::RetrieveObject(RHIType * RHIObject,uint32 GPUIndex)
```

AST · строки 790–793

```
792 Возвращает ResourceCast<RHIType, ObjectType>(RHIObject, GPUIndex)
```

<a id="sym-1266722"></a>

## FD3D12CommandContext::RetrieveObject

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 796 · function

```
ObjectType * FD3D12CommandContext::RetrieveObject(RHIType * RHIObject)
```

AST · строки 796–799

```
798 Возвращает RetrieveObject<ObjectType, RHIType>(RHIObject, GetGPUIndex())
```

<a id="sym-1266723"></a>

## FD3D12CommandContext::RetrieveTexture

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 801 · function

```
FD3D12Texture * FD3D12CommandContext::RetrieveTexture(FRHITexture * Texture,uint32 GPUIndex)
```

AST · строки 801–805

```
803 Объявляет — FD3D12Texture* RHITexture = GetD3D12TextureFromRHITexture(Texture);
804 Возвращает RHITexture ? RHITexture->GetLinkedObject(GPUIndex) : nullptr
```

<a id="sym-1266724"></a>

## FD3D12CommandContext::RetrieveTexture

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 807 · function

```
FD3D12Texture * FD3D12CommandContext::RetrieveTexture(FRHITexture * Texture)
```

Границы Ctags · строки 807–810

```
809 Возвращает RetrieveTexture(Texture, GetGPUIndex())
```

<a id="sym-1266725"></a>

## FD3D12CommandContext::RetrieveTexture

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 812 · function

```
const FD3D12Texture * FD3D12CommandContext::RetrieveTexture(const FRHITexture * Texture)
```

Границы Ctags · строки 812–815

```
814 Возвращает RetrieveTexture(const_cast<FRHITexture*>(Texture), GetGPUIndex())
```

<a id="sym-1266726"></a>

## FD3D12CommandContext::GetFrameFenceCounter

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 817 · prototype

```
uint32 FD3D12CommandContext::GetFrameFenceCounter() const
```

[Разбор связанной реализации](symbols-1267.md#sym-1266528)

<a id="sym-1266727"></a>

## FD3D12CommandContext::GetGPUIndex

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 819 · function

```
uint32 FD3D12CommandContext::GetGPUIndex() const
```

Возвращает результат GPUMask.ToIndex без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 819–819

```
819 Возвращает GPUMask.ToIndex()
```

<a id="sym-1266728"></a>

## FD3D12CommandContext::RHISetGPUMask

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 821 · function

```
void FD3D12CommandContext::RHISetGPUMask(FRHIGPUMask InGPUMask)
```

Передаёт управление ensure с аргументами InGPUMask == GPUMask. Сам вызов записан как отдельная инструкция.

AST · строки 821–826

```
825 Вызывает ensure(InGPUMask == GPUMask)
```

<a id="sym-1266729"></a>

## FD3D12CommandContext::GetStaticUniformBuffers

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 828 · function

```
const TArray<FRHIUniformBuffer * > & FD3D12CommandContext::GetStaticUniformBuffers() const
```

Границы Ctags · строки 828–831

```
830 Возвращает StaticUniformBuffers
```

<a id="sym-1266730"></a>

## FD3D12CommandContext::FlushPendingDescriptorUpdates

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 833 · prototype

```
void FD3D12CommandContext::FlushPendingDescriptorUpdates()
```

[Разбор связанной реализации](symbols-1267.md#sym-1266890)

<a id="sym-1266731"></a>

## FD3D12CommandContext::SetExplicitDescriptorCache

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 835 · prototype

```
void FD3D12CommandContext::SetExplicitDescriptorCache(FD3D12ExplicitDescriptorCache & ExplicitDescriptorCache)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266891)

<a id="sym-1266732"></a>

## FD3D12CommandContext::UnsetExplicitDescriptorCache

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 836 · prototype

```
void FD3D12CommandContext::UnsetExplicitDescriptorCache()
```

[Разбор связанной реализации](symbols-1267.md#sym-1266892)

<a id="sym-1266733"></a>

## FD3D12CommandContext::Finalize

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 838 · prototype

```
void FD3D12CommandContext::Finalize(TArray<FD3D12Payload * > & OutPayloads)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266529)

<a id="sym-1266734"></a>

## FD3D12CommandContext::GetBindlessResourcesHeap

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 841 · prototype

```
FD3D12DescriptorHeap * FD3D12CommandContext::GetBindlessResourcesHeap()
```

[Разбор связанной реализации](symbols-1267.md#sym-1266530)

<a id="sym-1266735"></a>

## FD3D12CommandContext::GetBindlessState

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 842 · function

```
FD3D12ContextBindlessState & FD3D12CommandContext::GetBindlessState()
```

Границы Ctags · строки 842–842

```
842 Возвращает BindlessState
```

<a id="sym-1266736"></a>

## FD3D12CommandContext::GetShaderBindingLayout

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 845 · function

```
const FRHIShaderBindingLayout & FD3D12CommandContext::GetShaderBindingLayout() const
```

Границы Ctags · строки 845–849

```
847 Объявляет — static const FRHIShaderBindingLayout Default;
848 Возвращает ShaderBindinglayout ? *ShaderBindinglayout : Default
```

<a id="sym-1266737"></a>

## FD3D12CommandContext::CopyBufferRegionChecked

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 851 · prototype

```
FORCENOINLINE void FD3D12CommandContext::CopyBufferRegionChecked(ID3D12Resource * DestResource,const FName & DestName,uint64 DestOffset,ID3D12Resource * SourceResource,const FName & SourceName,uint64 SourceOffset,uint32 ByteCount)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 987](symbols-1267.md#sym-1266505) · [строка 275](symbols-1267.md#sym-1266903)

<a id="sym-1266738"></a>

## FD3D12CommandContext::CopyTextureRegionChecked

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 857 · prototype

```
FORCENOINLINE void FD3D12CommandContext::CopyTextureRegionChecked(const D3D12_TEXTURE_COPY_LOCATION * DestCopyLocation,int DestX,int DestY,int DestZ,EPixelFormat DestPixelFormat,const D3D12_TEXTURE_COPY_LOCATION * SourceCopyLocation,const D3D12_BOX * SourceBox,EPixelFormat SourcePixelFormat,const FName & DestName,const FName & SourceName)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269229)

<a id="sym-1266739"></a>

## FD3D12CommandContext::GetSingleDeviceContext

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 865 · function

```
FD3D12CommandContext * FD3D12CommandContext::GetSingleDeviceContext(uint32 InGPUIndex)
```

AST · строки 865–868

```
867 Возвращает InGPUIndex == GetGPUIndex() ? this : nullptr
```

<a id="sym-1266740"></a>

## FD3D12CommandContext::SetupDispatch

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 871 · prototype

```
void FD3D12CommandContext::SetupDispatch(uint32 ThreadGroupCountX,uint32 ThreadGroupCountY,uint32 ThreadGroupCountZ)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266894)

<a id="sym-1266741"></a>

## FD3D12CommandContext::SetupDraw

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 872 · prototype

```
void FD3D12CommandContext::SetupDraw(FRHIBuffer * IndexBufferRHI,uint32 NumPrimitives=0,uint32 NumVertices=0)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266942)

<a id="sym-1266742"></a>

## FD3D12CommandContext::SetupDispatchDraw

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 873 · prototype

```
void FD3D12CommandContext::SetupDispatchDraw(uint32 ThreadGroupCountX,uint32 ThreadGroupCountY,uint32 ThreadGroupCountZ)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266943)

<a id="sym-1266743"></a>

## FD3D12CommandContext::SetupIndirectArgument

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 874 · prototype

```
FD3D12ResourceLocation & FD3D12CommandContext::SetupIndirectArgument(FRHIBuffer * ArgumentBufferRHI,D3D12_RESOURCE_STATES ExtraStates=static_cast<D3D12_RESOURCE_STATES> (0))
```

[Разбор связанной реализации](symbols-1267.md#sym-1266895)

<a id="sym-1266744"></a>

## FD3D12CommandContext::PostGpuEvent

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 875 · prototype

```
void FD3D12CommandContext::PostGpuEvent()
```

[Разбор связанной реализации](symbols-1267.md#sym-1266896)

<a id="sym-1266745"></a>

## FD3D12CommandContext::ClearUAV

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 877 · prototype

```
void FD3D12CommandContext::ClearUAV(TRHICommandList_RecursiveHazardous<FD3D12CommandContext> & RHICmdList,FD3D12UnorderedAccessView_RHI * UAV,const void * ClearValues,bool bFloat)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269435)

<a id="sym-1266746"></a>

## FD3D12CommandContext::DispatchWorkGraphShaderBundle

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 879 · prototype

```
void FD3D12CommandContext::DispatchWorkGraphShaderBundle(FRHIShaderBundle * ShaderBundle,FRHIBuffer * RecordArgBuffer,TConstArrayView<FRHIShaderParameterResource> SharedBindlessParameters,TConstArrayView<FRHIShaderBundleComputeDispatch> Dispatches)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269913)

<a id="sym-1266747"></a>

## FD3D12CommandContext::DispatchWorkGraphShaderBundle

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 880 · prototype

```
void FD3D12CommandContext::DispatchWorkGraphShaderBundle(FRHIShaderBundle * ShaderBundle,FRHIBuffer * RecordArgBuffer,const FRHIShaderBundleGraphicsState & BundleState,TConstArrayView<FRHIShaderParameterResource> SharedBindlessParameters,TConstArrayView<FRHIShaderBundleGraphicsDispatch> Dispatches)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269915)

<a id="sym-1266748"></a>

## FD3D12CommandContextRedirector::FD3D12CommandContextRedirector

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 899 · prototype

```
FD3D12CommandContextRedirector::FD3D12CommandContextRedirector(class FD3D12Adapter * InParent,ED3D12QueueType QueueType,bool InIsDefaultContext)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266550)

<a id="sym-1266749"></a>

## FD3D12CommandContextRedirector::AsRedirector

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 901 · function

```
FD3D12CommandContextRedirector * FD3D12CommandContextRedirector::AsRedirector()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 901–901

```
901 Возвращает this
```

<a id="sym-1266750"></a>

## FD3D12CommandContextRedirector::RHISetComputePipelineState

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 906 · function

```
void FD3D12CommandContextRedirector::RHISetComputePipelineState(FRHIComputePipelineState * ComputePipelineState)
```

AST · строки 906–909

```
908 Вызывает ContextRedirect(RHISetComputePipelineState(ComputePipelineState))
```

<a id="sym-1266751"></a>

## FD3D12CommandContextRedirector::RHIDispatchComputeShader

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 910 · function

```
void FD3D12CommandContextRedirector::RHIDispatchComputeShader(uint32 ThreadGroupCountX,uint32 ThreadGroupCountY,uint32 ThreadGroupCountZ)
```

AST · строки 910–913

```
912 Вызывает ContextRedirect(RHIDispatchComputeShader(ThreadGroupCountX, ThreadGroupCountY, ThreadGroupCountZ))
```

<a id="sym-1266752"></a>

## FD3D12CommandContextRedirector::RHIDispatchIndirectComputeShader

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 914 · function

```
void FD3D12CommandContextRedirector::RHIDispatchIndirectComputeShader(FRHIBuffer * ArgumentBuffer,uint32 ArgumentOffset)
```

AST · строки 914–917

```
916 Вызывает ContextRedirect(RHIDispatchIndirectComputeShader(ArgumentBuffer, ArgumentOffset))
```

<a id="sym-1266753"></a>

## FD3D12CommandContextRedirector::RHIBeginTransitions

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 919 · function

```
void FD3D12CommandContextRedirector::RHIBeginTransitions(TArrayView<const FRHITransition * > Transitions)
```

AST · строки 919–922

```
921 Вызывает ContextRedirect(RHIBeginTransitions(Transitions))
```

<a id="sym-1266754"></a>

## FD3D12CommandContextRedirector::RHIEndTransitions

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 923 · function

```
void FD3D12CommandContextRedirector::RHIEndTransitions(TArrayView<const FRHITransition * > Transitions)
```

AST · строки 923–926

```
925 Вызывает ContextRedirect(RHIEndTransitions(Transitions))
```

<a id="sym-1266755"></a>

## FD3D12CommandContextRedirector::RHITransferResources

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 929 · prototype

```
void FD3D12CommandContextRedirector::RHITransferResources(TConstArrayView<FTransferResourceParams> Params)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266551)

<a id="sym-1266756"></a>

## FD3D12CommandContextRedirector::RHITransferResourceSignal

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 930 · prototype

```
void FD3D12CommandContextRedirector::RHITransferResourceSignal(TConstArrayView<FTransferResourceFenceData * > FenceDatas,FRHIGPUMask SrcGPUMask)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266553)

<a id="sym-1266757"></a>

## FD3D12CommandContextRedirector::RHITransferResourceWait

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 931 · prototype

```
void FD3D12CommandContextRedirector::RHITransferResourceWait(TConstArrayView<FTransferResourceFenceData * > FenceDatas)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266554)

<a id="sym-1266758"></a>

## FD3D12CommandContextRedirector::RHICrossGPUTransfer

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 934 · prototype

```
void FD3D12CommandContextRedirector::RHICrossGPUTransfer(TConstArrayView<FTransferResourceParams> Params,TConstArrayView<FCrossGPUTransferFence * > PreTransfer,TConstArrayView<FCrossGPUTransferFence * > PostTransfer)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266555)

Комментарий исходника

```
New and improved cross GPU transfer API
```

<a id="sym-1266759"></a>

## FD3D12CommandContextRedirector::RHICrossGPUTransferSignal

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 935 · prototype

```
void FD3D12CommandContextRedirector::RHICrossGPUTransferSignal(TConstArrayView<FTransferResourceParams> Params,TConstArrayView<FCrossGPUTransferFence * > PreTransfer)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266556)

<a id="sym-1266760"></a>

## FD3D12CommandContextRedirector::RHICrossGPUTransferWait

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 936 · prototype

```
void FD3D12CommandContextRedirector::RHICrossGPUTransferWait(TConstArrayView<FCrossGPUTransferFence * > PostTransfer)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266557)

<a id="sym-1266761"></a>

## FD3D12CommandContextRedirector::RHICopyToStagingBuffer

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 939 · function

```
void FD3D12CommandContextRedirector::RHICopyToStagingBuffer(FRHIBuffer * SourceBuffer,FRHIStagingBuffer * DestinationStagingBuffer,uint32 Offset,uint32 NumBytes)
```

AST · строки 939–942

```
941 Вызывает ContextRedirect(RHICopyToStagingBuffer(SourceBuffer, DestinationStagingBuffer, Offset, NumBytes))
```

<a id="sym-1266762"></a>

## FD3D12CommandContextRedirector::RHISetShaderParameters

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 943 · function

```
void FD3D12CommandContextRedirector::RHISetShaderParameters(FRHIComputeShader * Shader,TConstArrayView<uint8> InParametersData,TConstArrayView<FRHIShaderParameter> InParameters,TConstArrayView<FRHIShaderParameterResource> InResourceParameters,TConstArrayView<FRHIShaderParameterResource> InBindlessParameters)
```

AST · строки 943–946

```
945 Вызывает ContextRedirect(RHISetShaderParameters(Shader, InParametersData, InParameters, InResourceParameters, InBindlessParameters))
```

<a id="sym-1266763"></a>

## FD3D12CommandContextRedirector::RHISetShaderUnbinds

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 947 · function

```
void FD3D12CommandContextRedirector::RHISetShaderUnbinds(FRHIComputeShader * Shader,TConstArrayView<FRHIShaderParameterUnbind> InUnbinds)
```

AST · строки 947–950

```
949 Вызывает ContextRedirect(RHISetShaderUnbinds(Shader, InUnbinds))
```

<a id="sym-1266764"></a>

## FD3D12CommandContextRedirector::RHIBeginBreadcrumbGPU

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 953 · function

```
void FD3D12CommandContextRedirector::RHIBeginBreadcrumbGPU(FRHIBreadcrumbNode * Breadcrumb)
```

AST · строки 953–960

```
956 Перебор — for (uint32 GPUIndex : PhysicalGPUMask)
958   Вызывает PhysicalContexts[GPUIndex]->RHIBeginBreadcrumbGPU(Breadcrumb)
```

<a id="sym-1266765"></a>

## FD3D12CommandContextRedirector::RHIEndBreadcrumbGPU

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 961 · function

```
void FD3D12CommandContextRedirector::RHIEndBreadcrumbGPU(FRHIBreadcrumbNode * Breadcrumb)
```

AST · строки 961–968

```
964 Перебор — for (uint32 GPUIndex : PhysicalGPUMask)
966   Вызывает PhysicalContexts[GPUIndex]->RHIEndBreadcrumbGPU(Breadcrumb)
```

<a id="sym-1266766"></a>

## FD3D12CommandContextRedirector::RHISetMultipleViewports

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 972 · function

```
void FD3D12CommandContextRedirector::RHISetMultipleViewports(uint32 Count,const FViewportBounds * Data)
```

AST · строки 972–975

```
974 Вызывает ContextRedirect(RHISetMultipleViewports(Count, Data))
```

<a id="sym-1266767"></a>

## FD3D12CommandContextRedirector::RHIClearUAVFloat

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 976 · function

```
void FD3D12CommandContextRedirector::RHIClearUAVFloat(FRHIUnorderedAccessView * UnorderedAccessViewRHI,const FVector4f & Values)
```

AST · строки 976–979

```
978 Вызывает ContextRedirect(RHIClearUAVFloat(UnorderedAccessViewRHI, Values))
```

<a id="sym-1266768"></a>

## FD3D12CommandContextRedirector::RHIClearUAVUint

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 980 · function

```
void FD3D12CommandContextRedirector::RHIClearUAVUint(FRHIUnorderedAccessView * UnorderedAccessViewRHI,const FUintVector4 & Values)
```

AST · строки 980–983

```
982 Вызывает ContextRedirect(RHIClearUAVUint(UnorderedAccessViewRHI, Values))
```

<a id="sym-1266769"></a>

## FD3D12CommandContextRedirector::RHICopyTexture

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 984 · function

```
void FD3D12CommandContextRedirector::RHICopyTexture(FRHITexture * SourceTextureRHI,FRHITexture * DestTextureRHI,const FRHICopyTextureInfo & CopyInfo)
```

AST · строки 984–987

```
986 Вызывает ContextRedirect(RHICopyTexture(SourceTextureRHI, DestTextureRHI, CopyInfo))
```

<a id="sym-1266770"></a>

## FD3D12CommandContextRedirector::RHICopyBufferRegion

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 988 · function

```
void FD3D12CommandContextRedirector::RHICopyBufferRegion(FRHIBuffer * DestBuffer,uint64 DstOffset,FRHIBuffer * SourceBuffer,uint64 SrcOffset,uint64 NumBytes)
```

AST · строки 988–991

```
990 Вызывает ContextRedirect(RHICopyBufferRegion(DestBuffer, DstOffset, SourceBuffer, SrcOffset, NumBytes))
```

<a id="sym-1266771"></a>

## FD3D12CommandContextRedirector::RHIBeginRenderQuery

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 992 · function

```
void FD3D12CommandContextRedirector::RHIBeginRenderQuery(FRHIRenderQuery * RenderQuery)
```

AST · строки 992–995

```
994 Вызывает ContextRedirect(RHIBeginRenderQuery(RenderQuery))
```

<a id="sym-1266772"></a>

## FD3D12CommandContextRedirector::RHIEndRenderQuery

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 996 · function

```
void FD3D12CommandContextRedirector::RHIEndRenderQuery(FRHIRenderQuery * RenderQuery)
```

AST · строки 996–999

```
998 Вызывает ContextRedirect(RHIEndRenderQuery(RenderQuery))
```

<a id="sym-1266773"></a>

## FD3D12CommandContextRedirector::RHISetStreamSource

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 1000 · function

```
void FD3D12CommandContextRedirector::RHISetStreamSource(uint32 StreamIndex,FRHIBuffer * VertexBuffer,uint32 Offset)
```

AST · строки 1000–1003

```
1002 Вызывает ContextRedirect(RHISetStreamSource(StreamIndex, VertexBuffer, Offset))
```

<a id="sym-1266774"></a>

## FD3D12CommandContextRedirector::RHISetViewport

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 1004 · function

```
void FD3D12CommandContextRedirector::RHISetViewport(float MinX,float MinY,float MinZ,float MaxX,float MaxY,float MaxZ)
```

AST · строки 1004–1007

```
1006 Вызывает ContextRedirect(RHISetViewport(MinX, MinY, MinZ, MaxX, MaxY, MaxZ))
```

<a id="sym-1266775"></a>

## FD3D12CommandContextRedirector::RHISetStereoViewport

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 1008 · function

```
void FD3D12CommandContextRedirector::RHISetStereoViewport(float LeftMinX,float RightMinX,float LeftMinY,float RightMinY,float MinZ,float LeftMaxX,float RightMaxX,float LeftMaxY,float RightMaxY,float MaxZ)
```

AST · строки 1008–1011

```
1010 Вызывает ContextRedirect(RHISetStereoViewport(LeftMinX, RightMinX, LeftMinY, RightMinY, MinZ, LeftMaxX, RightMaxX, LeftMaxY, RightMaxY, MaxZ))
```

<a id="sym-1266776"></a>

## FD3D12CommandContextRedirector::RHISetScissorRect

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 1013 · function

```
void FD3D12CommandContextRedirector::RHISetScissorRect(bool bEnable,uint32 MinX,uint32 MinY,uint32 MaxX,uint32 MaxY)
```

AST · строки 1013–1016

```
1015 Вызывает ContextRedirect(RHISetScissorRect(bEnable, MinX, MinY, MaxX, MaxY))
```

<a id="sym-1266777"></a>

## FD3D12CommandContextRedirector::RHISetGraphicsPipelineState

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 1017 · function

```
void FD3D12CommandContextRedirector::RHISetGraphicsPipelineState(FRHIGraphicsPipelineState * GraphicsPipelineState,uint32 StencilRef,bool bApplyAdditionalState)
```

AST · строки 1017–1020

```
1019 Вызывает ContextRedirect(RHISetGraphicsPipelineState(GraphicsPipelineState, StencilRef, bApplyAdditionalState))
```

<a id="sym-1266778"></a>

## FD3D12CommandContextRedirector::RHISetStaticUniformBuffers

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 1021 · function

```
void FD3D12CommandContextRedirector::RHISetStaticUniformBuffers(const FUniformBufferStaticBindings & InUniformBuffers)
```

AST · строки 1021–1024

```
1023 Вызывает ContextRedirect(RHISetStaticUniformBuffers(InUniformBuffers))
```

<a id="sym-1266779"></a>

## FD3D12CommandContextRedirector::RHISetStaticUniformBuffer

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 1025 · function

```
void FD3D12CommandContextRedirector::RHISetStaticUniformBuffer(FUniformBufferStaticSlot Slot,FRHIUniformBuffer * Buffer)
```

AST · строки 1025–1028

```
1027 Вызывает ContextRedirect(RHISetStaticUniformBuffer(Slot, Buffer))
```

<a id="sym-1266780"></a>

## FD3D12CommandContextRedirector::RHISetShaderParameters

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 1029 · function

```
void FD3D12CommandContextRedirector::RHISetShaderParameters(FRHIGraphicsShader * Shader,TConstArrayView<uint8> InParametersData,TConstArrayView<FRHIShaderParameter> InParameters,TConstArrayView<FRHIShaderParameterResource> InResourceParameters,TConstArrayView<FRHIShaderParameterResource> InBindlessParameters)
```

AST · строки 1029–1032

```
1031 Вызывает ContextRedirect(RHISetShaderParameters(Shader, InParametersData, InParameters, InResourceParameters, InBindlessParameters))
```

<a id="sym-1266781"></a>

## FD3D12CommandContextRedirector::RHISetShaderUnbinds

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 1033 · function

```
void FD3D12CommandContextRedirector::RHISetShaderUnbinds(FRHIGraphicsShader * Shader,TConstArrayView<FRHIShaderParameterUnbind> InUnbinds)
```

AST · строки 1033–1036

```
1035 Вызывает ContextRedirect(RHISetShaderUnbinds(Shader, InUnbinds))
```

<a id="sym-1266782"></a>

## FD3D12CommandContextRedirector::RHISetStencilRef

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 1037 · function

```
void FD3D12CommandContextRedirector::RHISetStencilRef(uint32 StencilRef)
```

AST · строки 1037–1040

```
1039 Вызывает ContextRedirect(RHISetStencilRef(StencilRef))
```

<a id="sym-1266783"></a>

## FD3D12CommandContextRedirector::RHISetBlendFactor

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 1041 · function

```
void FD3D12CommandContextRedirector::RHISetBlendFactor(const FLinearColor & BlendFactor)
```

AST · строки 1041–1044

```
1043 Вызывает ContextRedirect(RHISetBlendFactor(BlendFactor))
```

<a id="sym-1266784"></a>

## FD3D12CommandContextRedirector::RHISetShaderRootConstants

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 1045 · function

```
void FD3D12CommandContextRedirector::RHISetShaderRootConstants(const FUint32Vector4 & Constants)
```

AST · строки 1045–1048

```
1047 Вызывает ContextRedirect(RHISetShaderRootConstants(Constants))
```

<a id="sym-1266785"></a>

## FD3D12CommandContextRedirector::RHIDrawPrimitive

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 1049 · function

```
void FD3D12CommandContextRedirector::RHIDrawPrimitive(uint32 BaseVertexIndex,uint32 NumPrimitives,uint32 NumInstances)
```

AST · строки 1049–1052

```
1051 Вызывает ContextRedirect(RHIDrawPrimitive(BaseVertexIndex, NumPrimitives, NumInstances))
```

<a id="sym-1266786"></a>

## FD3D12CommandContextRedirector::RHIDrawPrimitiveIndirect

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 1053 · function

```
void FD3D12CommandContextRedirector::RHIDrawPrimitiveIndirect(FRHIBuffer * ArgumentBuffer,uint32 ArgumentOffset)
```

AST · строки 1053–1056

```
1055 Вызывает ContextRedirect(RHIDrawPrimitiveIndirect(ArgumentBuffer, ArgumentOffset))
```

<a id="sym-1266787"></a>

## FD3D12CommandContextRedirector::RHIDrawIndexedPrimitive

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 1057 · function

```
void FD3D12CommandContextRedirector::RHIDrawIndexedPrimitive(FRHIBuffer * IndexBuffer,int32 BaseVertexIndex,uint32 FirstInstance,uint32 NumVertices,uint32 StartIndex,uint32 NumPrimitives,uint32 NumInstances)
```

AST · строки 1057–1060

```
1059 Вызывает ContextRedirect(RHIDrawIndexedPrimitive(IndexBuffer, BaseVertexIndex, FirstInstance, NumVertices, StartIndex, NumPrimitives, NumInstances))
```

<a id="sym-1266788"></a>

## FD3D12CommandContextRedirector::RHIDrawIndexedPrimitiveIndirect

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 1061 · function

```
void FD3D12CommandContextRedirector::RHIDrawIndexedPrimitiveIndirect(FRHIBuffer * IndexBuffer,FRHIBuffer * ArgumentBuffer,uint32 ArgumentOffset)
```

AST · строки 1061–1064

```
1063 Вызывает ContextRedirect(RHIDrawIndexedPrimitiveIndirect(IndexBuffer, ArgumentBuffer, ArgumentOffset))
```

<a id="sym-1266789"></a>

## FD3D12CommandContextRedirector::RHIMultiDrawIndexedPrimitiveIndirect

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 1065 · function

```
void FD3D12CommandContextRedirector::RHIMultiDrawIndexedPrimitiveIndirect(FRHIBuffer * IndexBuffer,FRHIBuffer * ArgumentBuffer,uint32 ArgumentOffset,FRHIBuffer * CountBuffer,uint32 CountBufferOffset,uint32 MaxDrawArguments)
```

AST · строки 1065–1068

```
1067 Вызывает ContextRedirect(RHIMultiDrawIndexedPrimitiveIndirect(IndexBuffer, ArgumentBuffer, ArgumentOffset, CountBuffer, CountBufferOffset, MaxDrawArguments))
```

<a id="sym-1266790"></a>

## FD3D12CommandContextRedirector::RHIDispatchMeshShader

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 1070 · function

```
void FD3D12CommandContextRedirector::RHIDispatchMeshShader(uint32 ThreadGroupCountX,uint32 ThreadGroupCountY,uint32 ThreadGroupCountZ)
```

AST · строки 1070–1073

```
1072 Вызывает ContextRedirect(RHIDispatchMeshShader(ThreadGroupCountX, ThreadGroupCountY, ThreadGroupCountZ))
```

<a id="sym-1266791"></a>

## FD3D12CommandContextRedirector::RHIDispatchIndirectMeshShader

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 1074 · function

```
void FD3D12CommandContextRedirector::RHIDispatchIndirectMeshShader(FRHIBuffer * ArgumentBuffer,uint32 ArgumentOffset)
```

AST · строки 1074–1077

```
1076 Вызывает ContextRedirect(RHIDispatchIndirectMeshShader(ArgumentBuffer, ArgumentOffset))
```

<a id="sym-1266792"></a>

## FD3D12CommandContextRedirector::RHISetDepthBounds

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 1079 · function

```
void FD3D12CommandContextRedirector::RHISetDepthBounds(float MinDepth,float MaxDepth)
```

AST · строки 1079–1082

```
1081 Вызывает ContextRedirect(RHISetDepthBounds(MinDepth, MaxDepth))
```

<a id="sym-1266793"></a>

## FD3D12CommandContextRedirector::RHISetShadingRate

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 1084 · function

```
void FD3D12CommandContextRedirector::RHISetShadingRate(EVRSShadingRate ShadingRate,EVRSRateCombiner Combiner)
```

AST · строки 1084–1087

```
1086 Вызывает ContextRedirect(RHISetShadingRate(ShadingRate, Combiner))
```

<a id="sym-1266794"></a>

## FD3D12CommandContextRedirector::RHIBeginRenderPass

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 1089 · function

```
void FD3D12CommandContextRedirector::RHIBeginRenderPass(const FRHIRenderPassInfo & InInfo,const TCHAR * InName)
```

AST · строки 1089–1092

```
1091 Вызывает ContextRedirect(RHIBeginRenderPass(InInfo, InName))
```

<a id="sym-1266795"></a>

## FD3D12CommandContextRedirector::RHIEndRenderPass

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 1094 · function

```
void FD3D12CommandContextRedirector::RHIEndRenderPass()
```

AST · строки 1094–1097

```
1096 Вызывает ContextRedirect(RHIEndRenderPass())
```

<a id="sym-1266796"></a>

## FD3D12CommandContextRedirector::RHIExecuteMultiIndirectClusterOperation

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 1100 · function

```
void FD3D12CommandContextRedirector::RHIExecuteMultiIndirectClusterOperation(const FRayTracingClusterOperationParams & Params)
```

AST · строки 1100–1103

```
1102 Вызывает ContextRedirect(RHIExecuteMultiIndirectClusterOperation(Params))
```

<a id="sym-1266797"></a>

## FD3D12CommandContextRedirector::RHIBuildAccelerationStructures

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 1105 · function

```
void FD3D12CommandContextRedirector::RHIBuildAccelerationStructures(TConstArrayView<FRayTracingGeometryBuildParams> Params,const FRHIBufferRange & ScratchBufferRange)
```

AST · строки 1105–1112

```
1107 Ветка препроцессора — #if WITH_MGPU
1108   Вызывает FD3D12CommandContext::UnregisterAccelerationStructuresInternalMGPU(Params, GPUMask)
1111 Вызывает ContextRedirect(RHIBuildAccelerationStructures(Params, ScratchBufferRange))
```

<a id="sym-1266798"></a>

## FD3D12CommandContextRedirector::RHIBuildAccelerationStructures

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 1114 · function

```
void FD3D12CommandContextRedirector::RHIBuildAccelerationStructures(TConstArrayView<FRayTracingSceneBuildParams> Params)
```

AST · строки 1114–1117

```
1116 Вызывает ContextRedirect(RHIBuildAccelerationStructures(Params))
```

<a id="sym-1266799"></a>

## FD3D12CommandContextRedirector::RHIRayTraceDispatch

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 1119 · function

```
void FD3D12CommandContextRedirector::RHIRayTraceDispatch(FRHIRayTracingPipelineState * RayTracingPipelineState,FRHIRayTracingShader * RayGenShader,FRHIShaderBindingTable * SBT,const FRayTracingShaderBindings & GlobalResourceBindings,uint32 Width,uint32 Height)
```

AST · строки 1119–1124

```
1123 Вызывает ContextRedirect(RHIRayTraceDispatch(RayTracingPipelineState, RayGenShader, SBT, GlobalResourceBindings, Width, Height))
```

<a id="sym-1266800"></a>

## FD3D12CommandContextRedirector::RHIRayTraceDispatchIndirect

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 1126 · function

```
void FD3D12CommandContextRedirector::RHIRayTraceDispatchIndirect(FRHIRayTracingPipelineState * RayTracingPipelineState,FRHIRayTracingShader * RayGenShader,FRHIShaderBindingTable * SBT,const FRayTracingShaderBindings & GlobalResourceBindings,FRHIBuffer * ArgumentBuffer,uint32 ArgumentOffset)
```

AST · строки 1126–1131

```
1130 Вызывает ContextRedirect(RHIRayTraceDispatchIndirect(RayTracingPipelineState, RayGenShader, SBT, GlobalResourceBindings, ArgumentBuffer, ArgumentOffset))
```

<a id="sym-1266801"></a>

## FD3D12CommandContextRedirector::RHISetBindingsOnShaderBindingTable

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 1133 · function

```
void FD3D12CommandContextRedirector::RHISetBindingsOnShaderBindingTable(FRHIShaderBindingTable * SBT,FRHIRayTracingPipelineState * Pipeline,uint32 NumBindings,const FRayTracingLocalShaderBindings * Bindings,ERayTracingBindingType BindingType)
```

AST · строки 1133–1136

```
1135 Вызывает ContextRedirect(RHISetBindingsOnShaderBindingTable(SBT, Pipeline, NumBindings, Bindings, BindingType))
```

<a id="sym-1266802"></a>

## FD3D12CommandContextRedirector::RHIBindAccelerationStructureMemory

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 1138 · function

```
void FD3D12CommandContextRedirector::RHIBindAccelerationStructureMemory(FRHIRayTracingScene * Scene,FRHIBuffer * Buffer,uint32 BufferOffset)
```

AST · строки 1138–1141

```
1140 Вызывает ContextRedirect(RHIBindAccelerationStructureMemory(Scene, Buffer, BufferOffset))
```

<a id="sym-1266803"></a>

## FD3D12CommandContextRedirector::RHICommitShaderBindingTable

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 1143 · function

```
void FD3D12CommandContextRedirector::RHICommitShaderBindingTable(FRHIShaderBindingTable * SBT,FRHIBuffer * InlineBindingDataBuffer)
```

AST · строки 1143–1146

```
1145 Вызывает ContextRedirect(RHICommitShaderBindingTable(SBT, InlineBindingDataBuffer))
```

<a id="sym-1266804"></a>

## FD3D12CommandContextRedirector::RHISetGPUMask

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 1150 · function

```
void FD3D12CommandContextRedirector::RHISetGPUMask(FRHIGPUMask InGPUMask)
```

AST · строки 1150–1154

```
1152 Записывает в GPUMask значение InGPUMask
1153 Вызывает check(PhysicalGPUMask.ContainsAll(GPUMask))
```

<a id="sym-1266805"></a>

## FD3D12CommandContextRedirector::RHIGetGPUMask

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 1156 · function

```
FRHIGPUMask FD3D12CommandContextRedirector::RHIGetGPUMask() const
```

AST · строки 1156–1159

```
1158 Возвращает GPUMask
```

<a id="sym-1266806"></a>

## FD3D12CommandContextRedirector::SetPhysicalGPUMask

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 1163 · function

```
void FD3D12CommandContextRedirector::SetPhysicalGPUMask(FRHIGPUMask InGPUMask)
```

Выполняет присваивание PhysicalGPUMask из InGPUMask. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1163–1166

```
1165 Записывает в PhysicalGPUMask значение InGPUMask
```

<a id="sym-1266807"></a>

## FD3D12CommandContextRedirector::SetPhysicalContext

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 1168 · function

```
void FD3D12CommandContextRedirector::SetPhysicalContext(FD3D12CommandContext * Context)
```

AST · строки 1168–1174

```
1170 Вызывает check(Context)
1171 Объявляет — const uint32 GPUIndex = Context->GetGPUIndex();
1172 Вызывает check(PhysicalGPUMask.Contains(GPUIndex))
1173 Записывает в PhysicalContexts[GPUIndex] значение Context
```

<a id="sym-1266808"></a>

## FD3D12CommandContextRedirector::GetSingleDeviceContext

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 1176 · function

```
FD3D12CommandContext * FD3D12CommandContextRedirector::GetSingleDeviceContext(uint32 GPUIndex)
```

Возвращает результат индексирования PhysicalContexts значением GPUIndex. Проверка допустимости индекса внутри оператора [] зависит от типа PhysicalContexts.

AST · строки 1176–1179

```
1178 Возвращает PhysicalContexts[GPUIndex]
```

<a id="sym-1266809"></a>

## FD3D12CommandContextRedirector::SetExecutingCommandList

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 1181 · function

```
void FD3D12CommandContextRedirector::SetExecutingCommandList(FRHICommandListBase * InCmdList)
```

AST · строки 1181–1188

```
1183 Вызывает FD3D12CommandContextBase::SetExecutingCommandList(InCmdList)
1184 Перебор — for (uint32 Index : PhysicalGPUMask)
1186   Вызывает PhysicalContexts[Index]->SetExecutingCommandList(InCmdList)
```

<a id="sym-1266810"></a>

## FD3D12ContextArray::FD3D12ContextArray

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 1197 · function

```
FD3D12ContextArray::FD3D12ContextArray(FRHIContextArray const & Contexts)
```

AST · строки 1197–1203

```
1199 Цикл — for (int32 Index = 0; Index < int32(ERHIPipeline::Num); ++Index)
1201   Записывает в (*this)[Index] значение FD3D12CommandContextBase::Get(Contexts[Index])
```

<a id="sym-1266811"></a>

## FD3D12ContextArray::operator FRHIContextArray

Source/Runtime/D3D12RHI/Private/D3D12CommandContext.h, строка 1205 · function

```
FD3D12ContextArray::operator FRHIContextArray() const
```

Границы Ctags · строки 1205–1214

```
1207 Объявляет — FRHIContextArray Result;
1208 Цикл — for (int32 Index = 0; Index < int32(ERHIPipeline::Num); ++Index)
1210   Объявляет — FD3D12CommandContextBase* Base = (*this)[Index];
1211   Записывает в Result[Index] значение Base ? &Base->GetHighestLevelContext() : nullptr
1213 Возвращает Result
```

<a id="sym-1266812"></a>

## FD3D12CommandList::UpdateResidency

Source/Runtime/D3D12RHI/Private/D3D12CommandList.cpp, строка 11 · function

```
void FD3D12CommandList::UpdateResidency(const FD3D12Resource * Resource)
```

AST · строки 11–23

```
13 Ветка препроцессора — #if ENABLE_RESIDENCY_MANAGEMENT
14   Если (Resource->NeedsDeferredResidencyUpdate())
16     Вызывает State.DeferredResidencyUpdateSet.Add(Resource)
18   Иначе
20     Вызывает AddToResidencySet(Resource->GetResidencyHandles())
```

<a id="sym-1266813"></a>

## FD3D12CommandList::CloseResidencySet

Source/Runtime/D3D12RHI/Private/D3D12CommandList.cpp, строка 26 · function

```
FD3D12ResidencySet * FD3D12CommandList::CloseResidencySet()
```

AST · строки 26–39

```
28 Перебор — for (const FD3D12Resource* Resource : State.DeferredResidencyUpdateSet)
30   Вызывает AddToResidencySet(Resource->GetResidencyHandles())
33 Если (State.DeferredResidencyUpdateSet.Num() > 0)
35   Вызывает D3DX12Residency::Close(ResidencySet)
38 Возвращает ResidencySet
```

<a id="sym-1266814"></a>

## FD3D12CommandList::AddToResidencySet

Source/Runtime/D3D12RHI/Private/D3D12CommandList.cpp, строка 41 · function

```
void FD3D12CommandList::AddToResidencySet(TConstArrayView<FD3D12ResidencyHandle * > ResidencyHandles)
```

AST · строки 41–53

```
43 Перебор — for (FD3D12ResidencyHandle* Handle : ResidencyHandles)
45   Если (D3DX12Residency::IsInitialized(Handle))
47     Ветка препроцессора — #if DO_CHECK
48       Вызывает check(Device->GetGPUMask() == Handle->GPUObject->GetGPUMask())
50     Вызывает D3DX12Residency::Insert(*ResidencySet, *Handle)
```

<a id="sym-1266815"></a>

## FD3D12ContextCommon::AddGlobalBarrier

Source/Runtime/D3D12RHI/Private/D3D12CommandList.cpp, строка 56 · function

```
void FD3D12ContextCommon::AddGlobalBarrier(ED3D12Access InD3D12AccessBefore,ED3D12Access InD3D12AccessAfter)
```

Передаёт управление Barriers->AddGlobalBarrier с аргументами *this, InD3D12AccessBefore, InD3D12AccessAfter. Сам вызов записан как отдельная инструкция.

AST · строки 56–61

```
60 Вызывает Barriers->AddGlobalBarrier(*this, InD3D12AccessBefore, InD3D12AccessAfter)
```

<a id="sym-1266816"></a>

## FD3D12ContextCommon::AddBarrier

Source/Runtime/D3D12RHI/Private/D3D12CommandList.cpp, строка 63 · function

```
void FD3D12ContextCommon::AddBarrier(const FD3D12Resource * pResource,ED3D12Access InD3D12AccessBefore,ED3D12Access InD3D12AccessAfter,uint32 Subresource)
```

AST · строки 63–72

```
69 Вызывает check(pResource)
70 Вызывает Barriers->AddBarrier(*this, pResource, InD3D12AccessBefore, InD3D12AccessAfter, Subresource)
71 Вызывает UpdateResidency(pResource)
```

<a id="sym-1266817"></a>

## FD3D12ContextCommon::FlushResourceBarriers

Source/Runtime/D3D12RHI/Private/D3D12CommandList.cpp, строка 74 · function

```
void FD3D12ContextCommon::FlushResourceBarriers()
```

AST · строки 74–77

```
76 Вызывает Barriers->FlushIntoCommandList(GetCommandList(), GetTimestampQueries())
```

<a id="sym-1266818"></a>

## FD3D12CommandAllocator::FD3D12CommandAllocator

Source/Runtime/D3D12RHI/Private/D3D12CommandList.cpp, строка 79 · function

```
FD3D12CommandAllocator::FD3D12CommandAllocator(FD3D12Device * Device,ED3D12QueueType QueueType)
```

AST · строки 79–85

```
80 Инициализирует — : Device(Device) , QueueType(QueueType)
83 Вызывает VERIFYD3D12RESULT(Device->GetDevice()->CreateCommandAllocator(GetD3DCommandListType(QueueType), IID_PPV_ARGS(CommandAllocator.GetInitReference())))
84 Вызывает INC_DWORD_STAT(STAT_D3D12NumCommandAllocators)
```

<a id="sym-1266819"></a>

## FD3D12CommandAllocator::~FD3D12CommandAllocator

Source/Runtime/D3D12RHI/Private/D3D12CommandList.cpp, строка 87 · function

```
FD3D12CommandAllocator::~FD3D12CommandAllocator()
```

AST · строки 87–91

```
89 Вызывает CommandAllocator.SafeRelease()
90 Вызывает DEC_DWORD_STAT(STAT_D3D12NumCommandAllocators)
```

<a id="sym-1266820"></a>

## FD3D12CommandAllocator::Reset

Source/Runtime/D3D12RHI/Private/D3D12CommandList.cpp, строка 93 · function

```
void FD3D12CommandAllocator::Reset()
```

AST · строки 93–96

```
95 Вызывает VERIFYD3D12RESULT(CommandAllocator->Reset())
```

<a id="sym-1266821"></a>

## FD3D12CommandList::FD3D12CommandList

Source/Runtime/D3D12RHI/Private/D3D12CommandList.cpp, строка 98 · function

```
FD3D12CommandList::FD3D12CommandList(FD3D12CommandAllocator * CommandAllocator,FD3D12QueryAllocator * TimestampAllocator,FD3D12QueryAllocator * PipelineStatsAllocator)
```

AST · строки 98–191

```
99 Инициализирует — : Device(CommandAllocator->Device) , QueueType(CommandAllocator->QueueType) , ResidencySet(D3DX12Residency::CreateResidencySet(Device->GetResidencyManager())) , State(CommandAllocator, TimestampAllocator, PipelineStatsAllocator)
104 Выбор ветви — switch (QueueType)
106   Ветка ED3D12QueueType::Direct
107   Ветка ED3D12QueueType::Async
108     Вызывает VERIFYD3D12RESULT(Device->CreateCommandList( Device->GetGPUMask().GetNative(), GetD3DCommandListType(QueueType), *CommandAllocator, nullptr, IID_PPV_ARGS(Interfaces.GraphicsCommandList.GetInitReference()) ))
115     Записывает в Interfaces.CommandList значение Interfaces.GraphicsCommandList
117     Вызывает Interfaces.CommandList->QueryInterface(IID_PPV_ARGS(Interfaces.CopyCommandList.GetInitReference()))
120   Ветка препроцессора — #if D3D12_MAX_COMMANDLIST_INTERFACE >= 1
121     Вызывает Interfaces.CommandList->QueryInterface(IID_PPV_ARGS(Interfaces.GraphicsCommandList1.GetInitReference()))
123   Ветка препроцессора — #if D3D12_MAX_COMMANDLIST_INTERFACE >= 2
124     Вызывает Interfaces.CommandList->QueryInterface(IID_PPV_ARGS(Interfaces.GraphicsCommandList2.GetInitReference()))
126   Ветка препроцессора — #if D3D12_MAX_COMMANDLIST_INTERFACE >= 3
127     Вызывает Interfaces.CommandList->QueryInterface(IID_PPV_ARGS(Interfaces.GraphicsCommandList3.GetInitReference()))
129   Ветка препроцессора — #if D3D12_MAX_COMMANDLIST_INTERFACE >= 4
130     Вызывает Interfaces.CommandList->QueryInterface(IID_PPV_ARGS(Interfaces.GraphicsCommandList4.GetInitReference()))
132   Ветка препроцессора — #if D3D12_MAX_COMMANDLIST_INTERFACE >= 5
133     Вызывает Interfaces.CommandList->QueryInterface(IID_PPV_ARGS(Interfaces.GraphicsCommandList5.GetInitReference()))
135   Ветка препроцессора — #if D3D12_MAX_COMMANDLIST_INTERFACE >= 6
136     Вызывает Interfaces.CommandList->QueryInterface(IID_PPV_ARGS(Interfaces.GraphicsCommandList6.GetInitReference()))
138   Ветка препроцессора — #if D3D12_MAX_COMMANDLIST_INTERFACE >= 7
139     Вызывает Interfaces.CommandList->QueryInterface(IID_PPV_ARGS(Interfaces.GraphicsCommandList7.GetInitReference()))
141   Ветка препроцессора — #if D3D12_MAX_COMMANDLIST_INTERFACE >= 8
142     Вызывает Interfaces.CommandList->QueryInterface(IID_PPV_ARGS(Interfaces.GraphicsCommandList8.GetInitReference()))
144   Ветка препроцессора — #if D3D12_MAX_COMMANDLIST_INTERFACE >= 9
145     Вызывает Interfaces.CommandList->QueryInterface(IID_PPV_ARGS(Interfaces.GraphicsCommandList9.GetInitReference()))
147   Ветка препроцессора — #if D3D12_MAX_COMMANDLIST_INTERFACE >= 10
148     Вызывает Interfaces.CommandList->QueryInterface(IID_PPV_ARGS(Interfaces.GraphicsCommandList10.GetInitReference()))
151   Ветка препроцессора — #if D3D12_SUPPORTS_DEBUG_COMMAND_LIST
152     Вызывает Interfaces.CommandList->QueryInterface(IID_PPV_ARGS(Interfaces.DebugCommandList.GetInitReference()))
154   Выходит из ближайшего цикла или switch — break;
156   Ветка ED3D12QueueType::Copy
157     Вызывает VERIFYD3D12RESULT(Device->GetDevice()->CreateCommandList( Device->GetGPUMask().GetNative(), GetD3DCommandListType(QueueType), *CommandAllocator, nullptr, IID_PPV_ARGS(Interfaces.CopyCommandList.GetInitReference()) ))
164     Записывает в Interfaces.CommandList значение Interfaces.CopyCommandList
166     Выходит из ближайшего цикла или switch — break;
168   Ветка default
169     Вызывает checkNoEntry()
170     Завершает вызов без значения
173 Вызывает INC_DWORD_STAT(STAT_D3D12NumCommandLists)
175 Ветка препроцессора — #if NV_AFTERMATH
176   Записывает в Interfaces.AftermathHandle значение UE::RHICore::Nvidia::Aftermath::D3D12::RegisterCommandList(Interfaces.CommandList)
179 Ветка препроцессора — #if INTEL_GPU_CRASH_DUMPS
180   Записывает в Interfaces.IntelCommandListHandle значение UE::RHICore::Intel::GPUCrashDumps::D3D12::RegisterCommandList( Interfaces.GraphicsCommandList )
183 Ветка препроцессора — #if RHI_USE_RESOURCE_DEBUG_NAME
184   Объявляет — const int32 ID = GNextCommandListID++;
185   Объявляет — const FString Name = FString::Printf(TEXT("FD3D12CommandList %d (GPU %d)"), ID, Device->GetGPUIndex());
186   Вызывает SetD3D12ObjectName(Interfaces.CommandList, GetData(Name))
189 Вызывает D3DX12Residency::Open(ResidencySet)
190 Вызывает BeginLocalQueries()
```

<a id="sym-1266822"></a>

## FD3D12CommandList::~FD3D12CommandList

Source/Runtime/D3D12RHI/Private/D3D12CommandList.cpp, строка 193 · function

```
FD3D12CommandList::~FD3D12CommandList()
```

AST · строки 193–202

```
195 Вызывает D3DX12Residency::DestroyResidencySet(Device->GetResidencyManager(), ResidencySet)
197 Ветка препроцессора — #if NV_AFTERMATH
198   Вызывает UE::RHICore::Nvidia::Aftermath::D3D12::UnregisterCommandList(Interfaces.AftermathHandle)
201 Вызывает DEC_DWORD_STAT(STAT_D3D12NumCommandLists)
```

<a id="sym-1266823"></a>

## FD3D12CommandList::Reset

Source/Runtime/D3D12RHI/Private/D3D12CommandList.cpp, строка 204 · function

```
void FD3D12CommandList::Reset(FD3D12CommandAllocator * NewCommandAllocator,FD3D12QueryAllocator * TimestampAllocator,FD3D12QueryAllocator * PipelineStatsAllocator)
```

AST · строки 204–222

```
206 Вызывает check(IsClosed())
207 Вызывает check(NewCommandAllocator->Device == Device && NewCommandAllocator->QueueType == QueueType)
208 Если (Interfaces.CopyCommandList)
210   Вызывает VERIFYD3D12RESULT(Interfaces.CopyCommandList->Reset(*NewCommandAllocator, nullptr))
212 Иначе
214   Вызывает VERIFYD3D12RESULT(Interfaces.GraphicsCommandList->Reset(*NewCommandAllocator, nullptr))
216 Вызывает D3DX12Residency::Open(ResidencySet)
218 Вызывает (&State)->~FState()
219 Операция — new (&State) FState(NewCommandAllocator, TimestampAllocator, PipelineStatsAllocator)
221 Вызывает BeginLocalQueries()
```

<a id="sym-1266824"></a>

## FD3D12CommandList::Close

Source/Runtime/D3D12RHI/Private/D3D12CommandList.cpp, строка 224 · function

```
void FD3D12CommandList::Close()
```

AST · строки 224–252

```
226 Вызывает check(IsOpen())
227 Вызывает EndLocalQueries()
229 Объявляет — HRESULT hr;
230 Если (Interfaces.CopyCommandList)
232   Записывает в hr значение Interfaces.CopyCommandList->Close()
234 Иначе
236   Записывает в hr значение Interfaces.GraphicsCommandList->Close()
239 Ветка препроцессора — #if DEBUG_RESOURCE_STATES
240   Если (hr != S_OK)
241     Вызывает LogResourceBarriers(State.ResourceBarriers, Interfaces.CommandList.GetReference(), ED3D12QueueType::Direct , FString(DX12_RESOURCE_NAME_TO_LOG))
244 Вызывает VERIFYD3D12RESULT(hr)
246 Если (State.DeferredResidencyUpdateSet.Num() == 0)
248   Вызывает D3DX12Residency::Close(ResidencySet)
251 Записывает в State.IsClosed значение true
```

<a id="sym-1266825"></a>

## FD3D12CommandList::BeginLocalQueries

Source/Runtime/D3D12RHI/Private/D3D12CommandList.cpp, строка 254 · function

```
void FD3D12CommandList::BeginLocalQueries()
```

AST · строки 254–274

```
256 Ветка препроцессора — #if DO_CHECK
257   Вызывает check(!State.bLocalQueriesBegun)
258   Записывает в State.bLocalQueriesBegun значение true
261 Если (State.BeginTimestamp)
264   Объявляет — auto& Event = EmplaceProfilerEvent<UE::RHI::GPUProfiler::FEvent::FBeginWork>(0);
265   Записывает в State.BeginTimestamp.Target значение &Event.GPUTimestampTOP
267   Вызывает EndQuery(State.BeginTimestamp)
270 Если (State.PipelineStats)
272   Вызывает BeginQuery(State.PipelineStats)
```

<a id="sym-1266826"></a>

## FD3D12CommandList::EndLocalQueries

Source/Runtime/D3D12RHI/Private/D3D12CommandList.cpp, строка 276 · function

```
void FD3D12CommandList::EndLocalQueries()
```

AST · строки 276–295

```
278 Ветка препроцессора — #if DO_CHECK
279   Вызывает check(!State.bLocalQueriesEnded)
280   Записывает в State.bLocalQueriesEnded значение true
283 Если (State.PipelineStats)
285   Вызывает EndQuery(State.PipelineStats)
288 Если (State.EndTimestamp)
290   Объявляет — auto& Event = EmplaceProfilerEvent<UE::RHI::GPUProfiler::FEvent::FEndWork>();
291   Записывает в State.EndTimestamp.Target значение &Event.GPUTimestampBOP
293   Вызывает EndQuery(State.EndTimestamp)
```

<a id="sym-1266827"></a>

## FD3D12CommandList::BeginQuery

Source/Runtime/D3D12RHI/Private/D3D12CommandList.cpp, строка 297 · function

```
void FD3D12CommandList::BeginQuery(FD3D12QueryLocation const & Location)
```

AST · строки 297–307

```
299 Вызывает check(Location)
300 Вызывает check(Location.Heap->QueryType == D3D12_QUERY_TYPE_OCCLUSION || Location.Heap->QueryType == D3D12_QUERY_TYPE_PIPELINE_STATISTICS)
302 Вызывает GraphicsCommandList()->BeginQuery( Location.Heap->GetD3DQueryHeap(), Location.Heap->QueryType, Location.Index )
```

<a id="sym-1266828"></a>

## FD3D12CommandList::EndQuery

Source/Runtime/D3D12RHI/Private/D3D12CommandList.cpp, строка 309 · function

```
void FD3D12CommandList::EndQuery(FD3D12QueryLocation const & Location)
```

AST · строки 309–363

```
311 Вызывает check(Location)
312 Выбор ветви — switch (Location.Heap->QueryType)
314   Ветка default
315     Вызывает checkNoEntry()
316     Выходит из ближайшего цикла или switch — break;
318   Ветка D3D12_QUERY_TYPE_PIPELINE_STATISTICS
319     Вызывает GraphicsCommandList()->EndQuery( Location.Heap->GetD3DQueryHeap(), Location.Heap->QueryType, Location.Index )
324     Вызывает State.PipelineStatsQueries.Add(Location)
325     Выходит из ближайшего цикла или switch — break;
327   Ветка D3D12_QUERY_TYPE_OCCLUSION
328     Вызывает GraphicsCommandList()->EndQuery( Location.Heap->GetD3DQueryHeap(), Location.Heap->QueryType, Location.Index )
333     Вызывает State.OcclusionQueries.Add(Location)
334     Выходит из ближайшего цикла или switch — break;
336   Ветка D3D12_QUERY_TYPE_TIMESTAMP
338     Объявляет — ED3D12QueryPosition Position;
339     Выбор ветви — switch (Location.Type)
341       Ветка default
342         Вызывает checkf(false, TEXT("Query location type is not a top or bottom of pipe timestamp."))
343         Записывает в Position значение ED3D12QueryPosition::BottomOfPipe
344         Выходит из ближайшего цикла или switch — break;
346       Ветка ED3D12QueryType::ProfilerTimestampTOP
347         Записывает в Position значение ED3D12QueryPosition::TopOfPipe
348         Выходит из ближайшего цикла или switch — break;
350       Ветка ED3D12QueryType::TimestampMicroseconds
351       Ветка ED3D12QueryType::TimestampRaw
352       Ветка ED3D12QueryType::ProfilerTimestampBOP
353         Записывает в Position значение ED3D12QueryPosition::BottomOfPipe
354         Выходит из ближайшего цикла или switch — break;
357     Вызывает WriteTimestamp(Location, Position)
359     Вызывает State.TimestampQueries.Add(Location)
361     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1266829"></a>

## FD3D12CommandList::WriteTimestamp

Source/Runtime/D3D12RHI/Private/D3D12CommandList.cpp, строка 366 · function

```
void FD3D12CommandList::WriteTimestamp(FD3D12QueryLocation const & Location,ED3D12QueryPosition Position)
```

AST · строки 366–373

```
368 Вызывает GraphicsCommandList()->EndQuery( Location.Heap->GetD3DQueryHeap(), Location.Heap->QueryType, Location.Index )
```

<a id="sym-1266830"></a>

## FD3D12CommandList::FState::FState

Source/Runtime/D3D12RHI/Private/D3D12CommandList.cpp, строка 376 · function

```
FD3D12CommandList::FState::FState(FD3D12CommandAllocator * CommandAllocator,FD3D12QueryAllocator * TimestampAllocator,FD3D12QueryAllocator * PipelineStatsAllocator)
```

Границы Ctags · строки 376–390

```
380 Если (TimestampAllocator)
382   Записывает в BeginTimestamp значение TimestampAllocator->Allocate(ED3D12QueryType::ProfilerTimestampTOP, nullptr)
383   Записывает в EndTimestamp значение TimestampAllocator->Allocate(ED3D12QueryType::ProfilerTimestampBOP, nullptr)
386 Если (PipelineStatsAllocator)
388   Записывает в PipelineStats значение PipelineStatsAllocator->Allocate(ED3D12QueryType::PipelineStats, nullptr)
```

<a id="sym-1266831"></a>

## D3D12RHI::GetGfxCommandListAndQueue

Source/Runtime/D3D12RHI/Private/D3D12CommandList.cpp, строка 395 · function

```
void D3D12RHI::GetGfxCommandListAndQueue(FRHICommandList & RHICmdList,void * & OutGfxCmdList,void * & OutCommandQueue)
```

AST · строки 395–403

```
397 Объявляет — IRHICommandContext& RHICmdContext = RHICmdList.GetContext();
398 Объявляет — FD3D12CommandContext& CmdContext = static_cast<FD3D12CommandContext&>(RHICmdContext);
399 Вызывает check(CmdContext.IsDefaultContext())
401 Записывает в OutGfxCmdList значение CmdContext.GraphicsCommandList().Get()
402 Записывает в OutCommandQueue значение CmdContext.Device->GetQueue(CmdContext.QueueType).D3DCommandQueue
```

<a id="sym-1266832"></a>

## FD3D12CommandAllocator::FD3D12CommandAllocator

Source/Runtime/D3D12RHI/Private/D3D12CommandList.h, строка 39 · prototype

```
FD3D12CommandAllocator::FD3D12CommandAllocator(FD3D12CommandAllocator const &)
```

Явное объявление · строки 39–39

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1266833"></a>

## FD3D12CommandAllocator::FD3D12CommandAllocator

Source/Runtime/D3D12RHI/Private/D3D12CommandList.h, строка 40 · prototype

```
FD3D12CommandAllocator::FD3D12CommandAllocator(FD3D12CommandAllocator &&)
```

Явное объявление · строки 40–40

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1266834"></a>

## FD3D12CommandAllocator::FD3D12CommandAllocator

Source/Runtime/D3D12RHI/Private/D3D12CommandList.h, строка 42 · prototype

```
FD3D12CommandAllocator::FD3D12CommandAllocator(FD3D12Device * Device,ED3D12QueueType QueueType)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266818)

<a id="sym-1266835"></a>

## FD3D12CommandAllocator::~FD3D12CommandAllocator

Source/Runtime/D3D12RHI/Private/D3D12CommandList.h, строка 45 · prototype

```
FD3D12CommandAllocator::~FD3D12CommandAllocator()
```

[Разбор связанной реализации](symbols-1267.md#sym-1266819)

<a id="sym-1266836"></a>

## FD3D12CommandAllocator::Reset

Source/Runtime/D3D12RHI/Private/D3D12CommandList.h, строка 50 · prototype

```
void FD3D12CommandAllocator::Reset()
```

[Разбор связанной реализации](symbols-1267.md#sym-1266820)

<a id="sym-1266837"></a>

## FD3D12CommandAllocator::operator ID3D12CommandAllocator*

Source/Runtime/D3D12RHI/Private/D3D12CommandList.h, строка 52 · function

```
FD3D12CommandAllocator::operator ID3D12CommandAllocator*()
```

Возвращает результат CommandAllocator.GetReference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 52–52

```
52 Возвращает CommandAllocator.GetReference()
```

<a id="sym-1266838"></a>

## FD3D12CommandList::FD3D12CommandList

Source/Runtime/D3D12RHI/Private/D3D12CommandList.h, строка 70 · prototype

```
FD3D12CommandList::FD3D12CommandList(FD3D12CommandList const &)
```

Явное объявление · строки 70–70

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1266839"></a>

## FD3D12CommandList::FD3D12CommandList

Source/Runtime/D3D12RHI/Private/D3D12CommandList.h, строка 71 · prototype

```
FD3D12CommandList::FD3D12CommandList(FD3D12CommandList &&)
```

Явное объявление · строки 71–71

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1266840"></a>

## FD3D12CommandList::FD3D12CommandList

Source/Runtime/D3D12RHI/Private/D3D12CommandList.h, строка 73 · prototype

```
FD3D12CommandList::FD3D12CommandList(FD3D12CommandAllocator * CommandAllocator,FD3D12QueryAllocator * TimestampAllocator,FD3D12QueryAllocator * PipelineStatsAllocator)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266821)

<a id="sym-1266841"></a>

## FD3D12CommandList::BeginLocalQueries

Source/Runtime/D3D12RHI/Private/D3D12CommandList.h, строка 75 · prototype

```
void FD3D12CommandList::BeginLocalQueries()
```

[Разбор связанной реализации](symbols-1267.md#sym-1266825)

<a id="sym-1266842"></a>

## FD3D12CommandList::EndLocalQueries

Source/Runtime/D3D12RHI/Private/D3D12CommandList.h, строка 76 · prototype

```
void FD3D12CommandList::EndLocalQueries()
```

[Разбор связанной реализации](symbols-1267.md#sym-1266826)

<a id="sym-1266843"></a>

## FD3D12CommandList::~FD3D12CommandList

Source/Runtime/D3D12RHI/Private/D3D12CommandList.h, строка 79 · prototype

```
FD3D12CommandList::~FD3D12CommandList()
```

[Разбор связанной реализации](symbols-1267.md#sym-1266822)

<a id="sym-1266844"></a>

## FD3D12CommandList::BeginQuery

Source/Runtime/D3D12RHI/Private/D3D12CommandList.h, строка 81 · prototype

```
void FD3D12CommandList::BeginQuery(FD3D12QueryLocation const & Location)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266827)

<a id="sym-1266845"></a>

## FD3D12CommandList::EndQuery

Source/Runtime/D3D12RHI/Private/D3D12CommandList.h, строка 82 · prototype

```
void FD3D12CommandList::EndQuery(FD3D12QueryLocation const & Location)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266828)

<a id="sym-1266846"></a>

## FD3D12CommandList::Reset

Source/Runtime/D3D12RHI/Private/D3D12CommandList.h, строка 84 · prototype

```
void FD3D12CommandList::Reset(FD3D12CommandAllocator * CommandAllocator,FD3D12QueryAllocator * TimestampAllocator,FD3D12QueryAllocator * PipelineStatsAllocator)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266823)

<a id="sym-1266847"></a>

## FD3D12CommandList::Close

Source/Runtime/D3D12RHI/Private/D3D12CommandList.h, строка 85 · prototype

```
void FD3D12CommandList::Close()
```

[Разбор связанной реализации](symbols-1267.md#sym-1266824)

<a id="sym-1266848"></a>

## FD3D12CommandList::IsOpen

Source/Runtime/D3D12RHI/Private/D3D12CommandList.h, строка 87 · function

```
bool FD3D12CommandList::IsOpen() const
```

Возвращает результат применения оператора ! к State.IsClosed.

AST · строки 87–87

```
87 Возвращает !State.IsClosed
```

<a id="sym-1266849"></a>

## FD3D12CommandList::IsClosed

Source/Runtime/D3D12RHI/Private/D3D12CommandList.h, строка 88 · function

```
bool FD3D12CommandList::IsClosed() const
```

AST · строки 88–88

```
88 Возвращает State.IsClosed
```

<a id="sym-1266850"></a>

## FD3D12CommandList::GetNumCommands

Source/Runtime/D3D12RHI/Private/D3D12CommandList.h, строка 90 · function

```
uint32 FD3D12CommandList::GetNumCommands() const
```

AST · строки 90–90

```
90 Возвращает State.NumCommands
```

<a id="sym-1266851"></a>

## FD3D12CommandList::UpdateResidency

Source/Runtime/D3D12RHI/Private/D3D12CommandList.h, строка 102 · prototype

```
void FD3D12CommandList::UpdateResidency(const FD3D12Resource * Resource)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266812)

Комментарий исходника

```
Indicate that a resource must be made resident before execution on GPU.
Either immediately adds residency handle for this resource to the residency set
or defers it until submission time (residency handles may not be known until then).
```

<a id="sym-1266852"></a>

## FD3D12CommandList::AddToResidencySet

Source/Runtime/D3D12RHI/Private/D3D12CommandList.h, строка 106 · prototype

```
void FD3D12CommandList::AddToResidencySet(TConstArrayView<FD3D12ResidencyHandle * > Handles)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266814)

Комментарий исходника

```
Immediately add residency handles to the residency set for this command list.
```

<a id="sym-1266853"></a>

## FD3D12CommandList::CloseResidencySet

Source/Runtime/D3D12RHI/Private/D3D12CommandList.h, строка 109 · prototype

```
FD3D12ResidencySet * FD3D12CommandList::CloseResidencySet()
```

[Разбор связанной реализации](symbols-1267.md#sym-1266813)

Комментарий исходника

```
Closes and returns the residency set. Used only during submission.
```

<a id="sym-1266854"></a>

## FD3D12CommandList::EmplaceProfilerEvent

Source/Runtime/D3D12RHI/Private/D3D12CommandList.h, строка 113 · function

```
TEventType & FD3D12CommandList::EmplaceProfilerEvent(TArgs &&...Args)
```

Границы Ctags · строки 113–124

```
115 Объявляет — TEventType& Data = State.EventStream.Emplace<TEventType>(Forward<TArgs>(Args)...);
117 Если (std::is_same_v<UE::RHI::GPUProfiler::FEvent::FBeginWork, TEventType>)
120   Вызывает State.BeginEvents.Add(&Data)
123 Возвращает Data
```

<a id="sym-1266855"></a>

## FD3D12CommandList::FlushProfilerEvents

Source/Runtime/D3D12RHI/Private/D3D12CommandList.h, строка 126 · function

```
void FD3D12CommandList::FlushProfilerEvents(UE::RHI::GPUProfiler::FEventStream & Destination,uint64 CPUTimestamp)
```

AST · строки 126–134

```
128 Перебор — for (UE::RHI::GPUProfiler::FEvent::FBeginWork* BeginEvent : State.BeginEvents)
130   Записывает в BeginEvent->CPUTimestamp значение CPUTimestamp
133 Вызывает Destination.Append(MoveTemp(State.EventStream))
```

<a id="sym-1266856"></a>

## FD3D12CommandList::TRValuePtr::TRValuePtr

Source/Runtime/D3D12RHI/Private/D3D12CommandList.h, строка 199 · function

```
FD3D12CommandList::TRValuePtr::TRValuePtr(FD3D12CommandList & CommandList,T * Ptr)
```

AST · строки 199–202

```
200 Инициализирует — : CommandList(CommandList) , Ptr(Ptr)
202 Пустое тело функции.
```

<a id="sym-1266857"></a>

## FD3D12CommandList::TRValuePtr::TRValuePtr

Source/Runtime/D3D12RHI/Private/D3D12CommandList.h, строка 205 · prototype

```
FD3D12CommandList::TRValuePtr::TRValuePtr()
```

Явное объявление · строки 205–205

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1266858"></a>

## FD3D12CommandList::TRValuePtr::TRValuePtr

Source/Runtime/D3D12RHI/Private/D3D12CommandList.h, строка 207 · prototype

```
FD3D12CommandList::TRValuePtr::TRValuePtr(TRValuePtr const &)
```

Явное объявление · строки 207–207

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1266859"></a>

## FD3D12CommandList::TRValuePtr::TRValuePtr

Source/Runtime/D3D12RHI/Private/D3D12CommandList.h, строка 208 · prototype

```
FD3D12CommandList::TRValuePtr::TRValuePtr(TRValuePtr &&)
```

Явное объявление · строки 208–208

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1266860"></a>

## FD3D12CommandList::TRValuePtr::operator =

Source/Runtime/D3D12RHI/Private/D3D12CommandList.h, строка 210 · prototype

```
TRValuePtr & FD3D12CommandList::TRValuePtr::operator =(TRValuePtr const &)
```

Явное объявление · строки 210–210

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1266861"></a>

## FD3D12CommandList::TRValuePtr::operator =

Source/Runtime/D3D12RHI/Private/D3D12CommandList.h, строка 211 · prototype

```
TRValuePtr & FD3D12CommandList::TRValuePtr::operator =(TRValuePtr &&)
```

Явное объявление · строки 211–211

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1266862"></a>

## FD3D12CommandList::TRValuePtr::operator bool

Source/Runtime/D3D12RHI/Private/D3D12CommandList.h, строка 213 · function

```
FD3D12CommandList::TRValuePtr::operator bool() const
```

Границы Ctags · строки 213–213

```
213 Возвращает !!Ptr
```

<a id="sym-1266863"></a>

## FD3D12CommandList::TRValuePtr::operator !

Source/Runtime/D3D12RHI/Private/D3D12CommandList.h, строка 214 · function

```
bool FD3D12CommandList::TRValuePtr::operator !() const
```

Возвращает результат применения оператора ! к Ptr.

AST · строки 214–214

```
214 Возвращает !Ptr
```

<a id="sym-1266864"></a>

## FD3D12CommandList::TRValuePtr::operator ->

Source/Runtime/D3D12RHI/Private/D3D12CommandList.h, строка 217 · function

```
T * FD3D12CommandList::TRValuePtr::operator ->()
```

AST · строки 217–217

```
217 Операция — CommandList.State.NumCommands++
217 Возвращает Ptr
```

<a id="sym-1266865"></a>

## FD3D12CommandList::TRValuePtr::Get

Source/Runtime/D3D12RHI/Private/D3D12CommandList.h, строка 218 · function

```
T * FD3D12CommandList::TRValuePtr::Get()
```

AST · строки 218–218

```
218 Операция — CommandList.State.NumCommands++
218 Возвращает Ptr
```

<a id="sym-1266866"></a>

## FD3D12CommandList::TRValuePtr::GetNoRefCount

Source/Runtime/D3D12RHI/Private/D3D12CommandList.h, строка 220 · function

```
T * FD3D12CommandList::TRValuePtr::GetNoRefCount()
```

AST · строки 220–220

```
220 Возвращает Ptr
```

<a id="sym-1266867"></a>

## FD3D12CommandList::BuildRValuePtr

Source/Runtime/D3D12RHI/Private/D3D12CommandList.h, строка 225 · function

```
auto FD3D12CommandList::BuildRValuePtr(TRefCountPtr<FInterfaceType> FInterfaces::* Member)
```

AST · строки 225–228

```
227 Возвращает TRValuePtr<FInterfaceType>(*this, Interfaces.*Member)
```

<a id="sym-1266868"></a>

## FD3D12CommandList::BaseCommandList

Source/Runtime/D3D12RHI/Private/D3D12CommandList.h, строка 231 · function

```
auto FD3D12CommandList::BaseCommandList()
```

Возвращает результат BuildRValuePtr с аргументами &FInterfaces::CommandList . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 231–231

```
231 Возвращает BuildRValuePtr(&FInterfaces::CommandList )
```

<a id="sym-1266869"></a>

## FD3D12CommandList::CopyCommandList

Source/Runtime/D3D12RHI/Private/D3D12CommandList.h, строка 232 · function

```
auto FD3D12CommandList::CopyCommandList()
```

Возвращает результат BuildRValuePtr с аргументами &FInterfaces::CopyCommandList . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 232–232

```
232 Возвращает BuildRValuePtr(&FInterfaces::CopyCommandList )
```

<a id="sym-1266870"></a>

## FD3D12CommandList::GraphicsCommandList

Source/Runtime/D3D12RHI/Private/D3D12CommandList.h, строка 233 · function

```
auto FD3D12CommandList::GraphicsCommandList()
```

Возвращает результат BuildRValuePtr с аргументами &FInterfaces::GraphicsCommandList . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 233–233

```
233 Возвращает BuildRValuePtr(&FInterfaces::GraphicsCommandList )
```

<a id="sym-1266871"></a>

## FD3D12CommandList::GraphicsCommandList1

Source/Runtime/D3D12RHI/Private/D3D12CommandList.h, строка 235 · function

```
auto FD3D12CommandList::GraphicsCommandList1()
```

Возвращает результат BuildRValuePtr с аргументами &FInterfaces::GraphicsCommandList1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 235–235

```
235 Возвращает BuildRValuePtr(&FInterfaces::GraphicsCommandList1)
```

<a id="sym-1266872"></a>

## FD3D12CommandList::GraphicsCommandList2

Source/Runtime/D3D12RHI/Private/D3D12CommandList.h, строка 238 · function

```
auto FD3D12CommandList::GraphicsCommandList2()
```

Возвращает результат BuildRValuePtr с аргументами &FInterfaces::GraphicsCommandList2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 238–238

```
238 Возвращает BuildRValuePtr(&FInterfaces::GraphicsCommandList2)
```

<a id="sym-1266873"></a>

## FD3D12CommandList::GraphicsCommandList3

Source/Runtime/D3D12RHI/Private/D3D12CommandList.h, строка 241 · function

```
auto FD3D12CommandList::GraphicsCommandList3()
```

Возвращает результат BuildRValuePtr с аргументами &FInterfaces::GraphicsCommandList3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 241–241

```
241 Возвращает BuildRValuePtr(&FInterfaces::GraphicsCommandList3)
```

<a id="sym-1266874"></a>

## FD3D12CommandList::GraphicsCommandList4

Source/Runtime/D3D12RHI/Private/D3D12CommandList.h, строка 244 · function

```
auto FD3D12CommandList::GraphicsCommandList4()
```

Возвращает результат BuildRValuePtr с аргументами &FInterfaces::GraphicsCommandList4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 244–244

```
244 Возвращает BuildRValuePtr(&FInterfaces::GraphicsCommandList4)
```

<a id="sym-1266875"></a>

## FD3D12CommandList::GraphicsCommandList5

Source/Runtime/D3D12RHI/Private/D3D12CommandList.h, строка 247 · function

```
auto FD3D12CommandList::GraphicsCommandList5()
```

Возвращает результат BuildRValuePtr с аргументами &FInterfaces::GraphicsCommandList5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 247–247

```
247 Возвращает BuildRValuePtr(&FInterfaces::GraphicsCommandList5)
```

<a id="sym-1266876"></a>

## FD3D12CommandList::GraphicsCommandList6

Source/Runtime/D3D12RHI/Private/D3D12CommandList.h, строка 250 · function

```
auto FD3D12CommandList::GraphicsCommandList6()
```

Возвращает результат BuildRValuePtr с аргументами &FInterfaces::GraphicsCommandList6. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 250–250

```
250 Возвращает BuildRValuePtr(&FInterfaces::GraphicsCommandList6)
```

<a id="sym-1266877"></a>

## FD3D12CommandList::GraphicsCommandList7

Source/Runtime/D3D12RHI/Private/D3D12CommandList.h, строка 253 · function

```
auto FD3D12CommandList::GraphicsCommandList7()
```

Возвращает результат BuildRValuePtr с аргументами &FInterfaces::GraphicsCommandList7. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 253–253

```
253 Возвращает BuildRValuePtr(&FInterfaces::GraphicsCommandList7)
```

<a id="sym-1266878"></a>

## FD3D12CommandList::GraphicsCommandList8

Source/Runtime/D3D12RHI/Private/D3D12CommandList.h, строка 256 · function

```
auto FD3D12CommandList::GraphicsCommandList8()
```

Возвращает результат BuildRValuePtr с аргументами &FInterfaces::GraphicsCommandList8. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 256–256

```
256 Возвращает BuildRValuePtr(&FInterfaces::GraphicsCommandList8)
```

<a id="sym-1266879"></a>

## FD3D12CommandList::GraphicsCommandList9

Source/Runtime/D3D12RHI/Private/D3D12CommandList.h, строка 259 · function

```
auto FD3D12CommandList::GraphicsCommandList9()
```

Возвращает результат BuildRValuePtr с аргументами &FInterfaces::GraphicsCommandList9. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 259–259

```
259 Возвращает BuildRValuePtr(&FInterfaces::GraphicsCommandList9)
```

<a id="sym-1266880"></a>

## FD3D12CommandList::GraphicsCommandList10

Source/Runtime/D3D12RHI/Private/D3D12CommandList.h, строка 262 · function

```
auto FD3D12CommandList::GraphicsCommandList10()
```

Возвращает результат BuildRValuePtr с аргументами &FInterfaces::GraphicsCommandList10. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 262–262

```
262 Возвращает BuildRValuePtr(&FInterfaces::GraphicsCommandList10)
```

<a id="sym-1266881"></a>

## FD3D12CommandList::DebugCommandList

Source/Runtime/D3D12RHI/Private/D3D12CommandList.h, строка 266 · function

```
auto FD3D12CommandList::DebugCommandList()
```

Возвращает результат BuildRValuePtr с аргументами &FInterfaces::DebugCommandList . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 266–266

```
266 Возвращает BuildRValuePtr(&FInterfaces::DebugCommandList )
```

<a id="sym-1266882"></a>

## FD3D12CommandList::RayTracingCommandList

Source/Runtime/D3D12RHI/Private/D3D12CommandList.h, строка 269 · function

```
auto FD3D12CommandList::RayTracingCommandList()
```

Возвращает результат BuildRValuePtr с аргументами &FInterfaces::GraphicsCommandList4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 269–269

```
269 Возвращает BuildRValuePtr(&FInterfaces::GraphicsCommandList4)
```

<a id="sym-1266883"></a>

## FD3D12CommandList::AftermathHandle

Source/Runtime/D3D12RHI/Private/D3D12CommandList.h, строка 272 · function

```
auto FD3D12CommandList::AftermathHandle()
```

AST · строки 272–272

```
272 Возвращает Interfaces.AftermathHandle
```

<a id="sym-1266884"></a>

## FD3D12CommandList::WriteTimestamp

Source/Runtime/D3D12RHI/Private/D3D12CommandList.h, строка 276 · prototype

```
void FD3D12CommandList::WriteTimestamp(FD3D12QueryLocation const & Location,ED3D12QueryPosition Position)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266829)

<a id="sym-1266885"></a>

## FD3D12CommandList::FState::FState

Source/Runtime/D3D12RHI/Private/D3D12CommandList.h, строка 281 · prototype

```
FD3D12CommandList::FState::FState(FD3D12CommandAllocator * CommandAllocator,FD3D12QueryAllocator * TimestampAllocator,FD3D12QueryAllocator * PipelineStatsAllocator)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266830)

<a id="sym-1266886"></a>

## ValidateBoundShader

Source/Runtime/D3D12RHI/Private/D3D12Commands.cpp, строка 18 · function

```
void ValidateBoundShader(FD3D12StateCache & InStateCache,FRHIShader * InShaderRHI)
```

AST · строки 18–25

```
20 Ветка препроцессора — #if DO_CHECK
21   Объявляет — const EShaderFrequency ShaderFrequency = InShaderRHI->GetFrequency();
22   Объявляет — FRHIShader* CachedShader = InStateCache.GetShader(ShaderFrequency);
23   Вызывает ensureMsgf(CachedShader == InShaderRHI, TEXT("Parameters are being set for a %sShader which is not currently bound"), GetShaderFrequencyString(ShaderFrequency, false))
```

<a id="sym-1266887"></a>

## GetShaderData

Source/Runtime/D3D12RHI/Private/D3D12Commands.cpp, строка 27 · function

```
FD3D12ShaderData * GetShaderData(FRHIShader * InShaderRHI)
```

AST · строки 27–41

```
29 Выбор ветви — switch (InShaderRHI->GetFrequency())
31   Ветка SF_Vertex
31     Возвращает FD3D12DynamicRHI::ResourceCast(static_cast<FRHIVertexShader*>(InShaderRHI))
32   Ветка препроцессора — #if PLATFORM_SUPPORTS_MESH_SHADERS
33     Ветка SF_Mesh
33       Возвращает FD3D12DynamicRHI::ResourceCast(static_cast<FRHIMeshShader*>(InShaderRHI))
34     Ветка SF_Amplification
34       Возвращает FD3D12DynamicRHI::ResourceCast(static_cast<FRHIAmplificationShader*>(InShaderRHI))
36   Ветка SF_Pixel
36     Возвращает FD3D12DynamicRHI::ResourceCast(static_cast<FRHIPixelShader*>(InShaderRHI))
37   Ветка SF_Geometry
37     Возвращает FD3D12DynamicRHI::ResourceCast(static_cast<FRHIGeometryShader*>(InShaderRHI))
38   Ветка SF_Compute
38     Возвращает FD3D12DynamicRHI::ResourceCast(static_cast<FRHIComputeShader*>(InShaderRHI))
40 Возвращает nullptr
```

<a id="sym-1266888"></a>

## ValidateBoundUniformBuffer

Source/Runtime/D3D12RHI/Private/D3D12Commands.cpp, строка 43 · function

```
void ValidateBoundUniformBuffer(FD3D12UniformBuffer * InUniformBuffer,FRHIShader * InShaderRHI,uint32 InBufferIndex)
```

AST · строки 43–59

```
45 Ветка препроцессора — #if DO_CHECK
46   Объявляет — auto const& LayoutHashes = InShaderRHI->GetShaderResourceTable().ResourceTableLayoutHashes;
48   Если (InBufferIndex < (uint32)LayoutHashes.Num())
50     Объявляет — uint32 UniformBufferHash = InUniformBuffer->GetLayout().GetHash();
51     Объявляет — uint32 ShaderTableHash = LayoutHashes[InBufferIndex];
52     Вызывает ensureMsgf(ShaderTableHash == 0 || UniformBufferHash == ShaderTableHash, TEXT("Invalid uniform buffer %s bound on %sShader at index %d."), *(InUniformBuffer->GetLayout().GetDebugName()), GetShaderFrequencyString(InShaderRHI->GetFrequency(), false), InBufferIndex)
```

<a id="sym-1266889"></a>

## BindUniformBuffer

Source/Runtime/D3D12RHI/Private/D3D12Commands.cpp, строка 61 · function

```
void BindUniformBuffer(FD3D12CommandContext & Context,FRHIShader * Shader,EShaderFrequency ShaderFrequency,uint32 BufferIndex,FD3D12UniformBuffer * InBuffer)
```

AST · строки 61–69

```
63 Вызывает ValidateBoundUniformBuffer(InBuffer, Shader, BufferIndex)
65 Вызывает Context.StateCache.SetConstantsFromUniformBuffer(ShaderFrequency, BufferIndex, InBuffer)
67 Записывает в Context.BoundUniformBuffers[ShaderFrequency][BufferIndex] значение InBuffer
68 Обновляет Context.DirtyUniformBuffers[ShaderFrequency] операцией |= с (1 << BufferIndex)
```

<a id="sym-1266890"></a>

## FD3D12CommandContext::FlushPendingDescriptorUpdates

Source/Runtime/D3D12RHI/Private/D3D12Commands.cpp, строка 71 · function

```
void FD3D12CommandContext::FlushPendingDescriptorUpdates()
```

AST · строки 71–78

```
73 Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
75   Вызывает OpenIfNotAlready()
76   Вызывает GetParentDevice()->GetBindlessDescriptorManager().FlushPendingDescriptorUpdates(*this)
```

<a id="sym-1266891"></a>

## FD3D12CommandContext::SetExplicitDescriptorCache

Source/Runtime/D3D12RHI/Private/D3D12Commands.cpp, строка 80 · function

```
void FD3D12CommandContext::SetExplicitDescriptorCache(FD3D12ExplicitDescriptorCache & ExplicitDescriptorCache)
```

AST · строки 80–83

```
82 Вызывает StateCache.GetDescriptorCache()->SetExplicitDescriptorCache(ExplicitDescriptorCache)
```

<a id="sym-1266892"></a>

## FD3D12CommandContext::UnsetExplicitDescriptorCache

Source/Runtime/D3D12RHI/Private/D3D12Commands.cpp, строка 85 · function

```
void FD3D12CommandContext::UnsetExplicitDescriptorCache()
```

AST · строки 85–88

```
87 Вызывает StateCache.GetDescriptorCache()->UnsetExplicitDescriptorCache()
```

<a id="sym-1266893"></a>

## FD3D12CommandContext::RHISetStreamSource

Source/Runtime/D3D12RHI/Private/D3D12Commands.cpp, строка 91 · function

```
void FD3D12CommandContext::RHISetStreamSource(uint32 StreamIndex,FRHIBuffer * VertexBufferRHI,uint32 Offset)
```

AST · строки 91–96

```
93 Объявляет — FD3D12Buffer* VertexBuffer = RetrieveObject<FD3D12Buffer>(VertexBufferRHI);
95 Вызывает StateCache.SetStreamSource(VertexBuffer ? &VertexBuffer->ResourceLocation : nullptr, StreamIndex, Offset)
```

<a id="sym-1266894"></a>

## FD3D12CommandContext::SetupDispatch

Source/Runtime/D3D12RHI/Private/D3D12Commands.cpp, строка 98 · function

```
void FD3D12CommandContext::SetupDispatch(uint32 ThreadGroupCountX,uint32 ThreadGroupCountY,uint32 ThreadGroupCountZ)
```

AST · строки 98–106

```
100 Вызывает FlushPendingDescriptorUpdates()
102 Вызывает CommitComputeShaderConstants()
103 Вызывает CommitComputeResourceTables()
105 Вызывает StateCache.ApplyState(GetPipeline(), ED3D12PipelineType::Compute)
```

<a id="sym-1266895"></a>

## FD3D12CommandContext::SetupIndirectArgument

Source/Runtime/D3D12RHI/Private/D3D12Commands.cpp, строка 108 · function

```
FD3D12ResourceLocation & FD3D12CommandContext::SetupIndirectArgument(FRHIBuffer * ArgumentBufferRHI,D3D12_RESOURCE_STATES ExtraStates)
```

Границы Ctags · строки 108–118

```
110 Объявляет — FD3D12ResourceLocation& ArgumentBufferLocation = RetrieveObject<FD3D12Buffer>(ArgumentBufferRHI)->ResourceLocation;
113 Вызывает FlushResourceBarriers()
115 Вызывает UpdateResidency(ArgumentBufferLocation.GetResource())
117 Возвращает ArgumentBufferLocation
```

<a id="sym-1266896"></a>

## FD3D12CommandContext::PostGpuEvent

Source/Runtime/D3D12RHI/Private/D3D12Commands.cpp, строка 120 · function

```
void FD3D12CommandContext::PostGpuEvent()
```

AST · строки 120–132

```
122 Ветка препроцессора — #if D3D12RHI_IDLE_AFTER_EVERY_GPU_EVENT
123   Вызывает AddGlobalBarrier( ED3D12Access::Common, ED3D12Access::Common)
128 Вызывает UnsetExplicitDescriptorCache()
130 Вызывает ConditionalSplitCommandList()
131 Вызывает DEBUG_EXECUTE_COMMAND_LIST(this)
```

<a id="sym-1266897"></a>

## FD3D12CommandContext::RHIDispatchComputeShader

Source/Runtime/D3D12RHI/Private/D3D12Commands.cpp, строка 134 · function

```
void FD3D12CommandContext::RHIDispatchComputeShader(uint32 ThreadGroupCountX,uint32 ThreadGroupCountY,uint32 ThreadGroupCountZ)
```

AST · строки 134–143

```
136 Вызывает RHI_DISPATCH_CALL_INC()
138 Вызывает SetupDispatch(ThreadGroupCountX, ThreadGroupCountY, ThreadGroupCountZ)
140 Вызывает GraphicsCommandList()->Dispatch(ThreadGroupCountX, ThreadGroupCountY, ThreadGroupCountZ)
142 Вызывает PostGpuEvent()
```

<a id="sym-1266898"></a>

## FD3D12CommandContext::RHIDispatchIndirectComputeShader

Source/Runtime/D3D12RHI/Private/D3D12Commands.cpp, строка 145 · function

```
void FD3D12CommandContext::RHIDispatchIndirectComputeShader(FRHIBuffer * ArgumentBufferRHI,uint32 ArgumentOffset)
```

AST · строки 145–168

```
147 Вызывает RHI_DISPATCH_CALL_INC()
149 Вызывает SetupDispatch(1, 1, 1)
151 Объявляет — FD3D12ResourceLocation& ArgumentBufferLocation = SetupIndirectArgument(ArgumentBufferRHI, D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE);
153 Объявляет — FD3D12Adapter* Adapter = GetParentDevice()->GetParentAdapter();
154 Объявляет — ID3D12CommandSignature* CommandSignature = IsAsyncComputeContext() ? Adapter->GetDispatchIndirectComputeCommandSignature() : Adapter->GetDispatchIndirectGraphicsCommandSignature();
158 Вызывает GraphicsCommandList()->ExecuteIndirect( CommandSignature, 1, ArgumentBufferLocation.GetResource()->GetResource(), ArgumentBufferLocation.GetOffsetFromBaseOfResource() + ArgumentOffset, NULL, 0 )
167 Вызывает PostGpuEvent()
```

<a id="sym-1266899"></a>

## FD3D12CommandContext::RHIBeginTransitions

Source/Runtime/D3D12RHI/Private/D3D12Commands.cpp, строка 170 · function

```
void FD3D12CommandContext::RHIBeginTransitions(TArrayView<const FRHITransition * > Transitions)
```

Передаёт управление Barriers->BeginTransitions с аргументами *this, Transitions. Сам вызов записан как отдельная инструкция.

AST · строки 170–173

```
172 Вызывает Barriers->BeginTransitions(*this, Transitions)
```

<a id="sym-1266900"></a>

## FD3D12CommandContext::RHIEndTransitions

Source/Runtime/D3D12RHI/Private/D3D12Commands.cpp, строка 175 · function

```
void FD3D12CommandContext::RHIEndTransitions(TArrayView<const FRHITransition * > Transitions)
```

Передаёт управление Barriers->EndTransitions с аргументами *this, Transitions. Сам вызов записан как отдельная инструкция.

AST · строки 175–178

```
177 Вызывает Barriers->EndTransitions(*this, Transitions)
```

<a id="sym-1266901"></a>

## FD3D12CommandContext::RHISetStaticUniformBuffers

Source/Runtime/D3D12RHI/Private/D3D12Commands.cpp, строка 180 · function

```
void FD3D12CommandContext::RHISetStaticUniformBuffers(const FUniformBufferStaticBindings & InUniformBuffers)
```

AST · строки 180–207

```
182 Вызывает FMemory::Memzero(StaticUniformBuffers.GetData(), StaticUniformBuffers.Num() * sizeof(FRHIUniformBuffer*))
184 Если (const FRHIShaderBindingLayout* Layout = InUniformBuffers.GetShaderBindingLayout())
186   Вызывает check(InUniformBuffers.GetUniformBufferCount() == Layout->GetNumUniformBufferEntries())
188   Цикл — for (int32 Index = 0; Index < InUniformBuffers.GetUniformBufferCount(); ++Index)
190     Записывает в StaticUniformBuffers[Index] значение InUniformBuffers.GetUniformBuffer(Index)
191     Вызывает checkf(StaticUniformBuffers[Index], TEXT("Static uniform buffer at index %d is referenced in the shader binding layout but is not provided"), Index)
194   Записывает в ShaderBindinglayout значение Layout
196 Иначе
198   Цикл — for (int32 Index = 0; Index < InUniformBuffers.GetUniformBufferCount(); ++Index)
200     Объявляет — FUniformBufferStaticSlot Slot = InUniformBuffers.GetSlot(Index);
201     Записывает в StaticUniformBuffers[Slot] значение InUniformBuffers.GetUniformBuffer(Index)
204   Записывает в ShaderBindinglayout значение nullptr
```

<a id="sym-1266902"></a>

## FD3D12CommandContext::RHISetStaticUniformBuffer

Source/Runtime/D3D12RHI/Private/D3D12Commands.cpp, строка 209 · function

```
void FD3D12CommandContext::RHISetStaticUniformBuffer(FUniformBufferStaticSlot InSlot,FRHIUniformBuffer * InBuffer)
```

AST · строки 209–212

```
211 Записывает в StaticUniformBuffers[InSlot] значение InBuffer
```

<a id="sym-1266903"></a>

## FD3D12CommandContext::RHICopyToStagingBuffer

Source/Runtime/D3D12RHI/Private/D3D12Commands.cpp, строка 214 · function

```
void FD3D12CommandContext::RHICopyToStagingBuffer(FRHIBuffer * SourceBufferRHI,FRHIStagingBuffer * StagingBufferRHI,uint32 Offset,uint32 NumBytes)
```

AST · строки 214–289

```
216 Вызывает SCOPE_CYCLE_COUNTER(STAT_D3D12CopyToStagingBufferTime)
218 Объявляет — const static FLazyName RHIStagingBufferName(TEXT("FRHIStagingBuffer"));
219 Вызывает UE_TRACE_METADATA_SCOPE_ASSET_FNAME(SourceBufferRHI->GetName(), RHIStagingBufferName, SourceBufferRHI->GetOwnerName())
221 Объявляет — FD3D12StagingBuffer* StagingBuffer = FD3D12DynamicRHI::ResourceCast(StagingBufferRHI);
222 Вызывает check(StagingBuffer)
223 Вызывает ensureMsgf(!StagingBuffer->bIsLocked, TEXT("Attempting to Copy to a locked staging buffer. This may have undefined behavior"))
225 Объявляет — FD3D12Buffer* VertexBuffer = RetrieveObject<FD3D12Buffer>(SourceBufferRHI);
226 Вызывает check(VertexBuffer)
229 Если (!StagingBuffer->ResourceLocation.IsValid() || StagingBuffer->ShadowBufferSize < NumBytes)
231   Вызывает StagingBuffer->SafeRelease()
234   Объявляет — uint32 AllocationAlignment = 16;
235   Объявляет — const D3D12_RESOURCE_DESC BufferDesc = CD3DX12_RESOURCE_DESC::Buffer(NumBytes, D3D12_RESOURCE_FLAG_NONE);
236   Вызывает GetParentDevice()->GetDefaultBufferAllocator().AllocDefaultResource( D3D12_HEAP_TYPE_READBACK, BufferDesc, BUF_None, ED3D12ResourceStateMode::SingleState, ED3D12Access::CopyDest, StagingBuffer->ResourceLocation, AllocationAlignment, TEXT("StagedRead"))
245   Вызывает check(StagingBuffer->ResourceLocation.GetSize() == NumBytes)
246   Записывает в StagingBuffer->ShadowBufferSize значение NumBytes
252 Объявляет — FD3D12Resource* pSourceResource = VertexBuffer->ResourceLocation.GetResource();
253 Объявляет — D3D12_RESOURCE_DESC const& SourceBufferDesc = pSourceResource->GetDesc();
254 Объявляет — uint32 SourceOffset = VertexBuffer->ResourceLocation.GetOffsetFromBaseOfResource();
256 Объявляет — FD3D12Resource* pDestResource = StagingBuffer->ResourceLocation.GetResource();
257 Объявляет — D3D12_RESOURCE_DESC const& DestBufferDesc = pDestResource->GetDesc();
258 Объявляет — uint32 DestOffset = StagingBuffer->ResourceLocation.GetOffsetFromBaseOfResource();
260 Вызывает FlushResourceBarriers()
262 Ветка препроцессора — #if D3D12_RHI_RAYTRACING
264   Объявляет — bool bRayTracingAccellerationStruct = ((pSourceResource->RequiresResourceStateTracking() == false) && (pSourceResource->GetDesc().Flags & D3D12_RESOURCE_FLAG_RAYTRACING_ACCELERATION_STRUCTURE));
265   Ветка препроцессора — #else
266     Объявляет — bool bRayTracingAccellerationStruct = false;
269 Если (bRayTracingAccellerationStruct)
271   Вызывает UE_LOGF(LogD3D12RHI, Warning, "RHICopyToStagingBuffer cannot be used on the RayTracing Accelleration structure %ls", *SourceBufferRHI->GetName().GetPlainNameString())
273 Иначе
275   Вызывает CopyBufferRegionChecked( pDestResource->GetResource(), pDestResource->GetName(), DestOffset, pSourceResource->GetResource(), pSourceResource->GetName(), Offset + SourceOffset, NumBytes )
284 Вызывает UpdateResidency(pDestResource)
285 Вызывает UpdateResidency(pSourceResource)
287 Вызывает ConditionalSplitCommandList()
```

<a id="sym-1266904"></a>

## FD3D12CommandContext::RHISetViewport

Source/Runtime/D3D12RHI/Private/D3D12Commands.cpp, строка 291 · function

```
void FD3D12CommandContext::RHISetViewport(float MinX,float MinY,float MinZ,float MaxX,float MaxY,float MaxZ)
```

AST · строки 291–307

```
294 Вызывает check(MinX <= (uint32)D3D12_VIEWPORT_BOUNDS_MAX)
295 Вызывает check(MinY <= (uint32)D3D12_VIEWPORT_BOUNDS_MAX)
296 Вызывает check(MaxX <= (uint32)D3D12_VIEWPORT_BOUNDS_MAX)
297 Вызывает check(MaxY <= (uint32)D3D12_VIEWPORT_BOUNDS_MAX)
299 Объявляет — D3D12_VIEWPORT Viewport = { MinX, MinY, (MaxX - MinX), (MaxY - MinY), MinZ, MaxZ };
301 Если (Viewport.Width > 0 && Viewport.Height > 0)
304   Вызывает StateCache.SetViewport(Viewport)
305   Вызывает RHISetScissorRect(true, FMath::RoundToZero(MinX), FMath::RoundToZero(MinY), FMath::RoundFromZero(MaxX), FMath::RoundFromZero(MaxY))
```

<a id="sym-1266905"></a>

## FD3D12CommandContext::RHISetStereoViewport

Source/Runtime/D3D12RHI/Private/D3D12Commands.cpp, строка 309 · function

```
void FD3D12CommandContext::RHISetStereoViewport(float LeftMinX,float RightMinX,float LeftMinY,float RightMinY,float MinZ,float LeftMaxX,float RightMaxX,float LeftMaxY,float RightMaxY,float MaxZ)
```

AST · строки 309–337

```
312 Объявляет — D3D12_VIEWPORT Viewports[2] = {};
314 Записывает в Viewports[0].TopLeftX значение FMath::FloorToInt(LeftMinX)
315 Записывает в Viewports[0].TopLeftY значение FMath::FloorToInt(LeftMinY)
316 Записывает в Viewports[0].Width значение FMath::CeilToInt(LeftMaxX - LeftMinX)
317 Записывает в Viewports[0].Height значение FMath::CeilToInt(LeftMaxY - LeftMinY)
318 Записывает в Viewports[0].MinDepth значение MinZ
319 Записывает в Viewports[0].MaxDepth значение MaxZ
321 Записывает в Viewports[1].TopLeftX значение FMath::FloorToInt(RightMinX)
322 Записывает в Viewports[1].TopLeftY значение FMath::FloorToInt(RightMinY)
323 Записывает в Viewports[1].Width значение FMath::CeilToInt(RightMaxX - RightMinX)
324 Записывает в Viewports[1].Height значение FMath::CeilToInt(RightMaxY - RightMinY)
325 Записывает в Viewports[1].MinDepth значение MinZ
326 Записывает в Viewports[1].MaxDepth значение MaxZ
328 Объявляет — D3D12_RECT ScissorRects[2] = { { Viewports[0].TopLeftX, Viewports[0].TopLeftY, Viewports[0].TopLeftX + Viewports[0].Width, Viewports[0].TopLeftY + Viewports[0].Height }, { Viewports[1].TopLeftX, Viewports[1].TopLeftY, Viewports[1].TopLeftX + Viewports[1].Width, Viewports[1].TopLeftY + Viewports[1].Height } };
334 Вызывает StateCache.SetViewports(2, Viewports)
336 Вызывает StateCache.SetScissorRects(2, ScissorRects)
```

<a id="sym-1266906"></a>

## FD3D12CommandContext::RHISetScissorRect

Source/Runtime/D3D12RHI/Private/D3D12Commands.cpp, строка 339 · function

```
void FD3D12CommandContext::RHISetScissorRect(bool bEnable,uint32 MinX,uint32 MinY,uint32 MaxX,uint32 MaxY)
```

AST · строки 339–364

```
341 Объявляет — CD3DX12_RECT ScissorRect;
343 Если (bEnable)
345   Записывает в ScissorRect.left значение MinX
346   Записывает в ScissorRect.top значение MinY
347   Записывает в ScissorRect.right значение MaxX
348   Записывает в ScissorRect.bottom значение MaxY
350 Иначе
352   Объявляет — const D3D12_VIEWPORT& Viewport = StateCache.GetViewport();
353   Записывает в ScissorRect.left значение (LONG)Viewport.TopLeftX
354   Записывает в ScissorRect.top значение (LONG)Viewport.TopLeftY
355   Записывает в ScissorRect.right значение (LONG)Viewport.TopLeftX + (LONG)Viewport.Width
356   Записывает в ScissorRect.bottom значение (LONG)Viewport.TopLeftY + (LONG)Viewport.Height
360 Записывает в ScissorRect.left значение FMath::Max(0, ScissorRect.left)
361 Записывает в ScissorRect.top значение FMath::Max(0, ScissorRect.top)
363 Вызывает StateCache.SetScissorRect(ScissorRect)
```

<a id="sym-1266907"></a>

## ApplyStaticUniformBuffersOnContext

Source/Runtime/D3D12RHI/Private/D3D12Commands.cpp, строка 366 · function

```
void ApplyStaticUniformBuffersOnContext(FD3D12CommandContext & Context,FRHIShader * Shader)
```

AST · строки 366–382

```
368 Если (Shader)
370   Объявляет — const uint32 GpuIndex = Context.GetGPUIndex();
371   Объявляет — const EShaderFrequency ShaderFrequency = Shader->GetFrequency();
373   Вызывает UE::RHICore::ApplyStaticUniformBuffers( Shader, Context.GetStaticUniformBuffers(), [&Context, Shader, ShaderFrequency, GpuIndex](int32 BufferIndex, FRHIUniformBuffer* Buffer) { BindUniformBuffer(Context, Shader, ShaderFrequency, BufferIndex, FD3D12CommandContext::RetrieveObject<FD3D12UniformBuffer>(Buffer, GpuIndex)); } )
```

<a id="sym-1266908"></a>

## ApplyStaticUniformBuffersOnContext::__anon55d332730102

Source/Runtime/D3D12RHI/Private/D3D12Commands.cpp, строка 377 · function

```
ApplyStaticUniformBuffersOnContext::__anon55d332730102(int32 BufferIndex, FRHIUniformBuffer* Buffer)
```

Лямбда AST · строки 377–379

```
376 Захват лямбды — [&Context, Shader, ShaderFrequency, GpuIndex]
378 Вызывает BindUniformBuffer(Context, Shader, ShaderFrequency, BufferIndex, FD3D12CommandContext::RetrieveObject<FD3D12UniformBuffer>(Buffer, GpuIndex))
```

<a id="sym-1266909"></a>

## FD3D12CommandContext::RHISetGraphicsPipelineState

Source/Runtime/D3D12RHI/Private/D3D12Commands.cpp, строка 384 · function

```
void FD3D12CommandContext::RHISetGraphicsPipelineState(FRHIGraphicsPipelineState * GraphicsState,uint32 StencilRef,bool bApplyAdditionalState)
```

AST · строки 384–429

```
386 Объявляет — FD3D12GraphicsPipelineState* GraphicsPipelineState = FD3D12DynamicRHI::ResourceCast(GraphicsState);
390 Цикл — for (int32 Index = 0; Index < SF_NumGraphicsFrequencies; Index++)
392   Вызывает StageConstantBuffers[Index].Reset()
396 Записывает в bDiscardSharedGraphicsConstants значение true
398 Если (!GraphicsPipelineState->PipelineStateInitializer.bDepthBounds)
400   Вызывает StateCache.SetDepthBounds(0.0f, 1.0f)
403 Если (GRHISupportsPipelineVariableRateShading)
405   Если (GraphicsPipelineState->PipelineStateInitializer.bAllowVariableRateShading)
407     Вызывает StateCache.SetShadingRate(GraphicsPipelineState->PipelineStateInitializer.ShadingRate, VRSRB_Passthrough, VRSRB_Max)
409   Иначе
412     Вызывает StateCache.SetShadingRate(EVRSShadingRate::VRSSR_1x1, VRSRB_Passthrough, VRSRB_Passthrough)
416 Вызывает GraphicsPipelineState->FrameCounter.Set(GetFrameFenceCounter())
418 Вызывает StateCache.SetGraphicsPipelineState(GraphicsPipelineState)
419 Вызывает StateCache.SetStencilRef(StencilRef)
421 Если (bApplyAdditionalState)
423   Вызывает ApplyStaticUniformBuffersOnContext(*this, GraphicsPipelineState->GetVertexShader())
424   Вызывает ApplyStaticUniformBuffersOnContext(*this, GraphicsPipelineState->GetMeshShader())
425   Вызывает ApplyStaticUniformBuffersOnContext(*this, GraphicsPipelineState->GetAmplificationShader())
426   Вызывает ApplyStaticUniformBuffersOnContext(*this, GraphicsPipelineState->GetGeometryShader())
427   Вызывает ApplyStaticUniformBuffersOnContext(*this, GraphicsPipelineState->GetPixelShader())
```

<a id="sym-1266910"></a>

## FD3D12CommandContext::RHISetComputePipelineState

Source/Runtime/D3D12RHI/Private/D3D12Commands.cpp, строка 431 · function

```
void FD3D12CommandContext::RHISetComputePipelineState(FRHIComputePipelineState * ComputeState)
```

AST · строки 431–447

```
433 Ветка препроцессора — #if D3D12_RHI_RAYTRACING
434   Вызывает StateCache.TransitionComputeState(ED3D12PipelineType::Compute)
437 Объявляет — FD3D12ComputePipelineState* ComputePipelineState = FD3D12DynamicRHI::ResourceCast(ComputeState);
439 Вызывает StageConstantBuffers[SF_Compute].Reset()
440 Записывает в bDiscardSharedComputeConstants значение true
442 Вызывает ComputePipelineState->FrameCounter.Set(GetFrameFenceCounter())
444 Вызывает StateCache.SetComputePipelineState(ComputePipelineState)
446 Вызывает ApplyStaticUniformBuffersOnContext(*this, FD3D12DynamicRHI::ResourceCast(ComputePipelineState->GetComputeShader()))
```

<a id="sym-1266911"></a>

## FD3D12CommandContext::SetUAVParameter

Source/Runtime/D3D12RHI/Private/D3D12Commands.cpp, строка 449 · function

```
void FD3D12CommandContext::SetUAVParameter(EShaderFrequency Frequency,uint32 UAVIndex,FD3D12UnorderedAccessView * UAV)
```

AST · строки 449–453

```
451 Вызывает ClearShaderResources(UAV, EShaderParameterTypeMask::SRVMask)
452 Вызывает StateCache.SetUAV(Frequency, UAVIndex, UAV)
```

<a id="sym-1266912"></a>

## FD3D12CommandContext::SetSRVParameter

Source/Runtime/D3D12RHI/Private/D3D12Commands.cpp, строка 455 · function

```
void FD3D12CommandContext::SetSRVParameter(EShaderFrequency Frequency,uint32 SRVIndex,FD3D12ShaderResourceView * SRV)
```

Передаёт управление StateCache.SetShaderResourceView с аргументами Frequency, SRV, SRVIndex. Сам вызов записан как отдельная инструкция.

AST · строки 455–458

```
457 Вызывает StateCache.SetShaderResourceView(Frequency, SRV, SRVIndex)
```

<a id="sym-1266913"></a>

## FD3D12ResourceBinder::FD3D12ResourceBinder

Source/Runtime/D3D12RHI/Private/D3D12Commands.cpp, строка 471 · function

```
FD3D12ResourceBinder::FD3D12ResourceBinder(FD3D12CommandContext & InContext,EShaderFrequency InFrequency,const FD3D12ShaderData * ShaderData)
```

AST · строки 471–481

```
472 Инициализирует — : Context(InContext) , ConstantBuffer(InContext.StageConstantBuffers[InFrequency]) , GpuIndex(InContext.GetGPUIndex()) , Frequency(InFrequency) #if PLATFORM_SUPPORTS_BINDLESS_RENDERING , bBindlessResources(EnumHasAnyFlags(ShaderData->ResourceCounts.UsageFlags, EShaderResourceUsageFlags::BindlessResources)) , bBindlessSamplers(EnumHasAnyFlags(ShaderData->ResourceCounts.UsageFlags, EShaderResourceUsageFlags::BindlessSamplers))
480 Пустое тело функции.
```

<a id="sym-1266914"></a>

## FD3D12ResourceBinder::SetParameter

Source/Runtime/D3D12RHI/Private/D3D12Commands.cpp, строка 483 · function

```
void FD3D12ResourceBinder::SetParameter(uint32 BufferIndex,uint32 BaseIndex,uint32 NumBytes,const uint8 * NewValue)
```

AST · строки 483–487

```
485 Вызывает checkSlow(BufferIndex == 0)
486 Вызывает ConstantBuffer.UpdateConstant(NewValue, BaseIndex, NumBytes)
```

<a id="sym-1266915"></a>

## FD3D12ResourceBinder::SetBindlessHandle

Source/Runtime/D3D12RHI/Private/D3D12Commands.cpp, строка 490 · function

```
void FD3D12ResourceBinder::SetBindlessHandle(const FRHIDescriptorHandle & Handle,uint32 Offset)
```

AST · строки 490–497

```
492 Если (Handle.IsValid())
494   Объявляет — const uint32 BindlessIndex = Handle.GetIndex();
495   Вызывает SetParameter(0, Offset, 4, reinterpret_cast<const uint8*>(&BindlessIndex))
```

<a id="sym-1266916"></a>

## FD3D12ResourceBinder::SetUAV

Source/Runtime/D3D12RHI/Private/D3D12Commands.cpp, строка 500 · function

```
void FD3D12ResourceBinder::SetUAV(FRHIUnorderedAccessView * InUnorderedAccessView,uint32 Index,bool bClearResources=false)
```

AST с фрагментами · строки 500–518

```
502 Объявляет — FD3D12UnorderedAccessView_RHI* D3D12UnorderedAccessView = FD3D12CommandContext::RetrieveObject<FD3D12UnorderedAccessView_RHI>(InUnorderedAccessView, GpuIndex);
503 Если (bClearResources)
505   Вызывает Context.ClearShaderResources(D3D12UnorderedAccessView, EShaderParameterTypeMask::SRVMask)
508 Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
509   Если (bBindlessResources)
511     Вызывает Context.StateCache.QueueBindlessUAV(Frequency, D3D12UnorderedAccessView)
513   Фрагмент с неоднозначным синтаксисом — else
516 Вызывает Context.StateCache.SetUAV(Frequency, Index, D3D12UnorderedAccessView)
```

<a id="sym-1266917"></a>

## FD3D12ResourceBinder::SetSRV

Source/Runtime/D3D12RHI/Private/D3D12Commands.cpp, строка 520 · function

```
void FD3D12ResourceBinder::SetSRV(FRHIShaderResourceView * InShaderResourceView,uint32 Index)
```

AST с фрагментами · строки 520–534

```
522 Объявляет — FD3D12ShaderResourceView_RHI* D3D12ShaderResourceView = FD3D12CommandContext::RetrieveObject<FD3D12ShaderResourceView_RHI>(InShaderResourceView, GpuIndex);
524 Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
525   Если (bBindlessResources)
527     Вызывает Context.StateCache.QueueBindlessSRV(Frequency, D3D12ShaderResourceView)
529   Фрагмент с неоднозначным синтаксисом — else
532 Вызывает Context.StateCache.SetShaderResourceView(Frequency, D3D12ShaderResourceView, Index)
```

<a id="sym-1266918"></a>

## FD3D12ResourceBinder::SetTexture

Source/Runtime/D3D12RHI/Private/D3D12Commands.cpp, строка 536 · function

```
void FD3D12ResourceBinder::SetTexture(FRHITexture * InTexture,uint32 Index)
```

AST с фрагментами · строки 536–551

```
538 Объявляет — FD3D12Texture* D3D12Texture = FD3D12CommandContext::RetrieveTexture(InTexture, GpuIndex);
539 Объявляет — FD3D12ShaderResourceView* D3D12ShaderResourceView = D3D12Texture ? D3D12Texture->GetShaderResourceView() : nullptr;
541 Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
542   Если (bBindlessResources)
544     Вызывает Context.StateCache.QueueBindlessSRV(Frequency, D3D12ShaderResourceView)
546   Фрагмент с неоднозначным синтаксисом — else
549 Вызывает Context.StateCache.SetShaderResourceView(Frequency, D3D12ShaderResourceView, Index)
```

<a id="sym-1266919"></a>

## FD3D12ResourceBinder::SetSampler

Source/Runtime/D3D12RHI/Private/D3D12Commands.cpp, строка 553 · function

```
void FD3D12ResourceBinder::SetSampler(FRHISamplerState * Sampler,uint32 Index)
```

AST с фрагментами · строки 553–567

```
555 Объявляет — FD3D12SamplerState* D3D12SamplerState = FD3D12CommandContext::RetrieveObject<FD3D12SamplerState>(Sampler, GpuIndex);
557 Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
558   Если (bBindlessSamplers)
562   Фрагмент с неоднозначным синтаксисом — else
565 Вызывает Context.StateCache.SetSamplerState(Frequency, D3D12SamplerState, Index)
```

<a id="sym-1266920"></a>

## FD3D12ResourceBinder::SetResourceCollection

Source/Runtime/D3D12RHI/Private/D3D12Commands.cpp, строка 570 · function

```
void FD3D12ResourceBinder::SetResourceCollection(FRHIResourceCollection * ResourceCollection,uint32 Index)
```

AST · строки 570–594

```
572 Если (bBindlessResources)
574   Если (FD3D12ResourceCollection* D3D12ResourceCollection = FD3D12CommandContext::RetrieveObject<FD3D12ResourceCollection>(ResourceCollection, GpuIndex))
576     Объявляет — FD3D12ShaderResourceView* D3D12ShaderResourceView = D3D12ResourceCollection->GetShaderResourceView();
577     Вызывает Context.StateCache.QueueBindlessSRV(Frequency, D3D12ShaderResourceView)
578     Вызывает Context.StateCache.QueueBindlessSRVs(Frequency, D3D12ResourceCollection->AllSrvs)
581     Перебор — for (FD3D12RHITextureReference* TextureReference : D3D12ResourceCollection->AllTextureReferences)
583       Если (FD3D12Texture* Texture = GetD3D12TextureFromRHITexture(TextureReference))
585         Вызывает Context.StateCache.QueueBindlessSRV(Frequency, Texture->GetShaderResourceView())
590 Иначе
592   Вызывает checkNoEntry()
```

<a id="sym-1266921"></a>

## FD3D12ResourceBinder::SetDescriptorRange

Source/Runtime/D3D12RHI/Private/D3D12Commands.cpp, строка 596 · function

```
void FD3D12ResourceBinder::SetDescriptorRange(FRHIDescriptorRange * DescriptorRange,uint32 Offset)
```

AST · строки 596–610

```
598 Если (bBindlessResources || bBindlessSamplers)
600   Если (FD3D12DescriptorRange* D3D12DescriptorRange = FD3D12CommandContext::RetrieveObject<FD3D12DescriptorRange>(DescriptorRange, GpuIndex))
602     Объявляет — FRHIDescriptorRangeShaderData ShaderData = D3D12DescriptorRange->GetShaderData();
603     Вызывает SetParameter(0, Offset, sizeof(ShaderData), reinterpret_cast<const uint8*>(&ShaderData))
606     Вызывает Context.StateCache.QueueBindlessSRVs(Frequency, D3D12DescriptorRange->AllSrvs)
607     Вызывает Context.StateCache.QueueBindlessUAVs(Frequency, D3D12DescriptorRange->AllUavs)
```

<a id="sym-1266922"></a>

## SetShaderParametersOnContext

Source/Runtime/D3D12RHI/Private/D3D12Commands.cpp, строка 614 · function

```
void SetShaderParametersOnContext(FD3D12CommandContext & Context,FRHIShader * Shader,EShaderFrequency ShaderFrequency,TArrayView<const uint8> InParametersData,TArrayView<const FRHIShaderParameter> InParameters,TArrayView<const FRHIShaderParameterResource> InResourceParameters,TArrayView<const FRHIShaderParameterResource> InBindlessParameters)
```

AST · строки 614–727

```
623 Объявляет — FD3D12ResourceBinder Binder(Context, ShaderFrequency, GetShaderData(Shader));
625 Перебор — for (const FRHIShaderParameter& Parameter : InParameters)
627   Вызывает Binder.SetParameter(Parameter.BufferIndex, Parameter.BaseIndex, Parameter.ByteSize, &InParametersData[Parameter.ByteOffset])
630 Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
631   Перебор — for (const FRHIShaderParameterResource& Parameter : InBindlessParameters)
633     Если (FRHIResource* Resource = Parameter.Resource)
635       Если (Parameter.Type == FRHIShaderParameterResource::EType::UniformBuffer)
637         Объявляет — FD3D12UniformBuffer* UniformBuffer = FD3D12CommandContext::RetrieveObject<FD3D12UniformBuffer>(Resource, Binder.GpuIndex);
638         Если (UniformBuffer->ResourceLocation.GetGPUVirtualAddress())
640           Вызывает Context.UpdateResidency(UniformBuffer->ResourceLocation.GetResource())
643         Вызывает UE::RHI::Private::SetAllUniformBufferResourcesForBindless(Binder, static_cast<FRHIUniformBuffer*>(Resource))
645       Иначе
645         Если (Parameter.Type == FRHIShaderParameterResource::EType::DescriptorRange)
647           Вызывает Binder.SetDescriptorRange(static_cast<FRHIDescriptorRange*>(Resource), Parameter.Index)
649         Иначе
651           Объявляет — FRHIDescriptorHandle Handle;
653           Выбор ветви — switch (Parameter.Type)
655             Ветка FRHIShaderParameterResource::EType::Texture
656               Записывает в Handle значение static_cast<FRHITexture*>(Resource)->GetDefaultBindlessHandle()
657               Вызывает Binder.SetTexture(static_cast<FRHITexture*>(Resource), Parameter.Index)
658               Выходит из ближайшего цикла или switch — break;
659             Ветка FRHIShaderParameterResource::EType::ResourceView
660               Записывает в Handle значение static_cast<FRHIShaderResourceView*>(Resource)->GetBindlessHandle()
661               Вызывает Binder.SetSRV(static_cast<FRHIShaderResourceView*>(Resource), Parameter.Index)
662               Выходит из ближайшего цикла или switch — break;
663             Ветка FRHIShaderParameterResource::EType::UnorderedAccessView
664               Записывает в Handle значение static_cast<FRHIUnorderedAccessView*>(Resource)->GetBindlessHandle()
665               Вызывает Binder.SetUAV(static_cast<FRHIUnorderedAccessView*>(Resource), Parameter.Index, true)
666               Выходит из ближайшего цикла или switch — break;
667             Ветка FRHIShaderParameterResource::EType::Sampler
668               Записывает в Handle значение static_cast<FRHISamplerState*>(Resource)->GetBindlessHandle()
669               Вызывает Binder.SetSampler(static_cast<FRHISamplerState*>(Resource), Parameter.Index)
670               Выходит из ближайшего цикла или switch — break;
671             Ветка FRHIShaderParameterResource::EType::ResourceCollection
672               Записывает в Handle значение static_cast<FRHIResourceCollection*>(Resource)->GetBindlessHandle()
673               Вызывает Binder.SetResourceCollection(static_cast<FRHIResourceCollection*>(Resource), Parameter.Index)
674               Выходит из ближайшего цикла или switch — break;
677           Вызывает checkf(Handle.IsValid(), TEXT("D3D12 resource did not provide a valid descriptor handle. Please validate that all D3D12 types can provide this or that the resource is still valid."))
678           Вызывает Binder.SetBindlessHandle(Handle, Parameter.Index)
684 Перебор — for (const FRHIShaderParameterResource& Parameter : InResourceParameters)
686   Если (Parameter.Type == FRHIShaderParameterResource::EType::UnorderedAccessView)
688     Если (D3D12DoesShaderFrequencySupportUAV(ShaderFrequency))
690       Вызывает Binder.SetUAV(static_cast<FRHIUnorderedAccessView*>(Parameter.Resource), Parameter.Index, true)
692     Иначе
694       Вызывает checkf(false, TEXT("UAV set on unsupported shader frequency: %s"), GetShaderFrequencyString(ShaderFrequency))
699 Перебор — for (const FRHIShaderParameterResource& Parameter : InResourceParameters)
701   Выбор ветви — switch (Parameter.Type)
703     Ветка FRHIShaderParameterResource::EType::Texture
704       Вызывает Binder.SetTexture(static_cast<FRHITexture*>(Parameter.Resource), Parameter.Index)
705       Выходит из ближайшего цикла или switch — break;
706     Ветка FRHIShaderParameterResource::EType::ResourceView
707       Вызывает Binder.SetSRV(static_cast<FRHIShaderResourceView*>(Parameter.Resource), Parameter.Index)
708       Выходит из ближайшего цикла или switch — break;
709     Ветка FRHIShaderParameterResource::EType::UnorderedAccessView
710       Выходит из ближайшего цикла или switch — break;
711     Ветка FRHIShaderParameterResource::EType::Sampler
712       Вызывает Binder.SetSampler(static_cast<FRHISamplerState*>(Parameter.Resource), Parameter.Index)
713       Выходит из ближайшего цикла или switch — break;
714     Ветка FRHIShaderParameterResource::EType::UniformBuffer
715       Вызывает BindUniformBuffer(Context, Shader, ShaderFrequency, Parameter.Index, FD3D12CommandContext::RetrieveObject<FD3D12UniformBuffer>(Parameter.Resource, Binder.GpuIndex))
716       Выходит из ближайшего цикла или switch — break;
717     Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
718       Ветка FRHIShaderParameterResource::EType::ResourceCollection
719         Вызывает Binder.SetResourceCollection(static_cast<FRHIResourceCollection*>(Parameter.Resource), Parameter.Index)
720         Выходит из ближайшего цикла или switch — break;
722     Ветка default
723       Вызывает checkf(false, TEXT("Unhandled resource type?"))
724       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1266923"></a>

## FD3D12CommandContext::RHISetShaderParameters

Source/Runtime/D3D12RHI/Private/D3D12Commands.cpp, строка 729 · function

```
void FD3D12CommandContext::RHISetShaderParameters(FRHIGraphicsShader * Shader,TArrayView<const uint8> InParametersData,TArrayView<const FRHIShaderParameter> InParameters,TArrayView<const FRHIShaderParameterResource> InResourceParameters,TArrayView<const FRHIShaderParameterResource> InBindlessParameters)
```

AST · строки 729–750

```
731 Объявляет — const EShaderFrequency ShaderFrequency = Shader->GetFrequency();
732 Если (IsValidGraphicsFrequency(ShaderFrequency))
734   Вызывает ValidateBoundShader(StateCache, Shader)
736   Вызывает SetShaderParametersOnContext( *this , Shader , ShaderFrequency , InParametersData , InParameters , InResourceParameters , InBindlessParameters )
746 Иначе
748   Вызывает checkf(0, TEXT("Unsupported FRHIGraphicsShader Type '%s'!"), GetShaderFrequencyString(ShaderFrequency, false))
```

<a id="sym-1266924"></a>

## FD3D12CommandContext::RHISetShaderParameters

Source/Runtime/D3D12RHI/Private/D3D12Commands.cpp, строка 752 · function

```
void FD3D12CommandContext::RHISetShaderParameters(FRHIComputeShader * Shader,TArrayView<const uint8> InParametersData,TArrayView<const FRHIShaderParameter> InParameters,TArrayView<const FRHIShaderParameterResource> InResourceParameters,TArrayView<const FRHIShaderParameterResource> InBindlessParameters)
```

Передаёт управление SetShaderParametersOnContext с аргументами  *this , Shader , SF_Compute , InParametersData , InParameters , InResourceParameters , InBindlessParameters . Сам вызов записан как отдельная инструкция.

AST · строки 752–765

```
756 Вызывает SetShaderParametersOnContext( *this , Shader , SF_Compute , InParametersData , InParameters , InResourceParameters , InBindlessParameters )
```

<a id="sym-1266925"></a>

## SetShaderUnbindsOnContext

Source/Runtime/D3D12RHI/Private/D3D12Commands.cpp, строка 767 · function

```
void SetShaderUnbindsOnContext(FD3D12CommandContext & Context,FRHIShader * Shader,EShaderFrequency ShaderFrequency,TConstArrayView<FRHIShaderParameterUnbind> InUnbinds)
```

AST · строки 767–795

```
773 Перебор — for (const FRHIShaderParameterUnbind& Unbind : InUnbinds)
775   Выбор ветви — switch (Unbind.Type)
777     Ветка FRHIShaderParameterUnbind::EType::ResourceView
778       Вызывает Context.StateCache.SetShaderResourceView(ShaderFrequency, nullptr, Unbind.Index)
779       Выходит из ближайшего цикла или switch — break;
780     Ветка FRHIShaderParameterUnbind::EType::UnorderedAccessView
781       Если (D3D12DoesShaderFrequencySupportUAV(ShaderFrequency))
783         Вызывает Context.StateCache.SetUAV(ShaderFrequency, Unbind.Index, nullptr)
785       Иначе
787         Вызывает checkf(false, TEXT("UAV set on unsupported shader frequency: %s"), GetShaderFrequencyString(ShaderFrequency))
789       Выходит из ближайшего цикла или switch — break;
790     Ветка default
791       Вызывает checkf(false, TEXT("Unhandled resource type?"))
792       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1266926"></a>

## FD3D12CommandContext::RHISetShaderUnbinds

Source/Runtime/D3D12RHI/Private/D3D12Commands.cpp, строка 797 · function

```
void FD3D12CommandContext::RHISetShaderUnbinds(FRHIGraphicsShader * Shader,TConstArrayView<FRHIShaderParameterUnbind> InUnbinds)
```

AST · строки 797–810

```
799 Объявляет — const EShaderFrequency ShaderFrequency = Shader->GetFrequency();
800 Если (IsValidGraphicsFrequency(ShaderFrequency))
802   Вызывает ValidateBoundShader(StateCache, Shader)
804   Вызывает SetShaderUnbindsOnContext(*this, Shader, ShaderFrequency, InUnbinds)
806 Иначе
808   Вызывает checkf(0, TEXT("Unsupported FRHIGraphicsShader Type '%s'!"), GetShaderFrequencyString(ShaderFrequency, false))
```

<a id="sym-1266927"></a>

## FD3D12CommandContext::RHISetShaderUnbinds

Source/Runtime/D3D12RHI/Private/D3D12Commands.cpp, строка 812 · function

```
void FD3D12CommandContext::RHISetShaderUnbinds(FRHIComputeShader * Shader,TConstArrayView<FRHIShaderParameterUnbind> InUnbinds)
```

Передаёт управление SetShaderUnbindsOnContext с аргументами *this, Shader, SF_Compute, InUnbinds. Сам вызов записан как отдельная инструкция.

AST · строки 812–817

```
816 Вызывает SetShaderUnbindsOnContext(*this, Shader, SF_Compute, InUnbinds)
```

<a id="sym-1266928"></a>

## FD3D12CommandContext::RHISetStencilRef

Source/Runtime/D3D12RHI/Private/D3D12Commands.cpp, строка 819 · function

```
void FD3D12CommandContext::RHISetStencilRef(uint32 StencilRef)
```

Передаёт управление StateCache.SetStencilRef с аргументами StencilRef. Сам вызов записан как отдельная инструкция.

AST · строки 819–822

```
821 Вызывает StateCache.SetStencilRef(StencilRef)
```

<a id="sym-1266929"></a>

## FD3D12CommandContext::RHISetBlendFactor

Source/Runtime/D3D12RHI/Private/D3D12Commands.cpp, строка 824 · function

```
void FD3D12CommandContext::RHISetBlendFactor(const FLinearColor & BlendFactor)
```

AST · строки 824–827

```
826 Вызывает StateCache.SetBlendFactor((const float*)&BlendFactor)
```

<a id="sym-1266930"></a>

## GetRenderTargetViewDesc

Source/Runtime/D3D12RHI/Private/D3D12Commands.cpp, строка 838 · function

```
FRTVDesc GetRenderTargetViewDesc(FD3D12RenderTargetView * RenderTargetView)
```

AST · строки 838–884

```
840 Объявляет — const D3D12_RENDER_TARGET_VIEW_DESC &TargetDesc = RenderTargetView->GetD3DDesc();
842 Объявляет — FD3D12Resource* BaseResource = RenderTargetView->GetResource();
843 Объявляет — uint32 MipIndex = 0;
844 Объявляет — FRTVDesc ret;
845 Вызывает memset(&ret, 0, sizeof(ret))
847 Выбор ветви — switch (TargetDesc.ViewDimension)
849   Ветка D3D12_RTV_DIMENSION_TEXTURE2D
850   Ветка D3D12_RTV_DIMENSION_TEXTURE2DMS
851   Ветка D3D12_RTV_DIMENSION_TEXTURE2DARRAY
852   Ветка D3D12_RTV_DIMENSION_TEXTURE2DMSARRAY
854     Объявляет — D3D12_RESOURCE_DESC const& Desc = BaseResource->GetDesc();
855     Записывает в ret.Width значение (uint32)Desc.Width
856     Записывает в ret.Height значение Desc.Height
857     Записывает в ret.SampleDesc значение Desc.SampleDesc
858     Если (TargetDesc.ViewDimension == D3D12_RTV_DIMENSION_TEXTURE2D || TargetDesc.ViewDimension == D3D12_RTV_DIMENSION_TEXTURE2DARRAY)
861       Записывает в MipIndex значение TargetDesc.Texture2D.MipSlice
863     Выходит из ближайшего цикла или switch — break;
865   Ветка D3D12_RTV_DIMENSION_TEXTURE3D
867     Объявляет — D3D12_RESOURCE_DESC const& Desc = BaseResource->GetDesc();
868     Записывает в ret.Width значение (uint32)Desc.Width
869     Записывает в ret.Height значение Desc.Height
870     Записывает в ret.SampleDesc.Count значение 1
871     Записывает в ret.SampleDesc.Quality значение 0
872     Записывает в MipIndex значение TargetDesc.Texture3D.MipSlice
873     Выходит из ближайшего цикла или switch — break;
875   Ветка default
878     Вызывает checkNoEntry()
881 Обновляет ret.Width операцией >>= с MipIndex
882 Обновляет ret.Height операцией >>= с MipIndex
883 Возвращает ret
```

<a id="sym-1266931"></a>

## FD3D12CommandContext::SetRenderTargets

Source/Runtime/D3D12RHI/Private/D3D12Commands.cpp, строка 886 · function

```
void FD3D12CommandContext::SetRenderTargets(uint32 NewNumSimultaneousRenderTargets,const FRHIRenderTargetView * NewRenderTargetsRHI,const FRHIDepthRenderTargetView * NewDepthStencilTargetRHI)
```

AST · строки 886–945

```
892 Объявляет — FD3D12Texture* NewDepthStencilTarget = NewDepthStencilTargetRHI ? RetrieveTexture(NewDepthStencilTargetRHI->Texture) : nullptr;
894 Вызывает check(NewNumSimultaneousRenderTargets <= MaxSimultaneousRenderTargets)
897 Объявляет — FD3D12DepthStencilView* DepthStencilView = nullptr;
898 Если (NewDepthStencilTarget)
900   Вызывает check(NewDepthStencilTargetRHI)
901   Записывает в DepthStencilView значение NewDepthStencilTarget->GetDepthStencilView(NewDepthStencilTargetRHI->GetDepthStencilAccess())
904   Вызывает ClearShaderResources(NewDepthStencilTarget, EShaderParameterTypeMask::SRVMask | EShaderParameterTypeMask::UAVMask)
908 Объявляет — FD3D12RenderTargetView* NewRenderTargetViews[MaxSimultaneousRenderTargets];
909 Цикл — for (uint32 RenderTargetIndex = 0;RenderTargetIndex < MaxSimultaneousRenderTargets;++RenderTargetIndex)
911   Объявляет — FD3D12RenderTargetView* RenderTargetView = NULL;
912   Если (RenderTargetIndex < NewNumSimultaneousRenderTargets && NewRenderTargetsRHI[RenderTargetIndex].Texture != nullptr)
914     Объявляет — int32 RTMipIndex = NewRenderTargetsRHI[RenderTargetIndex].MipIndex;
915     Объявляет — int32 RTSliceIndex = NewRenderTargetsRHI[RenderTargetIndex].ArraySliceIndex;
916     Объявляет — FD3D12Texture* NewRenderTarget = RetrieveTexture(NewRenderTargetsRHI[RenderTargetIndex].Texture);
917     Записывает в RenderTargetView значение NewRenderTarget->GetRenderTargetView(RTMipIndex, RTSliceIndex)
919     Вызывает ensureMsgf(RenderTargetView, TEXT("Texture being set as render target has no RTV"))
922     Вызывает ClearShaderResources(NewRenderTarget, EShaderParameterTypeMask::SRVMask | EShaderParameterTypeMask::UAVMask)
925   Записывает в NewRenderTargetViews[RenderTargetIndex] значение RenderTargetView
928 Вызывает StateCache.SetRenderTargets(NewNumSimultaneousRenderTargets, NewRenderTargetViews, DepthStencilView)
929 Вызывает StateCache.ClearUAVs(SF_Pixel)
932 Если (NewRenderTargetViews[0])
935   Вызывает check(0 < NewNumSimultaneousRenderTargets && NewRenderTargetsRHI[0].Texture != nullptr)
936   Объявляет — FRTVDesc RTTDesc = GetRenderTargetViewDesc(NewRenderTargetViews[0]);
937   Вызывает RHISetViewport(0.0f, 0.0f, 0.0f, (float)RTTDesc.Width, (float)RTTDesc.Height, 1.0f)
939 Иначе
939   Если (DepthStencilView)
941     Объявляет — FD3D12Resource* DepthTargetTexture = DepthStencilView->GetResource();
942     Объявляет — D3D12_RESOURCE_DESC const& DTTDesc = DepthTargetTexture->GetDesc();
943     Вызывает RHISetViewport(0.0f, 0.0f, 0.0f, (float)DTTDesc.Width, (float)DTTDesc.Height, 1.0f)
```

<a id="sym-1266932"></a>

## ConvertShadingRateCombiner

Source/Runtime/D3D12RHI/Private/D3D12Commands.cpp, строка 948 · function

```
D3D12_SHADING_RATE_COMBINER ConvertShadingRateCombiner(EVRSRateCombiner InCombiner)
```

AST · строки 948–964

```
950 Выбор ветви — switch (InCombiner)
952   Ветка VRSRB_Override
953     Возвращает D3D12_SHADING_RATE_COMBINER_OVERRIDE
954   Ветка VRSRB_Min
955     Возвращает D3D12_SHADING_RATE_COMBINER_MIN
956   Ветка VRSRB_Max
957     Возвращает D3D12_SHADING_RATE_COMBINER_MAX
958   Ветка VRSRB_Sum
959     Возвращает D3D12_SHADING_RATE_COMBINER_SUM
960   Ветка VRSRB_Passthrough
961   Ветка default
962     Возвращает D3D12_SHADING_RATE_COMBINER_PASSTHROUGH
```

<a id="sym-1266933"></a>

## FD3D12CommandContext::SetRenderTargetsAndClear

Source/Runtime/D3D12RHI/Private/D3D12Commands.cpp, строка 967 · function

```
void FD3D12CommandContext::SetRenderTargetsAndClear(const FRHISetRenderTargetsInfo & RenderTargetsInfo)
```

AST · строки 967–1028

```
969 Вызывает this->SetRenderTargets(RenderTargetsInfo.NumColorRenderTargets, RenderTargetsInfo.ColorRenderTarget, &RenderTargetsInfo.DepthStencilRenderTarget)
973 Объявляет — FD3D12RenderTargetView* RenderTargetViews[MaxSimultaneousRenderTargets];
974 Объявляет — FD3D12DepthStencilView* DSView = nullptr;
975 Объявляет — uint32 NumSimultaneousRTs = 0;
976 Вызывает StateCache.GetRenderTargets(RenderTargetViews, &NumSimultaneousRTs, &DSView)
977 Объявляет — FD3D12BoundRenderTargets BoundRenderTargets(RenderTargetViews, NumSimultaneousRTs, DSView);
978 Объявляет — FD3D12DepthStencilView* DepthStencilView = BoundRenderTargets.GetDepthStencilView();
980 Если (RenderTargetsInfo.bClearColor || RenderTargetsInfo.bClearStencil || RenderTargetsInfo.bClearDepth)
982   Объявляет — FLinearColor ClearColors[MaxSimultaneousRenderTargets];
983   Объявляет — bool bClearColorArray[MaxSimultaneousRenderTargets];
984   Объявляет — float DepthClear = 0.0;
985   Объявляет — uint32 StencilClear = 0;
987   Если (RenderTargetsInfo.bClearColor)
989     Цикл — for (int32 i = 0; i < RenderTargetsInfo.NumColorRenderTargets; ++i)
991       Если (RenderTargetsInfo.ColorRenderTarget[i].Texture != nullptr)
993         Объявляет — const FClearValueBinding& ClearValue = RenderTargetsInfo.ColorRenderTarget[i].Texture->GetClearBinding();
994         Вызывает checkf(ClearValue.ColorBinding == EClearBinding::EColorBound, TEXT("Texture: %s does not have a color bound for fast clears"), *RenderTargetsInfo.ColorRenderTarget[i].Texture->GetName().GetPlainNameString())
995         Записывает в ClearColors[i] значение ClearValue.GetClearColor()
997       Иначе
999         Записывает в ClearColors[i] значение FLinearColor(ForceInitToZero)
1001       Записывает в bClearColorArray[i] значение RenderTargetsInfo.ColorRenderTarget[i].LoadAction == ERenderTargetLoadAction::EClear
1004   Если (RenderTargetsInfo.bClearDepth || RenderTargetsInfo.bClearStencil)
1006     Объявляет — const FClearValueBinding& ClearValue = RenderTargetsInfo.DepthStencilRenderTarget.Texture->GetClearBinding();
1007     Вызывает checkf(ClearValue.ColorBinding == EClearBinding::EDepthStencilBound, TEXT("Texture: %s does not have a DS value bound for fast clears"), *RenderTargetsInfo.DepthStencilRenderTarget.Texture->GetName().GetPlainNameString())
1008     Вызывает ClearValue.GetDepthStencil(DepthClear, StencilClear)
1011   Вызывает this->RHIClearMRTImpl(RenderTargetsInfo.bClearColor ? bClearColorArray : nullptr, RenderTargetsInfo.NumColorRenderTargets, ClearColors, RenderTargetsInfo.bClearDepth, DepthClear, RenderTargetsInfo.bClearStencil, StencilClear)
1014 Ветка препроцессора — #if PLATFORM_SUPPORTS_VARIABLE_RATE_SHADING
1015   Если (GRHISupportsAttachmentVariableRateShading)
1017     Если (RenderTargetsInfo.ShadingRateTexture != nullptr)
1019       Объявляет — FD3D12Resource* Resource = RetrieveTexture(RenderTargetsInfo.ShadingRateTexture)->GetResource();
1020       Вызывает StateCache.SetShadingRateImage(Resource)
1022     Иначе
1024       Вызывает StateCache.SetShadingRateImage(nullptr)
```

<a id="sym-1266934"></a>

## FD3D12CommandContext::CommitNonComputeShaderConstants

Source/Runtime/D3D12RHI/Private/D3D12Commands.cpp, строка 1032 · function

```
void FD3D12CommandContext::CommitNonComputeShaderConstants()
```

AST с фрагментами · строки 1032–1053

```
1036 Объявляет — const FD3D12GraphicsPipelineState* const RESTRICT GraphicPSO = StateCache.GetGraphicsPipelineState();
1038 Вызывает check(GraphicPSO)
1043 Цикл — for (int32 Index = 0; Index < SF_NumGraphicsFrequencies; Index++)
1045   Объявляет — const EShaderFrequency ShaderFrequency = static_cast<EShaderFrequency>(Index);
1046   Если (IsValidGraphicsFrequency(ShaderFrequency) && GraphicPSO->bShaderNeedsGlobalConstantBuffer[Index])
1048     Вызывает StateCache.SetConstantBuffer(ShaderFrequency, StageConstantBuffers[Index], bDiscardSharedGraphicsConstants)
1052 Записывает в bDiscardSharedGraphicsConstants значение false
```

<a id="sym-1266935"></a>

## FD3D12CommandContext::CommitComputeShaderConstants

Source/Runtime/D3D12RHI/Private/D3D12Commands.cpp, строка 1055 · function

```
void FD3D12CommandContext::CommitComputeShaderConstants()
```

AST с фрагментами · строки 1055–1067

```
1057 Объявляет — const FD3D12ComputePipelineState* const RESTRICT ComputePSO = StateCache.GetComputePipelineState();
1059 Вызывает check(ComputePSO)
1061 Если (ComputePSO->bShaderNeedsGlobalConstantBuffer)
1063   Вызывает StateCache.SetConstantBuffer(SF_Compute, StageConstantBuffers[SF_Compute], bDiscardSharedComputeConstants)
1066 Записывает в bDiscardSharedComputeConstants значение false
```

<a id="sym-1266936"></a>

## FD3D12CommandContext::SetResourcesFromTables

Source/Runtime/D3D12RHI/Private/D3D12Commands.cpp, строка 1070 · function

```
void FD3D12CommandContext::SetResourcesFromTables(const ShaderType * RESTRICT Shader)
```

AST с фрагментами · строки 1070–1086

```
1072 Вызывает checkSlow(Shader)
1074 Объявляет — static constexpr EShaderFrequency Frequency = static_cast<EShaderFrequency>(ShaderType::StaticFrequency);
1076 Объявляет — FD3D12ResourceBinder Binder(*this, Frequency, Shader);
1077 Вызывает UE::RHI::Private::SetUniformBufferResourcesFromTables( Binder , *Shader , DirtyUniformBuffers[Frequency] , BoundUniformBuffers[Frequency] #if ENABLE_RHI_VALIDATION , Tracker #endif )
```

<a id="sym-1266937"></a>

## FD3D12CommandContext::CommitGraphicsResourceTables

Source/Runtime/D3D12RHI/Private/D3D12Commands.cpp, строка 1088 · function

```
void FD3D12CommandContext::CommitGraphicsResourceTables()
```

AST с фрагментами · строки 1088–1122

```
1092 Объявляет — const FD3D12GraphicsPipelineState* const RESTRICT GraphicPSO = StateCache.GetGraphicsPipelineState();
1093 Вызывает check(GraphicPSO)
1095 Если (FD3D12PixelShader* Shader = GraphicPSO->GetPixelShader())
1097   Вызывает SetResourcesFromTables(Shader)
1100 Если (FD3D12VertexShader* Shader = GraphicPSO->GetVertexShader())
1102   Вызывает SetResourcesFromTables(Shader)
1105 Ветка препроцессора — #if PLATFORM_SUPPORTS_MESH_SHADERS
1106   Если (FD3D12MeshShader* Shader = GraphicPSO->GetMeshShader())
1108     Вызывает SetResourcesFromTables(Shader)
1110   Если (FD3D12AmplificationShader* Shader = GraphicPSO->GetAmplificationShader())
1112     Вызывает SetResourcesFromTables(Shader)
1116 Ветка препроцессора — #if PLATFORM_SUPPORTS_GEOMETRY_SHADERS
1117   Если (FD3D12GeometryShader* Shader = GraphicPSO->GetGeometryShader())
1119     Вызывает SetResourcesFromTables(Shader)
```

<a id="sym-1266938"></a>

## FD3D12CommandContext::CommitComputeResourceTables

Source/Runtime/D3D12RHI/Private/D3D12Commands.cpp, строка 1124 · function

```
void FD3D12CommandContext::CommitComputeResourceTables()
```

AST с фрагментами · строки 1124–1131

```
1128 Объявляет — const FD3D12ComputePipelineState* const RESTRICT ComputePSO = StateCache.GetComputePipelineState();
1130 Вызывает SetResourcesFromTables(FD3D12DynamicRHI::ResourceCast(ComputePSO->GetComputeShader()))
```

<a id="sym-1266939"></a>

## FD3D12CommandContext::RHISetShaderRootConstants

Source/Runtime/D3D12RHI/Private/D3D12Commands.cpp, строка 1133 · function

```
void FD3D12CommandContext::RHISetShaderRootConstants(const FUint32Vector4 & Constants)
```

Передаёт управление StateCache.SetRootConstants с аргументами Constants. Сам вызов записан как отдельная инструкция.

AST · строки 1133–1136

```
1135 Вызывает StateCache.SetRootConstants(Constants)
```

<a id="sym-1266940"></a>

## FD3D12CommandContext::RHIDispatchComputeShaderBundle

Source/Runtime/D3D12RHI/Private/D3D12Commands.cpp, строка 1138 · function

```
void FD3D12CommandContext::RHIDispatchComputeShaderBundle(FRHIShaderBundle * ShaderBundle,FRHIBuffer * RecordArgBuffer,TConstArrayView<FRHIShaderParameterResource> SharedBindlessParameters,TConstArrayView<FRHIShaderBundleComputeDispatch> Dispatches,ERHIShaderBundleMethod Method)
```

AST · строки 1138–1161

```
1146 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(RHIDispatchShaderBundle)
1147 Вызывает SCOPE_CYCLE_COUNTER(STAT_D3D12DispatchShaderBundle)
1149 Вызывает check(ShaderBundle != nullptr && Dispatches.Num() > 0)
1151 Если (Method == ERHIShaderBundleMethod::Emulation)
1153   Объявляет — TRHICommandList_RecursiveHazardous<FD3D12CommandContext> RHICmdList(this);
1154   Вызывает UE::RHICore::DispatchShaderBundleEmulation(RHICmdList, ShaderBundle, RecordArgBuffer, SharedBindlessParameters, Dispatches)
1156 Иначе
1158   Вызывает check(Method == ERHIShaderBundleMethod::Native)
1159   Вызывает DispatchWorkGraphShaderBundle(ShaderBundle, RecordArgBuffer, SharedBindlessParameters, Dispatches)
```

<a id="sym-1266941"></a>

## FD3D12CommandContext::RHIDispatchGraphicsShaderBundle

Source/Runtime/D3D12RHI/Private/D3D12Commands.cpp, строка 1163 · function

```
void FD3D12CommandContext::RHIDispatchGraphicsShaderBundle(FRHIShaderBundle * ShaderBundle,FRHIBuffer * RecordArgBuffer,const FRHIShaderBundleGraphicsState & BundleState,TConstArrayView<FRHIShaderParameterResource> SharedBindlessParameters,TConstArrayView<FRHIShaderBundleGraphicsDispatch> Dispatches,ERHIShaderBundleMethod Method)
```

AST · строки 1163–1187

```
1172 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(RHIDispatchShaderBundle)
1173 Вызывает SCOPE_CYCLE_COUNTER(STAT_D3D12DispatchShaderBundle)
1175 Вызывает check(ShaderBundle != nullptr && Dispatches.Num() > 0)
1177 Если (Method == ERHIShaderBundleMethod::Emulation)
1179   Объявляет — TRHICommandList_RecursiveHazardous<FD3D12CommandContext> RHICmdList(this);
1180   Вызывает UE::RHICore::DispatchShaderBundleEmulation(RHICmdList, ShaderBundle, RecordArgBuffer, BundleState, SharedBindlessParameters, Dispatches)
1182 Иначе
1184   Вызывает check(Method == ERHIShaderBundleMethod::Native)
1185   Вызывает DispatchWorkGraphShaderBundle(ShaderBundle, RecordArgBuffer, BundleState, SharedBindlessParameters, Dispatches)
```

<a id="sym-1266942"></a>

## FD3D12CommandContext::SetupDraw

Source/Runtime/D3D12RHI/Private/D3D12Commands.cpp, строка 1189 · function

```
void FD3D12CommandContext::SetupDraw(FRHIBuffer * IndexBufferRHI,uint32 NumPrimitives,uint32 NumVertices)
```

AST · строки 1189–1207

```
1191 Вызывает FlushPendingDescriptorUpdates()
1193 Вызывает CommitGraphicsResourceTables()
1194 Вызывает CommitNonComputeShaderConstants()
1196 Если (IndexBufferRHI)
1198   Объявляет — FD3D12Buffer* IndexBuffer = RetrieveObject<FD3D12Buffer>(IndexBufferRHI);
1201   Объявляет — const DXGI_FORMAT Format = (IndexBuffer->GetStride() == sizeof(uint16) ? DXGI_FORMAT_R16_UINT : DXGI_FORMAT_R32_UINT);
1203   Вызывает StateCache.SetIndexBuffer(IndexBuffer->ResourceLocation, Format, 0)
1206 Вызывает StateCache.ApplyState(GetPipeline(), ED3D12PipelineType::Graphics)
```

<a id="sym-1266943"></a>

## FD3D12CommandContext::SetupDispatchDraw

Source/Runtime/D3D12RHI/Private/D3D12Commands.cpp, строка 1209 · function

```
void FD3D12CommandContext::SetupDispatchDraw(uint32 ThreadGroupCountX,uint32 ThreadGroupCountY,uint32 ThreadGroupCountZ)
```

AST · строки 1209–1217

```
1211 Вызывает FlushPendingDescriptorUpdates()
1213 Вызывает CommitGraphicsResourceTables()
1214 Вызывает CommitNonComputeShaderConstants()
1216 Вызывает StateCache.ApplyState(GetPipeline(), ED3D12PipelineType::Graphics)
```

<a id="sym-1266944"></a>

## FD3D12CommandContext::RHIDrawPrimitive

Source/Runtime/D3D12RHI/Private/D3D12Commands.cpp, строка 1219 · function

```
void FD3D12CommandContext::RHIDrawPrimitive(uint32 BaseVertexIndex,uint32 NumPrimitives,uint32 NumInstances)
```

AST · строки 1219–1231

```
1221 Объявляет — uint32 VertexCount = StateCache.GetVertexCount(NumPrimitives);
1222 Записывает в NumInstances значение FMath::Max<uint32>(1, NumInstances)
1224 Вызывает RHI_DRAW_CALL_STATS(StateCache.GetGraphicsPipelinePrimitiveType(), VertexCount, NumPrimitives, NumInstances)
1226 Вызывает SetupDraw(nullptr, NumPrimitives * NumInstances, VertexCount * NumInstances)
1228 Вызывает GraphicsCommandList()->DrawInstanced(VertexCount, NumInstances, BaseVertexIndex, 0)
1230 Вызывает PostGpuEvent()
```

<a id="sym-1266945"></a>

## FD3D12CommandContext::RHIDrawPrimitiveIndirect

Source/Runtime/D3D12RHI/Private/D3D12Commands.cpp, строка 1233 · function

```
void FD3D12CommandContext::RHIDrawPrimitiveIndirect(FRHIBuffer * ArgumentBufferRHI,uint32 ArgumentOffset)
```

AST · строки 1233–1251

```
1235 Вызывает RHI_DRAW_CALL_INC()
1237 Вызывает SetupDraw(nullptr, 0, 0)
1239 Объявляет — FD3D12ResourceLocation& ArgumentBufferLocation = SetupIndirectArgument(ArgumentBufferRHI);
1241 Вызывает GraphicsCommandList()->ExecuteIndirect( GetParentDevice()->GetParentAdapter()->GetDrawIndirectCommandSignature(), 1, ArgumentBufferLocation.GetResource()->GetResource(), ArgumentBufferLocation.GetOffsetFromBaseOfResource() + ArgumentOffset, NULL, 0 )
1250 Вызывает PostGpuEvent()
```

<a id="sym-1266946"></a>

## FD3D12CommandContext::RHIDrawIndexedPrimitive

Source/Runtime/D3D12RHI/Private/D3D12Commands.cpp, строка 1253 · function

```
void FD3D12CommandContext::RHIDrawIndexedPrimitive(FRHIBuffer * IndexBufferRHI,int32 BaseVertexIndex,uint32 FirstInstance,uint32 NumVertices,uint32 StartIndex,uint32 NumPrimitives,uint32 NumInstances)
```

AST · строки 1253–1283

```
1255 Объявляет — FD3D12Buffer* IndexBuffer = RetrieveObject<FD3D12Buffer>(IndexBufferRHI);
1258 Вызывает ensure(NumPrimitives > 0)
1259 Вызывает ensure(IndexBufferRHI->GetSize() > 0)
1260 Вызывает ensure(IndexBuffer->ResourceLocation.GetResource() != nullptr)
1262 Если (IndexBufferRHI->GetSize() == 0 || IndexBuffer->ResourceLocation.GetResource() == nullptr)
1264   Завершает вызов без значения
1267 Вызывает RHI_DRAW_CALL_STATS(StateCache.GetGraphicsPipelinePrimitiveType(), NumVertices, NumPrimitives, NumInstances)
1269 Записывает в NumInstances значение FMath::Max<uint32>(1, NumInstances)
1271 Объявляет — uint32 IndexCount = StateCache.GetVertexCount(NumPrimitives);
1275 Вызывает checkf((StartIndex + IndexCount) * IndexBuffer->GetStride() <= IndexBuffer->GetSize(), TEXT("Start %u, Count %u, Type %u, Buffer Size %u, Buffer stride %u"), StartIndex, IndexCount, StateCache.GetGraphicsPipelinePrimitiveType(), IndexBuffer->GetSize(), IndexBuffer->GetStride())
1278 Вызывает SetupDraw(IndexBufferRHI, NumPrimitives * NumInstances, NumVertices * NumInstances)
1280 Вызывает GraphicsCommandList()->DrawIndexedInstanced(IndexCount, NumInstances, StartIndex, BaseVertexIndex, FirstInstance)
1282 Вызывает PostGpuEvent()
```

<a id="sym-1266947"></a>

## FD3D12CommandContext::RHIMultiDrawIndexedPrimitiveIndirect

Source/Runtime/D3D12RHI/Private/D3D12Commands.cpp, строка 1285 · function

```
void FD3D12CommandContext::RHIMultiDrawIndexedPrimitiveIndirect(FRHIBuffer * IndexBufferRHI,FRHIBuffer * ArgumentBufferRHI,uint32 ArgumentOffset,FRHIBuffer * CountBufferRHI,uint32 CountBufferOffset,uint32 MaxDrawArguments)
```

AST · строки 1285–1323

```
1287 Объявляет — FD3D12Buffer* IndexBuffer = RetrieveObject<FD3D12Buffer>(IndexBufferRHI);
1290 Если (!ensure(IndexBufferRHI->GetSize() > 0) || !ensure(IndexBuffer->ResourceLocation.GetResource() != nullptr))
1292   Завершает вызов без значения
1295 Объявляет — ID3D12Resource* CountBufferResource = nullptr;
1296 Объявляет — uint64 CountBufferOffsetFromResourceBase = 0;
1297 Если (CountBufferRHI)
1299   Объявляет — FD3D12Buffer* CountBuffer = RetrieveObject<FD3D12Buffer>(CountBufferRHI);
1300   Объявляет — FD3D12ResourceLocation& CounterLocation = CountBuffer->ResourceLocation;
1301   Записывает в CountBufferResource значение CounterLocation.GetResource()->GetResource()
1303   Записывает в CountBufferOffsetFromResourceBase значение CounterLocation.GetOffsetFromBaseOfResource() + CountBufferOffset
1304   Вызывает UpdateResidency(CounterLocation.GetResource())
1307 Вызывает RHI_DRAW_CALL_INC()
1309 Вызывает SetupDraw(IndexBufferRHI, 0, 0)
1311 Объявляет — FD3D12ResourceLocation& ArgumentBufferLocation = SetupIndirectArgument(ArgumentBufferRHI);
1313 Вызывает GraphicsCommandList()->ExecuteIndirect( GetParentDevice()->GetParentAdapter()->GetDrawIndexedIndirectCommandSignature(), MaxDrawArguments, ArgumentBufferLocation.GetResource()->GetResource(), ArgumentBufferLocation.GetOffsetFromBaseOfResource() + ArgumentOffset, CountBufferResource, CountBufferOffsetFromResourceBase )
1322 Вызывает PostGpuEvent()
```

<a id="sym-1266948"></a>

## FD3D12CommandContext::RHIDrawIndexedPrimitiveIndirect

Source/Runtime/D3D12RHI/Private/D3D12Commands.cpp, строка 1325 · function

```
void FD3D12CommandContext::RHIDrawIndexedPrimitiveIndirect(FRHIBuffer * IndexBufferRHI,FRHIBuffer * ArgumentBufferRHI,uint32 ArgumentOffset)
```

Передаёт управление RHIMultiDrawIndexedPrimitiveIndirect с аргументами IndexBufferRHI, ArgumentBufferRHI, ArgumentOffset, nullptr /*CounterBuffer*/, 0 /*CounterBufferOffset*/, 1 /*MaxDrawArguments*/. Сам вызов записан как отдельная инструкция.

AST · строки 1325–1329

```
1328 Вызывает RHIMultiDrawIndexedPrimitiveIndirect(IndexBufferRHI, ArgumentBufferRHI, ArgumentOffset, nullptr /*CounterBuffer*/, 0 /*CounterBufferOffset*/, 1 /*MaxDrawArguments*/)
```

<a id="sym-1266949"></a>

## FD3D12CommandContext::RHIDispatchMeshShader

Source/Runtime/D3D12RHI/Private/D3D12Commands.cpp, строка 1332 · function

```
void FD3D12CommandContext::RHIDispatchMeshShader(uint32 ThreadGroupCountX,uint32 ThreadGroupCountY,uint32 ThreadGroupCountZ)
```

AST · строки 1332–1341

```
1334 Вызывает RHI_DRAW_CALL_INC()
1336 Вызывает SetupDispatchDraw(ThreadGroupCountX, ThreadGroupCountY, ThreadGroupCountZ)
1338 Вызывает GraphicsCommandList6()->DispatchMesh(ThreadGroupCountX, ThreadGroupCountY, ThreadGroupCountZ)
1340 Вызывает PostGpuEvent()
```

<a id="sym-1266950"></a>

## FD3D12CommandContext::RHIDispatchIndirectMeshShader

Source/Runtime/D3D12RHI/Private/D3D12Commands.cpp, строка 1343 · function

```
void FD3D12CommandContext::RHIDispatchIndirectMeshShader(FRHIBuffer * ArgumentBufferRHI,uint32 ArgumentOffset)
```

AST · строки 1343–1361

```
1345 Вызывает RHI_DRAW_CALL_INC()
1347 Вызывает SetupDispatchDraw(1, 1, 1)
1349 Объявляет — FD3D12ResourceLocation& ArgumentBufferLocation = SetupIndirectArgument(ArgumentBufferRHI);
1351 Вызывает GraphicsCommandList()->ExecuteIndirect( GetParentDevice()->GetParentAdapter()->GetDispatchIndirectMeshCommandSignature(), 1, ArgumentBufferLocation.GetResource()->GetResource(), ArgumentBufferLocation.GetOffsetFromBaseOfResource() + ArgumentOffset, NULL, 0 )
1360 Вызывает PostGpuEvent()
```

<a id="sym-1266951"></a>

## FD3D12CommandContext::RHIClearMRTImpl

Source/Runtime/D3D12RHI/Private/D3D12Commands.cpp, строка 1365 · function

```
void FD3D12CommandContext::RHIClearMRTImpl(bool * bClearColorArray,int32 NumClearColors,const FLinearColor * ClearColorArray,bool bClearDepth,float Depth,bool bClearStencil,uint32 Stencil)
```

AST · строки 1365–1477

```
1367 Вызывает SCOPE_CYCLE_COUNTER(STAT_D3D12ClearMRT)
1369 Объявляет — const D3D12_VIEWPORT& Viewport = StateCache.GetViewport();
1370 Объявляет — const D3D12_RECT& ScissorRect = StateCache.GetScissorRect();
1372 Если (ScissorRect.left >= ScissorRect.right || ScissorRect.top >= ScissorRect.bottom)
1374   Завершает вызов без значения
1377 Объявляет — FD3D12RenderTargetView* RenderTargetViews[MaxSimultaneousRenderTargets];
1378 Объявляет — FD3D12DepthStencilView* DSView = nullptr;
1379 Объявляет — uint32 NumSimultaneousRTs = 0;
1380 Вызывает StateCache.GetRenderTargets(RenderTargetViews, &NumSimultaneousRTs, &DSView)
1381 Объявляет — FD3D12BoundRenderTargets BoundRenderTargets(RenderTargetViews, NumSimultaneousRTs, DSView);
1382 Объявляет — FD3D12DepthStencilView* DepthStencilView = BoundRenderTargets.GetDepthStencilView();
1385 Объявляет — const LONG Width = static_cast<LONG>(FMath::RoundToInt(Viewport.Width));
1386 Объявляет — const LONG Height = static_cast<LONG>(FMath::RoundToInt(Viewport.Height));
1389 Объявляет — bool bClearCoversEntireSurface = false;
1390 Если (ScissorRect.left <= 0 && ScissorRect.top <= 0 && ScissorRect.right >= Width && ScissorRect.bottom >= Height)
1393   Записывает в bClearCoversEntireSurface значение true
1397 Вызывает check(!bClearColorArray || NumClearColors >= BoundRenderTargets.GetNumActiveTargets())
1399 Объявляет — const bool bSupportsFastClear = true;
1400 Объявляет — uint32 ClearRectCount = 0;
1401 Объявляет — D3D12_RECT* pClearRects = nullptr;
1402 Объявляет — D3D12_RECT ClearRects[4];
1405 Если (!bSupportsFastClear || !bClearCoversEntireSurface)
1408   Записывает в ClearRects[ClearRectCount] значение ScissorRect
1409   Операция — ClearRectCount++
1412   Записывает в pClearRects значение ClearRects
1414   Объявляет — static const bool bSpewPerfWarnings = false;
1416   Если (bSpewPerfWarnings)
1418     Вызывает UE_LOGF(LogD3D12RHI, Warning, "RHIClearMRTImpl: Using non-fast clear path! This has performance implications")
1419     Вызывает UE_LOGF(LogD3D12RHI, Warning, "       Viewport: Width %d, Height: %d", static_cast<LONG>(FMath::RoundToInt(Viewport.Width)), static_cast<LONG>(FMath::RoundToInt(Viewport.Height)))
1420     Вызывает UE_LOGF(LogD3D12RHI, Warning, "   Scissor Rect: Width %d, Height: %d", ScissorRect.right, ScissorRect.bottom)
1424 Объявляет — const bool ClearRTV = bClearColorArray && BoundRenderTargets.GetNumActiveTargets() > 0;
1425 Объявляет — const bool ClearDSV = (bClearDepth || bClearStencil) && DepthStencilView;
1427 Объявляет — uint32 ClearFlags = 0;
1428 Если (ClearDSV)
1430   Если (bClearDepth && DepthStencilView->HasDepth())
1432     Обновляет ClearFlags операцией |= с D3D12_CLEAR_FLAG_DEPTH
1434   Иначе
1434     Если (bClearDepth)
1436       Вызывает UE_LOGF(LogD3D12RHI, Warning, "RHIClearMRTImpl: Asking to clear a DSV that does not store depth.")
1439   Если (bClearStencil && DepthStencilView->HasStencil())
1441     Обновляет ClearFlags операцией |= с D3D12_CLEAR_FLAG_STENCIL
1443   Иначе
1443     Если (bClearStencil)
1445       Вызывает UE_LOGF(LogD3D12RHI, Warning, "RHIClearMRTImpl: Asking to clear a DSV that does not store stencil.")
1449 Если (ClearRTV || ClearDSV)
1451   Вызывает FlushResourceBarriers()
1453   Если (ClearRTV)
1455     Цикл — for (int32 TargetIndex = 0; TargetIndex < BoundRenderTargets.GetNumActiveTargets(); TargetIndex++)
1457       Объявляет — FD3D12RenderTargetView* RTView = BoundRenderTargets.GetRenderTargetView(TargetIndex);
1459       Если (RTView != nullptr && bClearColorArray[TargetIndex])
1461         Вызывает GraphicsCommandList()->ClearRenderTargetView(RTView->GetOfflineCpuHandle(), (float*)&ClearColorArray[TargetIndex], ClearRectCount, pClearRects)
1462         Вызывает UpdateResidency(RTView->GetResource())
1467   Если (ClearDSV)
1469     Вызывает GraphicsCommandList()->ClearDepthStencilView(DepthStencilView->GetOfflineCpuHandle(), (D3D12_CLEAR_FLAGS)ClearFlags, Depth, Stencil, ClearRectCount, pClearRects)
1470     Вызывает UpdateResidency(DepthStencilView->GetResource())
1473   Вызывает ConditionalSplitCommandList()
1476 Вызывает DEBUG_EXECUTE_COMMAND_LIST(this)
```

<a id="sym-1266952"></a>

## FD3D12DynamicRHI::RHIBlockUntilGPUIdle

Source/Runtime/D3D12RHI/Private/D3D12Commands.cpp, строка 1480 · function

```
void FD3D12DynamicRHI::RHIBlockUntilGPUIdle()
```

AST · строки 1480–1486

```
1482 Если (FD3D12Adapter* const Adapter = ChosenAdapter.Get())
1484   Вызывает Adapter->BlockUntilIdle()
```

<a id="sym-1266953"></a>

## FD3D12CommandContext::RHISetDepthBounds

Source/Runtime/D3D12RHI/Private/D3D12Commands.cpp, строка 1488 · function

```
void FD3D12CommandContext::RHISetDepthBounds(float MinDepth,float MaxDepth)
```

Передаёт управление StateCache.SetDepthBounds с аргументами MinDepth, MaxDepth. Сам вызов записан как отдельная инструкция.

AST · строки 1488–1491

```
1490 Вызывает StateCache.SetDepthBounds(MinDepth, MaxDepth)
```

<a id="sym-1266954"></a>

## FD3D12CommandContext::SetDepthBounds

Source/Runtime/D3D12RHI/Private/D3D12Commands.cpp, строка 1493 · function

```
void FD3D12CommandContext::SetDepthBounds(float MinDepth,float MaxDepth)
```

AST · строки 1493–1502

```
1495 Ветка препроцессора — #if PLATFORM_WINDOWS
1496   Если (GSupportsDepthBoundsTest && GraphicsCommandList1())
1499     Вызывает GraphicsCommandList1()->OMSetDepthBounds(MinDepth, MaxDepth)
```

<a id="sym-1266955"></a>

## FD3D12CommandContext::RHISetShadingRate

Source/Runtime/D3D12RHI/Private/D3D12Commands.cpp, строка 1504 · function

```
void FD3D12CommandContext::RHISetShadingRate(EVRSShadingRate ShadingRate,EVRSRateCombiner Combiner)
```

AST · строки 1504–1513

```
1506 Ветка препроцессора — #if PLATFORM_SUPPORTS_VARIABLE_RATE_SHADING
1508   Если (GRHISupportsPipelineVariableRateShading)
1510     Вызывает StateCache.SetShadingRate(ShadingRate, Combiner, VRSRB_Max)
```

<a id="sym-1266956"></a>

## FD3D12CommandContext::SetShadingRate

Source/Runtime/D3D12RHI/Private/D3D12Commands.cpp, строка 1515 · function

```
void FD3D12CommandContext::SetShadingRate(EVRSShadingRate ShadingRate,FD3D12Resource * RateImageTexture,const TStaticArray<EVRSRateCombiner,ED3D12VRSCombinerStages::Num> & Combiners)
```

AST · строки 1515–1548

```
1517 Ветка препроцессора — #if PLATFORM_SUPPORTS_VARIABLE_RATE_SHADING
1518   Если (GraphicsCommandList5())
1520     Если (GRHISupportsPipelineVariableRateShading)
1522       Если (ShadingRate == EVRSShadingRate::VRSSR_1x1 && RateImageTexture == nullptr)
1526         Цикл — for (int32 CombinerIndex = 0; CombinerIndex < Combiners.Num(); ++CombinerIndex)
1528           Записывает в VRSCombiners[CombinerIndex] значение D3D12_SHADING_RATE_COMBINER_PASSTHROUGH
1531       Иначе
1533         Цикл — for (int32 CombinerIndex = 0; CombinerIndex < Combiners.Num(); ++CombinerIndex)
1535           Записывает в VRSCombiners[CombinerIndex] значение ConvertShadingRateCombiner(Combiners[CombinerIndex])
1538       Записывает в VRSShadingRate значение static_cast<D3D12_SHADING_RATE>(ShadingRate)
1539       Вызывает GraphicsCommandList5()->RSSetShadingRate(VRSShadingRate, VRSCombiners)
1541       Если (GRHISupportsAttachmentVariableRateShading)
1543         Вызывает GraphicsCommandList5()->RSSetShadingRateImage(RateImageTexture ? RateImageTexture->GetResource() : nullptr)
```

<a id="sym-1266957"></a>

## DEFINE_STAT

Source/Runtime/D3D12RHI/Private/D3D12ConstantBuffer.cpp, строка 6 · prototype

```
DEFINE_STAT(STAT_D3D12GlobalConstantBufferUpdateTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1266958"></a>

## FD3D12ConstantBuffer::FD3D12ConstantBuffer

Source/Runtime/D3D12RHI/Private/D3D12ConstantBuffer.cpp, строка 9 · function

```
FD3D12ConstantBuffer::FD3D12ConstantBuffer(FD3D12Device * InParent,FD3D12FastConstantAllocator & InAllocator)
```

AST · строки 9–19

```
9 Инициализирует — : FD3D12DeviceChild(InParent), CurrentUpdateSize(0), TotalUpdateSize(0), bIsDirty(false), Allocator(InAllocator)
16 Ветка препроцессора — #if D3D12RHI_USE_CONSTANT_BUFFER_VIEWS
17   Записывает в View значение new FD3D12ConstantBufferView(InParent, nullptr)
```

<a id="sym-1266959"></a>

## FD3D12ConstantBuffer::~FD3D12ConstantBuffer

Source/Runtime/D3D12RHI/Private/D3D12ConstantBuffer.cpp, строка 21 · function

```
FD3D12ConstantBuffer::~FD3D12ConstantBuffer()
```

AST · строки 21–26

```
23 Ветка препроцессора — #if D3D12RHI_USE_CONSTANT_BUFFER_VIEWS
24   Операция — delete View
```

<a id="sym-1266960"></a>

## FD3D12ConstantBuffer::Version

Source/Runtime/D3D12RHI/Private/D3D12ConstantBuffer.cpp, строка 28 · function

```
bool FD3D12ConstantBuffer::Version(FD3D12ResourceLocation & BufferOut,bool bDiscardSharedConstants)
```

AST · строки 28–62

```
31 Если (CurrentUpdateSize == 0)
33   Возвращает false
38 Если (bDiscardSharedConstants)
41   Записывает в TotalUpdateSize значение CurrentUpdateSize
43 Иначе
46   Записывает в TotalUpdateSize значение FMath::Max(CurrentUpdateSize, TotalUpdateSize)
49 Объявляет — FD3D12ConstantBufferView* ViewToUse = nullptr;
50 Ветка препроцессора — #if D3D12RHI_USE_CONSTANT_BUFFER_VIEWS
51   Записывает в ViewToUse значение View
55 Объявляет — void* Data = Allocator.Allocate(TotalUpdateSize, BufferOut, ViewToUse);
57 Вызывает check(TotalUpdateSize <= (uint32)ShadowData.Num())
58 Вызывает FMemory::Memcpy(Data, ShadowData.GetData(), TotalUpdateSize)
60 Записывает в bIsDirty значение false
61 Возвращает true
```

<a id="sym-1266961"></a>

## FD3D12ConstantBuffer::FD3D12ConstantBuffer

Source/Runtime/D3D12RHI/Private/D3D12ConstantBuffer.h, строка 22 · prototype

```
FD3D12ConstantBuffer::FD3D12ConstantBuffer(FD3D12Device * InParent,FD3D12FastConstantAllocator & InAllocator)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266958)

<a id="sym-1266962"></a>

## FD3D12ConstantBuffer::~FD3D12ConstantBuffer

Source/Runtime/D3D12RHI/Private/D3D12ConstantBuffer.h, строка 23 · prototype

```
FD3D12ConstantBuffer::~FD3D12ConstantBuffer()
```

[Разбор связанной реализации](symbols-1267.md#sym-1266959)

<a id="sym-1266963"></a>

## FD3D12ConstantBuffer::UpdateConstant

Source/Runtime/D3D12RHI/Private/D3D12ConstantBuffer.h, строка 31 · function

```
void FD3D12ConstantBuffer::UpdateConstant(const uint8 * Data,uint16 Offset,uint16 InSize)
```

AST · строки 31–46

```
34 Объявляет — const uint32 RequiredSize = (uint32)Offset + (uint32)InSize;
35 Если ((uint32)ShadowData.Num() < RequiredSize)
38   Объявляет — const uint32 SizeToGrowTo = Align(RequiredSize, GLOBAL_CONSTANT_BUFFER_CHUNK_SIZE);
39   Вызывает ShadowData.SetNumZeroed(SizeToGrowTo)
42 Вызывает FMemory::Memcpy(ShadowData.GetData() + Offset, Data, InSize)
43 Записывает в CurrentUpdateSize значение FMath::Max(RequiredSize, CurrentUpdateSize)
45 Записывает в bIsDirty значение true
```

<a id="sym-1266964"></a>

## FD3D12ConstantBuffer::Reset

Source/Runtime/D3D12RHI/Private/D3D12ConstantBuffer.h, строка 48 · function

```
void FD3D12ConstantBuffer::Reset()
```

Выполняет присваивание CurrentUpdateSize из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 48–48

```
48 Записывает в CurrentUpdateSize значение 0
```

<a id="sym-1266965"></a>

## FD3D12ConstantBuffer::Version

Source/Runtime/D3D12RHI/Private/D3D12ConstantBuffer.h, строка 50 · prototype

```
bool FD3D12ConstantBuffer::Version(FD3D12ResourceLocation & BufferOut,bool bDiscardSharedConstants)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266960)

<a id="sym-1266966"></a>

## FD3D12ConstantBuffer::GetOfflineCpuHandle

Source/Runtime/D3D12RHI/Private/D3D12ConstantBuffer.h, строка 53 · function

```
D3D12_CPU_DESCRIPTOR_HANDLE FD3D12ConstantBuffer::GetOfflineCpuHandle() const
```

Возвращает результат View->GetOfflineCpuHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–53

```
53 Возвращает View->GetOfflineCpuHandle()
```

<a id="sym-1266967"></a>

## FD3D12DescriptorCache::HeapRolledOver

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.cpp, строка 13 · function

```
bool FD3D12DescriptorCache::HeapRolledOver(ERHIDescriptorHeapType InHeapType)
```

Возвращает результат SetDescriptorHeaps с аргументами ED3D12SetDescriptorHeapsFlags::None. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–17

```
16 Возвращает SetDescriptorHeaps(ED3D12SetDescriptorHeapsFlags::None)
```

<a id="sym-1266968"></a>

## FD3D12DescriptorCache::HeapLoopedAround

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.cpp, строка 19 · function

```
void FD3D12DescriptorCache::HeapLoopedAround(ERHIDescriptorHeapType InHeapType)
```

AST · строки 19–25

```
21 Если (InHeapType == ERHIDescriptorHeapType::Sampler)
23   Вызывает SamplerMap.Reset()
```

<a id="sym-1266969"></a>

## FD3D12DescriptorCache::FD3D12DescriptorCache

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.cpp, строка 27 · function

```
FD3D12DescriptorCache::FD3D12DescriptorCache(FD3D12CommandContext & Context,FRHIGPUMask Node)
```

AST · строки 27–36

```
28 Инициализирует — : FD3D12DeviceChild(Context.Device) , FD3D12SingleNodeGPUObject(Node) , Context(Context) , DefaultViews(Context.Device->GetDefaultViews()) , LocalSamplerHeap(*this, Context) , SubAllocatedViewHeap(*this, Context) , SamplerMap(271)
35 Пустое тело функции.
```

<a id="sym-1266970"></a>

## FD3D12DescriptorCache::~FD3D12DescriptorCache

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.cpp, строка 38 · function

```
FD3D12DescriptorCache::~FD3D12DescriptorCache()
```

AST · строки 38–44

```
40 Если (LocalViewHeap)
42   Операция — delete LocalViewHeap
```

<a id="sym-1266971"></a>

## FD3D12DescriptorCache::Init

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.cpp, строка 46 · function

```
void FD3D12DescriptorCache::Init(uint32 InNumLocalViewDescriptors,uint32 InNumSamplerDescriptors)
```

AST · строки 46–69

```
48 Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
49   Объявляет — FD3D12BindlessDescriptorManager& BindlessDescriptorManager = GetParentDevice()->GetBindlessDescriptorManager();
50   Объявляет — const ERHIBindlessConfiguration BindlessConfiguration = BindlessDescriptorManager.GetConfiguration();
52   Записывает в bCouldUseBindless значение IsBindlessEnabledForAnyGraphics(BindlessConfiguration)
53   Записывает в bFullyBindless значение IsBindlessFullyEnabled(BindlessConfiguration)
55   Ветка препроцессора — #if !D3D12RHI_USE_CONSTANT_BUFFER_VIEWS
56     Записывает в bUsingViewHeap значение !IsFullyBindless()
63 Вызывает LocalSamplerHeap.Init(IsFullyBindless() ? 0 : InNumSamplerDescriptors, ERHIDescriptorHeapType::Sampler)
65 Записывает в NumLocalViewDescriptors значение bUsingViewHeap ? InNumLocalViewDescriptors : 0
67 Записывает в CurrentViewHeap значение bUsingViewHeap ? &SubAllocatedViewHeap : nullptr
68 Записывает в CurrentSamplerHeap значение nullptr
```

<a id="sym-1266972"></a>

## FD3D12DescriptorCache::SetDescriptorHeaps

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.cpp, строка 71 · function

```
bool FD3D12DescriptorCache::SetDescriptorHeaps(ED3D12SetDescriptorHeapsFlags SetFlags)
```

AST с фрагментами · строки 71–154

```
73 Объявляет — const ERHIPipeline Pipeline = Context.GetPipeline();
76 Объявляет — bool bHeapChanged = EnumHasAnyFlags(SetFlags, ED3D12SetDescriptorHeapsFlags::ForceChanged);
78 Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
79   Объявляет — bool bSetBindlessHeaps = CouldUseBindless() && EnumHasAnyFlags(SetFlags, ED3D12SetDescriptorHeapsFlags::Bindless);
81   Ветка препроцессора — #if DO_CHECK
82     Если (bSetBindlessHeaps)
84       Вызывает checkf(BindlessResourcesHeap, TEXT("Bindless resource heap was not set in OpenCommandList!"))
85       Вызывает checkf(BindlessSamplersHeap, TEXT("Bindless sampler heap was not set in OpenCommandList!"))
90 Фрагмент с неоднозначным синтаксисом — ID3D12DescriptorHeap* PendingViewHeap = #if PLATFORM_SUPPORTS_BINDLESS_RENDERING bSetBindlessHeaps ? BindlessResourcesHeap->GetHeap() : #endif CurrentViewHeap->GetHeap(); if (LastSetViewHeap != PendingViewHeap) { // The view heap changed, so dirty the descriptor tables. bHeapChanged = true; #if PLATFORM_SUPPORTS_BINDLESS_RENDERING if (!bSetBindlessHeaps) #endif { Context.StateCache.DirtyViewDescriptorTables(); } INC_DWORD_STAT_BY(STAT_ViewHeapChanged, LastSetViewHeap == nullptr ? 0 : 1); // Don't count the initial set on a command list.
	}

	ID3D12DescriptorHeap* PendingSamplerHeap =
#if PLATFORM_SUPPORTS_BINDLESS_RENDERING
		bSetBindlessHeaps ? BindlessSamplersHeap->GetHeap() :
#endif
		CurrentSamplerHeap->GetHeap();
	if (LastSetSamplerHeap != PendingSamplerHeap)
	{
		// The sampler heap changed, so dirty the descriptor tables.
		bHeapChanged = true;

#if PLATFORM_SUPPORTS_BINDLESS_RENDERING
		if (!bSetBindlessHeaps)
#endif
		{
			Context.StateCache.DirtySamplerDescriptorTables();

			// Reset the sampler map since it will have invalid entries for the new heap.
			SamplerMap.Reset();
		}

		INC_DWORD_STAT_BY(STAT_SamplerHeapChanged, LastSetSamplerHeap == nullptr ? 0 : 1);	// Don't count the initial set on a command list. } // Set the descriptor heaps. if (bHeapChanged) { ID3D12DescriptorHeap* ppHeaps[] = { PendingViewHeap, PendingSamplerHeap }; Context.GraphicsCommandList()->SetDescriptorHeaps(UE_ARRAY_COUNT(ppHeaps), ppHeaps); LastSetViewHeap = PendingViewHeap; LastSetSamplerHeap = PendingSamplerHeap; #if PLATFORM_SUPPORTS_BINDLESS_RENDERING bLastSetHeapsBindless = bSetBindlessHeaps; #endif } check(LastSetSamplerHeap == PendingSamplerHeap); check(LastSetViewHeap == PendingViewHeap); return bHeapChanged;
```

<a id="sym-1266973"></a>

## FD3D12DescriptorCache::OpenCommandList

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.cpp, строка 157 · function

```
void FD3D12DescriptorCache::OpenCommandList()
```

AST с фрагментами · строки 157–183

```
160 Записывает в LastSetViewHeap значение nullptr
161 Записывает в LastSetSamplerHeap значение nullptr
163 Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
165   Вызывает GetParentDevice()->GetBindlessDescriptorManager().OpenCommandList(Context)
167   Если (!IsFullyBindless())
167     Операция — 
171 Вызывает LocalSamplerHeap.OpenCommandList()
174 Если (!IsFullyBindless())
176   Вызывает SwitchToGlobalSamplerHeap()
179 Если (CurrentViewHeap)
181   Вызывает CurrentViewHeap->OpenCommandList()
```

<a id="sym-1266974"></a>

## FD3D12DescriptorCache::CloseCommandList

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.cpp, строка 185 · function

```
void FD3D12DescriptorCache::CloseCommandList()
```

AST с фрагментами · строки 185–205

```
187 Если (CurrentViewHeap)
189   Вызывает CurrentViewHeap->CloseCommandList()
192 Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
193   Если (!IsFullyBindless())
193     Операция — 
196 Если (bLocalSamplerHeapOpen)
198   Вызывает LocalSamplerHeap.CloseCommandList()
199   Записывает в bLocalSamplerHeapOpen значение false
202 Вызывает GetParentDevice()->GetGlobalSamplerHeap().ConsolidateUniqueSamplerTables(UniqueTables)
203 Вызывает UniqueTables.Reset()
```

<a id="sym-1266975"></a>

## FD3D12DescriptorCache::SetVertexBuffers

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.cpp, строка 207 · function

```
void FD3D12DescriptorCache::SetVertexBuffers(FD3D12VertexBufferCache & Cache)
```

AST · строки 207–224

```
209 Объявляет — const uint32 Count = Cache.MaxBoundVertexBufferIndex + 1;
210 Если (Count == 0)
212   Завершает вызов без значения
215 Вызывает Context.GraphicsCommandList()->IASetVertexBuffers(0, Count, Cache.CurrentVertexBufferViews)
217 Цикл — for (uint32 i = 0; i < Count; ++i)
219   Если (Cache.CurrentVertexBufferResources[i])
221     Вызывает Context.UpdateResidency(Cache.Resources[i])
```

<a id="sym-1266976"></a>

## FD3D12DescriptorCache::BuildUAVTable

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.cpp, строка 226 · function

```
D3D12_GPU_DESCRIPTOR_HANDLE FD3D12DescriptorCache::BuildUAVTable(EShaderFrequency ShaderStage,const FD3D12RootSignature * RootSignature,FD3D12UnorderedAccessViewCache & Cache,const UAVSlotMask & SlotsNeededMask,uint32 SlotsNeeded,uint32 & HeapSlot)
```

AST · строки 226–267

```
228 Объявляет — UAVSlotMask& CurrentDirtySlotMask = Cache.DirtySlotMask[ShaderStage];
229 Вызывает check(CurrentDirtySlotMask != 0)
230 Вызывает check(SlotsNeededMask != 0)
231 Вызывает check(SlotsNeeded != 0)
235 Объявляет — uint32 FirstSlotIndex = HeapSlot;
236 Обновляет HeapSlot операцией += с SlotsNeeded
238 Объявляет — D3D12_CPU_DESCRIPTOR_HANDLE DestDescriptor(CurrentViewHeap->GetCPUSlotHandle(FirstSlotIndex));
239 Объявляет — D3D12_GPU_DESCRIPTOR_HANDLE BindDescriptor(CurrentViewHeap->GetGPUSlotHandle(FirstSlotIndex));
240 Объявляет — D3D12_CPU_DESCRIPTOR_HANDLE SrcDescriptors[MAX_UAVS];
242 Объявляет — const uint32 UAVStartSlot = Cache.StartSlot[ShaderStage];
243 Объявляет — auto& UAVs = Cache.Views[ShaderStage];
246 Цикл — for (uint32 SlotIndex = 0; SlotIndex < SlotsNeeded; SlotIndex++)
248   Если ((SlotIndex < UAVStartSlot) || (UAVs[SlotIndex] == nullptr))
250     Записывает в SrcDescriptors[SlotIndex] значение DefaultViews.NullUAV
252   Иначе
254     Записывает в SrcDescriptors[SlotIndex] значение UAVs[SlotIndex]->GetOfflineCpuHandle()
256     Вызывает Context.UpdateResidency(Cache.Resources[ShaderStage][SlotIndex])
259 Вызывает FD3D12UnorderedAccessViewCache::CleanSlots(CurrentDirtySlotMask, SlotsNeeded)
261 Вызывает check((CurrentDirtySlotMask & SlotsNeededMask) == 0)
264 Вызывает GetParentDevice()->CopyDescriptors(DestDescriptor, SrcDescriptors, SlotsNeeded, D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV)
266 Возвращает BindDescriptor
```

<a id="sym-1266977"></a>

## FD3D12DescriptorCache::SetUAVTable

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.cpp, строка 269 · function

```
void FD3D12DescriptorCache::SetUAVTable(EShaderFrequency ShaderStage,const FD3D12RootSignature * RootSignature,FD3D12UnorderedAccessViewCache & Cache,uint32 SlotsNeeded,const D3D12_GPU_DESCRIPTOR_HANDLE & BindDescriptor)
```

AST · строки 269–294

```
271 Вызывает check(D3D12DoesShaderFrequencySupportUAV(ShaderStage))
272 Объявляет — const uint32 RootParameterIndex = RootSignature->UAVRDTBindSlot(ShaderStage);
274 Вызывает check(FD3D12RootSignature::IsValidBindSlot(RootParameterIndex))
276 Если (ShaderStage == SF_Compute)
278   Вызывает Context.GraphicsCommandList()->SetComputeRootDescriptorTable(RootParameterIndex, BindDescriptor)
280 Иначе
282   Вызывает Context.GraphicsCommandList()->SetGraphicsRootDescriptorTable(RootParameterIndex, BindDescriptor)
288 Объявляет — const UAVSlotMask OutsideCurrentTableRegisterMask = ~(((UAVSlotMask)1 << SlotsNeeded) - (UAVSlotMask)1);
289 Вызывает Cache.Dirty(ShaderStage, OutsideCurrentTableRegisterMask)
291 Ветка препроцессора — #ifdef VERBOSE_DESCRIPTOR_HEAP_DEBUG
292   Вызывает FMsg::Logf(__FILE__, __LINE__, TEXT("DescriptorCache"), ELogVerbosity::Log, TEXT("SetUnorderedAccessViewTable [STAGE %d] to slots %d - %d"), (int32)ShaderStage, FirstSlotIndex, FirstSlotIndex + SlotsNeeded - 1)
```

<a id="sym-1266978"></a>

## FD3D12DescriptorCache::SetRenderTargets

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.cpp, строка 296 · function

```
void FD3D12DescriptorCache::SetRenderTargets(FD3D12RenderTargetView ** RenderTargetViewArray,uint32 Count,FD3D12DepthStencilView * DepthStencilTarget)
```

AST · строки 296–331

```
301 Объявляет — D3D12_CPU_DESCRIPTOR_HANDLE RTVDescriptors[D3D12_SIMULTANEOUS_RENDER_TARGET_COUNT];
307 Цикл — for (uint32 i = 0; i < Count; i++)
309   Если (RenderTargetViewArray[i] != NULL)
311     Записывает в RTVDescriptors[i] значение RenderTargetViewArray[i]->GetOfflineCpuHandle()
312     Вызывает Context.UpdateResidency(RenderTargetViewArray[i]->GetResource())
314   Иначе
316     Записывает в RTVDescriptors[i] значение DefaultViews.NullRTV
320 Если (DepthStencilTarget != nullptr)
322   Объявляет — const D3D12_CPU_DESCRIPTOR_HANDLE DSVDescriptor = DepthStencilTarget->GetOfflineCpuHandle();
323   Вызывает Context.GraphicsCommandList()->OMSetRenderTargets(Count, RTVDescriptors, 0, &DSVDescriptor)
324   Вызывает Context.UpdateResidency(DepthStencilTarget->GetResource())
326 Иначе
328   Вызывает CA_SUPPRESS(6001)
329   Вызывает Context.GraphicsCommandList()->OMSetRenderTargets(Count, RTVDescriptors, 0, nullptr)
```

<a id="sym-1266979"></a>

## FD3D12DescriptorCache::BuildSamplerTable

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.cpp, строка 333 · function

```
D3D12_GPU_DESCRIPTOR_HANDLE FD3D12DescriptorCache::BuildSamplerTable(EShaderFrequency ShaderStage,const FD3D12RootSignature * RootSignature,FD3D12SamplerStateCache & Cache,const SamplerSlotMask & SlotsNeededMask,uint32 SlotsNeeded,uint32 & HeapSlot)
```

AST · строки 333–413

```
335 Вызывает check(!UsingGlobalSamplerHeap())
337 Объявляет — SamplerSlotMask& CurrentDirtySlotMask = Cache.DirtySlotMask[ShaderStage];
338 Вызывает check(CurrentDirtySlotMask != 0)
339 Вызывает check(SlotsNeededMask != 0)
340 Вызывает check(SlotsNeeded != 0)
342 Объявляет — auto& Samplers = Cache.States[ShaderStage];
344 Объявляет — D3D12_GPU_DESCRIPTOR_HANDLE BindDescriptor = { 0 };
345 Объявляет — bool CacheHit = false;
348 Объявляет — FD3D12SamplerArrayDesc Desc = {};
349 Если (SlotsNeeded <= UE_ARRAY_COUNT(Desc.SamplerID))
351   Записывает в Desc.Count значение SlotsNeeded
353   Объявляет — SamplerSlotMask CacheDirtySlotMask = CurrentDirtySlotMask;
354   Цикл — for (uint32 SlotIndex = 0; SlotIndex < SlotsNeeded; SlotIndex++)
356     Записывает в Desc.SamplerID[SlotIndex] значение Samplers[SlotIndex] ? Samplers[SlotIndex]->ID : 0
358   Вызывает FD3D12SamplerStateCache::CleanSlots(CacheDirtySlotMask, SlotsNeeded)
361   Цикл — for (uint32 SlotIndex = SlotsNeeded; SlotIndex < UE_ARRAY_COUNT(Desc.SamplerID); SlotIndex++)
363     Записывает в Desc.SamplerID[SlotIndex] значение 0
366   Объявляет — D3D12_GPU_DESCRIPTOR_HANDLE* FoundDescriptor = SamplerMap.Find(Desc);
367   Если (FoundDescriptor)
369     Вызывает check(IsHeapSet(LocalSamplerHeap.GetHeap()))
370     Записывает в BindDescriptor значение *FoundDescriptor
371     Записывает в CacheHit значение true
372     Записывает в CurrentDirtySlotMask значение CacheDirtySlotMask
376 Если (!CacheHit)
379   Объявляет — const uint32 FirstSlotIndex = HeapSlot;
380   Обновляет HeapSlot операцией += с SlotsNeeded
381   Объявляет — D3D12_CPU_DESCRIPTOR_HANDLE DestDescriptor = CurrentSamplerHeap->GetCPUSlotHandle(FirstSlotIndex);
382   Записывает в BindDescriptor значение CurrentSamplerHeap->GetGPUSlotHandle(FirstSlotIndex)
384   Вызывает checkSlow(SlotsNeeded <= MAX_SAMPLERS)
387   Объявляет — D3D12_CPU_DESCRIPTOR_HANDLE SrcDescriptors[MAX_SAMPLERS];
388   Цикл — for (uint32 SlotIndex = 0; SlotIndex < SlotsNeeded; SlotIndex++)
390     Если (Samplers[SlotIndex] != nullptr)
392       Записывает в SrcDescriptors[SlotIndex] значение Samplers[SlotIndex]->OfflineDescriptor
394     Иначе
396       Записывает в SrcDescriptors[SlotIndex] значение DefaultViews.DefaultSampler->OfflineDescriptor
399   Вызывает FD3D12SamplerStateCache::CleanSlots(CurrentDirtySlotMask, SlotsNeeded)
401   Вызывает GetParentDevice()->CopyDescriptors(DestDescriptor, SrcDescriptors, SlotsNeeded, FD3D12_DESCRIPTOR_HEAP_TYPE_SAMPLER)
404   Если (SlotsNeeded <= UE_ARRAY_COUNT(Desc.SamplerID))
406     Вызывает UniqueTables.Add(FD3D12UniqueSamplerTable(Desc, SrcDescriptors))
408     Вызывает SamplerMap.Add(Desc, BindDescriptor)
412 Возвращает BindDescriptor
```

<a id="sym-1266980"></a>

## FD3D12DescriptorCache::SetSamplerTable

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.cpp, строка 415 · function

```
void FD3D12DescriptorCache::SetSamplerTable(EShaderFrequency ShaderStage,const FD3D12RootSignature * RootSignature,FD3D12SamplerStateCache & Cache,uint32 SlotsNeeded,const D3D12_GPU_DESCRIPTOR_HANDLE & BindDescriptor)
```

AST · строки 415–437

```
417 Объявляет — const uint32 RootParameterIndex = RootSignature->SamplerRDTBindSlot(ShaderStage);
419 Если (ShaderStage == SF_Compute)
421   Вызывает Context.GraphicsCommandList()->SetComputeRootDescriptorTable(RootParameterIndex, BindDescriptor)
423 Иначе
425   Вызывает Context.GraphicsCommandList()->SetGraphicsRootDescriptorTable(RootParameterIndex, BindDescriptor)
431 Объявляет — const SamplerSlotMask OutsideCurrentTableRegisterMask = ~(((SamplerSlotMask)1 << SlotsNeeded) - (SamplerSlotMask)1);
432 Вызывает Cache.Dirty(ShaderStage, OutsideCurrentTableRegisterMask)
434 Ветка препроцессора — #ifdef VERBOSE_DESCRIPTOR_HEAP_DEBUG
435   Вызывает FMsg::Logf(__FILE__, __LINE__, TEXT("DescriptorCache"), ELogVerbosity::Log, TEXT("SetSamplerTable [STAGE %d] to slots %d - %d"), (int32)ShaderStage, FirstSlotIndex, FirstSlotIndex + SlotsNeeded - 1)
```

<a id="sym-1266981"></a>

## FD3D12DescriptorCache::BuildSRVTable

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.cpp, строка 439 · function

```
D3D12_GPU_DESCRIPTOR_HANDLE FD3D12DescriptorCache::BuildSRVTable(EShaderFrequency ShaderStage,const FD3D12RootSignature * RootSignature,FD3D12ShaderResourceViewCache & Cache,const SRVSlotMask & SlotsNeededMask,uint32 SlotsNeeded,uint32 & HeapSlot)
```

AST · строки 439–486

```
441 Объявляет — SRVSlotMask& CurrentDirtySlotMask = Cache.DirtySlotMask[ShaderStage];
442 Вызывает check(CurrentDirtySlotMask != 0)
443 Вызывает check(SlotsNeededMask != 0)
444 Вызывает check(SlotsNeeded != 0)
446 Объявляет — auto& SRVs = Cache.Views[ShaderStage];
449 Объявляет — uint32 FirstSlotIndex = HeapSlot;
450 Обновляет HeapSlot операцией += с SlotsNeeded
452 Объявляет — D3D12_CPU_DESCRIPTOR_HANDLE DestDescriptor = CurrentViewHeap->GetCPUSlotHandle(FirstSlotIndex);
453 Объявляет — D3D12_CPU_DESCRIPTOR_HANDLE SrcDescriptors[MAX_SRVS];
455 Цикл — for (uint32 SlotIndex = 0; SlotIndex < SlotsNeeded; SlotIndex++)
457   Если (FD3D12ShaderResourceView* SRV = SRVs[SlotIndex])
459     Записывает в SrcDescriptors[SlotIndex] значение SRV->GetOfflineCpuHandle()
461     Вызывает Context.UpdateResidency(Cache.Resources[ShaderStage][SlotIndex])
463     Ветка препроцессора — #if RHI_RAYTRACING
464       Объявляет — FD3D12RayTracingScene* RayTracingScene = SRV->GetRayTracingScene();
465       Если (RayTracingScene)
467         Вызывает RayTracingScene->UpdateResidency(Context, true)
471   Иначе
473     Записывает в SrcDescriptors[SlotIndex] значение DefaultViews.NullSRV
475   Вызывает check(SrcDescriptors[SlotIndex].ptr != 0)
477 Вызывает FD3D12ShaderResourceViewCache::CleanSlots(CurrentDirtySlotMask, SlotsNeeded)
479 Вызывает GetParentDevice()->CopyDescriptors(DestDescriptor, SrcDescriptors, SlotsNeeded, D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV)
481 Вызывает check((CurrentDirtySlotMask & SlotsNeededMask) == 0)
483 Объявляет — const D3D12_GPU_DESCRIPTOR_HANDLE BindDescriptor = CurrentViewHeap->GetGPUSlotHandle(FirstSlotIndex);
485 Возвращает BindDescriptor
```

<a id="sym-1266982"></a>

## FD3D12DescriptorCache::SetSRVTable

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.cpp, строка 488 · function

```
void FD3D12DescriptorCache::SetSRVTable(EShaderFrequency ShaderStage,const FD3D12RootSignature * RootSignature,FD3D12ShaderResourceViewCache & Cache,uint32 SlotsNeeded,const D3D12_GPU_DESCRIPTOR_HANDLE & BindDescriptor)
```

AST · строки 488–510

```
490 Объявляет — const uint32 RootParameterIndex = RootSignature->SRVRDTBindSlot(ShaderStage);
492 Если (ShaderStage == SF_Compute)
494   Вызывает Context.GraphicsCommandList()->SetComputeRootDescriptorTable(RootParameterIndex, BindDescriptor)
496 Иначе
498   Вызывает Context.GraphicsCommandList()->SetGraphicsRootDescriptorTable(RootParameterIndex, BindDescriptor)
504 Объявляет — const SRVSlotMask OutsideCurrentTableRegisterMask = ~(((SRVSlotMask)1 << SlotsNeeded) - (SRVSlotMask)1);
505 Вызывает Cache.Dirty(ShaderStage, OutsideCurrentTableRegisterMask)
507 Ветка препроцессора — #ifdef VERBOSE_DESCRIPTOR_HEAP_DEBUG
508   Вызывает FMsg::Logf(__FILE__, __LINE__, TEXT("DescriptorCache"), ELogVerbosity::Log, TEXT("SetShaderResourceViewTable [STAGE %d] to slots %d - %d"), (int32)ShaderStage, FirstSlotIndex, FirstSlotIndex + SlotsNeeded - 1)
```

<a id="sym-1266983"></a>

## FD3D12DescriptorCache::PrepareBindlessViews

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.cpp, строка 512 · function

```
void FD3D12DescriptorCache::PrepareBindlessViews(EShaderFrequency ShaderStage,TConstArrayView<FD3D12ShaderResourceView * > SRVs,TConstArrayView<FD3D12UnorderedAccessView * > UAVs)
```

AST · строки 512–537

```
514 Перебор — for (FD3D12ShaderResourceView* SRV : SRVs)
516   Если (ensure(SRV))
518     Вызывает Context.UpdateResidency(SRV->GetResource())
520     Ветка препроцессора — #if RHI_RAYTRACING
521       Объявляет — FD3D12RayTracingScene* RayTracingScene = SRV->GetRayTracingScene();
522       Если (RayTracingScene)
524         Вызывает RayTracingScene->UpdateResidency(Context, true)
530 Перебор — for (FD3D12UnorderedAccessView* UAV : UAVs)
532   Если (ensure(UAV))
534     Вызывает Context.UpdateResidency(UAV->GetResource())
```

<a id="sym-1266984"></a>

## FD3D12DescriptorCache::SetConstantBufferViews

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.cpp, строка 539 · function

```
void FD3D12DescriptorCache::SetConstantBufferViews(EShaderFrequency ShaderStage,const FD3D12RootSignature * RootSignature,FD3D12ConstantBufferCache & Cache,CBVSlotMask SlotsNeededMask,uint32 SlotsNeeded,uint32 & HeapSlot)
```

AST · строки 539–628

```
541 Ветка препроцессора — #if D3D12RHI_USE_CONSTANT_BUFFER_VIEWS
542   Объявляет — CBVSlotMask& CurrentDirtySlotMask = Cache.DirtySlotMask[ShaderStage];
543   Вызывает check(CurrentDirtySlotMask != 0)
544   Вызывает check(SlotsNeededMask != 0)
546   Объявляет — ID3D12Device* Device = GetParentDevice()->GetDevice();
549   Объявляет — const CBVSlotMask RDCBVSlotsNeededMask = GRootCBVSlotMask & SlotsNeededMask;
550   Вызывает check(RDCBVSlotsNeededMask)
553   Объявляет — auto& CBVHandles = Cache.CBHandles[ShaderStage];
556   Объявляет — uint32 FirstSlotIndex = HeapSlot;
557   Вызывает check(SlotsNeeded != 0)
558   Обновляет HeapSlot операцией += с SlotsNeeded
560   Объявляет — uint32 DestDescriptorSlot = FirstSlotIndex;
562   Цикл — for (uint32 SlotIndex = 0; SlotIndex < SlotsNeeded; SlotIndex++)
564     Объявляет — const D3D12_CPU_DESCRIPTOR_HANDLE DestDescriptor = CurrentViewHeap->GetCPUSlotHandle(DestDescriptorSlot);
566     Если (CBVHandles[SlotIndex].ptr != 0)
568       Вызывает Device->CopyDescriptorsSimple(1, DestDescriptor, CBVHandles[SlotIndex], D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV)
571       Вызывает Context.UpdateResidency(Cache.Resources[ShaderStage][SlotIndex])
573     Иначе
575       Вызывает Device->CopyDescriptorsSimple(1, DestDescriptor, DefaultViews.NullCBV, D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV)
578     Операция — DestDescriptorSlot++
581     Вызывает FD3D12ConstantBufferCache::CleanSlot(CurrentDirtySlotMask, SlotIndex)
584   Вызывает check((CurrentDirtySlotMask & SlotsNeededMask) == 0)
586   Объявляет — const D3D12_GPU_DESCRIPTOR_HANDLE BindDescriptor = CurrentViewHeap->GetGPUSlotHandle(FirstSlotIndex);
588   Если (ShaderStage == SF_Compute)
590     Объявляет — const uint32 RDTIndex = RootSignature->CBVRDTBindSlot(ShaderStage);
591     Вызывает ensure(RDTIndex != 255)
593     Если (RDTIndex < 64)
595       Вызывает Context.GraphicsCommandList()->SetComputeRootDescriptorTable(RDTIndex, BindDescriptor)
597     Иначе
599       Вызывает UE_LOGF(LogD3D12RHI, Error, "SetComputeRootDescriptorTable call exceed max 64 slots: %d ", RDTIndex)
602   Иначе
604     Объявляет — const uint32 RDTIndex = RootSignature->CBVRDTBindSlot(ShaderStage);
605     Вызывает ensure(RDTIndex != 255)
607     Если (RDTIndex < 64)
609       Вызывает Context.GraphicsCommandList()->SetGraphicsRootDescriptorTable(RDTIndex, BindDescriptor)
611     Иначе
613       Вызывает UE_LOGF(LogD3D12RHI, Error, "SetGraphicsRootDescriptorTable call exceed max 64 slots: %d ", RDTIndex)
620   Объявляет — const CBVSlotMask OutsideCurrentTableRegisterMask = ~(((CBVSlotMask)1 << SlotsNeeded) - (CBVSlotMask)1);
621   Вызывает Cache.Dirty(ShaderStage, OutsideCurrentTableRegisterMask)
623   Ветка препроцессора — #ifdef VERBOSE_DESCRIPTOR_HEAP_DEBUG
624     Вызывает FMsg::Logf(__FILE__, __LINE__, TEXT("DescriptorCache"), ELogVerbosity::Log, TEXT("SetShaderResourceViewTable [STAGE %d] to slots %d - %d"), (int32)ShaderStage, FirstSlotIndex, FirstSlotIndex + SlotsNeeded - 1)
```

<a id="sym-1266985"></a>

## GetPipelineShaderHashList

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.cpp, строка 630 · function

```
FString GetPipelineShaderHashList(FD3D12GraphicsPipelineState * GraphicsPSO)
```

AST · строки 630–664

```
632 Объявляет — FString ShaderHashList;
634 Если (GraphicsPSO == nullptr)
636   Возвращает ShaderHashList
639 Объявляет — uint64 CombinedHash = 0;
641 Объявляет — const auto AddShaderHash = [&CombinedHash, &ShaderHashList](const FRHIShader* Shader) { FShaderHash ShaderHash; if (Shader) { ShaderHash = Shader->GetHash(); ShaderHashList.Appendf(TEXT("%s: %s, "), GetShaderFrequencyString(Shader->GetFrequency(), false), *ShaderHash.ToString()); } CombinedHash += ShaderHash.Hash; };
652 Вызывает AddShaderHash(GraphicsPSO->GetVertexShader())
653 Вызывает AddShaderHash(GraphicsPSO->GetMeshShader())
654 Вызывает AddShaderHash(GraphicsPSO->GetAmplificationShader())
655 Вызывает AddShaderHash(GraphicsPSO->GetPixelShader())
656 Вызывает AddShaderHash(GraphicsPSO->GetGeometryShader())
658 Объявляет — FShaderHash PipelineHash;
659 Записывает в PipelineHash.Hash значение CombinedHash
661 Вызывает ShaderHashList.Appendf(TEXT("Pipeline: %s"), *PipelineHash.ToString())
663 Возвращает ShaderHashList
```

<a id="sym-1266986"></a>

## GetPipelineShaderHashList::__anona18d36d40102

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.cpp, строка 642 · function

```
GetPipelineShaderHashList::__anona18d36d40102(const FRHIShader* Shader)
```

Лямбда AST · строки 642–650

```
641 Захват лямбды — [&CombinedHash, &ShaderHashList]
643 Объявляет — FShaderHash ShaderHash;
644 Если (Shader)
646   Записывает в ShaderHash значение Shader->GetHash()
647   Вызывает ShaderHashList.Appendf(TEXT("%s: %s, "), GetShaderFrequencyString(Shader->GetFrequency(), false), *ShaderHash.ToString())
649 Обновляет CombinedHash операцией += с ShaderHash.Hash
```

<a id="sym-1266987"></a>

## FD3D12DescriptorCache::SetRootConstantBuffers

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.cpp, строка 666 · function

```
void FD3D12DescriptorCache::SetRootConstantBuffers(EShaderFrequency ShaderStage,const FD3D12RootSignature * RootSignature,FD3D12ConstantBufferCache & Cache,CBVSlotMask SlotsNeededMask,FD3D12StateCache * StateCache)
```

AST · строки 666–765

```
668 Объявляет — CBVSlotMask& CurrentDirtySlotMask = Cache.DirtySlotMask[ShaderStage];
669 Вызывает check(CurrentDirtySlotMask != 0)
670 Вызывает check(SlotsNeededMask != 0)
673 Объявляет — const CBVSlotMask RDCBVSlotsNeededMask = GRootCBVSlotMask & SlotsNeededMask;
674 Вызывает check(RDCBVSlotsNeededMask)
678 Объявляет — const uint32 BaseIndex = RootSignature->CBVRDBaseBindSlot(ShaderStage);
679 Вызывает ensure(BaseIndex != 255)
680 Объявляет — const uint32 RDCBVsNeeded = FMath::FloorLog2(RDCBVSlotsNeededMask) + 1;
681 Вызывает check(RDCBVsNeeded <= MAX_ROOT_CBVS)
682 Цикл — for (uint32 SlotIndex = 0; SlotIndex < RDCBVsNeeded; SlotIndex++)
685   Если (!FD3D12ConstantBufferCache::IsSlotDirty(RDCBVSlotsNeededMask, SlotIndex))
687     Переходит к следующей итерации — continue;
690   Объявляет — const D3D12_GPU_VIRTUAL_ADDRESS CurrentGPUVirtualAddress = Cache.CurrentGPUVirtualAddress[ShaderStage][SlotIndex];
694   Если (CurrentGPUVirtualAddress == 0)
696     Объявляет — FRHIShader* Shader;
698     Если (ShaderStage == SF_Compute)
700       Объявляет — FD3D12ComputePipelineState* ComputePSO = StateCache->GetComputePipelineState();
701       Записывает в Shader значение ComputePSO ? ComputePSO->GetComputeShader() : nullptr
703     Иначе
705       Объявляет — FD3D12GraphicsPipelineState* GraphicsPSO = StateCache->GetGraphicsPipelineState();
706       Записывает в Shader значение GraphicsPSO ? GraphicsPSO->GetShader(ShaderStage) : nullptr
710     Если (Shader == nullptr)
712       Вызывает UE_LOGF(LogD3D12RHI, Fatal, "Missing uniform buffer at slot %u, stage %ls and no shader is bound.", SlotIndex, GetShaderFrequencyString(ShaderStage))
714       Завершает вызов без значения
717     Объявляет — const TArray<uint32>& LayoutHashes = Shader->GetShaderResourceTable().ResourceTableLayoutHashes;
718     Объявляет — uint32 ExpectedLayoutHash = LayoutHashes.IsValidIndex(SlotIndex) ? LayoutHashes[SlotIndex] : 0;
719     Если (ExpectedLayoutHash != 0)
721       Объявляет — FString ShaderHashList;
723       Если (ShaderStage == SF_Compute)
725         Вызывает ShaderHashList.Appendf(TEXT("Compute: %s"), *Shader->GetHash().ToString())
727       Иначе
729         Записывает в ShaderHashList значение GetPipelineShaderHashList(StateCache->GetGraphicsPipelineState())
732       Вызывает UE_LOGF(LogD3D12RHI, Fatal, "Missing uniform buffer at slot %u, stage %ls. Please check the high level drawing code. Hashes: %ls.", SlotIndex, GetShaderFrequencyString(ShaderStage), *ShaderHashList)
733       Завершает вызов без значения
737   Если ((BaseIndex + SlotIndex) < 64)
739     Если (ShaderStage == SF_Compute)
741       Вызывает Context.GraphicsCommandList()->SetComputeRootConstantBufferView(BaseIndex + SlotIndex, CurrentGPUVirtualAddress)
743     Иначе
745       Вызывает Context.GraphicsCommandList()->SetGraphicsRootConstantBufferView(BaseIndex + SlotIndex, CurrentGPUVirtualAddress)
748   Иначе
750     Вызывает UE_LOGF(LogD3D12RHI, Error, "%ls call exceed max 64 slots: %d ", (ShaderStage == SF_Compute) ? TEXT("SetComputeRootConstantBufferView") : TEXT("SetGraphicsRootConstantBufferView"), BaseIndex + SlotIndex)
754   Если (CurrentGPUVirtualAddress != 0)
756     Вызывает Context.UpdateResidency(Cache.Resources[ShaderStage][SlotIndex])
760   Вызывает FD3D12ConstantBufferCache::CleanSlot(CurrentDirtySlotMask, SlotIndex)
762 Вызывает check((CurrentDirtySlotMask & RDCBVSlotsNeededMask) == 0)
764 Операция — static_assert(GDescriptorTableCBVSlotMask == 0, "FD3D12DescriptorCache::SetConstantBuffers needs to be updated to handle descriptor tables.");
```

<a id="sym-1266988"></a>

## FD3D12DescriptorCache::SwitchToContextLocalViewHeap

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.cpp, строка 767 · function

```
bool FD3D12DescriptorCache::SwitchToContextLocalViewHeap()
```

AST · строки 767–797

```
769 Вызывает check(!IsFullyBindless())
771 Если (LocalViewHeap == nullptr)
773   Вызывает UE_LOGF(LogD3D12RHI, Log, "This should only happen in the Editor where it doesn't matter as much. If it happens in game you should increase the device global heap size!")
776   Записывает в LocalViewHeap значение new FD3D12LocalOnlineHeap(*this, Context)
777   Если (LocalViewHeap)
779     Вызывает check(NumLocalViewDescriptors)
780     Вызывает LocalViewHeap->Init(NumLocalViewDescriptors, ERHIDescriptorHeapType::Standard)
782   Иначе
784     Вызывает check(false)
785     Возвращает false
789 Вызывает CurrentViewHeap->CloseCommandList()
790 Записывает в CurrentViewHeap значение LocalViewHeap
791 Вызывает CurrentViewHeap->OpenCommandList()
793 Объявляет — const bool bDescriptorHeapsChanged = SetDescriptorHeaps(ED3D12SetDescriptorHeapsFlags::None);
794 Вызывает check(IsHeapSet(LocalViewHeap->GetHeap()))
796 Возвращает bDescriptorHeapsChanged
```

<a id="sym-1266989"></a>

## FD3D12DescriptorCache::SwitchToContextLocalSamplerHeap

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.cpp, строка 799 · function

```
bool FD3D12DescriptorCache::SwitchToContextLocalSamplerHeap()
```

AST · строки 799–812

```
801 Вызывает check(!IsFullyBindless())
803 Вызывает LocalSamplerHeap.OpenCommandList()
804 Записывает в bLocalSamplerHeapOpen значение true
806 Записывает в CurrentSamplerHeap значение &LocalSamplerHeap
808 Объявляет — bool bDescriptorHeapsChanged = SetDescriptorHeaps(ED3D12SetDescriptorHeapsFlags::None);
809 Вызывает check(IsHeapSet(LocalSamplerHeap.GetHeap()))
811 Возвращает bDescriptorHeapsChanged
```

<a id="sym-1266990"></a>

## FD3D12DescriptorCache::SwitchToGlobalSamplerHeap

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.cpp, строка 814 · function

```
void FD3D12DescriptorCache::SwitchToGlobalSamplerHeap()
```

AST · строки 814–822

```
816 Вызывает check(!IsFullyBindless())
817 Вызывает check(!bLocalSamplerHeapOpen)
819 Объявляет — FD3D12GlobalOnlineSamplerHeap& GlobalSamplerHeap = GetParentDevice()->GetGlobalSamplerHeap();
820 Записывает в LocalSamplerSet значение GlobalSamplerHeap.GetUniqueDescriptorTables()
821 Записывает в CurrentSamplerHeap значение &GlobalSamplerHeap
```

<a id="sym-1266991"></a>

## FD3D12DescriptorCache::SetExplicitDescriptorCache

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.cpp, строка 824 · function

```
void FD3D12DescriptorCache::SetExplicitDescriptorCache(FD3D12ExplicitDescriptorCache & ExplicitDescriptorCache)
```

AST · строки 824–871

```
826 Объявляет — ID3D12DescriptorHeap* ViewHeapToSet = nullptr;
827 Объявляет — ID3D12DescriptorHeap* SamplerHeapToSet = nullptr;
829 Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
835   Объявляет — const FD3D12DescriptorHeapPair BindlessHeaps = GetParentDevice()->GetBindlessDescriptorManager().GetExplicitHeapsForContext(Context, ExplicitDescriptorCache.BindlessConfiguration);
837   Записывает в ViewHeapToSet значение BindlessHeaps.ResourceHeap ? BindlessHeaps.ResourceHeap->GetHeap() : nullptr
838   Записывает в SamplerHeapToSet значение BindlessHeaps.SamplerHeap ? BindlessHeaps.SamplerHeap->GetHeap() : nullptr
841 Объявляет — const bool bViewHeapIsBindless = (ViewHeapToSet != nullptr);
843 Если (!ViewHeapToSet)
845   Вызывает check(ExplicitDescriptorCache.ViewHeap.GetParentDevice() == GetParentDevice())
846   Записывает в ViewHeapToSet значение ExplicitDescriptorCache.ViewHeap.D3D12Heap
849 Если (!SamplerHeapToSet)
851   Вызывает check(ExplicitDescriptorCache.SamplerHeap.GetParentDevice() == GetParentDevice())
852   Записывает в SamplerHeapToSet значение ExplicitDescriptorCache.SamplerHeap.D3D12Heap
855 Если (ViewHeapToSet != LastSetViewHeap || SamplerHeapToSet != LastSetSamplerHeap)
857   Записывает в LastSetViewHeap значение ViewHeapToSet
858   Записывает в LastSetSamplerHeap значение SamplerHeapToSet
860   Объявляет — ID3D12DescriptorHeap* ppHeaps[] = { ViewHeapToSet, SamplerHeapToSet };
861   Вызывает Context.GraphicsCommandList()->SetDescriptorHeaps(UE_ARRAY_COUNT(ppHeaps), ppHeaps)
863   Записывает в bUsingExplicitCacheHeaps значение true
864   Записывает в bExplicitViewHeapIsBindless значение bViewHeapIsBindless
866   Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
867     Записывает в bLastSetHeapBeforeExplicitIsBindless значение bLastSetHeapsBindless
868     Записывает в bLastSetHeapsBindless значение bViewHeapIsBindless
```

<a id="sym-1266992"></a>

## FD3D12DescriptorCache::UnsetExplicitDescriptorCache

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.cpp, строка 873 · function

```
void FD3D12DescriptorCache::UnsetExplicitDescriptorCache()
```

AST · строки 873–889

```
875 Если (bUsingExplicitCacheHeaps)
877   Объявляет — ED3D12SetDescriptorHeapsFlags Flags = ED3D12SetDescriptorHeapsFlags::None;
878   Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
879     Если (bLastSetHeapBeforeExplicitIsBindless)
881       Вызывает EnumAddFlags(Flags, ED3D12SetDescriptorHeapsFlags::Bindless)
884   Вызывает SetDescriptorHeaps(Flags)
886   Записывает в bUsingExplicitCacheHeaps значение false
887   Записывает в bExplicitViewHeapIsBindless значение false
```

<a id="sym-1266993"></a>

## FD3D12OnlineHeap::FD3D12OnlineHeap

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.cpp, строка 898 · function

```
FD3D12OnlineHeap::FD3D12OnlineHeap(FD3D12Device * Device,bool CanLoopAround)
```

AST · строки 898–902

```
899 Инициализирует — : FD3D12DeviceChild(Device) , bCanLoopAround(CanLoopAround)
901 Пустое тело функции.
```

<a id="sym-1266994"></a>

## FD3D12OnlineHeap::~FD3D12OnlineHeap

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.cpp, строка 904 · prototype

```
FD3D12OnlineHeap::~FD3D12OnlineHeap()
```

Явное объявление · строки 904–904

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1266995"></a>

## FD3D12OnlineHeap::CleanupResources

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.cpp, строка 906 · function

```
void FD3D12OnlineHeap::CleanupResources()
```

Передаёт управление Heap.SafeRelease без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 906–909

```
908 Вызывает Heap.SafeRelease()
```

<a id="sym-1266996"></a>

## FD3D12OnlineHeap::CanReserveSlots

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.cpp, строка 914 · function

```
bool FD3D12OnlineHeap::CanReserveSlots(uint32 NumSlots)
```

AST · строки 914–955

```
916 Объявляет — const uint32 HeapSize = GetTotalSize();
919 Если (NumSlots == 0)
921   Возвращает true
924 Если (NumSlots > HeapSize)
926   Возвращает false
929 Объявляет — uint32 FirstRequestedSlot = NextSlotIndex;
930 Объявляет — uint32 SlotAfterReservation = NextSlotIndex + NumSlots;
933 Если (SlotAfterReservation > HeapSize)
935   Возвращает false
938 Возвращает true
```

<a id="sym-1266997"></a>

## FD3D12OnlineHeap::ReserveSlots

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.cpp, строка 961 · function

```
uint32 FD3D12OnlineHeap::ReserveSlots(uint32 NumSlotsRequested)
```

AST · строки 961–1007

```
963 Объявляет — const ERHIDescriptorHeapType HeapType = Heap->GetType();
965 Ветка препроцессора — #ifdef VERBOSE_DESCRIPTOR_HEAP_DEBUG
966   Вызывает FMsg::Logf(__FILE__, __LINE__, TEXT("DescriptorCache"), ELogVerbosity::Log, TEXT("Requesting reservation [TYPE %s] with %d slots, required fence is %d"), ToString(HeapType), NumSlotsRequested, RequiredFenceForCurrentCL)
970 Объявляет — const uint32 HeapSize = GetTotalSize();
973 Вызывает check(NumSlotsRequested <= HeapSize)
976 Вызывает check(CanReserveSlots(NumSlotsRequested))
979 Объявляет — uint32 FirstRequestedSlot = NextSlotIndex;
980 Объявляет — uint32 SlotAfterReservation = NextSlotIndex + NumSlotsRequested;
983 Если (bCanLoopAround && SlotAfterReservation > HeapSize)
985   Записывает в FirstRequestedSlot значение 0
986   Записывает в SlotAfterReservation значение NumSlotsRequested
988   Записывает в FirstUsedSlot значение SlotAfterReservation
991   Вызывает HeapLoopedAround()
995 Записывает в NextSlotIndex значение SlotAfterReservation
997 Если (HeapType == ERHIDescriptorHeapType::Standard)
999   Вызывает INC_DWORD_STAT_BY(STAT_NumReservedViewOnlineDescriptors, NumSlotsRequested)
1001 Иначе
1003   Вызывает INC_DWORD_STAT_BY(STAT_NumReservedSamplerOnlineDescriptors, NumSlotsRequested)
1006 Возвращает FirstRequestedSlot
```

<a id="sym-1266998"></a>

## FD3D12OnlineHeap::SetNextSlot

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.cpp, строка 1013 · function

```
void FD3D12OnlineHeap::SetNextSlot(uint32 NextSlot)
```

AST · строки 1013–1023

```
1017 Вызывает check(NextSlot <= NextSlotIndex)
1019 Вызывает check(Heap->GetType() != ERHIDescriptorHeapType::Standard)
1020 Вызывает DEC_DWORD_STAT_BY(STAT_NumReservedSamplerOnlineDescriptors, NextSlotIndex - NextSlot)
1022 Записывает в NextSlotIndex значение NextSlot
```

<a id="sym-1266999"></a>

## FD3D12GlobalOnlineSamplerHeap::FD3D12GlobalOnlineSamplerHeap

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.cpp, строка 1030 · function

```
FD3D12GlobalOnlineSamplerHeap::FD3D12GlobalOnlineSamplerHeap(FD3D12Device * Device)
```

AST · строки 1030–1033

```
1031 Инициализирует — : FD3D12OnlineHeap(Device, false) , UniqueDescriptorTables(MakeShared<FD3D12SamplerSet>())
1033 Пустое тело функции.
```

<a id="sym-1267000"></a>

## FD3D12GlobalOnlineSamplerHeap::Init

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.cpp, строка 1036 · function

```
void FD3D12GlobalOnlineSamplerHeap::Init(uint32 TotalSize)
```

AST · строки 1036–1048

```
1038 Записывает в Heap значение GetParentDevice()->GetDescriptorHeapManager().AllocateHeap( TEXT("Device Global - Online Sampler Heap"), ERHIDescriptorHeapType::Sampler, TotalSize, ED3D12DescriptorHeapFlags::GpuVisible )
1045 Вызывает INC_DWORD_STAT(STAT_NumSamplerOnlineDescriptorHeaps)
1046 Вызывает INC_MEMORY_STAT_BY(STAT_SamplerOnlineDescriptorHeapMemory, Heap->GetMemorySize())
1047 Вызывает INC_MEMORY_STAT_BY(STAT_D3D12MemoryCurrentTotal, Heap->GetMemorySize())
```

