export interface Slideshow {
  id: string;
  idx: number;

  img_md: string;
  img_md_width: number;
  img_md_height: number;

  img_lg: string | null;
  img_lg_width: number | null;
  img_lg_height: number | null;

  img_xl: string | null;
  img_xl_width: number | null;
  img_xl_height: number | null;

  img_vt: string;
  img_vt_width: number;
  img_vt_height: number;
}

export interface Category {
  category_id: string;
  idx: number;
  name: string;
  description: string | null;

  img_md: string;
  img_md_width: number;
  img_md_height: number;

  img_lg: string | null;
  img_lg_width: number | null;
  img_lg_height: number | null;

  img_xl: string | null;
  img_xl_width: number | null;
  img_xl_height: number | null;

  img_vt: string;
  img_vt_width: number;
  img_vt_height: number;
}

export interface Painting {
  id: string;
  category_id: string;
  idx: number;
  name: string;
  medium: string | null;
  dimensions: string | null;

  img_md: string;
  img_md_width: number;
  img_md_height: number;

  img_lg: string | null;
  img_lg_width: number | null;
  img_lg_height: number | null;

  img_xl: string | null;
  img_xl_width: number | null;
  img_xl_height: number | null;
}
