import { DailyTemps, ForecastItem, GeocodingResponse, WeatherResponse } from '@/types'

export async function getWeatherData() {
  const geocodingData = await fetch(
    `http://api.openweathermap.org/geo/1.0/direct?q=${process.env.WEATHER_Q}&appid=${process.env.WEATHER_API_KEY}`
  )
  const geocoding: GeocodingResponse = await geocodingData.json()
  const { lat, lon } = geocoding[0]

  const [currWeatherData, forecastData] = await Promise.all([
    fetch(
      `http://api.openweathermap.org/data/2.5/weather?lat=${lat}&lon=${lon}&appid=${process.env.WEATHER_API_KEY}&units=imperial`
    ),
    fetch(
      `https://api.openweathermap.org/data/2.5/forecast?lat=${lat}&lon=${lon}&appid=${process.env.WEATHER_API_KEY}&units=imperial`
    ),
  ])

  const currentWeather = await currWeatherData.json()
  const weatherForecast: WeatherResponse = await forecastData.json()
  const forecast = getForecast(weatherForecast.list)

  return {
    location: geocoding[0],
    currentWeather,
    forecast,
  }
}

export function getForecast(forecastData: ForecastItem[]) {
  const forecast: DailyTemps = {}

  forecastData.forEach((entry) => {
    const [date, time] = entry.dt_txt.split(' ')
    const hour = Number(time.split(':')[0])
    const diffFromNoon = Math.abs(hour - 12)

    const existing = forecast[date]

    if (!existing) {
      forecast[date] = {
        date,
        min: entry.main.temp_min,
        max: entry.main.temp_max,
        icon: entry.weather[0].icon,
        bestHourDiff: diffFromNoon,
      }
    } else {
      forecast[date].min = Math.min(forecast[date].min, entry.main.temp_min)
      forecast[date].max = Math.max(forecast[date].max, entry.main.temp_max)

      if (existing.bestHourDiff && diffFromNoon < existing.bestHourDiff) {
        forecast[date].icon = entry.weather[0].icon
        forecast[date].bestHourDiff = diffFromNoon
      }
    }
  })

  const today = new Date().toISOString().split('T')[0]

  return Object.entries(forecast)
    .filter(([date]) => date !== today)
    .slice(0, 5)
    .map(([date, temps]) => ({
      date,
      min: temps.min,
      max: temps.max,
      icon: temps.icon,
    }))
}
