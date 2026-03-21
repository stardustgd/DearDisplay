export type Geocoding = {
  name: string
  local_names: {
    [key: string]: string
  }
  lat: number
  lon: number
  country: string
  state: string
}

export type GeocodingResponse = GeocodingResult[]

export type CurrentWeather = {
  coord: Coord
  weather: Weather[]
  base: string
  main: MainWeather
  visibility: number
  wind: Wind
  clouds: Clouds
  dt: number
  sys: {
    country: string
    sunrise: number
    sunset: number
  }
  timezone: number
  id: number
  name: string
  cod: number
}

export type WeatherResponse = {
  cod: string
  message: number
  cnt: number
  list: ForecastItem[]
  city: City
}

export type ForecastItem = {
  dt: number
  main: MainWeather
  weather: Weather[]
  clouds: Clouds
  wind: Wind
  visibility: number
  pop: number
  sys: Sys
  dt_txt: string
}

export type MainWeather = {
  temp: number
  feels_like: number
  temp_min: number
  temp_max: number
  pressure: number
  sea_level: number
  grnd_level: number
  humidity: number
  temp_kf: number
}

export type Weather = {
  id: number
  main: string
  description: string
  icon: string
}

export type Clouds = {
  all: number
}

export type Wind = {
  speed: number
  deg: number
  gust: number
}

export type Sys = {
  pod: 'd' | 'n'
}

export type City = {
  id: number
  name: string
  coord: Coord
  country: string
  population: number
  timezone: number
  sunrise: number
  sunset: number
}

export type Coord = {
  lat: number
  lon: number
}

export type DailyTemps = {
  [date: string]: DailyTemp
}

export type DailyTemp = {
  date: string
  min: number
  max: number
  icon: string
  bestHourDiff?: number
}
