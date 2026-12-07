import React, { useState, useEffect } from 'react';
import { Map, Overlay } from 'pigeon-maps';
import { Input } from '../ui/input';
import { Button } from '../ui/button';
import { IconMapPin, IconSearch, IconLoader2, IconMapPinFilled } from '@tabler/icons-react';
import { type DiaryLocation } from '@/api/db';

interface LocationPickerProps {
  location: string | DiaryLocation | undefined;
  onChange: (loc: DiaryLocation | string) => void;
  onClose: () => void;
}

export function LocationPicker({ location, onChange, onClose }: LocationPickerProps) {
  const [center, setCenter] = useState<[number, number]>([21.0285, 105.8542]); // Default to Hanoi, Vietnam
  const [zoom, setZoom] = useState(13);
  const [marker, setMarker] = useState<[number, number] | null>(null);
  const [search, setSearch] = useState('');
  const [isSearching, setIsSearching] = useState(false);
  const [address, setAddress] = useState('');
  const [pendingLoc, setPendingLoc] = useState<DiaryLocation | string | undefined>(location);

  // Initialize from props
  useEffect(() => {
    setPendingLoc(location);
    if (typeof location === 'object' && location.lat && location.lng) {
      setCenter([location.lat, location.lng]);
      setMarker([location.lat, location.lng]);
      setAddress(location.address || '');
    } else if (typeof location === 'string') {
      setAddress(location);
    }
  }, [location]);

  const handleMapClick = async ({ latLng }: { latLng: [number, number] }) => {
    setMarker(latLng);
    setIsSearching(true);
    try {
      // Reverse geocode
      const res = await fetch(`https://nominatim.openstreetmap.org/reverse?format=json&lat=${latLng[0]}&lon=${latLng[1]}`);
      const data = await res.json();
      const newAddress = data.display_name || `${latLng[0].toFixed(4)}, ${latLng[1].toFixed(4)}`;
      setAddress(newAddress);
      setPendingLoc({ lat: latLng[0], lng: latLng[1], address: newAddress });
    } catch (_e) {
      const fallback = `${latLng[0].toFixed(4)}, ${latLng[1].toFixed(4)}`;
      setAddress(fallback);
      setPendingLoc({ lat: latLng[0], lng: latLng[1], address: fallback });
    } finally {
      setIsSearching(false);
    }
  };

  const handleSearch = async () => {
    if (!search.trim()) return;
    setIsSearching(true);
    try {
      const res = await fetch(`https://nominatim.openstreetmap.org/search?format=json&q=${encodeURIComponent(search)}&limit=1`);
      const data = await res.json();
      if (data && data.length > 0) {
        const lat = parseFloat(data[0].lat);
        const lon = parseFloat(data[0].lon);
        setCenter([lat, lon]);
        setMarker([lat, lon]);
        const newAddress = data[0].display_name;
        setAddress(newAddress);
        setPendingLoc({ lat, lng: lon, address: newAddress });
      }
    } catch (e) {
      console.error(e);
    } finally {
      setIsSearching(false);
    }
  };

  return (
    <div className="space-y-3 w-72">
      <div className="flex gap-2">
        <div className="relative flex-1">
          <IconSearch size="16" className="absolute left-3 top-1/2 -translate-y-1/2 " />
          <Input
            value={search}
            onChange={(e) => setSearch(e.target.value)}
            onKeyDown={(e) => { if (e.key === 'Enter') { e.preventDefault(); handleSearch(); } }}
            placeholder="Search city, place..."
            className="pl-9 h-9 border-border bg-background"
          />
        </div>
        <Button size="sm" className="h-9 px-3" onClick={handleSearch} disabled={isSearching}>
          {isSearching ? <IconLoader2 size="16" className="animate-spin" /> : 'Find'}
        </Button>
      </div>

      <div className="w-full rounded-md overflow-hidden border border-border relative flex bg-muted">
        <Map 
          height={240} 
          center={center} 
          zoom={zoom} 
          onClick={handleMapClick}
          onBoundsChanged={({ center, zoom }) => {
            setCenter(center);
            setZoom(zoom);
          }}
        >
          {marker && (
            <Overlay anchor={marker} offset={[16, 32]}>
              <IconMapPinFilled size="32" className="drop-shadow-sm" />
            </Overlay>
          )}
        </Map>
      </div>

      {(address || typeof location === 'string') && (
        <div className="text-xs text-muted-foreground flex gap-1.5 items-start">
          <IconMapPin size="14" className="shrink-0 mt-0.5" />
          <span className="line-clamp-2">{address || (typeof location === 'string' ? location : '')}</span>
        </div>
      )}

      <Button className="w-full" disabled={isSearching} onClick={() => {
        if (pendingLoc !== undefined) {
          onChange(pendingLoc);
        }
        onClose();
      }}>Confirm</Button>
    </div>
  );
}
